//! State machine tests: one per transition (§3.6 with D-086 state machine refinements; the coverage
//! table at the end checks that none is missing), the L-15 (water timeout) and L-19 (auto-off)
//! deadlines, invalid events, and the status LEDs. Together with the supervisor:
//! `machine/tests.rs`.

extern crate std;

use proto::MachineState as M;
use units::Millis;

use super::*;

/// Test loop period. The state machine measures windows from `now`, so any
/// period works; 10 ms puts a step exactly on every boundary.
const PERIOD_MS: u64 = 10;

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

fn ms(d: Millis) -> u64 {
    d.as_millis()
}

/// A cold, healthy machine with both rockers off.
fn quiet() -> Inputs {
    Inputs {
        brew_rocker: false,
        steam_rocker: false,
        boiler: Some(Celsius::new(20.0)),
        pressure_valid: true,
        faulted: false,
        brew_temp: BrewTemp::Below,
        fill: Fill::Full,
        steam_ready: false,
        trapped_water: false,
        shot_done: false,
        no_puck: false,
        flush_done: false,
        request: None,
    }
}

/// A state machine, the time of its next step and the inputs it will get.
struct Rig {
    sm: StateMachine,
    now: u64,
    inputs: Inputs,
}

impl Rig {
    fn new() -> Self {
        Self {
            sm: StateMachine::new(at(0)),
            now: 0,
            inputs: quiet(),
        }
    }

    /// One step at `self.now`; the next one is a period later. A request is
    /// sent once.
    fn step(&mut self) -> Output {
        let out = self.sm.step(at(self.now), &self.inputs);
        self.now += PERIOD_MS;
        self.inputs.request = None;
        out
    }

    /// One step at exactly `t`.
    fn step_at(&mut self, t: u64) -> Output {
        self.now = t;
        self.step()
    }

    fn kind(&self) -> M {
        self.sm.state().kind()
    }

    fn entered(&self) -> u64 {
        self.sm.entered.as_millis()
    }
}

// ---- Builders: reach each state the way a user would ----

/// SelfTest waiting for a first valid pressure reading.
fn self_test() -> Rig {
    let mut rig = Rig::new();
    rig.inputs.pressure_valid = false;
    rig.step();
    assert_eq!(rig.kind(), M::SelfTest);
    rig
}

fn heating() -> Rig {
    let mut rig = Rig::new();
    rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
    rig
}

fn at_brew_temp() -> Rig {
    let mut rig = heating();
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::AtBrewTemp);
    rig
}

fn brewing() -> Rig {
    let mut rig = at_brew_temp();
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::Brewing);
    rig
}

fn steam_heat() -> Rig {
    let mut rig = at_brew_temp();
    rig.inputs.steam_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
    rig
}

fn steaming() -> Rig {
    let mut rig = steam_heat();
    rig.inputs.steam_ready = true;
    rig.step();
    assert_eq!(rig.kind(), M::Steaming);
    rig
}

fn hot_water() -> Rig {
    let mut rig = steam_heat();
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::HotWater);
    rig
}

/// Adjusting after steam, boiler still above the brew band.
fn cooling() -> Rig {
    let mut rig = steam_heat();
    rig.inputs.steam_rocker = false;
    rig.inputs.brew_temp = BrewTemp::Above;
    rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
    rig
}

/// A flush started while heating up.
fn flushing() -> Rig {
    let mut rig = heating();
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::Flushing);
    rig
}

fn standby() -> Rig {
    let mut rig = at_brew_temp();
    rig.inputs.request = Some(Remote::Standby);
    rig.step();
    assert_eq!(rig.kind(), M::Standby);
    rig
}

fn fault() -> Rig {
    let mut rig = at_brew_temp();
    rig.inputs.faulted = true;
    rig.step();
    assert_eq!(rig.kind(), M::Fault);
    rig
}

const HEAT_ONLY: Permit = Permit {
    heat: true,
    flow: false,
    solenoid: false,
};
const EVERYTHING: Permit = Permit {
    heat: true,
    flow: true,
    solenoid: true,
};
const PUMP_STOPPED_SOLENOID_HELD: Permit = Permit {
    heat: true,
    flow: false,
    solenoid: true,
};

// ---- Boot and SelfTest ----

#[test]
fn power_on_starts_in_self_test_with_nothing_permitted() {
    let rig = Rig::new();
    assert_eq!(rig.kind(), M::SelfTest);
    assert_eq!(rig.sm.state().permit(), Permit::default());
}

#[test]
fn self_test_passes_into_adjusting_on_the_first_sane_readings() {
    let mut rig = Rig::new();
    let out = rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
    assert_eq!(out.permit, HEAT_ONLY);
    assert!(out.reported.is_empty());
}

#[test]
fn self_test_waits_without_heat_until_both_sensors_read_valid() {
    let mut rig = Rig::new();
    for (boiler, pressure_valid) in [
        (None, true),
        (Some(Celsius::new(20.0)), false),
        (None, false),
    ] {
        rig.inputs.boiler = boiler;
        rig.inputs.pressure_valid = pressure_valid;
        let out = rig.step();
        assert_eq!(rig.kind(), M::SelfTest);
        assert_eq!(out.permit, Permit::default());
        // The supervisor latches the sensor faults (F03, F11) itself.
        assert!(out.reported.is_empty());
    }
}

