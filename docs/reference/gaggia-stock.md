# Stock Gaggia Classic Pro (120 V): how it works

Reference for the stealth build (D-009): with the mod in place, the rockers, lamps and water paths must behave as described here, unless a decision says otherwise.

Sources:
- Stock-operation diagrams: screen grabs from someone else's YouTube video (owner, 2026-12-18; link not recorded), collected in `hardware/schematics/GaggiaSchematics.key` and `hardware/schematics/stock-operation/`. A secondary source: check against Gaggia's schematic or this machine before relying on them.
- Owner's sketch for the mod (2025): `hardware/schematics/StateMachines.key`.
- Gaggia's schematic: `hardware/datasheets/gaggia/GAGGIA_CLASSIC_2019_Wiring_Schematic.pdf` (git-ignored).

The thermostat values below (184 / 145 / 107 °C) are the diagrams' nominal values. They are **not verified on this machine**: P3.8 records a 185 °C thermostat found in the steam circuit, and D-066 sets the mod's cutout. The as-found wiring (P3.6) is the authority for this machine once it is written.

**Fuse position: unresolved, not relied on.** The diagrams put the 184 °C fuse (OverTemp) before the split, so it would cover the pump branch too; V-09 and D-066 put it in the common heater feed. The new build does not depend on which is right: it follows D-066 (fuse in the heater feed, bolted to the boiler top, plus the 170 °C manual-reset cutout). Owner, 2026-12-12.

## Circuit (stock)

![Stock wiring](../../hardware/schematics/stock-operation/0-wiring.png)

- **Power switch** (two-pole) breaks both mains lines (AC_A, AC_B). The **power lamp** is across the switched mains.
- After the power switch, Line goes through the **OverTemp 184 °C** cutout, then splits into two branches:
  - **Heater branch:** heater (two elements) → **SteamTemp 145 °C** → **BrewTemp 107 °C** → Neutral. The **steam switch ON** bypasses BrewTemp, so in steam mode only SteamTemp regulates.
  - **Pump branch:** **brew switch** → pump → Neutral. The brew switch also feeds the **solenoid valve**, but only through the steam switch's **OFF** contact. Steam ON therefore cuts the solenoid.
- **Lamps across thermostats.** The steam lamp is across SteamTemp and the brew lamp across BrewTemp. While a thermostat is closed it shorts its lamp (lamp off, heater on). When it opens, the lamp sits in series with the heater: the lamp lights, and its high resistance lets so little current through that the heater is effectively off. So a **lit lamp means "at temperature"**.

## Operating states (stock)

| # | State | Rockers (power · brew · steam) | Heater | Pump | Solenoid | Lamps lit | Water goes to |
|---|---|---|---|---|---|---|---|
| 1 | Power off | off · – · – | off | off | off | none | — |
| 2 | Brew heat-up | on · off · off | **on** (SteamTemp and BrewTemp closed) | off | off | power | — |
| 3 | Brew ready | on · off · off | off (BrewTemp open) | off | off | power, **brew** | — |
| 4 | Brewing | on · on · off | cycles 2 ↔ 3 | **on** | **on** | power, brew when at temp | group head |
| 5 | Steam heat-up | on · off · on | **on** (BrewTemp bypassed) | off | off | power | — |
| 6 | Steam ready | on · off · on | off (SteamTemp open) | off | off | power, **steam** | — |
| 7 | Hot water (wand) | on · on · on | cycles 5 ↔ 6 | **on** | **off** (steam switch) | power, steam when at temp | steam wand (knob open) |

Per-state images: `hardware/schematics/stock-operation/1-power-off.png` … `7-steam-water.png`.

**State 7 is the stock answer to V-10** (hot water from the wand: brew and steam rockers both on, solenoid off, pump on). V-10 stays open until it is observed on this machine (P3).

## Owner's behavior sketch for the mod (2025)

`StateMachines.key` (image: `stock-operation/state-table.jpg`) maps the same states to the mod: warming up (brew) runs the heater HIGH; every later state is PID-controlled; pump on only in Brewing and Hot water; steam knob open only in Steaming and Hot water. Some lamp states were left as "??". It also lists two extra modes: **backflushing** (run cycles) and **Cafiza** (drain the whole reservoir).

This is a 2025 sketch, not a decision. The roadmap's state machine and decisions govern.

## As-found wiring (P3.6)

*To be written from the owner's 2026-12-11 teardown photos once they are in `media/`.*
