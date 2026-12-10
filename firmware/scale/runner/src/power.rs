//! Power-down and wake configuration.
//!
//! Owns only the raw register work that the typed GPIO API can't express;
//! the sequencing (farewell, grace period) lives in `main`'s `power_task`.

use embassy_nrf::pac;
use embassy_nrf::pac::gpio::vals::{Detectmode, Sense};

/// Pin counts per port on this part. P0 is a full 32; P1 is half-width.
const P0_PINS: usize = 32;
const P1_PINS: usize = 16;

/// Writing ones to `LATCH` clears the corresponding latched DETECT bits.
const LATCH_CLEAR_ALL: u32 = u32::MAX;

/// Arms `wake_pin` on `wake_port` to wake the chip when it goes low, then
/// powers down.
///
/// Returns only if System OFF was **refused** — USB VBUS and an attached
/// debugger both do this. Callers must treat a return as "still running";
/// halting here would strand the board with no way back, which is exactly
/// what a bench session with USB plugged in looks like.
///
/// On success this never returns: waking from System OFF is a full reset on
/// this part, so the scale comes back through `main`.
pub fn shut_down(wake_port: pac::gpio::Gpio, wake_pin: usize) {
    // DETECT is the OR of *every* pin whose SENSE is enabled and currently
    // matches. Embassy's async GPIO waits leave SENSE armed on whatever pin
    // they're parked on, so at this moment the HX711's DOUT is very likely
    // sensing low — and the HX711 is still powered, pulsing DOUT ~80x a
    // second. Leaving that armed wakes the chip within milliseconds of
    // powering down, which reads as "it shut off and then rebooted".
    //
    // TODO: revisit once the HX711 and OLED sit on a switched high-side rail.
    // Cutting their power removes the pin that does the waking, and this
    // blanket disarm may then be reducible to just clearing the latch.
    for pin in 0..P0_PINS {
        pac::P0
            .pin_cnf(pin)
            .modify(|w| w.set_sense(Sense::Disabled));
    }
    for pin in 0..P1_PINS {
        pac::P1
            .pin_cnf(pin)
            .modify(|w| w.set_sense(Sense::Disabled));
    }

    // Embassy runs the ports in LDETECT mode, where detect events latch. A
    // stale latch bit holds DETECT asserted regardless of pin state, so the
    // disarm above is only half the job.
    pac::P0
        .latch()
        .write_value(pac::gpio::regs::Latch(LATCH_CLEAR_ALL));
    pac::P1
        .latch()
        .write_value(pac::gpio::regs::Latch(LATCH_CLEAR_ALL));

    // ...and hand DETECT back to the pins. System OFF wakes on the plain
    // DETECT signal, which in LDETECT mode is routed through the latch rather
    // than "directly connected to PIN DETECT signals" — so with LDETECT left
    // on, closing the switch sets a latch bit that nothing is watching and the
    // scale never wakes. Embassy only needs LDETECT for its async GPIO waits,
    // and none of those survive a power-down.
    pac::P0
        .detectmode()
        .write(|w| w.set_detectmode(Detectmode::Default));
    pac::P1
        .detectmode()
        .write(|w| w.set_detectmode(Detectmode::Default));

    // Now the only pin that can assert DETECT is the switch, sensing the low
    // it will be driven to when closed again.
    wake_port
        .pin_cnf(wake_pin)
        .modify(|w| w.set_sense(Sense::Low));

    pac::POWER.systemoff().write(|w| w.set_systemoff(true));
}
