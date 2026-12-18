# Project review (decisions queue)

**Round 3, 2026-12-18.** Down from 46 items to 11. Temporary: when nothing is left, the results move to `ROADMAP.md` and this file is retired.

## How to use this

1. Read Parts 1–3 in order and write after each **Note:**. A blank note means "go with your pick".
2. **Decide** means I need an answer. **Explained** answers a question you asked.
3. Parts 4–6 are for reference. Skim Part 5 once to check I understood your approvals.

Numbers in brackets, such as [R2: 15], are the round 2 items.

---

## Part 1. How the machine behaves

### 1. The brew rocker always moves water [R2: 1, 11, 12, 15, 16] **Decide**
*This changes my picks. You asked for one temperature-change state, for a manual flush, and for a machine that doesn't fight you. One rule covers all three.*

**The rule:** flick the brew rocker on and water flows. Temperature only decides what kind:

| Brew light | Meaning | Flicking brew on gives |
|---|---|---|
| On | Ready | A **shot**: profile, timer, shot log |
| Not on | Too cold or too hot | A **manual flush**: plain water until you switch off |

**One state replaces Heating and Cooldown.** Your idea works, and it's simpler. I'd call it `Adjusting`.
- **Is it bad for the heater?** No. The state only *allows* heat. The temperature controller decides how much, and gives none when the boiler is too hot. Both old states already used the same controller.
- **Hot water → Adjusting** when steam goes off. This fixes the hot-boiler bug, because only Ready can start a shot. Ready also returns to Adjusting if the temperature drifts out.

**Your worry about water landing in a finished espresso:** a flush never starts by itself. It needs a new off → on flick. A brew rocker left on after a shot does nothing.

**What a flush does:** the pump pushes cold tank water into the boiler, and hot water leaves through the group into the drip tray. After steaming, that cools the boiler faster than waiting. The first water can spit and is scalding.

| For | Against |
|---|---|
| Works like the stock machine, without a phone | Flicking too early wets a loaded puck with plain water, as on the stock machine |
| Cleaning and descaling work as they do today | It isn't a real shot: no profile, nothing logged |
| One state and several transitions fewer | It replaces "brew is ignored while heating", which you approved in round 2 |

