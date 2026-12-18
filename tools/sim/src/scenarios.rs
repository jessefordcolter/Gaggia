//! P1.11 (sim scenarios) scenarios. Each runs the full chain and checks the state flow and
//! the safety chain. The control-quality go/no-go figures are printed by
//! `cargo run -p sim` and asserted once P3.4 has fitted the model.

use proto::MachineState as M;
use units::{Millis, Rpm};

use crate::{Sim, PLACEHOLDER_BOILER};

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
    let mut sim = Sim::cold(PLACEHOLDER_BOILER);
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
    let mut sim = Sim::cold(PLACEHOLDER_BOILER);
    warm(&mut sim);
    // Past the warm-up overshoot, which leaves the band.
    sim.run(seconds(30));
    warm(&mut sim);

    sim.rockers.brew = true;
    let shot = sim.run(seconds(25));
    assert_eq!(shot[0].state, M::Brewing);
    assert!(
        shot.iter().all(|r| r.command.pump() > Rpm::new(0.0)),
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
