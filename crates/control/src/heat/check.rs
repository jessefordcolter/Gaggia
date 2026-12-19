//! Heating check, L-09 (TC implausible): does the boiler TC follow the heat?
//!
//! Catches a TC that came loose, one that is stuck on a value, and a heater
//! that doesn't heat (blown fuse, tripped cutout, open element): all three
//! leave the reading behind what the heat must have done.
//!
//! # Model
//!
//! The energy balance ([`BoilerEnergy`]) predicts the rise:
//!
//! `rise = (heat in − losses − heating the pumped water) ÷ heat capacity`
//!
//! Two windows of whole seconds are judged once per second. Both need a
//! heater that was on at least half of the window and a prediction of at
//! least 5 °C, so holding a temperature, a flush or a shot is never judged:
//!
//! - **Too slow:** over 30 s the reading rose less than half the prediction.
//! - **Frozen:** over 20 s the reading didn't move at all.
//!
//! # Steam (D-101)
//!
//! Steam that leaves takes heat the balance can't see, because the knob isn't
//! sensed. While steam explains the readings ([`steam_explains`]) nothing is
//! judged, and the windows start over afterwards. In a window that is not yet
//! full the missing seconds count as heater off.
//!
//! # Filling (D-104)
//!
//! The same while the boiler is being filled (P1.12). The cold water is in the
//! prediction, but the thermocouple lags behind it: after a large refill the
//! reading still falls while the heater already runs. The heater is off while
//! filling, so nothing goes unchecked.

use units::{Bar, Celsius, Instant, MlPerSec};

use crate::heat::BoilerEnergy;
use crate::limits::{
    HEATING_CHECK_MIN_DUTY, HEATING_CHECK_MIN_PREDICTED, HEATING_CHECK_MIN_SHARE,
    HEATING_CHECK_WINDOW, STEAM_EXPLAINS_MARGIN, STEAM_EXPLAINS_MIN, TC_FROZEN_WINDOW,
};
use crate::steam::saturation_pressure;
use crate::temperature::WATER_HEAT_PER_ML_K;

/// Length of one slot. The windows are kept as sums per second instead of
/// every reading, which saves RAM.
const SLOT_MS: u64 = 1_000;

const RATE_SLOTS: usize = (HEATING_CHECK_WINDOW.as_millis() / SLOT_MS) as usize;
const FROZEN_SLOTS: usize = (TC_FROZEN_WINDOW.as_millis() / SLOT_MS) as usize;

/// What the check reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Inputs {
    /// Boiler TC; `None` when invalid.
    pub boiler_tc: Option<Celsius>,
    /// The heater has been on since the previous step.
    pub heated: bool,
    /// Water pumped into the boiler now…
    pub flow: MlPerSec,
    /// …and its temperature.
    pub inlet: Celsius,
    /// [`steam_explains`] a missing rise, or the boiler is being filled.
    pub excused: bool,
}

/// One slot.
#[derive(Debug, Clone, Copy)]
struct Slot {
    began: Instant,
    /// Reading at the start, °C.
    start: f32,
    /// Lowest and highest reading, °C.
    low: f32,
    high: f32,
    /// Time with the heater on, s.
    heated: f32,
    /// Predicted rise, °C.
    predicted: f32,
}

impl Slot {
    const fn new(began: Instant, t: f32) -> Self {
        Self {
            began,
            start: t,
            low: t,
            high: t,
            heated: 0.0,
            predicted: 0.0,
        }
    }
}

/// Sums over a window.
struct Window {
    /// Reading at the start, °C.
    start: f32,
    low: f32,
    high: f32,
    heated: f32,
    predicted: f32,
    slots: usize,
}

/// The heating check. Step it every control step.
#[derive(Debug, Clone)]
pub(super) struct HeatingCheck {
    /// Finished slots, newest first.
    slots: [Option<Slot>; RATE_SLOTS],
    current: Option<Slot>,
    last: Option<Instant>,
    /// The latest judgement.
    implausible: bool,
}

impl HeatingCheck {
    pub(super) const fn new() -> Self {
        Self {
            slots: [None; RATE_SLOTS],
            current: None,
            last: None,
            implausible: false,
        }
    }

