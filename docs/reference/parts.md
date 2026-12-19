# Parts: specifications and datasheet citations

Owner of: part specs and where each comes from (§14), and the thread register (D-057).
What is in hand or on order is in `ROADMAP.md` §8; open questions are in §9, with their methods in `bench.md`. Wiring rules (grounding, dividers, brown wire) are in §3.3 and are not repeated here.

**Citations** follow §4.4: `[Datasheet Table X, p.Y]` or `[Measured, date, conditions]`. Page numbers are PDF pages of the files in `hardware/datasheets/` (git-ignored; listed with document IDs in its `README.md`); a table number is given where the datasheet numbers its tables. A value with no citation is marked *unverified* and must not be used in code until it is cited.

## Fluid-o-Tech FG304XD0PT10000: pump-motor unit (integrated driver)

Sources: `Pump/fg-gear-pump-motor-unit-manual.pdf` (MANUAL - FG en - 04/16), `Pump/mg300-gear-pump-datasheet.pdf`. Model code decoding: §8.1.

| Parameter | Value | Source |
|---|---|---|
| Supply, functional range | 20–29 V DC, 24 V typ | [FG304 manual, p.3] |
| Supply, absolute max | ±35 V | [FG304 manual, p.3] |
| Current, continuous duty (> 30 min) | 2.5 A max (60 W), at 25 °C ambient and fluid | [FG304 manual, p.3] |
| Current, intermittent | 3.5 A max (84 W); derate above 25 °C air/fluid or without ventilation | [FG304 manual, p.3] |
| Speed range | 300–5000 rpm | [FG304 manual, p.1] |
| SPEED_IN (orange) | < 0.2 V → stopped; 0.3–5 V → 300–5000 rpm, linear ±5 % (no load, brown connected); input impedance 162 kΩ; abs. max −5 to 15 V | [FG304 manual, p.2–3] |
| Brown not connected | Allowed; speed linearity may exceed ±5 % (our configuration, D-051) | [FG304 manual, p.2] |
| TACHO OUT (yellow) | 0–5 V square wave, TTL push-pull through 390 Ω, max 5 mA source, max 2.7 kHz; Voh 3.8 V min | [FG304 manual, p.2–3] |
| Tacho formula | rpm = Hz × 60 / 32 | [FG304 manual, p.2] |
| DIRECTION (green) | < 2 V clockwise (pump side); > 4 V counter-clockwise | [FG304 manual, p.2] |
| Thermal protection | Stops at 120 °C internal; restarts when < 110 °C **and** speed input = 0 | [FG304 manual, p.3] |
| Under-voltage | Stops < 15.5 V; restarts > 16.5 V **and** speed input = 0 | [FG304 manual, p.3] |
| Over-voltage | Stops > 30 V; restarts < 29 V **and** speed input = 0 | [FG304 manual, p.3] |
| Stall | Stops if it cannot rotate for 1 s; restarts when speed input = 0 | [FG304 manual, p.3] |
| Discharge pressure | **Must not exceed 12 bar** in any event; discharge piping rated 12 bar, 1.5 safety factor suggested | [FG304 manual, p.3] |
| Static pressure (pump head) | 20 bar max | [MG300 datasheet, p.1] |
| Ambient temperature | 5–40 °C at max torque (70 °C at 70 mNm) | [FG304 manual, p.1] |
| Fluid temperature | 55 °C at max torque (95 °C at lower torque) | [FG304 manual, p.1] |
| Gear material temperature | PEEK −45 to 120 °C | [MG300 datasheet, p.1] |
| Displacement | 0.3 mL/rev (04 gear size, nominal) | [MG300 datasheet, p.4] |
| Inlet filter | ≥ 10 µm, large area; vacuum gauge after it, clean when vacuum rises > 0.1 bar | [FG304 manual, p.3] |
| Dry running | Not allowed (accelerated wear) | [FG304 manual, p.1,3] |
| Solenoid valves | Only after the pump, operated only after the pump has stopped | [FG304 manual, p.3] |
| Overpressure | Mag coupling does not limit discharge pressure: a relief valve after the pump is required | [FG304 manual, p.1] |
| Thread sealant | Must not enter the pump | [FG304 manual, p.1] |
| Protection | IP52 (driver version) | [FG304 manual, p.1] |

