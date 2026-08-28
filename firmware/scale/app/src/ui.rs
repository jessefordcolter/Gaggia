//! Everything drawn on the 128x32 panel, and the formatting behind it.
//!
//! Knows about pixels, glyphs and layout; knows nothing about hardware. Every
//! function takes a generic `DrawTarget`, so the same code renders to the real
//! OLED or to a test buffer. Layout constants at the top are expressed in
//! terms of the two fonts' glyph metrics rather than bare pixel counts, so the
//! arithmetic reads as geometry.
use core::fmt::Write as _;
use embedded_graphics::{
    mono_font::{ascii::FONT_10X20, ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Line, PrimitiveStyle},
    text::{Baseline, Text},
};
use heapless::String;

use crate::calibration::{WizardStep, REFERENCE_MASSES_G};
use crate::timer::{ShotTimer, MILLIS_PER_SECOND, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};
use crate::Reading;

pub const DISPLAY_WIDTH: i32 = 128;
pub const DISPLAY_HEIGHT: i32 = 32;

/// Glyph metrics of the two fonts used here. Named so the layout below reads
/// as geometry rather than as arbitrary pixel counts.
pub const VALUE_GLYPH_WIDTH: i32 = 10; // FONT_10X20
pub const VALUE_GLYPH_HEIGHT: i32 = 20;
pub const LABEL_GLYPH_HEIGHT: i32 = 10; // FONT_6X10
/// One pixel of leading between wizard rows.
const ROW_LEADING: i32 = 1;

pub const DIVIDER_X: i32 = DISPLAY_WIDTH / 2;
pub const WEIGHT_ORIGIN_X: i32 = 0;
/// Column the weight's decimal point is pinned to. Digits grow outward from
/// it, so the number doesn't slide sideways when the integer part gains a
/// digit (99.9 -> 100.0) or when precision switches between one and two
/// decimals. Three leaves room for the largest integer part the cell can
/// report without the fraction running past the divider.
pub const WEIGHT_POINT_COLUMN: i32 = 3;
/// Gap between the divider rule and the right-hand column's first glyph.
const COLUMN_GAP: i32 = 6;
pub const TIME_ORIGIN_X: i32 = DIVIDER_X + COLUMN_GAP;
/// Vertically centres a value glyph in the panel.
pub const VALUE_ORIGIN_Y: i32 = (DISPLAY_HEIGHT - VALUE_GLYPH_HEIGHT) / 2;
pub const UNIT_LABEL_ORIGIN: Point = Point::new(0, 0);
pub const ROW_PITCH: i32 = LABEL_GLYPH_HEIGHT + ROW_LEADING;
pub const MAX_FIELD_CHARS: usize = 8;
/// Wizard rows are FONT_6X10, so 21 characters is the most that fits across
/// 128 px. The buffer is a little larger to leave formatting headroom; the
/// hint strings are written to stay inside the visible width.
pub const MAX_ROW_CHARS: usize = 24;
/// Characters of a wizard row that actually fit on the panel.
pub const VISIBLE_ROW_CHARS: usize = (DISPLAY_WIDTH / 6) as usize;
/// Two decimals only below this weight: `FONT_10X20` is 10 px per character
/// and the divider sits at 64 px, so six characters is the hard ceiling for
/// the weight column. "999.99" fits; "1000.00" would run through the divider.
pub const TWO_DECIMAL_CEILING_G: f32 = 1_000.0;

/// Smallest increment each precision mode can show. The repaint deadband is
/// derived from these, so they are the single definition of "how finely the
/// weight is currently displayed".
pub const COARSE_STEP_G: f32 = 0.1;
pub const FINE_STEP_G: f32 = 0.01;

pub const FLOW_LABEL: &str = "g/s";
pub const RUNNING_MARKER: &str = ".";
pub const UNSETTLED_MARKER: &str = "~";
pub const CAPTURING_MESSAGE: &str = "CAPTURING...";

