//! Safety supervisor (P1.3): fault latching and the output gate.
//!
//! Enforces `ROADMAP.md` §5.1 invariants 1–3, 5 and 6 and the §5.2 limits in
//! [`crate::limits`]. Invariant 4 (reset leaves everything off) is the
//! firmware's: hardware pull-downs, the IWDG, and [`Command::SAFE`] applied
//! before the first step.
//!
//! # How it is used
//!
//! Every control step ends with [`Supervisor::step`]. It takes what the
//! controllers want ([`Demand`]), what the state allows ([`Permit`]), the
//! sensor readings and the brew rocker, and returns the [`Command`] the
//! firmware applies to the actuators.
//!
//! # Why nothing can get around it
//!
//! - [`Command`]'s fields are private, so only [`Supervisor::step`] can
//!   build one. Code elsewhere, and any request from the ESP32-C3 (invariant
//!   5), can only change the demand, never the command:
//!
//! ```compile_fail
//! use control::safety::Command;
//! let _ = Command { heater: true, pump: units::Rpm::new(2_800.0), solenoid: true };
//! ```
//!
//! - There is no function that clears a fault. Clearing happens inside
//!   `step`, only on the local brew rocker (invariant 6, D-083 safety supervisor rules).
//!
//! # Deadlines
//!
//! Conditions are checked before the gate in the same step, so a fault cuts
//! the heater and the pump in the step that latches it. Time windows (L-02 over-pressure fault,
//! L-14 (pump stall), L-25 (pressure reading invalid)) are measured from `now`, not counted in steps, so they hold
//! whatever the loop period is. The solenoid releases L-20 (solenoid release delay) after a fault.

use core::cmp::Ordering;

use proto::FaultCode;
use units::{Bar, Celsius, Instant, Rpm};

use crate::limits::{
    BOILER_TEMPERATURE_CAP, BREW_PRESSURE_CEILING, CLEAR_HOLD, OVER_PRESSURE, OVER_PRESSURE_HOLD,
    OVER_TEMPERATURE, PLAUSIBLE_BOILER_MIN, PRESSURE_INVALID_HOLD, PUMP_SPEED_CAP,
    SOLENOID_RELEASE_DELAY, STALL_MIN_COMMAND, STALL_NO_EDGE, STUCK_SSR_RISE, STUCK_SSR_WINDOW,
};

mod faults;
#[cfg(test)]
mod tests;

pub use faults::FaultSet;

const PUMP_STOPPED: Rpm = Rpm::new(0.0);

/// What the current state allows (§3.6 table). The state machine (P1.4)
/// supplies it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Permit {
    /// The state allows the heater on.
    pub heat: bool,
    /// The state allows the pump to run.
    pub flow: bool,
    /// The state allows the solenoid energized.
    pub solenoid: bool,
}

/// What the controllers ask for this step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Demand {
    /// Heater SSR on for this step (the time-proportional window, P1.5 temperature controller).
    pub heater: bool,
    /// Pump speed.
    pub pump: Rpm,
    /// The highest pressure the active phase targets or allows. The pump
    /// may run only while it is at or below L-01 (invariant 2).
    pub pressure_limit: Bar,
    /// Solenoid energized.
    pub solenoid: bool,
}

/// Sensor readings this step, in canonical units. `None` is an invalid
/// reading; so is a non-finite value (NaN or infinity), which the supervisor
/// treats exactly like `None`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readings {
    /// Boiler TC; `None` when the MAX6675 reports it open (L-10 boiler TC open).
    pub boiler: Option<Celsius>,
    /// Boiler-side pressure; `None` on a read error or a signal outside the
    /// XDB401's 0.5–4.5 V band (L-25 pressure reading invalid).
    pub pressure: Option<Bar>,
    /// Time of the latest FG304 tacho edge; `None` if none since boot.
    pub last_tacho_edge: Option<Instant>,
}

/// Everything the supervisor reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// Sensor readings.
    pub readings: Readings,
    /// What the state allows.
    pub permit: Permit,
    /// What the controllers want.
    pub demand: Demand,
    /// Brew rocker on.
    pub brew_rocker: bool,
    /// Fault conditions present now, found outside the supervisor: the
    /// detectors (P1.9 estimators / detectors), the self-test (P1.4 state machine) and the runner (P2.3 machine firmware runner).
    pub reported: FaultSet,
}

/// What the firmware applies to the actuators. Only [`Supervisor::step`]
/// builds one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Command {
    heater: bool,
    pump: Rpm,
    solenoid: bool,
}

impl Command {
    /// Heater off, pump stopped, solenoid released: what the firmware
    /// applies at boot, before the first step (invariant 4).
    pub const SAFE: Self = Self {
        heater: false,
        pump: PUMP_STOPPED,
        solenoid: false,
    };

    /// Heater SSR on.
    pub const fn heater(self) -> bool {
        self.heater
    }

    /// Pump speed, never above L-24 (pump speed command cap).
    pub const fn pump(self) -> Rpm {
        self.pump
    }

    /// Solenoid energized.
    pub const fn solenoid(self) -> bool {
        self.solenoid
    }
}

