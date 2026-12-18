//! Temperature controller tests. Gains and powers are test values, chosen
//! so the arithmetic is exact in binary floating point.

use super::*;

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

fn params(kp: f32, ki: f32, kd: f32) -> Params {
    Params {
        gains: Gains { kp, ki, kd },
        heater_power: Watts::new(1_000.0),
        puck_offset: PuckOffset(CelsiusDelta::new(2.0)),
    }
}

/// Setpoint 93 °C at the puck, so the boiler target is 95 °C.
fn reading(boiler: f32) -> Inputs {
    Inputs {
        setpoint: Celsius::new(93.0),
        boiler_tc: Some(Celsius::new(boiler)),
        flow: MlPerSec::new(0.0),
        inlet: Celsius::new(20.0),
    }
}

#[test]
fn the_puck_sits_the_offset_below_the_boiler_tc() {
    let offset = PuckOffset(CelsiusDelta::new(2.0));
    assert_eq!(offset.puck(Celsius::new(95.0)), Celsius::new(93.0));
    assert_eq!(offset.boiler_target(Celsius::new(93.0)), Celsius::new(95.0));
}

#[test]
fn proportional_duty_is_kp_times_the_error_to_the_boiler_target() {
    let mut pid = Pid::new();
    // 1 °C below the 95 °C target.
    let duty = pid.step(at(0), &params(0.25, 0.0, 0.0), &reading(94.0));
    assert_eq!(duty, 0.25);
}

#[test]
fn the_integral_accumulates_ki_times_error_times_time() {
    let p = params(0.0, 0.125, 0.0);
    let mut pid = Pid::new();
    pid.step(at(0), &p, &reading(94.0));
    // 1 °C error for 2 s at ki = 0.125 /(°C·s).
    let duty = pid.step(at(2_000), &p, &reading(94.0));
    assert_eq!(duty, 0.25);
}

#[test]
fn the_integral_does_not_wind_up_while_the_output_is_saturated() {
    let p = params(1.0, 0.125, 0.0);
    let mut pid = Pid::new();
    // 75 °C below target for a 10 min warm-up: P alone saturates at 100 %.
    for s in 0..=600 {
        assert_eq!(pid.step(at(s * 1_000), &p, &reading(20.0)), 1.0);
    }
    // At the target the output is the integral alone: it never grew.
    assert_eq!(pid.step(at(601_000), &p, &reading(95.0)), 0.0);
}

#[test]
fn the_integral_stops_at_saturation_and_unwinds_as_soon_as_the_error_reverses() {
    let p = params(0.0, 0.5, 0.0);
    let mut pid = Pid::new();
    // 1 °C below target, a step a second: integral 0, 0.5, 1.0, then held
    // at 1.0 for 5 s more instead of growing to 3.5.
    for s in 0..=7 {
        pid.step(at(s * 1_000), &p, &reading(94.0));
    }
    // 1 °C above target for 1 s: 1.0 − 0.5. Had it wound up, this would
    // still be 100 %.
    assert_eq!(pid.step(at(8_000), &p, &reading(96.0)), 0.5);
}

/// The integral term alone, read without changing it: a copy takes one step
/// at P only, 0.5 °C below target, so the duty is 0.5 + integral. Valid for
/// integrals from −0.5 to 0.5.
fn integral(pid: &Pid, t: u64) -> f32 {
    pid.clone()
        .step(at(t), &params(1.0, 0.0, 0.0), &reading(94.5))
        - 0.5
}

#[test]
fn the_integral_does_not_wind_down_while_the_output_is_held_at_zero() {
    let p = params(1.0, 0.25, 0.0);
    let mut pid = Pid::new();
    // 1 °C above target for 3 s: P alone is −1, so the heater is already off.
    for s in 0..=3 {
        assert_eq!(pid.step(at(s * 1_000), &p, &reading(96.0)), 0.0);
    }
    assert_eq!(integral(&pid, 3_000), 0.0);
}

