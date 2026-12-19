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

### Flickering pressure reading hid an over-pressure (P1.3 review)

- **Symptom:** found in the P1.3 final review (2026-12-13), not on hardware. A pressure reading alternating every 50 ms between 12 bar and unreadable latched nothing for 2 s; the pump kept running.
- **Investigation:** a throwaway test fed that pattern to `Supervisor::step`. Neither F06 (L-02, 200 ms) nor F11 (L-25, 100 ms) latched.
- **Root cause:** each kind of sample restarted the other fault's window: an unreadable sample cleared the over-pressure start time, and a valid one cleared the invalid-reading start time. A loose sensor connector under pressure produces exactly this.
- **Fix:** an unreadable sample neither starts nor ends an over-pressure window, so the pattern latches F06 at 200 ms. The relief valve (L-03) was the mechanical backstop meanwhile. Test: `an_unreadable_sample_does_not_restart_the_over_pressure_window`, which fails without the fix.
- **Commit:** 128d044

### NaN reading counted as valid (P1.3 review)

- **Symptom:** found in the same review. A pressure reading of NaN tripped neither F06 nor F11 and the pump ran; a NaN boiler reading kept the heater off but latched nothing.
- **Investigation:** throwaway test with `Some(Bar::new(f32::NAN))` for 2 s.
- **Root cause:** every comparison with NaN is false, so NaN was neither "over" nor "invalid". `Readings` only treated `None` as invalid.
- **Fix:** the supervisor treats NaN and ±infinity exactly like `None`: F11 after 100 ms (L-25), F03 at once (L-10). The heater gate also rejects a non-finite temperature on its own. Tests: `a_non_finite_pressure_reading_latches_f11_after_100_ms`, `a_non_finite_boiler_reading_latches_f03_and_cuts_outputs_in_the_same_step`, both failing without the fix.
- **Commit:** 9f08543

### Boiler model stalled short of its steady state (P1.10)

- **Symptom:** `the_boiler_settles_where_heater_power_equals_the_losses` failed: after 20 000 simulated seconds at 20 W the boiler sat at 37.97 °C against an analytic 38.18 °C, and stayed there.
- **Investigation:** the time constants were a few hundred seconds, so the run was long enough. The per-step change near equilibrium was about 1e-6 °C at a 10 ms step.
- **Root cause:** the state was `f32`. At 38 °C half an `f32` ulp is ≈ 1.9e-6, so `t + dt × rate` rounded back to `t` once the rate fell below ≈ 2e-4 °C/s: the integration stopped moving.
- **Fix:** the model's state is `f64` internally, with `Celsius` (`f32`) only at the accessors. The test tolerance was tightened from 0.1 °C to 0.01 °C. Same commit as the model (found before it was committed).
- **Commit:** see `feat(model)` for P1.10

### A steam-hot boiler could start a shot (P1.4 state machine)

- **Symptom:** found in the owner review (2026-12-18), not on hardware. Steam, then hot water, then steam rocker off, then a brew flick: a shot started with the boiler far above brew temperature. L-22 forbids that.
- **Investigation:** followed the path through §3.6. Hot water went straight to `Ready` when the steam rocker went off, and `Ready` started a shot without looking at the temperature.
- **Root cause:** `Ready` meant "was at brew temperature once". Nothing took the machine out of it when the temperature changed.
- **Fix:** `AtBrewTemp` replaces `Ready` and holds only while the temperature is in the band (`BrewBand`); `Adjusting` replaces Heating and Cooldown. Only `AtBrewTemp` starts a shot; anywhere else a brew flick flushes (D-086, D-089). Test: `a_steam_hot_boiler_never_starts_a_shot_after_hot_water`.
- **Commit:** 01ee4ae

### Stuck-SSR check: false alarm on leftover heat, and a late catch (L-11)

