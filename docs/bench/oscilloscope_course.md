# Oscilloscope & AD3 — Project-Driven Course

All modules use the Gaggia hardware. Every measurement produces data that goes
directly into the engineering notebook and informs a design decision.

---

## Siglent SDS1104X-E

### Module 1 — Power Supply Characterisation *(current)*
**Skill:** AC coupling, vertical scaling, noise measurement
**Project output:** Verified noise floor for each bench supply — informs which
supply is safe for analog sensor circuits

Procedure: measure ripple (mVrms) on Tacklife, SPD1168X, and WX-DC2412S under
realistic load. Record peak-to-peak and rms for each.

---

### Module 2 — UART Signals
**Skill:** Triggering on edges, timebase, measuring bit period
**Project output:** Verify ESP8266 UART at 115200 baud — confirm bit timing
before writing the Rust driver

Procedure: probe TX line during AT command exchange. Measure one bit period.
Confirm 1/115200 = 8.68 µs. Identify start bit, data bits, stop bit.

---

### Module 3 — SPI Signals (MAX6675)
**Skill:** Multi-channel capture, protocol timing
**Project output:** Verify MAX6675 SPI transaction — confirm 16-bit frame,
clock polarity, CS timing before writing the driver

Procedure: probe CLK, MISO, CS simultaneously. Capture one temperature read.
Decode the 16-bit word manually and verify against known room temperature.

---

### Module 4 — DAC Output + Pump Speed
**Skill:** DC accuracy measurement, fine vertical resolution
**Project output:** Verify STM32 DAC output voltage at commanded RPM values —
confirms pump speed control before connecting the pump

Procedure: measure DAC output at several set points. Compare to calculated
expected voltage. Record linearity.

---

### Module 5 — TACHO Frequency
**Skill:** Frequency measurement, period counting
**Project output:** Verify TACHO formula (RPM = Hz × 60 / 32) against actual
pump speed — calibrates the tachometer feedback

Procedure: probe TACHO line with pump running at known set point. Measure
frequency. Calculate RPM. Compare to commanded speed.

---

### Module 6 — SSR Switching
**Skill:** Time-proportional control, duty cycle measurement
**Project output:** Verify PID SSR output — confirm 1-second window and correct
duty cycle at various power levels

Procedure: probe SSR control signal. Measure on-time vs period. Confirm
duty cycle matches PID output.

---

## Analog Discovery 3

The AD3 complements the Siglent: where the Siglent shows analog signal quality,
the AD3 decodes digital protocol bytes. Use them together.

---

### Module 1 — UART Decoding (ESP8266)
**Skill:** Logic analyzer setup, UART protocol decoder
**Project output:** See actual AT command bytes in ASCII — confirms the Rust
driver is sending correct strings

Procedure: connect DIO0 to ESP8266 TX. Set up UART decoder at 115200 baud.
Capture an AT+CWJAP command. Read the decoded bytes.

---

### Module 2 — SPI Decoding (MAX6675)
**Skill:** SPI protocol decoder, multi-channel logic capture
**Project output:** Decoded temperature bytes from MAX6675 — verify driver is
reading the correct register values

Procedure: connect DIO0-2 to CLK, MISO, CS. Set up SPI decoder. Capture a
temperature read. Confirm decoded value matches expected temperature.

---

### Module 3 — I2C Decoding (ADS1015)
**Skill:** I2C protocol decoder, address + register identification
**Project output:** Confirm ADS1015 address (0x48), register writes and reads —
verify driver before connecting pressure sensor

Procedure: connect DIO0-1 to SCL, SDA. Set up I2C decoder. Capture a
conversion read. Confirm address byte, config register write, result register read.

---

### Module 4 — Signal Generator for Sensor Testing
**Skill:** Waveform generator, simulating sensor outputs
**Project output:** Test ADS1015 driver without the pressure sensor connected —
inject a known voltage and verify the driver reads it correctly

Procedure: use AD3 waveform generator to output a known DC voltage into ADS1015
AIN0. Read the result via the Rust driver. Confirm value matches.

---

## Order of execution

Follow the project phases — each module maps to the driver being written at
that phase. Do not jump ahead.

| Phase | Siglent module | AD3 module |
|-------|---------------|------------|
| 0 (now) | 1 — Power supplies | — |
| 1 — ESP8266 | 2 — UART signals | 1 — UART decoding |
| 2 — FG304 | 4 — DAC output, 5 — TACHO | — |
| 3 — MAX6675 | 3 — SPI signals | 2 — SPI decoding |
| 4 — ADS1015 | — | 3 — I2C decoding, 4 — Signal gen |
| 5 — SSR/PID | 6 — SSR switching | — |
