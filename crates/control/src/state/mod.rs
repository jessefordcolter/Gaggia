//! Machine state machine (P1.4): `ROADMAP.md` §3.6 as refined by D-086 (state machine refinements)
//! and D-089 (flushing).
//!
//! [`crate::machine::Machine`] runs it each control step, right before the
//! supervisor. It only says what the state *allows* (its permit). The
//! supervisor stays the only builder of an actuator command (D-007 Blackpill
//! is the sole control and safety authority), so a wrong state here can never
//! get past invariants 1–6.
//!
//! # Rockers
//!
//! The brew rocker acts on an off → on edge, the steam rocker as a level
//! (D-086 state machine refinements): brewing is an action, steam is a mode. A rocker already on at
//! boot, or left on after a fault was cleared, is not an edge.

use proto::{Event, FaultCode, MachineState, Outcome, RefusalReason};
use units::{Celsius, Instant};

use crate::fill::Fill;
use crate::limits::{
    AUTO_OFF, OVER_TEMPERATURE, PLAUSIBLE_BOILER_MIN, SOLENOID_RELEASE_DELAY, WATER_TIMEOUT,
};
use crate::safety::{FaultSet, Permit};
use crate::temperature::BrewTemp;

mod leds;
#[cfg(test)]
mod tests;

pub use leds::Leds;

/// The two link requests that change the state (§3.6, D-041 Standby / Active modes). The runner
/// maps `proto::Request::Wake` and `::Standby` to these; every other
/// request is not the state machine's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Remote {
    /// Leave Standby.
    Wake,
    /// Go to Standby.
    Standby,
}

/// Everything the state machine reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Inputs {
    /// Brew rocker on (debounced, P2.2 drivers with mock tests).
    pub brew_rocker: bool,
    /// Steam rocker on (debounced, P2.2 drivers with mock tests).
    pub steam_rocker: bool,
    /// Boiler TC; `None` when invalid (the supervisor latches F03 TC open / short for it).
    pub boiler: Option<Celsius>,
    /// The pressure reading is valid this step.
    pub pressure_valid: bool,
    /// The supervisor has a fault latched.
    pub faulted: bool,
    /// Brew temperature against its band (P1.5 temperature controller).
    pub brew_temp: BrewTemp,
    /// How full the boiler is (P1.12 boiler fill management).
    pub fill: Fill,
    /// Steam pressure reached (P1.8 steam controller).
    pub steam_ready: bool,
    /// The boiler is hot enough for steam but full of water or air (L-17
    /// trapped water): the steam knob must be opened briefly.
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
pub(crate) struct Output {
    /// What the state allows; goes to the supervisor.
    pub permit: Permit,
    /// Faults found by the self-test this step; go to the supervisor's
    /// `reported`, which latches them in the same step.
    pub reported: FaultSet,
    /// Something to log or send.
    pub event: Option<Event>,
    /// The answer to `inputs.request`.
    pub reply: Option<Outcome>,
}

/// Water through the group (a shot or a flush): it runs, then ends with pump
/// stop → L-20 (solenoid release delay) → solenoid release (D-038 shot end
/// sequence).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Water {
    /// Pump and solenoid allowed.
    Running,
    /// The pump stopped at this time; the solenoid is held until L-20 (solenoid release delay).
    Ending(Instant),
}

impl Water {
    /// Whether the L-20 (solenoid release delay) hold is over.
    fn released(self, now: Instant) -> bool {
        matches!(self, Water::Ending(stopped) if now - stopped >= SOLENOID_RELEASE_DELAY)
    }
}

/// What Adjusting is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Prepare {
    /// Heating or waiting to cool; the temperature controller decides.
    Temperature,
    /// Filling a boiler not known to be full.
    Filling,
    /// Replacing a little leaked water. The brew LED was lit just before, so
    /// a flick still starts the shot.
    ToppingUp,
}