#[test]
fn self_test_reports_f09_and_enters_fault_on_an_implausible_boiler_reading() {
    for t in [-5.0, 165.5, f32::NAN] {
        let mut rig = Rig::new();
        rig.inputs.boiler = Some(Celsius::new(t));
        let out = rig.step();
        assert_eq!(out.reported, FaultSet::of(FaultCode::SelfTest), "{t}");
        assert_eq!(rig.kind(), M::Fault, "{t}");
        assert_eq!(out.permit, Permit::default(), "{t}");
    }
}

// ---- Transitions ----

#[test]
fn standby_wakes_into_self_test_on_a_wake_request() {
    let mut rig = standby();
    rig.inputs.request = Some(Remote::Wake);
    let out = rig.step();
    assert_eq!(out.reply, Some(Outcome::Accepted));
    assert_eq!(rig.kind(), M::SelfTest);
}

#[test]
fn standby_wakes_into_self_test_on_a_flick_of_either_rocker() {
    for steam in [false, true] {
        let mut rig = standby();
        if steam {
            rig.inputs.steam_rocker = true;
        } else {
            rig.inputs.brew_rocker = true;
        }
        rig.step();
        assert_eq!(rig.kind(), M::SelfTest, "steam: {steam}");
    }
}

#[test]
fn adjusting_becomes_at_brew_temp_when_the_brew_temperature_is_in_band() {
    let mut rig = heating();
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::AtBrewTemp);
}

#[test]
fn adjusting_goes_to_steam_heat_on_the_steam_rocker() {
    let mut rig = heating();
    rig.inputs.steam_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
}

#[test]
fn a_brew_rocker_edge_at_brew_temp_starts_a_shot_with_everything_permitted() {
    let mut rig = at_brew_temp();
    rig.inputs.brew_rocker = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Brewing);
    assert_eq!(out.event, Some(Event::ShotStarted));
    assert_eq!(out.permit, EVERYTHING);
}

/// Ends a running shot by `end`, then checks pump stop → L-20 (solenoid release delay) → solenoid
/// release → AtBrewTemp (D-038 shot end sequence).
fn assert_shot_ends(end: impl Fn(&mut Inputs)) {
    let mut rig = brewing();
    end(&mut rig.inputs);
    let stopped = rig.now;
    let out = rig.step();
    assert_eq!(out.event, Some(Event::ShotEnded));
    assert_eq!(out.permit, PUMP_STOPPED_SOLENOID_HELD);
    let held = ms(SOLENOID_RELEASE_DELAY);
    let out = rig.step_at(stopped + held - PERIOD_MS);
    assert_eq!(out.permit, PUMP_STOPPED_SOLENOID_HELD);
    assert_eq!(rig.kind(), M::Brewing);
    let out = rig.step_at(stopped + held);
    assert_eq!(rig.kind(), M::AtBrewTemp);
    assert_eq!(out.permit, HEAT_ONLY);
}

#[test]
fn brewing_ends_when_the_brew_rocker_goes_off() {
    assert_shot_ends(|i| i.brew_rocker = false);
}

#[test]
fn brewing_ends_when_the_profile_target_is_reached() {
    assert_shot_ends(|i| i.shot_done = true);
}

#[test]
fn brewing_ends_at_the_l15_shot_timeout() {
    let mut rig = at_brew_temp();
    rig.inputs.brew_rocker = true;
    let started = rig.now;
    rig.step();
    let timeout = started + ms(WATER_TIMEOUT);
    let out = rig.step_at(timeout - PERIOD_MS);
    assert!(out.permit.flow, "the pump may run until the timeout");
    let out = rig.step_at(timeout);
    assert_eq!(out.event, Some(Event::ShotEnded));
    assert_eq!(out.permit, PUMP_STOPPED_SOLENOID_HELD, "pump stops at L-15");
    let release = timeout + ms(SOLENOID_RELEASE_DELAY);
    assert!(rig.step_at(release - PERIOD_MS).permit.solenoid);
    let out = rig.step_at(release);
    assert!(!out.permit.solenoid, "solenoid released after L-20");
    assert_eq!(rig.kind(), M::AtBrewTemp);
}

#[test]
fn both_rockers_on_together_at_brew_temp_is_hot_water_not_a_shot() {
    let mut rig = at_brew_temp();
    rig.inputs.brew_rocker = true;
    rig.inputs.steam_rocker = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::HotWater);
    assert_eq!(out.event, None);
    assert_eq!(
        out.permit,
        Permit {
            heat: true,
            flow: true,
            solenoid: false
        }
    );
}

#[test]
fn at_brew_temp_goes_to_steam_heat_on_the_steam_rocker() {
    let mut rig = at_brew_temp();
    rig.inputs.steam_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
}

#[test]
fn hot_water_goes_to_adjusting_when_the_steam_rocker_goes_off() {
    let mut rig = hot_water();
    rig.inputs.steam_rocker = false;
    rig.inputs.brew_temp = BrewTemp::Above;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
    assert_eq!(out.permit, HEAT_ONLY);
    // The brew rocker is still on: no edge, no water.
    let out = rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
    assert!(!out.permit.flow);
}

