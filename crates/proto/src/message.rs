//! Message types for the Blackpill ↔ ESP32-C3 link.
//!
//! The ESP32-C3 only **requests** (D-007 Blackpill is the sole control and safety authority). The Blackpill checks every request
//! against §5 and answers with a [`Reply`](FromMachine::Reply).
//!
//! Some requests are left out on purpose, so they cannot be sent or decoded:
//! - **start a shot**: no remote brewing for any role (D-044); shots start
//!   only from the brew rocker;
//! - **clear a fault**: faults clear only by a local action (§5.1 invariant 6).
//!
//! **Every request is idempotent**: sending it twice has the same effect as
//! sending it once. So when no reply arrives, the ESP32-C3 simply sends the
//! request again; no duplicate detection is needed. Keep it that way for
//! every new request (a "set" carries the value, never "increment").
//!
//! A version mismatch needs no message: each side's [`FrameReader`] reports
//! the other side's version in [`DecodeError::Version`].
//!
//! # Changing a message
//!
//! postcard encodes enum variants by position and fields in order. Any change
//! to these types, even reordering, changes the wire format: bump
//! [`VERSION`]. `wire_format_is_pinned` fails as a reminder.
//!
//! [`FrameReader`]: crate::FrameReader
//! [`DecodeError::Version`]: crate::DecodeError::Version
//! [`VERSION`]: crate::VERSION

use serde::{Deserialize, Serialize};
use units::{Bar, Celsius, Grams, Instant, MlPerSec};

/// ESP32-C3 → Blackpill: one request, numbered so its reply can be matched.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ToMachine {
    /// Echoed in the reply. Wraps; it only pairs replies with requests.
    pub seq: u16,
    /// What is asked.
    pub request: Request,
}

/// Everything the ESP32-C3 can ask for. Every request is idempotent.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Request {
    /// Link check; always accepted.
    Ping,
    /// Leave Standby: self-test, then heat (D-041 Standby / Active modes; fill check first).
    Wake,
    /// Go to Standby.
    Standby,
    /// Use this profile for the next shot.
    SelectProfile(ProfileId),
    /// Brew temperature at the puck (D-035).
    SetBrewSetpoint(Celsius),
    /// Steam boiler pressure target (L-05 steam pressure target).
    SetSteamPressure(Bar),
    /// Latest GaggiaScale weight, forwarded from BLE (D-048 scale via BLE to the ESP32-C3). The Blackpill
    /// time-stamps it on arrival; the scale's clock is never used.
    ScaleWeight(Grams),
}

/// A shot profile slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileId(pub u8);

/// Blackpill → ESP32-C3.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FromMachine {
    /// The answer to the request numbered `seq`.
    Reply {
        /// The request's `seq`.
        seq: u16,
        /// Accepted or why not.
        outcome: Outcome,
    },
    /// Periodic snapshot.
    Telemetry(Telemetry),
    /// Something happened.
    Event(Event),
}

/// The Blackpill's answer to a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Done, or will be.
    Accepted,
    /// Not done.
    Refused(RefusalReason),
}

/// Why a request was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefusalReason {
    /// The value is outside its §5 limit or settable range.
    OutOfRange,
    /// The current state does not allow it (§3.6).
    NotInThisState,
    /// A fault is latched; only a local action clears it (§5.1 invariant 6).
    FaultLatched,
    /// No profile in that slot.
    UnknownProfile,
}

/// Machine state (§3.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineState {
    /// Checks before heating.
    SelfTest,
    /// Electronics awake, heater off.
    Standby,
    /// Heating or cooling to the brew band.
    Adjusting,
    /// In the brew band: the brew rocker starts a shot.
    AtBrewTemp,
    /// A shot.
    Brewing,
    /// Plain water through the group, not a shot.
    Flushing,
    /// Hot water from the wand.
    HotWater,
    /// Heating to steam pressure.
    SteamHeat,
    /// At steam pressure.
    Steaming,
    /// A fault is latched.
    Fault,
}

