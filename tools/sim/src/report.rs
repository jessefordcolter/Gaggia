//! The P1 go/no-go figures from the simulation. **Provisional** while the
//! plant parameters are placeholders: they show what the controllers do with
//! a plausible machine, not with this one.

use proto::{MachineState, ProfileId};
use units::{Bar, BarDelta, CelsiusDelta, Millilitres, Millis, MlPerSec};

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