impl Prepare {
    /// Water comes first, so the heater never runs on an empty boiler; but
    /// never cold water into a boiler above the brew band.
    fn next(inputs: &Inputs) -> Self {
        match inputs.fill {
            _ if inputs.brew_temp == BrewTemp::Above => Prepare::Temperature,
            Fill::Full => Prepare::Temperature,
            Fill::TopUp => Prepare::ToppingUp,
            Fill::Unknown => Prepare::Filling,
        }
    }
}

/// A state (§3.6) and the data only it needs. Permits per state:
/// [`State::permit`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum State {
    /// Checks before heating, heater off (D-086, state machine refinements).
    SelfTest,
    /// Electronics awake, heater off (D-041, Standby / Active modes).
    Standby,
    /// Getting ready: the right temperature and a full boiler (D-103).
    Adjusting(Prepare),
    /// In the brew band with a full boiler. Only this state, or a top-up in
    /// the band, starts a shot, which is what enforces L-22 (brew lockout
    /// after steam).
    AtBrewTemp,
    /// A shot.
    Brewing {
        /// When the brew rocker went on; L-15 (water timeout) counts from here.
        started: Instant,
        /// Running, or ending with the pump-stop → solenoid-release sequence.
        water: Water,
    },
    /// Plain water through the group, only ever on a flick of the brew
    /// rocker (D-089 flushing).
    Flushing {
        /// When the brew rocker went on; L-15 (water timeout) counts from here.
        started: Instant,
        /// Running, or ending as a shot does.
        water: Water,
    },
    /// Hot water from the wand: pump on, solenoid released.
    HotWater {
        /// When it started; L-15 (water timeout) counts from here.
        started: Instant,
    },
    /// Heating to the steam pressure target.
    SteamHeat,
    /// At steam pressure.
    Steaming,
    /// A fault is latched in the supervisor; nothing permitted.
    Fault,
}

impl State {
    /// The state's name on the link and in the logs.
    pub const fn kind(self) -> MachineState {
        match self {
            State::SelfTest => MachineState::SelfTest,
            State::Standby => MachineState::Standby,
            State::Adjusting(_) => MachineState::Adjusting,
            State::AtBrewTemp => MachineState::AtBrewTemp,
            State::Brewing { .. } => MachineState::Brewing,
            State::Flushing { .. } => MachineState::Flushing,
            State::HotWater { .. } => MachineState::HotWater,
            State::SteamHeat => MachineState::SteamHeat,
            State::Steaming => MachineState::Steaming,
            State::Fault => MachineState::Fault,
        }
    }

    /// What the state allows (§3.6 table).
    pub const fn permit(self) -> Permit {
        const NONE: Permit = Permit {
            heat: false,
            flow: false,
            solenoid: false,
        };
        const HEAT: Permit = Permit {
            heat: true,
            flow: false,
            solenoid: false,
        };
        const ALL: Permit = Permit {
            heat: true,
            flow: true,
            solenoid: true,
        };
        // Pump stopped, solenoid held until L-20 (D-038 shot end sequence).
        const ENDING: Permit = Permit {
            heat: true,
            flow: false,
            solenoid: true,
        };
        match self {
            State::SelfTest | State::Standby | State::Fault => NONE,
            State::Adjusting(Prepare::Temperature)
            | State::AtBrewTemp
            | State::SteamHeat
            | State::Steaming => HEAT,
            // The sealed boiler: solenoid released, and no heat yet.
            State::Adjusting(Prepare::Filling | Prepare::ToppingUp) => Permit {
                heat: false,
                flow: true,
                solenoid: false,
            },
            State::Brewing { water, .. } | State::Flushing { water, .. } => match water {
                Water::Running => ALL,
                Water::Ending(_) => ENDING,
            },
            // Hot water leaves through the wand: solenoid released (stock
            // state 7, `gaggia-stock.md`).
            State::HotWater { .. } => Permit {
                heat: true,
                flow: true,
                solenoid: false,
            },
        }
    }

