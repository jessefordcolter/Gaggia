//! Moving water (P1.7): one [`Pour`] runs every shot, flush and hot-water
//! draw, so the firmware and the simulator share the logic.
//!
//! In each control step, before [`crate::machine::Machine::step`]:
//!
//! ```text
//! state ─▶ ceilings ─────────▶ pressure / flow controller ─▶ pump demand
//!            ▲ profile engine (a shot) or FLUSH (flush, hot water)
//!            └ pumped volume ◀─ pump model ◀─ tacho speed, pressure
//! ```
//!
//! The state machine still decides what may run and the supervisor gates it;
//! a pump demand from here is only a wish.
//!
//! A shot without a puck goes on as a flush (D-089 flushing): the controller
//! and the volume carry on, the profile and the record are dropped.
//!
//! The caller reads [`Pour::record`] in the step that reports
//! [`proto::Event::ShotEnded`].

use proto::{MachineState, ShotRecord};
use units::{Bar, Celsius, Grams, Instant, Millilitres, MlPerSec, Rpm};

use crate::profile::{self, Profile, Shot};
use crate::water::{self, Ceilings};

#[cfg(test)]
mod tests;

/// A flush: gentle and steady (§3.6, D-089 flushing). Starting values
/// approved by the owner 2026-12-18. The flow warms a cup in reasonable time;
/// the low pressure spares a puck that is in place by mistake. Both are
/// judged again on the machine in P5. Hot water uses them too, until V-10
/// (stock hot-water behavior) is measured.
pub const FLUSH: Ceilings = Ceilings {
    pressure: Bar::new(3.0),
    flow: MlPerSec::new(3.0),
};

/// What a pour reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs<'a> {
    /// [`crate::machine::Machine::state`].
    pub state: MachineState,
    /// The selected profile. Read only when a shot starts.
    pub profile: &'a Profile,
    /// Brew setpoint at the puck, for the record. Read only when a shot starts.
    pub setpoint: Celsius,
    /// Boiler-side pressure; `None` when invalid.
    pub pressure: Option<Bar>,
    /// Pump speed from the tacho; `None` when unknown.
    pub speed: Option<Rpm>,
    /// Weight in the cup; `None` without a scale.
    pub weight: Option<Grams>,
}

/// One step's result. The fields go into [`crate::safety::Demand`] and
/// [`crate::machine::Inputs`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    /// Pump speed wanted.
    pub pump: Rpm,
    /// The pressure ceiling it works to (invariant 2).
    pub pressure_limit: Bar,
    /// The profile's last phase has ended.
    pub shot_done: bool,
    /// There is no puck (D-089 flushing).
    pub no_puck: bool,
}

impl Output {
    /// No water wanted.
    const IDLE: Self = Self {
        pump: Rpm::new(0.0),
        pressure_limit: Bar::new(0.0),
        shot_done: false,
        no_puck: false,
    };
}

/// Runs the water. One per machine; step it every control step.
#[derive(Debug, Clone, Default)]
pub struct Pour {
    /// `None` in the states that move no water.
    run: Option<Run>,
}

/// Water from one flick of the brew rocker.
#[derive(Debug, Clone)]
struct Run {
    controller: water::Controller,
    began: Instant,
    last: Instant,
    pumped: Millilitres,
    weight: Option<Grams>,
    /// `None` for a flush or hot water.
    shot: Option<(Shot, Celsius)>,
}

impl Run {
    fn new(now: Instant, i: &Inputs) -> Self {
        Self {
            controller: water::Controller::new(),
            began: now,
            last: now,
            pumped: Millilitres::new(0.0),
            weight: None,
            shot: (i.state == MachineState::Brewing)
                .then(|| (Shot::new(now, *i.profile), i.setpoint)),
        }
    }
}

impl Pour {
    /// No water running.
    pub const fn new() -> Self {
        Self { run: None }
    }

    /// One control step.
    pub fn step(&mut self, now: Instant, p: &water::Params, i: &Inputs) -> Output {
        if !matches!(
            i.state,
            MachineState::Brewing | MachineState::Flushing | MachineState::HotWater
        ) {
            self.run = None;
            return Output::IDLE;
        }
        let run = self.run.get_or_insert_with(|| Run::new(now, i));
        if i.state != MachineState::Brewing {
            run.shot = None;
        }

        // An unusable reading adds nothing; L-25 and L-14 act on a lasting one.
        if let (Some(speed), Some(pressure)) = (
            i.speed.filter(|n| n.get().is_finite()),
            i.pressure.filter(|p| p.get().is_finite()),
        ) {
            run.pumped = run.pumped + p.pump.flow(speed, pressure) * (now - run.last);
        }
        run.last = now;
        run.weight = i.weight;

        let (ceilings, shot_done, no_puck) = match &mut run.shot {
            Some((shot, _)) => {
                let step = shot.step(
                    now,
                    &profile::Inputs {
                        pressure: i.pressure,
                        pumped: run.pumped,
                        weight: i.weight,
                    },
                );
                (step.ceilings, step.done, step.no_puck)
            }
            None => (FLUSH, false, false),
        };
        let pump = run.controller.step(
            now,
            p,
            &water::Inputs {
                ceilings,
                pressure: i.pressure,
                speed: i.speed,
            },
        );
        Output {
            pump,
            pressure_limit: ceilings.clamped_pressure(),
            shot_done,
            no_puck,
        }
    }

    /// The running shot so far, or `None` if no shot is running.
    pub fn record(&self) -> Option<ShotRecord> {
        let run = self.run.as_ref()?;
        let (shot, setpoint) = run.shot.as_ref()?;
        Some(ShotRecord {
            profile: shot.profile().id,
            setpoint: *setpoint,
            duration: run.last - run.began,
            pumped: run.pumped,
            peak_pressure: shot.peak_pressure(),
            weight: run.weight,
            weighed_dose: None,
            approved: false,
        })
    }
}
