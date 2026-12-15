//! Physical quantities as `f32` newtypes.
//!
//! Three small macros write the repetitive code. Each one only generates
//! standard trait impls; read the comment above it to know exactly what a
//! call produces.

use core::ops::{Add, Mul, Neg, Sub};

use crate::Millis;

/// Declares one quantity type.
///
/// In: doc comments, the type name, and the unit as a string, e.g.
/// `quantity!(/// A temperature reading, °C. Celsius, "°C")`.
///
/// Out: `pub struct Celsius(f32)` deriving `Debug, Clone, Copy, PartialEq,
/// PartialOrd` (and serde behind the `serde` feature), plus
/// `const fn new(f32) -> Celsius` and `const fn get(self) -> f32`.
/// No arithmetic: that comes from `linear!` or `affine!`.
macro_rules! quantity {
    ($(#[$doc:meta])* $name:ident, $unit:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub struct $name(f32);

        impl $name {
            #[doc = concat!("A value in ", $unit, ".")]
            pub const fn new(value: f32) -> Self {
                Self(value)
            }

            #[doc = concat!("The value in ", $unit, ".")]
            pub const fn get(self) -> f32 {
                self.0
            }
        }
    };
}

/// Arithmetic for a quantity with a true zero (volume, flow, mass, and
/// every difference type).
///
/// In: a type declared by `quantity!`, e.g. `linear!(Grams)`.
///
/// Out: `Grams + Grams -> Grams`, `Grams - Grams -> Grams`, `-Grams ->
/// Grams`, `Grams * f32 -> Grams`. Nothing else: no division, no mixing
/// with other types.
macro_rules! linear {
    ($name:ident) => {
        impl Add for $name {
            type Output = Self;
            fn add(self, rhs: Self) -> Self {
                Self(self.0 + rhs.0)
            }
        }

        impl Sub for $name {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self {
                Self(self.0 - rhs.0)
            }
        }

        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self {
                Self(-self.0)
            }
        }

        impl Mul<f32> for $name {
            type Output = Self;
            fn mul(self, factor: f32) -> Self {
                Self(self.0 * factor)
            }
        }
    };
}

/// Arithmetic for a reading on a scale with an arbitrary zero (°C, gauge
/// bar) and its difference type.
///
/// In: the reading type and its difference type, both declared by
/// `quantity!`, e.g. `affine!(Celsius, CelsiusDelta)`.
///
/// Out: `Celsius - Celsius -> CelsiusDelta`, `Celsius + CelsiusDelta ->
/// Celsius`, `Celsius - CelsiusDelta -> Celsius`, and `linear!` for
/// `CelsiusDelta`. Readings get nothing else: no `Celsius + Celsius`, no
/// scaling (the compile_fail examples in the crate docs prove it).
macro_rules! affine {
    ($reading:ident, $delta:ident) => {
        impl Sub for $reading {
            type Output = $delta;
            fn sub(self, rhs: Self) -> $delta {
                $delta(self.0 - rhs.0)
            }
        }

        impl Add<$delta> for $reading {
            type Output = Self;
            fn add(self, rhs: $delta) -> Self {
                Self(self.0 + rhs.0)
            }
        }

        impl Sub<$delta> for $reading {
            type Output = Self;
            fn sub(self, rhs: $delta) -> Self {
                Self(self.0 - rhs.0)
            }
        }

        linear!($delta);
    };
}

quantity!(
    /// A temperature reading, °C.
    Celsius,
    "°C"
);
quantity!(
    /// A temperature difference, °C (a rise, a margin, a controller error).
    CelsiusDelta,
    "°C"
);
affine!(Celsius, CelsiusDelta);

quantity!(
    /// A gauge pressure reading, bar above atmosphere.
    Bar,
    "bar (gauge)"
);
quantity!(
    /// A pressure difference, bar (a margin, an overshoot, a controller error).
    BarDelta,
    "bar"
);
affine!(Bar, BarDelta);

quantity!(
    /// A volume of water, mL.
    Millilitres,
    "mL"
);
linear!(Millilitres);

quantity!(
    /// A volumetric flow, mL/s.
    MlPerSec,
    "mL/s"
);
linear!(MlPerSec);

quantity!(
    /// A mass, g.
    Grams,
    "g"
);
linear!(Grams);

quantity!(
    /// A pump shaft speed, revolutions per minute (FG304 command and tacho).
    Rpm,
    "rpm"
);
linear!(Rpm);

