# Decisions queue (owner review pending)

Design choices made without the owner, waiting for review. Each entry: what was chosen, the options, why, and what changes if the owner reverses it. An entry leaves this file when the owner accepts or reverses it; the result goes into `ROADMAP.md` (§0.2).

Session 2026-12-14 (unattended P1.4 run). Q1–Q12 are the P1.4 plan questions, accepted "as recommended" provisionally as [D-086](../decisions/D-086.md).

---

## P1.4 plan (D-086, provisional)

### Q1. Hot water reachable from SteamHeat and Steaming
- **Chosen:** brew rocker on in SteamHeat or Steaming → HotWater. Ready → HotWater kept for both rockers coming on in the same sample.
- **Options:** (a) as chosen; (b) only Ready → HotWater as drawn (unreachable in practice: brew first starts a shot, steam first goes to SteamHeat); (c) a short window in Ready during which a second rocker turns a starting shot into hot water.
- **Why:** matches the stock machine (states 5/6 → 7, D-073); no timing window to tune.
- **If reversed:** (c) needs a window constant and a "shot cancelled" path in Brewing; transition tests change.

### Q2. Leaving HotWater
- **Chosen:** brew rocker off → SteamHeat (steam still on); steam rocker off → Ready, with no shot (no brew edge).
- **Options:** (a) as chosen; (b) either rocker off → Ready as drawn (then Ready with steam on goes to SteamHeat next step anyway).
- **Why:** each rocker means one thing; (b) reaches the same place one step later via Ready.
- **If reversed:** one transition target changes; one test.

### Q3. Brew rocker acts on an off → on edge
- **Chosen:** a shot starts only on a brew off → on edge in Ready. The first sample after boot only sets the starting position. Steam rocker is a level.
- **Options:** (a) as chosen; (b) level, as §3.6 reads.
- **Why:** clearing a fault (invariant 6, D-083) ends with the brew rocker on; with (b) the shot would start as soon as Ready came. Same after a target-reached or timed-out shot.
- **If reversed:** unsafe-feeling behaviour (pump starts on its own after a clear). Not recommended.

### Q4. SelfTest checks and duration
- **Chosen:** SelfTest lasts `SELF_TEST_WINDOW` = L-11's window (20 s). A boiler rise above L-11's 2 °C with the heater commanded off reports **F04**. Sanity failures report **F09**: boiler TC outside a plausible span, or no valid pressure reading by the end of the window. TC agreement (boiler vs bead) deferred to P3.
- **Plausible span (new constants, not limits):** 0 °C to 165 °C (L-07). Below 0 °C a MAX6675 type-K reading in a kitchen means a wiring or cold-junction fault; above L-07 is F01 anyway.
- **Options:** (a) as chosen; (b) instant checks only and rely on the P1.9 L-11 detector running in every state; (c) a shorter window with a scaled threshold.
- **Why:** §3.6 names the stuck-SSR check; at boot the heater has been off since reset, so this is the earliest a stuck SSR can be seen. 20 s against a warm-up of minutes.
- **If reversed:** (b) removes the window and the F04 report from SelfTest; boots 20 s faster.

### Q5. Brewing sub-states
- **Chosen:** the state machine owns Running → Ending (pump stop, L-20, solenoid release). Pre-infusion and extraction phases belong to the profile engine (P1.7). The D-085 fill check before a shot becomes a sub-state in P1.12.
- **Options:** (a) as chosen; (b) PreInfusion/Extraction as states here.
- **Why:** phase exits are profile-defined (time, volume, weight, pressure); duplicating them here couples the two.
- **If reversed:** the state machine would need profile data.

### Q6. Steaming stays until the steam rocker goes off
- **Chosen:** no Steaming → SteamHeat when pressure drops.
- **Options:** (a) as chosen; (b) fall back with hysteresis (stock lamp behaviour).
- **Why:** the steam LED would flicker while steaming; the steam controller keeps heating either way.
- **If reversed:** add a transition with a hysteresis constant.

