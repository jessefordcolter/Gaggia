//! Provisional controller gains, worked out from the plant parameters by a
//! published rule, so they follow the model when P3.4 (fit model parameters)
//! replaces the placeholders.
//!
//! **Not the machine's gains** and not tuned: nothing here was adjusted to
//! improve a result. The final gains come from P3.4 and P5.
//!
//! # Rule
//!
//! SIMC (Skogestad, "Simple analytic rules for model reduction and PID
//! controller tuning", J. Process Control 13, 2003). It reduces the plant to
//! a gain, one or two lags and a delay θ, and has one choice: the closed-loop
//! time constant, set to θ as the paper recommends. Its half rule splits the
//! largest neglected lag equally between the lag before it and the delay.

use control::steam::UsedParams;
use control::temperature::{Gains, WINDOW};
use control::water::{self, PumpModel};
use model::{boiler, hydraulics};
use units::{JoulesPerKelvin, MlPerSec, Watts, WattsPerKelvin};

use crate::{PERIOD, ROOM};

/// Boiler PID gains for a plant and its heater.
///
/// Seen from the heater, the boiler is an integrator (losses are small
/// against the heater) behind two lags: the element and the boiler TC.
pub fn boiler_gains(p: &boiler::Params, heater: Watts) -> Gains {
    let (element, water) = (p.element.get(), p.boiler.get());
    // °C/s at full duty, once the element has caught up.
    let slope = heater.get() / (element + water);
    // Element and boiler exchanging heat through one conductance.
    let element_lag = element * water / (element + water) / p.element_to_boiler.get();
    let tc_lag = p.boiler_tc_lag.as_secs_f32();

    // Half rule on the smaller lag; a value held for one window acts as a
    // delay of half a window.
    let (large, small) = if element_lag > tc_lag {
        (element_lag, tc_lag)
    } else {
        (tc_lag, element_lag)
    };
    let derivative_time = large + small / 2.0;
    let delay = small / 2.0 + WINDOW.as_secs_f32() / 2.0;

    // SIMC for an integrator with a lag, in series form…
    let closed_loop = delay;
    let gain = 1.0 / (slope * (closed_loop + delay));
    let integral_time = 4.0 * (closed_loop + delay);
    // …converted to the parallel form `Pid` uses.
    Gains {
        kp: gain * (1.0 + derivative_time / integral_time),
        ki: gain / integral_time,
        kd: gain * derivative_time,
    }
}

/// Steam-used parameters for a plant: what P3.4 will measure. The loss is the
/// steady one, with the group at its final temperature.
pub fn steam_used_params(p: &boiler::Params, heater: Watts) -> UsedParams {
    let (to_group, group_out) = (p.boiler_to_group.get(), p.group_to_ambient.get());
    let through_group = to_group * group_out / (to_group + group_out);
    UsedParams {
        heater_power: heater,
        heat_capacity: JoulesPerKelvin::new(p.element.get() + p.boiler.get()),
        loss: WattsPerKelvin::new(p.boiler_to_ambient.get() + through_group),
        room: ROOM,
    }
}

/// How much slower than the pump the flow loop corrects. Its feed-forward
/// already sets the speed; the integral only trims a pump that turns slower
/// than its command, and must not chase the pump while it speeds up.
const FLOW_TRIM_SLOWER: f32 = 10.0;

/// Pressure / flow controller parameters for a hydraulic plant.
///
/// The pump model is the plant's own fit, which P4.6 replaces on the machine.
/// The pressure loop is tuned for a blocked outlet: a puck only adds an
/// outflow, which lowers the plant's gain, so any puck is more stable.
pub fn water_params(p: &hydraulics::Params) -> water::Params {
    let pump = PumpModel {
        ml_per_rev: hydraulics::PUMP_ML_PER_REV,
        offset: MlPerSec::new(hydraulics::PUMP_OFFSET_ML_PER_S),
        slip_per_bar: hydraulics::PUMP_SLIP_ML_PER_S_BAR,
    };
    // mL/s per rpm.
    let flow_gain = pump.ml_per_rev / 60.0;
    let pump_lag = p.pump_lag.as_secs_f32();

    // Blocked outlet: pressure rises until the slip takes all the flow.
    let pressure_gain = flow_gain / pump.slip_per_bar;
    let fill_lag = p.compliance_ml_per_bar / pump.slip_per_bar;
    // Half rule; a command waits one period and is then held for one, which
    // acts as a delay of one and a half.
    let (large, small) = if fill_lag > pump_lag {
        (fill_lag, pump_lag)
    } else {
        (pump_lag, fill_lag)
    };
    let lag = large + small / 2.0;
    let delay = small / 2.0 + 1.5 * PERIOD.as_secs_f32();

    // SIMC for one lag and a delay, closed-loop time constant = delay.
    let kp = lag / (pressure_gain * 2.0 * delay);
    let integral_time = lag.min(8.0 * delay);
    water::Params {
        pump,
        pressure: water::Gains {
            kp,
            ki: kp / integral_time,
        },
        flow: water::Gains {
            kp: 0.0,
            ki: 1.0 / (flow_gain * FLOW_TRIM_SLOWER * pump_lag),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standin::PLACEHOLDER_HYDRAULICS;
    use crate::{HEATER_POWER, PLACEHOLDER_BOILER};

    #[test]
    fn boiler_gains_follow_the_simc_rule() {
        let g = boiler_gains(&PLACEHOLDER_BOILER, HEATER_POWER);
        // By hand: slope 1325/950 = 1.395 °C/s; lags 3.158 s and 3 s, so
        // θ = 1.5 + 0.5 = 2 s, τD = 4.658 s, τI = 16 s, gain = 1/(1.395 × 4).
        for (got, expected) in [(g.kp, 0.2314), (g.ki, 0.0112), (g.kd, 0.8349)] {
            assert!((got - expected).abs() / expected < 0.005, "{g:?}");
        }
    }

    #[test]
    fn pressure_gains_follow_the_simc_rule_for_a_blocked_outlet() {
        let g = water_params(&PLACEHOLDER_HYDRAULICS).pressure;
        // By hand: gain 0.359/60/0.9917 = 0.006034 bar/rpm; lags 0.1008 and
        // 0.1 s, so lag 0.1508, θ = 0.05 + 0.015; kp = lag/(gain × 0.13).
        for (got, expected) in [(g.kp, 192.3), (g.ki, 1_275.0)] {
            assert!((got - expected).abs() / expected < 0.005, "{g:?}");
        }
    }

    #[test]
    fn a_stronger_heater_gets_proportionally_smaller_gains() {
        let one = boiler_gains(&PLACEHOLDER_BOILER, HEATER_POWER);
        let two = boiler_gains(&PLACEHOLDER_BOILER, HEATER_POWER * 2.0);
        assert!((two.kp * 2.0 - one.kp).abs() < 1e-6);
    }
}
