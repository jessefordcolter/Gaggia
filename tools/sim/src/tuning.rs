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

use control::temperature::{Gains, WINDOW};
use model::boiler;
use units::Watts;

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

#[cfg(test)]
mod tests {
    use super::*;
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
    fn a_stronger_heater_gets_proportionally_smaller_gains() {
        let one = boiler_gains(&PLACEHOLDER_BOILER, HEATER_POWER);
        let two = boiler_gains(&PLACEHOLDER_BOILER, HEATER_POWER * 2.0);
        assert!((two.kp * 2.0 - one.kp).abs() < 1e-6);
    }
}
