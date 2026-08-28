//! Firmware entry point: the only place that knows this is an nRF52840.
//!
//! `main` is pure wiring — it takes the peripherals, builds each device, reads
//! the saved calibration out of flash, spawns four tasks, and then does
//! nothing. Everything after that is those tasks talking through the signals
//! declared below.
//!
//! ```text
//! load_cell_task  owns the HX711 and the calibration. Samples continuously,
//!                 publishes READING, and runs tare/calibration captures.
//! ui_task         owns the OLED and the status LED. Holds all screen state,
//!                 redraws on its own 20 Hz tick, and interprets buttons.
//! input_task      owns the two buttons. Turns edges into InputEvents and
//!                 recognises the two-button bootloader gesture.
//! power_task      owns the power switch. Runs the farewell and System OFF.
//! ```
//!
//! Signals carry events between them; `SHOT_RUNNING` is the sole shared level
//! flag, and the reason it is an exception is documented at its definition.

#![no_std]
#![no_main]

mod input;
mod persist;
mod power;

use core::sync::atomic::{AtomicBool, Ordering};

use app::calibration::{Calibration, CalibrationWizard, WizardStep};
use app::estimator::WeightEstimator;
use app::flow::FlowMeter;
use app::statistics::trimmed_mean;
use app::timer::ShotTimer;
use app::{ui, InputEvent, Reading, TRUSTED_UNCERTAINTY_G, UI_REFRESH_HZ};
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_executor::Spawner;
use embassy_futures::select::{select, select4, Either, Either4};
use embassy_nrf::gpio::{Input, Level, Output, OutputDrive, Pull};
use embassy_nrf::nvmc::Nvmc;
use embassy_nrf::peripherals::TWISPI0;
use embassy_nrf::twim::{self, Twim};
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

/// Fallback slope used only when flash holds no saved calibration. Measured
/// on this build's 1 kg cell; a different cell will differ by roughly the
/// ratio of their rated capacities, so recalibrate rather than trusting this.
const COUNTS_PER_GRAM: f32 = 2_416.0;
/// Button events buffered between `input_task` and `ui_task`. Deep enough to
/// absorb a burst of presses while the UI is mid-flush; presses beyond it are
/// dropped rather than queued into a backlog the user has stopped expecting.
const INPUT_QUEUE_DEPTH: usize = 4;
const I2C_FREQUENCY: twim::Frequency = twim::Frequency::K400;
const LOG_INTERVAL: Duration = Duration::from_secs(1);

// Onboard LED, driven from ui_task: a brief heartbeat pulse during normal
// operation (proof the executor is alive), solid on if the OLED failed to
// init (the one failure mode the display itself can never report).
const HEARTBEAT_PERIOD_MS: u64 = 3000;
const HEARTBEAT_PULSE_MS: u64 = 80;

// Repaint hysteresis. The weight is held until it moves by half of the
// smallest digit currently on screen — without this the last digit flickers on
// noise below the display's own resolution. Derived from the step rather than
// written out, so changing displayed precision can't leave the band behind.
const DEADBAND_FRACTION_OF_STEP: f32 = 0.5;
const DEADBAND_COARSE_G: f32 = ui::COARSE_STEP_G * DEADBAND_FRACTION_OF_STEP;
const DEADBAND_FINE_G: f32 = ui::FINE_STEP_G * DEADBAND_FRACTION_OF_STEP;

// The power switch, in both the forms the firmware needs it. The typed
// peripheral drives the async waits; the raw port and pin arm System OFF
// through the PAC, which has no view of the typed pin. They must agree, so
// they are declared together rather than in separate files.
const POWER_SWITCH_PORT: pac::gpio::Gpio = pac::P1;
const POWER_SWITCH_PIN: usize = 4;

/// Written to the retained `GPREGRET` register before a reset to ask the
/// Adafruit bootloader to stay in UF2 mode instead of chaining to the app.
const BOOTLOADER_MAGIC: u8 = 0x57;

/// Longest the farewell animation may hold up power-down. A wedged display
/// must never keep the scale switched on.
const SHUTDOWN_GRACE: Duration = Duration::from_millis(2_500);
/// Parking the ADC is a couple of register writes; this only exists so a
/// capture in flight can't stall the whole shutdown.
const ADC_PARK_GRACE: Duration = Duration::from_millis(200);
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
const MILLIS_PER_SECOND: f32 = 1_000.0;
/// Tracking is suspended outright while a shot is timed — the one situation
/// where slowly eating weight would corrupt the measurement that matters.
static SHOT_RUNNING: AtomicBool = AtomicBool::new(false);

