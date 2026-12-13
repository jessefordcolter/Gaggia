# Legacy pressure tester (2026, retired)

Original ESP32 source of the owner's 2026 pressure test rig, kept **for comparison only**: the new tester is a ground-up rewrite and reuses none of this code. It is not built or tested by CI.

- Design record and what must change: `docs/reference/pressure-tester.md`.
- **Wiring here is superseded** (D-051, D-052, D-068). Do not wire from `WIRING.md` or `SETUP_GUIDE.md`.
- The Wi-Fi access-point password in `src/main.cpp` is redacted (D-006); set it locally.
