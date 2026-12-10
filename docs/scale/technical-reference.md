# BLE Precision Scale — Technical Reference

Personal build log: hardware/toolchain specs, exact build process, and every
real snag hit along the way with root cause and fix. Written for future-me
(next project, blog post), not for firmware users — see `user-guide.md` for
that.

## Hardware

- **MCU:** nice!nano v2.0 (nRF52840), Adafruit UF2 bootloader, no debug probe
- **Load cell:** 1 kg, wired Red=E+, Black=E−, Green=A+, White=A−
- **ADC:** HX711 breakout, excitation measured 2.705 V regulated. `RATE`
  (pin 15) lifted from its factory ground bond and tied high → 80 SPS.
  **Read "HX711 RATE pin" below before touching this** — tying it high
  without breaking the ground bond first is a dead short.
- **Display:** SSD1306 OLED, 0.91", 128×32, I²C addr `0x3C`
- **Inputs:** tare button, timer button, power toggle switch

| Function | Silkscreen | nRF pin |
|---|---|---|
| HX711 DOUT | D2 | P0.17 |
| HX711 PD_SCK | D3 | P0.20 |
| I²C SDA | D4 | P0.22 |
| I²C SCL | D5 | P0.24 |
| Tare button | D6 | P1.00 |
| Timer button | D7 | P0.11 |
| Power switch | D8 | P1.04 |
| Onboard red LED | — | P0.15 |

## Toolchain

- macOS (Apple Silicon), `rustc 1.98.0`, target `thumbv7em-none-eabihf`
- No debug probe — UF2 drag-and-drop flashing only, all bring-up diagnosis
  had to happen through the onboard LED
- **USB CDC logging has been removed.** It never once enumerated while the app
  ran, and it cost real things: a 2 s dead scale on every boot waiting for
  enumeration, the USBD peripheral and CLOCK_POWER interrupt, ~36 KB of image,
  and — worst — VBUS presence is exactly what makes System OFF refuse, so USB
  logging and a sleeping battery-powered scale are mutually exclusive. The
  `log::` calls remain; only the sink is gone.
- **TODO: build a debug probe from a Raspberry Pi Pico.** Flashing a spare Pico
  with `debugprobe` firmware gives SWD plus RTT logging through `probe-rs`, for
  the price of a Pico and four jumper wires. Nearly every diagnostic detour in
  this document — the blink-coded RESETREAS burst, bisecting by reflashing —
  existed only because there was no probe. This is the single highest-value
  tooling change available.
- Key crate versions: `embassy-executor 0.10` (macros `0.8`), `embassy-nrf
  0.11` (features: `nrf52840`, `time-driver-rtc1`, `gpiote`, `unstable-pac`),
  `embassy-time 0.5`, `ssd1306 0.10`, `cortex-m 0.7` w/
  `critical-section-single-core`, `panic-reset 0.1`

## Build & flash

```bash
cargo build --release --bin runner
cargo objcopy --release --bin runner -- -O binary target/runner.bin
uf2conv target/runner.bin --base 0x1000 --family 0xADA52840 --output target/runner.uf2
cp target/runner.uf2 /Volumes/NICENANO/
```

- Bootloader entry: double-tap RST within ~750 ms
- `cp` frequently reports `fcopyfile failed: Input/output error` on a
  **successful** flash — the bootloader reboots into the new app mid-copy,
  racing `cp`'s own file-close bookkeeping. The only authoritative check is
  whether `NICENANO` disappears from `/Volumes` within ~1–2 s of the copy,
  not the shell's reported exit status.

## `memory.x` (the eventual root cause)

```
MEMORY
{
  FLASH : ORIGIN = 0x00001000, LENGTH = 0xDF000
  RAM   : ORIGIN = 0x20000008, LENGTH = 255K
}
```

`RAM` deliberately does **not** start at `0x20000000` or claim the full 256K.
See "The reset-loop bug" below.

## The reset-loop bug — full timeline

**Symptom:** onboard LED never blinked; USB CDC never enumerated with the
app running. No debug probe, no working serial — diagnosis had to happen
entirely through the LED and static analysis of vendored crate source
(`~/.cargo/registry/src/...`), since nothing could be printed off the board.

**Dead ends ruled out, with how:**

- **GPIOTE interrupt binding.** Leading suspicion going in was that async
  GPIO edge-wait (`wait_for_low`/`wait_for_high`/etc.) needed a manual
  `GPIOTE => ...` entry in `bind_interrupts!`, the way `TWISPI0`/`USBD` do.
  Checked `embassy-nrf-0.11.0/src/gpiote.rs` directly: there's no
  `InterruptHandler` type for GPIOTE at all — it self-registers its own
  `#[interrupt] fn GPIOTE()` and is initialized automatically inside
  `embassy_nrf::init()` (`gpiote::init(...)` at `lib.rs:1307`). Nothing to
  bind, nothing wrong here.

- **`HfclkSource::ExternalXtal`.** Earlier in the project, setting this had
  made the whole board go dark (no LED, nothing). Confirmed why from source
  (`embassy-nrf-0.11.0/src/lib.rs:~1160`): `embassy_nrf::init()` does
  `while r.events_hfclkstarted().read() == 0 {}` — a busy-spin with **no
  timeout** — before `init()` even returns. If the crystal doesn't
  stabilize (e.g. wrong `internal_capacitors` load-cap config for this
  board), execution never reaches a single line of app code. Confirmed
  real, left reverted to `Default::default()` (`HfclkSource::Internal`).

