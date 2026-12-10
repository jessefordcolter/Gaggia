//! Adaptive weight estimator: a scalar Kalman filter whose process noise is
//! switched by a motion detector, plus the uncertainty that falls out of it.
//!
//! The Kalman gain is mathematically the `α` of an exponential moving average,
//! so this is an EMA whose smoothing is scheduled rather than fixed: loose and
//! responsive while weight is changing, tight and heavily-averaged once it
//! settles. The filter's variance `P` is a live estimate of how far off the
//! reading might be, which is what decides whether a second decimal place is
//! honest to display.
//!
//! All state is in raw ADC counts, not grams: noise is a property of the
//! sensor chain, so it stays fixed while calibration changes.
//!
//! # Tuning
//!
//! [`MEASUREMENT_NOISE`] is the one constant to re-derive if the hardware
//! changes — everything else is expressed against it. Measure it by holding
//! the pan still and watching the spread of raw counts; a peak-to-peak swing
//! is roughly six times the RMS figure wanted here.

use load_cell::RawCounts;

/// RMS noise of a single raw sample, in counts. Measured on this build at
/// 80 SPS: ~±0.4 g peak-to-peak at 2416 counts/g ≈ 160 counts RMS. This is
/// several times the HX711 datasheet figure — the excess is mechanical and
/// environmental, not the ADC.
pub const MEASUREMENT_NOISE: f32 = 160.0;
const MEASUREMENT_VARIANCE: f32 = MEASUREMENT_NOISE * MEASUREMENT_NOISE;

/// Expected change per sample while weight is moving, squared. Sized for a
/// brisk espresso pour (~2 g/s ≈ 60 counts/sample at 80 SPS), which yields a
/// steady-state gain near 0.31 — responsive enough to stop a pour on target.
const PROCESS_NOISE_MOVING: f32 = 3_600.0;

/// Expected change per sample while still. Small enough that the gain decays
/// to ~0.004, averaging over several hundred samples and driving the
/// uncertainty down to roughly 0.005 g in about three seconds.
const PROCESS_NOISE_STATIC: f32 = 0.5;

/// An innovation this large is a real object landing on or leaving the pan,
/// not noise or a pour. The estimate jumps to it rather than creeping, so
/// placing a cup registers immediately. ~1 g at this build's scaling.
const STEP: f32 = 2_400.0;

/// Innovation that flips a settled filter back into tracking. 3σ of
/// measurement noise, so ordinary noise effectively never trips it, but a
/// pour builds past it within a few samples.
const MOTION_ENTER: f32 = 3.0 * MEASUREMENT_NOISE;

/// Smoothed innovation below which the filter is considered quiet. Above the
/// noise floor's mean absolute deviation (~0.8σ) with margin to spare.
const QUIET: f32 = 200.0;

/// How long the filter must stay quiet before it settles. Deliberately
/// asymmetric with [`MOTION_ENTER`]: leaving the settled state is instant
/// (missing a pour is bad), entering it is slow (a premature settle would
/// smother a slow dribble). ~1 s at 80 SPS.
const QUIET_SAMPLES: u32 = 80;

/// Smoothing on the innovation magnitude used for the quiet test.
const RESIDUAL_ALPHA: f32 = 0.05;

pub struct WeightEstimator {
    estimate: f32,
    variance: f32,
    residual: f32,
    quiet_samples: u32,
    moving: bool,
    primed: bool,
}

impl WeightEstimator {
    pub const fn new() -> Self {
        Self {
            estimate: 0.0,
            variance: MEASUREMENT_VARIANCE,
            residual: 0.0,
            quiet_samples: 0,
            moving: true,
            primed: false,
        }
    }

    /// Discards all state. Use after a gap in sampling — a capture, or a
    /// calibration change that moves the counts-to-grams mapping underneath
    /// the estimate.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Current estimate, in counts.
    pub const fn value(&self) -> f32 {
        self.estimate
    }

    /// True while the weight is considered to be changing.
    pub const fn is_moving(&self) -> bool {
        self.moving
    }

    /// Current estimate variance, in counts². Square-rooted this is the 1σ
    /// uncertainty; [`Self::is_trusted_to`] compares it without needing a
    /// square root, which `core` does not provide for `f32`.
    pub const fn variance(&self) -> f32 {
        self.variance
    }

    /// Whether the estimate is confident to within `tolerance_counts` (1σ).
    pub fn is_trusted_to(&self, tolerance_counts: f32) -> bool {
        self.primed && self.variance <= tolerance_counts * tolerance_counts
    }

