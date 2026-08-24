use load_cell::RawCounts;

pub const MEDIAN_WINDOW: usize = 5;
pub const EMA_ALPHA: f32 = 0.35;

const _: () = assert!(MEDIAN_WINDOW % 2 == 1, "median window must be odd");

pub struct Filter {
    window: [RawCounts; MEDIAN_WINDOW],
    cursor: usize,
    populated: usize,
    ema: Option<f32>,
    alpha: f32,
}

impl Filter {
    pub const fn new() -> Self {
        Self {
            window: [0; MEDIAN_WINDOW],
            cursor: 0,
            populated: 0,
            ema: None,
            alpha: EMA_ALPHA,
        }
    }

    pub const fn with_alpha(alpha: f32) -> Self {
        Self {
            alpha,
            ..Self::new()
        }
    }

    pub fn reset(&mut self) {
        self.cursor = 0;
        self.populated = 0;
        self.ema = None;
    }

    pub const fn is_settled(&self) -> bool {
        self.populated >= MEDIAN_WINDOW
    }

    pub fn push(&mut self, sample: RawCounts) -> f32 {
        self.window[self.cursor] = sample;
        self.cursor = (self.cursor + 1) % MEDIAN_WINDOW;
        self.populated = (self.populated + 1).min(MEDIAN_WINDOW);

        let median = self.median();
        let next = match self.ema {
            Some(prev) => prev + self.alpha * (median as f32 - prev),
            None => median as f32,
        };
        self.ema = Some(next);
        next
    }

    fn median(&self) -> RawCounts {
        let mut scratch = [0; MEDIAN_WINDOW];
        let len = self.populated;
        scratch[..len].copy_from_slice(&self.window[..len]);
        for i in 1..len {
            let mut j = i;
            while j > 0 && scratch[j - 1] > scratch[j] {
                scratch.swap(j - 1, j);
                j -= 1;
            }
        }
        scratch[len / 2]
    }
}

impl Default for Filter {
    fn default() -> Self {
        Self::new()
    }
}