/// Fault codes (§5.3). The number is the status-LED blink count (D-076 three red status LEDs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum FaultCode {
    /// L-07 (over-temperature fault).
    OverTemperature = 1,
    /// L-09 (TC implausible): the boiler doesn't follow the heat. Check the
    /// fuse, the cutout and the thermocouple (D-102).
    TcImplausible = 2,
    /// L-10 (boiler TC open).
    TcOpen = 3,
    /// L-11 (stuck SSR).
    StuckSsr = 4,
    // 5 is retired (D-102) and not reused: the number is the blink count.
    /// L-02 (over-pressure fault).
    OverPressure = 6,
    /// L-13 (dry run).
    DryRun = 7,
    /// L-14 (pump stall).
    PumpStall = 8,
    /// Self-test failed.
    SelfTest = 9,
    /// Watchdog reset seen, settings CRC fail, …
    Internal = 10,
    /// L-25: pressure reading invalid (D-083 safety supervisor rules).
    PressureSensor = 11,
}

impl FaultCode {
    /// Every fault, in number order.
    pub const ALL: [FaultCode; 10] = [
        FaultCode::OverTemperature,
        FaultCode::TcImplausible,
        FaultCode::TcOpen,
        FaultCode::StuckSsr,
        FaultCode::OverPressure,
        FaultCode::DryRun,
        FaultCode::PumpStall,
        FaultCode::SelfTest,
        FaultCode::Internal,
        FaultCode::PressureSensor,
    ];
}

/// Periodic machine snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Telemetry {
    /// Blackpill time.
    pub now: Instant,
    /// Current state.
    pub state: MachineState,
    /// The latched fault, if any.
    pub fault: Option<FaultCode>,
    /// Boiler TC; `None` when the reading is invalid (L-10 boiler TC open).
    pub boiler: Option<Celsius>,
    /// Bead TC (measurement only, D-060 one boiler thermocouple); `None` when absent or invalid.
    pub bead: Option<Celsius>,
    /// Boiler-side pressure; `None` when the reading is invalid.
    pub pressure: Option<Bar>,
    /// Estimated pump flow (D-034 flow from the tacho with a slip table).
    pub flow: MlPerSec,
}

