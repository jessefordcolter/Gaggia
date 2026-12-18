# Project review (decisions queue)

**Finished, 2026-12-18.** Nothing is open. You don't need to read this again.

Every approval below is drafted into `ROADMAP.md` 1.33.0. The code changes are task P1.13. This file is retired once Part 3 has moved to the roadmap backlog.

---

## Part 1. Round 6, all approved

### 1. Let the relief valve handle expanding water [R5: 3, L-02, V-24] **Decide**
**I agree with your option 3.** It needs no parts, works while you're in bed, keeps water off the puck, and returns the water to the tank.

**Wear:** my concern was too strong. Only a tiny amount passes, a few mL per warm-up. Regular use also has a benefit: a valve that never opens can stick without anyone noticing. Ours would prove itself at each warm-up.

**Is over-pressure a critical fault?** It depends on whether the pump is running:

| Pump | Pressure | Meaning | Action |
|---|---|---|---|
| **Running** | Over 10.8 bar for 0.2 s | Pressure control has failed | **Fault**, as today |
| **Stopped** | 10.8 to 11.6 bar | Water is expanding, and the valve is doing its job | **No fault.** Keep heating and log it |
| **Stopped** | Over 11.6 bar | The valve should have opened but hasn't | **Fault** |

I'd keep the first row. If the software loses control of the pump, the valve is the last protection, and it shouldn't have to work alone. The third row keeps us under your 12 bar maximum. 11.6 bar is the same cap as the valve's own test (L-23).

**Your diagnostic idea works well here.** For each warm-up, the machine can log the pressure where the valve opened and how often it did:

| The log shows | Likely cause |
|---|---|
| Opens near 11 bar each time | Healthy |
| Opening pressure slowly changes | The spring setting is drifting, or scale is building up |
| Pressure won't hold during a shot | The valve isn't closing fully |
| The valve never opens | Trapped air is absorbing the expansion, or water is leaking out elsewhere |

**What to check before relying on it:**
- **The boiler's pressure rating.** It would sit near 11 bar after most warm-ups, and we still don't know its limit. The stock machine's logs will show what it already sees.
- **The start of a shot.** The solenoid would open with up to 11 bar behind it. Little water is involved, so the pressure should drop at once, but it could jolt the puck. P5 tests this.
- **Setting the valve:** P4.4 sets it to 11.0 ± 0.3 bar before it goes in the machine.

