//! Closed-loop simulation (P1.11 sim scenarios): the real state machine and safety
//! supervisor from `crates/control` running the boiler model from
//! and hydraulics from `crates/model`, one 10 ms control step at a time.
//!
//! Each step does what the firmware runner will do (P2.3 machine firmware runner):
//!
//! ```text
//! model → readings → state machine → permit ─┐
//!   controllers ─────────────────── demand ─┼→ supervisor → command → model
//! ```
//!
//! The controllers are the real temperature controller (P1.5) and pressure /
//! flow controller (P1.6), with provisional gains ([`tuning`]).
//!
//! # Stand-ins
//!
//! The profile engine (P1.7) doesn't exist yet, so every shot and flush asks
//! for a flat 9 bar ([`standin`]). The estimators (P1.9) don't either, so the
//! temperature controller gets the plant's own flow.
//!
//! # Results
//!
//! `cargo run -p sim` prints the P1 go/no-go figures ([`report`]). They are
//! **provisional**: the boiler parameters are placeholders until the P3.2
//! (stock logging) logs, so no test asserts them yet.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use control::machine::{Inputs, Machine};
use control::safety::{Command, Demand, FaultSet, Readings};
use control::temperature::{self, BrewBand, PuckOffset};
use control::water::{self, Ceilings};
use model::boiler::{self, Boiler};
use model::hydraulics::{self, Hydraulics, Puck};
use proto::MachineState;
use units::{
    Bar, Celsius, CelsiusDelta, Instant, JoulesPerKelvin, Millis, Rpm, Watts, WattsPerKelvin,
};

pub mod report;
pub mod standin;
pub mod tuning;

/// The control loop period the firmware will run (P2.3 machine firmware runner).
pub const PERIOD: Millis = Millis::from_millis(10);

/// Room and reservoir temperature for every scenario.
pub const ROOM: Celsius = Celsius::new(20.0);

/// Brew setpoint at the puck (D-035 brew temperature at the puck).
pub const SETPOINT: Celsius = Celsius::new(93.0);

/// Heater output when on: 120 V² ÷ 10.87 Ω, from the measured cold element
/// resistance (V-01). P3.3 (internal temperature map) measures the real power.
pub const HEATER_POWER: Watts = Watts::new(1_325.0);

/// Boiler TC minus puck. **Placeholder:** P3.4 measures it. At 0, "puck"
/// means the boiler water, and the group's effect on it is left out.
pub const PLACEHOLDER_PUCK_OFFSET: PuckOffset = PuckOffset(CelsiusDelta::new(0.0));

/// The MAX6675's resolution, °C: 12 bits over 0 to 1024 °C (datasheet).
const TC_STEP: f32 = 0.25;

/// Above this the simulated tacho gives an edge in every step; below it the
/// pump counts as standing still. Only its size matters: far below any speed
/// that moves water (≈ 400 rpm).
const TURNING: Rpm = Rpm::new(10.0);

/// A boiler parameter set **for exercising the chain only**, not the
/// machine's: no value is measured (hard rule 5; the P3.2 stock logging fit replaces it,
/// `docs/machine/control-design.md`). Sized like a small espresso boiler so
/// warm-up takes minutes, not hours or milliseconds.
pub const PLACEHOLDER_BOILER: boiler::Params = boiler::Params {
    element: JoulesPerKelvin::new(150.0),
    boiler: JoulesPerKelvin::new(800.0),
    group: JoulesPerKelvin::new(900.0),
    element_to_boiler: WattsPerKelvin::new(40.0),
    boiler_to_group: WattsPerKelvin::new(1.5),
    boiler_to_ambient: WattsPerKelvin::new(0.5),
    group_to_ambient: WattsPerKelvin::new(1.0),
    boiler_tc_lag: Millis::from_millis(3_000),
    bead_tc_lag: Millis::from_millis(10_000),
};

/// What one step produced, for the scenario to check.
#[derive(Debug, Clone, Copy)]
pub struct Record {
    /// Time of the step.
    pub t: Instant,
    /// State after the step.
    pub state: MachineState,
    /// What the supervisor commanded.
    pub command: Command,
    /// Faults latched after the step.
    pub latched: FaultSet,
    /// The boiler TC reading the step used.
    pub boiler_tc: Celsius,
    /// The puck temperature the boiler water gives, through the same offset
    /// the controller uses. No sensor lag or rounding.
    pub puck: Celsius,
    /// The boiler-side pressure reading the step used.
    pub pressure: Bar,
}

/// The rockers, set by the scenario.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rockers {
    /// Brew rocker on.
    pub brew: bool,
    /// Steam rocker on.
    pub steam: bool,
}

/// One simulated machine.
pub struct Sim {
    now: Instant,
    machine: Machine,
    band: BrewBand,
    heater: temperature::Controller,
    heater_params: temperature::Params,
    /// `None` while no water is asked for; new for each shot or flush.
    water: Option<water::Controller>,
    water_params: water::Params,
    boiler: Boiler,
    boiler_params: boiler::Params,
    hydraulics: Hydraulics,
    hydraulic_params: hydraulics::Params,
    /// The command applied since the previous step.
    command: Command,
    /// Set by the scenario.
    pub rockers: Rockers,
    /// What every shot and flush asks for. Set by the scenario.
    pub ceilings: Ceilings,
}