#[test]
fn a_steam_hot_boiler_never_starts_a_shot_after_hot_water() {
    // Steam → hot water → steam off → brew off and on (L-22). The first
    // version went back to Ready here and started a shot.
    let mut rig = steaming();
    rig.inputs.brew_temp = BrewTemp::Above;
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::HotWater);
    rig.inputs.steam_rocker = false;
    rig.step();
    rig.inputs.brew_rocker = false;
    rig.step();
    rig.inputs.brew_rocker = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Flushing);
    assert_eq!(out.event, None);
}

#[test]
fn at_brew_temp_becomes_adjusting_when_the_temperature_leaves_the_band() {
    for out_of_band in [BrewTemp::Below, BrewTemp::Above] {
        let mut rig = at_brew_temp();
        rig.inputs.brew_temp = out_of_band;
        rig.step();
        assert_eq!(rig.kind(), M::Adjusting, "{out_of_band:?}");
    }
}

#[test]
fn a_flick_in_the_step_the_temperature_leaves_the_band_flushes() {
    for out_of_band in [BrewTemp::Below, BrewTemp::Above] {
        let mut rig = at_brew_temp();
        rig.inputs.brew_temp = out_of_band;
        rig.inputs.brew_rocker = true;
        let out = rig.step();
        assert_eq!(rig.kind(), M::Flushing, "{out_of_band:?}");
        assert_eq!(out.event, None, "{out_of_band:?}");
    }
}

#[test]
fn hot_water_goes_to_steam_heat_when_the_brew_rocker_goes_off() {
    let mut rig = hot_water();
    rig.inputs.brew_rocker = false;
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
}

#[test]
fn steam_heat_becomes_steaming_when_steam_pressure_is_reached() {
    let mut rig = steam_heat();
    rig.inputs.steam_ready = true;
    rig.step();
    assert_eq!(rig.kind(), M::Steaming);
}

#[test]
fn trapped_water_is_never_steam_ready() {
    let mut rig = steam_heat();
    rig.inputs.steam_ready = true;
    rig.inputs.trapped_water = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
    assert_eq!(out.permit, HEAT_ONLY, "heating continues (L-17)");
    rig.inputs.trapped_water = false;
    rig.step();
    assert_eq!(rig.kind(), M::Steaming);
}

#[test]
fn steam_heat_goes_to_hot_water_on_the_brew_rocker() {
    let mut rig = steam_heat();
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::HotWater);
}

#[test]
fn steaming_goes_to_hot_water_on_the_brew_rocker() {
    let mut rig = steaming();
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::HotWater);
}

#[test]
fn steam_heat_goes_to_adjusting_when_the_steam_rocker_goes_off() {
    let mut rig = steam_heat();
    rig.inputs.steam_rocker = false;
    rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
}

#[test]
fn steaming_goes_to_adjusting_when_the_steam_rocker_goes_off() {
    let mut rig = steaming();
    rig.inputs.steam_rocker = false;
    rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
}

#[test]
fn adjusting_after_steam_reaches_brew_temperature_back_in_the_band() {
    let mut rig = cooling();
    rig.step();
    assert_eq!(rig.kind(), M::Adjusting, "still too hot");
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::AtBrewTemp);
}

#[test]
fn a_shot_with_no_puck_goes_on_as_a_flush_and_keeps_its_timeout() {
    let mut rig = at_brew_temp();
    rig.inputs.brew_rocker = true;
    let started = rig.now;
    rig.step();
    rig.inputs.no_puck = true;
    let out = rig.step_at(started + 5_000);
    assert_eq!(rig.kind(), M::Flushing);
    assert_eq!(out.event, Some(Event::ShotWasFlush));
    assert_eq!(out.permit, EVERYTHING, "the water keeps running");
    // L-15 still counts from the rocker, not from the change.
    let timeout = started + ms(WATER_TIMEOUT);
    assert!(rig.step_at(timeout - PERIOD_MS).permit.flow);
    assert!(!rig.step_at(timeout).permit.flow);
}

#[test]
fn a_flush_stops_at_l15_and_needs_a_new_flick() {
    let mut rig = heating();
    rig.inputs.brew_rocker = true;
    let started = rig.now;
    rig.step();
    let timeout = started + ms(WATER_TIMEOUT);
    assert!(rig.step_at(timeout - PERIOD_MS).permit.flow);
    assert_eq!(rig.step_at(timeout).permit, PUMP_STOPPED_SOLENOID_HELD);
    rig.step_at(timeout + ms(SOLENOID_RELEASE_DELAY));
    // The rocker is still on: no more water until it goes off and on.
    rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
    rig.inputs.brew_rocker = false;
    rig.step();
    rig.inputs.brew_rocker = true;
    assert!(rig.step().permit.flow);
}

#[test]
fn a_flush_stops_at_l26_and_needs_a_new_flick() {
    let mut rig = flushing();
    rig.inputs.brew_rocker = true;
    rig.inputs.flush_done = true;
    let stopped = rig.now;
    assert_eq!(rig.step().permit, PUMP_STOPPED_SOLENOID_HELD);
    rig.inputs.flush_done = false;
    rig.step_at(stopped + ms(SOLENOID_RELEASE_DELAY));
    rig.step();
    assert_eq!(rig.kind(), M::Adjusting, "a rocker left on is not a flick");
    rig.inputs.brew_rocker = false;
    rig.step();
    rig.inputs.brew_rocker = true;
    assert!(rig.step().permit.flow);
}

