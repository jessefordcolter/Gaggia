//! Pressure / flow controller tests. The pump and the gains are test values,
//! chosen so the arithmetic is exact in binary floating point.

use super::*;

/// 60 mL/rev: 1 rpm moves 1 mL/s, so speeds read as flows. No offset; slip
/// 2 mL/s per bar.
const PUMP: PumpModel = PumpModel {
    ml_per_rev: 60.0,
    offset: MlPerSec::new(0.0),
    slip_per_bar: 2.0,
};

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

fn params(pressure: (f32, f32), flow: (f32, f32)) -> Params {
    let gains = |(kp, ki)| Gains { kp, ki };
    Params {
        pump: PUMP,
        pressure: gains(pressure),
        flow: gains(flow),
    }
}

/// The pump turns at `speed` and the boiler is at `pressure`.
fn inputs(ceilings: (f32, f32), pressure: f32, speed: f32) -> Inputs {
    Inputs {
        ceilings: Ceilings {
            pressure: Bar::new(ceilings.0),
            flow: MlPerSec::new(ceilings.1),
        },
        pressure: Some(Bar::new(pressure)),
        speed: Some(Rpm::new(speed)),
    }
}

/// A flow ceiling that never binds.
const FREE: f32 = 10_000.0;

#[test]
fn the_pump_model_turns_speed_into_flow_and_back() {
    let pump = PumpModel {
        ml_per_rev: 0.375,
        offset: MlPerSec::new(2.0),
        slip_per_bar: 1.0,
    };
    // 3 + 2 + 1 × 4 = 9 mL/s moved, at 0.375 mL/rev.
    let speed = pump.speed_for(MlPerSec::new(3.0), Bar::new(4.0));
    assert_eq!(speed, Rpm::new(1_440.0));
    assert_eq!(pump.flow(speed, Bar::new(4.0)), MlPerSec::new(3.0));
    // Too slow for this pressure: no flow, never backward.
    assert_eq!(
        pump.flow(Rpm::new(100.0), Bar::new(4.0)),
        MlPerSec::new(0.0)
    );
}

#[test]
fn pressure_is_held_by_the_slip_speed_plus_kp_times_the_error() {
    let p = params((10.0, 0.0), (0.0, 0.0));
    // Slip at 9 bar is 18 rpm; 1 bar short at kp = 10 adds 10.
    let speed = Controller::new().step(at(0), &p, &inputs((9.0, FREE), 8.0, 0.0));
    assert_eq!(speed, Rpm::new(28.0));
}

#[test]
fn the_pressure_integral_adds_ki_times_error_times_time() {
    let p = params((0.0, 4.0), (0.0, 0.0));
    let mut c = Controller::new();
    c.step(at(0), &p, &inputs((9.0, FREE), 8.0, 0.0));
    // 1 bar short for 2 s at 4 rpm per bar per second.
    let speed = c.step(at(2_000), &p, &inputs((9.0, FREE), 8.0, 0.0));
    assert_eq!(speed, Rpm::new(18.0 + 8.0));
}

#[test]
fn flow_is_held_at_the_measured_pressure() {
    let p = params((0.0, 0.0), (0.0, 0.0));
    let mut c = Controller::new();
    // 3 mL/s plus the slip at the measured pressure, whatever it is.
    for (pressure, speed) in [(0.0, 3.0), (2.0, 7.0), (4.0, 11.0)] {
        let got = c.step(at(0), &p, &inputs((9.0, 3.0), pressure, speed));
        assert_eq!(got, Rpm::new(speed), "{pressure} bar");
    }
}

#[test]
fn a_pump_that_turns_too_slowly_is_sped_up_until_the_flow_is_right() {
    let p = params((0.0, 0.0), (0.5, 0.25));
    let mut c = Controller::new();
    // At 2 bar, 5 rpm gives 1 mL/s instead of 3: kp adds 0.5 × 2…
    let slow = inputs((9.0, 3.0), 2.0, 5.0);
    assert_eq!(c.step(at(0), &p, &slow), Rpm::new(8.0));
    // …and 2 s of it add 0.25 × 2 × 2.
    assert_eq!(c.step(at(2_000), &p, &slow), Rpm::new(9.0));
}

#[test]
fn an_unknown_speed_leaves_the_flow_on_its_feed_forward() {
    let p = params((0.0, 0.0), (0.5, 0.25));
    let mut c = Controller::new();
    for bad in [None, Some(Rpm::new(f32::NAN))] {
        let mut i = inputs((9.0, 3.0), 2.0, 0.0);
        i.speed = bad;
        assert_eq!(c.step(at(0), &p, &i), Rpm::new(7.0));
        assert_eq!(c.step(at(2_000), &p, &i), Rpm::new(7.0));
    }
}

