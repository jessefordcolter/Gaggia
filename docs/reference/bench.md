# Bench equipment and measurements

Owner of: bench instruments, how they are set up, and the measurements taken with them (§14).
Limits, divider values, wiring rules and pass criteria live in `ROADMAP.md`; this file links to them and never restates them.

## Rules for every measurement

- Configure the instrument by hand (no autoset), so the settings are known and recorded.
- Record **value, conditions, date, instrument** for each result. A result without conditions is not a result.
- If the trace can't be explained, the measurement isn't done.
- Compare each result to the part's datasheet spec and cite the datasheet page.

## Instruments

| Instrument | Use |
|---|---|
| Siglent SDS1104X-E (4 ch, 100 MHz) | Analog quality: supply ripple, pump speed voltage (PWM + RC), tacho frequency, multi-channel timing |
| Digilent Analog Discovery 3 | Protocol decode (SPI, I²C, UART), DC/waveform source for driver tests, network analyzer |
| Siglent SPD1168X | Bench supply |
| Tacklife MDC01, WX-DC2412S | Other supplies; ripple not yet measured |
| Multimeter (Fluke 107) | DC reference for the AD3 source and pump speed voltage checks |

## Results

### Supply ripple (P0.9)

Setup: supply at 5 V, 100 Ω load (~50 mA), probe 1×, **AC** coupling, 10 mV/div, 1 ms/div, auto trigger, measure Vpp and Vrms. Repeat at 0.1 ms/div to look for switching artifacts.

| Supply | Vpp | Vrms | Date | Verdict |
|---|---|---|---|---|
| SPD1168X | 72 mV | 16.3 mV | *conditions and date to confirm* | Safe for analog |
| Tacklife MDC01 | — | — | — | To measure (datasheet spec: check against it) |
| WX-DC2412S | — | — | — | To measure |

## Setups for driver verification (P2.4)

Each setup checks one driver against the real part before it is trusted. Pass criteria are in P2.

| Driver | Instrument | Setup | Record |
|---|---|---|---|
| MAX6675 (SPI) | Siglent CH1 CS, CH2 SCK, CH3 MISO, trigger CS falling; **or** AD3 SPI decoder on DIO0–2 | Capture one 16-bit read; decode by hand and with the driver; TC in hot water vs reference thermometer | Clock rate, CS setup time, decoded temperature vs reference, fault bit position |
| ADS1015 (I²C) | AD3 I²C decoder (DIO0 SDA, DIO1 SCL), trigger on start | Capture config write + conversion read | Address, config word (PGA, MUX), result bytes → volts |
| ADS1015 chain | AD3 DC source → divider → AIN0; Fluke on the source | Step 0.5 → 3.0 V in 0.5 V steps | Table: setpoint, Fluke, ADS1015 reading, error (mV) |
| PWM + RC → FG304 speed (D-068) | Siglent DC-coupled on the filter output, Fluke | Step the duty 0 → 100 % with the FG304 input (162 kΩ) connected | Commanded vs measured mean (mV), ripple (mVpp), settling time after a step |
| FG304 tacho | AD3 square wave first (no pump), then Siglent frequency counter with the pump | Three pump speeds | Hz, RPM by the §16 tacho formula, divider output voltage |
| Divider frequency response | AD3 network analyzer, 100 Hz → 10 MHz | Divider values from §3.3 (D-052) | DC ratio vs calculated, −3 dB point vs max tacho frequency |
| SSR control side | Siglent on the control input only | 1 Hz, 3.3 V square wave from GPIO or AD3 | Trigger voltage reached, switching delay. **Never probe the mains side** |

Capstone (P3+): AD3 on SPI, I²C and the SSR GPIO, Siglent on the speed voltage and tacho, long record across a full shot; correlate state transitions with pressure and temperature.

## Pump and pressure rig: method notes

Taken from the 2026 ESP32 `PressureTester` sketch (retired in P0.1). Its wiring is **superseded**: it tied the FG304 brown wire to logic GND and used 10 kΩ / 27 kΩ on the tacho. Use §3.3, D-051 and D-052 instead. What carries over is the method; the P4 rig itself is defined in P4.

- **Plumbing order:** pump → pressure sensor → relief valve → drain. Point the relief outlet into a bucket, away from people and electronics.
- **Relief-valve crack detection:** log pressure continuously; the crack point is where pressure stops rising and drops while the pump holds speed. Record the peak and the crack pressure separately, and re-arm the detector only after pressure falls back near zero.
- **Logging:** stream CSV over serial with a header line; average several ADC samples per row. Plot live while adjusting the valve.
- **Resolution:** the XDB401's range sets the pressure resolution; the current figure is in D-052.
- **Leak check** every fitting before a run. Tubing and fittings must be rated above the highest pressure the test can reach (§3.2 thread and material rules apply).
- **Supplies:** the pump supply never back-feeds the logic supply.
