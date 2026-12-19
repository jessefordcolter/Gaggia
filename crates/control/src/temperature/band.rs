//! Brew band: is the puck temperature right for a shot?
//!
//! Narrow to enter and wider to leave, so the state and the brew LED don't
//! flicker at the edge.

use units::{Celsius, CelsiusDelta, Instant, Millis};

/// Where the brew temperature stands against its band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrewTemp {
    /// Below the band.
    Below,
    /// In the band.
    InBand,
    /// Above the band (after steam): no shot (L-22 brew lockout after steam).
    Above,
}

/// Enters the band within this of the setpoint. Owner decision, 2026-12-18
/// (§3.6). Four steps of the MAX6675's 0.25 °C. Re-derive in P5 from the puck
/// temperature through real shots.
const ENTER: CelsiusDelta = CelsiusDelta::new(1.0);

/// Leaves the band beyond this. Above, it is also L-22 (brew lockout after
/// steam: puck ≤ setpoint + 2 °C).
const LEAVE: CelsiusDelta = CelsiusDelta::new(2.0);

/// Too cold for this long leaves the band, so one cool reading doesn't. Too
/// hot leaves at once, because L-22 allows no delay. Starting value, tuned in
/// P5 from how long the boiler dips after a flush.
const LEAVE_COLD_AFTER: Millis = Millis::from_millis(5_000);

/// Tracks whether the temperature is in the brew band.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrewBand {
    in_band: bool,
    /// Since when it has been too cold while in the band.
    cold_since: Option<Instant>,
}

impl BrewBand {
    /// Outside the band until a reading is inside it.
    pub const fn new() -> Self {
        Self {
            in_band: false,
            cold_since: None,
        }
    }

    /// Call before [`step`](Self::step) while cold water fills the boiler: too
    /// cold leaves the band at once, at the limit for entering it. The dip is
    /// real and the heater is off, so waiting it out would call a cold boiler
    /// ready.
    pub fn filling(&mut self, target: Celsius, measured: Option<Celsius>) {
        if measured.is_some_and(|t| t < target - ENTER) {
            *self = Self::new();
        }
    }

    /// Classifies one reading against the setpoint. Both must be at the same
    /// place (the boiler TC and its target). An invalid reading is `Below`:
    /// no shot.
    pub fn step(&mut self, now: Instant, target: Celsius, measured: Option<Celsius>) -> BrewTemp {
        let Some(t) = measured.filter(|t| t.get().is_finite()) else {
            *self = Self::new();
            return BrewTemp::Below;
        };
        if self.in_band {
            if t < target - LEAVE {
                let since = *self.cold_since.get_or_insert(now);
                self.in_band = now - since < LEAVE_COLD_AFTER;
            } else {
                self.cold_since = None;
                self.in_band = t <= target + LEAVE;
            }
        } else {
            self.cold_since = None;
            self.in_band = target - ENTER <= t && t <= target + ENTER;
        }

        if self.in_band {
            BrewTemp::InBand
        } else if t < target {
            BrewTemp::Below
        } else {
            BrewTemp::Above
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET: Celsius = Celsius::new(93.0);

    fn at(ms: u64) -> Instant {
        Instant::from_millis(ms)
    }

    /// A band entered at t = 0.
    fn entered() -> BrewBand {
        let mut band = BrewBand::new();
        assert_eq!(band.step(at(0), TARGET, Some(TARGET)), BrewTemp::InBand);
        band
    }

    #[test]
    fn the_band_is_entered_within_1_c_of_the_target() {
        for (t, expected) in [
            (91.75, BrewTemp::Below),
            (92.0, BrewTemp::InBand),
            (94.0, BrewTemp::InBand),
            (94.25, BrewTemp::Above),
        ] {
            let mut band = BrewBand::new();
            let got = band.step(at(0), TARGET, Some(Celsius::new(t)));
            assert_eq!(got, expected, "{t}");
        }
    }

    #[test]
    fn small_drifts_do_not_leave_the_band() {
        let mut band = entered();
        for (ms, t) in [(10, 91.0), (10_000, 95.0), (20_000, 91.0)] {
            let got = band.step(at(ms), TARGET, Some(Celsius::new(t)));
            assert_eq!(got, BrewTemp::InBand, "{t}");
        }
    }

    #[test]
    fn too_hot_leaves_the_band_at_once() {
        let mut band = entered();
        let got = band.step(at(10), TARGET, Some(Celsius::new(95.25)));
        assert_eq!(got, BrewTemp::Above);
        // Back only within the narrow band.
        let got = band.step(at(20), TARGET, Some(Celsius::new(94.25)));
        assert_eq!(got, BrewTemp::Above);
    }

    #[test]
    fn too_cold_leaves_the_band_after_5_s_without_a_break() {
        let cold = Some(Celsius::new(90.75));
        let mut band = entered();
        assert_eq!(band.step(at(1_000), TARGET, cold), BrewTemp::InBand);
        assert_eq!(band.step(at(5_990), TARGET, cold), BrewTemp::InBand);
        assert_eq!(band.step(at(6_000), TARGET, cold), BrewTemp::Below);

        let mut band = entered();
        band.step(at(1_000), TARGET, cold);
        band.step(at(5_000), TARGET, Some(Celsius::new(91.0)));
        assert_eq!(band.step(at(6_000), TARGET, cold), BrewTemp::InBand);
    }

    #[test]
    fn while_filling_too_cold_leaves_at_the_entry_limit_and_too_hot_as_usual() {
        for (t, expected) in [
            (91.75, BrewTemp::Below),
            (92.0, BrewTemp::InBand),
            (95.0, BrewTemp::InBand),
        ] {
            let t = Some(Celsius::new(t));
            let mut band = entered();
            band.filling(TARGET, t);
            assert_eq!(band.step(at(10), TARGET, t), expected, "{t:?}");
        }
    }

    #[test]
    fn an_invalid_reading_is_never_in_the_band() {
        for bad in [None, Some(Celsius::new(f32::NAN))] {
            let mut band = entered();
            assert_eq!(band.step(at(10), TARGET, bad), BrewTemp::Below);
        }
    }
}
