//! Closed-loop simulation (P1.11 sim scenarios): the real state machine and safety
//! supervisor from `crates/control` running the boiler model from
//! `crates/model`, one 10 ms control step at a time.
//!
//! Each step does what the firmware runner will do (P2.3 machine firmware runner):
//!
//! ```text
//! model → readings → state machine → permit ─┐
//!                     stand-in demand ───────┼→ supervisor → command → model
//! ```
//!
//! # Stand-ins
//!
//! The temperature controller (P1.5), pressure/flow controller (P1.6 pressure / flow controller),
//! profile engine (P1.7) and hydraulics model (P1.10 plant model, second half) do not
//! exist yet. Until they do, [`standin`] supplies the simplest behaviour
//! that exercises the chain: an on/off thermostat, a fixed shot flow and a
//! fixed brewing pressure. Scenarios therefore check the state flow and the
//! safety chain, not control quality: the go/no-go targets (warm-up
//! overshoot, puck stability, pressure tracking) join when the real
//! controllers replace the stand-ins. Each stand-in is listed in
//! `docs/machine/decisions-queue.md` (S-entries).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use control::safety::{self, Command, FaultSet, Readings, Supervisor};
use control::state::{self, StateMachine};
use control::temperature::BrewBand;
use model::boiler::{Boiler, Drive, Params};
use proto::MachineState;
use units::{Celsius, Instant, JoulesPerKelvin, Millis, Rpm, Watts, WattsPerKelvin};

pub mod standin;

/// The control loop period the firmware will run (P2.3 machine firmware runner).
pub const PERIOD: Millis = Millis::from_millis(10);

/// Room and reservoir temperature for every scenario.
pub const ROOM: Celsius = Celsius::new(20.0);

/// A boiler parameter set **for exercising the chain only**, not the
/// machine's: no value is measured (hard rule 5; the P3.2 stock logging fit replaces it,
/// `docs/machine/control-design.md`). Sized like a small espresso boiler so
/// warm-up takes minutes, not hours or milliseconds.
pub const PLACEHOLDER_BOILER: Params = Params {
    element: JoulesPerKelvin::new(150.0),
    boiler: JoulesPerKelvin::new(800.0),
    group: JoulesPerKelvin::new(900.0),
    element_to_boiler: WattsPerKelvin::new(40.0),
    boiler_to_group: WattsPerKelvin::new(1.5),
    boiler_to_ambient: WattsPerKelvin::new(0.5),
    group_to_ambient: WattsPerKelvin::new(1.0),
    boiler_tc_lag: Millis::from_millis(3_000),
    bead_tc_lag: Millis::from_millis(10_000),
};

/// What one step produced, for the scenario to check.
#[derive(Debug, Clone, Copy)]
pub struct Record {
    /// Time of the step.
    pub t: Instant,
    /// State after the step.
    pub state: MachineState,
    /// What the supervisor commanded.
    pub command: Command,
    /// Faults latched after the step.
    pub latched: FaultSet,
    /// The boiler TC reading the step used.
    pub boiler_tc: Celsius,
}

/// The rockers, set by the scenario.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rockers {
    /// Brew rocker on.
    pub brew: bool,
    /// Steam rocker on.
    pub steam: bool,
}

/// One simulated machine.
pub struct Sim {
    now: Instant,
    machine: StateMachine,
    supervisor: Supervisor,
    band: BrewBand,
    boiler: Boiler,
    params: Params,
    /// The command applied since the previous step.
    command: Command,
    /// Set by the scenario.
    pub rockers: Rockers,
}

impl Sim {
    /// A cold machine at room temperature, just powered on.
    pub fn cold(params: Params) -> Self {
        let now = Instant::from_millis(0);
        Self {
            now,
            machine: StateMachine::new(now),
            supervisor: Supervisor::new(),
            band: BrewBand::new(),
            boiler: Boiler::at(ROOM),
            params,
            command: Command::SAFE,
            rockers: Rockers::default(),
        }
    }

    /// One control step, then the plant runs for one period under the new
    /// command.
    pub fn step(&mut self) -> Record {
        let boiler_tc = self.boiler.boiler_tc();
        let pumping = self.command.pump() > Rpm::new(0.0);
        let pressure = standin::pressure(pumping);

        let inputs = state::Inputs {
            brew_rocker: self.rockers.brew,
            steam_rocker: self.rockers.steam,
            boiler: Some(boiler_tc),
            pressure_valid: true,
            faulted: !self.supervisor.latched().is_empty(),
            brew_temp: self.band.step(self.now, standin::SETPOINT, Some(boiler_tc)),
            steam_ready: false,
            trapped_water: false,
            shot_done: false,
            no_puck: false,
            request: None,
        };
        let out = self.machine.step(self.now, &inputs);
        let step = self.supervisor.step(
            self.now,
            &safety::Inputs {
                readings: Readings {
                    boiler: Some(boiler_tc),
                    pressure: Some(pressure),
                    // The stand-in pump never stalls: an edge every step it runs.
                    last_tacho_edge: pumping.then_some(self.now),
                },
                permit: out.permit,
                demand: standin::demand(boiler_tc),
                brew_rocker: self.rockers.brew,
                reported: out.reported,
            },
        );
        self.command = step.command;

        self.boiler.step(
            &self.params,
            PERIOD,
            &Drive {
                heater: if self.command.heater() {
                    standin::HEATER_POWER
                } else {
                    Watts::new(0.0)
                },
                flow: standin::flow(self.command),
                inlet: ROOM,
                ambient: ROOM,
            },
        );

        let record = Record {
            t: self.now,
            state: self.machine.state().kind(),
            command: self.command,
            latched: self.supervisor.latched(),
            boiler_tc,
        };
        self.now = self.now + PERIOD;
        record
    }

    /// Steps for `duration`, returning every record.
    pub fn run(&mut self, duration: Millis) -> Vec<Record> {
        let steps = duration.as_millis() / PERIOD.as_millis();
        (0..steps).map(|_| self.step()).collect()
    }

    /// Steps until `done` holds for a record, at most `limit`. Returns the
    /// records up to and including that one, or `None` if it never held.
    pub fn run_until(
        &mut self,
        limit: Millis,
        done: impl Fn(&Record) -> bool,
    ) -> Option<Vec<Record>> {
        let steps = limit.as_millis() / PERIOD.as_millis();
        let mut records = Vec::new();
        for _ in 0..steps {
            let record = self.step();
            records.push(record);
            if done(&record) {
                return Some(records);
            }
        }
        None
    }
}

#[cfg(test)]
mod scenarios;
