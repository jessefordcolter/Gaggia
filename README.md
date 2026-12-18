# GaggiaMod

A Gaggia Classic Pro (2019, 120 V) rebuilt with closed-loop temperature and pressure control, a gear pump, and steam that keeps up with a large pitcher. Outside, it still looks and works like the stock machine. A phone, tablet or the GaggiaScale add features when they're around, but the machine never needs them.

Firmware is Rust (Embassy) on an STM32F411 "Blackpill", which is the only controller of heater, pump and valve. A XIAO ESP32-C3 handles Wi-Fi and the web UI and can only send it requests.

**Plan, decisions, limits and status:** [`ROADMAP.md`](ROADMAP.md). It is the single source of truth; this page only points into it.

## Layout

| Path | What |
|---|---|
| `crates/` | Hardware-free Rust: protocol, control logic, plant models, drivers (host-tested) |
| `firmware/machine/` | Blackpill firmware (own Cargo workspace) |
| `firmware/scale/` | GaggiaScale firmware, nRF52840 (own Cargo workspace) |
| `firmware/coproc/` | XIAO ESP32-C3 co-processor firmware (own Cargo workspace) |
| `tools/` | The simulator (`sim`), the decision-record and limits checks (CI), and the scripts that reproduce numbers cited in the docs |
| `docs/` | Technical references, see the documentation map in `ROADMAP.md` §14 |
| `hardware/` | CAD, schematics, images; datasheets are kept locally (see `hardware/datasheets/README.md`) |

## Quick start

Requires [rustup](https://rustup.rs); `rust-toolchain.toml` pins the Rust version and installs the targets on first use. Flashing needs [probe-rs](https://probe.rs) (Blackpill) and [espflash](https://github.com/esp-rs/espflash) (ESP32-C3): `cargo install probe-rs-tools espflash --locked`.

```bash
cargo test                                   # host workspace: crates/
cd firmware/machine && cargo build --release # Blackpill firmware
cd firmware/machine && cargo run --release   # flash + RTT log via probe-rs
cd firmware/scale && cargo build --release   # GaggiaScale firmware
cd firmware/coproc && cargo run --release    # ESP32-C3: flash + log over USB-C via espflash
```

Secrets (Wi-Fi, PINs) never go in git (D-006). They live in the git-ignored `secrets.local.toml`; copy the template `secrets.example.toml` to make it.

## Safety

This project modifies a mains-powered appliance that heats water under pressure. The safety design is in `ROADMAP.md` §5. Nothing here is a guide for anyone else to follow.
