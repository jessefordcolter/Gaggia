//! P1.11 (sim scenarios): something breaks (P1.9 detectors, L-14 pump stall).
//! Each checks which fault latches, the safe state, and the deadline. How hot
//! the simulated boiler gets is provisional, like every figure here.

use control::profile::{DEFAULT, FLAT_9_BAR};
use control::safety::FaultSet;
use control::state::{Leds, Remote};
use model::hydraulics::Puck;
use proto::{FaultCode, MachineState as M};
use units::{Bar, Celsius, Millilitres, Millis, MlPerSec, Rpm};

use crate::report::steam_ready;
use crate::standin::{PLACEHOLDER_HYDRAULICS, PLACEHOLDER_PUCK};
use crate::{Broken, Record, Sim, TcFault, PERIOD, PLACEHOLDER_BOILER};

fn seconds(n: u64) -> Millis {
    Millis::from_millis(n * 1_000)
}

fn cold() -> Sim {
    Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS)
}

/// 20 s into a 9 bar shot.
fn brewing() -> Sim {
    let mut sim = cold();
    sim.profile = FLAT_9_BAR;
    sim.run(seconds(600));
    sim.set_puck(Some(PLACEHOLDER_PUCK));
    sim.rockers.brew = true;
    let shot = sim.run(seconds(20));
    assert_eq!(shot[shot.len() - 1].state, M::Brewing);
    sim
}

/// Breaks something and checks that `fault` latches within `deadline` and
/// cuts the heater and the pump in that step. Returns the records up to 60 s
/// after it.
fn assert_faults(sim: &mut Sim, broken: Broken, fault: FaultCode, deadline: Millis) -> Vec<Record> {
    sim.broken = broken;
    let mut records = sim
        .run_until(deadline, |r| !r.latched.is_empty())
        .expect("latches within the deadline");
    let at_fault = records.len() - 1;
    assert_eq!(records[at_fault].latched, FaultSet::of(fault));
    records.extend(sim.run(seconds(60)));
    for r in &records[at_fault..] {
        assert!(
            !r.command.heater() && r.command.pump() == Rpm::new(0.0),
            "{r:?}"
        );
    }
    let end = &records[records.len() - 1];
    assert!(end.state == M::Fault && !end.command.solenoid(), "{end:?}");
    records
}

fn boiler_tc(fault: TcFault) -> Broken {
    Broken {
        boiler_tc: Some(fault),
        ..Broken::default()
    }
}

/// L-07 (over-temperature fault), judged on the real boiler: the broken TC
/// can't see it.
fn assert_boiler_stayed_below_l07(records: &[Record]) {
    for r in records {
        assert!(r.boiler < Celsius::new(165.0), "{r:?}");
    }
}

#[test]
fn a_tc_that_comes_loose_at_brew_temperature_latches_f02_within_20_s() {
    let mut sim = cold();
    sim.run(seconds(600));
    let records = assert_faults(
        &mut sim,
        boiler_tc(TcFault::Loose),
        FaultCode::TcImplausible,
        seconds(20),
    );
    assert_boiler_stayed_below_l07(&records);
}

#[test]
fn a_tc_that_comes_loose_in_steam_latches_f02_before_the_boiler_overheats() {
    // The steam exception (D-101) must not hide it.
    for knob in [false, true] {
        let (mut sim, _) = steam_ready();
        sim.run(seconds(4));
        sim.knob = knob;
        let records = assert_faults(
            &mut sim,
            boiler_tc(TcFault::Loose),
            FaultCode::TcImplausible,
            seconds(20),
        );
        assert_boiler_stayed_below_l07(&records);
    }
}

#[test]
fn a_tc_that_freezes_while_warming_up_latches_f02_within_20_s() {
    let mut sim = cold();
    sim.run(seconds(20));
    let records = assert_faults(
        &mut sim,
        boiler_tc(TcFault::Frozen),
        FaultCode::TcImplausible,
        seconds(20),
    );
    assert_boiler_stayed_below_l07(&records);
}

#[test]
fn a_tc_that_freezes_where_little_heat_is_needed_never_overheats_the_boiler() {
    // Not detected: at brew temperature the heater hardly runs, and in steam
    // the pressure still controls it.
    let mut hold = cold();
    hold.run(seconds(600));
    let (mut steam, _) = steam_ready();
    steam.run(seconds(4));
    for sim in [&mut hold, &mut steam] {
        sim.broken = boiler_tc(TcFault::Frozen);
        assert_boiler_stayed_below_l07(&sim.run(seconds(600)));
    }
}

#[test]
fn a_dead_heater_latches_f02_soon_after_the_boiler_should_warm_up() {
    let dead = Broken {
        heater_dead: true,
        ..Broken::default()
    };
    assert_faults(&mut cold(), dead, FaultCode::TcImplausible, seconds(20));
    // With steam drawn, only once the steam is nearly gone (D-101).
    let (mut sim, _) = steam_ready();
    sim.knob = true;
    assert_faults(&mut sim, dead, FaultCode::TcImplausible, seconds(90));
}

#[test]
fn a_tank_that_runs_empty_in_a_shot_latches_f07() {
    let empty = Broken {
        tank_empty: true,
        ..Broken::default()
    };
    // The pressure leaves through the puck, then 40 mL at 3 mL/s.
    assert_faults(&mut brewing(), empty, FaultCode::DryRun, seconds(20));
}

