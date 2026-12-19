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
| Tacklife MDC01 | Bench supply, second; ripple measured 2026-12-12 (P0.9, below) |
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
2. Supply at **5.00 V** (a fixed-output supply: its 5 V output). Load: **100 Ω, ≥ 0.5 W** across the output terminals (≈ 50 mA, 0.25 W).
3. Probe at the output terminals (not at the end of the test leads), shortest ground.
4. Scope: probe and channel 1×, **AC** coupling, **20 MHz bandwidth limit**, 10 mV/div, **1 ms/div**, Auto trigger. Pk-Pk and RMS. This catches mains-frequency and slow ripple.
5. Same, at **10 µs/div**, Normal trigger on the channel, level near 0. This catches the switching frequency: measure the spike spacing with the X cursors (frequency = 1 ÷ spacing). The Freq counter misreads spiky signals; record its reading only as a note.
6. Record the rows below: value, conditions, date, instrument (rules at the top of this file).
7. **24 V rail (a 24 V supply only):** repeat steps 3–5 with a **1 kΩ, ≥ 2 W** load (24 mA, 0.58 W). That figure compares only with itself; the 5 V row is the one that compares across supplies.

**Verdict:** no numeric ripple budget for the analog chain (XDB401 + ADS1015) is set yet. Until one is, compare supplies to each other and to their own datasheet ripple spec (cite the page; no datasheet on file for the Tacklife or the WX-DC2412S yet, `parts.md`).

**Mains:** a mains-powered supply needs a mains connection to test. That wiring is the owner's (§0.3) and is not described here.

#### Results

**Session 2026-12-12** (owner; raw worksheet: Claude Doc "P0.9 supply ripple worksheet"). Siglent SDS1104X-E, CH1, P6100 at 1×, AC coupling, 20 MHz BW limit, Acquisition Normal, 14M memory, clip lead wrapped short (no spring tip), 21 °C. Probe at the output terminals.

**Noise floor** (tip shorted to its own ground, away from the supplies, 10 mV/div): **0.80 mVpp / 0.17 mV RMS** at both 1 ms/div and 10 µs/div.

| Supply | Rail | Load | Pk-Pk @ 1 ms/div (mV) | RMS @ 1 ms/div (mV) | Pk-Pk @ 10 µs/div (mV) | Switching (cursor spacing) | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| SPD1168X | 5 V | 110 Ω (≈ 45 mA) | 9.2 | 0.448 | 2.8 | none (linear) | 2026-12-12 | Isolated spike pairs. Datasheet: ≤ 350 µV RMS / 3 mVpp [SPD1000X Quick Start, PDF p. 6] |
| Tacklife MDC01 | 5 V | 110 Ω (≈ 45 mA) | 18 | 0.706 | 13.6 | 6.8 kHz (146 µs) | 2026-12-12 | Light-load burst mode; ≈ 6 MHz ringing on each spike |
| Tacklife MDC01 | 5 V | 22 Ω (≈ 230 mA) | 23.3 | 0.788 | 15.2 | 20.7 kHz (48.4 µs) | 2026-12-12 | Spacing shrinks with load (PFM). Counter read 51.5 kHz (wrong) |
| WX-DC2412S | 5 V | 110 Ω (≈ 45 mA) | **296** | **22.77** | 222 | ≈ 152 kHz (6.6 µs) | 2026-12-12 | 50 mV/div (clipped at 10 mV/div). Ripple bursts every 2.76 ms (≈ 362 Hz). Counter read 12.26 kHz (wrong). **120 V input, unit rated 220 V only** |
| WX-DC2412S | 24 V | 1 kΩ (≈ 24 mA) | 240 | 13.94 | 188 | 20.4 kHz (49 µs) | 2026-12-12 | 50 mV/div. Light-load reduced frequency; counter agreed (20.55 kHz). 23.7 V DC at this load. **120 V input, rated 220 V only** |
| SPD1168X (history) | — *(not recorded)* | 6.2 Ω | — | 16.26 | 72 | — | 2026-06-09 | Older method; superseded by the 2026-12-12 row (see below) |

**Deviations from the method:** loads were 110 Ω and 22 Ω built from ¼ W resistors (each ≤ 0.14 W), not 100 Ω; so every load is light (≤ 230 mA) and full-load ripple is untested. WX-DC2412S rows at 50 mV/div (they clipped at 10 mV/div); they are far above the noise floor, so this costs nothing.

**Verdicts** (still no numeric ripple budget for the analog chain, see above):

