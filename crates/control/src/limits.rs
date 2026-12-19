//! §5.2 limits enforced in this crate. Every value matches `ROADMAP.md` §5.2
//! exactly; change it there first (§0.2), then here.
//!
//! A limit joins this file with the code that enforces it, so nothing here
//! is unused.

use units::{Bar, BarDelta, Celsius, CelsiusDelta, Millilitres, Millis, Rpm};

/// L-01: brew pressure ceiling. The pump may run only while the active
/// pressure target or limit is at or below this (invariant 2).
pub const BREW_PRESSURE_CEILING: Bar = Bar::new(10.0);

/// L-02: over-pressure fault threshold (F06) with the pump running: above this…
pub const OVER_PRESSURE_PUMP_RUNNING: Bar = Bar::new(10.8);
/// L-02 (over-pressure fault): …and with the pump stopped, above this. Higher,
/// so the relief valve (L-03) can release expanding water without a fault
/// (D-088).
pub const OVER_PRESSURE_PUMP_STOPPED: Bar = Bar::new(11.6);
/// L-02 (over-pressure fault): …continuously for this long.
pub const OVER_PRESSURE_HOLD: Millis = Millis::from_millis(200);

/// L-05: steam pressure target, before the owner sets one…
pub const STEAM_TARGET_DEFAULT: Bar = Bar::new(2.0);
/// L-05 (steam pressure target): …the lowest that can be set…
pub const STEAM_TARGET_MIN: Bar = Bar::new(1.0);
/// L-05 (steam pressure target): …and the highest.
pub const STEAM_TARGET_MAX: Bar = Bar::new(2.5);

/// L-06: boiler temperature cap (steam). The supervisor's gate keeps the
/// heater off at or above it (D-083 safety supervisor rules). A clamp, not a fault.
pub const BOILER_TEMPERATURE_CAP: Celsius = Celsius::new(155.0);

/// L-07: over-temperature fault (F01): boiler TC above this (D-063 over-temperature on the boiler TC).
pub const OVER_TEMPERATURE: Celsius = Celsius::new(165.0);

/// L-09: TC implausible (F02): the boiler must follow the heat. Judged over
/// this window…
pub const HEATING_CHECK_WINDOW: Millis = Millis::from_millis(30_000);
/// L-09 (TC implausible): …when the heater was on at least this share of it…
pub const HEATING_CHECK_MIN_DUTY: f32 = 0.5;
/// L-09 (TC implausible): …and at least this rise is predicted: a fault if…
pub const HEATING_CHECK_MIN_PREDICTED: CelsiusDelta = CelsiusDelta::new(5.0);
/// L-09 (TC implausible): …the reading rose less than this share of it…
pub const HEATING_CHECK_MIN_SHARE: f32 = 0.5;
/// L-09 (TC implausible): …or didn't change at all for this long.
pub const TC_FROZEN_WINDOW: Millis = Millis::from_millis(20_000);
/// L-09 (TC implausible), not judged while steam explains it (D-101): the
/// boiler TC makes at least this much steam…
pub const STEAM_EXPLAINS_MIN: Bar = Bar::new(0.5);
/// L-09 (TC implausible): …and the pressure is within this of it.
pub const STEAM_EXPLAINS_MARGIN: BarDelta = BarDelta::new(1.0);

/// L-11: stuck SSR (F04): with the SSR commanded off, a boiler rise above
/// this… Provisional: the simulated boiler coasts up by ≈ 6 °C on leftover
/// element heat and by ≈ 23 °C in 20 s with the SSR stuck on. Re-derive from
/// the largest healthy coast in the P3.2 logs.
pub const STUCK_SSR_RISE: CelsiusDelta = CelsiusDelta::new(10.0);
/// L-11 (stuck SSR): …within this window.
pub const STUCK_SSR_WINDOW: Millis = Millis::from_millis(20_000);

/// L-13: dry run (F07): more than this pumped while filling, past what was
/// missing (D-103), or in a shot with a puck…
pub const DRY_RUN_VOLUME: Millilitres = Millilitres::new(40.0);
/// L-13 (dry run): …the shot without the pressure reaching this.
pub const DRY_RUN_PRESSURE: Bar = Bar::new(0.3);

/// L-14: pump stall (F08): commanded at or above this speed…
pub const STALL_MIN_COMMAND: Rpm = Rpm::new(300.0);
/// L-14 (pump stall): …with no tacho edge for this long.
pub const STALL_NO_EDGE: Millis = Millis::from_millis(1_000);

/// L-15: shot, flush and hot-water timeout. The state machine stops the water
/// this long after the brew rocker started it.
pub const WATER_TIMEOUT: Millis = Millis::from_millis(120_000);

/// L-17: trapped water or air: a pressure more than this above what steam
/// makes at the boiler's temperature (D-088).
pub const TRAPPED_WATER_MARGIN: BarDelta = BarDelta::new(1.0);

/// L-19: auto-off. This long idle in an active state goes to Standby.
pub const AUTO_OFF: Millis = Millis::from_millis(45 * 60 * 1_000);

/// L-20: solenoid release delay after the pump stops. In a fault the pump
/// stops at once and the solenoid releases after this (D-083 safety supervisor rules).
pub const SOLENOID_RELEASE_DELAY: Millis = Millis::from_millis(2_000);

/// L-24: pump speed command cap (D-082 pump speed cap): every command is clipped to this.
/// Derivation and how to re-derive it: `docs/machine/control-design.md`.
pub const PUMP_SPEED_CAP: Rpm = Rpm::new(2_800.0);

/// L-25: pressure reading invalid (F11 pressure sensor fault) continuously for this long (D-083 safety supervisor rules).
pub const PRESSURE_INVALID_HOLD: Millis = Millis::from_millis(100);

/// L-26: a flush ends after this much water, counted from the brew rocker,
/// the shot it may have started as included (D-089 flushing).
pub const FLUSH_VOLUME: Millilitres = Millilitres::new(100.0);

/// §5.1 invariant 6 (D-083 safety supervisor rules): after the brew rocker goes off → on, it must
/// stay on this long, with no fault condition present, to clear a fault.
/// Not an `L-##`: it is part of the invariant's text.
pub const CLEAR_HOLD: Millis = Millis::from_millis(3_000);

/// Lowest believable boiler reading. Below 0 °C a type-K reading in a kitchen
/// is a wiring or cold-junction fault: SelfTest fails on it (F09), and L-11
/// (stuck SSR) never measures a rise from it. Not an `L-##`: a plausibility
/// bound, re-derived if the TC or the amplifier changes.
pub const PLAUSIBLE_BOILER_MIN: Celsius = Celsius::new(0.0);
