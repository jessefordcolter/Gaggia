# Machine control design

Models, tuning rationale and the derivation behind every control constant (§4.2). Sections are added as each one is derived. A value here becomes normative only when `ROADMAP.md` §5.2 or a decision adopts it.

---

## Pump speed cap (V-19)

**Status:** adopted 2026-12-13 as [D-082](../decisions/D-082.md) and L-24 (§5.2), all four recommendations in §6 accepted by the owner.

**Question:** what is the highest pump speed normal brewing can need, and what does capping the speed there protect against, especially if the pressure reading fails low (the sensor reads less than the true pressure, so L-01 and L-02 never act)?

### Sources

| Fact | Value | Source |
|---|---|---|
| Flow vs pressure, water 1 cP at 20 °C | MG304 curves at 1450, 1725, 2900, 3450 rpm (curve A) | [MG300 datasheet, p.2] |
| Shaft torque vs pressure, water | MG304 curve F: ≈ 12–15 mNm at 0 bar, ≈ 80–95 mNm at 9 bar | [MG300 datasheet, p.2] |
| Nominal torque | 100 mNm at 3500 rpm | [FG304 manual, p.1] |
| Displacement, nominal | 0.3 mL/rev | [MG300 datasheet, p.4] |
| Speed range of our drive | ≈ 3100–3300 rpm maximum (PWM + RC filter, 3.3 V full scale) | D-068 |
| Limits in force | L-01 10.0 bar clamp · L-02 > 10.8 bar fault · L-03 relief 11.0 ± 0.3 bar · L-04 12 bar pump maximum | §5.2 |
| Water viscosity | 1.519 cP at 5 °C · 1.002 at 20 °C · 0.719 at 35 °C | physical property (IAPWS, as tabulated in the CRC Handbook) |

The FG304 is the MG304 pump head on the FG motor and driver [FG304 manual, p.1; §8.1], so the MG304 curves apply.

### 1. Pump model

A gear pump moves a fixed volume per revolution, minus **slip**: water leaking back from the outlet to the inlet through the gear clearances. Slip grows with pressure. Fitting the datasheet points gives

  **Q = 0.359 · n − 129 − 59.5 · P**  (Q in mL/min, n in rpm, P in bar gauge, water at 20 °C)

- **Slip is about 1 mL/s per bar.** At 9 bar the pump leaks about 9 mL/s back to its own inlet, several times the flow of a shot. That's what sets the speeds below.
- 0.359 is a fitted slope, not the displacement. The free-flow points (0 bar) give 0.28–0.31 mL/rev, matching the nominal 0.3.
- **Fit error:** residuals up to ±35 mL/min, about ±100 rpm or ±0.6 bar. Good enough for a limit's first value; the P4.6 flow table replaces it.
- **Viscosity:** leakage through a thin gap is laminar, so slip scales with 1/viscosity. Cold water slips less (needs less speed, dead-heads higher); warm water slips more. The datasheet's curve family (A to E) shows the same trend. The pump draws from the reservoir, so its inlet is at reservoir temperature.
- **Wear** opens the clearances and raises slip. That needs more speed for the same shot, which the margin below has to cover.

Reproduce with `python3 -I tools/pump_slip.py`.

### 2. What brewing needs

Speed needed, inlet water at 20 °C:

| bar \ mL/s | 1 | 2 | 3 | 4 | 6 | 8 |
|---|---|---|---|---|---|---|
| 2 | 858 | 1026 | 1193 | 1360 | 1695 | 2029 |
| 6 | 1522 | 1690 | 1857 | 2024 | 2359 | 2693 |
| 9 | 2020 | 2188 | 2355 | 2522 | 2857 | 3191 |
| 10 | 2186 | 2353 | 2521 | 2688 | 3023 | 3357 |

Speed needed for 9 bar at 2 mL/s, by inlet water temperature: 1679 rpm (5 °C), 2188 (20 °C), 2572 (30 °C), 2775 (35 °C).

**Proposed brewing envelope (owner decision):** up to 10 bar (L-01) at 3 mL/s with 20 °C inlet water. That covers a fast 9 bar shot (≈ 2 mL/s) with room to spare, a 6 bar "turbo" shot at 6 mL/s, and pre-infusion fill at 2 bar up to 8 mL/s. It needs **2521 rpm**.

### 3. What a speed cap can and cannot do

**Dead-head pressure** is what the pump builds against a fully blocked outlet: the pressure at which slip equals everything the gears move. It's the most a given speed can reach.

| Speed (rpm) | Dead-head, 5 °C inlet | 20 °C | 35 °C | Flow through the relief valve at 11 bar, 5 °C inlet |
|---|---|---|---|---|
| 2200 | 16.8 bar | 11.1 bar | 8.0 bar | 3.8 mL/s |
| 2600 | 20.5 | 13.5 | 9.7 | 6.2 |
| 2800 | 22.3 | 14.7 | 10.6 | 7.4 |
| 3000 | 24.1 | 15.9 | 11.4 | 8.6 |
| 3300 (D-068 maximum) | 26.9 | 17.7 | 12.7 | 10.4 |