- **Symptom:** two faults in one check, both found on the host. The first limit (2 °C in 20 s) would have tripped after an ordinary switch-off. The first always-on version then caught some stuck SSRs up to 10 s late.
- **Investigation:** the simulated healthy boiler rises ≈ 6 °C after the heater goes off, because the element is hotter than the water; a stuck SSR gives ≈ 23 °C in 20 s. Rereading the new check showed that its window restarted every 20 s, so a rise across a restart was measured in two halves.
- **Root cause:** the limit was set without the element's stored heat, and the window was fixed instead of rolling.
- **Fix:** the limit is 10 °C (D-086, provisional until the P3.2 logs). The check keeps the lowest reading of each second for the whole window. Tests: `leftover_element_heat_after_switch_off_is_not_a_stuck_ssr`, `an_ssr_that_sticks_at_any_moment_is_caught_after_the_same_rise`.
- **Commits:** fab5eca, aa56c2d

### cargo-deny failed before checking anything (CI)

- **Symptom:** the first CI run with `cargo-deny` (b877fe4, 2026-12-18) failed in at least three of the four workspaces, including the root one, which has few dependencies.
- **Investigation:** the tool wasn't installed on this Mac when the job was written. Installed in CI's version (0.22.2), it reported `unexpected argument '--config' found`.
- **Root cause:** the job passed `--config` after `check`, where this version rejects it.
- **Fix:** no argument. The tool finds `deny.toml` at the repository root by itself. Run `cargo deny --manifest-path <workspace>/Cargo.toml check` locally before pushing a dependency change.
- **Commit:** 8310a7f

### A ramp made the pressure overshoot (P1.6, found in P1.7)

- **Symptom:** in the simulator only. After a 2 mL/s fill, a 0.5 s ramp to 9 bar overshot by up to 0.75 bar at 3 mL/s and 1.76 bar at 8 mL/s. The go/no-go limit is 0.5 bar.
- **Investigation:** the profile engine changes the ceilings in every step of a ramp. The controller's ramp test only covered pressure holding the pump, so ramps where flow holds it were scanned over ramp time, flow and puck size.
- **Root cause:** while flow held the pump, any change of the ceilings restarted the pressure integral from the present flow. In a ramp that happened in every step, so water that was only building pressure was counted as flow through the puck.
- **Fix:** the integral restarts only when the pressure ceiling comes down, the one case where the switch would jump. The same ramps now give 0.05 and 0.82 bar; the second still misses, so fast ramps at high flow stay a known limit (`control-design.md`). Tests: `a_ramp_while_flow_holds_the_pump_does_not_count_the_fill_as_puck_flow`, `a_constant_pressure_ceiling_does_not_count_the_rise_as_puck_flow`.
- **Commits:** e8a61af, d51c971

### F02 on a healthy machine after a large refill (L-09, found in P1.12)

- **Symptom:** in the simulator only. After long steaming, the boiler was refilled, the heater ran at full power, and F02 (TC implausible) latched about 16 s later.
- **Investigation:** 21 combinations of steaming time and cooling were tried: 11 tripped. The smallest refill was 28 mL after 15 min in Standby, or 60 mL after cooling without a flush.
- **Root cause:** the 30 s window covered the fill as well. The prediction counts the cold water at once, but the thermocouple lags, so its reading was still falling while the heater already ran. The measured rise came out below half the prediction.
- **Fix:** nothing is judged while the boiler is being filled, and the window starts over afterwards (D-104). Tests: `filling_starts_the_heating_check_over`, `a_cold_wake_after_steaming_is_not_taken_for_a_broken_tc`.
- **Commit:** f1d6a62

## Known limitations and open items

- **An empty tank isn't detected in a flush or in hot water.** It looks like an open group or knob (D-101, V-27). A flush stops after L-26, hot water only after L-15.
- **A boiler with air in it looks full.** Compressed air gives pressure too. After the boiler was open or drained, fill it with a flush or hot water first (D-103).
- A ramp shorter than 1 s with more than 3 mL/s allowed can overshoot 9 bar by more than 0.5 bar in simulation. No built-in profile does this.

- L-11 can't see a stuck SSR while the controller keeps switching the heater on: it needs 20 s of commanded off to judge. When the boiler passes its target the controller stops asking, and the check starts.

- No tasks yet: both `main`s log and park. Tasks arrive in P2.3 (machine) and P7 (coproc).
- The crates in `crates/drivers/*` have no tests yet; P2.2 adds the `embedded-hal-mock` tests §4 requires.
- V-08 (the XIAO's external-antenna solder bridge) is still unchecked; it matters once Wi-Fi/BLE start in P7.