#[test]
fn hot_water_stops_at_l15_and_needs_a_new_flick() {
    let mut rig = steam_heat();
    rig.inputs.brew_rocker = true;
    let started = rig.now;
    rig.step();
    let timeout = started + ms(WATER_TIMEOUT);
    assert!(rig.step_at(timeout - PERIOD_MS).permit.flow);
    let out = rig.step_at(timeout);
    assert_eq!(rig.kind(), M::SteamHeat);
    assert!(!out.permit.flow);
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat, "a rocker left on is not a flick");
}

#[test]
fn no_water_reaches_the_group_without_a_flick() {
    // D-089: with the brew rocker left on, no temperature or steam rocker
    // change opens the solenoid or runs the pump.
    for brew_rocker in [false, true] {
        let mut rig = Rig::new();
        rig.inputs.brew_rocker = brew_rocker;
        rig.step();
        for brew_temp in [BrewTemp::Below, BrewTemp::InBand, BrewTemp::Above] {
            for steam_rocker in [false, true, false] {
                rig.inputs.brew_temp = brew_temp;
                rig.inputs.steam_rocker = steam_rocker;
                for _ in 0..3 {
                    let permit = rig.step().permit;
                    assert!(!permit.flow && !permit.solenoid, "{:?}", rig.kind());
                }
            }
        }
    }
}

#[test]
fn a_brew_flick_flushes_when_too_cold_or_too_hot_and_ends_with_the_l20_sequence() {
    for mut rig in [heating(), cooling()] {
        rig.inputs.brew_rocker = true;
        let out = rig.step();
        assert_eq!(rig.kind(), M::Flushing);
        assert_eq!(out.permit, EVERYTHING);
        assert_eq!(out.event, None, "a flush is not a shot");
        // Steam on during a flush waits for the flush to end.
        rig.inputs.steam_rocker = true;
        rig.step();
        assert_eq!(rig.kind(), M::Flushing);
        rig.inputs.brew_rocker = false;
        let stopped = rig.now;
        assert_eq!(rig.step().permit, PUMP_STOPPED_SOLENOID_HELD);
        let release = stopped + ms(SOLENOID_RELEASE_DELAY);
        assert_eq!(
            rig.step_at(release - PERIOD_MS).permit,
            PUMP_STOPPED_SOLENOID_HELD
        );
        assert_eq!(rig.step_at(release).permit, HEAT_ONLY);
        assert_eq!(rig.kind(), M::Adjusting);
        rig.step();
        assert_eq!(rig.kind(), M::SteamHeat);
    }
}

#[test]
fn fault_goes_to_self_test_once_the_supervisor_has_cleared_it() {
    let mut rig = fault();
    rig.step();
    assert_eq!(rig.kind(), M::Fault);
    rig.inputs.faulted = false;
    rig.step();
    assert_eq!(rig.kind(), M::SelfTest);
}

// ---- Filling (D-103) ----

const PUMP_ONLY: Permit = Permit {
    heat: false,
    flow: true,
    solenoid: false,
};

/// Topping up at brew temperature.
fn topping_up() -> Rig {
    let mut rig = at_brew_temp();
    rig.inputs.fill = Fill::TopUp;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Adjusting);
    assert_eq!(out.permit, PUMP_ONLY);
    rig
}

#[test]
fn a_start_fills_before_any_heat() {
    let mut rig = Rig::new();
    rig.inputs.fill = Fill::Unknown;
    for _ in 0..3 {
        assert_eq!(rig.step().permit, PUMP_ONLY);
        assert_eq!(rig.kind(), M::Adjusting);
    }
    rig.inputs.fill = Fill::Full;
    assert_eq!(rig.step().permit, HEAT_ONLY);
}

#[test]
fn after_steam_it_fills_only_once_cooled_and_is_ready_only_when_full() {
    let mut rig = steam_heat();
    rig.inputs.steam_rocker = false;
    rig.inputs.brew_temp = BrewTemp::Above;
    rig.inputs.fill = Fill::Unknown;
    for _ in 0..3 {
        // No cold water into a steam-hot boiler.
        assert_eq!(rig.step().permit, HEAT_ONLY);
    }
    rig.inputs.brew_temp = BrewTemp::InBand;
    for _ in 0..3 {
        assert_eq!(rig.step().permit, PUMP_ONLY);
        assert_eq!(rig.kind(), M::Adjusting);
    }
    rig.inputs.fill = Fill::Full;
    rig.step();
    assert_eq!(rig.kind(), M::AtBrewTemp);
}

#[test]
fn a_flick_during_a_fill_flushes_even_in_band() {
    let mut rig = heating();
    rig.inputs.fill = Fill::Unknown;
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    rig.inputs.brew_rocker = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Flushing);
    assert_eq!(out.event, None);
}

