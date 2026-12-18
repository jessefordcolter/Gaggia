//! Steam readiness (§3.6, D-090): when the steam LED may say "ready".
//!
//! Separate on and off points, so the LED and the state don't flicker while
//! steam is drawn.

use units::{Bar, BarDelta};

/// Ready from this far below the target. Starting value (§3.6), tuned in P6
/// from the pressure swing while the heater holds steam.
const READY_BELOW_TARGET: BarDelta = BarDelta::new(0.1);

/// No longer ready beyond this far below the target. Starting value (§3.6),
/// tuned in P6 from the pressure dip while steaming milk.
const LOST_BELOW_TARGET: BarDelta = BarDelta::new(0.3);

/// Tracks whether steam is ready.
#[derive(Debug, Clone, Copy, Default)]
pub struct SteamReady {
    ready: bool,
}

impl SteamReady {
    /// Not ready until a step says so.
    pub const fn new() -> Self {
        Self { ready: false }
    }

    /// One step. `hot_enough` is whether the boiler is hot enough to make
    /// the target pressure as steam (P1.8 steam controller): expanding water
    /// or trapped air can reach the pressure in a cooler boiler. An invalid
    /// pressure is not ready.
    pub fn step(&mut self, target: Bar, pressure: Option<Bar>, hot_enough: bool) -> bool {
        let margin = if self.ready {
            LOST_BELOW_TARGET
        } else {
            READY_BELOW_TARGET
        };
        // A NaN pressure compares false, so it is not ready either.
        self.ready = hot_enough && matches!(pressure, Some(p) if p >= target - margin);
        self.ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Exact in binary floating point, unlike 1.4 or 1.2.
    const TARGET: Bar = Bar::new(1.5);

    #[test]
    fn steam_is_ready_just_below_the_target_and_lost_further_below() {
        let mut steam = SteamReady::new();
        for (pressure, ready) in [
            (1.375, false),
            (1.4375, true),
            (1.25, true),
            (1.125, false),
            // Back on only at the upper point.
            (1.375, false),
            (1.4375, true),
        ] {
            let got = steam.step(TARGET, Some(Bar::new(pressure)), true);
            assert_eq!(got, ready, "{pressure}");
        }
    }

    #[test]
    fn pressure_without_heat_is_not_steam() {
        let mut steam = SteamReady::new();
        assert!(!steam.step(TARGET, Some(TARGET), false));
        assert!(steam.step(TARGET, Some(TARGET), true));
        assert!(!steam.step(TARGET, Some(TARGET), false));
    }

    #[test]
    fn an_invalid_pressure_is_not_ready() {
        for bad in [None, Some(Bar::new(f32::NAN))] {
            let mut steam = SteamReady::new();
            assert!(steam.step(TARGET, Some(TARGET), true));
            assert!(!steam.step(TARGET, bad, true));
        }
    }
}
