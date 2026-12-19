//! Closed-loop simulation (P1.11 sim scenarios): the real state machine and safety
//! supervisor from `crates/control` running the boiler and hydraulic models
//! from `crates/model`, one 10 ms control step at a time.
//!
//! Each step does what the firmware runner will do (P2.3 machine firmware runner):
//!
//! ```text
//! model → readings → state machine → permit ─┐
//!   controllers ─────────────────── demand ─┼→ supervisor → command → model
//! ```
//!
//! The controllers are the real temperature controller (P1.5), steam
//! controller (P1.8), profile engine (P1.7) and pressure / flow controller
//! (P1.6), with provisional gains ([`tuning`]).
//!
//! # Stand-ins
//!
//! Every plant value is a placeholder ([`standin`]).
//! There is no scale.
//!
//! # Results
//!
//! `cargo run -p sim` prints the P1 go/no-go figures ([`report`]). They are
//! **provisional**: the boiler parameters are placeholders until the P3.2
//! (stock logging) logs, so no test asserts them yet.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use control::fill::{self, Fill, FillTracker, Leak};
use control::flow;
use control::heat::{self, Heat};
use control::limits::{PUMP_SPEED_CAP, STEAM_TARGET_DEFAULT};
use control::machine::{Inputs, Machine};
use control::pour::{self, Pour};
use control::profile::{self, Profile};
use control::safety::{Command, Demand, FaultSet, Readings};
use control::state::{Leds, Remote};
use control::temperature::{self, PuckOffset};
use control::water;
use model::boiler::{self, Boiler};
use model::hydraulics::{self, Hydraulics, Puck};
use proto::{Event, MachineState, ShotRecord};
use units::{
    Bar, Celsius, CelsiusDelta, Grams, Instant, JoulesPerKelvin, Millis, MlPerSec, Rpm, Watts,
    WattsPerKelvin,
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
    /// The boiler TC reading the step used (`TcFault::Open` hides it from the
    /// machine).
    pub boiler_tc: Celsius,
    /// The real boiler water temperature, no sensor in between.
    pub boiler: Celsius,
    /// The puck temperature the boiler water gives, through the same offset
    /// the controller uses. No sensor lag or rounding.
    pub puck: Celsius,
    /// The real boiler-side pressure; the reading, unless that is broken.
    pub pressure: Bar,
    /// The status LEDs.
    pub leds: Leds,
    /// Steam used since the boiler was last full, as the machine estimates it…
    pub steam_used: Grams,
    /// …and all the steam that really left.
    pub steam_left: Grams,
    /// What the state machine reported.
    pub event: Option<Event>,
    /// The record of the shot that ended in this step.
    pub shot: Option<ShotRecord>,
}

/// The rockers, set by the scenario.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rockers {
    /// Brew rocker on.
    pub brew: bool,
    /// Steam rocker on.
    pub steam: bool,
}

/// What is broken, set by the scenario.
#[derive(Debug, Clone, Copy)]
pub struct Broken {
    /// The boiler TC.
    pub boiler_tc: Option<TcFault>,
    /// The pressure sensor gives no valid reading.
    pub pressure_sensor: bool,
    /// The heater gets no power: blown fuse, tripped cutout, open element.
    pub heater_dead: bool,
    /// The heater stays on whatever the command: the SSR failed closed.
    pub ssr_stuck: bool,
    /// The pump doesn't turn.
    pub pump_stalled: bool,
    /// The pump runs at full speed whatever the command.
    pub pump_runaway: bool,
    /// The tank is empty.
    pub tank_empty: bool,
    /// Water lost through a bad seal.
    pub leak: MlPerSec,
}

impl Default for Broken {
    fn default() -> Self {
        Self {
            boiler_tc: None,
            pressure_sensor: false,
            heater_dead: false,
            ssr_stuck: false,
            pump_stalled: false,
            pump_runaway: false,
            tank_empty: false,
            leak: MlPerSec::new(0.0),
        }
    }
}

/// How the boiler TC fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcFault {
    /// Out of its port: it cools to room temperature, as slowly as it
    /// followed the boiler.
    Loose,
    /// Stuck on its last reading.
    Frozen,
    /// Broken wire: no reading at all (L-10).
    Open,
}

/// One simulated machine.
pub struct Sim {
    now: Instant,
    machine: Machine,
    heat: Heat,
    heat_params: heat::Params,
    pour: Pour,
    fill: FillTracker,
    water_params: water::Params,
    boiler: Boiler,
    boiler_params: boiler::Params,
    hydraulics: Hydraulics,
    hydraulic_params: hydraulics::Params,
    /// The boiler TC, as the amplifier sees it.
    tc: Celsius,
    /// The command applied since the previous step.
    command: Command,
    /// Set by the scenario.
    pub rockers: Rockers,
    /// Set by the scenario.
    pub broken: Broken,
    /// A request from the phone for the next step. Set by the scenario.
    pub request: Option<Remote>,
    /// The selected profile. Set by the scenario.
    pub profile: Profile,
    /// The steam knob is open. Set by the scenario.
    pub knob: bool,
    /// Brew setpoint at the puck. Set by the scenario.
    pub setpoint: Celsius,
}

