# CLAUDE.md — GaggiaMod

Read this first, every session. Then read `ROADMAP.md` → *Current status* and the active phase.

## Authority

- **`ROADMAP.md` (this folder) governs everything.** Any other doc, comment or memory that disagrees is wrong and gets fixed.
- **Change control (§0.2):** a change to a decision (`D-###`), limit (`L-##`), scope or phase is made in `ROADMAP.md` first: new or superseding decision, version bump, changelog entry, commit `docs(roadmap): …`. Then implement.
- Older `ROADMAP.md`, `soul.md` and `state_machine.md` copies are **superseded** (D-001) and were removed in P0.1 (§15). If one turns up, don't follow it.

## Roles (§0.3)

- **Jesse:** design, features, edge cases, acceptance (go/no-go), all physical and mains work. He decides; ask when a choice is his.
- **Claude:** implementation, reviews, research, keeping docs current, all to the engineering standard (§4).
- Jesse prefers: concise and direct, minimal complexity, offline-first. Explain the *why* behind structure, briefly.
- **Code:** as simple as possible; human-readable first; commented; clear and professional. A macro is fine only with a comment saying what it takes and what it generates.
- **Explaining:** use the proper engineering terms and teach them as they come up; correct a misunderstanding immediately.
- **Approach:** get it running first, then make it faster and better. §5 safety items are never deferred.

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
- Before committing, run in every workspace you touched (toolchain pinned by `rust-toolchain.toml`). CI (`.github/workflows/ci.yml`) runs the same on every push to `main` and every PR:
  - root: `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`; CI also checks `crates/control` has no HAL in `cargo tree` and builds `no_std` for both chips
  - `firmware/machine`, `firmware/coproc`: `cargo fmt --all --check && cargo clippy -- -D warnings && cargo build --release`
  - `firmware/scale`: `cargo fmt --all --check && cargo clippy -- -D warnings && cargo clippy --target $HOST -p app -p hx711 -p load-cell --all-targets -- -D warnings && cargo test --target $HOST -p app -p hx711 -p load-cell && cargo build --release --bin runner`, with `HOST=$(rustc -vV | sed -n 's/^host: //p')` (`aarch64-apple-darwin` on this Mac)
  - decision records (whenever §13 or `docs/decisions/` changes): `python3 -I tools/check_decisions.py`
  - limits (whenever §5.2 or `crates/control/src/limits.rs` changes): `python3 -I tools/check_limits.py`
  - dependencies (whenever a `Cargo.toml` or `Cargo.lock` changes): `cargo deny --manifest-path <workspace>/Cargo.toml --all-features check`
  - Embassy crates move in lockstep: bump one only with the set its HAL depends on (embassy-nrf 0.11 still needs embassy-sync 0.8).
- Show a plan before large or structural changes (reorganization, crate moves, anything touching safety code).
- **Decisions (D-095):** write each important choice in `docs/machine/decisions-queue.md` as you make it (choice, reason, alternatives). Wait for Jesse first if it touches safety, a limit, mains, plumbing or scope.
- **End of session:** update *Current status* in `ROADMAP.md`, tick finished tasks, add any bug found to the technical reference.

## Current layout

- This folder is the git repo root (`github.com/jessefordcolter/Gaggia`), laid out per §3.7. P0.1 is done (§15).
- Builds: `cargo check` / `cargo test` at the root (host workspace: `crates/`); `cargo build` inside `firmware/machine`, `firmware/scale` (own workspaces, `thumbv7em-none-eabihf`) and `firmware/coproc` (`riscv32imc-unknown-none-elf`). Flash: `cargo run --release` (probe-rs for the machine, espflash for the coproc).
- Git-ignored and local only: `hardware/datasheets/*` (listed in its `README.md`), `media/`, `_to_delete/`, `target/`.
- Reading datasheet PDFs: no poppler on this Mac; extract text with a small PDFKit Swift tool (`swiftc`), cite "PDF p. N".