impl Sim {
    /// A cold machine at room temperature, just powered on.
    pub fn cold(boiler: boiler::Params, hydraulics: hydraulics::Params) -> Self {
        let now = Instant::from_millis(0);
        Self {
            now,
            machine: Machine::new(now),
            band: BrewBand::new(),
            heater: temperature::Controller::new(),
            heater_params: temperature::Params {
                gains: tuning::boiler_gains(&boiler, HEATER_POWER),
                heater_power: HEATER_POWER,
                puck_offset: PLACEHOLDER_PUCK_OFFSET,
            },
            water: None,
            water_params: tuning::water_params(&hydraulics),
            boiler: Boiler::at(ROOM),
            boiler_params: boiler,
            hydraulics: Hydraulics::at(ROOM),
            hydraulic_params: hydraulics,
            command: Command::SAFE,
            rockers: Rockers::default(),
            ceilings: standin::FLAT_9_BAR,
        }
    }

    /// Locks in a portafilter with a dry puck, or with none.
    pub fn set_puck(&mut self, puck: Option<Puck>) {
        self.hydraulics.set_puck(puck);
    }

    /// One control step, then the plant runs for one period under the new
    /// command.
    pub fn step(&mut self) -> Record {
        let boiler_tc = quantized(self.boiler.boiler_tc());
        let pressure = self.hydraulics.pressure();
        let speed = self.hydraulics.speed();
        let offset = self.heater_params.puck_offset;
        let heater = self.heater.step(
            self.now,
            &self.heater_params,
            &temperature::Inputs {
                setpoint: SETPOINT,
                boiler_tc: Some(boiler_tc),
                // The plant's own flow, until P1.9 (estimators) estimates it.
                flow: self.hydraulics.inflow(),
                inlet: ROOM,
            },
        );
        let pump = self.pump_demand(pressure, speed);

        let step = self.machine.step(
            self.now,
            &Inputs {
                readings: Readings {
                    boiler: Some(boiler_tc),
                    pressure: Some(pressure),
                    // The last edge is forgotten once the pump stands still,
                    // which reads the same as an old one.
                    last_tacho_edge: (speed > TURNING).then_some(self.now),
                },
                brew_rocker: self.rockers.brew,
                steam_rocker: self.rockers.steam,
                demand: Demand {
                    heater,
                    pump,
                    pressure_limit: self.ceilings.clamped_pressure(),
                    solenoid: true,
                },
                reported: FaultSet::EMPTY,
                brew_temp: self.band.step(
                    self.now,
                    offset.boiler_target(SETPOINT),
                    Some(boiler_tc),
                ),
                steam_ready: false,
                trapped_water: false,
                shot_done: false,
                no_puck: false,
                request: None,
            },
        );
        self.command = step.command;

        self.boiler.step(
            &self.boiler_params,
            PERIOD,
            &boiler::Drive {
                heater: if self.command.heater() {
                    HEATER_POWER
                } else {
                    Watts::new(0.0)
                },
                flow: self.hydraulics.inflow(),
                inlet: ROOM,
                ambient: ROOM,
            },
        );

        self.hydraulics.step(
            &self.hydraulic_params,
            PERIOD,
            &hydraulics::Drive {
                pump: self.command.pump(),
                solenoid: self.command.solenoid(),
                boiler: self.boiler.boiler(),
                inlet: ROOM,
            },
        );

        let record = Record {
            t: self.now,
            state: self.machine.state(),
            command: self.command,
            latched: self.machine.latched(),
            boiler_tc,
            puck: offset.puck(self.boiler.boiler()),
            pressure,
        };
        self.now = self.now + PERIOD;
        record
    }

    /// The pump speed the pressure / flow controller asks for: 0 outside the
    /// states that move water.
    fn pump_demand(&mut self, pressure: Bar, speed: Rpm) -> Rpm {
        let moves_water = matches!(
            self.machine.state(),
            MachineState::Brewing | MachineState::Flushing | MachineState::HotWater
        );
        if !moves_water {
            self.water = None;
            return Rpm::new(0.0);
        }
        self.water.get_or_insert_with(water::Controller::new).step(
            self.now,
            &self.water_params,
            &water::Inputs {
                ceilings: self.ceilings,
                pressure: Some(pressure),
                speed: Some(speed),
            },
        )
    }

    /// Steps for `duration`, returning every record.
    pub fn run(&mut self, duration: Millis) -> Vec<Record> {
        let steps = duration.as_millis() / PERIOD.as_millis();
        (0..steps).map(|_| self.step()).collect()
    }

    /// Steps until `done` holds for a record, at most `limit`. Returns the
    /// records up to and including that one, or `None` if it never held.
    pub fn run_until(
        &mut self,
        limit: Millis,
        done: impl Fn(&Record) -> bool,
    ) -> Option<Vec<Record>> {
        let steps = limit.as_millis() / PERIOD.as_millis();
        let mut records = Vec::new();
        for _ in 0..steps {
            let record = self.step();
            records.push(record);
            if done(&record) {
                return Some(records);
            }
        }
        None
    }
}

/// What the MAX6675 would report: the nearest step it can.
fn quantized(t: Celsius) -> Celsius {
    Celsius::new((t.get() / TC_STEP).round() * TC_STEP)
}

#[cfg(test)]
mod scenarios;
