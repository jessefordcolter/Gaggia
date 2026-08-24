//! HX711 driver: 24-bit bridge ADC with a bit-banged two-wire readout.
#![no_std]

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async::digital::Wait;
use load_cell::{sign_extend_sample, LoadCellAdc, RawCounts, SAMPLE_BITS};

pub const CLOCK_HALF_PERIOD_NS: u32 = 1_000;
pub const POWER_DOWN_THRESHOLD_US: u32 = 60;
pub const POWER_DOWN_HOLD_US: u32 = POWER_DOWN_THRESHOLD_US * 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    AGain128,
    AGain64,
    BGain32,
}

impl Channel {
    #[inline]
    pub const fn trailing_pulses(self) -> u8 {
        match self {
            Self::AGain128 => 1,
            Self::BGain32 => 2,
            Self::AGain64 => 3,
        }
    }

    #[inline]
    pub const fn full_scale_uv(self) -> u32 {
        match self {
            Self::AGain128 => 20_000,
            Self::AGain64 => 40_000,
            Self::BGain32 => 80_000,
        }
    }
}

#[derive(Debug)]
pub enum Error<E> {
    Pin(E),
}

impl<E> From<E> for Error<E> {
    fn from(e: E) -> Self {
        Self::Pin(e)
    }
}

pub struct Hx711<DOUT, SCK, DLY> {
    dout: DOUT,
    sck: SCK,
    delay: DLY,
    channel: Channel,
}

impl<DOUT, SCK, DLY, E> Hx711<DOUT, SCK, DLY>
where
    DOUT: InputPin<Error = E> + Wait<Error = E>,
    SCK: OutputPin<Error = E>,
    DLY: DelayNs,
{
    pub fn new(dout: DOUT, sck: SCK, delay: DLY, channel: Channel) -> Self {
        Self {
            dout,
            sck,
            delay,
            channel,
        }
    }

    pub const fn channel(&self) -> Channel {
        self.channel
    }

    #[inline]
    fn pulse(&mut self) -> Result<bool, Error<E>> {
        self.sck.set_high()?;
        self.delay.delay_ns(CLOCK_HALF_PERIOD_NS);
        let bit = self.dout.is_high()?;
        self.sck.set_low()?;
        self.delay.delay_ns(CLOCK_HALF_PERIOD_NS);
        Ok(bit)
    }

    fn shift_in(&mut self) -> Result<RawCounts, Error<E>> {
        let mut value: u32 = 0;
        for _ in 0..SAMPLE_BITS {
            value = (value << 1) | u32::from(self.pulse()?);
        }
        for _ in 0..self.channel.trailing_pulses() {
            self.pulse()?;
        }
        Ok(sign_extend_sample(value))
    }
}

impl<DOUT, SCK, DLY, E> LoadCellAdc for Hx711<DOUT, SCK, DLY>
where
    DOUT: InputPin<Error = E> + Wait<Error = E>,
    SCK: OutputPin<Error = E>,
    DLY: DelayNs,
    E: core::fmt::Debug,
{
    type Error = Error<E>;
    const SETTLING_SAMPLES: usize = 2;

    async fn read_sample(&mut self) -> Result<RawCounts, Self::Error> {
        self.dout.wait_for_low().await?;
        self.shift_in()
    }

    async fn power_down(&mut self) -> Result<(), Self::Error> {
        self.sck.set_low()?;
        self.delay.delay_ns(CLOCK_HALF_PERIOD_NS);
        self.sck.set_high()?;
        self.delay.delay_us(POWER_DOWN_HOLD_US);
        Ok(())
    }

    async fn power_up(&mut self) -> Result<(), Self::Error> {
        self.sck.set_low()?;
        Ok(())
    }
}