/// The result of one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// Apply to the actuators.
    pub command: Command,
    /// Faults that latched in this step (for events and the log).
    pub newly_latched: FaultSet,
}

/// The safety supervisor. One per machine; call [`Supervisor::step`] at the
/// end of every control step.
#[derive(Debug, Clone)]
pub struct Supervisor {
    /// Faults latched and not yet cleared.
    latched: FaultSet,
    /// The first fault latched since the last clear (shown on the LEDs).
    first: Option<FaultCode>,
    /// The command of the previous step.
    last: Command,
    /// Since when the pressure has been above L-02 (over-pressure fault).
    over_pressure_since: Option<Instant>,
    /// Since when the pressure reading has been invalid (L-25 pressure reading invalid).
    pressure_invalid_since: Option<Instant>,
    /// Since when the pump has been commanded at or above the L-14 (pump stall) speed.
    pump_on_since: Option<Instant>,
    /// L-11 (stuck SSR): when the current heater-off window started, and the
    /// boiler reading then. `None` while the heater is on or the reading
    /// is invalid or implausible.
    heater_off_from: Option<(Instant, Celsius)>,
    /// The latest L-11 (stuck SSR) verdict, held until a window ends without
    /// a rise, so the fault can't be cleared while the SSR is still stuck.
    ssr_stuck: bool,
    /// When the solenoid releases after a fault (L-20 solenoid release delay).
    solenoid_release_at: Option<Instant>,
    /// The brew rocker has been off since the latest fault latched.
    clear_armed: bool,
    /// Since when the rocker has been on, armed, with no condition present.
    clear_held_since: Option<Instant>,
}

impl Default for Supervisor {
    fn default() -> Self {
        Self::new()
    }
}

impl Supervisor {
    /// No fault latched; the previous command is [`Command::SAFE`].
    pub const fn new() -> Self {
        Self {
            latched: FaultSet::EMPTY,
            first: None,
            last: Command::SAFE,
            over_pressure_since: None,
            pressure_invalid_since: None,
            pump_on_since: None,
            heater_off_from: None,
            ssr_stuck: false,
            solenoid_release_at: None,
            clear_armed: false,
            clear_held_since: None,
        }
    }

    /// The faults latched now.
    pub const fn latched(&self) -> FaultSet {
        self.latched
    }

    /// The fault the status LEDs show (D-076 three red status LEDs): F04 (stuck SSR) overrides, otherwise the
    /// first fault latched since the last clear.
    pub fn shown_fault(&self) -> Option<FaultCode> {
        if self.latched.contains(FaultCode::StuckSsr) {
            Some(FaultCode::StuckSsr)
        } else {
            self.first
        }
    }

    /// Checks every condition, latches, handles clearing, then gates the
    /// demand into the command. `now` must not go backwards; if it does,
    /// time windows stop advancing until it catches up.
    pub fn step(&mut self, now: Instant, inputs: &Inputs) -> Step {
        let (present, trip) = self.observe(now, &inputs.readings);
        let present = present.union(inputs.reported);
        let trip = trip.union(inputs.reported);

        let newly_latched = trip.without(self.latched);
        for fault in newly_latched.iter() {
            self.latch(now, fault);
        }
        self.update_clear(now, inputs.brew_rocker, present);

        let command = self.gate(now, inputs);
        self.pump_on_since = if command.pump >= STALL_MIN_COMMAND {
            Some(self.pump_on_since.unwrap_or(now))
        } else {
            None
        };
        self.last = command;
        Step {
            command,
            newly_latched,
        }
    }

    /// The supervisor's own conditions: those present now, and those that
    /// have lasted long enough to latch.
    fn observe(&mut self, now: Instant, readings: &Readings) -> (FaultSet, FaultSet) {
        // A non-finite value is no reading at all.
        let boiler = readings.boiler.filter(|t| t.get().is_finite());
        let pressure = readings.pressure.filter(|p| p.get().is_finite());

        let mut present = FaultSet::EMPTY;
        let mut trip = FaultSet::EMPTY;
        let mut both = |fault| {
            present.insert(fault);
            trip.insert(fault);
        };

        // L-10 (boiler TC open) and L-07 (over-temperature fault): immediate.
        match boiler {
            None => both(FaultCode::TcOpen),
            Some(t) if t > OVER_TEMPERATURE => both(FaultCode::OverTemperature),
            Some(_) => {}
        }

        // L-11 (stuck SSR): in every state, whenever the heater is off.
        if self.ssr_stuck(now, boiler) {
            both(FaultCode::StuckSsr);
        }

        // L-14 (pump stall): commanded ≥ 300 rpm with no tacho edge for 1 s. The window
        // starts at the later of the pump starting and the latest edge.
        if let Some(on_since) = self.pump_on_since {
            let start = match readings.last_tacho_edge {
                Some(edge) if edge > on_since => edge,
                _ => on_since,
            };
            if now - start >= STALL_NO_EDGE {
                both(FaultCode::PumpStall);
            }
        }

        // L-02 (over-pressure fault) and L-25 (pressure reading invalid): latch only after the condition has lasted. An
        // unreadable sample says nothing about the pressure, so it neither
        // starts nor ends an over-pressure window: a reading that flickers
        // between over-pressure and unreadable still latches F06.
        match pressure {
            None => {
                let since = *self.pressure_invalid_since.get_or_insert(now);
                present.insert(FaultCode::PressureSensor);
                if now - since >= PRESSURE_INVALID_HOLD {
                    trip.insert(FaultCode::PressureSensor);
                }
            }
            Some(p) => {
                self.pressure_invalid_since = None;
                if p > OVER_PRESSURE {
                    let since = *self.over_pressure_since.get_or_insert(now);
                    present.insert(FaultCode::OverPressure);
                    if now - since >= OVER_PRESSURE_HOLD {
                        trip.insert(FaultCode::OverPressure);
                    }
                } else {
                    self.over_pressure_since = None;
                }
            }
        }

        (present, trip)
    }