// Captures are bounded by wall-clock time, not sample count: what they're
// defending against is a gust or a knock, and those last for a duration
// regardless of how fast the ADC happens to be clocked. This also keeps the
// feel identical whether the HX711's RATE pin selects 10 or 80 SPS.
/// How long a tare will wait for the estimate to settle before giving up and
/// taring from whatever it has. Settling normally takes ~4 s; the extra margin
/// covers a bench that is being knocked about.
const TARE_SETTLE_TIMEOUT: Duration = Duration::from_millis(8_000);
const CALIBRATION_WINDOW: Duration = Duration::from_millis(3_000);
/// Sized for the fastest rate over the longest window (80 SPS × 3 s), rounded
/// up. A slower rate simply fills less of it.
const CAPTURE_BUFFER: usize = 256;
/// Below this a batch is reported as failed rather than averaged from
/// whatever few reads landed. Comfortably met even at 10 SPS in a 1 s window.
const MIN_CAPTURE_SAMPLES: usize = 5;

/// What the panel is showing, and therefore what the buttons mean.
///
/// Replaces a set of independent flags (mode, pending capture, flow toggle)
/// that could combine into states with no meaning — showing flow rate inside
/// the calibration wizard, or a tare capture in flight while calibrating. Each
/// variant carries exactly the data that state needs, so those combinations
/// can't be written down, let alone reached.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    /// Live weight. `show_flow` swaps the right column from clock to pour rate;
    /// it lives here because it is meaningless anywhere else.
    Weighing { show_flow: bool },
    /// A tare is settling. Returns to `Weighing` when the result lands.
    Taring,
    /// In the calibration wizard, awaiting a button.
    Calibrating,
    /// A calibration capture is running. Returns to `Calibrating`.
    CalibrationCapture,
}

impl Screen {
    const WEIGHING: Self = Self::Weighing { show_flow: false };

    /// True while a capture is in flight, so a second request can't be queued
    /// behind the first.
    const fn is_capturing(self) -> bool {
        matches!(self, Self::Taring | Self::CalibrationCapture)
    }
}

/// Which one-shot capture a request is for. Both take the same trimmed-mean
/// batch; they differ in how long they sample and what's done with the result.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureKind {
    Tare,
    Calibration,
}

bind_interrupts!(struct Irqs {
    TWISPI0 => twim::InterruptHandler<TWISPI0>;
});