- **`spawner.spawn(x.unwrap())` looking backwards.** In
  `embassy-executor-macros 0.8.0`, `#[task]`-annotated functions return
  `Result<SpawnToken<_>, SpawnError>`, and `Spawner::spawn()` takes a bare
  `SpawnToken` and returns `()`. So `.unwrap()` belongs on the task call,
  not on `.spawn()` — correct as originally written, just easy to misread
  if used to older Embassy versions where `.spawn()` itself returned the
  `Result`.

**Diagnostic technique used (no serial, no probe):** stripped `main()` down
to the absolute minimum (clock init + one GPIO + one blink task, nothing
else spawned) to isolate whether the executor/timer itself worked at all —
it did. Then, to find out *why* the chip kept resetting, read
`pac::POWER.resetreas()` (`unstable-pac` feature) at boot, and encoded the
answer as a **countable LED blink burst** (4 flashes = CPU lockup, 3 =
watchdog, 2 = software reset (`sreq`), 1 = pin reset), since there was no
other channel off the board. This is a genuinely reusable pattern for any
future bring-up with no serial/probe available.

That confirmed a real `sreq` (software reset) on every single boot, even
with almost nothing running. Two more tests narrowed down *what* was
issuing it:

1. Swapped `panic-reset` for a custom `#[panic_handler]` that halts and
   freezes GPIO state instead of resetting. The reset loop **persisted** —
   ruling out an actual Rust `panic!()` as the cause.
2. Checked `cortex-m-rt-0.7.6/src/lib.rs`: its default `HardFault`/
   `DefaultHandler` are both plain `loop {}` — never reset either. Ruled
   out an unhandled CPU exception too.

**Actual root cause:** `memory.x` claimed the *entire* 256 K of RAM
(`ORIGIN = 0x20000000`). The Adafruit nRF52 bootloader's own linker script
reserves a small region just below `0x20008000` — `DBL_RESET` (4-byte
double-reset magic value) and `NOINIT` (128 bytes of settings) — plus the
first few bytes of RAM per Nordic's MBR convention. Nothing in the app's
linker script excluded that space, so the linker was free to place
`.bss`/`.data` on top of it, and that corruption was what forced the
chip to keep issuing a software reset — through a path that bypasses both
`panic!()` and the normal exception handlers, which is why the two tests
above came back clean without pointing at it directly.