**The cap cannot hold the pressure down on its own.** Any speed fast enough to brew at 9 bar with 20 °C water dead-heads above L-04 (12 bar) with cold water. No single speed is both high enough to brew and low enough to be safe. So when the pressure reading fails low, **the relief valve (L-03) stays the only layer that limits pressure without the sensor**. The cap doesn't replace it; it bounds the job the relief valve has to do.

What the cap does do:

1. **Bounds command errors.** A bug, a corrupted setting or a runaway controller in `crates/control` can't command more than the cap. It's a clamp in the safety supervisor, below the controllers, like L-01.
2. **Bounds the relief valve's flow** when the reading fails low and the controller winds up. The valve opens at 11.0 bar, but a spring valve needs extra pressure above its opening point to pass more flow. The cap sets the worst flow it must pass: **7.4 mL/s at 2800 rpm with 5 °C water**, against 10.4 mL/s with no cap.
3. **Bounds free flow** if the portafilter is off: 2800 rpm at 0 bar is about 14.6 mL/s, against 17.6 mL/s at the D-068 maximum.

### 4. Recommendation

- **L-24: pump speed command clamp, 2800 rpm** *(tune P4.6)*, adopted as D-082. This is the envelope speed (2521 rpm) plus 10 % for fit error and wear, rounded up. It sits below the D-068 hardware maximum, so the clamp, not the hardware, sets the limit. It still brews 9 bar at 2 mL/s with inlet water up to 35 °C. Action: clamp, applied in the safety supervisor to every speed command. No fault: a command above the cap is clipped, not latched.
- **Re-derive at P4.6** from the measured flow table (rpm × bar → mL/s), and lower the cap if the real pump slips less than the datasheet curve.
- **No tacho overspeed fault for now.** It would catch a PWM or driver fault running the pump above its command. The relief valve already covers the pressure consequence, and it adds a fault code and a test. Revisit if P4 shows the speed input running high.

### 5. Findings beyond V-19

These came out of the same curves and change earlier estimates:

