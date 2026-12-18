//! Steam used (D-091 no automatic water injection in v1): how much water has
//! left the boiler as steam, so the machine can suggest a refill.
//!
//! # Model
//!
//! An energy balance over a steam session. What the heater supplied, less
//! what the boiler lost to the room and what it took to change its own
//! temperature, made steam:
//!
//! `steam = (heat in − losses − heat capacity × temperature rise) ÷ latent heat`
//!
//! It needs no extra sensor. The group warming up during a long session isn't
//! modelled and counts as steam, so the estimate runs high and the hint comes
//! early, which is the harmless side.
//!
//! Water pumped in afterwards (a flush, a shot, hot water) refills the boiler
//! and takes the estimate back down.

use units::{Celsius, Grams, Instant, JoulesPerKelvin, MlPerSec, Watts, WattsPerKelvin};

/// Heat that turns 1 g of water into steam, J/g: 2163 at 134 °C (2 bar).
/// Steam tables; 2201 at 120 °C and 2144 at 139 °C, the ends of L-05 (steam
/// pressure target).
const LATENT_HEAT_J_PER_G: f32 = 2_163.0;

/// Steam used before a refill is suggested. Starting value approved by the
/// owner 2026-12-18: about two 200 mL pitchers at ≈ 18 g each (D-091). How low
/// the water may go before the element is uncovered is unknown: P6.2 settles
/// it by weighing.
const REFILL_AFTER: Grams = Grams::new(40.0);

/// Mass of 1 mL of reservoir water, g (room temperature).
const G_PER_ML: f32 = 1.0;

/// Parameters of the energy balance. No default: each is measured
/// (`docs/machine/control-design.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UsedParams {
    /// Heater power while on (P3.3).
    pub heater_power: Watts,
    /// Boiler, water and element together (P3.4).
    pub heat_capacity: JoulesPerKelvin,
    /// Steady heat loss per °C above the room (P3.4).
    pub loss: WattsPerKelvin,
    /// Room temperature.
    pub room: Celsius,
}

/// What the estimate reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct UsedInputs {
    /// A steam state is active.
    pub steaming: bool,
    /// The heater has been on since the previous step.
    pub heated: bool,
    /// Boiler TC; `None` when invalid.
    pub boiler_tc: Option<Celsius>,
    /// Water pumped into the boiler now.
    pub flow: MlPerSec,
}

/// Estimates the steam used since the boiler was last full.
#[derive(Debug, Clone, Default)]
pub struct SteamUsed {
    /// From finished sessions, less refills.
    before: f32,
    session: Option<Session>,
    last: Option<Instant>,
}

/// One stretch in the steam states.
#[derive(Debug, Clone, Copy)]
struct Session {
    /// Boiler temperature at the start, °C.
    start: f32,
    /// Heat supplied less losses, J.
    net_heat: f32,
    /// Steam so far, g.
    steam: f32,
}

impl SteamUsed {
    /// A full boiler.
    pub const fn new() -> Self {
        Self {
            before: 0.0,
            session: None,
            last: None,
        }
    }

    /// One control step.
    pub(crate) fn step(&mut self, now: Instant, p: &UsedParams, i: &UsedInputs) {
        let dt_s = self.last.map_or(0.0, |last| (now - last).as_secs_f32());
        self.last = Some(now);

        if !i.steaming {
            if let Some(session) = self.session.take() {
                self.before += session.steam;
            }
            let refill = i.flow.get() * dt_s * G_PER_ML;
            if refill.is_finite() {
                self.before = (self.before - refill).max(0.0);
            }
            return;
        }
        let Some(t) = i.boiler_tc.map(Celsius::get).filter(|t| t.is_finite()) else {
            return;
        };
        // A session counts from its first step, not from before it.
        let Some(session) = &mut self.session else {
            self.session = Some(Session {
                start: t,
                net_heat: 0.0,
                steam: 0.0,
            });
            return;
        };
        let heater = if i.heated { p.heater_power.get() } else { 0.0 };
        let loss = p.loss.get() * (t - p.room.get());
        session.net_heat += (heater - loss) * dt_s;
        let stored = p.heat_capacity.get() * (t - session.start);
        session.steam = ((session.net_heat - stored) / LATENT_HEAT_J_PER_G).max(0.0);
    }

    /// Steam used since the boiler was last full.
    pub fn used(&self) -> Grams {
        Grams::new(self.before + self.session.map_or(0.0, |s| s.steam))
    }

    /// Suggest a refill.
    pub fn refill_hint(&self) -> bool {
        self.used() >= REFILL_AFTER
    }
}
