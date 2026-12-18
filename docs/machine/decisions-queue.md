# Project review (decisions queue)

**Round 2, 2026-12-17.** This merges your round 1 notes, the old queue, the morning review and the system review (the `docs/proposals/` folder). Each topic appears once. Temporary: when nothing is left, the results move to `ROADMAP.md` and this file is retired.

## How to use this

1. Read from top to bottom. Safety comes first, future ideas last.
2. Each item has a number. **Decide** means I need an answer. **Explained** means you asked a question; write something only if the answer isn't clear.
3. Open the **Code** link when an item has one, then write after **Note:**. A blank note means "go with your pick".
4. Next round, I apply or answer your notes and delete what's settled, so this gets shorter.

Codes in brackets, such as [Q7], are the old names. The index at the end maps them to the new numbers.

**If you only have 10 minutes:** 1, 2, 11 and 12.

---

## Part 1. Safety: supervisor and limits

Read first: [the gate](../../crates/control/src/safety/mod.rs#L344), where every output is allowed or refused, then [the limits](../../crates/control/src/limits.rs). The supervisor's logic didn't change on 2026-12-14; only its comments did.

### 1. Bug: a shot can start while the boiler is at steam temperature **Decide**
*New. My earlier review missed this and told you to keep Q2 as it was. Your Q7 question found it.*

**Path:** steam on → brew on (hot water) → steam off → Ready → brew off and on → **shot starts**. I ran this and confirmed it. HotWater goes straight to Ready, and Ready never checks temperature. The roadmap's brew lockout after steam (L-22) isn't in the code.
- **Fix, two parts:**
  1. HotWater → **Cooldown** when steam goes off. Cooldown already sends the machine to Ready, to Heating, or keeps waiting.
  2. Ready starts a shot only if the temperature is right, and returns to Heating or Cooldown if it drifts out.
- **Cost:** small: a few lines, plus tests. It changes your Q2 choice ("steam off → Ready").
- **Is Cooldown redundant, then?** No. Ready should mean "brew now". Cooldown means "too hot, wait or flush".
- **My pick:** do both, before any other code.
- **Code:** [HotWater exits](../../crates/control/src/state/mod.rs#L456), [Ready starts a shot](../../crates/control/src/state/mod.rs#L426)

**Note:**

### 2. Telling a stuck heater switch from leftover heat [FE1, Q4] **Decide**
*I changed my recommendation.* L-11 says: heater off, but the boiler rises more than 2 °C in 20 s = stuck SSR. A hot element keeps warming the boiler after switch-off, so a healthy machine can trip it.

I ran the placeholder model at 1325 W, your measured heater power (V-01: 10.87 Ω at 120 V):

| After switch-off | Rise in 20 s | Reaches 165 °C (F01) |
|---|---|---|
| Healthy, leftover heat only | peaks at 6 °C after 11 s | never |
| Stuck at half power | 13–15 °C | 61 s from steam temperature |
| Fully stuck | 23–24 °C | 61 s from brew, 27 s from steam |

| Option | For | Against |
|---|---|---|
| **A. Raise the threshold to about 10 °C in 20 s** | One number changes. Catches a fully stuck SSR in about 8–9 s | Misses a weak leak, which F01 still catches |
| B. Wait 30 s, then start checking (my old pick) | Keeps 2 °C | Too slow: from steam temperature, F01 fires first |
| C. Compare with the model's prediction | Most sensitive | Puts a fitted model in the safety path |

- **My pick:** A, with the number set from the real logs (P3.2). The coast-down data is also useful for tuning overshoot.
- **The 20 s self-test:** drop it. The same check will run all the time in every state (P1.9), so a separate one at boot adds 20 s and no protection. Your other choices were to keep the full 20 s (simple, slow boot, and false-alarms after a warm restart) or use a shorter window (faster, but harder to tell apart from leftover heat).
- **Condition:** P1.9 must be finished before the machine heats for real (P5).
- **Code:** [self_test](../../crates/control/src/state/mod.rs#L556), [L-11 constants](../../crates/control/src/limits.rs#L27)

**Note:**

### 3. Will the limits get in the way while building? **Explained**
**L-09 won't, but L-10 will.** L-09 (implausible thermocouple) only acts after 30 s of real heating. L-10 (thermocouple open) trips at once if the thermocouple is missing. Any fault stops the pump too, so you couldn't even test the pump.
- **Don't switch limits off.** The roadmap says they hold in every build. Connect the thermocouple and pressure sensor first; at room temperature, both give valid readings.
- **Do test them one at a time.** Suggested order, with the heater disconnected until step 7:
  1. Reset and watchdog: all outputs go off
  2. Thermocouple unplugged (F03)
  3. Pressure sensor unplugged (F11)
  4. Pump speed cap (L-24), then pump stall (F08)
  5. Over-pressure (F06), then the relief valve
  6. Dry tank (F07)
  7. Over-temperature, using a test build with a lowered threshold (F01)
  8. Stuck SSR (F04), implausible thermocouple (F02), heater not heating (F05)
- **My pick:** put this order into P5.12, which already lists most of these tests.

**Note:**

### 4. Testing the brass relief valve **Explained**
**You're right: it sees boiler pressure.** It sits on the boiler side of the check valve (D-017). The test you want is already planned as P2.8: cold boiler, steam knob closed, slow ramp, log the opening pressure. It passes at 11.0 ± 0.3 bar.

| Part | Pressure | Source |
|---|---|---|
| Relief valve opens | 11.0 ± 0.3 bar | L-03 |
| Test stops at | 11.6 bar | L-23 |
| Pump maximum | 12 bar | L-04, manufacturer |
| Boiler maximum | **unknown** | Not in our files; a web search found none. Sources put the stock valve at roughly 12–14 bar |

- **Pressure never goes above 12 bar, tests included** (your decision, now D-087). In the machine, the test stops at 11.6 bar. One bench test without the boiler (V-21) checks the valve at full flow; it stops at 11.7 bar on the gauge, which leaves room for the gauge's ±0.3 bar error.
- **The stock machine is exempt** while you log it (your decision). Our pressure sensor only reads up to 12 bar, so fit the 0–14 bar reference gauge beside it to catch a higher peak.
- **My pick:** keep P2.8 and add a check in §9: find the boiler's rating on the data plate or from Gaggia. The 6-month reminder is already planned for v1.1.

**Note:**

### 5. What happens when the firmware crashes [FE2] **Decide**
Today a crash ("panic") stops the program with every output **left as it was**. If the heater was on, it stays on. Nothing is wired yet, so this is a gap to close in P2.3.
- **Fix:** start the watchdog (L-18) before any output is enabled. After a crash the chip resets within about 250 ms, and pull-down resistors hold the outputs off. Release builds also reset immediately on a panic.
- **Benefit:** a crash can't leave the heater on. This is worth it.
- **Downsides:** you lose the crash message unless the debugger is attached, and code that blocks for 250 ms causes a reset. There's no endless reset loop, because a watchdog reset latches F10 at boot (D-083). I'd make panic resets do the same.
- **My pick:** yes, plus a bench test that forces a crash with the heater output on.
- **Code:** [firmware main](../../firmware/machine/src/main.rs)

**Note:**

### 6. One function that runs the state machine and the supervisor [FE3, G3, G4, FE7] **Decide**
The state machine says what's allowed (the "permit"). The supervisor enforces it. Today the caller connects them by hand, so a wiring mistake could pass a wrong permit.
- **Fix:** one `Machine::step` that always connects them correctly. Outside code could no longer build a permit.
- **It also removes both duplicates you objected to:**
  - *Pressure validity* is currently judged in two places. It would be judged once.
  - *`reported`* has two meanings: "this fault is present now" (detectors) and "this just happened" (self-test). Each would get its own field.
- **Downsides:** one more file and some test edits. Nothing at run time.
- **My pick:** yes, now, before the firmware copies the wiring.
- **Code:** [Permit](../../crates/control/src/safety/mod.rs#L58), [hand wiring in the sim](../../tools/sim/src/lib.rs#L111)

**Note:**

### 7. The state machine sees a fault 10 ms late [G5] **Explained**
When a fault appears, the supervisor cuts the outputs in that same step. The state name changes to Fault on the next step, 10 ms later. Only the displayed name is late. I'd add a comment so nobody "fixes" it.

**Note:**

### 8. The limits checker has a hole **Decide**
[check_limits.py](../../tools/check_limits.py#L56) compares the code's limits with the roadmap, but it silently skips any line it can't read. It also accepts any number found in that limit's row.
- **My pick:** make it fail on a line it can't read.
- Your blank-line edit from 2026-12-17 is still there, uncommitted. I left it alone.

**Note:**

### 9. Which faults get a blink code? [FE10, Q12] **Decide later**
You want only the important ones at the machine, and to trim near the end.
- **Blink at the machine:** F04 stuck SSR (fast blink: switch off now), F01 over-temperature, F07 out of water.
- **One shared "check phone or Mac" pattern:** F02, F03, F05, F06, F08, F09, F10, F11.
- **Order:** keep the numbers as they are. With three codes left, ordering by importance stops mattering.
- **My pick:** keep all 11 codes until the phone page works, because until then the blinks are the only display away from the Mac.

**Note:**

---

## Part 2. States and rockers

Read first: [all transitions](../../crates/control/src/state/mod.rs#L388), one `match` with one arm per state. The decision is D-086.

### 10. Boot into Standby? **Decide**
Today, power on always means self-test, then heating.

| | Power on → heat (today) | Power on → Standby |
|---|---|---|
| For | Like the stock machine; no extra step | After a power cut, it won't start heating by itself |
| Against | After a power cut with the rocker left on, it heats unattended until auto-off (45 min) | Needs a rocker flick or the phone to start |

- **My pick:** a setting, with "heat" as the default. Choose Standby if you ever control power from outside, such as with a smart plug.

**Note:**

### 11. What the rockers do in awkward moments [Q9, I3] **Explained**

| You do | What happens |
|---|---|
| Brew on, steam on, brew off | The shot runs until brew goes off, then 2 s hold, then steam heating |
| Brew on, brew off, steam on | The shot ends, 2 s hold, then steam heating |
| Steam on during a shot | Ignored until the shot ends. Nothing breaks |
| Brew on while heating | Ignored, so no cold shot. It needs a new off → on once Ready |
| Phone request and rocker in the same 10 ms | Order: fault, then phone request, then rocker. A rocker turned on in that exact step may need flicking again; it can't start anything unsafe |

- **To give up on a shot for steam:** brew off, steam on. That works today.
- **Q3 (brew starts only on off → on):** it doesn't conflict with anything in the code or the roadmap.
- I ran the first two rows to confirm them.

**Note:**

### 12. Descaling and backflushing [Q9] **Decide**
You're right that descaling needs a cooler boiler, so this shouldn't be brewing during warm-up.
- **My pick:** keep brew ignored while heating, and add separate service routines with their own temperature. You choose one on the phone or Mac and **start it with the brew rocker**. Starting water flow from the phone would conflict with "no remote brewing" (D-044).
- Both are already future items: backflush in v1.1, descale in v2.

**Note:**

### 13. A shot has two parts: running and ending [Q5, L-20] **Explained**
- **Running:** pump and solenoid on. Pre-infusion and pressure stages happen here, but they belong to the *profile*, not the state machine. New profiles then never touch the state machine.
- **Ending:** pump off, solenoid held open 2 s, then released.
- **Why 2 s?** The pump's manual says to operate solenoid valves only after the pump has stopped. The delay lets it spin down.
- **Cost:** some coffee still drips during those 2 s, so stop-at-weight must allow for it. P5 tunes the delay and may shorten it.

**Note:**

### 14. Auto-off, and how to test it [Q10] **Explained**
Four different things can stop the machine:

| | Trigger | Result |
|---|---|---|
| Auto-off (L-19) | 45 min without touching a rocker or changing state | Standby |
| Standby request | Phone | Standby at once, except mid-shot, during hot water, a flush or self-test |
| Shot timeout (L-15) | Shot longer than 120 s | Shot ends; stays on |
| Fault | Something is wrong | Outputs off until you clear it |

- **Already tested:** auto-off from every state where it applies, in simulated time ([tests](../../crates/control/src/state/tests.rs#L580)).
- **My pick:** add two checks on the real machine to P5: one full 45 min wait and one phone or console request.

**Note:**

### 15. Cooldown and flush [I2, G9, Q8] **Decide**
**A flush** is running water through the group with no coffee. In Cooldown, the brew rocker does this to cool the boiler faster.
- **How long does cooldown take?** Not measured. From the placeholder model: very roughly 4–10 min on its own, or under a minute with a flush of about 100–150 mL. P6 measures it.
- **Standby during a flush is refused [I2]:** water is moving, so the pump must stop before the solenoid closes.
- **Gap:** neither a flush nor hot water has a time limit. Left on, the pump runs until the tank is empty.
- **My pick:** apply the 120 s limit (L-15) to both.

**Note:**

### 16. Warning when going from steam back to brewing **Decide**
With item 1 fixed, the machine blocks brewing until it's cool enough (L-22).
- **For:** no scalding or burnt shots. **Against:** you wait, or flush.
- **My pick:** block, with no override. The brew light stays off and the phone shows "cooling".

**Note:**

### 17. When is the steam light on? [Q6, Q12] **Decide**
You want it lit only when steam is truly ready.
- **Pressure or temperature?** Use **both**. With steam in the boiler, the two move together. But a boiler completely full of water can show high pressure with no steam, so pressure alone can mislead.
- **Hysteresis** means separate on and off points, so the light doesn't flicker. Example: on within 0.1 bar of target, off when 0.3 bar below.
- **During hot water** the light follows the same rule, as on the stock machine, where it shows steam temperature.
- **My pick:** the light follows this band; the Steaming *state* still lasts until the rocker goes off. Steam is pressure-controlled, with full heat below target (P1.8).
- **Code:** [LED rules](../../crates/control/src/state/leds.rs#L63)

**Note:**

### 18. Self-test and the first temperature reading [I5] **Explained**
- **Today:** wait for a first valid reading, then watch it for 20 s.
- **Your idea:** trust the reading until something shows it's wrong.

Yours works, and it's where item 2 leads: check once that the value is sensible (0–165 °C), then let the always-on checks catch later problems (L-09, L-10, L-11). The weakness is a thermocouple that reads slightly low. Neither approach catches that; only the 170 °C cutout does (D-060).

**Note:**

---

## Part 3. Steam and hot water

### 19. Hot water with the knob closed [G1, Q11, system review 4] **Decide**
**Keep this mode; I withdraw the idea of dropping it.** It's how you get hot water from the wand, and the stock machine has it too (D-039). On the stock machine, hot water comes only from the wand: the steam switch cuts the solenoid. Through the group you get brew-temperature water by running a shot with no coffee.

**Problem:** with the knob closed, the pump fills a sealed boiler until over-pressure (F06) trips.

| Option | Effect |
|---|---|
| **A. Pump slows to hold a low pressure** | Forgiving: open the knob and water flows |
| B. Leave hot-water mode at that pressure | Clear, but you must start again |
| C. Let it fault | Safe but annoying |

- **My pick:** A, plus the time limit from item 15. We set the pressure after watching the stock machine (V-10).
- **Is it faster or hotter?** The first cup is, because the boiler is already hot. After that the heater limits it: 1.32 kW can heat about 4 mL/s from 20 to 93 °C.
- **Still undefined:** the target temperature in hot-water mode. I suggest a setting, decided in P6.

**Note:**

### 20. Adding water while steaming [G2, Q11, L-16] **Decide**
**Why add water?** Steam leaves the boiler as you froth, so the water level falls. Small injections replace it.

**Why the 80 mL limit (L-16)?** The controller adds water when the pressure falls. If it misreads that, it could keep filling, and an overfull boiler spits water instead of steam. 80 mL is a starting guess to tune in P6.
- **My pick, since you don't want it overfilled:** enforce the limit twice, in the steam controller and in the supervisor. Reaching it stops the injection but isn't a fault.
- **Cost:** the supervisor needs the pumped volume as a new input.

**Note:**

### 21. Telling steam pressure from trapped water [L-17] **Explained**
Steam pressure depends only on temperature: about 2.0 bar at 134 °C and 4.4 bar at 155 °C, our maximum. If the pressure is well above that, it isn't steam. It's a completely full boiler whose water has expanded with nowhere to go.
- **The rule:** pressure more than 1 bar above the steam value **and** over 6 bar → stop heating and show "purge wand". Opening the knob releases it.
- **Why 6 bar?** It's clearly above the 4.4 bar that steam can reach. The roadmap doesn't record how 1 and 6 bar were chosen; this is my reading. I'd write it into `control-design.md`.

**Note:**

### 22. Part-filled boiler for a faster start [G6] **Decide**
I checked the numbers, and the gain is small:
- 100 mL less water saves about **23 s** of warm-up to brew temperature.
- 40 mL less saves about **5 s** going from brew to steam temperature.

Against that, a shot needs a full boiler, and too little water risks overheating the element. Warming up the metal group is probably the larger delay; P3.7 measures it.
- **My pick:** always brew full, for any number of drinks. List "best fill for steaming" as a P6 experiment.
- **Shot timer:** count the 120 s limit from the rocker, including the fill check. It's simple, and it also limits a fill that goes wrong.

**Note:**

### 23. Modes: guest, advanced, stock [G1] **Decide**
- **My pick:** one state machine, and modes are only **sets of settings** (temperature, profile, what the phone shows). Nothing in the safety code knows which mode is active. That makes new modes cheap and can't add new safety bugs.
- Names, and different defaults per phone, can wait until P7.

**Note:**

---

## Part 4. Temperature control

Read first: [the controller](../../crates/control/src/temperature/mod.rs#L116). It's unfinished: no tuning values yet, and it isn't connected to the sim.

**Background.** A PID sets heater power from three parts. **P** is how far off we are now. **I** is how long we've been off. **D** is how fast it's changing.

### 24. Stopping overshoot after warm-up [T1] **Explained**
During warm-up the heater is at 100 % for minutes, so "I" would keep growing. At the target, that stored-up value would keep heating and overshoot. This is called *windup*. Our fix stops "I" from growing while the heater is already at its limit. It needs no extra tuning number. Keep.

**Note:**

### 25. How often the controller runs [T2, T3] **Decide**
"D/" was unclear: I meant the **D** part above.
- **T3:** the heater is switched in 1-second windows. 30 % power means on for 0.3 s, then off for 0.7 s. The power is chosen once, at the start of each window.
- **T2, the problem:** the controller runs every 10 ms, but a new temperature arrives only about every 200 ms, in 0.25 °C steps. D sees nothing, nothing, then a sudden jump.
- **My pick:** run the controller once per 1-second window. This smooths D and loses nothing, since power changes only once per second.

**Note:**

### 26. Heating ahead of the cold water [T4] **Decide**
When water flows, cold water enters the boiler. *Feed-forward* adds the heat that water needs straight away, instead of waiting for the temperature to fall. The roadmap says "at shot start"; the code does it whenever water flows.
- **My pick:** whenever water flows. The load lasts the whole shot, and hot water and flushes need it too.

**Note:**

### 27. How close counts as Ready? [T5] **Decide**
Ready needs a width around the target. Too narrow and the light flickers; too wide and the first shot varies.
- **My pick:** ±1 °C at the puck, adjusted after the logs. The sensor itself moves in 0.25 °C steps.

**Note:**

### 28. A bad flow reading can produce an invalid power value **Decide**
If flow is "not a number" (NaN), the controller returns NaN too. I confirmed this. The next step turns it into "heater off", so it's safe today, but only by luck.
- **My pick:** return 0 explicitly, and add a test.

**Note:**

---

## Part 5. Boiler model and simulator

Read first: [the model](../../crates/model/src/boiler.rs#L136), then [the two scenarios](../../tools/sim/src/scenarios.rs#L24).

### 29. What the model is [M1] **Explained**
Three lumps of heat connected in a chain: **heating element → boiler (metal and water) → group**. Each has a temperature, and heat flows from hot to cold. Two simulated thermocouples lag behind the real temperatures, as real ones do. The element is separate because its leftover heat causes the overshoot in item 2.

**Note:**

### 30. When does the sim get real values? [M2] **Nothing to decide now**
Yes, real values are coming. P3.2 logs the machine, P3.4 fits the model, and the values go into `crates/model`, with the reasoning in `control-design.md`. Deciding earlier wouldn't improve the organization.
- **One exception:** heater power. The sim assumes 1000 W, but your resistance measurement gives about 1325 W. I'd use that now.
- Until then, sim results show that the logic works, not how your machine performs.

**Note:**

### 31. Why the model uses f64 [M3] **Explained**
- **The stall:** an f32 holds about 7 digits. Near the end of warm-up, each 10 ms step added about 0.000001 °C, too small to change a number like 38.18. The sum stopped moving 0.2 °C short.
- **Cost on the Blackpill:** it has no f64 hardware, so it's done in software. My estimate is tens of microseconds per 10 ms step, under 1 % of the time; not measured.
- **Safety effect:** none. The model runs only in the simulator and never ships in the real machine build.

**Note:**

### 32. "More trait impls for one user" [M4] **Explained**
I could have taught the compiler that watts × seconds = joules. Each such rule is extra code (a "trait impl"), and only the model would use it. Not worth it yet.

**Note:**

### 33. Naming the sim tests that prove performance [FE5] **Decide**
Two sim tests pass today, but they use fake controllers. Someone could read "green" as "temperature control works".
- **My pick:** tests that check a real roadmap target start with `go_no_go_`. It's only a naming habit, with no added complexity.

**Note:**

---

## Part 6. Inputs, tests and tools

### 34. Rocker debouncing [FE6] **Decide**
A switch's contacts bounce for a few milliseconds, so one press can look like several. Without debouncing, that could start and stop a shot.
- **It doesn't block.** Each step it asks "has this been stable long enough?" and moves on. It never waits.
- **Cost:** about 20 lines and a few milliseconds of delay you won't feel. **Benefit:** no false presses. Blocking code would stall the safety checks, so there's no reason to use it.
- **My pick:** yes, already planned in P2.2. We set the time after measuring your rockers.

**Note:**

### 35. Crystal clocks [FE12] **Explained**
The chip currently runs from its built-in oscillator, which can drift by up to 4 %. The link between the two chips needs better than about 3.3 %. Your board has an accurate 25 MHz crystal (V-20), and P2.3 will switch to it. Nothing to do now.

**Note:**

### 36. Repeated test helpers [FE9] **Explained**
A few tiny helper functions are copied into several test files. Sharing them would need another crate that everything depends on, which costs more than it saves. Leave them.

**Note:**

### 37. Test names [TR1, TR2] **Decide**
- **My pick:** name the behavior, not the number: `over_pressure_latches_after_its_hold_time`. Keep the real numbers **inside** the test, so changing a limit still makes it fail. Describing behavior is the usual advice; there's no strict standard about numbers.
- Rename when a test is next edited, not all at once.

**Note:**

### 38. Clippy lints **Decide**
Clippy is Rust's code checker. I ran each proposed lint and counted what it flags outside tests:

| Lint | Catches | Flags now | Pick |
|---|---|---|---|
| `cast_possible_truncation`, `cast_sign_loss`, `cast_lossless` | Number conversions that can lose data | 3 | **On** |
| `indexing_slicing` | `list[i]`, which crashes if `i` is too big | 6 | **On** for `control` and `proto` |
| `float_cmp` | `==` on decimals | 0 | **On** |
| `match_same_arms`, `redundant_else`, `needless_pass_by_value` | Cluttered code | 3 | Off: style only |
| `doc_markdown`, `missing_errors_doc`, `missing_panics_doc` | Comment formatting and gaps | 9 | Off: little benefit |
| `unused_qualifications`, `unreachable_pub` | Untidy visibility | 2 | Off for now |
| `arithmetic_side_effects` | Any integer sum that could overflow | 37 | Off: noisy, and overflow already resets the chip (D-081) |

**Note:**

### 39. Other checking tools **Decide**

| Tool | What it does | Pick |
|---|---|---|
| cargo-mutants | Plants bugs to see if the tests notice. It found 2 real test gaps | Run before safety commits |
| cargo-deny | Flags dependencies with known security or license problems | Add to CI |
| cargo-llvm-cov | Shows which lines no test runs | Optional report |
| Kani | Proves a rule for every possible input | Consider in P9 |
| cargo-bloat | Shows what fills the chip's memory | Only if space runs out |

**Note:**

---

## Part 7. Shots, flow and data

### 40. Two chips **Settled, check the scope**
Keep both. Guest roles, NFC stickers and schedules move to v1.1. Your own phone still gets status, profiles, the shot log and wake-up in v1.
- **Debugging from the Mac doesn't need the second chip.** The bench console (P2.6) talks to the Blackpill through the debug probe. Make sure that port stays reachable after installation (D-043).
- **D-044** says: owner, approved devices and guests each get different access, and **nobody can brew remotely**. It has no file because only decisions needing a long explanation get one; the rest are single rows in roadmap §13.

**Note:**

### 41. One module for pumped volume [D-085, L-13, D-034] **Decide**
Merge the **measurement** (how much water was pumped) used by the fill check, dry-run detection and flow estimate. Keep the three **decisions** separate.
- **For:** one calculation, calibrated and tested once. **Against:** a mistake there affects all three, so it needs strong tests.
- **My pick:** yes.

**Note:**

### 42. Judging shots by flow instead of pressure **Decide**
**Pressure-led:** the machine holds a pressure, and the puck decides the flow. **Flow-led:** the machine holds a flow, and the puck decides the pressure.

**The catch is leakage.** The pump leaks back about 1 mL/s per bar, so at 9 bar it leaks about 9 mL/s while the shot gets about 2. Being 10 % wrong about leakage makes the shot's flow wrong by almost half.
- **My pick:** keep pressure as the pass/fail target for v1. Record flow, and revisit after calibration (P4.6).

**Note:**

### 43. Calibrating pump leakage **Decide**
Your needle-valve test is already planned as P4.6: run at several speeds and pressures, and weigh the water.
- **My pick:** add a short repeat in the installed machine at 2–3 points, weighed on a scale. The pump's own leakage shouldn't change, but this catches leaks or mistakes elsewhere and, later, pump wear.

**Note:**

### 44. Shot log: now or at the end? **Decide**
- **Now:** define what a shot record contains, once the profile engine exists (P1.7). The Mac console already saves everything to CSV from P2, so no early shot is lost.
- **Later (P7):** storing shots on the machine and viewing them on the phone.
- Every field you type in (bean, dose, TDS, taste, puck weight) is optional.
- **Can it tune itself?** Partly. Weighed shots can improve the leakage table and stop-at-weight timing. Puck temperature can't, because no sensor sees it during a normal shot. It should **suggest** changes for you to accept, and never touch safety limits.

**Note:**

### 45. Extraction yield **Explained**
It's the share of the coffee that ended up dissolved in your cup. A refractometer measures TDS, the percentage of the drink that is dissolved coffee.

**Example:** 18 g in, 36 g out, TDS 10 %. That's 3.6 g dissolved, and 3.6 ÷ 18 = **20 %**. About 18–22 % is usually considered balanced. Low often tastes sour; high often tastes bitter. Let the sample cool first, because temperature shifts the reading. Optional.

**Note:**

### 46. Profiles **Decide**
- **Default:** long, low pre-infusion → 9 bar. This is already the roadmap's default.
- **Turbo:** only when you choose it, because it needs a coarser grind. I found no good evidence that it needs its own temperature, so start at the same one. The pump can do it: 6 bar at 6 mL/s is within the speed cap.
- **Bean suggestions** (such as allongé for a floral light roast) are offered, never applied automatically. The machine works fully with nothing entered.
- **My pick:** build the engine in P1.7 with the default and flat 9 bar. The rest are data files you add after tasting.

**Note:**

---

## Part 8. Future ideas (no decisions)

These move to the roadmap backlog (§12) so you can re-read them near the end. Cross out any you don't want.

**Learning about coffee**
- Grind log in relative terms: "too coarse" or "too fine", judged from how the shot ran, and tracked as beans age
- Bean record: roast, origin, date, with suggested temperature and profile
- Bag and hopper countdown. Works with several open bags; near empty counts as empty; after long guest use it returns to the general default. It's an estimate (grinder waste isn't seen) and never blocks a shot
- Advice such as "grind finer" or "use less coffee"
- Channeling alarm and live puck resistance
- Comparing shots of the same bean and age, and repeatability scores
- Blind A/B tests, espresso only
- A calibration for each profile, with a grind and dose guide

**Machine**
- Stock mode, the easter egg: follows the stock machine's recorded temperature and pressure curves, within our safety limits (now in the backlog). It needs the P3.2 logs, not a Fourier series: the two temperatures where the thermostat switches on and off already recreate the swing
- Drink presets. The everyday default sits between espresso and cappuccino, with an 18 g double
- Weight-based flow from the scale
- Descaling and backflushing routines (item 12)
- Best boiler fill for steaming (item 22)
- Test the water once

**Rule for all of them:** add-ons only add. Remove any of them and the machine still works, fully calibrated.

**Dropped:** the milk thermometer, since you judge milk by hand.

### Research notes, from the system review

"Studied" means a cited paper. "Practice" means common advice without strong evidence.

| Profile | What it does | Try it with | Basis |
|---|---|---|---|
| Flat 9 bar | Classic and simple | Medium to dark | Practice |
| Long, low pre-infusion → 9 bar (default) | Wets the puck evenly first | Most beans | Practice |
| Declining pressure | Eases off as the puck weakens | Medium, washed | Practice |
| Blooming | Wets, pauses about 30 s, then flows | Light; hard to dial in | Practice |
| Turbo | About 6 bar, coarser, fast | Light | Practice; a 2020 study supports coarser grinds |
| Allongé | Very long, high flow | Light, floral | Practice, weak |

- **Grind:** finer isn't always better. Too fine makes the flow uneven, and the yield drops and varies more. *Studied* [1]
- **Freezing:** colder beans grind finer and more evenly, which is good news for your frozen bulk bags. *Studied* [2]
- **Temperature:** it strongly affects taste in one espresso study [3]. The usual range is 88–96 °C [4]. Lighter roasts are usually brewed hotter, darker ones cooler. *Practice*
- **Bean age:** very fresh beans release gas and often want longer pre-infusion. *Practice*
- **Water:** an older SCA target is about 150 mg/L dissolved solids, 68 mg/L calcium hardness and 40 mg/L alkalinity [5]. Versions disagree, so check the current one before testing yours.

Sources: [1] [Cameron 2020](https://www.osti.gov/pages/servlets/purl/1973594) · [2] [Uman 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4834475) · [3] [PMC7022572](https://pmc.ncbi.nlm.nih.gov/articles/PMC7022572) · [4] [ZHAW](https://zhaw.ch/storage/lsfm/institute-zentren/icbt/analytische-chemie/analytische_technologien/coffee-excellence-center/zhaw-icbt-cec.woc.5driversofextraction.pdf) · [5] [SCA reprint](https://cdn.shopify.com/s/files/1/0561/9102/5336/files/water-standards.pdf) · Profiles: [Decent guide](https://decentespresso.com/profile_guide)

I'll look for newer studies when we build each feature.

**Only in the [original review](../proposals/2026-12-14-system-review.md):** the drink recipes, which you asked to leave out for now, and the full source list.

**Note:**

---

## Part 9. Reference

### Files added on 2026-12-14

| File or folder | What it is |
|---|---|
| [control/src/state/](../../crates/control/src/state/mod.rs) | The state machine, its LED patterns and tests |
| [control/src/temperature/](../../crates/control/src/temperature/mod.rs) | The temperature controller, unfinished |
| [crates/model/](../../crates/model/src/boiler.rs) | The simulated boiler |
| [tools/sim/](../../tools/sim/src/lib.rs) | Runs the control code against the simulated boiler |
| [tools/sim/src/standin.rs](../../tools/sim/src/standin.rs) | Fake controllers; temporary until P1.5–P1.7 |
| [tools/check_limits.py](../../tools/check_limits.py) | Checks the code's limits against the roadmap |
| [docs/decisions/D-086.md](../decisions/D-086.md) | Record of the state machine decision |
| [docs/proposals/](../proposals/2026-12-14-system-review.md) | The system review, merged into this file; temporary |
| This file | Temporary |

### Settled; no need to re-read
- **Agreed by you:** Q1, Q3, Q8, Q12 timing, G7 (a fault never times out), G8 (recheck the pressure self-test after P3.2), FE8 (empty driver crates are fine for now), FE11 (clearer status section), and P1.11.
- **No comment from you, so kept as built:** Q7's Cooldown → Heating step, I1, I4, I6, I7.
- **Decided 2026-12-17, now in the roadmap (1.32.0):** the machine is running; stock mode follows the stock curves; pressure never exceeds 12 bar, except on the unmodified stock machine; the leak is fixed.
- **`gh`:** installed and logged in. CI is green on the latest commit.

### Old code → item

| Old | Item | Old | Item | Old | Item |
|---|---|---|---|---|---|
| Q2, Q7 | 1 | G1 | 19, 23 | FE6 | 34 |
| Q4 | 2 | G2 | 20 | FE9 | 36 |
| Q5 | 13 | G3, G4, FE7 | 6 | FE10 | 9 |
| Q6 | 17 | G5 | 7 | FE12 | 35 |
| Q9 | 11, 12 | G6 | 22 | M1–M4 | 29–32 |
| Q10 | 14 | G9 | 15 | T1 | 24 |
| Q11 | 19, 20 | FE1 | 2 | T2, T3 | 25 |
| Q12 | 9, 17 | FE2 | 5 | T4 | 26 |
| I2 | 15 | FE3 | 6 | T5 | 27 |
| I3 | 11 | FE5 | 33 | TR1, TR2 | 37 |
| I5 | 18 | | | | |
