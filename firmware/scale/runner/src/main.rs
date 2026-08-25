#![no_std]
#![no_main]

mod board;
mod input;
mod power;
mod usb_log;

use app::calibration::{Calibration, CalibrationWizard};
use app::filter::Filter;
use app::timer::ShotTimer;
use app::{ui, AppMode, InputEvent, Reading, UI_REFRESH_HZ};
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_executor::Spawner;
use embassy_futures::select::{select, select3, Either, Either3};
use embassy_nrf::gpio::{Input, Level, Output, OutputDrive, Pull};
use embassy_nrf::peripherals::{TWISPI0, USBD};
use embassy_nrf::twim::{self, Twim};
use embassy_nrf::usb::vbus_detect::HardwareVbusDetect;
use embassy_nrf::usb::{self, Driver as UsbDriver};
use embassy_nrf::{bind_interrupts, Peripherals};
use embassy_sync::blocking_mutex::raw::{CriticalSectionRawMutex, NoopRawMutex};
use embassy_sync::channel::Channel;
use embassy_sync::mutex::Mutex;
use embassy_sync::signal::Signal;
use embassy_time::{Delay, Duration, Instant, Ticker, Timer};
use hx711::{Channel as Hx711Channel, Hx711};
use load_cell::LoadCellAdc;
use log::{info, warn};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306Async};
use static_cell::{ConstStaticCell, StaticCell};

use panic_reset as _;

const COUNTS_PER_GRAM: f32 = 420.0; // placeholder — replace after calibration wizard
const INPUT_QUEUE_DEPTH: usize = 4;
const I2C_FREQUENCY: twim::Frequency = twim::Frequency::K400;
const RAW_LOG_INTERVAL: u32 = 10;
const USB_ENUMERATION_GRACE: Duration = Duration::from_secs(2);

// Onboard LED, driven from ui_task: a brief heartbeat pulse during normal
// operation (proof the executor is alive), solid on if the OLED failed to
// init (the one failure mode the display itself can never report).
const HEARTBEAT_PERIOD_MS: u64 = 3000;
const HEARTBEAT_PULSE_MS: u64 = 80;

bind_interrupts!(struct Irqs {
    TWISPI0 => twim::InterruptHandler<TWISPI0>;
    USBD => usb::InterruptHandler<USBD>;
    CLOCK_POWER => usb::vbus_detect::InterruptHandler;
});

static READING: Signal<CriticalSectionRawMutex, Reading> = Signal::new();
static TARE_REQUEST: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static SLOPE_UPDATE: Signal<CriticalSectionRawMutex, f32> = Signal::new();
static INPUT_EVENTS: Channel<CriticalSectionRawMutex, InputEvent, INPUT_QUEUE_DEPTH> =
    Channel::new();

type SharedI2c = Mutex<NoopRawMutex, Twim<'static>>;
static I2C_BUS: StaticCell<SharedI2c> = StaticCell::new();
static I2C_TX_RAM_BUFFER: ConstStaticCell<[u8; 16]> = ConstStaticCell::new([0; 16]);

type LoadCellHx711 = Hx711<Input<'static>, Output<'static>, Delay>;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p: Peripherals = embassy_nrf::init(Default::default());

    let usb_driver = UsbDriver::new(p.USBD, Irqs, HardwareVbusDetect::new(Irqs));
    spawner.spawn(usb_log::logger_task(usb_driver).unwrap());

    let led = Output::new(p.P0_15, Level::Low, OutputDrive::Standard);

    let i2c = Twim::new(
        p.TWISPI0,
        Irqs,
        p.P0_22,
        p.P0_24,
        {
            let mut cfg = twim::Config::default();
            cfg.frequency = I2C_FREQUENCY;
            cfg
        },
        I2C_TX_RAM_BUFFER.take(),
    );

    let i2c_bus: &'static SharedI2c = I2C_BUS.init(Mutex::new(i2c));

    let adc = Hx711::new(
        Input::new(p.P0_17, Pull::None),
        Output::new(p.P0_20, Level::Low, OutputDrive::Standard),
        Delay,
        Hx711Channel::AGain128,
    );

    let tare_button = input::DebouncedButton::new(Input::new(p.P1_00, Pull::Up));
    let timer_button = input::DebouncedButton::new(Input::new(p.P0_11, Pull::Up));
    let power_switch = Input::new(p.P1_04, Pull::Up);

    spawner.spawn(load_cell_task(adc).unwrap());
    spawner.spawn(ui_task(I2cDevice::new(i2c_bus), led).unwrap());
    spawner.spawn(input_task(tare_button, timer_button).unwrap());
    spawner.spawn(power_task(power_switch).unwrap());
}