- **My pick:** option 3 with the table above. It changes a safety limit (L-02), so it needs your yes. If the boiler rating or the shot test is a problem, we go back to the steam knob.
- **Code:** [over-pressure check](../../crates/control/src/safety/mod.rs#L289)

**Note:**

- Approved.
- I dont want puck jolting, we will have to test this.

### 2. The same valve while heating for steam [R5: 3, L-17] **Decide**
*New: option 3 changes this too.*

**The valve can't make steam possible.** It holds a full boiler at 11 bar, but the boiler stays full of water. Steam needs some empty space, so you still have to open the knob briefly.

**The problem:** after a brew warm-up, the boiler may already be near 11 bar. The current rule pauses heating above 6 bar, so steam heating would stop as soon as you flick the rocker.

| Option | For | Against |
|---|---|---|
| **A. Keep heating to steam temperature, then ask for the knob** | The boiler is hot when you open it. The stock machine also heats by temperature alone | The first thing out of the wand is very hot water |
| B. Pause at 6 bar until you open the knob (today's rule) | Cooler water comes out first | You open the knob, then wait for it to heat |

**How it would tell you, without a phone:** the steam light blinks slowly for "hot, open the knob briefly", then stays on when real steam is ready. It matches the brew light, where a slow blink also means "not yet".

| Steam light | Meaning |
|---|---|
| Off | Heating |
| **Slow blink** (new) | Hot, but full of water. Open the knob briefly into a cup |
| On | Steam ready |

- **How it knows:** the pressure is more than 1 bar above what steam would give at that temperature.
- **Safety stays the same:** the 155 °C cap, the 165 °C fault, the relief valve and the new 11.6 bar fault all still apply.
- **My pick:** A, with the blinking light. It replaces the 6 bar pause in L-17, so it needs your yes.

**Note:**

- Approved, slow steam light blink to ask for "open the knob".

### 3. Should the pump or boiler be emptied? [R5: 2] **Explained**

**The pump: no.** The only way to empty it is to run it without water, which its manual forbids. Leave it wet.

**The boiler: not normally.** Keep it full:
- A full boiler is ready to heat safely. Heating with too little water can damage it.
- Draining lets air in, so you'd have to refill it each time.

| Situation | What to do |
|---|---|
| Daily use | Nothing. Leave everything full |
| A few days away | Empty and refill the tank, for taste |
| More than 2 weeks | Run fresh water through the group and the wand before using it. Gaggia's manual uses this same 2-week limit |
| Could freeze, or stored for months | Drain the boiler, because ice can crack it. The pump needs its own plan, since it can't be run dry |

**I found three useful things in Gaggia's manual:**
- **Descale every 2 months.** That's the starting value for the reminder. *(Classic Pro manual)*
- **Its descaling steps run the tank completely empty.** That was fine for the stock pump, but would run the new one dry. Our instructions must leave some water in the tank.
- **More than 60 s of steam can empty the boiler.** This supports suggesting a refill after long steaming.

- **My pick:** put the table and the descaling warning into the maintenance notes, and add a "2 weeks unused" reminder.

**Note:**

- Approved

---

## Part 2. Approved, ready to apply

Drafted into the roadmap; the code is not changed yet.

**New this round**

| R5 | Change |
|---|---|
| 1 | `Ready` is renamed `AtBrewTemp`, with `Adjusting` as its partner |
| 2 | Water check using the pump and pressure sensor, plus a stop after about 100 mL per flush. An open group is measured first (P4, P5), and the whole method is verified on the machine |
| 3 | New check: measure the one-way valve's opening pressure on the bench (P4.5). The 0.07–0.35 bar is from the order specification, not measured. P4.5 already tests that it holds backward |
| 3 | The machine never sends water through the group by itself |
| 3 | Log the boiler pressure after each stock shot (P3.2) |

**From round 4**

| R4 | Change |
|---|---|
| 1 | One `Adjusting` state. Brew on gives a shot at brew temperature, otherwise a flush. With no portafilter, it becomes a flush by itself and isn't logged. Nothing flushes automatically |
| 1 | Both rockers wake the machine from Standby. This already works and is tested ([test](../../crates/control/src/state/tests.rs#L347)). Steam on wakes it and goes on to heat for steam. Brew on only wakes it; water needs a new flick |
| 3 | Save the crash message through a restart (P2.3), together with the watchdog |
| 6 | Test the hold time in P5: 0.5, 1, 2 and 4 s. How the puck falls out is low priority, so it's only noted during that test |
| 7 | Cleaning and calibration reminders: "Remind" in P7, "Insist" in v1.1 |

**From round 3**

| R3 | Change |
|---|---|
| 3 | Lights: slow brew blink while too hot; steam light on only when steam is really ready, and off when it runs low |
| 5 | The 10 ms state name: add a comment only |
| 7 | No automatic water injection in v1. Count the steam used and suggest a refill. L-16 marked unused |
| 8 | Safety limits change only through the roadmap. Learned values are suggested, and you accept |
| 9 | Shots count for learning only after you approve them, with the six filters |
| 10 | Leakage check in the machine at 3, 6 and 9 bar, about every 6 months |
| 11 | Refractometer: a future option (Part 3) |

**"Steam light on during hot water":** it means the boiler is still hot enough for steam, so you could switch brew off and steam at once. Cold water coming in will usually turn it off. It's the same rule as in steam mode, so nothing extra to remember.

**From round 2: code, before anything else**

| R2 | Change |
|---|---|
| 2, 18 | Stuck heater switch: about 10 °C in 20 s (L-11), final number from the P3.2 logs. Boot test: no 20 s wait, just a check that the temperature is sensible |
| 6, 7 | One `Machine::step`; both duplicates removed; comment about the 10 ms |
| 8 | Limits checker fails on a line it can't read |
| 25, 26, 28 | Temperature controller: one run per second, feed-forward whenever water flows, invalid flow gives 0 |
| 30 | Simulator uses your measured 1325 W |
| 33, 37, 38, 39 | `go_no_go_` test names, behavior names, the chosen lints, cargo-deny in CI |

**From round 2: roadmap, at the right phase**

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

## Part 3. Future ideas (no need to re-read)

These move to the roadmap backlog when this file is retired.

**Learning about coffee**
- Grind log in relative terms: "too coarse" or "too fine", judged from how the shot ran, and tracked as beans age
- Bean record: roast, origin, date, with suggested temperature and profile
- Bag and hopper countdown. Works with several open bags; near empty counts as empty; after long guest use it returns to the general default. It's an estimate that allows a steady amount for grinder waste, based on the grinder's maximum retention figure (your note), and never blocks a shot
- Advice such as "grind finer" or "use less coffee"
- Channeling alarm and live puck resistance
- Comparing shots of the same bean and age, and repeatability scores
- Blind A/B tests, espresso only
- Refractometer (optional, about $150–250 for a home model): measures extraction yield, to compare profiles by numbers. The shot log keeps an optional TDS field for it
- A calibration for each profile, with a grind and dose guide

**Machine**
- Stock mode, the easter egg: follows the stock machine's recorded temperature and pressure curves, within our safety limits (now in the backlog). It needs the P3.2 logs, not a Fourier series: the two temperatures where the thermostat switches on and off already recreate the swing
- Drink presets. The everyday default sits between espresso and cappuccino, with an 18 g double
- Weight-based flow from the scale
- Descaling and backflushing routines (round 2, item 12)
- Best boiler fill for steaming (round 2, item 22)
- Test the water once
- "Insist" for overdue cleaning (v1.1): blocks new shots, never flushing, cleaning, steam or hot water. Only while the phone link works
- A puck that falls out cleanly, if it turns out to be easy and doesn't change the shot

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
