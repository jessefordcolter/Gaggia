# Instrument Course — Siglent SDS1104X-E & Analog Discovery 3

Every module uses real GaggiaMod hardware as the subject.
Every module produces a verified fact that goes into the engineering notebook.
Complete modules in order — each one builds on the last.

---

## Ground Rules

- Never use autoset. Configure every parameter manually so you understand what you're looking at.
- Every measurement gets recorded with: value, conditions, date, instrument used.
- If you can't explain why the trace looks the way it does, you don't move on.

---

## Track A — Siglent SDS1104X-E

The Siglent is your analog workhorse. 4 channels, 100MHz bandwidth.
Use it for power, DAC output, high-speed SPI/I2C signals, and multi-channel capture.

---

### A1 — Power Supply Characterization

**What you learn:** AC coupling, triggering, vertical scale, measurement functions.

**Why it matters:** Every sensor in this project is sensitive to supply noise.
You need verified numbers, not assumptions, before trusting any measurement.

**Hardware:** Tacklife MDC01, SPD1168X, WX-DC2412S. 100Ω load resistor.

**Procedure:**

1. Set supply to 5V. Connect 100Ω resistor across output terminals. This puts ~50mA load on the supply — realistic operating current for your sensor circuits.
2. Connect scope probe across output terminals. Set probe to 1X.
3. Set channel coupling to **AC**. This strips the DC offset and shows only noise.
4. Set vertical scale to **10mV/div**.
5. Set timebase to **1ms/div**.
6. Set trigger to **Auto**.
7. Use the measure function: enable **Vpp** (peak-to-peak) and **Vrms**.
8. Record both numbers for each supply.
9. Repeat at **0.1ms/div** to see high-frequency switching artifacts if present.

**Notebook entry:**
Record Vpp and Vrms for each supply at 5V, 50mA load.
Cross-reference against each supply's datasheet spec for ripple.
Any supply measuring below its spec limit gets a GREEN entry.
Any supply measuring above spec gets a RED entry — do not use for analog sensors.

**Expected findings:** The Tacklife MDC01 spec is ≤3mV rms.
If your measurement is near or below that, the "noisy" assumption in the docs is wrong and must be corrected.

---

### A2 — SSR Switching Verification

**What you learn:** AC voltage measurement, probe attenuation, safe high-voltage practice.

**Why it matters:** You need to verify the SSR actually switches when commanded,
and measure its response time. This is a safety-critical component.

**Hardware:** ZGT-40 DA SSR. Function generator or STM32 GPIO as control signal.
⚠ The load side of the SSR carries mains voltage. Do NOT probe the load side directly.
Use only a purpose-built high-voltage differential probe or a current clamp if checking load.
For this exercise, probe the control side only.

**Procedure:**

1. Drive the SSR control input with a 1Hz square wave at 3.3V (STM32 GPIO or AD3 signal generator).
2. Probe the control input on CH1.
3. Probe the SSR output status indicator if available, or use a low-voltage LED load for visual confirmation.
4. Measure the control signal: verify it reaches the SSR's minimum trigger voltage (3V per datasheet).
5. Measure on-to-off and off-to-on transition time using cursors.

**Notebook entry:**
Control voltage at STM32 GPIO output (measured).
SSR trigger threshold (from datasheet vs. measured at input).
Switching response time (measured with cursors).

---

### A3 — STM32 DAC Output

**What you learn:** DC-coupled measurement, fine vertical scaling, cursor measurement.

**Why it matters:** The FG304 pump speed is controlled by DAC voltage.
You need to verify the DAC actually outputs the voltages your code commands
before you connect it to the pump.

**Hardware:** STM32 Blackpill. Write a small test program that steps the DAC
through several known values. Measure each one.

**Procedure:**

1. Set channel coupling to **DC**.
2. Set vertical scale so the full 0–3.3V range fills most of the screen.
3. Command the DAC to output: 0V, 0.5V, 1.0V, 1.65V, 2.5V, 3.3V.
4. For each commanded value, use the scope's measure function to read actual Vavg.
5. Calculate error: (commanded − measured) / full scale × 100%.
6. Calculate the DAC's actual voltage at your target espresso RPM range.

**Notebook entry:**
DAC linearity table — commanded vs. measured voltage at each step.
Maximum error in LSB and in mV.
Verified voltage corresponding to ~600 RPM and ~900 RPM operating points.
Cross-reference against STM32 DAC spec (±2–4 LSB typical error, Datasheet Table 66).

---

### A4 — FG304 TACHO Signal

