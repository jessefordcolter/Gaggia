# Parts order log (P0.4)

Owner of: supplier, link, price, order date, ETA and arrival for each `ROADMAP.md` §8.2 item (§14). What each part must be (spec) and when it is needed stay in §8.2; this file never restates the spec.

Built 2026-12-11 from §8.2 (roadmap v1.18.0). The docs record no supplier, link or price for any item, so those columns are blank for the owner to fill. "Ordered" dates come from the §8.2 status tags. Item numbers have gaps (9–11, 20–22) because items were removed or merged in roadmap v1.5–v1.9 (second boiler TC, solenoid SSR, shut-off relay, gasket kit → #14); nothing is missing.

**Go/no-go (P0):** every row is *Ordered*, *In hand* or *Not needed*, and every *Ordered* row has an ETA.

| # | Part | Qty | Supplier | Link | Price | Status | Order date | ETA | Received | Flag |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Check valve, 316 SS, M×M 1/8" NPT | 1 | | | | Ordered | 2026-12-09 | | | |
| 2 | Needle valve | 1 *(implied)* | | | | Ordered | 2026-12-09 | | | Spec allows 1/8" **or** 1/4" NPT: record which was bought. 1/4" needs a 1/4" → 1/8" NPT reducer, not on the list |
| 3 | Inlet filter, 10 µm | 1 *(implied)* | | | | Ordered | 2026-12-09 | | | Barb size "to suit the suction tube" (TSI-6, 6.3 mm ID per #6b): confirm the ordered barb fits |
| 4 | Reference pressure gauge, 0–200 psi, 1/8" NPT | 1 *(implied)* | | | | Ordered | 2026-12-09 | | | |
| 5 | PTFE thread paste, NSF-61 | 1 *(implied)* | | | | Ordered | 2026-12-09 | | | |
| 6a | XDB401 adapter, 1/8" NPT M × G1/4 F | 1 *(implied)* | | | | Ordered | 2026-12-09 | | | Needs an O-ring or bonded washer for the G1/4 face seal: confirm one comes with it or with the sensor |
| 6 | Compression fittings | — | — | — | — | Not needed (D-065) | — | — | — | Braided-hose end adapters are identified in P3.8; a part may be needed then |
| 6b | Spring hose clamps, SS, 11–13.5 mm | **?** | | | | Ordered | 2026-12-09 | | | **Qty not stated**: count the TSI-6 joints on the rig (suction, returns) and check the pack covers them |
| 7 | MAX6675 board | **?** | | | | Ordered | 2026-12-10 | | | **Qty not stated**: §8.2 asks for 2 + 1 spare in total; record how many are in hand + ordered |
| 8 | Bead K-type TC, 30 AWG, PTFE | 1 | | | | Ordered | 2026-12-09 | | | |
| 12 | 74AHCT125 level shifter | — | — | — | — | In hand (SN74AHCT125N ×6) | — | — | — | |
| 13 | Buck converter 24 → 5 V | 0 or 1 | | | | Conditional | | | | Only if V-15 rejects the WX-DC2412S 5 V output. Decide after the V-15 bench checks (`bench.md`) |
| 14 | Wear-part kit (Classic Pro) | 1 kit | | | | **Ordering** (not confirmed) | | | | **No kit part number**. Group gasket thickness waits on the P3.8 measurement (8.5 mm stock; basket fit). Confirm the kit has all four: group gasket, shower screen, boiler gasket, steam valve seals. Blocks the leak fix and D-070 |
| 15 | 24 V enclosed PSU | 0 or 1 | | | | Conditional | | | | Only if V-15 fails. Same decision point as #13 |
| 16 | Thermal fuse 184 °C / 15 A | **?** | | | | **Not ordered** | | | | **Buy (D-066).** No part number in the docs (the SF184E in hand is the 10 A part). Qty not stated: 1 fitted + spares (the 10 A parts came with spares). Body and lead form must fit the stock single-screw bracket (V-09) |
| 17 | Manual-reset cutout, KSD301 170 °C 16 A M4 | 1 *(implied)* | | | | Ordered | 2026-12-10 | | | On arrival: body must read 170 °C and 16 A (listing title says 185 °C); see §8.2 #17 |
| 18 | Ceramic terminal blocks | **?** | | | | Ordered | 2026-12-10 | | | Qty and pole count not stated. Rest of the wiring kit in hand |
| 19 | Perfboard, connectors, standoffs | — | — | — | — | In hand | — | — | — | |
| 23 | *(optional)* Inch 60° thread-pitch gauge | 1 | | | | Not ordered (optional) | | | | |
| 24 | Bottomless portafilter, 58 mm, Classic lugs | 1 | | | | **Ordering** (not confirmed) | | | | Needed only for dial-in |
| 25 | RC snubber | — | — | — | — | In hand (generic) | — | — | — | Upgrade only: 0.1 µF X2 ≥ 275 VAC for C1 (D-067), not ordered |
