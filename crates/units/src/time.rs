//! Time: milliseconds since boot, and durations.
//!
//! Control code never reads a clock; the caller passes `now` in (§4.1).

use core::ops::{Add, Sub};

/// Milliseconds in a second: the definition of the unit, not a tuning value.
const MS_PER_S: f32 = 1000.0;

/// A point in time: milliseconds since boot.
///
/// `u64` wraps after about 584 million years.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Instant(u64);

impl Instant {
    /// The instant `ms` milliseconds after boot.
    pub const fn from_millis(ms: u64) -> Self {
        Self(ms)
    }

    /// Milliseconds since boot.
    pub const fn as_millis(self) -> u64 {
        self.0
    }
}

/// A duration, ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Millis(u64);

impl Millis {
    /// A duration of `ms` milliseconds.
    pub const fn from_millis(ms: u64) -> Self {
        Self(ms)
    }

    /// The duration in milliseconds.
    pub const fn as_millis(self) -> u64 {
        self.0
    }

    /// The duration in seconds, for rates. Exact up to 2²⁴ ms (4.6 h);
    /// rates are taken over much shorter spans.
    pub fn as_secs_f32(self) -> f32 {
        self.0 as f32 / MS_PER_S
    }
}

/// Time elapsed from `earlier` to `self`. An `earlier` that is actually
/// later gives zero rather than wrapping: the clock is monotonic, so that
/// only happens through a caller's mistake, and zero elapsed time is the
/// harmless reading of it.
impl Sub for Instant {
    type Output = Millis;
    fn sub(self, earlier: Self) -> Millis {
        Millis(self.0.saturating_sub(earlier.0))
    }
}

impl Add<Millis> for Instant {
    type Output = Self;
    fn add(self, d: Millis) -> Self {
        Self(self.0.saturating_add(d.0))
    }
}

impl Add for Millis {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }
}

/// Saturates at zero: a duration is never negative.
impl Sub for Millis {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_minus_earlier_is_the_elapsed_time() {
        let start = Instant::from_millis(1_000);
        let now = Instant::from_millis(21_000);
        assert_eq!(now - start, Millis::from_millis(20_000));
    }

    #[test]
    fn earlier_minus_later_is_zero_not_a_wrap() {
        assert_eq!(
            Instant::from_millis(5) - Instant::from_millis(9),
            Millis::from_millis(0)
        );
    }

    #[test]
    fn an_instant_plus_a_duration_is_a_later_instant() {
        let deadline = Instant::from_millis(1_000) + Millis::from_millis(200);
        assert_eq!(deadline, Instant::from_millis(1_200));
        assert!(Instant::from_millis(1_201) > deadline);
    }

    #[test]
    fn time_never_wraps_even_at_the_end_of_u64() {
        let end = Instant::from_millis(u64::MAX);
        assert_eq!(end + Millis::from_millis(1), end);
        assert_eq!(
            Millis::from_millis(u64::MAX) + Millis::from_millis(1),
            Millis::from_millis(u64::MAX)
        );
    }

    #[test]
    fn a_49_7_day_standby_does_not_wrap() {
        // A u32 of milliseconds wraps at 2^32 ms ≈ 49.7 days.
        let boot = Instant::from_millis(0);
        let later = Instant::from_millis(u64::from(u32::MAX) + 1);
        assert_eq!((later - boot).as_millis(), u64::from(u32::MAX) + 1);
    }

    #[test]
    fn durations_add_and_subtract_without_going_negative() {
        let a = Millis::from_millis(300);
        let b = Millis::from_millis(200);
        assert_eq!(a + b, Millis::from_millis(500));
        assert_eq!(a - b, Millis::from_millis(100));
        assert_eq!(b - a, Millis::from_millis(0));
    }

    #[test]
    fn a_duration_converts_to_seconds() {
        assert_eq!(Millis::from_millis(1_500).as_secs_f32(), 1.5);
    }
}