static READING: Signal<CriticalSectionRawMutex, Reading> = Signal::new();
// ui_task asks load_cell_task (which owns the ADC) to run a capture; the
// averaged counts come back on CAPTURE_RESULT, or None if too few reads
// succeeded to trust the batch.
// Shutdown fans out to two tasks. A `Signal` wakes exactly one waiter, so
// each gets its own rather than sharing — and each acknowledges when parked,
// so power-down waits for real completion instead of guessing at a delay.
static SHUTDOWN_UI: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static SHUTDOWN_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static SHUTDOWN_ADC: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static ADC_PARKED: Signal<CriticalSectionRawMutex, ()> = Signal::new();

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
    // Must be the pin named by POWER_SWITCH_PORT / POWER_SWITCH_PIN.
    let power_switch = Input::new(p.P1_04, Pull::Up);

    // `off` is set only by a wake from System OFF via the DETECT signal —
    // i.e. the power switch was closed again. Cleared by writing back what we
    // read, so the next boot reports its own cause.
    let reset_reason = pac::POWER.resetreas().read();
    let woke_from_switch = reset_reason.off();
    pac::POWER.resetreas().write_value(reset_reason);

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
        load_cell_task(
            adc,
            nvmc,
            initial_counts_per_gram,
            initial_zero_counts,
            woke_from_switch,
        )
        .unwrap(),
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
    tare_on_boot: bool,
) {
    let mut calibration = Calibration::new(initial_counts_per_gram);
    calibration.tare(initial_zero_counts as f32);
    let mut estimator = WeightEstimator::new();
    let mut flow = FlowMeter::new();
    let mut batch = [0 as RawCounts; CAPTURE_BUFFER];
    let mut latest_reading = Reading::default();
    let mut previous_sample_ms = Instant::now().as_millis();
    let mut next_log = Instant::now();

    info!("scale up; counts/gram = {}", initial_counts_per_gram);

    for _ in 0..<LoadCellHx711 as LoadCellAdc>::SETTLING_SAMPLES {
        let _ = adc.read_sample().await;
    }

    // Waking from the power switch means the user just turned the scale on,
    // so whatever is sitting on it is the new zero — the same thing they would
    // press tare for. A reset from any other cause keeps the saved zero.
    if tare_on_boot {
        let counts =
            settle_for_tare(&mut adc, &mut estimator, &calibration, &mut latest_reading).await;
        calibration.tare(counts);
        info!("tared on wake at {} counts", counts);
    }

    loop {
        // A capture preempts live sampling: the ADC can only do one at a
        // time, and a capture wants a clean dedicated batch anyway. Mark the
        // live value stale first so the UI can say so instead of appearing
        // frozen for the length of the batch.
        if let Some(kind) = CAPTURE_REQUEST.try_take() {
            match kind {
                // Tare waits for the estimate to settle rather than averaging
                // a fixed window. A window averaged while the cell is still
                // creeping measures a moving target precisely; waiting removes
                // the creep instead of averaging through it. The settled
                // estimate is also tighter than any capture window, and taring
                // from it keeps the filter converged — only the zero moves.
                CaptureKind::Tare => {
                    let counts =
                        settle_for_tare(&mut adc, &mut estimator, &calibration, &mut latest_reading)
                            .await;
                    calibration.tare(counts);
                    flow.reset();
                    info!("tare at {} counts", counts);
                    CAPTURE_RESULT.signal(Some(counts as RawCounts));
                }
                // Calibration captures a fresh batch: the pan has just changed,
                // so there is no settled history worth keeping.
                CaptureKind::Calibration => {
                    latest_reading.settled = false;
                    READING.signal(latest_reading);
                    let counts = capture(&mut adc, &mut batch, CALIBRATION_WINDOW).await;
                    // Counts from before the capture are seconds stale by now.
                    estimator.reset();
                    flow.reset();
                    CAPTURE_RESULT.signal(counts);
                }
            }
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
        let raw = match select(adc.read_sample(), SHUTDOWN_ADC.wait()).await {
            Either::First(Ok(raw)) => raw,
            Either::First(Err(e)) => {
                warn!("adc read failed: {:?}", e);
                continue;
            }
            // Powering the HX711 down stops its ~1.5 mA and, because it also
            // shuts off the internal regulator, the load cell's bridge current
            // with it. It additionally silences DOUT, which is what used to
            // wake the chip straight back out of System OFF.
            Either::Second(()) => {
                if let Err(e) = adc.power_down().await {
                    warn!("hx711 power-down failed: {:?}", e);
                }
                info!("hx711 parked");
                ADC_PARKED.signal(());
                core::future::pending::<RawCounts>().await
            }
        };

        let estimate = estimator.update(raw);
        let now_ms = Instant::now().as_millis();
        let since_last_ms = now_ms.saturating_sub(previous_sample_ms);
        previous_sample_ms = now_ms;

        // Creep back toward zero only when the pan is genuinely idle: settled,
        // near zero, and not mid-shot. Scaled by measured elapsed time rather
        // than an assumed sample rate, so the limit stays 0.05 g/s whatever
        // the HX711's RATE pin is strapped to.
        if !estimator.is_moving()
            && !SHOT_RUNNING.load(Ordering::Relaxed)
            && calibration.to_grams(estimate).abs() < ZERO_TRACK_WINDOW_G
        {
            let step = calibration.counts_for(ZERO_TRACK_RATE_G_S) * since_last_ms as f32
                / MILLIS_PER_SECOND;
            let error = estimate - calibration.zero_counts();
            calibration.nudge_zero(error.clamp(-step, step));
        }

        // Derived after any zero nudge, so the displayed value matches the
        // zero point actually in force for this sample.
        let grams = calibration.to_grams(estimate);
        latest_reading = Reading {
            raw,
            grams,
            flow_g_s: flow.update(grams, now_ms),
            // The threshold is in grams and the estimator works in counts, so
            // convert rather than comparing across units.
            precise: estimator.is_trusted_to(calibration.counts_for(TRUSTED_UNCERTAINTY_G)),
            settled: true,
        };

        // Rate-independent, so switching the HX711's RATE pin doesn't turn
        // this into a firehose.
        if Instant::now() >= next_log {
            next_log = Instant::now() + LOG_INTERVAL;
            info!(
                "raw={} g={:.2} zero={}",
                latest_reading.raw,
                latest_reading.grams,
                calibration.zero_counts()
            );
        }

        READING.signal(latest_reading);
    }
}

/// Samples until the estimate is confident, then returns it — the new zero.
///
/// Readings keep flowing while it waits (marked unsettled), so the panel shows
/// the value converging instead of freezing. Gives up after
/// [`TARE_SETTLE_TIMEOUT`] and tares from whatever it has: a slightly loose
/// zero beats a tare button that appears not to work, and zero-tracking will
/// tidy the remainder.
async fn settle_for_tare(
    adc: &mut LoadCellHx711,
    estimator: &mut WeightEstimator,
    calibration: &Calibration,
    latest_reading: &mut Reading,
) -> f32 {
    let tolerance = calibration.counts_for(TRUSTED_UNCERTAINTY_G);
    let deadline = Instant::now() + TARE_SETTLE_TIMEOUT;

    while !estimator.is_trusted_to(tolerance) {
        match select(adc.read_sample(), Timer::at(deadline)).await {
            Either::First(Ok(raw)) => {
                let estimate = estimator.update(raw);
                *latest_reading = Reading {
                    raw,
                    grams: calibration.to_grams(estimate),
                    flow_g_s: 0.0,
                    precise: false,
                    settled: false,
                    };
                READING.signal(*latest_reading);
            }
            Either::First(Err(e)) => warn!("adc read failed while settling: {:?}", e),
            Either::Second(()) => {
                warn!("tare settled out; using current estimate");
                break;
            }
        }
    }
    estimator.value()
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
    let mut screen = Screen::WEIGHING;
    let mut reading = Reading::default();
    let mut ticker = Ticker::every(Duration::from_hz(UI_REFRESH_HZ as u64));

    let mut heartbeat_lit = false;
    let mut next_heartbeat = Instant::now() + Duration::from_millis(HEARTBEAT_PERIOD_MS);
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
                handle_event(event, &mut screen, &mut timer, &mut wizard);
                continue;
            }
            Either4::Third(result) => {
                // A failed capture leaves the wizard on its current step so
                // the same one can simply be retried.
                screen = match (screen, result) {
                    (Screen::CalibrationCapture, Some(counts)) => {
                        wizard.advance(counts);
                        Screen::Calibrating
                    }
                    (Screen::CalibrationCapture, None) => Screen::Calibrating,
                    _ => Screen::WEIGHING,
                };
                continue;
            }
            Either4::Fourth(()) => {}
        }

        if SHUTDOWN_UI.try_take().is_some() {
            say_goodbye(&mut display, &mut led).await;
            SHUTDOWN_DONE.signal(());
            // Power goes from here, or `power_task` resets. Either way the
            // panel is done.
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
        let drawn = match screen {
            // Flow only means something against a running shot, so the clock
            // comes back the moment the timer stops.
            Screen::Weighing { show_flow } => {
                let show_flow = show_flow && timer.is_running();
                ui::draw_normal(&mut display, &shown, &timer, now_ms, show_flow)
            }
            Screen::Taring => ui::draw_normal(&mut display, &shown, &timer, now_ms, false),
            // The wizard shows raw counts so the operator can watch them stop
            // moving before capturing — deliberately not deadbanded, since a
            // held number looks identical to a steady one.
            Screen::Calibrating | Screen::CalibrationCapture => {
                ui::draw_calibration(&mut display, &reading, wizard.step())
            }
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

/// Leaves the wizard, publishing the new calibration if one was produced.
/// A wizard abandoned partway, or one that failed, changes nothing.
fn leave_wizard(wizard: &CalibrationWizard) -> Screen {
    if let Some((counts_per_gram, zero_counts)) = wizard.result() {
        CALIBRATION_UPDATE.signal((counts_per_gram, zero_counts));
    }
    Screen::WEIGHING
}

/// Applies one button event, returning the screen it leaves behind.
///
/// Every transition in the UI lives here, so the whole control scheme can be
/// read in one place.
fn handle_event(
    event: InputEvent,
    screen: &mut Screen,
    timer: &mut ShotTimer,
    wizard: &mut CalibrationWizard,
) {
    // A capture owns the ADC until it finishes; ignore anything that would
    // start another or change what the result means.
    if screen.is_capturing() {
        return;
    }

    *screen = match (*screen, event) {
        // --- weighing -----------------------------------------------------
        //
        // Tare means two things depending on whether a shot is running.
        // Mid-shot it toggles the flow readout, because taring there would
        // blank the reading at the worst possible moment.
        (Screen::Weighing { show_flow }, InputEvent::TareShort) => {
            if timer.is_running() {
                Screen::Weighing {
                    show_flow: !show_flow,
                }
            } else {
                CAPTURE_REQUEST.signal(CaptureKind::Tare);
                Screen::Taring
            }
        }
        (Screen::Weighing { .. }, InputEvent::TareLong) => {
            wizard.reset();
            Screen::Calibrating
        }
        (screen @ Screen::Weighing { .. }, InputEvent::TimerPress) => {
            timer.press(Instant::now().as_millis());
            screen
        }
        (screen @ Screen::Weighing { .. }, InputEvent::TimerLong) => {
            timer.reset();
            screen
        }

        // --- calibration wizard -------------------------------------------
        //
        // Tare advances and timer picks the reference mass — inverted from
        // weighing, where tare is the destructive action.
        (Screen::Calibrating, InputEvent::TareShort) => match wizard.step() {
            // The two capture steps sample the cell.
            WizardStep::AwaitingZero | WizardStep::AwaitingLoad { .. } => {
                CAPTURE_REQUEST.signal(CaptureKind::Calibration);
                Screen::CalibrationCapture
            }
            // On the result page there is nothing left to measure, so tare
            // becomes "accept and leave" — the same thing the long press does,
            // without making the user discover the long press.
            WizardStep::Done { .. } | WizardStep::Failed(_) => leave_wizard(wizard),
        },
        // Long-press tare remains the escape from anywhere in the wizard.
        (Screen::Calibrating, InputEvent::TareLong) => leave_wizard(wizard),
        (Screen::Calibrating, InputEvent::TimerPress) => {
            match wizard.step() {
                // Timer has no mass to cycle on the result page, so it takes
                // over the retry that tare used to do.
                WizardStep::Done { .. } | WizardStep::Failed(_) => wizard.reset(),
                _ => wizard.cycle_reference(),
            }
            Screen::Calibrating
        }
        (Screen::Calibrating, InputEvent::TimerLong) => Screen::Calibrating,

        // Captures were filtered out above.
        (screen @ (Screen::Taring | Screen::CalibrationCapture), _) => screen,
    };
}

#[embassy_executor::task]
async fn input_task(
    mut tare: input::DebouncedButton<'static>,
    mut shot: input::DebouncedButton<'static>,
) {
    // A failed two-button gesture still dispatches the press that completed.
    // Swallowing it looks tidier, but it makes one pin stuck low disable
    // *both* buttons: the stuck pin never fires, and it makes every press of
    // the other button look like an abandoned combo. A stray calibration
    // entry is recoverable; silently dead controls are not.
    loop {
        match select(tare.wait_for_press_kind(), shot.wait_for_press_kind()).await {
            Either::First(kind) => {
                if shot.is_pressed() && input::held_together(&tare, &shot).await {
                    reboot_to_bootloader();
                }
                let event = match kind {
                    input::PressKind::Short => InputEvent::TareShort,
                    input::PressKind::Long => InputEvent::TareLong,
                };
                let _ = INPUT_EVENTS.try_send(event);
            }
            Either::Second(kind) => {
                if tare.is_pressed() && input::held_together(&tare, &shot).await {
                    reboot_to_bootloader();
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
        // Arm only from a *settled* closed state. `wait_for_rising_edge` is
        // level-based, so a pin that reads low for an instant at boot before
        // its pull-up settles counts as an edge and powers the scale straight
        // back down.
        while switch.is_high() {
            switch.wait_for_low().await;
            Timer::after(input::DEBOUNCE).await;
        }
        loop {
            switch.wait_for_high().await;
            Timer::after(input::DEBOUNCE).await;
            if switch.is_high() {
                break;
            }
        }

        info!("power switch opened; shutting down");
        SHUTDOWN_ADC.signal(());
        SHUTDOWN_UI.signal(());
        // The ADC parks in microseconds; the farewell takes over a second.
        let _ = select(ADC_PARKED.wait(), Timer::after(ADC_PARK_GRACE)).await;
        let _ = select(SHUTDOWN_DONE.wait(), Timer::after(SHUTDOWN_GRACE)).await;

        power::shut_down(POWER_SWITCH_PORT, POWER_SWITCH_PIN);

        // Only reached if System OFF was refused, which USB VBUS does. Both
        // other tasks are now parked for a power-down that isn't coming, and
        // disarming every pin left their GPIO waits spuriously complete, so
        // there is nothing sane to resume into. Reset into a clean boot
        // instead — the switch is edge-triggered, so this can't loop.
        warn!("System OFF refused (USB attached?); resetting");
        cortex_m::peripheral::SCB::sys_reset();
    }
}