#[test]
fn the_lower_ceiling_holds_the_pump() {
    let p = params((10.0, 0.0), (0.0, 0.0));
    let mut c = Controller::new();
    // Far below 9 bar, 2 mL/s is the limit: 2 + 2 × 4.
    assert_eq!(
        c.step(at(0), &p, &inputs((9.0, 2.0), 4.0, 10.0)),
        Rpm::new(10.0)
    );
    // Above the ceiling, pressure is: 18 − 10 × 1.
    assert_eq!(
        c.step(at(10), &p, &inputs((9.0, 2.0), 10.0, 22.0)),
        Rpm::new(8.0)
    );
}

#[test]
fn the_pressure_loop_slows_the_pump_before_the_target_is_reached() {
    let p = params((10.0, 0.0), (0.0, 0.0));
    let mut c = Controller::new();
    // 60 mL/s fills fast: 60 + 2 × 4 at 4 bar, with 18 + 10 × 5 still equal.
    let mut speed = |bar| c.step(at(0), &p, &inputs((9.0, 60.0), bar, 0.0)).get();
    assert_eq!(speed(3.0), 66.0);
    assert_eq!(speed(4.0), 68.0);
    // From there the pressure loop slows it: 18 + 10 × 4, not 70.
    assert_eq!(speed(5.0), 58.0);
}

#[test]
fn a_rising_pressure_ceiling_does_not_disturb_the_integral() {
    // A ramp changes the ceilings every step while pressure holds the pump;
    // each change must not count the proportional part into the integral.
    let p = params((10.0, 0.0), (0.0, 0.0));
    let mut c = Controller::new();
    for (step, ceiling) in [(0, 5.0), (1, 5.5), (2, 6.0), (3, 6.5)] {
        let speed = c.step(
            at(step * 10),
            &p,
            &inputs((ceiling, FREE), ceiling - 1.0, 0.0),
        );
        assert_eq!(speed, Rpm::new(2.0 * ceiling + 10.0));
    }
}

#[test]
fn a_ramp_while_flow_holds_the_pump_does_not_count_the_fill_as_puck_flow() {
    let p = params((10.0, 0.0), (0.0, 0.0));
    let mut c = Controller::new();
    // 2 mL/s at 4 bar holds the pump all through the ramp.
    for (ms, ceiling) in [(0, 5.0), (10, 7.0), (20, 9.0)] {
        let speed = c.step(at(ms), &p, &inputs((ceiling, 2.0), 4.0, 10.0));
        assert_eq!(speed, Rpm::new(10.0));
    }
    // At 9 bar only the slip speed is left, not slip plus 2 mL/s.
    let speed = c.step(at(30), &p, &inputs((9.0, 2.0), 9.0, 20.0));
    assert_eq!(speed, Rpm::new(18.0));
}

#[test]
fn a_constant_pressure_ceiling_does_not_count_the_rise_as_puck_flow() {
    let p = params((2.0, 0.0), (0.0, 0.0));
    let mut c = Controller::new();
    // Flow holds at 8.25 bar: 2 + 16.5, under 18 + 2 × 0.75.
    let rising = c.step(at(0), &p, &inputs((9.0, 2.0), 8.25, 18.5));
    assert_eq!(rising, Rpm::new(18.5));
    // Pressure takes over before 9 bar: 18 + 2 × 0.25, nothing added.
    let near = c.step(at(10), &p, &inputs((9.0, 2.0), 8.75, 19.5));
    assert_eq!(near, Rpm::new(18.5));
}

#[test]
fn switching_from_flow_to_the_pressure_already_there_does_not_move_the_speed() {
    let p = params((10.0, 4.0), (0.0, 0.0));
    let mut c = Controller::new();
    // 3 mL/s at 6 bar: 3 + 12.
    let flowing = c.step(at(0), &p, &inputs((9.0, 3.0), 6.0, 15.0));
    assert_eq!(flowing, Rpm::new(15.0));
    let holding = c.step(at(10), &p, &inputs((6.0, FREE), 6.0, 15.0));
    assert_eq!(holding, flowing);
}

#[test]
fn switching_from_pressure_to_the_flow_already_there_does_not_move_the_speed() {
    let p = params((10.0, 4.0), (0.0, 0.0));
    let mut c = Controller::new();
    c.step(at(0), &p, &inputs((6.0, FREE), 5.5, 0.0));
    // 0.5 bar short for 1 s: 12 + 2, so 2 mL/s go through the puck.
    c.step(at(1_000), &p, &inputs((6.0, FREE), 5.5, 0.0));
    let holding = c.step(at(1_000), &p, &inputs((6.0, FREE), 6.0, 14.0));
    assert_eq!(holding, Rpm::new(14.0));
    let flowing = c.step(at(1_010), &p, &inputs((9.0, 2.0), 6.0, 14.0));
    assert_eq!(flowing, holding);
}

