//! Machine state machine (P1.4): `ROADMAP.md` §3.6 as refined by D-086 (state machine refinements)
//! (provisional).
//!
//! # How it is used
//!
//! Each control step, before the supervisor:
//!
//! 1. `let out = machine.step(now, &inputs)`, with `inputs.faulted` taken
//!    from the supervisor's latched set after the previous step;
//! 2. the supervisor's step gets `out.permit` and `out.reported`.
//!
//! The state machine only says what the state *allows* ([`Permit`]). The
//! supervisor stays the only builder of an actuator command (D-007 Blackpill is the sole control and safety authority), so a
//! wrong state here can never get past invariants 1–6.
//!
//! The state machine sees a fault one step after the supervisor latched it.
//! That costs nothing: the supervisor cuts the outputs in the step the fault
//! latches, whatever the permit says.
//!
//! # Rockers
//!
//! The brew rocker acts on an off → on edge, the steam rocker as a level
//! (D-086 state machine refinements): brewing is an action, steam is a mode. A rocker already on at
//! boot, or left on after a fault was cleared, is not an edge.

use proto::{Event, FaultCode, MachineState, Outcome, RefusalReason};
use units::{Celsius, Instant, Millis};

use crate::limits::{
    AUTO_OFF, OVER_TEMPERATURE, SHOT_TIMEOUT, SOLENOID_RELEASE_DELAY, STUCK_SSR_RISE,
    STUCK_SSR_WINDOW,
};
use crate::safety::{FaultSet, Permit};

mod leds;
#[cfg(test)]
mod tests;

pub use leds::Leds;

/// SelfTest sanity span for the boiler TC (D-086 state machine refinements, provisional). Below 0 °C
/// a type-K reading in a kitchen is a wiring or cold-junction fault; the
/// top is L-07 (over-temperature fault), above which F01 (over-temperature) latches anyway. Not a §5.2 limit: a
/// plausibility bound, re-derived if the TC or the amplifier changes.
const PLAUSIBLE_BOILER_MIN: Celsius = Celsius::new(0.0);

/// Where the brew temperature stands against its band. The temperature
/// controller (P1.5 temperature controller) owns the setpoint and the band (L-22 brew lockout after steam included), so
/// this crate never defines them twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrewTemp {
    /// Below the band: keep heating.
    Below,
    /// In the band: ready to brew.
    InBand,
    /// Above the band (after steam): brewing blocked (L-22 brew lockout after steam).
    Above,
}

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
pub struct Inputs {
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
    /// Steam pressure reached (P1.8 steam controller).
    pub steam_ready: bool,
    /// The profile's target is reached (P1.7 profile engine).
    pub shot_done: bool,
    /// A link request this step, if any.
    pub request: Option<Remote>,
}

/// The result of one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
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

/// Brewing: the shot runs, then ends with pump stop → L-20 (solenoid release delay) → solenoid
/// release (D-038 shot end sequence).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    /// Pump and solenoid allowed.
    Running,
    /// The pump stopped at this time; the solenoid is held until L-20 (solenoid release delay).
    Ending(Instant),
}

/// Cooldown flush (§3.6): the brew rocker runs water through the group to
/// cool it faster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flush {
    /// No flush.
    Off,
    /// Pump and solenoid allowed.
    Running,
    /// The pump stopped at this time; the solenoid is held until L-20 (solenoid release delay).
    Ending(Instant),
}

/// A state (§3.6) and the data only it needs. Permits per state:
/// [`State::permit`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    /// Checks before heating, heater off (D-086, state machine refinements).
    SelfTest {
        /// The boiler reading at the first step, for the stuck-SSR check.
        start: Option<Celsius>,
    },
    /// Electronics awake, heater off (D-041, Standby / Active modes).
    Standby,
    /// Heating to the brew band.
    Heating,
    /// In the brew band, waiting for the brew rocker.
    Ready,
    /// A shot.
    Brewing {
        /// When the brew rocker went on; L-15 (shot timeout) counts from here.
        started: Instant,
        /// Running, or ending with the pump-stop → solenoid-release sequence.
        shot: Shot,
    },
    /// Hot water from the wand: pump on, solenoid released.
    HotWater,
    /// Heating to the steam pressure target.
    SteamHeat,
    /// At steam pressure.
    Steaming,
    /// Cooling back to the brew band after steam.
    Cooldown {
        /// Whether a cooling flush is running.
        flush: Flush,
    },
    /// A fault is latched in the supervisor; nothing permitted.
    Fault,
}