- **Time limit:** 120 s for a flush and for hot water (L-15), so a forgotten rocker can't empty the tank. Flick again to continue.
- **L-22 (brew lockout after steam)** still holds: no *shot* starts too hot.
- **If you'd rather defer flushing,** the rocker does nothing until Ready. Everything else here stays the same.
- **My pick:** the rule as written, with no automatic flush.
- **Code:** [today's transitions](../../crates/control/src/state/mod.rs#L388)

**Note:**

- I almost always manually flush some hot water through to preheat my cup before the espresso hits it. Thus pump needs to work normally so I can manually turn the pump on at (almost?) every point. 
- Is ready still actively adjusting temperature? I would want the machine to try to continually maintain a ready state and only show "adjusting" and limit brew control if this maintenance is failing. Or does this ruin the state machine? Discuss. 
- I think I will approve the "adjusting" state as soon as these other questions are answered
- I don't like the idea of automatic flushes at all.

### 2. What the rockers do, using that rule [R2: 11] **Explained**

| You do | What happens |
|---|---|
| Brew on when Ready | Shot starts |
| Brew off during a shot | Pump stops, 2 s hold, solenoid releases |
| Steam on during a shot | Nothing until the shot ends, then it heats for steam |
| Brew on while steaming or heating for steam | Hot water from the wand |
| Steam off during hot water, brew still on | Water stops. A new flick is needed |
| Steam off after steaming | Adjusting: waits to cool, or you flush |
| Brew left on after a shot, a fault or power-up | Nothing. A new flick is needed |

- **One difference from the stock machine:** in the fifth row, stock would switch the water to the group. Ours stops, which protects your cup.
- **"A new flick" means off → on.** The code reacts to the movement, not the position, so a rocker left on can't start anything.

**Note:**

- Will this (Steam off during hot water, brew still on) switch the state to adjusting to go back to brew temp? New flash is needed for brew / flush to start. 
- I may flush when brew temperature is ready (in this case its just to heat my mug, I don't want this to count as a shot (very low pressure bc no puck / portafilter.))

### 3. What the lights mean [R2: 16, 17] **Decide**

| | Power | Brew | Steam |
|---|---|---|---|
| Standby | slow blink | off | off |
| Heating up | on | off | off |
| **Too hot, cooling after steam** | on | **slow blink** (new) | off |
| Ready | on | **on** | off |
| Shot | on | on while in range | off |
| Heating for steam | on | off | off |
| Steam ready | on | off | **on** |
| Hot water | on | off | on while steam is ready |
| Fault | all three blink the code | | |

- **Blinking or off while cooling?** Blinking. Off already means "heating", and after steam you want to know it's too hot, not too cold. It can't be confused with a fault, because faults blink all three lights.
- **The cost:** it's a second difference from the stock lamps, after Standby. Off would be stealthier.
- **Today's steam light** comes on at pressure and stays on until you leave steam, even if the pressure falls. That's what you objected to.
- **New steam light:** on when pressure is within 0.1 bar of target **and** the boiler is hot enough to make that pressure. Off again 0.3 bar below target. The gap between the two stops flicker. So if it goes off while you froth, the steam is running low.
- **Why check temperature too?** A completely full boiler can show pressure without any steam.
- The light is only information. It never blocks you.
- **My pick:** the table as shown. The 0.1 and 0.3 bar are starting values to tune in P6.
- **Code:** [LED rules](../../crates/control/src/state/leds.rs#L63)

**Note:**

- What does the hot water "on while steam is ready" label mean?
- Lets keep slow blink.
- I like the new steam light behavior that says when steam is ready. 

---

## Part 2. Safety

### 4. What happens when the firmware crashes [R2: 5] **Decide**
There are two ways to crash, and both matter because **a pin keeps its last value when the program stops**. If the heater was on, it stays on.

| | Example | Today | With the fix |
|---|---|---|---|
| **Panic** | A sum overflows; Rust stops the program on purpose | Program halts, outputs frozen | Chip resets at once |
| **Hang** | Code waits forever for a sensor reply | Outputs frozen | Watchdog resets the chip within about 250 ms |

**A watchdog** is a separate timer inside the chip. The program must reset it regularly. If it stops doing so, the timer restarts the chip. It has its own clock, so it works even when everything else is stuck.

**After a hang with the heater on:**
1. 0 ms: the program stops. The heater stays on.
2. Up to 250 ms: the watchdog restarts the chip. The heater has added about 330 J, far too little to matter.
3. During the restart, every pin is released. Pull-down resistors hold the heater, pump and solenoid off.
4. At boot, the firmware sees why it restarted, shows fault F10 and keeps everything off until you clear it. That prevents an endless crash loop.

**Two details that make it work:**
- The watchdog is reset **only after a full safety check finishes**. Otherwise a stuck safety check could go unnoticed.
- It starts **before** any output is switched on.

- **Downsides:** code may never block for 250 ms, which you want anyway. The crash message is lost unless the Mac is connected.
- **My pick:** yes, in P2.3, with a bench test that forces both kinds of crash. Nothing is wired yet, so there's no danger today.
- **Code:** [firmware main](../../firmware/machine/src/main.rs), still a skeleton

**Note:**

- Tell me more about the lost crash message before I approve.

### 5. The state name changes 10 ms after a fault [R2: 7] **Explained**
The code runs a loop 100 times a second. Each pass does two things in order: the state machine says what's allowed, then the supervisor checks for faults and sets the outputs.

| | State shows | Heater and pump |
|---|---|---|
| Pass 1: pressure is normal | Brewing | on |
| Pass 2: the supervisor finds a fault | Brewing | **off** |
| Pass 3, 10 ms later: the state machine sees it | Fault | off |

The supervisor acts in pass 2, so safety is never late. Only the *name* is one pass behind. The other order would need the state machine to know about a fault before the supervisor has looked for it. I'd add a comment and change nothing else.

**Note:**

 - Approved.

### 6. Simplify the trapped-water rule [R2: 21, L-17] **Decide**
*New: explaining the 1 and 6 bar showed me that the 1 bar part never does anything.*

**The rule today:** pause heating and show "purge wand" when pressure is more than **1 bar above what steam would give** and also **over 6 bar**.

| Boiler | Steam pressure | Steam + 1 bar |
|---|---|---|
| 120 °C | 1.0 bar | 2.0 bar |
| 134 °C (normal steam) | 2.0 bar | 3.0 bar |
| 155 °C (our maximum) | 4.4 bar | 5.4 bar |

- **What 1 bar is for:** allowing for sensor error.
- **What 6 bar is for:** steam can't reach it at our maximum temperature, so anything above it must be trapped water. It's also well below the 10.8 bar fault.
- **The finding:** up to 155 °C, steam + 1 bar is always under 6. So the 6 bar test decides every time.
- **My pick:** use only "over 6 bar while heating for steam". It behaves the same up to 155 °C, with one number and no steam table in the safety rule. The heater is already held off above 155 °C (L-06). This changes L-17, so it needs your yes.

**Note:**

- What if the boiler is half water and half steam? Could temp be higher and pressure be higher in a normal situation? Discuss more.

### 7. Adding water while steaming [R2: 20, L-16] **Decide**
**You'd need it only for several milk drinks in a row.** Frothing 200 mL of milk from 5 to 60 °C uses about 18 g of steam, plus what you purge. The boiler holds only [about 100 mL](https://www.homegrounds.co/gaggia-classic-pro-review/) (published figure, not measured on yours).

| Session | Water used | Add water? |
|---|---|---|
| 1 milk drink | about a fifth | No. The fill check before the next shot replaces it |
| 2 in a row | about 40 % | Probably not |
| 3 or more, no shot between | over half | Yes |

**You can already do it by hand:** knob open, flick brew on for a moment, and water flows into the boiler and out of the wand.
- **Automatic injection** adds cold water in the middle of frothing, which can weaken or wet the steam, and it's the riskiest part of steam control.
- **The 80 mL limit (L-16) also looks too high** for a boiler of about 100 mL.
- **My pick:** leave automatic injection out of v1. Count the steam used, and have the phone suggest a refill. Revisit if the P6 tests show you need it. L-16 stays in the roadmap, marked as unused until then.

**Note:**

- approved

---

## Part 3. Shots and learning

### 8. Who can change what [R2: 44] **Decide**
You want to control safety limits yourself, want the machine to tune itself, and want suggestions. Those can work together if each kind of number has its own rule:

| Kind | Examples | Who changes it |
|---|---|---|
| **Safety limits** | 10.8 bar fault, 165 °C fault | Only you, through the roadmap and a new build. Never from a phone, never automatically |
| **Your settings** | Brew temperature, pressure up to 10 bar, steam pressure | You, at any time |
| **Learned values** | Pump leakage, stop-at-weight timing | The machine **suggests**, you accept. Each has a fixed allowed range and an undo |

- **Why not edit safety limits on the phone?** A typing mistake or a bug could then switch off a protection.
- **My pick:** this table. Once you trust a learned value, you can set that one to apply by itself.
- **Question:** by "manually control safety limits", did you mean deciding them, as above, or editing them on the machine?

**Note:**

- approved. 

### 9. Which shots count for learning? [R2: 44] **Decide**
You're right: shots should be approved first. One odd shot can't show whether the cause was grind, dose or tamping, so the answer is to filter and compare.
1. **You approve.** Every shot is saved, but none counts until you tap "good data". If you never tap, nothing is learned and nothing breaks.
2. **You mark the dose** as weighed or not. Unweighed shots never affect grind advice.
3. **Compare like with like:** same bean, grind, dose and profile.
4. **Use the middle value** of the last five (the *median*), not the average. One bad shot barely moves it.
5. **Wait for agreement.** Suggest a change only when at least three shots point the same way.
6. **Flag odd shots.** A sudden jump in flow suggests channeling, often from uneven distribution or tamping. The machine marks the shot and proposes leaving it out.

**Machine calibration is safer than grind advice,** because it doesn't depend on your puck prep in the same way. It compares pumped water with weighed water (item 10), not with how the coffee ran.
- **My pick:** all six, in P7. The shot record gets the "approved" and "dose weighed" fields when we define it in P1.7.

**Note:**

- Approved.

### 10. Checking pump leakage in the machine [R2: 43] **Decide**
**Why at all?** The machine has no flow meter. It calculates flow:

> flow = water moved by the gears − water leaking back inside the pump

At 9 bar and 2188 rpm, the gears move about 11 mL/s and about 9 leaks back, leaving 2 mL/s. So a small leakage error makes a large flow error.

**Two steps:**
1. **On the bench (P4.6):** the full table. Set a speed, close the needle valve until the pressure is right, and weigh the water over a fixed time. Repeat for several speeds and pressures.
2. **In the machine (P5):** a 5-minute check at 3, 6 and 9 bar. Boiler cold and heater disabled, the steam knob acts as the needle valve, and you weigh what leaves the wand.

| Result in the machine | Meaning |
|---|---|
| Within 10 % of the table | Good, keep the table |
| Less water than predicted at every pressure | A leak in the plumbing, or an installation fault |
| Drifts over the months | Pump wear: update the table |

- **Why not use shots?** The puck soaks up water, so the weight in the cup is less than the water pumped.
- **My pick:** yes, as a step in P5, repeated about every 6 months with the relief valve test. Whether the steam knob is fine enough to hold a steady pressure is something we'll find out then.

**Note:**

- Approved
- Separately, I want notifications on when I should do calibrations / cleaning on my phone. Perhaps even a setting that forces me to do it if its been too long.

### 11. Buying a refractometer [R2: 45] **Explained**
**You need three things:** the refractometer, a 0.1 g scale and small pipettes. Espresso is often filtered through a syringe filter first, because fine particles can disturb the reading.

| Model | Rough price | Listed accuracy (TDS) |
|---|---|---|
| DiFluid R2 Extract | $150–250 | ±0.02–0.03 % |
| Atago PAL-COFFEE | $400–600 | ±0.15 % in most sources |
| VST LAB Coffee III | $600–1,400 | ±0.05 % for espresso; the usual lab reference |

*These come from shops and review sites that disagree with each other ([1](https://kaffeemacher.de/en/blogs/coffee-knowledge/refractometer-and-tds), [2](https://jayarr.coffee/blog/best-coffee-refractometer-home-barista/), [3](https://boquetecoffeetraders.com/blogs/news/best-coffee-refractometers)). Check the maker's page before buying.*

- **How good is good enough?** For 18 g in and 36 g out, an error of 0.15 % TDS shifts extraction by only 0.3 %. All three are accurate enough for home use.
- **Other projects?** Limited. Coffee models convert the reading to coffee strength. A general Brix refractometer suits syrup, jam or brewing better and costs much less.
- **Buy for life?** I found no reliable long-term evidence. There's little to wear out except the battery and the glass, but the cheaper model also relies on its maker's app.
- **My pick:** don't buy one now. Taste, time and weight are enough to dial in v1. If you later want to compare profiles by numbers, the DiFluid is the sensible one to look at. The shot log keeps an optional TDS field either way.

**Note:**

- Dont implement. Add as a future option.

---

## Part 4. Short answers to your other questions

- **What does the 2 s hold do?** It protects the pump. The solenoid closes the path to the group, so closing it while the pump still turns would push water into a sealed boiler and spike the pressure.
  - **Drier puck?** Not from the hold. The drying comes from the release afterwards, when the pressure above the puck escapes to the drip tray.
  - **Water hammer?** Waiting reduces it, because the water has nearly stopped moving.
  - **Portafilter:** wait until the solenoid has released before removing it.
  - **Why 2 s?** It's a guess; the pump manual gives no time. The pump reports its own speed, so P5 can try releasing as soon as it has stopped, with 2 s as the maximum.
    - Does my opv and my one way valve make this change the need for this? 
    - Does a slow drop in pressure through the puck allow for a drier puck that is easier to empty (I want the puck to fall out of the basket if possible and if it doesn't change shot quality).
- **Should heater power change faster than once a second?** No. The boiler takes seconds to respond (leftover heat peaks after about 11 s in the placeholder model). Mains power can only switch 120 times a second, so a shorter window also gives coarser steps. Safety cut-offs don't wait for the window; they act in the same 10 ms step.
- **How is flow calculated?** See item 10. It uses pump speed and pressure, so a bad pressure reading could make it invalid. That's why we return 0 explicitly.
- **Should the Blackpill run at 25 MHz?** No, at 100 MHz, its maximum. The 25 MHz crystal is only the accurate reference, and the chip multiplies it up to exactly 100 MHz ([clock plan](../reference/parts.md#L99)).
- **Backflushing without a phone:** fit the blind basket and use the brew rocker as usual: on about 10 s, off, repeat. It shouldn't fault: our pump slows to hold the set pressure, so it stays below the 10.8 bar fault and the relief valve never opens. That's a difference from the stock machine. Detecting the blind basket isn't needed for safety. It's useful for keeping those runs out of the shot log, so I'd do it there. P5 tests this.
- **Preheating from bed** is already in v1: leave the power rocker on, the machine sits in Standby, and your phone wakes it. One rule goes with it (R-06): don't leave the power rocker on unattended until phone alerts work.

---

## Part 5. Approved, ready to apply

Nothing here is applied yet, except the roadmap order.

**Code, before anything else**

| R2 | Change |
|---|---|
| 2, 18 | Stuck heater switch: about 10 °C in 20 s (L-11), final number from the P3.2 logs. Boot test: no 20 s wait, just a check that the temperature is sensible |
| 6, 7 | One `Machine::step`; both duplicates removed; comment about the 10 ms |
| 8 | Limits checker fails on a line it can't read |
| 25, 26, 28 | Temperature controller: one run per second, feed-forward whenever water flows, invalid flow gives 0 |
| 30 | Simulator uses your measured 1325 W |
| 33, 37, 38, 39 | `go_no_go_` test names, behavior names, the chosen lints, cargo-deny in CI |

**Roadmap, to do at the right phase**

| R2 | Change | Phase |
|---|---|---|
| 3 | Order for testing the limits one at a time | P5.12 |
| 4 | Find the boiler's pressure rating | New §9 check |
| 9 | Keep all 11 blink codes until the phone page works | P7 |
| 10 | Setting: start in "heat" (default) or Standby | P2.3 |
| 12 | Service routines chosen on the phone, started with the brew rocker | v1.1, v2 |
| 13 | Tune the 2 s hold | P5 |
| 14 | Real 45 min auto-off test, and a Standby request | P5 |
| 19 | Hot water: pump slows at low pressure; default temperature plus a custom one for tea | P6 |
| 22 | Always brew with a full boiler | P1.12 |
| 23 | Modes are only sets of settings | P7 |
| 27 | Ready means ±1 °C at the puck, then held through the shot (target ±0.5 °C) | P1.5, P5 |
| 34 | Rocker debouncing | P2.2 |
| 40 | Design a debug connector: 3D-printed, in a rear vent hole, with spare I/O pins | P3.5, P5.2 |
| 41 | One module measures pumped volume | P1.9 |
| 42 | Judge shots by pressure in v1; flow once leakage is modeled | After P4.6 |
| 46 | Default profile and flat 9 bar first | P1.7 |

**A correction to item 22:** I compared against 100 mL less water, but the boiler only holds about 100 mL. The real saving from a part-filled boiler is smaller still, so your approval stands.

**Left blank, so kept as is:** 29, 31, 32, 36.

**Note:**

---

## Part 6. Future ideas (no need to re-read)

Unchanged apart from your grinder note. These move to the roadmap backlog when this file is retired.

**Learning about coffee**
- Grind log in relative terms: "too coarse" or "too fine", judged from how the shot ran, and tracked as beans age
- Bean record: roast, origin, date, with suggested temperature and profile
- Bag and hopper countdown. Works with several open bags; near empty counts as empty; after long guest use it returns to the general default. It's an estimate that allows a steady amount for grinder waste, based on the grinder's maximum retention figure (your note), and never blocks a shot 
- Advice such as "grind finer" or "use less coffee"
- Channeling alarm and live puck resistance
- Comparing shots of the same bean and age, and repeatability scores
- Blind A/B tests, espresso only
- A calibration for each profile, with a grind and dose guide

**Machine**
- Stock mode, the easter egg: follows the stock machine's recorded temperature and pressure curves, within our safety limits (now in the backlog). It needs the P3.2 logs, not a Fourier series: the two temperatures where the thermostat switches on and off already recreate the swing
- Drink presets. The everyday default sits between espresso and cappuccino, with an 18 g double
- Weight-based flow from the scale
- Descaling and backflushing routines (round 2, item 12)
- Best boiler fill for steaming (round 2, item 22)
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
