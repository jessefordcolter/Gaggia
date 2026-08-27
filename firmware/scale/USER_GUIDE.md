# BLE Precision Scale — User Guide

## Layout

| Control | Silkscreen | Function |
|---|---|---|
| Tare button | D6 | Zero the scale / show flow rate mid-shot / advance calibration / hold to enter & exit calibration |
| Timer button | D7 | Tap: start / stop / resume shot timer. Hold: reset to zero. In calibration: pick reference weight |
| Both buttons | — | Hold ~2 s for firmware update mode |
| Power switch | D8 | Intended sleep switch (see note below — not yet functional) |
| OLED | — | Weight + timer display |
| Red LED | — | Status heartbeat (see below) |

## Normal screen

- **Left side:** current weight in grams.
  - Normally one decimal place (`24.4`). Once the scale has been undisturbed for about three seconds it becomes confident enough to show **two** (`24.38`) — the extra digit appears only when it can be trusted, and disappears again as soon as the weight moves.
  - Unit shows **`g`** when the reading is live.
  - Unit shows **`~`** when it isn't: for a couple of seconds at startup, and while a tare or calibration capture is running. Both are normal.
- **Right side:** shot timer. A small dot appears above it while the timer is running. It shows seconds and hundredths (e.g. `24.38`) for any shot under a minute, which covers essentially every real pour. If it's ever left running past a minute, it switches to minutes and seconds instead, dropping precision as the time grows — see the Shot Timer section below.
- A vertical line divides the two.

## Taring (zeroing)

**Short-press the Tare button** while the timer is stopped. This sets the current weight as the new zero point. (While a shot *is* running, the Tare button does something else — see Flow rate below.)

- Taring takes about a second, during which the scale measures repeatedly and averages the result so a stray gust or bump can't throw the zero off. The unit shows `~` instead of `g` while it works — leave the scale alone until it returns to `g`.
- The scale also **corrects its own zero automatically.** Load cells drift by a few tenths of a gram over minutes as they warm up and relax, so with an empty, undisturbed pan the scale quietly walks the zero back to `0.0` over about ten seconds. This is suspended while a shot is being timed, so it can never eat into a pour.
- The tare is **not saved across a power cycle or reset** — the scale zeroes to whatever was on it at boot, and you'll need to re-tare after every restart. (Calibration, unlike tare, *is* saved permanently.)

## Shot timer

**Tap the Timer button** while in the normal screen:

1. First tap — starts the timer (dot appears, time counts up)
2. Second tap — stops the timer (time freezes, showing the elapsed shot time)
3. Third tap — **resumes** from where it stopped, adding to the same total

That third step is the point: if you cut the pump and then decide to let it run a little longer, tapping again continues the same shot rather than starting a new one. Stop and resume as many times as you like — the paused gaps aren't counted.

**To clear it back to zero, hold the Timer button for about 1.2 seconds.** It resets the moment you've held it that long, whether the timer is running or stopped.

The display adapts to how long the timer has been running, so a normal shot always shows as much precision as the screen can give it:

| Elapsed time | Shown as | Example |
|---|---|---|
| Under a minute (a normal shot) | seconds.hundredths | `24.38` |
| 1–10 minutes | minutes:seconds.tenths | `1:05.3` |
| 10 minutes–1 hour | minutes:seconds | `10:05` |
| Over an hour | hours:minutes | `01:01` |

In practice you'll only ever see the first format — the rest only show up if the timer is accidentally left running well past a normal pour.

## Flow rate

While a shot is running, **press the Tare button** to swap the right-hand column from elapsed time to **pour rate in grams per second**. Press again to switch back. The small `g/s` label marks which one you're looking at.

The timer keeps running the whole time — you're only changing what's displayed, not stopping anything. The reading settles about a second after the pour starts and is most useful for spotting a shot running fast or choking early.

