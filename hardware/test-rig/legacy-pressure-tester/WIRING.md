# PressureTester — Wiring Guide

**Hardware:** ESP32 DevKit V1 · ADS1015 ADC · XDB401 Pressure Sensor · FG304 Pump

---

## Power Supplies Required

| Rail | Used by |
|------|---------|
| **5 V** | XDB401 sensor supply (can use ESP32 USB 5V pin) |
| **3.3 V** | ADS1015 VDD (from ESP32 3V3 pin) |
| **24 V @ ≥2.5 A** | FG304 pump — requires a separate 24V DC supply |
| **GND** | All grounds share a common reference **except** pump brown wire (see warnings) |

---

## 1 — XDB401 Pressure Sensor

| Sensor wire | Connect to |
|-------------|-----------|
| **Red** (VCC) | 5 V |
| **Black** (GND) | GND |
| **Yellow** (signal out) | Voltage divider input (see below) |

### Voltage Divider (required — sensor outputs up to 4.5 V, ADS1015 max 3.6 V)

```
Sensor yellow ──[R1 10kΩ]──┬── ADS1015 A0
                            │
                          [R2 27kΩ]
                            │
                           GND
```

At max sensor output (4.5 V):  junction = 4.5 × 27/(10+27) = **3.28 V** ✓

---

## 2 — ADS1015 ADC Module

| ADS1015 pin | Connect to | Notes |
|-------------|-----------|-------|
| **V** (VDD) | ESP32 3.3 V | Powers the chip at safe I²C voltage |
| **G** (GND) | GND | |
| **SCL** | ESP32 GPIO **22** | I²C clock |
| **SDA** | ESP32 GPIO **21** | I²C data |
| **ADDR** | GND | Sets I²C address to 0x48 |
| **A0** | Voltage divider output | Scaled pressure signal |
| **A1** | Not connected | |
| **A2** | Red wire (unknown) | Reserved / future use |
| **A3** | Not connected | |
| **ALERT** | Not connected | |

> The ADS1015 is powered at **3.3 V** — this keeps SDA/SCL at 3.3 V logic, which is safe for the ESP32's GPIO pins.

---

## 3 — FG304 Pump

The pump has two separate ground references. **Never connect the black and brown wires together** — this will permanently destroy the integrated driver.

| Pump wire | Colour | Connect to | Notes |
|-----------|--------|-----------|-------|
| PWR_VCC | **Red** | 24 V supply + | Main power |
| PWR_GND | **Black** | 24 V supply − | Main power ground — isolated from ESP32 GND |
| SPEED_IN | **Orange** | ESP32 GPIO **25** (DAC0) | 0–3.3 V → 0–3300 RPM (see note) |
| 0V cmd ref | **Brown** | ESP32 GND | Speed signal reference — NOT to pump black wire |
| TACHO OUT | **Yellow** | Voltage divider → GPIO **35** | 0–5 V square wave (see divider below) |
| DIRECTION | **Green** | ESP32 GPIO **26** | LOW = CW (default). CCW needs >4 V (see note) |

### TACHO Voltage Divider (required — TACHO is 0–5 V, GPIO max 3.3 V)

```
Pump yellow ──[R1 10kΩ]──┬── ESP32 GPIO35
                          │
                        [R2 27kΩ]
                          │
                         GND
```

Same values as sensor divider: 5 V → **3.64 V** at GPIO35 ✓

### ⚠ Speed Range Note
ESP32 DAC tops out at 3.3 V. The pump's full 5000 RPM needs 5 V on SPEED_IN.
With 3.3 V you get a maximum of ~3300 RPM — fine for testing, but note the limitation.
For full range: add a rail-to-rail op-amp (e.g. MCP6002) configured as a ×1.52 amplifier.

### ⚠ Direction Note
GPIO26 outputs 3.3 V max — insufficient for CCW (>4 V required). Leaving it LOW (CW) is correct for normal pump operation. If CCW is ever needed, use an NPN transistor or logic-level MOSFET to pull the green wire to 5 V.

---