pub const GOODBYE_TEXT: &str = "GOODBYE";
/// Delay between one letter starting to fall and the next.
const GOODBYE_STAGGER_MS: u64 = 110;
/// Drop follows `t^2 / divisor`, so letters accelerate like they're falling
/// rather than sliding at a constant rate.
const GOODBYE_FALL_DIVISOR: u64 = 4_000;
/// Milliseconds for one letter to clear the panel once it starts falling.
const GOODBYE_FALL_MS: u64 = 400;
/// Blank screen held after the last letter lands, before the lights go out.
const GOODBYE_BLANK_MS: u64 = 250;
/// Total animation length: the last letter's start, plus its own fall, plus
/// the closing beat.
pub const GOODBYE_DURATION_MS: u64 =
    GOODBYE_STAGGER_MS * (GOODBYE_TEXT.len() as u64 - 1) + GOODBYE_FALL_MS + GOODBYE_BLANK_MS;

/// Formats elapsed shot time, widening precision as it shrinks in relevance:
/// `SS.DD` under a minute, `M:SS.D` under 10 minutes, `MM:SS` under an hour,
/// `HH:MM` beyond that.
fn write_shot_time(buf: &mut String<MAX_FIELD_CHARS>, elapsed_ms: u64) {
    let total_seconds = elapsed_ms / MILLIS_PER_SECOND;
    let ms_remainder = elapsed_ms % MILLIS_PER_SECOND;

    if total_seconds < SECONDS_PER_MINUTE {
        let hundredths = ms_remainder / 10;
        let _ = write!(buf, "{total_seconds:02}.{hundredths:02}");
    } else if total_seconds < 10 * SECONDS_PER_MINUTE {
        let minutes = total_seconds / SECONDS_PER_MINUTE;
        let seconds = total_seconds % SECONDS_PER_MINUTE;
        let tenths = ms_remainder / 100;
        let _ = write!(buf, "{minutes}:{seconds:02}.{tenths}");
    } else if total_seconds < SECONDS_PER_HOUR {
        let minutes = total_seconds / SECONDS_PER_MINUTE;
        let seconds = total_seconds % SECONDS_PER_MINUTE;
        let _ = write!(buf, "{minutes:02}:{seconds:02}");
    } else {
        let hours = total_seconds / SECONDS_PER_HOUR;
        let minutes = (total_seconds % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE;
        let _ = write!(buf, "{hours:02}:{minutes:02}");
    }
}

/// X origin that lands `text`'s decimal point on [`WEIGHT_POINT_COLUMN`].
///
/// Clamped at zero so a value wide enough to overflow the column — only
/// reachable near the cell's rated capacity — is truncated on the right rather
/// than drawn off the left edge.
fn weight_origin_x(text: &str) -> i32 {
    let point = text.find('.').unwrap_or(text.len()) as i32;
    (WEIGHT_ORIGIN_X + (WEIGHT_POINT_COLUMN - point) * VALUE_GLYPH_WIDTH).max(0)
}

pub fn draw_normal<D>(
    target: &mut D,
    reading: &Reading,
    timer: &ShotTimer,
    now_ms: u64,
    show_flow: bool,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let value_style = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);
    let label_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let rule_style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);

    Line::new(
        Point::new(DIVIDER_X, 0),
        Point::new(DIVIDER_X, DISPLAY_HEIGHT - 1),
    )
    .into_styled(rule_style)
    .draw(target)?;

    let mut weight_text: String<MAX_FIELD_CHARS> = String::new();
    if reading.precise && reading.grams.abs() < TWO_DECIMAL_CEILING_G {
        let _ = write!(weight_text, "{:.2}", reading.grams);
    } else {
        let _ = write!(weight_text, "{:.1}", reading.grams);
    }
    Text::with_baseline(
        &weight_text,
        Point::new(weight_origin_x(&weight_text), VALUE_ORIGIN_Y),
        value_style,
        Baseline::Top,
    )
    .draw(target)?;

    let unit = if reading.settled {
        "g"
    } else {
        UNSETTLED_MARKER
    };
    Text::with_baseline(unit, UNIT_LABEL_ORIGIN, label_style, Baseline::Top).draw(target)?;

    // The right column carries either elapsed time or pour rate — never both.
    // At 128 px there is no room for a third field beside the weight.
    let mut right_text: String<MAX_FIELD_CHARS> = String::new();
    if show_flow {
        let _ = write!(right_text, "{:.1}", reading.flow_g_s);
    } else {
        write_shot_time(&mut right_text, timer.elapsed_ms(now_ms));
    }
    Text::with_baseline(
        &right_text,
        Point::new(TIME_ORIGIN_X, VALUE_ORIGIN_Y),
        value_style,
        Baseline::Top,
    )
    .draw(target)?;

    // Same corner marks either units (flow) or a running timer.
    let marker = if show_flow {
        Some(FLOW_LABEL)
    } else if timer.is_running() {
        Some(RUNNING_MARKER)
    } else {
        None
    };
    if let Some(marker) = marker {
        Text::with_baseline(
            marker,
            Point::new(TIME_ORIGIN_X, 0),
            label_style,
            Baseline::Top,
        )
        .draw(target)?;
    }
    Ok(())
}

