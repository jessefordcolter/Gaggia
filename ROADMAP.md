# GaggiaMod — Development Roadmap

Phases are ordered by development dependency.
Complete each phase before starting the next.
Each phase produces a working, testable result.

**Hardware target:** STM32F411CEU6 Blackpill throughout.
**Firmware:** Rust + Embassy.

---

## Phase 0 — Foundation ✅ *complete*

**Goal:** Clean workspace, working build environment, all docs updated.

- [x] Create Cargo workspace structure
- [x] Configure .cargo/config.toml for STM32F411
- [x] Write memory.x from verified datasheet values
- [x] Update all documentation for Rust/Embassy/STM32
- [x] Initialize git repository and push to GitHub
- [x] Scaffold all driver crates (Cargo.toml + empty lib.rs)
- [x] Scaffold runner crate (Cargo.toml + empty main.rs)
- [x] Install VSCode extensions and configure rust-analyzer
- [x] Confirm workspace builds with `cargo build`
- [x] Flash ESP-01 with AT firmware — verified responding to AT commands

**Milestone:** Clean Rust workspace builds without errors. ✅

---

## Phase 1 — ESP8266 Wi-Fi Bridge *(current phase)*

**Goal:** Get the tablet talking to the Blackpill over Wi-Fi before writing any sensor drivers.
Wi-Fi comes first because every subsequent phase benefits from over-air logging and monitoring.

---

### Step 1 — Siglent Module 1: Power Supply Characterisation *(do first)*

> Siglent Module 1 was mapped to Phase 0 but not completed. Do it now before any driver work.
> You need to know which supplies are safe for analog circuits before connecting sensors.

- [ ] Set Siglent probe to each bench supply output under realistic load
- [ ] AC couple the probe — removes DC offset, shows ripple only
- [ ] Measure peak-to-peak ripple (Vpp) on each supply: Tacklife, SPD1168X, WX-DC2412S
- [ ] Measure RMS ripple (Vrms) on each supply
- [x] SPD1168X: 72mVpp / 16.26mV RMS high-freq noise, no low-freq ripple — SAFE
- [ ] Tacklife: high-freq numbers at 50ns/div — PENDING
- [ ] WX-DC2412S: pending mains wiring
- [ ] Notebook entry (Bench Equipment page): record Vpp and Vrms per supply, conclusion on which are safe for analog circuits. Cite: [Measured, Siglent SDS1104X-E, 2026-06-09, 6.2Ω load]

**Milestone:** Noise floor of every supply known and recorded.

---

### Step 2 — Siglent Module 2: UART Signal Verification

> Verify the signal before writing the driver. This gives you ground truth —
> when the driver sends something wrong, you can see it on the scope.

- [ ] Probe ESP-01 TX line on tester board
- [ ] Set trigger: rising edge, timebase ~20 µs/div
- [ ] Send `AT` from CoolTerm
- [ ] Measure one bit period — confirm 8.68 µs (1 ÷ 115200)
- [ ] Identify start bit (low), 8 data bits, stop bit (high)
- [ ] Notebook entry (ESP8266 page): bit period measured, matches 1/115200 ✓. Cite: [Measured, Siglent, date]

**Milestone:** UART signal verified. Safe to write the driver.

---

### Step 3 — Write drivers/esp8266/src/lib.rs

- [ ] Design the driver API (what functions does a caller need?)
- [ ] Implement AT command send/receive over embedded-io UART traits
- [ ] Implement Wi-Fi join (AT+CWJAP)
- [ ] Implement JSON payload send over TCP
- [ ] Write full unit test suite using embedded-hal-mock
- [ ] All unit tests pass on host machine

---

### Step 4 — AD3 Module 1: UART Decoding

> After the driver sends real AT commands, decode them byte-by-byte.
> Catches subtle bugs — wrong byte order, missing terminators, encoding errors.

