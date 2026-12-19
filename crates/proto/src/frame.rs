//! Frame codec: version byte, postcard payload, CRC-16, COBS, `0x00` delimiter.

use crc::{Algorithm, Crc, Table};
use serde::{de::DeserializeOwned, Serialize};

/// Protocol version carried in every frame.
///
/// Bump it on any change to a message type. Both firmwares are rebuilt from
/// this crate, so a mismatch means one chip runs an old image.
pub const VERSION: u8 = 3;

/// Largest postcard payload, in bytes.
///
/// Every message must fit (checked by the message tests). One frame buffer
/// of [`MAX_WIRE`] bytes per sender and per [`FrameReader`] follows from it,
/// so raising it costs RAM on both chips and nothing else.
pub const MAX_PAYLOAD: usize = 64;

/// Longest frame on the wire, delimiter included.
pub const MAX_WIRE: usize = MAX_ENCODED + DELIMITER_LEN;

const VERSION_LEN: usize = 1;
const CRC_LEN: usize = 2;
const DELIMITER_LEN: usize = 1;
const DELIMITER: u8 = 0x00;
const MAX_BODY: usize = VERSION_LEN + MAX_PAYLOAD + CRC_LEN;
const MAX_ENCODED: usize = cobs::max_encoding_length(MAX_BODY);

/// The link CRC (D-080): 16-bit, Koopman 0xD175, in the CRC-catalogue
/// parameter model. Not in the catalogue, so every parameter is spelled out;
/// `check` is the CRC of ASCII "123456789", cross-checked with an independent
/// bit-by-bit implementation. HD 6 for data words up to 93 bits (every
/// request, reply and event), HD 4 beyond (telemetry); `tools/crc_hd.py`
/// re-derives both.
const LINK_CRC: Algorithm<u16> = Algorithm {
    width: 16,
    poly: 0xA2EB, // normal form of Koopman 0xD175
    init: 0xFFFF, // non-zero, so leading zero bytes change the CRC
    refin: false,
    refout: false,
    xorout: 0x0000,
    check: 0x9DB1,
    residue: 0x0000,
};

/// Bytewise lookup table: 256 entries × 2 B = 512 B of flash, one lookup
/// per byte.
const CRC16: Crc<u16, Table<1>> = Crc::<u16, Table<1>>::new(&LINK_CRC);

/// Why a message could not be encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The serialized message is longer than [`MAX_PAYLOAD`].
    TooLarge,
}

/// Why a received frame was rejected. Every rejected frame is dropped whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// More than [`MAX_WIRE`] bytes arrived without a delimiter.
    TooLong,
    /// The bytes are not valid COBS.
    Cobs,
    /// Too short to hold a version byte and a CRC.
    TooShort,
    /// The CRC does not match.
    Crc,
    /// Intact frame from a different protocol version.
    Version {
        /// The version the sender used.
        received: u8,
    },
    /// Intact frame whose payload is not exactly one valid message.
    Payload,
}

/// Encodes `msg` into `out` as one complete frame, delimiter included.
/// Returns the number of bytes to send.
pub fn encode<T: Serialize>(msg: &T, out: &mut [u8; MAX_WIRE]) -> Result<usize, EncodeError> {
    encode_with_version(VERSION, msg, out)
}

#[allow(
    clippy::indexing_slicing,
    reason = "every index is within MAX_BODY or MAX_WIRE, shown at each use"
)]
fn encode_with_version<T: Serialize>(
    version: u8,
    msg: &T,
    out: &mut [u8; MAX_WIRE],
) -> Result<usize, EncodeError> {
    let mut body = [0u8; MAX_BODY];
    let (head, rest) = body.split_at_mut(VERSION_LEN);
    head.copy_from_slice(&[version]);
    // `rest` is MAX_PAYLOAD + CRC_LEN long.
    let payload_len = postcard::to_slice(msg, &mut rest[..MAX_PAYLOAD])
        .map_err(|_| EncodeError::TooLarge)?
        .len();
    // payload_len <= MAX_PAYLOAD: postcard wrote into a slice of that length.
    let crc_at = VERSION_LEN + payload_len;
    let crc = CRC16.checksum(&body[..crc_at]).to_le_bytes();
    body[crc_at..crc_at + CRC_LEN].copy_from_slice(&crc);
    let body = &body[..crc_at + CRC_LEN];
    // cobs::encode panics only if the destination is shorter than
    // max_encoding_length(body.len()). body.len() <= MAX_BODY and the
    // destination is MAX_ENCODED = max_encoding_length(MAX_BODY) long; the
    // function is monotonic, so it cannot panic here.
    let encoded_len = cobs::encode(body, &mut out[..MAX_ENCODED]);
    // encoded_len <= MAX_ENCODED < MAX_WIRE, so the index is in range.
    out[encoded_len] = DELIMITER;
    Ok(encoded_len + DELIMITER_LEN)
}

/// Reassembles frames from a byte stream, one byte at a time.
///
/// It never panics and never allocates. After any error it resyncs at the
/// next `0x00`. Empty frames (two delimiters in a row) are ignored, so a
/// sender may emit a lone `0x00` to flush a receiver.
pub struct FrameReader {
    buf: [u8; MAX_ENCODED],
    len: usize,
    overflow: bool,
}

