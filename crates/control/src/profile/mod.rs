//! Profile engine (P1.7): which ceilings apply now, and when a shot is done.
//!
//! # Model
//!
//! A [`Profile`] is a list of [`Phase`]s. Every phase is a pair of
//! [`Ceilings`], pressure and flow, and [`crate::water`] applies whichever
//! needs the lower pump speed. So there is no pressure mode or flow mode: the
//! ceiling expected to hold the pump is the phase's target, the other one its
//! limit. A phase with a ceiling of 0 pauses the pump.
//!
//! - **Ramp:** both ceilings move in a straight line from the ones in force
//!   when the phase began. The first phase ramps from 0.
//! - **Exit:** the first condition met ends the phase ([`Exit`]). When the
//!   last phase ends, the shot is done. A phase without conditions runs until
//!   the brew rocker goes off or L-15 (water timeout).
//!
//! # Pressure left over from warm-up
//!
//! A sealed boiler warms up to ≈ 11 bar (D-088 the relief valve releases
//! expanding water), and a shot can start before that has gone. A pressure
//! exit therefore counts only once the pressure has been below its level
//! during this shot. A pressure that never falls (a blind basket) leaves the
//! phase to its other conditions.
//!
//! # No puck
//!
//! A puck makes the pressure rise and an open group doesn't (D-089 flushing).
//! Once [`NO_PUCK_VOLUME`] is pumped the engine looks once at the pressure.
//! Once, so that a pause later in the shot isn't mistaken for a missing puck.

use proto::ProfileId;
use units::{Bar, Grams, Instant, Millilitres, Millis, MlPerSec};

use crate::water::Ceilings;

#[cfg(test)]
mod tests;

/// Water pumped before the engine decides whether there is a puck. Starting
/// value (D-089 flushing), tuned in P5: more than fills the basket and soaks
/// the puck, from the volume at which pressure first rises in real shots.
const NO_PUCK_VOLUME: Millilitres = Millilitres::new(25.0);

/// Below this at [`NO_PUCK_VOLUME`] there is no puck. Starting value: above
/// the 0.15 bar a 3 mL/s flush makes in the simulator's open group (a guess).
/// Re-derive from the open-group pressure measured in V-27.
const NO_PUCK_PRESSURE: Bar = Bar::new(0.5);

/// Most phases in one profile: fixed, because there is no heap. Not a tuning
/// value; every profile in `ROADMAP.md` §12.1 needs four or fewer.
pub const MAX_PHASES: usize = 8;

/// What ends a phase: the first condition met. `None` never ends it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exit {
    /// This long after the phase began.
    pub time: Option<Millis>,
    /// This much water pumped since the shot began.
    pub volume: Option<Millilitres>,
    /// This much in the cup. Never met without a scale.
    pub weight: Option<Grams>,
    /// Pressure risen to this (see the module docs).
    pub pressure: Option<Bar>,
}

impl Exit {
    /// No condition: until the brew rocker goes off or L-15 (water timeout).
    pub const NEVER: Self = Self {
        time: None,
        volume: None,
        weight: None,
        pressure: None,
    };
}

/// One part of a shot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Phase {
    /// Highest pressure and flow, reached at the end of the ramp.
    pub ceilings: Ceilings,
    /// How long the ceilings take to get there; 0 is at once.
    pub ramp: Millis,
    /// What ends the phase.
    pub exit: Exit,
}

/// A shot profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Profile {
    /// Its slot, for requests and the shot record.
    pub id: ProfileId,
    /// The phases in order; the first `None` ends the list.
    pub phases: [Option<Phase>; MAX_PHASES],
}

/// Highest flow in the built-in extraction phases: the top of the brewing
/// envelope at 9 bar (D-082 pump speed cap). Also what keeps the pump from
/// racing when there is no puck.
const EXTRACTION_FLOW: MlPerSec = MlPerSec::new(3.0);

/// 9 bar until the brew rocker goes off, the usual espresso pressure.
const NINE_BAR: Phase = Phase {
    ceilings: Ceilings {
        pressure: Bar::new(9.0),
        flow: EXTRACTION_FLOW,
    },
    ramp: Millis::from_millis(0),
    exit: Exit::NEVER,
};

/// The default (D-033 profiles mix pressure and flow phases): a slow fill
/// that wets the puck evenly, then 9 bar. Starting values approved by the
/// owner 2026-12-18; dialed in on real pucks in P5.15.
pub const DEFAULT: Profile = Profile {
    id: ProfileId(0),
    phases: [
        Some(Phase {
            ceilings: Ceilings {
                pressure: Bar::new(3.0),
                flow: MlPerSec::new(2.0),
            },
            ramp: Millis::from_millis(0),
            exit: Exit {
                time: Some(Millis::from_millis(10_000)),
                ..Exit::NEVER
            },
        }),
        Some(Phase {
            ramp: Millis::from_millis(3_000),
            ..NINE_BAR
        }),
        None,
        None,
        None,
        None,
        None,
        None,
    ],
};