#[test]
fn a_flick_during_a_top_up_starts_the_shot_only_in_band() {
    let mut rig = topping_up();
    rig.inputs.brew_rocker = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Brewing);
    assert_eq!(out.event, Some(Event::ShotStarted));
    assert_eq!(out.permit, EVERYTHING);
    // L-22 (brew lockout after steam).
    for brew_temp in [BrewTemp::Below, BrewTemp::Above] {
        let mut rig = topping_up();
        rig.inputs.brew_temp = brew_temp;
        rig.inputs.brew_rocker = true;
        rig.step();
        assert_eq!(rig.kind(), M::Flushing, "{brew_temp:?}");
    }
}

#[test]
fn a_flick_in_the_step_a_top_up_is_due_starts_the_shot() {
    let mut rig = at_brew_temp();
    rig.inputs.fill = Fill::TopUp;
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::Brewing);
}

#[test]
fn reaching_brew_temperature_restarts_the_idle_time() {
    let mut rig = heating();
    rig.step_at(600_000);
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    let ready = rig.entered();
    rig.step_at(ready + ms(AUTO_OFF) - PERIOD_MS);
    assert_eq!(rig.kind(), M::AtBrewTemp);
    rig.step_at(ready + ms(AUTO_OFF));
    assert_eq!(rig.kind(), M::Standby);
}

#[test]
fn leaving_the_band_restarts_the_idle_time_without_a_top_up() {
    let mut rig = at_brew_temp();
    rig.inputs.brew_temp = BrewTemp::Below;
    rig.step_at(600_000);
    assert_eq!(rig.kind(), M::Adjusting);
    rig.step_at(600_000 + ms(AUTO_OFF) - PERIOD_MS);
    assert_eq!(rig.kind(), M::Adjusting);
    rig.step_at(600_000 + ms(AUTO_OFF));
    assert_eq!(rig.kind(), M::Standby);
}

#[test]
fn use_after_a_top_up_restarts_the_idle_time() {
    let mut rig = topping_up();
    rig.inputs.brew_rocker = true;
    rig.step_at(600_000);
    rig.inputs.brew_rocker = false;
    rig.inputs.fill = Fill::Full;
    rig.step();
    rig.step_at(700_000);
    assert_eq!(rig.kind(), M::AtBrewTemp);
    rig.step_at(700_000 + ms(AUTO_OFF) - PERIOD_MS);
    assert_eq!(rig.kind(), M::AtBrewTemp);
    rig.step_at(700_000 + ms(AUTO_OFF));
    assert_eq!(rig.kind(), M::Standby);
}

#[test]
fn a_top_up_does_not_restart_the_idle_time() {
    // L-19 (auto-off), even when the cold water takes it out of the band.
    for cooled in [false, true] {
        let mut rig = at_brew_temp();
        let idle_since = rig.entered();
        rig.inputs.fill = Fill::TopUp;
        rig.step_at(idle_since + 600_000);
        assert_eq!(rig.kind(), M::Adjusting);
        if cooled {
            rig.inputs.brew_temp = BrewTemp::Below;
            rig.step();
        }
        rig.inputs.fill = Fill::Full;
        rig.step();
        rig.inputs.brew_temp = BrewTemp::InBand;
        rig.step();
        assert_eq!(rig.kind(), M::AtBrewTemp);
        rig.step_at(idle_since + ms(AUTO_OFF) - PERIOD_MS);
        assert_eq!(rig.kind(), M::AtBrewTemp);
        rig.step_at(idle_since + ms(AUTO_OFF));
        assert_eq!(rig.kind(), M::Standby, "cooled: {cooled}");
    }
}

// ---- L-19 auto-off ----

/// Idle for exactly L-19 (auto-off) goes to Standby; one period less does not.
fn assert_auto_off(mut rig: Rig) {
    let from = rig.kind();
    let idle_since = rig.entered();
    rig.step_at(idle_since + ms(AUTO_OFF) - PERIOD_MS);
    assert_eq!(rig.kind(), from);
    let out = rig.step_at(idle_since + ms(AUTO_OFF));
    assert_eq!(rig.kind(), M::Standby, "from {from:?}");
    assert_eq!(out.permit, Permit::default(), "heater off on Standby");
}

#[test]
fn adjusting_goes_to_standby_after_l19_idle() {
    assert_auto_off(heating());
}

#[test]
fn at_brew_temp_goes_to_standby_after_l19_idle() {
    assert_auto_off(at_brew_temp());
}

#[test]
fn steam_heat_goes_to_standby_after_l19_idle() {
    assert_auto_off(steam_heat());
}

#[test]
fn steaming_goes_to_standby_after_l19_idle() {
    assert_auto_off(steaming());
}

#[test]
fn a_rocker_edge_restarts_the_idle_time() {
    let mut rig = steam_heat();
    let edge = rig.entered() + 60_000;
    rig.inputs.brew_rocker = true;
    rig.step_at(edge);
    rig.inputs.brew_rocker = false;
    let edge = edge + PERIOD_MS;
    rig.step_at(edge);
    assert_eq!(rig.kind(), M::SteamHeat);
    rig.step_at(edge + ms(AUTO_OFF) - PERIOD_MS);
    assert_eq!(rig.kind(), M::SteamHeat);
    rig.step_at(edge + ms(AUTO_OFF));
    assert_eq!(rig.kind(), M::Standby);
}

