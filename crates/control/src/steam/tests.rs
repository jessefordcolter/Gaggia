//! Steam controller tests.

use units::{Grams, JoulesPerKelvin, MlPerSec, Watts, WattsPerKelvin};

use super::*;
use crate::heat::BoilerEnergy;
use crate::limits::STEAM_TARGET_DEFAULT;

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

fn inputs(boiler: f32, pressure: f32) -> Inputs {
    Inputs {
        target: STEAM_TARGET_DEFAULT,
        boiler_tc: Some(Celsius::new(boiler)),
        pressure: Some(Bar::new(pressure)),
    }
}

/// The first step of a new controller.
fn first(i: Inputs) -> Output {
    Controller::new().step(at(0), &i)
}

fn steam_at(t: f32) -> f32 {
    saturation_pressure(Celsius::new(t)).get()
}

#[test]
fn the_steam_table_is_exact_at_its_points_and_straight_between_them() {
    for (t, bar) in [(105.0, 0.196), (135.0, 2.119), (170.0, 6.909)] {
        assert!((steam_at(t) - bar).abs() < 1e-5, "{t}");
    }
    assert!((steam_at(137.5) - 2.3605).abs() < 1e-5);
}

#[test]
fn the_steam_table_holds_its_ends() {
    for t in [-5.0, 20.0, 99.0] {
        assert_eq!(steam_at(t), 0.0, "{t}");
    }
    assert!((steam_at(400.0) - 6.909).abs() < 1e-5);
}

#[test]
fn the_heater_is_on_below_the_target_and_off_at_it() {
    assert!(first(inputs(120.0, 0.97)).heater);
    assert!(!first(inputs(134.0, 2.0)).heater);
    assert!(first(inputs(134.0, 1.99)).heater);
}

#[test]
fn a_full_boiler_keeps_heating_although_its_pressure_is_far_above_the_target() {
    // D-088 (the relief valve releases expanding water).
    assert!(first(inputs(100.0, 11.0)).heater);
    assert!(!first(inputs(134.0, 11.0)).heater);
}

#[test]
fn the_heater_stays_off_from_the_temperature_cap_whatever_the_pressure() {
    // L-06 (boiler temperature cap).
    assert!(first(inputs(154.75, 0.0)).heater);
    assert!(!first(inputs(155.0, 0.0)).heater);
    assert!(!first(inputs(160.0, 0.0)).heater);
}

#[test]
fn the_cap_cuts_the_heater_within_a_window() {
    let mut c = Controller::new();
    assert!(c.step(at(0), &inputs(154.75, 0.0)).heater);
    assert!(!c.step(at(10), &inputs(155.0, 0.0)).heater);
}

#[test]
fn the_heater_changes_only_once_per_window() {
    let mut c = Controller::new();
    assert!(c.step(at(0), &inputs(134.0, 1.99)).heater);
    assert!(c.step(at(990), &inputs(134.0, 2.1)).heater);
    assert!(!c.step(at(1_000), &inputs(134.0, 2.1)).heater);
    assert!(!c.step(at(1_990), &inputs(134.0, 1.9)).heater);
    assert!(c.step(at(2_000), &inputs(134.0, 1.9)).heater);
}

#[test]
fn an_invalid_reading_never_asks_for_more_than_the_other_one_allows() {
    for bad in [None, Some(f32::NAN), Some(f32::INFINITY)] {
        // No temperature: no heat at all.
        let mut i = inputs(0.0, 0.0);
        i.boiler_tc = bad.map(Celsius::new);
        let out = first(i);
        assert!(!out.heater && !out.ready && !out.trapped_water, "{bad:?}");
        // No pressure: heat up to steam temperature, never ready.
        for (t, heater) in [(120.0, true), (134.0, false)] {
            let mut i = inputs(t, 0.0);
            i.pressure = bad.map(Bar::new);
            let out = first(i);
            assert_eq!(out.heater, heater, "{bad:?} {t}");
            assert!(!out.ready && !out.trapped_water, "{bad:?}");
        }
    }
}

#[test]
fn a_target_outside_l05_counts_as_the_nearest_end() {
    // L-05 (steam pressure target): 1.0 to 2.5 bar, ≈ 120.4 to 139 °C.
    let heats = |target, boiler, pressure| {
        first(Inputs {
            target: Bar::new(target),
            ..inputs(boiler, pressure)
        })
        .heater
    };
    for target in [0.0, 1.0] {
        assert!(heats(target, 121.0, 0.99), "{target}");
        assert!(!heats(target, 121.0, 1.0), "{target}");
    }
    for target in [2.5, 9.0] {
        assert!(heats(target, 139.5, 2.49), "{target}");
        assert!(!heats(target, 139.5, 2.5), "{target}");
    }
    assert!(!heats(f32::NAN, 120.0, 0.0));
}

#[test]
fn steam_is_ready_only_when_the_boiler_is_hot_enough_to_make_it() {
    // 1.5 bar of steam is 127.5 °C.
    assert!(!first(inputs(127.0, 2.0)).ready);
    assert!(first(inputs(128.0, 2.0)).ready);
}

