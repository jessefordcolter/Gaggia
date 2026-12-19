//! Fill tracker tests.

use super::*;

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

/// No flow.
fn inputs(state: MachineState, boiler: f32, pressure: f32) -> Inputs {
    Inputs {
        state,
        filling: false,
        boiler_tc: Some(Celsius::new(boiler)),
        pressure: Some(Bar::new(pressure)),
        flow: MlPerSec::new(0.0),
    }
}

/// A tracker that saw a full boiler at 0 ms.
fn full() -> FillTracker {
    let mut f = FillTracker::new(at(0));
    let i = inputs(MachineState::AtBrewTemp, 93.0, 2.0);
    assert_eq!(f.step(at(0), &i), Fill::Full);
    f
}

const TEN_MINUTES: u64 = 600_000;

#[test]
fn pressure_clearly_above_steam_proves_a_full_boiler() {
    // 2.0 bar of steam at 133.7 °C. Below 100 °C steam counts as 0 bar.
    for (t, p, fill) in [
        (20.0, 0.9, Fill::Unknown),
        (20.0, 1.0, Fill::Full),
        (133.7, 2.5, Fill::Unknown),
        (133.7, 3.1, Fill::Full),
    ] {
        let mut f = FillTracker::new(at(0));
        let i = inputs(MachineState::Adjusting, t, p);
        assert_eq!(f.step(at(0), &i), fill, "{t} °C, {p} bar");
    }
}

#[test]
fn a_boiler_stays_full_when_a_shot_or_flush_takes_the_pressure() {
    let mut f = full();
    for (ms, state) in [
        (10, MachineState::Brewing),
        (20, MachineState::Flushing),
        (30, MachineState::Adjusting),
        (40, MachineState::AtBrewTemp),
    ] {
        assert_eq!(f.step(at(ms), &inputs(state, 93.0, 0.0)), Fill::Full);
    }
}

#[test]
fn steam_hot_water_and_every_stop_make_the_fill_unknown() {
    use MachineState::*;
    for state in [SelfTest, Standby, Fault, SteamHeat, Steaming, HotWater] {
        let mut f = full();
        // Even with pressure: water may leave right after.
        let fill = f.step(at(10), &inputs(state, 93.0, 5.0));
        assert_eq!(fill, Fill::Unknown, "{state:?}");
        let fill = f.step(at(20), &inputs(Adjusting, 93.0, 0.0));
        assert_eq!(fill, Fill::Unknown, "{state:?}");
    }
}

#[test]
fn an_unusable_reading_changes_nothing() {
    for (boiler_tc, pressure) in [
        (None, Some(Bar::new(5.0))),
        (Some(Celsius::new(93.0)), None),
        (Some(Celsius::new(f32::NAN)), Some(Bar::new(5.0))),
        (Some(Celsius::new(93.0)), Some(Bar::new(f32::NAN))),
    ] {
        let i = Inputs {
            boiler_tc,
            pressure,
            ..inputs(MachineState::AtBrewTemp, 0.0, 0.0)
        };
        assert_eq!(full().step(at(TEN_MINUTES), &i), Fill::Full, "{i:?}");
        assert_eq!(FillTracker::new(at(0)).step(at(0), &i), Fill::Unknown);
    }
}

#[test]
fn a_top_up_is_due_10_minutes_after_water_last_moved() {
    let waiting = |p| inputs(MachineState::AtBrewTemp, 93.0, p);
    let mut f = full();
    f.step(at(5_000), &inputs(MachineState::Brewing, 93.0, 9.0));
    assert_eq!(f.step(at(TEN_MINUTES + 4_990), &waiting(0.4)), Fill::Full);
    // Enough pressure left: nothing is missing.
    assert_eq!(f.step(at(TEN_MINUTES + 5_000), &waiting(0.5)), Fill::Full);
    assert_eq!(f.step(at(TEN_MINUTES + 5_010), &waiting(0.4)), Fill::TopUp);
    // Due until it's full again, and the next one 10 minutes later.
    assert_eq!(f.step(at(TEN_MINUTES + 5_020), &waiting(0.9)), Fill::TopUp);
    let filling = Inputs {
        filling: true,
        ..inputs(MachineState::Adjusting, 93.0, 1.0)
    };
    let done = TEN_MINUTES + 6_000;
    assert_eq!(f.step(at(done), &filling), Fill::Full);
    assert_eq!(
        f.step(at(done + TEN_MINUTES - 10), &waiting(0.0)),
        Fill::Full
    );
    assert_eq!(f.step(at(done + TEN_MINUTES), &waiting(0.0)), Fill::TopUp);
}

#[test]
fn only_top_ups_and_waiting_count_for_the_leak() {
    let pumping = Inputs {
        filling: true,
        flow: MlPerSec::new(3.0),
        ..inputs(MachineState::Adjusting, 93.0, 0.0)
    };
    // Any other fill.
    let mut f = FillTracker::new(at(0));
    f.step(at(0), &pumping);
    f.step(at(2_000), &pumping);
    assert_eq!(f.leak().topped_up, Millilitres::new(0.0));
    assert_eq!(f.leak().waited, Millis::from_millis(0));

    let mut f = full();
    let waiting = inputs(MachineState::AtBrewTemp, 93.0, 0.0);
    assert_eq!(f.step(at(TEN_MINUTES), &waiting), Fill::TopUp);
    for s in 1..=3 {
        f.step(at(TEN_MINUTES + s * 1_000), &pumping);
    }
    assert_eq!(f.leak().topped_up, Millilitres::new(9.0));
    assert_eq!(f.leak().waited, Millis::from_millis(TEN_MINUTES));
}