### Q7. Cooldown below the brew band → Heating
- **Chosen:** Cooldown → Heating when the brew temperature is below the band; → Ready when in band.
- **Why:** a short steam session from cold would otherwise end in Ready while cold, or stay in Cooldown.
- **If reversed:** Cooldown waits for the band; heating from below still happens (PID) but the LEDs and state say Cooldown.

### Q8. Steam rocker on in Cooldown → SteamHeat
- **Chosen:** yes. **Why:** otherwise steam on during Cooldown would be ignored until Ready. **If reversed:** one transition removed.

### Q9. Brew rocker in Heating, steam rocker during a shot
- **Chosen:** both ignored. A brew edge in Heating does nothing (no flush); steam on during a shot is acted on when the shot ends (steam is a level).
- **Options:** flush in Heating as stock does (pump runs during heat-up).
- **If reversed:** Heating gets a flush sub-state like Cooldown's.

### Q10. Idle, Standby request, auto-off in steam, wake
- **Idle:** time since the latest rocker edge or entry into the current state. Remote requests do not count (a phone polling `Ping` must not keep the machine awake).
- **Remote Standby:** accepted in Heating, Ready, Cooldown, SteamHeat, Steaming (the plan said Heating/Ready/Cooldown; steam states added for consistency with auto-off there). Refused `NotInThisState` in SelfTest, Brewing, HotWater, Standby; `FaultLatched` in Fault.
- **Auto-off in SteamHeat / Steaming:** added (L-19 unchanged). **Why:** a steam rocker left on would hold 155 °C indefinitely.
- **Wake:** a remote `Wake` or an edge on either rocker in Standby. `Wake` elsewhere: `NotInThisState` (`FaultLatched` in Fault).
- **If reversed:** idle counting remote requests needs a list of which ones count.

### Q11. HotWater pressure stop and steam injection
- **Chosen:** controller behaviour (P1.6, P1.8) through the demand. HotWater grants the flow permit; SteamHeat / Steaming grant none in P1.4.
- **Consequence:** steam water injection (L-16) needs the flow permit in the steam states when P1.8 lands; that is a P1.8 change to `permit()`.

### Q12. Status LED timing
- **Chosen:** Standby power LED 1 s on / 1 s off. Fault: all three, 300 ms on / 300 ms off per count, then 2 s dark, repeat. F04: 100 ms on / 100 ms off. Brew LED: Ready, and Brewing while in band. Steam LED: Steaming, and HotWater while steam pressure is reached. Power LED: every state but Standby and Fault. Fault pattern timed from entry into Fault.
- **Why:** a count at 300 ms is readable up to 11; 2 s pause separates repeats.
- **If reversed:** constants only.

---

## Further choices made during implementation

(Added as they come up.)
### I1. Wake while already awake is accepted
- **Chosen:** a remote `Wake` in any awake state is `Accepted` with no effect; `Standby` in Standby likewise.
- **Options:** refuse with `NotInThisState`.
- **Why:** `proto` makes every request idempotent so the ESP32-C3 can resend on a lost reply; a refusal on the resend would look like a failure.
- **If reversed:** two match arms in `StateMachine::request`; one test.

### I2. Remote Standby refused during a Cooldown flush
- **Chosen:** Cooldown accepts Standby (and auto-off applies) only with no flush running or ending.
- **Why:** water is moving; Standby would cut the pump and the solenoid without the L-20 sequence.

### I3. Request before rockers in one step
- **Chosen:** in one step a latched fault wins, then a request that changes the state, then rockers and conditions. A request that changes nothing leaves the step to the rockers.
- **If reversed:** only matters when a request and a rocker edge land in the same 10 ms step.

