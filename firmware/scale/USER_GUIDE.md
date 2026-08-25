# BLE Precision Scale — User Guide

## Layout

| Control | Silkscreen | Function |
|---|---|---|
| Tare button | D6 | Zero the scale / enter & exit calibration |
| Timer button | D7 | Start/stop/reset shot timer / step through calibration |
| Power switch | D8 | Intended sleep switch (see note below — not yet functional) |
| OLED | — | Weight + timer display |
| Red LED | — | Status heartbeat (see below) |

## Normal screen

- **Left side:** current weight in grams, one decimal place.
  - Unit shows **`g`** once the reading has settled.
  - Unit shows **`~`** briefly after power-on while the filter is still warming up (about half a second) — this is normal and only happens right after boot.
- **Right side:** shot timer, `M:SS`. A small dot appears above it while the timer is running.
- A vertical line divides the two.

## Taring (zeroing)

**Short-press the Tare button** while in the normal screen. This sets the current weight as the new zero point.

- Only takes effect once the reading has settled (the `~` has changed to `g`) — a tare attempted before that is ignored, so if nothing happens, just wait a beat and press again.
- The tare is **not saved across a power cycle or reset** — the scale zeroes to whatever was on it at boot, and you'll need to re-tare after every restart.

## Shot timer

**Tap the Timer button** while in the normal screen:

1. First tap — starts the timer (dot appears, time counts up)
2. Second tap — stops the timer (time freezes, showing the elapsed shot time)
3. Third tap — resets back to `0:00`

Repeats from step 1 on the next tap.

## Calibration wizard

Use this if the weight readings don't match reality (e.g. after a placeholder calibration or a mechanical change to the load cell mount). You'll need one known reference weight — the firmware currently expects **500 g**.

1. **Long-press the Tare button** (~1.2 seconds) from the normal screen to enter calibration.
2. **Step 1/2 — zero point:** clear the pan completely, then press the **Timer button** to capture it. The screen shows the live raw reading while you do this.
3. **Step 2/2 — reference point:** place your 500 g reference weight on the pan, then press the **Timer button** to capture it.
4. **Result:**
   - **Success** — screen shows the new counts/gram value and the resulting resolution in grams.
   - **Failure** — screen shows `FAILED` with a reason: `NO WEIGHT?` (the two readings were too close together — check the reference weight actually got placed) or `BAD REF` (invalid reference mass). Press the **Timer button** again to retry from step 1.
5. **Long-press the Tare button again** to exit. If the wizard finished successfully, the new calibration is applied immediately. If you exit mid-wizard or after a failure, nothing changes.

⚠️ **Calibration is not saved to permanent storage yet.** A successful calibration takes effect immediately and stays active until the next power cycle or reset, at which point it reverts to the firmware's built-in placeholder value. You'll need to recalibrate after every restart until persistent storage is added.

## Power switch

The physical switch is wired and read by the firmware, but the actual low-power sleep behavior behind it **is not implemented yet** — flipping it currently has no effect on power consumption. This is a known, intentional gap (stubbed out in `power.rs`), not a hardware fault.

## Status LED (onboard red LED)

- **Brief pulse every ~3 seconds** — normal. Confirms the firmware is running.
- **Solid on, no pulsing** — the OLED display failed to initialize (the screen will also be blank). Check the display's wiring/power; this isn't something you fix from the buttons.
- **No LED activity at all** — not expected in normal operation; worth flagging if you see it.

## Serial log (optional, for development)

If you have a USB cable connected and the OS enumerates the device, connect with:

```bash
screen /dev/tty.usbmodemXXXX 115200
```

This streams raw/filtered counts, computed grams, and tare/calibration events. Whether this actually enumerates reliably is still being verified — it was blocked by the reset-loop bug that was just fixed, so treat it as untested rather than confirmed-working for now.
