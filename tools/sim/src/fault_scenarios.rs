//! P1.11 (sim scenarios): something breaks (P1.9 detectors, L-14 pump stall).
//! Each checks which fault latches, the safe state, and the deadline. How hot
//! the simulated boiler gets is provisional, like every figure here.

use control::profile::FLAT_9_BAR;
use control::safety::FaultSet;
use proto::{FaultCode, MachineState as M};
use units::{Celsius, Millis, Rpm};

use crate::report::steam_ready;
use crate::standin::{PLACEHOLDER_HYDRAULICS, PLACEHOLDER_PUCK};
use crate::{Broken, Record, Sim, TcFault, PLACEHOLDER_BOILER};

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