## XDB401 pressure transmitter

No PDF datasheet exists. Source: the maker's product page, XDB401 Pro SS316L (`xdbsensor.com/product/xdb401-pro-ss316l-pressure-transducer-for-coffee-machine/`), retrieved 2026-12-10, cited as [XDB401 Pro page]. Thread option G1/4 matches the measured 1/4" BSP.

| Parameter | Value | Source |
|---|---|---|
| Range | 0–1.2 MPa (0–12 bar) | Label; V-12 closed |
| Output | 0.5–4.5 V (order code C) | [XDB401 Pro page]; ratiometric *unverified* (not stated) |
| Supply | DC 5–12 V; order code 0 = 5 V, 1 = 12 V, 3 = 3.3 V | [XDB401 Pro page]; which code is in hand *unverified* |
| Accuracy | ±1 % FS; temperature drift ≤ ±0.03 % FS/°C | [XDB401 Pro page] |
| Overload / burst | 150 % FS (18 bar) / 300 % FS (36 bar) | [XDB401 Pro page] |
| Protection | IP65 / IP67 | [XDB401 Pro page] |
| Wires | Red VCC, black GND, yellow signal | *unverified*: check at the part |
| Process thread | 1/4" BSP; joined to the NPT circuit by a 1/4" BSP → 1/8" NPT adapter | [Measured, 2026-12-10, owner, thread gauge] (V-14) |
| Operating temperature | −40 to 105 °C; compensated −20 to 80 °C; media temperature not stated | [XDB401 Pro page] (V-02) |

## TI ADS1015: 12-bit I²C ADC

Source: `ads1015.pdf` (33 pages).

| Parameter | Value | Source |
|---|---|---|
| Supply (VDD) | 2.0–5.5 V | [ADS1015 datasheet, p.4] |
| Analog input range | GND to VDD; never more than VDD + 0.3 V on any input | [ADS1015 datasheet, p.2–3] |
| Full-scale range (PGA) | ±6.144, ±4.096, ±2.048, ±1.024, ±0.512, ±0.256 V | [ADS1015 datasheet, p.3,10] |
| Data rate | 128, 250, 490, 920, 1600, 2400, 3300 SPS; ±10 % variation | [ADS1015 datasheet, p.3] |
| Digital pins (SDA, SCL, ADDR) | −0.5 to 5.5 V abs. max; VIH 0.7 VDD | [ADS1015 datasheet, p.2–3] |
| I²C address | 0x48 with ADDR to GND (4 addresses via GND/VDD/SDA/SCL) | [ADS1015 datasheet, p.8,14] |

Pressure resolution with the XDB401 and divider: D-052.

## Maxim MAX6675: K-type thermocouple-to-digital converter

Source: `MAX6675.pdf` (8 pages).

| Parameter | Value | Source |
|---|---|---|
| Supply | 3.0–5.5 V; 0.7 mA typ, 1.5 mA max | [MAX6675 datasheet, p.2] |
| Range | 0 to +1023.75 °C | [MAX6675 datasheet, p.4] |
| Resolution | 0.25 °C (12 bit) | [MAX6675 datasheet, p.1–2] |
| Thermocouple error, 0–700 °C, TA = 25 °C | ±8 LSB at 3.3 V (±9 LSB at 5 V) | [MAX6675 datasheet, p.2] |
| Cold-junction compensation error, TA −20 to +85 °C | ±3.0 °C | [MAX6675 datasheet, p.2] |
| Conversion time | 0.17 typ, 0.22 s max (sets the minimum read interval) | [MAX6675 datasheet, p.2] |
| SPI clock | 4.3 MHz max | [MAX6675 datasheet, p.3] |
| Frame (16 bit) | D15 dummy sign (0) · D14–D3 temperature, MSB first · D2 = 1 when the thermocouple is open · D1 device ID (0) · D0 three-state | [MAX6675 datasheet, p.5–6] |
| Open-TC detection | Works only with T− grounded | [MAX6675 datasheet, p.5] |
| Accuracy notes | Sensitive to supply noise and board self-heating; see layout guidance | [MAX6675 datasheet, p.5] |

