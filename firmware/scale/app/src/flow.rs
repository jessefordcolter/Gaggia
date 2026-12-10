//! Pour rate, in grams per second.
//!
//! A plain finite difference over a one-second baseline of the already-filtered
//! weight, lightly smoothed. Long baselines beat clever fits here: the weight
//! signal carries ~0.02 g of noise, so differencing two adjacent samples is
//! almost pure noise, while a second of separation buries it under the ~1-2 g/s
//! a real pour produces.

/// Spacing between retained samples. Sampling every reading would fill the
/// window in a fraction of a second and leave the baseline too short.
pub const SAMPLE_INTERVAL_MS: u64 = 125;

/// Retained samples; with [`SAMPLE_INTERVAL_MS`] this spans ~0.9 s.
pub const DEPTH: usize = 8;

/// Smoothing on the computed rate. Pour rate changes slowly, so this costs
/// little responsiveness and visibly steadies the display.
const RATE_ALPHA: f32 = 0.3;

pub struct FlowMeter {
    grams: [f32; DEPTH],
    times_ms: [u64; DEPTH],
    cursor: usize,
    populated: usize,
    next_sample_ms: u64,
    rate: f32,
}

impl FlowMeter {
    pub const fn new() -> Self {
        Self {
            grams: [0.0; DEPTH],
            times_ms: [0; DEPTH],
            cursor: 0,
            populated: 0,
            next_sample_ms: 0,
            rate: 0.0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Last computed rate in g/s. Positive while weight is being added.
    pub const fn rate_g_s(&self) -> f32 {
        self.rate
    }

    /// Offers a reading. Samples that arrive faster than
    /// [`SAMPLE_INTERVAL_MS`] are ignored, so this is safe to call on every
    /// ADC reading regardless of sample rate.
    pub fn update(&mut self, grams: f32, now_ms: u64) -> f32 {
        if self.populated > 0 && now_ms < self.next_sample_ms {
            return self.rate;
        }

        self.grams[self.cursor] = grams;
        self.times_ms[self.cursor] = now_ms;
        self.cursor = (self.cursor + 1) % DEPTH;
        if self.populated < DEPTH {
            self.populated += 1;
        }
        self.next_sample_ms = now_ms + SAMPLE_INTERVAL_MS;

        if self.populated >= 2 {
            let newest = (self.cursor + DEPTH - 1) % DEPTH;
            let oldest = if self.populated == DEPTH {
                self.cursor
            } else {
                0
            };
            let span_ms = self.times_ms[newest].saturating_sub(self.times_ms[oldest]);
            if span_ms > 0 {
                let measured = (self.grams[newest] - self.grams[oldest]) * 1_000.0 / span_ms as f32;
                self.rate += RATE_ALPHA * (measured - self.rate);
            }
        }
        self.rate
    }
}

impl Default for FlowMeter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pours at `rate` g/s for `seconds`, returning the reported rate.
    fn pour(meter: &mut FlowMeter, rate: f32, seconds: u64) -> f32 {
        let mut reported = 0.0;
        let steps = seconds * 1_000 / SAMPLE_INTERVAL_MS;
        for step in 0..=steps {
            let now_ms = step * SAMPLE_INTERVAL_MS;
            reported = meter.update(rate * now_ms as f32 / 1_000.0, now_ms);
        }
        reported
    }

    #[test]
    fn reports_zero_before_it_has_two_samples() {
        let mut meter = FlowMeter::new();
        assert_eq!(meter.update(10.0, 0), 0.0);
    }

    #[test]
    fn measures_a_steady_pour() {
        let mut meter = FlowMeter::new();
        let rate = pour(&mut meter, 2.0, 6);
        assert!((rate - 2.0).abs() < 0.05, "reported {rate} g/s");
    }

    #[test]
    fn reports_negative_while_weight_is_removed() {
        let mut meter = FlowMeter::new();
        let rate = pour(&mut meter, -1.5, 6);
        assert!((rate + 1.5).abs() < 0.05, "reported {rate} g/s");
    }

    #[test]
    fn a_static_weight_reads_as_no_flow() {
        let mut meter = FlowMeter::new();
        for step in 0..40 {
            meter.update(25.0, step * SAMPLE_INTERVAL_MS);
        }
        assert!(meter.rate_g_s().abs() < 0.01);
    }

    #[test]
    fn ignores_readings_offered_faster_than_the_interval() {
        let mut meter = FlowMeter::new();
        meter.update(0.0, 0);
        // Same millisecond, wildly different weight: must not be recorded.
        meter.update(500.0, 1);
        assert_eq!(meter.rate_g_s(), 0.0);
    }
}
