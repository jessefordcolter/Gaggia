# Machine — Technical Reference

Build log for the machine side: the Blackpill controller (`firmware/machine`) and the XIAO ESP32-C3 co-processor (`firmware/coproc`). Rules for this document: `ROADMAP.md` §4.4. Part specs and datasheet citations live in `docs/reference/parts.md`, not here.

## Toolchain

Set up in P0.6 (2026-12-10).

| Item | Version | Notes |
|---|---|---|
| Rust | 1.100.1, pinned in `rust-toolchain.toml` (repo root) | Applies to every workspace; installs `thumbv7em-none-eabihf` and `riscv32imc-unknown-none-elf` |
| Blackpill HAL | embassy-stm32 0.6, embassy-executor 0.10, embassy-time 0.5 | Logging: defmt 1 over RTT (defmt-rtt 1, panic-probe 1) |
| ESP32-C3 HAL | esp-hal 1.3, esp-rtos 0.5 (Embassy executor), esp-bootloader-esp-idf 0.7 | Logging: esp-log 0.1 with defmt over USB-Serial-JTAG; panics via esp-backtrace 0.21 |
| Flasher, Blackpill | probe-rs 0.32 (`cargo install probe-rs-tools --locked`) | Chip name `STM32F411CEUx` |
| Flasher, ESP32-C3 | espflash 4.7 (`cargo install espflash --locked`) | Decodes the defmt output |

Embassy crates move in lockstep: bump one only with the set its HAL depends on.

CI (`.github/workflows/ci.yml`, P0.7) runs the same checks on every push to `main` and every PR: host crates, machine, scale, coproc, and `tools/check_decisions.py`. Flashing stays a manual step (table below).

## Build & flash

| Board | Connection | Command (in the firmware folder) | Expected |
|---|---|---|---|
| Blackpill (STM32F411CEU6) | ST-Link (SWD) | `cargo run --release` | `[INFO ] machine: boot` |
| XIAO ESP32-C3 | USB-C (the chip's USB-Serial-JTAG) | `cargo run --release` | ESP-IDF 2nd-stage bootloader lines, then `[INFO ] coproc: boot` |

If espflash finds no port, hold **BOOT** while plugging in the XIAO to force download mode.

## Bring-up log

### 2026-12-10: P0.6 skeletons on hardware

- **Blackpill:** flashed through an ST-Link V2-1 (probe-rs 0.32) in 0.8 s; RTT printed `machine: boot`. [Measured, 2026-12-10, bench]
- **XIAO ESP32-C3:** espflash reports esp32c3 revision v0.4, 40 MHz crystal, 4 MB flash, Wi-Fi + BLE; partition table nvs / phy_init / factory (4 MB app slot). Flashed over USB-C and printed `coproc: boot`. [Measured, 2026-12-10, bench]

## Bugs

### Boot log never printed (defmt level filter)

- **Symptom:** after the P0.6 update, `probe-rs run` flashed the Blackpill ("Finished in 0.84 s") but printed no log line, with no error.
- **Investigation:** the flash and RTT attach worked (no probe-rs warning), so the message was missing from the image rather than lost in transport.
- **Root cause:** defmt filters log levels at compile time. Without the `DEFMT_LOG` environment variable at build time it keeps only `error`, so `defmt::info!("machine: boot")` was compiled out. The same applied to the coproc.
- **Fix:** `[env] DEFMT_LOG = "info"` in `firmware/machine/.cargo/config.toml` and `firmware/coproc/.cargo/config.toml`. Both boards then printed their boot line.
- **Commit:** d511459

### CI run failed with no jobs (workflow YAML did not parse)

- **Symptom:** the first CI run (commit ad2eb77, 2026-12-10) ended as *failure* within a second. It had no jobs, and GitHub listed it under the file path instead of the workflow name "CI".
- **Investigation:** a run with zero jobs and no name means GitHub could not load the workflow file. A local YAML parser (Ruby Psych) reported "mapping values are not allowed in this context" at line 65.
- **Root cause:** the scale job's step `run: echo "HOST=$(rustc -vV | sed -n 's/^host: //p')" >> "$GITHUB_ENV"` was a plain (unquoted) YAML scalar containing `: `, which YAML reads as a mapping.
- **Fix:** made that step a block scalar (`run: |`). Rule from now on: parse `.github/workflows/*.yml` locally before pushing (`ruby -ryaml -e 'YAML.load_file(ARGV[0])' <file>`). The next run passed all five jobs.
- **Commit:** 36dcf17

## Known limitations and open items

- No tasks yet: both `main`s log and park. Tasks arrive in P2.3 (machine) and P7 (coproc).
- The crates in `crates/drivers/*` have no tests yet; P2.2 adds the `embedded-hal-mock` tests §4 requires.
- V-08 (the XIAO's external-antenna solder bridge) is still unchecked; it matters once Wi-Fi/BLE start in P7.
