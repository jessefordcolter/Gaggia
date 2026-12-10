//! Hardware-agnostic contract for a bridge-input ADC driving a load cell.
#![no_std]
// The lint warns that `async fn` in a trait can't carry a `Send` bound. That
// only matters for work-stealing executors; Embassy's is single-core and
// single-threaded, and these futures never cross threads.
#![allow(async_fn_in_trait)]

pub type RawCounts = i32;
pub const SAMPLE_BITS: u32 = 24;

#[inline]
pub const fn sign_extend_sample(value: u32) -> RawCounts {
    const SHIFT: u32 = i32::BITS - SAMPLE_BITS;
    ((value << SHIFT) as i32) >> SHIFT
}

/// The seam that keeps `runner` from depending on any particular ADC —
/// swapping the HX711 for something else means implementing this and nothing
/// more.
pub trait LoadCellAdc {
    type Error: core::fmt::Debug;
    async fn read_sample(&mut self) -> Result<RawCounts, Self::Error>;
    /// Unused until the sleep path cuts power to the cell; see the technical
    /// reference's planned-hardware section.
    async fn power_down(&mut self) -> Result<(), Self::Error>;
    async fn power_up(&mut self) -> Result<(), Self::Error>;
    /// Samples to discard after power-up before readings are trustworthy.
    const SETTLING_SAMPLES: usize;
}
