//! The counts-to-grams mapping, the zero point, and the calibration wizard.
//!
//! [`Calibration`] is the single place raw ADC counts become grams. It holds
//! two numbers: a slope (counts per gram, set by calibrating against a known
//! mass) and a zero (set by taring, and nudged by zero-tracking to walk out
//! creep). [`CalibrationWizard`] is the small state machine that captures the
//! two points the slope is derived from.
use load_cell::RawCounts;

pub const MIN_CALIBRATION_SPAN_COUNTS: i32 = 1_000;
pub const ZERO_DEADBAND_G: f32 = 0.05;

/// Selectable reference masses, ascending. A larger mass pins the slope more
/// precisely, but a load cell is most accurate near the load it was
/// calibrated at — and creeps more after a heavy one is lifted off. For
/// espresso doses the middle of this list is usually the better trade.
pub const REFERENCE_MASSES_G: [f32; 6] = [1.0, 5.0, 10.0, 50.0, 100.0, 500.0];

/// Index into [`REFERENCE_MASSES_G`] a fresh wizard starts on. The heaviest,
/// because this scale's working load is a ~425 g portafilter — calibrating
/// near the load in use beats calibrating near zero and extrapolating.
pub const DEFAULT_REFERENCE: usize = REFERENCE_MASSES_G.len() - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalibrationError {
    SpanTooSmall,
    InvalidReferenceMass,
}

impl CalibrationError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SpanTooSmall => "NO WEIGHT?",
            Self::InvalidReferenceMass => "BAD REF",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Calibration {
    /// Sub-count precision so zero-tracking can nudge by fractions per
    /// sample; rounding each nudge to a whole count would quantise the
    /// correction away entirely.
    zero_counts: f32,
    counts_per_gram: f32,
}

impl Calibration {
    pub const fn new(counts_per_gram: f32) -> Self {
        Self {
            zero_counts: 0.0,
            counts_per_gram,
        }
    }

    pub fn from_two_points(
        zero_counts: RawCounts,
        loaded_counts: RawCounts,
        reference_mass_g: f32,
    ) -> Result<Self, CalibrationError> {
        if reference_mass_g <= 0.0 {
            return Err(CalibrationError::InvalidReferenceMass);
        }
        let span = loaded_counts - zero_counts;
        if span.abs() < MIN_CALIBRATION_SPAN_COUNTS {
            return Err(CalibrationError::SpanTooSmall);
        }
        Ok(Self {
            zero_counts: zero_counts as f32,
            counts_per_gram: span as f32 / reference_mass_g,
        })
    }

    pub fn tare(&mut self, counts: f32) {
        self.zero_counts = counts;
    }

    pub const fn zero_counts(&self) -> f32 {
        self.zero_counts
    }

    /// Shifts the zero point by `delta` counts. Used by zero-tracking to walk
    /// out slow drift (thermal, creep) without the user re-taring.
    pub fn nudge_zero(&mut self, delta: f32) {
        self.zero_counts += delta;
    }

    pub const fn counts_per_gram(&self) -> f32 {
        self.counts_per_gram
    }

    pub fn set_counts_per_gram(&mut self, counts_per_gram: f32) {
        self.counts_per_gram = counts_per_gram;
    }

    /// Converts counts to grams. Takes `f32` because the live estimate is
    /// sub-count precise once settled, and rounding it to a whole count first
    /// would throw away resolution the second decimal place depends on.
    pub fn to_grams(&self, counts: f32) -> f32 {
        let grams = (counts - self.zero_counts) / self.counts_per_gram;
        if grams.abs() < ZERO_DEADBAND_G {
            0.0
        } else {
            grams
        }
    }

    /// Counts corresponding to a difference of `grams`, for turning a
    /// tolerance in grams into one the estimator can test against.
    pub fn counts_for(&self, grams: f32) -> f32 {
        grams * self.counts_per_gram
    }

