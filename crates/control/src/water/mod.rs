//! Pressure / flow controller (P1.6): turns a pressure and a flow ceiling
//! into a pump speed.
//!
//! # One rule: two ceilings, the lower speed wins
//!
//! Every [`Ceilings`] has both a pressure and a flow. The controller works
//! out the speed each one needs and applies the lower, so whichever is
//! reached first holds the pump (a *minimum selector*, or override control):
//!
//! | Wanted | Pressure | Flow |
//! |---|---|---|
//! | 9 bar, however fast the puck allows | 9 bar | a high flow |
//! | 2 mL/s, never above 6 bar | 6 bar | 2 mL/s |
//!
//! So "pressure mode" and "flow mode" are the same code, a flow phase can't
//! exceed its pressure, and a pressure phase can't run away through an open
//! group (D-089 flushing).
//!
//! # Model
//!
//! [`PumpModel`]: a gear pump's flow rises with speed and falls with pressure
//! (slip). Turned around, it gives the speed for a flow at a pressure, which
//! is the feed-forward of both loops:
//!
//! - **Pressure loop:** the speed that only makes up for slip at the target
//!   pressure, plus PI. The integral is then the speed that feeds the puck,
//!   the part no model knows in advance.
//! - **Flow loop:** the speed for the target flow at the *measured* pressure,
//!   plus PI on the estimated flow (D-034 flow from the tacho with a slip
//!   table), which corrects a pump that turns slower than its command.
//!
//! # Bumpless switching and anti-windup
//!
//! While the ceilings stay the same, switching can't jump: at the moment one
//! loop takes over, both ask for the same speed. The pressure loop starts
//! slowing the pump before the target, because its proportional part shrinks
//! as the pressure comes up.
//!
//! When the pressure ceiling comes down while flow holds the pump, the
//! pressure integral starts from the speed now, less the slip at the pressure
//! now: what the puck is taking. So a phase that asks for the pressure
//! already there doesn't move the speed. It is **not** kept following all the
//! time, nor while the ceiling rises (a ramp moves it every step): in a fast
//! rise most of the flow only builds pressure, and an integral that took it
//! for puck flow overshot 9 bar by 2 bar in simulation.
//!
//! Each loop integrates only while it holds the pump and the speed isn't at a
//! limit it would push past.
//!
//! # Safety
//!
//! The pressure ceiling is clamped to L-01 (brew pressure ceiling) and the
//! speed to L-24 (pump speed command cap). That keeps the integrals honest;
//! the supervisor enforces both again (invariant 2), and L-02 (over-pressure
//! fault) and the relief valve stay behind it.
//!
//! # Parameters
//!
//! [`Params`] has no default: the pump model comes from the P4.6 flow table
//! and the gains from the P4 rig (`docs/machine/control-design.md`).

use units::{Bar, Instant, Millis, MlPerSec, Rpm};

use crate::limits::{BREW_PRESSURE_CEILING, PUMP_SPEED_CAP};

#[cfg(test)]
mod tests;

const S_PER_MIN: f32 = 60.0;
const STOPPED: Rpm = Rpm::new(0.0);

/// Flow of a gear pump: `ml_per_rev × speed − offset − slip × pressure`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PumpModel {
    /// Volume per revolution, mL.
    pub ml_per_rev: f32,
    /// Flow lost at any speed.
    pub offset: MlPerSec,
    /// Flow lost per bar of outlet pressure, mL/s.
    pub slip_per_bar: f32,
}

impl PumpModel {
    /// The speed that delivers `flow` against `pressure`.
    pub fn speed_for(&self, flow: MlPerSec, pressure: Bar) -> Rpm {
        let moved = flow.get() + self.offset.get() + self.slip_per_bar * pressure.get();
        Rpm::new(moved * S_PER_MIN / self.ml_per_rev)
    }

    /// The flow at this speed and pressure; never negative (check valve).
    pub fn flow(&self, speed: Rpm, pressure: Bar) -> MlPerSec {
        let moved = self.ml_per_rev * speed.get() / S_PER_MIN;
        MlPerSec::new((moved - self.offset.get() - self.slip_per_bar * pressure.get()).max(0.0))
    }
}

/// Gains of one loop, in rpm per unit of error (bar or mL/s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gains {
    /// Proportional: rpm per unit.
    pub kp: f32,
    /// Integral: rpm per unit per second.
    pub ki: f32,
}

/// Controller parameters (see the module docs for where each comes from).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    /// Pump model for the feed-forward and the flow estimate.
    pub pump: PumpModel,
    /// Pressure loop, per bar.
    pub pressure: Gains,
    /// Flow loop, per mL/s.
    pub flow: Gains,
}

/// What the active phase allows. At or below zero, either one stops the pump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ceilings {
    /// Highest pressure; above L-01 (brew pressure ceiling) it counts as L-01.
    pub pressure: Bar,
    /// Highest flow into the boiler.
    pub flow: MlPerSec,
}