impl State {
    /// The state's name on the link and in the logs.
    pub const fn kind(self) -> MachineState {
        match self {
            State::SelfTest { .. } => MachineState::SelfTest,
            State::Standby => MachineState::Standby,
            State::Heating => MachineState::Heating,
            State::Ready => MachineState::Ready,
            State::Brewing { .. } => MachineState::Brewing,
            State::HotWater => MachineState::HotWater,
            State::SteamHeat => MachineState::SteamHeat,
            State::Steaming => MachineState::Steaming,
            State::Cooldown { .. } => MachineState::Cooldown,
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
            State::SelfTest { .. } | State::Standby | State::Fault => NONE,
            State::Heating | State::Ready | State::SteamHeat | State::Steaming => HEAT,
            State::Cooldown { flush: Flush::Off } => HEAT,
            State::Brewing {
                shot: Shot::Running,
                ..
            }
            | State::Cooldown {
                flush: Flush::Running,
            } => ALL,
            State::Brewing {
                shot: Shot::Ending(_),
                ..
            }
            | State::Cooldown {
                flush: Flush::Ending(_),
            } => ENDING,
            // Hot water leaves through the wand: solenoid released (stock
            // state 7, `gaggia-stock.md`).
            State::HotWater => Permit {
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
            State::Heating
                | State::Ready
                | State::SteamHeat
                | State::Steaming
                | State::Cooldown { flush: Flush::Off }
        )
    }
}

/// Every transition the state machine may take: §3.6 with D-086 (state machine refinements). The tests
/// check that each one has a test, and the state machine checks (in debug
/// builds) that it never takes one that is not listed.
pub const TRANSITIONS: &[(MachineState, MachineState)] = {
    use MachineState::*;
    &[
        (SelfTest, Heating),
        (SelfTest, Fault),
        (Standby, SelfTest),
        (Heating, Ready),
        (Heating, SteamHeat),
        (Heating, Standby),
        (Ready, Brewing),
        (Ready, HotWater),
        (Ready, SteamHeat),
        (Ready, Standby),
        (Brewing, Ready),
        (HotWater, Ready),
        (HotWater, SteamHeat),
        (SteamHeat, Steaming),
        (SteamHeat, HotWater),
        (SteamHeat, Cooldown),
        (SteamHeat, Standby),
        (Steaming, HotWater),
        (Steaming, Cooldown),
        (Steaming, Standby),
        (Cooldown, Ready),
        (Cooldown, Heating),
        (Cooldown, SteamHeat),
        (Cooldown, Standby),
        (Fault, SelfTest),
        // Every state → Fault (§3.6, not drawn).
        (Standby, Fault),
        (Heating, Fault),
        (Ready, Fault),
        (Brewing, Fault),
        (HotWater, Fault),
        (SteamHeat, Fault),
        (Steaming, Fault),
        (Cooldown, Fault),
    ]
};

/// The machine state machine. One per machine.
#[derive(Debug, Clone)]
pub struct StateMachine {
    state: State,
    /// When the current state was entered.
    entered: Instant,
    /// The latest rocker edge or state entry: idle (L-19 auto-off) counts from here.
    active: Instant,
    /// Rocker positions in the previous step; `None` before the first.
    rockers: Option<(bool, bool)>,
}

impl StateMachine {
    /// Power on or reset: SelfTest (§3.6).
    pub const fn new(now: Instant) -> Self {
        Self {
            state: State::SelfTest { start: None },
            entered: now,
            active: now,
            rockers: None,
        }
    }

    /// The current state.
    pub const fn state(&self) -> State {
        self.state
    }

