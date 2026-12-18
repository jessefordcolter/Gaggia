//! Profile engine tests. Times and ceilings are chosen so the arithmetic is
//! exact in binary floating point.

use super::*;

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

fn ceilings(pressure: f32, flow: f32) -> Ceilings {
    Ceilings {
        pressure: Bar::new(pressure),
        flow: MlPerSec::new(flow),
    }
}

fn phase(c: Ceilings, ramp_ms: u64, exit: Exit) -> Phase {
    Phase {
        ceilings: c,
        ramp: Millis::from_millis(ramp_ms),
        exit,
    }
}

fn profile(phases: &[Phase]) -> Profile {
    let mut slots = [None; MAX_PHASES];
    for (slot, phase) in slots.iter_mut().zip(phases) {
        *slot = Some(*phase);
    }
    Profile {
        id: ProfileId(7),
        phases: slots,
    }
}

const FIRST: (f32, f32) = (4.0, 2.0);
const SECOND: (f32, f32) = (8.0, 6.0);

/// Two phases without ramps; the first ends on `exit`, the second never.
fn two_phases(exit: Exit) -> Shot {
    Shot::new(
        at(0),
        profile(&[
            phase(ceilings(FIRST.0, FIRST.1), 0, exit),
            phase(ceilings(SECOND.0, SECOND.1), 0, Exit::NEVER),
        ]),
    )
}

fn inputs(pressure: f32, pumped: f32) -> Inputs {
    Inputs {
        pressure: Some(Bar::new(pressure)),
        pumped: Millilitres::new(pumped),
        weight: None,
    }
}

fn in_second(step: Step) -> bool {
    step.ceilings == ceilings(SECOND.0, SECOND.1)
}

#[test]
fn a_phase_ends_on_its_time() {
    let mut shot = two_phases(Exit {
        time: Some(Millis::from_millis(500)),
        ..Exit::NEVER
    });
    assert!(!in_second(shot.step(at(499), &inputs(1.0, 0.0))));
    assert!(in_second(shot.step(at(500), &inputs(1.0, 0.0))));
}

#[test]
fn a_phase_ends_on_the_volume_pumped_since_the_shot_began() {
    let mut shot = two_phases(Exit {
        volume: Some(Millilitres::new(10.0)),
        ..Exit::NEVER
    });
    assert!(!in_second(shot.step(at(0), &inputs(1.0, 9.5))));
    assert!(in_second(shot.step(at(10), &inputs(1.0, 10.0))));
}

#[test]
fn a_phase_ends_on_the_weight_in_the_cup_and_never_without_a_scale() {
    let mut shot = two_phases(Exit {
        weight: Some(Grams::new(36.0)),
        ..Exit::NEVER
    });
    let weighed = |weight| Inputs {
        weight,
        ..inputs(1.0, 0.0)
    };
    for weight in [None, Some(Grams::new(f32::NAN)), Some(Grams::new(35.5))] {
        assert!(!in_second(shot.step(at(0), &weighed(weight))), "{weight:?}");
    }
    assert!(in_second(
        shot.step(at(10), &weighed(Some(Grams::new(36.0))))
    ));
}

#[test]
fn a_phase_ends_when_the_pressure_has_risen_to_its_level() {
    let mut shot = two_phases(Exit {
        pressure: Some(Bar::new(3.0)),
        ..Exit::NEVER
    });
    assert!(!in_second(shot.step(at(0), &inputs(0.0, 0.0))));
    assert!(!in_second(shot.step(at(10), &inputs(2.5, 0.0))));
    assert!(in_second(shot.step(at(20), &inputs(3.0, 0.0))));
}

#[test]
fn pressure_left_over_from_warm_up_does_not_end_a_phase() {
    // D-088: the sealed boiler can start a shot at 11 bar.
    let mut shot = two_phases(Exit {
        pressure: Some(Bar::new(3.0)),
        ..Exit::NEVER
    });
    for (ms, bar) in [(0, 11.0), (10, 5.0), (20, 3.0), (30, 2.5)] {
        assert!(!in_second(shot.step(at(ms), &inputs(bar, 0.0))), "{bar}");
    }
    assert!(in_second(shot.step(at(40), &inputs(3.0, 0.0))));
}

