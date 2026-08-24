use core::fmt::Write as _;
use embedded_graphics::{
    mono_font::{ascii::FONT_10X20, ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Line, PrimitiveStyle},
    text::{Baseline, Text},
};
use heapless::String;

use crate::calibration::{WizardStep, REFERENCE_MASS_G};
use crate::timer::{ShotTimer, MILLIS_PER_SECOND, SECONDS_PER_MINUTE};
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
pub const RUNNING_MARKER: &str = ".";
pub const UNSETTLED_MARKER: &str = "~";

pub fn draw_normal<D>(
    target: &mut D,
    reading: &Reading,
    timer: &ShotTimer,
    now_ms: u64,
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
    let _ = write!(weight_text, "{:.1}", reading.grams);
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

    let mut time_text: String<MAX_FIELD_CHARS> = String::new();
    let total_seconds = timer.elapsed_ms(now_ms) / MILLIS_PER_SECOND;
    let _ = write!(
        time_text,
        "{}:{:02}",
        total_seconds / SECONDS_PER_MINUTE,
        total_seconds % SECONDS_PER_MINUTE
    );
    Text::with_baseline(
        &time_text,
        Point::new(TIME_ORIGIN_X, VALUE_ORIGIN_Y),
        value_style,
        Baseline::Top,
    )
    .draw(target)?;

    if timer.is_running() {
        Text::with_baseline(
            RUNNING_MARKER,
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
            let _ = write!(rows[1], "RAW {}", reading.filtered);
            let _ = write!(rows[2], "TIMER BTN = CAPTURE");
        }
        WizardStep::AwaitingLoad { zero } => {
            let _ = write!(rows[0], "2/2 ADD {}g", REFERENCE_MASS_G as i32);
            let _ = write!(
                rows[1],
                "RAW {} D{}",
                reading.filtered,
                reading.filtered - zero
            );
            let _ = write!(rows[2], "TIMER BTN = CAPTURE");
        }
        WizardStep::Done {
            counts_per_gram,
            resolution_g,
        } => {
            let _ = write!(rows[0], "COUNTS/GRAM");
            let _ = write!(rows[1], "{:.3}", counts_per_gram);
            let _ = write!(rows[2], "RES {:.4}g", resolution_g);
        }
        WizardStep::Failed(err) => {
            let _ = write!(rows[0], "FAILED");
            let _ = write!(rows[1], "{}", err.as_str());
            let _ = write!(rows[2], "TIMER BTN = RETRY");
        }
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