    pub fn resolution_g(&self) -> f32 {
        self.counts_per_gram.abs().recip()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WizardStep {
    AwaitingZero,
    AwaitingLoad {
        zero: RawCounts,
        /// Index into [`REFERENCE_MASSES_G`], cycled by the timer button.
        reference: usize,
    },
    Done {
        counts_per_gram: f32,
        resolution_g: f32,
        zero_counts: RawCounts,
    },
    Failed(CalibrationError),
}

#[derive(Debug, Clone, Copy)]
pub struct CalibrationWizard {
    step: WizardStep,
}

impl CalibrationWizard {
    pub const fn new() -> Self {
        Self {
            step: WizardStep::AwaitingZero,
        }
    }

    pub const fn step(&self) -> WizardStep {
        self.step
    }

    /// Selects the next reference mass. Only meaningful while the wizard is
    /// waiting for the loaded capture; ignored elsewhere.
    pub fn cycle_reference(&mut self) {
        if let WizardStep::AwaitingLoad { reference, .. } = &mut self.step {
            *reference = (*reference + 1) % REFERENCE_MASSES_G.len();
        }
    }

    pub fn advance(&mut self, filtered: RawCounts) {
        self.step = match self.step {
            WizardStep::AwaitingZero => WizardStep::AwaitingLoad {
                zero: filtered,
                reference: DEFAULT_REFERENCE,
            },
            WizardStep::AwaitingLoad { zero, reference } => {
                match Calibration::from_two_points(zero, filtered, REFERENCE_MASSES_G[reference]) {
                    Ok(cal) => WizardStep::Done {
                        counts_per_gram: cal.counts_per_gram(),
                        resolution_g: cal.resolution_g(),
                        zero_counts: zero,
                    },
                    Err(e) => WizardStep::Failed(e),
                }
            }
            WizardStep::Done { .. } | WizardStep::Failed(_) => WizardStep::AwaitingZero,
        };
    }

    /// Returns `(counts_per_gram, zero_counts)` once the wizard has finished
    /// successfully. Both are applied together so the scale is immediately
    /// correct — zeroed at the same empty-pan reading the wizard captured in
    /// step 1, not whatever the zero point happened to be before entering
    /// calibration.
    pub const fn result(&self) -> Option<(f32, RawCounts)> {
        match self.step {
            WizardStep::Done {
                counts_per_gram,
                zero_counts,
                ..
            } => Some((counts_per_gram, zero_counts)),
            _ => None,
        }
    }

    pub fn reset(&mut self) {
        self.step = WizardStep::AwaitingZero;
    }
}

impl Default for CalibrationWizard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wizard_starts_on_the_default_reference() {
        let mut wizard = CalibrationWizard::new();
        wizard.advance(0);
        assert_eq!(
            wizard.step(),
            WizardStep::AwaitingLoad {
                zero: 0,
                reference: DEFAULT_REFERENCE
            }
        );
    }

    #[test]
    fn timer_cycles_references_and_wraps() {
        let mut wizard = CalibrationWizard::new();
        wizard.advance(0);
        // Each press advances exactly one entry, and a full lap returns to
        // where it started — whichever entry that happens to be.
        for step in 1..=REFERENCE_MASSES_G.len() {
            wizard.cycle_reference();
            let expected = (DEFAULT_REFERENCE + step) % REFERENCE_MASSES_G.len();
            assert_eq!(
                wizard.step(),
                WizardStep::AwaitingLoad {
                    zero: 0,
                    reference: expected
                }
            );
        }
    }

    #[test]
    fn cycling_is_ignored_outside_the_load_step() {
        let mut wizard = CalibrationWizard::new();
        wizard.cycle_reference();
        assert_eq!(wizard.step(), WizardStep::AwaitingZero);
    }

    /// Runs the wizard against `reference`, returning the resulting slope.
    fn slope_for(reference: usize, span: RawCounts) -> f32 {
        let mut wizard = CalibrationWizard::new();
        wizard.advance(0);
        while !matches!(wizard.step(), WizardStep::AwaitingLoad { reference: r, .. } if r == reference)
        {
            wizard.cycle_reference();
        }
        wizard.advance(span);
        wizard.result().expect("calibration succeeded").0
    }

    #[test]
    fn slope_scales_inversely_with_the_selected_reference() {
        // The same captured span attributed to a heavier mass must yield
        // proportionally fewer counts per gram.
        let span = 1_000_000;
        for pair in REFERENCE_MASSES_G.windows(2) {
            let (light, heavy) = (pair[0], pair[1]);
            let light_index = REFERENCE_MASSES_G.iter().position(|&m| m == light).unwrap();
            let heavy_index = REFERENCE_MASSES_G.iter().position(|&m| m == heavy).unwrap();
            let ratio = slope_for(light_index, span) / slope_for(heavy_index, span);
            assert!(
                (ratio - heavy / light).abs() < 1e-3,
                "{light} g vs {heavy} g gave ratio {ratio}"
            );
        }
    }

    #[test]
    fn zero_nudging_moves_the_reported_weight() {
        let mut calibration = Calibration::new(2_416.0);
        calibration.tare(0.0);
        // A tenth of a gram of drift, then track it out.
        let drift = 241.6;
        assert!((calibration.to_grams(drift) - 0.1).abs() < 1e-3);
        calibration.nudge_zero(drift);
        assert_eq!(calibration.to_grams(drift), 0.0);
    }
}
