//! Flow and pumped volume (P1.9, D-034 flow from the tacho with a slip
//! table): the one place that measures water going into the boiler.
//!
//! # Model
//!
//! [`PumpModel`]: a gear pump's flow rises with its speed and falls with the
//! pressure it works against (slip). Speed comes from the tacho, pressure
//! from the boiler-side sensor. The flow is what enters the **boiler**; less
//! of it reaches the cup, because the puck keeps some.
//!
//! The runner estimates the flow once per control step and hands it to
//! everything that needs it: the heat feed-forward, the steam-used estimate
//! and the profile's volume.

use units::{Bar, Instant, Millilitres, MlPerSec, Rpm};

use crate::water::PumpModel;

/// Water going into the boiler now. 0 without a usable speed and pressure:
/// an unknown flow must neither add heat nor volume.
pub fn estimate(pump: &PumpModel, speed: Option<Rpm>, pressure: Option<Bar>) -> MlPerSec {
    match (
        speed.filter(|n| n.get().is_finite()),
        pressure.filter(|p| p.get().is_finite()),
    ) {
        (Some(speed), Some(pressure)) => pump.flow(speed, pressure),
        _ => MlPerSec::new(0.0),
    }
}

/// Adds flow up to a volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volume {
    pumped: Millilitres,
    last: Instant,
}

impl Volume {
    /// Nothing pumped yet at `now`.
    pub const fn new(now: Instant) -> Self {
        Self {
            pumped: Millilitres::new(0.0),
            last: now,
        }
    }

    /// Counts `flow` for the time since the previous call; returns the total.
    pub fn add(&mut self, now: Instant, flow: MlPerSec) -> Millilitres {
        self.pumped = self.pumped + flow * (now - self.last);
        self.last = now;
        self.pumped
    }

    /// The total.
    pub const fn pumped(&self) -> Millilitres {
        self.pumped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1 rpm moves 1 mL/s; 2 mL/s slip per bar.
    const PUMP: PumpModel = PumpModel {
        ml_per_rev: 60.0,
        offset: MlPerSec::new(0.0),
        slip_per_bar: 2.0,
    };

    fn at(ms: u64) -> Instant {
        Instant::from_millis(ms)
    }

    #[test]
    fn flow_comes_from_speed_and_pressure() {
        let flow = estimate(&PUMP, Some(Rpm::new(21.0)), Some(Bar::new(9.0)));
        assert_eq!(flow, MlPerSec::new(3.0));
    }

    #[test]
    fn an_unusable_speed_or_pressure_counts_as_no_flow() {
        let (speed, pressure) = (Some(21.0), Some(9.0));
        for bad in [None, Some(f32::NAN), Some(f32::INFINITY)] {
            for (n, p) in [(bad, pressure), (speed, bad)] {
                let flow = estimate(&PUMP, n.map(Rpm::new), p.map(Bar::new));
                assert_eq!(flow, MlPerSec::new(0.0), "{n:?} {p:?}");
            }
        }
    }

    #[test]
    fn volume_is_flow_times_the_time_since_the_last_step() {
        let mut volume = Volume::new(at(1_000));
        assert_eq!(volume.add(at(1_000), MlPerSec::new(5.0)).get(), 0.0);
        assert_eq!(volume.add(at(1_500), MlPerSec::new(5.0)).get(), 2.5);
        assert_eq!(volume.add(at(2_500), MlPerSec::new(0.0)).get(), 2.5);
        assert_eq!(volume.add(at(3_500), MlPerSec::new(2.0)).get(), 4.5);
        assert_eq!(volume.pumped().get(), 4.5);
    }
}