#[test]
fn an_invalid_pressure_neither_ends_a_phase_nor_counts_as_low() {
    let mut shot = two_phases(Exit {
        pressure: Some(Bar::new(3.0)),
        ..Exit::NEVER
    });
    for bad in [
        None,
        Some(f32::NAN),
        Some(f32::NEG_INFINITY),
        Some(f32::INFINITY),
    ] {
        let i = Inputs {
            pressure: bad.map(Bar::new),
            ..inputs(0.0, 0.0)
        };
        assert!(!in_second(shot.step(at(0), &i)), "{bad:?}");
    }
    assert!(!in_second(shot.step(at(10), &inputs(11.0, 0.0))));
}

#[test]
fn the_first_condition_met_ends_the_phase() {
    let exit = Exit {
        time: Some(Millis::from_millis(1_000)),
        volume: Some(Millilitres::new(10.0)),
        ..Exit::NEVER
    };
    assert!(in_second(two_phases(exit).step(at(10), &inputs(1.0, 10.0))));
    assert!(in_second(
        two_phases(exit).step(at(1_000), &inputs(1.0, 0.0))
    ));
}

#[test]
fn phase_time_counts_from_the_start_of_the_phase() {
    let second = Some(Millis::from_millis(1_000));
    let exit = Exit {
        time: second,
        ..Exit::NEVER
    };
    let mut shot = Shot::new(
        at(0),
        profile(&[
            phase(ceilings(1.0, 1.0), 0, exit),
            phase(ceilings(2.0, 1.0), 0, exit),
        ]),
    );
    assert!(!shot.step(at(1_000), &inputs(1.0, 0.0)).done);
    assert!(!shot.step(at(1_999), &inputs(1.0, 0.0)).done);
    assert!(shot.step(at(2_000), &inputs(1.0, 0.0)).done);
}

#[test]
fn the_shot_is_done_when_the_last_phase_ends_and_keeps_its_ceilings() {
    let last = ceilings(6.0, 2.0);
    let exit = Exit {
        volume: Some(Millilitres::new(40.0)),
        ..Exit::NEVER
    };
    let mut shot = Shot::new(at(0), profile(&[phase(last, 0, exit)]));
    let before = shot.step(at(0), &inputs(6.0, 39.0));
    assert_eq!((before.ceilings, before.done), (last, false));
    for ms in [10, 20] {
        let after = shot.step(at(ms), &inputs(6.0, 40.0));
        assert_eq!((after.ceilings, after.done), (last, true));
    }
}

#[test]
fn a_profile_may_use_every_phase_slot() {
    let exit = Exit {
        time: Some(Millis::from_millis(0)),
        ..Exit::NEVER
    };
    let full = profile(&[phase(ceilings(1.0, 1.0), 0, exit); MAX_PHASES]);
    let mut shot = Shot::new(at(0), full);
    for _ in 1..MAX_PHASES {
        assert!(!shot.step(at(0), &inputs(1.0, 0.0)).done);
    }
    assert!(shot.step(at(0), &inputs(1.0, 0.0)).done);
}

#[test]
fn a_profile_without_phases_is_done_at_once_and_moves_no_water() {
    let step = Shot::new(at(0), profile(&[])).step(at(0), &inputs(1.0, 0.0));
    assert!(step.done);
    assert_eq!(step.ceilings, ceilings(0.0, 0.0));
}

#[test]
fn a_ramp_moves_both_ceilings_in_a_straight_line() {
    let mut shot = Shot::new(
        at(0),
        profile(&[
            phase(
                ceilings(2.0, 4.0),
                0,
                Exit {
                    time: Some(Millis::from_millis(1_000)),
                    ..Exit::NEVER
                },
            ),
            phase(ceilings(10.0, 2.0), 2_000, Exit::NEVER),
        ]),
    );
    for (ms, expected) in [
        (0, (2.0, 4.0)),
        (1_000, (2.0, 4.0)),
        (1_500, (4.0, 3.5)),
        (2_000, (6.0, 3.0)),
        (3_000, (10.0, 2.0)),
        (9_000, (10.0, 2.0)),
    ] {
        let got = shot.step(at(ms), &inputs(1.0, 0.0)).ceilings;
        assert_eq!(got, ceilings(expected.0, expected.1), "{ms} ms");
    }
}

#[test]
fn the_first_phase_ramps_from_zero() {
    let mut shot = Shot::new(
        at(0),
        profile(&[phase(ceilings(8.0, 4.0), 1_000, Exit::NEVER)]),
    );
    let mut step = |ms| shot.step(at(ms), &inputs(0.0, 0.0)).ceilings;
    assert_eq!(step(0), ceilings(0.0, 0.0));
    assert_eq!(step(250), ceilings(2.0, 1.0));
}

