//! Stand-ins for what doesn't exist yet or hasn't been measured (see the
//! crate docs): the profile engine (P1.7) and every hydraulic value.

use control::water::Ceilings;
use model::hydraulics::{Params, Puck};
use units::{Bar, BarDelta, Millilitres, Millis, MlPerSec};

/// Flat 9 bar, filling at 3 mL/s: the top flow of the brewing envelope
/// (D-082 pump speed cap). Replaced by P1.7 (profile engine).
pub const FLAT_9_BAR: Ceilings = Ceilings {
    pressure: Bar::new(9.0),
    flow: MlPerSec::new(3.0),
};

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
};

/// A puck **for exercising the chain only**: at 9 bar about 1.5 mL/s at
/// first and 3 mL/s when spent, the range of ordinary shots.
pub const PLACEHOLDER_PUCK: Puck = Puck {
    fill: Millilitres::new(20.0),
    fresh_resistance: 6.0,
    spent_resistance: 3.0,
    erosion: Millilitres::new(20.0),
};
