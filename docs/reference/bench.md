# Bench equipment and measurements

Owner of: bench instruments, how they are set up, and the measurements taken with them (§14).
Limits, divider values, wiring rules and pass criteria live in `ROADMAP.md`; this file links to them and never restates them.

## Rules for every measurement

- Configure the instrument by hand (no autoset), so the settings are known and recorded.
- Record **value, conditions, date, instrument** for each result. A result without conditions is not a result.
- If the trace can't be explained, the measurement isn't done.
- Compare each result to the part's datasheet spec and cite the datasheet page.

## Instruments

| Instrument | Use |
|---|---|
| Siglent SDS1104X-E (4 ch, 100 MHz) | Analog quality: supply ripple, pump speed voltage (PWM + RC), tacho frequency, multi-channel timing |
| Digilent Analog Discovery 3 | Protocol decode (SPI, I²C, UART), DC/waveform source for driver tests, network analyzer |
| Siglent SPD1168X | Bench supply; 16 V max (owner notes), so it cannot run the FG304 (under-voltage stop, `parts.md`) |
| Tacklife MDC01 | Bench supply, second; ripple not yet measured |
| WX-DC2412S (24 V 4 A / 5 V 1 A) | Machine supply (V-05, V-15); ripple not yet measured |
| Multimeter (Fluke 107) | DC reference for the AD3 source and pump speed voltage checks |
| Probes | Siglent PP510 ×1, P6100 ×2; all compensated on the scope's CAL output, 2026-06-09 |

## Instrument setups

### Siglent SDS1104X-E

- **Before a session:** probe switch and channel attenuation set to the same factor (1× or 10×); compensate on the front-panel CAL output (flat-topped square wave) whenever a probe moves to another channel.
- **Coupling:** DC for absolute voltages (speed voltage, logic levels); AC only for ripple and noise.
- **Bandwidth limit:** 20 MHz (channel menu) for supply ripple, so results are comparable and RF pickup is not counted as ripple. Full bandwidth for logic timing.
- **Ground:** the shortest ground you have (spring tip if available, else the clip lead wrapped short). The long clip lead is an antenna; a reading dominated by tens-of-MHz noise is usually the lead, not the supply.
- **Measurements:** Measure menu, Pk-Pk and RMS on the active channel. Write down the timebase, V/div and memory depth with each reading.
- **Mains:** never probe the mains side. The scope's ground clip is tied to earth.
- **Common setups:** ripple (below) · UART: DC, 2 V/div, edge trigger, ~20 µs/div at 115200 baud · SPI: DC, 2 V/div, CS falling-edge trigger · SSR control input: DC, 5 V/div, a 1 s window.

### Digilent Analog Discovery 3 (WaveForms)

- **Grounds first:** AD3 GND to the circuit ground before any DIO or scope lead. DIO pins are 3.3 V logic; never connect them to the 5 V FG304 tacho before its divider (D-052).
- **Logic / Protocol:** Logic tool, add an SPI (DIO0 CS, DIO1 SCK, DIO2 MISO) or I²C (DIO0 SDA, DIO1 SCL) decoder; trigger on CS falling or on I²C start. Sample rate ≥ 10× the bus clock.
- **Supplies (V+ / V−):** for powering small test circuits only; enable in the Supplies tool after setting the voltage.
- **Wavegen:** DC or square-wave source for driver tests; check the level with the Fluke before trusting it.
- **Network analyzer:** W1 drives the input, scope C1 on the input, C2 on the output; used for the tacho divider response (table below).

## Results

### Supply ripple (P0.9)

#### Method (use for every supply, so results compare)

1. Probe check: clip the probe tip to its own ground lead, same settings as step 4, and record Pk-Pk. This is the noise floor; a supply reading near it means "below what this setup can see".
2. Supply at **5.00 V** (WX-DC2412S: its fixed 5 V output). Load: **100 Ω, ≥ 0.5 W** across the output terminals (≈ 50 mA, 0.25 W).
3. Probe at the output terminals (not at the end of the test leads), shortest ground.
4. Scope: probe and channel 1×, **AC** coupling, **20 MHz bandwidth limit**, 10 mV/div, **1 ms/div**, Auto trigger. Pk-Pk and RMS. This catches mains-frequency and slow ripple.
5. Same, at **10 µs/div**, Normal trigger on the channel. This catches the switching frequency; read it off with the frequency measurement and record it.
6. Record the rows below: value, conditions, date, instrument (rules at the top of this file).
7. **24 V rail (WX-DC2412S only):** repeat steps 3–5 with a **1 kΩ, ≥ 2 W** load (24 mA, 0.58 W). That figure compares only with itself; the 5 V row is the one that compares across supplies.