    /// When the current state was entered.
    pub const fn entered(&self) -> Instant {
        self.entered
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
                    shot: Shot::Running,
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
                self.go(now, State::SelfTest { start: None });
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

        let next = match self.state {
            State::Fault if !inputs.faulted => Some(State::SelfTest { start: None }),
            State::Fault => None,

            State::SelfTest { start } => {
                let elapsed = now - self.entered;
                match self_test(start, inputs.boiler, inputs.pressure_valid, elapsed) {
                    Check::Pending => {
                        if start.is_none() {
                            self.state = State::SelfTest {
                                start: inputs.boiler,
                            };
                        }
                        None
                    }
                    Check::Pass => Some(State::Heating),
                    Check::Fail(fault) => {
                        out.reported.insert(fault);
                        Some(State::Fault)
                    }
                }
            }

            State::Standby if edges.any() => Some(State::SelfTest { start: None }),
            State::Standby => None,

            State::Heating if steam => Some(State::SteamHeat),
            State::Heating if inputs.brew_temp == BrewTemp::InBand => Some(State::Ready),
            State::Heating if idle => Some(State::Standby),
            State::Heating => None,

            // Both rockers on in one sample: hot water, not a shot.
            State::Ready if steam && edges.brew_on => Some(State::HotWater),
            State::Ready if steam => Some(State::SteamHeat),
            State::Ready if edges.brew_on => {
                out.event = Some(Event::ShotStarted);
                Some(State::Brewing {
                    started: now,
                    shot: Shot::Running,
                })
            }
            State::Ready if idle => Some(State::Standby),
            State::Ready => None,

            State::Brewing {
                started,
                shot: Shot::Running,
            } => {
                // L-15 (shot timeout): the shot ends at the timeout at the latest.
                if !inputs.brew_rocker || inputs.shot_done || now - started >= SHOT_TIMEOUT {
                    out.event = Some(Event::ShotEnded);
                    self.state = State::Brewing {
                        started,
                        shot: Shot::Ending(now),
                    };
                }
                None
            }
            State::Brewing {
                shot: Shot::Ending(stopped),
                ..
            } if now - stopped >= SOLENOID_RELEASE_DELAY => Some(State::Ready),
            State::Brewing { .. } => None,

            State::HotWater if !steam => Some(State::Ready),
            State::HotWater if !inputs.brew_rocker => Some(State::SteamHeat),
            State::HotWater => None,

            State::SteamHeat | State::Steaming if !steam => {
                Some(State::Cooldown { flush: Flush::Off })
            }
            State::SteamHeat | State::Steaming if edges.brew_on => Some(State::HotWater),
            State::SteamHeat | State::Steaming if idle => Some(State::Standby),
            State::SteamHeat if inputs.steam_ready => Some(State::Steaming),
            State::SteamHeat | State::Steaming => None,

            State::Cooldown { flush } => {
                let flush_next = match flush {
                    Flush::Off if edges.brew_on => Flush::Running,
                    Flush::Running if !inputs.brew_rocker => Flush::Ending(now),
                    Flush::Ending(stopped) if now - stopped >= SOLENOID_RELEASE_DELAY => Flush::Off,
                    other => other,
                };
                if flush_next != flush {
                    // A flush changes the permit, not the state.
                    self.state = State::Cooldown { flush: flush_next };
                    None
                } else if flush != Flush::Off {
                    None
                } else if steam {
                    Some(State::SteamHeat)
                } else if inputs.brew_temp == BrewTemp::InBand {
                    Some(State::Ready)
                } else if inputs.brew_temp == BrewTemp::Below {
                    Some(State::Heating)
                } else if idle {
                    Some(State::Standby)
                } else {
                    None
                }
            }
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
        self.state = next;
        self.entered = now;
        self.active = now;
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

/// SelfTest checks (§3.6, D-086 state machine refinements, provisional): heater off for L-11's
/// window. A rise above L-11 is a stuck SSR (F04); a boiler reading outside
/// the plausible span, or no valid pressure reading at the end, is F09 (self-test failure). An
/// invalid TC is left to the supervisor (F03 TC open / short).
fn self_test(
    start: Option<Celsius>,
    boiler: Option<Celsius>,
    pressure_valid: bool,
    elapsed: Millis,
) -> Check {
    if let Some(t) = boiler {
        // `!(a <= t && t <= b)` also catches NaN.
        if !(PLAUSIBLE_BOILER_MIN <= t && t <= OVER_TEMPERATURE) {
            return Check::Fail(FaultCode::SelfTest);
        }
        if let Some(s) = start {
            if t - s > STUCK_SSR_RISE {
                return Check::Fail(FaultCode::StuckSsr);
            }
        }
    }
    if elapsed < STUCK_SSR_WINDOW {
        Check::Pending
    } else if pressure_valid && start.is_some() {
        Check::Pass
    } else {
        Check::Fail(FaultCode::SelfTest)
    }
}