## 4 — ESP32 GPIO Summary

| GPIO | Function | Direction | Notes |
|------|----------|-----------|-------|
| **21** | I²C SDA (ADS1015) | In/Out | 3.3 V logic |
| **22** | I²C SCL (ADS1015) | In/Out | 3.3 V logic |
| **25** | DAC0 → pump SPEED_IN | Output | Analog 0–3.3 V |
| **26** | Pump DIRECTION | Output | LOW = CW |
| **35** | Pump TACHO | Input | Input-only pin; needs divider |

---

## 5 — Full Wiring Diagram (text)

```
                        ┌─────────────────────────────┐
                        │       ESP32 DevKit V1        │
                        │                              │
  ADS1015 SDA ──────────│ GPIO21                       │
  ADS1015 SCL ──────────│ GPIO22                       │
  Pump SPEED_IN ────────│ GPIO25 (DAC0)                │
  Pump DIRECTION ───────│ GPIO26                       │
  TACHO divider out ────│ GPIO35                       │
                        │                              │
  ADS1015 VDD ──────────│ 3.3V                         │
  ADS1015 GND ──────────│ GND ◄── also: pump brown,    │
                        │         divider R2 bottoms   │
  Sensor VCC ───────────│ 5V (VIN)                     │
                        └─────────────────────────────┘

  XDB401 Sensor                    ADS1015
  ┌──────────┐    divider          ┌────────┐
  │ Red  5V  │──────────────────── │ V      │
  │ Black GND│──────────────────── │ G      │
  │ Yellow   │──[10kΩ]──┬── A0 ── │ A0     │
  └──────────┘          │          │ ADDR ──┤── GND
                      [27kΩ]       └────────┘
                        │
                       GND

  FG304 Pump
  ┌──────────────┐
  │ Red    +24V  │──── 24V PSU +
  │ Black  GND   │──── 24V PSU −   ← isolated from ESP32 GND
  │ Orange SPEED │──── ESP32 GPIO25
  │ Brown  0V    │──── ESP32 GND   ← NOT to pump black wire
  │ Yellow TACHO │──[10kΩ]──┬──── ESP32 GPIO35
  │              │          [27kΩ]
  │              │           └──── GND
  │ Green  DIR   │──── ESP32 GPIO26 (LOW = CW)
  └──────────────┘
```

---

## 6 — First Power-On Checklist

- [ ] 24 V supply is off before connecting pump wires
- [ ] Pump **black** and **brown** wires go to different places (supply − and ESP32 GND respectively)
- [ ] Both voltage dividers are in place (sensor yellow and pump yellow)
- [ ] ADS1015 is on 3.3 V, not 5 V
- [ ] Sensor red is on 5 V (ESP32 VIN / USB rail)
- [ ] ESP32 connected to Mac via USB — open Serial Monitor at 115200 baud
- [ ] Boot message should show: `[OK] ADS1015 ready` and `[Web] Dashboard → http://192.168.4.1`
- [ ] Connect Mac to WiFi: **GaggiaTester** / password: the `AP_PASS` set in `main.cpp`
- [ ] Open browser → `http://192.168.4.1` — dashboard should appear
- [ ] With pump off, confirm pressure reads near **0 bar** (±0.1 bar noise OK)
- [ ] Then power on 24 V supply and test pump speed via the slider

---

## 7 — Troubleshooting

| Symptom | Likely cause |
|---------|-------------|
| `[WARN] ADS1015 not found` in Serial | SDA/SCL swapped, or VDD not connected |
| Pressure reads fixed ~0 or ~120 bar | Divider missing or sensor not powered |
| Pressure reads low (e.g. half actual) | Divider scale wrong — check R1=10k R2=27k |
| Pump doesn't spin | SPEED_IN at 0, or 24 V not on, or brown wire floating |
| RPM always 0 | TACHO divider missing (5 V into GPIO35 → pin damaged) |
| Dashboard doesn't load | Not connected to GaggiaTester WiFi, or wrong IP |
| OPV line never triggers | Pressure never reaches 2 bar minimum threshold |
