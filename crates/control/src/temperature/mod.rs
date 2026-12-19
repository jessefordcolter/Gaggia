//! Temperature controller (P1.5): boiler PID with anti-windup, shot
//! feed-forward scaled by flow, a puck-offset model, and the time-
//! proportional SSR output that turns a duty into on/off half-cycles.
//!
//! # Model
//!
//! The brew setpoint is at the puck (D-035, brew temperature at the puck);
//! the controller regulates the boiler TC. At steady state the puck sits a
//! fixed offset below the boiler TC ([`PuckOffset`]), so the boiler target
//! is the setpoint plus that offset. A lumped boiler (`crates/model`) is a
//! first-order lag plus the element's stored heat, which a PID with a
//! derivative term on the measurement handles; the shot is a known,
//! measurable load (water at reservoir temperature replacing boiler water),
//! so it is fed forward instead of waiting for the error to grow (D-036,
//! heater feed-forward at shot start).
//!
//! # Parameters
//!
//! [`Params`] has no default: the gains are tuned on the model once P3.4
//! (fit model parameters) has fitted it, then on the machine (P5); the puck
//! offset is measured with the basket probe (P3.4); the heater power is
//! measured in P3.3. Until then only tests construct one
//! (`docs/machine/control-design.md`).
//!
//! The heater SSR command still goes through the supervisor's gate
//! (invariant 1); this module only decides how much heat to ask for.

use units::{Celsius, CelsiusDelta, Instant, Millis, MlPerSec, Watts};

mod band;
mod output;
#[cfg(test)]
mod tests;

pub use band::{BrewBand, BrewTemp};
pub use output::{TimeProportional, WINDOW};

/// Volumetric heat capacity of water, J/(mL·K): 4.18 J/(g·K) × ≈ 1 g/mL
/// (CRC Handbook); under 1 % change from 20 °C to 95 °C. Same physical
/// constant as `crates/model` uses; `crates/control` doesn't depend on the
/// model crate (§3.5), so it is stated again here.
pub(crate) const WATER_HEAT_PER_ML_K: f32 = 4.18;

/// PID gains. Duty is a fraction of full heater power, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gains {
    /// Proportional: duty per °C of error.
    pub kp: f32,
    /// Integral: duty per °C of error per second.
    pub ki: f32,
    /// Derivative on the measurement: duty per °C/s of boiler rise.
    pub kd: f32,
}

/// Boiler TC minus puck temperature at steady state, °C (P3.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PuckOffset(pub CelsiusDelta);

impl PuckOffset {
    /// The puck temperature the boiler TC reading implies.
    pub fn puck(self, boiler_tc: Celsius) -> Celsius {
        boiler_tc - self.0
    }

    /// The boiler TC target that puts the puck at `setpoint`.
    pub fn boiler_target(self, setpoint: Celsius) -> Celsius {
        setpoint + self.0
    }
}

/// Controller parameters (see the module docs for where each comes from).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    /// PID gains.
    pub gains: Gains,
    /// Heater power at full duty, for the feed-forward.
    pub heater_power: Watts,
    /// Puck-offset model.
    pub puck_offset: PuckOffset,
}

/// What the controller reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// Brew setpoint at the puck.
    pub setpoint: Celsius,
    /// Boiler TC; `None` when invalid.
    pub boiler_tc: Option<Celsius>,
    /// Water flowing through the boiler now (shot or flush), estimated from
    /// the pump (D-034, flow from the tacho with a slip table).
    pub flow: MlPerSec,
    /// Temperature of the water coming in (the reservoir).
    pub inlet: Celsius,
}

/// Boiler PID with conditional-integration anti-windup.
#[derive(Debug, Clone, Default)]
pub struct Pid {
    /// Integral term, as duty.
    integral: f32,
    /// The previous valid step: time and boiler reading.
    last: Option<(Instant, Celsius)>,
}

impl Pid {
    /// No history: the first step has no derivative and no integral.
    pub const fn new() -> Self {
        Self {
            integral: 0.0,
            last: None,
        }
    }

    /// The heater duty for this step, 0 to 1.
    ///
    /// An invalid or non-finite reading asks for no heat and leaves the
    /// controller's history untouched, so it resumes cleanly.
    pub fn step(&mut self, now: Instant, p: &Params, inputs: &Inputs) -> f32 {
        let Some(measured) = inputs.boiler_tc.filter(|t| t.get().is_finite()) else {
            return 0.0;
        };
        let target = p.puck_offset.boiler_target(inputs.setpoint);
        let error = (target - measured).get();
        let dt = self.last.map_or(Millis::from_millis(0), |(t, _)| now - t);
        let dt_s = dt.as_secs_f32();

        // Derivative on the measurement, not the error: a setpoint change
        // gives no kick.
        let derivative = match self.last {
            Some((_, previous)) if dt_s > 0.0 => -p.gains.kd * (measured - previous).get() / dt_s,
            _ => 0.0,
        };
        let proportional = p.gains.kp * error;
        let feed_forward = feed_forward(p, inputs, target);

        // Conditional integration: integrate unless the output is already
        // saturated and the error would push it further out. This is the
        // anti-windup: after a long warm-up at 100 % the integral hasn't
        // grown, so the boiler doesn't overshoot while it unwinds.
        // (`>=` or `<=` on the error would change nothing: a zero error adds
        // nothing to the integral. cargo-mutants reports both as missed.)
        let candidate = self.integral + p.gains.ki * error * dt_s;
        let unclamped = proportional + candidate + derivative + feed_forward;
        let winding_up = (unclamped > 1.0 && error > 0.0) || (unclamped < 0.0 && error < 0.0);
        if !winding_up {
            self.integral = candidate;
        }

        self.last = Some((now, measured));
        (proportional + self.integral + derivative + feed_forward).clamp(0.0, 1.0)
    }
}

/// The temperature controller: the PID runs once per output window, so it
/// never works out a duty that nothing uses, and its derivative sees a whole
/// second of change instead of one sensor step.
#[derive(Debug, Clone, Default)]
pub struct Controller {
    pid: Pid,
    output: TimeProportional,
}

impl Controller {
    /// No history; the first step starts a window.
    pub const fn new() -> Self {
        Self {
            pid: Pid::new(),
            output: TimeProportional::new(),
        }
    }

    /// Whether to ask for the heater at `now`. Call it every control step.
    pub fn step(&mut self, now: Instant, p: &Params, inputs: &Inputs) -> bool {
        let Self { pid, output } = self;
        output.heater_on(now, || pid.step(now, p, inputs))
    }
}

/// Duty that supplies the heat the flowing water takes to reach the
/// target: flow × c_water × (target − inlet) ÷ heater power. It acts whenever
/// water flows (shot, flush, hot water), scaled by the flow. Zero with no
/// flow, and when the result is not a usable duty (an invalid flow).
fn feed_forward(p: &Params, inputs: &Inputs, target: Celsius) -> f32 {
    let watts = inputs.flow.get() * WATER_HEAT_PER_ML_K * (target - inputs.inlet).get();
    let duty = watts / p.heater_power.get();
    if duty.is_finite() {
        duty.max(0.0)
    } else {
        0.0
    }
}