    /// States that go to Standby after L-19 (auto-off) idle, and accept a remote
    /// Standby request (D-086 state machine refinements). Not while water is moving.
    const fn may_sleep(self) -> bool {
        matches!(
            self,
            State::Adjusting(_) | State::AtBrewTemp | State::SteamHeat | State::Steaming
        )
    }
}

/// Every transition the state machine may take: §3.6 with D-086 (state machine refinements). The tests
/// check that each one has a test, and the state machine checks (in debug
/// builds) that it never takes one that is not listed.
pub(crate) const TRANSITIONS: &[(MachineState, MachineState)] = {
    use MachineState::*;
    &[
        (SelfTest, Adjusting),
        (SelfTest, Fault),
        (Standby, SelfTest),
        (Adjusting, AtBrewTemp),
        (Adjusting, Brewing),
        (Adjusting, Flushing),
        (Adjusting, SteamHeat),
        (Adjusting, Standby),
        (AtBrewTemp, Adjusting),
        (AtBrewTemp, Brewing),
        (AtBrewTemp, Flushing),
        (AtBrewTemp, HotWater),
        (AtBrewTemp, SteamHeat),
        (AtBrewTemp, Standby),
        (Brewing, AtBrewTemp),
        (Brewing, Flushing),
        (Flushing, Adjusting),
        (HotWater, Adjusting),
        (HotWater, SteamHeat),
        (SteamHeat, Steaming),
        (SteamHeat, HotWater),
        (SteamHeat, Adjusting),
        (SteamHeat, Standby),
        (Steaming, HotWater),
        (Steaming, Adjusting),
        (Steaming, Standby),
        (Fault, SelfTest),
        // Every state → Fault (§3.6, not drawn).
        (Standby, Fault),
        (Adjusting, Fault),
        (AtBrewTemp, Fault),
        (Brewing, Fault),
        (Flushing, Fault),
        (HotWater, Fault),
        (SteamHeat, Fault),
        (Steaming, Fault),
    ]
};

/// The machine state machine. One per machine.
#[derive(Debug, Clone)]
pub(crate) struct StateMachine {
    state: State,
    /// When the current state was entered.
    entered: Instant,
    /// The latest rocker edge or state entry: idle (L-19 auto-off) counts from here.
    active: Instant,
    /// Topped up since it was last used. That's the machine's own doing, so
    /// `active` then only follows the rockers.
    top_up: bool,
    /// Rocker positions in the previous step; `None` before the first.
    rockers: Option<(bool, bool)>,
}

impl StateMachine {
    /// Power on or reset: SelfTest (§3.6).
    pub const fn new(now: Instant) -> Self {
        Self {
            state: State::SelfTest,
            entered: now,
            active: now,
            top_up: false,
            rockers: None,
        }
    }

    /// The current state.
    pub const fn state(&self) -> State {
        self.state
    }

    /// One step. `now` must not go backwards; if it does, time windows stop
    /// advancing until it catches up (`Instant` subtraction saturates).
    pub fn step(&mut self, now: Instant, inputs: &Inputs) -> Output {
        let edges = self.edges(inputs);
        if edges.any() {
            self.active = now;
        }
        let mut out = Output {
            permit: self.state.permit(),
            reported: FaultSet::EMPTY,
            event: None,
            reply: None,
        };

        // A latched fault outranks everything (§3.6: every state → Fault).
        if inputs.faulted && self.state != State::Fault {
            if matches!(
                self.state,
                State::Brewing {
                    water: Water::Running,
                    ..
                }
            ) {
                out.event = Some(Event::ShotEnded);
            }
            self.go(now, State::Fault);
        }

        // A request that changed the state takes this step; otherwise the
        // rockers and conditions get their turn.
        let before = self.state;
        if let Some(request) = inputs.request {
            out.reply = Some(self.request(now, request));
        }
        if self.state == before {
            self.transition(now, inputs, edges, &mut out);
        }

        out.permit = self.state.permit();
        out
    }