    /// One control step. True while the reading doesn't follow the heat.
    pub(super) fn step(&mut self, now: Instant, p: &BoilerEnergy, i: &Inputs) -> bool {
        let dt_s = self.last.map_or(0.0, |last| (now - last).as_secs_f32());
        let reading = i.boiler_tc.map(Celsius::get).filter(|t| t.is_finite());
        // An invalid reading is L-10's (boiler TC open).
        let Some(t) = reading.filter(|_| !i.excused) else {
            *self = Self::new();
            self.last = Some(now);
            return false;
        };
        self.last = Some(now);

        let slot = self.current.get_or_insert(Slot::new(now, t));
        let water = i.flow.get() * WATER_HEAT_PER_ML_K * (t - i.inlet.get());
        slot.low = slot.low.min(t);
        slot.high = slot.high.max(t);
        slot.heated += if i.heated { dt_s } else { 0.0 };
        slot.predicted += (p.net_power(i.heated, t) - water) / p.heat_capacity.get() * dt_s;

        if (now - slot.began).as_millis() >= SLOT_MS {
            let finished = *slot;
            // The next one starts where this one ends, so no time is lost.
            self.current = Some(Slot::new(now, t));
            self.slots.rotate_right(1);
            if let Some(newest) = self.slots.first_mut() {
                *newest = Some(finished);
            }
            self.implausible = self.too_slow(t) || self.frozen();
        }
        self.implausible
    }

    fn too_slow(&self, t: f32) -> bool {
        self.window(RATE_SLOTS).is_some_and(|w| {
            w.judged(RATE_SLOTS) && t - w.start < HEATING_CHECK_MIN_SHARE * w.predicted
        })
    }

    fn frozen(&self) -> bool {
        self.window(FROZEN_SLOTS)
            .is_some_and(|w| w.slots == FROZEN_SLOTS && w.judged(FROZEN_SLOTS) && w.high <= w.low)
    }

    /// The newest `n` slots together.
    fn window(&self, n: usize) -> Option<Window> {
        self.slots
            .iter()
            .take(n)
            .flatten()
            .fold(None, |sum: Option<Window>, s| {
                let w = sum.unwrap_or(Window {
                    start: s.start,
                    low: s.low,
                    high: s.high,
                    heated: 0.0,
                    predicted: 0.0,
                    slots: 0,
                });
                Some(Window {
                    // The last one seen is the oldest.
                    start: s.start,
                    low: w.low.min(s.low),
                    high: w.high.max(s.high),
                    heated: w.heated + s.heated,
                    predicted: w.predicted + s.predicted,
                    slots: w.slots + 1,
                })
            })
    }
}

impl Window {
    /// Whether the boiler should clearly have warmed up in `n` seconds.
    fn judged(&self, n: usize) -> bool {
        self.heated >= HEATING_CHECK_MIN_DUTY * n as f32
            && self.predicted >= HEATING_CHECK_MIN_PREDICTED.get()
    }
}

/// L-09's exception (D-101): there is real steam, and pressure and
/// temperature agree on it. A loose or stuck TC breaks the agreement; a full
/// boiler's pressure is far above steam pressure.
pub(super) fn steam_explains(boiler_tc: Option<Celsius>, pressure: Option<Bar>) -> bool {
    let (Some(t), Some(p)) = (boiler_tc, pressure) else {
        return false;
    };
    let steam = saturation_pressure(t);
    // A NaN compares false: not explained.
    steam >= STEAM_EXPLAINS_MIN
        && p >= steam - STEAM_EXPLAINS_MARGIN
        && p <= steam + STEAM_EXPLAINS_MARGIN
}

#[cfg(test)]
mod tests {
    use units::{JoulesPerKelvin, Watts, WattsPerKelvin};

    use super::*;

    /// 1 °C/s with the heater on.
    const PLANT: BoilerEnergy = BoilerEnergy {
        heater_power: Watts::new(1_000.0),
        heat_capacity: JoulesPerKelvin::new(1_000.0),
        loss: WattsPerKelvin::new(0.0),
        room: Celsius::new(20.0),
    };
    const PERIOD_MS: u64 = 250;

    /// Runs `seconds` with the reading and heater given per step; returns
    /// when the check first trips, in ms.
    fn trips(p: &BoilerEnergy, seconds: u64, input: impl Fn(u64) -> Inputs) -> Option<u64> {
        let mut check = HeatingCheck::new();
        (0..=seconds * 1_000 / PERIOD_MS)
            .map(|n| n * PERIOD_MS)
            .find(|&ms| check.step(Instant::from_millis(ms), p, &input(ms)))
    }

    /// Heater always on, no water.
    fn reading(t: f32) -> Inputs {
        Inputs {
            boiler_tc: Some(Celsius::new(t)),
            heated: true,
            flow: MlPerSec::new(0.0),
            inlet: Celsius::new(20.0),
            excused: false,
        }
    }

    fn seconds(ms: u64) -> f32 {
        ms as f32 / 1_000.0
    }

    #[test]
    fn a_reading_that_follows_the_heat_is_plausible() {
        for share in [1.0, 0.55] {
            let t = trips(&PLANT, 120, |ms| reading(20.0 + share * seconds(ms)));
            assert_eq!(t, None, "{share}");
        }
    }

