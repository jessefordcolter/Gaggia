//! Moving water (P1.7): one [`Pour`] runs every shot, flush, hot-water draw
//! and boiler fill (P1.12), so the firmware and the simulator share the logic.
//!
//! In each control step, before [`crate::machine::Machine::step`]:
//!
//! ```text
//! state ─▶ ceilings ─────────▶ pressure / flow controller ─▶ pump demand
//!            ▲ profile engine (a shot) or FLUSH (flush, hot water)
//!            └ pumped volume ◀─ flow estimate ([`crate::flow`])
//! ```
//!
//! The state machine still decides what may run and the supervisor gates it;
//! a pump demand from here is only a wish.
//!
//! A shot without a puck goes on as a flush (D-089 flushing): the controller
//! and the volume carry on, the profile and the record are dropped.
//!
//! # Empty tank (L-13 dry run)
//!
//! An empty tank and an open group look the same: water counted, no pressure.
//! So L-13 is judged only in a shot whose puck has been recognized (D-101).
//! A flush instead ends by volume, L-26. While filling, the boiler is sealed
//! (D-103): L-13 counts until it is full.
//!
//! The caller reads [`Pour::record`] in the step that reports
//! [`proto::Event::ShotEnded`].

use proto::{FaultCode, MachineState, ShotRecord};
use units::{Bar, Celsius, Grams, Instant, Millilitres, MlPerSec, Rpm};

use crate::flow::Volume;
use crate::limits::{DRY_RUN_PRESSURE, DRY_RUN_VOLUME, FLUSH_VOLUME};
use crate::profile::{self, Profile, Shot};
use crate::safety::FaultSet;
use crate::water::{self, Ceilings};

#[cfg(test)]
mod tests;

/// A flush: gentle and steady (§3.6, D-089 flushing). Starting values
/// approved by the owner 2026-12-18. The flow warms a cup in reasonable time;
/// the low pressure spares a puck that is in place by mistake. Both are
/// judged again on the machine in P5. Filling the boiler uses them too (D-103),
/// and hot water until V-10 (stock hot-water behavior) is measured.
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
    /// [`crate::machine::Machine::filling`].
    pub filling: bool,
    /// Water missing from the boiler, as far as known
    /// ([`crate::heat::Output::steam_used`]). Read only when filling starts.
    pub missing: Grams,
    /// Pump speed from the tacho; `None` when unknown.
    pub speed: Option<Rpm>,
    /// Water going into the boiler now ([`crate::flow::estimate`]).
    pub flow: MlPerSec,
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
    /// The flush has reached L-26 (flush volume).
    pub flush_done: bool,
    /// F07 (dry run) while L-13 finds it, for
    /// [`crate::machine::Inputs::reported`].
    pub reported: FaultSet,
}

impl Output {
    /// No water wanted.
    const IDLE: Self = Self {
        pump: Rpm::new(0.0),
        pressure_limit: Bar::new(0.0),
        shot_done: false,
        no_puck: false,
        flush_done: false,
        reported: FaultSet::EMPTY,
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
    volume: Volume,
    /// Pumped since the pressure was last at L-13's level, or since the puck
    /// was recognized.
    without_pressure: Volume,
    weight: Option<Grams>,
    /// Filling the sealed boiler: the water that was missing at the start.
    filling: Option<Millilitres>,
    /// `None` unless it is a shot.
    shot: Option<(Shot, Celsius)>,
}

impl Run {
    fn new(now: Instant, i: &Inputs) -> Self {
        Self {
            controller: water::Controller::new(),
            began: now,
            last: now,
            volume: Volume::new(now),
            without_pressure: Volume::new(now),
            weight: None,
            // 1 g of steam was 1 mL of water.
            filling: i.filling.then(|| Millilitres::new(i.missing.get())),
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
        let pouring = matches!(
            i.state,
            MachineState::Brewing | MachineState::Flushing | MachineState::HotWater
        );
        if !pouring && !i.filling {
            self.run = None;
            return Output::IDLE;
        }
        // A flick during a fill starts a new count.
        if self
            .run
            .as_ref()
            .is_some_and(|r| r.filling.is_some() != i.filling)
        {
            self.run = None;
        }
        let run = self.run.get_or_insert_with(|| Run::new(now, i));
        if i.state != MachineState::Brewing {
            run.shot = None;
        }

        let pumped = run.volume.add(now, i.flow);
        run.last = now;
        run.weight = i.weight;

        let mut puck = false;
        let (ceilings, shot_done, no_puck) = match &mut run.shot {
            Some((shot, _)) => {
                let step = shot.step(
                    now,
                    &profile::Inputs {
                        pressure: i.pressure,
                        pumped,
                        weight: i.weight,
                    },
                );
                puck = step.puck;
                (step.ceilings, step.done, step.no_puck)
            }
            None => (FLUSH, false, false),
        };
        // An unusable pressure counts no flow, so it neither adds nor resets.
        let mut reported = FaultSet::EMPTY;
        let dry_fill = run
            .filling
            .is_some_and(|missing| pumped > missing + DRY_RUN_VOLUME);
        if dry_fill {
            reported.insert(FaultCode::DryRun);
        }
        if !puck || i.pressure.is_some_and(|p| p >= DRY_RUN_PRESSURE) {
            run.without_pressure = Volume::new(now);
        } else if run.without_pressure.add(now, i.flow) > DRY_RUN_VOLUME {
            reported.insert(FaultCode::DryRun);
        }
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
            flush_done: i.state == MachineState::Flushing && pumped >= FLUSH_VOLUME,
            reported,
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
            pumped: run.volume.pumped(),
            peak_pressure: shot.peak_pressure(),
            weight: run.weight,
            weighed_dose: None,
            approved: false,
        })
    }
}