    /// Answers a link request; may change the state. Every request is
    /// idempotent (`proto`): a repeated Wake or Standby is accepted again.
    fn request(&mut self, now: Instant, request: Remote) -> Outcome {
        match (request, self.state) {
            (_, State::Fault) => Outcome::Refused(RefusalReason::FaultLatched),
            (Remote::Wake, State::Standby) => {
                self.go(now, State::SelfTest);
                Outcome::Accepted
            }
            // Already awake: nothing to do, and a retry must not fail.
            (Remote::Wake, _) => Outcome::Accepted,
            (Remote::Standby, State::Standby) => Outcome::Accepted,
            (Remote::Standby, s) if s.may_sleep() => {
                self.go(now, State::Standby);
                Outcome::Accepted
            }
            (Remote::Standby, _) => Outcome::Refused(RefusalReason::NotInThisState),
        }
    }

    /// The transitions driven by rockers, conditions and time.
    fn transition(&mut self, now: Instant, inputs: &Inputs, edges: Edges, out: &mut Output) {
        let idle = self.state.may_sleep() && now - self.active >= AUTO_OFF;
        let steam = inputs.steam_rocker;
        let in_band = inputs.brew_temp == BrewTemp::InBand;
        let flush = State::Flushing {
            started: now,
            water: Water::Running,
        };
        let hot_water = State::HotWater { started: now };
        let shot = State::Brewing {
            started: now,
            water: Water::Running,
        };
        let adjusting = State::Adjusting(Prepare::next(inputs));

        let next = match self.state {
            State::Fault if !inputs.faulted => Some(State::SelfTest),
            State::Fault => None,

            State::SelfTest => match self_test(inputs.boiler, inputs.pressure_valid) {
                Check::Pending => None,
                Check::Pass => Some(adjusting),
                Check::Fail(fault) => {
                    out.reported.insert(fault);
                    Some(State::Fault)
                }
            },

            State::Standby if edges.any() => Some(State::SelfTest),
            State::Standby => None,

            State::Adjusting(_) if steam => Some(State::SteamHeat),
            State::Adjusting(Prepare::ToppingUp) if in_band && edges.brew_on => {
                out.event = Some(Event::ShotStarted);
                Some(shot)
            }
            State::Adjusting(_) if edges.brew_on => Some(flush),
            State::Adjusting(_) if in_band && inputs.fill == Fill::Full => Some(State::AtBrewTemp),
            State::Adjusting(_) if idle => Some(State::Standby),
            State::Adjusting(_) => {
                self.state = adjusting;
                None
            }

            // Both rockers on in one sample: hot water, not a shot.
            State::AtBrewTemp if steam && edges.brew_on => Some(hot_water),
            State::AtBrewTemp if steam => Some(State::SteamHeat),
            // Out of band: never a shot (L-22 brew lockout after steam).
            State::AtBrewTemp if !in_band && edges.brew_on => Some(flush),
            State::AtBrewTemp if !in_band => Some(adjusting),
            State::AtBrewTemp if edges.brew_on => {
                out.event = Some(Event::ShotStarted);
                Some(shot)
            }
            State::AtBrewTemp if inputs.fill != Fill::Full => Some(adjusting),
            State::AtBrewTemp if idle => Some(State::Standby),
            State::AtBrewTemp => None,

            State::Brewing {
                started,
                water: Water::Running,
            } => {
                // L-15 (water timeout): the shot ends at the timeout at the latest.
                if !inputs.brew_rocker || inputs.shot_done || now - started >= WATER_TIMEOUT {
                    out.event = Some(Event::ShotEnded);
                    self.state = State::Brewing {
                        started,
                        water: Water::Ending(now),
                    };
                    None
                } else if inputs.no_puck {
                    out.event = Some(Event::ShotWasFlush);
                    Some(State::Flushing {
                        started,
                        water: Water::Running,
                    })
                } else {
                    None
                }
            }
            State::Brewing { water, .. } if water.released(now) => Some(State::AtBrewTemp),
            State::Brewing { .. } => None,

            State::Flushing {
                started,
                water: Water::Running,
            } => {
                if !inputs.brew_rocker || inputs.flush_done || now - started >= WATER_TIMEOUT {
                    self.state = State::Flushing {
                        started,
                        water: Water::Ending(now),
                    };
                }
                None
            }
            State::Flushing { water, .. } if water.released(now) => Some(adjusting),
            State::Flushing { .. } => None,

            State::HotWater { .. } if !steam => Some(adjusting),
            State::HotWater { started }
                if !inputs.brew_rocker || now - started >= WATER_TIMEOUT =>
            {
                Some(State::SteamHeat)
            }
            State::HotWater { .. } => None,

            State::SteamHeat | State::Steaming if !steam => Some(adjusting),
            State::SteamHeat | State::Steaming if edges.brew_on => Some(hot_water),
            State::SteamHeat | State::Steaming if idle => Some(State::Standby),
            State::SteamHeat if inputs.steam_ready && !inputs.trapped_water => {
                Some(State::Steaming)
            }
            State::SteamHeat | State::Steaming => None,
        };

        if let Some(next) = next {
            self.go(now, next);
        }
    }

