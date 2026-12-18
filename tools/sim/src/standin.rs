//! Stand-ins for what hasn't been measured (see the crate docs): every
//! hydraulic value.

use model::hydraulics::{Params, Puck};
use units::{Bar, BarDelta, Millilitres, Millis};

/// Hydraulic parameters **for exercising the chain only**. The comment on
/// each says what is known; the rest is a guess that P4 replaces.
pub const PLACEHOLDER_HYDRAULICS: Params = Params {
    // Guess: a small BLDC motor. P4.10 measures it.
    pump_lag: Millis::from_millis(100),
    // Middle of the order specification, 1 to 5 psi (V-25).
    check_valve_opens: BarDelta::new(0.2),
    // L-03 (relief valve).
    relief_opens: Bar::new(11.0),
    // Guess: passes the 7.4 mL/s of V-21 below L-04 (12 bar).
    relief_flow_per_bar: 10.0,
    // Guess: the hose and some trapped air. Sets how fast pressure moves.
    compliance_ml_per_bar: 0.1,
    // Published figure, not measured (V-26).
    boiler_volume: Millilitres::new(100.0),
    // Guess: small against any puck.
    group_resistance: 0.05,
    // Guess: empties the pressure of a full boiler in a second or so.
    knob_resistance: 0.5,
    // Guess: 18 g (D-091, one 200 mL pitcher) in 45 s (P6 go/no-go) at 2 bar.
    steam_per_bar: 0.2,
};

/// A puck **for exercising the chain only**: at 9 bar about 1.5 mL/s at
/// first and 3 mL/s when spent, the range of ordinary shots.
pub const PLACEHOLDER_PUCK: Puck = Puck {
    fill: Millilitres::new(20.0),
    fresh_resistance: 6.0,
    spent_resistance: 3.0,
    erosion: Millilitres::new(20.0),
};