**What you learn:** Frequency measurement, triggering on digital signals, cursor timing.

**Why it matters:** The TACHO formula RPM = Hz × 60 / 32 is unverified on real hardware.
This module verifies it.

**Hardware:** FG304 pump running at known speed. Voltage divider (10kΩ/27kΩ) between TACHO OUT and probe — TACHO is 0–5V, scope input is 3.3V max on GPIO but the Siglent probe can handle 5V directly.

**Procedure:**

1. Run the pump at a commanded speed (via DAC).
2. Probe the TACHO output after the voltage divider.
3. Set coupling to DC.
4. Measure frequency using the scope's built-in frequency counter.
5. Calculate expected RPM: measured Hz × 60 / 32.
6. Compare against DAC-commanded speed.
7. Repeat at three different pump speeds.

**Notebook entry:**
TACHO frequency at each commanded speed.
Calculated RPM from TACHO formula.
Verification of RPM = Hz × 60 / 32. [FG304 datasheet + measured 2026-xx-xx]
Voltage at TACHO output after divider — confirm ≤3.3V for GPIO safety.

---

### A5 — SPI Capture: MAX6675

**What you learn:** Multi-channel digital capture, SPI timing, protocol decoding by hand.

**Why it matters:** When the MAX6675 driver is written, you need to verify
the bytes coming off the wire match what your code expects.

**Hardware:** MAX6675 thermocouple amplifier connected to STM32. K-type thermocouple.

**Procedure:**

1. Use CH1: CS (chip select). CH2: SCK (clock). CH3: MISO (data).
2. Set all channels to DC coupling, 3.3V/div.
3. Trigger on CH1 falling edge (CS goes low = transaction starts).
4. Set timebase to capture one full 16-bit transaction.
5. Use cursors to measure:
   - CS low-to-first-clock edge setup time
   - Clock period (verify ~1MHz or whatever your SPI is configured to)
   - Total transaction time (16 clocks)
6. Read the 16 bits off the MISO line manually.
7. Decode: bits[14:3] × 0.25 = temperature in °C.
8. Compare against a reference thermometer.

**Notebook entry:**
Captured SPI transaction waveform description.
Decoded temperature value and comparison to reference.
Verified bit positions for temperature and fault flag.
SPI clock frequency measured (vs. configured).

---

## Track B — Analog Discovery 3

The AD3 is your digital protocol analyzer and signal generator.
It connects to the Waveforms software on your Mac.
Use it for decoding SPI/I2C/UART byte streams, generating test signals, and network analysis.

---

### B1 — UART Decode: ESP8266 Boot Message

**What you learn:** AD3 logic analyzer setup, UART protocol decode, Waveforms software.

**Why it matters:** You need to understand what the ESP8266 is actually sending
at the byte level before writing the Rust driver that parses it.

**Hardware:** ESP8266 ESP-01 on tester board. USB-serial adapter output.

**Procedure:**

1. Open Waveforms. Select Logic Analyzer.
2. Connect DIO0 to the UART TX line from the ESP8266 (after voltage divider if needed — AD3 inputs are 3.3V tolerant).
3. Add a UART decoder: 74880 baud, 8N1, no parity.
4. Power cycle the ESP8266 (press RST).
5. Capture the boot message.
6. Add a second UART decoder at 115200 baud — watch the firmware switch baud rates.
7. Send `AT\r\n`. Capture the exchange. Decode byte by byte.

**Notebook entry:**
Boot message decoded at 74880 baud — list each readable string.
AT command exchange decoded at 115200 baud.
Exact bytes of `AT\r\n` command and `OK\r\n` response verified.
Timing from AT sent to OK received (response latency).

---

### B2 — I2C Decode: ADS1015

**What you learn:** I2C framing, address + register decode, ACK/NAK, repeated start.

**Why it matters:** When the ADS1015 driver is written, you need to verify
the correct address (0x48) is being addressed and the right register bytes are sent.

**Hardware:** ADS1015 connected to STM32 via I2C.

**Procedure:**

1. Connect DIO0 to SDA, DIO1 to SCL.
2. Add I2C decoder in Waveforms.
3. Trigger on start condition.
4. Run a single-shot ADC read from your Rust code.
5. Capture the full transaction: write config register, read conversion register.
6. Verify in the decoded output:
   - Address byte = 0x48 + write bit
   - Config register address byte
   - Config word (2 bytes) — verify PGA and MUX settings
   - Repeated start
   - Address byte = 0x48 + read bit
   - Two data bytes returned (the ADC result)