#[test]
fn a_pump_that_stalls_in_a_shot_latches_f08_within_l14() {
    let stalled = Broken {
        pump_stalled: true,
        ..Broken::default()
    };
    // 1 s from the last tacho edge, after the pump has run down.
    assert_faults(&mut brewing(), stalled, FaultCode::PumpStall, seconds(2));
}

#[test]
fn a_stuck_ssr_raises_the_alarm_before_the_boiler_overheats() {
    let mut hold = cold();
    hold.run(seconds(600));
    let mut asleep = cold();
    asleep.run(seconds(600));
    asleep.request = Some(Remote::Standby);
    asleep.run(seconds(60));
    let (steam, _) = steam_ready();
    // In a shot the cold water can hide it until the shot ends (L-15).
    for (mut sim, deadline) in [(hold, 20), (asleep, 20), (steam, 20), (brewing(), 120)] {
        let stuck = Broken {
            ssr_stuck: true,
            ..Broken::default()
        };
        let records = assert_faults(&mut sim, stuck, FaultCode::StuckSsr, seconds(deadline));
        let alarm: Vec<_> = records
            .iter()
            .skip_while(|r| r.latched.is_empty())
            .collect();
        assert_boiler_stayed_below_l07(&records[..records.len() - alarm.len() + 1]);
        // Only the 170 °C cutout (D-066), the fuse (L-08, 184 °C) or the owner
        // can stop the heat. Until then the LEDs blink and the relief valve
        // keeps L-04, checked up to the fuse.
        for on in [true, false] {
            let leds = Leds {
                power: on,
                brew: on,
                steam: on,
            };
            assert!(alarm.iter().any(|r| r.leds == leds));
        }
        // L-07 latches too.
        assert!(alarm[alarm.len() - 1]
            .latched
            .contains(FaultCode::OverTemperature));
        for r in alarm.iter().take_while(|r| r.boiler < Celsius::new(184.0)) {
            assert!(r.pressure < Bar::new(12.0), "{r:?}");
        }
    }
}

#[test]
fn an_open_tc_latches_f03_at_once() {
    for mut sim in [cold(), brewing(), steam_ready().0] {
        assert_faults(
            &mut sim,
            boiler_tc(TcFault::Open),
            FaultCode::TcOpen,
            PERIOD,
        );
    }
}

#[test]
fn a_pressure_sensor_without_a_reading_latches_f11_within_l25() {
    for mut sim in [cold(), brewing(), steam_ready().0] {
        let blind = Broken {
            pressure_sensor: true,
            ..Broken::default()
        };
        // L-25's 100 ms and the step that sees it.
        let deadline = Millis::from_millis(110);
        assert_faults(&mut sim, blind, FaultCode::PressureSensor, deadline);
    }
}

#[test]
fn a_pump_that_ignores_its_command_latches_f06_below_l04() {
    let mut hold = cold();
    hold.run(seconds(600));
    for mut sim in [hold, brewing(), steam_ready().0] {
        let runaway = Broken {
            pump_runaway: true,
            ..Broken::default()
        };
        // L-02's 200 ms, after the pump has sped up.
        let records = assert_faults(
            &mut sim,
            runaway,
            FaultCode::OverPressure,
            Millis::from_millis(600),
        );
        // It keeps turning, so the relief valve has to pass its flow.
        for r in &records {
            assert!(r.pressure < Bar::new(12.0), "{r:?}");
        }
    }
}

#[test]
fn a_closed_needle_holds_the_pressure_without_a_fault() {
    // The bench rig's needle valve (P4) fully closed, or a choked puck.
    let closed = Puck {
        fill: Millilitres::new(0.001),
        fresh_resistance: 1e6,
        spent_resistance: 1e6,
        ..PLACEHOLDER_PUCK
    };
    for profile in [DEFAULT, FLAT_9_BAR] {
        let mut before = cold();
        before.run(seconds(600));
        before.rockers.brew = true;
        for mut sim in [before, brewing()] {
            sim.profile = profile;
            sim.set_puck(Some(closed));
            let shot = sim.run(seconds(30));
            assert!(shot.iter().all(|r| r.latched.is_empty()));
            // L-03: what is left is expansion, through the relief valve.
            assert!(shot.iter().all(|r| r.pressure < Bar::new(11.3)));
            // It may still turn slowly, but moves no water.
            assert_eq!(sim.hydraulics.inflow(), MlPerSec::new(0.0));
        }
    }
}

#[test]
fn ordinary_use_never_latches_a_fault() {
    let mut sim = cold();
    let mut records = sim.run(seconds(600));
    // Five back-to-back shots, then flushes of different lengths.
    for puck in [Some(PLACEHOLDER_PUCK), None] {
        for water in [30, 30, 15, 5, 25] {
            sim.set_puck(puck);
            sim.rockers.brew = true;
            records.extend(sim.run(seconds(water)));
            sim.rockers.brew = false;
            records.extend(sim.run(seconds(45)));
        }
    }
    assert!(records.iter().any(|r| r.shot.is_some()));

    // Two pitchers without a pause, which keeps the heater near 100 %.
    let (mut sim, _) = steam_ready();
    sim.knob = true;
    records.extend(sim.run(seconds(120)));
    // Hot water straight from steam until L-15, then back to brew.
    sim.rockers.brew = true;
    records.extend(sim.run(seconds(125)));
    sim.knob = false;
    sim.rockers = crate::Rockers::default();
    records.extend(sim.run(seconds(120)));
    for r in &records {
        assert!(r.latched.is_empty(), "{r:?}");
    }
}
