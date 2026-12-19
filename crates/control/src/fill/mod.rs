//! Is the boiler full (P1.12, D-085 boiler fill management, D-103 ready means
//! full)?
//!
//! # Model
//!
//! With the solenoid closed the boiler is sealed. Water doesn't compress, so
//! pumping into a full boiler raises the pressure at once; room left by steam
//! or a leak has to be filled first. So a pressure clearly above what steam
//! makes ([`saturation_pressure`]) proves a full boiler.
//!
//! The reverse isn't true: after a shot the pressure is gone and the boiler is
//! still full. So [`FillTracker`] remembers, and forgets only where water may
//! have left: in the steam states, in hot water, and whenever the machine was
//! off or in a fault.
//!
//! It only judges. The state machine decides when to fill (in Adjusting), and
//! [`crate::pour`] runs the pump and watches for an empty tank.

use proto::MachineState;
use units::{Bar, BarDelta, Celsius, Instant, Millilitres, Millis, MlPerSec};

use crate::flow::Volume;
use crate::steam::saturation_pressure;

#[cfg(test)]
mod tests;

/// Full: this far above steam pressure. Starting value approved by the owner
/// 2026-12-18; tuned in P5.16, clearly above the sensor's noise and zero
/// error.
const FULL_ABOVE_STEAM: BarDelta = BarDelta::new(1.0);

/// A boiler that was full may have lost water below this. Starting value
/// approved by the owner 2026-12-18, tuned in P5.16: lower than
/// [`FULL_ABOVE_STEAM`], so a top-up isn't followed by the next one.
const TOP_UP_BELOW: Bar = Bar::new(0.5);

/// …and only this long after water last moved, because every shot ends without
/// pressure. Starting value approved by the owner 2026-12-18, tuned in P5.16
/// from the measured leak.
const TOP_UP_AFTER: Millis = Millis::from_millis(10 * 60_000);

/// How full the boiler is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fill {
    /// Full.
    Full,
    /// Was full and may have leaked a little.
    TopUp,
    /// Not known to be full.
    Unknown,
}

/// What the tracker reads in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// [`crate::machine::Machine::state`].
    pub state: MachineState,
    /// [`crate::machine::Machine::filling`].
    pub filling: bool,
    /// Boiler TC; `None` when invalid.
    pub boiler_tc: Option<Celsius>,
    /// Boiler-side pressure; `None` when invalid.
    pub pressure: Option<Bar>,
    /// Water going into the boiler now ([`crate::flow::estimate`]).
    pub flow: MlPerSec,
}

/// What the top-ups since power-on add up to: mL ÷ hours is the leak rate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leak {
    /// Pumped in top-ups.
    pub topped_up: Millilitres,
    /// Time waiting at brew temperature, where a leak causes a top-up.
    pub waited: Millis,
}

/// Remembers whether the boiler is full. Step it every control step.
#[derive(Debug, Clone)]
pub struct FillTracker {
    fill: Fill,
    /// When water last moved.
    moved: Instant,
    last: Instant,
    topped_up: Volume,
    waited: Millis,
}

impl FillTracker {
    /// Power-on: not known to be full.
    pub const fn new(now: Instant) -> Self {
        Self {
            fill: Fill::Unknown,
            moved: now,
            last: now,
            topped_up: Volume::new(now),
            waited: Millis::from_millis(0),
        }
    }

    /// One control step.
    pub fn step(&mut self, now: Instant, i: &Inputs) -> Fill {
        use MachineState::{
            Adjusting, AtBrewTemp, Brewing, Fault, Flushing, HotWater, SelfTest, Standby,
            SteamHeat, Steaming,
        };
        if i.state == AtBrewTemp {
            self.waited = self.waited + (now - self.last);
        }
        self.last = now;
        let topping_up = i.filling && self.fill == Fill::TopUp;
        let flow = if topping_up {
            i.flow
        } else {
            MlPerSec::new(0.0)
        };
        self.topped_up.add(now, flow);
        if i.filling || matches!(i.state, Brewing | Flushing | HotWater) {
            self.moved = now;
        }

        self.fill = match i.state {
            SelfTest | Standby | Fault | SteamHeat | Steaming | HotWater => Fill::Unknown,
            Adjusting | AtBrewTemp | Brewing | Flushing => match (i.boiler_tc, i.pressure) {
                (Some(t), Some(p)) if p >= full_at(t) => Fill::Full,
                (_, Some(p))
                    if self.fill == Fill::Full
                        && p < TOP_UP_BELOW
                        && now - self.moved >= TOP_UP_AFTER =>
                {
                    Fill::TopUp
                }
                // An unusable reading changes nothing.
                _ => self.fill,
            },
        };
        self.fill
    }

    /// The top-ups so far.
    pub const fn leak(&self) -> Leak {
        Leak {
            topped_up: self.topped_up.pumped(),
            waited: self.waited,
        }
    }
}

/// The pressure that proves a full boiler at `t`. Below 100 °C the steam table
/// gives 0 bar.
fn full_at(t: Celsius) -> Bar {
    saturation_pressure(t) + FULL_ABOVE_STEAM
}
