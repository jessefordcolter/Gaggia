//! Steam saturation (P1.10 plant model): the pressure at which water boils.
//!
//! # Model
//!
//! The Wagner–Pruss equation for the vapour pressure of ordinary water
//! (Wagner and Pruss, "International Equations for the Saturation Properties
//! of Ordinary Water Substance", J. Phys. Chem. Ref. Data 22, 1993; adopted
//! by IAPWS as SR1-86(1992)). One formula from the triple point to the
//! critical point, far more exact than any sensor here, so nothing needs
//! fitting.
//!
//! This is the only place the crate handles absolute pressure: it goes in as
//! °C and comes out as gauge (D-077 units and hardware boundaries).

use libm::{exp, pow};
use units::{Bar, Celsius};

/// 0 °C in kelvin (definition of the Celsius scale).
const ZERO_CELSIUS_K: f64 = 273.15;
/// Critical temperature of water, K (Wagner and Pruss).
const CRITICAL_K: f64 = 647.096;
/// Critical pressure of water, bar absolute (Wagner and Pruss).
const CRITICAL_BAR: f64 = 220.64;
/// (coefficient, exponent) of each term (Wagner and Pruss).
const TERMS: [(f64, f64); 6] = [
    (-7.859_517_83, 1.0),
    (1.844_082_59, 1.5),
    (-11.786_649_7, 3.0),
    (22.680_741_1, 3.5),
    (-15.961_871_9, 4.0),
    (1.801_225_02, 7.5),
];

/// Standard atmosphere, bar: the zero of gauge pressure. The real one moves
/// by about ±0.03 bar with the weather and falls 0.012 bar per 100 m.
const ATMOSPHERE_BAR: f64 = 1.013_25;

/// Saturation pressure at `t`. Below 100 °C it is negative: water boils
/// there only under vacuum. Valid from 0 °C to the critical point (374 °C);
/// the machine stays below L-07 (165 °C).
pub fn saturation_pressure(t: Celsius) -> Bar {
    let kelvin = f64::from(t.get()) + ZERO_CELSIUS_K;
    let tau = 1.0 - kelvin / CRITICAL_K;
    let sum: f64 = TERMS.iter().map(|(a, n)| a * pow(tau, *n)).sum();
    let absolute = CRITICAL_BAR * exp(CRITICAL_K / kelvin * sum);
    gauge(absolute)
}

/// Absolute bar to the gauge reading type; `f32` keeps far more digits than
/// the atmosphere is known to.
#[allow(clippy::cast_possible_truncation, reason = "see above")]
fn gauge(absolute: f64) -> Bar {
    Bar::new((absolute - ATMOSPHERE_BAR) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturation_matches_the_steam_tables() {
        // Steam-table points, bar absolute (IAPWS).
        for (t, absolute) in [
            (0.01, 0.006_117),
            (25.0, 0.031_70),
            (90.0, 0.701_8),
            (100.0, 1.014_2),
            (120.0, 1.986_7),
            (140.0, 3.615_4),
            (160.0, 6.182_3),
        ] {
            let got = f64::from(saturation_pressure(Celsius::new(t)).get()) + ATMOSPHERE_BAR;
            assert!((got - absolute).abs() / absolute < 5e-4, "{t} °C: {got}");
        }
    }

    #[test]
    fn water_at_brew_temperature_boils_only_under_vacuum() {
        assert!(saturation_pressure(Celsius::new(93.0)) < Bar::new(0.0));
        assert!(saturation_pressure(Celsius::new(100.1)) > Bar::new(0.0));
    }
}
