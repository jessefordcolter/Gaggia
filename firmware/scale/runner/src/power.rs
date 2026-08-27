//! Power-down and wake configuration.
//!
//! Sequencing lives in `main`'s `power_task`; this module only owns the raw
//! register work, which the typed GPIO API can't express.

use embassy_nrf::pac;
use embassy_nrf::pac::gpio::vals::Sense;

/// The power toggle, named again here because System OFF is configured
/// through the raw PAC and has no view of `main`'s typed `Input`. Must match
/// the pin handed to `power_task`.
const SWITCH_PORT: pac::gpio::Gpio = pac::P1;
const SWITCH_PIN: usize = 4;

/// Arms the switch to wake the chip when it closes, then powers down.
///
/// Never returns: waking from System OFF is a full reset on this part, so the
/// scale comes back through `main` rather than resuming here.
pub fn shut_down() -> ! {
    // DETECT on a low level — the switch pulls to ground when closed.
    SWITCH_PORT
        .pin_cnf(SWITCH_PIN)
        .modify(|w| w.set_sense(Sense::Low));

    pac::POWER.systemoff().write(|w| w.set_systemoff(true));

    // Reached only if System OFF was refused, which USB VBUS or an attached
    // debugger will both do. Idle low-power instead of spinning.
    loop {
        cortex_m::asm::wfe();
    }
}
