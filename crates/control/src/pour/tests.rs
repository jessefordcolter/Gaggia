//! Pour tests. The pump is a test value: 1 rpm moves 1 mL/s, 2 mL/s slip per
//! bar, so the arithmetic is exact.

use proto::ProfileId;

use units::Millilitres;

use super::*;
use crate::limits::BREW_PRESSURE_CEILING;
use crate::profile::{Exit, DEFAULT, FLAT_9_BAR};
use crate::water::{Gains, Params, PumpModel};

const NO_GAINS: Gains = Gains { kp: 0.0, ki: 0.0 };
const PARAMS: Params = Params {
    pump: PumpModel {
        ml_per_rev: 60.0,
        offset: MlPerSec::new(0.0),
        slip_per_bar: 2.0,
    },
    pressure: NO_GAINS,
    flow: NO_GAINS,
};
const SETPOINT: Celsius = Celsius::new(93.0);

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

/// 0.25 bar and 5.5 rpm: 5 mL/s.
fn inputs(state: MachineState) -> Inputs<'static> {
    Inputs {
        state,
        profile: &FLAT_9_BAR,
        setpoint: SETPOINT,
        pressure: Some(Bar::new(0.25)),
        speed: Some(Rpm::new(5.5)),
        flow: MlPerSec::new(5.0),
        filling: false,
        missing: Grams::new(0.0),
        weight: None,
    }
}

#[test]
fn only_the_states_that_move_water_ask_for_the_pump() {
    use MachineState::*;
    for state in [
        SelfTest, Standby, Adjusting, AtBrewTemp, SteamHeat, Steaming, Fault,
    ] {
        let out = Pour::new().step(at(0), &PARAMS, &inputs(state));
        assert_eq!(out, Output::IDLE, "{state:?}");
    }
    for state in [Brewing, Flushing, HotWater] {
        let out = Pour::new().step(at(0), &PARAMS, &inputs(state));
        assert!(out.pump > Rpm::new(0.0), "{state:?}");
    }
}

#[test]
fn a_shot_works_to_the_profile_and_a_flush_or_hot_water_to_the_flush_ceilings() {
    let limit = |state, profile| {
        let i = Inputs {
            profile,
            ..inputs(state)
        };
        Pour::new().step(at(0), &PARAMS, &i).pressure_limit
    };
    assert_eq!(limit(MachineState::Brewing, &FLAT_9_BAR), Bar::new(9.0));
    assert_eq!(limit(MachineState::Brewing, &DEFAULT), Bar::new(3.0));
    for state in [MachineState::Flushing, MachineState::HotWater] {
        assert_eq!(limit(state, &FLAT_9_BAR), FLUSH.pressure, "{state:?}");
    }
}

#[test]
fn a_profile_above_l01_asks_for_l01() {
    let mut high = FLAT_9_BAR;
    if let Some(phase) = &mut high.phases[0] {
        phase.ceilings.pressure = Bar::new(12.0);
    }
    let i = Inputs {
        profile: &high,
        ..inputs(MachineState::Brewing)
    };
    let out = Pour::new().step(at(0), &PARAMS, &i);
    assert_eq!(out.pressure_limit, BREW_PRESSURE_CEILING);
}

#[test]
fn the_pumped_volume_adds_up_over_the_shot() {
    let mut pour = Pour::new();
    let i = inputs(MachineState::Brewing);
    for ms in [1_000, 1_500, 3_000] {
        pour.step(at(ms), &PARAMS, &i);
    }
    let record = pour.record().expect("a shot is running");
    // 2 s at 5 mL/s.
    assert_eq!(record.pumped, Millilitres::new(10.0));
    assert_eq!(record.duration.as_millis(), 2_000);
}

