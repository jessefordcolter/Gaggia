//! Safety supervisor tests: one per fault (safe state and deadline), per gate
//! rule and per clearing rule. Test values are exact in binary floating
//! point, so comparisons at a limit are exact.

extern crate std;

use std::vec::Vec;

use super::*;

/// Test loop period. Windows are measured from `now`, so any period works;
/// 10 ms puts a step exactly on every limit boundary.
const PERIOD_MS: usize = 10;

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

/// A healthy brewing step at `now`: every permit, the heater and solenoid
/// on, the pump at 2000 rpm with tacho edges arriving, 9 bar, 93 °C.
fn brewing(now: Instant) -> Inputs {
    Inputs {
        readings: Readings {
            boiler: Some(Celsius::new(93.0)),
            pressure: Some(Bar::new(9.0)),
            last_tacho_edge: Some(now),
        },
        permit: Permit {
            heat: true,
            flow: true,
            solenoid: true,
        },
        demand: Demand {
            heater: true,
            pump: Rpm::new(2_000.0),
            pressure_limit: Bar::new(9.0),
            solenoid: true,
        },
        brew_rocker: false,
        reported: FaultSet::EMPTY,
    }
}

/// Steps every `PERIOD_MS` from `from_ms` to `to_ms` inclusive, building the
/// inputs for each step, and returns the steps with their times.
fn run(
    sup: &mut Supervisor,
    from_ms: u64,
    to_ms: u64,
    inputs: impl Fn(Instant) -> Inputs,
) -> Vec<(u64, Step)> {
    (from_ms..=to_ms)
        .step_by(PERIOD_MS)
        .map(|ms| (ms, sup.step(at(ms), &inputs(at(ms)))))
        .collect()
}

fn assert_safe(step: Step) {
    assert!(!step.command.heater(), "heater on: {step:?}");
    assert_eq!(step.command.pump(), Rpm::new(0.0), "pump running: {step:?}");
}

/// Latches `fault` at t = 0 by reporting it once, with brewing inputs.
fn latched_with(fault: FaultCode) -> Supervisor {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.reported = FaultSet::of(fault);
    sup.step(at(0), &inputs);
    assert!(sup.latched().contains(fault));
    sup
}

// ---- Start-up (invariant 4, software side) ----

#[test]
fn the_boot_command_has_everything_off() {
    assert!(!Command::SAFE.heater());
    assert_eq!(Command::SAFE.pump(), Rpm::new(0.0));
    assert!(!Command::SAFE.solenoid());
}

#[test]
fn nothing_runs_without_a_permit() {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.permit = Permit::default();
    let step = sup.step(at(0), &inputs);
    assert_eq!(step.command, Command::SAFE);
}

#[test]
fn a_healthy_step_passes_the_demand_through() {
    let mut sup = Supervisor::new();
    let step = sup.step(at(0), &brewing(at(0)));
    assert!(step.command.heater());
    assert_eq!(step.command.pump(), Rpm::new(2_000.0));
    assert!(step.command.solenoid());
    assert!(step.newly_latched.is_empty());
}

// ---- Heater gate (invariant 1, L-06 boiler temperature cap) ----

#[test]
fn heater_needs_permit_demand_and_a_valid_tc() {
    for (heat, demand, boiler, expected) in [
        (true, true, Some(Celsius::new(93.0)), true),
        (false, true, Some(Celsius::new(93.0)), false),
        (true, false, Some(Celsius::new(93.0)), false),
        (true, true, None, false),
    ] {
        let mut sup = Supervisor::new();
        let mut inputs = brewing(at(0));
        inputs.permit.heat = heat;
        inputs.demand.heater = demand;
        inputs.readings.boiler = boiler;
        let step = sup.step(at(0), &inputs);
        assert_eq!(
            step.command.heater(),
            expected,
            "{heat} {demand} {boiler:?}"
        );
    }
}

#[test]
fn heater_stays_off_at_the_l06_cap_without_latching() {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.readings.boiler = Some(Celsius::new(154.75));
    assert!(sup.step(at(0), &inputs).command.heater());
    inputs.readings.boiler = Some(Celsius::new(155.0));
    let step = sup.step(at(10), &inputs);
    assert!(!step.command.heater());
    assert!(sup.latched().is_empty());
    inputs.readings.boiler = Some(Celsius::new(154.75));
    assert!(sup.step(at(20), &inputs).command.heater());
}