impl FrameReader {
    /// A reader waiting for the start of a frame.
    pub const fn new() -> Self {
        Self {
            buf: [0; MAX_ENCODED],
            len: 0,
            overflow: false,
        }
    }

    /// Feeds one received byte. Returns `Some` when a delimiter completes a
    /// frame: the message, or why the frame was dropped.
    pub fn push<T: DeserializeOwned>(&mut self, byte: u8) -> Option<Result<T, DecodeError>> {
        if byte != DELIMITER {
            match self.buf.get_mut(self.len) {
                Some(slot) => {
                    *slot = byte;
                    self.len += 1;
                }
                None => self.overflow = true,
            }
            return None;
        }
        let len = core::mem::take(&mut self.len);
        if core::mem::take(&mut self.overflow) {
            return Some(Err(DecodeError::TooLong));
        }
        if len == 0 {
            return None;
        }
        // len <= MAX_ENCODED: it only grew while `get_mut` found a slot.
        self.buf.get_mut(..len).map(decode_frame)
    }
}

impl Default for FrameReader {
    fn default() -> Self {
        Self::new()
    }
}

fn decode_frame<T: DeserializeOwned>(encoded: &mut [u8]) -> Result<T, DecodeError> {
    let body_len = cobs::decode_in_place(encoded).map_err(|_| DecodeError::Cobs)?;
    let body = encoded.get(..body_len).ok_or(DecodeError::Cobs)?;
    let crc_at = body
        .len()
        .checked_sub(CRC_LEN)
        .filter(|&n| n >= VERSION_LEN)
        .ok_or(DecodeError::TooShort)?;
    let (covered, crc) = body.split_at(crc_at);
    let &[lo, hi] = crc else {
        return Err(DecodeError::TooShort);
    };
    if CRC16.checksum(covered) != u16::from_le_bytes([lo, hi]) {
        return Err(DecodeError::Crc);
    }
    let (&version, payload) = covered.split_first().ok_or(DecodeError::TooShort)?;
    if version != VERSION {
        return Err(DecodeError::Version { received: version });
    }
    match postcard::take_from_bytes(payload) {
        Ok((msg, [])) => Ok(msg),
        Ok(_) | Err(_) => Err(DecodeError::Payload),
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use serde::Deserialize;
    use std::vec::Vec;

    /// Stand-in message with zeros, negatives and a float, so the COBS code
    /// bytes and every postcard encoding path are exercised.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Sample {
        id: u8,
        count: u32,
        offset: i16,
        bytes: [u8; 6],
        value: f32,
        flag: bool,
    }

    const HALF: usize = MAX_PAYLOAD / 2;

    fn samples() -> Vec<Sample> {
        std::vec![
            Sample {
                id: 0,
                count: 0,
                offset: 0,
                bytes: [0; 6],
                value: 0.0,
                flag: false,
            },
            Sample {
                id: 7,
                count: 300,
                offset: -2,
                bytes: [1, 0, 0, 255, 0, 9],
                value: 93.25,
                flag: true,
            },
            Sample {
                id: u8::MAX,
                count: u32::MAX,
                offset: i16::MIN,
                bytes: [255; 6],
                value: -1.5e-3,
                flag: true,
            },
        ]
    }

    fn wire<T: Serialize>(msg: &T) -> Vec<u8> {
        let mut out = [0u8; MAX_WIRE];
        let n = encode(msg, &mut out).expect("test message fits MAX_PAYLOAD");
        out[..n].to_vec()
    }

    fn feed<T: DeserializeOwned>(
        reader: &mut FrameReader,
        bytes: &[u8],
    ) -> Vec<Result<T, DecodeError>> {
        bytes.iter().filter_map(|&b| reader.push(b)).collect()
    }

    #[test]
    fn crc_matches_its_independently_computed_check_value() {
        // 0x9DB1 was computed for "123456789" by a separate bit-by-bit
        // implementation (D-080 link CRC), not by this crate.
        assert_eq!(CRC16.checksum(b"123456789"), 0x9DB1);
        assert_eq!(LINK_CRC.check, 0x9DB1);
    }

    #[test]
    fn every_sample_round_trips() {
        for msg in samples() {
            let mut reader = FrameReader::new();
            assert_eq!(feed::<Sample>(&mut reader, &wire(&msg)), [Ok(msg)]);
        }
    }

    #[test]
    fn back_to_back_frames_all_arrive_in_order() {
        let stream: Vec<u8> = samples().iter().flat_map(wire).collect();
        let mut reader = FrameReader::new();
        let got: Vec<Sample> = feed(&mut reader, &stream)
            .into_iter()
            .map(|r| r.expect("clean stream"))
            .collect();
        assert_eq!(got, samples());
    }

    #[test]
    fn encoded_frame_contains_no_zero_before_the_delimiter() {
        for msg in samples() {
            let w = wire(&msg);
            let (last, body) = w.split_last().expect("frame is never empty");
            assert_eq!(*last, DELIMITER);
            assert!(!body.contains(&DELIMITER));
        }
    }

    #[test]
    fn empty_frames_are_ignored() {
        let mut reader = FrameReader::new();
        let mut stream = std::vec![DELIMITER, DELIMITER];
        stream.extend(wire(&samples()[1]));
        assert_eq!(
            feed::<Sample>(&mut reader, &stream),
            [Ok(samples()[1].clone())]
        );
    }

    /// The P1.1 (link protocol) corruption test. For every byte of the encoded frame,
    /// delimiter included, and every one of the 255 wrong values: the
    /// corrupted frame is never delivered as a message, and a clean frame
    /// sent right after it still arrives (unless the flip removed the
    /// delimiter, which merges the two frames and loses both).
    #[test]
    fn every_single_byte_flip_is_detected() {
        let next = Sample {
            id: 42,
            count: 1,
            offset: 1,
            bytes: [2; 6],
            value: 1.0,
            flag: false,
        };
        let next_wire = wire(&next);
        let mut cases = 0u32;
        for msg in samples() {
            let original = wire(&msg);
            for pos in 0..original.len() {
                for flip in 1..=u8::MAX {
                    let mut stream = original.clone();
                    stream[pos] ^= flip;
                    stream.extend_from_slice(&next_wire);
                    let mut reader = FrameReader::new();
                    let delivered: Vec<Sample> = feed::<Sample>(&mut reader, &stream)
                        .into_iter()
                        .filter_map(Result::ok)
                        .collect();
                    let delimiter_lost = pos == original.len() - 1;
                    let expected: &[Sample] = if delimiter_lost {
                        &[]
                    } else {
                        core::slice::from_ref(&next)
                    };
                    assert_eq!(delivered, expected, "byte {pos} xor {flip:#04x} of {msg:?}");
                    cases += 1;
                }
            }
        }
        assert!(cases > 10_000, "only {cases} cases ran");
    }

    #[test]
    fn every_truncated_frame_is_rejected() {
        for msg in samples() {
            let w = wire(&msg);
            for keep in 1..w.len() - 1 {
                let mut stream = w[..keep].to_vec();
                stream.push(DELIMITER);
                let mut reader = FrameReader::new();
                let got = feed::<Sample>(&mut reader, &stream);
                assert!(
                    matches!(got.as_slice(), [Err(_)]),
                    "kept {keep} bytes: {got:?}"
                );
            }
        }
    }

    #[test]
    fn joining_mid_frame_never_delivers_a_message() {
        for msg in samples() {
            let w = wire(&msg);
            for skip in 1..w.len() - 1 {
                let mut reader = FrameReader::new();
                let got = feed::<Sample>(&mut reader, &w[skip..]);
                assert!(
                    got.iter().all(Result::is_err),
                    "skipped {skip} bytes: {got:?}"
                );
            }
        }
    }

    #[test]
    fn other_protocol_version_is_reported_with_its_number() {
        let mut out = [0u8; MAX_WIRE];
        let n = encode_with_version(VERSION + 1, &samples()[1], &mut out).expect("fits");
        let mut reader = FrameReader::new();
        assert_eq!(
            feed::<Sample>(&mut reader, &out[..n]),
            [Err(DecodeError::Version {
                received: VERSION + 1
            })]
        );
    }

    #[test]
    fn payload_with_trailing_bytes_is_rejected() {
        // A frame with a correct CRC whose payload is a message plus one
        // extra byte: it must not decode as that message.
        let mut out = [0u8; MAX_WIRE];
        let n = encode_with_version(VERSION, &(samples()[1].clone(), 7u8), &mut out).expect("fits");
        let mut reader = FrameReader::new();
        assert_eq!(
            feed::<Sample>(&mut reader, &out[..n]),
            [Err(DecodeError::Payload)]
        );
    }

    #[test]
    fn largest_payload_encodes_and_round_trips() {
        // postcard writes fixed arrays with no length prefix, so this is
        // exactly MAX_PAYLOAD bytes (serde arrays stop at 32 elements).
        let msg = ([0xA5u8; HALF], [0x00u8; HALF]);
        let mut out = [0u8; MAX_WIRE];
        let n = encode(&msg, &mut out).expect("fits");
        let mut reader = FrameReader::new();
        assert_eq!(
            feed::<([u8; HALF], [u8; HALF])>(&mut reader, &out[..n]),
            [Ok(msg)]
        );
    }

    #[test]
    fn message_over_max_payload_is_refused() {
        let msg = ([0u8; HALF], [0u8; HALF], 0u8);
        let mut out = [0u8; MAX_WIRE];
        assert_eq!(encode(&msg, &mut out), Err(EncodeError::TooLarge));
    }

    #[test]
    fn stream_without_delimiter_overflows_then_resyncs() {
        let mut reader = FrameReader::new();
        let mut stream = std::vec![0x55u8; MAX_WIRE * 2];
        stream.push(DELIMITER);
        stream.extend(wire(&samples()[1]));
        assert_eq!(
            feed::<Sample>(&mut reader, &stream),
            [Err(DecodeError::TooLong), Ok(samples()[1].clone())]
        );
    }
}
