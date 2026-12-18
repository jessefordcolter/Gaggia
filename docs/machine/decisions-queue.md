# Decisions queue

The one file for decisions waiting on the owner. It's rewritten each round, and settled items move to `ROADMAP.md`. Older rounds are in the Git history.

**Open: 3 questions (Part 1).** Part 2 lists the model choices made on 2026-12-18. They are already in the code; read it if you want to change one.

---

# Part 1: Questions for you

## 1. How should decisions be recorded?

| Option | What you read | Good | Bad |
|---|---|---|---|
| **A. Keep this file as an inbox (my pick)** | *Current status* in the roadmap. It says "Open decisions: N" and links here | No new file. The roadmap stays short. Empty when nothing waits | Two places: waiting here, settled in §13 |
| **B. An "Open decisions" section in the roadmap; this file goes away** | Only the roadmap | One file fewer | The roadmap is already 1,500 lines, and every question or edit needs a version bump |
| **C. Keep every decision here for good** | This file | All reasoning in one place | Repeats §13 and `docs/decisions/`, and the copies drift apart |

The roadmap **already has** a decisions section: §13, one line per settled decision. So this file only needs to hold what isn't settled.

With A, a decision lives in one place at a time:

1. I write the choice, the reason and the alternatives here, and keep working.
2. You accept it, change it, or say nothing yet.
3. Once accepted, it becomes one line in §13. Long reasoning goes to the document that owns the topic (Part 2 would go to `control-design.md`), and it's removed from here.

**Also yours to confirm:**

- **What counts as important:** you would notice it when using the machine, it costs money or hardware, or it's hard to undo later. Smaller choices stay in code comments.
- **When I stop and wait:** anything touching safety, a limit (`L-##`), mains, plumbing or scope. Everything else I write down and continue.

**Note:**

- Approved, lets do "A".

## 2. The shot dips too far in temperature. What do we do about it?

The controller misses both temperature targets in simulation. The boiler values are placeholders, so this shows the *kind* of problem, not its size.

| | Target | Simulated |
|---|---|---|
| Warm-up overshoot | ≤ 1.0 °C | +1.7 °C |
| 30 s shot, filling at 1 mL/s | ±0.5 °C | −0.6 / +0.3 °C |
| 30 s shot, filling at 2 mL/s | ±0.5 °C | −1.5 / +1.1 °C |
| 30 s shot, filling at 3 mL/s | ±0.5 °C | −2.6 / +1.2 °C |

**Why:** cold water arrives at once, but the heating element must warm up before it can pass on more heat. The controller also only acts once a second. No gain setting removes that delay completely.

| Option | Idea | Cost |
|---|---|---|
| **A. Wait for real data (my pick)** | Fit the model in P3.4, then look again | Nothing now |
| B. Preheat | Heat the element for a moment just before water flows. The fill check (P1.12) gives a natural pause for it | Small code change. The shot starts a second or two later |
| C. Fill more slowly | The profile limits the fill to 1–2 mL/s | Longer pre-infusion; changes the taste |
| D. Predictive controller (MPC) | Plans the heat ahead from the model | Most code, and it needs a good model first |

If the real machine shows the same dip, I'd try B first, then C. They work together.

**Note:**

- Approved, a.

## 3. Could a healthy pressure sensor trip the pressure-sensor fault?

L-25 treats a signal below 0.5 V as a broken sensor and latches F11. But 0.5 V is exactly 0 bar, so two normal situations could fall below it:

- **At rest:** a sensor that reads slightly low at 0 bar.
- **Cooling down:** a full, sealed boiler pulls a vacuum. At 93 °C the pressure can fall to −0.23 bar (≈ 0.42 V, if the sensor follows that far down).

Nothing is unsafe about this: a false trip stops the machine. But it could do so often. I found it while writing the hydraulic model, and I have **not** changed the limit.

- **My pick:** measure the real signal at 0 bar and under slight vacuum in P2, then set the lower edge of L-25 below that (for example 0.3 V). A cut wire should still read near 0 V, which P2 also has to confirm.

**Note:**

- approved.

---

# Part 2: Model choices (2026-12-18)