#[test]
fn the_integral_still_moves_when_the_output_lands_exactly_on_zero() {
    let p = params(0.0, 0.25, 0.0);
    let mut pid = Pid::new();
    pid.step(at(0), &p, &reading(94.0));
    pid.step(at(1_000), &p, &reading(94.0));
    assert_eq!(integral(&pid, 1_000), 0.25);
    // 1 °C above target for 1 s: 0.25 − 0.25 = 0, which is not past the limit.
    assert_eq!(pid.step(at(2_000), &p, &reading(96.0)), 0.0);
    assert_eq!(integral(&pid, 2_000), 0.0);
}

#[test]
fn a_saturated_output_still_integrates_an_error_that_brings_it_back() {
    // Off because the boiler rises fast (derivative), though it is still
    // 1 °C too cold: integrating that error moves the output toward range.
    let p = params(0.0, 0.25, 2.0);
    let mut pid = Pid::new();
    pid.step(at(0), &p, &reading(93.0));
    assert_eq!(pid.step(at(1_000), &p, &reading(94.0)), 0.0);
    assert_eq!(integral(&pid, 1_000), 0.25);
    // At 100 % from the shot feed-forward (4 mL/s ≈ 1254 W of 1000 W), 1 °C
    // too hot: the same on the other side.
    let p = params(0.0, 0.25, 0.0);
    let mut pid = Pid::new();
    let mut shot = reading(96.0);
    shot.flow = MlPerSec::new(4.0);
    pid.step(at(0), &p, &shot);
    assert_eq!(pid.step(at(1_000), &p, &shot), 1.0);
    assert_eq!(integral(&pid, 1_000), -0.25);
}

#[test]
fn the_derivative_counts_when_deciding_whether_the_output_is_saturated() {
    // P + I would be 1.5, but the rising boiler takes 1.0 off: the output is
    // in range, so the integral moves.
    let p = params(1.0, 0.5, 1.0);
    let mut pid = Pid::new();
    pid.step(at(0), &p, &reading(93.0));
    assert_eq!(pid.step(at(1_000), &p, &reading(94.0)), 0.5);
    assert_eq!(integral(&pid, 1_000), 0.5);
}

#[test]
fn the_feed_forward_counts_when_deciding_whether_the_output_is_saturated() {
    // The feed-forward alone asks for 125 %, so the integral holds, although
    // the PID terms are small.
    let p = params(0.0, 0.25, 0.0);
    let mut pid = Pid::new();
    let mut shot = reading(94.0);
    shot.flow = MlPerSec::new(4.0);
    for s in 0..=3 {
        assert_eq!(pid.step(at(s * 1_000), &p, &shot), 1.0);
    }
    assert_eq!(integral(&pid, 3_000), 0.0);
}

#[test]
fn two_steps_at_the_same_instant_have_no_derivative() {
    // No time has passed, so a change has no rate; dividing by zero would
    // ask for full heat.
    let p = params(0.0, 0.0, 1.0);
    let mut pid = Pid::new();
    pid.step(at(1_000), &p, &reading(90.0));
    assert_eq!(pid.step(at(1_000), &p, &reading(89.0)), 0.0);
    assert_eq!(pid.step(at(1_000), &p, &reading(89.0)), 0.0);
}

#[test]
fn the_derivative_acts_on_the_measurement_so_a_setpoint_change_gives_no_kick() {
    let p = params(0.0, 0.0, 10.0);
    let mut pid = Pid::new();
    pid.step(at(0), &p, &reading(90.0));
    let mut jumped = reading(90.0);
    jumped.setpoint = Celsius::new(100.0);
    assert_eq!(pid.step(at(1_000), &p, &jumped), 0.0);
    // A falling boiler (−0.25 °C in 1 s) asks for heat: 10 × 0.25.
    assert_eq!(pid.step(at(2_000), &p, &reading(89.75)), 1.0);
    let mut pid = Pid::new();
    pid.step(at(0), &p, &reading(90.0));
    assert_eq!(pid.step(at(1_000), &p, &reading(89.9375)), 0.625);
    // The same fall over 2 s is half the rate.
    assert_eq!(pid.step(at(3_000), &p, &reading(89.875)), 0.3125);
}

