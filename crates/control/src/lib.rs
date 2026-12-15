//! Machine control logic (`ROADMAP.md` §3.7, §4.1).
//!
//! Hardware-free and `no_std`: only `firmware/*` imports a chip HAL. Time is
//! an input (`now`), never read here, so every function is deterministic and
//! runs the same in tests, in `tools/sim` and on the Blackpill.
//!
//! - [`limits`]: the §5.2 limits this crate enforces, each citing its `L-##`.
//! - [`safety`]: the safety supervisor (P1.3): fault latching and the output
//!   gate that enforces invariants 1–6 (§5.1).
//! - [`state`]: the machine state machine (P1.4, §3.6, D-086): supplies the
//!   supervisor's permits, ends shots (L-15), auto-off (L-19), the status
//!   LEDs (D-076) and the self-test (F09).
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod limits;
pub mod safety;
pub mod state;