#[test]
fn a_standby_request_is_accepted_where_auto_off_applies() {
    for mut rig in [
        heating(),
        at_brew_temp(),
        steam_heat(),
        steaming(),
        cooling(),
    ] {
        let from = rig.kind();
        rig.inputs.request = Some(Remote::Standby);
        let out = rig.step();
        assert_eq!(out.reply, Some(Outcome::Accepted), "{from:?}");
        assert_eq!(rig.kind(), M::Standby, "{from:?}");
    }
}

// ---- Every state → Fault ----

/// A latched fault takes the state to Fault in the next step, with nothing
/// permitted.
fn assert_faults(mut rig: Rig) {
    let from = rig.kind();
    rig.inputs.faulted = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Fault, "from {from:?}");
    assert_eq!(out.permit, Permit::default(), "from {from:?}");
}

#[test]
fn standby_faults() {
    assert_faults(standby());
}
#[test]
fn adjusting_faults() {
    assert_faults(heating());
}
#[test]
fn at_brew_temp_faults() {
    assert_faults(at_brew_temp());
}
#[test]
fn hot_water_faults() {
    assert_faults(hot_water());
}
#[test]
fn steam_heat_faults() {
    assert_faults(steam_heat());
}
#[test]
fn steaming_faults() {
    assert_faults(steaming());
}
#[test]
fn flushing_faults() {
    assert_faults(flushing());
}

#[test]
fn brewing_faults_and_reports_the_shot_ended() {
    let mut rig = brewing();
    rig.inputs.faulted = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Fault);
    assert_eq!(out.event, Some(Event::ShotEnded));
    assert_eq!(out.permit, Permit::default());
}

// ---- Invalid events: rejected, state unchanged ----

