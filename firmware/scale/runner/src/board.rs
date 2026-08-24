#![allow(dead_code)]
use embassy_nrf::peripherals;

pub type LoadCellData = peripherals::P0_17;
pub type LoadCellClock = peripherals::P0_20;
pub type I2cSda = peripherals::P0_22;
pub type I2cScl = peripherals::P0_24;
pub type ButtonTare = peripherals::P1_00;
pub type ButtonTimer = peripherals::P0_11;
pub type PowerSwitch = peripherals::P1_04;
pub type I2cInstance = peripherals::TWISPI0;

pub const OLED_I2C_ADDRESS: u8 = 0x3C;
