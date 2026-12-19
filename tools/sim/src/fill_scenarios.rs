//! P1.11 (sim scenarios): the boiler is kept full (P1.12, D-103). Ready means
//! at temperature and full, so a shot never waits for water.

use control::safety::FaultSet;
use control::state::Remote;
use proto::{Event, FaultCode, MachineState as M};
use units::{Bar, Millis, MlPerSec, Rpm};

use crate::report::{flush_after_steam, steam_ready};
use crate::standin::{PLACEHOLDER_HYDRAULICS, PLACEHOLDER_PUCK};
use crate::{Broken, Record, Sim, PLACEHOLDER_BOILER, SETPOINT};

fn seconds(n: u64) -> Millis {
    Millis::from_millis(n * 1_000)
}

fn minutes(n: u64) -> Millis {
    seconds(n * 60)
}

fn ready(sim: &mut Sim) -> Vec<Record> {
    sim.run_until(minutes(15), |r| r.state == M::AtBrewTemp)
        .expect("gets ready")
}

fn no_fault(records: &[Record]) -> bool {
    records.iter().all(|r| r.latched.is_empty())
}

fn pumping(r: &Record) -> bool {
    r.command.pump() > Rpm::new(0.0)
}

/// After 45 s of steaming, steam rocker off.
fn steamed() -> Sim {
    let (mut sim, _) = steam_ready();
    sim.knob = true;
    sim.run(seconds(45));
    sim.knob = false;
    sim.rockers.steam = false;
    sim
}

#[test]
fn after_steaming_the_boiler_is_full_before_the_brew_led_lights() {
    // Cooled by a flush, or left to cool by itself.
    for flush in [true, false] {
        let mut sim = steamed();
        sim.run(seconds(1));
        if flush {
            flush_after_steam(&mut sim);
        }
        let space = sim.hydraulics.steam_space().get();
        let records = sim
            .run_until(minutes(44), |r| r.leds.brew && r.state == M::AtBrewTemp)
            .expect("gets ready");
        assert!(no_fault(&records));
        assert!(flush || space > 10.0, "{space} mL");
        // Ready also means at temperature: cold water went in.
        let last = records[records.len() - 1];
        assert!((last.boiler - SETPOINT).get().abs() < 2.0, "{last:?}");
        let left = sim.hydraulics.steam_space().get();
        assert!(left <= 0.0, "flush: {flush}, {left} mL of steam left");
    }
}

#[test]
fn a_shot_after_steaming_is_a_shot_not_a_flush() {
    let mut sim = steamed();
    sim.run(seconds(1));
    flush_after_steam(&mut sim);
    ready(&mut sim);
    sim.set_puck(Some(PLACEHOLDER_PUCK));
    sim.rockers.brew = true;
    let shot = sim.run(seconds(25));
    assert_eq!(shot[0].event, Some(Event::ShotStarted));
    assert!(shot.iter().all(|r| r.state == M::Brewing));
    assert!(no_fault(&shot));
}

#[test]
fn a_leaking_boiler_is_topped_up_measured_and_still_switches_off() {
    // 72 mL/h: each top-up cools the boiler out of the band.
    let mut sim = Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS);
    sim.broken = Broken {
        leak: MlPerSec::new(0.02),
        ..Broken::default()
    };
    let first = ready(&mut sim);
    let mut records = sim
        .run_until(minutes(60), |r| r.state == M::Standby)
        .expect("L-19 (auto-off) despite the top-ups");
    assert!(no_fault(&first) && no_fault(&records));
    records.pop();
    // At least 10 min apart.
    let starts: Vec<u64> = records
        .windows(2)
        .filter(|w| !pumping(&w[0]) && pumping(&w[1]))
        .map(|w| w[1].t.as_millis())
        .collect();
    assert!(starts.len() >= 2, "{starts:?}");
    assert!(starts.windows(2).all(|w| w[1] - w[0] >= 600_000));
    let leak = sim.leak();
    let rate = leak.topped_up.get() / leak.waited.as_secs_f32();
    assert!((0.015..0.025).contains(&rate), "{rate} mL/s");
}

#[test]
fn an_empty_tank_latches_f07_before_the_machine_says_ready() {
    let empty = Broken {
        tank_empty: true,
        ..Broken::default()
    };
    // At power-on, boiler full but without pressure: 40 mL at 3 mL/s.
    let mut cold = Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS);
    cold.broken = empty;
    let start = cold
        .run_until(seconds(16), |r| !r.latched.is_empty())
        .expect("F07 within 16 s");
    assert!(start.iter().all(|r| !r.command.heater()));

    // After steam, from the moment it starts to fill.
    let mut sim = steamed();
    sim.broken = empty;
    let mut after = sim.run_until(minutes(44), pumping).expect("starts to fill");
    after.extend(
        sim.run_until(seconds(30), |r| !r.latched.is_empty())
            .expect("F07 within 30 s of filling"),
    );
    for records in [start, after] {
        assert!(records.iter().all(|r| r.state != M::AtBrewTemp));
        let last = records[records.len() - 1];
        assert_eq!(last.latched, FaultSet::of(FaultCode::DryRun));
        assert!(!pumping(&last) && !last.command.heater() && !last.command.solenoid());
    }
}

#[test]
fn once_the_tank_is_full_again_one_clear_is_enough() {
    // Long steaming: more is missing than L-13's 40 mL.
    let mut sim = steamed();
    sim.rockers.steam = true;
    sim.run(seconds(60));
    sim.knob = true;
    sim.run(seconds(100));
    sim.knob = false;
    sim.rockers.steam = false;
    assert!(sim.hydraulics.steam_space().get() > 40.0);
    sim.broken.tank_empty = true;
    sim.run_until(minutes(44), |r| !r.latched.is_empty())
        .expect("F07");
    sim.broken.tank_empty = false;
    sim.rockers.brew = true;
    sim.run_until(seconds(5), |r| r.latched.is_empty())
        .expect("cleared by the brew rocker");
    sim.rockers.brew = false;
    // Nor does the cold water look like a broken TC (D-104).
    assert!(no_fault(&ready(&mut sim)));
}

#[test]
fn a_cold_wake_after_steaming_is_not_taken_for_a_broken_tc() {
    // D-104: 28 mL or more of cold water, then full heat.
    for steam in [10, 90] {
        let mut sim = steamed();
        sim.rockers.steam = true;
        sim.knob = true;
        sim.run(seconds(steam));
        sim.knob = false;
        sim.rockers.steam = false;
        sim.run(seconds(1));
        sim.request = Some(Remote::Standby);
        sim.run(minutes(15));
        sim.request = Some(Remote::Wake);
        assert!(no_fault(&ready(&mut sim)), "{steam} s more");
    }
}

#[test]
fn a_remote_wake_fills_before_any_heat() {
    let mut sim = Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS);
    ready(&mut sim);
    sim.request = Some(Remote::Standby);
    // Cold again, the pressure gone.
    sim.run(minutes(240));
    sim.request = Some(Remote::Wake);
    let records = ready(&mut sim);
    assert!(no_fault(&records));
    let heated = records
        .iter()
        .position(|r| r.command.heater())
        .expect("heats");
    assert!(records[..heated].iter().any(pumping));
    // Full is seen in the step that starts the heater.
    assert!(records[heated].pressure >= Bar::new(1.0));
    assert!(!records[heated..].iter().any(pumping));
}