// ---- Faults the supervisor detects itself ----

#[test]
fn over_temperature_latches_f01_and_cuts_outputs_in_the_same_step() {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.readings.boiler = Some(Celsius::new(165.0)); // at L-07 (over-temperature fault): not above
    sup.step(at(0), &inputs);
    assert!(sup.latched().is_empty());
    inputs.readings.boiler = Some(Celsius::new(165.25));
    let step = sup.step(at(10), &inputs);
    assert_eq!(step.newly_latched, FaultSet::of(FaultCode::OverTemperature));
    assert_safe(step);
}

#[test]
fn open_tc_latches_f03_and_cuts_outputs_in_the_same_step() {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.readings.boiler = None;
    let step = sup.step(at(0), &inputs);
    assert_eq!(step.newly_latched, FaultSet::of(FaultCode::TcOpen));
    assert_safe(step);
}

/// Inputs with no heat asked for and the boiler rising from 93 °C at
/// `per_s` °C/s since t = 0.
fn heater_off_rising(per_s: f32) -> impl Fn(Instant) -> Inputs {
    move |now| {
        let mut i = brewing(now);
        i.demand.heater = false;
        i.readings.boiler = Some(Celsius::new(
            93.0 + per_s * now.as_millis() as f32 / 1_000.0,
        ));
        i
    }
}

#[test]
fn a_boiler_heating_with_the_heater_off_latches_f04_once_it_has_risen_l11() {
    let mut sup = Supervisor::new();
    // 1 °C/s, the simulated rate of a fully stuck SSR: 10 °C at 10 s.
    for (ms, step) in run(&mut sup, 0, 10_250, heater_off_rising(1.0)) {
        if ms <= 10_000 {
            assert!(step.newly_latched.is_empty(), "latched early at {ms} ms");
        } else if !sup.latched().is_empty() && !step.newly_latched.is_empty() {
            assert_eq!(step.newly_latched, FaultSet::of(FaultCode::StuckSsr));
            assert_safe(step);
        }
    }
    assert!(sup.latched().contains(FaultCode::StuckSsr));
}

#[test]
fn a_stuck_ssr_is_detected_with_nothing_permitted() {
    // Standby, SelfTest and Fault permit nothing; the check still runs.
    let mut sup = Supervisor::new();
    let idle = |now| {
        let mut i = heater_off_rising(1.0)(now);
        i.permit = Permit::default();
        i
    };
    run(&mut sup, 0, 20_000, idle);
    assert!(sup.latched().contains(FaultCode::StuckSsr));
}

#[test]
fn leftover_element_heat_after_switch_off_is_not_a_stuck_ssr() {
    // Heating until 1 s, then a coast of 6 °C over 11 s (the simulated
    // healthy boiler) that levels off.
    let mut sup = Supervisor::new();
    let coast = |now: Instant| {
        let off_for = now.as_millis().saturating_sub(1_000) as f32 / 1_000.0;
        let mut i = brewing(now);
        i.demand.heater = off_for == 0.0;
        i.readings.boiler = Some(Celsius::new(93.0 + (off_for * 6.0 / 11.0).min(6.0)));
        i
    };
    run(&mut sup, 0, 60_000, coast);
    assert!(sup.latched().is_empty());
}

#[test]
fn an_ssr_that_sticks_at_any_moment_is_caught_after_the_same_rise() {
    // Steady, then 1 °C/s from a different moment each time: always caught
    // once the rise passes 10 °C, however long the heater has been off.
    for stuck_at in [0, 7_300, 15_000, 19_990, 33_000] {
        let mut sup = Supervisor::new();
        let sticks = |now: Instant| {
            let rising = now.as_millis().saturating_sub(stuck_at) as f32 / 1_000.0;
            let mut i = heater_off_rising(0.0)(now);
            i.readings.boiler = Some(Celsius::new(93.0 + rising));
            i
        };
        run(&mut sup, 0, stuck_at + 9_990, sticks);
        assert!(sup.latched().is_empty(), "early, stuck at {stuck_at} ms");
        run(&mut sup, stuck_at + 10_000, stuck_at + 10_100, sticks);
        assert!(
            sup.latched().contains(FaultCode::StuckSsr),
            "late, stuck at {stuck_at} ms"
        );
    }
}