- **SPD1168X:** the analog bench supply. The 10 µs/div figure (2.8 mVpp) is within the 3 mVpp spec; the 1 ms/div RMS (0.448 mV) is above the 350 µV spec, raised by the isolated spike pairs. Likely pickup on the clip-lead ground; a spring tip would settle it. Not worth chasing: it is still the quietest supply by 30×.
- **Tacklife MDC01:** fine for logic and pump-side bench work, not for analog measurements.
- **WX-DC2412S 24 V:** 1 % ripple, acceptable for the pump.
- **WX-DC2412S 5 V:** ≈ 6 % ripple, not acceptable for the XDB401 + ADS1015 chain without filtering. The supply fails V-15 on other grounds too (closed checks, below).
- **The 2.76 ms bursts:** the worksheet called them "not mains", but 362 Hz is within cursor error of 360 Hz (3 × the 120 Hz rectified ripple), so a mains link is not ruled out. Cause not established; moot if the unit is replaced.
- **The 2026-06-09 SPD1168X record** (72 mVpp at ≈ 72 MHz, no BW limit) was ground-lead pickup, as suspected: on this method the same supply reads 2.8 mVpp.

**Radiated pickup (WX-DC2412S, retired after V-15):** the open board radiates 50 mVpp / 2.5 mV RMS into a shorted probe held near it.

**History, kept for the record.** SPD1168X 2026-06-09: 72 mVpp, 16.26 mV RMS, AC coupled, 6.2 Ω load, noise at ≈ 72 MHz; no low-frequency ripple at 2 mV/div. Not recorded: output voltage, probe factor, bandwidth limit, ground lead. Source: owner's bench notes (retired in P0.1). Tacklife MDC01 2026-06-09 (partial): no low-frequency ripple at 2 mV/div. Both superseded by the 2026-12-12 session.

## Verification checks: methods and evidence

The detail behind `ROADMAP.md` §9, moved here in roadmap 1.42.0. §9 says what is open and when it passes; this section says how to do it and what is known so far.

### Open

**V-02: XDB401 media/operating temperature rating**
- *Method:* Datasheet
- *Known so far:* Rating found 2026-12-10: maker's product page (XDB401 Pro SS316L) gives operating temperature **−40 to 105 °C**, compensated range −20 to 80 °C; no separate media temperature and no PDF datasheet (`docs/reference/parts.md`). Open: measure the sensor body in steam mode in P3 and keep it ≤ 105 °C (R-04). Needs the machine heating: scheduled for the P3 window (Dec 30 – Jan 4), after the D-070 reassembly

**V-04: DAC model, interface, output range**
- *Method:* Part marking
- *Known so far:* Deferred (D-068): needed only for the DAC upgrade

**V-08: ESP32-C3 antenna solder bridge set to external**
- *Method:* Inspection
- *Known so far:* Open. Owner has several ESP32 boards; the board is chosen in P2 (2026-12-10). Applies if the XIAO ESP32-C3 (D-010) is kept. The maker's page (Seeed wiki, 2026-12-11) mentions only the U.FL external antenna and doesn't say whether a selection bridge exists, so inspect: owner bench check (`bench.md`) at P2 start, 2026-12-15

**V-10: Hot-water behavior on the stock machine (rocker combination)**
- *Method:* Observe in P3
- *Known so far:* Open. Expected (third-party diagram, `gaggia-stock.md` state 7): brew + steam rockers on, solenoid off, pump on, water to the wand. Needs the machine assembled: scheduled with the D-070 semi-working reassembly, P3 window (Dec 30 – Jan 4)

**V-16: D-071 supply parts: IRM-90-24ST, TSR 1-2450E, branch fuse**
- *Method:* **On arrival:** IRM label reads 80–305 VAC and UL62368-1; fuse body or datasheet marked time-lag (T). **P2:** 5 V ripple at the ADS1015 with all 5 V loads running (P0.9 method); worst-case 5 V current (Fluke in series, Wi-Fi transmitting, LEDs on; the ≈ 650 mA estimate assumed RGB full white and drops with D-076); the IRM-90 starts cleanly into the hold-up capacitor. **P3.3:** PSU slot and logic-board temperatures vs IRM-90 derating (p.3) and TSR derating above 61 °C
- *Known so far:* Open (ordered 2026-12-12). Scheduled: arrival checks on delivery; P2 items by 2026-12-29; P3.3 by 2027-01-04