Tare deliberately does nothing to the zero point while the timer runs; zeroing mid-shot would blank the weight for a second at the worst possible moment.

## Calibration wizard

Use this if the weight readings don't match reality (e.g. after a placeholder calibration or a mechanical change to the load cell mount). You'll need one known reference weight — the firmware currently expects **500 g**.

Inside the wizard the buttons swap roles: **Tare moves to the next step, Timer changes the reference weight.**

1. **Hold the Tare button down for about 1.2 seconds** from the normal screen to enter calibration — it switches over the moment you've held it that long, no need to let go first.
2. **Step 1/2 — zero point:** clear the pan completely, then press **Tare** to capture it. The screen shows the live raw reading while you do this.
3. **Step 2/2 — reference point:** the screen shows a target weight, starting at `1g`. Press **Timer** to cycle through 1 → 5 → 10 → 50 → 100 → 500 g until it matches the weight you have. Place that weight on the pan, then press **Tare** to capture.

   Each capture takes about three seconds, shown as `CAPTURING...` on screen, while the scale measures repeatedly and averages so a draft or knock can't skew the calibration — **don't touch or lean on it until the message clears.** If a capture fails, the step stays put and you can press Tare to try again.
4. **Result:**
   - **Success** — screen shows the new counts/gram value and the resulting resolution in grams.
   - **Failure** — screen shows `FAILED` with a reason: `NO WEIGHT?` (the two readings were too close together — check the weight actually got placed, and that the selected target matches it) or `BAD REF`. Press **Tare** to retry from step 1.
5. **Hold the Tare button down again (about 1.2 seconds)** to exit. If the wizard finished successfully, the new calibration is applied immediately — including re-zeroing the scale to that empty-pan reading, so if the reference weight is still on the pan it already reads correctly (e.g. `500.0`), and lifting it off reads `0.0` with no extra tare needed. If you exit mid-wizard or after a failure, nothing changes.

**Which weight should you use?** The one closest to the load you actually weigh — the scale is most accurate near the load it was calibrated at. Since this scale carries a portafilter at around 425 g, **use the 500 g weight.** The lighter settings are there for checking accuracy at the bottom of the range, or if you later change to weighing something much lighter.

**A tip worth knowing:** step 1 captures a zero, but it doesn't have to be an empty pan. Putting the **portafilter** on for step 1 and then adding the 500 g weight for step 2 calibrates across the exact range you actually use, instead of extrapolating up from empty. Just make sure nothing else is on the pan — the two together are close to the scale's limit.

Calibration is saved permanently — it survives a reset, a power cycle, even the battery being fully disconnected. You only need to run this wizard again if something actually changes mechanically (new load cell, different mounting, etc.), not after every restart.

## Power switch

The physical switch is wired and read by the firmware, but the actual low-power sleep behavior behind it **is not implemented yet** — flipping it currently has no effect on power consumption. This is a known, intentional gap (stubbed out in `power.rs`), not a hardware fault.

## Status LED (onboard red LED)

- **Brief pulse every ~3 seconds** — normal. Confirms the firmware is running.
- **Solid on, no pulsing** — the OLED display failed to initialize (the screen will also be blank). Check the display's wiring/power; this isn't something you fix from the buttons.
- **No LED activity at all** — not expected in normal operation; worth flagging if you see it.

## Firmware update mode

**Hold both buttons together for about two seconds.** The scale reboots into firmware-update mode and appears on your computer as a USB drive named `NICENANO`; copy a new `.uf2` file onto it to flash. The scale restarts into the new firmware on its own.

Releasing early cancels cleanly and does nothing — no tare, no timer change.

## Serial log (optional, for development)

If you have a USB cable connected and the OS enumerates the device, connect with:

```bash
screen /dev/tty.usbmodemXXXX 115200
```

This streams a reading roughly once a second, plus tare and calibration events. Whether it enumerates reliably is still unverified — treat it as untested rather than confirmed-working.