## ST STM32F411CEU6 (WeAct Blackpill v3.1)

Sources: `STM32/STM32f411ce_Datasheet.pdf` (DS10314 Rev 8), `STM32/AN2606.pdf` (AN2606 Rev 71), `STM32/STM32F411CEU6_ReferenceManual.pdf`, `STM32/STM32F4x1 v2.0+ Pin Layout.pdf`, `STM32/WeAct_MiniF4x1Cx_V31_SchDoc.pdf` (board schematic, V3.1).

| Parameter | Value | Source |
|---|---|---|
| Core | Cortex-M4F, up to 100 MHz | [STM32F411 datasheet DS10314, p.1] |
| Memory | 512 KB flash, 128 KB SRAM | [STM32F411 datasheet DS10314, p.1] |
| Supply and I/O | 1.7–3.6 V | [STM32F411 datasheet DS10314, p.1] |
| Crystals (board) | HSE: Y2, 25 MHz (9 pF load; 8 pF caps C11, C12) on PH0-OSC_IN / PH1-OSC_OUT; can marked **SJK 25.000** on our board. LSE: Y1, 32.768 kHz (6 pF load; 1.5 pF caps C9, C10) on PC14 / PC15; can marked **TSS3643** (not a frequency marking; identified as Y1 because the board has only two crystals). The firmware clocks the USART and timers from the HSE (V-20, D-079) | [WeAct MiniF4x1Cx V3.1 schematic, Y1/Y2]; markings [owner, 2026-12-13] |
| Clock plan (P2.3) | HSE 25 MHz (in range: 4–26 MHz) → PLL: M = 13 (VCO in 1.92 MHz; must be 1–2 MHz, 2 MHz advised), N = 208 (VCO out 400 MHz; must be 100–432 MHz), P = 4 → **SYSCLK 100.000 MHz**. AHB and APB2 at 100 MHz (max 100), APB1 at 50 MHz (max 50). USART baud error from the 1/16-step divider (USARTDIV = f / (16 × baud)): USART1/6 on APB2: 115200 +0.006 %, 921600 −0.45 %, **1 Mbaud 0.000 %** (6.25); USART2 on APB1: 115200 +0.006 %, 1 Mbaud 0.000 % (3.125). The only clock error left is the crystals' own ppm tolerance (D-079, V-20). Trade-off: 400 MHz can't give USB's exact 48 MHz (no integer Q), so USB stays unused (flashing is SWD, the link is UART); if USB is ever needed, 96 MHz (M = 25, N = 192, P = 2, Q = 4: VCO in 1 MHz, VCO out 192 MHz, USB 48 MHz) keeps 1 Mbaud exact (USARTDIV 6.0) | [DS10314 Rev 8, p.21 (bus maxima), p.85 (HSE range)]; [RM0383 Rev 3, RCC_PLLCFGR §6.3.2, p.105]; [WeAct MiniF4x1Cx V3.1 schematic, Y2]; error figures computed |
| Analog | 1 × 12-bit ADC; **no DAC**; SPEED_IN is driven by timer PWM + RC filter (D-068) | [STM32F411 datasheet DS10314, p.1] |
| ROM bootloader UART | USART1: RX PA10, TX PA9; 8 bits, even parity, auto baud; entry BOOT0 = 1, BOOT1 (PB2) = 0. USART2 (PD5/PD6) is not bonded on the 48-pin package | [AN2606 Rev 71, Table 84, p.190; Table 2]; [DS10314, Figure 10, p.35] (V-07) |
| Bootloader also probes | SPI1 PA4–PA7 (PA6 as output), SPI2 PB12–PB15, I2C1 PB6/PB7, I2C2 PB10/PB3, I2C3 PA8/PB4, USB DFU PA11/PA12 | [AN2606 Rev 71, Table 84, p.190–192] |
| Bootloader baud detection | STM32F4: software detection, maximum jitter **−6 %** at 115200 bps; AN2606 advises retrying the connection or a lower rate (e.g. 56000) | [AN2606 Rev 71, §4.5 p.52; Table 6, p.53] |
| USART speed | USART1 and USART6 up to 12.5 Mbit/s; USART2 up to 6.25 Mbit/s | [DS10314 Rev 8, p.30] |
| USART baud rate | baud = f_PCLK / (8 × (2 − OVER8) × USARTDIV); USARTDIV is fixed-point (12-bit mantissa, 4-bit fraction at OVER8 = 0) | [RM0383 Rev 3, §19.3.4, p.518] |
| USART receiver tolerance (total clock deviation, both ends) | 8 data bits (M = 0), 16× oversampling: **3.75 %** (DIV fraction 0) / **3.33 %** (fraction ≠ 0) with 3-sample bits; 4.375 % / 3.88 % with ONEBIT. 9-bit words (M = 1, e.g. 8E1): 3.41 % (fraction 0) | [RM0383 Rev 3, Tables 83–84, p.528–529] |
| HSI (internal 16 MHz RC) accuracy | Factory-calibrated: ±1 % at 25 °C; **−4 to +4 % over −10 to 85 °C**; −8 to +4.5 % over −40 to 105 °C. Too loose for a UART inside a hot machine: clock the chip from the HSE crystal (V-20) | [DS10314 Rev 8, Table 39, p.87] |

