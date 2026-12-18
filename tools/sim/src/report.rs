//! The P1 go/no-go figures from the simulation. **Provisional** while the
//! plant parameters are placeholders: they show what the controllers do with
//! a plausible machine, not with this one.

use proto::MachineState;
use units::{CelsiusDelta, Millis};

use crate::{Record, Sim, PLACEHOLDER_BOILER, SETPOINT};

/// Long enough after power-on for the warm-up overshoot to pass and the
/// boiler to settle.
const SOAK: Millis = Millis::from_millis(10 * 60_000);

/// Shot length in the go/no-go.
const SHOT: Millis = Millis::from_millis(30_000);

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

/// Warms a cold machine up, lets it settle, then pulls one shot. Returns the
/// records of the warm-up and of the shot.
///
/// # Panics
/// If the machine isn't ready for a shot after the soak.
pub fn warm_up_and_shot() -> (Vec<Record>, Vec<Record>) {
    let mut sim = Sim::cold(PLACEHOLDER_BOILER);
    let warm_up = sim.run(SOAK);
    sim.rockers.brew = true;
    let shot = sim.run(SHOT);
    assert!(
        shot.iter().all(|r| r.state == MachineState::Brewing),
        "not a shot: {:?}",
        shot.iter().map(|r| r.state).next_back()
    );
    (warm_up, shot)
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
