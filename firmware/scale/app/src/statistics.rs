//! Outlier-resistant averaging for one-shot weight captures (tare and the
//! calibration wizard's two capture points).
//!
//! A single instantaneous sample is exactly what a gust of air, a knock, or a
//! moment of ADC noise can corrupt at the worst possible instant — and a
//! capture is a one-shot action whose result sticks around until it's redone.

use load_cell::RawCounts;

/// Percent of a batch discarded before averaging, split evenly between the
/// low and high ends — so 20 drops the lowest 10% and the highest 10%.
///
/// This is the dial between a plain mean (0: no outlier rejection, one bad
/// sample drags the result) and a median (100: fully outlier-proof, but throws
/// away every other sample's information instead of averaging it). A moderate
/// trim gets both: a gust lands in a discarded tail, while the surviving
/// majority still averages down ordinary sensor noise.
pub const TRIM_PERCENT: usize = 20;

/// Mean of `samples` after discarding [`TRIM_PERCENT`] of them from the tails.
///
/// Sorts `samples` in place. Returns `None` only for an empty slice.
pub fn trimmed_mean(samples: &mut [RawCounts]) -> Option<RawCounts> {
    if samples.is_empty() {
        return None;
    }
    samples.sort_unstable();

    // TRIM_PERCENT is of the batch total, so halve it for each end. Integer
    // division floors, which keeps `kept` non-empty for any batch size.
    let per_end = samples.len() * TRIM_PERCENT / 200;
    let kept = &samples[per_end..samples.len() - per_end];

    let sum: i64 = kept.iter().map(|&sample| i64::from(sample)).sum();
    Some((sum / kept.len() as i64) as RawCounts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discards_a_single_outlier() {
        // Nine tight samples plus one gust-corrupted reading. A plain mean
        // would be dragged to ~100_363 by that last sample alone.
        let mut samples = [
            100_190, 100_195, 100_198, 100_200, 100_202, 100_205, 100_210, 100_215, 100_220,
            101_800,
        ];
        assert_eq!(trimmed_mean(&mut samples), Some(100_205));
    }

    #[test]
    fn averages_the_survivors_rather_than_picking_one() {
        // Both extremes are trimmed, then the middle eight are averaged —
        // unlike a median, which would discard those eight samples' spread
        // and report a single middle value.
        let mut samples = [10, 28, 29, 30, 31, 32, 33, 34, 35, 90];
        assert_eq!(trimmed_mean(&mut samples), Some(31));
    }

    #[test]
    fn short_batch_keeps_every_sample() {
        // Below ten samples the per-end trim floors to zero, so nothing is
        // discarded — the capture sizes used by the firmware are well above
        // this, but the function must stay well-defined for any length.
        let mut samples = [10, 20, 30];
        assert_eq!(trimmed_mean(&mut samples), Some(20));
    }

    #[test]
    fn empty_batch_has_no_mean() {
        assert_eq!(trimmed_mean(&mut []), None);
    }
}
