#![no_std]
#![no_main]

mod input;
mod persist;
mod power;
mod usb_log;

use core::sync::atomic::{AtomicBool, Ordering};

use app::calibration::{Calibration, CalibrationWizard, WizardStep};
use app::estimator::WeightEstimator;
use app::flow::FlowMeter;
use app::statistics::trimmed_mean;
use app::timer::ShotTimer;
use app::{ui, AppMode, InputEvent, Reading, TRUSTED_UNCERTAINTY_G, UI_REFRESH_HZ};
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_executor::Spawner;
use embassy_futures::select::{select, select4, Either, Either4};
use embassy_nrf::gpio::{Input, Level, Output, OutputDrive, Pull};
use embassy_nrf::nvmc::Nvmc;
use embassy_nrf::peripherals::{TWISPI0, USBD};
use embassy_nrf::twim::{self, Twim};
use embassy_nrf::usb::vbus_detect::HardwareVbusDetect;
use embassy_nrf::usb::{self, Driver as UsbDriver};
use embassy_nrf::{bind_interrupts, pac, Peripherals};
use embassy_sync::blocking_mutex::raw::{CriticalSectionRawMutex, NoopRawMutex};
use embassy_sync::channel::Channel;
use embassy_sync::mutex::Mutex;
use embassy_sync::signal::Signal;
use embassy_time::{Delay, Duration, Instant, Ticker, Timer};
use hx711::{Channel as Hx711Channel, Hx711};
use load_cell::{LoadCellAdc, RawCounts};
use log::{info, warn};
use ssd1306::mode::BufferedGraphicsModeAsync;
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306Async};
use static_cell::{ConstStaticCell, StaticCell};

use panic_reset as _;

const COUNTS_PER_GRAM: f32 = 420.0; // placeholder — replace after calibration wizard
const INPUT_QUEUE_DEPTH: usize = 4;
const I2C_FREQUENCY: twim::Frequency = twim::Frequency::K400;
const USB_ENUMERATION_GRACE: Duration = Duration::from_secs(2);
const LOG_INTERVAL: Duration = Duration::from_secs(1);

// Onboard LED, driven from ui_task: a brief heartbeat pulse during normal
// operation (proof the executor is alive), solid on if the OLED failed to
// init (the one failure mode the display itself can never report).
const HEARTBEAT_PERIOD_MS: u64 = 3000;
const HEARTBEAT_PULSE_MS: u64 = 80;

// Smallest change that repaints the weight. Without it the last digit
// flickers on noise that is genuinely below the display's resolution; the
// band tracks the precision actually being shown.
const DEADBAND_COARSE_G: f32 = 0.05;
const DEADBAND_FINE_G: f32 = 0.005;

/// Written to the retained `GPREGRET` register before a reset to ask the
/// Adafruit bootloader to stay in UF2 mode instead of chaining to the app.
const BOOTLOADER_MAGIC: u8 = 0x57;

/// Longest the farewell animation may hold up power-down. A wedged display
/// must never keep the scale switched on.
const SHUTDOWN_GRACE: Duration = Duration::from_millis(2_500);
/// Frame interval for the farewell. Faster than the UI tick because a full
/// panel flush is only a few milliseconds and the motion should look smooth.
const GOODBYE_FRAME: Duration = Duration::from_millis(30);

// Zero-tracking: creep and thermal drift walk the zero point by tenths of a
// gram over minutes, which is far more than the scale's own resolution. While
// the pan is settled and reading near zero, the zero point is crept toward the
// current estimate so the display stays honest without re-taring.
//
// Rate-limited and window-limited so it can only ever cancel drift, never a
// real pour: a pour leaves the window within a fraction of a second, and even
// inside it the correction is ~40x slower than the slowest useful pour.
const ZERO_TRACK_WINDOW_G: f32 = 0.5;
const ZERO_TRACK_RATE_G_S: f32 = 0.05;
/// Nominal ADC rate, used only to convert the per-second tracking limit into a
/// per-sample one. Being wrong here just scales the tracking speed slightly;
/// it can't break correctness.
const SAMPLE_RATE_HZ_ESTIMATE: f32 = 80.0;
/// Tracking is suspended outright while a shot is timed — the one situation
/// where slowly eating weight would corrupt the measurement that matters.
static SHOT_RUNNING: AtomicBool = AtomicBool::new(false);