### I4. State machine inputs are booleans from later controllers
- **Chosen:** `brew_temp` (Below / InBand / Above, P1.5), `steam_ready` (P1.8), `shot_done` (P1.7) are inputs. The bands and thresholds are defined once, by their owners.
- **Consequence:** until P1.5–P1.8 exist, the runner has nothing to feed these; P2.3 wiring waits for them or uses fixed values in sim.

### I5. SelfTest needs a boiler reading at its first step
- **Chosen:** the stuck-SSR rise is measured from the first valid boiler reading in SelfTest; a SelfTest that never sees a valid reading fails F09 at the end of the window (the supervisor has latched F03 long before).

### I6. LED fault pattern timing
- **Chosen:** the fault pattern is timed from entry into the Fault state. In the one step between the supervisor latching and the state machine entering Fault, the LEDs show the pattern's first instant (all on).
- **Options:** pass the latch time in from the runner (an extra parameter for one step of difference).

### I7. Shot event on a fault mid-shot
- **Chosen:** a fault during a running shot emits `ShotEnded` (so the log closes the shot). No event if the shot was already ending.

### R1. Self-review of P1.4 and the P1.3 supervisor (2026-12-14)
- **P1.4 changes (behavior unchanged, all tests green):** dropped a local alias for `Outcome::Refused`; the SelfTest elapsed time is computed where it is used; `Millis` imported instead of a qualified path; removed a doc comment that restated a getter's name and a "P1.8 adds flow here" note (tracked as Q11 instead of in code).
- **Supervisor (P1.3): no change.** Reviewed for the addendum's bar. The `partial_cmp` matches in `gate` look clever but are what makes a NaN limit or speed stop the pump; a plainer `<=` would let NaN through one branch. Kept as is.

## P1.10 boiler model