- [ ] Connect AD3 DIO0 to ESP-01 TX line
- [ ] Set up UART decoder at 115200 baud in Waveforms
- [ ] Trigger from STM32 sending AT+CWJAP
- [ ] Read decoded ASCII bytes — confirm they match what the driver intended
- [ ] Notebook entry (ESP8266 page): AT+CWJAP decoded correctly. Cite: [AD3, date] — GREEN ink

**Milestone:** Driver verified at the byte level.

---

### Step 5 — Integration Test

- [ ] ESP8266 connects to home Wi-Fi network
- [ ] STM32 sends a JSON payload visible on the Nexus 7

**Phase 1 complete when:** Any data the firmware produces can be monitored on the tablet. All subsequent phases build on this.

---

## Phase 2 — FG304 Pump Driver

**Goal:** Write and test the pump driver in isolation before touching the machine.

**Deliverables:**

- Implement `drivers/fg304/src/lib.rs`
- DAC speed control (0–3.3 V covers full espresso operating range)
- TACHO feedback reading (RPM = Hz × 60 / 32)
- Fault pin monitoring
- Full unit test suite

**Testing:**

- [ ] Driver builds against embedded-hal traits
- [ ] Unit tests pass on host machine
- [ ] DAC outputs correct voltage at target RPM on bench
- [ ] TACHO reads correct RPM from running pump
- [ ] Fault pin detection works correctly
- [ ] Pump stops and requires speed = 0 to restart after fault

**Bench verification (oscilloscope_course.md):**

- [ ] Siglent Module 4 — measure DAC output voltage at several RPM set points, record linearity
- [ ] Siglent Module 5 — probe TACHO line, measure frequency, verify RPM = Hz × 60 / 32

**Milestone:** Pump driver verified on bench. Safe to integrate.

---

## Phase 3 — MAX6675 Temperature Driver

**Goal:** Read boiler temperature reliably.

**Deliverables:**

- Implement `drivers/max6675/src/lib.rs`
- SPI read — 16-bit protocol, temperature = bits[14:3] × 0.25
- Open-circuit fault detection (bit 2)
- Minimum 250 ms between reads enforced
- Full unit test suite

**Testing:**

- [ ] Driver builds against embedded-hal traits
- [ ] Unit tests pass on host machine
- [ ] Reads room temperature correctly on bench (~20 °C)
- [ ] Open-circuit fault detected correctly
- [ ] 250 ms minimum read interval enforced

**Bench verification (oscilloscope_course.md):**

- [ ] Siglent Module 3 — probe CLK/MISO/CS, capture one 16-bit SPI frame, decode manually against room temp
- [ ] AD3 Module 2 — SPI decode MAX6675 transaction, verify decoded value matches expected temperature

**Milestone:** Temperature driver verified on bench.

---

## Phase 4 — ADS1015 + XDB401 Pressure Driver

**Goal:** Read brew pressure reliably via I2C ADC.

**Deliverables:**

- Implement `drivers/ads1015/src/lib.rs`
- Implement `drivers/xdb401/src/lib.rs` (pressure conversion)
- I2C address 0x48, PGA ±4.096 V
- Conversion: 0.5–4.5 V → 0–12 bar (6 mbar per count)
- Full unit test suite

**Testing:**

- [ ] ADS1015 detected on I2C bus at address 0x48
- [ ] Reads 0 bar correctly at rest
- [ ] Reads known pressure correctly on bench
- [ ] Unit tests pass on host machine

**Bench verification (oscilloscope_course.md):**

- [ ] AD3 Module 3 — I2C decode ADS1015 transaction, confirm address 0x48, config write, result read
- [ ] AD3 Module 4 — inject known DC voltage into AIN0 via AD3 signal generator, verify driver reads correct value

**Milestone:** Pressure driver verified on bench.

---

## Phase 5 — Temperature PID + SSR Control

**Goal:** Replace stock thermostat with PID boiler control.

**Prerequisites:** Phase 3 complete.

