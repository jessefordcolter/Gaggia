//! The P1 go/no-go figures from the simulation. **Provisional** while the
//! plant parameters are placeholders: they show what the controllers do with
//! a plausible machine, not with this one.

use proto::{MachineState, ProfileId};
use units::{Bar, BarDelta, Celsius, CelsiusDelta, Grams, Millilitres, Millis, MlPerSec};

use control::limits::STEAM_TARGET_DEFAULT;
use control::profile::{Exit, Phase, Profile, MAX_PHASES};
use control::water::Ceilings;
use model::hydraulics::Puck;

use crate::standin::{PLACEHOLDER_HYDRAULICS, PLACEHOLDER_PUCK};
use crate::{Record, Sim, PLACEHOLDER_BOILER, ROOM, SETPOINT};

/// Long enough after power-on for the warm-up overshoot to pass and the
/// boiler to settle.
const SOAK: Millis = Millis::from_millis(10 * 60_000);

/// Shot length in the go/no-go.
const SHOT: Millis = Millis::from_millis(30_000);

/// The brew pressure of both built-in profiles.
pub const TARGET: Bar = Bar::new(9.0);

/// The pressure step: 9 bar at once, with the most flow the brewing envelope
/// allows (8 mL/s, the D-082 pre-infusion fill).
const STEP: Profile = {
    let mut phases = [None; MAX_PHASES];
    phases[0] = Some(Phase {
        ceilings: Ceilings {
            pressure: TARGET,
            flow: MlPerSec::new(8.0),
        },
        ramp: Millis::from_millis(0),
        exit: Exit::NEVER,
    });
    Profile {
        id: ProfileId(u8::MAX),
        phases,
    }
};

/// Pressure counts as reached within this, the go/no-go's steady tolerance…
const REACHED: BarDelta = BarDelta::new(0.2);
/// …and as steady this long after that, once the overshoot has passed.
const SETTLE: Millis = Millis::from_millis(2_000);

/// Lowest and highest deviation from a target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing<T> {
    /// Furthest below the target (negative) or least above it.
    pub low: T,
    /// Furthest above the target.
    pub high: T,
}

/// Temperature figures of one cold warm-up and one shot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperature {
    /// Highest puck temperature during warm-up, above the setpoint.
    pub overshoot: CelsiusDelta,
    /// Puck temperature against the setpoint during a 30 s shot.
    pub shot: Swing<CelsiusDelta>,
}

/// Pressure figures of one rise to a target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pressure {
    /// Highest pressure above the target once the rise has started.
    pub overshoot: BarDelta,
    /// Pressure against the target from [`SETTLE`] after reaching it.
    pub steady: Swing<BarDelta>,
}

/// Warms a cold machine up, lets it settle, then pulls one shot with `profile`. Returns the
/// records of the warm-up and of the shot.
///
/// # Panics
/// If the machine isn't ready for a shot after the soak.
pub fn warm_up_and_shot(profile: Profile) -> (Vec<Record>, Vec<Record>) {
    let mut sim = Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS);
    sim.profile = profile;
    let warm_up = sim.run(SOAK);
    sim.set_puck(Some(PLACEHOLDER_PUCK));
    sim.rockers.brew = true;
    let shot = sim.run(SHOT);
    assert!(
        shot.iter().all(|r| r.state == MachineState::Brewing),
        "not a shot: {:?}",
        shot.iter().map(|r| r.state).next_back()
    );
    (warm_up, shot)
}

/// A 0 → 9 bar step into an already soaked puck, the hardest start: nothing
/// to fill, so the pressure rises as fast as the pump can make it. Done cold,
/// with the setpoint at room temperature so the machine is ready, because a
/// warm sealed boiler doesn't start at 0 bar (D-088).
///
/// # Panics
/// If the cold machine doesn't start a shot.
pub fn pressure_step() -> Vec<Record> {
    let mut sim = Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS);
    sim.profile = STEP;
    sim.setpoint = ROOM;
    sim.set_puck(Some(Puck {
        fill: Millilitres::new(0.0),
        ..PLACEHOLDER_PUCK
    }));
    // Self-test, then in band: a flick starts a shot only after both.
    sim.run_until(SHOT, |r| r.state == MachineState::AtBrewTemp)
        .expect("in band at room temperature");
    sim.rockers.brew = true;
    sim.run(SHOT)
}

/// The pressure figures of a shot or step toward `target`, or `None` if it
/// never got there.
pub fn pressure(records: &[Record], target: Bar) -> Option<Pressure> {
    // A warm boiler starts above the target; the rise starts below it.
    let rise = records.iter().position(|r| r.pressure < target - REACHED)?;
    let rise = records.get(rise..)?;
    let reached = rise.iter().find(|r| r.pressure >= target - REACHED)?.t;
    let deviations = |from| {
        extremes(
            rise.iter()
                .filter(move |r| r.t >= from)
                .map(|r| (r.pressure - target).get()),
        )
    };
    let (low, high) = deviations(reached + SETTLE);
    Some(Pressure {
        overshoot: BarDelta::new(deviations(reached).1),
        steady: Swing {
            low: BarDelta::new(low),
            high: BarDelta::new(high),
        },
    })
}