1. **V-18's premise is wrong at brewing pressure.** It estimated a typical shot at 330–430 rpm from displacement alone, ignoring slip. At 9 bar a shot runs at about 2000–2500 rpm. Extrapolated below the datasheet's lowest curve (1450 rpm), the model gives almost no flow under about 400 rpm even at 0 bar, so low speed matters mainly for starting and stopping. V-18 stays open (it's a measurement), but it's no longer a brewing concern.
2. **V-17's current estimate is too low.** The datasheet torque at 9 bar is about 80–95 mNm, close to the 100 mNm nominal. At 2200 rpm that's about 20 W of shaft power, so at least 0.8 A from 24 V before motor and driver losses (efficiency isn't published). The 0.3–0.6 A figure (V-17) and D-071's 0.5–0.9 A were estimates; expect roughly 1–1.5 A at 9 bar. That's still under the 2.5 A continuous rating and the IRM-90's output, so D-071's choice stands; P4.10 measures it.
3. **Warm inlet water costs speed fast.** At 35 °C the 9 bar, 2 mL/s shot needs 2775 rpm; at 55 °C (L-21's limit) slip is about double and 9 bar at 2 mL/s needs ≈ 3660 rpm, above the D-068 maximum. If the reservoir warms up over a session, the pump may not reach 9 bar at full flow. Measure the reservoir temperature first (V-22) before changing anything.
4. **The relief valve's flow capacity isn't known.** L-03 gives its opening pressure (11.0 ± 0.3 bar). The pressure at which it passes the cap's worst-case flow (7.4 mL/s) isn't on file. It must stay at or below L-04 (12 bar) (V-21).
5. **Possible future second pressure layer:** pump torque is close to proportional to pressure (curve F). Measuring the pump's 24 V supply current would give a pressure estimate independent of the XDB401. That would close the "sensor fails low" gap. It's a hardware change; for the backlog, not v1.

### 6. Owner decisions (all four accepted 2026-12-13, D-082)

1. **Brewing envelope:** 10 bar at 3 mL/s with 20 °C inlet water. *Accepted.*
2. **L-24 = 2800 rpm speed command clamp, tuned at P4.6.** *Accepted.*
3. **V-21** (relief-valve pressure at full cap flow) and **V-22** (reservoir temperature over a session) added to §9 as P4 checks. *Accepted.* V-21 needs flow through the relief valve above the L-23 self-test cap of 11.6 bar, so it's a rig test with the reference gauge, not the firmware self-test.
4. **Tacho overspeed fault:** not now. *Accepted.*

### How to re-derive

1. Replace `DATASHEET_POINTS` in `tools/pump_slip.py` with the P4.6 measurements (rpm, bar, mL/min; inlet water temperature noted).
2. Run it. Read the speed the agreed envelope needs from the table, add 10 %, round up to the next 100 rpm.
3. Check the relief-valve flow at that speed with the coldest expected inlet water against V-21's result.
4. Change L-24 in §5.2 through §0.2, then the constant in `crates/control`.

---

## Boiler thermal model (P1.10)

**Status:** structure implemented 2026-12-14 (`crates/model/src/boiler.rs`); **no parameter values yet**. The model, its equations and why it has this shape are in the module docs.

### Parameters and how to derive them

None of these is in §3, §8 or a datasheet, so none is guessed: each is fitted from the P3.2 logs (D-070) and entered here with the log it came from.

| Parameter | Unit | Fitted from |
|---|---|---|
| `element`, `element_to_boiler` | J/K, W/K | Overshoot after the SSR opens during the cold warm-up: how far and how fast the boiler TC keeps rising |
| `boiler` | J/K | Initial slope of the cold warm-up: heater power ÷ (°C/s), once the element has caught up |
| `boiler_to_ambient` | W/K | Idle cycling at the setpoint: average heater power ÷ (boiler − room) |
| `group`, `boiler_to_group`, `group_to_ambient` | J/K, W/K | Bead TC on the group (P3.7): its lag behind the boiler during warm-up and its steady offset at idle |
| `boiler_tc_lag`, `bead_tc_lag` | ms | Step response of each TC (hot-water mug test, P2.4) |
| Heater power (a `Drive` input) | W | Measured at the heater with the Fluke (V, A) at mains voltage, P3.3; the 1350 W nameplate is for the whole machine |

Re-derive with the same logs if the boiler, element, insulation or TC mounting changes.

### Physical constants

- Water's volumetric heat capacity, 4.18 J/(mL·K) (specific heat × density, CRC Handbook). Varies under 1 % from 20 to 95 °C.

---

## Hydraulic model and steam saturation (P1.10)

**Status:** structure implemented 2026-12-18 (`crates/model/src/hydraulics.rs`, `saturation.rs`). The pump curve is the V-19 datasheet fit; **every other value in the simulator is a placeholder** (`tools/sim/src/standin.rs`). Equations are in the module docs.

| Parameter | Unit | Measured from |
|---|---|---|
| Pump curve (three numbers) | mL/rev, mL/s, mL/s per bar | P4.6 flow table |
| `pump_lag` | ms | Tacho after a speed step, P4.10 |
| `check_valve_opens` | bar | V-25 |
| `relief_flow_per_bar` | mL/s per bar | V-21 |
| `compliance_ml_per_bar` | mL/bar | Outlet closed, pump slowly: volume pumped per bar of rise (P4 rig, then the installed machine) |
| `boiler_volume` | mL | V-26 |
| `group_resistance` | bar per mL/s | Flush without a puck, V-27 |
| `knob_resistance` | bar per mL/s | Hot water through the open knob, V-27 |
| `steam_per_bar` | g/s per bar | Cup of water weighed before and after steaming at a logged pressure, P6 |
| Puck: `fill`, `fresh_resistance`, `spent_resistance`, `erosion` | mL, bar per mL/s | Pressure and flow logs of real shots, P5 |

The model also **assumes** that the group and the wand draw from the top of the boiler, so they pass steam as soon as there is room for it (V-29).

Saturation is the Wagner–Pruss equation, checked against steam-table points. Nothing to fit.

---

## Temperature controller (P1.5)

**Status:** structure implemented 2026-12-14, once per window and running in the simulator since 2026-12-18 (`crates/control/src/temperature/`); **no gains or offsets for the machine yet**. Model, anti-windup and output scheme are in the module docs.

### Parameters and how to derive them

| Parameter | Unit | Derived from |
|---|---|---|
| `kp`, `ki`, `kd` | duty/°C, duty/(°C·s), duty/(°C/s) | Tuned on `crates/model` once P3.4 has fitted it, against the P1 go/no-go (overshoot ≤ 1.0 °C, puck ±0.5 °C through a 30 s shot); refined on the machine in P5 |
| `heater_power` | W | Measured at the heater in P3.3 (Fluke, V × A at mains voltage); the same value drives the model |
| `puck_offset` | °C | Boiler TC minus basket-probe temperature at steady state, P3.4 (stock puck offset), then P5 |

### Simulation results (provisional, 2026-12-18)

Placeholder boiler, puck offset 0, gains from the SIMC rule (`tools/sim/src/tuning.rs`), not tuned. Reproduce with `cargo run -p sim`.

| Go/no-go | Target | Simulated |
|---|---|---|
| Warm-up overshoot | ≤ 1.0 °C | **+1.2 °C, misses** |
| Puck during a 30 s shot, default profile (fill at 2 mL/s) | ±0.5 °C | **−1.5 / +1.0 °C, misses** |
| Puck during a 30 s shot, flat 9 bar (fill at 3 mL/s) | ±0.5 °C | **−2.5 / +1.2 °C, misses** |

- "Puck" here is the boiler water minus the offset. The model has no puck, so the group's effect is missing.
- The dip follows the fill flow (−0.6 °C at 1 mL/s): the element has to warm up before extra heat reaches the water.
- CI prints these figures. They become pass/fail tests when P3.4 has fitted the model.

### Starting values, tuned later

- **Brew band** (§3.6): in within ±1 °C; out above +2 °C at once (L-22), below −2 °C after 5 s. Re-derive in P5 from puck temperature through real shots.
- **Steam ready** (§3.6): on 0.1 bar below target, off 0.3 bar below. Re-derive in P6 from the pressure dip while steaming milk.

### Fixed by the spec, not tuned

- **Window 1 s, 120 half-cycles** (P1.5): 60 Hz mains, from the machine's 120 V / 60 Hz rating. Re-derive for 50 Hz mains (100 half-cycles).
- **Water's volumetric heat capacity**, 4.18 J/(mL·K), for the feed-forward: same physical constant as the boiler model.

---

## Pressure / flow controller (P1.6)

**Status:** structure implemented 2026-12-18 (`crates/control/src/water/`); **no parameters for the machine yet**. The two-ceilings rule, feed-forward and anti-windup are in the module docs.

### Parameters and how to derive them

| Parameter | Unit | Derived from |
|---|---|---|
| `pump` | mL/rev, mL/s, mL/s per bar | P4.6 flow table, measured after the check valve so its opening pressure is included |
| `pressure` gains | rpm/bar, rpm/(bar·s) | SIMC on the P4-fitted hydraulic model with a blocked outlet (the highest plant gain, so any puck is more stable), then checked on the rig |
| `flow` gains | rpm per mL/s, and per second | Integral only, ten times slower than the pump: it trims a pump that turns slower than its command |

### Simulation results (provisional, 2026-12-18)

| Go/no-go | Target | Simulated |
|---|---|---|
| Steady pressure, default profile | ±0.2 bar | −0.01 / +0.01 bar |
| Steady pressure, flat 9 bar | ±0.2 bar | −0.01 / +0.03 bar |
| Overshoot, default profile (3 s ramp) | ≤ 0.5 bar | +0.16 bar |
| Overshoot, flat 9 bar | ≤ 0.5 bar | +0.05 bar |
| Overshoot, 0 → 9 bar step into a soaked puck, 8 mL/s allowed | ≤ 0.5 bar | +0.38 bar |

**Ramps.** Highest overshoot over eight puck fill volumes (0 to 35 mL), after a 5 s fill at 2 mL/s:

| Ramp to 9 bar | At most 3 mL/s | 5 mL/s | 8 mL/s |
|---|---|---|---|
| None | +0.05 | +0.22 | +0.53 |
| 0.5 s | +0.05 | **+0.71** | **+0.82** |
| 1 s | +0.42 | +0.45 | +0.45 |
| 2 s | +0.25 | +0.25 | +0.25 |
| 3 s | +0.17 | +0.18 | +0.18 |

So a ramp of 1 s or longer stays within 0.5 bar here. A shorter one with a high flow may not, and neither built-in profile uses one. Check again after P4.

The simulated sensor has no noise or delay, and the controller's pump model is the simulator's own.

---

## Profile engine (P1.7)

**Status:** implemented 2026-12-18 (`crates/control/src/profile/`, `crates/control/src/pour/`). The phase rules and the no-puck check are in the module docs. Starting values approved by the owner (D-098).

| Value | Now | Re-derive from |
|---|---|---|
| Default profile, fill | 2 mL/s, at most 3 bar, 10 s | Real pucks, P5.15 |
| Default profile, extraction | 3 s ramp to 9 bar, at most 3 mL/s | Real pucks, P5.15; the ramp table above after P4 |
| Flat profile | 9 bar, at most 3 mL/s | D-082 brewing envelope |
| Flush | 3 mL/s, at most 3 bar | Cup warming on the machine, P5 |
| No puck: volume | 25 mL (D-089) | Volume at which pressure first rises in real shots, P5. **May be tight:** a basket with much space above the puck could take nearly this much |
| No puck: pressure | below 0.5 bar | Open-group pressure, V-27. The simulator's open group gives 0.15 bar, which is a guess |

**Shot record** (`proto::ShotRecord`): the Blackpill fills in profile, setpoint, duration, pumped volume, peak pressure and weight. The owner adds the weighed dose and the approval (D-093). Sending and storing it come with P7.

---

## Steam controller (P1.8)

**Status:** implemented 2026-12-18 (`crates/control/src/steam/`, `crates/control/src/heat/`). The heating rule, trapped water and the energy balance are in the module docs. Starting values approved by the owner (D-100).

| Value | Now | Re-derive from |
|---|---|---|
| Hot enough for steam | Steam pressure at the boiler TC ≥ target − 0.5 bar (≈ 5 °C) | TC and pressure logged together while steaming, P6 |
| Refill hint | 40 g of steam | P6.2: how low the water may go before the element is uncovered |
| `heater_power` | no value yet | P3.3 |
| `heat_capacity` (element, boiler and water) | no value yet | P3.4 fit |
| `loss`, W per °C above the room | no value yet | Average heater power holding steam with the knob closed ÷ (boiler − room), P3.4 |

### Simulation results (provisional, 2026-12-18)

Placeholder boiler and knob. The knob's steam flow was **chosen** so that 45 s gives about 18 g, so the 45 s row shows that the logic works, not that the heater is strong enough.

| 2.0 bar target | Target | Simulated |
|---|---|---|
| Knob open 45 s, lowest pressure | ≥ −0.3 bar | −0.17 bar |
| Knob closed 15 min, pressure | — | −0.13 / +0.58 bar |
| Knob closed 15 min, hottest | ≤ 155 °C | 139.5 °C |
| Full boiler, knob never opened, 15 min | ≤ 155 °C, ≤ 11.6 bar, no fault | met |
| Steam rocker to steam ready, with 2 s of open knob | — | 34 s |
| Steam rocker off to brew temperature, flushing | — | 36 s |
| Steam used in a session, estimate | 18.4 g left | 21.8 g |
| Counted as used in 15 min with the knob closed | 0 g | 4.0 g |

- **Overshoot of 0.58 bar:** the heat left in the element carries on after the heater goes off. P6.1 decides whether that matters.
- **The estimate runs high** because the group warming up counts as steam. The hint then comes early, the harmless side.

---

## Detectors (P1.9)

**Status:** implemented 2026-12-18. When each one applies is D-101; the limits are in `ROADMAP.md` §5.2.

| Check | Where | Parameters |
|---|---|---|
| L-09 heating check | `crates/control/src/heat/check.rs` | `heater_power`, `heat_capacity` and `loss` of the steam controller above |
| L-13 dry run in a shot, L-26 flush volume | `crates/control/src/pour/` | Pump model (P4.6) |
| L-11 stuck SSR, L-14 pump stall | `crates/control/src/safety/` | none |

### Simulation results (provisional, 2026-12-18)

Placeholder boiler and knob. The temperature is the real boiler water, which the broken sensor doesn't show.

| What breaks | Fault | Latched after | Hottest boiler |
|---|---|---|---|
| TC comes loose at brew temperature | F02 | 15 s | 110 °C |
| TC comes loose in steam, knob closed | F02 | 15–17 s | 158 °C |
| TC freezes 20 s into warm-up | F02 | 8 s | 57 °C |
| TC freezes just as steam gets ready | F02 | 22 s | 162 °C |
| TC freezes at brew temperature | none | — | 101 °C |
| Heater dead, cold start | F02 | 16 s | — |
| Heater dead while steaming | F02 | 58 s | — |
| Tank runs empty 20 s into a shot | F07 | 15 s | — |
| Pump stalls 20 s into a shot | F08 | 0.5 s | — |
| TC open (broken wire) | F03 | at once | — |
| Pressure sensor without a reading | F11 | 0.1 s | — |
| Pump runs at full speed whatever the command | F06 | 0.4–0.5 s | — |
| SSR stuck on at brew temperature | F04 | 14 s | 107 °C at the alarm, 170 °C 52 s later |
| SSR stuck on in steam, knob closed | F04 | 13 s | 148 °C at the alarm, 170 °C 19 s later |
| SSR stuck on 20 s into a shot that runs to L-15 | F04 | 110 s, after the shot | 124 °C at the alarm |

- **Close to the limit:** 162 °C is 3 °C below L-07 (over-temperature fault). A stronger heater or a lighter boiler than the placeholder would pass it, so P3.4 must repeat this table with the fitted model.
- **Stuck SSR:** the software can't stop this heat, only raise the alarm. The 170 °C manual-reset cutout (D-066) ends it, or the thermal fuse (L-08, 184 °C) after that. Up to the fuse temperature the relief valve keeps the pressure below 12 bar (L-04). The alarm leaves about 20–50 s to switch the machine off before the cutout trips.
- **Stuck SSR, not detected:** while steam is drawn, because the heater is meant to be on and the steam takes the heat (hottest 141 °C). A running shot can hide it too, because the cold water takes the heat.
- **Runaway pump:** the relief valve passes the full flow at 11.3 bar, below L-04.
- **Closed needle (rig) or choked puck:** no fault. The pressure peaks at 10.3 bar when the flow is cut off at once, then expansion takes it to the relief valve at 11 bar with the pump stopped.
- **Healthy margin:** with exactly 15 s of heat the TC lag alone hides about 40 % of the rise, against a limit of 50 %. A slower real sensor would trip it. P3.4 checks this first.
- **After steam:** one flick flushes the boiler back to the brew band, just within L-26.

---

## Boiler filling (P1.12)

**Status:** implemented 2026-12-18. The rules are D-103: ready means at temperature **and** full. `crates/control/src/fill/` judges whether the boiler is full, the state machine fills in `Adjusting`, `crates/control/src/pour/` runs the pump and L-13.

**Idea:** the closed boiler is sealed and water doesn't compress. Pumping into a full boiler raises the pressure at once, so pressure clearly above steam pressure proves it's full. No pressure proves nothing, because every shot ends without any. So the machine remembers "full" and forgets it only in steam, hot water, Standby and faults.

### Starting values, tuned in P5.16

| Value | Start | How to derive |
|---|---|---|
| Full | 1 bar above steam pressure | Above the sensor's noise and zero error; lower means less stress on the seals |
| Top-up due | below 0.5 bar | Below "full", so one top-up doesn't cause the next |
| Time without water before a top-up | 10 min | From the measured leak: each top-up should be a few mL |
| Pump while filling | 3 mL/s, at most 3 bar | Same as a flush. Slow enough to stop close to "full" |

### Simulation results (provisional, 2026-12-18)

| Situation | Result |
|---|---|
| Cold start, boiler full | Pump runs 0.2 s, then heats |
| 45 s of steaming, then cooling without a flush | 18 mL missing. The fill takes 7.5 s and cools the boiler to 86.5 °C; ready 17 s after the fill started, at 94 °C |
| 45 s of steaming, then a cooling flush | The flush already fills it; ready at once |
| Leak of 3.6 / 18 / 72 mL/h | Measured as 1.9 / 15 / 67 mL/h |
| Tank empty at power-on | F07 within 16 s, before any heat |

- **The leak reads low,** because a top-up stops when the pressure is back and the last part of a leak isn't replaced yet. Good for seeing a change, not for an exact figure.
- **The brew band is stricter while filling.** It normally tolerates a 5 s dip. With cold water going in, that lit the brew LED with the boiler at 86.5 °C. Now the dip counts at once.
- **Large refills and L-09:** the heating check pauses while filling and starts over afterwards (D-104). Without that, F02 latched on a healthy machine after refills of 28 mL and more.
- **Not covered:** the boiler TC lags by ≈ 3 s. A fill too short for it to notice (≈ 12 mL or less) can end with the boiler up to ≈ 3 °C colder than it reads, for a few seconds. P5.16 checks it on the machine.

---

## Model choices and alternatives (2026-12-18)

**How to read this.** A *plant model* imitates the machine in the simulator. A *controller* runs on the machine. "Later" means a planned upgrade: the order, and what each one waits for, is in `ROADMAP.md` §12.2 (D-097).

**The rule behind every choice:** the simplest model that shows the effect we must control, with parameters we can measure on this machine. A richer model with guessed values isn't more accurate, only harder to check.

**About the sources:** linked papers and projects were found by search on 2026-12-18, and I read their abstracts or summaries, not the full texts. Rows without a link are general engineering knowledge.

### Boiler (plant model)

**Chosen: three lumped bodies** (element, boiler, group) plus a lag for each sensor. `crates/model/src/boiler.rs`

| Model | Idea | Verdict |
|---|---|---|
| One body | The whole boiler is one temperature | Too simple: no overshoot, so it would flatter the controller |
| Integrator + lag | Heat ramps the temperature, slightly late | Good for tuning, and used for that (below). [GaggiMate's autotuner](https://github.com/jniebuhr/gaggimate) models its boiler this way |
| **Three bodies** | Element, water, group | **Chosen.** Smallest model with element lag, group lag and cooling by flow; every value can be fitted from the P3.2 logs |
| Two or more water layers | Cold water enters at one end and mixes slowly | **Later, the first upgrade to try.** Full mixing is probably our least realistic assumption in a shot |
| Grid (finite elements, CFD) | Solves heat flow in 3D | Needs exact geometry and hours of computing; too much for control |
| Learned (neural network, Gaussian process) | Fits whatever the logs show | Needs many logs and is unreliable outside them |
| Grey-box + learned remainder | Physics, plus a small learned correction | **Later**, if the fitted model leaves a pattern in its errors |

### Puck temperature

**Chosen: boiler temperature minus a fixed offset** (measured in P3.4 and P5). `crates/control/src/temperature`

| Model | Idea | Verdict |
|---|---|---|
| **Fixed offset** | Puck = boiler − constant | **Chosen.** One number to measure. Wrong while the group is still warming up |
| Offset from group temperature | The offset shrinks as the group warms | **Later, likely.** Matters for the first shot after power-on |
| Kalman filter | Runs the boiler model beside the machine and corrects it with the sensor | **Later.** Estimates the water itself instead of the late sensor. Needs a fitted model |
| Sensor in the basket | Measure it directly | Calibration only: it can't stay in for real shots |

### Temperature controller

**Chosen: PID plus feed-forward**, once per second. Provisional gains come from a formula (SIMC), not from trial and error.

| Controller | Idea | Verdict |
|---|---|---|
| On/off thermostat | Stock behavior | Swings by several degrees |
| PID only | Reacts to the error | Reacts only after the shot has cooled the boiler |
| **PID + feed-forward** | Also adds the heat the flowing water will take | **Chosen.** Three gains, easy to inspect. Roughly halves the dip in a scratch estimate |
| PID + preheat | Adds heat just before the water flows | **Next step** if needed (D-096) |
| Cascade | An inner loop controls the element's temperature | Needs a sensor on the element |
| Smith predictor | Uses a model to cancel a known delay | Our delay is mostly lag, which the derivative already handles |
| State feedback (LQR) + Kalman filter | Acts on the estimated element and water temperatures | **Later.** The best accuracy for little computing, once the model is fitted |
| Disturbance rejection (ADRC) | Treats everything unknown as one disturbance and cancels it ([tutorial](https://arxiv.org/abs/1908.04596)) | **Later.** Good when the model is poor, but the sensor's 0.25 °C steps make it noisy |
| Predictive control (MPC) | Plans the heat seconds ahead, within the heater's limits | **Cutting edge, later.** [Done on a Rancilio Silvia](https://github.com/Xascrimson/espresso-mpc) with a Raspberry Pi; [TinyMPC](https://arxiv.org/abs/2310.16985) targets microcontrollers |
| Learning from shot to shot | Corrects the preheat using the previous shot's error | **Later, promising.** Shots repeat, so a few of them could remove most of the dip |
| Reinforcement learning | Learns by trying | No: hard to prove safe, and it needs thousands of shots |

**Tuning rule:** [SIMC](https://skoge.folk.ntnu.no/publications/2003/tuningPID/) (Skogestad, 2003). It needs one choice and follows the model when its values change. Alternatives: Ziegler–Nichols (too aggressive), relay autotuning (on the real machine, useful in P5), optimizing in the simulator (would only fit the placeholders).

### Pump (plant model and feed-forward)

**Chosen: a straight line:** flow = volume per turn × speed − offset − slip × pressure. Fitted to the datasheet (V-19). `crates/model/src/hydraulics.rs`

| Model | Idea | Verdict |
|---|---|---|
| Volume × speed | No slip | Wrong by several times at 9 bar |
| **Linear slip** | Leakage grows with pressure, and shrinks in colder water | **Chosen.** Three numbers, easy to turn around for the controller. Off by up to ±35 mL/min (≈ 0.6 mL/s) |
| Measured table (rpm × bar) | Looks up real flow | **Planned: P4.6.** Replaces the fit, or corrects it |
| Wilson pump model | Splits leakage and friction into physical parts | Later, if torque matters |
| Flow ripple per gear tooth | Simulates each tooth | Faster than our 10 ms step can see |
| Self-correcting slip | Compares pumped water with the scale and updates the slip | **Later (P8).** Would track pump wear |

### Boiler pressure (plant model)

**Chosen: one pressure for the whole sealed space**, with constant stretch (compliance), thermal expansion, check valve and relief valve.

| Model | Idea | Verdict |
|---|---|---|
| No compliance | Pressure follows instantly | Nothing to control, and it can't be simulated in steps |
| **One pressure + constant stretch** | Hose and trapped air give a little | **Chosen.** One guessed number; P4 measures it |
| Trapped air (gas law) | Softer at low pressure, stiffer at high | **Later, likely.** More realistic below ≈ 3 bar |
| Several pressures (pump, boiler, group) | Adds the solenoid and hose losses | Later, if sensor and puck pressure differ |
| Pressure waves (water hammer) | Waves along the hose | Faster than our sensor loop sees |

**A useful result:** a sealed warm-up opens the relief valve at ≈ 11 bar without a fault, as D-088 intends. In the model, starting a shot from there doesn't trip L-02 either; P5.18 still has to confirm it.

### Coffee puck (plant model)

**Chosen: flow = pressure ÷ resistance** (Darcy's law). Resistance rises while the puck fills, then falls as coffee dissolves.

| Model | Idea | Verdict |
|---|---|---|
| Fixed resistance | One number | No pre-infusion and no speeding up |
| **Fill, then erode** | Four numbers | **Chosen.** Gives the two changes the controller must follow; fits a shot log |
| Water front in a dry bed | Follows the wet/dry boundary; checked with X-rays ([Foster et al., 2025](https://researchportal.port.ac.uk/en/publications/dynamics-of-liquid-infiltration-into-an-espresso-bed-using-time-r/)) | **Cutting edge, later.** Best basis for a better pre-infusion |
| Squeezed puck (poroelastic) | Pressure compacts the bed, so flow stops growing with pressure ([Waszkiewicz et al., 2025](https://arxiv.org/abs/2512.21528)) | **Cutting edge, the first upgrade to try:** resistance that rises with pressure costs one more number |
| Extraction models | Predict how much coffee dissolves ([Cameron et al., 2020](https://pure.hud.ac.uk/en/publications/systematically-improving-espresso-insights-from-mathematical-mode/); [Grudeva et al., 2025](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/4D2A6BDF66F8306EFD260A111A4F3BD7/S095679252500018Xa.pdf/a-multiscale-model-for-espresso-brewing-asymptotic-analysis-and-numerical-simulation.pdf)) | For taste research, not for control |
| Channeling (parallel paths) | Some paths erode faster | **Later**, as a test for the controller |
| Particle simulation | Every grain | Research only |
| Live resistance estimate | Works out resistance during the shot from pressure and flow | **Later (P1.9 or v1.1).** Useful for showing grind problems and adapting the profile |

### Steam saturation

**Chosen: the Wagner–Pruss equation**, the international standard form. `crates/model/src/saturation.rs`. It matches seven steam-table points within 0.05 %.

| Model | Idea | Verdict |
|---|---|---|
| Antoine equation | Three numbers | Needs two sets of numbers around 100 °C, right where we work |
| Magnus / Buck | Made for weather | Not meant for 100–165 °C |
| **Wagner–Pruss** | One formula from freezing to the critical point | **Chosen** for the simulator. Nothing to fit |
| IAPWS-IF97, region 4 | Industry standard; also gives temperature from pressure directly | Just as good. Switch if we need that direction |
| Lookup table | Interpolates stored points | **Used on the machine** (P1.8): fast, no extra math library, tested against this formula, within 0.011 bar |

The equation is exact; the real uncertainty is trapped air, which adds pressure that steam doesn't explain.

### Pressure / flow controller

**Chosen: two ceilings, the lower speed wins**, each with PI and the pump model as feed-forward. `crates/control/src/water`

| Controller | Idea | Verdict |
|---|---|---|
| Separate pressure and flow modes | Switch between two controllers | Every switch needs special code, and flow mode needs its own pressure limit |
| **Two ceilings, lower wins** | Every phase has a highest pressure *and* a highest flow | **Chosen.** One rule covers both modes, never jumps when one takes over, and an open group can't make the pump race |
| PI without a pump model | Learns the speed from the error alone | Slow start: 9 bar needs ≈ 1,900 rpm just to make up for slip |
| Gain scheduling | Different gains at different pressures | Later, if P4 shows one set isn't enough |
| Disturbance observer | Estimates the puck's flow and compensates at once | **Later, the first upgrade to try.** Needs the stretch value from P4 |
| Sliding mode | Switches hard around the target | Robust, but makes a pump buzz |
| MPC | Plans ahead, with the limits built in. [Combined with a disturbance observer](https://ira.lib.polyu.edu.hk/bitstream/10397/117571/1/actuators-14-00416-v2.pdf) it reduced pressure overshoot on an industrial press | **Cutting edge, later.** More than we need while PI meets the target |

| | Target | Simulated (provisional) |
|---|---|---|
| Steady pressure | ±0.2 bar | −0.01 / +0.03 bar |
| Overshoot, shot (default / flat profile) | ≤ 0.5 bar | +0.16 / +0.05 bar |
| Overshoot, direct 0 → 9 bar step | ≤ 0.5 bar | +0.38 bar |

With the gains recalculated each time, the step stayed at or under 0.42 bar for every guess I tried (stretch 0.02–0.5 mL/bar, pump lag 50–400 ms). **Not tested:** gains that don't match the machine, and sensor noise.

### Flow estimate

**Chosen: from pump speed and pressure**, through the pump model (D-034).

| Estimate | Idea | Verdict |
|---|---|---|
| **Pump model** | Speed and pressure give flow | **Chosen.** No extra parts. Measures water entering the boiler, not coffee leaving |
| Flow meter | Measure it | An extra part in the water path, and weak at 1–2 mL/s |
| Scale | Weight gained per second | **Later (P8).** Measures the cup directly, but a few seconds late |
| Combined (Kalman filter) | Pump is fast, scale is right in the long run | **Later, the best end state** once the scale is connected |
