# System review and research brainstorm (2026-12-14)

**Status:** proposal, owner review. Nothing here changes `ROADMAP.md`; the owner decides what goes in (§0.2).

Ideas from research are labelled **evidence** (a cited study or a primary source) or **speculation** (reasoning, community practice, or my own idea). Sources are listed at the end.

---

## 1. Step back: the whole system

### The flow, end to end

- **Bean to cup:** beans (age, roast, storage) → grind and distribution → dose → puck → water (chemistry, temperature) → pressure/flow profile → cup (weight, TDS) → taste.
- **Sensor to log:** boiler TC, pressure sensor, tacho, scale → `crates/control` (state machine, supervisor, controllers) → SSR, pump, solenoid → telemetry over the link → ESP32-C3 → phone and logs.

The machine controls the middle of the first chain well (temperature, pressure, flow). It *measures* almost nothing on either side of it: not the grind, not the beans' age, not the cup. For a research machine, that gap matters more than any controller detail.

### Where complexity doesn't earn its keep (ranked, impact ÷ effort)

1. **Two chips and a custom link for a home machine.** The ESP32-C3 brings Wi-Fi, BLE, a web app, OTA, roles and a framed, CRC-checked protocol. That is a large share of the project for features (remote wake, guest roles, phone UI) that don't make better coffee or better research. *Simplify:* in v1, make the C3 a dumb bridge (telemetry out, a few requests in) and push the web UI and roles to v1.1. **Speculation; high impact, medium effort to re-scope.**
2. **Guest roles, NFC stickers, schedules (D-044, P7).** Social features in a research instrument. *Cut to v1.1.* **Speculation; medium impact, low effort.**
3. **SelfTest's 20 s window** (D-086, provisional). It costs every boot, and fresh-eyes finding FE1 shows it can false-alarm after a reset. The supervisor's continuous checks plus a model-based L-11 already cover a stuck SSR. *Make SelfTest instant (sanity only).* **Speculation; medium impact, low effort.**
4. **Hot-water mode (D-039)** adds a state, two rockers' worth of transitions, a pressure-stop rule nobody has specified (gap G1) and a fault path. The stock machine already does it mechanically with the steam knob. *Consider leaving it stock-like or dropping it.* **Speculation; medium impact, low effort.**
5. **Eleven blink codes on three LEDs (D-076).** The phone already shows faults by name. *Keep blink codes for the three that need action at the machine (F04 stuck SSR, over-temperature, dry run); show the rest as "see phone".* **Speculation; low impact, low effort.**

### What could be merged

- **Fill check (D-085), dry run (L-13) and flow estimation (D-034)** are one measurement: pumped volume from the tacho against pressure. One "volume ledger" module, tested once. (D-085 already says this; keep it as one module.)
- **State machine and supervisor wiring** into one `Machine::step` (finding FE3): one entry point the firmware can't wire wrongly.

### The single change that would most improve the system

**Close the loop on the cup, not just the boiler.** Today the machine stops a shot on time or weight; it never learns whether the shot was good. Add an **after-shot record**: profile, dose, yield, time, puck resistance curve, and (optionally) the cup's TDS and a 1–5 taste score typed into the phone. Store every shot. That single dataset turns the machine from "controlled" into "a research instrument". Everything else (profiles, temperature studies, bean comparisons) is an analysis of that table. **Speculation; very high impact, medium effort** (the scale and telemetry already exist; this is a schema plus a log).

### Assumptions in the roadmap worth a second look

1. **"Pressure tracking ±0.2 bar" as a go/no-go.** Community practice has moved toward flow-led and declining-pressure shots, where pressure is an outcome, not a target. Flow tracking (mL/s) may be the better go/no-go. **Speculation, supported by Decent's profile guidance (evidence of practice, not of taste).**
2. **9 bar as the default brew pressure.** Lower-pressure "turbo" shots (≈ 6 bar, coarser grind) extract light roasts more evenly. Cameron et al. found that finer grinds give *lower* and less repeatable yields because flow becomes uneven. **Evidence (Cameron 2020; Decent).**
3. **The puck offset is a constant** (P1.5). It almost certainly depends on flow and on how long the group has been heating; the bead TC on the group (P3.7) can test this. **Speculation.**
4. **The pump model is enough to estimate flow** (D-034). Slip is about 1 mL/s per bar (control-design.md), comparable to a shot's flow, so a small slip error is a large flow error at 9 bar. A cheap inline flow meter, or weighing the cup (the scale), may be the real flow source. **Evidence (our own V-19 derivation).**
5. **Reservoir temperature is constant.** It sets slip (viscosity) and feed-forward; V-22 was closed by one reading. Worth logging every session. **Speculation.**