/// The temperature figures of those records.
pub fn temperature(warm_up: &[Record], shot: &[Record]) -> Temperature {
    Temperature {
        overshoot: puck_swing(warm_up).high,
        shot: puck_swing(shot),
    }
}

fn puck_swing(records: &[Record]) -> Swing<CelsiusDelta> {
    let (low, high) = extremes(records.iter().map(|r| (r.puck - SETPOINT).get()));
    Swing {
        low: CelsiusDelta::new(low),
        high: CelsiusDelta::new(high),
    }
}

/// The smallest and largest of some values.
fn extremes(values: impl Iterator<Item = f32>) -> (f32, f32) {
    values.fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), v| {
        (low.min(v), high.max(v))
    })
}

/// How long the steam knob stays open to milk (P6 go/no-go).
const STEAMING: Millis = Millis::from_millis(45_000);

/// How long steam stands ready with the knob closed (P6 go/no-go).
const KNOB_CLOSED: Millis = Millis::from_millis(15 * 60_000);

/// Long enough for any one thing a steam session waits for.
const PATIENCE: Millis = Millis::from_millis(10 * 60_000);

/// A warm machine in steam mode with steam ready: the steam rocker goes on,
/// and the knob is opened for 2 s when the LED asks for it (L-17 trapped
/// water). Also returns the records since the rocker.
///
/// # Panics
/// If the LED never asks for the knob or steam is never ready.
pub fn steam_ready() -> (Sim, Vec<Record>) {
    let mut sim = Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS);
    sim.run(SOAK);
    sim.rockers.steam = true;
    let mut records = sim
        .run_until(PATIENCE, |r| r.leds.steam)
        .expect("a full boiler makes the LED ask for the knob");
    sim.knob = true;
    records.extend(sim.run(Millis::from_millis(2_000)));
    sim.knob = false;
    records.extend(
        sim.run_until(PATIENCE, |r| r.state == MachineState::Steaming)
            .expect("steam gets ready"),
    );
    (sim, records)
}

/// One flick that flushes a steam-hot boiler until it reads the setpoint or
/// L-26 (flush volume) ends the flush. Returns the records.
///
/// # Panics
/// If neither happens.
pub fn flush_after_steam(sim: &mut Sim) -> Vec<Record> {
    sim.rockers.brew = true;
    let flush = sim
        .run_until(PATIENCE, |r| {
            r.boiler_tc <= SETPOINT || r.state == MachineState::Adjusting
        })
        .expect("a flush cools the boiler or ends");
    sim.rockers.brew = false;
    flush
}

/// Steam figures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Steam {
    /// From the steam rocker to steam ready, the knob included.
    pub ready_after: Millis,
    /// Pressure against the target over 15 min with the knob closed.
    pub closed: Swing<BarDelta>,
    /// Highest boiler temperature in those 15 min.
    pub hottest: Celsius,
    /// What the machine counts as steam used over those 15 min, although none
    /// was: the group warming up.
    pub closed_estimate: Grams,
    /// Pressure against the target over 45 s with the knob open.
    pub open: Swing<BarDelta>,
    /// Steam that left during one session with 45 s of steaming…
    pub left: Grams,
    /// …and the machine's estimate of it.
    pub estimate: Grams,
    /// From the steam rocker going off to brew temperature, with a flush.
    pub back_to_brew: Millis,
}

/// One steam session, and one with the knob left closed.
///
/// # Panics
/// If the machine never gets back to brew temperature.
pub fn steam() -> Steam {
    let against_target = |records: &[Record]| {
        let (low, high) = extremes(
            records
                .iter()
                .map(|r| (r.pressure - STEAM_TARGET_DEFAULT).get()),
        );
        Swing {
            low: BarDelta::new(low),
            high: BarDelta::new(high),
        }
    };

    let (mut idle, _) = steam_ready();
    let closed = idle.run(KNOB_CLOSED);
    let hottest = extremes(closed.iter().map(|r| r.boiler_tc.get())).1;

    let (mut sim, heat_up) = steam_ready();
    let ready = heat_up
        .iter()
        .find(|r| r.state == MachineState::Steaming)
        .expect("steam_ready waits for it");
    // The time to fetch the milk.
    sim.run(Millis::from_millis(20_000));
    sim.knob = true;
    let open = sim.run(STEAMING);
    sim.knob = false;
    let end = open[open.len() - 1];

    sim.rockers.steam = false;
    let off = sim.step();
    flush_after_steam(&mut sim);
    let back = sim
        .run_until(PATIENCE, |r| r.state == MachineState::AtBrewTemp)
        .expect("back at brew temperature");

    Steam {
        ready_after: ready.t - heat_up[0].t,
        closed: against_target(&closed),
        hottest: Celsius::new(hottest),
        closed_estimate: closed[closed.len() - 1].steam_used - closed[0].steam_used,
        open: against_target(&open),
        left: end.steam_left,
        estimate: end.steam_used,
        back_to_brew: back[back.len() - 1].t - off.t,
    }
}