### M1. Three bodies, two lagged sensors
- **Chosen:** element, boiler (water + aluminium), group; boiler TC and bead TC as first-order lags. Explicit Euler.
- **Options:** two bodies (no element: misses the post-cutoff overshoot P1.5 must handle); separate water and aluminium nodes (one more parameter that the P3 logs can't separate).
- **If reversed:** `Params` and `step` change; tests follow.

### M2. No parameter values until P3
- **Chosen:** `Params` has no default; tests use labelled test values. Hard rule 5: boiler mass, element power and conductances are not in §3/§8 or a datasheet.
- **Consequence:** P1.11 scenarios need a parameter set. Until P3.2 logs exist, the sim can only run on a provisional set, which would need an owner OK (it's a hardware fact by estimate). **Question for the owner:** accept a provisional estimated set (labelled as such) for the sim, or wait for P3.2?

### M3. f64 state inside the model
- **Chosen:** internal state `f64`, `Celsius` at the API. `f32` stalls near equilibrium (bug entry in the technical reference).
- **Options:** `f32` with a larger step (hurts the coupling with a 10 ms control loop); Kahan-style compensated sums (more code).
- **Cost:** soft-float `f64` on the Cortex-M4F, only in the `sim` build.

### M4. New canonical units W, J/K, W/K
- **Chosen:** added to `crates/units` and §4.1 (roadmap 1.31.1, PATCH) under D-077's "added when code first uses it" rule. `linear!` arithmetic only; the model does its sums on raw values internally.
- **Options:** typed products (W × s → J, J ÷ J/K → °C): more trait impls for one user.

## P1.11 sim runner

### S1. Scenarios are `cargo test` tests in `tools/sim`
- **Chosen:** `tools/sim` is a library crate in the root workspace; each scenario is a `#[test]`, so CI's `cargo test` runs them (§4.3) with no extra CI step or binary.
- **Options:** a binary with a scenario list and exit codes; a TOML scenario format. Both add machinery with one user.

### S2. Stand-ins until P1.5–P1.7 and the hydraulics model exist
- **Chosen (`tools/sim/src/standin.rs`):** on/off thermostat at 93 °C on the boiler TC; brew band ±1 °C on the boiler TC (not the puck, D-035); 1000 W heater (not measured; below the 1350 W nameplate, which includes the pump); 2000 rpm and 9 bar during a shot; 2 mL/s shot flow; pump never stalls.
- **Consequence:** scenarios check state flow and the safety chain only. The P1 go/no-go targets (overshoot ≤ 1 °C, puck ±0.5 °C, pressure tracking) are **not** checked yet; each joins when its controller replaces its stand-in.
- **Placeholder boiler parameters** (`PLACEHOLDER_BOILER`): same test values as the model tests, labelled not-the-machine. See M2: the owner decides whether a provisional estimated set is acceptable before P3.2.

### S3. What the two scenarios assert today
- **Cold warm-up:** heater off until SelfTest passes (invariant 3), heating happens, Ready within 60–300 s on the placeholder set (99.9 s observed), no fault, no pumping, solenoid released.
- **Single shot:** rocker on → Brewing, pump and solenoid on, the boiler cools; rocker off → pump 0 in the same step, solenoid released exactly L-20 later, Ready, no fault.

---

## Gap analysis: §3.6 vs the supervisor (P1.3) vs the state machine (P1.4)

Analysis only (2026-12-14); nothing below is changed in code or the roadmap. Ordered by how much each matters.

### G1. Hot water into a closed steam knob ends in an F06 latch (high)
§3.6 HotWater: "Knob must be open; pressure rise → stop". The state machine grants flow with the solenoid released, so the pump feeds a boiler sealed by the closed knob. Nothing stops it below L-02, so the pressure climbs to 10.8 bar and F06 latches: safe, but a fault for an ordinary mistake. P1.6 must stop the pump at a non-latching threshold well below L-02 (value to decide; not a limit today). **Owner decision:** the threshold, and whether it lives in the controller (demand) or as a state machine exit (HotWater → Ready). Ties to V-10 (stock hot-water behaviour) and V-24 (sealed-boiler pressure).

### G2. Steam water injection has no flow permit (high, blocks P1.8)
§3.6 says SteamHeat / Steaming pump "injection only", but the state machine grants no flow there (Q11), so the supervisor will stop any injection. P1.8 must add flow to those states' permit, and the supervisor then bounds it only by L-01, L-24 and L-02. L-16 (80 mL budget) and L-17 (hydraulic lock) live in the steam controller, not the supervisor. **Question:** should L-16 also be enforced in the supervisor (like L-06 after D-083), so a steam-controller bug can't overfill the boiler?

### G3. `reported` means "present now" in the supervisor, "happened this step" from the self-test (medium)
The supervisor's `Inputs::reported` is documented as conditions present now; clearing needs none present. The self-test reports F09/F04 for one step only, so they are never "present" afterwards and clear on the rocker sequence alone. That's intended (SelfTest re-checks after the clear), but it's a second meaning for one field. When the P1.9 L-11 detector lands it will report F04 as a present condition; the self-test's one-step F04 and the detector's continuous F04 must agree. **Proposal:** document both meanings on the field, or give the self-test its own one-shot field.

### G4. Pressure validity is judged in two places (medium)
The supervisor decides validity from `Readings::pressure` (None or non-finite). The state machine's self-test takes a separate `pressure_valid: bool` from the runner. If the runner derives the bool differently (for example, forgets NaN), the two disagree. **Proposal:** the runner sets `pressure_valid` from the same rule (a shared helper in `control::safety`), or the state machine reads `Option<Bar>` and applies the supervisor's rule.

### G5. The state machine learns of a fault one step late (low, by design)
It enters Fault the step after the supervisor latches; outputs are cut in the latching step by the gate, and the LEDs use `shown_fault` directly. Only telemetry shows the old state for one step (10 ms). Recorded so nobody "fixes" it by having the state machine gate outputs.

### G6. Fill check and the L-15 timer (low, P1.12)
D-085 puts a fill check before every shot. If it runs inside Brewing, L-15 counts it; if before, the shot start (and `ShotStarted`) moves. **Owner decision at P1.12:** L-15 measured from the rocker edge or from the end of the fill check.

### G7. Fault never times out to Standby (low)
L-19 doesn't apply in Fault: a latched fault blinks until the owner acts or switches off. Heater, pump and solenoid are already off, so it's safe; only the LEDs and the electronics stay on. **Owner decision:** is that the wanted behaviour for a fault while away (P7 notifications cover F04)?

### G8. Self-test pressure check is "valid", not "plausible" (low)
SelfTest fails only on an invalid pressure reading. A sensor stuck at a valid-looking value (for example 3 bar on a cold, vented boiler) passes. A cold boiler can hold pressure (check valve, V-24), so "near 0 bar" can't be required without the P3.2 baseline. **Revisit after P3.2.**

### G9. Cooldown flush and brewing share the L-20 sequence but not a pressure ceiling (low)
A flush grants flow and solenoid like a shot; the pressure limit comes from whatever demand the controllers send. With no portafilter the pressure stays near 0; with a blind basket it's a shot without L-15. **Question:** should a flush have its own timeout (L-15 or shorter)?

---

## Fresh-eyes findings (2026-12-14, second session)

Read as a safety reviewer, a new contributor and a skeptic. Ordered by impact. **Fixed** items were low-risk and changed no behaviour; the rest need the owner.

### FE1. Stored heat after the heater cuts looks like a stuck SSR (critical, owner)
The boiler keeps warming after the SSR opens: the element's stored heat plus the TC's lag. On the placeholder model the boiler TC rose **4.7–5.4 °C within 20 s** of cutting 1000 W after 10–60 s of heating: more than double L-11's (stuck SSR) 2 °C in 20 s. Two consequences:
- **SelfTest (D-086, state machine refinements):** a reset or brown-out during warm-up, or a quick fault clear after a heating fault, goes straight into SelfTest with a hot element, so it would raise a **false F04** ("switch the machine off").
- **P1.9 (estimators / detectors):** the L-11 detector sees the same rise every time the temperature controller turns the heater off near the setpoint, so it would false-alarm on ordinary warm-ups.

The real size depends on the P3 fit, but the mechanism is physical, not a model artefact. **Proposal:** judge L-11 against the boiler model's predicted coast-down (as L-09, TC implausible, already does for heating), or start its window only after a settle time since the last heater-on. SelfTest skips the rise check, or extends its window, when the boiler starts above room temperature. **Trade-off:** a model-based check is only as good as the fit; a settle time delays detecting a real stuck SSR by that much. L-11 is *(tune P2)*: changing it needs a §0.2 change, so this is queued.

### FE2. A panic doesn't reset the Blackpill until the watchdog exists (high, P2.3)
D-081 (integer overflow is never silent) says an overflow "panics, and a panic resets the Blackpill to the safe state". `firmware/machine` uses `panic-probe`, which executes `UDF` → HardFault; with no debugger attached the default handler **spins forever with every GPIO in its last state**. A heater SSR that was on stays on until something resets the chip, and the IWDG (L-18, watchdog) isn't started in the skeleton yet. Invariant 4 (reset leaves everything off) therefore depends on two P2.3 items that aren't written down: start the IWDG before any output is enabled, and in release builds use a panic handler that resets (`panic-reset`) or drives the outputs low first. **Proposal:** add both to P2.3's task text and a P2 bench test ("force a panic with the heater on; the SSR output drops within L-18"). **Trade-off:** `panic-reset` loses the defmt panic message on the bench; keep `panic-probe` in dev builds only.

### FE3. The runner can hand the supervisor any permit (high, P2.3)
D-007 (Blackpill is the sole control and safety authority) is enforced for `Command` (only the supervisor builds one). But `Permit` has public fields, so a runner bug, or future code, can pass `Permit { heat: true, .. }` regardless of the state. Invariants 1–2 ("the state allows heat / flow") are then only as good as the wiring in `firmware/machine`. **Proposal:** one `control::Machine::step(now, inputs) -> Command` that owns the state machine and the supervisor and wires them in the one correct order (state machine, then supervisor, `faulted` from the supervisor); `Permit` built only by `State::permit` (`pub(crate)` fields plus a test constructor). **Trade-off:** one more type; the supervisor's tests need a crate-internal way to build permits.

### FE4. Nothing checked the limit constants against §5.2 (fixed)
Hard rule 1 says every limit constant matches §5.2 exactly, but only review enforced it. **Fixed:** `tools/check_limits.py` in CI fails on any L-## constant whose value isn't in its §5.2 row (it caught a deliberately drifted 10.9 bar for L-02 in testing).

### FE5. Green sim scenarios could be read as "go/no-go passed" (medium)
P1's go/no-go is "in simulation". The two scenarios pass on stand-in controllers and placeholder boiler values, and test only state flow and the safety chain. A reader who sees green CI could think warm-up overshoot or puck stability was proven. **Proposal:** keep the stand-ins in `standin.rs` (done); when the first real controller lands, name go/no-go scenarios `go_no_go_*` so the CI output says which targets are actually checked.

### FE6. Rocker bounce turns into a shot and a fault-clear (medium, P2.2)
The state machine and the supervisor treat the rockers as clean levels. A bouncing contact gives off → on → off → on edges: a shot that starts and ends in one bounce, a fault-clear sequence armed by a bounce, a Standby wake. P2.2 puts the debouncer in `crates/control`; the state machine should never see a raw pin. **Proposal:** a debouncer type whose output is the only way to build the rocker inputs, plus a test that a 5 ms bounce burst produces one edge. Bounce time from P2.4.

### FE7. `reported` has two meanings; pressure validity is judged twice (medium)
Repeats G3/G4 from the gap analysis, because they're the kind of thing a new contributor gets wrong: `safety::Inputs::reported` is "present now" for detectors and "happened this step" for the self-test, and `state::Inputs::pressure_valid` duplicates the supervisor's rule for `Option<Bar>`.

### FE8. Four empty driver crates (low, skeptic)
`crates/drivers/{ads1015,fg304,max6675,xdb401}` are one-line crates (now with a header saying so). They build and test nothing. **Proposal:** keep them (§3.7 lists them as P2.2 stubs, and the workspace layout is settled), or remove them until P2.2 creates them with content. **Trade-off:** none either way; it's tidiness.

### FE9. Test helpers duplicated across three crates (low)
`at()`, `PERIOD_MS` and the boiler test parameters appear in the supervisor tests, the state machine tests, the model tests and `tools/sim`. Each copy is small, and sharing would need a test-support crate (a layer with no second use). **Proposal:** leave as is; revisit if a fourth copy appears.

### FE10. Eleven fault codes on a blink count (low, D-076 three red status LEDs)
D-076 chose a blink count because "ten faults fit a count"; there are now eleven (F11, pressure sensor fault, added by D-083). Eleven blinks at 600 ms is 6.6 s plus the pause: countable, but miscounts between 10 and 11 are easy, and F10 and F11 have very different fixes. **Owner decision:** accept it, or give F10/F11 a distinct pattern.

### FE11. The roadmap's Current status is hard to read (low, usability)
"Next action" is one run-on bullet of 200+ words mixing owner and Claude items, done and to-do. **Proposal:** split it into three short lists: owner, Claude, done this session.

### FE12. Firmware clocks still on defaults (low, P2)
`firmware/machine` calls `embassy_stm32::init(Default::default())`, which runs from the internal RC oscillator. D-079 (link UART configuration) needs both ends on crystal clocks for 1 Mbaud, and the 25 MHz HSE is confirmed (V-20). Already in the clock plan in `parts.md`; noting it because the skeleton gives no hint of it.

### Extra clippy lints worth adopting (proposed, not enabled)
- `clippy::float_cmp`: flags `==` on floats; the tests compare exact binary values on purpose, so allow it in tests only.
- `clippy::cast_possible_truncation`, `clippy::cast_sign_loss`, `clippy::cast_lossless`: every `as` must be justified; fits D-081 (integer overflow is never silent).
- `clippy::arithmetic_side_effects` in `crates/control` only: forces `checked_`/`saturating_` on integers, as D-081 asks. Noisy on `f32`; try it on one module first.
- `clippy::indexing_slicing` in `crates/control` and `crates/proto`: a panic on an index is a reset on the machine.
- `clippy::missing_panics_doc`, `clippy::missing_errors_doc`: pair with `missing_docs` (now on).
- `clippy::doc_markdown`: catches unbackticked identifiers in docs.
- `clippy::match_same_arms`, `clippy::redundant_else`, `clippy::needless_pass_by_value`: readability.
- `unused_qualifications`, `unreachable_pub` (rustc lints): tidier APIs.

## P1.5 temperature controller (started 2026-12-14)

### T1. Conditional-integration anti-windup
- **Chosen:** the integral is not updated in a step where the output is saturated and the error pushes it further out.
- **Options:** back-calculation (bleeds the integral at a tracking rate: one more gain to tune); clamping the integral alone to 0–1 (still winds up to 1 during warm-up and overshoots).
- **Trade-off:** a step that would cross into saturation is rejected whole, so the integral can sit a little below the edge. Harmless at 10 ms steps.

### T2. Derivative on the measurement, unfiltered
- **Chosen:** D acts on the boiler reading, not the error, so a setpoint change gives no kick. No filter yet: the MAX6675's 0.25 °C steps will make the D term jumpy at a 10 ms step.
- **Needs:** a derivative filter time constant, or a slower PID rate (for example one update per 1 s SSR window). Decide with the P3 noise data; queued, not guessed.

### T3. Duty taken once per 1 s window
- **Chosen:** the time-proportional output takes the duty at each window's start and puts all on-time at the start of the window.
- **Options:** spread the half-cycles evenly over the window (smoother current draw, same heat); take the duty every step (reacts faster, but changes the on-time mid-window).

### T4. Feed-forward from estimated flow, whenever water flows
- **Chosen:** flow × c_water × (target − inlet) ÷ heater power, active whenever `flow` > 0 (shots, flushes, hot water).
- **Spec says** "at shot start, scaled by flow" (D-036, heater feed-forward at shot start). Continuous feed-forward from the flow estimate covers the start and keeps covering the load. **Owner:** OK, or limit it to the first seconds of a shot?

### T5. Still open for P1.5
- The brew band behind `BrewTemp` (InBand / Below / Above) for Ready and L-22 (brew lockout after steam) is not in the spec: its width is a decision (the sim stand-in uses ±1 °C).
- The time-proportional output isn't wired into the sim yet; the sim still uses the on/off stand-in.
- No gains until the model is fitted (P3.4), so no closed-loop overshoot test yet.

## Test review (2026-12-14)

Spot-checked supervisor, state machine, model and sim tests against their names. They prove what they claim, with two notes:
- **TR1.** `every_fault_latches_and_cuts_outputs_in_the_same_step` feeds each fault through `reported`, so it proves the latch and gate for every code, not the supervisor's own detection of each (those have their own tests). A clearer name would be `every_reported_fault_latches_…`. Not renamed: test names are the spec and the owner may prefer the short form.
- **TR2.** Several supervisor test names carry values (`…after_200_ms_above_10_8_bar`, `…below_300_rpm`, `…for_3_s`). The assertions use literals too, so a §5.2 change fails the test (good: the test is the spec), but the name then needs a manual edit. **Proposal:** keep as is; `check_limits.py` now catches constant drift, and the failing test points at the name.
