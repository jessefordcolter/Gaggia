//! Hardware-agnostic contract for a bridge-input ADC driving a load cell.
#![no_std]
// The lint warns that `async fn` in a trait can't carry a `Send` bound. That
// only matters for work-stealing executors; Embassy's is single-core and
// single-threaded, and these futures never cross threads.
#![allow(async_fn_in_trait)]

pub type RawCounts = i32;
pub const SAMPLE_BITS: u32 = 24;
pub const SAMPLE_FULL_SCALE: RawCounts = (1 << (SAMPLE_BITS - 1)) - 1;

#[inline]
pub const fn sign_extend_sample(value: u32) -> RawCounts {
    const SHIFT: u32 = i32::BITS - SAMPLE_BITS;
    ((value << SHIFT) as i32) >> SHIFT
}

pub trait LoadCellAdc {
    type Error: core::fmt::Debug;
    async fn read_sample(&mut self) -> Result<RawCounts, Self::Error>;
    async fn power_down(&mut self) -> Result<(), Self::Error>;
    async fn power_up(&mut self) -> Result<(), Self::Error>;
    const SETTLING_SAMPLES: usize;
}