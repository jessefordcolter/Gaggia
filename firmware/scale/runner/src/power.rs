use embassy_nrf::gpio::Input;
use embedded_hal_async::digital::Wait;

const PIN_UNUSED: u8 = 0xFF;

pub async fn sleep_when_switch_opens(mut switch: Input<'static>) -> ! {
    loop {
        if switch.is_low() {
            switch.wait_for_high().await;
        }
        log::info!("power switch open; entering System OFF");
        arm_wake_on_low(&switch);
        enter_system_off();
        log::warn!("System OFF did not take effect; debugger attached?");
        switch.wait_for_low().await;
    }
}

// TODO: needs raw PAC access for your embassy-nrf version. Shape, for P1.04:
//   use embassy_nrf::pac;
//   pac::P1.pin_cnf(4).write(|w| { w.set_sense(pac::gpio::vals::Sense::LOW); });
fn arm_wake_on_low(_switch: &Input<'static>) {
    let _ = PIN_UNUSED;
}

// TODO: needs raw PAC access. Shape:
//   embassy_nrf::pac::POWER.systemoff().write(|w| w.set_systemoff(true));
fn enter_system_off() {
    cortex_m::asm::nop();
}