**V-17: FG304 real supply current (start-up, steady 9 bar, choked) vs the IRM-90-24ST rating; the typical-shot 0.3–0.6 A pump figure is an estimate. The V-19 derivation puts 9 bar at ≈ 80–95 mNm and ≈ 2000–2500 rpm, so expect ≈ 1–1.5 A (`control-design.md` §5)**
- *Method:* Fluke in series on the 24 V feed, P4 rig (P4.10)
- *Known so far:* Open, scheduled in the P4 window (by 2027-01-09). If the peak trips the IRM-90's hiccup or exceeds its derated rating, the owner decides on a pump-speed cap and ramped changes (new `L-##`)

**V-18: FG304 below its 300 RPM rated minimum (§8.1): a typical shot was estimated at ≈ 330–430 RPM, pre-infusion and low-flow lower. Corrected 2026-12-13 by the V-19 derivation: with slip, 9 bar runs at ≈ 2000–2500 rpm, so below 300 rpm matters mainly at start and stop. Affects smooth running, speed resolution and the L-14 threshold (≥ 300 RPM commanded)**
- *Method:* Run at 300 RPM and below on the P4 rig; tacho stability and flow (P4.10)
- *Known so far:* Open: owner question raised 2026-12-12; scheduled in the P4 window (by 2027-01-09)

**V-21: Relief valve at full flow: the pressure at which it passes the worst-case pump flow at the L-24 cap (≈ 7.4 mL/s at 2800 rpm, 5 °C water) must be ≤ 12 bar (L-04). Only the opening pressure (L-03) is known**
- *Method:* P4 rig with the reference gauge, cold water, needle valve closed, speed stepped up to the cap; above the L-23 self-test cap, so a supervised rig test. Stop at 11.7 bar on the gauge (12 bar less its ±0.3 bar error, D-087); if that comes before full speed, the check fails and L-24 is lowered
- *Known so far:* Open (2026-12-13), D-082

**V-22: Reservoir (pump inlet) water temperature over a session (shots + steam). Warm water raises slip: at 35 °C a 9 bar, 2 mL/s shot needs ≈ 2775 rpm; near 55 °C it exceeds the D-068 maximum**
- *Method:* Reservoir water reading in the P3.3 temperature map (long steam session)
- *Known so far:* Open (2026-12-13), D-082. Owner, 2026-12-13: the reservoir is the stock tank, it can't be moved, and it is expected to stay at room temperature. The P3.3 reading closes this check

**V-24: Boiler pressure during a cold brew heat-up with the check valve fitted. Water expands ≈ 3.6 % from 20 °C to 93 °C; a full boiler sealed by the check valve and the closed solenoid may push the pressure toward the relief valve (L-03, 11.0 bar) and past L-02 (10.8 bar), latching F06 in an ordinary heat-up. L-17 covers this only in steam heat-up. A trip is safe (heater off, pump 0) but would make the machine unusable**
- *Method:* Log boiler pressure and TC through a cold heat-up: stock baseline in P3.2, then the first heat-up with the new plumbing (P5.13, supervised)
- *Known so far:* Open (2026-12-13), raised with D-085. Fix decided 2026-12-18 (D-088): the relief valve releases it. Still to confirm: V-26, and the shot start (P5.18)

