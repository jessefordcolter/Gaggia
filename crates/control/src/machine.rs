//! The whole machine in one step (P1.13): state machine, then supervisor.
//!
//! [`Machine::step`] is the only way to run either of them. The state
//! machine's permit goes straight to the supervisor inside this crate, so the
//! firmware and the simulator can ask for outputs ([`Demand`]) but can't
//! permit them:
//!
//! ```compile_fail
//! use control::safety::Permit;
//! let _ = Permit { heat: true, flow: true, solenoid: true };
//! ```
//!
//! ```compile_fail
//! let _ = control::safety::Supervisor::new();
//! ```

use proto::{Event, MachineState, Outcome};
use units::Instant;

use crate::fill::Fill;
use crate::safety::{self, Command, Demand, FaultSet, Readings, Supervisor};
use crate::state::{self, Leds, Prepare, Remote, State, StateMachine};
use crate::temperature::BrewTemp;

/// Everything the machine reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// Sensor readings.
    pub readings: Readings,
    /// Brew rocker on (debounced, P2.2 drivers with mock tests).
    pub brew_rocker: bool,
    /// Steam rocker on (debounced, P2.2 drivers with mock tests).
    pub steam_rocker: bool,
    /// What the controllers want, decided from [`Machine::state`]. The
    /// supervisor gates it.
    pub demand: Demand,
    /// Fault conditions present now, found by the detectors (P1.9 estimators
    /// / detectors) and the runner (P2.3 machine firmware runner).
    pub reported: FaultSet,
    /// Brew temperature against its band ([`crate::temperature::BrewBand`]).
    pub brew_temp: BrewTemp,
    /// How full the boiler is ([`crate::fill::FillTracker`]).
    pub fill: Fill,
    /// Steam is ready ([`crate::steam::SteamReady`]).
    pub steam_ready: bool,
    /// The boiler is hot enough for steam but full of water or air (L-17
    /// trapped water).
    pub trapped_water: bool,
    /// The profile's target is reached (P1.7 profile engine).
    pub shot_done: bool,
    /// Water has run without building pressure, so there is no puck (P1.7
    /// profile engine, D-089 flushing).
    pub no_puck: bool,
    /// A flush has reached L-26 (flush volume).
    pub flush_done: bool,
    /// A link request this step, if any.
    pub request: Option<Remote>,
}

/// The result of one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    /// Apply to the actuators.
    pub command: Command,
    /// Show on the status LEDs.
    pub leds: Leds,
    /// Faults that latched in this step (for events and the log).
    pub newly_latched: FaultSet,
    /// Something to log or send.
    pub event: Option<Event>,
    /// The answer to `inputs.request`.
    pub reply: Option<Outcome>,
}

/// The state machine and the safety supervisor, wired together. One per
/// machine; call [`Machine::step`] every control step.
#[derive(Debug, Clone)]
pub struct Machine {
    state: StateMachine,
    supervisor: Supervisor,
}

impl Machine {
    /// Power on or reset: SelfTest, no fault latched, every output off.
    pub const fn new(now: Instant) -> Self {
        Self {
            state: StateMachine::new(now),
            supervisor: Supervisor::new(),
        }
    }

    /// The current state.
    pub const fn state(&self) -> MachineState {
        self.state.state().kind()
    }

    /// The pump may run to fill the sealed boiler (D-103).
    pub const fn filling(&self) -> bool {
        matches!(
            self.state.state(),
            State::Adjusting(Prepare::Filling | Prepare::ToppingUp)
        )
    }

    /// The faults latched now.
    pub const fn latched(&self) -> FaultSet {
        self.supervisor.latched()
    }

    /// One control step. `now` must not go backwards; if it does, time
    /// windows stop advancing until it catches up.
    ///
    /// The state machine sees a fault one step after it latched. That costs
    /// nothing: the supervisor cuts the outputs in the step the fault
    /// latches, whatever the permit says.
    pub fn step(&mut self, now: Instant, inputs: &Inputs) -> Output {
        let state_inputs = state::Inputs {
            brew_rocker: inputs.brew_rocker,
            steam_rocker: inputs.steam_rocker,
            boiler: inputs.readings.boiler,
            pressure_valid: matches!(inputs.readings.pressure, Some(p) if p.get().is_finite()),
            faulted: !self.supervisor.latched().is_empty(),
            brew_temp: inputs.brew_temp,
            fill: inputs.fill,
            steam_ready: inputs.steam_ready,
            trapped_water: inputs.trapped_water,
            shot_done: inputs.shot_done,
            no_puck: inputs.no_puck,
            flush_done: inputs.flush_done,
            request: inputs.request,
        };
        let allowed = self.state.step(now, &state_inputs);
        let step = self.supervisor.step(
            now,
            &safety::Inputs {
                readings: inputs.readings,
                permit: allowed.permit,
                demand: inputs.demand,
                brew_rocker: inputs.brew_rocker,
                reported: inputs.reported.union(allowed.reported),
            },
        );
        Output {
            command: step.command,
            leds: self
                .state
                .leds(now, &state_inputs, self.supervisor.shown_fault()),
            newly_latched: step.newly_latched,
            event: allowed.event,
            reply: allowed.reply,
        }
    }
}

#[cfg(test)]
mod tests;