// Captures are bounded by wall-clock time, not sample count: what they're
// defending against is a gust or a knock, and those last for a duration
// regardless of how fast the ADC happens to be clocked. This also keeps the
// feel identical whether the HX711's RATE pin selects 10 or 80 SPS.
const TARE_WINDOW: Duration = Duration::from_millis(1_000);
const CALIBRATION_WINDOW: Duration = Duration::from_millis(3_000);
/// Sized for the fastest rate over the longest window (80 SPS × 3 s), rounded
/// up. A slower rate simply fills less of it.
const CAPTURE_BUFFER: usize = 256;
/// Below this a batch is reported as failed rather than averaged from
/// whatever few reads landed. Comfortably met even at 10 SPS in a 1 s window.
const MIN_CAPTURE_SAMPLES: usize = 5;

/// Which one-shot capture a request is for. Both take the same trimmed-mean
/// batch; they differ in how long they sample and what's done with the result.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureKind {
    Tare,
    Calibration,
}

impl CaptureKind {
    const fn window(self) -> Duration {
        match self {
            Self::Tare => TARE_WINDOW,
            Self::Calibration => CALIBRATION_WINDOW,
        }
    }
}

bind_interrupts!(struct Irqs {
    TWISPI0 => twim::InterruptHandler<TWISPI0>;
    USBD => usb::InterruptHandler<USBD>;
    CLOCK_POWER => usb::vbus_detect::InterruptHandler;
});

static READING: Signal<CriticalSectionRawMutex, Reading> = Signal::new();
// ui_task asks load_cell_task (which owns the ADC) to run a capture; the
// averaged counts come back on CAPTURE_RESULT, or None if too few reads
// succeeded to trust the batch.
/// Raised when the power switch opens, so the UI can say goodbye before the
/// chip powers down; answered by `SHUTDOWN_DONE`.
static SHUTDOWN: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static SHUTDOWN_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();

static CAPTURE_REQUEST: Signal<CriticalSectionRawMutex, CaptureKind> = Signal::new();
static CAPTURE_RESULT: Signal<CriticalSectionRawMutex, Option<RawCounts>> = Signal::new();
// (counts_per_gram, zero_counts) — bundled so a finished calibration is
// applied to the live scale atomically, never with one field updated and
// not the other.
static CALIBRATION_UPDATE: Signal<CriticalSectionRawMutex, (f32, RawCounts)> = Signal::new();
static INPUT_EVENTS: Channel<CriticalSectionRawMutex, InputEvent, INPUT_QUEUE_DEPTH> =
    Channel::new();

type SharedI2c = Mutex<NoopRawMutex, Twim<'static>>;
static I2C_BUS: StaticCell<SharedI2c> = StaticCell::new();
static I2C_TX_RAM_BUFFER: ConstStaticCell<[u8; 16]> = ConstStaticCell::new([0; 16]);

type LoadCellHx711 = Hx711<Input<'static>, Output<'static>, Delay>;

/// The panel, spelled out once so functions can borrow it without a pile of
/// generic bounds.
type Panel = Ssd1306Async<
    I2CInterface<I2cDevice<'static, NoopRawMutex, Twim<'static>>>,
    DisplaySize128x32,
    BufferedGraphicsModeAsync<DisplaySize128x32>,
>;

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

    let mut nvmc = Nvmc::new(p.NVMC);
    let (initial_counts_per_gram, initial_zero_counts) = match persist::load(&mut nvmc) {
        Some((counts_per_gram, zero_counts)) => {
            info!(
                "loaded saved calibration: {} counts/gram, zero={}",
                counts_per_gram, zero_counts
            );
            (counts_per_gram, zero_counts)
        }
        None => {
            info!("no saved calibration; using placeholder {}", COUNTS_PER_GRAM);
            (COUNTS_PER_GRAM, 0)
        }
    };

    spawner.spawn(
        load_cell_task(adc, nvmc, initial_counts_per_gram, initial_zero_counts).unwrap(),
    );
    spawner.spawn(ui_task(I2cDevice::new(i2c_bus), led).unwrap());
    spawner.spawn(input_task(tare_button, timer_button).unwrap());
    spawner.spawn(power_task(power_switch).unwrap());
}

