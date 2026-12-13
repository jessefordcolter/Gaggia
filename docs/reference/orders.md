# Parts order log (P0.4)

Owner of: supplier, link, price, order date, ETA and arrival for each `ROADMAP.md` §8.2 item (§14). What each part must be (spec) and when it is needed stay in §8.2; this file never restates the spec.

Built 2026-12-11 from §8.2 (roadmap v1.18.0). The docs record no supplier, link or price for any item, so those columns are blank for the owner to fill. "Ordered" dates come from the §8.2 status tags. Item numbers have gaps (9–11, 20–22) because items were removed or merged in roadmap v1.5–v1.9 (second boiler TC, solenoid SSR, shut-off relay, gasket kit → #14); nothing is missing.

**Digi-Key order 2026-12-12 (D-071, #13, #15, #26–#31):** ≈ $59 parts + ≈ $12 tariff + $8.49 FedEx Ground + tax (cart estimate). Prices are the cart's unit prices.

**Go/no-go (P0):** every row is *Ordered*, *In hand* or *Not needed*, and every *Ordered* row has an ETA.

| # | Part | Qty | Supplier | Link | Price | Status | Order date | ETA | Received | Flag |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Check valve, 316 SS, M×M 1/8" NPT | 1 | | | | In hand | 2026-12-09 | | ✅ by 2026-12-12 | |
| 2 | Needle valve | 1 | | | | In hand | 2026-12-09 | | ✅ by 2026-12-11 | 1/4" NPT; 1/4" → 1/8" NPT reducer in hand (owner) |
| 3 | Inlet filter, sintered stainless | 1 | | | | In hand | 2026-12-09 | | ✅ by 2026-12-12 | Record its micron rating (§8.2 asks for 10 µm) and check the barb fits the TSI-6 suction tube (6.3 mm ID) |
| 4 | Reference pressure gauge, 0–200 psi, 1/8" NPT | 1 | | | | In hand | 2026-12-09 | | ✅ by 2026-12-12 | |
| 5 | PTFE thread paste, NSF-61 | 1 | | | | In hand | 2026-12-09 | | ✅ by 2026-12-12 | |
| 6a | XDB401 adapter, 1/8" NPT M × G1/4 F | 1 | | | | In hand | 2026-12-09 | | ✅ by 2026-12-12 | Needs an O-ring or bonded washer for the G1/4 face seal: check one came with it or with the sensor before P4.1 |
| 6 | Compression fittings | — | — | — | — | Not needed (D-065) | — | — | — | Braided-hose end adapters are identified in P3.8; a part may be needed then |
| 6b | Spring hose clamps, SS, 11–13.5 mm | plenty (owner) | | | | In hand | 2026-12-09 | | ✅ by 2026-12-12 | |
| 7 | MAX6675 board | 1 in hand; 2 more to order | | | | **Not ordered** (owner, 2026-12-12) | | | | §8.2 needs 2 + 1 spare: boiler TC + bead TC (D-060). The one in hand covers P2 and boiler control; the second is needed for the bead TC by P3 (Dec 30) |
| 8 | Bead K-type TC, 30 AWG, PTFE | 1 | | | | In hand | 2026-12-09 | | ✅ by 2026-12-12 | |
| 12 | 74AHCT125 level shifter | — | — | — | — | In hand (SN74AHCT125N ×6) | — | — | — | |
| 13 | Buck converter 24 → 5 V: Traco TSR 1-2450E | 2 | Digi-Key | 1951-TSR1-2450E-ND | $3.76 ea | Ordered | 2026-12-12 | | | One spare (D-071) |
| 14 | Wear parts (Classic Pro) | 1 set | | | | **Deferred** (owner, 2026-12-11) | | | | No part numbers. Contents in §8.2 #14 (group gasket dropped 2026-12-11). Needed by P5.6a (Jan 5); no longer blocks the reassembly. The steam wand O-ring needs the joint's size and material |
| 15 | 24 V PSU: Mean Well IRM-90-24ST | 1 | Digi-Key | 1866-IRM-90-24ST-ND | $25.50 | Ordered | 2026-12-12 | | | On arrival: label 80–305 VAC, UL62368-1 (V-16) |
| 16 | Thermal fuse 184 °C / 15 A | 2 | | | | In hand | | | ✅ by 2026-12-11 | One fitted on the stock bracket, one spare; marking reads 184 °C / 15 A (owner). Part number not recorded |
| 17 | Manual-reset cutout, KSD301 170 °C 16 A M4 | 1 *(implied)* | | | | Ordered | 2026-12-10 | | | On arrival: body must read 170 °C and 16 A (listing title says 185 °C); see §8.2 #17 |
| 18 | Ceramic terminal blocks | **?** | | | | Ordered | 2026-12-10 | | | Qty and pole count not stated. Rest of the wiring kit in hand |
| 19 | Perfboard, connectors, standoffs | — | — | — | — | In hand | — | — | — | |
| 23 | *(optional)* Inch 60° thread-pitch gauge | 1 | | | | Not ordered (optional) | | | | |
| 24 | Bottomless portafilter, 58 mm, Classic lugs | 1 | | | | **Ordering** (not confirmed) | | | | Needed only for dial-in |
| 25 | RC snubber | — | — | — | — | In hand (generic) | — | — | — | Upgrade only: 0.1 µF X2 ≥ 275 VAC for C1 (D-067), not ordered |
| 26 | PSU branch fuse T3.15A 250 VAC 5 × 20 mm: Bel 5HT 3.15-R | 5 | Digi-Key | 5923-5HT3.15-R-ND | $0.67 ea | Ordered | 2026-12-12 | | | Confirm time-lag marking on arrival (V-16) |
| 27 | Fuse holder, inline 5 × 20 mm: Littelfuse 01500274Z | 2 | Digi-Key | F1468-ND | $4.00 ea | Ordered | 2026-12-12 | | | One spare |
| 28 | Schottky 1N5819 (Diotec) | 10 | Digi-Key | 4878-1N5819CT-ND | $0.19 ea | Ordered | 2026-12-12 | | | |
| 29 | Capacitor 1000 µF 50 V: Panasonic EEU-FR1H102B | 2 | Digi-Key | P15370CT-ND | $2.95 ea | Ordered | 2026-12-12 | | | One spare |
| 30 | TVS P6KE33A (Taiwan Semi) | 10 | Digi-Key | 1801-P6KE33ACT-ND | $0.36 ea | Ordered | 2026-12-12 | | | |
| 31 | Ferrite bead: Laird 28C0236-0EW-10 | 4 | Digi-Key | 240-28C0236-0EW-10-ND | $0.76 ea | Ordered | 2026-12-12 | | | |