#[test]
fn the_rise_counts_over_the_whole_l11_window_and_no_longer() {
    // 93 °C in the first step only, 94 °C after it, then 103.25 °C: more
    // than L-11's rise above the first reading, not above the others.
    for (jump_at, stuck) in [(20_000, true), (21_000, false)] {
        let mut sup = Supervisor::new();
        let jumps = |now: Instant| {
            let mut i = heater_off_rising(0.0)(now);
            i.readings.boiler = Some(Celsius::new(match now.as_millis() {
                0 => 93.0,
                t if t < jump_at => 94.0,
                _ => 103.25,
            }));
            i
        };
        run(&mut sup, 0, jump_at, jumps);
        let latched = sup.latched().contains(FaultCode::StuckSsr);
        assert_eq!(latched, stuck, "jump at {jump_at} ms");
    }
}

#[test]
fn a_rise_made_by_the_heater_does_not_count_once_it_switches_off() {
    let mut sup = Supervisor::new();
    // Off for 1 s, on for 15 s (93 → 108 °C), then off and steady.
    let heats = |now: Instant| {
        let t = now.as_millis();
        let mut i = heater_off_rising(0.0)(now);
        i.demand.heater = (1_000..16_000).contains(&t);
        i.readings.boiler = Some(Celsius::new(
            93.0 + (t.clamp(1_000, 16_000) - 1_000) as f32 / 1_000.0,
        ));
        i
    };
    run(&mut sup, 0, 40_000, heats);
    assert!(sup.latched().is_empty());
}

#[test]
fn a_rise_slower_than_l11_does_not_latch() {
    let mut sup = Supervisor::new();
    // 8 °C in every 20 s window.
    run(&mut sup, 0, 100_000, heater_off_rising(0.4));
    assert!(sup.latched().is_empty());
}

#[test]
fn a_rise_with_the_heater_on_is_not_a_stuck_ssr() {
    let mut sup = Supervisor::new();
    let heating = |now| {
        let mut i = heater_off_rising(1.0)(now);
        i.demand.heater = true;
        i
    };
    run(&mut sup, 0, 40_000, heating);
    assert!(sup.latched().is_empty());
}

#[test]
fn a_rise_after_the_boiler_cooled_counts_from_the_lowest_reading() {
    let mut sup = Supervisor::new();
    // Cools 5 °C in 5 s, then heats 1 °C/s: 11 °C above the lowest reading
    // at 16 s, only 6 °C above the first.
    let dip = |now: Instant| {
        let s = now.as_millis() as f32 / 1_000.0;
        let mut i = heater_off_rising(0.0)(now);
        i.readings.boiler = Some(Celsius::new(93.0 + if s < 5.0 { -s } else { s - 10.0 }));
        i
    };
    run(&mut sup, 0, 14_000, dip);
    assert!(sup.latched().is_empty());
    run(&mut sup, 14_010, 16_000, dip);
    assert!(sup.latched().contains(FaultCode::StuckSsr));
}

#[test]
fn a_sensor_recovering_from_an_implausible_reading_is_not_a_stuck_ssr() {
    let mut sup = Supervisor::new();
    let repaired = |now: Instant| {
        let mut i = heater_off_rising(0.0)(now);
        if now.as_millis() < 1_000 {
            i.readings.boiler = Some(Celsius::new(-5.0));
        }
        i
    };
    run(&mut sup, 0, 5_000, repaired);
    assert!(sup.latched().is_empty());
}

#[test]
fn f04_cannot_be_cleared_while_the_boiler_is_still_heating() {
    let mut sup = Supervisor::new();
    let rising = |now: Instant| {
        let mut i = heater_off_rising(1.0)(now);
        // Off → on at 12 s, then held.
        i.brew_rocker = now.as_millis() >= 12_000;
        i
    };
    run(&mut sup, 0, 60_000, rising);
    assert!(sup.latched().contains(FaultCode::StuckSsr));
}

#[test]
fn over_pressure_latches_f06_after_200_ms_above_10_8_bar() {
    let mut sup = Supervisor::new();
    let high = |now| {
        let mut i = brewing(now);
        i.readings.pressure = Some(Bar::new(10.875));
        i
    };
    for (ms, step) in run(&mut sup, 0, 200, high) {
        if ms < 200 {
            assert!(step.newly_latched.is_empty(), "latched early at {ms} ms");
            assert_eq!(step.command.pump(), Rpm::new(2_000.0));
        } else {
            assert_eq!(step.newly_latched, FaultSet::of(FaultCode::OverPressure));
            assert_safe(step);
        }
    }
}