---

## 2. Research and brainstorm

### 2.1 Profiles

| Profile | What it does | Suits | Label |
|---|---|---|---|
| Flat 9 bar | Classic, fast to dial in | Medium–dark roasts | Evidence (common practice) |
| Long, low pre-infusion → 9 bar | Wets the puck evenly before full pressure; fewer channels | Most coffees | Evidence (practice; Decent guide) |
| **Declining pressure** (lever-style: ~9 bar peak, falling) | Pressure falls as the puck erodes, keeping flow steadier; easier to dial in than pure flow control | Medium roasts, washed coffees | Evidence (Decent docs; home-barista) |
| **Blooming** (pre-infuse, hold without pressure ~30 s, then flow) | Long contact at low pressure raises extraction of dense beans | Light roasts | Evidence (Decent / Rao); hard to dial in, ultra-light pucks may collapse |
| **Turbo** (≈ 6 bar, coarser grind, fast, 1:2.5–1:3) | More even flow, higher and more repeatable yield | Light roasts, fresh beans | Evidence (Cameron 2020; Decent "Extractamundo") |
| **Allongé** (very long ratio, ~1:4–1:5, high flow) | Filter-like clarity from an espresso puck | Light, floral coffees | Speculation (community practice; no standard ratio found) |
| Flow-led (fixed mL/s, pressure free) | Repeatability shot to shot despite puck variation | Research, comparisons | Evidence (practice: flow profiling compensates for puck resistance) |

**By bean** (speculation unless noted):
- **Roast level:** lighter = denser, less soluble → hotter, longer pre-infusion or bloom, lower pressure, longer ratio. Darker = more soluble, more fragile → cooler, flat or declining pressure, shorter ratio.
- **Process:** naturals and anaerobics are more soluble and channel-prone → gentler pre-infusion, declining pressure. Washed coffees tolerate turbo shots.
- **Age since roast:** very fresh coffee degasses CO₂ and resists wetting → longer pre-infusion or bloom; older coffee extracts faster → coarser grind or lower temperature.
- **Origin:** small effect compared with roast and process; Uman et al. found origin and processing did *not* change the grind distribution. **Evidence (Uman 2016) for grinding only.**

### 2.2 Temperature

- **Brew temperature has a large sensory effect on espresso**; a Swiss sensory study found it the most influential factor among those tested. **Evidence (Salamanca et al., PMC7022572).**
- Typical range 88–96 °C, tied to roast and drink size. **Evidence (ZHAW Coffee Excellence Center).**
- Light roasts generally want the top of the range, dark roasts the bottom. **Speculation (trade practice, few controlled studies).**
- Extraction yield changes little between 92 and 98 °C (≈ 0.5 %), but taste changes noticeably, so temperature is a flavour lever more than a yield lever. **Evidence, weak (one informal test, Five Senses).**
- **Temperature profiling within a shot** (e.g. hotter pre-infusion, cooler finish). The boiler's thermal mass makes fast changes hard; the feed-forward and the puck-offset model set what's achievable. A research question this machine could answer. **Speculation.**

### 2.3 Measurement: turning the machine into an instrument

