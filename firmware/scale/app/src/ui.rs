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
pub const DIVIDER_X: i32 = DISPLAY_WIDTH / 2;
pub const WEIGHT_ORIGIN_X: i32 = 0;
pub const TIME_ORIGIN_X: i32 = DIVIDER_X + 6;
pub const VALUE_ORIGIN_Y: i32 = (DISPLAY_HEIGHT - 20) / 2;
pub const UNIT_LABEL_ORIGIN: Point = Point::new(0, 0);
pub const ROW_PITCH: i32 = 11;
pub const MAX_FIELD_CHARS: usize = 8;
pub const MAX_ROW_CHARS: usize = 24;
/// Two decimals only below this weight: `FONT_10X20` is 10 px per character
/// and the divider sits at 64 px, so six characters is the hard ceiling for
/// the weight column. "999.99" fits; "1000.00" would run through the divider.
pub const TWO_DECIMAL_CEILING_G: f32 = 1_000.0;

pub const FLOW_LABEL: &str = "g/s";
pub const RUNNING_MARKER: &str = ".";
pub const UNSETTLED_MARKER: &str = "~";
pub const CAPTURING_MESSAGE: &str = "CAPTURING...";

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
        Point::new(WEIGHT_ORIGIN_X, VALUE_ORIGIN_Y),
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
            let _ = write!(rows[2], "TIMER=MASS TARE=NEXT");
        }
        WizardStep::Done {
            counts_per_gram,
            resolution_g,
            ..
        } => {
            let _ = write!(rows[0], "COUNTS/GRAM");
            let _ = write!(rows[1], "{:.3}", counts_per_gram);
            let _ = write!(rows[2], "RES {:.4}g", resolution_g);
        }
        WizardStep::Failed(err) => {
            let _ = write!(rows[0], "FAILED");
            let _ = write!(rows[1], "{}", err.as_str());
            let _ = write!(rows[2], "TARE=RETRY");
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