#[test]
fn a_shot_without_a_puck_becomes_a_flush_without_a_record() {
    let mut pour = Pour::new();
    let brewing = inputs(MachineState::Brewing);
    assert!(!pour.step(at(0), &PARAMS, &brewing).no_puck);
    assert!(!pour.step(at(4_000), &PARAMS, &brewing).no_puck);
    // 25 mL at 0.25 bar.
    assert!(pour.step(at(5_000), &PARAMS, &brewing).no_puck);

    let out = pour.step(at(5_010), &PARAMS, &inputs(MachineState::Flushing));
    assert_eq!(out.pressure_limit, FLUSH.pressure);
    assert!(!out.no_puck);
    assert_eq!(pour.record(), None);
}

#[test]
fn the_shot_is_done_when_its_profile_ends() {
    let mut short = FLAT_9_BAR;
    if let Some(phase) = &mut short.phases[0] {
        phase.exit = Exit {
            weight: Some(Grams::new(36.0)),
            ..Exit::NEVER
        };
    }
    let mut pour = Pour::new();
    let mut i = Inputs {
        profile: &short,
        weight: Some(Grams::new(35.0)),
        ..inputs(MachineState::Brewing)
    };
    assert!(!pour.step(at(0), &PARAMS, &i).shot_done);
    i.weight = Some(Grams::new(36.0));
    assert!(pour.step(at(10), &PARAMS, &i).shot_done);
}

#[test]
fn the_record_holds_what_was_measured_and_waits_for_the_owner() {
    let mut pour = Pour::new();
    let mut i = inputs(MachineState::Brewing);
    pour.step(at(1_000), &PARAMS, &i);
    i.pressure = Some(Bar::new(9.0));
    i.flow = MlPerSec::new(2.0);
    i.weight = Some(Grams::new(1.5));
    // Changed during the shot: they count from the next one.
    i.profile = &DEFAULT;
    i.setpoint = Celsius::new(90.0);
    pour.step(at(2_000), &PARAMS, &i);
    assert_eq!(
        pour.record(),
        Some(ShotRecord {
            profile: ProfileId(1),
            setpoint: SETPOINT,
            duration: units::Millis::from_millis(1_000),
            pumped: Millilitres::new(2.0),
            peak_pressure: Some(Bar::new(9.0)),
            weight: Some(Grams::new(1.5)),
            weighed_dose: None,
            approved: false,
        })
    );
}

#[test]
fn every_shot_starts_from_nothing() {
    let mut pour = Pour::new();
    pour.step(at(0), &PARAMS, &inputs(MachineState::Brewing));
    pour.step(at(1_000), &PARAMS, &inputs(MachineState::Brewing));
    pour.step(at(1_010), &PARAMS, &inputs(MachineState::AtBrewTemp));
    assert_eq!(pour.record(), None);
    pour.step(at(9_000), &PARAMS, &inputs(MachineState::Brewing));
    let record = pour.record().expect("a shot is running");
    assert_eq!(record.pumped, Millilitres::new(0.0));
    assert_eq!(record.duration.as_millis(), 0);
}

/// Runs a shot that reaches 25 mL at `recognized` bar, then goes on at
/// `after` bar; returns the volume pumped after that when F07 is reported.
fn dry_after(recognized: f32, after: Option<f32>) -> Option<f32> {
    let mut pour = Pour::new();
    let at_bar = |p: Option<f32>| Inputs {
        pressure: p.map(Bar::new),
        ..inputs(MachineState::Brewing)
    };
    pour.step(at(0), &PARAMS, &at_bar(Some(recognized)));
    pour.step(at(5_000), &PARAMS, &at_bar(Some(recognized)));
    (1..=200)
        .find(|n| {
            let out = pour.step(at(5_000 + n * 100), &PARAMS, &at_bar(after));
            out.reported == FaultSet::of(FaultCode::DryRun)
        })
        // 0.5 mL per step.
        .map(|n| n as f32 * 0.5)
}

#[test]
fn a_shot_that_loses_its_pressure_is_a_dry_run_past_l13() {
    assert_eq!(dry_after(9.0, Some(0.25)), Some(40.5));
}

