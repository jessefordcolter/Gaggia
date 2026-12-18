//! Stand-ins for the controllers and the hydraulics model that don't exist
//! yet (see the crate docs). Each is the simplest thing that drives the
//! chain, and each is replaced by its real phase: none is tuned, and no
//! scenario checks control quality against them.

use control::safety::{Command, Demand};
use units::{Bar, MlPerSec, Rpm};

/// Pump speed asked for during a shot. Replaced by P1.6 (pressure / flow controller).
const SHOT_SPEED: Rpm = Rpm::new(2_000.0);

/// Pressure the profile allows during a shot. Replaced by P1.7 (profile engine).
const SHOT_PRESSURE: Bar = Bar::new(9.0);

/// Flow through the puck while the pump runs with the solenoid open.
/// Replaced by the hydraulics model (P1.10 plant model).
const SHOT_FLOW: MlPerSec = MlPerSec::new(2.0);

/// The temperature controller's heater demand plus a fixed shot demand. The
/// supervisor gates all of it by the state's permit.
pub fn demand(heater: bool) -> Demand {
    Demand {
        heater,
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
