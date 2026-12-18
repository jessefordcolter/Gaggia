//! The shot record: one line of the shot log (D-045 shot logs on the
//! ESP32-C3).
//!
//! The Blackpill fills in what it measured; the owner adds the rest after the
//! shot. Not a link message yet: P7 (connectivity) adds sending and storing.

use serde::{Deserialize, Serialize};
use units::{Bar, Celsius, Grams, Millilitres, Millis};

use crate::ProfileId;

/// One finished shot. A flush is never recorded (D-089 flushing).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShotRecord {
    /// The profile it ran.
    pub profile: ProfileId,
    /// Brew setpoint at the puck when it started.
    pub setpoint: Celsius,
    /// From the first control step of the shot to the pump stop.
    pub duration: Millis,
    /// Water pumped into the boiler: more than reaches the cup, because the
    /// puck keeps some.
    pub pumped: Millilitres,
    /// Highest pressure, not counting what was left from warm-up (D-088 the
    /// relief valve releases expanding water). `None` without a valid reading.
    pub peak_pressure: Option<Bar>,
    /// Weight in the cup at the pump stop; `None` without a scale.
    pub weight: Option<Grams>,
    /// The dose, only if it was weighed: grind advice ignores any other
    /// (D-093 who changes which number). Added by the owner.
    pub weighed_dose: Option<Grams>,
    /// The owner approves this shot for learning (D-093 who changes which
    /// number). Starts as false.
    pub approved: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{encode, DecodeError, FrameReader, MAX_WIRE};

    #[test]
    fn the_largest_shot_record_round_trips_in_one_frame() {
        let record = ShotRecord {
            profile: ProfileId(u8::MAX),
            setpoint: Celsius::new(93.0),
            duration: Millis::from_millis(u64::MAX),
            pumped: Millilitres::new(55.5),
            peak_pressure: Some(Bar::new(9.25)),
            weight: Some(Grams::new(36.5)),
            weighed_dose: Some(Grams::new(18.0)),
            approved: true,
        };
        let mut out = [0u8; MAX_WIRE];
        let n = encode(&record, &mut out).expect("fits MAX_PAYLOAD");
        let mut reader = FrameReader::new();
        let mut got = out[..n]
            .iter()
            .filter_map(|&b| reader.push::<ShotRecord>(b));
        assert_eq!(got.next(), Some(Ok::<_, DecodeError>(record)));
    }
}