    /// Rocker edges since the previous step. The first step only records
    /// the positions.
    fn edges(&mut self, inputs: &Inputs) -> Edges {
        let now = (inputs.brew_rocker, inputs.steam_rocker);
        let edges = match self.rockers {
            Some((brew, steam)) => Edges {
                brew_on: !brew && now.0,
                other: (brew && !now.0) || steam != now.1,
            },
            None => Edges::default(),
        };
        self.rockers = Some(now);
        edges
    }

    /// Enters `next`.
    fn go(&mut self, now: Instant, next: State) {
        debug_assert!(
            TRANSITIONS.contains(&(self.state.kind(), next.kind())),
            "undeclared transition {:?} → {:?}",
            self.state.kind(),
            next.kind()
        );
        // The cold water can make the temperature leave the band and return.
        let waits = |s| matches!(s, State::Adjusting(_) | State::AtBrewTemp);
        self.top_up = waits(self.state)
            && waits(next)
            && (self.top_up || next == State::Adjusting(Prepare::ToppingUp));
        if !self.top_up {
            self.active = now;
        }
        self.state = next;
        self.entered = now;
    }
}

/// Rocker edges in one step.
#[derive(Debug, Clone, Copy, Default)]
struct Edges {
    /// Brew rocker off → on.
    brew_on: bool,
    /// Any other edge (brew off, steam either way).
    other: bool,
}

impl Edges {
    fn any(self) -> bool {
        self.brew_on || self.other
    }
}

/// The self-test's verdict this step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Check {
    Pending,
    Pass,
    Fail(FaultCode),
}

/// SelfTest checks (§3.6, D-086 state machine refinements): one valid, sane
/// reading of each sensor before any heat. A boiler reading outside the
/// plausible span is F09 (self-test failure). An invalid reading only keeps
/// the test waiting: the supervisor latches F03 (TC open / short) or F11
/// (pressure sensor fault) for it. A stuck SSR is also the supervisor's, in
/// every state (L-11).
fn self_test(boiler: Option<Celsius>, pressure_valid: bool) -> Check {
    match boiler {
        // `!(a <= t && t <= b)` also catches NaN.
        Some(t) if !(PLAUSIBLE_BOILER_MIN <= t && t <= OVER_TEMPERATURE) => {
            Check::Fail(FaultCode::SelfTest)
        }
        Some(_) if pressure_valid => Check::Pass,
        _ => Check::Pending,
    }
}
