//! Buttons: debouncing, press-kind classification, and the two-button gesture.
//!
//! A press resolves to [`PressKind`] the instant its outcome is known — short
//! on release, long the moment the threshold elapses, without waiting for the
//! button to come back up. [`held_together`] backs the bootloader gesture.
use embassy_futures::select::{select, Either};
use embassy_nrf::gpio::Input;
use embassy_time::{Duration, Instant, Timer};

pub const DEBOUNCE: Duration = Duration::from_millis(20);
pub const LONG_PRESS: Duration = Duration::from_millis(1_200);

/// Total hold, from button-down, for the bootloader gesture.
pub const BOTH_HELD: Duration = Duration::from_millis(2_000);

/// Both buttons resolve their press kind before the combo is even considered,
/// so `LONG_PRESS` of the gesture has already elapsed by then — only the
/// remainder is polled. Derived rather than hard-coded so the two constants
/// can't drift apart.
const BOTH_HELD_REMAINDER: Duration =
    Duration::from_millis(BOTH_HELD.as_millis() - LONG_PRESS.as_millis());
/// Polling interval while confirming a two-button hold.
const HOLD_POLL: Duration = Duration::from_millis(20);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressKind {
    Short,
    Long,
}

pub struct DebouncedButton<'d> {
    pin: Input<'d>,
}

impl<'d> DebouncedButton<'d> {
    pub const fn new(pin: Input<'d>) -> Self {
        Self { pin }
    }

    pub async fn wait_for_press(&mut self) {
        loop {
            self.pin.wait_for_falling_edge().await;
            Timer::after(DEBOUNCE).await;
            if self.pin.is_low() {
                return;
            }
        }
    }

    /// Returns once the button is up and stays up. Checks the level before
    /// waiting on an edge: a button released while the caller was busy
    /// elsewhere has no rising edge left to deliver, and waiting for one would
    /// swallow the following press.
    pub async fn wait_for_release(&mut self) {
        loop {
            if self.pin.is_high() {
                Timer::after(DEBOUNCE).await;
                if self.pin.is_high() {
                    return;
                }
            }
            self.pin.wait_for_rising_edge().await;
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.pin.is_low()
    }

    /// Resolves the instant the outcome is known: `Short` as soon as the
    /// button is released before `LONG_PRESS` elapses, or `Long` the moment
    /// `LONG_PRESS` elapses — while the button may still be held down. The
    /// caller isn't kept waiting for a release that might not come for a
    /// while yet.
    pub async fn wait_for_press_kind(&mut self) -> PressKind {
        self.wait_for_press().await;
        match select(self.wait_for_release(), Timer::after(LONG_PRESS)).await {
            Either::First(()) => PressKind::Short,
            Either::Second(()) => PressKind::Long,
        }
    }
}

/// Waits out [`BOTH_HELD`] while both buttons stay down, returning as soon as
/// either is released. Polls rather than waiting on edges so that a release
/// during the window aborts promptly.
pub async fn held_together(a: &DebouncedButton<'_>, b: &DebouncedButton<'_>) -> bool {
    let deadline = Instant::now() + BOTH_HELD_REMAINDER;
    while Instant::now() < deadline {
        if !a.is_pressed() || !b.is_pressed() {
            return false;
        }
        Timer::after(HOLD_POLL).await;
    }
    a.is_pressed() && b.is_pressed()
}
