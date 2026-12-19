//! Heating (P1.8): one [`Heat`] picks the heat for every state, so the
//! firmware and the simulator share the logic.
//!
//! - **Steam states:** the steam controller ([`crate::steam`]).
//! - **Every other state:** the brew temperature controller
//!   ([`crate::temperature`]).
//!
//! Both run in every step and the state picks one. So neither ever sees a gap
//! in time, and the brew controller's anti-windup holds its integral while
//! the boiler is at steam temperature.
//!
//! It also checks that the boiler TC follows the heat ([`check`], L-09).
//!
//! The state machine still decides whether heat is allowed and the supervisor
//! gates it: what comes from here is only a wish.

use proto::{FaultCode, MachineState};
use units::{Bar, Celsius, Grams, Instant, MlPerSec};

use crate::safety::FaultSet;
use crate::steam::{self, SteamUsed};
use crate::temperature::{self, BrewBand, BrewTemp};

mod check;
mod energy;
#[cfg(test)]
mod tests;

pub use energy::BoilerEnergy;

use check::HeatingCheck;

/// Parameters of everything that heats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    /// Brew temperature controller.
    pub brew: temperature::Params,
    /// Steam-used estimate and heating check.
    pub energy: BoilerEnergy,
}

/// What heating reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// [`crate::machine::Machine::state`].
    pub state: MachineState,
    /// Brew setpoint at the puck.
    pub setpoint: Celsius,
    /// Steam pressure target (L-05).
    pub steam_target: Bar,
    /// Boiler TC; `None` when invalid.
    pub boiler_tc: Option<Celsius>,
    /// Boiler-side pressure; `None` when invalid.
    pub pressure: Option<Bar>,
    /// Water pumped into the boiler now.
    pub flow: MlPerSec,
    /// Its temperature (the reservoir).
    pub inlet: Celsius,
    /// The supervisor's latest command had the heater on.
    pub heated: bool,
    /// The boiler is full ([`crate::fill::Fill::Full`]).
    pub full: bool,
    /// [`crate::machine::Machine::filling`].
    pub filling: bool,
}

/// One step's result. The first four go into [`crate::machine::Inputs`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    /// Heat wanted.
    pub heater: bool,
    /// Brew temperature against its band.
    pub brew_temp: BrewTemp,
    /// Steam is ready.
    pub steam_ready: bool,
    /// Trapped water or air (L-17).
    pub trapped_water: bool,
    /// Steam used since the boiler was last full (D-091 no automatic water
    /// injection in v1).
    pub steam_used: Grams,
    /// Suggest a refill.
    pub refill_hint: bool,
    /// F02 (TC implausible) while L-09 finds it, for
    /// [`crate::machine::Inputs::reported`].
    pub reported: FaultSet,
}

/// Runs the heating. One per machine; step it every control step.
#[derive(Debug, Clone)]
pub struct Heat {
    brew: temperature::Controller,
    band: BrewBand,
    steam: steam::Controller,
    used: SteamUsed,
    check: HeatingCheck,
}

impl Heat {
    /// No history; the boiler counts as full.
    pub const fn new() -> Self {
        Self {
            brew: temperature::Controller::new(),
            band: BrewBand::new(),
            steam: steam::Controller::new(),
            used: SteamUsed::new(),
            check: HeatingCheck::new(),
        }
    }

    /// One control step.
    pub fn step(&mut self, now: Instant, p: &Params, i: &Inputs) -> Output {
        let steaming = matches!(i.state, MachineState::SteamHeat | MachineState::Steaming);
        let brew_heat = self.brew.step(
            now,
            &p.brew,
            &temperature::Inputs {
                setpoint: i.setpoint,
                boiler_tc: i.boiler_tc,
                flow: i.flow,
                inlet: i.inlet,
            },
        );
        let steam = self.steam.step(
            now,
            &steam::Inputs {
                target: i.steam_target,
                boiler_tc: i.boiler_tc,
                pressure: i.pressure,
            },
        );
        self.used.step(
            now,
            &p.energy,
            &steam::UsedInputs {
                steaming,
                full: i.full,
                heated: i.heated,
                boiler_tc: i.boiler_tc,
                // A fill counts only once it's proven full: with an empty tank
                // the pump turns and moves nothing.
                flow: if i.filling {
                    MlPerSec::new(0.0)
                } else {
                    i.flow
                },
            },
        );
        let mut reported = FaultSet::EMPTY;
        if self.check.step(
            now,
            &p.energy,
            &check::Inputs {
                boiler_tc: i.boiler_tc,
                heated: i.heated,
                flow: i.flow,
                inlet: i.inlet,
                excused: i.filling || (steaming && check::steam_explains(i.boiler_tc, i.pressure)),
            },
        ) {
            reported.insert(FaultCode::TcImplausible);
        }
        let target = p.brew.puck_offset.boiler_target(i.setpoint);
        if i.filling {
            self.band.filling(target, i.boiler_tc);
        }
        Output {
            heater: if steaming { steam.heater } else { brew_heat },
            brew_temp: self.band.step(now, target, i.boiler_tc),
            steam_ready: steam.ready,
            trapped_water: steam.trapped_water,
            steam_used: self.used.used(),
            refill_hint: self.used.refill_hint(),
            reported,
        }
    }
}

impl Default for Heat {
    fn default() -> Self {
        Self::new()
    }
}
