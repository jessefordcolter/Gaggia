//! The pressure steam has at a temperature, from a table.
//!
//! The exact equation needs `exp` and `pow`; the table needs neither and is
//! within 0.011 bar of it up to L-07 (over-temperature fault), far below the
//! sensor's error. Values: the
//! Wagner–Pruss equation in `crates/model` less one standard atmosphere.
//! `tools/sim` tests the two against each other.

use units::{Bar, Celsius};

/// (°C, bar gauge) every 5 °C, from where steam starts to push out to past
/// L-07 (over-temperature fault).
const TABLE: [(f32, f32); 15] = [
    (100.0, 0.001),
    (105.0, 0.196),
    (110.0, 0.421),
    (115.0, 0.679),
    (120.0, 0.973),
    (125.0, 1.309),
    (130.0, 1.690),
    (135.0, 2.119),
    (140.0, 2.602),
    (145.0, 3.144),
    (150.0, 3.748),
    (155.0, 4.422),
    (160.0, 5.169),
    (165.0, 5.996),
    (170.0, 6.909),
];

/// Gauge pressure of steam over water at `t`, between the table's points.
/// Below 100 °C there is no steam pressure to speak of: 0. Above the table,
/// its last value. `t` must be finite.
pub fn saturation_pressure(t: Celsius) -> Bar {
    let t = t.get();
    let mut below = (100.0, 0.0);
    for point in TABLE {
        if t < point.0 {
            let span = point.0 - below.0;
            if span <= 0.0 {
                return Bar::new(below.1); // Below the first point.
            }
            let part = (t - below.0) / span;
            return Bar::new(below.1 + (point.1 - below.1) * part);
        }
        below = point;
    }
    Bar::new(below.1)
}
