//! Status LED patterns (D-076 three red status LEDs, §3.6). Three red LEDs behind the power, brew
//! and steam rocker windows, each on or off. The patterns are the table in §3.6
//! (D-090 LED meanings). Timing values are not §5.2 limits: they only have to
//! be readable.

use proto::FaultCode;
use units::{Instant, Millis};

use super::{Inputs, State, StateMachine};
use crate::temperature::BrewTemp;

/// Slow blink (standby, too hot to brew, open the steam knob): on this long,
/// then off this long.
const SLOW_HALF_PERIOD: Millis = Millis::from_millis(1_000);
/// Fault count: each blink is on this long, then off this long.
const COUNT_HALF_PERIOD: Millis = Millis::from_millis(300);
/// Fault count: dark this long after the last blink, then repeat.
const COUNT_PAUSE: Millis = Millis::from_millis(2_000);
/// F04 stuck SSR: fast continuous blink, on this long, off this long.
const ALARM_HALF_PERIOD: Millis = Millis::from_millis(100);

/// The three status LEDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leds {
    /// Power rocker window.
    pub power: bool,
    /// Brew rocker window.
    pub brew: bool,
    /// Steam rocker window.
    pub steam: bool,
}

impl Leds {
    const fn all(on: bool) -> Self {
        Self {
            power: on,
            brew: on,
            steam: on,
        }
    }
}

/// Whether a square wave with this half period is in its on half, `t`
/// after it started on.
fn square(t: Millis, half: Millis) -> bool {
    // `half` is a non-zero constant, so the division cannot fail.
    (t.as_millis() / half.as_millis()).is_multiple_of(2)
}

/// The fault number as a blink count: `count` blinks, then a pause.
fn count(t: Millis, fault: FaultCode) -> bool {
    let blinks = u64::from(fault as u8);
    let blink = COUNT_HALF_PERIOD.as_millis() * 2;
    let period = blinks * blink + COUNT_PAUSE.as_millis();
    let phase = t.as_millis() % period;
    phase < blinks * blink && square(Millis::from_millis(phase), COUNT_HALF_PERIOD)
}

impl StateMachine {
    /// The LEDs at `now`. `shown_fault` is the supervisor's
    /// [`shown_fault`](crate::safety::Supervisor::shown_fault), so a fault
    /// shows from the step it latches, one step before this state machine
    /// enters Fault. The pattern is timed from entry into Fault (that one
    /// step shows its first instant, LEDs on).
    pub fn leds(&self, now: Instant, inputs: &Inputs, shown_fault: Option<FaultCode>) -> Leds {
        let t = if self.state == State::Fault {
            now - self.entered
        } else {
            Millis::from_millis(0)
        };
        match shown_fault {
            Some(FaultCode::StuckSsr) => return Leds::all(square(t, ALARM_HALF_PERIOD)),
            Some(fault) => return Leds::all(count(t, fault)),
            None => {}
        }
        let in_band = inputs.brew_temp == BrewTemp::InBand;
        let slow_blink = square(now - self.entered, SLOW_HALF_PERIOD);
        match self.state {
            State::Standby => Leds {
                power: slow_blink,
                brew: false,
                steam: false,
            },
            // Faulted with nothing to show cannot happen (the supervisor
            // latched something); steady on stands out if it ever does.
            State::Fault => Leds::all(true),
            State::AtBrewTemp => Leds {
                power: true,
                brew: true,
                steam: false,
            },
            State::Brewing { .. } | State::Flushing { .. } => Leds {
                power: true,
                brew: in_band,
                steam: false,
            },
            State::Adjusting(_) => Leds {
                power: true,
                brew: inputs.brew_temp == BrewTemp::Above && slow_blink,
                steam: false,
            },
            State::SteamHeat => Leds {
                power: true,
                brew: false,
                steam: inputs.trapped_water && slow_blink,
            },
            State::Steaming | State::HotWater { .. } => Leds {
                power: true,
                brew: false,
                steam: inputs.steam_ready,
            },
            State::SelfTest => Leds {
                power: true,
                brew: false,
                steam: false,
            },
        }
    }
}