    /// L-11 (stuck SSR): whether the boiler heats with the heater commanded off.
    ///
    /// The rise is measured from the start of a window of L-11's length. A
    /// new window starts when the old one ends, when the reading falls below
    /// its start, and after a detection.
    fn ssr_stuck(&mut self, now: Instant, boiler: Option<Celsius>) -> bool {
        let Some(t) = boiler.filter(|t| *t >= PLAUSIBLE_BOILER_MIN) else {
            self.heater_off_from = None;
            return self.ssr_stuck;
        };
        if self.last.heater {
            self.heater_off_from = None;
            self.ssr_stuck = false;
            return false;
        }
        let (since, start) = *self.heater_off_from.get_or_insert((now, t));
        let in_window = now - since <= STUCK_SSR_WINDOW;
        let rose = in_window && t - start > STUCK_SSR_RISE;
        if rose || !in_window || t < start {
            self.heater_off_from = Some((now, t));
            self.ssr_stuck = rose;
        }
        self.ssr_stuck
    }

    /// Latches one fault. Every new fault needs a fresh rocker press to
    /// clear (D-083 safety supervisor rules).
    fn latch(&mut self, now: Instant, fault: FaultCode) {
        if self.latched.is_empty() {
            self.first = Some(fault);
            // The pump stops now; the solenoid follows after L-20 (solenoid release delay).
            self.solenoid_release_at = self.last.solenoid.then_some(now + SOLENOID_RELEASE_DELAY);
        }
        self.latched.insert(fault);
        self.clear_armed = false;
        self.clear_held_since = None;
    }

    /// Invariant 6 (D-083 safety supervisor rules): the brew rocker goes off → on after the latest
    /// fault latched, then stays on for `CLEAR_HOLD` with no fault condition
    /// present.
    fn update_clear(&mut self, now: Instant, brew_rocker: bool, present: FaultSet) {
        if self.latched.is_empty() {
            return;
        }
        if !brew_rocker {
            self.clear_armed = true;
            self.clear_held_since = None;
            return;
        }
        if !self.clear_armed || !present.is_empty() {
            self.clear_held_since = None;
            return;
        }
        let since = *self.clear_held_since.get_or_insert(now);
        if now - since >= CLEAR_HOLD {
            self.latched = FaultSet::EMPTY;
            self.first = None;
            self.solenoid_release_at = None;
            self.clear_armed = false;
            self.clear_held_since = None;
        }
    }

    /// Invariants 1–3 and the clamps (L-01 brew pressure ceiling, L-06 boiler temperature cap, L-24 pump speed command cap).
    fn gate(&self, now: Instant, inputs: &Inputs) -> Command {
        let Inputs {
            readings,
            permit,
            demand,
            ..
        } = inputs;
        let faulted = !self.latched.is_empty();

        // Invariant 1, and L-06 (D-083 safety supervisor rules).
        let heater = !faulted
            && permit.heat
            && demand.heater
            && matches!(readings.boiler, Some(t) if t.get().is_finite() && t < BOILER_TEMPERATURE_CAP);

        // Invariant 2, and L-24 (D-082 pump speed cap). A NaN limit or speed stops the pump.
        let pump = if faulted
            || !permit.flow
            || !matches!(
                demand.pressure_limit.partial_cmp(&BREW_PRESSURE_CEILING),
                Some(Ordering::Less | Ordering::Equal)
            ) {
            PUMP_STOPPED
        } else {
            match demand.pump.partial_cmp(&PUMP_STOPPED) {
                Some(Ordering::Greater) if demand.pump > PUMP_SPEED_CAP => PUMP_SPEED_CAP,
                Some(Ordering::Greater) => demand.pump,
                _ => PUMP_STOPPED,
            }
        };

        // In a fault the solenoid only stays energized until L-20 (solenoid release delay) runs out;
        // it is never newly energized (D-083 safety supervisor rules).
        let solenoid = if faulted {
            self.last.solenoid && matches!(self.solenoid_release_at, Some(t) if now < t)
        } else {
            permit.solenoid && demand.solenoid
        };

        Command {
            heater,
            pump,
            solenoid,
        }
    }
}