#[test]
fn pressure_at_10_8_bar_is_not_over_pressure() {
    let mut sup = Supervisor::new();
    let at_limit = |now| {
        let mut i = brewing(now);
        i.readings.pressure = Some(Bar::new(10.8));
        i
    };
    for (_, step) in run(&mut sup, 0, 5_000, at_limit) {
        assert!(step.newly_latched.is_empty());
    }
}

#[test]
fn a_dip_to_10_8_bar_restarts_the_over_pressure_window() {
    let mut sup = Supervisor::new();
    let spiky = |now: Instant| {
        let mut i = brewing(now);
        // Above for 190 ms, one step at the limit, repeat.
        let above = now.as_millis() % 200 != 190;
        i.readings.pressure = Some(Bar::new(if above { 10.875 } else { 10.8 }));
        i
    };
    for (ms, step) in run(&mut sup, 0, 2_000, spiky) {
        assert!(step.newly_latched.is_empty(), "latched at {ms} ms");
    }
}

/// Pump commanded to 0, last tacho edge at t = 0, boiler pressure `bar`.
fn pump_off_at(bar: f32) -> impl Fn(Instant) -> Inputs {
    move |now| {
        let mut i = brewing(now);
        i.demand.pump = Rpm::new(0.0);
        i.readings.last_tacho_edge = Some(at(0));
        i.readings.pressure = Some(Bar::new(bar));
        i
    }
}

#[test]
fn the_relief_valve_may_open_with_the_pump_stopped() {
    // Stopped: no edge since t = 0, so from 1 s (L-14's time) on.
    let mut sup = Supervisor::new();
    run(&mut sup, 1_000, 60_000, pump_off_at(11.5));
    assert!(sup.latched().is_empty());
}

#[test]
fn over_pressure_with_the_pump_stopped_latches_after_its_hold_time() {
    let mut sup = Supervisor::new();
    for (ms, step) in run(&mut sup, 1_000, 1_200, pump_off_at(11.75)) {
        if ms < 1_200 {
            assert!(step.newly_latched.is_empty(), "latched early at {ms} ms");
        } else {
            assert_eq!(step.newly_latched, FaultSet::of(FaultCode::OverPressure));
            assert_safe(step);
        }
    }
}

#[test]
fn a_pump_still_turning_after_a_stop_command_counts_as_running() {
    let mut sup = Supervisor::new();
    let coasting = |now| {
        let mut i = pump_off_at(10.875)(now);
        i.readings.last_tacho_edge = Some(now);
        i
    };
    run(&mut sup, 0, 190, coasting);
    assert!(sup.latched().is_empty());
    run(&mut sup, 200, 200, coasting);
    assert!(sup.latched().contains(FaultCode::OverPressure));
}

#[test]
fn a_pump_commanded_on_counts_as_running_without_tacho_edges() {
    let mut sup = Supervisor::new();
    let no_tacho = |now| {
        let mut i = brewing(now);
        i.readings.last_tacho_edge = None;
        i.readings.pressure = Some(Bar::new(10.875));
        i
    };
    // The command of the first step is what counts as running from the second.
    run(&mut sup, 0, 210, no_tacho);
    assert_eq!(sup.latched(), FaultSet::of(FaultCode::OverPressure));
}

#[test]
fn an_unreadable_sample_does_not_restart_the_over_pressure_window() {
    let mut sup = Supervisor::new();
    // 12 bar for 50 ms, unreadable for 50 ms, repeat: neither window alone
    // reaches its hold, but the over-pressure is real.
    let flicker = |now: Instant| {
        let mut i = brewing(now);
        i.readings.pressure = (now.as_millis() % 100 < 50).then_some(Bar::new(12.0));
        i
    };
    for (ms, step) in run(&mut sup, 0, 200, flicker) {
        if ms < 200 {
            assert!(step.newly_latched.is_empty(), "latched early at {ms} ms");
        } else {
            assert_eq!(step.newly_latched, FaultSet::of(FaultCode::OverPressure));
            assert_safe(step);
        }
    }
}