    #[test]
    fn a_rise_under_half_the_prediction_trips_after_15_s_of_heat() {
        let t = trips(&PLANT, 120, |ms| reading(20.0 + 0.45 * seconds(ms)));
        assert_eq!(t, Some(15_000));
    }

    #[test]
    fn a_fault_after_a_healthy_rise_trips_within_the_window() {
        // Follows for 60 s, then falls behind: at most half of 30 s is left.
        let t = trips(&PLANT, 120, |ms| reading(20.0 + seconds(ms).min(60.0)));
        let t = t.expect("trips");
        assert!((75_000..=77_000).contains(&t), "{t}");
    }

    #[test]
    fn less_than_half_heat_is_not_judged() {
        // On for 1 s in 3, or in 4 of 7: 57 %.
        let duty = |on: u64, of: u64| {
            trips(&PLANT, 120, move |ms| Inputs {
                heated: (ms / 1_000) % of < on,
                ..reading(20.0)
            })
        };
        assert_eq!(duty(1, 3), None);
        assert!(duty(4, 7).is_some());
    }

    #[test]
    fn a_frozen_reading_trips_before_the_slow_rise_check_has_its_15_s() {
        // 55 % heat: 11 s in 20 s, 15 s only after 27 s.
        let half = |t: fn(u64) -> f32| {
            trips(&PLANT, 25, move |ms| Inputs {
                heated: ms % 5_000 < 2_750,
                ..reading(t(ms))
            })
        };
        assert_eq!(half(|_| 93.0), Some(20_000));
        // One step of the amplifier is enough to count as alive.
        assert_eq!(half(|ms| if ms < 10_000 { 93.0 } else { 93.25 }), None);
    }

    #[test]
    fn nothing_is_judged_while_losses_or_pumped_water_take_the_heat() {
        // 73 °C above the room at 13 W/°C: 51 W left, 1.5 °C in 30 s.
        let lossy = BoilerEnergy {
            loss: WattsPerKelvin::new(13.0),
            ..PLANT
        };
        assert_eq!(trips(&lossy, 120, |_| reading(93.0)), None);
        // 3 mL/s × 4.18 × 73 °C = 915 W of 1000 W.
        let flushing = |_| Inputs {
            flow: MlPerSec::new(3.0),
            ..reading(93.0)
        };
        assert_eq!(trips(&PLANT, 120, flushing), None);
        assert!(trips(&PLANT, 120, |_| reading(93.0)).is_some());
        // Water as warm as the boiler takes nothing.
        let warm_inlet = |_| Inputs {
            inlet: Celsius::new(93.0),
            ..flushing(0)
        };
        assert!(trips(&PLANT, 120, warm_inlet).is_some());
    }

    #[test]
    fn an_excused_or_invalid_reading_starts_the_windows_over() {
        let nan = Some(Celsius::new(f32::NAN));
        for gap in [
            Inputs {
                excused: true,
                ..reading(93.0)
            },
            Inputs {
                boiler_tc: None,
                ..reading(93.0)
            },
            Inputs {
                boiler_tc: nan,
                ..reading(93.0)
            },
        ] {
            let t = trips(
                &PLANT,
                120,
                |ms| if ms <= 14_000 { gap } else { reading(93.0) },
            );
            // 15 s of heat from 14 s on; the first second starts a step later.
            assert_eq!(t, Some(29_250), "{gap:?}");
        }
    }

    #[test]
    fn it_stops_tripping_once_the_heater_is_off() {
        // So a cleared cause lets the rocker clear the fault.
        let mut check = HeatingCheck::new();
        let mut tripped = [false; 60];
        for (s, out) in (0..).zip(&mut tripped) {
            let i = Inputs {
                heated: s <= 20,
                ..reading(20.0)
            };
            *out = check.step(Instant::from_millis(s * 1_000), &PLANT, &i);
        }
        assert!(tripped[20]);
        assert!(!tripped[59]);
    }

    #[test]
    fn steam_explains_only_matching_pressure_and_temperature() {
        // 2.0 bar at 133.7 °C; 0.43 bar at 110 °C.
        for (t, p, explained) in [
            (133.7, 2.0, true),
            (133.7, 1.1, true),
            (133.7, 2.9, true),
            (133.7, 0.9, false),
            (133.7, 3.1, false),
            (110.0, 0.4, false),
            (113.0, 0.6, true),
            (f32::NAN, 2.0, false),
            (133.7, f32::NAN, false),
        ] {
            let got = steam_explains(Some(Celsius::new(t)), Some(Bar::new(p)));
            assert_eq!(got, explained, "{t} °C, {p} bar");
        }
        assert!(!steam_explains(None, Some(Bar::new(2.0))));
        assert!(!steam_explains(Some(Celsius::new(133.7)), None));
    }
}