quantity!(
    /// A power, W (heater output, heat loss).
    Watts,
    "W"
);
linear!(Watts);

quantity!(
    /// A heat capacity, J/K (energy to warm a body by 1 °C).
    JoulesPerKelvin,
    "J/K"
);
linear!(JoulesPerKelvin);

quantity!(
    /// A thermal conductance, W/K (heat flow per °C of difference).
    WattsPerKelvin,
    "W/K"
);
linear!(WattsPerKelvin);

/// A flow kept up for a duration is a volume.
impl Mul<Millis> for MlPerSec {
    type Output = Millilitres;
    fn mul(self, duration: Millis) -> Millilitres {
        Millilitres(self.0 * duration.as_secs_f32())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test values are exact in binary floating point, so equality is exact.

    /// L-07 (over-temperature fault) as code will write it: a limit is a constant reading.
    const OVER_TEMPERATURE: Celsius = Celsius::new(165.0);
    /// L-11 (stuck SSR) as code will write it: a rise is a difference.
    const STUCK_SSR_RISE: CelsiusDelta = CelsiusDelta::new(2.0);

    #[test]
    fn two_temperature_readings_subtract_to_a_rise() {
        assert_eq!(
            Celsius::new(95.5) - Celsius::new(93.0),
            CelsiusDelta::new(2.5)
        );
    }

    #[test]
    fn a_reading_moved_by_a_difference_is_a_reading() {
        let t = Celsius::new(93.0);
        assert_eq!(t + CelsiusDelta::new(2.0), Celsius::new(95.0));
        assert_eq!(t - CelsiusDelta::new(2.0), Celsius::new(91.0));
    }

    #[test]
    fn readings_compare_with_limits_and_rises_with_rise_limits() {
        assert!(Celsius::new(165.25) > OVER_TEMPERATURE);
        assert!(Celsius::new(165.0) <= OVER_TEMPERATURE);
        let rise = Celsius::new(102.5) - Celsius::new(100.0);
        assert!(rise > STUCK_SSR_RISE);
    }

    #[test]
    fn differences_add_subtract_negate_and_scale() {
        let d = CelsiusDelta::new(1.5);
        assert_eq!(d + d, CelsiusDelta::new(3.0));
        assert_eq!(d - CelsiusDelta::new(2.0), CelsiusDelta::new(-0.5));
        assert_eq!(-d, CelsiusDelta::new(-1.5));
        assert_eq!(d * 2.0, CelsiusDelta::new(3.0));
    }

    #[test]
    fn gauge_pressure_works_like_temperature() {
        // L-17 (hydraulic-lock discrimination) shape: a reading plus a margin is a reading.
        let p_sat = Bar::new(5.0);
        let margin = BarDelta::new(1.0);
        assert_eq!(p_sat + margin, Bar::new(6.0));
        // PI controller error: target minus measured is a difference.
        assert_eq!(Bar::new(9.0) - Bar::new(8.75), BarDelta::new(0.25));
        assert_eq!(Bar::new(9.0) - BarDelta::new(0.5), Bar::new(8.5));
    }

    #[test]
    fn volume_flow_and_mass_add_subtract_and_scale() {
        assert_eq!(
            Millilitres::new(30.0) + Millilitres::new(6.5),
            Millilitres::new(36.5)
        );
        assert_eq!(MlPerSec::new(2.0) - MlPerSec::new(0.5), MlPerSec::new(1.5));
        assert_eq!(Grams::new(18.0) * 2.0, Grams::new(36.0));
        assert_eq!(-Grams::new(0.25), Grams::new(-0.25));
    }

    #[test]
    fn a_flow_over_a_duration_is_a_volume() {
        assert_eq!(
            MlPerSec::new(2.0) * Millis::from_millis(1_500),
            Millilitres::new(3.0)
        );
        assert_eq!(
            MlPerSec::new(2.0) * Millis::from_millis(0),
            Millilitres::new(0.0)
        );
    }

    #[test]
    fn pump_speeds_compare_and_scale() {
        // L-24 (pump speed command cap) shape: a command compares with a cap.
        assert!(Rpm::new(3000.0) > Rpm::new(2800.0));
        assert_eq!(Rpm::new(1400.0) * 2.0, Rpm::new(2800.0));
    }

    #[test]
    fn values_round_trip_through_new_and_get() {
        assert_eq!(Celsius::new(-12.25).get(), -12.25);
        assert_eq!(Bar::new(10.8).get(), 10.8);
        assert_eq!(Millilitres::new(36.0).get(), 36.0);
    }
}
