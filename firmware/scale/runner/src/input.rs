use embassy_futures::select::{select, Either};
use embassy_nrf::gpio::Input;
use embassy_time::{Duration, Timer};
use embedded_hal_async::digital::Wait;

pub const DEBOUNCE: Duration = Duration::from_millis(20);
pub const LONG_PRESS: Duration = Duration::from_millis(1_200);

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

    pub async fn wait_for_release(&mut self) {
        loop {
            self.pin.wait_for_rising_edge().await;
            Timer::after(DEBOUNCE).await;
            if self.pin.is_high() {
                return;
            }
        }
    }

    pub async fn wait_for_press_kind(&mut self) -> PressKind {
        self.wait_for_press().await;
        match select(self.wait_for_release(), Timer::after(LONG_PRESS)).await {
            Either::First(()) => PressKind::Short,
            Either::Second(()) => {
                self.wait_for_release().await;
                PressKind::Long
            }
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.pin.is_low()
    }
}
