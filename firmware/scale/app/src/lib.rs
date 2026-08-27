#![no_std]

pub mod calibration;
pub mod estimator;
pub mod flow;
pub mod statistics;
pub mod timer;
pub mod ui;

use load_cell::RawCounts;

/// Display redraw rate. Deliberately decoupled from the ADC's sample rate:
/// the panel is redrawn on this tick alone, not per reading.
pub const UI_REFRESH_HZ: u32 = 20;

/// 1σ uncertainty at or below which the second decimal place is meaningful.
/// Showing hundredths while the estimate is looser than this would present
/// noise as though it were signal.
pub const TRUSTED_UNCERTAINTY_G: f32 = 0.005;

#[derive(Debug, Clone, Copy, Default)]
pub struct Reading {
    pub raw: RawCounts,
    pub grams: f32,
    /// Pour rate in grams per second; positive while weight is being added.
    pub flow_g_s: f32,
    /// Whether the estimate is confident enough to justify two decimals.
    pub precise: bool,
    /// False while a tare/calibration capture is running, during which the
    /// live value is stale — the ADC is busy filling a capture batch rather
    /// than publishing live samples.
    pub settled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    TareShort,
    TareLong,
    TimerPress,
    TimerLong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Normal,
    Calibration,
}