#[test]
fn a_non_finite_pressure_reading_latches_f11_after_100_ms() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut sup = Supervisor::new();
        let bad = |now| {
            let mut i = brewing(now);
            i.readings.pressure = Some(Bar::new(value));
            i
        };
        for (ms, step) in run(&mut sup, 0, 100, bad) {
            if ms < 100 {
                assert!(
                    step.newly_latched.is_empty(),
                    "{value}: latched early at {ms} ms"
                );
            } else {
                assert_eq!(
                    step.newly_latched,
                    FaultSet::of(FaultCode::PressureSensor),
                    "{value}"
                );
                assert_safe(step);
            }
        }
    }
}

#[test]
fn a_non_finite_boiler_reading_latches_f03_and_cuts_outputs_in_the_same_step() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut sup = Supervisor::new();
        let mut inputs = brewing(at(0));
        inputs.readings.boiler = Some(Celsius::new(value));
        let step = sup.step(at(0), &inputs);
        assert_eq!(
            step.newly_latched,
            FaultSet::of(FaultCode::TcOpen),
            "{value}"
        );
        assert_safe(step);
    }
}

#[test]
fn invalid_pressure_latches_f11_after_100_ms() {
    let mut sup = Supervisor::new();
    let invalid = |now| {
        let mut i = brewing(now);
        i.readings.pressure = None;
        i
    };
    for (ms, step) in run(&mut sup, 0, 100, invalid) {
        if ms < 100 {
            assert!(step.newly_latched.is_empty(), "latched early at {ms} ms");
        } else {
            assert_eq!(step.newly_latched, FaultSet::of(FaultCode::PressureSensor));
            assert_safe(step);
        }
    }
}

#[test]
fn a_valid_pressure_reading_restarts_the_l25_window() {
    let mut sup = Supervisor::new();
    let glitchy = |now: Instant| {
        let mut i = brewing(now);
        // Invalid for 90 ms, one valid reading, repeat.
        if now.as_millis() % 100 != 90 {
            i.readings.pressure = None;
        }
        i
    };
    for (ms, step) in run(&mut sup, 0, 2_000, glitchy) {
        assert!(step.newly_latched.is_empty(), "latched at {ms} ms");
    }
}

#[test]
fn pump_stall_latches_f08_after_1_s_without_a_tacho_edge() {
    let mut sup = Supervisor::new();
    // The pump is commanded from t = 0; the only edge ever seen is at 0.
    let stalled = |now| {
        let mut i = brewing(now);
        i.readings.last_tacho_edge = Some(at(0));
        i
    };
    for (ms, step) in run(&mut sup, 0, 1_000, stalled) {
        if ms < 1_000 {
            assert!(step.newly_latched.is_empty(), "latched early at {ms} ms");
        } else {
            assert_eq!(step.newly_latched, FaultSet::of(FaultCode::PumpStall));
            assert_safe(step);
        }
    }
}

#[test]
fn a_stall_counts_from_the_pump_start_when_the_last_edge_is_older() {
    let mut sup = Supervisor::new();
    let mut idle = brewing(at(0));
    idle.demand.pump = Rpm::new(0.0);
    idle.readings.last_tacho_edge = Some(at(0));
    sup.step(at(0), &idle);
    // Starts at 5 s; no new edge ever arrives.
    let stalled = |now| {
        let mut i = brewing(now);
        i.readings.last_tacho_edge = Some(at(0));
        i
    };
    for (ms, step) in run(&mut sup, 5_000, 6_000, stalled) {
        assert_eq!(step.newly_latched.is_empty(), ms < 6_000, "at {ms} ms");
    }
}

#[test]
fn tacho_edges_keep_a_running_pump_clear() {
    let mut sup = Supervisor::new();
    for (ms, step) in run(&mut sup, 0, 5_000, brewing) {
        assert!(step.newly_latched.is_empty(), "latched at {ms} ms");
    }
}

#[test]
fn a_pump_commanded_below_300_rpm_never_stalls() {
    let mut sup = Supervisor::new();
    let slow = |now| {
        let mut i = brewing(now);
        i.demand.pump = Rpm::new(299.0);
        i.readings.last_tacho_edge = None;
        i
    };
    for (ms, step) in run(&mut sup, 0, 5_000, slow) {
        assert!(step.newly_latched.is_empty(), "latched at {ms} ms");
    }
}

// ---- Pump gate (invariant 2, L-01 brew pressure ceiling, L-24 pump speed command cap) ----