#[test]
fn what_the_pressure_loop_has_learned_counts_when_choosing_the_lower_speed() {
    let p = params((0.0, 4.0), (0.0, 0.0));
    let mut c = Controller::new();
    c.step(at(0), &p, &inputs((6.0, FREE), 5.5, 0.0));
    // Integral 2, so holding 6 bar takes 14 rpm…
    c.step(at(1_000), &p, &inputs((6.0, FREE), 5.5, 0.0));
    // …and 1 mL/s takes 13: flow is the lower one.
    let speed = c.step(at(1_000), &p, &inputs((6.0, 1.0), 6.0, 13.0));
    assert_eq!(speed, Rpm::new(13.0));
}

#[test]
fn the_integral_falls_while_the_pressure_is_too_high() {
    let p = params((0.0, 4.0), (0.0, 0.0));
    let mut c = Controller::new();
    c.step(at(0), &p, &inputs((6.0, FREE), 6.5, 0.0));
    let speed = c.step(at(1_000), &p, &inputs((6.0, FREE), 6.5, 0.0));
    assert_eq!(speed, Rpm::new(12.0 - 2.0));
}

#[test]
fn an_integral_still_moves_when_the_speed_lands_exactly_on_a_limit() {
    // 9 bar's slip is 18 rpm; 2782 more is exactly L-24 (pump speed command
    // cap), and −18 exactly 0.
    for (pressure, ki, limit) in [(8.0, 2_782.0, PUMP_SPEED_CAP), (10.0, 18.0, STOPPED)] {
        let p = params((0.0, ki), (0.0, 0.0));
        let mut c = Controller::new();
        c.step(at(0), &p, &inputs((9.0, FREE), pressure, 0.0));
        let speed = c.step(at(1_000), &p, &inputs((9.0, FREE), pressure, 0.0));
        assert_eq!(speed, limit);
    }
}

#[test]
fn an_integral_does_not_grow_while_the_speed_is_at_its_cap() {
    // kp alone asks for more than L-24 (pump speed command cap).
    let p = params((1_000.0, 100.0), (0.0, 0.0));
    let mut c = Controller::new();
    for s in 0..=10 {
        let speed = c.step(at(s * 1_000), &p, &inputs((9.0, FREE), 1.0, 0.0));
        assert_eq!(speed, PUMP_SPEED_CAP);
    }
    // At the target only the slip speed is left.
    let speed = c.step(at(11_000), &p, &inputs((9.0, FREE), 9.0, 0.0));
    assert_eq!(speed, Rpm::new(18.0));
}

#[test]
fn an_integral_does_not_fall_while_the_pump_is_already_stopped() {
    let p = params((100.0, 100.0), (0.0, 0.0));
    let mut c = Controller::new();
    for s in 0..=10 {
        let speed = c.step(at(s * 1_000), &p, &inputs((6.0, FREE), 8.0, 0.0));
        assert_eq!(speed, STOPPED);
    }
    let speed = c.step(at(11_000), &p, &inputs((6.0, FREE), 6.0, 0.0));
    assert_eq!(speed, Rpm::new(12.0));
}

#[test]
fn a_pressure_ceiling_above_l01_counts_as_l01() {
    let p = params((10.0, 0.0), (0.0, 0.0));
    let over = inputs((12.0, FREE), 10.0, 0.0);
    assert_eq!(over.ceilings.clamped_pressure(), BREW_PRESSURE_CEILING);
    let at_l01 = inputs((10.0, FREE), 10.0, 0.0);
    assert_eq!(at_l01.ceilings.clamped_pressure(), BREW_PRESSURE_CEILING);
    let speed = Controller::new().step(at(0), &p, &over);
    assert_eq!(speed, Controller::new().step(at(0), &p, &at_l01));
}

#[test]
fn an_unusable_reading_or_ceiling_stops_the_pump() {
    // With an offset the pump needs speed even at 0 bar, so a ceiling of 0
    // must stop it rather than hold it there.
    let mut p = params((0.0, 0.0), (0.0, 0.0));
    p.pump.offset = MlPerSec::new(2.0);
    let nan = f32::NAN;
    for ceilings in [
        (0.0, 2.0),
        (-1.0, 2.0),
        (nan, 2.0),
        (9.0, 0.0),
        (9.0, nan),
        (9.0, f32::INFINITY),
    ] {
        let speed = Controller::new().step(at(0), &p, &inputs(ceilings, 4.0, 0.0));
        assert_eq!(speed, STOPPED, "{ceilings:?}");
    }
    for bad in [None, Some(Bar::new(nan))] {
        let mut i = inputs((9.0, 2.0), 4.0, 0.0);
        i.pressure = bad;
        assert_eq!(Controller::new().step(at(0), &p, &i), STOPPED);
    }
}

#[test]
fn one_bad_pressure_reading_does_not_lose_the_integral() {
    let p = params((0.0, 4.0), (0.0, 0.0));
    let mut c = Controller::new();
    let short = inputs((9.0, FREE), 8.0, 0.0);
    c.step(at(0), &p, &short);
    let before = c.step(at(1_000), &p, &short);
    let mut bad = short;
    bad.pressure = None;
    c.step(at(1_000), &p, &bad);
    assert_eq!(c.step(at(1_000), &p, &short), before);
}
