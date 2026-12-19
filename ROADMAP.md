# GaggiaMod — Master Roadmap

> **This document is the single source of truth for the Gaggia project.**
> Nothing in the hardware, firmware, or documentation changes unless this document changes first.

| Field | Value |
|---|---|
| Document | `ROADMAP.md` (repository root) |
| Version | **1.44.0** |
| Status | Active |
| Date | 2026-12-18 |
| Owner | Jesse Smith |
| Machine | Gaggia Classic Pro (2019), SIN035R, 120 V / 60 Hz / 1350 W |
| Repository | `github.com/jessefordcolter/Gaggia` (public) |
| Window | 2026-12-08 → 2027-02-08 (≈ 20 h/week) |

---

## Current status

- **Phase:** P2, drivers and sim-on-target. P0 closed 2026-12-12, P1 closed 2026-12-18.
- **Open decisions:** 0, in [`decisions-queue.md`](docs/machine/decisions-queue.md) (D-095)
- **Machine:** together and running, no longer leaking. It stays together until the cutover (P5).
- **Next, Claude:** P2.2 drivers with mock tests; the as-found section of `gaggia-stock.md` (P3.6) once the photos are in `media/`.
- **Next, Jesse:** empty `_to_delete/`; choose the red status LEDs (§8.2 #32); rest of the teardown survey (P3.5, P3.8); V-16 markings; V-18; the notification channel before P7 (D-084).
- **Blocked on:** logging on the machine (P3) needs the P2 drivers and the bench console. Boiler values need the P3.2 logs, hydraulic ones P4.
- **Targets:** first espresso 2027-01-14 to 01-17 (P5) · v1.0 2027-02-08 (P9)

*Update this block at the end of every working session. Finished work goes to Git, not here.*

---

## Contents

0. [How this document works](#0-how-this-document-works)
1. [Vision, goals and definition of done](#1-vision-goals-and-definition-of-done)
2. [Scope](#2-scope)
3. [System architecture](#3-system-architecture)
4. [Engineering standard](#4-engineering-standard)
5. [Safety](#5-safety)
6. [Schedule](#6-schedule)
7. [Phases P0–P9](#7-phases)
8. [Parts and procurement](#8-parts-and-procurement)
9. [Verification checks](#9-verification-checks)
10. [Calibration register](#10-calibration-register)
11. [Risk register](#11-risk-register)
12. [Backlog](#12-backlog)
13. [Decision log](#13-decision-log)
14. [Documentation map](#14-documentation-map)

Sections 16 ([Glossary](#16-glossary)) and 17 ([Changelog](#17-changelog)) keep their numbers; 15 is retired.

---

## 0. How this document works

### 0.1 Authority

1. **This roadmap governs.** Where any other document, comment, or memory disagrees with it, this roadmap wins, and the other source gets fixed.
2. **Every fact lives in exactly one place.** Other documents link to it; they never restate it. The documentation map (§14) says which file owns which fact.
3. **Decisions are numbered** (`D-###`, §13). Code and docs cite them, e.g. `// D-018: brew pressure is clamped at 10 bar`.
4. **Normative values** (limits, setpoints, thresholds) are listed in §5.2 and §10. The constants in code must match them, and they cite the limit ID (`L-##`).

### 0.2 Change control

No change is made to hardware, firmware, or docs without first changing this document:

```mermaid
flowchart LR
  A[Need a change] --> B{Changes a decision,<br/>limit, scope or phase?}
  B -- No --> E[Implement]
  B -- Yes --> C["Edit ROADMAP.md<br/>+ new or superseding D-###"]
  C --> D["Bump version, add changelog entry<br/>commit: docs(roadmap): …"]
  D --> E
  E --> F[Update docs owned by §14<br/>+ technical reference if a bug was found]
```

**Versioning (semantic):**

| Bump | When | Example |
|---|---|---|
| **MAJOR** | Goal or architecture changes | Replacing the Blackpill as controller |
| **MINOR** | A phase, scope item, decision or limit is added, removed or changed | Moving flow profiles from v1 to v1.1 |
| **PATCH** | Clarification or correction with no change in intent | Fixing a typo in a go/no-go table |

Each release of this document is tagged in git as `roadmap-vX.Y.Z`.

**Superseding (D-107):** a decision changes only through a new one. A fully replaced decision leaves §13, and the line under the tables says what replaced it. A partly replaced one is cut down to what still holds. Numbers are never reused; the old text stays in Git and in the decision's record.

**Layout (D-107),** so the document stays short and printable:

1. At most four columns. In a four-column table the long text is never in the last one.
2. A cell holds about two lines. Longer detail goes to the document that owns the topic. §5 is exempt: its wording is exact.
3. Finished work leaves when its phase closes.
4. No dates or "owner decision" notes inside rows, unless the date still matters.
5. `&nbsp;` in an ID column's header keeps the IDs on one line.

### 0.3 Working agreement

| Role | Responsibility |
|---|---|
| **Jesse** | Overall design, features, edge cases, acceptance (go/no-go), all physical and mains work |
| **Claude** | Implementation (firmware, tools, web UI), reviews, research, documentation upkeep, all to §4 |

**Session protocol:**
1. **Start:** read *Current status* and the active phase.
2. **During:** one logical change per commit, citing `D-###` / `L-##` where relevant.
3. **Decisions (D-095):** Claude writes each important choice in `docs/machine/decisions-queue.md` as it's made (choice, reason, alternatives) and keeps working. It waits for Jesse first when the choice touches safety, a limit, mains, plumbing or scope.
4. **End:** update *Current status*, tick tasks, and add any bug found to the relevant technical reference.

---

## 1. Vision, goals and definition of done

### 1.1 Vision

A Gaggia Classic Pro that pulls **consistently excellent espresso** and **steams milk for latte art**. It looks and operates like the stock machine, works perfectly on its own, and gains features from a phone, tablet and GaggiaScale when they're present. It's built as an offline-first, single-owner system that's easy to extend for years.

**In the long run it should be cutting edge** (D-097): v1 uses simple, proven control that is easy to check, and the best current models and controllers follow, one at a time, as real data from this machine becomes available (§12.2).

### 1.2 Goals (in priority order)

| # | Goal | Measured by |
|---|---|---|
| G1 | **Good espresso as soon as possible:** stable temperature and pressure control | P5 go/no-go |
| G2 | **Powerful, safe steam:** sustained pressure for large pitchers and microfoam; safe with the knob closed | P6 go/no-go |
| G3 | **Safety:** no single failure can cause harm | §5, exercised in P5 and P9 |
| G4 | **Stealth and standalone:** stock switches; full function without any external device | P7 regression test |
| G5 | **Extensibility:** clean layers, documented decisions, tested logic | §4 compliance, CI green |
| G6 | **Connected features:** warm-up from phone, profiles, logs, guest access, GaggiaScale | P7, P8 |
| G7 | **Cutting-edge control, after v1:** modern models and controllers that measurably beat the simple ones (D-097) | Each §12.2 upgrade compared with the version it replaces |

### 1.3 Espresso quality targets

| Metric | Target | Where verified |
|---|---|---|
| Brew water temperature at the puck | Setpoint ±0.5 °C through a 30 s shot | P5 (basket probe) |
| Brew pressure tracking | ±0.2 bar steady state | P4 rig, P5 machine |
| Flow estimate accuracy | ±10 % vs. weighed output, 2–9 bar | P4 |
| Shot-to-shot output (same profile, same puck prep) | ±1 g | P5, P9 |
| Stop-at-weight accuracy (with GaggiaScale) | ±0.5 g of target | P8 |
| Steam pressure during continuous steaming | ≥ target − 0.3 bar for 45 s | P6 |

### 1.4 Definition of done: v1.0

- [ ] P0–P7 and P9 go/no-go checks all passed; P8 is either passed or explicitly deferred via a decision
- [ ] Every safety layer in §5.1 exercised on the installed machine and recorded
- [ ] Machine fully functional with the ESP32-C3 disconnected
- [ ] Stress session: 30 shots + 3 steam sessions with zero unexplained faults
- [ ] All documents in §14 current; technical references contain every bug found
- [ ] CI green on `main`; git tag `v1.0.0`

---

## 2. Scope

| Tier | Meaning |
|---|---|
| **Required** | Part of v1: blocks v1.0 |
| **Stretch** | Part of v1 if time allows, otherwise deferred by decision |
| **v1.1** | First follow-up release |
| **v2** | Larger follow-up work |
| **Backlog** | Ideas, not scheduled |

| Feature | Tier | Phase |
|---|---|---|
| PID boiler temperature with puck-temperature calibration and shot feed-forward | Required | P1, P5 |
| Closed-loop pressure control (FG304 gear pump) | Required | P1, P4 |
| Shot profiles: pressure **and** flow phases; default flow-limited pre-infusion → 9 bar | Required | P1, P4 |
| Configurable pre-infusion | Required | P1 |
| Steam: pressure-controlled, full-power heating | Required | P6 |
| Automatic water injection while steaming (D-091) | Backlog, revisit after P6 | — |
| Hot water from wand | Required | P6 |
| Full safety stack (§5) including stuck-SSR detection and alarm (D-062) | Required | P1, P2, P5 |
| Software dry-run detection | Required | P1, P4 |
| Boiler fill management: full before every shot, top-ups during long preheats, leak-rate log (D-085, D-103) | Required | P1, P5 |
| Stealth operation with stock rockers + RGB status lights | Required | P2, P5 |
| Standby / active modes, auto-off (45 min) | Required | P1 |
| Settings in flash (versioned + CRC), export/import | Required | P2, P7 |
| Web UI: owner admin page, status, profiles, shot log | Required | P7 |
| Remote warm-up (phone wakes the machine from Standby) | Required | P7 |
| Scheduled warm-up | v1.1 | — |
| Cleaning and calibration reminders (D-094) | Required | P7 |
| Ready notification when preheat is done; same channel as the D-062 stuck-SSR alert (D-084, channel to be decided) | Required | P7 |
| Guest access via NFC sticker with shot guide | v1.1 | — |
| OTA updates for both chips with rollback | Required | P7 |
| Shot logs on ESP32-C3 (≈200), CSV export | Required | P7 |
| GaggiaScale fixes (docs, persistence, tests, structure) | Required | P8 (can run any time) |
| GaggiaScale NAU7802 A/B test + accuracy work | Stretch | P8 |
| GaggiaScale BLE link + stop-at-weight | Stretch | P8 |
| Inlet vacuum sensor (fast dry-run + filter-clog detection) | v1.1 | — |
| Backflush routine | v1.1 | — |
| Custom controller PCB | v2 | — |
| Descale routine | v2 | — |
| Reservoir level sensor (VL53L0X) for refill indication | Backlog | — |
| GaggiaScale grinder-dose calibration mode, auto-start timer | Backlog | — |
| Smart pre-heat learning from usage patterns | Backlog | — |
| Group-head surface thermocouple (third MAX6675) for Ready and puck-offset model | v1.1 if P3.7 shows lag > 2 °C at Ready | — |
| Scheduled relief-valve self-test reminder (every 6 months) | v1.1 | — |
| Advanced models and controllers (D-097) | After v1, in §12.2 order | — |

**Out of scope:** cloud services, remote brewing (D-044), modification of the aluminium boiler (D-065).

---

## 3. System architecture

### 3.1 System context

```mermaid
flowchart TB
  subgraph M["Gaggia Classic Pro: stealth build"]
    direction TB
    BP["STM32F411 Blackpill<br/><b>sole control + safety authority</b>"]
    C3["XIAO ESP32-C3<br/>Wi-Fi · BLE · web · logs · clock · OTA"]
    SENS["Sensors<br/>Boiler K-type TC → MAX6675<br/>(bead TC on 2nd MAX6675: measurement only)<br/>XDB401 → ADS1015<br/>FG304 tacho · brew/steam rockers"]
    ACT["Actuators<br/>Heater SSR<br/>Solenoid triac module · FG304 speed via PWM + RC filter<br/>3× red status LEDs (D-076)"]
    SENS --> BP
    BP --> ACT
    BP <-->|"UART · framed, CRC-checked<br/>requests only"| C3
  end
  PH["Phone / Nexus 7<br/>(browser)"] <-->|"HTTP + WebSocket<br/>home LAN only"| C3
  NFC["Guest NFC sticker"] -.->|opens guest page| PH
  SC["GaggiaScale<br/>nRF52840 + load cell"] <-->|BLE GATT| C3
  MAC["Mac: probe-rs / defmt RTT"] -.->|SWD| BP
```

**Authority rule (D-007):** only the Blackpill drives actuators. The ESP32-C3, the scale and the web UI can only *request* (start warm-up, select a profile, change a setting). The Blackpill validates every request against §5 and may refuse it, returning a reason code.

### 3.2 Hydraulics

```mermaid
flowchart LR
  T[(Reservoir)] --> F["10 µm inlet filter<br/>large-area, in-tank"]
  F --> P["FG304 gear pump<br/>24 V BLDC, stainless"]
  P --> CV["Check valve<br/>316 stainless, 1/8 in NPT"]
  CV --> X(("Tee"))
  X --> OPV["Relief valve<br/>set 11.0 bar"]
  OPV -->|vent| T
  X --> PS["XDB401<br/>0–12 bar"]
  X --> B["Boiler<br/>aluminium, stock"]
  B --> SOL["3-way brew solenoid"]
  SOL --> G[Group head]
  SOL -->|release| DT[Drip tray]
  B --> SK["Steam knob<br/>manual"]
  SK --> W[Steam / hot-water wand]
```

| Rule | Reason | Decision |
|---|---|---|
| Check valve between pump and boiler | A gear pump leaks backward when stopped. Without the check valve, boiler steam would push hot water back through the FG304, which is rated to 95 °C fluid at reduced torque, 55 °C at max torque. | D-016 |
| Sensor and relief valve on the **boiler side** of the check valve | The relief valve then protects the boiler, and the sensor reads boiler pressure during steam | D-017 |
| Wetted path: threaded metal fittings from pump to tee; **every hose is the stock braided silicone hose**. No PTFE tubing | The tee → boiler line sees up to L-23 and boiler heat; the stock hose is the factory part for that position | D-065, D-108 |
| Nothing new threads into the aluminium boiler | Aluminium is the only severe galvanic pairing in the system | D-065 |
| Stainless or plastic fittings on the FG304 ports; no sealant or PTFE tape may enter the pump | FG304 manual | D-065 |
| Pump ports are **1/8" NPT** (27 TPI, 60°). Every other port is **identified before assembly** (gauge + calipers) and recorded in the thread register; an adapter goes only where the standard actually changes | Never mate NPT with BSP | D-057 |

### 3.3 Electrical power

```mermaid
flowchart LR
  MAINS["Mains 120 V AC"] --> PSW["Power rocker<br/>mains kill"]
  PSW --> TF["Thermal backstop (D-062)<br/>170 °C manual-reset cutout (D-066)<br/>+ 184 °C / 15 A thermal fuse, one-shot"]
  TF --> HSSR["Heater SSR<br/>ZGT-40DA + heatsink"]
  HSSR --> HTR["Boiler heater<br/>≈ 1.3 kW"]
  PSW --> SSSR["Solenoid switch<br/>RobotDyn triac module, on/off<br/>+ RC snubber (D-067)"]
  SSSR --> SOL["3-way solenoid"]
  PSW --> PF["PSU branch fuse<br/>T3.15A time-lag, on Line"]
  PF --> PSU["24 V PSU IRM-90-24ST<br/>potted, Class II (D-071)"]
  PSU --> FG["FG304 pump<br/>P6KE33A TVS at connector"]
  PSU --> HU["1N5819 + 1000 µF<br/>hold-up"]
  HU --> BUCK["5 V buck TSR 1-2450E<br/>+ ferrite bead, caps"]
  BUCK --> LV["Blackpill · ESP32-C3<br/>sensors · LEDs"]
```

| Rule | Decision |
|---|---|
| No shut-off relay (D-062): the heater SSR is the only firmware-controlled switch; a stuck-on SSR is caught by the thermal backstop. The SSR input has a pull-down, so reset or crash = heater off | D-062, D-029 |
| Pull-downs on the heater SSR input, the solenoid module input and the pump speed input: reset or crash = all off | D-029 |
| FG304 `PWR_GND` (black) and `0V` (brown) **must never be connected together** | D-028 |
| FG304 `TACHO` is 0–5 V: divide before the STM32 | D-028 |
| High-temperature terminations within reach of the boiler (ceramic blocks or high-temp crimps; no WAGO, no solder on fuses) | D-026 |
| One 24 V PSU; logic 5 V comes from a **non-isolated** buck, so logic GND = PSU − = FG304 black. Star ground at PSU −; chassis earth is protective earth only, never a signal return | D-028, D-051, D-071 |
| The PSU branch has its own **T3.15A 250 V time-lag** fuse on Line, after the rocker; the heater's thermal fuse (D-066) never covers it. The PSU is Class II and has no earth terminal; protective earth still goes to the chassis and boiler | D-071 |
| 5 V buck input behind a Schottky + 1000 µF hold-up (rides through short 24 V dips and buffers pump-side spikes); P6KE33A TVS across 24 V at the pump connector; ferrite bead + capacitors on the 5 V output; keep the buck and its loops away from the ADS1015, XDB401 lines and TC leads | D-071 |
| The ESP32-C3's 5 V feed has its own Schottky (cathode to the XIAO's 5 V pin), so USB power and the buck never feed each other | D-110 |
| Stranded wire into screw terminals is twisted or ferruled, **never solder-tinned** (solder creeps under the screw and loosens with heat cycling) | D-026, D-071 |
| FG304 `0V` (brown) is **left unconnected**, capped and insulated (connecting it to logic GND would join it to black) | D-051 |
| Every MCU/ADC input stays ≤ 3.3 V: **10 kΩ / 20 kΩ** for 5 V signals (TACHO, 5 V rail sense), **10 kΩ / 27 kΩ** only for the XDB401 (4.5 V max) | D-052 |

### 3.4 Safety layers

```mermaid
flowchart TB
  L1["1 · Control limits<br/>steam ≤ 155 °C · brew ≤ 10 bar"] --> L2
  L2["2 · Sensor plausibility<br/>open-TC detect · heating-rate check (L-09)"] --> L3
  L3["3 · Fault thresholds<br/>over-temp 165 °C · over-pressure 10.8 bar · dry-run · stall"] --> L4
  L4["4 · Detect and alarm<br/>stuck-SSR detection + IWDG<br/>(no relay: D-062)"] --> L5
  L5["5 · Hardware thermal<br/>170 °C manual-reset cutout + 184 °C fuse"] --> L6
  L6["6 · Hardware pressure<br/>relief valve 11.0 bar"]
```

Each layer assumes every layer above it has failed. Details and thresholds: §5.

### 3.5 Firmware and software layers

```mermaid
flowchart TB
  WEB["web/<br/>vanilla HTML/CSS/JS"] --> COP
  COP["firmware/coproc<br/>ESP32-C3 · esp-hal + Embassy<br/>Wi-Fi · BLE central · HTTP/WS · storage · OTA"] --> PROTO
  SCL["firmware/scale<br/>GaggiaScale · nRF52840"] --> PROTO
  PROTO["crates/proto<br/>message types · framing · versioning"] --> RUN
  RUN["firmware/machine<br/>Blackpill runner · <b>only crate importing embassy-stm32</b>"] --> CTRL
  CTRL["crates/control<br/>state machine · profiles · PID · estimators · safety supervisor<br/><b>no_std, hardware-free, host-tested</b>"] --> DRV
  DRV["crates/drivers/*<br/>embedded-hal traits only · mock-tested"] --> HAL["embassy-stm32 · embassy-nrf · esp-hal"]
  MODEL["crates/model<br/>plant models · host only"] -.->|drives| CTRL
  TOOLS["tools/<br/>sim runner · bench console · plotting"] -.-> MODEL
```

| Layer | May depend on | Must never |
|---|---|---|
| `crates/units` | `core` (optional `serde`) | Hold anything but unit types and their arithmetic: no conversions, no sensor knowledge (D-077) |
| `crates/control` | `proto` (types), `units`, `core` | Touch a peripheral, a HAL, or time sources directly (time is passed in) |
| `crates/drivers/*` | `embedded-hal`, `embedded-hal-async`, `embedded-io`, `units` | Import a chip HAL |
| `crates/model` | `units`, `core`, `libm` (`no_std`, D-078) | Ship in a production build; only the `sim` build runs it on the chip |
| `firmware/machine` | everything above + `embassy-stm32` | Contain control logic (wiring only) |
| `firmware/coproc` | `proto`, `esp-hal`, Embassy | Command an actuator directly; it can only send requests |
| `firmware/scale` | `proto`, `crates/drivers`, `embassy-nrf` | Depend on machine crates |

**Workspaces:** the root workspace holds the host-testable shared crates and the tools. Each firmware directory is its own workspace (different targets, different HAL versions) and refers to the shared crates by path. *Updated to current Embassy in P0 (D-015).*

**Links:**

| Link | Transport | Format |
|---|---|---|
| Blackpill ↔ ESP32-C3 | USART1, PA9/PA10 *(also the STM32 ROM bootloader port, which enables OTA reflashing; confirmed V-07)* ↔ ESP32-C3 UART1 (not GPIO20/21); 8N1, 115200 at bring-up, 1 Mbaud after P2.7; both ends on crystal clocks (D-079) | `postcard` + COBS framing + CRC-16, versioned |
| ESP32-C3 ↔ GaggiaScale | BLE GATT, custom service | Weight notify at sample rate; tare/timer commands |
| ESP32-C3 ↔ browser | HTTP + WebSocket on LAN, `gaggia.local` | JSON |
| Blackpill ↔ Mac | SWD + defmt RTT | Telemetry stream → CSV (tools) |

### 3.6 Machine state machine

```mermaid
stateDiagram-v2
  [*] --> SelfTest: power rocker on / reset
  SelfTest --> Fault: any check fails
  SelfTest --> Adjusting: pass
  Standby --> SelfTest: wake (phone · schedule · flick of either rocker)
  Adjusting --> AtBrewTemp: puck temp in band, boiler full
  AtBrewTemp --> Adjusting: out of band · top-up due
  AtBrewTemp --> Brewing: brew rocker off → on
  Adjusting --> Brewing: flick during a top-up
  Brewing --> AtBrewTemp: rocker off · target reached · timeout (L-15)
  Adjusting --> Flushing: brew rocker off → on
  Brewing --> Flushing: no puck (no pressure after ≈ 25 mL)
  Flushing --> Adjusting: rocker off · volume or time limit
  AtBrewTemp --> SteamHeat: steam rocker on
  Adjusting --> SteamHeat: steam rocker on
  AtBrewTemp --> HotWater: brew + steam rockers on together
  SteamHeat --> HotWater: brew rocker off → on
  Steaming --> HotWater: brew rocker off → on
  HotWater --> SteamHeat: brew rocker off · timeout (L-15)
  HotWater --> Adjusting: steam rocker off
  SteamHeat --> Steaming: steam pressure reached
  Steaming --> Adjusting: steam rocker off
  SteamHeat --> Adjusting: steam rocker off
  Adjusting --> Standby: idle 45 min
  AtBrewTemp --> Standby: idle 45 min
  SteamHeat --> Standby: idle 45 min
  Steaming --> Standby: idle 45 min
  Fault --> SelfTest: cause cleared + brew held 3 s

  state Brewing {
    [*] --> Running
    Running --> ShotEnd: rocker off · target reached · timeout
    ShotEnd --> [*]: pump stop → hold 2 s → solenoid release
  }
```

**D-086 (accepted 2026-12-18):** the brew rocker acts only on an off → on edge, so a rocker left on (after a fault clear, at boot, after a timeout) never moves water; the steam rocker is a level (a mode switch). Only `AtBrewTemp`, or a top-up in progress while in band (D-103), starts a shot, which enforces L-22. `Adjusting` replaces Heating and Cooldown: the temperature controller heats or waits, and the state says the machine isn't ready: puck temperature out of band, or boiler not full (D-103). Pre-infusion and extraction phases belong to the profile engine (P1.7). Steaming lasts until the steam rocker goes off. Idle = time since the latest rocker edge or state entry. A remote Standby request is accepted in Adjusting, AtBrewTemp, SteamHeat and Steaming. SelfTest only checks that the readings are sane (F09); L-11 then runs in every state with the heater off. A setting chooses what power-on does: heat (default) or Standby. Flushing rules: D-089.

**Every state → `Fault`** on any §5.2 fault condition (not drawn, for readability). In `Fault`: heater SSR off, pump at 0, solenoid released after L-20 (D-083), status LEDs show the fault code, and the reason is recorded.

| State | Notes | Heater | Pump · solenoid |
|---|---|---|---|
| Standby | Electronics awake, Wi-Fi up, ≈ 1–3 W | off | 0 · released |
| SelfTest | Sensor sanity only, a single valid reading of each (F09). | off | 0 · released |
| Adjusting / AtBrewTemp | In band: ±1 °C at the puck. Leaves AtBrewTemp above +2 °C at once (L-22), below −2 °C after 5 s *(tune P5)* | PID (brew) | 0 · released |
| Adjusting, while filling | Only while the boiler isn't full (D-103). Boiler sealed; ends at L-13 at the latest | off | 3 mL/s, at most 3 bar · released |
| Brewing | Profile engine active | PID + feed-forward | profile · **energized** |
| HotWater | Knob open. Knob closed: the pump slows to hold a low pressure *(set after V-10)*. Target temperature: a default and a custom setting (P6). Ends at L-15 | PID | low flow · released |
| SteamHeat / Steaming | 155 °C cap. Trapped water: L-17, D-088 | 100 % below target; pressure control | 0 · released |
| Flushing | Plain water, not logged as a shot. Ends with L-20. Volume limit: L-26; time limit: L-15 | PID + feed-forward | gentle, fixed flow · **energized** |

**Status LEDs (D-076, D-090):** three red LEDs behind the power, brew and steam rocker windows, each on or off. Blink timing is a named constant in `crates/control`.

| | Power | Brew | Steam |
|---|---|---|---|
| Standby | slow blink | off | off |
| Adjusting, too cold | on | off | off |
| Adjusting, too hot | on | slow blink | off |
| AtBrewTemp | on | on | off |
| Brewing, Flushing | on | on while in band | off |
| SteamHeat | on | off | off; slow blink when hot but full of water (L-17: "open the knob briefly") |
| Steaming, HotWater | on | off | on while steam is ready |
| Fault | all three blink the fault number (F03 = 3 blinks), pause, repeat; F04 stuck SSR overrides with a fast continuous blink (L-11) | | |

*Steam is ready* = pressure within 0.1 bar of target **and** the boiler hot enough to make that pressure; no longer ready 0.3 bar below target *(tune P6)*.

**Rocker mapping (stealth):** power = mains kill (hardware). Brew rocker = shot at brew temperature, flush otherwise. Steam rocker = steam mode. Both on = hot water. The steam knob stays fully manual and is never sensed.

### 3.7 Repository structure

```
Gaggia/                         ← git repository root
├── ROADMAP.md                  ← this document
├── README.md                   ← one-page overview + quick start
├── CLAUDE.md                   ← working rules for Claude sessions
├── Cargo.toml                  ← root workspace: shared crates + tools (host); Cargo.lock beside it
├── rust-toolchain.toml         ← pinned toolchain for every workspace (P0.6)
├── deny.toml                   ← cargo-deny: allowed licences and sources, all workspaces (CI)
├── .github/workflows/ci.yml
├── .gitignore                  ← target/, media/, secrets.local.toml, _to_delete/, hardware/datasheets/
├── secrets.example.toml        ← template; real file is git-ignored (D-006)
├── crates/
│   ├── units/                  ← canonical unit newtypes (D-077)
│   ├── proto/                  ← shared message types + framing
│   ├── control/                ← state machine, profiles, PID, estimators, safety
│   ├── model/                  ← plant models (no_std; on-chip only in sim builds, D-078) · boiler thermal model, hydraulics, steam saturation (P1.10; values wait for P3.4 and P4)
│   └── drivers/                ← max6675, ads1015, xdb401, fg304 (stubs until P2.2); io (boundary traits) planned, P2.2
├── firmware/
│   ├── machine/                ← Blackpill runner (own workspace)
│   ├── coproc/                 ← ESP32-C3 (own workspace)
│   └── scale/                  ← GaggiaScale (own workspace, full history preserved); its drivers: hx711, load-cell; nau7802 planned, P8.6
├── web/                        ← admin + guest UI (embedded into coproc) · planned, P7
├── tools/
│   ├── sim/                    ← scenario runner (scenarios are cargo tests) · P1.11 in progress
│   ├── console/                ← bench console: Mac browser over RTT, logs to CSV (D-075) · planned, P2.6
│   ├── plot/                   ← plotting scripts · planned, when first needed
│   ├── check_decisions.py      ← §13 ↔ docs/decisions/ check (CI)
│   ├── check_limits.py         ← §5.2 ↔ crates/control/src/limits.rs check (CI); tests in test_check_limits.py
│   ├── crc_hd.py               ← CRC Hamming distance by data-word length (D-080)
│   └── pump_slip.py            ← FG304 slip model from the datasheet curves (V-19)
├── docs/
│   ├── decisions/              ← D-### records
│   ├── machine/                ← control design, technical reference, decisions queue (the one file for decisions waiting on the owner); planned: pinout (P2.1), plumbing (P4.12), electrical (P5.1), commissioning (P5.4)
│   ├── scale/                  ← GaggiaScale technical reference + user guide
│   └── reference/              ← bench equipment, parts, orders, stock Gaggia wiring
├── hardware/
│   ├── cad/                    ← 3D parts (ASA/PETG)
│   ├── schematics/             ← KiCad (P5.1); stock-operation/ = stock machine states (D-073)
│   ├── test-rig/               ← legacy pressure tester source (reference)
│   ├── datasheets/             ← git-ignored (third-party copyright); README.md lists each file + source URL
│   └── images/
└── media/                      ← git-ignored: videos, large PDFs
```

---

## 4. Engineering standard

This standard is taken from GaggiaScale (formerly `ble-scale`), the project's best-executed codebase. It applies to every crate, document, and hardware change.

### 4.1 Layers

- **Logic is hardware-free.** All decisions (control, estimation, safety, UI state) live in `no_std` crates with no HAL dependency, and are tested on the Mac. Hardware crates only *wire* the logic to peripherals.
- **One interface per hardware boundary (D-077).** Example: GaggiaScale's `LoadCellAdc`, where swapping the HX711 for a NAU7802 means implementing one trait and nothing more. Boundaries with a conversion get a trait in `crates/drivers/io` that returns canonical units: `Thermocouple`, `PressureSensor`, `Tacho`, `PumpSpeed`. Plain digital I/O uses `embedded-hal` pins in distinct wrapper types, so one can't be wired in place of another: `HeaterSsr`, `Solenoid`, `Rocker`, `StatusLed`.
- **One canonical unit per quantity, converted in exactly one place (D-077).** Canonical units: **°C, bar (gauge), mL, mL/s, g, ms, rpm, W, J/K, W/K** (the last three for the plant model, P1.10), as newtypes in `crates/units` (`Celsius`, `Bar`, `Millilitres`, …), so mixing them is a compile error. A new unit is added to this list when code first uses it. The standard:
  1. Every sensor's boundary returns canonical units or a typed error.
  2. Raw → physical is **one pure function in that sensor's crate**, citing its datasheet page and taking calibration as a parameter; only that crate calls it.
  3. A general-purpose bus part (ADS1015) returns its electrical value; the sensor crate (`xdb401`) converts.
  4. Raw values may be logged; they never enter `crates/control`.
  5. Derived quantities (flow from speed and pressure, puck temperature) are estimators in `crates/control`, not conversions.
- **Readings and differences are different types.** `Celsius − Celsius = CelsiusDelta`; `Bar − Bar = BarDelta`; a reading ± a difference is a reading; two readings never add. Absolute pressure exists only inside the saturation function, which returns gauge `Bar` (D-077).
- **Time is an input.** Control code receives `now` as an argument, so it is deterministic and simulatable.

### 4.2 Filters, estimators and controllers

- **Model first.** Each filter or controller states, in its module docs, the model it assumes and why. Example: the GaggiaScale estimator is a scalar Kalman filter whose process noise is switched by a motion detector, so it's an EMA with *scheduled* smoothing.
- **Every tuning constant carries:**
  1. its value and unit
  2. **what was measured** to derive it (build, conditions, date)
  3. **how to re-derive it** if the hardware changes
- **Report uncertainty where it changes behavior.** A value is only displayed or acted on at the precision it actually has. Example: the scale shows a second decimal only when the estimate's 1σ ≤ 0.005 g.
- **Asymmetry is deliberate and documented.** Example: entering "moving" is instant, entering "settled" is slow, so a pour is never missed.
- **No magic numbers.** Every literal in control code is a named constant with the documentation above, or an `L-##` limit.

### 4.3 Tests

- **Tests are the spec.** Each test name states the behavior it checks: `the_decimal_point_never_moves`, `stuck_ssr_raises_alarm_within_deadline`, `guest_cannot_change_settings`.
- **Every driver has `embedded-hal-mock` tests:** bytes sent, values returned, fault paths, edge cases.
- **Every state transition in §3.6 has a test.** Every fault in §5.2 has a test asserting the safe state *and its deadline*.
- **Simulation scenarios are tests.** `tools/sim` scenarios run in CI with pass/fail criteria taken from the phase go/no-go checks.
- **Hardware tests** that can't run on the host are written as numbered procedures in the relevant technical reference, with expected results.

### 4.4 Technical references

Each subsystem has one technical reference (`docs/machine/technical-reference.md`, `docs/scale/technical-reference.md`). It's a build log written for future-you:

- **Hardware and toolchain specs,** with sources cited: `[Datasheet Table X, p.Y]` / `[Measured, date, conditions]`
- **Exact build and flash procedure**
- **Every real bug, as a full entry:** symptom → investigation → **root cause** → fix → commit hash. Examples: the scale's reset-loop bug and its shutdown-then-reboot (DETECT latch) bug.
- **Known limitations and open items,** kept current. A stale entry counts as a bug.

### 4.5 Code rules

- **No dead code.** Unused code is removed before moving on. A planned feature is a roadmap item, not commented-out code.
- **`unwrap`/`expect` only where impossibility is proven** and the proof is written in a comment; never on I/O in firmware.
- **Errors are typed and surfaced.** No silently ignored `Result` (for example, a failed flash write must be reported).
- **Integer overflow is never silent (D-081).** `firmware/machine` release builds keep `overflow-checks = true`: an unexpected overflow panics, and a panic resets the Blackpill to the safe state (§5.1 invariant 4). Where overflow is possible by design, use explicit `checked_` or `saturating_` arithmetic.
- **CI gates `main`:** `cargo fmt --check`, `cargo clippy -D warnings`, host tests, sim scenarios, a firmware build for each target, and `cargo-deny` (known security problems, licences, sources).
- **Commits** use prefixes: `feat(control):`, `fix(scale):`, `docs(roadmap):`, `test(drivers):`, `chore:`.
- **Secrets are never committed** (public repository): Wi-Fi credentials, admin PIN or password, anything identifying the home. They go in the git-ignored `secrets.local.toml` (D-006).

### 4.6 Persistence

- Every stored record has a **magic number, schema version, payload, and CRC-32.** Unknown versions are migrated or rejected, never misread.
- Flash writes happen only on an explicit save. A wear budget is written down for each record type.
- Settings are exportable and importable as one file (D-042).

---

## 5. Safety

> ⚠️ **Mains voltage.** All AC work is done with the machine unplugged. The first heat-ups after any mains change are supervised (D-050).

### 5.1 Safety invariants

These must hold in every state, in every build, including `sim` and test modes on real hardware:

1. **The heater SSR can only be commanded on when:** no fault is latched **and** the boiler thermocouple is valid **and** the state allows heat.
2. **The pump can only run when:** no fault is latched **and** the state allows flow **and** the commanded pressure is ≤ L-01.
3. **The heater SSR is commanded off on:** any fault, entering Standby, a watchdog reset, and before self-test passes. A heater that keeps heating anyway is a stuck SSR (L-11): alarm, and the thermal backstop (D-062) is the disconnect.
4. **Reset or brown-out of the Blackpill leaves:** heater SSR off, pump at 0, solenoid released. This is guaranteed by hardware pull-downs plus the IWDG.
5. **Nothing from the ESP32-C3 can bypass 1–4.**
6. **Fault conditions latch.** Clearing requires the condition to be gone **and** a deliberate local action: the brew rocker switched off → on after the fault latched, then held on 3 s (D-083). Faults cannot be cleared remotely.

### 5.2 Limits and thresholds (normative)

Initial values: a value marked *(tune)* is finalized in the named phase and the change is logged here.

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Limit | Value | Action / type |
|---|---|---|---|
| L-01 | Brew pressure ceiling | **10.0 bar** | Control clamp |
| L-02 | Over-pressure fault | Pump running: > **10.8 bar** for 200 ms. Pump stopped (command 0 and no tacho edges): > **11.6 bar** for 200 ms, so the relief valve can release expanding water (D-088) | Pump 0, heater off, latch |
| L-03 | Relief valve | **11.0 bar** ±0.3 | Mechanical |
| L-04 | FG304 absolute discharge maximum | 12 bar | Manufacturer, design constraint. Never exceeded, tests included; the unmodified stock machine is exempt (D-087) |
| L-05 | Steam pressure target | **2.0 bar** default, settable 1.0–2.5 bar *(tune P6)* | Control |
| L-06 | Boiler temperature cap (steam) | **155 °C** | Control clamp; also in the safety supervisor's gate (D-083) |
| L-07 | Over-temperature fault | > **165 °C** on the boiler TC (D-063) | Heater off, latch, alarm |
| L-08 | Thermal fuse (one, inline) | **184 °C** | Hardware, one-shot |
| L-09 | TC implausible (heating-rate check) | Heater ≥ 50 % for 30 s and measured rise < 50 % of the boiler model's prediction; or reading frozen (no change) for 20 s with the heater ≥ 50 %. **Applies only while** the model predicts a rise of at least 5 °C over that window, pumped water and losses included. **Not while steam explains it:** in SteamHeat or Steaming, steam at the TC's temperature makes at least 0.5 bar and the measured pressure is within 1 bar of it (D-101). **Not while filling** in `Adjusting`, and the window starts over afterwards (D-104) *(tune P3, P6)* | Heater off, latch |
| L-10 | Boiler TC open (MAX6675 fault bit D2; D-064); frozen or slow readings caught by L-09 | any | Heater off, latch, immediately |
| L-11 | Stuck SSR | SSR commanded off, temp rise > 10 °C in 20 s *(provisional; set from the P3.2 logs)*. A healthy element coasts up by ≈ 6 °C in the placeholder model | Latch; pump 0; fast-blink alarm + phone notification "switch the machine off" (D-062) |
| L-13 | Dry run | Pumped volume > expected fill + 40 mL with pressure < 0.3 bar *(tune P4)*. **Applies only where an open group is ruled out:** while filling in `Adjusting` (boiler sealed, D-103), where the expected fill is the steam-used estimate (D-091) or 0 and the fault comes if the boiler isn't full by then, whatever the pressure; and in a shot once a puck has been recognized (D-101, V-27) | Pump 0, latch |
| L-14 | Pump stall / driver trip | Commanded ≥ 300 RPM, no tacho edge for 1 s | Speed 0 (manual: restart requires 0), latch |
| L-15 | Shot, flush and hot-water timeout | 120 s from the rocker. **To set later:** a volume limit for hot water, after the V-27 rig test (D-101) | End it; a new flick continues |
| L-16 | Steam water-injection budget | 80 mL per steam session | Unused in v1: no automatic injection (D-091). Re-derive first: the boiler holds only ≈ 100 mL (V-26) |
| L-17 | Trapped water or air (steam heat-up) | P > P_sat(T) + 1 bar | Keep heating to steam temperature (L-06 still caps); not "steam ready"; signal "open the knob briefly" (D-088) |
| L-18 | Watchdog | IWDG ≈ 250 ms | Reset → safe state (invariant 4) |
| L-19 | Auto-off | 45 min idle | Standby |
| L-20 | Solenoid release delay after pump stop | 2 s *(tune P5)* | Sequencing (FG304 manual) |
| L-21 | FG304 fluid temperature | ≤ 55 °C at max torque | Design constraint (check valve, D-016) |
| L-22 | Brew lockout after steam | Brew blocked until puck temp ≤ setpoint + 2 °C | Control |
| L-23 | Relief-valve self-test pressure cap | **11.6 bar** (L-02 suspended only inside this test); ramp ≤ 0.5 bar/s; boiler cold | Abort test, pump 0 |
| L-24 | Pump speed command cap (D-082) | **2800 rpm** *(tune P4.6)* | Control clamp in the safety supervisor; clipped, not latched |
| L-25 | Pressure reading invalid (D-083) | ADS1015 read error or XDB401 signal outside 0.5–4.5 V, continuously for **100 ms** *(tune P2)* | Pump 0, latch F11 |
| L-26 | Flush volume | **100 mL** from the rocker, the shot it may have started as included *(tune P5)* | End it; a new flick continues (D-089, D-101) |
| L-27 | Brew setpoint range (D-105) | **85 to 96 °C** at the puck *(check P3.4)* | Control: any other value, or one that isn't a number, is refused and the old setpoint stays |

*Retired, number not reused:* L-12, heater not heating. L-09 covers it (D-102).

### 5.3 Fault codes

Each fault maps to a blink code on the status LEDs (§3.6, D-076) and a reason string in the log.

| Code | Fault | Source |
|---|---|---|
| F01 | Over-temperature | L-07 |
| F02 | TC implausible: the boiler doesn't follow the heat. Check the fuse, the cutout and the thermocouple | L-09 |
| F03 | TC open / short | L-10 |
| F04 | Stuck SSR | L-11 |
| F06 | Over-pressure | L-02 |
| F07 | Dry run / empty tank | L-13 |
| F08 | Pump stall / driver protection | L-14 |
| F09 | Self-test failure | SelfTest |
| F10 | Internal (watchdog reset seen, settings CRC fail, …) | Runner |
| F11 | Pressure sensor fault | L-25 |

*Retired, number not reused:* F05, now F02 (D-102). The other faults keep their blink counts.

The status LEDs show the fault number as a blink count (§3.6, D-076).

---

## 6. Schedule

**Travel: Tennessee, 2026-12-23 → 12-29.** Expect about 10–15 h of laptop and travel-kit work (§7.10). Nothing in that week needs water, mains or the machine.

### 6.3 Weekly plan

| Week | Dates | Focus | Exit |
|---|---|---|---|
| 2 | Dec 15–21 | P2 drivers on the bench | Drivers mock-tested |
| 3 | Dec 22–29 | **Travel week:** P2 sim-on-target, bench console, web UI skeleton, KiCad, CAD | Sim-on-target 30-min run clean |
| 4 | Dec 30–Jan 4 | P3 shadow mode · P4 bench plumbing | Logged real data; plumbing pressurized |
| 5 | Jan 5–11 | P4 tuning · P5 prep | P4 go/no-go; harness + prints ready |
| 6 | Jan 12–18 | **P5 cutover** | **First espresso** |
| 7 | Jan 19–25 | P6 steam | P6 go/no-go |
| 8 | Jan 26–Feb 1 | P7 connectivity · P8 stretch | P7 go/no-go |
| 9 | Feb 2–8 | P9 hardening · P8 if time | **v1.0 tag** |

**Slack rule:** if a phase slips, the time comes out of P7/P8, never out of P3–P5 safety work.

---

## 7. Phases

Each phase lists: **goal · window · depends on · tasks · deliverables · go/no-go.**
A phase is complete only when every go/no-go row passes. A failed row is either fixed or deferred by a new decision.

---

### P0 — Reset & Foundation

**Closed 2026-12-12.** One repository with GaggiaScale's history, current toolchain, CI, parts ordered, decision records.

### P1 — Control core (host + simulation)

**Closed 2026-12-18 (D-106).** All control logic exists and is tested without hardware: messages, units, safety supervisor, state machine, temperature, pressure, steam, profiles, filling, fault detection, and 33 simulator scenarios. How it works: `docs/machine/control-design.md`.

**Values still to measure,** because the simulated machine uses placeholders:

| Values | Measured in |
|---|---|
| Temperature control, heating check (L-09), boiler model | P3.4 |
| Pressure and flow control, dry run (L-13), hydraulic model | P4 |
| Boiler filling | P5.16 |
| Steam | P6 |

---

### P2 — Drivers and sim-on-target

**Goal:** Every driver is proven on real parts on the bench. The real firmware runs on the Blackpill against the simulated machine.
**Window:** Dec 15–29 · **Depends on:** P0, P1 (types)

| ID | Task |
|---|---|
| P2.1 | Peripheral allocation (below). Pins go into `docs/machine/pinout.md` only when wired. Keep the MAX6675 chip selects high while the ROM bootloader runs (V-07) |
| P2.2 | Drivers with mock tests: `max6675`, `ads1015`, `xdb401` (pure math, ratiometric), `fg304` (speed by PWM duty, D-068; tacho capture); boundary traits in `crates/drivers/io` (D-077); rocker inputs (debounce logic in `crates/control`), outputs (heater SSR, solenoid module, status LEDs, D-076) |
| P2.3 | `firmware/machine`: Embassy tasks, IWDG (D-092), boot self-test, defmt telemetry, settings store (§4.6), including the power-on choice (heat or Standby) and the brew setpoint range (L-27); `sim` feature runs `crates/model` on-chip in place of sensors |
| P2.4 | Bench checks: TC in hot water against a reference thermometer; ADS1015 with AD3 voltages; tacho with an AD3 square wave. Setups: `bench.md` |
| | Pump speed voltage (PWM + RC) against the multimeter, its ripple on the scope (D-068) |
| | 5 V rail: ripple at the ADS1015 and worst-case current, Wi-Fi transmitting and LEDs on (V-16) |
| | XDB401 signal at 0 bar, under slight vacuum, and with the wire off (V-28) |
| | Status LED resistor and brightness behind a rocker window; direct GPIO or BSS138 low-side (D-076) |
| P2.5 | Heater SSR switching a ~1.3 kW resistive load (kettle) for 30 min |
| | Solenoid triac module with its RC snubber (§8.2 #25) on the real solenoid coil: confirm full release when off |
| P2.6 | **Bench console** `tools/console` (D-075): local browser page on the Mac over probe-rs RTT, for the real firmware or the sim-on-target |
| | Shows every telemetry channel, the state, faults and an event log with MARK; CSV export |
| | Commands, `bench` build only: STOP (always visible), pump speed, heater / solenoid / LED test outputs, start a service mode (P2.8, P2.9) |
| P2.7 | ESP32-C3 bring-up: `firmware/coproc` on hardware, UART link at 115200, link-quality counters on both chips |
| | Error-injection test with a written error model, which decides CRC-16 or CRC-32 (D-080); then 1 Mbaud, edges checked on the scope (D-079) |
| | The ESP32-C3 resends a request that gets no reply in time (every request is idempotent) and treats missing telemetry as link loss |
| P2.8 | **Relief-valve self-test** service mode (D-054): owner-only, started locally, boiler below 40 °C, steam knob closed, no portafilter; ramps to L-23, logs the opening pressure, pass = 11.0 ± 0.3 bar |
| P2.9 | **Calibration service modes** (D-075), each storing its result in settings (§4.6): pressure zero at rest; gauge cross-check points (D-061); PWM→RPM sweep; flow-table capture (RPM × bar → mL/s against weighed output). Startable from the console and, except flow capture, locally on the machine |

**Peripheral allocation (preliminary):**

| Function | STM32F411 peripheral | Notes |
|---|---|---|
| ESP32-C3 link | USART1 (PA9/PA10) | ROM bootloader port → OTA reflash (RX PA10 / TX PA9, AN2606; V-07) |
| Boiler TC + bead TC (measurement) | SPI1 + 2 CS | MAX6675 ×2 (read ≤ 4 Hz), read-only |
| Pressure ADC | I2C1 | ADS1015 @ 0x48 (A0 sensor, A2 5 V rail, A1 reserved) |
| Pump speed (FG304 SPEED_IN) | Timer PWM channel → RC low-pass (D-068) | Pull-down on the PWM pin: reset or crash = 0 V = pump stopped. R and C chosen and measured in P2.4 |
| Tacho | Timer input capture | 10 kΩ / 20 kΩ divider (5 V → 3.33 V), D-052 |
| Heater SSR · solenoid module | GPIO ×2 | Pull-downs |
| Rockers (brew, steam) | GPIO + EXTI ×2 | Debounced; low-voltage after rewiring |
| Status LEDs | GPIO ×3 | Red, on/off (D-076); drive chosen in P2.4 |
| Debug | SWD + RTT, NRST, 2 spare GPIO | 8-pin rear service connector (D-109) |

| Go/no-go | Target |
|---|---|
| Drivers | All mock tests pass |
| TC accuracy | ±1 °C vs reference at ~25 °C and ~90 °C |
| Pressure chain | Voltage→counts error ≤ 2 counts across 0.5–4.5 V |
| Pump speed voltage (PWM + RC) | Filtered mean ±10 mV of command; ripple recorded (D-068) |
| 5 V rail (D-071) | Ripple at the ADS1015 recorded; worst-case current within the TSR 1-2450E rating at the expected board temperature (V-16) |
| Tacho | RPM within ±1 % of injected frequency |
| Sim-on-target | 30-min scenario run, zero watchdog resets, control-loop jitter < 1 ms |
| Watchdog | Forced hang → heater SSR off within IWDG period (hardware observed) |
| SSR thermal | Heatsink temperature stable and within SSR rating after 30 min at ~11 A |
| UART link | 0 undetected corrupt frames in 10⁶ frames with injected errors |
| Bench console (D-075) | Against the sim-on-target: every channel plotted and logged at full telemetry rate; STOP sets pump speed to 0; requests outside limits refused by the Blackpill; exported CSV matches the RTT stream |

---

### P3 — Shadow mode and fit check

**Goal:** Real data from the stock machine, read-only and reversible, to fit the models. Physical layout settled. The machine is together and running, so all logging can run on it (D-070).
**Window:** Dec 30–Jan 4 · **Depends on:** P2

| ID | Task |
|---|---|
| P3.1 | Install sensors without changing stock behavior: M4 TC clamped to the boiler wall (Kapton-isolated); bead TC on the group (P3.7); XDB401 tee'd into the stock pump line. Logger: Blackpill → RTT → bench console (D-075). |
| P3.2 | Log: cold warm-up · idle cycling · ≥ 10 shots with the **basket probe** · ≥ 3 steam sessions incl. a **knob-closed steam heat-up** · back-to-back shots |
| | With them: boiler pressure in the warm-up and after each shot (V-24), and the temperatures where the brew and steam thermostats switch |
| | Stock pressure may exceed 12 bar (D-087) and the XDB401 ends there: fit the 0–14 bar reference gauge beside it and note the peak |
| P3.3 | Map temperatures during a long steam session: planned PSU, pump, fuse, controller, ESP32-C3 (D-110) and LED locations (V-16), the XDB401 body (V-02) and the reservoir water (V-22) |
| P3.4 | Fit `crates/model` parameters; tune the L-09 heating-rate thresholds; measure the stock puck offset; tune the temperature controller to the fitted model (D-096, D-106); check L-27's upper end against the offset (D-105) |
| P3.5 | Measure the chassis for CAD; place FG304, filter, PSU, controller, SSR and cutout; 8-pin service connector and, beside it, the ESP32-C3 with its USB-C reachable, each in a rear vent hole, 3D-printed (D-109, D-110); relocate the two vents |
| P3.6 | Document the stock wiring as found in `gaggia-stock.md`, from the photos already taken; inspect the crimps |
| P3.7 | **Group-head lag:** clamp the bead TC to the group during warm-ups and back-to-back shots; record how far the group trails the boiler once Ready (D-055) |
| P3.8 | **Wear-part survey.** Checklist and findings: `gaggia-stock.md`. Still open when the machine is next apart: boiler gasket and solenoid valve trails, end fittings of the braided hose, how the top-port thermostat mounts (§8.2 #17) |
| | The steam wand–boiler O-ring is a stopgap until P5.6a. Any reassembly passes a cold leak test (P5.10 method) before heat |

| Go/no-go | Target |
|---|---|
| Data logged | ≥ 1 cold warm-up, ≥ 10 shots, ≥ 3 steam sessions |
| Model fit | Simulated warm-up matches logged within 1.5 °C RMS |
| Temperature control, simulated with the fitted model (from P1, D-106) | Warm-up overshoot ≤ 1.0 °C; puck ±0.5 °C during a 30 s shot |
| Internal temperatures | All planned components within ratings at their locations (FG304 ≤ 40 °C ambient at max torque, or placement changed) |
| Reversibility | Machine stock-functional after every session |
| Layout | Placement drawing agreed |

---

### P4 — Hydraulics bench check

**Goal:** The final pump-side plumbing, assembled on the bench before it goes in the machine, is sanitized, leak-free, relief-valve set, calibrated, and the pressure loop has a first-pass tune; pump faults tested cold. The needle valve and reference gauge are for the rig only. Run through the bench console (D-075).
**Window:** Dec 31–Jan 9 · **Depends on:** P1, P2

```mermaid
flowchart LR
  T[(Bucket)] --> F[10 µm filter] --> P[FG304] --> CV[Check valve] --> X((Tee))
  X --> OPV[Relief 11 bar] --> T
  X --> PS[XDB401]
  X --> RG[Reference gauge]
  X --> NV["Needle valve<br/>(puck simulator)"] --> T
```

| ID | Task |
|---|---|
| P4.1 | Build the rig with final fittings; flush all plumbing **before** connecting the pump. The suction hose must not collapse with the inlet briefly blocked (D-065) |
| P4.2 | **Sanitize the FG304:** 80 °C water circulated ≥ 20 min, then discarded (FG304 manual, D-022) |
| P4.3 | Cross-check the pressure sensor against the reference gauge at 0, 3, 6, 9 and 11 bar (D-061). Only the zero offset is stored |
| P4.4 | Set the relief valve at 11.0 bar, then verify it with the P2.8 self-test (3 runs) |
| | Supervised: relief valve at full pump flow (V-21) |
| P4.5 | Check-valve hold test; measure its opening pressure (V-25) |
| P4.6 | Flow calibration table: RPM × pressure → mL/s vs weighed output |
| P4.7 | First-pass tune of the pressure and flow loops (final tuning on real pucks in P5.15); puck-erosion disturbance test (open the needle mid-shot) |
| P4.9 | Fault tests: empty bucket (L-13), tacho line cut (L-14), needle closed (L-01, L-02) |
| | Open outlet with no resistance, full and empty bucket: log pressure, speed command, tacho and supply current (V-27). Keep dry runs short: the pump must not run dry |
| P4.10 | FG304 supply current, Fluke in series on the 24 V feed (10 A range): start-up, steady 9 bar, needle closed toward L-02 (V-17); low-speed running at and below 300 RPM (V-18) |
| P4.11 | Compare the bench console with the 2026 ESP32 pressure tester; notes in `docs/reference/pressure-tester.md` |
| P4.12 | `docs/machine/plumbing.md`: the plumbing as built (fittings, materials, torque and sealant notes), linking §3.2 and the thread register |

| Go/no-go | Target |
|---|---|
| Pressure sensor vs reference gauge | Agree within the gauge's stated accuracy (±0.3 bar class), 1–11 bar |
| Relief valve opening | 11.0 ± 0.3 bar |
| Check valve | < 0.5 bar decay in 60 s from 9 bar, pump stopped |
| Flow estimate | ±10 % of weighed output, 2–9 bar |
| Pressure step 0→9 bar | Settles within ±0.2 bar in < 1.5 s, overshoot ≤ 0.5 bar |
| Erosion disturbance | Held within ±0.3 bar |
| Dry run | Detected per L-13; pump never exceeds L-01 with the needle closed |
| Bench console on the rig | STOP stops the real pump; calibration results land in settings and survive a reboot (D-075) |
| Pump supply current | Peak within the IRM-90-24ST rating at the P3.3 slot temperature, no PSU hiccup (V-17, D-071) |

---

### P5 — Cutover and commissioning → first espresso

**Goal:** One install session that turns the stock machine into GaggiaMod v1 and pulls dialed-in espresso.
**Window:** prep Jan 5–11 · cutover Jan 12–17 · **first espresso target Jan 14–17** · **Depends on:** P3, P4

**Prep (Jan 5–11):**

| ID | Task |
|---|---|
| P5.1 | KiCad schematic of the complete mains and low-voltage system (`hardware/schematics/`) |
| | `docs/machine/electrical.md`: wiring rules and noise practice (100 nF at every IC supply pin, one DC ground point, signal ground never joined to chassis earth). §3.3 owns its rules |
| P5.2 | Controller on perfboard in the redesigned ASA housing; harness with labeled connectors |
| P5.3 | Print all redesigned 3D parts in ASA/PETG (D-032) |
| P5.4 | `docs/machine/commissioning.md`: step-by-step cutover checklist with expected results |
| P5.6 | Rollback kit: bag and label the stock thermostat, wiring and pump |

**Cutover:**

| ID | Task |
|---|---|
| P5.6a | **Wear parts while the machine is open:** shower screen, boiler gasket, steam valve seals, steam wand–boiler O-ring; group gasket only if it no longer fits the precision basket |
| | Descale (lactic acid) and inspect the boiler inside (V-26, V-29) |
| P5.7 | Mains rework per schematic: 15 A thermal fuse on the stock bracket (ceramic blocks / high-temp crimps), 170 °C cutout in the top port (D-066), heater SSR, solenoid module, PSU; re-crimp every boiler connection |
| P5.8 | Plumbing: filter, FG304, check valve, tee (relief valve + XDB401), stock braided silicone hose (D-108) |
| P5.9 | Earth continuity and insulation check **before first power** |
| P5.10 | **Cold leak test** at 11 bar for 10 min, with the heater disabled |
| P5.11 | First power with the heater disconnected, through the bench console: I/O checks, rockers, LEDs, pump, solenoid |
| P5.12 | **Exercise every safety layer,** one at a time, watched in the bench console. Heater disconnected until step 7 |
| | (1) Forced panic and forced hang → all outputs off, F10 · (2) TC unplugged, F03 · (3) pressure sensor unplugged, F11 |
| | (4) Speed cap (L-24), then pump stall, F08 · (5) over-pressure, F06, then the relief-valve self-test on the cold installed machine (P2.8) · (6) dry tank, F07 |
| | (7) Over-temperature with a test build and a lowered threshold, F01 · (8) stuck SSR, F04, and TC implausible, F02, injected in test mode |
| P5.13 | Supervised first heat-up; tune the temperature loop on the real boiler |
| P5.14 | **Puck-temperature calibration** with the basket probe (bead TC on channel 2, temporarily) |
| P5.15 | First shots, logged; dial in the default profile, then pre-infusion and profile variants (D-075); final pressure and flow tuning |
| P5.16 | Tune boiler fill management on the machine (D-085): check speed, pressure-rise threshold, top-up interval; record the first leak-rate baseline |
| P5.17 | **Solenoid hold (L-20):** 0.5, 1, 2 and 4 s after the pump stops, three shots each; weigh the puck, note taste. Try releasing as soon as the tacho reports stopped |
| P5.18 | **Relief valve in a normal warm-up (D-088):** log where it opens; start shots with the boiler at that pressure and check that the puck isn't disturbed |
| P5.19 | **Pump leakage check:** boiler cold, heater disabled, steam knob as the restriction; weigh the water at 3, 6 and 9 bar against the P4.6 table. Repeat about every 6 months |
| P5.20 | Auto-off on the real machine: one full 45 min wait, one Standby request |

| Go/no-go | Target |
|---|---|
| Earth continuity | < 0.1 Ω chassis → plug earth |
| Insulation | No measurable mains-to-chassis leakage (MΩ range) |
| Cold leak test | No drips; < 0.2 bar drop in 10 min at 11 bar |
| Safety layers | Each exercised once; correct fault code and safe state |
| Puck temperature | ±0.5 °C of setpoint through a 30 s shot, 3 consecutive shots |
| Pressure tracking at 9 bar | ±0.2 bar |
| Espresso | 5 dialed-in shots worth drinking (subjective, logged) |
| Shot start | No puck disturbance with the boiler at relief-valve pressure (D-088) |
| FG304 brown wire | Capped and insulated; black-to-brown continuity reads open (D-051) |
| Rollback kit | Bagged and labeled |

---

### P6 — Steam

**Goal:** Strong, sustained, safe steam; hot water; clean return to brewing.
**Window:** Jan 19–25 · **Depends on:** P5

| ID | Task |
|---|---|
| P6.1 | Tune steam pressure control (L-05) and the 155 °C cap |
| P6.2 | Steam-used estimate and refill hint; decide whether automatic injection is needed (D-091) |
| P6.3 | Steam heat-up with a full boiler: trapped-water signal on the steam LED (L-17, D-088) |
| P6.4 | Steam → brew: cooling time on its own and with a manual flush |
| P6.5 | Hot water: low-pressure hold with the knob closed; default and custom temperature |
| P6.6 | Status LED patterns for all states and faults (D-090) |

| Go/no-go | Target |
|---|---|
| Continuous steaming | Pressure ≥ target − 0.3 bar for 45 s |
| Knob closed in steam mode, 15 min | Max temperature ≤ 155 °C; pressure held by the relief valve, ≤ 11.6 bar; no fault |
| Boiler water | Refill hint appears before the steam weakens |
| Steam → brew | Ready within an agreed time with a cooling flush (measured, recorded) |
| Milk | Latte-art-quality microfoam in a 600 mL pitcher (subjective) |

---

### P7 — Connectivity

**Goal:** Phone and tablet features layered on top, with zero effect on standalone operation.
**Window:** Jan 26–Feb 1 · **Depends on:** P5

| ID | Task |
|---|---|
| P7.1 | `firmware/coproc`: Wi-Fi provisioning via its own setup access point; mDNS `gaggia.local` |
| P7.2 | HTTP + WebSocket server; live status stream |
| P7.3 | `web/` (vanilla, single bundle): status · profiles editor · settings · shot log · export/import |
| P7.4 | **Roles:** owner (login, everything) · approved devices (warm-up, profiles, logs) · guests *(v1.1)*. **No remote brewing for anyone** (D-044). |
| P7.5 | *(v1.1)* Guest NFC sticker (NTAG) → guest page + "pull the perfect shot" guide written from P5 dial-in notes |
| P7.6 | Time sync (NTP via Wi-Fi); schedules *(v1.1)*; remote wake with boiler-fill check |
| P7.7 | Shot log ring buffer (≈ 200 shots) with CSV export |
| P7.8 | OTA: ESP32-C3 dual-slot with auto-rollback; Blackpill through its UART ROM bootloader, with the C3 driving BOOT0 and NRST (V-07) |
| P7.9 | Nexus 7: Fully Kiosk as default launcher, pointed at `gaggia.local` |
| P7.10 | **Ready notification (D-084)** on the channel chosen before P7; the same channel carries the D-062 stuck-SSR alert |
| P7.11 | **Reminders (D-094)** and shot approval for learning (D-093) |

| Go/no-go | Target |
|---|---|
| Standalone regression | Full P5/P6 behavior with the ESP32-C3 unplugged |
| Roles | Tests prove guests and devices cannot change settings or brew |
| Scheduled warm-up | Ready within ±2 min of the scheduled time |
| OTA | 10 updates per chip incl. a deliberately broken image → automatic rollback |
| Shot log | 200 shots stored; CSV opens in a spreadsheet |
| Settings | Export → factory reset → import restores identical behavior |

---

### P8 — GaggiaScale (stretch, except the fixes)

**Goal:** An accurate standalone scale that also connects to the machine.
**Window:** fixes any time; integration Jan 26–Feb 8 · **Depends on:** P0 (fixes), P7 (BLE link)

| ID | Task | Tier |
|---|---|---|
| P8.1 | Persistence: add schema version + CRC-32; surface flash-write failures (§4.6) | Required |
| P8.2 | `embedded-hal-mock` tests for the HX711 driver (shift-in, sign extension, gain pulses, power-down) | Required |
| P8.3 | Split `runner/src/main.rs` (831 lines) into task modules | Required |
| P8.4 | Move `load-cell` and `hx711` into `crates/drivers/` | Required |
| P8.5 | Accuracy: OIML **M1 500 g** reference weight; insulating pad against portafilter heat; decide on the 200 g cell (workflow change, D-047) | Stretch |
| P8.6 | NAU7802 driver + **A/B test vs HX711** on the same cell and mechanics; choose by data | Stretch |
| P8.7 | One-OLED UI details | Stretch |
| P8.8 | BLE GATT service; ESP32-C3 central; weight relayed to the Blackpill | Stretch |
| P8.9 | Stop-at-weight: predictive cut-off, final weight = weight now + flow × measured drip lead time (from P1.9). Needs P8.8 | Stretch |
| P8.10 | Bring the firmware to §4: a written proof for every `unwrap`/`expect`, or remove it; no ignored `Result` (display flush, input queue, ADC park, `ui.rs` writes) | Required |
| P8.11 | **Do this first.** Bug: a backwards calibration gives a negative slope; zero tracking then panics and resets the scale. Use the size of the slope, move zero tracking into `app`, add a test | Required |
| P8.12 | Never show or send a weight that isn't live: time out when the ADC stops, flag readings at its limits, say when the fallback calibration is in use, add a watchdog. Before P8.8 | Required |

| Go/no-go | Target |
|---|---|
| A/B report | Written; chip chosen by measured noise and drift |
| Accuracy | ±0.1 g at 18 g and 36 g vs M1 weights |
| Thermal drift | ≤ 0.2 g over a 40 s shot with a hot cup |
| BLE latency | p95 ≤ 150 ms; reconnect ≤ 3 s |
| Stop-at-weight | ±0.5 g of target over 10 shots |

---

### P9 — Hardening and v1.0

**Goal:** Prove it, document it, tag it.
**Window:** Feb 2–8 · **Depends on:** P6, P7

| ID | Task |
|---|---|
| P9.1 | Stress session: 30 shots + 3 steam sessions |
| P9.2 | Fault-injection campaign on the installed machine (all of §5.3 that can be safely induced) |
| P9.3 | All §14 documents current; technical references updated; KiCad matches as-built |
| P9.4 | Retrospective → v1.1/v2 plan (PCB) as a roadmap MINOR revision |
| P9.5 | Tag `v1.0.0` |

| Go/no-go | Target |
|---|---|
| Stress session | Zero unexplained faults |
| §1.4 definition of done | All checked |

---

### 7.10 Travel week kit (Dec 23–29)

**Bring (carry-on):** MacBook · Blackpill + WeAct debugger + USB cables · XIAO ESP32-C3 + antenna · **Analog Discovery 3** (scope, logic analyzer, signal source) · breadboard + jumpers · small multimeter · MAX6675 + spare TC · ADS1015 · 3 red LEDs + resistors · optional: nRF52840 + NAU7802 + load cell, USB-C soldering iron. Battery packs in the carry-on.

**Leave home:** FG304, 24 V PSU, anything mains, plumbing, XDB401.

**Work plan:** finish P1 scenarios · P2 sim-on-target · bench console (`tools/console`) against the sim · `web/` skeleton against simulated telemetry · KiCad schematic draft · CAD redesign in Fusion 360.

---

## 8. Parts and procurement

### 8.1 In hand

| Part | Notes |
|---|---|
| STM32F411CEU6 Blackpill (WeAct v3.1) + WeAct Mini Debugger | Controller |
| XIAO ESP32-C3 + U.FL antenna | Co-processor |
| Fluid-o-Tech FG304XD0PT10000 | **Food-certified (NSF)**; 300–5000 RPM; 0.3 mL/rev; 12 bar max. Model code: 316L housing (X) · **2× 1/8" NPT female ports (D)** · no internal relief valve (0) · PEEK gears, 120 °C (P) · PTFE static seals (T) |
| XDB401, 0–1.2 MPa, 0.5–4.5 V | Pressure |
| ADS1015 | Pressure ADC |
| DAC module(s) | Not used in v1; upgrade path for pump speed (D-068, V-04) |
| ZGT-40DA SSR + heatsink | Heater; preconditioned |
| KSD301 thermal switch, 185 °C, 10 A | Spare. **Never** in the heater feed: 10 A is below the heater current, and it trips at the fuse temperature (D-066) |
| Relief valve, brass, adjustable | From another espresso brand; previously opened at ~12 bar → reset to 11 |
| M4 K-type thermocouple, **ungrounded** (verified) | ×1 |
| 184 °C thermal fuses, 10 A | **Never** in the heater feed: below the heater current (V-01) |
| Fittings | Final fitting set per D-065 |
| WS2812B addressable LEDs, SN74AHCT125N level shifters | Only for the RGB backlog item (D-076) |
| Bench supplies | SPD1168X (analog), Tacklife MDC01 (`bench.md`) |
| Nexus 7 (2013), LineageOS 14.1, Fully Kiosk | Tablet |
| MAX6675 board · Songle relay board (10 A) · RobotDyn AC dimmer (triac, 1 A) | TC amplifier (D-058) · test rig only · solenoid switch (D-059) |
| Logic and driver stock: BSS138 (SOT-23, ×100) · IRLZ44N / IRFZ44N · PC817 · ULN2003/2803 · LM324/339/358/393 · NE555 · 74HC/74LS assortment · LP5907 LDO | Heater SSR input driven through a BSS138 low-side switch from 5 V (ZGT-40DA input wants > 3 V with margin) |
| NFC stickers · 500 g test weight (uncertified) · ASA/PETG filament | Weight: check against a second scale before trusting it to ±0.1 g |
| GaggiaScale hardware: nRF52840 (nice!nano clone), HX711, NAU7802, 1 kg cell, SSD1306 | Scale |
| Eureka Atom 65, precision basket, WDT, old 58 mm basket | Prep / basket probe |
| Bench: Siglent SDS1104X-E, Analog Discovery 3, multimeter | Setups: `bench.md` |

### 8.2 Parts: what each one must be

Order status, supplier and price: `docs/reference/orders.md`. Threads on the rig are 1/8" NPT (D-057). "Before fitting" is checked on the part itself. Missing numbers were dropped parts.

| # | Part | Requirement | For |
|---|---|---|---|
| 1 | Check valve | 316 stainless, spring poppet, EPDM or FKM seat (not NBR), 1/8" NPT male × male; opens at 1–5 psi; ≥ 300 psi, ≥ 120 °C | P4 |
| 2 | Needle valve, rig only | Stainless or brass, ≥ 20 bar, fine low-flow control; 1/4" NPT with a reducer to 1/8" NPT | P4 |
| 3 | Inlet filter | Large area, in the tank, barb to suit the suction hose. The sintered one in hand has no known micron rating (accepted) | P4 |
| 4 | Reference pressure gauge | 0–200 psi (0–14 bar), glycerin-filled, 1/8" NPT, ±2 % class (D-061) | P4 |
| 5 | Thread paste for NPT joints | NSF-61 (drinking water); never inside the pump | P4 |
| 6 | Stock braided silicone hose | Every hose (D-108). Identify its end fittings (P3.8) and adapt only where they meet 1/8" NPT. New OEM hose if worn | P4, P5 |
| 6a | XDB401 adapter | 1/8" NPT male × G1/4 female, flat face. Seal with the O-ring or a bonded washer; no paste on the G thread | P4 |
| 6b | Spring hose clamps | Stainless, sized to the braided hose on its barb. **Before fitting:** those in hand (11–13.5 mm) were bought for another hose | P4 |
| 7 | MAX6675 boards, 2 | Boiler TC and bead TC (D-060). No spare (accepted) | P2, P3 |
| 8 | Bead K-type TC | Exposed junction, 30 AWG, insulation ≥ 260 °C, 1–2 m. Measuring only: basket probe and group lag | P3, P5 |
| 13 | 5 V buck, Traco TSR 1-2450E | Non-isolated, 7–36 V in, 5 V 1 A (D-071). On the logic board, away from boiler and PSU: derates above 61 °C | P2 |
| 14 | Wear parts (Classic Pro) | Shower screen, boiler gasket, steam valve seals, steam wand–boiler O-ring of the right size and material | P5.6a |
| 15 | 24 V PSU, Mean Well IRM-90-24ST | 24 V 3.75 A, potted, Class II, screw terminals (D-071). **Before fitting:** label reads 80–305 VAC and UL62368-1 (V-16) | P5 |
| 16 | Thermal fuse | 184 °C / **15 A**, marked so, on the stock bracket (D-066). One fitted, one spare | P5 |
| 17 | Manual-reset cutout | KSD301, M4, NC, 170 °C, ≥ 16 A / 250 V (D-066). **Before fitting:** marking reads 170 °C and 16 A; lowest trip point is above 155 °C (L-06) | P5 |
| 18 | Mains wiring kit | Ceramic terminal blocks, high-temp crimps, fiberglass sleeving, 14–16 AWG wire ≥ 150 °C. **Before fitting:** the blocks clamp that wire firmly | P5 |
| 19 | Perfboard, connectors, standoffs | Labeled harness | P5 |
| 25 | RC snubber for the solenoid module | Used as supplied (D-067); values in `parts.md`. Upgrade: C1 as 0.1 µF X2, ≥ 275 VAC | P2 |
| 26 | PSU branch fuse, Bel 5HT 3.15-R | 5 × 20 mm ceramic, 3.15 A 250 VAC. **Before fitting:** marked time-lag (V-16) | P5 |
| 27 | Holder for #26, Littelfuse 01500274Z | Inline, enclosed, 350 V 10 A. Cool end of the slot, short leads: their temperature rating is unknown | P5 |
| 28 | Schottky diode 1N5819, 2 | 40 V 1 A: hold-up in front of the 5 V buck (D-071); ESP32-C3 5 V feed (D-110) | P2 |
| 29 | Hold-up capacitor, Panasonic EEU-FR1H102 | 1000 µF 50 V 105 °C, at the buck input. Kit capacitors (16–25 V) never go on 24 V | P2 |
| 30 | TVS diode, P6KE33A | 28.2 V standoff, 45.7 V clamp, across 24 V at the pump connector | P4 |
| 31 | Ferrite bead, Laird 28C0236-0EW-10 | ≈ 1 kΩ at 100 MHz, 5 A, on the 5 V output; then 47–100 µF, and 100 nF per IC | P2 |
| 32 | Status LEDs, 3, with resistors | **Red**, single colour (D-076), to fit behind the rocker windows; temperature rating checked in P3.3 (R-03) | P2 |

*Optional:* #23 inch thread-pitch gauge with 27 TPI · #24 bottomless 58 mm portafilter with Classic lugs, for dialing in.

---

## 9. Verification checks

Open checks are answered by a measurement or an inspection. Methods and what is known so far: `docs/reference/bench.md`.

| #&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Open check | Passes when | When |
|---|---|---|---|
| V-02 | XDB401 body temperature in steam mode (rated −40 to 105 °C) | ≤ 105 °C | P3 |
| V-04 | DAC model and output range | Only for the DAC upgrade (D-068) | — |
| V-08 | XIAO ESP32-C3: is there an antenna selection bridge? | "U.FL only", or bridge set to external | P2 |
| V-10 | Hot water on the stock machine: which rockers, pump and solenoid | Matches state 7 in `gaggia-stock.md` | P3 |
| V-16 | 24 V and 5 V supply: markings, 5 V ripple and current, clean start, temperature | Within the IRM-90 and TSR ratings | P2, P3.3 |
| V-17 | Pump supply current: start, steady 9 bar, choked (≈ 1–1.5 A expected) | Within the derated IRM-90; if not, the owner decides on a speed cap | P4.10 |
| V-18 | Pump at and below its rated 300 rpm: smoothness, tacho, flow | Smooth enough to start and stop; checks L-14 | P4.10 |
| V-21 | Relief valve at full pump flow (2800 rpm, cold water). Supervised; stop at 11.7 bar on the gauge | ≤ 12 bar; if not, L-24 is lowered | P4 |
| V-22 | Reservoir water temperature over a long session | Near room temperature | P3.3 |
| V-24 | Boiler pressure in a cold heat-up with the check valve fitted | The relief valve releases it, no fault (D-088) | P3.2, P5.13 |
| V-25 | Check valve opening pressure (1–5 psi ordered) | Measured | P4.5 |
| V-26 | Boiler pressure rating and volume (≈ 100 mL is a published figure) | Rated for the ≈ 11 bar after warm-ups; if not, D-088 falls back to the steam knob | P5 |
| V-27 | Flushing or open wand against an empty tank: can pressure or pump effort tell them apart? | They can; if not, D-089's water check and volume limit stay | P4.9, P5 |
| V-28 | XDB401 signal at 0 bar, under slight vacuum, and with the wire off, against L-25's 0.5 V | A healthy sensor reads valid, a cut wire invalid. The owner approves any new edge | P2.4 |
| V-29 | Where the group and the wand draw from inside the boiler | Seen; only the simulator depends on it | P5 |
| V-30 | WeAct Mini Debugger: does its 3V3 pin supply power or only sense the target? | Known; until then the cable leaves 3V3 unconnected while the machine is powered (D-109) | P2 |

**Closed:** results that still matter. Evidence is in the document named.

| #&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Result | Evidence |
|---|---|---|
| V-01 | Heater draws 11.0 A at 120 V, 11.5 A at 125 V (22.0 Ω and 21.5 Ω in parallel) | `bench.md` |
| V-06, V-14 | Every port is 1/8" NPT; the XDB401 is 1/4" BSP, with an adapter | `parts.md` |
| V-07 | ROM bootloader on USART1: RX PA10, TX PA9 | `parts.md` |
| V-09 | One inline fuse in the common heater feed; the old ones blew because 10 A was too small | `bench.md` |
| V-13 | Pump fittings engage only ≈ 2 turns but held 20 bar static, the most allowed. Never tap the ports; refit rarely, with thread paste; support the fittings | `bench.md` |
| V-19 | Pump speed cap 2800 rpm (L-24, D-082) | `control-design.md` |
| V-20 | Blackpill crystals: 25 MHz HSE, 32.768 kHz LSE | `parts.md` |

Closed with nothing left to do: V-03, V-05, V-11, V-12, V-15, V-23.

---

## 10. Calibration register

| Item | Method | Redone in the machine (D-075) | Stored · phase |
|---|---|---|---|
| Pressure zero (+ ratiometric); gain = factory | Zero at atmosphere; gauge cross-check (D-061) | Zero: service mode at rest. Cross-check: needs a portafilter gauge | Settings (flash) · P4 |
| Flow slip table (RPM × bar → mL/s) | Weighed output on rig | Rig only; drift (pump wear) checked against weighed shots with GaggiaScale (P8) | Settings · P4 |
| Pump PWM duty → RPM | Tacho vs command sweep | Service mode, group open | Settings · P4 |
| Puck temperature offset | Basket probe vs side TC | In the machine | Settings · P5 |
| TC heating-rate thresholds | Shadow-mode logs vs boiler model | In the machine | Constants (L-09) · P3 |
| Boiler model parameters | Shadow-mode fit | In the machine | `crates/model` constants · P3 |
| Drip lead time (stop-at-weight) | Shots with scale | In the machine | Settings · P8 |
| Scale counts/gram, zero | M1 weight wizard | In the machine | Scale flash · P8 |
| Steam injection budget | Steam sessions | In the machine | Constant (L-16) · P6 |

---

## 11. Risk register

| #&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Risk | Mitigation | L / I |
|---|---|---|---|
| R-02 | Heater current exceeds the fuse rating → nuisance trips (V-01, V-09) | 15 A fuse (D-066); P5.7 re-crimps every boiler connection | M / M |
| R-03 | Internal heat exceeds FG304 / PSU / LED ratings | P3.3 temperature map; placement; ventilation; derating checked in V-16 (fallback supply: LRS-100-24) | M / H |
| R-04 | XDB401 over-temperature on the boiler side | V-02; if marginal, the owner decides how to move or shield it | M / M |
| R-05 | Hydraulic lock in steam heat-up causes faults or relief-valve venting | L-17 logic; observed in P3, verified P6 | M / M |
| R-06 | Stuck SSR | L-11 alarm + thermal backstop (D-062); never leave the power rocker on unattended until P7 notifications work | L / H |
| R-07 | Scope creep delays espresso | Scope tiers (§2); slack only from P7/P8 | M / H |
| R-08 | Embassy / esp-hal version churn | Pin versions in P0; CI builds every target | M / M |
| R-09 | Galvanic / dezincification over years | D-065 fittings; DZR / lead-free brass; annual inspection | L / M |
| R-10 | Mains wiring error at cutover | Schematic, checklist, continuity/insulation tests, supervised heat-up | L / H |
| R-11 | Fit inside chassis tighter than expected | P3.5 measurement before CAD | M / M |
| R-12 | BLE latency spoils stop-at-weight | Predictive stop; latency go/no-go in P8 | L / M |
| R-13 | Public repo leaks secrets | D-006 policy + `.gitignore` + review | L / H |
| R-14 | No stock baseline for the model fit, puck offset and group lag | Logged on the running machine before the cutover (D-070) | M / M |

*L = likelihood, I = impact.*

---

## 12. Backlog

| Item | Tier | Notes |
|---|---|---|
| Inlet vacuum sensor on spare ADS1015 channel | v1.1 | Empty tank / filter clog in ~200 ms; filter-change reminder (FG304 manual: clean at > 0.1 bar vacuum) |
| Backflush routine | v1.1 | Pump pulsing against a blind basket within L-01 |
| Flow-profile library + profile sharing | v1.1 | |
| Custom controller PCB | v2 | From the P5 KiCad schematic |
| Descale routine (lactic acid only; aluminium boiler) | v2 | |
| VL53L0X reservoir level | Backlog | Refill indication only |
| GaggiaScale grinder-dose calibration mode | Backlog | From GaggiaScale planned features |
| GaggiaScale auto-start timer on first drip | Backlog | |
| GaggiaScale 200 g cell + overload stop | Backlog | Waits for P8.5 |
| Usage-learned pre-heat schedule | Backlog | |
| Link UART reception by DMA + idle-line interrupt | Backlog | Only if P2.7 shows CPU load or latency needs it (D-079 link) |
| Stock mode (easter egg) | Backlog | A profile that follows the stock machine's recorded temperature and pressure curves, from the P3.2 logs. Every §5 limit still applies |
| "Insist" reminders | v1.1 | An overdue job blocks new shots until done or postponed a day; never flushing, cleaning, steam or hot water; only while the phone link works (D-094) |
| Maintenance routines chosen on the phone, started with the brew rocker | v1.1 / v2 | Backflush, descale. Cleaning with the rockers alone keeps working as on the stock machine |
| Flow-led shots | After P4.6 | Once pump leakage by pressure and speed is modeled |
| Refractometer support | Backlog | Optional TDS field in the shot log; extraction yield to compare profiles |
| Clean puck release | Backlog | Only if easy and the shot doesn't change |
| RGB status LEDs | Backlog | WS2812B + 74AHCT125 in hand; supersede D-076 if adopted |
| "Perfect shots only" setting | Backlog | Off by default. When on, a brew flick outside the brew band moves no water, so a loaded puck stays dry. Without it the machine advises and the user decides |
| Grind log | Backlog | In relative terms, "too coarse" or "too fine", judged from how the shot ran and tracked as the beans age |
| Bean record | Backlog | Roast, origin, date; suggested temperature and profile |
| Bag and hopper countdown | Backlog | Several open bags; near empty counts as empty; after long guest use it returns to the general default. An estimate with a steady allowance for grinder waste (from the grinder's maximum retention); never blocks a shot |
| Shot advice | Backlog | Such as "grind finer" or "use less coffee" |
| Live puck resistance and channeling alarm | Backlog | Pressure ÷ flow; a sudden drop during a shot is a channel |
| Shot comparison | Backlog | Same bean and age; repeatability scores; blind A/B tests, espresso only |
| Calibration per profile | Backlog | With a grind and dose guide |
| Drink presets | Backlog | The everyday default sits between espresso and cappuccino, with an 18 g double |
| Weight-based flow | Backlog | From the scale; checks the pump slip model |
| Best boiler fill for steaming | Backlog | Compare fill levels by steam time and recovery |
| Water test | Backlog | Once, against the current SCA target |

**Rule for every add-on:** it only adds. Remove it and the machine still works, fully calibrated. **Dropped:** a milk thermometer (the owner judges milk by hand).

### 12.1 Research notes for the backlog

From the 2026-12-14 review. "Studied" = a cited paper. "Practice" = common advice without strong evidence. Look for newer studies when a feature is built.

| Profile | What it does | Try it with | Basis |
|---|---|---|---|
| Flat 9 bar | Classic and simple | Medium to dark | Practice |
| Long, low pre-infusion → 9 bar (default) | Wets the puck evenly first | Most beans | Practice |
| Declining pressure | Eases off as the puck weakens | Medium, washed | Practice |
| Blooming | Wets, pauses about 30 s, then flows | Light; hard to dial in | Practice |
| Turbo | About 6 bar, coarser, fast | Light | Practice; a 2020 study supports coarser grinds [1] |
| Allongé | Very long, high flow | Light, floral | Practice, weak |

- **Grind:** too fine makes the flow uneven, and the yield drops and varies more. Studied [1].
- **Freezing:** colder beans grind finer and more evenly. Studied [2].
- **Temperature:** strongly affects taste in one espresso study [3]. The usual range is 88–96 °C [4]; lighter roasts are usually brewed hotter (practice).
- **Bean age:** very fresh beans release gas and often want longer pre-infusion (practice).
- **Water:** an older SCA target is about 150 mg/L dissolved solids, 68 mg/L calcium hardness, 40 mg/L alkalinity [5]. Versions disagree.

Sources: [1] [Cameron 2020](https://www.osti.gov/pages/servlets/purl/1973594) · [2] [Uman 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4834475) · [3] [PMC7022572](https://pmc.ncbi.nlm.nih.gov/articles/PMC7022572) · [4] [ZHAW](https://zhaw.ch/storage/lsfm/institute-zentren/icbt/analytische-chemie/analytische_technologien/coffee-excellence-center/zhaw-icbt-cec.woc.5driversofextraction.pdf) · [5] [SCA reprint](https://cdn.shopify.com/s/files/1/0561/9102/5336/files/water-standards.pdf) · Profiles: [Decent guide](https://decentespresso.com/profile_guide)

### 12.2 Path to cutting-edge control

The planned upgrades to the v1 models and controllers (D-097, G7). What each one is, its alternatives and its sources: `docs/machine/control-design.md`, *Model choices and alternatives*. Search for newer work before starting one.

**An upgrade is adopted only if** it beats the version it replaces on the same recorded shots and on the machine, it runs on the Blackpill in time, and the safety supervisor (§5) stays as it is. The simple version stays available as the fallback.

| Order | Upgrade | What it should improve | Waits for |
|---|---|---|---|
| 1 | Element preheat just before water flows | Shot temperature dip | P3.4 (D-096) |
| 2 | Boiler model with water layers instead of full mixing | How real the simulated shots are | P3.2 logs |
| 3 | Puck that compacts under pressure (poroelastic), and a water front during the fill | Simulated pre-infusion and flow | P5 shot logs |
| 4 | Trapped air in the pressure model | Behavior at low pressure | P4 rig data |
| 5 | Kalman filter for element, water and puck temperature, with a puck offset that follows the group | The real temperature, not the late sensor | P3.4 |
| 6 | Disturbance observer: estimates the puck's flow during the shot | Pressure control, live puck resistance, channeling | P4 compliance |
| 7 | Pump and scale combined into one flow estimate that also corrects pump wear | Flow accuracy over the years | P8 scale link |
| 8 | Learning from shot to shot | The dip that is left after preheat | 1, and a set of logged shots |
| 9 | State feedback (LQR) on the estimated temperatures | Temperature accuracy for little computing | 5 |
| 10 | Model predictive control (MPC), for temperature first, then pressure and flow | Plans ahead within the heater and pump limits | 5 and 6; compared with 9 |
| 11 | Physics model with a small learned correction (neural network or Gaussian process) | Errors the physics leaves behind | Many logged shots |

Active disturbance rejection (ADRC) is the alternative to 9 and 10 if the boiler can't be modeled well.

---

## 13. Decision log

This index is authoritative. The reasons, consequences and rejected alternatives of a decision marked **↗** are in its record, `docs/decisions/D-###.md`.

**Rule:** a new decision gets a record when its rationale is more than one line, in the same commit as its line here.

### Process

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Decision |
|---|---|
| D-001 | `ROADMAP.md` is the single source of truth; change control per §0.2 |
| D-002 | Engineering standard (§4) adopted from GaggiaScale |
| D-003 | Claude implements; Jesse owns design, edge cases, features, acceptance |
| D-004 | One repository at the top-level `Gaggia/` folder; per-target workspaces; GaggiaScale merged with history |
| D-005 | Superseded docs are deleted (git history keeps them) |
| D-006 | No secrets in git; `secrets.local.toml` is git-ignored |
| D-072 | Parts gate: every §8.2 row is ordered, in hand, not needed, optional, or deferred by the owner with a needed-by date. ETAs aren't tracked |
| D-095 | **Decisions queue**: important choices are written in `docs/machine/decisions-queue.md` when made. Accepted ones become a line here, with long reasoning in the document that owns the topic, and leave the queue |
| D-106 | **P1 closed with two targets moved to P3:** warm-up overshoot and puck temperature are judged with the fitted boiler model |
| D-107 | **The roadmap stays short and printable:** layout rules and what leaves the document, §0.2. Replaced decisions leave the log |

### Architecture

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Decision |
|---|---|
| D-007 | Blackpill is the sole control and safety authority; the coproc only sends requests |
| D-008 | Standalone-first: full function without phone, tablet or scale |
| D-009 | Stealth: stock rockers; power rocker stays the mains kill; brew/steam rockers become low-voltage inputs |
| D-010 | XIAO ESP32-C3 runs custom Rust firmware (esp-hal + Embassy) |
| D-011 | Shared `crates/proto`; postcard + COBS + CRC-16 over UART |
| D-012 | Connectivity after espresso (P7) |
| D-013 | Development order: host sim → sim-on-target → shadow mode → hydraulics bench check (D-075) → single cutover |
| D-014 | The STM32F411 has no DAC; the pump speed voltage comes from a filtered PWM (D-068) |
| D-015 | Toolchain and Embassy updated to current in P0 |
| D-049 | Single cutover, no interim temperature-only install |
| D-073 | **Stealth behavior follows the stock machine:** the stock states in `docs/reference/gaggia-stock.md` are the spec (rockers, where water goes, what a lamp means). A deviation needs its own decision |
| D-075 | **One bench console:** `tools/console` is the one Mac tool for testing and calibrating from P2 to P5, offline, over RTT. It only sends requests, in a `bench` build. Calibration lives in the firmware (P2.9) ↗ |
| D-077 | **Units and hardware boundaries:** canonical units in `crates/units`; each sensor's raw → physical conversion is one pure function in its own crate; boundary traits in `crates/drivers/io`. Details: §4.1 ↗ |
| D-078 | **The plant model is `no_std`,** so the same model runs on the host and on the Blackpill in `sim` builds. It never ships in a production build ↗ |
| D-079 | **Link UART:** 8N1; 115200 for bring-up, 1 Mbaud after P2.7; both chips on crystal clocks; ESP32-C3 on UART1, away from GPIO20/21; no hardware flow control ↗ |
| D-080 | **Link CRC:** 16-bit Koopman 0xD175, parameters in `crates/proto`. CRC-16 or CRC-32 is settled with the P2.7 error model ↗ |
| D-081 | Integer overflow is never silent: `firmware/machine` release builds keep overflow checks on, so an overflow resets to the safe state (§4.5) |
| D-110 | **The ESP32-C3 mounts in a rear vent hole** beside the service connector, USB-C reachable from outside. The two vent holes used are relocated. A Schottky in its 5 V feed keeps USB power out of the machine ↗ |

### Hydraulics

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Decision |
|---|---|
| D-016 | FG304 gear pump with a check valve between pump and boiler ↗ |
| D-017 | Pressure sensor and relief valve on the boiler side of the check valve |
| D-018 | Relief valve 11.0 bar; firmware brew ceiling 10.0 bar |
| D-019 | XDB401 0–1.2 MPa via ADS1015 with ratiometric 5 V correction |
| D-020 | 10 µm large-area inlet filtration (in-tank preferred) |
| D-022 | FG304 sanitized (80 °C, ≥ 20 min, discard) before food use |
| D-053 | FG304 DIRECTION is hard-wired forward; no reverse function ↗ |
| D-054 | The relief valve is tested by a firmware service mode (P2.8, L-23): the pump pressurizes it through the check valve ↗ |
| D-057 | Threads are measured, not assumed, and recorded in `docs/reference/parts.md`; adapters only where two standards meet ↗ |
| D-061 | The reference gauge is an independent cross-check, not a calibration standard; ±2 % class is enough. It also sets the relief valve (L-03) ↗ |
| D-065 | **Wetted path:** threaded metal fittings from pump to check valve to tee; hoses per D-108; stainless or plastic at the FG304 ports, no sealant into the pump; nothing new threads into the aluminium boiler ↗ |
| D-068 | Pump speed from a timer PWM through an RC low-pass filter, no DAC. Tops out near 3100–3300 rpm, which is enough. A pull-down keeps the pump stopped through reset ↗ |
| D-082 | **Pump speed cap:** at most 2800 rpm (L-24), for brewing at up to 10 bar and 3 mL/s. The relief valve stays the protection that needs no sensor ↗ |
| D-085 | **Boiler fill management:** with the solenoid closed, pump slowly until the pressure rises; the volume pumped is the water that was missing. The mL topped up per hour is the leak rate ↗ |
| D-087 | **Pressure never exceeds 12 bar, tests included** (L-04). V-21 stops at 11.7 bar on the gauge. Exception: the unmodified stock machine while its baseline is logged (P3.2) |
| D-088 | **The relief valve releases expanding water:** with the pump stopped, L-02 rises to 11.6 bar so the valve can open without a fault. For steam, the LED asks for the knob (L-17). Subject to V-26 and P5.18 ↗ |
| D-089 | **Flushing:** only a flick of the brew rocker moves water through the group. No pressure after ≈ 25 mL means no puck, so the start becomes a gentle flush. A volume limit applies (L-26) until V-27 ↗ |
| D-103 | **The boiler is kept full** in `Adjusting`: at every start, after steam, and as a top-up below 0.5 bar after 10 min without water. The brew LED means at temperature **and** full. L-13 latches F07 if filling fails. Tuned in P5.16 ↗ |
| D-108 | **Every hose is the stock braided silicone hose:** suction, tee to boiler, and returns. No PTFE tubing and no other silicone hose |

### Thermal, electrical and safety

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Decision |
|---|---|
| D-024 | Six-layer safety stack (§3.4) with stuck-SSR detection; the hardware last line is the thermal backstop (D-066) |
| D-025 | A fuse's current rating must exceed the measured heater current (15 A part, D-066) |
| D-026 | High-temperature terminations near the boiler (ceramic blocks / high-temp crimps); no WAGO, no soldered fuses |
| D-027 | The stock 3-way solenoid valve stays, with its own switch (D-059) |
| D-028 | Enclosed, certified 24 V PSU inside the machine (D-071); FG304 wiring rules in §3.3 |
| D-029 | Fail-safe defaults: pull-downs and IWDG |
| D-031 | v1 on perfboard; KiCad schematic before cutover; custom PCB in v2 |
| D-032 | All 3D parts redesigned in ASA/PETG |
| D-050 | Cold leak test before first heat; first heat-ups supervised |
| D-051 | FG304 `0V` (brown) stays unconnected: joining it to logic GND would join it to black, which the manual forbids ↗ |
| D-052 | Divider standard: 10 kΩ / 20 kΩ for 5 V signals, 10 kΩ / 27 kΩ for the XDB401; pressure resolution ≈ 8.2 mbar per ADS1015 count |
| D-055 | No permanent group-head sensor in v1. P3.7 measures the lag; a group TC comes in v1.1 only if it exceeds 2 °C at Ready ↗ |
| D-058 | MAX6675 for the boiler TC and the bead TC. It detects an open TC but not a short; L-09 and the cutout cover a low reading. MAX31855 stays an upgrade ↗ |
| D-059 | The solenoid is switched by the RobotDyn AC dimmer module, fully on or off. The Songle relay is **never** used for the heater: its 10 A is below the load ↗ |
| D-060 | **One boiler thermocouple** (ungrounded M4, side port) for control; the manual-reset cutout takes the top port (D-066). L-09 replaces a cross-check. Accepted gap: only the cutout catches a TC that slowly reads low ↗ |
| D-062 | **No shut-off relay.** The SSR is the only heater switch. A stuck-on SSR is detected and alarmed (L-11), but the disconnect is thermal: the cutout, then the fuse (D-066) ↗ |
| D-063 | L-07 (over-temperature) acts on the boiler TC only; the bead TC is never part of the safety path |
| D-064 | L-10 (TC open) acts on the boiler TC only; an open or absent bead TC never latches a fault |
| D-066 | **Thermal backstop:** one 184 °C / **15 A** fuse in the common heater feed, on the stock bracket; a **170 °C, ≥ 16 A, manual-reset** cutout in the top port. Never auto-reset: it would cycle a stuck SSR and hide the fault ↗ |
| D-067 | The solenoid RC snubber is used as supplied, though C1 isn't X2-marked: it sits in series with the coil, so a shorted C1 holds the solenoid on instead of shorting the line. Values: `parts.md` |
| D-069 | Early teardown to find the leak (done). Any reassembly passes a cold leak test (P5.10 method) before heat ↗ |
| D-070 | Stock baseline: the machine was reassembled to log data for the boiler model and the puck offset (P3.1, P3.2, P3.4) before the cutover |
| D-071 | **Power supply:** Mean Well IRM-90-24ST on its own mains branch with a T3.15A time-lag fuse; logic 5 V from a Traco TSR 1-2450E with hold-up and filtering. Rules: §3.3 ↗ |
| D-076 | **Status LEDs:** three red, on/off, behind the rocker windows. Patterns follow the stock lamps; Standby is a slow power blink; faults blink their number. RGB is a backlog item ↗ |
| D-083 | **Safety supervisor rules:** an invalid pressure reading latches F11 (L-25); a fault clears only by the brew rocker off → on, then held 3 s; in a fault the solenoid releases after L-20; faults don't survive a power cycle ↗ |
| D-090 | **LED additions**: brew LED blinks slowly while too hot; steam LED blinks slowly when hot but full of water, and is lit only while steam is really ready. A slow blink always means "not yet" |
| D-092 | **Crash handling**: the watchdog (L-18) starts before any output is enabled and is fed only after a full safety step; a panic resets at once; both latch F10 at boot. The panic message, or the last step started before a hang, survives the reset in RAM and is then stored and reported |
| D-101 | **When the heating and dry-run checks apply:** L-09 only while the boiler should clearly warm up and steam doesn't explain the readings; L-13 only where an open group is ruled out. Hot water has no volume limit until V-27, only L-15 ↗ |
| D-102 | **No separate check for a dead heater**: a dead heater, a loose TC and a stuck TC all look like a reading that ignores the heat, and wherever the boiler should clearly warm up, L-09 acts long before L-12's 90 s. F02 covers all three and means "check the fuse, the cutout and the thermocouple" |
| D-104 | **No heating check while filling:** L-09 pauses and its window starts over afterwards, because F02 latched on a healthy machine after a large cold refill. A TC that fails just before or during a fill is caught up to ≈ 15 s later |

### Control and behavior

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Decision |
|---|---|
| D-033 | Profiles mix pressure and flow phases in v1; default = flow-limited pre-infusion → 9 bar |
| D-034 | Flow estimated from tacho with a rig-calibrated slip table |
| D-035 | Brew temperature calibrated to the puck (basket probe) |
| D-036 | Heater feed-forward at shot start |
| D-037 | Steam is controlled on boiler pressure (default 2.0 bar), 155 °C cap, 100 % heat below target; no automatic injection in v1 (D-091) |
| D-038 | Shot end: pump stop → hold (L-20) → solenoid release (FG304 manual) |
| D-039 | Hot water mode retained |
| D-040 | Dry run: software detection in v1; inlet vacuum sensor v1.1; VL53L0X backlog |
| D-041 | Standby / Active modes; auto-off 45 min → Standby; remote and scheduled wake with fill check |
| D-042 | Settings in flash with version + CRC; export/import |
| D-043 | OTA for both chips with rollback; accessible SWD port |
| D-086 | **State machine:** `Adjusting` until the machine is ready, `AtBrewTemp` once it is. Only `AtBrewTemp` starts a shot; at any other temperature the brew rocker flushes. Rockers act on an off → on edge. Details: §3.6 ↗ |
| D-091 | **No automatic water injection in v1**: one 200 mL pitcher uses ≈ 18 g of steam, and the fill check refills before the next shot. The machine estimates steam used and suggests a refill; revisit after P6 |
| D-093 | **Who changes which number:** limits only through §0.2 and a new build; settings by the owner at any time; learned values are suggested, bounded, undoable and accepted by the owner. Only approved shots count. Grind advice also needs a weighed dose, like-for-like shots, the median of five and three that agree |
| D-094 | **Maintenance reminders:** backflush, descale (every 2 months), relief valve and pump leakage (6 months), fresh water after 2 weeks unused. They never block in v1. Descaling leaves water in the tank: the pump must not run dry |
| D-096 | **Shot temperature dip:** judged again once P3.4 has fitted the boiler model. If it's real, first heat the element just before water flows, then fill more slowly |
| D-097 | **Cutting-edge control is a long-term goal**: v1 ships simple, proven models and controllers; advanced ones follow in the §12.2 order, each adopted only when it measurably beats the version it replaces |
| D-098 | **Built-in profiles, starting values:** default = 2 mL/s at most 3 bar for 10 s, then a 3 s ramp to 9 bar at most 3 mL/s; flat = 9 bar at most 3 mL/s; flush = 3 mL/s at most 3 bar. They run until the rocker goes off (or L-15). Dialed in at P5.15 |
| D-099 | **Phase exits and hot water**: a phase's time counts from the start of the phase; volume and weight count from the start of the shot. Hot water uses the flush values (D-098) until V-10 is measured |
| D-100 | **Steam, starting values**: hot enough for steam = the boiler temperature makes at least the target less 0.5 bar; a refill is suggested after 40 g of steam (D-091), on the phone only (P7). Tuned in P6; P6.2 settles the 40 g |
| D-105 | **Brew setpoint range:** L-27, 85 to 96 °C at the puck, checked where the Blackpill takes the setting, whoever sends it (P2.3, P7). P3.4 checks that at 96 °C plus the puck offset the boiler stays below boiling |
| D-109 | **Rear service connector:** 8 pins: SWD with 3V3 and GND, NRST, two spare GPIO, a second GND. Keyed and covered, no actuator signals. 3V3 is never driven from both ends ↗ |

### Connectivity

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Decision |
|---|---|
| D-044 | Roles: owner (login), approved devices, guests via NFC sticker; **no remote brewing** for any role |
| D-045 | Shot logs on ESP32-C3 (~200, CSV); tablet is a browser only |
| D-046 | Time via NTP through the C3; schedules pause without it |
| D-084 | **Ready notification:** the ESP32-C3 tells the owner when the machine is ready, on the home network only; the stuck-SSR alert uses the same channel. Chosen before P7 from Home Assistant, Matter / HomeKit, self-hosted ntfy or a tablet chime |

### GaggiaScale

| ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Decision |
|---|---|
| D-047 | GaggiaScale = former `ble-scale`; one OLED; NAU7802 target chosen by A/B vs HX711; accuracy work first |
| D-048 | Scale ↔ machine via BLE GATT to the ESP32-C3; predictive stop-at-weight |

*Replaced, numbers not reused:* D-021 → D-065 · D-023 → D-058, D-060 · D-030 → D-076 · D-056 → D-057 · D-074 → D-075

---

## 14. Documentation map

Each fact has exactly one owner. Everything else links to it.

| Fact / topic | Owner document |
|---|---|
| Plan, scope, decisions index, limits, schedule, status | `ROADMAP.md` |
| Project overview, quick start | `README.md` |
| Decision rationale (long form) | `docs/decisions/D-###.md` |
| Control design: models, tuning, constants rationale | `docs/machine/control-design.md` |
| Machine build log, bugs, procedures | `docs/machine/technical-reference.md` |
| Decisions waiting on the owner. Rewritten each round; settled items move here | `docs/machine/decisions-queue.md` |
| Electrical design (mains + LV), wiring rules | `docs/machine/electrical.md` + `hardware/schematics/` (from P5.1) |
| Plumbing design, fittings, materials | `docs/machine/plumbing.md` (from P4.12); until then §3.2 and the thread register in `docs/reference/parts.md` |
| Pin assignments (only when wired) | `docs/machine/pinout.md` (from P2.1) |
| Cutover checklist | `docs/machine/commissioning.md` (from P5.4) |
| Message formats | `crates/proto` (rustdoc) |
| Part specs and datasheet citations, thread register | `docs/reference/parts.md` |
| Bench equipment, measurements, methods and evidence of the §9 checks | `docs/reference/bench.md` |
| Parts orders: supplier, price, dates; ETA only when it matters (D-072) | `docs/reference/orders.md` |
| Stock Gaggia operation and wiring (as found); stealth behavior spec (D-073); wear-part survey | `docs/reference/gaggia-stock.md` |
| 2026 pressure tester: reference and P4.11 comparison with the bench console | `docs/reference/pressure-tester.md` |
| GaggiaScale build log, design rationale | `docs/scale/technical-reference.md` |
| GaggiaScale usage | `docs/scale/user-guide.md` |
| Shot guide (guest page) | `web/` content (P7.5), sourced from P5 notes |
| Printable field reference | GaggiaMod Field Reference (Design artifact, 6 pages): derived from this roadmap and the datasheets; on any conflict, this roadmap wins and the sheet is corrected |

---

## 16. Glossary

| Term | Meaning |
|---|---|
| **AD3** | Digilent Analog Discovery 3: USB scope, logic analyzer, signal generator |
| **Basket probe** | Bead thermocouple in a modified basket under the shower screen; measures water temperature at the puck |
| **COBS** | Consistent Overhead Byte Stuffing: framing that makes message boundaries unambiguous on a serial line |
| **DZR brass** | Dezincification-resistant brass |
| **Feed-forward** | Acting on a known disturbance (shot start, flow) before the error appears |
| **GATT** | The BLE data model (services, characteristics) |
| **Hydraulic lock** | Pressure rise from expanding water in a full, closed boiler, not from steam |
| **IWDG** | STM32 independent watchdog: resets the chip if firmware stops responding |
| **OPV / relief valve** | Over-pressure valve that vents to the reservoir |
| **Puck** | The compacted coffee bed in the basket |
| **Shadow mode** | Sensors fitted to the stock machine, read-only, to collect real data |
| **Sim-on-target** | Real firmware on the Blackpill with the plant model replacing sensors |
| **SSR** | Solid-state relay; typically fails stuck **on** |
| **Stealth build** | Stock appearance and controls; no added screen |
| **TC** | Thermocouple (K-type) |
| **Tacho** | FG304 speed output: RPM = Hz × 60 / 32 |

---

## 17. Changelog

The newest five versions. Older ones are in Git, tagged `roadmap-vX.Y.Z`.

| Version | Date | Change |
|---|---|---|
| 1.44.0 | 2026-12-18 | D-110: the ESP32-C3 mounts in a second rear vent hole, with a Schottky in its 5 V feed (§3.3, P3.3, P3.5, §8.2 #28). |
| 1.43.0 | 2026-12-18 | D-109: 8-pin rear service connector (§7 P2 peripheral table, P3.5). New check V-30: the debugger's 3V3 pin. |
| 1.42.0 | 2026-12-18 | Trimmed for printing (D-107): finished work, replaced decisions, part order status and §15 removed; §6, §8.2, §9 and §13 shortened; details moved to `bench.md`, `parts.md`, `gaggia-stock.md` and the decision records. D-108: only the stock braided silicone hose (P5.8, §3.2, §8.2). P5.5 removed, done in V-01. |
| 1.41.0 | 2026-12-18 | P1 closed; its two temperature targets move to P3 (D-106); P2 is the current phase. D-104: L-09 not while filling. D-105: L-27, brew setpoint range; P2.3 and P3.4. Decisions queue empty. Current status. |
| 1.40.0 | 2026-12-18 | D-103: the brew LED means at temperature and full; `Adjusting` also fills the boiler, at start-up, after steam and for top-ups (§3.6 diagram, text and state table); L-13 while filling; L-15 wording; scope row, P1.12. |