Confirmed the correct convention by diffing against a known-working
nRF52840 + Adafruit-bootloader Rust project
([RMK's `memory.x`](https://github.com/HaoboGu/rmk/blob/main/examples/use_rust/nrf52840_ble/memory.x)):
`RAM : ORIGIN = 0x20000008, LENGTH = 255K`. Applied the same values here —
chip stopped resetting immediately, confirmed stable across many reset
cycles before moving on.

## Calibration persistence (survives reset *and* power loss)

`runner/src/persist.rs` reads/writes one raw 4 KB flash page directly via
`embassy_nrf::nvmc::Nvmc` (the `embedded-storage` `NorFlash`/`ReadNorFlash`
traits), at a fixed address chosen deliberately **outside** this app's own
`memory.x` `FLASH` region:

- App's own FLASH: `0x1000`–`0xE0000` (`ORIGIN + LENGTH`)
- Settings page: `0xE0000` (first byte past that end)
- Bootloader's own reserved flash starts at `0xF4000` — plenty of headroom
  either side, and the linker never touches `0xE0000` since nothing in
  `memory.x` claims it.

Record format is a plain 12-byte struct (magic `u32` + `counts_per_gram`
`f32` + `zero_counts` `i32`), packed/unpacked by hand with
`to_le_bytes`/`from_le_bytes` — no `unsafe`, no `MaybeUninit` needed. The
magic number distinguishes "a real saved calibration" from blank/erased
flash (reads as all `0xFF`) on a genuine first boot.

Two things worth remembering for next time:
- **Flash erase blocks the whole chip.** Erasing a page means the CPU
  can't fetch code from flash at all until it's done (tens of ms,
  hardware-level, not something software can hide) — a total non-issue
  for something that only happens when a user finishes a deliberate
  calibration action, but not something to do on any kind of hot path.
- **Erase-cycle endurance is finite** (~10,000 cycles/page on nRF52840) —
  irrelevant at "recalibrate occasionally" frequency, but would matter if
  this pattern got reused somewhere with frequent writes.

This mechanism replaced an earlier plan to use `cortex-m-rt`'s `.uninit`
linker section (`MaybeUninit` + `#[unsafe(link_section = ".uninit...")]`) —
that only survives *resets*, not power loss, and flash covers both with one
mechanism, so the RAM-only approach was dropped before being built.

## Three-tier sampling (live / tare / calibration)

One ADC, three jobs with opposite requirements — so `load_cell_task` picks a
strategy from what it's currently being asked to do, rather than running one
compromise filter for everything.

| Tier | Window | Method |
|---|---|---|
| Live | adaptive | scalar Kalman, motion-scheduled (`app/src/estimator.rs`) |
| Tare | 1 s | 20% trimmed mean (`app/src/statistics.rs`) |
| Calibration (both capture points) | 3 s | 20% trimmed mean |

**Captures are bounded by wall-clock time, not sample count.** What they
defend against is a gust or a knock, and those last a duration regardless of
how fast the ADC is clocked — a 10-sample batch is ~1 s of protection at
10 SPS but only ~125 ms at 80 SPS, which is no protection at all. Duration
bounds also make the feel identical at either `RATE` setting, so the firmware
doesn't need to know which one is strapped. Buffer is sized for the fastest
rate over the longest window (80 SPS x 3 s = 240, rounded to 256); a slower
rate just fills less of it. Each read races the deadline, so a wedged ADC
ends the capture rather than hanging the task.

**Trimmed mean:** sort the batch, discard `TRIM_PERCENT/2` from each end,
average the rest — the dial between a plain mean (one gust drags the result
by 1/N of its error) and a median (outlier-proof, but discards every other
sample's information instead of averaging it). Worked example, one
gust-corrupted sample in ten: plain mean off by +163 counts (~0.4 g), median
+3.5, trimmed mean +5.6 — near-median rejection while still averaging 8 of
10 samples.

### Live tier: motion-scheduled Kalman

The Kalman gain `K = P/(P+R)` *is* the `alpha` of an EMA, so this is a
single-pole EMA whose smoothing is scheduled rather than fixed. Only the
process noise `Q` switches; everything else falls out of the recursion.

Measured on this build: **2,416 counts/g** (span 1,208,000 counts over 500 g),
and ~160 counts RMS single-sample noise at 80 SPS. From those two numbers:

| Mode | Q | gain | 1-sigma | time constant |
|---|---|---|---|---|
| Moving | 3,600 | 0.311 | 0.037 g | 0.04 s |
| Still | 0.5 | 0.0044 | 0.0044 g | 2.8 s |

So a pour is tracked with a 40 ms time constant, and roughly three seconds of
stillness drives uncertainty to ~0.004 g. End to end at 2 g/s: ~99 ms for the
innovation to cross the wake threshold, then a 40 ms time constant and ~0.08 g
of steady-state tracking lag. The wake delay is spent at the very start of the
pour, not near the target weight, so it doesn't affect where the pour stops. The 0.037 g of noise while moving is
invisible behind a 0.1 g display.

**The variance `P` is the feature, not a byproduct.** It's a live estimate of
how wrong the reading might be, which is what gates the second decimal place:
hundredths appear only when `P <= (0.005 g x counts/g)^2`. That replaces a
"has it been quiet for N seconds?" heuristic with an actual confidence
measure. `core` has no `f32::sqrt`, so the comparison is done on variance
rather than standard deviation.

**Motion detection is deliberately asymmetric** — instant to wake, slow to
settle. Waking uses the raw innovation against a 3-sigma threshold (~0.2 g),
which works precisely *because* a settled filter barely tracks: the estimate
sits still while the measurement walks away, so the residual grows fast.
Settling requires the smoothed residual to stay quiet for a full second.
Getting this backwards would smother a slow pour; erring this way only costs
a little precision.

A step larger than ~1 g re-seeds the filter outright rather than letting it
crawl across the gap, so placing a cup registers immediately.

**Display deadband.** The panel holds its value until the weight moves by
more than the precision on screen can express (0.05 g coarse, 0.005 g fine).
Without it the last digit flickers on changes below the display's own
resolution. The calibration screen is deliberately *not* deadbanded — it
shows raw counts so the operator can watch them stop moving, and a held
number looks identical to a steady one.

**Constants are bench-tunable.** `MEASUREMENT_NOISE` is the one to re-derive
if the hardware changes; everything else is expressed against it.

### Zero tracking

Creep and thermal drift walk the zero point by tenths of a gram over minutes —
far more than the scale's own resolution, and the reason a freshly-tared scale
reads 0.5 g a few minutes later. Firmware can't stop the physics, so it cancels
it: while the pan is settled, reading within ±0.5 g, and no shot is being
timed, the zero point is crept toward the current estimate at up to 0.05 g/s.

Three interlocks keep it from eating a real measurement:

- **Window** (±0.5 g): a 2 g/s pour leaves it in ~250 ms.
- **Rate limit** (0.05 g/s): 40x slower than a slow pour, so even inside the
  window it can only nibble.
- **Shot interlock**: suspended outright while the timer runs, via
  `SHOT_RUNNING`. That flag is re-derived from the timer on every UI tick
  rather than latched on the button press — a latch sticks if the mode changes
  mid-shot.

Rate and window follow the usual convention of roughly half a display division
per second. This also required `Calibration::zero_counts` to become `f32`:
each nudge is ~1.5 counts at 80 SPS, and rounding that to a whole count would
quantise most of the correction away.

**Creep is also why a fresh calibration doesn't read zero.** The cell sits
under the reference mass for the whole capture, and recovers slowly once it's
lifted — so the first reading afterwards is offset by a few tenths. Tracking
walks that out within ~15 s; a lighter reference mass reduces it at source.

### Flow rate

`app/src/flow.rs`: a finite difference over a ~0.9 s baseline of the filtered
weight, lightly smoothed. Long baselines beat clever fits here — the weight
signal carries ~0.02 g of noise, so differencing adjacent samples is nearly
pure noise, while a second of separation buries it under the 1-2 g/s a real
pour produces. Savitzky-Golay was considered and rejected: its zero-lag ramp
tracking is attractive mid-pour, but it overshoots exactly when a pour stops.

Gated behind **Tare pressed while the timer runs**, which also fixes a latent
footgun: a tare mid-shot would have triggered a 1 s blocking capture and
blanked the reading at the worst possible moment. Flow replaces the timer in
the right-hand column — at 128 px there is no room for a third field.

### Calibration: selectable reference mass

The wizard offers 1/5/10/50/100/500 g, cycled with the **timer** button while
**tare** advances the step — inverted from normal mode, where tare is the
destructive action and timer is incidental.

Pick the mass closest to the working load: a cell is most accurate near where
it was calibrated, and a heavier reference also pins the slope more precisely
since span-to-noise scales with mass. **For this build that means 500 g** —
the scale carries a 425 g portafilter, so the light entries would extrapolate
the slope upward across most of the cell's range. The 1 g entry exists mainly
to probe linearity at the bottom, where its span is only ~2,400 counts and the
slope estimate is correspondingly loose.

Better still, step 1 needn't capture an empty pan. Capturing the **portafilter**
as the zero and then adding 500 g measures the slope across 425-925 g, spanning
the working region instead of extrapolating into it — no code change needed,
since the wizard only ever records two raw captures.

Both filters and the flow meter are host-tested

### HX711 `RATE` pin: 10 → 80 SPS

`RATE` selects output decimation, not an analog bias state — datasheet
current (<1.5 mA) isn't split by rate, so it's a pure latency/noise trade
with no power cost. No firmware change was needed: the driver waits on
DOUT's own ready signal instead of assuming fixed timing.

- **8× more live updates** (~12.5 ms vs ~100 ms). The live tier is a thin
  filter over this, so it's the hardware floor everything else rides on —
  a bigger lever than any software change.
- **The trade: each raw sample is noisier.** Less internal decimation per
  reported sample. The datasheet's 50 nV RMS figure is quoted only at
  10 SPS/gain 128; community sources
  ([olkal/HX711_ADC](https://github.com/olkal/HX711_ADC)) confirm 80 SPS is
  the noisier setting. Handled by the live moving average above.

**The gotcha that cost an hour: `RATE` is bonded to GND on the module.**
Nearly every HX711 breakout hardwires pin 15 to ground with no exposed
control. Measuring 0 V there reads like a floating/idle pin — it isn't, it's
a short to ground. Jumpering VCC onto it is therefore a **direct VCC→GND
short**: the 3.3 V rail collapsed and the OLED went dark, which initially
looked like an I²C or display fault. The rail's current limiting is
presumably the only reason nothing was damaged. The real modification is to
*break the ground connection first* (cut the trace/jumper, remove the
pulldown, or lift pin 15), then tie the isolated pin high — and confirm with
a continuity check that the pad is no longer connected to GND before
applying power.

**Gain stays at 128** (the maximum). Full-scale differential input is
`+/-0.5 x (AVDD/gain)` = ~+/-10.6 mV at this excitation, and a full 1 kg swing
is only ~3.05 mV — about 29% of range, nowhere near clipping. Dropping to 64
would halve counts/gram while the noise floor stayed put, making noise *in
grams* worse. Filed under examined-and-correct, not overlooked.

**Excitation is the bigger untaken lever.** AVDD tracks the module's supply,
so running at 5 V instead of 3.3 V would give ~4.3 V excitation and scale the
signal ~1.6x for free. Not done: DOUT would then swing to 5 V into a 3.3 V
nRF52840 pin (3.6 V absolute max) and it fights the battery plan, since LiPo
can't reach 5 V without a boost converter.

**Plumbing.** The ADC lives in `load_cell_task` but the buttons live in
`ui_task`, so captures go through a `CAPTURE_REQUEST`/`CAPTURE_RESULT`
signal pair. The result is an `Option` — a batch with too few successful
reads fails honestly rather than averaging whatever landed, and the wizard
stays on its step so it can be retried. During a capture the live value is
republished once with `settled: false`, which drives the `~` marker and the
`CAPTURING...` line instead of the display just appearing frozen.

**UI redraws are ticker-driven only** (`UI_REFRESH_HZ`, 20 Hz). Readings and
input events update state and loop straight back without redrawing. A full
128×32 flush is ~11 ms of I²C at 400 kHz, so redrawing per reading would
have left the bus and CPU saturated at 80 SPS for no visible benefit —
the ADC rate and the display rate are deliberately decoupled.

## Long-press detection: fires on elapsed time, not on release

`DebouncedButton::wait_for_press_kind()` (`runner/src/input.rs`) originally
raced release-vs-timeout correctly, but then explicitly waited for the
physical release before returning `PressKind::Long` — so entering
calibration mode only happened when you let go, not when the hold threshold
was reached. Fix was a one-line removal: return `Long` the instant the
`LONG_PRESS` timer fires, button still down or not. Safe to do because the
next iteration's `wait_for_press()` re-arms on a *falling edge*, and the pin
is already low from the still-held button — no spurious re-fire, no need to
explicitly track the eventual release at all.

## Shot timer: stop/resume, hold to reset

`TimerState::Running` carries a `carried_ms` bank alongside its start instant,
so stopping banks the elapsed total and pressing again resumes into it rather
than restarting. Cutting the pump and restarting it is one shot, not two.
Clearing moved to a long press, which meant the timer button needed
`wait_for_press_kind()` like the tare button already had.

That in turn shifted the bootloader combo: both buttons now resolve their
press kind *before* the combo is considered, so `LONG_PRESS` of the gesture
has already elapsed by the time `held_together` starts polling.
`BOTH_HELD_REMAINDER` is derived as `BOTH_HELD - LONG_PRESS` rather than
hard-coded, so the two can't drift apart.

## Two-button bootloader entry

Holding both buttons for 2 s writes `0x57` (`DFU_MAGIC_UF2_RESET`) to
`POWER.GPREGRET` and calls `SCB::sys_reset()`. `GPREGRET` is a retention
register that survives a soft reset, so the
[Adafruit bootloader](https://github.com/adafruit/Adafruit_nRF52_Bootloader)
reads the magic on the way back up and stays in UF2 mode instead of chaining
to the app — a software substitute for the reset button this board doesn't
physically have.

Two subtleties in the input path this exposed:

- **An abandoned combo is swallowed.** The gesture is checked *before*
  dispatching either button's own action, and releasing early sends nothing.
  Otherwise letting go at 1.9 s would fire `TareLong` and drop you into
  calibration mode.
- **`wait_for_release` had to stop waiting on an edge.** It waited
  unconditionally for a rising edge, so a button released while the task was
  busy elsewhere (during the 2 s combo poll) had no edge left to deliver and
  the next press was swallowed. It now checks the level first. This was
  latent before the combo made it reachable.

## Other real gotchas hit along the way

- **`ssd1306` 0.9 → 0.10.** 0.9 had a genuine internal bug — the
  `maybe-async-cfg` macro generated conflicting duplicate `DisplaySize`
  trait impls (`E0119`). Bumping to 0.10 fixed it outright. Its `async`
  feature is `dep:`-optional and only shows up in crates.io's `features2`
  field, not the primary `features` list — easy to go looking for a
  wrong/nonexistent feature name first.
- **`critical-section-single-core`.** Required (`cortex-m` feature) on bare
  Cortex-M with no RTOS — `embassy-sync` primitives (`Signal`, `Mutex`)
  need exactly one `critical-section` implementation registered somewhere.
  Omitting it gives a linker error (`undefined symbol:
  _critical_section_1_0_acquire`), not a compile-time error that points at
  the real cause.

## Soft shutdown

Opening the power switch plays a farewell on the OLED, then enters System OFF
with the switch armed as a wake source (`SENSE = Low`, since the switch pulls
to ground when closed). `power.rs` owns only the raw register work; `main`'s
`power_task` does the sequencing.

Three details worth keeping:

- **Edge-triggered, never level-triggered.** `power_task` waits on a rising
  edge rather than testing the level at boot. Acting on the level would shut
  the scale down instantly if the switch were miswired or left floating high,
  which presents as a dead board with no way to diagnose it.
- **The UI can't veto power-off.** `power_task` waits on `SHUTDOWN_DONE` or
  `SHUTDOWN_GRACE` (2.5 s), whichever lands first, so a wedged display can't
  keep the scale switched on.
- **Waking from System OFF is a full reset on this part**, not a resume. The
  scale comes back through `main` with fresh state, which is why the farewell
  needs no corresponding "hello" path. It also means the power switch already
  doubles as a reset for anything that isn't a hard hang.

If System OFF is refused — USB VBUS or an attached debugger both do this —
`shut_down` falls through to a `wfe` idle loop rather than spinning.

**The animation** (`ui::draw_goodbye`) holds "GOODBYE", then drops each letter
off the bottom in turn, left to right, staggered 110 ms apart. The drop is
`t^2 / divisor` so letters accelerate under something resembling gravity
rather than sliding at constant speed. `goodbye_drop()` is split out as a pure
function purely so the timing is host-testable: tests assert every letter
starts at rest, that they release strictly left to right, and that the last
one has cleared the panel before `GOODBYE_DURATION_MS` expires.

## The shutdown-then-reboot bug (DETECT)

**Symptom:** the farewell played, the panel blanked, and the scale came back a
second later.

**Cause.** Wake-from-System-OFF is driven by DETECT, which is the OR of *every*
pin whose `SENSE` is enabled and currently matches. `shut_down` armed the
switch but disarmed nothing else — and Embassy's async GPIO waits leave `SENSE`
set on whatever pin they're parked on. At shutdown `load_cell_task` sits in
`dout.wait_for_low()`, so P0.17 is sensing low, and the HX711 is **still
powered**, pulsing DOUT ~80 times a second. DETECT fired within milliseconds,
and waking from System OFF is a full reset, so the scale rebooted.

**Fix**, in `shut_down`, in this order:

1. Set `SENSE = Disabled` on all 32 P0 pins and all 16 P1 pins.
2. Clear both `LATCH` registers — the ports run in LDETECT mode, where detect
   events latch, so a stale bit holds DETECT asserted regardless of pin state.
3. Only then arm the switch and write `SYSTEMOFF`.

**The HX711 is now parked before power-down.** `load_cell_task` races its
sample read against `SHUTDOWN_ADC` and calls `power_down()`, which removes both
the current draw and the DOUT pulsing. The blanket `SENSE` disarm remains as
the actual fix — a capture in flight can delay the park past its grace period,
and the disarm holds regardless.

**Shutdown fans out through two signals.** A `Signal` wakes exactly one waiter,
so `SHUTDOWN_UI` and `SHUTDOWN_ADC` are separate, and each task acknowledges
(`SHUTDOWN_DONE`, `ADC_PARKED`) so power-down waits for real completion rather
than a guessed delay.

**A refused System OFF now resets rather than resuming.** Both tasks are parked
for a power-down that isn't coming, and the pin disarm has already left their
GPIO waits spuriously complete, so there is no coherent state to resume into.
`SCB::sys_reset()` gives a clean boot instead. The switch is edge-triggered, so
this cannot loop.

**Consequence worth knowing.** `PortInputFuture::poll` reports readiness by
checking whether `SENSE` has been cleared — that's how the interrupt hands off
to the future. Disarming every pin therefore makes every parked GPIO wait
complete at once, as if all their events had fired. If System OFF succeeds this
is irrelevant (the chip resets). If it is *refused* — USB VBUS does this — the
button waits all return spuriously and look like presses, so the abort path
drains `INPUT_EVENTS` before handing control back.

**TODO: revisit once the HX711 and OLED sit on a switched rail.** Cutting their
power removes the pin doing the waking, and the blanket disarm may then reduce
to just clearing the latch.

## UI state: one `Screen`, not four flags

`ui_task` previously carried `mode`, `pending_capture`, `show_flow` and an
inline shutdown branch — four independent variables whose combinations included
states with no meaning: flow rate displayed inside the calibration wizard, or a
tare capture in flight while calibrating. One of those was patched at runtime
(`show_flow &= timer.is_running()`), which is the smell that gave it away: the
type should have made it unrepresentable.

They are now one enum, with each variant carrying exactly what that state
needs:

```rust
enum Screen {
    Weighing { show_flow: bool },  // show_flow is meaningless elsewhere
    Taring,                        // returns to Weighing
    Calibrating,
    CalibrationCapture,            // returns to Calibrating
}
```

`handle_event` became a single transition table, so the whole control scheme
reads top to bottom in one place, and `Screen::is_capturing()` replaces the
scattered "is a capture already pending?" guards. `AppMode` disappeared
entirely — it existed only for this.

A deliberate non-change: the **four tasks stay**. Async/await already encodes
sequential state at the await points, and collapsing that into a global state
machine would mean hand-rolling what the compiler generates. The win was
tightening the one place with genuinely loose state, not rearchitecting around
an FSM.

## Tare accuracy: wait for settle, don't average a window

Tare *replaces* the calibrated zero rather than working from it, and that's
correct: the calibration zero exists only to compute the slope
(`(loaded - zero) / mass`), and once that division is done nothing references
it again. The display zero is a separate quantity — whatever the pan holds
when you tare.

What was wrong was the accuracy. A 1 s trimmed-mean capture lands at
~±0.0083 g, which is *worse* than the live reading it anchors and nearly a
whole 0.01 g display digit:

| | uncertainty |
|---|---|
| 1 s capture (old) | ±0.0083 g |
| 3 s capture | ±0.0048 g |
| Settled estimate | ±0.0044 g |

**Chosen: wait for the estimator to report itself confident, then snapshot it**
(`settle_for_tare`). Readings keep flowing while it waits, marked unsettled, so
the panel shows the value converging rather than freezing. It gives up after
`TARE_SETTLE_TIMEOUT` and tares from whatever it has — a slightly loose zero
beats a tare button that appears not to work, and zero-tracking tidies the rest.

The reasoning behind picking this over a longer fixed window: **when a capture
would have been needed, averaging isn't the limit — creep is.** The fallback
fires when you tare seconds after setting the portafilter down, which is
exactly when the cell is creeping fastest. Averaging longer there measures a
moving target more precisely without making it more correct. Waiting removes
the creep instead of averaging through it.

Snapshotting also keeps the filter converged: only the zero moves, the estimate
stays valid in counts, so two-decimal precision survives the tare. A blocking
capture forced a reset and cost ~4 s of precision afterwards.

**Waking from the power switch tares automatically.** `RESETREAS.off()` is set
only by a wake from System OFF via DETECT — i.e. the switch was closed again —
which distinguishes "the user just turned it on" from every other reset cause.
Whatever is sitting on the pan at that moment is what they'd have pressed tare
for anyway. Resets from other causes keep the saved zero.

**The user-facing shortcut**, documented in the user guide: wait until the
weight shows two decimals, *then* press tare. At that point the estimator is
already confident and the tare is instant. This is faster and no less accurate
than pressing early and waiting.

## TODO: v2 — 200 g cell, cup-and-espresso only

**Change the workflow so the portafilter never goes on the scale.** Dose
grounds into a glass cup on the scale, then tip that into the portafilter;
weigh the shot into a cup as usual. Nothing then exceeds ~150 g, which allows
a **200 g load cell** instead of the current 1 kg.

That single swap improves nearly every error term by ~5x, because a cell's
noise, creep and thermal coefficients all scale with *full scale*, not with
the load actually applied:

| | 1 kg (now) | 200 g (v2) |
|---|---|---|
| Sensitivity | ~2,416 counts/g | ~12,000 counts/g |
| Single-sample noise | ~0.066 g | ~0.013 g |
| Settled uncertainty | ~0.004 g | ~0.001 g |
| Thermal drift | ~0.2 g/degC | ~0.04 g/degC |

It also sidesteps the drift problem at source rather than compensating for it:
a room-temperature glass cup doesn't conduct group-head heat into the cell the
way a hot portafilter does, and the sustained load drops from 425 g to
something nearer 100 g.

**Hard constraint: a 425 g portafilter would destroy a 200 g cell** — roughly
2x its rating, past the usual 150% safe-overload margin. If this version gets
built, the enclosure needs a physical overload stop, and the current 1 kg
firmware must not be flashed onto it without re-running calibration (the
persisted `counts_per_gram` would be out by 5x).

Firmware-side this is nearly free: `LoadCellAdc` already abstracts the ADC,
and the only tuned constant tied to the cell is `MEASUREMENT_NOISE` in
`estimator.rs`, which would drop by roughly the same 5x.

## TODO: planned hardware

- **Hard-wired reset button.** Currently the only reset is a double-tap on RST
  shorted to ground, or the two-button bootloader gesture — neither of which
  helps if firmware hangs before the input task runs. Candidate: wire it to
  the soft power switch so cycling the switch also drives a hardware reset.
  Note the switch *already* resets the board in the normal case, since waking
  from System OFF restarts the chip; the hard-wired version is specifically
  for recovering from a hang, where no firmware is running to notice the
  switch at all.
- **Adjustable overload stop, before a fixed one.** A servo was considered and
  rejected: 100-200 ms of travel against an impact that peaks in single-digit
  milliseconds, hobby holding torque that a 425 g static load back-drives, and
  worst, it would be software-triggered — protection that fails exactly when
  firmware is what went wrong. The answer is a passive mechanical stop limiting
  beam travel to ~110-150% of rated deflection (typically 0.2-0.5 mm at full
  scale; check the cell's datasheet). Start with a **grub screw and locknut**
  so the gap can be dialled in empirically, and only commit to a fixed shim
  once the right clearance is known. Check first whether the cell already has
  an integral overload stop. For v2, also design it out: make the platform
  physically unable to accept a portafilter.
- **Over-range warning on the display.** Cheap, and complements the stop rather
  than replacing it: warn as the reading approaches the cell's rating. If the
  zero has shifted permanently — a tare far outside anything a healthy cell
  should show — say "RECALIBRATE / REPLACE CELL" rather than silently reporting
  nonsense. An overloaded cell doesn't fail cleanly; it reads plausibly and
  wrongly, which is worse.
- **I2C pull-ups: leave them where they are.** `embassy-nrf`'s `twim::Config`
  defaults `sda_pullup`/`scl_pullup` to `false` and the firmware only sets
  `frequency`, so the nRF's internal pull-ups are **off** — yet the bus works
  and SDA/SCL idle near 3.3 V. The pull-ups are therefore on the SSD1306
  module itself (typical for these breakouts, usually 4.7k or 10k to the
  module's own VCC pin). That is exactly where the power-cut plan wants them:
  they die with the switched rail instead of injecting into a dead OLED.
  **Do not add external pull-ups to the always-on rail** — that would recreate
  the back-powering problem the switched rail exists to avoid. If the module is
  ever replaced with a bare controller, its pull-ups go on the switched rail.
- **P-FETs are on hand**, so the peripheral cut-off is one logic-level P-MOSFET
  plus one pull-up resistor: source to 3.3 V, drain to the peripheral rail,
  gate straight from a GPIO. No level shifting is needed because the source
  sits at 3.3 V and the GPIO swings 0-3.3 V, giving Vgs = -3.3 V when driven
  low. Logic is inverted — **GPIO low = rail on** — and the pull-up to 3.3 V is
  not optional: it holds the rail off while the GPIO floats during reset and
  bootloader entry. Verify the part is logic-level (Vgs(th) comfortably under
  -2.5 V); an IRF9540-class FET will barely turn on at 3.3 V.
- **Transistor cut-off for the HX711 and load cell during sleep.** System OFF
  stops the nRF52840, but the HX711 keeps drawing its ~1.5 mA and the load
  cell keeps burning excitation current through the bridge — together far more
  than the sleeping MCU. A high-side FET on their supply, driven from a GPIO,
  would cut both. Needs care on sequencing: the HX711 wants a settling period
  after power-up, and `SETTLING_SAMPLES` already exists for exactly this.
  `LoadCellAdc::power_down`/`power_up` are implemented but uncalled, and would
  become the software half of this.

## Dozing: the standby budget

The scale is meant to sit powered for weeks with a BLE link to the machine, so
standby current is the design constraint, not an optimisation.

| | Draw |
|---|---|
| OLED, displaying | ~15 mA |
| HX711 + 1 kOhm bridge excitation | ~4.2 mA |
| nRF52840 with BLE connected, long connection interval | ~50-200 uA |

Left running, ~19 mA flattens a 500 mAh cell in about a day. With both
peripherals down it is a few hundred microamps — **two to three months on the
same cell.** Dozing isn't a refinement here; without it the device is a one-day
device.

**Both peripherals can already sleep in software, so the switched rail may not
be needed at all:**

- **HX711:** holding PD_SCK high for >60 us enters power-down at **<1 uA**, and
  it shuts down its own regulator, so the load cell's bridge current stops with
  it. That is the entire 4.2 mA. `LoadCellAdc::power_down()` exists for this and
  is now called on shutdown.
- **SSD1306:** the display-off command sleeps the controller at roughly 10 uA
  with the panel dark.

So **measure before adding hardware.** A P-FET only earns its place if the
breakout modules carry parasitic draw the chips' own sleep modes don't cover —
some have always-on regulators or level shifters that keep drawing regardless.
That's a multimeter question, not a design question.

### The limitation to design around

**A powered-down HX711 cannot sense weight**, so a dozing scale can't notice a
portafilter being set on it. Wake sources are a button, a BLE command, or a
timer.

If wake-on-weight is wanted, the option is **duty-cycled sensing**: power the
HX711 up briefly every second or two, take a reading, compare against the last
one, and sleep again unless it moved. At 80 SPS the settling is short, so a ~5%
duty cycle costs ~0.2 mA — far better than 4.2 mA, but a real fraction of a
budget whose whole point is to be measured in microamps. It roughly halves
standby life in exchange for the convenience. Worth deciding deliberately
rather than discovering later; the pieces (`power_up`, `SETTLING_SAMPLES`) are
already in place either way.

**Connection interval dominates the radio half.** A long interval with slave
latency puts the average in the tens of microamps; an aggressive one costs
hundreds. Standby wants a long interval, switched to a short one when a shot
starts.

## TODO: soft-latch power (true zero draw)

Today the switch is a logic input and the MCU enters System OFF — a few
microamps, not zero, and peripherals stay powered. A soft latch gives both the
farewell *and* genuine zero draw:

- A high-side load switch feeds the whole system; its enable is pulled to the
  off state by a resistor.
- The toggle's ON position pulls that enable active, powering everything up.
- The MCU boots and asserts its own HOLD line onto the same node, in parallel.
- Flipping to OFF releases the switch's pull — but HOLD keeps the rail alive.
  The MCU reads the switch position on a **separate** contact, plays the
  farewell, then releases HOLD and power genuinely dies.

The separate sense contact is the part worth noting: the enable node is being
held by the MCU, so it can't also be read as switch position. **This is exactly
what the third terminal of the SPDT toggle is for** — one pole drives the
enable, the other reports position. A soft latch normally wants a momentary
button; the SPDT makes it work with a toggle.

### Soft latch vs the peripheral P-FET — same technique, different scope

Both are a P-FET high-side switch. They differ in *what* they switch and *who*
survives to control it:

| | Peripheral P-FET | Soft latch |
|---|---|---|
| Switches | OLED + HX711 rail | the whole system, MCU included |
| MCU when "off" | running in System OFF, ~1-3 uA | unpowered, genuinely 0 |
| Controlled by | a GPIO, MCU alive either side | GPIO wired-OR with the switch; MCU releases its own supply |
| Turn-on path | MCU decides | the physical switch |
| Parts | 1 FET + 1 R | 1 FET + 1 R + a sense contact |

**The soft latch supersedes the System OFF path entirely**, and with it the
whole DETECT class of bug: if the MCU is unpowered there is no DETECT, no
`SENSE` to disarm, no latch to clear, and no HX711 pulsing DOUT at a sleeping
chip. `shut_down` reduces to releasing the hold line after the farewell.

The peripheral FET only earns its place if an **intermediate** state is wanted
— dozing after a few idle minutes with the cell and panel dark, but the MCU
still awake to notice a button. That is a real feature, just a different one
from "off".

**Order of work:** build the soft latch first. It is the simpler circuit, it
gives true zero draw, and it deletes code rather than adding it. Add the
peripheral FET later, and only if auto-sleep turns out to be wanted.

## TODO: espresso machine integration

Two features, sharing a transport that isn't decided yet.

**Auto-stop at a target weight.** The machine cuts the pump early by
`lead_time x current_flow`, landing on target instead of overshooting — espresso
keeps dripping for 1-2 g after the pump stops. This is why flow rate is
computed at all; the display is secondary. Needs three things beyond what
exists: a target-weight setting in the UI, a **measured lead-time constant**
(how much drips after pump-off, itself a calibration), and the transport.

**Grinder dose calibration.** Start grinder and timer together, auto-stop the
timer at a target weight (30 g to begin with), read the elapsed seconds, dial
that into the Eureka's timer. Needs no machine connection at all — just the
timer, the weight, and a threshold — so it's the easier of the two and worth
building first.

**Transport is decided:** BLE GATT to the machine's ESP32-C3, with predictive
stop-at-weight (D-048, roadmap P8.8–P8.9).

**Auto-start timer at first increase in weight.** During espresso mode (not grinder mode) the first drop of liquid starts the timer aoutomatically so the user doesnt need to select this. will be configurable somehow (on off etc)

## Design rationale carried over from the 2026-06 planning docs

The June 2026 planning documents (`GaggiScale_Soul.md`, `_Build_Guide.md`,
`_TDD_Addendum.md`) predate the code and described a different build: two
OLEDs on two I²C buses, a NAU7802, WS2812 status LEDs, NFC, a Cloudflare
tunnel. D-047 superseded that design and the roadmap's §4 superseded the TDD
addendum. The reasoning below still holds and is kept here; the rest was retired
in P0.1.

- **BLE, not Wi-Fi, on the scale.** Wi-Fi transmit current is roughly 10×
  BLE's, which cuts battery life sharply, and Wi-Fi transmit bursts couple into
  the load-cell front end. The scale only talks to one device. (Planning
  estimates, not measured here; D-048 records the decision.)
- **No encoder, two buttons.** Settings belong on the machine's web UI, so the
  scale needs no local menus: it shows weight, timer and status only.
- **Standalone first.** The scale must be fully useful with no machine
  connection; connection only adds features (G4's rule applied to the scale).
- **NAU7802 as the A/B candidate (P8.6).** The planning case for it: runs
  natively at 3.3 V, an on-chip LDO for clean excitation, a lower noise floor
  than the HX711, an on-chip temperature sensor for drift compensation, plain
  I²C instead of a clocked bit-bang protocol, and built-in 50/60 Hz rejection.
  These are claims to test against the HX711 on the same cell and mount; the
  choice is made on measured noise and drift, per D-047.

## Known limitations / open items (as of this writing)

- **No log output.** USB CDC logging was removed (commit `05ad7af`, originally
  `5eb0bec`). The `info!`/`warn!` calls remain on the `log` facade, but no
  logger backend is installed, so they compile to nothing at runtime.
  `LOG_INTERVAL` still throttles them to ~1/s for when a backend returns.
- **Working range is 425-500 g** (portafilter at 425 g plus dose), not the
  0-50 g a typical espresso scale sees. That makes 500 g the right calibration
  reference — near the working load — and makes the 1 kg cell correctly sized
  at 42-50% of capacity. It also means multi-point calibration buys very
  little: the tare cancels absolute error, so only linearity across the
  425-500 g *span* matters, and that span is 7.5% of range.
- **Reference weights are uncalibrated.** A cheap set at ~1% puts ~0.2 g of
  permanent scale error into a 20 g dose, which no amount of filtering fixes.
  One OIML class M1 500 g weight (~$25, +/-25 mg) is the highest-value
  purchase available and cheaper than any electronics upgrade.
- **Batteries are not fitted yet.** The nice!nano has an onboard LiPo charger
  and battery pads, so this is assembly rather than design work — but it
  pairs with the sleep stub below, which matters far more once the scale
  isn't USB-powered. Worth doing together.
- **Power switch → System OFF is implemented** (see *Soft shutdown*): the
  switch arms GPIO `SENSE` wake and calls `POWER.systemoff()`, and the HX711 is
  powered down first. What remains is battery fitting and the true-zero-draw
  soft latch (TODO above).
- **~5x excess noise over the datasheet floor.** The HX711 spec predicts
  ~0.15 g peak-to-peak at 80 SPS with light filtering; the bench shows ~0.4 g.
  The gap is mechanical/environmental, not the ADC. Worth trying: battery
  instead of USB power (ground noise), a more rigid cell mount, and an
  8-sample window if 50 Hz hum is present. Possibly the largest real-world
  improvement still available, and cheaper than any part swap.
- **Unverified on hardware:** every constant in `estimator.rs`, the flow
  meter's feel mid-pour, button debounce/long-press thresholds, and the
  bootloader gesture. All build and unit-test clean; only bench use will show
  whether the tuning is right.s