## Mean Well IRM-90-24ST: 24 V machine supply (D-071)

Source: `PSU/IRM-90-SPEC.pdf` (IRM-90-SPEC 2026-06-16).

| Parameter | Value | Source |
|---|---|---|
| Output | 24 V, 3.75 A (90 W) convection; peak 4.13 A for 10 s, ≤ 33 % duty per 30 s | [IRM-90-SPEC, p.2] |
| Ripple & noise | 200 mVp-p max (20 MHz, 0.1 µF ∥ 47 µF termination) | [IRM-90-SPEC, p.2] |
| Voltage tolerance | ±2.0 % | [IRM-90-SPEC, p.2] |
| Input | 80–305 VAC, 47–63 Hz; 1.9 A typ at 115 VAC; cold-start inrush 30 A typ at 115 VAC | [IRM-90-SPEC, p.2] |
| Efficiency | 93 % typ | [IRM-90-SPEC, p.2] |
| Overload | 115–160 % of rated power, hiccup mode, auto-recovers | [IRM-90-SPEC, p.2] |
| Over-voltage | 25.2–32.4 V, latch off (re-power to recover) | [IRM-90-SPEC, p.2] |
| Working temperature | −40 to +85 °C with derating: 100 % load to ≈ 50 °C (100 VAC) / ≈ 55 °C (230 VAC), 75 % at 60 °C, 50 % at 70 °C, 5 % at 85 °C; full load at ≥ 100 VAC input | [IRM-90-SPEC, p.3, derating curves] |
| Insulation | Class II; I/P–O/P 4 kVAC withstand; leakage < 0.25 mA at 240 VAC | [IRM-90-SPEC, p.1–2] |
| Safety | UL62368-1, IEC62368-1, IEC60335-1, EN60335-1, EN62368-1 | [IRM-90-SPEC, p.2] |
| Input fuse | None shown in the block diagram (branch fuse: D-071) | [IRM-90-SPEC, p.3] |
| Maximum capacitive load | Not specified | [IRM-90-SPEC, p.2] |
| Size | ST (screw terminal): 109 × 52 × 33.5 mm, 4 × ⌀3.5 mounting holes; 0.219 kg | [IRM-90-SPEC, p.2, p.4] |

## Traco Power TSR 1-2450E: 5 V buck (D-071)

Source: `PSU/tsr1e_datasheet.pdf` (TSR 1E series, October 8, 2026).

