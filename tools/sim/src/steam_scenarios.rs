//! P1.11 (sim scenarios): steam (P1.8 steam controller). As in
//! [`crate::scenarios`], these check the state flow and the safety chain; the
//! figures are printed by `cargo run -p sim`.

use control::steam::saturation_pressure;
use proto::MachineState as M;
use units::{Bar, Celsius, Millis, Rpm};

use crate::report::steam_ready;
use crate::standin::PLACEHOLDER_HYDRAULICS;
use crate::{Record, Sim, PLACEHOLDER_BOILER, SETPOINT};

fn seconds(n: u64) -> Millis {
    Millis::from_millis(n * 1_000)
}

fn minutes(n: u64) -> Millis {
    seconds(n * 60)
}

fn no_fault(records: &[Record]) -> bool {
    records.iter().all(|r| r.latched.is_empty())
}

#[test]
fn the_steam_table_of_the_machine_matches_the_exact_equation() {
    // Up to L-07 (over-temperature fault).
    for tenths in 1_000..=1_650_u16 {
        let t = Celsius::new(f32::from(tenths) / 10.0);
        let exact = model::saturation::saturation_pressure(t);
        let error = (saturation_pressure(t) - exact).get();
        assert!(error.abs() < 0.011, "{t:?}: {error}");
    }
}

#[test]
fn steam_from_a_full_boiler_is_ready_after_the_led_asks_for_the_knob() {
    let (_, heat_up) = steam_ready();
    assert!(no_fault(&heat_up));
    // Never "ready" on the pressure of trapped water alone.
    let ready = heat_up
        .iter()
        .position(|r| r.state != M::SteamHeat)
        .expect("steam gets ready");
    assert_eq!(heat_up[ready].state, M::Steaming);
    assert!(
        heat_up[ready].pressure < Bar::new(3.1),
        "{:?}",
        heat_up[ready]
    );
    assert!(heat_up.iter().all(|r| r.command.pump() == Rpm::new(0.0)));
}

#[test]
fn steaming_milk_stays_in_the_steam_state_without_a_fault() {
    let (mut sim, _) = steam_ready();
    sim.run(seconds(20));
    sim.knob = true;
    let open = sim.run(seconds(45));
    assert!(no_fault(&open));
    assert!(open.iter().all(|r| r.state == M::Steaming));
    assert!(open[open.len() - 1].steam_left > open[0].steam_left);
}

#[test]
fn steam_mode_with_the_knob_never_opened_stays_within_the_limits() {
    // P6 go/no-go: 15 min. The boiler is full, so the relief valve holds it.
    let mut sim = Sim::cold(PLACEHOLDER_BOILER, PLACEHOLDER_HYDRAULICS);
    sim.run(minutes(10));
    sim.rockers.steam = true;
    let closed = sim.run(minutes(15));
    assert!(no_fault(&closed));
    assert!(closed.iter().all(|r| r.state == M::SteamHeat));
    for r in &closed {
        // L-06 (boiler temperature cap) and the pump-stopped L-02.
        assert!(r.boiler_tc <= Celsius::new(155.0), "{r:?}");
        assert!(r.pressure <= Bar::new(11.6), "{r:?}");
    }
    // The steam LED still asks for the knob.
    let last_second = &closed[closed.len() - 200..];
    assert!(last_second.iter().any(|r| r.leds.steam));
    assert!(last_second.iter().any(|r| !r.leds.steam));
}

#[test]
fn after_steam_a_flick_flushes_until_the_boiler_is_back_at_brew_temperature() {
    // L-22 (brew lockout after steam).
    let (mut sim, _) = steam_ready();
    sim.rockers.steam = false;
    sim.run(seconds(1));
    sim.rockers.brew = true;
    let flush = sim
        .run_until(minutes(2), |r| r.boiler_tc <= SETPOINT)
        .expect("the flush cools the boiler");
    assert!(flush.iter().all(|r| r.state == M::Flushing));
    assert!(no_fault(&flush));
    sim.rockers.brew = false;
    sim.run_until(minutes(5), |r| r.state == M::AtBrewTemp)
        .expect("back at brew temperature");
}
