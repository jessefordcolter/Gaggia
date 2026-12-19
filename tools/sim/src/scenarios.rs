//! P1.11 (sim scenarios) scenarios. Each runs the full chain and checks the state flow and
//! the safety chain. The control-quality go/no-go figures are printed by
//! `cargo run -p sim` and asserted once P3.4 has fitted the model.

use control::profile::{Exit, DEFAULT, FLAT_9_BAR};
use proto::{Event, MachineState as M};
use units::{Bar, Millilitres, Millis, Rpm};

use crate::standin::{PLACEHOLDER_HYDRAULICS, PLACEHOLDER_PUCK};
use crate::{Sim, PLACEHOLDER_BOILER};

fn cold() -> Sim {
    Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS)
}

fn minutes(n: u64) -> Millis {
    Millis::from_millis(n * 60_000)
}

fn seconds(n: u64) -> Millis {
    Millis::from_millis(n * 1_000)
}

/// Powers on and runs until brew temperature.
fn warm(sim: &mut Sim) -> Vec<crate::Record> {
    sim.run_until(minutes(15), |r| r.state == M::AtBrewTemp)
        .expect("a cold machine reaches brew temperature within 15 min")
}

#[test]
fn cold_warm_up_reaches_brew_temperature_with_no_fault_and_no_heat_before_self_test_passes() {
    let mut sim = cold();
    let records = warm(&mut sim);

    // Invariant 3: the heater stays off until the self-test has passed.
    let first_heating = records
        .iter()
        .position(|r| r.state == M::Adjusting)
        .expect("SelfTest passes into Adjusting");
    assert!(records[..first_heating].iter().all(|r| !r.command.heater()));
    assert!(records[first_heating..].iter().any(|r| r.command.heater()));

    // ≈ 52 s to heat ≈ 950 J/K by 72 °C at 1325 W, plus losses and TC lag.
    let ready_at = records[records.len() - 1].t.as_millis();
    assert!(
        (50_000..300_000).contains(&ready_at),
        "at brew temperature at {ready_at} ms"
    );

    assert!(
        records.iter().all(|r| r.latched.is_empty()),
        "no fault latched"
    );
    // D-103: the boiler is filled first, then heated.
    let heated = records.iter().position(|r| r.command.heater());
    assert!(
        records[heated.expect("heats")..]
            .iter()
            .all(|r| r.command.pump() == Rpm::new(0.0)),
        "no pumping once it heats"
    );
    assert!(
        records.iter().all(|r| !r.command.solenoid()),
        "solenoid released"
    );
}

/// Warm and settled: past the warm-up overshoot, which leaves the band.
fn ready(sim: &mut Sim) {
    warm(sim);
    sim.run(seconds(30));
    warm(sim);
}

/// The pressure at each whole second of a shot.
fn pressure_at(shot: &[crate::Record], second: usize) -> Bar {
    shot[second * 100].pressure
}

#[test]
fn single_shot_runs_ends_on_the_rocker_and_releases_the_solenoid_after_l20() {
    let mut sim = cold();
    ready(&mut sim);

    sim.set_puck(Some(PLACEHOLDER_PUCK));
    sim.rockers.brew = true;
    let shot = sim.run(seconds(25));
    assert_eq!(shot[0].state, M::Brewing);
    assert!(
        // The controller sees the new state one step later.
        shot[1..].iter().all(|r| r.command.pump() > Rpm::new(0.0)),
        "pump runs"
    );
    assert!(shot.iter().all(|r| r.command.solenoid()), "solenoid open");
    let before = shot[0].boiler_tc;
    let after = shot[shot.len() - 1].boiler_tc;
    assert!(
        after < before,
        "shot water cools the boiler: {before:?} → {after:?}"
    );

    sim.rockers.brew = false;
    let end = sim.run(seconds(3));
    assert_eq!(end[0].command.pump(), Rpm::new(0.0), "pump stops at once");
    // The shot is logged once, with what was measured.
    let logged: Vec<_> = end.iter().chain(&shot).filter_map(|r| r.shot).collect();
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].profile, DEFAULT.id);
    // The controllers see the state one step later at each end.
    assert_eq!(logged[0].duration, seconds(25) - crate::PERIOD);
    assert!(logged[0].pumped > Millilitres::new(25.0), "{logged:?}");
    assert!(!logged[0].approved);
    let released = end
        .iter()
        .position(|r| !r.command.solenoid())
        .expect("solenoid released");
    // L-20 (solenoid release delay): held 2 s after the pump stopped, then released.
    assert_eq!(end[released].t - end[0].t, Millis::from_millis(2_000));
    assert_eq!(end[released].state, M::AtBrewTemp);
    assert!(end.iter().chain(&shot).all(|r| r.latched.is_empty()));
}