#[embassy_executor::task]
async fn load_cell_task(mut adc: LoadCellHx711) {
    let mut filter = Filter::new();
    let mut calibration = Calibration::new(COUNTS_PER_GRAM);
    let mut samples: u32 = 0;

    Timer::after(USB_ENUMERATION_GRACE).await;
    info!("scale up; counts/gram = {}", COUNTS_PER_GRAM);

    for _ in 0..<LoadCellHx711 as LoadCellAdc>::SETTLING_SAMPLES {
        let _ = adc.read_sample().await;
    }

    loop {
        let raw = match adc.read_sample().await {
            Ok(raw) => raw,
            Err(e) => {
                warn!("adc read failed: {:?}", e);
                continue;
            }
        };

        let filtered = filter.push(raw) as i32;

        if let Some(slope) = SLOPE_UPDATE.try_take() {
            calibration.set_counts_per_gram(slope);
            info!("slope updated to {}", slope);
        }

        if TARE_REQUEST.signaled() && filter.is_settled() {
            TARE_REQUEST.reset();
            calibration.tare(filtered);
            info!("tare at {} counts", calibration.zero_counts());
        }

        let reading = Reading {
            raw,
            filtered,
            grams: calibration.to_grams(filtered),
            settled: filter.is_settled(),
        };

        samples = samples.wrapping_add(1);
        if samples % RAW_LOG_INTERVAL == 0 {
            info!(
                "raw={} filt={} g={:.2} zero={}",
                reading.raw,
                reading.filtered,
                reading.grams,
                calibration.zero_counts()
            );
        }

        READING.signal(reading);
    }
}

#[embassy_executor::task]
async fn ui_task(i2c: I2cDevice<'static, NoopRawMutex, Twim<'static>>, mut led: Output<'static>) {
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306Async::new(interface, DisplaySize128x32, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    let oled_failed = display.init().await.is_err();
    if oled_failed {
        warn!("oled init failed");
        led.set_high(); // solid on: OLED failed to init, stays on permanently
    }

    let mut timer = ShotTimer::new();
    let mut wizard = CalibrationWizard::new();
    let mut mode = AppMode::Normal;
    let mut reading = Reading::default();
    let mut ticker = Ticker::every(Duration::from_hz(UI_REFRESH_HZ as u64));

    let mut heartbeat_lit = false;
    let mut next_heartbeat = Instant::now() + Duration::from_millis(HEARTBEAT_PERIOD_MS);

    loop {
        match select3(READING.wait(), INPUT_EVENTS.receive(), ticker.next()).await {
            Either3::First(new_reading) => reading = new_reading,
            Either3::Second(event) => {
                handle_event(event, &mut mode, &mut timer, &mut wizard, &reading)
            }
            Either3::Third(()) => {}
        }

        if !oled_failed && Instant::now() >= next_heartbeat {
            heartbeat_lit = !heartbeat_lit;
            if heartbeat_lit {
                led.set_high();
                next_heartbeat = Instant::now() + Duration::from_millis(HEARTBEAT_PULSE_MS);
            } else {
                led.set_low();
                next_heartbeat = Instant::now()
                    + Duration::from_millis(HEARTBEAT_PERIOD_MS - HEARTBEAT_PULSE_MS);
            }
        }

        display.clear_buffer();
        let now_ms = Instant::now().as_millis();
        let drawn = match mode {
            AppMode::Normal => ui::draw_normal(&mut display, &reading, &timer, now_ms),
            AppMode::Calibration => ui::draw_calibration(&mut display, &reading, wizard.step()),
        };
        if drawn.is_ok() {
            let _ = display.flush().await;
        }
    }
}

fn handle_event(
    event: InputEvent,
    mode: &mut AppMode,
    timer: &mut ShotTimer,
    wizard: &mut CalibrationWizard,
    reading: &Reading,
) {
    match (*mode, event) {
        (_, InputEvent::TareLong) => {
            *mode = match *mode {
                AppMode::Normal => {
                    wizard.reset();
                    AppMode::Calibration
                }
                AppMode::Calibration => {
                    if let Some(slope) = wizard.result() {
                        SLOPE_UPDATE.signal(slope);
                    }
                    AppMode::Normal
                }
            };
        }
        (AppMode::Normal, InputEvent::TareShort) => TARE_REQUEST.signal(()),
        (AppMode::Normal, InputEvent::TimerPress) => timer.press(Instant::now().as_millis()),
        (AppMode::Calibration, InputEvent::TimerPress) => wizard.advance(reading.filtered),
        (AppMode::Calibration, InputEvent::TareShort) => {}
    }
}

#[embassy_executor::task]
async fn input_task(
    mut tare: input::DebouncedButton<'static>,
    mut shot: input::DebouncedButton<'static>,
) {
    loop {
        match select(tare.wait_for_press_kind(), shot.wait_for_press()).await {
            Either::First(input::PressKind::Short) => {
                let _ = INPUT_EVENTS.try_send(InputEvent::TareShort);
            }
            Either::First(input::PressKind::Long) => {
                let _ = INPUT_EVENTS.try_send(InputEvent::TareLong);
            }
            Either::Second(()) => {
                let _ = INPUT_EVENTS.try_send(InputEvent::TimerPress);
                shot.wait_for_release().await;
            }
        }
    }
}

#[embassy_executor::task]
async fn power_task(switch: Input<'static>) {
    power::sleep_when_switch_opens(switch).await
}
