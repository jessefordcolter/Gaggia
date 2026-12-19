//! Heat selection tests.

use units::{CelsiusDelta, JoulesPerKelvin, Watts, WattsPerKelvin};

use super::*;
use crate::limits::STEAM_TARGET_DEFAULT;
use crate::temperature::{Gains, PuckOffset};

const PARAMS: Params = Params {
    brew: temperature::Params {
        gains: Gains {
            kp: 0.5,
            ki: 0.25,
            kd: 0.0,
        },
        heater_power: Watts::new(2_163.0),
        puck_offset: PuckOffset(CelsiusDelta::new(2.0)),
    },
    energy: BoilerEnergy {
        heater_power: Watts::new(2_163.0),
        heat_capacity: JoulesPerKelvin::new(0.0),
        loss: WattsPerKelvin::new(0.0),
        room: Celsius::new(20.0),
    },
};

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

/// Boiler target 95 °C: 93 at the puck plus the offset.
fn inputs(state: MachineState, boiler: f32, pressure: f32) -> Inputs {
    Inputs {
        state,
        setpoint: Celsius::new(93.0),
        steam_target: STEAM_TARGET_DEFAULT,
        boiler_tc: Some(Celsius::new(boiler)),
        pressure: Some(Bar::new(pressure)),
        flow: MlPerSec::new(0.0),
        inlet: Celsius::new(20.0),
        heated: false,
        full: false,
        filling: false,
    }
}

#[test]
fn only_the_steam_states_heat_for_steam() {
    use MachineState::*;
    // Above the brew target, below steam.
    for (state, heater) in [
        (Adjusting, false),
        (AtBrewTemp, false),
        (Brewing, false),
        (Flushing, false),
        (HotWater, false),
        (SteamHeat, true),
        (Steaming, true),
    ] {
        let out = Heat::new().step(at(0), &PARAMS, &inputs(state, 110.0, 0.4));
        assert_eq!(out.heater, heater, "{state:?}");
    }
    // Below the brew target the brew controller heats.
    let out = Heat::new().step(at(0), &PARAMS, &inputs(Adjusting, 80.0, 0.0));
    assert!(out.heater);
}

#[test]
fn a_steam_session_leaves_the_brew_controller_as_it_was() {
    let mut heat = Heat::new();
    for s in 0..600 {
        heat.step(
            at(s * 1_000),
            &PARAMS,
            &inputs(MachineState::Steaming, 134.0, 2.0),
        );
    }
    // Back at the target: an integral wound down by the session would keep
    // the heater off well below it.
    let out = heat.step(
        at(600_000),
        &PARAMS,
        &inputs(MachineState::Adjusting, 94.0, 0.0),
    );
    assert!(out.heater);
}

#[test]
fn the_brew_band_is_judged_at_the_puck() {
    let band = |boiler| {
        Heat::new()
            .step(
                at(0),
                &PARAMS,
                &inputs(MachineState::Adjusting, boiler, 0.0),
            )
            .brew_temp
    };
    assert_eq!(band(95.0), BrewTemp::InBand);
    assert_eq!(band(93.0), BrewTemp::Below);
}

#[test]
fn steam_readiness_and_trapped_water_are_reported() {
    let out = |pressure| {
        Heat::new().step(
            at(0),
            &PARAMS,
            &inputs(MachineState::SteamHeat, 134.0, pressure),
        )
    };
    assert!(out(2.0).steam_ready && !out(2.0).trapped_water);
    assert!(!out(11.0).steam_ready && out(11.0).trapped_water);
}

#[test]
fn the_heater_s_own_command_counts_toward_the_steam_used() {
    let mut heat = Heat::new();
    let mut i = inputs(MachineState::Steaming, 134.0, 1.5);
    i.heated = true;
    heat.step(at(0), &PARAMS, &i);
    let out = heat.step(at(10_000), &PARAMS, &i);
    assert_eq!(out.steam_used, Grams::new(10.0));
    assert!(!out.refill_hint);
    assert!(heat.step(at(40_000), &PARAMS, &i).refill_hint);
    // A pour refills it.
    let mut pour = inputs(MachineState::Flushing, 134.0, 0.0);
    pour.flow = MlPerSec::new(2.0);
    let out = heat.step(at(50_000), &PARAMS, &pour);
    assert_eq!(out.steam_used, Grams::new(20.0));
}