7. Convert the result bytes to a voltage using the PGA setting.

**Notebook entry:**
I2C address confirmed: 0x48 [measured 2026-xx-xx] — GREEN ink.
Config register value decoded — verify PGA and channel settings.
ADC result bytes and calculated voltage.
Comparison to Fluke 107 measurement at same test point.

---

### B3 — Signal Generator: Test Input to ADS1015

**What you learn:** AD3 signal generator, calibration of analog measurement chain.

**Why it matters:** Before trusting the ADS1015 to read real pressure sensor data,
verify the entire signal chain is accurate end-to-end with a known input.

**Hardware:** AD3 signal generator output → voltage divider → ADS1015 AIN0. STM32 reads via I2C.

**Procedure:**

1. Configure AD3 signal generator: DC output at a known voltage (e.g. 1.000V).
2. Measure the actual output with the Fluke 107. Record it.
3. Apply it to ADS1015 AIN0 input.
4. Read the ADS1015 result via STM32 and print over UART.
5. Convert count to voltage using the PGA setting.
6. Compare: generator setpoint → Fluke measurement → ADS1015 reading.
7. Repeat at 0.5V, 1.0V, 1.5V, 2.0V, 2.5V, 3.0V.
8. Plot or tabulate the error at each point.

**Notebook entry:**
ADS1015 accuracy table — generator setpoint vs. Fluke vs. ADS1015 reading.
Maximum error in mV across the pressure sensor operating range (0.5–3.28V).
Confirmation that 6mBar/count pressure resolution is achievable.
[Measured 2026-xx-xx, conditions: room temp, 5V supply]

---

### B4 — Network Analyzer: Voltage Divider Frequency Response

**What you learn:** AD3 network analyzer (Bode plot), frequency response, filter behavior.

**Why it matters:** The 10kΩ/27kΩ voltage dividers on TACHO and pressure sensor
are not purely resistive — parasitic capacitance creates a low-pass filter.
At high frequencies this attenuates the signal. You need to know where the cutoff is.

**Hardware:** 10kΩ and 27kΩ resistors on a breadboard. AD3 network analyzer.

**Procedure:**

1. Build the voltage divider: signal in → 10kΩ → junction → 27kΩ → GND.
2. Connect AD3 network analyzer: W1 (generator) to input, C1 (scope) to output.
3. Sweep frequency from 100Hz to 10MHz.
4. Read the -3dB cutoff frequency from the Bode plot.
5. Verify the divider ratio at DC: should be 27/(10+27) = 0.730.

**Notebook entry:**
Voltage divider ratio measured at DC: [measured] vs. calculated 0.730.
-3dB cutoff frequency: [measured].
Conclusion: TACHO signal at [max pump RPM] = [Hz] — is this below the cutoff? Yes/No.
[Measured 2026-xx-xx, components verified with TC1 tester first]

---

### B5 — Logic Analyzer: Full Shot Capture

**What you learn:** Multi-channel simultaneous capture, long record length, event correlation.

**Why it matters:** This is the capstone. Capture every digital signal active during a shot
simultaneously, correlate them in time, and verify the state machine is behaving correctly.

**Hardware:** STM32 with Phase 5+ firmware running. All sensors active.

**Channels to capture:**
- UART TX (ESP8266 — data going to tablet)
- SPI CS, SCK, MISO (MAX6675 temperature reads)
- I2C SDA, SCL (ADS1015 pressure reads)
- SSR GPIO (boiler control signal)
- FG304 DAC output (on Siglent CH1 simultaneously)
- TACHO input (on Siglent CH2 simultaneously)

**Procedure:**

1. Configure AD3: 6 logic channels as above. Long record — capture full 30-second shot.
2. Configure Siglent: CH1 = DAC output, CH2 = TACHO. Long memory mode.
3. Start both instruments. Press brew.
4. After shot completes, export all data.
5. Correlate events: when does the SSR fire? When does pressure reach 9 bar? When does auto-stop trigger?

**Notebook entry:**
Shot timeline — key events with timestamps.
Verified state machine transitions (IDLE → BREWING → IDLE).
Pressure ramp-up time to 9 bar.
Temperature stability during shot (°C peak-to-peak variation).
Pump TACHO frequency at steady-state pressure.

---

## Completion Criteria

A module is complete when:
- The measurement is recorded in the notebook with value, conditions, date, instrument
- You can explain why the trace looks the way it does
- The notebook entry is GREEN (verified) or PURPLE (unverified with a clear reason)

No module is complete from memory alone.