**Verdict:** no numeric ripple budget for the analog chain (XDB401 + ADS1015) is set yet. Until one is, compare supplies to each other and to their own datasheet ripple spec (cite the page; no datasheet on file for the Tacklife or the WX-DC2412S yet, `parts.md`).

**Mains:** the WX-DC2412S needs a mains connection to test. That wiring is the owner's (§0.3) and is not described here.

#### Results

| Supply | Rail | Load | Pk-Pk (1 ms/div) | RMS (1 ms/div) | Pk-Pk (10 µs/div) | Switching freq. | Noise floor | Date | Verdict |
|---|---|---|---|---|---|---|---|---|---|
| SPD1168X (recorded) | — *(voltage not recorded)* | 6.2 Ω | — | — | 72 mV | — | — | 2026-06-09 | Safe for analog |
| SPD1168X (re-measure, this method) | 5 V | 100 Ω | | | | | | | |
| Tacklife MDC01 | 5 V | 100 Ω | | | | | | | |
| WX-DC2412S | 5 V | 100 Ω | | | | | | | |
| WX-DC2412S | 24 V | 1 kΩ | | | | | | | |

**SPD1168X record (2026-06-09):** 72 mVpp, 16.26 mV RMS, AC coupled, 6.2 Ω load, high-frequency noise at ≈ 72 MHz; no low-frequency ripple visible at 2 mV/div. Source: owner's bench session notes (retired in P0.1). Not recorded: output voltage, probe factor, bandwidth limit, ground lead. Noise at ≈ 72 MHz is above the 20 MHz limit and typical of ground-lead pickup, so the re-measure row is there to put the SPD1168X on the same method as the others; the "safe for analog" verdict stands until it says otherwise.

**Tacklife MDC01 (partial, 2026-06-09):** no low-frequency ripple visible at 2 mV/div; high-frequency figures not recorded.

## Owner bench checks (P0.5)

The §9 checks that need no new parts and can't be closed from documents. Status and due dates live in `ROADMAP.md` §9; results go there (and into `parts.md` for part specs). Everything here is done **unplugged** except where noted; nothing here touches the mains side.

| Check | Tool | Steps | Expected result | Record |
|---|---|---|---|---|
| §8.2 #25 snubber R2 *(✅ done 2026-12-12: R2 = 220.5 Ω, C1 = 99 nF)* | Multimeter, Ω (20 kΩ range) | Snubber off any circuit. Probes on R2's two leads only (C1 blocks DC, so the reading is R2 alone). Let it settle; don't hold both leads with your fingers | **≈ 10.0 kΩ** (9.8–10.2 kΩ) or **≈ 220 Ω** (217.8–222.2 Ω), plus the meter's own error. Anything else: report it | Value, date → §8.2 #25 and P2.5 |
| V-15 label | Eyes, phone camera | Photograph the WX-DC2412S label and every side. Note: input voltage range, each output's rating, certification marks with any file number (UL / ETL / cUL / CE / FCC / CCC, or none), enclosure type (open-frame board, perforated metal case, sealed) | Readable label; marks or "none" | Photos in `media/`; text → V-15 |
| V-15 common ground | Multimeter, continuity then Ω | Supply **unplugged from mains**. Measure between the 24 V output's − terminal and the 5 V output's − terminal | **< 1 Ω** = common ground (expected; D-051 rule applies). **Open (> 1 MΩ)** = isolated outputs: stop and report, the D-051 analysis changes | Ω, date → V-15 |
| V-03 LED model | Eyes, magnifier | Read the text printed on the strip or reel (e.g. "WS2812B", "SK6812", "5V", LEDs/m); count the pads on one LED package; photograph both. Note the order listing name if you have it | A chip family name and a supply voltage | Model → V-03; Claude then finds the datasheet (data-in high threshold, temperature rating) |
| V-08 antenna (if the XIAO ESP32-C3 is kept, decided at P2 start) | Magnifier | Look for a PCB or ceramic antenna on the board, and for a 0 Ω resistor or solder pads near the U.FL connector marked for antenna selection; photograph the area | Either "U.FL only" (closes V-08) or the bridge position | Photo + finding → V-08 |
| V-09 cause of prior fuse failures | Eyes, camera; multimeter | Teardown (machine unplugged, D-069). Photograph the fuse in place before touching it. Look for: browned or brittle insulation near the fuse or thermostats, discoloured or loose crimp terminals, the fuse body not pressed against its bracket. Continuity check from P3.8 (fuse between thermostat wire and element splice) | Undersizing already explains it (11.0 A through a 10 A part, V-01); this looks for a second cause such as a heating crimp | Photos + notes → V-09 and P3.8 |
| V-05 supplies | — | Confirm the list above (SPD1168X, Tacklife MDC01, WX-DC2412S) is every supply you have | Yes / add the missing one | → V-05 |

