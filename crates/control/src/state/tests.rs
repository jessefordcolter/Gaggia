//! State machine tests: one per transition (§3.6 with D-086 state machine refinements; the coverage
//! table at the end checks that none is missing), the L-15 (shot timeout) and L-19 (auto-off)
//! deadlines, the F09 (self-test failure) latch with the real supervisor, invalid events, and
//! the status LEDs.

extern crate std;

use std::vec::Vec;

use proto::MachineState as M;
use units::{Bar, Millis, Rpm};

use super::*;
use crate::safety::{self, Demand, Readings, Supervisor};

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
        steam_ready: false,
        shot_done: false,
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
        self.sm.entered().as_millis()
    }
}

// ---- Builders: reach each state the way a user would ----

fn heating() -> Rig {
    let mut rig = Rig::new();
    rig.step();
    rig.step_at(ms(STUCK_SSR_WINDOW));
    assert_eq!(rig.kind(), M::Heating);
    rig
}

fn ready() -> Rig {
    let mut rig = heating();
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::Ready);
    rig
}

fn brewing() -> Rig {
    let mut rig = ready();
    rig.inputs.brew_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::Brewing);
    rig
}

fn steam_heat() -> Rig {
    let mut rig = ready();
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

/// Cooldown after steam, boiler still above the brew band.
fn cooldown() -> Rig {
    let mut rig = steam_heat();
    rig.inputs.steam_rocker = false;
    rig.inputs.brew_temp = BrewTemp::Above;
    rig.step();
    assert_eq!(rig.kind(), M::Cooldown);
    rig
}

fn standby() -> Rig {
    let mut rig = ready();
    rig.inputs.request = Some(Remote::Standby);
    rig.step();
    assert_eq!(rig.kind(), M::Standby);
    rig
}

fn fault() -> Rig {
    let mut rig = ready();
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
    let mut rig = Rig::new();
    assert_eq!(rig.kind(), M::SelfTest);
    assert_eq!(rig.step().permit, Permit::default());
}

#[test]
fn self_test_passes_into_heating_at_the_end_of_the_l11_window() {
    let mut rig = Rig::new();
    rig.step();
    rig.step_at(ms(STUCK_SSR_WINDOW) - PERIOD_MS);
    assert_eq!(rig.kind(), M::SelfTest);
    let out = rig.step_at(ms(STUCK_SSR_WINDOW));
    assert_eq!(rig.kind(), M::Heating);
    assert_eq!(out.permit, HEAT_ONLY);
    assert!(out.reported.is_empty());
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

#[test]
fn self_test_reports_f04_when_the_boiler_rises_with_the_heater_off() {
    let mut rig = Rig::new();
    rig.step();
    // Exactly L-11's rise is not above it.
    rig.inputs.boiler = Some(Celsius::new(22.0));
    rig.step_at(5_000);
    assert_eq!(rig.kind(), M::SelfTest);
    rig.inputs.boiler = Some(Celsius::new(22.5));
    let out = rig.step_at(5_010);
    assert_eq!(out.reported, FaultSet::of(FaultCode::StuckSsr));
    assert_eq!(rig.kind(), M::Fault);
}

#[test]
fn self_test_reports_f09_without_a_valid_pressure_reading_at_the_end() {
    let mut rig = Rig::new();
    rig.inputs.pressure_valid = false;
    rig.step();
    assert_eq!(
        rig.step_at(ms(STUCK_SSR_WINDOW) - PERIOD_MS).reported,
        FaultSet::EMPTY
    );
    let out = rig.step_at(ms(STUCK_SSR_WINDOW));
    assert_eq!(out.reported, FaultSet::of(FaultCode::SelfTest));
    assert_eq!(rig.kind(), M::Fault);
}

// ---- F09 (self-test failure) with the real supervisor ----

/// The state machine and the supervisor wired as the runner wires them.
struct Machine {
    rig: Rig,
    sup: Supervisor,
}

impl Machine {
    fn new() -> Self {
        Self {
            rig: Rig::new(),
            sup: Supervisor::new(),
        }
    }

    /// One control step at `t`: state machine, then supervisor. The
    /// controllers ask for heat, so the command shows what the gate allows.
    fn step_at(&mut self, t: u64) -> safety::Step {
        self.rig.inputs.faulted = !self.sup.latched().is_empty();
        let out = self.rig.step_at(t);
        let inputs = safety::Inputs {
            readings: Readings {
                boiler: self.rig.inputs.boiler,
                pressure: Some(Bar::new(0.0)),
                last_tacho_edge: None,
            },
            permit: out.permit,
            demand: Demand {
                heater: true,
                pump: Rpm::new(0.0),
                pressure_limit: Bar::new(0.0),
                solenoid: false,
            },
            brew_rocker: self.rig.inputs.brew_rocker,
            reported: out.reported,
        };
        self.sup.step(at(t), &inputs)
    }

    /// Steps every period from `from` to `to` inclusive.
    fn run(&mut self, from: u64, to: u64) -> Vec<safety::Step> {
        (from..=to)
            .step_by(PERIOD_MS as usize)
            .map(|t| self.step_at(t))
            .collect()
    }
}

#[test]
fn f09_latches_and_cuts_the_heater_in_the_step_the_self_test_fails() {
    let mut m = Machine::new();
    m.rig.inputs.boiler = Some(Celsius::new(-5.0));
    let step = m.step_at(0);
    assert!(step.newly_latched.contains(FaultCode::SelfTest));
    assert!(!step.command.heater());
    assert_eq!(step.command.pump(), Rpm::new(0.0));
    assert_eq!(m.rig.kind(), M::Fault);
}

#[test]
fn f09_stays_latched_until_the_brew_rocker_clears_it_then_self_test_runs_again() {
    let mut m = Machine::new();
    m.rig.inputs.boiler = Some(Celsius::new(-5.0));
    m.step_at(0);
    // The cause goes away; F09 (self-test failure) stays latched with the rocker untouched.
    m.rig.inputs.boiler = Some(Celsius::new(20.0));
    for step in m.run(10, 10_000) {
        assert!(!step.command.heater());
    }
    assert_eq!(m.rig.kind(), M::Fault);
    // Rocker on (off → on since the latch), held 3 s: cleared.
    m.rig.inputs.brew_rocker = true;
    m.run(10_010, 13_010);
    assert!(m.sup.latched().is_empty());
    m.step_at(13_020);
    assert_eq!(m.rig.kind(), M::SelfTest);
    // A second failure latches again.
    m.rig.inputs.boiler = Some(Celsius::new(-5.0));
    let step = m.step_at(13_030);
    assert!(step.newly_latched.contains(FaultCode::SelfTest));
    assert_eq!(m.rig.kind(), M::Fault);
}

#[test]
fn a_brew_rocker_left_on_after_a_fault_clear_never_starts_a_shot() {
    let mut m = Machine::new();
    m.rig.inputs.boiler = Some(Celsius::new(-5.0));
    m.step_at(0);
    m.rig.inputs.boiler = Some(Celsius::new(20.0));
    m.rig.inputs.brew_rocker = true;
    m.run(10, 3_020);
    m.run(3_030, 3_030 + ms(STUCK_SSR_WINDOW) + PERIOD_MS);
    assert_eq!(m.rig.kind(), M::Heating);
    m.rig.inputs.brew_temp = BrewTemp::InBand;
    m.run(30_000, 31_000);
    assert_eq!(m.rig.kind(), M::Ready);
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
fn heating_becomes_ready_when_the_brew_temperature_is_in_band() {
    let mut rig = heating();
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::Ready);
}

#[test]
fn heating_goes_to_steam_heat_on_the_steam_rocker() {
    let mut rig = heating();
    rig.inputs.steam_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
}

#[test]
fn a_brew_rocker_edge_in_ready_starts_a_shot_with_everything_permitted() {
    let mut rig = ready();
    rig.inputs.brew_rocker = true;
    let out = rig.step();
    assert_eq!(rig.kind(), M::Brewing);
    assert_eq!(out.event, Some(Event::ShotStarted));
    assert_eq!(out.permit, EVERYTHING);
}

/// Ends a running shot by `end`, then checks pump stop → L-20 (solenoid release delay) → solenoid
/// release → Ready (D-038 shot end sequence).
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
    assert_eq!(rig.kind(), M::Ready);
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
    let mut rig = ready();
    rig.inputs.brew_rocker = true;
    let started = rig.now;
    rig.step();
    let timeout = started + ms(SHOT_TIMEOUT);
    let out = rig.step_at(timeout - PERIOD_MS);
    assert!(out.permit.flow, "the pump may run until the timeout");
    let out = rig.step_at(timeout);
    assert_eq!(out.event, Some(Event::ShotEnded));
    assert_eq!(out.permit, PUMP_STOPPED_SOLENOID_HELD, "pump stops at L-15");
    let release = timeout + ms(SOLENOID_RELEASE_DELAY);
    assert!(rig.step_at(release - PERIOD_MS).permit.solenoid);
    let out = rig.step_at(release);
    assert!(!out.permit.solenoid, "solenoid released after L-20");
    assert_eq!(rig.kind(), M::Ready);
}

#[test]
fn both_rockers_on_together_in_ready_is_hot_water_not_a_shot() {
    let mut rig = ready();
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
fn ready_goes_to_steam_heat_on_the_steam_rocker() {
    let mut rig = ready();
    rig.inputs.steam_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
}

#[test]
fn hot_water_goes_to_ready_without_a_shot_when_the_steam_rocker_goes_off() {
    let mut rig = hot_water();
    rig.inputs.steam_rocker = false;
    rig.step();
    assert_eq!(rig.kind(), M::Ready);
    // The brew rocker is still on: no edge, no shot.
    rig.step();
    assert_eq!(rig.kind(), M::Ready);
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
fn steam_heat_cools_down_when_the_steam_rocker_goes_off() {
    let mut rig = steam_heat();
    rig.inputs.steam_rocker = false;
    rig.inputs.brew_temp = BrewTemp::Above;
    rig.step();
    assert_eq!(rig.kind(), M::Cooldown);
}

#[test]
fn steaming_cools_down_when_the_steam_rocker_goes_off() {
    let mut rig = steaming();
    rig.inputs.steam_rocker = false;
    rig.inputs.brew_temp = BrewTemp::Above;
    rig.step();
    assert_eq!(rig.kind(), M::Cooldown);
}

#[test]
fn cooldown_becomes_ready_back_in_the_brew_band() {
    let mut rig = cooldown();
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::Ready);
}

#[test]
fn cooldown_goes_to_heating_below_the_brew_band() {
    let mut rig = cooldown();
    rig.inputs.brew_temp = BrewTemp::Below;
    rig.step();
    assert_eq!(rig.kind(), M::Heating);
}

#[test]
fn cooldown_goes_to_steam_heat_on_the_steam_rocker() {
    let mut rig = cooldown();
    rig.inputs.steam_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
}

#[test]
fn a_cooldown_flush_runs_on_the_brew_rocker_and_ends_with_the_l20_sequence() {
    let mut rig = cooldown();
    rig.inputs.brew_rocker = true;
    assert_eq!(rig.step().permit, EVERYTHING);
    // Steam on during a flush waits for the flush to end.
    rig.inputs.steam_rocker = true;
    rig.step();
    assert_eq!(rig.kind(), M::Cooldown);
    rig.inputs.brew_rocker = false;
    let stopped = rig.now;
    assert_eq!(rig.step().permit, PUMP_STOPPED_SOLENOID_HELD);
    let release = stopped + ms(SOLENOID_RELEASE_DELAY);
    assert_eq!(
        rig.step_at(release - PERIOD_MS).permit,
        PUMP_STOPPED_SOLENOID_HELD
    );
    rig.step_at(release);
    assert_eq!(rig.sm.state(), State::Cooldown { flush: Flush::Off });
    rig.step();
    assert_eq!(rig.kind(), M::SteamHeat);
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
fn heating_goes_to_standby_after_l19_idle() {
    assert_auto_off(heating());
}

#[test]
fn ready_goes_to_standby_after_l19_idle() {
    assert_auto_off(ready());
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
fn cooldown_goes_to_standby_after_l19_idle() {
    assert_auto_off(cooldown());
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
    for mut rig in [heating(), ready(), steam_heat(), steaming(), cooldown()] {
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
fn heating_faults() {
    assert_faults(heating());
}
#[test]
fn ready_faults() {
    assert_faults(ready());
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
fn cooldown_faults() {
    assert_faults(cooldown());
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
    let cases: [Event; 14] = [
        ("brew edge in SelfTest", Rig::new, |i| i.brew_rocker = true),
        ("brew edge in Heating", heating, |i| i.brew_rocker = true),
        ("in band in Standby", standby, |i| {
            i.brew_temp = BrewTemp::InBand
        }),
        ("shot done in Ready", ready, |i| i.shot_done = true),
        ("steam on in Brewing", brewing, |i| i.steam_rocker = true),
        ("steam ready in Heating", heating, |i| i.steam_ready = true),
        ("in band in SteamHeat", steam_heat, |i| {
            i.brew_temp = BrewTemp::InBand
        }),
        ("pressure lost in Steaming", steaming, |i| {
            i.steam_ready = false
        }),
        ("above band in Cooldown", cooldown, |i| {
            i.brew_temp = BrewTemp::Above
        }),
        ("brew edge in Fault", fault, |i| i.brew_rocker = true),
        ("Standby in SelfTest", Rig::new, |i| {
            i.request = Some(Remote::Standby)
        }),
        ("Standby in Brewing", brewing, |i| {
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
    let mut rig = ready();
    rig.inputs.request = Some(Remote::Wake);
    let out = rig.step();
    assert_eq!(out.reply, Some(Outcome::Accepted));
    assert_eq!(rig.kind(), M::Ready);
}

#[test]
fn a_rocker_already_on_at_power_on_is_not_an_edge() {
    let mut rig = Rig::new();
    rig.inputs.brew_rocker = true;
    rig.step();
    rig.step_at(ms(STUCK_SSR_WINDOW));
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    rig.step();
    assert_eq!(rig.kind(), M::Ready);
}

// ---- Status LEDs (D-076 three red status LEDs) ----

fn leds(rig: &Rig, t: u64, fault: Option<FaultCode>) -> Leds {
    rig.sm.leds(at(t), &rig.inputs, fault)
}

const fn lit(power: bool, brew: bool, steam: bool) -> Leds {
    Leds { power, brew, steam }
}

#[test]
fn leds_follow_the_stock_lamps() {
    let t = 0;
    assert_eq!(leds(&heating(), t, None), lit(true, false, false));
    assert_eq!(leds(&ready(), t, None), lit(true, true, false));
    assert_eq!(leds(&steam_heat(), t, None), lit(true, false, false));
    assert_eq!(leds(&steaming(), t, None), lit(true, false, true));
    assert_eq!(leds(&cooldown(), t, None), lit(true, false, false));
    let mut rig = brewing();
    assert_eq!(leds(&rig, t, None), lit(true, true, false));
    rig.inputs.brew_temp = BrewTemp::Below;
    assert_eq!(leds(&rig, t, None), lit(true, false, false));
    let mut rig = hot_water();
    assert_eq!(leds(&rig, t, None), lit(true, false, false));
    rig.inputs.steam_ready = true;
    assert_eq!(leds(&rig, t, None), lit(true, false, true));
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
    let rig = ready();
    let shown = leds(&rig, rig.now, Some(FaultCode::OverPressure));
    assert_eq!(shown, lit(true, true, true));
}

// ---- Transition coverage ----

/// Each transition in `TRANSITIONS` and the tests that take it.
const COVERED: &[(M, M, fn())] = &[
    (
        M::SelfTest,
        M::Heating,
        self_test_passes_into_heating_at_the_end_of_the_l11_window,
    ),
    (
        M::SelfTest,
        M::Fault,
        f09_latches_and_cuts_the_heater_in_the_step_the_self_test_fails,
    ),
    (
        M::SelfTest,
        M::Fault,
        self_test_reports_f04_when_the_boiler_rises_with_the_heater_off,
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
        M::Heating,
        M::Ready,
        heating_becomes_ready_when_the_brew_temperature_is_in_band,
    ),
    (
        M::Heating,
        M::SteamHeat,
        heating_goes_to_steam_heat_on_the_steam_rocker,
    ),
    (
        M::Heating,
        M::Standby,
        heating_goes_to_standby_after_l19_idle,
    ),
    (
        M::Ready,
        M::Brewing,
        a_brew_rocker_edge_in_ready_starts_a_shot_with_everything_permitted,
    ),
    (
        M::Ready,
        M::HotWater,
        both_rockers_on_together_in_ready_is_hot_water_not_a_shot,
    ),
    (
        M::Ready,
        M::SteamHeat,
        ready_goes_to_steam_heat_on_the_steam_rocker,
    ),
    (M::Ready, M::Standby, ready_goes_to_standby_after_l19_idle),
    (
        M::Brewing,
        M::Ready,
        brewing_ends_when_the_brew_rocker_goes_off,
    ),
    (
        M::Brewing,
        M::Ready,
        brewing_ends_when_the_profile_target_is_reached,
    ),
    (M::Brewing, M::Ready, brewing_ends_at_the_l15_shot_timeout),
    (
        M::HotWater,
        M::Ready,
        hot_water_goes_to_ready_without_a_shot_when_the_steam_rocker_goes_off,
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
        M::Cooldown,
        steam_heat_cools_down_when_the_steam_rocker_goes_off,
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
        M::Cooldown,
        steaming_cools_down_when_the_steam_rocker_goes_off,
    ),
    (
        M::Steaming,
        M::Standby,
        steaming_goes_to_standby_after_l19_idle,
    ),
    (
        M::Cooldown,
        M::Ready,
        cooldown_becomes_ready_back_in_the_brew_band,
    ),
    (
        M::Cooldown,
        M::Heating,
        cooldown_goes_to_heating_below_the_brew_band,
    ),
    (
        M::Cooldown,
        M::SteamHeat,
        cooldown_goes_to_steam_heat_on_the_steam_rocker,
    ),
    (
        M::Cooldown,
        M::Standby,
        cooldown_goes_to_standby_after_l19_idle,
    ),
    (
        M::Fault,
        M::SelfTest,
        fault_goes_to_self_test_once_the_supervisor_has_cleared_it,
    ),
    (M::Standby, M::Fault, standby_faults),
    (M::Heating, M::Fault, heating_faults),
    (M::Ready, M::Fault, ready_faults),
    (
        M::Brewing,
        M::Fault,
        brewing_faults_and_reports_the_shot_ended,
    ),
    (M::HotWater, M::Fault, hot_water_faults),
    (M::SteamHeat, M::Fault, steam_heat_faults),
    (M::Steaming, M::Fault, steaming_faults),
    (M::Cooldown, M::Fault, cooldown_faults),
];

#[test]
fn every_transition_has_a_test_and_every_listed_test_passes() {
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
    rig.step_at(ms(STUCK_SSR_WINDOW));
    rig.inputs.brew_temp = BrewTemp::InBand;
    rig.step();
    assert_eq!(rig.kind(), M::Ready);
    rig.step_at(rig.entered() + ms(AUTO_OFF));
    assert_eq!(rig.kind(), M::Standby, "a held rocker is not activity");
    rig.step();
    rig.step();
    assert_eq!(rig.kind(), M::Standby, "a held rocker does not wake it");
}