#[test]
fn a_shot_with_pressure_or_without_a_puck_is_never_a_dry_run() {
    assert_eq!(dry_after(9.0, Some(DRY_RUN_PRESSURE.get())), None);
    // An open group looks the same as an empty tank (D-101).
    assert_eq!(dry_after(0.25, Some(0.25)), None);
}

#[test]
fn pressure_in_between_starts_the_dry_run_volume_over() {
    let mut pour = Pour::new();
    // 30 mL without pressure, a moment at 9 bar, 30 mL again.
    for (ms, p) in [
        (0, 9.0),
        (5_000, 9.0),
        (11_000, 0.0),
        (11_010, 9.0),
        (17_010, 0.0),
    ] {
        let i = Inputs {
            pressure: Some(Bar::new(p)),
            ..inputs(MachineState::Brewing)
        };
        assert_eq!(
            pour.step(at(ms), &PARAMS, &i).reported,
            FaultSet::EMPTY,
            "{ms}"
        );
    }
}

#[test]
fn a_flush_is_done_at_l26_and_hot_water_is_not() {
    let done = |state, ms| {
        let mut pour = Pour::new();
        pour.step(at(0), &PARAMS, &inputs(state));
        pour.step(at(ms), &PARAMS, &inputs(state)).flush_done
    };
    // 5 mL/s.
    assert!(!done(MachineState::Flushing, 19_900));
    assert!(done(MachineState::Flushing, 20_000));
    assert!(!done(MachineState::HotWater, 60_000));
    assert!(!done(MachineState::Brewing, 60_000));
}

#[test]
fn a_flush_that_began_as_a_shot_counts_from_the_rocker() {
    let mut pour = Pour::new();
    pour.step(at(0), &PARAMS, &inputs(MachineState::Brewing));
    pour.step(at(5_000), &PARAMS, &inputs(MachineState::Brewing));
    let flushing = inputs(MachineState::Flushing);
    assert!(!pour.step(at(19_900), &PARAMS, &flushing).flush_done);
    assert!(pour.step(at(20_000), &PARAMS, &flushing).flush_done);
}

/// Filling, 0.9 bar: not full, though above L-13's pressure in a shot.
fn filling(missing: f32) -> Inputs<'static> {
    Inputs {
        filling: true,
        missing: Grams::new(missing),
        pressure: Some(Bar::new(0.9)),
        ..inputs(MachineState::Adjusting)
    }
}

#[test]
fn filling_runs_the_pump_to_the_flush_ceilings() {
    let out = Pour::new().step(at(0), &PARAMS, &filling(0.0));
    assert!(out.pump > Rpm::new(0.0));
    assert_eq!(out.pressure_limit, FLUSH.pressure);
}

#[test]
fn a_boiler_that_does_not_fill_is_a_dry_run_past_the_missing_water_and_l13() {
    for missing in [0.0, 20.0] {
        let mut pour = Pour::new();
        // 0.5 mL per step. What was missing is read once, at the start.
        let dry = (0..=400).find(|n| {
            let i = filling(if *n == 0 { missing } else { 99.0 });
            pour.step(at(n * 100), &PARAMS, &i).reported == FaultSet::of(FaultCode::DryRun)
        });
        let ml = dry.map(|n| n as f32 * 0.5);
        assert_eq!(ml, Some(missing + 40.5), "{missing}");
    }
}

#[test]
fn a_flush_started_during_a_fill_counts_from_its_own_flick() {
    let mut pour = Pour::new();
    let flushing = inputs(MachineState::Flushing);
    pour.step(at(0), &PARAMS, &filling(0.0));
    pour.step(at(8_000), &PARAMS, &filling(0.0));
    pour.step(at(8_010), &PARAMS, &flushing);
    // 40 mL filled and 60 mL flushed: neither L-13 nor L-26 yet.
    let out = pour.step(at(20_010), &PARAMS, &flushing);
    assert_eq!(out.reported, FaultSet::EMPTY);
    assert!(!out.flush_done);
    // And a fill after it starts over again.
    let out = pour.step(at(20_020), &PARAMS, &filling(0.0));
    assert_eq!(out.reported, FaultSet::EMPTY);
}