#[test]
fn feed_forward_supplies_the_heat_the_shot_water_takes() {
    let p = params(0.0, 0.0, 0.0);
    let mut pid = Pid::new();
    let mut shot = reading(95.0);
    assert_eq!(pid.step(at(0), &p, &shot), 0.0, "no flow, no feed-forward");
    // 1 mL/s × 4.18 J/(mL·K) × (95 − 20) °C = 313.5 W of 1000 W.
    shot.flow = MlPerSec::new(1.0);
    let one = pid.step(at(10), &p, &shot);
    assert!((one - 0.3135).abs() < 1e-6, "{one}");
    shot.flow = MlPerSec::new(2.0);
    let two = pid.step(at(20), &p, &shot);
    assert!((two - 2.0 * one).abs() < 1e-6, "scales with flow: {two}");
}

#[test]
fn an_invalid_reading_asks_for_no_heat_and_keeps_the_history() {
    let p = params(0.0, 0.125, 0.0);
    let mut pid = Pid::new();
    pid.step(at(0), &p, &reading(94.0));
    for bad in [None, Some(Celsius::new(f32::NAN))] {
        let mut inputs = reading(94.0);
        inputs.boiler_tc = bad;
        assert_eq!(pid.step(at(1_000), &p, &inputs), 0.0);
    }
    // History intact: 2 s of 1 °C error since the last valid step.
    assert_eq!(pid.step(at(2_000), &p, &reading(94.0)), 0.25);
}

#[test]
fn an_invalid_flow_counts_as_no_flow() {
    // 1 °C below target at kp = 0.25: the duty the PID gives on its own.
    let p = params(0.25, 0.0, 0.0);
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0] {
        let mut pid = Pid::new();
        let mut inputs = reading(94.0);
        inputs.flow = MlPerSec::new(bad);
        assert_eq!(pid.step(at(0), &p, &inputs), 0.25, "{bad}");
    }
}

// ---- The controller: PID and output together ----

#[test]
fn the_pid_runs_once_per_window() {
    // Derivative only, 1 °C/s: fed every 10 ms with a reading that steps
    // once at 500 ms, a per-step PID would see −0.25 °C in 10 ms and ask for
    // 100 %. Once per window it sees −0.25 °C in 1 s.
    let p = params(0.0, 0.0, 2.0);
    let mut controller = Controller::new();
    let boiler = |ms| if ms < 500 { 95.0 } else { 94.75 };
    let mut on = |from: u64| {
        (from..from + 1_000)
            .step_by(10)
            .filter(|&ms| controller.step(at(ms), &p, &reading(boiler(ms))))
            .count()
    };
    assert_eq!(on(0), 0, "steady at the start of the first window");
    // 2 × 0.25 °C/s = 50 %.
    assert_eq!(on(1_000), 50);
    assert_eq!(on(2_000), 0, "steady again");
}

// ---- Time-proportional output ----

/// Milliseconds on in the window starting at `start`, stepping every 1 ms.
fn on_ms(out: &mut TimeProportional, start: u64, duty: f32) -> u64 {
    (start..start + output::WINDOW.as_millis())
        .filter(|&ms| out.heater_on(at(ms), || duty))
        .count() as u64
}

#[test]
fn half_duty_is_on_for_the_first_half_of_each_window() {
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, 0.5), 500);
    assert!(out.heater_on(at(1_000), || 0.5));
    assert!(!out.heater_on(at(1_500), || 0.5));
}

#[test]
fn full_and_zero_duty_are_always_on_and_always_off() {
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, 1.0), 1_000);
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, 0.0), 0);
}

#[test]
fn duty_is_quantized_to_whole_mains_half_cycles() {
    // One half-cycle is 1/120 of the window, 8⅓ ms: on for ms 0–8.
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, 1.0 / 120.0), 9);
    // Less than half a half-cycle rounds to none.
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, 0.004), 0);
}

#[test]
fn a_duty_change_waits_for_the_next_window() {
    let mut out = TimeProportional::new();
    assert!(!out.heater_on(at(0), || 0.0));
    assert!(!out.heater_on(at(500), || 1.0), "still the 0 % window");
    assert!(
        out.heater_on(at(1_000), || 1.0),
        "new window takes the new duty"
    );
}

#[test]
fn a_nan_or_out_of_range_duty_is_clamped() {
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, f32::NAN), 0);
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, 7.0), 1_000);
    let mut out = TimeProportional::new();
    assert_eq!(on_ms(&mut out, 0, -1.0), 0);
}
