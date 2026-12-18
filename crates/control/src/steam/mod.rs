//! Steam controller (P1.8): when to heat for steam, when steam is ready, and
//! when water is trapped.
//!
//! # Model
//!
//! Where water and steam are both in the boiler, temperature and pressure go
//! together ([`saturation_pressure`]). A pressure above that is not steam: it
//! is expanding water with nowhere to go, or air.
//!
//! # Heating rule
//!
//! Full heat while either is true, and never at or above L-06 (boiler
//! temperature cap):
//!
//! - the boiler is colder than steam at the target needs. This keeps a full
//!   boiler heating, although its pressure is far above the target (D-088 the
//!   relief valve releases expanding water);
//! - the pressure is below the target. This covers a boiler TC that reads a
//!   little high, and steam being drawn.
//!
//! It is decided once per [`crate::temperature::WINDOW`], so the SSR doesn't chatter around the
//! target. Full heat or none, with no controller in between: while milk is
//! steamed the heater is the limit. The heat left in the element carries the
//! pressure past the target; P6.1 judges by how much.
//!
//! # Trapped water (L-17)
//!
//! Hot enough for steam, but the pressure is more than L-17 above what steam
//! makes: the steam knob must be opened briefly.
//!
//! An invalid pressure leaves the first heating condition; the supervisor
//! acts on it (L-25 pressure reading invalid).

use units::{Bar, BarDelta, Celsius, Instant};

use crate::limits::{
    BOILER_TEMPERATURE_CAP, STEAM_TARGET_MAX, STEAM_TARGET_MIN, TRAPPED_WATER_MARGIN,
};
use crate::temperature::TimeProportional;

mod ready;
mod saturation;
mod used;

#[cfg(test)]
mod tests;

pub use ready::SteamReady;
pub use saturation::saturation_pressure;
pub(crate) use used::UsedInputs;
pub use used::{SteamUsed, UsedParams};

/// Hot enough for steam: the boiler temperature makes at least the target
/// less this. Starting value approved by the owner 2026-12-18, ≈ 5 °C at
/// 2 bar for the lag and place of the boiler TC. Tuned in P6 from TC and
/// pressure logged together while steaming.
const HOT_ENOUGH_BELOW_TARGET: BarDelta = BarDelta::new(0.5);

/// What the steam controller reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// Steam pressure target; outside L-05 it counts as the nearest end.
    pub target: Bar,
    /// Boiler TC; `None` when invalid.
    pub boiler_tc: Option<Celsius>,
    /// Boiler-side pressure; `None` when invalid.
    pub pressure: Option<Bar>,
}

/// What it decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    /// Heat wanted for steam. Only the steam states use it.
    pub heater: bool,
    /// Steam is ready ([`SteamReady`]). Never while water is trapped.
    pub ready: bool,
    /// Trapped water or air (L-17).
    pub trapped_water: bool,
}

/// The steam controller. Step it every control step, in every state.
#[derive(Debug, Clone, Default)]
pub struct Controller {
    ready: SteamReady,
    output: TimeProportional,
}

impl Controller {
    /// Not ready, no window started.
    pub const fn new() -> Self {
        Self {
            ready: SteamReady::new(),
            output: TimeProportional::new(),
        }
    }

    /// One control step.
    pub fn step(&mut self, now: Instant, i: &Inputs) -> Output {
        let target = settable(i.target);
        let boiler = i.boiler_tc.filter(|t| t.get().is_finite());
        let pressure = i.pressure.filter(|p| p.get().is_finite());
        let steam = boiler.map(saturation_pressure);

        let hot_enough = steam.is_some_and(|s| s >= target - HOT_ENOUGH_BELOW_TARGET);
        let trapped_water = hot_enough
            && matches!((pressure, steam), (Some(p), Some(s)) if p > s + TRAPPED_WATER_MARGIN);

        let below_cap = boiler.is_some_and(|t| t < BOILER_TEMPERATURE_CAP);
        let too_cold = steam.is_some_and(|s| s < target);
        let too_low = pressure.is_some_and(|p| p < target);
        let wanted = below_cap && (too_cold || too_low);

        Output {
            // Off at the cap at once, not at the next window.
            heater: self
                .output
                .heater_on(now, || if wanted { 1.0 } else { 0.0 })
                && below_cap,
            ready: self
                .ready
                .step(target, pressure, hot_enough && !trapped_water),
            trapped_water,
        }
    }
}

/// The target inside L-05 (steam pressure target). A NaN target stays NaN,
/// which asks for no heat and is never ready.
fn settable(target: Bar) -> Bar {
    if target < STEAM_TARGET_MIN {
        STEAM_TARGET_MIN
    } else if target > STEAM_TARGET_MAX {
        STEAM_TARGET_MAX
    } else {
        target
    }
}