## Setups for driver verification (P2.4)

Each setup checks one driver against the real part before it is trusted. Pass criteria are in P2.

| Driver | Instrument | Setup | Record |
|---|---|---|---|
| MAX6675 (SPI) | Siglent CH1 CS, CH2 SCK, CH3 MISO, trigger CS falling; **or** AD3 SPI decoder on DIO0–2 | Capture one 16-bit read; decode by hand and with the driver; TC in hot water vs reference thermometer | Clock rate, CS setup time, decoded temperature vs reference, fault bit position |
| ADS1015 (I²C) | AD3 I²C decoder (DIO0 SDA, DIO1 SCL), trigger on start | Capture config write + conversion read | Address, config word (PGA, MUX), result bytes → volts |
| ADS1015 chain | AD3 DC source → divider → AIN0; Fluke on the source | Step 0.5 → 3.0 V in 0.5 V steps | Table: setpoint, Fluke, ADS1015 reading, error (mV) |
| PWM + RC → FG304 speed (D-068) | Siglent DC-coupled on the filter output, Fluke | Step the duty 0 → 100 % with the FG304 input (162 kΩ) connected | Commanded vs measured mean (mV), ripple (mVpp), settling time after a step |
| FG304 tacho | AD3 square wave first (no pump), then Siglent frequency counter with the pump | Three pump speeds | Hz, RPM by the §16 tacho formula, divider output voltage |
| Divider frequency response | AD3 network analyzer, 100 Hz → 10 MHz | Divider values from §3.3 (D-052) | DC ratio vs calculated, −3 dB point vs max tacho frequency |
| SSR control side | Siglent on the control input only | 1 Hz, 3.3 V square wave from GPIO or AD3 | Trigger voltage reached, switching delay. **Never probe the mains side** |

Capstone (P3+): AD3 on SPI, I²C and the SSR GPIO, Siglent on the speed voltage and tacho, long record across a full shot; correlate state transitions with pressure and temperature.

## Pump and pressure rig: method notes

Taken from the 2026 ESP32 `PressureTester` sketch (retired in P0.1). Its wiring is **superseded**: it tied the FG304 brown wire to logic GND and used 10 kΩ / 27 kΩ on the tacho. Use §3.3, D-051 and D-052 instead. What carries over is the method; the P4 rig itself is defined in P4.

- **Plumbing order:** pump → pressure sensor → relief valve → drain. Point the relief outlet into a bucket, away from people and electronics.
- **Relief-valve crack detection:** log pressure continuously; the crack point is where pressure stops rising and drops while the pump holds speed. Record the peak and the crack pressure separately, and re-arm the detector only after pressure falls back near zero.
- **Logging:** stream CSV over serial with a header line; average several ADC samples per row. Plot live while adjusting the valve.
- **Resolution:** the XDB401's range sets the pressure resolution; the current figure is in D-052.
- **Leak check** every fitting before a run. Tubing and fittings must be rated above the highest pressure the test can reach (§3.2 thread and material rules apply).
- **Supplies:** the pump supply never back-feeds the logic supply.
