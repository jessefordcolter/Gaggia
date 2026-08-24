use load_cell::RawCounts;

pub const MIN_CALIBRATION_SPAN_COUNTS: i32 = 1_000;
pub const ZERO_DEADBAND_G: f32 = 0.05;
pub const REFERENCE_MASS_G: f32 = 500.0;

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
    zero_counts: RawCounts,
    counts_per_gram: f32,
}

impl Calibration {
    pub const fn new(counts_per_gram: f32) -> Self {
        Self {
            zero_counts: 0,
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
            zero_counts,
            counts_per_gram: span as f32 / reference_mass_g,
        })
    }

    pub fn tare(&mut self, counts: RawCounts) {
        self.zero_counts = counts;
    }

    pub const fn zero_counts(&self) -> RawCounts {
        self.zero_counts
    }

    pub const fn counts_per_gram(&self) -> f32 {
        self.counts_per_gram
    }

    pub fn set_counts_per_gram(&mut self, counts_per_gram: f32) {
        self.counts_per_gram = counts_per_gram;
    }

    pub fn to_grams(&self, counts: RawCounts) -> f32 {
        let grams = (counts - self.zero_counts) as f32 / self.counts_per_gram;
        if grams.abs() < ZERO_DEADBAND_G {
            0.0
        } else {
            grams
        }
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
    },
    Done {
        counts_per_gram: f32,
        resolution_g: f32,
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

    pub fn advance(&mut self, filtered: RawCounts) {
        self.step = match self.step {
            WizardStep::AwaitingZero => WizardStep::AwaitingLoad { zero: filtered },
            WizardStep::AwaitingLoad { zero } => {
                match Calibration::from_two_points(zero, filtered, REFERENCE_MASS_G) {
                    Ok(cal) => WizardStep::Done {
                        counts_per_gram: cal.counts_per_gram(),
                        resolution_g: cal.resolution_g(),
                    },
                    Err(e) => WizardStep::Failed(e),
                }
            }
            WizardStep::Done { .. } | WizardStep::Failed(_) => WizardStep::AwaitingZero,
        };
    }

    pub const fn result(&self) -> Option<f32> {
        match self.step {
            WizardStep::Done {
                counts_per_gram, ..
            } => Some(counts_per_gram),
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
