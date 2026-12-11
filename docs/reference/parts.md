# Parts: specifications and datasheet citations

Owner of: part specs and where each comes from (§14), and the thread register (D-057).
What is in hand or on order is in `ROADMAP.md` §8; open questions are in §9. Wiring rules (grounding, dividers, brown wire) are in §3.3 and are not repeated here.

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

Sources: `STM32/STM32f411ce_Datasheet.pdf` (DS10314 Rev 8), `STM32/AN2606.pdf` (AN2606 Rev 71), `STM32/STM32F411CEU6_ReferenceManual.pdf`, `STM32/STM32F4x1 v2.0+ Pin Layout.pdf`.

| Parameter | Value | Source |
|---|---|---|
| Core | Cortex-M4F, up to 100 MHz | [STM32F411 datasheet DS10314, p.1] |
| Memory | 512 KB flash, 128 KB SRAM | [STM32F411 datasheet DS10314, p.1] |
| Supply and I/O | 1.7–3.6 V | [STM32F411 datasheet DS10314, p.1] |
| Analog | 1 × 12-bit ADC; **no DAC**; SPEED_IN is driven by timer PWM + RC filter (D-068) | [STM32F411 datasheet DS10314, p.1] |
| ROM bootloader UART | USART1: RX PA10, TX PA9; 8 bits, even parity, auto baud; entry BOOT0 = 1, BOOT1 (PB2) = 0. USART2 (PD5/PD6) is not bonded on the 48-pin package | [AN2606 Rev 71, Table 84, p.190; Table 2]; [DS10314, Figure 10, p.35] (V-07) |
| Bootloader also probes | SPI1 PA4–PA7 (PA6 as output), SPI2 PB12–PB15, I2C1 PB6/PB7, I2C2 PB10/PB3, I2C3 PA8/PB4, USB DFU PA11/PA12 | [AN2606 Rev 71, Table 84, p.190–192] |

## Not yet on file

These parts need a datasheet (or a label photo) in `hardware/datasheets/` before their numbers are used:

| Part | Needed for |
|---|---|
| ZGT-40DA SSR (control input range, load rating, leakage) | P2.5, heater; the 3–32 V input range in old notes is *unverified* |
| DAC module (upgrade only, D-068) | V-04 |
| XIAO ESP32-C3 | P2.7 |
| RobotDyn AC dimmer (solenoid, D-059) | P2.5 |
| 24 V 4 A / 5 V 1 A supply | V-15 |
| Addressable LEDs | V-03 |
| SN74AHCT125N level shifter | P2 |
| Thermal fuse (15 A), manual-reset cutout (170 °C) | V-01, D-066 |

## Thread register (D-057)

Measured, never assumed. Method: §9 V-14.

| Port | Thread | How identified |
|---|---|---|
| FG304 inlet and outlet | 1/8" NPT female | Model code position 5 = D (V-06) |
| Check valve | 1/8" NPT (male × male) | §8.2 order spec |
| Needle valve | 1/4" NPT; joined by a 1/4" → 1/8" NPT reducer | Owner, 2026-12-11 |
| Brass tees, caps, reducers, barbs (rig) | NPT | Order records (V-14) |
| Relief valve | 1/8" NPT | [Measured, 2026-12-10, owner] (V-14) |
| Gaggia boiler inlet fitting | 1/8" NPT | [Measured, 2026-12-10, owner] (V-14) |
| XDB401 process port | 1/4" BSP, the only BSP thread in the circuit; 1/4" BSP → 1/8" NPT adapter | [Measured, 2026-12-10, owner] (V-14) |