**V-25: Check valve opening pressure. 1–5 psi (0.07–0.35 bar) is the order specification (§8.2 #1), not a measurement**
- *Method:* Low-pressure gauge at the inlet, pressure raised slowly, on the P4 rig (P4.5)
- *Known so far:* Open (2026-12-18)

**V-26: Boiler pressure rating and volume. With D-088 the boiler sits near 11 bar after most warm-ups. No rating is on file; ≈ 100 mL is a published figure, not measured**
- *Method:* Data plate or Gaggia; the stock peak pressure in P3.2; volume by weight when the machine is open
- *Known so far:* Open (2026-12-18). If the rating is too low, D-088 falls back to opening the steam knob

**V-27: Boiler-side pressure while flushing through an open group, and through the open wand, against L-13's 0.3 bar: can they be told apart from an empty tank? If not by pressure, then by pump effort: the speed command needed to hold the same tacho speed, or the supply current**
- *Method:* P4 rig with an open outlet, then the installed machine
- *Known so far:* Open (2026-12-18). If not, D-089's water check and volume limit replace L-13 during a flush. The result also sets a hot-water volume limit, or shows none is needed (D-101)

**V-28: XDB401 signal at 0 bar and under slight vacuum, against L-25's 0.5 V lower edge. 0.5 V is exactly 0 bar, so a healthy sensor at rest, or on a sealed boiler that cools (down to ≈ −0.23 bar at 93 °C), could latch F11**
- *Method:* Log the signal at 0 bar and under slight vacuum on the bench; also with the signal wire disconnected, which must still read as invalid
- *Known so far:* Open (2026-12-18). Then the owner approves a new lower edge for L-25, for example 0.3 V; the limit is unchanged until then

**V-29: Where the group and the steam wand draw from inside the boiler: top or lower down. The simulator assumes the top, so both pass steam as soon as there is room for it**
- *Method:* Look inside when the boiler is open
- *Known so far:* Open (2026-12-18), raised by P1.8. Only the simulator depends on it

**V-30: WeAct Mini Debugger: does its 3V3 pin supply power, or only sense the target's voltage?**
- *Method:* Debugger on USB with nothing connected to its pins: multimeter from 3V3 to GND. About 3.3 V means it supplies power. No voltage isn't proof that it only senses: check the debugger's schematic too
- *Known so far:* Open (2026-12-18). Until then the service cable leaves 3V3 unconnected while the machine is powered (D-109)

### Closed

V-06, V-07, V-12, V-14 and V-20 are in `parts.md`, V-19 in `control-design.md`, V-23 in `gaggia-stock.md`.

**V-01: Heater resistance → current (120 V ÷ R) vs 10 A fuse rating**
- *Method:* Multimeter, machine unplugged
- *Result:* ✅ Closed 2026-12-11 (P0.5; the fuse action is D-066, §8.2 #16). **Measured 2026-12-10** (owner, cold): two elements, 22.0 Ω and 21.5 Ω. Only a parallel connection matches the 1350 W rating: 10.87 Ω → **11.0 A at 120 V** (11.5 A at 125 V), 1.32 kW; each element alone 5.5 / 5.6 A. The single fuse carries both elements (V-09), so 15 A (D-066)

**V-05: Which PSUs exist; bench vs machine**
- *Method:* Inventory
- *Result:* ✅ Closed 2026-12-12 (owner): bench supplies are the SPD1168X and Tacklife MDC01 (`bench.md`); machine supply is the IRM-90-24ST (D-071). No other supply is used

**V-09: Stock fuse location and wiring; cause of prior fuse failures**
- *Method:* Stock schematic (`hardware/datasheets/gaggia/GAGGIA_CLASSIC_2019_Wiring_Schematic.pdf`, p. 6/8) + inspection in P3
- *Result:* ✅ Closed 2026-12-12: one inline 184 °C fuse in the **common feed** after the brew (107 °C) / steam (145 °C) thermostats, carrying the full 11.0 A (V-01; stock schematic p. 6/8). Cause of the prior failures: the **underrated 10 A fuse** (owner, teardown); no second cause found. Fixed by the 15 A part (D-066, §8.2 #16)

**V-11: FG304 food certification**
- *Method:* Confirmed by owner
- *Result:* ✅ Closed

**V-13: NPT fittings engage only ~1.5–2 turns in the pump ports (all brands; port likely cut tight), but the joints held **20 bar static with no leaks****
- *Method:* Accepted as-is: no tapping (chips would go into the pump); PTFE paste on any refit; minimize remove/refit cycles; support the fittings; re-test at the P5 leak test; never exceed 20 bar static on the pump body
- *Result:* ✅ Closed

**V-15: 24 V 4 A / 5 V 1 A supply: model, certification, enclosure, common ground between outputs (expected: yes, so the brown-wire rule D-051 still applies), and whether 4 A holds up with the inside-the-machine temperatures from P3.3 (FG304 peaks at 3.5 A)**
- *Method:* Label / datasheet; P3.3 temperature map
- *Result:* ❌ **Failed** 2026-12-12; unit retired by the owner, not used anywhere in the project (owner bench session; ripple in `bench.md` P0.9). WX-DC2412S: label reads "AC 220V" only, no input range, **no certification marks**; two AC terminals, no earth terminal; **open board, no enclosure**. On 120 V it regulates at light load (5.0 V, 23.7 V) but is out of its rating. Input → output open on a DMM (not a hipot test). 24 V− and 5 V− are one node (common ground; D-051 applies to this unit). 5 V ripple 296 mVpp / 22.8 mV RMS (≈ 6 %); 24 V 240 mVpp (1 %); radiates 50 mVpp into a nearby probe. Heat check not run: moot for this unit. The replacement (§8.2 #13, #15) needs its own check of these points, and its heat derating against P3.3. Replaced by D-071 (2026-12-12); those checks are V-16

## Owner bench checks (P0.5)

The §9 checks that need no new parts and can't be closed from documents. What is open is in `ROADMAP.md` §9; results go into the section above (and into `parts.md` for part specs). Everything here is done **unplugged** except where noted; nothing here touches the mains side.

| Check | Tool | Steps | Expected result | Record |
|---|---|---|---|---|
| §8.2 #25 snubber R2 *(✅ done 2026-12-12: R2 = 220.5 Ω, C1 = 99 nF)* | Multimeter, Ω (20 kΩ range) | Snubber off any circuit. Probes on R2's two leads only (C1 blocks DC, so the reading is R2 alone). Let it settle; don't hold both leads with your fingers | **≈ 10.0 kΩ** (9.8–10.2 kΩ) or **≈ 220 Ω** (217.8–222.2 Ω), plus the meter's own error. Anything else: report it | Value, date → §8.2 #25 and P2.5 |
| V-15 label *(✅ done 2026-12-12: "AC 220V" only, no marks, open board; results under V-15 above)* | Eyes, phone camera | Photograph the WX-DC2412S label and every side. Note: input voltage range, each output's rating, certification marks with any file number (UL / ETL / cUL / CE / FCC / CCC, or none), enclosure type (open-frame board, perforated metal case, sealed) | Readable label; marks or "none" | Photos in `media/`; text → V-15 |
| V-15 common ground *(✅ done 2026-12-12: common)* | Multimeter, continuity then Ω | Supply **unplugged from mains**. Measure between the 24 V output's − terminal and the 5 V output's − terminal | **< 1 Ω** = common ground (expected; D-051 rule applies). **Open (> 1 MΩ)** = isolated outputs: stop and report, the D-051 analysis changes | Ω, date → V-15 |
| V-03 LED model *(✅ done 2026-12-12: WS2812B)* | Eyes, magnifier | Read the text printed on the strip or reel (e.g. "WS2812B", "SK6812", "5V", LEDs/m); count the pads on one LED package; photograph both. Note the order listing name if you have it | A chip family name and a supply voltage | Model → V-03; Claude then finds the datasheet (data-in high threshold, temperature rating) |
| V-08 antenna (if the XIAO ESP32-C3 is kept, decided at P2 start) | Magnifier | Look for a PCB or ceramic antenna on the board, and for a 0 Ω resistor or solder pads near the U.FL connector marked for antenna selection; photograph the area | Either "U.FL only" (closes V-08) or the bridge position | Photo + finding → V-08 |
| V-09 cause of prior fuse failures *(✅ done 2026-12-12: underrated 10 A fuse, no second cause)* | Eyes, camera; multimeter | Teardown (machine unplugged, D-069). Photograph the fuse in place before touching it. Look for: browned or brittle insulation near the fuse or thermostats, discoloured or loose crimp terminals, the fuse body not pressed against its bracket. Continuity check from P3.8 (fuse between thermostat wire and element splice) | Undersizing already explains it (11.0 A through a 10 A part, V-01); this looks for a second cause such as a heating crimp | Photos + notes → V-09 and P3.8 |
| V-05 supplies *(✅ done 2026-12-12: SPD1168X and Tacklife MDC01 on the bench; machine supply per D-071)* | — | Confirm the bench supplies above are every supply you have | Yes / add the missing one | → V-05 |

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

Taken from the 2026 ESP32 `PressureTester` sketch (retired in P0.1). Its wiring is **superseded**: it tied the FG304 brown wire to logic GND and used 10 kΩ / 27 kΩ on the tacho. Use §3.3, D-051 and D-052 instead. What carries over is the method; the P4 rig itself is defined in P4. The tester's full design (dashboard, calibration workflow, crack detector) is recorded in `pressure-tester.md`.

- **Plumbing order:** pump → pressure sensor → relief valve → drain. Point the relief outlet into a bucket, away from people and electronics.
- **Relief-valve crack detection:** log pressure continuously; the crack point is where pressure stops rising and drops while the pump holds speed. Record the peak and the crack pressure separately, and re-arm the detector only after pressure falls back near zero.
- **Logging:** stream CSV over serial with a header line; average several ADC samples per row. Plot live while adjusting the valve.
- **Resolution:** the XDB401's range sets the pressure resolution; the current figure is in D-052.
- **Leak check** every fitting before a run. Tubing and fittings must be rated above the highest pressure the test can reach (§3.2 thread and material rules apply).
- **Supplies:** the pump supply never back-feeds the logic supply.