#[test]
fn a_phase_that_ends_during_its_ramp_hands_over_without_a_jump() {
    let exit = Exit {
        time: Some(Millis::from_millis(500)),
        ..Exit::NEVER
    };
    let mut shot = Shot::new(
        at(0),
        profile(&[
            phase(ceilings(8.0, 4.0), 1_000, exit),
            phase(ceilings(2.0, 4.0), 1_000, Exit::NEVER),
        ]),
    );
    // Halfway up, so the second ramp starts from 4 bar, not from 8.
    let mut step = |ms| shot.step(at(ms), &inputs(0.0, 0.0)).ceilings;
    assert_eq!(step(500), ceilings(4.0, 2.0));
    assert_eq!(step(1_000), ceilings(3.0, 3.0));
}

#[test]
fn no_pressure_after_the_fill_volume_means_no_puck() {
    let mut shot = Shot::new(at(0), FLAT_9_BAR);
    assert!(!shot.step(at(0), &inputs(0.25, 24.5)).no_puck);
    assert!(shot.step(at(10), &inputs(0.25, 25.0)).no_puck);
    // The answer stays.
    assert!(shot.step(at(20), &inputs(9.0, 26.0)).no_puck);
}

#[test]
fn a_puck_is_recognized_once_so_a_later_pause_is_not_a_flush() {
    let mut shot = Shot::new(at(0), FLAT_9_BAR);
    assert!(!shot.step(at(0), &inputs(0.5, 25.0)).no_puck);
    assert!(!shot.step(at(10), &inputs(0.0, 30.0)).no_puck);
}

#[test]
fn pressure_left_over_from_warm_up_is_not_a_puck() {
    let mut shot = Shot::new(at(0), FLAT_9_BAR);
    shot.step(at(0), &inputs(11.0, 0.0));
    assert!(shot.step(at(10), &inputs(0.25, 25.0)).no_puck);
}

#[test]
fn the_puck_check_waits_for_a_valid_pressure() {
    let mut shot = Shot::new(at(0), FLAT_9_BAR);
    for bad in [None, Some(Bar::new(f32::NAN))] {
        let i = Inputs {
            pressure: bad,
            ..inputs(0.0, 25.0)
        };
        assert!(!shot.step(at(0), &i).no_puck);
    }
    assert!(shot.step(at(10), &inputs(0.25, 25.0)).no_puck);
}

#[test]
fn the_default_profile_fills_slowly_then_ramps_to_9_bar_until_the_rocker() {
    let mut shot = Shot::new(at(0), DEFAULT);
    for (ms, pressure, flow) in [
        (0, 3.0, 2.0),
        (9_999, 3.0, 2.0),
        (11_500, 6.0, 2.5),
        (13_000, 9.0, 3.0),
        (110_000, 9.0, 3.0),
    ] {
        // The ramp starts in the step that ends the fill.
        if ms == 11_500 {
            shot.step(at(10_000), &inputs(2.0, 20.0));
        }
        let step = shot.step(at(ms), &inputs(2.0, 20.0));
        assert_eq!(step.ceilings, ceilings(pressure, flow), "{ms} ms");
        assert!(!step.done);
    }
}

#[test]
fn the_flat_profile_is_9_bar_from_the_first_step_until_the_rocker() {
    let mut shot = Shot::new(at(0), FLAT_9_BAR);
    for ms in [0, 110_000] {
        let step = shot.step(at(ms), &inputs(9.0, 60.0));
        assert_eq!(step.ceilings, ceilings(9.0, 3.0));
        assert!(!step.done);
    }
    assert_eq!(shot.profile().id, ProfileId(1));
}

#[test]
fn the_peak_pressure_leaves_out_what_was_left_from_warm_up() {
    let mut shot = Shot::new(at(0), FLAT_9_BAR);
    assert_eq!(shot.peak_pressure(), None);
    for (bar, peak) in [
        (11.0, 11.0),
        (0.5, 0.5),
        (9.25, 9.25),
        (8.0, 9.25),
        // Back at the lowest: the peak stays.
        (0.5, 9.25),
    ] {
        shot.step(at(0), &inputs(bar, 0.0));
        assert_eq!(shot.peak_pressure(), Some(Bar::new(peak)), "{bar}");
    }
}