**Deliverables:**

- Temperature PID implementation in runner
- SSR control (time-proportional, 1-second window)
- Safety interlock: over-temperature → SSR off → FAULT
- Safety interlock: thermocouple open-circuit → FAULT
- Brew setpoint: 93 °C / Steam setpoint: 145 °C

**Testing:**

- [ ] Machine heats to 93 °C and holds within ±2 °C
- [ ] Over-temperature FAULT triggers correctly
- [ ] Thermocouple open-circuit FAULT triggers correctly
- [ ] SSR switching verified with multimeter

**Bench verification (oscilloscope_course.md):**

- [ ] Siglent Module 6 — probe SSR control signal, measure on-time vs period, confirm duty cycle matches PID output

**Milestone:** Machine makes espresso with PID temperature control.
Pump is still stock Ulka at this phase.

---

## Phase 6 — Pump Integration + Pressure PID

**Goal:** Replace Ulka pump with FG304, implement closed-loop pressure control.

**Prerequisites:** Phases 2, 4, 5 complete.

**Deliverables:**

- Physical: install FG304, pressure transducer, overpressure valve, pre-filter, tubing
- Pressure PID targeting 9 bar during brewing
- Pump fault detection → FAULT state
- Pump restart-after-fault sequence (speed = 0 required)
- Low-water stub interlock (digital sensor placeholder until Phase 7)

**Testing:**

- [ ] Pressure reads 0 bar at rest
- [ ] Pump responds to speed commands
- [ ] Pressure PID holds 9 bar within ±0.5 bar
- [ ] Over-pressure FAULT triggers correctly
- [ ] Pump fault detection works

**Milestone:** Machine makes espresso with temperature AND pressure PID.

---

## Phase 7 — Water Level Safety

**Goal:** Dry-pump prevention via VL53L0X ToF sensor.

**Prerequisites:** Phase 6 complete.

**Deliverables:**

- Implement `drivers/vl53l0x/src/lib.rs`
- Calibrate mounting height for full and empty thresholds
- Set SAFETY_LOW_WATER_MM constant
- Low-water → pump disabled → FAULT
- Optional: hardware float switch as hard cut-off

**Testing:**

- [ ] Sensor reads correct distance at various fill levels
- [ ] Low-water FAULT triggers before reservoir is fully empty
- [ ] Machine refuses to brew with low-water condition
- [ ] Fault clears after reservoir is refilled

**Milestone:** Machine safe to leave unattended — no dry-pump risk.

---

## Phase 8 — HX711 Scale + Dose-by-Weight

**Goal:** Auto-stop shot at target output weight.

**Prerequisites:** Phase 6 complete.

**Deliverables:**

- Implement `drivers/hx711/src/lib.rs`
- Tare and calibration routine
- Auto-stop pump when target weight reached (default 36 g)
- Calibration constants stored in STM32 flash

**Testing:**

- [ ] Scale reads 0 g tared correctly
- [ ] Scale reads known weight within ±0.5 g
- [ ] Shot auto-stops at target weight

**Milestone:** Fully automated dose-by-weight workflow.

---

## Phase 9 — Hardening & Installation

**Goal:** Production-ready firmware permanently installed in machine.

- [ ] Enable watchdog timer — resets chip if firmware hangs, SSR defaults to off
- [ ] Comprehensive unit tests for all drivers
- [ ] PCB design — replace breadboard with custom control board
- [ ] Cable management and permanent installation
- [ ] Calibration procedure documented for each sensor
- [ ] Stress test — 30+ shot session
- [ ] All safety interlocks verified under real conditions

**Milestone:** Production-ready stealth build complete.

---

## Quick-Start (Phase 0 → Phase 1)

1. Open workspace: `code ~/projects/Gaggia`
2. Run `cargo build` — confirm 0 errors
3. Connect ST-Link debugger
4. Start with `drivers/esp8266` — Wi-Fi bridge first