| Parameter | Value | Source |
|---|---|---|
| Input | 7–36 VDC (24 V nominal); non-isolated | [TSR 1E, p.1–2] |
| Output | 5 V, 1000 mA max; set accuracy ±4 % | [TSR 1E, p.1–2] |
| Efficiency | 92 % typ | [TSR 1E, p.1] |
| Ripple & noise | 80 mVp-p typ (20 MHz) | [TSR 1E, p.2] |
| Capacitive load | 1000 µF max; no external capacitors required; no minimum load | [TSR 1E, p.1–2] |
| Protection | Short circuit continuous, auto-recovery; current limit 350 % max; over-temperature latch-off at 150 °C | [TSR 1E, p.2] |
| Temperature | −40 to +85 °C; full load to 61 °C, then −4.17 %/K; case 105 °C max | [TSR 1E, p.1–2] |
| Switching frequency | 520 kHz typ | [TSR 1E, p.2] |

## Espressif ESP32-C3 (on the Seeed XIAO ESP32-C3, D-010)

Sources: `ESP32/esp32-c3_datasheet_en.pdf` (ESP32-C3 Series Datasheet v2.5), `ESP32/esp32-c3_technical_reference_manual_en.pdf` (ESP32-C3 TRM v1.4), `ESP32/xiao-esp32c3-113991054.pdf` (Seeed industrial product datasheet, SKU 113991054, updated 2026-11-15).

| Parameter | Value | Source |
|---|---|---|
| UARTs | UART0 and UART1; asynchronous up to **5 Mbps**; hardware (CTS/RTS) and software (XON/XOFF) flow control; GDMA access via UHCI0 | [ESP32-C3 DS v2.5, §4.2.1.1, p.47] |
| UART clock | Core clock source selected by UART_SCLK_SEL: APB_CLK, RC_FAST_CLK or XTAL_CLK. Use APB_CLK or XTAL_CLK (crystal-derived), never RC_FAST_CLK (D-079) | [ESP32-C3 TRM v1.4, §26.4.1, p.551] |
| UART baud rate | baud = f_source / (UART_CLKDIV + UART_CLKDIV_FRAG / 16); up to 5 Mbaud from 80 MHz. At 80 MHz: 1 Mbaud and 2 Mbaud exact, 115200 +0.001 %, 921600 −0.008 % | [ESP32-C3 TRM v1.4, §26.4.3.1, p.553]; errors computed |
| UART pins | UART0 has fixed IO MUX pins U0TXD = GPIO21, U0RXD = GPIO20; UART0, and UART1 on any GPIO, can also be routed through the GPIO matrix. GPIO20/21 are "use with caution" (UART0 interface) | [ESP32-C3 DS v2.5, §2.3.4, p.23; Table 2-1 p.17; IO MUX table p.20] |
| XIAO header | TX = GPIO21 (D6), RX = GPIO20 (D7) | [XIAO ESP32-C3 datasheet, *Hardware Overview*, p.5] |
| Boot messages | By default the ROM prints boot messages on **UART0** and USB Serial/JTAG during SPI boot; EFUSE_UART_PRINT_CONTROL and GPIO8 can disable UART0 printing | [ESP32-C3 DS v2.5, §3.2, Table 3-4, p.31–32] |
| Power-up glitch | U0RXD (GPIO20): low-level output glitch, 5 ns typical | [ESP32-C3 DS v2.5, Table 2-2, p.18] |
| 5 V pin (XIAO) | Connected to USB 5 V. As an input it needs a diode, anode to the supply, cathode to the pin (D-110) | [Seeed wiki, *Getting Started with XIAO ESP32C3*, read 2026-12-18] |
| Working temperature (XIAO) | −40 to 85 °C | [Seeed wiki, *Getting Started with XIAO ESP32C3*, read 2026-12-18] |
| Crystal (XIAO) | 40 MHz | [Measured 2026-12-10, espflash report; `docs/machine/technical-reference.md`] |

## Worldsemi WS2812B: addressable RGB LED (V-03)

**Not used in v1** (D-076: red single-colour LEDs); kept for the RGB backlog item.

Source: `WS2812B.pdf` (Worldsemi; no revision printed, Adafruit-hosted copy).