/// How far the letter at `index` has fallen, in pixels, `elapsed_ms` into the
/// animation. Zero until that letter's turn comes round.
const fn goodbye_drop(index: usize, elapsed_ms: u64) -> i32 {
    let falling_ms = elapsed_ms.saturating_sub(index as u64 * GOODBYE_STAGGER_MS);
    (falling_ms * falling_ms / GOODBYE_FALL_DIVISOR) as i32
}

/// Farewell animation: the word holds, then each letter drops off the bottom
/// in turn, left to right. `elapsed_ms` is measured from the start of the
/// animation; past [`GOODBYE_DURATION_MS`] the panel is empty.
pub fn draw_goodbye<D>(target: &mut D, elapsed_ms: u64) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);
    let origin_x = (DISPLAY_WIDTH - GOODBYE_TEXT.len() as i32 * VALUE_GLYPH_WIDTH) / 2;

    for index in 0..GOODBYE_TEXT.len() {
        let y = VALUE_ORIGIN_Y + goodbye_drop(index, elapsed_ms);
        if y >= DISPLAY_HEIGHT {
            continue; // already off the bottom
        }

        // ASCII throughout, so a byte index is also a character boundary.
        let glyph = &GOODBYE_TEXT[index..index + 1];
        Text::with_baseline(
            glyph,
            Point::new(origin_x + index as i32 * VALUE_GLYPH_WIDTH, y),
            style,
            Baseline::Top,
        )
        .draw(target)?;
    }
    Ok(())
}

