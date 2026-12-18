//! Plant models for simulation (P1.10, D-078 plant model is no_std): what the control code is
//! tested against before it meets the machine.
//!
//! `no_std` and hardware-free, like `crates/control`; time is passed in.
//! Only host tests, `tools/sim` and the `sim` firmware build use it (§3.5).
//!
//! - [`boiler`]: lumped boiler thermal model.
//! - [`hydraulics`]: pump, valves, puck and boiler pressure.
//! - [`saturation`]: the pressure at which water boils.
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod boiler;
pub mod hydraulics;
pub mod saturation;
