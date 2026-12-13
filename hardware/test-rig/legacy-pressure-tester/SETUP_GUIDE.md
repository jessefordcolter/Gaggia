# OPV Pressure Test Rig — Setup Guide

Tests three devices simultaneously:
- **Fluid-O-Tech FG304** gear pump
- **XDB401** pressure sensor (0–12 MPa, 0.5–4.5 V)
- **Brass manual OPV** (over-pressure valve)

---

## Parts Required

| Item | Notes |
|------|-------|
| ESP32 DevKit V1 | Any standard 38-pin board |
| XDB401 pressure sensor | 0–12 MPa, 0.5–4.5 V out, 5–12 V supply |
| 10 kΩ resistor | 1/4 W, 1% tolerance preferred |
| 27 kΩ resistor | 1/4 W, 1% tolerance preferred |
| FG304 pump | Needs external 24 V DC supply |
| 24 V DC power supply | ≥1 A for the pump |
| Brass OPV | Inline, manually adjustable |
| Push-to-connect / barb fittings | Match your tubing OD |
| Food-safe silicone tubing | Rated ≥15 bar |
| Small bucket or drain | Outlet for OPV dump |

---

## Why a Voltage Divider?

The XDB401 outputs up to **4.5 V** at full scale.
The ESP32 ADC maximum is **3.3 V** — connecting directly will damage the pin.

A simple two-resistor divider scales the sensor signal safely:

```
Sensor OUT ──┬── R1 (10 kΩ) ──── GPIO34
             │
            GND via R2 (27 kΩ)
```

At 4.5 V in → 3.28 V at GPIO34 ✓
At 0.5 V in → 0.36 V at GPIO34 ✓

**Use 1% resistors for best accuracy.**

---

## Wiring

### Sensor → ESP32

| Sensor wire | Connect to |
|-------------|-----------|
| VCC (red) | ESP32 **5V / VIN** pin |
| GND (black) | ESP32 **GND** |
| OUT (yellow/white) | Top of voltage divider → **GPIO34** |

### Voltage Divider (build on a breadboard or inline)

```
Sensor OUT ── [R1: 10 kΩ] ──┬── GPIO34
                             │
                          [R2: 27 kΩ]
                             │
                            GND
```

### Pump

The FG304 runs on **24 V DC** (external supply — not from the ESP32).
Switch it on/off manually or with a relay. No wiring to the ESP32 is required for this test.

---

## Plumbing Circuit

```
[Pump FG304]
     │
     ▼
[Pressure Sensor XDB401]   ← ESP32 reads this
     │
     ▼
[Brass OPV]                ← set your target cracking pressure here
     │
     ▼
 [Drain / Bucket]
```

All connections should be rated for at least **15 bar**.
Use PTFE tape on threaded fittings. Tighten and leak-check before running.

---

## Firmware Setup

1. Open the `PressureTester/` folder in VS Code with PlatformIO installed.
2. Connect the ESP32 via USB.
3. Click **Upload** (or `pio run -t upload`).
4. Open **Serial Monitor** at **115200 baud**, or open **Serial Plotter** for a live graph.
5. Press **Enter** in the Serial Monitor to start logging.

---

## Running the Test

1. Power the ESP32 via USB.
2. Confirm the Serial Monitor shows `0.00 bar` (or near-zero) at rest.
3. Power on the **24 V supply** to run the pump.
4. Watch pressure climb on the Serial Monitor / Plotter.
5. When the OPV opens, the firmware will print:

```
*** OPV CRACKED at 9.14 bar (132.6 psi) ***
    Peak recorded : 9.22 bar
```

6. Power off the pump. Pressure should drop to near-zero and the crack flag resets automatically.
7. Adjust the OPV set screw and repeat until you reach your target cracking pressure.

---

## Understanding the Output

The Serial output is a CSV stream:

```
bar,psi,MPa          ← header (one line at startup)
0.12,1.7,0.012
0.45,6.5,0.045
9.14,132.6,0.914     ← steady-state at OPV set point
...
*** OPV CRACKED at 9.14 bar ***
0.31,4.5,0.031       ← pressure drops after crack
```

Open Arduino **Serial Plotter** (Tools → Serial Plotter) to see all three values graphed live side-by-side. Bar is the most useful column for espresso work.

---

## Sensor Resolution Note

Your XDB401 is ranged for **0–12 MPa (0–120 bar)** but the pump only reaches ~12 bar — so you're using about 10% of the sensor's full scale. The firmware averages 64 ADC samples per reading, giving a practical resolution of roughly **0.03 bar (0.4 psi)**, which is adequate for OPV tuning.

If you later source a 0–1.6 MPa (0–16 bar) XDB401, update these two lines in `main.cpp` and resolution will improve ~7×:

```cpp
static const float RANGE_MPA = 1.6f;   // change from 12.0f
```

---

## Safety

- **Never exceed the OPV's rated pressure.** Most brass OPVs are rated 15–20 bar.
- **Use tubing rated ≥15 bar.** Standard silicone aquarium tubing is NOT rated for pressure — use high-pressure silicone or reinforced braided tubing.
- **Point the OPV outlet into a bucket**, not toward yourself or electronics.
- **Power the pump and ESP32 from separate supplies** — do not back-feed 24 V into the ESP32's 5 V rail.