    /// Folds one raw sample in and returns the updated estimate, in counts.
    pub fn update(&mut self, sample: RawCounts) -> f32 {
        let measurement = sample as f32;

        if !self.primed {
            self.estimate = measurement;
            self.variance = MEASUREMENT_VARIANCE;
            self.primed = true;
            return self.estimate;
        }

        let innovation = measurement - self.estimate;
        let magnitude = innovation.abs();

        // A step change is a discontinuity the model can't express. Re-seed
        // on it instead of letting the filter crawl across the gap.
        if magnitude > STEP {
            self.estimate = measurement;
            self.variance = MEASUREMENT_VARIANCE;
            self.residual = magnitude;
            self.quiet_samples = 0;
            self.moving = true;
            return self.estimate;
        }

        self.residual += RESIDUAL_ALPHA * (magnitude - self.residual);

        if self.moving {
            if self.residual < QUIET {
                self.quiet_samples += 1;
            } else {
                self.quiet_samples = 0;
            }
            if self.quiet_samples >= QUIET_SAMPLES {
                self.moving = false;
            }
        } else if magnitude > MOTION_ENTER {
            // Settled, so the estimate is nearly frozen — which makes the
            // innovation an unusually clean motion signal here.
            self.moving = true;
            self.quiet_samples = 0;
        }

        let process_noise = if self.moving {
            PROCESS_NOISE_MOVING
        } else {
            PROCESS_NOISE_STATIC
        };

        let predicted = self.variance + process_noise;
        let gain = predicted / (predicted + MEASUREMENT_VARIANCE);
        self.estimate += gain * innovation;
        self.variance = (1.0 - gain) * predicted;
        self.estimate
    }
}

impl Default for WeightEstimator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feeds `count` copies of `value` and returns the final estimate.
    fn settle(estimator: &mut WeightEstimator, value: RawCounts, count: usize) -> f32 {
        let mut last = 0.0;
        for _ in 0..count {
            last = estimator.update(value);
        }
        last
    }

    #[test]
    fn first_sample_seeds_the_estimate() {
        let mut estimator = WeightEstimator::new();
        assert_eq!(estimator.update(12_345), 12_345.0);
    }

    #[test]
    fn converges_on_a_constant_signal() {
        let mut estimator = WeightEstimator::new();
        let settled = settle(&mut estimator, 50_000, 500);
        assert!((settled - 50_000.0).abs() < 1.0, "settled at {settled}");
    }

    #[test]
    fn stillness_settles_and_tightens_uncertainty() {
        let mut estimator = WeightEstimator::new();
        settle(&mut estimator, 50_000, 500);
        assert!(!estimator.is_moving());
        // ~0.005 g at 2416 counts/g is ~12 counts; expect better than that.
        assert!(
            estimator.is_trusted_to(12.0),
            "variance {} too high",
            estimator.variance()
        );
    }

    #[test]
    fn a_step_change_is_tracked_immediately() {
        let mut estimator = WeightEstimator::new();
        settle(&mut estimator, 0, 500);
        // Placing an object must not be crawled toward over many samples.
        let after = estimator.update(100_000);
        assert_eq!(after, 100_000.0);
        assert!(estimator.is_moving());
    }

    #[test]
    fn a_settled_filter_wakes_on_a_ramp() {
        let mut estimator = WeightEstimator::new();
        settle(&mut estimator, 0, 500);
        assert!(!estimator.is_moving());
        // 60 counts/sample is ~2 g/s at this build's scaling.
        for step in 1..=20 {
            estimator.update(step * 60);
        }
        assert!(estimator.is_moving(), "ramp did not re-arm the filter");
    }

    #[test]
    fn tracks_a_ramp_without_falling_far_behind() {
        let mut estimator = WeightEstimator::new();
        let mut estimate = 0.0;
        for step in 1..=400 {
            estimate = estimator.update(step * 60);
        }
        // Some lag is inherent; it must stay small enough to stop a pour on
        // target (well under a gram, ~2416 counts).
        let truth = 400.0 * 60.0;
        assert!(
            (truth - estimate).abs() < 500.0,
            "lagging by {}",
            truth - estimate
        );
    }

    #[test]
    fn reset_returns_to_an_unprimed_state() {
        let mut estimator = WeightEstimator::new();
        settle(&mut estimator, 50_000, 200);
        estimator.reset();
        assert!(!estimator.is_trusted_to(f32::MAX));
        assert_eq!(estimator.update(7), 7.0);
    }
}