#[embassy_executor::task]
async fn load_cell_task(
    mut adc: LoadCellHx711,
    mut nvmc: Nvmc<'static>,
    initial_counts_per_gram: f32,
    initial_zero_counts: RawCounts,
) {
    let mut calibration = Calibration::new(initial_counts_per_gram);
    calibration.tare(initial_zero_counts as f32);
    let mut estimator = WeightEstimator::new();
    let mut flow = FlowMeter::new();
    let mut batch = [0 as RawCounts; CAPTURE_BUFFER];
    let mut last = Reading::default();
    let mut next_log = Instant::now();

    Timer::after(USB_ENUMERATION_GRACE).await;
    info!("scale up; counts/gram = {}", initial_counts_per_gram);

    for _ in 0..<LoadCellHx711 as LoadCellAdc>::SETTLING_SAMPLES {
        let _ = adc.read_sample().await;
    }

    loop {
        // A capture preempts live sampling: the ADC can only do one at a
        // time, and a capture wants a clean dedicated batch anyway. Mark the
        // live value stale first so the UI can say so instead of appearing
        // frozen for the length of the batch.
        if let Some(kind) = CAPTURE_REQUEST.try_take() {
            // A settled estimate is already tighter than any fresh capture
            // window — it has been averaging for seconds — so taring from it
            // is both instant and more accurate. It also keeps the filter's
            // convergence, since only the zero moves and the estimate itself
            // stays valid; a blocking capture would throw that away.
            let tolerance = calibration.counts_for(TRUSTED_UNCERTAINTY_G);
            if kind == CaptureKind::Tare && estimator.is_trusted_to(tolerance) {
                let counts = estimator.value();
                calibration.tare(counts);
                info!("tare from settled estimate at {} counts", counts);
                CAPTURE_RESULT.signal(Some(counts as RawCounts));
                continue;
            }

            last.settled = false;
            READING.signal(last);

            let counts = capture(&mut adc, &mut batch, kind.window()).await;
            if let (CaptureKind::Tare, Some(counts)) = (kind, counts) {
                calibration.tare(counts as f32);
                info!("tare at {} counts", counts);
            }
            // Counts from before the capture are seconds stale by now, and a
            // tare has just moved the zero underneath them.
            estimator.reset();
            flow.reset();
            CAPTURE_RESULT.signal(counts);
            continue;
        }

        if let Some((slope, zero)) = CALIBRATION_UPDATE.try_take() {
            calibration.set_counts_per_gram(slope);
            calibration.tare(zero as f32);
            persist::store(&mut nvmc, slope, zero);
            // The counts-to-grams mapping just moved; anything the estimator
            // and flow meter hold predates it.
            estimator.reset();
            flow.reset();
            info!("calibration saved: {} counts/gram, zero={}", slope, zero);
        }

        // Live tier: the adaptive estimator smooths hard while the pan is
        // still and loosens the moment weight starts moving, so precision
        // when parked costs nothing mid-pour.
        let raw = match adc.read_sample().await {
            Ok(raw) => raw,
            Err(e) => {
                warn!("adc read failed: {:?}", e);
                continue;
            }
        };

        let estimate = estimator.update(raw);
        let grams = calibration.to_grams(estimate);

        // Creep back toward zero only when the pan is genuinely idle: settled,
        // near zero, and not mid-shot.
        if !estimator.is_moving()
            && !SHOT_RUNNING.load(Ordering::Relaxed)
            && grams.abs() < ZERO_TRACK_WINDOW_G
        {
            let step = calibration.counts_for(ZERO_TRACK_RATE_G_S) / SAMPLE_RATE_HZ_ESTIMATE;
            let error = estimate - calibration.zero_counts();
            calibration.nudge_zero(error.clamp(-step, step));
        }

        let now_ms = Instant::now().as_millis();
        // Re-derive after any zero nudge so the displayed value matches the
        // zero point actually in force this sample.
        let grams = calibration.to_grams(estimate);
        last = Reading {
            raw,
            grams,
            flow_g_s: flow.update(grams, now_ms),
            // The uncertainty threshold is in grams; the estimator works in
            // counts, so convert rather than comparing across units.
            precise: estimator.is_trusted_to(calibration.counts_for(TRUSTED_UNCERTAINTY_G)),
            settled: true,
        };

        // Rate-independent, so switching the HX711's RATE pin doesn't turn
        // this into a firehose.
        if Instant::now() >= next_log {
            next_log = Instant::now() + LOG_INTERVAL;
            info!(
                "raw={} g={:.2} zero={}",
                last.raw,
                last.grams,
                calibration.zero_counts()
            );
        }

        READING.signal(last);
    }
}

