# CLAUDE.md — GaggiaMod

Read this first, every session. Then read `ROADMAP.md` → *Current status* and the active phase.

## Authority

- **`ROADMAP.md` (this folder) governs everything.** Any other doc, comment or memory that disagrees is wrong and gets fixed.
- **Change control (§0.2):** a change to a decision (`D-###`), limit (`L-##`), scope or phase is made in `ROADMAP.md` first: new or superseding decision, version bump, changelog entry, commit `docs(roadmap): …`. Then implement.
- The `ROADMAP.md`, `soul.md` and `state_machine.md` inside `Gaggia/` and at this level (other than this folder's `ROADMAP.md`) are **superseded** (D-001). Don't follow them; §15 removes them.

## Roles (§0.3)

- **Jesse:** design, features, edge cases, acceptance (go/no-go), all physical and mains work. He decides; ask when a choice is his.
- **Claude:** implementation, reviews, research, keeping docs current, all to the engineering standard (§4).
- Jesse prefers: concise and direct, minimal complexity, offline-first. Explain the *why* behind structure, briefly.

## Hard rules

1. **Safety (§5) is not negotiable.** Code must enforce invariants 1–6. Every limit constant cites its `L-##` and matches §5.2 exactly. Faults latch and are never cleared remotely.
2. **The Blackpill is the only authority over actuators (D-007).** The ESP32-C3 only sends requests.
3. **Never delete files.** Move them to `_to_delete/` (git-ignored); Jesse empties it.
4. **Never commit secrets** (public repo, D-006): Wi-Fi credentials, PINs, anything identifying the home. They live in git-ignored `secrets.local.toml`.
5. **Hardware facts come from §3, §8 and the datasheets, never from memory.** If a fact is missing or conflicts, stop and ask; record it in §9 (verification checks).
6. **Don't touch mains-side or plumbing instructions** without Jesse confirming; describe, don't assume.

## Engineering standard (§4, summary)

- Logic is hardware-free `no_std` in `crates/control`; only `firmware/*` imports a chip HAL. One trait per hardware boundary.
- Canonical units: °C, bar (gauge), mL, mL/s, g, ms, as newtypes. Convert raw → physical in exactly one place.
- Time is passed in (`now`), never read inside control code.
- Every tuning constant documents: value + unit, what was measured, how to re-derive it. No magic numbers.
- Tests are the spec: names state behavior (`stuck_ssr_raises_alarm_within_deadline`). Every driver has `embedded-hal-mock` tests; every state transition and every fault has a test (fault tests assert the safe state *and* its deadline).
- No dead code. No `unwrap`/`expect` without a written proof. No ignored `Result`.
- Persistence: magic + schema version + payload + CRC-32.
- Every real bug gets a full entry in the subsystem's technical reference: symptom → investigation → root cause → fix → commit.

## Workflow

- **One logical change per commit**, prefixed `feat(control):`, `fix(scale):`, `docs(roadmap):`, `test(drivers):`, `chore:`; cite `D-###` / `L-##` where relevant.
- Before committing: `cargo fmt --check`, `cargo clippy -- -D warnings`, host tests. (Exact commands per workspace go here once P0.6–P0.7 set them up.)
- Show a plan before large or structural changes (reorganization, crate moves, anything touching safety code).
- **End of session:** update *Current status* in `ROADMAP.md`, tick finished tasks, add any bug found to the technical reference.

## Current layout (P0.1 in progress)

- This folder is the git repo root (`github.com/jessefordcolter/Gaggia`). Target layout: §3.7.
- Done: `crates/drivers/`, `firmware/machine/` (own workspace), `firmware/scale/` (GaggiaScale, history merged), `docs/scale/`, `hardware/cad/legacy/`.
- Builds: `cargo check` / `cargo test` at the root (host); `cargo build` inside `firmware/machine` and `firmware/scale`.
- Still to mine and remove per §15: `GaggiaOLD/`, `GaggiScale_*.md`, top-level `soul.md`, `state_machine.md`, and the old docs in `docs/` (`PARTS.md`, `components/`, `bench/`, `hardware/`, `overview.md`, `instrument_course.md`).
