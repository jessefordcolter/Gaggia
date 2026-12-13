# P0.1 reorganization report (§15)

Executed 2026-12-10, commits `18eb726` → this report's commit. One-time record for owner review (P0 go/no-go: "§15 report reviewed"). Nothing was deleted: everything removed is in the git-ignored `_to_delete/` (≈ 1.2 GB, of which ≈ 0.85 GB is `target/` build output).

## Result

| Go/no-go (P0) | Status |
|---|---|
| Single repository at the top-level folder; `ROADMAP.md` at root | ✅ |
| Duplicate or superseded documents | 0 in the repo; all in `_to_delete/` |
| GaggiaScale history preserved | ✅ `git log -- firmware/scale` shows the original 7 commits |
| Builds | `cargo check`/`cargo test` at root; `cargo build` in `firmware/machine` and `firmware/scale` |

## Moves, merges and removals

| From | Action | To |
|---|---|---|
| Inner `Gaggia/` repo (`.git`, Cargo, crates, docs, hardware) | Moved up; history kept via `git mv` | repo root |
| `Gaggia/runner/`, `memory.x`, `.cargo/` | Moved; own workspace, package renamed `machine` | `firmware/machine/` |
| `Gaggia/drivers/{ads1015,fg304,max6675,xdb401}` | Moved (stubs) | `crates/drivers/` |
| `Gaggia/drivers/{hx711,vl53l0x,esp32c3}` | Removed (D-047, D-040, D-010) | `_to_delete/` |
| `Gaggia/hardware/3d-prints/` | Moved | `hardware/cad/legacy/` |
| Wiring schematic PDF; GaggiaOLD Classic Pro parts diagram + user manual | Moved (git-ignored) | `hardware/datasheets/gaggia/` |
| `Gaggia/hardware/schematics/*.key`, `hardware/firmware/esp8266/` | Removed (D-010) | `_to_delete/` |
| `Gaggia/archive/` (old C/PlatformIO) | Removed | `_to_delete/` |
| `GaggiaScale/` | History rewritten into `firmware/scale/` (paths only) and merged; old commit IDs change (`e52b52b` → `e0d2480`) | `firmware/scale/`; original repo in `_to_delete/GaggiaScale-repo/` |
| `GaggiaScale/TECHNICAL_REFERENCE.md`, `USER_GUIDE.md` | Moved + P0.10 fixes | `docs/scale/` |
| `GaggiScale_Soul.md`, `_Build_Guide.md`, `_TDD_Addendum.md` | Still-valid rationale merged | `docs/scale/technical-reference.md` |
| `docs/PARTS.md`, `docs/components/*` | Rewritten from datasheets | `docs/reference/parts.md` |
| `docs/bench/*`, `docs/instrument_course.md`, GaggiaOLD `PressureTester` | Condensed (owner: mine, then remove) | `docs/reference/bench.md` |
| `docs/overview.md` | Rewritten | `README.md` |
| `docs/hardware/wiring.md`, `pinout.md` | Removed; rewritten later (v1.10.0: P2.1, P5.1) | `_to_delete/` |
| `docs/firmware/*`, `docs/hardware/bom.md` | Removed (superseded by roadmap) | `_to_delete/` |
| `soul.md`, `state_machine.md`, old `ROADMAP.md` (all copies) | Removed (D-001) | `_to_delete/` |
| GaggiaOLD videos, `stm32f4-hal.pdf` | Moved (git-ignored) | `media/` |
| Rest of `GaggiaOLD/` (incl. GaggiaUI display code) | Removed | `_to_delete/GaggiaOLD/` |
| `.DS_Store` everywhere | Removed; git-ignored | `_to_delete/` |

## Errors found in the old documents

These were not carried over. Each is either fixed by a decision or confirmed against a datasheet:

- **"STM32F411 has a 12-bit DAC, no op-amp needed."** Wrong: DS10314 Rev 8 lists one ADC and no DAC. SPEED_IN needs the external DAC module (V-04).
- **FG304 brown wire to logic GND** (PressureTester rig). Superseded by D-051 (left unconnected; the manual allows it).
- **10 kΩ / 27 kΩ on the tacho** (3.65 V, over the limit) and **"6 mbar/count"**. Superseded by D-052.
- **FG304 "20 bar max"** (old pump notes). That is the pump head's *static* rating. The FG manual says discharge **must not exceed 12 bar**.
- **FG304 continuous current.** It's 2.5 A only at 25 °C ambient and fluid, with derating above that (manual p. 3). Relevant to V-15 and the P3.3 temperature map.
- **MAX6675 open-TC detection** needs T− grounded (datasheet p. 5). The old notes didn't say so. Check this at P2.4 with the ungrounded M4 thermocouple.

## Owner decisions taken during P0.1

- v1.9.3: datasheets stay git-ignored; `hardware/datasheets/README.md` lists them by document ID.
- v1.10.0: `electrical.md` moves to P5.1, `pinout.md` to P2.1 (when wired).
- PressureTester: method notes mined into `bench.md`, then removed.

## Left open

- **`_to_delete/`**: for the owner to review and empty.
- **Not pushed**: `main` is ahead of `origin/main`, and the tags `roadmap-v1.9.3` and `roadmap-v1.10.0` are local.
- **Datasheets not on file** (XDB401, ZGT-40DA, DAC, ESP32-C3, PSU, …): listed in `parts.md`. Their specs stay *unverified* until added.
- **Ideas from the old scale planning docs** (post-shot "golden ratio" analysis, caffeine estimator, other easter eggs, NFC on the scale) are not in roadmap scope. They're retired with those files. Re-adding any of them means a §12 backlog entry.
- **`wiring.md` noise-practice list** (decoupling, analog routing, single ground point): worth revisiting when `electrical.md` is written in P5.1. It's in `_to_delete/Gaggia-repo/docs/hardware/wiring.md`.
- **Image licensing:** `hardware/images/` is committed and includes third-party pictures (`HX711_hookup_guide.png`, moved to `_to_delete/` in the 2026-12-13 cleanup review with two Gaggiuino schematics and two FG304 manual screenshots; the stock wiring images; also the Gaggia product photo inside `hardware/schematics/stock-operation/0-wiring.png` and `overview.jpg`). Check them before treating the repo as clean to publish.

## Owner review (2026-12-12)

The owner read this report and accepts it. Before `_to_delete/` is emptied, these were restored (v1.21.0):

- `GaggiaSchematics.key`, `StateMachines.key` → `hardware/schematics/`, with their images in `stock-operation/`. They document how the stock machine works; the stealth build follows them (D-073). The removal reason "D-010" in the table above was wrong for these files.
- GaggiaOLD `PressureTester` source → `hardware/test-rig/legacy-pressure-tester/` (Wi-Fi password redacted), design record in `docs/reference/pressure-tester.md`.
- `GaggiaDisplayV0.1.png` → `hardware/images/` (later removed by the owner, 2026-12-12, with `GCP_120v.jpg` and `Gaggia Purchase.png`: not needed).
- The `wiring.md` noise-practice list → ROADMAP P5.1.

Checked and not needed: every GaggiaOLD datasheet is already in `hardware/datasheets/` (the STM32 datasheet there is the newer revision); the GC9A01 display and rotary-encoder notes are out of scope.