/// Samples for `window` (or until `batch` is full) and reduces the result to
/// one outlier-resistant value. Returns `None` if too few reads landed for the
/// result to be trustworthy.
///
/// Each read races the deadline, so a wedged ADC ends the capture instead of
/// hanging the task forever.
async fn capture(
    adc: &mut LoadCellHx711,
    batch: &mut [RawCounts],
    window: Duration,
) -> Option<RawCounts> {
    let deadline = Instant::now() + window;
    let mut filled = 0;

    while filled < batch.len() {
        match select(adc.read_sample(), Timer::at(deadline)).await {
            Either::First(Ok(raw)) => {
                batch[filled] = raw;
                filled += 1;
            }
            Either::First(Err(e)) => warn!("adc read failed during capture: {:?}", e),
            Either::Second(()) => break,
        }
    }

    if filled < MIN_CAPTURE_SAMPLES {
        warn!("capture aborted: only {} samples", filled);
        return None;
    }
    trimmed_mean(&mut batch[..filled])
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
    let mut pending_capture: Option<CaptureKind> = None;
    let mut show_flow = false;
    // What the panel is actually displaying, held against the deadband so
    // sub-resolution wobble doesn't repaint the digits.
    let mut shown = Reading::default();

    loop {
        // Only the ticker triggers a redraw. Readings and input events update
        // state and loop straight back: a full 128x32 flush is milliseconds of
        // I2C, so redrawing per reading would leave the bus (and the CPU)
        // saturated at the higher ADC rates for no visible benefit.
        match select4(
            READING.wait(),
            INPUT_EVENTS.receive(),
            CAPTURE_RESULT.wait(),
            ticker.next(),
        )
        .await
        {
            Either4::First(new_reading) => {
                reading = new_reading;
                continue;
            }
            Either4::Second(event) => {
                handle_event(
                    event,
                    &mut mode,
                    &mut timer,
                    &mut wizard,
                    &mut pending_capture,
                    &mut show_flow,
                );
                continue;
            }
            Either4::Third(result) => {
                // A failed capture just clears the pending state — the wizard
                // stays put so the same step can be retried.
                if let (Some(CaptureKind::Calibration), Some(counts)) = (pending_capture, result) {
                    wizard.advance(counts);
                }
                pending_capture = None;
                continue;
            }
            Either4::Fourth(()) => {}
        }

        if SHUTDOWN.try_take().is_some() {
            say_goodbye(&mut display, &mut led).await;
            SHUTDOWN_DONE.signal(());
            // Power is about to go; stop touching the panel either way.
            core::future::pending::<()>().await;
        }

        // Solid-on already means "OLED failed", so don't pulse over it.
        if !oled_failed && Instant::now() >= next_heartbeat {
            heartbeat_lit = !heartbeat_lit;
            led.set_level(heartbeat_lit.into());
            let hold = if heartbeat_lit {
                HEARTBEAT_PULSE_MS
            } else {
                HEARTBEAT_PERIOD_MS - HEARTBEAT_PULSE_MS
            };
            next_heartbeat = Instant::now() + Duration::from_millis(hold);
        }

        // Flow is only meaningful against a running shot; if the timer is
        // stopped there is nothing to pour against, so fall back to the clock.
        show_flow &= timer.is_running();

        // Derived every tick rather than latched on the press that started the
        // shot: a latch would stick if the mode changed mid-shot.
        SHOT_RUNNING.store(timer.is_running(), Ordering::Relaxed);

        // Hold the displayed weight until it moves by more than the precision
        // currently on screen is able to express.
        let deadband = if shown.precise {
            DEADBAND_FINE_G
        } else {
            DEADBAND_COARSE_G
        };
        if (reading.grams - shown.grams).abs() >= deadband
            || reading.precise != shown.precise
            || reading.settled != shown.settled
        {
            shown = reading;
        } else {
            // Flow and weight repaint on different cadences; keep the flow
            // figure current even while the weight is held.
            shown.flow_g_s = reading.flow_g_s;
        }

        display.clear_buffer();
        let now_ms = Instant::now().as_millis();
        let drawn = match mode {
            AppMode::Normal => ui::draw_normal(&mut display, &shown, &timer, now_ms, show_flow),
            // The wizard shows raw counts so the operator can watch them
            // stop moving before capturing — deliberately not deadbanded,
            // since a held number looks identical to a steady one.
            AppMode::Calibration => ui::draw_calibration(&mut display, &reading, wizard.step()),
        };
        if drawn.is_ok() {
            let _ = display.flush().await;
        }
    }
}

/// Plays the farewell, then blanks the panel and the status LED.
async fn say_goodbye(display: &mut Panel, led: &mut Output<'static>) {
    let started = Instant::now();
    loop {
        let elapsed = (Instant::now() - started).as_millis();
        if elapsed > ui::GOODBYE_DURATION_MS {
            break;
        }
        display.clear_buffer();
        if ui::draw_goodbye(display, elapsed).is_ok() {
            let _ = display.flush().await;
        }
        Timer::after(GOODBYE_FRAME).await;
    }

    display.clear_buffer();
    let _ = display.flush().await;
    led.set_low();
}

