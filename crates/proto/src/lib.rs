//! Blackpill ↔ ESP32-C3 link protocol (D-011, `ROADMAP.md` §3.5).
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
//! - **CRC-16/IBM-3740** (CCITT-FALSE, polynomial 0x1021) covers the version
//!   and the payload. It detects every error burst up to 16 bits in the bytes
//!   it covers; a flipped COBS code byte is not such a burst, which is why
//!   the tests flip every byte of the encoded frame, not only the payload.
//! - **Version** is checked after the CRC: a corrupted version byte is a CRC
//!   error, a genuine mismatch is [`DecodeError::Version`].
#![no_std]
#![forbid(unsafe_code)]

mod frame;
mod message;

pub use frame::{encode, DecodeError, EncodeError, FrameReader, MAX_PAYLOAD, MAX_WIRE, VERSION};
pub use message::{
    Event, FaultCode, FromMachine, MachineState, Outcome, ProfileId, RefusalReason, Request,
    Telemetry, ToMachine,
};
