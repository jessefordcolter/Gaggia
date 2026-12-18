//! Canonical units (`ROADMAP.md` §4.1, D-077 units and hardware boundaries).
//!
//! One type per quantity, so mixing quantities is a compile error:
//!
//! | Quantity | Reading | Difference |
//! |---|---|---|
//! | Temperature, °C | [`Celsius`] | [`CelsiusDelta`] |
//! | Pressure, bar (gauge) | [`Bar`] | [`BarDelta`] |
//! | Volume, mL | [`Millilitres`] | (same type) |
//! | Flow, mL/s | [`MlPerSec`] | (same type) |
//! | Mass, g | [`Grams`] | (same type) |
//! | Pump speed, rpm | [`Rpm`] | (same type) |
//! | Time, ms | [`Instant`] (since boot) | [`Millis`] |
//!
//! # Rules
//!
//! - **Readings and differences are separate types** where the scale has an
//!   arbitrary zero (°C, gauge bar, time since boot). Two readings subtract
//!   to a difference; a reading plus or minus a difference is a reading; two
//!   readings never add and a reading is never scaled. L-07 (165 °C) is a
//!   reading and L-11's 10 °C rise is a difference, so comparing one with the
//!   other does not compile. Volume, flow and mass have a true zero and add
//!   and scale freely.
//! - **No constructor takes raw sensor counts.** Raw → physical happens in
//!   exactly one pure function in each sensor's crate (D-077 units and hardware boundaries). Values here
//!   are built from physical numbers, and those functions guarantee they are
//!   finite (they compute from integer counts).
//! - **Gauge only.** Absolute pressure exists only inside the saturation
//!   function, which returns gauge [`Bar`] (D-077 units and hardware boundaries).
//! - Physical values are `f32` (the STM32F411 has an FPU and the controllers
//!   are floating point). Time is `u64` milliseconds: it wraps after about
//!   584 million years, where a `u32` would wrap after 49.7 days in Standby.
//!
//! Units are added here only when code first uses them (§4.1).
//!
//! # What compiles
//!
//! ```
//! use units::{Bar, BarDelta, Celsius, CelsiusDelta, Grams, Instant, Millilitres, Millis, MlPerSec};
//! let rise: CelsiusDelta = Celsius::new(95.0) - Celsius::new(93.0);
//! let target: Bar = Bar::new(5.0) + BarDelta::new(1.0);
//! let elapsed: Millis = Instant::from_millis(30) - Instant::from_millis(10);
//! let pumped: Millilitres = MlPerSec::new(2.0) * elapsed;
//! let dose: Grams = Grams::new(18.0) * 2.0;
//! # let _ = (rise, target, pumped, dose);
//! ```
//!
//! # What does not
//!
//! Two readings never add:
//!
//! ```compile_fail
//! use units::Celsius;
//! let _ = Celsius::new(93.0) + Celsius::new(95.0);
//! ```
//!
//! A reading is never scaled:
//!
//! ```compile_fail
//! use units::Celsius;
//! let _ = Celsius::new(50.0) * 2.0;
//! ```
//!
//! A rise is not a temperature:
//!
//! ```compile_fail
//! use units::{Celsius, CelsiusDelta};
//! let _ = Celsius::new(150.0) > CelsiusDelta::new(2.0);
//! ```
//!
//! Gauge readings never add either:
//!
//! ```compile_fail
//! use units::Bar;
//! let _ = Bar::new(9.0) + Bar::new(1.0);
//! ```
//!
//! Different quantities never mix:
//!
//! ```compile_fail
//! use units::{Grams, Millilitres};
//! let _ = Millilitres::new(36.0) + Grams::new(36.0);
//! ```
//!
//! Time since boot is not a duration:
//!
//! ```compile_fail
//! use units::{Instant, Millis};
//! let _: Millis = Instant::from_millis(5);
//! ```
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod quantity;
mod time;

pub use quantity::{
    Bar, BarDelta, Celsius, CelsiusDelta, Grams, JoulesPerKelvin, Millilitres, MlPerSec, Rpm,
    Watts, WattsPerKelvin,
};
pub use time::{Instant, Millis};