fn handle_event(
    event: InputEvent,
    mode: &mut AppMode,
    timer: &mut ShotTimer,
    wizard: &mut CalibrationWizard,
    pending_capture: &mut Option<CaptureKind>,
    show_flow: &mut bool,
) {
    // Ignore new capture requests while one is already running; the ADC is
    // busy and the button press would otherwise queue up behind it.
    let mut request = |kind: CaptureKind| {
        if pending_capture.is_none() {
            *pending_capture = Some(kind);
            CAPTURE_REQUEST.signal(kind);
        }
    };

    match (*mode, event) {
        (_, InputEvent::TareLong) => {
            *mode = match *mode {
                AppMode::Normal => {
                    wizard.reset();
                    AppMode::Calibration
                }
                AppMode::Calibration => {
                    if let Some((slope, zero)) = wizard.result() {
                        CALIBRATION_UPDATE.signal((slope, zero));
                    }
                    AppMode::Normal
                }
            };
        }
        // Tare means two different things depending on whether a shot is
        // running. Mid-shot it toggles the flow readout — a tare there would
        // blank the reading for a second at the worst possible moment.
        (AppMode::Normal, InputEvent::TareShort) => {
            if timer.is_running() {
                *show_flow = !*show_flow;
            } else {
                request(CaptureKind::Tare);
            }
        }
        (AppMode::Normal, InputEvent::TimerPress) => timer.press(Instant::now().as_millis()),
        (AppMode::Normal, InputEvent::TimerLong) => timer.reset(),
        // In the wizard, tare advances and timer picks the reference mass —
        // the opposite of normal mode, where tare is the destructive action.
        (AppMode::Calibration, InputEvent::TareShort) => match wizard.step() {
            // The two capture steps sample the cell; on the terminal steps
            // the button just restarts the wizard, with nothing to measure.
            WizardStep::AwaitingZero | WizardStep::AwaitingLoad { .. } => {
                request(CaptureKind::Calibration)
            }
            WizardStep::Done { .. } | WizardStep::Failed(_) => wizard.reset(),
        },
        (AppMode::Calibration, InputEvent::TimerPress) => wizard.cycle_reference(),
        // Nothing to reset in the wizard; tare drives it and long-press tare
        // is the way out.
        (AppMode::Calibration, InputEvent::TimerLong) => {}
    }
}

#[embassy_executor::task]
async fn input_task(
    mut tare: input::DebouncedButton<'static>,
    mut shot: input::DebouncedButton<'static>,
) {
    loop {
        match select(tare.wait_for_press_kind(), shot.wait_for_press_kind()).await {
            Either::First(kind) => {
                // Both down is its own gesture, not a tare that happens to
                // overlap a timer press. An abandoned attempt is swallowed
                // rather than falling through to either button's action.
                if shot.is_pressed() {
                    if input::held_together(&tare, &shot).await {
                        reboot_to_bootloader();
                    }
                    continue;
                }
                let event = match kind {
                    input::PressKind::Short => InputEvent::TareShort,
                    input::PressKind::Long => InputEvent::TareLong,
                };
                let _ = INPUT_EVENTS.try_send(event);
            }
            Either::Second(kind) => {
                if tare.is_pressed() {
                    if input::held_together(&tare, &shot).await {
                        reboot_to_bootloader();
                    }
                    continue;
                }
                let event = match kind {
                    input::PressKind::Short => InputEvent::TimerPress,
                    input::PressKind::Long => InputEvent::TimerLong,
                };
                let _ = INPUT_EVENTS.try_send(event);
            }
        }
    }
}

/// Reboots into the UF2 bootloader instead of the application.
///
/// `GPREGRET` survives a soft reset, so the bootloader reads the magic on the
/// way back up and stops there rather than chaining onward — the software
/// equivalent of double-tapping a reset button this board doesn't have.
fn reboot_to_bootloader() -> ! {
    info!("rebooting to bootloader");
    pac::POWER
        .gpregret()
        .write(|w| w.set_gpregret(BOOTLOADER_MAGIC));
    cortex_m::peripheral::SCB::sys_reset()
}

#[embassy_executor::task]
async fn power_task(mut switch: Input<'static>) {
    loop {
        // Deliberately edge-triggered, not level-triggered: acting on the
        // level at boot would shut the scale down instantly if the switch
        // were miswired or left floating, which reads as a dead board.
        switch.wait_for_rising_edge().await;
        Timer::after(input::DEBOUNCE).await;
        if switch.is_low() {
            continue;
        }

        info!("power switch opened; shutting down");
        SHUTDOWN.signal(());
        let _ = select(SHUTDOWN_DONE.wait(), Timer::after(SHUTDOWN_GRACE)).await;
        power::shut_down();
    }
}
