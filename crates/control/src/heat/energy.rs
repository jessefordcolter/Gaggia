//! The boiler's energy balance: one set of measured values, used by the
//! steam-used estimate and the heating check.

use units::{Celsius, JoulesPerKelvin, Watts, WattsPerKelvin};

/// Parameters of the energy balance. No default: each is measured
/// (`docs/machine/control-design.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoilerEnergy {
    /// Heater power while on (P3.3).
    pub heater_power: Watts,
    /// Boiler, water and element together (P3.4).
    pub heat_capacity: JoulesPerKelvin,
    /// Steady heat loss per °C above the room (P3.4).
    pub loss: WattsPerKelvin,
    /// Room temperature.
    pub room: Celsius,
}

impl BoilerEnergy {
    /// Heater power less the loss to the room, W, with the boiler at `t` °C.
    pub(crate) fn net_power(&self, heated: bool, t: f32) -> f32 {
        let heater = if heated { self.heater_power.get() } else { 0.0 };
        heater - self.loss.get() * (t - self.room.get())
    }
}
