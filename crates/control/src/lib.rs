//! Machine control logic (`ROADMAP.md` §3.7, §4.1).
//!
//! Hardware-free and `no_std`: only `firmware/*` imports a chip HAL. Time is
//! an input (`now`), never read here, so every function is deterministic and
//! runs the same in tests, in `tools/sim` and on the Blackpill.
//!
//! - [`fill`]: whether the boiler is full (P1.12), and the leak rate.
//! - [`flow`]: flow and pumped volume from the pump (P1.9).
//! - [`heat`]: picks the heat for every state: brew temperature or steam.
//! - [`limits`]: the §5.2 limits this crate enforces, each citing its `L-##`.
//! - [`safety`]: the safety supervisor (P1.3): fault latching and the output
//!   gate that enforces invariants 1–6 (§5.1).
//! - [`machine`]: one control step of the state machine and the supervisor
//!   together; what the firmware and the simulator call.
//! - [`pour`]: every shot, flush and hot-water draw: profile engine, pumped
//!   volume and pressure / flow controller together, and the shot record.
//! - [`profile`]: the profile engine (P1.7): which pressure and flow ceilings
//!   apply now, when a shot is done, and whether there is a puck.
//! - [`state`]: the machine state machine (P1.4, §3.6, D-086 state machine refinements): supplies the
//!   supervisor's permits, stops water (L-15 water timeout), auto-off (L-19), the status
//!   LEDs (D-076 three red status LEDs) and the self-test (F09 self-test failure).
//! - [`steam`]: the steam controller (P1.8): heating, steam readiness, trapped
//!   water (L-17) and the steam used.
//! - [`temperature`]: the temperature controller (P1.5): PID, shot
//!   feed-forward, puck offset, time-proportional SSR output.
//! - [`water`]: the pressure / flow controller (P1.6): pump speed from a
//!   pressure and a flow ceiling.
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
// Indexing can panic; tests may.
#![cfg_attr(not(test), warn(clippy::indexing_slicing))]

pub mod fill;
pub mod flow;
pub mod heat;
pub mod limits;
pub mod machine;
pub mod pour;
pub mod profile;
pub mod safety;
pub mod state;
pub mod steam;
pub mod temperature;
pub mod water;