/// Flat 9 bar from the start.
pub const FLAT_9_BAR: Profile = Profile {
    id: ProfileId(1),
    phases: [Some(NINE_BAR), None, None, None, None, None, None, None],
};

/// What the engine reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// Boiler-side pressure; `None` when invalid.
    pub pressure: Option<Bar>,
    /// Water pumped since the shot began.
    pub pumped: Millilitres,
    /// Weight in the cup; `None` without a scale.
    pub weight: Option<Grams>,
}

/// What the engine decided in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// For the pressure / flow controller.
    pub ceilings: Ceilings,
    /// The last phase has ended. Stays true.
    pub done: bool,
    /// There is no puck. Stays true.
    pub no_puck: bool,
    /// There is a puck: the pressure rose. Stays true.
    pub puck: bool,
}

/// One shot: a new one each time.
#[derive(Debug, Clone)]
pub struct Shot {
    /// Its own copy, so choosing another profile never changes a running shot.
    profile: Profile,
    /// Index into `profile.phases`; past the last phase once done.
    phase: usize,
    phase_began: Instant,
    /// Ceilings in force when the phase began: the ramp starts here.
    from: Ceilings,
    /// Lowest pressure so far; infinite before the first valid reading.
    lowest: Bar,
    /// Highest pressure since the lowest one, so without what was left from
    /// warm-up.
    peak: Option<Bar>,
    /// `None` until [`NO_PUCK_VOLUME`] is pumped.
    no_puck: Option<bool>,
}

impl Shot {
    /// Starts the profile's first phase at `now`.
    pub const fn new(now: Instant, profile: Profile) -> Self {
        Self {
            profile,
            phase: 0,
            phase_began: now,
            from: Ceilings {
                pressure: Bar::new(0.0),
                flow: MlPerSec::new(0.0),
            },
            lowest: Bar::new(f32::INFINITY),
            peak: None,
            no_puck: None,
        }
    }

    /// The profile this shot runs.
    pub const fn profile(&self) -> &Profile {
        &self.profile
    }

    /// The highest pressure so far, without what was left from warm-up;
    /// `None` before the first valid reading.
    pub const fn peak_pressure(&self) -> Option<Bar> {
        self.peak
    }

    /// One control step. At most one phase ends per step.
    pub fn step(&mut self, now: Instant, inputs: &Inputs) -> Step {
        let pressure = inputs.pressure.filter(|p| p.get().is_finite());
        if let Some(p) = pressure {
            if p < self.lowest {
                self.lowest = p;
                self.peak = Some(p);
            } else if self.peak.is_none_or(|peak| p > peak) {
                self.peak = Some(p);
            }
            if self.no_puck.is_none() && inputs.pumped >= NO_PUCK_VOLUME {
                self.no_puck = Some(p < NO_PUCK_PRESSURE);
            }
        }

        if let Some(phase) = self.current() {
            if self.ended(now, &phase.exit, pressure, inputs) {
                self.from = self.ceilings(now);
                self.phase += 1;
                self.phase_began = now;
            }
        }
        Step {
            ceilings: self.ceilings(now),
            done: self.current().is_none(),
            no_puck: self.no_puck == Some(true),
            puck: self.no_puck == Some(false),
        }
    }

    fn current(&self) -> Option<Phase> {
        self.profile.phases.get(self.phase).copied().flatten()
    }

    fn ended(&self, now: Instant, exit: &Exit, pressure: Option<Bar>, i: &Inputs) -> bool {
        let rose_to = |level| self.lowest < level && pressure.is_some_and(|p| p >= level);
        exit.time.is_some_and(|t| now - self.phase_began >= t)
            || exit.volume.is_some_and(|v| i.pumped >= v)
            || exit
                .weight
                .is_some_and(|target| i.weight.is_some_and(|w| w >= target))
            || exit.pressure.is_some_and(rose_to)
    }

    /// The ceilings at `now`. Once done, the last ones stay.
    fn ceilings(&self, now: Instant) -> Ceilings {
        let Some(Phase { ceilings, ramp, .. }) = self.current() else {
            return self.from;
        };
        let elapsed = now - self.phase_began;
        if elapsed >= ramp {
            return ceilings;
        }
        // `ramp` is longer than `elapsed` here, so never 0.
        let part = elapsed.as_secs_f32() / ramp.as_secs_f32();
        let Ceilings { pressure, flow } = self.from;
        Ceilings {
            pressure: pressure + (ceilings.pressure - pressure) * part,
            flow: flow + (ceilings.flow - flow) * part,
        }
    }
}