#[test]
fn events_a_state_does_not_accept_leave_it_unchanged() {
    type Event = (&'static str, fn() -> Rig, fn(&mut Inputs));
    let cases: [Event; 15] = [
        ("brew edge in SelfTest", self_test, |i| i.brew_rocker = true),
        ("rocker held in Flushing", flushing, |i| {
            i.brew_rocker = true
        }),
        ("in band in Standby", standby, |i| {
            i.brew_temp = BrewTemp::InBand
        }),
        ("shot done in AtBrewTemp", at_brew_temp, |i| {
            i.shot_done = true
        }),
        ("steam on in Brewing", brewing, |i| i.steam_rocker = true),
        ("steam ready in Adjusting", heating, |i| {
            i.steam_ready = true
        }),
        ("in band in SteamHeat", steam_heat, |i| {
            i.brew_temp = BrewTemp::InBand
        }),
        ("pressure lost in Steaming", steaming, |i| {
            i.steam_ready = false
        }),
        ("above band in Adjusting", cooling, |i| {
            i.brew_temp = BrewTemp::Above
        }),
        ("brew edge in Fault", fault, |i| i.brew_rocker = true),
        ("Standby in SelfTest", self_test, |i| {
            i.request = Some(Remote::Standby)
        }),
        ("Standby in Brewing", brewing, |i| {
            i.request = Some(Remote::Standby)
        }),
        ("Standby in Flushing", flushing, |i| {
            i.request = Some(Remote::Standby)
        }),
        ("Standby in HotWater", hot_water, |i| {
            i.request = Some(Remote::Standby)
        }),
        ("Wake in Fault", fault, |i| i.request = Some(Remote::Wake)),
    ];
    for (name, build, event) in cases {
        let mut rig = build();
        rig.step();
        let before = rig.sm.state();
        let permit = before.permit();
        event(&mut rig.inputs);
        let request = rig.inputs.request;
        let out = rig.step();
        assert_eq!(rig.sm.state(), before, "{name}");
        assert_eq!(out.permit, permit, "{name}");
        match (request, before) {
            (None, _) => assert_eq!(out.reply, None, "{name}"),
            (Some(_), State::Fault) => assert_eq!(
                out.reply,
                Some(Outcome::Refused(RefusalReason::FaultLatched)),
                "{name}"
            ),
            (Some(_), _) => assert_eq!(
                out.reply,
                Some(Outcome::Refused(RefusalReason::NotInThisState)),
                "{name}"
            ),
        }
    }
}

#[test]
fn a_repeated_wake_while_awake_is_accepted_and_changes_nothing() {
    let mut rig = at_brew_temp();
    rig.inputs.request = Some(Remote::Wake);
    let out = rig.step();
    assert_eq!(out.reply, Some(Outcome::Accepted));
    assert_eq!(rig.kind(), M::AtBrewTemp);
}

#[test]
fn a_rocker_already_on_at_power_on_is_not_an_edge() {
    let mut rig = Rig::new();
    rig.inputs.brew_rocker = true;
    rig.step();
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    rig.step();
    assert_eq!(rig.kind(), M::AtBrewTemp);
}

// ---- Status LEDs (D-076 three red status LEDs) ----

fn leds(rig: &Rig, t: u64, fault: Option<FaultCode>) -> Leds {
    rig.sm.leds(at(t), &rig.inputs, fault)
}

const fn lit(power: bool, brew: bool, steam: bool) -> Leds {
    Leds { power, brew, steam }
}

/// The LEDs at four moments: entry, end of the first half period, one half
/// period later, one full period later.
fn leds_over_a_slow_blink(rig: &Rig) -> [Leds; 4] {
    let e = rig.entered();
    [e, e + 999, e + 1_000, e + 2_000].map(|t| leds(rig, t, None))
}

#[test]
fn adjusting_shows_power_only_when_too_cold() {
    let shown = leds_over_a_slow_blink(&heating());
    assert_eq!(shown, [lit(true, false, false); 4]);
}

#[test]
fn adjusting_slow_blinks_the_brew_led_when_too_hot() {
    let on = lit(true, true, false);
    let off = lit(true, false, false);
    assert_eq!(leds_over_a_slow_blink(&cooling()), [on, on, off, on]);
}

#[test]
fn at_brew_temp_lights_the_brew_led() {
    let shown = leds_over_a_slow_blink(&at_brew_temp());
    assert_eq!(shown, [lit(true, true, false); 4]);
}

#[test]
fn a_shot_or_flush_lights_the_brew_led_while_in_band() {
    for mut rig in [brewing(), flushing()] {
        rig.inputs.brew_temp = BrewTemp::InBand;
        assert_eq!(leds(&rig, 0, None), lit(true, true, false));
        for out_of_band in [BrewTemp::Below, BrewTemp::Above] {
            rig.inputs.brew_temp = out_of_band;
            assert_eq!(leds(&rig, 0, None), lit(true, false, false));
        }
    }
}

#[test]
fn steam_heat_keeps_the_steam_led_off() {
    let shown = leds_over_a_slow_blink(&steam_heat());
    assert_eq!(shown, [lit(true, false, false); 4]);
}

#[test]
fn steam_heat_slow_blinks_the_steam_led_when_the_knob_must_be_opened() {
    let mut rig = steam_heat();
    rig.inputs.trapped_water = true;
    let on = lit(true, false, true);
    let off = lit(true, false, false);
    assert_eq!(leds_over_a_slow_blink(&rig), [on, on, off, on]);
}

#[test]
fn steaming_and_hot_water_light_the_steam_led_while_steam_is_ready() {
    for mut rig in [steaming(), hot_water()] {
        for ready in [true, false] {
            rig.inputs.steam_ready = ready;
            assert_eq!(leds(&rig, 0, None), lit(true, false, ready));
        }
    }
}

#[test]
fn standby_slow_blinks_the_power_led() {
    let rig = standby();
    let e = rig.entered();
    assert_eq!(leds(&rig, e, None), lit(true, false, false));
    assert_eq!(leds(&rig, e + 999, None), lit(true, false, false));
    assert_eq!(leds(&rig, e + 1_000, None), lit(false, false, false));
    assert_eq!(leds(&rig, e + 2_000, None), lit(true, false, false));
}

#[test]
fn a_fault_blinks_its_number_on_all_three_then_pauses() {
    let rig = fault();
    let e = rig.entered();
    let on = lit(true, true, true);
    let off = lit(false, false, false);
    let f03 = Some(FaultCode::TcOpen);
    // Three blinks of 300 ms on, 300 ms off…
    for n in 0..3 {
        assert_eq!(leds(&rig, e + n * 600, f03), on, "blink {n}");
        assert_eq!(leds(&rig, e + n * 600 + 300, f03), off, "gap {n}");
    }
    // …then 2 s dark, then again.
    assert_eq!(leds(&rig, e + 1_800, f03), off);
    assert_eq!(leds(&rig, e + 3_799, f03), off);
    assert_eq!(leds(&rig, e + 3_800, f03), on);
}

#[test]
fn a_stuck_ssr_fast_blinks_and_overrides_any_count() {
    let rig = fault();
    let e = rig.entered();
    let f04 = Some(FaultCode::StuckSsr);
    assert_eq!(leds(&rig, e, f04), lit(true, true, true));
    assert_eq!(leds(&rig, e + 100, f04), lit(false, false, false));
    assert_eq!(leds(&rig, e + 200, f04), lit(true, true, true));
}

#[test]
fn a_fault_shows_from_the_step_it_latches() {
    let rig = at_brew_temp();
    let shown = leds(&rig, rig.now, Some(FaultCode::OverPressure));
    assert_eq!(shown, lit(true, true, true));
}

// ---- Transition coverage ----

/// Each transition in `TRANSITIONS` and the tests that take it.
const COVERED: &[(M, M, fn())] = &[
    (
        M::SelfTest,
        M::Adjusting,
        self_test_passes_into_adjusting_on_the_first_sane_readings,
    ),
    (
        M::SelfTest,
        M::Fault,
        self_test_reports_f09_and_enters_fault_on_an_implausible_boiler_reading,
    ),
    (
        M::Standby,
        M::SelfTest,
        standby_wakes_into_self_test_on_a_wake_request,
    ),
    (
        M::Standby,
        M::SelfTest,
        standby_wakes_into_self_test_on_a_flick_of_either_rocker,
    ),
    (
        M::Adjusting,
        M::AtBrewTemp,
        adjusting_becomes_at_brew_temp_when_the_brew_temperature_is_in_band,
    ),
    (
        M::Adjusting,
        M::SteamHeat,
        adjusting_goes_to_steam_heat_on_the_steam_rocker,
    ),
    (
        M::Adjusting,
        M::Standby,
        adjusting_goes_to_standby_after_l19_idle,
    ),
    (
        M::AtBrewTemp,
        M::Brewing,
        a_brew_rocker_edge_at_brew_temp_starts_a_shot_with_everything_permitted,
    ),
    (
        M::Adjusting,
        M::Brewing,
        a_flick_during_a_top_up_starts_the_shot_only_in_band,
    ),
    (
        M::AtBrewTemp,
        M::HotWater,
        both_rockers_on_together_at_brew_temp_is_hot_water_not_a_shot,
    ),
    (
        M::AtBrewTemp,
        M::SteamHeat,
        at_brew_temp_goes_to_steam_heat_on_the_steam_rocker,
    ),
    (
        M::AtBrewTemp,
        M::Standby,
        at_brew_temp_goes_to_standby_after_l19_idle,
    ),
    (
        M::Brewing,
        M::AtBrewTemp,
        brewing_ends_when_the_brew_rocker_goes_off,
    ),
    (
        M::Brewing,
        M::AtBrewTemp,
        brewing_ends_when_the_profile_target_is_reached,
    ),
    (
        M::Brewing,
        M::AtBrewTemp,
        brewing_ends_at_the_l15_shot_timeout,
    ),
    (
        M::HotWater,
        M::Adjusting,
        hot_water_goes_to_adjusting_when_the_steam_rocker_goes_off,
    ),
    (
        M::AtBrewTemp,
        M::Adjusting,
        at_brew_temp_becomes_adjusting_when_the_temperature_leaves_the_band,
    ),
    (
        M::AtBrewTemp,
        M::Flushing,
        a_flick_in_the_step_the_temperature_leaves_the_band_flushes,
    ),
    (
        M::Adjusting,
        M::Flushing,
        a_brew_flick_flushes_when_too_cold_or_too_hot_and_ends_with_the_l20_sequence,
    ),
    (
        M::Brewing,
        M::Flushing,
        a_shot_with_no_puck_goes_on_as_a_flush_and_keeps_its_timeout,
    ),
    (
        M::Flushing,
        M::Adjusting,
        a_brew_flick_flushes_when_too_cold_or_too_hot_and_ends_with_the_l20_sequence,
    ),
    (
        M::Adjusting,
        M::AtBrewTemp,
        adjusting_after_steam_reaches_brew_temperature_back_in_the_band,
    ),
    (
        M::HotWater,
        M::SteamHeat,
        hot_water_goes_to_steam_heat_when_the_brew_rocker_goes_off,
    ),
    (
        M::SteamHeat,
        M::Steaming,
        steam_heat_becomes_steaming_when_steam_pressure_is_reached,
    ),
    (
        M::SteamHeat,
        M::HotWater,
        steam_heat_goes_to_hot_water_on_the_brew_rocker,
    ),
    (
        M::SteamHeat,
        M::Adjusting,
        steam_heat_goes_to_adjusting_when_the_steam_rocker_goes_off,
    ),
    (
        M::SteamHeat,
        M::Standby,
        steam_heat_goes_to_standby_after_l19_idle,
    ),
    (
        M::Steaming,
        M::HotWater,
        steaming_goes_to_hot_water_on_the_brew_rocker,
    ),
    (
        M::Steaming,
        M::Adjusting,
        steaming_goes_to_adjusting_when_the_steam_rocker_goes_off,
    ),
    (
        M::Steaming,
        M::Standby,
        steaming_goes_to_standby_after_l19_idle,
    ),
    (
        M::Fault,
        M::SelfTest,
        fault_goes_to_self_test_once_the_supervisor_has_cleared_it,
    ),
    (M::Standby, M::Fault, standby_faults),
    (M::Adjusting, M::Fault, adjusting_faults),
    (M::AtBrewTemp, M::Fault, at_brew_temp_faults),
    (
        M::Brewing,
        M::Fault,
        brewing_faults_and_reports_the_shot_ended,
    ),
    (M::HotWater, M::Fault, hot_water_faults),
    (M::SteamHeat, M::Fault, steam_heat_faults),
    (M::Steaming, M::Fault, steaming_faults),
    (M::Flushing, M::Fault, flushing_faults),
];

/// P1 go/no-go: state transitions covered by tests, 100 %.
#[test]
fn go_no_go_every_transition_has_a_test_that_passes() {
    for pair in TRANSITIONS {
        assert!(
            COVERED.iter().any(|(f, t, _)| (*f, *t) == *pair),
            "no test for {pair:?}"
        );
    }
    for (from, to, test) in COVERED {
        assert!(
            TRANSITIONS.contains(&(*from, *to)),
            "{from:?} → {to:?} is not in §3.6"
        );
        test();
    }
}

#[test]
fn a_brew_rocker_left_on_neither_blocks_auto_off_nor_wakes_standby() {
    // On since power-on, so it is never an edge.
    let mut rig = Rig::new();
    rig.inputs.brew_rocker = true;
    rig.step();
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::AtBrewTemp);
    rig.step_at(rig.entered() + ms(AUTO_OFF));
    assert_eq!(rig.kind(), M::Standby, "a held rocker is not activity");
    rig.step();
    rig.step();
    assert_eq!(rig.kind(), M::Standby, "a held rocker does not wake it");
}