pub fn draw_calibration<D>(
    target: &mut D,
    reading: &Reading,
    step: WizardStep,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let mut rows: [String<MAX_ROW_CHARS>; 3] = Default::default();

    match step {
        WizardStep::AwaitingZero => {
            let _ = write!(rows[0], "1/2 CLEAR THE PAN");
            let _ = write!(rows[1], "RAW {}", reading.raw);
            let _ = write!(rows[2], "TARE=NEXT");
        }
        WizardStep::AwaitingLoad { zero, reference } => {
            let mass = REFERENCE_MASSES_G[reference];
            let _ = write!(rows[0], "2/2 ADD {}g", mass as i32);
            let _ = write!(rows[1], "RAW {} D{}", reading.raw, reading.raw - zero);
            let _ = write!(rows[2], "TARE=NEXT TIMER=MASS");
        }
        // Both results are read-only, so the hint row is free for the two
        // ways out and the values move up a line.
        WizardStep::Done {
            counts_per_gram,
            resolution_g,
            ..
        } => {
            let _ = write!(rows[0], "COUNTS/GRAM {:.1}", counts_per_gram);
            let _ = write!(rows[1], "RES {:.4}g", resolution_g);
            let _ = write!(rows[2], "TARE=DONE TIMER=AGAIN");
        }
        WizardStep::Failed(err) => {
            let _ = write!(rows[0], "FAILED");
            let _ = write!(rows[1], "{}", err.as_str());
            let _ = write!(rows[2], "TARE=EXIT TIMER=AGAIN");
        }
    }

    // A capture takes a few seconds of dedicated sampling, during which the
    // raw value above is frozen — say so rather than looking hung.
    if !reading.settled {
        rows[2].clear();
        let _ = write!(rows[2], "{CAPTURING_MESSAGE}");
    }

    for (index, row) in rows.iter().enumerate() {
        Text::with_baseline(
            row,
            Point::new(0, index as i32 * ROW_PITCH),
            style,
            Baseline::Top,
        )
        .draw(target)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goodbye_holds_every_letter_at_rest_initially() {
        for index in 0..GOODBYE_TEXT.len() {
            assert_eq!(goodbye_drop(index, 0), 0);
        }
    }

    #[test]
    fn goodbye_releases_letters_left_to_right() {
        // Partway in, earlier letters have fallen further than later ones.
        let midway = GOODBYE_DURATION_MS / 2;
        for index in 1..GOODBYE_TEXT.len() {
            assert!(
                goodbye_drop(index - 1, midway) >= goodbye_drop(index, midway),
                "letter {index} overtook the one before it"
            );
        }
        assert!(goodbye_drop(0, midway) > 0, "the G never started falling");
    }

    #[test]
    fn goodbye_clears_the_panel_before_it_ends() {
        let last = GOODBYE_TEXT.len() - 1;
        assert!(
            VALUE_ORIGIN_Y + goodbye_drop(last, GOODBYE_DURATION_MS) >= DISPLAY_HEIGHT,
            "animation ends while the last letter is still on screen"
        );
    }

    #[test]
    fn wizard_hints_fit_the_panel() {
        // Hint rows are the widest text drawn; a row wider than the panel is
        // silently truncated, which would hide half a button label.
        for hint in [
            "TARE=NEXT",
            "TARE=NEXT TIMER=MASS",
            "TARE=DONE TIMER=AGAIN",
            "TARE=EXIT TIMER=AGAIN",
        ] {
            assert!(
                hint.len() <= VISIBLE_ROW_CHARS,
                "{hint} is {} chars, panel fits {VISIBLE_ROW_CHARS}",
                hint.len()
            );
        }
    }

    #[test]
    fn the_decimal_point_never_moves() {
        // Crossing into another integer digit, and switching precision, must
        // both leave the point on the same pixel column.
        let anchored = WEIGHT_POINT_COLUMN * VALUE_GLYPH_WIDTH;
        for text in ["9.9", "99.9", "100.0", "99.99", "100.00", "0.00"] {
            let point = text.find('.').unwrap() as i32;
            let drawn = weight_origin_x(text) + point * VALUE_GLYPH_WIDTH;
            assert_eq!(drawn, anchored, "{text} put its point at {drawn}");
        }
    }

    #[test]
    fn an_overwide_weight_stays_on_screen() {
        assert_eq!(weight_origin_x("1000.00"), 0);
    }

    #[test]
    fn shot_time_widens_units_as_it_grows() {
        let cases = [
            (4_320_u64, "04.32"),
            (65_300, "1:05.3"),
            (605_000, "10:05"),
            (3_661_000, "01:01"),
        ];
        for (elapsed_ms, expected) in cases {
            let mut buf: String<MAX_FIELD_CHARS> = String::new();
            write_shot_time(&mut buf, elapsed_ms);
            assert_eq!(buf.as_str(), expected, "at {elapsed_ms} ms");
        }
    }
}
