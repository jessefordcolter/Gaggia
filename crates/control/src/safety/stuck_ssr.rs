//! L-11 (stuck SSR): does the boiler heat while the heater is commanded off?

use units::{Celsius, Instant};

use crate::limits::{STUCK_SSR_RISE, STUCK_SSR_WINDOW};

/// Length of one slot: the window is kept as the lowest reading of each
/// second instead of every reading. Shorter slots cost RAM; longer ones make
/// the window less exact.
const SLOT_MS: u64 = 1_000;

/// The slots L-11's window spans, plus the one being filled. So the rise is
/// measured over 20 to 21 s: never less than L-11 asks.
const SLOTS: usize = (STUCK_SSR_WINDOW.as_millis() / SLOT_MS) as usize + 1;

/// The lowest boiler reading in one slot of heater-off time.
#[derive(Debug, Clone, Copy)]
struct Low {
    /// Slot number since boot, which also tells an old entry from a new one.
    slot: u64,
    reading: Celsius,
}

/// The lowest readings of the last L-11 window, in a ring.
#[derive(Debug, Clone)]
pub(super) struct HeaterOffRise {
    lows: [Option<Low>; SLOTS],
}

impl HeaterOffRise {
    pub(super) const fn new() -> Self {
        Self {
            lows: [None; SLOTS],
        }
    }

    /// The heater was commanded on: a rise is expected, so start over.
    pub(super) fn reset(&mut self) {
        *self = Self::new();
    }

    /// Takes one reading with the heater commanded off. True while the
    /// reading is more than L-11's rise above the lowest one in the window.
    pub(super) fn step(&mut self, now: Instant, reading: Celsius) -> bool {
        let slot = now.as_millis() / SLOT_MS;
        let place = (slot % SLOTS as u64) as usize;
        if let Some(entry) = self.lows.get_mut(place) {
            match entry {
                Some(low) if low.slot == slot && low.reading <= reading => {}
                _ => *entry = Some(Low { slot, reading }),
            }
        }
        self.lows
            .iter()
            .flatten()
            .filter(|low| slot - low.slot.min(slot) < SLOTS as u64)
            .any(|low| reading - low.reading > STUCK_SSR_RISE)
    }
}