/// Things that happen once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// A fault latched.
    FaultLatched(FaultCode),
    /// The brew rocker started a shot.
    ShotStarted,
    /// The shot ended (rocker, target or L-15 water timeout).
    ShotEnded,
    /// The running shot has no puck: it goes on as a flush, and is not
    /// logged as a shot (D-089 flushing).
    ShotWasFlush,
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use crate::{encode, DecodeError, FrameReader, MAX_WIRE};
    use serde::de::DeserializeOwned;
    use std::vec::Vec;

    fn round_trip<T: Serialize + DeserializeOwned>(msg: &T) -> Result<T, DecodeError> {
        let mut out = [0u8; MAX_WIRE];
        let n = encode(msg, &mut out).expect("every message fits MAX_PAYLOAD");
        let mut reader = FrameReader::new();
        let mut got: Vec<Result<T, DecodeError>> =
            out[..n].iter().filter_map(|&b| reader.push(b)).collect();
        assert_eq!(got.len(), 1, "one frame in, one result out");
        got.remove(0)
    }

    fn every_request() -> [Request; 7] {
        [
            Request::Ping,
            Request::Wake,
            Request::Standby,
            Request::SelectProfile(ProfileId(u8::MAX)),
            Request::SetBrewSetpoint(Celsius::new(93.5)),
            Request::SetSteamPressure(Bar::new(2.0)),
            Request::ScaleWeight(Grams::new(36.25)),
        ]
    }

    /// The largest telemetry postcard can produce: every option present,
    /// the clock at its maximum (longest varint).
    fn largest_telemetry() -> Telemetry {
        Telemetry {
            now: Instant::from_millis(u64::MAX),
            state: MachineState::Fault,
            fault: Some(FaultCode::Internal),
            boiler: Some(Celsius::new(f32::MAX)),
            bead: Some(Celsius::new(f32::MIN)),
            pressure: Some(Bar::new(10.8)),
            flow: MlPerSec::new(2.5),
        }
    }

    fn every_message_from_machine() -> Vec<FromMachine> {
        let mut all = std::vec![
            FromMachine::Reply {
                seq: u16::MAX,
                outcome: Outcome::Accepted
            },
            FromMachine::Telemetry(largest_telemetry()),
            FromMachine::Telemetry(Telemetry {
                fault: None,
                boiler: None,
                bead: None,
                pressure: None,
                ..largest_telemetry()
            }),
            FromMachine::Event(Event::ShotStarted),
            FromMachine::Event(Event::ShotEnded),
            FromMachine::Event(Event::ShotWasFlush),
        ];
        for reason in [
            RefusalReason::OutOfRange,
            RefusalReason::NotInThisState,
            RefusalReason::FaultLatched,
            RefusalReason::UnknownProfile,
        ] {
            all.push(FromMachine::Reply {
                seq: 0,
                outcome: Outcome::Refused(reason),
            });
        }
        for fault in FaultCode::ALL {
            all.push(FromMachine::Event(Event::FaultLatched(fault)));
        }
        all
    }

    #[test]
    fn every_request_round_trips_and_fits() {
        for request in every_request() {
            let msg = ToMachine {
                seq: u16::MAX,
                request,
            };
            assert_eq!(round_trip(&msg), Ok(msg));
        }
    }

    #[test]
    fn every_machine_message_round_trips_and_fits() {
        for msg in every_message_from_machine() {
            assert_eq!(round_trip(&msg), Ok(msg));
        }
    }

    #[test]
    fn a_request_the_protocol_does_not_define_is_rejected() {
        // A well-framed ToMachine whose request tag is one past the last
        // variant, as an image with an extra request (say, "start a shot")
        // would send it. It must not decode.
        let undefined_tag = u32::try_from(every_request().len()).expect("few");
        let forged = (1u16, undefined_tag);
        let mut out = [0u8; MAX_WIRE];
        let n = encode(&forged, &mut out).expect("fits");
        let mut reader = FrameReader::new();
        let got: Vec<Result<ToMachine, DecodeError>> =
            out[..n].iter().filter_map(|&b| reader.push(b)).collect();
        assert_eq!(got, [Err(DecodeError::Payload)]);
    }

    #[test]
    fn fault_numbers_match_the_fault_table() {
        // §5.3: F01 (over-temperature)..F11 (pressure sensor fault), and the blink count (D-076 three red status LEDs).
        assert_eq!(FaultCode::OverTemperature as u8, 1);
        assert_eq!(FaultCode::StuckSsr as u8, 4);
        assert_eq!(FaultCode::OverPressure as u8, 6);
        assert_eq!(FaultCode::Internal as u8, 10);
        assert_eq!(FaultCode::PressureSensor as u8, 11);
        // F05 is retired (D-102).
        let numbers = FaultCode::ALL.map(|fault| fault as u8);
        assert_eq!(numbers, [1, 2, 3, 4, 6, 7, 8, 9, 10, 11]);
    }

    /// Longest data word (version byte + payload) with Hamming distance 6
    /// under the link CRC: 93 bits, from `tools/crc_hd.py 0xA2EB --max 6`
    /// (D-080 link CRC). Re-derive it if the CRC changes.
    const HD6_MAX_DATA_BITS: usize = 93;

    /// Data-word length of a message, in bits, as the CRC sees it.
    fn data_word_bits<T: Serialize>(msg: &T) -> usize {
        let mut buf = [0u8; crate::MAX_PAYLOAD];
        let payload = postcard::to_slice(msg, &mut buf).expect("every message fits MAX_PAYLOAD");
        (1 + payload.len()) * 8
    }

    /// Requests, replies and events keep HD 6 (D-080 link CRC): a message that grows
    /// past 93 bits silently drops to HD 4. Telemetry is allowed HD 4.
    #[test]
    fn requests_replies_and_events_stay_within_the_hd6_length() {
        for request in every_request() {
            let msg = ToMachine {
                seq: u16::MAX,
                request,
            };
            assert!(data_word_bits(&msg) <= HD6_MAX_DATA_BITS, "{msg:?}");
        }
        for msg in every_message_from_machine() {
            if !matches!(msg, FromMachine::Telemetry(_)) {
                assert!(data_word_bits(&msg) <= HD6_MAX_DATA_BITS, "{msg:?}");
            }
        }
    }

    /// Pins the wire format. If this fails, the format changed: bump
    /// `VERSION`, then update the bytes.
    #[test]
    fn wire_format_is_pinned() {
        let msg = ToMachine {
            seq: 1,
            request: Request::SetBrewSetpoint(Celsius::new(93.0)),
        };
        let mut out = [0u8; MAX_WIRE];
        let n = encode(&msg, &mut out).expect("fits");
        // Body: version 03 · seq 01 · variant 04 (SetBrewSetpoint) ·
        // 93.0 f32 LE 00 00 BA 42 · CRC 0x6E7D LE 7D 6E (D-080 link CRC; computed
        // independently). COBS blocks: 04|03 01 04, 01, 05|BA 42 7D 6E; then 00.
        assert_eq!(
            &out[..n],
            &[0x04, 0x03, 0x01, 0x04, 0x01, 0x05, 0xBA, 0x42, 0x7D, 0x6E, 0x00]
        );
    }
}