**How to read this.** A *plant model* imitates the machine in the simulator. A *controller* runs on the machine. "Later" means worth trying once real data shows a need.

**The rule behind every choice:** the simplest model that shows the effect we must control, with parameters we can measure on this machine. A richer model with guessed values isn't more accurate, only harder to check.

**About the sources:** linked papers and projects were found by search on 2026-12-18, and I read their abstracts or summaries, not the full texts. Rows without a link are general engineering knowledge.

## 2.1 Boiler (plant model)

**Chosen: three lumped bodies** (element, boiler, group) plus a lag for each sensor. `crates/model/src/boiler.rs`

| Model | Idea | Verdict |
|---|---|---|
| One body | The whole boiler is one temperature | Too simple: no overshoot, so it would flatter the controller |
| Integrator + lag | Heat ramps the temperature, slightly late | Good for tuning, and used for that (2.3). [GaggiMate's autotuner](https://github.com/jniebuhr/gaggimate) models its boiler this way |
| **Three bodies** | Element, water, group | **Chosen.** Smallest model with element lag, group lag and cooling by flow; every value can be fitted from the P3.2 logs |
| Two or more water layers | Cold water enters at one end and mixes slowly | **Later, the first upgrade to try.** Full mixing is probably our least realistic assumption in a shot |
| Grid (finite elements, CFD) | Solves heat flow in 3D | Needs exact geometry and hours of computing; too much for control |
| Learned (neural network, Gaussian process) | Fits whatever the logs show | Needs many logs and is unreliable outside them |
| Grey-box + learned remainder | Physics, plus a small learned correction | **Later**, if the fitted model leaves a pattern in its errors |

## 2.2 Puck temperature

**Chosen: boiler temperature minus a fixed offset** (measured in P3.4 and P5). `crates/control/src/temperature`

| Model | Idea | Verdict |
|---|---|---|
| **Fixed offset** | Puck = boiler − constant | **Chosen.** One number to measure. Wrong while the group is still warming up |
| Offset from group temperature | The offset shrinks as the group warms | **Later, likely.** Matters for the first shot after power-on |
| Kalman filter | Runs the boiler model beside the machine and corrects it with the sensor | **Later.** Estimates the water itself instead of the late sensor. Needs a fitted model |
| Sensor in the basket | Measure it directly | Calibration only: it can't stay in for real shots |

## 2.3 Temperature controller

**Chosen: PID plus feed-forward**, once per second. Provisional gains come from a formula (SIMC), not from trial and error.

| Controller | Idea | Verdict |
|---|---|---|
| On/off thermostat | Stock behavior | Swings by several degrees |
| PID only | Reacts to the error | Reacts only after the shot has cooled the boiler |
| **PID + feed-forward** | Also adds the heat the flowing water will take | **Chosen.** Three gains, easy to inspect. Roughly halves the dip in a scratch estimate |
| PID + preheat | Adds heat just before the water flows | **Next step** if needed (question 2) |
| Cascade | An inner loop controls the element's temperature | Needs a sensor on the element |
| Smith predictor | Uses a model to cancel a known delay | Our delay is mostly lag, which the derivative already handles |
| State feedback (LQR) + Kalman filter | Acts on the estimated element and water temperatures | **Later.** The best accuracy for little computing, once the model is fitted |
| Disturbance rejection (ADRC) | Treats everything unknown as one disturbance and cancels it ([tutorial](https://arxiv.org/abs/1908.04596)) | **Later.** Good when the model is poor, but the sensor's 0.25 °C steps make it noisy |
| Predictive control (MPC) | Plans the heat seconds ahead, within the heater's limits | **Cutting edge, later.** [Done on a Rancilio Silvia](https://github.com/Xascrimson/espresso-mpc) with a Raspberry Pi; [TinyMPC](https://arxiv.org/abs/2310.16985) targets microcontrollers |
| Learning from shot to shot | Corrects the preheat using the previous shot's error | **Later, promising.** Shots repeat, so a few of them could remove most of the dip |
| Reinforcement learning | Learns by trying | No: hard to prove safe, and it needs thousands of shots |

**Tuning rule:** [SIMC](https://skoge.folk.ntnu.no/publications/2003/tuningPID/) (Skogestad, 2003). It needs one choice and follows the model when its values change. Alternatives: Ziegler–Nichols (too aggressive), relay autotuning (on the real machine, useful in P5), optimizing in the simulator (would only fit the placeholders).

## 2.4 Pump (plant model and feed-forward)

**Chosen: a straight line:** flow = volume per turn × speed − offset − slip × pressure. Fitted to the datasheet (V-19). `crates/model/src/hydraulics.rs`

| Model | Idea | Verdict |
|---|---|---|
| Volume × speed | No slip | Wrong by several times at 9 bar |
| **Linear slip** | Leakage grows with pressure, and shrinks in colder water | **Chosen.** Three numbers, easy to turn around for the controller. Off by up to ±35 mL/min (≈ 0.6 mL/s) |
| Measured table (rpm × bar) | Looks up real flow | **Planned: P4.6.** Replaces the fit, or corrects it |
| Wilson pump model | Splits leakage and friction into physical parts | Later, if torque matters |
| Flow ripple per gear tooth | Simulates each tooth | Faster than our 10 ms step can see |
| Self-correcting slip | Compares pumped water with the scale and updates the slip | **Later (P8).** Would track pump wear |

## 2.5 Boiler pressure (plant model)

**Chosen: one pressure for the whole sealed space**, with constant stretch (compliance), thermal expansion, check valve and relief valve.

| Model | Idea | Verdict |
|---|---|---|
| No compliance | Pressure follows instantly | Nothing to control, and it can't be simulated in steps |
| **One pressure + constant stretch** | Hose and trapped air give a little | **Chosen.** One guessed number; P4 measures it |
| Trapped air (gas law) | Softer at low pressure, stiffer at high | **Later, likely.** More realistic below ≈ 3 bar |
| Several pressures (pump, boiler, group) | Adds the solenoid and hose losses | Later, if sensor and puck pressure differ |
| Pressure waves (water hammer) | Waves along the hose | Faster than our sensor loop sees |

**A useful result:** a sealed warm-up opens the relief valve at ≈ 11 bar without a fault, as D-088 intends. In the model, starting a shot from there doesn't trip L-02 either; P5.18 still has to confirm it.

## 2.6 Coffee puck (plant model)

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

## 2.7 Steam saturation

**Chosen: the Wagner–Pruss equation**, the international standard form. `crates/model/src/saturation.rs`. It matches seven steam-table points within 0.05 %.

| Model | Idea | Verdict |
|---|---|---|
| Antoine equation | Three numbers | Needs two sets of numbers around 100 °C, right where we work |
| Magnus / Buck | Made for weather | Not meant for 100–165 °C |
| **Wagner–Pruss** | One formula from freezing to the critical point | **Chosen** for the simulator. Nothing to fit |
| IAPWS-IF97, region 4 | Industry standard; also gives temperature from pressure directly | Just as good. Switch if we need that direction |
| Lookup table | Interpolates stored points | **Planned for the machine itself (P1.8):** fast, no extra math library, tested against this formula |

The equation is exact; the real uncertainty is trapped air, which adds pressure that steam doesn't explain.

## 2.8 Pressure / flow controller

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
| Overshoot, shot | ≤ 0.5 bar | +0.05 bar |
| Overshoot, direct 0 → 9 bar step | ≤ 0.5 bar | +0.42 bar |

With the gains recalculated each time, the step stayed at or under 0.42 bar for every guess I tried (stretch 0.02–0.5 mL/bar, pump lag 50–400 ms). **Not tested:** gains that don't match the machine, and sensor noise.

## 2.9 Flow estimate

**Chosen: from pump speed and pressure**, through the pump model (D-034).

| Estimate | Idea | Verdict |
|---|---|---|
| **Pump model** | Speed and pressure give flow | **Chosen.** No extra parts. Measures water entering the boiler, not coffee leaving |
| Flow meter | Measure it | An extra part in the water path, and weak at 1–2 mL/s |
| Scale | Weight gained per second | **Later (P8).** Measures the cup directly, but a few seconds late |
| Combined (Kalman filter) | Pump is fast, scale is right in the long run | **Later, the best end state** once the scale is connected |