#[test]
fn pump_speed_is_clipped_to_the_l24_cap() {
    for (asked, expected) in [(3_000.0, 2_800.0), (2_800.0, 2_800.0), (2_799.0, 2_799.0)] {
        let mut sup = Supervisor::new();
        let mut inputs = brewing(at(0));
        inputs.demand.pump = Rpm::new(asked);
        let step = sup.step(at(0), &inputs);
        assert_eq!(step.command.pump(), Rpm::new(expected), "asked {asked}");
        assert!(step.newly_latched.is_empty());
    }
}

#[test]
fn a_negative_or_nan_pump_demand_stops_the_pump() {
    for asked in [-100.0, f32::NAN] {
        let mut sup = Supervisor::new();
        let mut inputs = brewing(at(0));
        inputs.demand.pump = Rpm::new(asked);
        assert_eq!(sup.step(at(0), &inputs).command.pump(), Rpm::new(0.0));
    }
}

#[test]
fn pump_runs_only_with_a_pressure_limit_at_or_below_l01() {
    for (limit, runs) in [(10.0, true), (10.25, false), (f32::NAN, false)] {
        let mut sup = Supervisor::new();
        let mut inputs = brewing(at(0));
        inputs.demand.pressure_limit = Bar::new(limit);
        let step = sup.step(at(0), &inputs);
        assert_eq!(step.command.pump() > Rpm::new(0.0), runs, "limit {limit}");
        assert!(step.newly_latched.is_empty());
    }
}

#[test]
fn pump_needs_the_flow_permit() {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.permit.flow = false;
    assert_eq!(sup.step(at(0), &inputs).command.pump(), Rpm::new(0.0));
}

// ---- Faults reported from outside (detectors, self-test, runner) ----

#[test]
fn every_fault_latches_and_cuts_outputs_in_the_same_step() {
    for fault in FaultCode::ALL {
        let mut sup = Supervisor::new();
        let mut inputs = brewing(at(0));
        inputs.reported = FaultSet::of(fault);
        let step = sup.step(at(0), &inputs);
        assert_eq!(step.newly_latched, FaultSet::of(fault));
        assert_safe(step);
        assert_eq!(sup.shown_fault(), Some(fault));
    }
}

#[test]
fn a_latched_fault_is_reported_once() {
    let mut sup = latched_with(FaultCode::DryRun);
    let mut inputs = brewing(at(10));
    inputs.reported = FaultSet::of(FaultCode::DryRun);
    assert!(sup.step(at(10), &inputs).newly_latched.is_empty());
}

// ---- Solenoid in a fault (D-083 safety supervisor rules, L-20 solenoid release delay) ----

#[test]
fn the_solenoid_releases_l20_after_a_fault() {
    let mut sup = Supervisor::new();
    sup.step(at(0), &brewing(at(0)));
    let mut inputs = brewing(at(100));
    inputs.reported = FaultSet::of(FaultCode::SelfTest);
    let step = sup.step(at(100), &inputs);
    assert_safe(step);
    assert!(step.command.solenoid(), "released before L-20");
    for (ms, step) in run(&mut sup, 110, 2_100, brewing) {
        assert_safe(step);
        assert_eq!(step.command.solenoid(), ms < 2_100, "at {ms} ms");
    }
}

#[test]
fn a_fault_never_energizes_the_solenoid() {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.demand.solenoid = false;
    inputs.reported = FaultSet::of(FaultCode::StuckSsr);
    assert!(!sup.step(at(0), &inputs).command.solenoid());
    for (_, step) in run(&mut sup, 10, 3_000, brewing) {
        assert!(!step.command.solenoid());
    }
}

// ---- Latching and clearing (invariant 6, D-083 safety supervisor rules) ----

/// Brewing inputs with the rocker as given.
fn with_rocker(on: bool) -> impl Fn(Instant) -> Inputs {
    move |now| {
        let mut i = brewing(now);
        i.brew_rocker = on;
        i
    }
}

#[test]
fn a_fault_stays_latched_after_its_condition_clears() {
    let mut sup = latched_with(FaultCode::TcOpen);
    for (_, step) in run(&mut sup, 10, 10_000, with_rocker(false)) {
        assert_safe(step);
    }
    assert!(sup.latched().contains(FaultCode::TcOpen));
}