#[test]
fn warm_up_of_a_sealed_boiler_opens_the_relief_valve_without_a_fault() {
    // D-088 (the relief valve releases expanding water): above L-03 (relief
    // valve), below the pump-stopped L-02 (over-pressure fault).
    let mut sim = cold();
    let highest = warm(&mut sim)
        .iter()
        .map(|r| {
            assert!(r.latched.is_empty(), "{r:?}");
            r.pressure
        })
        .fold(Bar::new(0.0), |a, b| if b > a { b } else { a });
    assert!(highest > Bar::new(11.0), "{highest:?}");
    assert!(highest < Bar::new(11.6), "{highest:?}");
}

#[test]
fn a_flush_with_no_puck_holds_its_flow_and_builds_no_pressure() {
    // D-089 (flushing): without a flow ceiling the pump would run to its
    // speed cap trying to reach 9 bar.
    let mut sim = cold();
    sim.run(seconds(1));
    sim.rockers.brew = true;
    let flush = sim.run(seconds(10));
    assert!(flush.iter().all(|r| r.state == M::Flushing));
    assert!(flush.iter().all(|r| r.latched.is_empty()));
    let last = flush[flush.len() - 1];
    assert!(last.pressure < Bar::new(0.5), "{last:?}");
    // (3 + 2.15 + 0.99 × 0.14 bar) × 60 ÷ 0.359 ≈ 884 rpm. The controller
    // doesn't know the check valve's opening pressure, so slightly less flows.
    assert!((last.command.pump().get() - 884.0).abs() < 5.0, "{last:?}");
}

#[test]
fn the_default_profile_holds_a_low_pressure_then_rises_to_9_bar() {
    let mut sim = cold();
    ready(&mut sim);
    sim.set_puck(Some(PLACEHOLDER_PUCK));
    sim.rockers.brew = true;
    let shot = sim.run(seconds(25));
    assert!(shot.iter().all(|r| r.state == M::Brewing));
    // Between the start, when the warm-up pressure leaves, and the ramp.
    let fill = &shot[100..1_000];
    assert!(fill.iter().all(|r| r.pressure < Bar::new(3.5)));
    assert!(pressure_at(&shot, 9) > Bar::new(2.5));
    assert!(pressure_at(&shot, 20) > Bar::new(8.5));
}

#[test]
fn the_flat_profile_goes_straight_to_9_bar() {
    let mut sim = cold();
    sim.profile = FLAT_9_BAR;
    ready(&mut sim);
    sim.set_puck(Some(PLACEHOLDER_PUCK));
    sim.rockers.brew = true;
    let shot = sim.run(seconds(25));
    assert!(shot.iter().all(|r| r.state == M::Brewing));
    assert!(pressure_at(&shot, 9) > Bar::new(8.5));
}

#[test]
fn a_warm_start_without_a_puck_becomes_a_flush_and_is_not_logged() {
    // D-089 (flushing), starting from the ≈ 11 bar a warm-up leaves (D-088).
    for profile in [DEFAULT, FLAT_9_BAR] {
        let mut sim = cold();
        sim.profile = profile;
        ready(&mut sim);
        sim.rockers.brew = true;
        let first = sim.step();
        assert!(first.pressure > Bar::new(5.0), "{first:?}");
        let mut run = sim
            .run_until(seconds(20), |r| r.state == M::Flushing)
            .expect("no puck is noticed");
        let change = run[run.len() - 1];
        assert_eq!(change.event, Some(Event::ShotWasFlush));
        // It goes on as a flush until the rocker, with no fault.
        run.extend(sim.run(seconds(5)));
        assert_eq!(run[run.len() - 1].state, M::Flushing);
        assert!(run[run.len() - 1].command.pump() > Rpm::new(0.0));
        sim.rockers.brew = false;
        let end = sim.run(seconds(3));
        assert!(end.iter().any(|r| r.state == M::Adjusting));
        assert!(!end[end.len() - 1].command.solenoid());
        run.extend(end);
        assert!(run.iter().all(|r| r.shot.is_none() && r.latched.is_empty()));
    }
}

#[test]
fn a_profile_with_a_volume_target_ends_the_shot_by_itself() {
    let mut sim = cold();
    let mut profile = FLAT_9_BAR;
    if let Some(phase) = &mut profile.phases[0] {
        phase.exit = Exit {
            volume: Some(Millilitres::new(40.0)),
            ..Exit::NEVER
        };
    }
    sim.profile = profile;
    ready(&mut sim);
    sim.set_puck(Some(PLACEHOLDER_PUCK));
    sim.rockers.brew = true;
    let shot = sim
        .run_until(minutes(1), |r| r.event == Some(Event::ShotEnded))
        .expect("the target ends the shot");
    let end = shot[shot.len() - 1];
    assert_eq!(end.command.pump(), Rpm::new(0.0), "pump stops at once");
    let pumped = end.shot.expect("the shot is logged").pumped;
    // One 10 ms step at 3 mL/s is 0.03 mL.
    assert!((pumped.get() - 40.0).abs() < 0.04, "{pumped:?}");
    // The rocker is still on: no second shot starts.
    let after = sim.run(seconds(5));
    assert!(after.iter().all(|r| r.command.pump() == Rpm::new(0.0)));
}
