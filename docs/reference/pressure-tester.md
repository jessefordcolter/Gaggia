# Pressure tester (2026 ESP32 rig): reference

The owner's standalone bench rig from March 2026 (`PressureTester` v5.0). It ran the FG304, read the XDB401 and two HX711 scale boards, and served a live dashboard to a phone or laptop. It was retired in P0.1. **Reference only.** The bench console is written from the ground up to this project's standard (§4); no code is carried over. This file and the original source are kept so the console can be **compared** against the old tester: its behavior, its dashboard and how it felt to use. Nothing here is a requirement. The original source is in `hardware/test-rig/legacy-pressure-tester/`, unchanged except that the Wi-Fi password is redacted (D-006).

Its replacement is not a pressure tester but the **bench console** (`tools/console`, D-075): one Mac tool for every subsystem, built in P2.6 and used from P2 to P5. P4.11 compares the two; record the notes below.

## What it did

- Ran the pump from a speed slider, with a STOP button.
- Showed measured pressure (bar and psi) beside the pressure *estimated* from pump speed, plus pump RPM and peak pressure.
- Detected the relief valve (OPV) cracking and marked it on the chart and in the log.
- Weighed output on a two-board scale.
- Calibrated the pressure sensor and the scale on the bench, from the dashboard, and printed the resulting constants ready to paste into code.
- Logged everything and exported it as CSV.

## Design choices (for comparison)

**Architecture**
- **Standalone and offline.** The rig is its own Wi-Fi access point (`GaggiaTester`, `http://192.168.4.1`). No router, no internet, no app install: any browser on a phone or laptop is the UI.
- **One page served from flash.** The whole dashboard (HTML, CSS, JS) is one string in the firmware (`web_ui.h`). Nothing to host separately.
- **WebSocket, two directions.** The rig pushes state as JSON at **10 Hz**. The page sends commands as small JSON objects (`{"cmd":"speed","val":40}`). The page reconnects on its own after 1.5 s if the link drops.
- **Serial log kept as a fallback.** Every calibration step and fault also prints to serial at 115200 baud, so the rig is usable with no browser.

**Dashboard**
- **Live chart:** a rolling 60 s window (600 points at 10 Hz), 0–15 bar, gridlines every 3 bar, a highlighted **9 bar reference line**. Measured pressure and pump-estimated pressure are drawn as two lines, with the latest value printed at the right edge. OPV crack events are marked on the chart.
- **Stat tiles:** measured bar (+ psi), pump estimate, RPM, peak (with RESET PEAK), OPV status (WAITING / CRACKED), combined weight, connection state.
- **Data log table:** one row per second plus a row for every event. Columns: `time_s, meas_bar, pump_est_bar, rpm, speed_pct, weight_g, event`. Up to 2000 rows kept; the table shows the last 80.
- **MARK button** adds a manual event row (for "opened needle valve", "adjusted OPV" and so on).
- **EXPORT CSV** downloads the log as `gaggia_test_<timestamp>.csv`; **CLEAR** resets the log, marks and peak.
- Dark, monospace, high-contrast look, readable on a phone at the bench.

**Relief-valve (OPV) detection**
- A crack is a fall of **≥ 0.8 bar between two 100 ms samples, from above 2 bar**. Peak is tracked separately.
- The detector **re-arms only when pressure falls below 0.5 bar**, so one opening logs once.

**Pressure calibration workflow (on the dashboard)**
1. CAPTURE ZERO at atmosphere.
2. ARM SPIKE, pressurize (it used a bike pump against the reference gauge), release.
3. GRAB PEAK once the gauge needle has peaked. The rig keeps the highest raw reading seen while armed; a peak within 5 counts of zero is rejected.
4. Type the gauge reading and ADD. Repeat for up to 6 points.
5. COMPUTE CAL: least-squares line through zero + points. It shows bar = slope × raw + offset, and derives the sensor's real zero voltage and V/bar from it, as `#define`s with a COPY TO CLIPBOARD button.
- Until a calibration exists it falls back to the datasheet's nominal 0.5–4.5 V line.

**Scale**
- Two HX711 boards on **one shared clock line**, read together: one clock pulse samples both data pins, so the boards stay in step. (The common HX711 library reads one chip at a time, and the shared clock pulses corrupt the other.) The 25th pulse selects channel A, gain 128.
- Tare averages 8 reads; calibration points average 6; up to 6 known weights; least-squares fit. Weight is the sum of both boards.

**Pump**
- RPM from tacho pulses counted over a **500 ms window** (the code assumes 32 tacho pulses per revolution: `pulses × 2 × 60 / 32`; check that against the FG304 manual before reusing it).
- Pump starts at speed 0 and direction CW at boot.

## Where the old design conflicts with current decisions

The console follows the current decisions; these are the places the old rig differs from them.

| Old choice | Why it changes | Use instead |
|---|---|---|
| FG304 brown (0V) to logic GND | Forbidden by the FG304 manual with one shared supply | D-051: brown left unconnected |
| 10 kΩ / 27 kΩ on the tacho | 3.65 V, over the 3.6 V limit | D-052: 10 kΩ / 20 kΩ |
| ESP32 DAC on SPEED_IN | The machine has no DAC | D-068: timer PWM + RC filter, pull-down on the pin |
| Sensor range 0–12 MPa in code | Not the sensor in hand | Range per D-052 and `parts.md` |
| Multi-point bike-pump calibration as *the* sensor calibration | XDB401 factory calibration is used as-is; the gauge is a cross-check | D-061 (P4.3 five-point cross-check). Keep the workflow as a **check** tool |
| Arduino C++ on an ESP32, no tests | Engineering standard §4 | Logic in `no_std` Rust with tests; the dashboard idea can sit on the ESP32-C3 coprocessor or the Mac |
| HX711 two-board scale | The scale is now GaggiaScale (D-047) | Read weight from GaggiaScale |
| Wi-Fi password in source | Public repo (D-006) | `secrets.local.toml` |
| Pump-estimated pressure = RPM / 5000 × 12 bar | A rough linear guess, not a model | The P4.6 flow table |

## Files

- `hardware/test-rig/legacy-pressure-tester/src/main.cpp`: firmware (calibration math, OPV detection, dual HX711 read).
- `hardware/test-rig/legacy-pressure-tester/src/web_ui.h`: the dashboard.
- `hardware/test-rig/legacy-pressure-tester/WIRING.md`, `SETUP_GUIDE.md`: its original wiring and use. **The wiring is superseded** (table above); do not wire from them.
- Photo: `hardware/images/GaggiaTestRigPhoto.png`. Videos: `media/GaggiaTestRigVideo.mp4`, `media/GaggiaTestVid.mp4` (git-ignored).

## P4.11 comparison notes

*To be written in P4.*
