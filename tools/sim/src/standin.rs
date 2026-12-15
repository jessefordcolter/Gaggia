//! Stand-ins for the controllers and the hydraulics model that don't exist
//! yet (see the crate docs). Each is the simplest thing that drives the
//! chain, and each is replaced by its real phase: none is tuned, and no
//! scenario checks control quality against them.

use control::safety::{Command, Demand};
use control::state::BrewTemp;
use units::{Bar, Celsius, CelsiusDelta, MlPerSec, Rpm, Watts};

/// Brew setpoint at the boiler TC. Replaced by the P1.5 (temperature controller) setpoint, which is
/// at the puck (D-035 brew temperature at the puck).
const SETPOINT: Celsius = Celsius::new(93.0);

/// Half-width of the brew band. Replaced by P1.5's band.
const BAND: CelsiusDelta = CelsiusDelta::new(1.0);

/// Heater output when on. Not measured (P3.3 internal temperature map measures it): a round value
/// below the 1350 W machine nameplate, which includes the pump.
pub const HEATER_POWER: Watts = Watts::new(1_000.0);

/// Pump speed asked for during a shot. Replaced by P1.6 (pressure / flow controller).
const SHOT_SPEED: Rpm = Rpm::new(2_000.0);

/// Pressure the profile allows during a shot. Replaced by P1.7 (profile engine).
const SHOT_PRESSURE: Bar = Bar::new(9.0);

/// Flow through the puck while the pump runs with the solenoid open.
/// Replaced by the hydraulics model (P1.10 plant model).
const SHOT_FLOW: MlPerSec = MlPerSec::new(2.0);

/// Where the boiler TC stands against the stand-in band.
pub fn brew_temp(boiler_tc: Celsius) -> BrewTemp {
    if boiler_tc < SETPOINT - BAND {
        BrewTemp::Below
    } else if boiler_tc > SETPOINT + BAND {
        BrewTemp::Above
    } else {
        BrewTemp::InBand
    }
}

/// On/off thermostat at the setpoint, plus a fixed shot demand. The
/// supervisor gates all of it by the state's permit.
pub fn demand(boiler_tc: Celsius) -> Demand {
    Demand {
        heater: boiler_tc < SETPOINT,
        pump: SHOT_SPEED,
        pressure_limit: SHOT_PRESSURE,
        solenoid: true,
    }
}

/// Boiler pressure: the shot pressure while the pump runs, else 0.
pub fn pressure(pumping: bool) -> Bar {
    if pumping {
        SHOT_PRESSURE
    } else {
        Bar::new(0.0)
    }
}

/// Water through the boiler under this command.
pub fn flow(command: Command) -> MlPerSec {
    if command.pump() > Rpm::new(0.0) && command.solenoid() {
        SHOT_FLOW
    } else {
        MlPerSec::new(0.0)
    }
}
