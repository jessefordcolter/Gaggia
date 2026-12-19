# GaggiaMod — Master Roadmap

> **This document is the single source of truth for the Gaggia project.**
> Nothing in the hardware, firmware, or documentation changes unless this document changes first.

| Field | Value |
|---|---|
| Document | `ROADMAP.md` (repository root) |
| Version | **1.41.0** |
| Status | Active |
| Date | 2026-12-18 |
| Owner | Jesse Smith |
| Machine | Gaggia Classic Pro (2019), SIN035R, 120 V / 60 Hz / 1350 W |
| Repository | `github.com/jessefordcolter/Gaggia` (public) |
| Window | 2026-12-08 → 2027-02-08 (≈ 20 h/week) |

---

## Current status

- **Current phase:** P2: Drivers and sim-on-target. P0 closed 2026-12-12, P1 closed 2026-12-18 (D-106). The control values wait for P3.4, P4, P5.16 and P6.
- **Open decisions:** 0, in [`decisions-queue.md`](docs/machine/decisions-queue.md) (D-095)
- **Machine:** reassembled and running (owner, 2026-12-17; D-070). It stays together until one teardown for the full install (P5). Steam wand–boiler O-ring is still the stopgap (P3.8). No longer leaks (owner, 2026-12-17). Next: temporary temperature and pressure logging (P3.1, P3.2)
- **Next action:**
  - **Owner:** empty `_to_delete/`; choose and order the red status LEDs (§8.2 #32); teardown survey (P3.5, P3.8); V-16 arrival checks; V-18; the D-084 notification channel before P7.
  - **Claude:** P2.2 (drivers with mock tests) next; `gaggia-stock.md` as-found section (P3.6) once the photos are in `media/`.
  - **Done 2026-12-18 (third session, scenarios):** P1.11 complete: stuck SSR, open TC, dead pressure sensor, runaway pump and closed needle added. Provisional: after a stuck-SSR alarm, 20–50 s are left until the 170 °C cutout (D-066). D-104 to D-106 settled, and P1 closed.
  - **Done 2026-12-18 (third session, filling):** P1.12 (D-103): the boiler is filled in `Adjusting`, L-13 while filling, leak rate, five scenarios. Provisional: after 45 s of steaming without a flush the refill takes 7.5 s, and the machine is ready 17 s after it starts.
  - **Done 2026-12-18 (third session, detectors):** P1.9 flow estimate, heating check (L-09), dry run in a shot (L-13), flush volume stop (L-26), eight fault and ordinary-use scenarios. Provisional: a loose TC is caught within 17 s, the simulated boiler peaking at 158 °C.
  - **Done 2026-12-18 (third session, steam):** P1.8 steam controller, heat selection, steam-used estimate, steam in the plant model, four steam scenarios. Provisional: in 45 s of steaming the pressure falls at most 0.17 bar below the target, with a guessed steam flow.
  - **Done 2026-12-18 (third session):** P1.7 profile engine, shot record, and the engine in the simulator with four new scenarios. Pressure overshoot in ramps fixed (technical reference). Provisional: the default profile's shot dips −1.4 °C (flat 9 bar −2.6 °C); both still miss ±0.5 °C.
  - **Done 2026-12-18 (second session):** P1.5 in the simulator, with anti-windup tests; P1.10 hydraulics and steam saturation; P1.6 pressure / flow controller. Provisional, placeholder values: both temperature targets missed, all pressure targets met (`control-design.md`).
  - **Done 2026-12-18:** P1.13, the approved review changes: hot-boiler shot bug fixed, L-11 in every state, flushing, L-02 by pump state, LED table, one `Machine::step`, controller once per window, lints, stricter limits check. `cargo-deny` runs in CI and on this Mac. Scale code reviewed: fix it, don't rewrite it (P8.11, P8.12).
  - **Done 2026-12-14:** D-086 provisional (1.31.0); P1.4 state machine; units W, J/K, W/K (1.31.1); P1.10 boiler thermal model; P1.11 runner with two scenarios; second session: fresh-eyes review (12 findings), `missing_docs` on every library crate, short names after IDs in code comments, `tools/check_limits.py` in CI, P1.5 structure. `gh` isn't installed on this Mac, so CI results weren't read; every CI step was run locally and passed.
- **Target, first espresso:** 2027-01-14 → 01-17 (P5)
- **Target, v1.0:** 2027-02-08 (P9)
- **Blocked on:** Machine PSU and 5 V parts ordered 2026-12-12 (D-071). P3 logging on the running machine (D-070) waits for the P2 drivers and the bench console (D-075). Boiler model parameters wait for the P3.2 logs, hydraulic ones for P4.

*Update this block at the end of every working session. It replaces the old `soul.md` handoff files.*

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
15. [Reorganization plan](#15-reorganization-plan)
16. [Glossary](#16-glossary)
17. [Changelog](#17-changelog)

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

**Superseding:** decisions are never edited in place once accepted. A new decision supersedes the old one, and both stay in the log.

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
| Wetted path: threaded metal fittings from pump to tee; **stock braided silicone hose** from tee to boiler; food-grade silicone on the suction side; TSI-6 only on suction and atmospheric returns | Pressure + temperature ratings: the tee → boiler line sees up to L-23 and boiler heat; the stock hose is the factory part for that position, TSI-6 (1.0 MPa, ≤ 100 °C) is not rated for it | D-065 |
| Nothing new threads into the aluminium boiler | Aluminium is the only severe galvanic pairing in the system | D-065 |
| Stainless or plastic fittings on the FG304 ports; no sealant or PTFE tape may enter the pump | FG304 manual | D-065 |
| Pump ports are **1/8" NPT** (27 TPI, 60°). Every other port is **identified before assembly** (gauge + calipers) and recorded in the thread register; an adapter goes only where the standard actually changes. Never mate NPT with BSP | D-057 |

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

| State | Heater | Pump | Solenoid | Notes |
|---|---|---|---|---|
| Standby | off | 0 | released | Electronics awake, Wi-Fi up, ≈ 1–3 W |
| SelfTest | off | 0 | released | Sensor sanity only, a single valid reading of each (F09). |
| Adjusting / AtBrewTemp | PID (brew) | 0 | released | In band: ±1 °C at the puck. Leaves AtBrewTemp above +2 °C at once (L-22), below −2 °C after 5 s *(tune P5)* |
| Adjusting, while filling | off | 3 mL/s, at most 3 bar | released | Only while the boiler isn't full (D-103). Boiler sealed; ends at L-13 at the latest |
| Brewing | PID + feed-forward | profile | **energized** | Profile engine active |
| HotWater | PID | low flow | released | Knob open. Knob closed: the pump slows to hold a low pressure *(set after V-10)*. Target temperature: a default and a custom setting (P6). Ends at L-15 |
| SteamHeat / Steaming | 100 % below target; pressure control | 0 | released | 155 °C cap. Trapped water: L-17, D-088 |
| Flushing | PID + feed-forward | gentle, fixed flow | **energized** | Plain water, not logged as a shot. Ends with L-20. Volume limit: L-26; time limit: L-15 |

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

| ID | Limit | Value | Action / type |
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
| L-12 | *(Retired 2026-12-18, D-102)* Heater not heating | Covered by L-09, which acts within about 30 s wherever the boiler should clearly warm up. The number isn't reused | — |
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

### 5.3 Fault codes

Each fault maps to a blink code on the status LEDs (§3.6, D-076) and a reason string in the log.

| Code | Fault | Source |
|---|---|---|
| F01 | Over-temperature | L-07 |
| F02 | TC implausible: the boiler doesn't follow the heat. Check the fuse, the cutout and the thermocouple | L-09 |
| F03 | TC open / short | L-10 |
| F04 | Stuck SSR | L-11 |
| F05 | *(Retired, D-102: now F02. The number isn't reused, so the others keep their blink counts)* | — |
| F06 | Over-pressure | L-02 |
| F07 | Dry run / empty tank | L-13 |
| F08 | Pump stall / driver protection | L-14 |
| F09 | Self-test failure | SelfTest |
| F10 | Internal (watchdog reset seen, settings CRC fail, …) | Runner |
| F11 | Pressure sensor fault | L-25 |

The status LEDs show the fault number as a blink count (§3.6, D-076).

---

## 6. Schedule

### 6.1 Timeline

```mermaid
gantt
  title GaggiaMod v1 2026-12-08 → 2027-02-08
  dateFormat YYYY-MM-DD
  axisFormat %b %d

  section Foundation
  P0 Reset & foundation          :p0, 2026-12-08, 6d
  Parts ordered                   :milestone, m0, 2026-12-09, 0d

  section Build in software
  P1 Control core (host + sim)    :p1, 2026-12-10, 20d
  P2 Drivers + sim-on-target      :p2, 2026-12-15, 15d
  TN travel (laptop kit)          :crit, trip, 2026-12-23, 7d

  section Real machine data
  P3 Shadow mode + fit check      :p3, 2026-12-30, 6d
  P4 Hydraulics bench check      :p4, 2026-12-31, 10d

  section Cutover
  P5 Prep - schematic, harness, prints :p5a, 2027-01-05, 7d
  P5 Cutover + commissioning      :crit, p5b, 2027-01-12, 6d
  First espresso                  :milestone, m1, 2027-01-15, 0d

  section Features
  P6 Steam                        :p6, 2027-01-19, 7d
  P7 Connectivity                 :p7, 2027-01-26, 7d
  P8 GaggiaScale (stretch)        :p8, 2027-01-26, 14d

  section Release
  P9 Hardening & v1.0             :p9, 2027-02-02, 7d
  v1.0                            :milestone, m2, 2027-02-08, 0d
```

**Travel: Tennessee, 2026-12-23 → 12-29.** Expect ~10–15 h of laptop and travel-kit work (§7.10). Nothing in that week needs water, mains, or the machine.

### 6.2 Dependencies

```mermaid
flowchart LR
  P0 --> P1
  P0 --> P2
  P1 --> P2
  P1 --> P4
  P2 --> P3
  P2 --> P4
  P3 --> P5
  P4 --> P5
  P5 --> P6
  P5 --> P7
  P6 --> P9
  P7 --> P9
  P0 -.-> P8
  P7 -.->|BLE link| P8
  P8 -.-> P9
```

### 6.3 Weekly plan

| Week | Dates | Focus | Exit |
|---|---|---|---|
| 1 | Dec 8–14 | P0 complete · P1 started · machine teardown survey (D-069) | Parts ordered, repo restructured, CI green |
| 2 | Dec 15–21 | P1 core logic · P2 drivers on bench | Drivers mock-tested; first sim scenarios pass |
| 3 | Dec 22–29 | **Travel week:** P1 finish, P2 sim-on-target, bench console, web UI skeleton, KiCad, CAD | Sim-on-target 30-min run clean |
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

**Goal:** One clean repository, one source of truth, parts in transit, modern toolchain, CI.
**Window:** Dec 8–13 · **Depends on:** —

| ID | Task | Owner |
|---|---|---|
| P0.1 | ✅ 2026-12-10 · Execute the reorganization (§15); deliver the move/merge/remove report (reviewed 2026-12-12; retired 2026-12-13, in git at tag `roadmap-v1.29.0`) | Claude |
| P0.2 | ✅ 2026-12-10 · Merge GaggiaScale into `firmware/scale/` with full history (done as a path-prefix history rewrite + merge rather than `git subtree add`, so `git log -- firmware/scale` shows the 7 commits) | Claude |
| P0.3 | ✅ 2026-12-10 · Create `docs/decisions/` records from §13 (13 records, per the §13 rule) | Claude |
| P0.4 | ✅ 2026-12-12 · **Order every part in §8.2. Target Dec 9.** Holiday shipping is the top schedule risk. Order log with ETAs: `docs/reference/orders.md` (built 2026-12-11) Gate relaxed by D-072 (no ETAs; optional and deferred rows allowed) | Jesse |
| P0.5 | ✅ 2026-12-12 · Resolve the §9 checks that need no new parts. Triaged 2026-12-11: each open check has a date; owner steps in `bench.md` → *Owner bench checks* | Jesse + Claude |
| P0.6 | ✅ 2026-12-10 · Toolchain: current stable Rust, probe-rs, current Embassy (`embassy-stm32`, `embassy-nrf`), `esp-hal`; root + per-firmware workspaces | Claude |
| P0.7 | ✅ 2026-12-10 · CI: fmt, clippy `-D warnings`, host tests, firmware builds for STM32F411 / nRF52840 / ESP32-C3 | Claude |
| P0.8 | ✅ 2026-12-11 · Secrets policy: `secrets.example.toml` (no keys: nothing reads a secret yet; keys arrive with the code that reads them), `.gitignore` entries (`secrets.*.toml`, `.env*`); history of all 54 commits scanned, no secrets found | Claude |
| P0.9 | ✅ 2026-12-12 · `docs/reference/bench.md`: supply ripple on one method for SPD1168X, Tacklife MDC01 and WX-DC2412S (5 V and 24 V), noise floor 0.80 mVpp; scope and AD3 setups. Results: SPD1168X is the analog bench supply; WX-DC2412S 5 V ≈ 6 % ripple (296 mVpp), 24 V 1 %. All loads light (≤ 230 mA) | Jesse + Claude |
| P0.10 | ✅ 2026-12-10 · GaggiaScale doc corrections: stale "Known limitations" (power switch is implemented; USB logging removed) | Claude |
| P0.11 | ✅ 2026-12-10 · Move videos and large PDFs to git-ignored `media/` (done in P0.1; no video or PDF tracked) | Claude |

**Deliverables:** restructured repo · reorganization report · decision records · CI · parts order log (no ETAs, D-072) · `docs/reference/bench.md`.

**Closed 2026-12-12:** every go/no-go met (completion audit, v1.23.1).

| Go/no-go | Target | Method |
|---|---|---|
| Single repository at the top-level folder; `ROADMAP.md` at root | Yes | Inspection |
| Duplicate or superseded documents | 0 | §15 report reviewed |
| GaggiaScale history preserved | Original 7 commits visible | `git log -- firmware/scale` |
| CI | Green on `main` | GitHub Actions |
| Parts | Every row ordered, in hand, not needed, optional or deferred by the owner with a needed-by date; no ETAs (D-072) | §8.2, `orders.md` |
| §9 checks | Resolved or scheduled with a date | §9 |

---

### P1 — Control core (host + simulation)

**Goal:** All control logic exists as hardware-free, tested Rust, proven against plant models before any hardware runs it.
**Window:** Dec 10–29 (continues through travel) · **Depends on:** P0

| ID | Task |
|---|---|
| P1.1 | ✅ 2026-12-13 · `crates/proto`: message types, COBS framing, CRC-16, version field; round-trip, corruption and version-mismatch tests |
| P1.2 | ✅ 2026-12-13 · Canonical unit newtypes (§4.1) in `crates/units` (D-077) |
| P1.3 | ✅ 2026-12-13 · **Safety supervisor:** §5.2 limits, latching, invariants 1–6 as output gating. A test for every fault asserting the safe state and its deadline. |
| P1.4 | ✅ 2026-12-14 · State machine (§3.6, D-086 provisional), with a test for every transition; shot timeout (L-15); status-LED patterns (D-076). Supplies the supervisor's permits and latches F09 |
| P1.5 | *(written and in the simulator 2026-12-18; gains wait for P3.4)* **Temperature controller:** PID with anti-windup; feed-forward whenever water flows, scaled by flow (an invalid flow gives 0); runs once per 1 s window; band ±1 °C at the puck; time-proportional SSR output (1 s window, 120 half-cycles at 60 Hz); puck-offset model |
| P1.6 | *(written and in the simulator 2026-12-18; gains wait for P4)* **Pressure / flow controller:** PI with feed-forward from a pump model; every phase has a pressure and a flow ceiling, and the lower pump speed wins; bumpless phase changes; L-01 clamp |
| P1.7 | ✅ 2026-12-18 · **Profile engine:** every phase is a pressure ceiling and a flow ceiling, with a ramp and exit conditions (time · volume · weight · pressure); the ceiling that holds the pump is the target, the other the limit. Default profile: flow-limited pre-infusion → 9 bar; also flat 9 bar. A start with no pressure after ≈ 25 mL becomes a flush (D-089). The shot record has "approved" and "dose weighed" fields (D-093). Starting values: D-098, dialed in at P5.15 |
| P1.8 | *(written and in the simulator 2026-12-18; values wait for P3.4 and P6)* **Steam controller:** boiler-pressure target (L-05), 155 °C cap, 100 % heat below target, trapped-water detection (L-17), steam-used estimate with a refill hint (D-091) using a saturation table |
| P1.9 | *(written and in the simulator 2026-12-18; values wait for P3.4 and P4)* **Estimators / detectors:** one module measures pumped volume for the fill check, dry run and flow; flow from tacho with slip table; stuck SSR (L-11); dry run (L-13); stall (L-14); heating check for a bad TC or a dead heater (L-09, D-102). Stop-at-weight prediction moved to P8.9 |
| P1.10 | *(written 2026-12-18; values wait for P3.4 and P4)* `crates/model` (`no_std`, D-078): lumped boiler thermal model (element, two sensor nodes with lag, group losses, flow cooling); hydraulics (pump curve + slip, puck resistance with erosion, compliance); steam saturation |
| P1.11 | *(written 2026-12-18: every scenario listed here and more, thirty-three in all; the figures wait for P3.4 and P4)* `tools/sim` scenario library in CI: cold warm-up · single shot · 5 back-to-back shots · steam session · knob-closed steam 15 min · stuck SSR · TC detached · TC open · dry tank · pump stall · over-pressure (needle closed) |
| P1.12 | *(written and in the simulator 2026-12-18; values wait for P5.16)* **Boiler fill management (D-085, D-103):** part of `Adjusting` (solenoid closed, gentle pump, until the pressure rises): at start-up, after steam and as top-ups; the brew LED only with a full boiler; leak-rate log (mL/h). Shares the pumped-volume count with dry run (L-13). Scenarios: shot after steaming, leaky boiler, empty tank |
| P1.13 | ✅ 2026-12-18 · **Review changes, before other code:** D-086 final (fixes a shot starting on a steam-hot boiler), D-088 to D-090; one `Machine::step` that runs the state machine and the supervisor, so no other code can build a permit; L-11 and L-02 values; simulator heater power ≈ 1325 W (V-01); `go_no_go_` test names; chosen clippy lints; `cargo-deny` in CI; `tools/check_limits.py` fails on a line it can't read |

**Deliverables:** `crates/proto`, `crates/control`, `crates/model`, `tools/sim`, passing in CI · `docs/machine/control-design.md` (models, tuning rationale per §4.2).

| Go/no-go (in simulation) | Target |
|---|---|
| Warm-up overshoot | ≤ 1.0 °C *(moved to P3, D-106)* |
| Puck temperature during a 30 s shot | ±0.5 °C *(moved to P3, D-106)* |
| Pressure tracking | ±0.2 bar steady; ≤ 0.5 bar overshoot on 0→9 bar step |
| Every fault scenario | Reaches its safe state within its deadline |
| State transitions covered by tests | 100 % |
| `crates/control` hardware independence | No HAL in `cargo tree` |

**Closed 2026-12-18 (D-106):** the other four go/no-go checks are met in simulation, with placeholder plant values. P3.4 and P4 repeat them with the fitted model.

---

### P2 — Drivers and sim-on-target

**Goal:** Every driver is proven on real parts on the bench. The real firmware runs on the Blackpill against the simulated machine.
**Window:** Dec 15–29 · **Depends on:** P0, P1 (types)

| ID | Task |
|---|---|
| P2.1 | Peripheral allocation (below). Pins are committed to `docs/machine/pinout.md` only when wired. |
| P2.2 | Drivers with mock tests: `max6675`, `ads1015`, `xdb401` (pure math, ratiometric), `fg304` (speed by PWM duty, D-068; tacho capture); boundary traits in `crates/drivers/io` (D-077); rocker inputs (debounce logic in `crates/control`), outputs (heater SSR, solenoid module, status LEDs, D-076) |
| P2.3 | `firmware/machine`: Embassy tasks, IWDG (D-092), boot self-test, defmt telemetry, settings store (§4.6), including the power-on choice (heat or Standby) and the brew setpoint range (L-27); `sim` feature runs `crates/model` on-chip in place of sensors |
| P2.4 | Bench verification: TC in a hot-water mug vs a reference thermometer; ADS1015 with AD3-injected voltages; PWM + RC speed voltage vs multimeter and its ripple on the scope (D-068); tacho with an AD3 square wave; 5 V rail ripple at the ADS1015 (P0.9 method) and worst-case 5 V current, Wi-Fi transmitting and LEDs on (V-16, D-071); status LED resistor and brightness behind a rocker window, direct GPIO or BSS138 low-side (D-076) |
| P2.5 | Dummy-load tests: heater SSR switching a ~1.3 kW resistive load (kettle) for 30 min; solenoid triac module, with its added RC snubber (§8.2 #25), on the real solenoid coil: confirm full release when off |
| P2.6 | **Bench console** `tools/console` (D-075): local browser page on the Mac over probe-rs RTT, against the real firmware or the sim-on-target. Shows every telemetry channel (auto-plotted), machine state, active faults, event log with MARK; CSV export. Commands (requests over an RTT down-channel, `bench` build only): STOP (always visible), pump speed, heater / solenoid / LED test outputs, start a service mode (P2.8, P2.9). Nothing per-feature; no styling work. `tools/plot` stays for offline analysis |
| P2.7 | ESP32-C3 bring-up: `firmware/coproc` (skeleton from P0.6) on hardware, UART link with `proto` at 115200; link-quality counters (CRC errors, framing errors, overruns) on both chips; error-injection test with a written error model, which decides CRC-16 vs CRC-32 (D-080); then 1 Mbaud with edges checked on the scope (D-079). The ESP32-C3 resends a request that gets no reply within a timeout (every request is idempotent) and treats missing telemetry as link loss |
| P2.8 | **Relief-valve self-test** service mode (D-054): owner-only, started locally, boiler below 40 °C, steam knob closed, no portafilter; ramps to L-23, logs the opening pressure, pass = 11.0 ± 0.3 bar |
| P2.9 | **Calibration service modes** (D-074, D-075), each storing its result in settings (§4.6): pressure zero at rest; gauge cross-check points (D-061); PWM→RPM sweep; flow-table capture (RPM × bar → mL/s against weighed output). Startable from the console and, except flow capture, locally on the machine |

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
| Debug | SWD + RTT | Port routed to an accessible spot (D-043) |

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

**Goal:** Real data from the stock machine, read-only and reversible, to fit the models. Physical layout settled.
*D-069: the machine was disassembled early (2026-12-10). P3.5, P3.6 and P3.8 run during the teardown now. D-070: after the leak fix it is reassembled **semi-working** to log the boiler model and the puck temperature offset (P3.1, P3.2, P3.4). P3.3, P3.7 and V-10 remain open. **2026-12-17 (owner): the machine is back together and running,** so all P3 logging, P3.3, P3.7 and V-10 can run on it.*
**Window:** Dec 30–Jan 4 (optionally before the trip, if parts arrive by ~Dec 18) · **Depends on:** P2

| ID | Task |
|---|---|
| P3.1 | Install sensors without changing stock behavior: M4 TC clamped to the boiler wall (Kapton-isolated); bead TC on the group (P3.7); XDB401 tee'd into the stock pump line. Logger: Blackpill → RTT → bench console (D-075). |
| P3.2 | Log: cold warm-up · idle cycling · ≥ 10 shots with the **basket probe** · ≥ 3 steam sessions incl. a **knob-closed steam heat-up** (hydraulic pressure rise) · back-to-back shots. The cold warm-up log includes boiler pressure: the stock baseline for V-24. Stock pressure may exceed 12 bar, and is recorded (D-087): the XDB401's range ends at 12 bar (overload limit 18 bar, `parts.md`), so fit the 0–14 bar reference gauge beside it and note the peak Also log the boiler pressure after each shot (V-24), and the temperatures where the brew and steam thermostats switch |
| P3.3 | Map internal temperatures during a long steam session at the planned PSU, pump, fuse, controller and LED locations, and the reservoir water (closes V-22); the PSU slot and logic-board readings feed the IRM-90 and TSR derating check (V-16) |
| P3.4 | Fit `crates/model` parameters; tune the L-09 heating-rate thresholds; measure the stock puck offset; tune the temperature controller to the fitted model (D-096, D-106); check L-27's upper end against the offset (D-105) |
| P3.5 | Physical fit: measure the chassis for CAD; place FG304, filter, PSU, controller, SSR, cutout Include a debug connector: 3D-printed, in a rear vent hole, with the SWD pins and spare I/O (D-043) |
| P3.6 | Photograph and document stock wiring (as-found) in `docs/reference/gaggia-stock.md`; inspect crimps (prior fuse failures). *Photos taken 2026-12-11 (owner); the doc is written from them* |
| P3.7 | **Group-head lag:** clamp the bead TC to the group during warm-ups and back-to-back shots; record how far the group trails the boiler once Ready (D-055) |
| P3.8 | **Wear-part survey** (known symptoms: leak around the group during shots, hiss in steam mode with the knob closed, history of blown fuses, and a 185 °C thermostat used in the steam circuit): locate each leak (portafilter seam vs boiler/group joint; wand tip, drip tray, tank return, boiler joint); inspect the boiler gasket for mineral trails; refit the stock 145 °C steam thermostat until cutover *(fitted, owner 2026-12-10)*. **Teardown checklist (D-069; leak re-reported 2026-12-10 as coming from above the group during brew):** photograph and label all wiring first (P3.6); look for scale trails at the boiler–group joint, the 3-way solenoid valve (seal, fittings, exhaust), the pump hose's boiler fitting and the steam valve; confirm by continuity that the fuse sits between the thermostat-side wire and the element splice (V-09); identify the braided hose end fittings (§8.2 #6); note how the top-port thermostat mounts, so the 170 °C cutout fits (§8.2 #17); measure the group gasket thickness (§8.2 #14); drain and dry the boiler while apart (aluminium). **Found 2026-12-11 (owner):** the leak was the steam wand–boiler O-ring; fixed by stacking a spare white silicone O-ring with the old black one, which now seals. Stopgap: two rings in one groove overfill it and the white ring's material and temperature rating are unknown, so it is replaced by one correct O-ring at P5.6a and passes the cold leak test (D-069, P5.10 method) before heat. Wiring photographed (P3.6). Group gasket replaced within the last year: not measured, not replaced |

| Go/no-go | Target |
|---|---|
| Data logged | ≥ 1 cold warm-up, ≥ 10 shots, ≥ 3 steam sessions |
| Model fit | Simulated warm-up matches logged within 1.5 °C RMS |
| Temperature control, simulated with the fitted model (from P1, D-106) | Warm-up overshoot ≤ 1.0 °C; puck ±0.5 °C during a 30 s shot |
| Internal temperatures | All planned components within ratings at their locations (FG304 ≤ 40 °C ambient at max torque, or placement changed) |
| Reversibility | Machine stock-functional after every session *(applies again: reassembled, 2026-12-17)* |
| Layout | Placement drawing agreed |

---

### P4 — Hydraulics bench check

**Goal:** The final pump-side plumbing, assembled on the bench before it goes in the machine, is sanitized, leak-free, relief-valve set, calibrated, and the pressure loop has a first-pass tune; pump faults tested cold. Plus a needle valve and reference gauge (rig-only, in hand). A few evenings (D-075); run through the bench console.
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
| P4.1 | Build the rig with final fittings; flush all plumbing **before** connecting the pump |
| P4.2 | **Sanitize the FG304:** 80 °C water circulated ≥ 20 min, then discarded (FG304 manual, D-022) |
| P4.3 | Cross-check the pressure sensor against the reference gauge at 0, 3, 6, 9 and 11 bar (D-061): catches gross errors (wrong range, divider, wiring). XDB401 factory calibration is used as-is, with ratiometric correction; only the zero offset is stored |
| P4.4 | Set the relief valve at 11.0 bar, then verify it with the P2.8 self-test (3 runs) |
| P4.5 | Check-valve hold test; measure its opening pressure (V-25) |
| P4.6 | Flow calibration table: RPM × pressure → mL/s vs weighed output |
| P4.7 | First-pass tune of the pressure and flow loops (final tuning on real pucks in P5.15); puck-erosion disturbance test (open the needle mid-shot) |
| P4.8 | *(moved to P5.15, D-075: profile and pre-infusion variants are dialed in on real pucks)* |
| P4.9 | Fault tests: empty bucket (L-13), tacho line cut (L-14), needle closed (L-01/L-02) Open outlet with no resistance: can it be told apart from an empty tank (V-27)? Log pressure, speed command, tacho and supply current (with P4.10's meter), full and empty bucket. Keep the dry runs short: the pump must not run dry |
| P4.10 | FG304 supply current, Fluke in series on the 24 V feed (10 A range): start-up, steady 9 bar, needle closed toward L-02 (V-17); low-speed running at and below 300 RPM (V-18) |
| P4.11 | Compare the bench console with the 2026 ESP32 pressure tester (behavior, look, ease of use); notes in `docs/reference/pressure-tester.md`. The old tester is a reference only (D-075) |
| P4.12 | `docs/machine/plumbing.md`: the as-built pump-side plumbing (fittings, materials, threads, torque/sealant notes), linking §3.2 and the thread register in `parts.md` instead of restating them |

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
| P5.1 | KiCad schematic of the complete mains + low-voltage system (`hardware/schematics/`) and `docs/machine/electrical.md` (wiring rules, noise practice: 100 nF at every IC supply pin, one single DC ground point, signal ground never joined to chassis earth; from the retired `wiring.md`); §3.3 stays the source for the rules it links |
| P5.2 | Controller on perfboard in the redesigned ASA housing; harness with labeled connectors |
| P5.3 | Print all redesigned 3D parts in ASA/PETG (D-032) |
| P5.4 | `docs/machine/commissioning.md`: step-by-step cutover checklist with expected results |
| P5.5 | Measure the heater resistance (§9); decide the fuse rating (D-025) |
| P5.6 | Rollback kit: bag and label the stock thermostat, wiring and pump |

**Cutover:**

| ID | Task |
|---|---|
| P5.6a | **Refresh wear parts while the machine is open:** shower screen, boiler gasket, steam valve seals, steam wand–boiler O-ring (replaces the P3.8 stopgap); group gasket only if it no longer fits the precision basket (replaced within the year, owner 2026-12-11); descale (lactic acid) and inspect the boiler interior |
| P5.7 | Mains rework per schematic: 15 A thermal fuse on the stock bracket (ceramic blocks / high-temp crimps), 170 °C cutout in the top port (D-066), heater SSR, solenoid module, PSU; re-crimp every boiler connection |
| P5.8 | Plumbing: filter, FG304, check valve, tee (relief valve + XDB401), PTFE runs |
| P5.9 | Earth continuity and insulation check **before first power** |
| P5.10 | **Cold leak test** at 11 bar for 10 min, with the heater disabled |
| P5.11 | First power with the heater disconnected, through the bench console: I/O checks, rockers, LEDs, pump, solenoid |
| P5.12 | **Exercise every safety layer**, one at a time, observed in the bench console. Heater disconnected until step 7: (1) forced panic and forced hang → all outputs off, F10 · (2) TC unplugged (F03) · (3) pressure sensor unplugged (F11) · (4) speed cap (L-24), then pump stall (F08) · (5) over-pressure (F06), then the relief-valve self-test on the cold, installed machine (P2.8) · (6) dry tank (F07) · (7) over-temperature via a test build with a lowered threshold (F01) · (8) stuck SSR (F04), TC implausible (F02), injected in test mode |
| P5.13 | Supervised first heat-up; tune the temperature loop on the real boiler |
| P5.14 | **Puck-temperature calibration** with the basket probe (separate bead TC on TC channel 2 temporarily) |
| P5.15 | First shots; dial in the default profile; record in the shot log; pre-infusion and profile variants (from P4.8, D-075); final pressure and flow loop tuning |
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
| P7.8 | OTA: ESP32-C3 dual-slot with auto-rollback; Blackpill via its UART ROM bootloader driven by the C3 |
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
| P8.10 | Bring the existing firmware to §4: a written proof for every `unwrap`/`expect`, or remove it (`runner/src/persist.rs`, spawns in `runner/src/main.rs`); no ignored `Result` (display flush, input queue, ADC park, `ui.rs` text writes; the flash write is P8.1) | Required |
| P8.11 | Bug: a backwards calibration (loaded pan captured as zero, or the cell wired in reverse) gives a negative slope, and zero tracking then panics (`f32::clamp` with min > max) and resets the scale. Use the size of the slope, move zero tracking into `app`, add a test. Do this first | Required |
| P8.12 | Never show or send a weight that isn't live: time out when the ADC stops (today the last weight stays on screen and the buttons stop working), flag readings at the ADC's limits, say so when running on the fallback calibration, add a watchdog. Before P8.8 | Required |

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
| DAC module(s) | Not used in v1 (D-068); upgrade path for pump speed. Model to confirm only for that upgrade (V-04) |
| ZGT-40DA SSR + heatsink | Heater; preconditioned |
| KSD301 thermal switch, 185 °C, 10 A / 250 V (marking, owner 2026-12-10) | **Not** used in the heater feed: 10 A is below the 11.5 A heater current and it trips at the fuse temperature (D-066). Spare |
| Relief valve, brass, adjustable | From another espresso brand; previously opened at ~12 bar → reset to 11 |
| M4 K-type thermocouple, **ungrounded** (verified) | ×1 |
| 184 °C thermal fuses (10 A / 250 V) + spares | Machine has one inline fuse; 10 A is below the measured heater current (§8.2 #16) |
| PTFE tubing, fittings | Final fitting set per D-065 |
| Addressable LEDs: WS2812B (owner, 2026-12-12; open to others) | **Not used in v1** (D-076): kept for the RGB backlog item. 5 V, data needs ≥ 0.7 VDD (74AHCT125); junction rated −25 to +80 °C (`parts.md`, V-03) |
| Power supplies (bench + others) | Bench: SPD1168X (analog), Tacklife MDC01 (P0.9, `bench.md`). Machine PSU: IRM-90-24ST ordered (D-071, §8.2 #15) |
| Nexus 7 (2013), LineageOS 14.1, Fully Kiosk | Tablet |
| MAX6675 board(s) · level shifters · Songle SRD-05VDC relay board (10 A) · RobotDyn AC dimmer (triac, 1 A) | MAX6675 = TC amplifier (D-058), 1 in hand; dimmer = solenoid switch (D-059); relay = test rig only |
| Logic and driver stock: BSS138 (SOT-23, ×100) · IRLZ44N / IRFZ44N · PC817 · ULN2003/2803 · LM324/339/358/393 · NE555 · 74HC/74LS assortment · LP5907 LDO | Heater SSR input driven through a BSS138 low-side switch from 5 V (ZGT-40DA input wants > 3 V with margin) |
| NFC stickers · 500 g test weight (uncertified) · ASA/PETG filament | Weight: check against a second scale before trusting it to ±0.1 g |
| GaggiaScale hardware: nRF52840 (nice!nano clone), HX711, NAU7802, 1 kg cell, SSD1306 | Scale |
| Eureka Atom 65, precision basket, WDT, old 58 mm basket | Prep / basket probe |
| Bench: Siglent SDS1104X-E, Analog Discovery 3, SPD1168X, multimeter | |

### 8.2 Parts: status

Grouped by the phase that first needs it. Threads: the rig is 1/8" NPT (D-057). Status is on hand, ordered (date) or to order. Supplier, price and order date: `docs/reference/orders.md`; ETAs only where they matter (D-072).

| # | Part | Status | Spec | Needed by |
|---|---|---|---|---|
| 1 | Check valve ×1 | On hand (2026-12-12) | **316 stainless, spring poppet, soft seat (EPDM or FKM, not NBR)**, **1/8" NPT male × 1/8" NPT male** (inlet male into the pump port, outlet male into a F×F×F tee; M×F versions flow the wrong way for this layout), cracking 1–5 psi, rated ≥ 300 psi, seals ≥ 120 °C | P4 (Dec 31) |
| 2 | Needle valve | On hand: 1/4" NPT, with a 1/4" → 1/8" NPT reducer (owner, 2026-12-11) | Stainless or brass, ≥ 20 bar, fine low-flow control, **1/8" or 1/4" NPT** | P4 |
| 3 | Inlet filter | On hand (2026-12-12): sintered stainless, micron rating unknown and accepted; fitted to its barb | 10 µm, large area; in-tank pickup element (or generous inline), barb to suit the suction tube | P4 |
| 4 | Reference pressure gauge | On hand (2026-12-12) | 0–200 psi (0–14 bar), glycerin-filled, lower mount, 1/8" NPT; ±2 % class is enough (D-061) | P4 |
| 5 | PTFE thread paste | On hand (2026-12-12) | NSF-61 (drinking-water) rated | P4 |
| 6a | XDB401 port adapter | On hand; seal held airtight at 12 bar (owner, 2026-12-12) | **1/8" NPT male × G1/4 female**, flat sealing face; seal the sensor with its O-ring or a bonded washer, no paste on the G thread (sensor thread 1/4" BSP, confirmed V-14) | P4 |
| 6 | ~~Compression fittings for PTFE tube~~ | Not needed (D-065) | The tee → boiler line is the stock braided silicone hose. Identify its end fittings in P3 (V-14 method) and adapt only where they meet the 1/8" NPT tee. Replace with a new OEM hose if the P3.8 survey finds it worn | P3 / P5 |
| 6b | Spring hose clamps, stainless | On hand, plenty (owner, 2026-12-12) | For TSI-6 silicone (6.3 × 12.3 mm) on 1/4" barbs: 11–13.5 mm range (relaxed ID ≈ 11 mm) | P4 |
| 7 | MAX6675 board | 1 on hand + 1 ordered (2026-12-10, AliExpress); final, no spare (owner accepts, 2026-12-12) | 2: boiler TC + bead TC (D-060) | P3 (Dec 30) |
| 8 | Bead K-type TC ×1 | On hand (2026-12-12) | Exposed junction, 30 AWG, PTFE insulation (≥ 260 °C), 1–2 m, bare leads; basket probe + group lag; measurement only | P3 / P5 |
| 12 | ~~74AHCT125 level shifter~~ | On hand (SN74AHCT125N ×6); not needed in v1 (D-076) | Only for the RGB backlog item (WS2812B data) | — |
| 13 | Buck converter 24 → 5 V | Ordered (2026-12-12): Traco TSR 1-2450E ×2, one spare | Non-isolated, 7–36 V in, 5 V 1 A (D-071). Mount on the logic board, away from the boiler and PSU slot (derating above 61 °C) | P2 |
| 14 | Wear-part kit (Classic Pro) | To order: deferred by the owner 2026-12-11; needed by P5.6a | Shower screen, boiler gasket, steam valve seal kit, steam wand–boiler O-ring (correct size and material for the joint, replacing the stacked stopgap, P3.8). Group gasket not needed (replaced within the year, owner 2026-12-11). No longer blocks the reassembly: the leak is fixed | P5 (P5.6a, Jan 5) |
| 15 | 24 V enclosed PSU | Ordered (2026-12-12): Mean Well IRM-90-24ST | 24 V 3.75 A, potted, Class II, 80–305 VAC, UL62368-1 / EN60335-1, screw terminals, 109 × 52 × 33.5 mm (D-071). Replaces the WX-DC2412S (failed V-15). On arrival: V-16 | P5 (Jan 5) |
| 16 | Thermal fuse 184 °C / **15 A** | On hand: fitted on the stock bracket 2026-12-11, spare in hand; body marking reads 184 °C and 15 A (owner) | D-066. The machine has one inline thermal fuse on a single bracket and screw (owner, 2026-12-10), so it carries the full heater current: 11.0 A at 120 V, 11.5 A at 125 V (V-01). The 10 A SF184E parts in hand are undersized (D-025, R-02). Common feed confirmed from the stock schematic (V-09) | P5 |
| 17 | Manual-reset cutout | Ordered (2026-12-10) | KSD301, M4, 16 A / 250 V, NC, manual reset, 170 °C variant (D-066). **On arrival:** the body marking must read 170 °C (the listing title says 185 °C) and 16 A; the listing gives no trip tolerance, and the lowest trip point must stay above the 155 °C steam cap (L-06). Trips at ≈7 bar vs ≈10 bar for the 185 °C part in hand | P5 |
| 18 | Mains wiring kit | On hand; ceramic terminal blocks ×4 (1 in / 1 out, 60 A) ordered (2026-12-10): check they clamp 14–16 AWG firmly | Ceramic terminal blocks · high-temp crimps · fiberglass sleeving · silicone/PTFE wire ≥ 150 °C, 14–16 AWG | P5 |
| 19 | Perfboard, connectors, standoffs | On hand | Labeled harness | P5 |
| 23 | Inch 60° thread-pitch gauge | To order, optional | Includes 27 TPI; for identifying future fittings | — |
| 24 | Bottomless portafilter, 58 mm, Gaggia Classic lugs | To order, optional: dial-in upgrade, not P0 (owner, 2026-12-12) | Diagnosing channeling | Dial-in |
| 26 | PSU branch fuse | Ordered (2026-12-12): Bel 5HT 3.15-R ×5 | 5 × 20 mm ceramic, **3.15 A 250 VAC time-lag** (D-071). On arrival: confirm the time-lag marking (V-16) | P5 |
| 27 | PSU branch fuse holder | Ordered (2026-12-12): Littelfuse 01500274Z ×2, one spare | Inline, enclosed, 5 × 20 mm, 350 V 10 A, wire leads (lead temperature rating unknown: cool end of the slot, short leads) | P5 |
| 28 | Hold-up diode | Ordered (2026-12-12): 1N5819 ×10 | Schottky 40 V 1 A, in front of the 5 V buck (D-071) | P2 |
| 29 | Hold-up capacitor | Ordered (2026-12-12): Panasonic EEU-FR1H102 ×2 | 1000 µF 50 V 105 °C, at the 5 V buck input. Kit capacitors (16–25 V) are not used on 24 V | P2 |
| 30 | TVS diode | Ordered (2026-12-12): P6KE33A ×10 | 28.2 V standoff, 45.7 V clamp, across 24 V at the pump connector | P4 |
| 31 | Ferrite bead | Ordered (2026-12-12): Laird 28C0236-0EW-10 ×4 | ≈ 1 kΩ at 100 MHz, 5 A, on the 5 V output; then 47–100 µF + 100 nF per IC from stock | P2 |
| 32 | Status LEDs ×3 + series resistors | To order | **Red**, single colour (D-076); size to fit behind the rocker windows; forward voltage and current from its datasheet; temperature rating checked in P3.3 (R-03) | P2 |
| 25 | RC snubber for the solenoid triac module | On hand: generic snubbers | The RobotDyn module has none (owner, 2026-12-10; D-059). **Used as supplied (D-067).** Future upgrade: replace C1 with a 0.1 µF X2 capacitor rated ≥ 275 VAC. **Measured 2026-12-12 (owner, off-circuit, multimeter):** R2 = **220.5 Ω** (the 220 Ω ±1 % reading: brown is the tolerance band), C1 = **99 nF** (within 0.1 µF ±5 %). **Markings read 2026-12-10 (owner):** C1 `CBB22 104J630V` = polypropylene film, 0.1 µF ±5 %, 630 V DC, **not X2-marked**; R1 `10D471K` = 10 mm varistor (MOV), 470 V ±10 %; R2 5-band brown-black-black-red-red: read red-red-black-black-brown = 220 Ω ±1 % (confirmed by measurement) | P2 (Dec 15) |

---

## 9. Verification checks

Open checks first, then closed ones, each in V-number order.

### Open

| # | Check | Method | Needed by | Status |
|---|---|---|---|---|
| V-02 | XDB401 media/operating temperature rating | Datasheet | P3 | Rating found 2026-12-10: maker's product page (XDB401 Pro SS316L) gives operating temperature **−40 to 105 °C**, compensated range −20 to 80 °C; no separate media temperature and no PDF datasheet (`docs/reference/parts.md`). Open: measure the sensor body in steam mode in P3 and keep it ≤ 105 °C (R-04). Needs the machine heating: scheduled for the P3 window (Dec 30 – Jan 4), after the D-070 reassembly |
| V-04 | DAC model, interface, output range | Part marking | — | Deferred (D-068): needed only for the DAC upgrade |
| V-08 | ESP32-C3 antenna solder bridge set to external | Inspection | P2 | Open. Owner has several ESP32 boards; the board is chosen in P2 (2026-12-10). Applies if the XIAO ESP32-C3 (D-010) is kept. The maker's page (Seeed wiki, 2026-12-11) mentions only the U.FL external antenna and doesn't say whether a selection bridge exists, so inspect: owner bench check (`bench.md`) at P2 start, 2026-12-15 |
| V-10 | Hot-water behavior on the stock machine (rocker combination) | Observe in P3 | P3 | Open. Expected (third-party diagram, `gaggia-stock.md` state 7): brew + steam rockers on, solenoid off, pump on, water to the wand. Needs the machine assembled: scheduled with the D-070 semi-working reassembly, P3 window (Dec 30 – Jan 4) |
| V-16 | D-071 supply parts: IRM-90-24ST, TSR 1-2450E, branch fuse | **On arrival:** IRM label reads 80–305 VAC and UL62368-1; fuse body or datasheet marked time-lag (T). **P2:** 5 V ripple at the ADS1015 with all 5 V loads running (P0.9 method); worst-case 5 V current (Fluke in series, Wi-Fi transmitting, LEDs on; the ≈ 650 mA estimate assumed RGB full white and drops with D-076); the IRM-90 starts cleanly into the hold-up capacitor. **P3.3:** PSU slot and logic-board temperatures vs IRM-90 derating (p.3) and TSR derating above 61 °C | P2 / P3 | Open (ordered 2026-12-12). Scheduled: arrival checks on delivery; P2 items by 2026-12-29; P3.3 by 2027-01-04 |
| V-17 | FG304 real supply current (start-up, steady 9 bar, choked) vs the IRM-90-24ST rating; the typical-shot 0.3–0.6 A pump figure is an estimate. The V-19 derivation puts 9 bar at ≈ 80–95 mNm and ≈ 2000–2500 rpm, so expect ≈ 1–1.5 A (`control-design.md` §5) | Fluke in series on the 24 V feed, P4 rig (P4.10) | P4 | Open, scheduled in the P4 window (by 2027-01-09). If the peak trips the IRM-90's hiccup or exceeds its derated rating, the owner decides on a pump-speed cap and ramped changes (new `L-##`) |
| V-18 | FG304 below its 300 RPM rated minimum (§8.1): a typical shot was estimated at ≈ 330–430 RPM, pre-infusion and low-flow lower. Corrected 2026-12-13 by the V-19 derivation: with slip, 9 bar runs at ≈ 2000–2500 rpm, so below 300 rpm matters mainly at start and stop. Affects smooth running, speed resolution and the L-14 threshold (≥ 300 RPM commanded) | Run at 300 RPM and below on the P4 rig; tacho stability and flow (P4.10) | P4 | Open: owner question raised 2026-12-12; scheduled in the P4 window (by 2027-01-09) |
| V-21 | Relief valve at full flow: the pressure at which it passes the worst-case pump flow at the L-24 cap (≈ 7.4 mL/s at 2800 rpm, 5 °C water) must be ≤ 12 bar (L-04). Only the opening pressure (L-03) is known | P4 rig with the reference gauge, cold water, needle valve closed, speed stepped up to the cap; above the L-23 self-test cap, so a supervised rig test. Stop at 11.7 bar on the gauge (12 bar less its ±0.3 bar error, D-087); if that comes before full speed, the check fails and L-24 is lowered | P4 | Open (2026-12-13), D-082 |
| V-22 | Reservoir (pump inlet) water temperature over a session (shots + steam). Warm water raises slip: at 35 °C a 9 bar, 2 mL/s shot needs ≈ 2775 rpm; near 55 °C it exceeds the D-068 maximum | Reservoir water reading in the P3.3 temperature map (long steam session) | P3.3 | Open (2026-12-13), D-082. Owner, 2026-12-13: the reservoir is the stock tank, it can't be moved, and it is expected to stay at room temperature. The P3.3 reading closes this check |
| V-23 | Third-party images in the public repo: `hardware/schematics/stock-operation/0-wiring.png`, `overview.jpg` and `hardware/schematics/GaggiaSchematics.key` contain Gaggia's product photo, and are screen grabs from someone else's YouTube video. Carried over from the P0.1 report | Owner: confirm they may be published, or replace them with own drawings or photos | P1 | ✅ Closed 2026-12-18 (owner): left as they are, no permission on file. Remove them if anyone asks |
| V-24 | Boiler pressure during a cold brew heat-up with the check valve fitted. Water expands ≈ 3.6 % from 20 °C to 93 °C; a full boiler sealed by the check valve and the closed solenoid may push the pressure toward the relief valve (L-03, 11.0 bar) and past L-02 (10.8 bar), latching F06 in an ordinary heat-up. L-17 covers this only in steam heat-up. A trip is safe (heater off, pump 0) but would make the machine unusable | Log boiler pressure and TC through a cold heat-up: stock baseline in P3.2, then the first heat-up with the new plumbing (P5.13, supervised) | P5.13 | Open (2026-12-13), raised with D-085. Fix decided 2026-12-18 (D-088): the relief valve releases it. Still to confirm: V-26, and the shot start (P5.18) |
| V-25 | Check valve opening pressure. 1–5 psi (0.07–0.35 bar) is the order specification (§8.2 #1), not a measurement | Low-pressure gauge at the inlet, pressure raised slowly, on the P4 rig (P4.5) | P4 | Open (2026-12-18) |
| V-26 | Boiler pressure rating and volume. With D-088 the boiler sits near 11 bar after most warm-ups. No rating is on file; ≈ 100 mL is a published figure, not measured | Data plate or Gaggia; the stock peak pressure in P3.2; volume by weight when the machine is open | P5 | Open (2026-12-18). If the rating is too low, D-088 falls back to opening the steam knob |
| V-27 | Boiler-side pressure while flushing through an open group, and through the open wand, against L-13's 0.3 bar: can they be told apart from an empty tank? If not by pressure, then by pump effort: the speed command needed to hold the same tacho speed, or the supply current | P4 rig with an open outlet, then the installed machine | P4 / P5 | Open (2026-12-18). If not, D-089's water check and volume limit replace L-13 during a flush. The result also sets a hot-water volume limit, or shows none is needed (D-101) |
| V-28 | XDB401 signal at 0 bar and under slight vacuum, against L-25's 0.5 V lower edge. 0.5 V is exactly 0 bar, so a healthy sensor at rest, or on a sealed boiler that cools (down to ≈ −0.23 bar at 93 °C), could latch F11 | Log the signal at 0 bar and under slight vacuum on the bench; also with the signal wire disconnected, which must still read as invalid | P2 | Open (2026-12-18). Then the owner approves a new lower edge for L-25, for example 0.3 V; the limit is unchanged until then |
| V-29 | Where the group and the steam wand draw from inside the boiler: top or lower down. The simulator assumes the top, so both pass steam as soon as there is room for it | Look inside when the boiler is open | P5 | Open (2026-12-18), raised by P1.8. Only the simulator depends on it |

### Closed

| # | Check | Method | Needed by | Status |
|---|---|---|---|---|
| V-01 | Heater resistance → current (120 V ÷ R) vs 10 A fuse rating | Multimeter, machine unplugged | P5.5 | ✅ Closed 2026-12-11 (P0.5; the fuse action is D-066, §8.2 #16). **Measured 2026-12-10** (owner, cold): two elements, 22.0 Ω and 21.5 Ω. Only a parallel connection matches the 1350 W rating: 10.87 Ω → **11.0 A at 120 V** (11.5 A at 125 V), 1.32 kW; each element alone 5.5 / 5.6 A. The single fuse carries both elements (V-09), so 15 A (D-066) |
| V-03 | Addressable LED model (data voltage, temperature rating) | Part marking | P2 | ✅ Closed 2026-12-12: **WS2812B** (owner; open to others). Data input high ≥ 0.7 VDD (3.5 V at 5 V) [`WS2812B.pdf`, p.3], so a 3.3 V GPIO is not enough: data goes through the 74AHCT125 (§8.2 #12). VDD 3.5–5.3 V; operating junction −25 to +80 °C [p.2]. The 80 °C limit is checked at the LED positions in P3.3 (R-03). Moot for v1: single-colour LEDs instead (D-076) |
| V-05 | Which PSUs exist; bench vs machine | Inventory | P0 | ✅ Closed 2026-12-12 (owner): bench supplies are the SPD1168X and Tacklife MDC01 (`bench.md`); machine supply is the IRM-90-24ST (D-071). No other supply is used |
| V-06 | FG304 port thread | Model code position 5 = D | — | ✅ Closed: 1/8" NPT female |
| V-07 | STM32F411 ROM bootloader USART pins (AN2606) | ST app note | P2 | ✅ Closed 2026-12-10: USART1, **RX PA10, TX PA9**, 8 bits even parity, baud auto-detected; entry by Pattern 1 (BOOT0 = 1, BOOT1/PB2 = 0) [AN2606 Rev 71, Table 84, p.190; Table 2]. USART2 uses PD5/PD6, which the 48-pin package lacks [DS10314 Rev 8, Figure 10, p.35], so USART1 is the only bootloader UART on the Blackpill. **P2.1 notes:** the bootloader also listens on SPI1 (PA4–PA7, PA6 driven as output) and I2C1 (PB6/PB7) [AN2606 Table 84, p.191]; keep the MAX6675 chip selects pulled high so no sensor drives MISO while the bootloader runs; OTA needs the C3 to drive BOOT0 and NRST |
| V-09 | Stock fuse location and wiring; cause of prior fuse failures | Stock schematic (`hardware/datasheets/gaggia/GAGGIA_CLASSIC_2019_Wiring_Schematic.pdf`, p. 6/8) + inspection in P3 | P3 | ✅ Closed 2026-12-12: one inline 184 °C fuse in the **common feed** after the brew (107 °C) / steam (145 °C) thermostats, carrying the full 11.0 A (V-01; stock schematic p. 6/8). Cause of the prior failures: the **underrated 10 A fuse** (owner, teardown); no second cause found. Fixed by the 15 A part (D-066, §8.2 #16) |
| V-11 | FG304 food certification | Confirmed by owner | — | ✅ Closed |
| V-12 | XDB401 range | 0–1.2 MPa confirmed | — | ✅ Closed |
| V-13 | NPT fittings engage only ~1.5–2 turns in the pump ports (all brands; port likely cut tight), but the joints held **20 bar static with no leaks** | Accepted as-is: no tapping (chips would go into the pump); PTFE paste on any refit; minimize remove/refit cycles; support the fittings; re-test at the P5 leak test; never exceed 20 bar static on the pump body | — | ✅ Closed |
| V-14 | Thread register (D-057): result recorded in `docs/reference/parts.md` | Thread gauge + calipers; order records | P0 | ✅ Closed 2026-12-10: every port in the circuit is 1/8" NPT (pump, check valve, tees, relief valve, boiler inlet, rig fittings); the only BSP thread is the XDB401 (1/4" BSP), joined by the 1/4" BSP → 1/8" NPT adapter (order 6a). Owner-identified |
| V-15 | 24 V 4 A / 5 V 1 A supply: model, certification, enclosure, common ground between outputs (expected: yes, so the brown-wire rule D-051 still applies), and whether 4 A holds up with the inside-the-machine temperatures from P3.3 (FG304 peaks at 3.5 A) | Label / datasheet; P3.3 temperature map | P3 | ❌ **Failed** 2026-12-12; unit retired by the owner, not used anywhere in the project (owner bench session; ripple in `bench.md` P0.9). WX-DC2412S: label reads "AC 220V" only, no input range, **no certification marks**; two AC terminals, no earth terminal; **open board, no enclosure**. On 120 V it regulates at light load (5.0 V, 23.7 V) but is out of its rating. Input → output open on a DMM (not a hipot test). 24 V− and 5 V− are one node (common ground; D-051 applies to this unit). 5 V ripple 296 mVpp / 22.8 mV RMS (≈ 6 %); 24 V 240 mVpp (1 %); radiates 50 mVpp into a nearby probe. Heat check not run: moot for this unit. The replacement (§8.2 #13, #15) needs its own check of these points, and its heat derating against P3.3. Replaced by D-071 (2026-12-12); those checks are V-16 |
| V-19 | **Pump speed cap**: an upper RPM limit derived from expected espresso flow, FG304 displacement (0.3 mL/rev, §8.1) and slip at pressure. A second layer if the pressure reading fails low; L-01, L-02 and L-03 still apply. The owner derived a figure earlier but never recorded it | Derivation in `docs/machine/control-design.md` (P1); owner review | P1.3 | Derivation written 2026-12-13: slip ≈ 1 mL/s per bar [MG300 datasheet p.2]; proposed L-24 = 2800 rpm command clamp. A cap can't hold pressure on its own (cold water dead-heads > 12 bar at any brewing speed), so L-03 stays the sensor-independent layer. ✅ Closed 2026-12-13: adopted as D-082 / L-24 |
| V-20 | Blackpill HSE crystal: present and its frequency (WeAct v3.1), so the firmware clocks the USART and timers from it. The internal HSI drifts −4 to +4 % over −10 to 85 °C [DS10314 Table 39, p.87], beyond the ≈ 3.3 % UART receiver tolerance [RM0383 Tables 83–84] | Board marking / WeAct schematic; confirm with the clock config on the bench | P2.3 | ✅ Closed 2026-12-13: larger can marked **SJK 25.000** = Y2, the 25 MHz HSE on PH0/PH1; smaller can marked **TSS3643** = Y1, the 32.768 kHz LSE on PC14/PC15 (owner, markings; [WeAct MiniF4x1Cx V3.1 schematic, Y1/Y2]). TSS3643 is not a frequency marking: it is Y1 because the board has only two crystals. P2.3 clocks the USART and timers from the 25 MHz HSE |

---

## 10. Calibration register

| Item | Method | Stored | Phase | Redone in the machine (D-074) |
|---|---|---|---|---|
| Pressure zero (+ ratiometric); gain = factory | Zero at atmosphere; gauge cross-check (D-061) | Settings (flash) | P4 | Zero: service mode at rest. Cross-check: needs a portafilter gauge |
| Flow slip table (RPM × bar → mL/s) | Weighed output on rig | Settings | P4 | Rig only; drift (pump wear) checked against weighed shots with GaggiaScale (P8) |
| Pump PWM duty → RPM | Tacho vs command sweep | Settings | P4 | Service mode, group open |
| Puck temperature offset | Basket probe vs side TC | Settings | P5 | In the machine |
| TC heating-rate thresholds | Shadow-mode logs vs boiler model | Constants (L-09) | P3 | In the machine |
| Boiler model parameters | Shadow-mode fit | `crates/model` constants | P3 | In the machine |
| Drip lead time (stop-at-weight) | Shots with scale | Settings | P8 | In the machine |
| Scale counts/gram, zero | M1 weight wizard | Scale flash | P8 | In the machine |
| Steam injection budget | Steam sessions | Constant (L-16) | P6 | In the machine |

---

## 11. Risk register

| # | Risk | L | I | Mitigation |
|---|---|---|---|---|
| R-01 | Holiday shipping delays parts | H | H | Order Dec 9; software phases (P1/P2) don't need them; slack rule (§6.3) |
| R-02 | Heater current exceeds fuse rating → nuisance trips (the single inline fuse sees the full 11.0 A, V-01; 10 A parts in hand; confirmed cause of past blown fuses, V-09) | M | M | 15 A fuse fitted 2026-12-11 (§8.2 #16, D-066); P5.7 still re-crimps every boiler connection |
| R-03 | Internal heat exceeds FG304 / PSU / LED ratings | M | H | P3.3 temperature map; placement; ventilation; PSU and 5 V buck derating checked in V-16 (D-071; LRS-100-24 as fallback) |
| R-04 | XDB401 over-temperature on the boiler side | M | M | V-02; PTFE thermal buffer loop if marginal |
| R-05 | Hydraulic lock in steam heat-up causes faults or relief-valve venting | M | M | L-17 logic; observed in P3, verified P6 |
| R-06 | Stuck SSR | L | H | L-11 alarm + thermal backstop (D-062); never leave the power rocker on unattended until P7 notifications work |
| R-07 | Scope creep delays espresso | M | H | Scope tiers (§2); slack only from P7/P8 |
| R-08 | Embassy / esp-hal version churn | M | M | Pin versions in P0; CI builds every target |
| R-09 | Galvanic / dezincification over years | L | M | D-065 fittings; DZR / lead-free brass; annual inspection |
| R-10 | Mains wiring error at cutover | L | H | Schematic, checklist, continuity/insulation tests, supervised heat-up |
| R-11 | Fit inside chassis tighter than expected | M | M | P3.5 measurement before CAD |
| R-12 | BLE latency spoils stop-at-weight | L | M | Predictive stop; latency go/no-go in P8 |
| R-13 | Public repo leaks secrets | L | H | D-006 policy + `.gitignore` + review |
| R-14 | No stock baseline: the model fit, puck offset and group lag lack stock-machine data after the early teardown (D-069) | M | M | D-070: semi-working reassembly after the leak fix, logged before the cutover |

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
| GaggiaScale 200 g cell + overload stop | Backlog | Pending P8.5 decision |
| Usage-learned pre-heat schedule | Backlog | |
| Link UART reception by DMA + idle-line interrupt | Backlog | Only if P2.7 shows CPU load or latency needs it (D-079 link) |
| Stock mode (easter egg) | Backlog | A profile that follows the stock machine's recorded temperature and pressure curves (owner, 2026-12-17), from the P3.2 logs. Every §5 limit still applies |
| "Insist" reminders | v1.1 | An overdue job blocks new shots until done or postponed a day; never flushing, cleaning, steam or hot water; only while the phone link works (D-094) |
| Maintenance routines chosen on the phone, started with the brew rocker | v1.1 / v2 | Backflush, descale. Cleaning with the rockers alone keeps working as on the stock machine |
| Flow-led shots | After P4.6 | Once pump leakage by pressure and speed is modeled |
| Refractometer support | Backlog | Optional TDS field in the shot log; extraction yield to compare profiles |
| Clean puck release | Backlog | Only if easy and the shot doesn't change |
| RGB status LEDs | Backlog | WS2812B + 74AHCT125 in hand; supersede D-076 if adopted |
| "Perfect shots only" setting | Backlog | Off by default. When on, a brew flick outside the brew band moves no water, so a loaded puck stays dry (owner, 2026-12-18). Without it the machine advises and the user decides |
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

All decisions accepted 2026-12-08 unless noted. This index is authoritative. A decision whose written rationale is longer than one line also has a long-form record in `docs/decisions/D-###.md` (context, rationale, consequences, alternatives); a one-line decision lives only here.

**Rule:** a new decision gets a record when its rationale is more than one line. The record is written in the same commit as the §13 entry; a superseding decision updates the old record's status.

### Process

| ID | Decision | Supersedes |
|---|---|---|
| D-001 | `ROADMAP.md` is the single source of truth; change control per §0.2 | Old `ROADMAP.md`, `soul.md` files |
| D-002 | Engineering standard (§4) adopted from GaggiaScale | — |
| D-003 | Claude implements; Jesse owns design, edge cases, features, acceptance | Teaching-mode rules in `soul.md` |
| D-004 | One repository at the top-level `Gaggia/` folder; per-target workspaces; GaggiaScale merged with history | Separate `ble-scale` repo; nested repo layout |
| D-005 | Superseded docs are deleted (git history keeps them) | — |
| D-006 | No secrets in git; `secrets.local.toml` is git-ignored | — |
| D-072 | P0 parts gate (owner decision, 2026-12-12): every §8.2 row is ordered, in hand, not needed, optional, or deferred by the owner with a needed-by date; ETAs are not tracked. #24 bottomless portafilter is an optional dial-in upgrade, not P0; #14 wear kit stays deferred to P5.6a (2026-12-11) | P0 go/no-go "All ordered; ETAs recorded" |
| D-095 | **Decisions queue** (owner decision, 2026-12-18): important choices are written in `docs/machine/decisions-queue.md` when made. Accepted ones become a line here, with long reasoning in the document that owns the topic, and leave the queue | — |

### Architecture

| ID | Decision | Supersedes |
|---|---|---|
| D-007 | Blackpill is the sole control and safety authority; the coproc only sends requests | — |
| D-008 | Standalone-first: full function without phone, tablet or scale | — |
| D-009 | Stealth: stock rockers; power rocker stays the mains kill; brew/steam rockers become low-voltage inputs | — |
| D-010 | XIAO ESP32-C3 runs custom Rust firmware (esp-hal + Embassy) | ESP8266 / ESP-01, AT-command firmware |
| D-011 | Shared `crates/proto`; postcard + COBS + CRC-16 over UART | — |
| D-012 | Connectivity after espresso (P7) | "Wi-Fi first" Phase 1 |
| D-013 | Development order: host sim → sim-on-target → shadow mode → pump rig (hydraulics bench check, D-075) → single cutover | — |
| D-014 | STM32F411 has no DAC; pump speed via external DAC *(drive superseded by D-068)* | "STM32 DAC sufficient" claim in old docs |
| D-015 | Toolchain and Embassy updated to current in P0 | Embassy 0.1 / executor 0.6 |
| D-049 | Single cutover, no interim temperature-only install | — |
| D-073 | **Stealth behavior follows the stock machine** (owner decision, 2026-12-12): the stock operating states in `docs/reference/gaggia-stock.md` (power off, brew heat-up/ready, brewing, steam heat-up/ready, hot water from the wand: what each rocker combination does, where water goes, what a lit lamp means) are the behavior spec for the stealth build (D-009). A deviation needs its own decision; PID instead of thermostats (D-058, D-060) is one | — |
| D-074 | *(Superseded by D-075)* **Pressure tester** = `tools/rig` (owner decision, 2026-12-12; [record](docs/decisions/D-074.md)): rewritten from the ground up as a Mac browser dashboard over RTT, driving the real firmware on the P4 rig (offline; built for building, torn down after P4). Calibration lives in the firmware as service modes stored in settings, so it can be redone in the machine without the rig. Dashboard commands are requests over an RTT down-channel in a `bench` build only (D-007). Core required for P4; the 2026 ESP32 tester is a comparison reference, not a spec | 2026 ESP32 pressure tester (reference only) |
| D-075 | **One bench console** (owner decision, 2026-12-12; [record](docs/decisions/D-075.md)): `tools/console` (GaggiaMod Console) is the one Mac tool for testing and calibrating the machine from P2 to P5: browser over RTT, offline; plots and logs every telemetry channel, shows state and faults; short fixed command list (STOP, pump speed, heater/solenoid/LED test outputs, service modes, MARK), requests only (D-007), `bench` build only. Calibration lives in the firmware (P2.9). P4 shrinks to a hydraulics bench check. The 2026 ESP32 tester is a comparison reference only | D-074 pressure-only tester |
| D-077 | **Units and hardware boundaries** (owner decision, 2026-12-13; [record](docs/decisions/D-077.md)): canonical units live in `crates/units` (types and arithmetic only); each sensor's raw → physical conversion is one pure function in that sensor's crate and its boundary returns units; boundary traits (`Thermocouple`, `PressureSensor`, `Tacho`, `PumpSpeed`) in `crates/drivers/io`, plain I/O as typed `embedded-hal` pin wrappers (`HeaterSsr`, `Solenoid`, `Rocker`, `StatusLed`); readings and differences are separate types, absolute pressure only inside the saturation function | §4.1 trait list (`PressureAdc`, `HeaterOutput`, `Relay`) |
| D-078 | **Plant model is `no_std`** (owner decision, 2026-12-13; [record](docs/decisions/D-078.md)): `crates/model` uses `core` + `libm`, so the same model runs on the host and on the Blackpill in `sim` builds (P2.3); it never ships in a production build, checked in CI | §3.5 "`crates/model`: `std`, must never ship in firmware" |
| D-079 | **Link UART configuration** (owner decision, 2026-12-13; [record](docs/decisions/D-079.md)): 8N1; 115200 for bring-up, 1 Mbaud after the P2.7 error-injection test; both chips on crystal clocks (Blackpill HSE, V-20); ESP32-C3 on UART1 away from the GPIO20/21 boot-log pins; OTA reflashing switches to 8E1 at a low rate with retries (AN2606); no hardware flow control | — |
| D-080 | **Link CRC: 16-bit Koopman 0xD175** (owner decision, 2026-12-13; [record](docs/decisions/D-080.md)): poly 0xA2EB, init 0xFFFF, no reflection, xorout 0, check 0x9DB1. HD 6 for every request, reply and event (≤ 93-bit data words), HD 4 for telemetry; never worse than CCITT at our lengths. CRC-16 vs CRC-32 is settled with the P2.7 error model | D-011 "CRC-16" (unspecified; first coded as IBM-3740) |
| D-081 | Integer overflow is never silent (owner decision, 2026-12-13): `firmware/machine` release builds keep overflow checks on, so an overflow panics and resets to the safe state (invariant 4) instead of feeding a wrong value to control; expected overflow uses `checked_`/`saturating_` arithmetic (§4.5) | Rust's default release behavior (silent wrap) |
| D-082 | **Pump speed cap and brewing envelope** (owner decision, 2026-12-13; [record](docs/decisions/D-082.md)): brewing envelope 10 bar at 3 mL/s with 20 °C inlet water; L-24 clamps every pump speed command at 2800 rpm (tune P4.6). The cap can't bound pressure alone (cold water dead-heads > 12 bar at brewing speeds), so L-03 stays the sensor-independent layer; V-21 and V-22 check the relief valve at full flow and the reservoir temperature. No tacho overspeed fault in v1 | — |
| D-083 | **Safety supervisor rules** (owner decision, 2026-12-13; [record](docs/decisions/D-083.md)): a pressure reading invalid for 100 ms stops the pump and latches F11 (L-25); clearing a fault needs the brew rocker switched off → on after it latched, then held 3 s; in a fault the pump stops at once and the solenoid releases after L-20; the supervisor's gate also enforces L-06. Faults are not kept across a power cycle (a deliberate local action; SelfTest re-checks); a watchdog reset latches F10 at boot | §5.1 invariant 6 "brew rocker held 3 s" (refined) |
| D-084 | **Ready notification** (owner decision, 2026-12-13): when the machine reaches Ready the ESP32-C3 notifies the owner, so a forgotten preheat is noticed; auto-off (L-19) still ends it after 45 min. Home network only, no cloud service (§2 out of scope). The same channel carries the D-062 stuck-SSR alert. The channel is chosen before P7 from: Home Assistant (local), Matter / HomeKit, self-hosted ntfy, tablet chime | — |
| D-085 | **Boiler fill management** (owner decision, 2026-12-13; [record](docs/decisions/D-085.md)): with the solenoid closed the boiler is a sealed volume, so the pump (≈ 0.3 mL/rev, counted by the tacho) and the boiler-side pressure sensor measure any void: pump slowly until the pressure rises; the volume pumped first is the water that was missing. Used before every shot (the profile starts on a full boiler), as top-ups during Active idle, and as the D-041 wake check; the mL topped up per hour is logged as a leak-rate trend. Speeds, thresholds and the top-up interval are tuned in P5; L-01, L-02 and L-13 apply unchanged | — |
| D-086 | **State machine refinements** (owner decision, 2026-12-18; provisional since 2026-12-14; [record](docs/decisions/D-086.md)): `Adjusting` replaces Heating and Cooldown, `AtBrewTemp` replaces Ready; only `AtBrewTemp` starts a shot, at any other temperature the brew rocker flushes; hot water reachable from the steam states and left by either rocker, to `Adjusting` when steam goes off; the brew rocker acts on an off → on edge; auto-off (L-19) also in the steam states; SelfTest is a sanity check with no wait, and L-11 covers a stuck SSR in every state. Details §3.6 | §3.6 transitions and SelfTest row (refined) |
| D-089 | **Flushing** (owner decision, 2026-12-18; [record](docs/decisions/D-089.md)): only a flick of the brew rocker moves water through the group, never the machine by itself; no pressure after ≈ 25 mL means no puck, so the start becomes a gentle flush and isn't logged; if V-27 shows L-13 can't be used, a fill check before and a stop after ≈ 100 mL replace it during a flush | Cooldown-only flush |
| D-103 | **How the boiler is kept full** (owner decision, 2026-12-18; [record](docs/decisions/D-103.md)): the brew LED lights only when the boiler is at temperature **and** full, so a flick starts the shot at once. `Adjusting` does both: while the boiler isn't full it pumps (solenoid released, heater off) until the pressure is 1 bar above steam pressure. It fills (1) at every start, before any heat; (2) after steam, once back in the brew band; (3) as a top-up: AtBrewTemp goes back to Adjusting when the pressure is below 0.5 bar and no water has moved for 10 min. A flick during a top-up still starts the shot; during any other fill it flushes. L-13 latches F07 (empty tank) if the boiler isn't full in time. A top-up doesn't restart the idle time (L-19). mL topped up per hour is the leak rate; other fills don't count. The steam knob is taken as closed. Starting values, tuned in P5.16 | D-085's check at every shot |
| D-104 | **No heating check while filling** (owner decision, 2026-12-18): L-09 isn't judged while the boiler is being filled, and its window starts over afterwards. After a large cold refill the thermocouple lags so far behind that F02 latched on a healthy machine in simulation. The heater is off while filling, so no heating goes unchecked; a thermocouple that fails just before or during a fill is caught up to ≈ 15 s later. Rejected: waiting for P3.4 with a known false alarm | Adds to D-101 |
| D-105 | **Brew setpoint range** (owner decision, 2026-12-18): L-27, 85 to 96 °C at the puck, so no setting can make a steam-hot boiler count as ready. Checked where the Blackpill takes the setting, whoever sends it (P2.3, P7). P3.4 checks that at 96 °C plus the measured puck offset the boiler stays below boiling. Rejected: 80 to 98 °C | — |
| D-106 | **P1 closes with two targets moved** (owner decision, 2026-12-18): warm-up overshoot and puck temperature miss in simulation, but with a placeholder boiler (D-096). They become P3 go/no-go checks, judged with the fitted model. Rejected: keeping P1 open until P3.4 | — |
| D-090 | **LED additions** (owner decision, 2026-12-18): brew LED blinks slowly while too hot; steam LED blinks slowly when hot but full of water, and is lit only while steam is really ready. A slow blink always means "not yet" | D-076 (refined: two more deviations from the stock lamps) |
| D-091 | **No automatic water injection in v1** (owner decision, 2026-12-18): one 200 mL pitcher uses ≈ 18 g of steam, and the fill check refills before the next shot. The machine estimates steam used and suggests a refill; revisit after P6 | L-16 injection (unused in v1) |
| D-093 | **Who changes which number** (owner decision, 2026-12-18): safety limits only through §0.2 and a new build; settings by the owner at any time; learned values are suggested, bounded, undoable and accepted by the owner. Only shots the owner approves count for learning; grind advice also needs a weighed dose, like-for-like shots, the median of five and three that agree | — |
| D-094 | **Maintenance reminders** (owner decision, 2026-12-18): backflush, descale (every 2 months, Gaggia manual), relief valve and pump leakage (6 months), fresh water after 2 weeks unused. They remind and never block in v1. Never empty the pump: it must not run dry, so descaling leaves water in the tank, unlike Gaggia's steps | — |

### Hydraulics

| ID | Decision | Supersedes |
|---|---|---|
| D-016 | FG304 gear pump with a check valve between pump and boiler | Stock Ulka |
| D-017 | Pressure sensor and relief valve on the boiler side of the check valve | — |
| D-018 | Relief valve 11.0 bar; firmware brew ceiling 10.0 bar | Relief valve ~12 bar; "software limit 12 bar" |
| D-019 | XDB401 0–1.2 MPa via ADS1015 with ratiometric 5 V correction | "0–12 MPa" in old test-rig code |
| D-020 | 10 µm large-area inlet filtration (in-tank preferred) | "Skip the pre-filter" |
| D-021 | *(Superseded by D-065)* Wetted path: metal fittings + PTFE; silicone suction-side only; stainless/plastic at FG304 ports; nothing new into the aluminium boiler | Barb + clamp test-rig plumbing |
| D-022 | FG304 sanitized (80 °C, ≥ 20 min, discard) before food use | — |
| D-087 | **Pressure never exceeds 12 bar, tests included** (owner decision, 2026-12-17). This is L-04 applied to every build, service mode and bench test. The relief-valve self-test keeps its lower cap (L-23); V-21 stops at 11.7 bar on the gauge. **Exception:** the unmodified stock machine, whose own pump and valve set its pressure, may exceed 12 bar while its baseline is logged (P3.2) | L-04 as a design constraint only |
| D-088 | **The relief valve releases expanding water** (owner decision, 2026-12-18; [record](docs/decisions/D-088.md)): with the pump stopped, L-02 rises to 11.6 bar so the valve (L-03) can open without a fault; each opening is logged as a health check. For steam, heating continues and the steam LED asks for the knob (L-17). Subject to V-26 and P5.18 | L-02 single threshold; L-17 pause above 6 bar; V-24 solenoid bleed |

### Thermal, electrical and safety

| ID | Decision | Supersedes |
|---|---|---|
| D-023 | Two ungrounded M4 K-type TCs (side = control, top = cross-check) on MAX31855 ×2 *(superseded by D-058 and D-060)* | Single TC on MAX6675; stock steam thermostat |
| D-024 | Six-layer safety stack (§3.4) incl. stuck-SSR detection; 184 °C fuses as the hardware last line *(relay removed by D-062; one fuse in this machine, V-09)* | "185 °C resettable switch as safety" note |
| D-025 | Fuse current rating must exceed measured heater current (15 A parts if needed) | — |
| D-026 | High-temperature terminations near the boiler (ceramic blocks / high-temp crimps); no WAGO, no soldered fuses | — |
| D-027 | 3-way solenoid driven by its own SSR with snubber; stock valve kept *(switch choice superseded by D-059)* | Brew switch switching pump + solenoid together |
| D-028 | Enclosed certified 24 V PSU + 5 V supply inside the machine (dual-output unit in hand, pending V-15); FG304 wiring rules (§3.3) *(supply choice superseded by D-071; V-15 failed)* | Bench supplies |
| D-029 | Fail-safe defaults: pull-downs, IWDG *(relay clause removed by D-062)* | — |
| D-030 | *(Superseded by D-076)* Three addressable RGB status LEDs behind the rockers; patterns TBD | Stock neon lamps |
| D-031 | v1 on perfboard; KiCad schematic before cutover; custom PCB in v2 | Stripboard / breadboard final build |
| D-032 | All 3D parts redesigned in ASA/PETG | Existing PLA-era prints |
| D-050 | Cold leak test before first heat; first heat-ups supervised | — |
| D-051 | FG304 `0V` (brown) left unconnected: with one 24 V PSU and a common-ground 5 V (non-isolated buck or the dual-output supply), logic GND is PWR_GND, and joining brown to it is forbidden by the manual. Speed linearity (> ±5 %) is irrelevant because speed is closed-loop on tacho | Old test-rig wiring (brown to logic GND) |
| D-052 | Divider standard: 10 kΩ / 20 kΩ for 5 V signals, 10 kΩ / 27 kΩ for the XDB401; pressure resolution ≈ 8.2 mbar per ADS1015 count | 10 kΩ / 27 kΩ on TACHO (3.65 V, over the 3.6 V limit); "6 mbar/count" figure |
| D-053 | FG304 DIRECTION hard-wired forward; no reverse function. The check valve blocks backflow, so reversing only pulls a vacuum on the pump outlet, and a stray reverse would starve the boiler. Pressure release at shot end is the 3-way solenoid's job | Green wire "LOW = CW (default)" / GPIO-controlled direction |
| D-054 | Relief-valve self-test as a firmware service mode (P2.8, L-23). The relief valve sits downstream of the check valve, so the pump can pressurize it through the check valve against the closed solenoid and steam knob | Manual bike-pump test only |
| D-055 | No permanent brew-head sensor in v1. The GCP boiler bolts directly to the group, the boiler TCs track it closely, and P5 calibrates the puck offset. P3.7 measures the real lag; a group surface TC is added in v1.1 only if it exceeds 2 °C at Ready. A water-path probe is rejected (drilling, leak point, wiring in the hottest wettest spot) | — |
| D-056 | *(Superseded by D-057)* Thread standard: 1/8" NPT at the two FG304 ports only (stainless, verified 27 TPI); 1/8" BSP everywhere downstream; a single stainless NPT × BSP transition at the pump outlet. NPT seals on the threads (no washer) | Unverified "1/8" fittings installed in the pump |
| D-057 | Threads are measured, not assumed: NPT is confirmed only at the FG304 ports (model code D + gauge). Every other port (tee, relief valve, check valve, boiler inlet) is identified with the thread gauge and calipers in P0 and recorded in `docs/reference/parts.md`; adapters are added only where two identified standards meet | D-056 (assumed BSP for everything downstream) |
| D-058 | MAX6675 (in hand) for the boiler TC and the measurement bead in v1: 0.25 °C steps, ≈4 Hz, plenty for a boiler with multi-second dynamics. It detects an open thermocouple but not a short; the heating-rate check (L-09) and the cutout (D-060) cover a sensor reading low. MAX31855 stays an optional upgrade | D-023 amplifier (MAX31855) |
| D-059 | 3-way solenoid switched by the RobotDyn AC dimmer module (in hand), driven fully on/off with no phase control: triac + opto-isolation, ≈0.1 A coil is well within 1 A. Verify a snubber is present (add an RC snubber if not). The Songle 10 A relay is **not** used for the heater (below the ≈10.8 A load); it may serve on the test rig | D-027 switch (separate SSR) |
| D-060 | **One boiler thermocouple** (ungrounded M4, side port) for control, as in Gaggiuino. Top port: manual-reset cutout (185 °C in hand; 170 °C recommended, ≈7 bar vs ≈10 bar at trip). The cross-check becomes a firmware heating-rate plausibility check (L-09). Accepted gap: a TC that slowly reads low is caught only by the cutout. One bead TC (on the second MAX6675) is a measurement tool for puck temperature and group lag, not a control sensor *(cutout rating: D-066)* | D-023 second TC; option A/B |
| D-061 | Brew pressure is dialed in by taste; what matters there is repeatability, which the XDB401 provides on its own. The reference gauge is an independent cross-check, not a calibration standard: it catches gross sensor-chain errors and sets the relief valve (L-03), where a wrong number is a safety issue. A ±2 % class gauge is sufficient | P4.3 five-point calibration to ±0.2 bar |
| D-062 | **No shut-off relay** (owner decision). The ZGT-40DA SSR is the only heater switch. A stuck-on SSR is detected (L-11) and alarmed, but the disconnect is thermal: the manual-reset cutout on the boiler if fitted (D-060), then the 184 °C fuses in series (as stock) *(one inline fuse in this machine, V-09)*. Trade-off accepted: a stuck SSR now ends at the cutout temperature instead of 165 °C; with a 185 °C cutout the boiler reaches ≈10 bar (P_sat) before tripping, so a 170 °C cutout (≈7 bar) is recommended. Same protection level as the stock machine *(cutout fitted, 170 °C: D-066)* | D-024 / D-029 relay clauses |
| D-063 | L-07 (over-temperature) acts on the boiler TC only; the bead TC is measurement-only (D-060) and never part of the safety path. Accepted 2026-12-10, owner decision | L-07 "either TC" wording (two boiler TCs, D-023) |
| D-064 | L-10 (TC open) acts on the boiler TC only; an open or absent bead TC marks its reading invalid and never latches a fault. Accepted 2026-12-10, owner decision | L-10 "TC open" without a sensor named |
| D-065 | Wetted path: threaded metal fittings pump → check valve → tee (relief valve, XDB401); **stock braided silicone hose tee → boiler**; food-grade silicone on the suction side; Toyox TSI-6 only for suction and atmospheric returns (1.0 MPa / ≤ 100 °C: below L-03, L-23 and boiler-side temperatures); stainless or plastic at the FG304 ports, no sealant into the pump; nothing new threads into the aluminium boiler. Accepted 2026-12-10, owner decision | D-021 (PTFE pressure line) |
| D-066 | **Thermal backstop parts** (owner decision, 2026-12-10). One 184 °C / **15 A** thermal fuse in the common heater feed, on the stock bracket on the boiler top: bolted directly to the boiler, in a small sleeve (owner, 2026-12-12; there is one bracket and screw), high-temp crimps (D-026). Where the stock machine had its fuse is not relied on (`gaggia-stock.md`). Top port: a **170 °C, ≥ 16 A, manual-reset** cutout (§8.2 #17). Manual reset, never auto-reset: with no relay (D-062) an auto-reset cutout would cycle a stuck-SSR boiler like a thermostat and hide the fault. The KSD301 185 °C / 10 A in hand is not used in the heater feed (10 A < 11.5 A; trips at the fuse temperature) | D-060 cutout rating (185 °C in hand / 170 °C recommended); D-062 "if fitted" |
| D-067 | Solenoid RC snubber used as supplied (owner decision, 2026-12-10): C1 CBB22 0.1 µF 630 V DC film (not X2-marked), MOV 10D471K. It sits across the triac in series with the coil, so a shorted C1 holds the solenoid on rather than shorting the line. Upgrade path: 0.1 µF X2 ≥ 275 VAC (§8.2 #25) | §8.2 #25 "capacitor must be X2-class" |
| D-068 | Pump speed (FG304 SPEED_IN) from a timer PWM through an RC low-pass filter, no DAC (owner decision, 2026-12-10). Full scale is 3.3 V, so speed tops out near 3100–3300 rpm (1000 rpm/V above 0.3 V; the filter resistor and the 162 kΩ input divide slightly); the owner does not need more. Pull-down on the PWM pin keeps the pump stopped through reset. The DAC module stays an upgrade for the full 300–5000 rpm range | D-014 drive (external DAC) |
| D-069 | **Early teardown** (owner decision, 2026-12-10): the machine is disassembled now to find a leak above the group during brew, and stays apart until the new parts arrive. P3.5, P3.6 and P3.8 move to the teardown; the stock-baseline tasks (P3.1–P3.4, P3.7, V-10) wait for an owner decision: stock reassembly after the leak fix, or logging on the rebuilt machine. Any reassembly passes a cold leak test (P5.10 method) before heat | P3 assumption that the machine stays assembled and stock until shadow mode |
| D-070 | Stock baseline (resolves D-069's open point; owner decision, 2026-12-10): after the leak fix the machine is reassembled semi-working to log data for the boiler model and the puck temperature offset (P3.1, P3.2, P3.4), before the cutover. Cold leak test first (D-069) | D-069 "owner decides" |
| D-071 | **Machine power supply** (owner decision, 2026-12-12; parts ordered): Mean Well **IRM-90-24ST** (24 V 3.75 A, potted, Class II, 80–305 VAC, UL62368-1 / EN60335-1) on its own mains branch with a **T3.15A 250 V time-lag fuse** on Line after the rocker. Logic 5 V from a non-isolated **Traco TSR 1-2450E** behind a Schottky + 1000 µF hold-up, then a ferrite bead and capacitors; P6KE33A TVS across 24 V at the pump. Logic GND = PSU − = FG304 black (D-051 unchanged). Smallest adequate option for the prototype; heat derating checked against P3.3 (V-16), pump current measured in P4 (V-17) | D-028 supply choice (WX-DC2412S dual-output unit, failed V-15) |
| D-076 | **Status LEDs: three red, on/off** (owner decision, 2026-12-13; [record](docs/decisions/D-076.md)) behind the power, brew and steam rocker windows, replacing the stock lamps. Patterns follow the stock lamps (D-073), with one deviation: Standby = slow power blink. Faults: blink count of the fault number on all three; F04 fast continuous blink. No WS2812B or level shifter in v1; RGB is a backlog item | D-030 (RGB addressable) |
| D-092 | **Crash handling** (owner decision, 2026-12-18): the watchdog (L-18) starts before any output is enabled and is fed only after a full safety step; a panic resets at once; both latch F10 at boot. The panic message, or the last step started before a hang, survives the reset in RAM and is then stored and reported | — |
| D-101 | **When the heating and dry-run checks apply** (owner decision, 2026-12-18; [record](docs/decisions/D-101.md)): L-09 and L-12 only while the boiler should clearly warm up, and not while steam explains the missing rise; L-13 only where an open group is ruled out (fill check, or a shot with a recognized puck). L-26 ends a flush by volume until V-27 is measured. Hot water gets no volume limit for now, only L-15: the owner checks the tank before every use, and V-27 settles it on the rig | L-09, L-12 and L-13 in every state |
| D-102 | **No separate check for a dead heater** (owner decision, 2026-12-18): a dead heater, a loose TC and a stuck TC all look like a reading that ignores the heat, and wherever the boiler should clearly warm up, L-09 acts long before L-12's 90 s. F02 covers all three and means "check the fuse, the cutout and the thermocouple" | L-12 and F05; the L-12 part of D-101 |

### Control and behavior

| ID | Decision | Supersedes |
|---|---|---|
| D-033 | Profiles mix pressure and flow phases in v1; default = flow-limited pre-infusion → 9 bar | "Flat 9 bar only" |
| D-034 | Flow estimated from tacho with a rig-calibrated slip table | — |
| D-035 | Brew temperature calibrated to the puck (basket probe) | Boiler-wall setpoint |
| D-036 | Heater feed-forward at shot start | — |
| D-037 | Steam controlled on boiler pressure (default 2.0 bar), 155 °C cap, 100 % heat below target, injection with budget | Stock 145 °C steam thermostat cycling |
| D-038 | Shot end: pump stop → hold (L-20) → solenoid release (FG304 manual) | — |
| D-039 | Hot water mode retained | — |
| D-040 | Dry run: software detection in v1; inlet vacuum sensor v1.1; VL53L0X backlog | VL53L0X Phase 7 |
| D-041 | Standby / Active modes; auto-off 45 min → Standby; remote and scheduled wake with fill check | Power-off-only auto-off |
| D-042 | Settings in flash with version + CRC; export/import | — |
| D-043 | OTA for both chips with rollback; accessible SWD port | USB-only flashing |
| D-096 | **Shot temperature dip** (owner decision, 2026-12-18): the simulated dip is judged again once P3.4 has fitted the boiler model. If it's real, first heat the element just before water flows, then fill more slowly | — |
| D-097 | **Cutting-edge control is a long-term goal** (owner decision, 2026-12-18): v1 ships simple, proven models and controllers; advanced ones follow in the §12.2 order, each adopted only when it measurably beats the version it replaces | — |
| D-098 | **Built-in profiles and flush, starting values** (owner decision, 2026-12-18): default = 2 mL/s at most 3 bar for 10 s, then a 3 s ramp to 9 bar at most 3 mL/s; flat = 9 bar at most 3 mL/s; flush = 3 mL/s at most 3 bar. Both profiles run until the brew rocker goes off (or L-15), because pumped volume says little about coffee in the cup; weight targets come with the scale (P8). Dialed in at P5.15 | — |
| D-099 | **Phase exits and hot water** (owner decision, 2026-12-18): a phase's time counts from the start of the phase; volume and weight count from the start of the shot. Hot water uses the flush values (D-098) until V-10 is measured | — |
| D-100 | **Steam, starting values** (owner decision, 2026-12-18): hot enough for steam = the boiler temperature makes at least the target less 0.5 bar; a refill is suggested after 40 g of steam (D-091), on the phone only (P7). Tuned in P6; P6.2 settles the 40 g | — |

### Connectivity

| ID | Decision | Supersedes |
|---|---|---|
| D-044 | Roles: owner (login), approved devices, guests via NFC sticker; **no remote brewing** for any role | — |
| D-045 | Shot logs on ESP32-C3 (~200, CSV); tablet is a browser only | SQLite API on tablet; Supabase |
| D-046 | Time via NTP through the C3; schedules pause without it | — |

### GaggiaScale

| ID | Decision | Supersedes |
|---|---|---|
| D-047 | GaggiaScale = former `ble-scale`; one OLED; NAU7802 target chosen by A/B vs HX711; accuracy work first | 4-cell HX711 drip-tray scale; two-OLED design |
| D-048 | Scale ↔ machine via BLE GATT to the ESP32-C3; predictive stop-at-weight | "Transport undecided" |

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
| Part specs and datasheet citations | `docs/reference/parts.md` |
| Bench equipment and measurements | `docs/reference/bench.md` |
| Parts orders: supplier, price, dates; ETA only when it matters (D-072) | `docs/reference/orders.md` |
| Stock Gaggia operation and wiring (as found); stealth behavior spec (D-073) | `docs/reference/gaggia-stock.md` |
| 2026 pressure tester: reference and P4.11 comparison with the bench console | `docs/reference/pressure-tester.md` |
| GaggiaScale build log, design rationale | `docs/scale/technical-reference.md` |
| GaggiaScale usage | `docs/scale/user-guide.md` |
| Shot guide (guest page) | `web/` content (P7.5), sourced from P5 notes |
| Printable field reference | GaggiaMod Field Reference (Design artifact, 6 pages): derived from this roadmap and the datasheets; on any conflict, this roadmap wins and the sheet is corrected |

---

## 15. Reorganization plan

Executed in P0.1 (2026-12-10) and accepted by the owner (2026-12-12). The full move/merge/remove plan and its report were retired on 2026-12-13; both are in git at tag `roadmap-v1.29.0` (§15 and `docs/reorganization-report.md`). The last open item from them, V-23 (image licensing), closed on 2026-12-18.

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

| Version | Date | Change |
|---|---|---|
| 1.41.0 | 2026-12-18 | P1 closed; its two temperature targets move to P3 (D-106); P2 is the current phase. D-104: L-09 not while filling. D-105: L-27, brew setpoint range; P2.3 and P3.4. Decisions queue empty. Current status. |
| 1.40.0 | 2026-12-18 | D-103: the brew LED means at temperature and full; `Adjusting` also fills the boiler, at start-up, after steam and for top-ups (§3.6 diagram, text and state table); L-13 while filling; L-15 wording; scope row, P1.12. |
| 1.39.0 | 2026-12-18 | D-102: L-12 and F05 retired; L-09 and F02 cover a dead heater. §5.2, §5.3, P1.9, P5.12. Current status. |
| 1.38.0 | 2026-12-18 | D-101: L-09, L-12 and L-13 apply only where a healthy machine can't trip them (measured in the simulator). New L-26: flush volume, from D-089. §3.6 flushing row. Hot water stays on L-15 alone until V-27, which now also tests pump effort and current. Stop-at-weight prediction moved from P1.9 to P8.9. P1.9 written. One open decision: L-12. P1.11 scenario count. Current status. |
| 1.37.0 | 2026-12-18 | P1.8 written and in the simulator. D-099: phase exits, and hot water until V-10 (queue settled). D-100: steam starting values. V-29: where the group and wand draw from. P1.12 must cover a shot after steaming. P1.11 scenario count. Current status. |
| 1.36.0 | 2026-12-18 | P1.7 done; its row now describes phases as a pair of ceilings. D-098: built-in profiles, flush values, and the rocker ends a shot. §3.7 and P1.11: outdated P1.10 and scenario-count notes corrected. Current status. |
| 1.35.0 | 2026-12-18 | Decisions queue settled (owner): D-095 accepted, D-096 (shot temperature dip waits for P3.4), V-28 (pressure signal near 0 bar against L-25). Model choices moved to `control-design.md`. D-097: cutting-edge control as a long-term goal (§1.1, G7), with the upgrade path in §12.2. |
| 1.34.0 | 2026-12-18 | D-095: important choices go in the decisions queue when made (§0.3); Current status shows how many are open. P1.5, P1.6 and P1.10 written, values pending; P1.6 uses two ceilings instead of switched modes. Current status. |
| 1.33.3 | 2026-12-18 | Scale code review: P8.11 (backwards calibration resets the scale) and P8.12 (stale weight). P1.10 and P1.11 marked in progress. Current status. |
| 1.33.2 | 2026-12-18 | V-23 closed (owner): the stock pictures stay. They are screen grabs from someone else's video, not the owner's diagrams (V-10, `gaggia-stock.md` corrected). Current status. |
| 1.33.1 | 2026-12-18 | P1.13 done. §3.6: too hot leaves AtBrewTemp at once, because L-22 allows no delay; too cold still waits 5 s. §3.7, §4.5: `cargo-deny` and the limits checker's tests. §12: the review's future ideas and research notes, and a "perfect shots only" setting. §14: `docs/proposals/` retired, one decisions file. V-23: the photo is also in the Keynote file. Current status. |
| 1.33.0 | 2026-12-18 | Owner review finished (decisions queue). D-086 accepted and changed; D-088 to D-094. L-02, L-11, L-13, L-15, L-16, L-17. P1.13, P5.17–P5.20, P7.11; P5.12 order; V-25 to V-27. Guests and schedules moved to v1.1. |
| 1.32.1 | 2026-12-18 | Tidy-up: P2 tasks, and the decisions inside each §13 group, are in ID order. Only rows moved. |
| 1.32.0 | 2026-12-17 | Machine reassembled and running (Current status, P3, D-070). No longer leaks. D-087: pressure never above 12 bar, tests included (L-04, V-21), except the unmodified stock machine during baseline logging (P3.2). Backlog: stock mode follows the recorded stock curves. |
| 1.31.4 | 2026-12-14 | §14: system review and research brainstorm (proposal, owner review). |
| 1.31.3 | 2026-12-14 | §3.7: `tools/check_limits.py` (§5.2 ↔ limits constants, CI) and the decisions queue. P1.5 temperature controller structure started. Current status. |
| 1.31.2 | 2026-12-14 | P1.4 done (state machine, D-086 provisional). P1.10 boiler thermal model and P1.11 runner with two scenarios started. §3.7 markers, Current status. |
| 1.31.1 | 2026-12-14 | §4.1 canonical units: W, J/K, W/K added for the boiler model (P1.10), per D-077's "added when code first uses it". |
| 1.31.0 | 2026-12-14 | D-086 (provisional, owner review pending): §3.6 state machine refinements from the P1.4 plan (hot-water entry and exit, Cooldown exits, auto-off in steam states, brew-rocker edge, SelfTest checks). Review items in `docs/machine/decisions-queue.md`. |
| 1.30.0 | 2026-12-13 | Owner feature requests: D-084 Ready notification (channel to be decided before P7; shares the D-062 alert channel), D-085 boiler fill management (fill check before every shot, top-ups during long preheats, leak-rate log). Scope rows, P1.12, P5.16, P7.10; V-24 (heat-up expansion against the check valve) with a P3.2 baseline. |
| 1.29.2 | 2026-12-13 | Owner tidy-up: §9 split into Open and Closed, each in V-number order (rows unchanged); §8.2 renamed "Parts: status" with a status on every row; V-20 closed (WeAct V3.1 schematic: SJK 25.000 = 25 MHz HSE, TSS3643 = 32.768 kHz LSE); V-22 closed by a reservoir reading in P3.3 (stock tank, expected at room temperature). Current status. |
| 1.29.1 | 2026-12-13 | §15 collapsed and the P0.1 reorganization report retired (both in git at `roadmap-v1.29.0`); V-23 carries its open image-licensing item. §3.7, §14 and P0.1 updated. |
| 1.29.0 | 2026-12-13 | Cleanup review: §3.7 and §14 match the repo (planned items marked with their phase; scale drivers under `firmware/scale/`; `orders.md` ETA wording per D-072). P4.12 writes `plumbing.md`. P2.7: request retry on timeout and link-loss detection. §12: link DMA + idle-line reception. Five images moved to `_to_delete/`. |
| 1.28.1 | 2026-12-13 | P1.3 done: `crates/control` safety supervisor (latching, output gate, D-082/D-083), CI no-HAL check. Shot timeout (L-15) assigned to P1.4. Current status. |
| 1.28.0 | 2026-12-13 | D-083: F11 pressure sensor fault (L-25), clearing needs a fresh brew-rocker press (§5.1 invariant 6), solenoid released after L-20 in a fault (§3.6), L-06 also in the supervisor's gate. `rpm` added to the canonical units (§4.1). |
| 1.27.0 | 2026-12-13 | D-082: brewing envelope and pump speed cap L-24 = 2800 rpm (closes V-19). V-21 and V-22 confirmed. P1.3 unblocked. |
| 1.26.2 | 2026-12-13 | V-19 derivation in `docs/machine/control-design.md` (owner review); `tools/pump_slip.py`. V-17 and V-18 estimates corrected for slip. V-21 (relief valve at full flow) and V-22 (reservoir temperature) proposed. Current status. |
| 1.26.1 | 2026-12-13 | Current status. ESP32-C3 TRM v1.4 and XIAO datasheet on file; UART clock and baud facts in `parts.md`. |
| 1.26.0 | 2026-12-13 | D-080: link CRC Koopman 0xD175 (refines D-011's CRC-16). D-081: overflow checks in machine release builds (§4.5). P2.7: link-quality counters, error model decides CRC width. |
| 1.25.0 | 2026-12-13 | D-079: link UART configuration (§3.5, P2.7). |
| 1.24.2 | 2026-12-13 | V-20 opened: Blackpill HSE crystal (UART clock accuracy). ESP32-C3 datasheet v2.5 on file; UART facts in `parts.md`. |
| 1.24.1 | 2026-12-13 | P1.1 (`crates/proto`) and P1.2 (`crates/units`) done; Current status. |
| 1.24.0 | 2026-12-13 | P1 plan decisions (owner). D-076 supersedes D-030: three red on/off status LEDs, stock lamp behavior, Standby slow blink, fault blink codes (§3.6, §5.3, P2.1, P2.2, P2.4, §8 #12 and new #32, V-03, V-16, travel kit, RGB to backlog). D-077: `crates/units`, sensor conversion standard, boundary traits in `crates/drivers/io` (§3.5, §3.7, §4.1, P1.2, P2.2). D-078: `crates/model` is `no_std`, on-chip only in `sim` builds (§3.5, §3.7, P1.10). |
| 1.23.6 | 2026-12-12 | V-19 opened: pump speed cap, derived in P1, owner review before P1.3; becomes an L-## only if adopted. |
| 1.23.5 | 2026-12-12 | §3.3 diagram: the solenoid switch shows its RC snubber (D-067); no wiring change (owner approved, audit fix). |
| 1.23.4 | 2026-12-12 | P8.10: bring the GaggiaScale firmware to §4 (unwrap proofs, no ignored `Result`); found by the P0 audit. |
| 1.23.3 | 2026-12-12 | D-066: the 184 °C / 15 A fuse stays, bolted directly to the boiler top in a small sleeve (owner). The stock fuse position (owner diagram vs V-09) is left unresolved and not relied on: the new build follows D-066. `gaggia-stock.md` notes it. |
| 1.23.2 | 2026-12-12 | §3.7 lists the files already at the root and in `tools/`/`docs/`: `CLAUDE.md`, `rust-toolchain.toml`, `Cargo.lock`, `tools/check_decisions.py`, `docs/reorganization-report.md` (audit). |
| 1.23.1 | 2026-12-12 | P0 closed after the completion audit (`_to_delete/` emptied by the owner); P1 is the current phase. P0 deliverables line follows D-072 (no ETAs); P8.3 line count; Current status. |
| 1.23.0 | 2026-12-12 | D-075 supersedes D-074: one bench console (`tools/console`) for P2–P5 replaces the pressure tester, `rtt-log` and the separate loggers; P2.6 rewritten, go/no-go rows in P2 and P4; P3.1, P5.11, P5.12 use it. P4 renamed "Hydraulics bench check" and shrunk: first-pass loop tuning, P4.8 profile variants moved to P5.15. Layout, travel week, schedule labels. |
| 1.22.0 | 2026-12-12 | D-074: pressure tester rewritten as `tools/rig` (Mac browser over RTT) on the real firmware; P2.6 extended, P2.9 calibration service modes, P4.11 comparison with the 2026 tester, go/no-go rows in P2 and P4; §10 gains "redone in the machine"; backlog row removed; travel-week plan. |
| 1.21.1 | 2026-12-12 | Backlog: pressure tester rewrite from the ground up (owner); the 2026 tester is reference for comparison only. `pressure-tester.md` reframed. |
| 1.21.0 | 2026-12-12 | D-073: the stealth build follows the stock operating states (`gaggia-stock.md`, from the owner's 2025 diagrams restored to `hardware/schematics/`). Rescued from `_to_delete/`: stock-state diagrams, legacy pressure tester (design record `pressure-tester.md`, source in `hardware/test-rig/`, Wi-Fi password redacted), display mockup; P5.1 noise practice list. V-10 expected behavior noted. #7 MAX6675 final: 2, no spare (owner). Reorganization report accepted (owner). §3.7, §14, Current status. |
| 1.20.1 | 2026-12-12 | V-09 closed: past fuse failures were the underrated 10 A fuse (owner); P0.5 done; R-02 cause confirmed. #7, #17, #18 order details recorded (AliExpress, 2026-12-10; #18 ×4 single-pole, 60 A). #7 count corrected to 1 ordered pending owner confirmation. Current status. |
| 1.20.0 | 2026-12-12 | D-072: P0 parts gate allows optional and deferred rows and drops ETAs; P0.4 done. #7 MAX6675 ×2 ordered; #3 micron rating accepted unknown; #6a seal held 12 bar; #24 optional. V-03 closed: WS2812B (data via 74AHCT125, junction −25 to +80 °C). Current status. |
| 1.19.1 | 2026-12-12 | Order log reviewed: #1, #3, #4, #5, #6a, #6b, #8 in hand (owner); #7 MAX6675 not ordered, 1 in hand, 2 more needed before P3. V-05 closed; WX-DC2412S retired and removed from inventory and bench setup (history kept in V-15, P0.9, D-071). V-16–V-18 dated. Current status. |
| 1.19.0 | 2026-12-12 | D-071: machine PSU is the IRM-90-24ST on a T3.15A time-lag branch fuse; 5 V from a TSR 1-2450E behind a Schottky + 1000 µF hold-up, with a ferrite bead and a TVS at the pump (supersedes D-028's supply choice). Parts ordered from Digi-Key (§8.2 #13, #15, #26–#31). §3.3 diagram and rules, P2.4, P3.3, P4.10, go/no-go rows, R-03; V-16 (arrival and heat), V-17 (pump current), V-18 (below 300 RPM) added. Current status. |
| 1.18.6 | 2026-12-12 | P0.9 done: ripple for all three supplies on one method (`bench.md`); 2026-06-09 SPD1168X record superseded. V-15 fails (WX-DC2412S: 220 V-only rating, no certification, no enclosure, ≈ 6 % ripple on 5 V); §8.1, §8.2 #13/#15 now needed, part choice pending the owner's go/no-go. Current status. |
| 1.18.5 | 2026-12-12 | §8.2 #25: snubber measured, R2 = 220.5 Ω (220 Ω ±1 %), C1 = 99 nF (owner). Removed from the owner's open bench checks. |
| 1.18.4 | 2026-12-11 | §8.2 #14 wear parts deferred by owner (needed by P5.6a, Jan 5). |
| 1.18.3 | 2026-12-11 | Leak found and fixed at the steam wand–boiler O-ring (stopgap until P5.6a); wiring photos done (P3.6); group gasket dropped from #14 and P5.6a; #16 marking confirmed; reassembly no longer blocked by wear parts. Current status. |
| 1.18.2 | 2026-12-11 | §8.2: #16 15 A fuse fitted + spare (R-02 mitigated); #2 needle valve is 1/4" NPT with reducer in hand (thread register); #14 wear kit not yet ordered. Current status. |
| 1.18.1 | 2026-12-11 | P0.8 done (secrets template, ignore rules, history clean). P0.5 triaged: V-01 closed, every open §9 check dated, owner steps in `bench.md`. P0.9: `bench.md` ripple method, SPD1168X record with its real conditions, scope/AD3 setups. P0.4: order log `docs/reference/orders.md` (§14). Current status. |
| 1.18.0 | 2026-12-10 | D-070: semi-working reassembly after the leak fix to log the boiler model and puck offset (resolves D-069's open point); R-14 mitigation; Current status (session end: next actions, blockers). |
| 1.17.0 | 2026-12-10 | D-069: machine disassembled early to find a brew-time leak above the group; P3.5/P3.6/P3.8 pulled forward with a teardown checklist; stock baseline (P3.1–P3.4, P3.7, V-10) pending an owner decision; R-14 added; Current status and week 1 updated. |
| 1.16.2 | 2026-12-10 | P0.7 done: `.github/workflows/ci.yml` (host, machine, scale, coproc, decision records) green on `main`; check script in `tools/check_decisions.py`. |
| 1.16.1 | 2026-12-10 | P0.6 done: Rust 1.100.1 pinned (`rust-toolchain.toml`); machine on Embassy executor 0.10 / embassy-stm32 0.6 / time 0.5 / defmt 1; scale unchanged (current; embassy-nrf 0.11 holds embassy-sync at 0.8); `firmware/coproc` skeleton (esp-hal 1.3, esp-rtos 0.5, esp-log defmt) builds; probe-rs 0.32 and espflash 4.7 installed. |
| 1.16.0 | 2026-12-10 | D-068 supersedes the D-014 drive: pump speed by PWM + RC filter (≈3100–3300 rpm max), DAC kept as an upgrade. Diagram, layout, P2.2, P2.4, pin table, P2 go/no-go, §8.1, V-04 (deferred), calibration table updated. |
| 1.15.0 | 2026-12-10 | D-067: snubber used as supplied, X2 swap noted as an upgrade. V-07 closed (AN2606 Rev 71: USART1 PA10/PA9; SPI1/I2C1 notes for P2.1). V-02 rating found (−40 to 105 °C, maker's page). V-05/V-15: machine PSU is WX-DC2412S. V-03 LEDs TBD; V-08 ESP32 board chosen in P2. |
| 1.14.2 | 2026-12-10 | §8.2 #25: snubber markings recorded (C1 not X2-marked; R2 to be measured). V-01 fuse note points to D-066. |
| 1.14.1 | 2026-12-10 | §8.2: #7 MAX6675, #17 170 °C cutout, #18 ceramic terminal blocks ordered; cutout marking check on arrival. |
| 1.14.0 | 2026-12-10 | D-066: one 184 °C / 15 A fuse on the stock bracket; 170 °C ≥ 16 A manual-reset cutout bought for the top port (amends D-060 rating, D-062 "if fitted"); KSD301 185 °C / 10 A not used in the heater feed. Diagrams, P5.7, §8.1, §8.2 #16/#17, R-02 updated; P3.8 stock 145 °C thermostat fitted. |
| 1.13.1 | 2026-12-10 | V-09: stock schematic shows the single 184 °C fuse in the common heater feed; elements fed separately, shared return. |
| 1.13.0 | 2026-12-10 | D-065 supersedes D-021: stock braided silicone hose tee → boiler; TSI-6 suction/returns only. One inline thermal fuse (V-09 partial): 15 A part required (§8.2 #16, R-02); diagrams, L-08 wording, F05 updated. Generic snubbers in hand (#25). |
| 1.12.2 | 2026-12-10 | V-01 measured (22.0 / 21.5 Ω, 11.0 A total); fuse sizing tied to V-09. Stock pump→boiler line is braided silicone, not PTFE. Solenoid module needs an RC snubber (§8.2 #25, P2.5). |
| 1.12.1 | 2026-12-10 | V-14 closed: all ports 1/8" NPT except the XDB401 (1/4" BSP, via adapter 6a). §3.2 diagram corrected (check valve is 316 stainless NPT, per §8.2). |
| 1.12.0 | 2026-12-10 | D-064: L-10 (TC open) acts on the boiler TC only; an open or absent bead TC never latches a fault (owner decision). |
| 1.11.0 | 2026-12-10 | D-063: L-07 acts on the boiler TC only (owner decision; wording left over from two boiler TCs, D-023/D-060). Value unchanged. |
| 1.10.4 | 2026-12-10 | Ticked P0.3; status updated (L-07 wording question raised to owner). |
| 1.10.3 | 2026-12-10 | §13: records only for decisions with more than one line of rationale; rule added for new decisions (owner decision). |
| 1.10.2 | 2026-12-10 | Ticked P0.1, P0.2 (method noted), P0.10, P0.11; status updated. |
| 1.10.1 | 2026-12-10 | P0.1, P0.2, P0.10 executed; reorganization report added to §14; status updated. |
| 1.10.0 | 2026-12-10 | §15: old `wiring.md`/`pinout.md` removed instead of rewritten in P0.1; `pinout.md` is written in P2.1 when wired, `electrical.md` moves into P5.1 (owner decision). |
| 1.9.3 | 2026-12-10 | §3.7/§15: datasheets stay git-ignored (third-party copyright, public repo); `hardware/datasheets/README.md` lists sources instead (owner decision). |
| 1.9.2 | 2026-12-10 | Level shifter in hand (SN74AHCT125N ×6). |
| 1.9.1 | 2026-12-10 | Order status: P4 rig parts and bead TC ordered; terminal blocks, wear kit, bottomless portafilter ordering. Level shifter now needed; fuses in hand are 10 A (R-02, V-01). Chip/transistor stock added to inventory. |
| 1.9.0 | 2026-12-09 | D-060: single boiler TC + manual-reset cutout in the top port; L-09 becomes a heating-rate plausibility check; second boiler TC removed from the order list; bead TC ×1 specified; 170 °C cutout recommended. |
| 1.8.0 | 2026-12-09 | D-062: shut-off relay removed; thermal backstop (cutout + fuses) is the disconnect for a stuck SSR. Invariants, limits, state table, power diagram, P2/P5 tasks, order list and R-06 updated. |
| 1.7.1 | 2026-12-09 | Order list: fuses, wiring kit, perfboard in hand; spring clamps added; compression fittings deferred to the P5 boiler line (Toyox TSI-6 silicone, rated 1.0 MPa / ≤100 °C water, used only for suction and atmospheric returns per D-021). |
| 1.7.0 | 2026-12-09 | D-061: reference gauge is a cross-check, not a calibration standard; P4.3, P4 go/no-go, calibration register and order item 4 relaxed accordingly. |
| 1.6.2 | 2026-12-09 | Check valve quantity 1 (owner decision). |
| 1.6.1 | 2026-12-09 | Check valve respecified M×M (flow direction); XDB401 G1/4 adapter added (order 6a); V-14 notes sensor thread. |
| 1.6.0 | 2026-12-09 | D-058 MAX6675 in v1 (supersedes the MAX31855 choice); D-059 solenoid via RobotDyn triac module (supersedes separate SSR); Songle relay ruled out for the heater; V-15 opened for the dual-output supply; inventory and order list updated (NFC stickers, test weight, filament, solenoid SSR removed; buck, level shifter, PSU conditional). |
| 1.5.1 | 2026-12-09 | §8.2 order list rewritten to current decisions (stainless NPT check valve, NPT rig parts, PTFE paste, option A/B items) and grouped by the phase that needs each part. |
| 1.5.0 | 2026-12-09 | Added P3.8 wear-part survey (group leak, steam hiss, overheat history), P5.6a wear-part refresh, order item 22 (gasket and seal kit). |
| 1.4.2 | 2026-12-09 | V-13 closed: shallow NPT engagement accepted after a 20 bar static leak test. |
| 1.4.1 | 2026-12-09 | V-14: rig fittings confirmed NPT from order records; check valve specified NPT M × NPT F. |
| 1.4.0 | 2026-12-09 | D-057 supersedes D-056: only the pump ports are confirmed NPT; all other threads are identified before assembly (V-14 thread register). §3.2 rule rewritten. |
| 1.3.2 | 2026-12-09 | V-13 updated: pump label and gauge readings confirm NPT on both sides; open issue is now the short engagement. |
| 1.3.1 | 2026-12-09 | V-13 corrected: the fittings' thread type is unconfirmed (not established as BSP); verification methods added. |
| 1.3.0 | 2026-12-09 | D-056 thread standard (NPT at pump, BSP downstream). V-06 closed from the model code (1/8" NPT); V-13 opened for the BSP fittings now in the pump. §8.1 pump model decoded; order #15 specified, #15a thread gauge added. |
| 1.2.0 | 2026-12-09 | Added D-053 (pump direction hard-wired forward), D-054 (relief-valve self-test, P2.8, L-23) and D-055 (no permanent brew-head sensor in v1; P3.7 measures group lag). Backlog: group TC, self-test reminder. |
| 1.1.0 | 2026-12-08 | Added D-051 (FG304 brown wire unconnected) and D-052 (divider standard, 8.2 mbar/count). §3.3 grounding and divider rules; P2 peripheral notes; P5 brown-wire check; field reference added to §14. Scope tiers renamed Required / Stretch / Backlog; status block reformatted. |
| 1.0.0 | 2026-12-08 | Initial master roadmap. Supersedes all prior roadmaps, soul documents and design notes. Establishes D-001–D-050, limits L-01–L-22, phases P0–P9, engineering standard from GaggiaScale. |
