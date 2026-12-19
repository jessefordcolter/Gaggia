//! State machine and supervisor together: the F09 (self-test failure) latch,
//! fault handling through both, and what the step passes on.

extern crate std;

use std::vec::Vec;

use proto::{FaultCode, MachineState as M};
use units::{Bar, Celsius, Rpm};

use super::*;

/// Test loop period.
const PERIOD_MS: usize = 10;

fn at(ms: u64) -> Instant {
    Instant::from_millis(ms)
}

/// The machine and the inputs of its next step.
struct Rig {
    machine: Machine,
    inputs: Inputs,
}

impl Rig {
    /// Cold and healthy, both rockers off. The controllers ask for
    /// everything, so the command shows what the machine allows.
    fn new() -> Self {
        Self {
            machine: Machine::new(at(0)),
            inputs: Inputs {
                readings: Readings {
                    boiler: Some(Celsius::new(20.0)),
                    pressure: Some(Bar::new(0.0)),
                    last_tacho_edge: None,
                },
                brew_rocker: false,
                steam_rocker: false,
                demand: Demand {
                    heater: true,
                    pump: Rpm::new(2_000.0),
                    pressure_limit: Bar::new(9.0),
                    solenoid: true,
                },
                reported: FaultSet::EMPTY,
                brew_temp: BrewTemp::Below,
                fill: Fill::Full,
                steam_ready: false,
                trapped_water: false,
                shot_done: false,
                no_puck: false,
                flush_done: false,
                request: None,
            },
        }
    }

    fn step_at(&mut self, t: u64) -> Output {
        self.machine.step(at(t), &self.inputs)
    }

    /// Steps every period from `from` to `to` inclusive.
    fn run(&mut self, from: u64, to: u64) -> Vec<Output> {
        (from..=to)
            .step_by(PERIOD_MS)
            .map(|t| self.step_at(t))
            .collect()
    }
}

#[test]
fn f09_latches_and_cuts_the_heater_in_the_step_the_self_test_fails() {
    let mut m = Rig::new();
    m.inputs.readings.boiler = Some(Celsius::new(-5.0));
    let step = m.step_at(0);
    assert!(step.newly_latched.contains(FaultCode::SelfTest));
    assert!(!step.command.heater());
    assert_eq!(step.command.pump(), Rpm::new(0.0));
    assert_eq!(m.machine.state(), M::Fault);
}

#[test]
fn f09_stays_latched_until_the_brew_rocker_clears_it_then_self_test_runs_again() {
    let mut m = Rig::new();
    m.inputs.readings.boiler = Some(Celsius::new(-5.0));
    m.step_at(0);
    // The cause goes away; F09 (self-test failure) stays latched with the rocker untouched.
    m.inputs.readings.boiler = Some(Celsius::new(20.0));
    for step in m.run(10, 10_000) {
        assert!(!step.command.heater());
    }
    assert_eq!(m.machine.state(), M::Fault);
    // Rocker on (off → on since the latch), held 3 s: cleared.
    m.inputs.brew_rocker = true;
    m.run(10_010, 13_010);
    assert!(m.machine.latched().is_empty());
    m.step_at(13_020);
    assert_eq!(m.machine.state(), M::SelfTest);
    // A second failure latches again.
    m.inputs.readings.boiler = Some(Celsius::new(-5.0));
    let step = m.step_at(13_030);
    assert!(step.newly_latched.contains(FaultCode::SelfTest));
    assert_eq!(m.machine.state(), M::Fault);
}

#[test]
fn a_brew_rocker_left_on_after_a_fault_clear_never_starts_a_shot() {
    let mut m = Rig::new();
    m.inputs.readings.boiler = Some(Celsius::new(-5.0));
    m.step_at(0);
    m.inputs.readings.boiler = Some(Celsius::new(20.0));
    m.inputs.brew_rocker = true;
    m.run(10, 3_020);
    m.run(3_030, 3_040);
    assert_eq!(m.machine.state(), M::Adjusting);
    m.inputs.brew_temp = BrewTemp::InBand;
    m.run(30_000, 31_000);
    assert_eq!(m.machine.state(), M::AtBrewTemp);
}

#[test]
fn every_output_stays_off_until_the_self_test_passes() {
    let mut m = Rig::new();
    m.inputs.readings.pressure = None;
    let step = m.step_at(0);
    assert_eq!(m.machine.state(), M::SelfTest);
    assert_eq!(step.command, Command::SAFE);
}

#[test]
fn only_the_outputs_the_state_allows_reach_the_command() {
    let mut m = Rig::new();
    let step = m.step_at(0);
    assert_eq!(m.machine.state(), M::Adjusting);
    assert!(step.command.heater());
    assert_eq!(step.command.pump(), Rpm::new(0.0));
    assert!(!step.command.solenoid());
    // A flick of the brew rocker: water flows.
    m.inputs.brew_rocker = true;
    let step = m.step_at(10);
    assert_eq!(m.machine.state(), M::Flushing);
    assert_eq!(step.command.pump(), Rpm::new(2_000.0));
    assert!(step.command.solenoid());
}

#[test]
fn a_reported_fault_cuts_the_outputs_and_shows_in_the_same_step() {
    let mut m = Rig::new();
    m.inputs.brew_rocker = false;
    m.step_at(0);
    m.inputs.brew_rocker = true;
    m.step_at(10);
    m.inputs.reported = FaultSet::of(FaultCode::Internal);
    let step = m.step_at(20);
    assert!(step.newly_latched.contains(FaultCode::Internal));
    assert!(!step.command.heater());
    assert_eq!(step.command.pump(), Rpm::new(0.0));
    assert!(step.leds.power && step.leds.brew && step.leds.steam);
    m.step_at(30);
    assert_eq!(m.machine.state(), M::Fault);
}

#[test]
fn a_non_finite_pressure_does_not_pass_the_self_test() {
    let mut m = Rig::new();
    m.inputs.readings.pressure = Some(Bar::new(f32::NAN));
    m.step_at(0);
    assert_eq!(m.machine.state(), M::SelfTest);
}

#[test]
fn filling_runs_the_pump_with_the_heater_off_and_the_solenoid_released() {
    let mut m = Rig::new();
    m.inputs.fill = Fill::Unknown;
    let step = m.step_at(0);
    assert!(m.machine.filling());
    assert_eq!(step.command.pump(), Rpm::new(2_000.0));
    assert!(!step.command.heater() && !step.command.solenoid());
    m.inputs.fill = Fill::Full;
    let step = m.step_at(10);
    assert!(!m.machine.filling());
    assert_eq!(step.command.pump(), Rpm::new(0.0));
    assert!(step.command.heater());
}