impl Ceilings {
    /// The pressure the controller really works to. Pass it to the
    /// supervisor as `Demand::pressure_limit`.
    pub fn clamped_pressure(&self) -> Bar {
        if self.pressure > BREW_PRESSURE_CEILING {
            BREW_PRESSURE_CEILING
        } else {
            self.pressure
        }
    }
}

/// What the controller reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// The active phase's ceilings.
    pub ceilings: Ceilings,
    /// Boiler-side pressure; `None` when invalid.
    pub pressure: Option<Bar>,
    /// Pump speed from the tacho; `None` when unknown.
    pub speed: Option<Rpm>,
}

/// The pressure / flow controller. Start a new one for every shot, flush or
/// hot-water draw; call [`Controller::step`] every control step.
#[derive(Debug, Clone, Default)]
pub struct Controller {
    /// Integral of the pressure loop, rpm.
    pressure_integral: f32,
    /// Integral of the flow loop, rpm.
    flow_integral: f32,
    last: Option<Last>,
}

/// What the controller remembers of its previous step.
#[derive(Debug, Clone, Copy)]
struct Last {
    at: Instant,
    /// The pressure ceiling it worked to.
    target: Bar,
    /// The speed, if the flow loop held the pump.
    flow_held: Option<Rpm>,
}

impl Controller {
    /// No history.
    pub const fn new() -> Self {
        Self {
            pressure_integral: 0.0,
            flow_integral: 0.0,
            last: None,
        }
    }

    /// The pump speed for this step, 0 to L-24 (pump speed command cap).
    ///
    /// Without a usable pressure or ceilings the pump stops and the history
    /// is left alone, so one bad reading doesn't restart the controller.
    pub fn step(&mut self, now: Instant, p: &Params, inputs: &Inputs) -> Rpm {
        let target = inputs.ceilings.clamped_pressure();
        let flow_target = inputs.ceilings.flow;
        let Some(pressure) = inputs.pressure.filter(|p| p.get().is_finite()) else {
            return STOPPED;
        };
        // Written so that a NaN ceiling stops the pump too.
        let wanted = target > Bar::new(0.0) && flow_target > MlPerSec::new(0.0);
        if !wanted || !flow_target.get().is_finite() {
            return STOPPED;
        }
        let dt = self
            .last
            .map_or(Millis::from_millis(0), |last| now - last.at);
        let dt_s = dt.as_secs_f32();

        let no_flow = MlPerSec::new(0.0);
        if let Some(Last {
            target: last_target,
            flow_held: Some(speed),
            ..
        }) = self.last
        {
            if target < last_target {
                // Not below zero: a pump still starting up isn't a puck that
                // gives water back.
                self.pressure_integral =
                    (speed.get() - p.pump.speed_for(no_flow, pressure).get()).max(0.0);
            }
        }
        let pressure_error = (target - pressure).get();
        // An unknown speed leaves the flow loop on its feed-forward.
        let flow_error = inputs
            .speed
            .filter(|n| n.get().is_finite())
            .map_or(0.0, |n| (flow_target - p.pump.flow(n, pressure)).get());

        let by_pressure = Loop {
            base: p.pump.speed_for(no_flow, target).get() + p.pressure.kp * pressure_error,
            integral: self.pressure_integral,
            change: p.pressure.ki * pressure_error * dt_s,
        };
        let by_flow = Loop {
            base: p.pump.speed_for(flow_target, pressure).get() + p.flow.kp * flow_error,
            integral: self.flow_integral,
            change: p.flow.ki * flow_error * dt_s,
        };

        let by_flow_is_lower = by_flow.speed() < by_pressure.speed();
        let speed = if by_flow_is_lower {
            self.flow_integral = by_flow.integrated();
            by_flow.speed_with(self.flow_integral)
        } else {
            self.pressure_integral = by_pressure.integrated();
            by_pressure.speed_with(self.pressure_integral)
        };
        self.last = Some(Last {
            at: now,
            target,
            flow_held: by_flow_is_lower.then_some(speed),
        });
        speed
    }
}

/// One loop in one step, rpm.
struct Loop {
    /// Feed-forward plus proportional.
    base: f32,
    integral: f32,
    /// What this step would add to the integral.
    change: f32,
}

impl Loop {
    fn speed(&self) -> f32 {
        self.base + self.integral
    }

    /// The integral after this step, held while the speed is at a limit and
    /// the change would push it further out.
    fn integrated(&self) -> f32 {
        let speed = self.speed() + self.change;
        let winding_up = (speed > PUMP_SPEED_CAP.get() && self.change > 0.0)
            || (speed < STOPPED.get() && self.change < 0.0);
        if winding_up {
            self.integral
        } else {
            self.integral + self.change
        }
    }

    fn speed_with(&self, integral: f32) -> Rpm {
        Rpm::new((self.base + integral).clamp(STOPPED.get(), PUMP_SPEED_CAP.get()))
    }
}