#[test]
fn a_boiler_tc_that_ignores_the_heat_is_reported_unless_steam_explains_it() {
    let plant = Params {
        energy: BoilerEnergy {
            heat_capacity: JoulesPerKelvin::new(2_163.0),
            ..PARAMS.energy
        },
        ..PARAMS
    };
    let reported = |state, boiler, pressure| {
        let mut heat = Heat::new();
        let i = Inputs {
            heated: true,
            full: false,
            filling: false,
            ..inputs(state, boiler, pressure)
        };
        (0..40)
            .map(|s| heat.step(at(s * 1_000), &plant, &i).reported)
            .fold(FaultSet::EMPTY, FaultSet::union)
    };
    let f02 = FaultSet::of(FaultCode::TcImplausible);
    assert_eq!(reported(MachineState::Adjusting, 60.0, 0.0), f02);
    // Steaming milk: hot, at steam pressure, and not getting hotter.
    for state in [MachineState::SteamHeat, MachineState::Steaming] {
        assert_eq!(reported(state, 133.7, 2.0), FaultSet::EMPTY);
        assert_eq!(reported(state, 60.0, 2.0), f02, "a loose TC");
    }
    // Only the steam states are excused.
    assert_eq!(reported(MachineState::Adjusting, 133.7, 2.0), f02);
}

#[test]
fn a_boiler_cooled_by_filling_is_not_in_the_band() {
    // The boiler target is 95.0 °C.
    for (filling, expected) in [(false, BrewTemp::InBand), (true, BrewTemp::Below)] {
        let mut heat = Heat::new();
        let mut i = inputs(MachineState::Adjusting, 95.0, 0.0);
        heat.step(at(0), &PARAMS, &i);
        i.boiler_tc = Some(Celsius::new(93.5));
        i.filling = filling;
        let out = heat.step(at(10), &PARAMS, &i);
        assert_eq!(out.brew_temp, expected, "filling: {filling}");
    }
}

#[test]
fn a_fill_takes_nothing_off_the_steam_used_until_the_boiler_is_full() {
    let mut heat = Heat::new();
    let mut i = inputs(MachineState::Steaming, 133.7, 2.0);
    i.heated = true;
    heat.step(at(0), &PARAMS, &i);
    heat.step(at(10_000), &PARAMS, &i);
    i.state = MachineState::Adjusting;
    i.filling = true;
    i.flow = MlPerSec::new(3.0);
    let used = heat.step(at(10_010), &PARAMS, &i).steam_used;
    assert!(used > Grams::new(1.0), "{used:?}");
    // An empty tank: 60 s of pumping and still not full.
    assert_eq!(heat.step(at(70_000), &PARAMS, &i).steam_used, used);
    i.full = true;
    let full = heat.step(at(70_010), &PARAMS, &i).steam_used;
    assert_eq!(full, Grams::new(0.0));
}

#[test]
fn filling_starts_the_heating_check_over() {
    // 1 °C/s.
    let plant = Params {
        energy: BoilerEnergy {
            heat_capacity: JoulesPerKelvin::new(2_163.0),
            ..PARAMS.energy
        },
        ..PARAMS
    };
    // Heating with a reading that never moves, filling from 10 to 12 s.
    let trips = |fills: bool| {
        let mut heat = Heat::new();
        (0..120).find(|s| {
            let filling = fills && (10..12).contains(s);
            let i = Inputs {
                heated: !filling,
                filling,
                ..inputs(MachineState::Adjusting, 60.0, 0.0)
            };
            let out = heat.step(at(s * 1_000), &plant, &i);
            out.reported == FaultSet::of(FaultCode::TcImplausible)
        })
    };
    // 15 s of heat, counted from the start or from the end of the fill.
    assert_eq!(trips(false), Some(15));
    assert_eq!(trips(true), Some(26));
}