1. **Live puck resistance.** R = P / Q (or P / Q², because flow through a packed bed isn't linear). A sudden drop in R mid-shot is a channel. The machine already has P (XDB401) and Q (tacho + slip, or scale). **Evidence (home-barista analysis; Decent/Rao on spotting channels from the flow trace).**
2. **Extraction yield from TDS:** EY = TDS × beverage weight ÷ dose. Balanced is roughly 18–22 %. A refractometer reading typed into the phone completes the shot record. **Evidence (standard formula; refractometer readings depend strongly on sample temperature).**
3. **Shot-to-shot comparison:** overlay pressure, flow, weight and R curves for shots of the same bean; flag shots that differ from the median. **Speculation.**
4. **Repeatability metrics:** standard deviation of yield, time and EY over 10 shots of one bean, as a figure of merit for every change (grinder, profile, prep). **Speculation.**
5. **Puck weight after the shot** (scale): retained water says how saturated the puck was. **Speculation.**
6. **Inlet water temperature and the machine's own condition** (group temperature from the bead TC, time since warm-up) in every record. **Speculation.**

### 2.4 Drinks

Starting recipes (common specialty practice; **speculation** as numbers, each a starting point to tune by taste). Dose 18 g in a double basket.

| Drink | Espresso | Ratio / time | Milk or water | Notes |
|---|---|---|---|---|
| Espresso | 18 g → 36 g | 1:2, 25–32 s | — | Baseline |
| Ristretto | 18 g → 22–27 g | 1:1.2–1:1.5 | — | Finer grind, same time; same EY possible at a shorter ratio |
| Lungo | 18 g → 54–72 g | 1:3–1:4 | — | Coarser; or a turbo/allongé profile |
| Americano | 1:2 espresso | — | 120–180 g hot water (80–90 °C) | Water first, then espresso, to keep the crema |
| Cortado | 1:2 espresso | — | ~1:1 milk, little foam | ~60 °C |
| Flat white | Ristretto or 1:2 | — | ~120–150 mL milk, thin microfoam | ~60 °C |
| Cappuccino | 1:2 | — | ~120–150 mL, thick foam (~1 cm) | 55–65 °C |
| Latte | 1:2 | — | 200–300 mL, thin foam | 55–65 °C |

**Customizations:** dose (16–22 g), ratio, temperature, profile, milk type (oat and other plant milks foam differently and scorch lower), double vs single.

**Milk steaming targets:** 55–65 °C, never above 70 °C (SCA guidance via Perfect Daily Grind); perceived sweetness peaks near 60 °C; above that, whey proteins over-denature and foam coats bubbles less well. **Evidence (trade guidance; one thesis found the best bubble distribution near 60 °C).** A milk thermometer probe on the jug, read by the machine, would close this loop (see wild cards).

### 2.5 Everything else that matters

- **Grind and distribution:** the biggest variable the machine doesn't control. Finer isn't better past a point: uneven flow lowers yield and repeatability. **Evidence (Cameron 2020).** WDT and a level tamp matter more than tamp force. **Speculation (practice).**
- **Freezing beans:** colder beans grind narrower and finer. Single-dose frozen beans also stop staling. **Evidence (Uman 2016).**
- **Dose and ratio:** the ratio is the main strength lever; yield is roughly independent of the ratio. **Evidence (home-barista control-chart discussion).**
- **Water chemistry:** hardness helps extraction; high alkalinity dulls acidity and buffers it. SCA targets (2009): TDS ~150 mg/L, calcium hardness ~68 mg/L, alkalinity ~40 mg/L, pH ~7. Current SCA numbers vary by source; check sca.coffee before adopting. **Evidence (SCA standard, versions disagree).** Also matters for the boiler: scale vs corrosion.
- **Bean rest:** light roasts are often rested 1–4 weeks before espresso. **Speculation (practice).**
- **The scale:** GaggiaScale already gives weight; the research value is in **flow from weight** (dW/dt), which measures what reaches the cup, independent of pump slip and the puck. **Speculation.**

### 2.6 Wild cards

1. **Bean "passport":** scan or type the bag (roaster, origin, process, roast date) once; every shot inherits it. Bean age is then computed, not remembered. **Speculation.**
2. **Auto dial-in assistant:** after each shot, compare time, yield and R with the bean's history and suggest one change (grind ±1, ratio, temperature). A simple rule set first; no ML. **Speculation.**
3. **Channel alarm:** flag shots whose puck resistance drops sharply mid-shot, so prep problems show up in the data. **Speculation (built on the evidence above).**
4. **Milk probe:** a second thermocouple in the jug; the steam LED or phone signals 60 °C. Needs a third MAX6675: the two in hand are both used, boiler and bead, with no spare (roadmap 1.21.0). **Speculation.**
5. **Blind A/B mode:** the machine randomizes between two profiles and hides which is which until you've scored it. Removes bias from taste tests. **Speculation.**
6. **Export to a notebook:** every shot as CSV or Parquet, with a ready-made analysis notebook (yield vs grind, temperature vs score). **Speculation.**
7. **Weight-based flow control:** use the scale's dW/dt as the flow feedback in flow phases, at least as a check on the slip model. Latency (BLE) is the risk. **Speculation.**

---

## 3. Top 10

| # | Idea | Why it matters | Effort | Where it fits |
|---|---|---|---|---|
| 1 | **Shot record** (profile, dose, yield, time, P/Q/R curves, TDS, score) | Turns the machine into a research instrument; every other study reads it | M | P7 log + P8 scale; schema now |
| 2 | **Live puck resistance and channel flag** | Real-time diagnostic no stock machine has; uses sensors already planned | S | P1.9 estimators |
| 3 | **Flow-led go/no-go** alongside pressure | Matches how modern profiles work; repeatability | S | P1 go/no-go (owner decision) |
| 4 | **Turbo and declining-pressure profiles as built-ins** | Best evidence for even extraction, especially light roasts | S | P1.7 profile engine |
| 5 | **Re-scope the C3 to a bridge in v1** (roles, schedules, guest UI → v1.1) | Biggest cut in work, no loss in coffee or safety | S (decision) | Roadmap scope now |
| 6 | **Bean passport and bean age** | Age since roast is a top variable and costs nothing to record | S | P7 |
| 7 | **Refractometer EY entry** | Extraction yield is the field's common unit of comparison | S | P7 |
| 8 | **Flow from scale weight** as a check on the slip model | Removes the biggest measurement assumption (D-034) | M | P8, v1.1 control use |
| 9 | **Milk probe and 60 °C target** | Makes milk drinks repeatable too | S–M | v1.1 |
| 10 | **Blind A/B mode** | Unbiased taste data | S | v1.1 |

---

## Sources

- Cameron et al., "Systematically Improving Espresso: Insights from Mathematical Modeling and Experiment", *Matter* 2 (2020) 631–648, DOI 10.1016/j.matt.2019.12.019 — [OSTI full text](https://www.osti.gov/pages/servlets/purl/1973594), [PNNL summary](https://www.pnnl.gov/publications/systematically-improving-espresso-insights-mathematical-modeling-and-experiment), [Scientific American](https://www.scientificamerican.com/podcast/episode/espresso-may-be-better-ground-coarser/)
- Uman et al., "The effect of bean origin and temperature on grinding roasted coffee", *Scientific Reports* 6, 24483 (2016) — [PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC4834475), [ScienceDaily](https://www.sciencedaily.com/releases/2016/06/160614100258.htm)
- Espresso sensory study (brewing temperature most influential) — [PMC7022572](https://pmc.ncbi.nlm.nih.gov/articles/PMC7022572)
- ZHAW Coffee Excellence Center, five drivers of extraction — [PDF](https://zhaw.ch/storage/lsfm/institute-zentren/icbt/analytische-chemie/analytische_technologien/coffee-excellence-center/zhaw-icbt-cec.woc.5driversofextraction.pdf)
- Espresso extraction kinetics: flow, particle size, temperature (2023) — [PubMed 37569140](https://pubmed.ncbi.nlm.nih.gov/37569140/)
- Five Senses, brew temperature and espresso — [blog](https://www.fivesenses.com.au/blog/brew-temperature-and-its-effects-on-espresso/)
- Decent Espresso: [profile guide](https://decentespresso.com/profile_guide), [blooming espresso](https://decentespresso.com/docs/all_about_blooming_espresso), [5 profiles for light roasts](https://www.decentespresso.com/blog/5_espresso_profiles_for_light_roasted_coffee_beans), [how the DE1 measures](https://decentespresso.com/docs/how_the_de1_measures), [four mothers](https://decentespresso.com/doc/four_mothers)
- Scott Rao, pressure profiling on the Decent — [blog](https://www.scottrao.com/blog/2018/6/3/introduction-to-the-decent-espresso-machine)
- Puck resistance analysis — [home-barista](https://www.home-barista.com/tips/puck-resistance-t64961.html); pressure vs flow — [Daily Coffee News 2026](https://dailycoffeenews.com/2026/09/08/why-more-pressure-doesnt-necessarily-mean-faster-espresso/)
- Extraction yield and refractometers — [Perfect Daily Grind 2026](https://perfectdailygrind.com/2026/11/refractometers-improve-coffee-extraction/), [espresso brewing control chart](https://www.home-barista.com/tips/espresso-brewing-control-chart-t10420.html)
- Water — [Barista Magazine](https://www.baristamagazine.com/something-in-the-water-how-water-chemistry-affects-the-taste-of-coffee/), [SCA standards reprint](https://cdn.shopify.com/s/files/1/0561/9102/5336/files/water-standards.pdf), [Daily Coffee News water guide](https://dailycoffeenews.com/2018/08/15/a-practical-water-guide-for-coffee-professionals-part-i/)
- Milk — [Perfect Daily Grind on cappuccino milk temperature](https://perfectdailygrind.com/2019/02/what-temperature-should-your-cappuccino-milk-be/), [Difford's Guide](https://www.diffordsguide.com/g/1113/coffee/science-of-milk), [Clive Coffee](https://clivecoffee.com/blogs/learn/the-science-behind-perfect-steamed-milk), [Camerino thesis](https://pubblicazioni.unicam.it/retrieve/a5bac943-147f-40ec-9b55-8648eb7d1b55/03_21_23%20-%20Klimanova%20Yulia.pdf)