#[test]
fn a_rocker_left_on_never_clears_a_fault() {
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.brew_rocker = true;
    inputs.reported = FaultSet::of(FaultCode::DryRun);
    sup.step(at(0), &inputs);
    for (_, step) in run(&mut sup, 10, 10_000, with_rocker(true)) {
        assert_safe(step);
    }
    assert!(!sup.latched().is_empty());
}

#[test]
fn rocker_off_then_on_for_3_s_clears_the_fault() {
    let mut sup = latched_with(FaultCode::DryRun);
    sup.step(at(10), &with_rocker(false)(at(10)));
    // On from 20 ms: still latched at 3010 ms, clear at 3020 ms.
    for (_, step) in run(&mut sup, 20, 3_010, with_rocker(true)) {
        assert_safe(step);
    }
    assert!(!sup.latched().is_empty(), "cleared early");
    let step = sup.step(at(3_020), &with_rocker(true)(at(3_020)));
    assert!(sup.latched().is_empty());
    assert_eq!(sup.shown_fault(), None);
    assert!(step.command.heater(), "outputs follow the permits again");
}

#[test]
fn a_fault_is_not_cleared_while_its_condition_is_present() {
    let mut sup = latched_with(FaultCode::TcOpen);
    let open = |on| {
        move |now| {
            let mut i = with_rocker(on)(now);
            i.readings.boiler = None;
            i
        }
    };
    sup.step(at(10), &open(false)(at(10)));
    for (_, step) in run(&mut sup, 20, 10_000, open(true)) {
        assert_safe(step);
    }
    assert!(sup.latched().contains(FaultCode::TcOpen));
}

#[test]
fn a_condition_during_the_hold_restarts_it() {
    let mut sup = latched_with(FaultCode::TcOpen);
    sup.step(at(10), &with_rocker(false)(at(10)));
    // Rocker on from 20 ms; the TC opens again for one step at 2000 ms.
    let flicker = |now: Instant| {
        let mut i = with_rocker(true)(now);
        if now.as_millis() == 2_000 {
            i.readings.boiler = None;
        }
        i
    };
    // Without the flicker it would clear at 3020 ms; with it, the hold
    // restarts at 2010 ms, so it is still latched at 5000 ms and clears at
    // 5010 ms.
    for (_, step) in run(&mut sup, 20, 5_000, flicker) {
        assert_safe(step);
    }
    assert!(!sup.latched().is_empty(), "cleared early");
    sup.step(at(5_010), &with_rocker(true)(at(5_010)));
    assert!(sup.latched().is_empty());
}

#[test]
fn a_new_fault_during_the_hold_needs_a_fresh_press() {
    let mut sup = latched_with(FaultCode::DryRun);
    sup.step(at(10), &with_rocker(false)(at(10)));
    run(&mut sup, 20, 1_000, with_rocker(true));
    let mut inputs = with_rocker(true)(at(1_010));
    inputs.reported = FaultSet::of(FaultCode::HeaterNotHeating);
    sup.step(at(1_010), &inputs);
    for (_, step) in run(&mut sup, 1_020, 10_000, with_rocker(true)) {
        assert_safe(step);
    }
    assert!(sup.latched().contains(FaultCode::HeaterNotHeating));
}

// ---- What the LEDs show (D-076 three red status LEDs) ----

#[test]
fn leds_show_f04_over_any_other_fault_otherwise_the_first() {
    let mut sup = latched_with(FaultCode::TcImplausible);
    let mut inputs = brewing(at(10));
    inputs.reported = FaultSet::of(FaultCode::HeaterNotHeating);
    sup.step(at(10), &inputs);
    assert_eq!(sup.shown_fault(), Some(FaultCode::TcImplausible));
    inputs.reported = FaultSet::of(FaultCode::StuckSsr);
    sup.step(at(20), &inputs);
    assert_eq!(sup.shown_fault(), Some(FaultCode::StuckSsr));
}

#[test]
fn a_fault_both_detected_and_reported_in_one_step_still_latches() {
    // The supervisor sees the open TC itself and a detector reports F03
    // (TC open / short) in the same step: the two must not cancel.
    let mut sup = Supervisor::new();
    let mut inputs = brewing(at(0));
    inputs.readings.boiler = None;
    inputs.reported = FaultSet::of(FaultCode::TcOpen);
    let step = sup.step(at(0), &inputs);
    assert!(step.newly_latched.contains(FaultCode::TcOpen));
    assert_safe(step);
}
