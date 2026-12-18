//! Pour tests. The pump is a test value: 1 rpm moves 1 mL/s, 2 mL/s slip per
//! bar, so the arithmetic is exact.

use proto::ProfileId;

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
fn the_pumped_volume_adds_up_from_speed_and_pressure() {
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
fn an_unusable_reading_adds_no_volume_and_does_not_count_its_time_later() {
    let good = inputs(MachineState::Brewing);
    let nan = Some(f32::NAN);
    for (pressure, speed) in [
        (None, Some(5.5)),
        (nan, Some(5.5)),
        (Some(0.25), None),
        (Some(0.25), nan),
        (Some(0.25), Some(f32::INFINITY)),
    ] {
        let bad = Inputs {
            pressure: pressure.map(Bar::new),
            speed: speed.map(Rpm::new),
            ..good
        };
        let mut pour = Pour::new();
        pour.step(at(0), &PARAMS, &good);
        pour.step(at(1_000), &PARAMS, &bad);
        pour.step(at(2_000), &PARAMS, &good);
        let record = pour.record().expect("a shot is running");
        assert_eq!(record.pumped, Millilitres::new(5.0), "{bad:?}");
    }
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
    i.speed = Some(Rpm::new(20.0));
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