#[test]
fn pressure_above_steam_by_more_than_l17_is_trapped_water_and_not_ready() {
    // L-17 (trapped water or air): steam at 134 °C is 2.033 bar.
    for (pressure, trapped) in [(2.0, false), (3.0, false), (3.1, true), (11.0, true)] {
        let out = first(inputs(134.0, pressure));
        assert_eq!(out.trapped_water, trapped, "{pressure}");
        assert_eq!(out.ready, !trapped, "{pressure}");
    }
}

#[test]
fn an_ordinary_warm_up_of_a_full_boiler_is_not_trapped_water_yet() {
    // Nobody needs to open the knob before there is steam to let out.
    assert!(!first(inputs(93.0, 11.0)).trapped_water);
}

// Steam used (D-091 no automatic water injection in v1).

/// 1 g of steam takes 1 s of heat; the boiler stores 1 g's worth per °C and
/// loses nothing unless a test says so.
const USED: BoilerEnergy = BoilerEnergy {
    heater_power: Watts::new(2_163.0),
    heat_capacity: JoulesPerKelvin::new(2_163.0),
    loss: WattsPerKelvin::new(0.0),
    room: Celsius::new(20.0),
};

const STEAMING: UsedInputs = UsedInputs {
    full: false,
    steaming: true,
    heated: true,
    boiler_tc: Some(Celsius::new(134.0)),
    flow: MlPerSec::new(0.0),
};

const IDLE: UsedInputs = UsedInputs {
    full: false,
    steaming: false,
    heated: false,
    ..STEAMING
};

fn run(steps: &[(u64, UsedInputs)]) -> SteamUsed {
    let mut used = SteamUsed::new();
    for (s, i) in steps {
        used.step(at(s * 1_000), &USED, i);
    }
    used
}

#[test]
fn heat_that_does_not_warm_the_boiler_made_steam() {
    let used = run(&[(0, STEAMING), (10, STEAMING)]);
    assert_eq!(used.used(), Grams::new(10.0));
}

#[test]
fn heat_that_warms_the_boiler_is_not_steam_and_cooling_gives_it_back() {
    let at_temperature = |t| UsedInputs {
        boiler_tc: Some(Celsius::new(t)),
        ..STEAMING
    };
    let mut used = run(&[(0, at_temperature(130.0)), (10, at_temperature(140.0))]);
    assert_eq!(used.used(), Grams::new(0.0));
    let cooler = UsedInputs {
        heated: false,
        ..at_temperature(136.0)
    };
    used.step(at(20_000), &USED, &cooler);
    assert_eq!(used.used(), Grams::new(4.0));
}

#[test]
fn losses_to_the_room_are_not_steam() {
    // 114 °C above the room at half the heater's power.
    let lossy = BoilerEnergy {
        loss: WattsPerKelvin::new(2_163.0 / 228.0),
        ..USED
    };
    let mut used = SteamUsed::new();
    used.step(at(0), &lossy, &STEAMING);
    used.step(at(10_000), &lossy, &STEAMING);
    assert!((used.used().get() - 5.0).abs() < 1e-3, "{used:?}");
}

#[test]
fn heat_outside_the_steam_states_is_not_steam() {
    let heating = UsedInputs {
        heated: true,
        ..IDLE
    };
    assert_eq!(run(&[(0, heating), (10, heating)]).used(), Grams::new(0.0));
}

#[test]
fn steam_adds_up_over_sessions_until_water_is_pumped_in() {
    let mut used = run(&[
        (0, STEAMING),
        (10, STEAMING),
        (20, IDLE),
        (100, STEAMING),
        (105, STEAMING),
        (106, IDLE),
    ]);
    assert_eq!(used.used(), Grams::new(15.0));
    let pumping = UsedInputs {
        flow: MlPerSec::new(3.0),
        ..IDLE
    };
    used.step(at(108_000), &USED, &pumping);
    assert_eq!(used.used(), Grams::new(9.0));
    // Never below full.
    used.step(at(200_000), &USED, &pumping);
    assert_eq!(used.used(), Grams::new(0.0));
}

#[test]
fn a_refill_is_suggested_from_40_g() {
    assert!(!run(&[(0, STEAMING), (39, STEAMING)]).refill_hint());
    assert!(run(&[(0, STEAMING), (40, STEAMING)]).refill_hint());
}

#[test]
fn an_invalid_reading_leaves_the_estimate_where_it_was() {
    for bad in [None, Some(Celsius::new(f32::NAN))] {
        let blind = UsedInputs {
            boiler_tc: bad,
            ..STEAMING
        };
        let used = run(&[(0, STEAMING), (10, STEAMING), (11, blind)]);
        assert_eq!(used.used(), Grams::new(10.0));
        let no_flow = UsedInputs {
            flow: MlPerSec::new(f32::NAN),
            ..IDLE
        };
        let used = run(&[(0, STEAMING), (10, STEAMING), (11, no_flow)]);
        assert_eq!(used.used(), Grams::new(10.0));
    }
}

#[test]
fn a_boiler_proven_full_ends_the_count() {
    let full = UsedInputs { full: true, ..IDLE };
    let steamed = [(0, STEAMING), (10, STEAMING), (11, IDLE)];
    assert_eq!(run(&steamed).used(), Grams::new(10.0));
    let [a, b, c] = steamed;
    assert_eq!(run(&[a, b, c, (12, full)]).used(), Grams::new(0.0));
}