| Parameter | Value | Source |
|---|---|---|
| Supply VDD | +3.5 to +5.3 V (absolute maximum) | [WS2812B, p.2] |
| Data input high VIH | ≥ 0.7 VDD (3.5 V at VDD = 5 V); VIL ≤ 0.3 VDD | [WS2812B, p.3] |
| Data timing | 800 kbit/s; T0H 0.4 µs, T1H 0.8 µs, T0L 0.85 µs, T1L 0.45 µs (±150 ns); reset low > 50 µs | [WS2812B, p.3] |
| Operating junction temperature | −25 to +80 °C; electrical characteristics given for TA −20 to +70 °C | [WS2812B, p.2–3] |
| Full-white current | Not stated in this datasheet; ≈ 60 mA per LED used as the budget estimate (*unverified*) | — |

## Solenoid RC snubber (D-067, §8.2 #25)

The RobotDyn module has none (owner, 2026-12-10; D-059). **Used as supplied (D-067).** Future upgrade: replace C1 with a 0.1 µF X2 capacitor rated ≥ 275 VAC. **Measured 2026-12-12 (owner, off-circuit, multimeter):** R2 = **220.5 Ω** (the 220 Ω ±1 % reading: brown is the tolerance band), C1 = **99 nF** (within 0.1 µF ±5 %). **Markings read 2026-12-10 (owner):** C1 `CBB22 104J630V` = polypropylene film, 0.1 µF ±5 %, 630 V DC, **not X2-marked**; R1 `10D471K` = 10 mm varistor (MOV), 470 V ±10 %; R2 5-band brown-black-black-red-red: read red-red-black-black-brown = 220 Ω ±1 % (confirmed by measurement)

## Manual-reset cutout, KSD301 (D-066, §8.2 #17)

KSD301, M4, 16 A / 250 V, NC, manual reset, 170 °C variant (D-066). **On arrival:** the body marking must read 170 °C (the listing title says 185 °C) and 16 A; the listing gives no trip tolerance, and the lowest trip point must stay above the 155 °C steam cap (L-06). Trips at ≈7 bar vs ≈10 bar for the 185 °C part in hand

## Not yet on file

These parts need a datasheet (or a label photo) in `hardware/datasheets/` before their numbers are used:

| Part | Needed for |
|---|---|
| ZGT-40DA SSR (control input range, load rating, leakage) | P2.5, heater; the 3–32 V input range in old notes is *unverified* |
| DAC module (upgrade only, D-068) | V-04 |
| RobotDyn AC dimmer (solenoid, D-059) | P2.5 |
| SN74AHCT125N level shifter | RGB backlog only (D-076) |
| Thermal fuse (15 A), manual-reset cutout (170 °C) | V-01, D-066 |
| P6KE33A TVS (standoff and clamp voltages quoted in D-071) | D-071, P4 |
| 1N5819 Schottky (hold-up diode; ESP32-C3 5 V feed) | D-071, D-110, P2 |
| Panasonic EEU-FR1H102B 1000 µF 50 V | D-071, P2 |
| Laird 28C0236-0EW-10 ferrite bead | D-071, P2 |
| Bel 5HT 3.15-R fuse (time-lag marking) | D-071, V-16 |
| Littelfuse 01500274Z fuse holder (lead temperature rating) | D-071, P5 |

## Thread register (D-057)

Measured, never assumed. Method (V-14): thread gauge and calipers, plus order records.

| Port | Thread | How identified |
|---|---|---|
| FG304 inlet and outlet | 1/8" NPT female | Model code position 5 = D (V-06) |
| Check valve | 1/8" NPT (male × male) | §8.2 order spec |
| Needle valve | 1/4" NPT; joined by a 1/4" → 1/8" NPT reducer | Owner, 2026-12-11 |
| Brass tees, caps, reducers, barbs (rig) | NPT | Order records (V-14) |
| Relief valve | 1/8" NPT | [Measured, 2026-12-10, owner] (V-14) |
| Gaggia boiler inlet fitting | 1/8" NPT | [Measured, 2026-12-10, owner] (V-14) |
| XDB401 process port | 1/4" BSP, the only BSP thread in the circuit; 1/4" BSP → 1/8" NPT adapter | [Measured, 2026-12-10, owner] (V-14) |
