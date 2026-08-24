#![no_std]

pub mod calibration;
pub mod filter;
pub mod timer;
pub mod ui;

use load_cell::RawCounts;

pub const CELL_CAPACITY_G: f32 = 1000.0;
pub const SAMPLE_RATE_HZ: u32 = 10;
pub const UI_REFRESH_HZ: u32 = 20;

#[derive(Debug, Clone, Copy, Default)]
pub struct Reading {
    pub raw: RawCounts,
    pub filtered: RawCounts,
    pub grams: f32,
    pub settled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    TareShort,
    TareLong,
    TimerPress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Normal,
    Calibration,
}
