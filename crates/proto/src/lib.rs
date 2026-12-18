//! Blackpill ↔ ESP32-C3 link protocol (D-011 shared proto crate, `ROADMAP.md` §3.5).
//!
//! This crate is the owner of the message formats (§14). It is `no_std` and
//! has no HAL, so both firmwares and the host tools share one definition.
//!
//! # Wire format
//!
//! ```text
//! COBS( version:u8 · postcard(message) · CRC-16 little-endian ) · 0x00
//! ```
//!
//! - **COBS** removes every `0x00` from the frame, so `0x00` only ever marks
//!   the end of a frame and a receiver resyncs at the next one.
//! - **CRC** (D-080 link CRC): 16 bits, Koopman 0xD175 = poly 0xA2EB, init 0xFFFF,
//!   no reflection, xorout 0x0000, check 0x9DB1, residue 0x0000. It covers
//!   the version and the payload, and detects every error of up to 5 bits in
//!   data words up to 93 bits (Hamming distance 6: every request, reply and
//!   event), up to 3 bits beyond (telemetry), every odd number of flipped
//!   bits, and every burst up to 16 bits. A flipped COBS code byte is not a
//!   burst, which is why the tests flip every byte of the encoded frame.
//! - **Version** is checked after the CRC: a corrupted version byte is a CRC
//!   error, a genuine mismatch is [`DecodeError::Version`].
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
// Indexing can panic; tests may.
#![cfg_attr(not(test), warn(clippy::indexing_slicing))]

mod frame;
mod message;
mod record;

pub use frame::{encode, DecodeError, EncodeError, FrameReader, MAX_PAYLOAD, MAX_WIRE, VERSION};
pub use message::{
    Event, FaultCode, FromMachine, MachineState, Outcome, ProfileId, RefusalReason, Request,
    Telemetry, ToMachine,
};
pub use record::ShotRecord;
