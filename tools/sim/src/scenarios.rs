//! P1.11 (sim scenarios) scenarios. Each runs the full chain and checks the state flow and
//! the safety chain. The control-quality go/no-go figures are printed by
//! `cargo run -p sim` and asserted once P3.4 has fitted the model.

use proto::MachineState as M;
use units::{Bar, Millis, Rpm};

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
    assert!(
        records.iter().all(|r| r.command.pump() == Rpm::new(0.0)),
        "no pumping"
    );
    assert!(
        records.iter().all(|r| !r.command.solenoid()),
        "solenoid released"
    );
}

#[test]
fn single_shot_runs_ends_on_the_rocker_and_releases_the_solenoid_after_l20() {
    let mut sim = cold();
    warm(&mut sim);
    // Past the warm-up overshoot, which leaves the band.
    sim.run(seconds(30));
    warm(&mut sim);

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
