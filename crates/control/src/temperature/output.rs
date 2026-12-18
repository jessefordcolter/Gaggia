//! Time-proportional SSR output (P1.5): a duty becomes a number of mains
//! half-cycles on, at the start of each window.
//!
//! The ZGT-40DA is a zero-cross SSR, so it switches only at a zero crossing
//! and the smallest real step of heat is one half-cycle. Quantizing the
//! duty to half-cycles here means the commanded on-time is the on-time the
//! heater actually gets.

use units::{Instant, Millis};

/// Window length: P1.5 (temperature controller) specifies 1 s.
pub const WINDOW: Millis = Millis::from_millis(1_000);

/// Mains half-cycles in one window: 60 Hz mains (the machine is 120 V /
/// 60 Hz, `ROADMAP.md` header) × 2 × 1 s, as P1.5 specifies.
pub const HALF_CYCLES: u64 = 120;

/// Turns a duty into heater on/off over 1 s windows.
#[derive(Debug, Clone, Default)]
pub struct TimeProportional {
    /// The current window: when it started and how many half-cycles are on.
    window: Option<(Instant, u64)>,
}

impl TimeProportional {
    /// No window yet; the first call starts one.
    pub const fn new() -> Self {
        Self { window: None }
    }

    /// Whether the heater should be on at `now`. `duty` (0 to 1) is asked
    /// for only when a window starts, so each window's on-time is one block
    /// at its start, and a duty change waits for the next window.
    pub fn heater_on(&mut self, now: Instant, duty: impl FnOnce() -> f32) -> bool {
        let (start, on) = match self.window {
            Some((start, on)) if now - start < WINDOW => (start, on),
            _ => {
                let window = (now, half_cycles(duty()));
                self.window = Some(window);
                window
            }
        };
        // On while elapsed < on × (WINDOW ÷ HALF_CYCLES); multiplied out to
        // stay in integers (a half-cycle is 8⅓ ms).
        (now - start).as_millis() * HALF_CYCLES < on * WINDOW.as_millis()
    }
}

/// Half-cycles on for `duty`, rounded to the nearest. After the clamp the
/// value is in 0..=120, so adding ½ and truncating rounds it (`f32::round`
/// needs `std`). A float-to-integer `as` saturates and maps NaN to 0, so no
/// overflow is possible.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "truncation rounds, and the value is in 0..=120"
)]
fn half_cycles(duty: f32) -> u64 {
    (duty.clamp(0.0, 1.0) * HALF_CYCLES as f32 + 0.5) as u64
}