impl Sim {
    /// A cold machine at room temperature, just powered on.
    pub fn cold(boiler: boiler::Params, hydraulics: hydraulics::Params) -> Self {
        let now = Instant::from_millis(0);
        Self {
            now,
            machine: Machine::new(now),
            heat: Heat::new(),
            heat_params: heat::Params {
                brew: temperature::Params {
                    gains: tuning::boiler_gains(&boiler, HEATER_POWER),
                    heater_power: HEATER_POWER,
                    puck_offset: PLACEHOLDER_PUCK_OFFSET,
                },
                energy: tuning::boiler_energy(&boiler, HEATER_POWER),
            },
            pour: Pour::new(),
            fill: FillTracker::new(now),
            water_params: tuning::water_params(&hydraulics),
            boiler: Boiler::at(ROOM),
            boiler_params: boiler,
            hydraulics: Hydraulics::at(ROOM),
            hydraulic_params: hydraulics,
            tc: ROOM,
            command: Command::SAFE,
            broken: Broken::default(),
            request: None,
            rockers: Rockers::default(),
            profile: profile::DEFAULT,
            knob: false,
            setpoint: SETPOINT,
        }
    }

    /// Locks in a portafilter with a dry puck, or with none.
    pub fn set_puck(&mut self, puck: Option<Puck>) {
        self.hydraulics.set_puck(puck);
    }

    /// One control step, then the plant runs for one period under the new
    /// command.
    pub fn step(&mut self) -> Record {
        self.tc = match self.broken.boiler_tc {
            // The junction itself still follows the boiler.
            None | Some(TcFault::Open) => self.boiler.boiler_tc(),
            Some(TcFault::Frozen) => self.tc,
            Some(TcFault::Loose) => {
                let part = PERIOD.as_secs_f32() / self.boiler_params.boiler_tc_lag.as_secs_f32();
                self.tc + (ROOM - self.tc) * part
            }
        };
        let boiler_tc = quantized(self.tc);
        let reading = (self.broken.boiler_tc != Some(TcFault::Open)).then_some(boiler_tc);
        let pressure = self.hydraulics.pressure();
        let pressure_reading = (!self.broken.pressure_sensor).then_some(pressure);
        let speed = self.hydraulics.speed();
        let flow = flow::estimate(&self.water_params.pump, Some(speed), pressure_reading);
        let fill = self.fill.step(
            self.now,
            &fill::Inputs {
                state: self.machine.state(),
                filling: self.machine.filling(),
                boiler_tc: reading,
                pressure: pressure_reading,
                flow,
            },
        );
        let heat = self.heat.step(
            self.now,
            &self.heat_params,
            &heat::Inputs {
                state: self.machine.state(),
                setpoint: self.setpoint,
                steam_target: STEAM_TARGET_DEFAULT,
                boiler_tc: reading,
                pressure: pressure_reading,
                flow,
                inlet: ROOM,
                heated: self.command.heater(),
                full: fill == Fill::Full,
                filling: self.machine.filling(),
            },
        );
        let pour = self.pour.step(
            self.now,
            &self.water_params,
            &pour::Inputs {
                state: self.machine.state(),
                profile: &self.profile,
                setpoint: self.setpoint,
                pressure: pressure_reading,
                speed: Some(speed),
                flow,
                filling: self.machine.filling(),
                missing: heat.steam_used,
                weight: None,
            },
        );

        let step = self.machine.step(
            self.now,
            &Inputs {
                readings: Readings {
                    boiler: reading,
                    pressure: pressure_reading,
                    // The last edge is forgotten once the pump stands still,
                    // which reads the same as an old one.
                    last_tacho_edge: (speed > TURNING).then_some(self.now),
                },
                brew_rocker: self.rockers.brew,
                steam_rocker: self.rockers.steam,
                demand: Demand {
                    heater: heat.heater,
                    pump: pour.pump,
                    pressure_limit: pour.pressure_limit,
                    solenoid: true,
                },
                reported: heat.reported.union(pour.reported),
                brew_temp: heat.brew_temp,
                fill,
                steam_ready: heat.steam_ready,
                trapped_water: heat.trapped_water,
                shot_done: pour.shot_done,
                no_puck: pour.no_puck,
                flush_done: pour.flush_done,
                request: self.request.take(),
            },
        );
        self.command = step.command;

        self.boiler.step(
            &self.boiler_params,
            PERIOD,
            &boiler::Drive {
                heater: if self.broken.ssr_stuck
                    || self.command.heater() && !self.broken.heater_dead
                {
                    HEATER_POWER
                } else {
                    Watts::new(0.0)
                },
                flow: self.hydraulics.inflow(),
                inlet: ROOM,
                ambient: ROOM,
                steam: self.hydraulics.steam_heat(),
            },
        );

        self.hydraulics.step(
            &self.hydraulic_params,
            PERIOD,
            &hydraulics::Drive {
                pump: if self.broken.pump_stalled {
                    Rpm::new(0.0)
                } else if self.broken.pump_runaway {
                    PUMP_SPEED_CAP
                } else {
                    self.command.pump()
                },
                tank_empty: self.broken.tank_empty,
                leak: self.broken.leak,
                solenoid: self.command.solenoid(),
                knob: self.knob,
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
            boiler: self.boiler.boiler(),
            puck: PLACEHOLDER_PUCK_OFFSET.puck(self.boiler.boiler()),
            pressure,
            leds: step.leds,
            steam_used: heat.steam_used,
            steam_left: self.hydraulics.steam_used(),
            event: step.event,
            shot: if step.event == Some(Event::ShotEnded) {
                self.pour.record()
            } else {
                None
            },
        };
        self.now = self.now + PERIOD;
        record
    }

    /// The machine's leak measurement so far.
    pub fn leak(&self) -> Leak {
        self.fill.leak()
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
mod fault_scenarios;
#[cfg(test)]
mod fill_scenarios;
#[cfg(test)]
mod scenarios;
#[cfg(test)]
mod steam_scenarios;
