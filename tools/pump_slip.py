#!/usr/bin/env python3
"""FG304 pump model from the MG304 datasheet curves (V-19).

Fits   Q = d*n - c - s*P   (Q mL/min, n rpm, P bar gauge)
to points read off the MG300 datasheet, p.2, curve A (water, 1 cP, 20 °C),
then prints what the derivation in docs/machine/control-design.md uses:
the speed a flow needs at a pressure, the dead-head pressure at a speed,
and the flow a speed pushes through the relief valve.

Slip (internal leakage back across the gears) is laminar, so it scales
with 1/viscosity: colder water slips less and dead-heads higher.

Usage:  python3 -I tools/pump_slip.py
Standard library only. Re-run when P4.6 replaces these points with the
measured flow table.
"""

# (rpm, bar, mL/min) read from MG300 datasheet p.2, MG304 curve A.
# Reading resolution about ±10 mL/min and ±0.2 bar.
DATASHEET_POINTS = [
    (1450, 0.0, 400), (1450, 6.0, 0),
    (1725, 0.0, 510), (1725, 8.5, 0),
    (2900, 0.0, 920), (2900, 14.8, 0),
    (3450, 0.0, 1085), (3450, 15.0, 250),
]

# Dynamic viscosity of water, mPa·s (= cP), by °C. Standard physical
# property (IAPWS formulation, as tabulated in the CRC Handbook).
WATER_VISCOSITY = {5: 1.519, 10: 1.306, 20: 1.002, 25: 0.890, 30: 0.797, 35: 0.719}
CURVE_VISCOSITY = 1.002  # the datasheet curves are at 20 °C


def solve3(m, v):
    """Solve a 3x3 linear system by Gauss-Jordan elimination."""
    rows = [list(r) + [x] for r, x in zip(m, v)]
    for i in range(3):
        pivot = max(range(i, 3), key=lambda r: abs(rows[r][i]))
        rows[i], rows[pivot] = rows[pivot], rows[i]
        for r in range(3):
            if r != i:
                f = rows[r][i] / rows[i][i]
                rows[r] = [a - f * b for a, b in zip(rows[r], rows[i])]
    return [rows[i][3] / rows[i][i] for i in range(3)]


def fit(points):
    """Least-squares d (mL/rev), c (mL/min), s (mL/min per bar)."""
    a = [(n, -1.0, -p) for n, p, _ in points]
    y = [q for _, _, q in points]
    cols = list(zip(*a))
    normal = [[sum(x * z for x, z in zip(ci, cj)) for cj in cols] for ci in cols]
    rhs = [sum(x * q for x, q in zip(ci, y)) for ci in cols]
    return solve3(normal, rhs)


D, C, S = fit(DATASHEET_POINTS)


def slip(temp_c):
    """Slip coefficient, mL/min per bar, for inlet water at temp_c."""
    return S * CURVE_VISCOSITY / WATER_VISCOSITY[temp_c]


def rpm_for(bar, ml_per_s, temp_c=20):
    """Speed that delivers ml_per_s against bar."""
    return (ml_per_s * 60 + C + slip(temp_c) * bar) / D


def dead_head_bar(rpm, temp_c=20):
    """Pressure at zero outflow (outlet blocked) at this speed."""
    return (D * rpm - C) / slip(temp_c)


def flow_at(rpm, bar, temp_c=20):
    """Outflow, mL/s, at this speed against bar."""
    return (D * rpm - C - slip(temp_c) * bar) / 60


def main():
    print(f"fit: d = {D:.3f} mL/rev, c = {C:.0f} mL/min, s = {S:.1f} mL/min/bar"
          f" ({S / 60:.2f} mL/s per bar at 20 °C)")
    print("residuals (rpm, bar, read, model mL/min):")
    for n, p, q in DATASHEET_POINTS:
        print(f"  {n:5d} {p:5.1f} {q:5d} {D * n - C - S * p:6.0f}")

    print("\nrpm needed, 20 °C inlet (rows bar, columns mL/s):")
    flows = (1, 2, 3, 4, 6, 8)
    print("  bar " + "".join(f"{q:>7}" for q in flows))
    for p in (2, 4, 6, 9, 10):
        print(f"  {p:3d} " + "".join(f"{rpm_for(p, q):7.0f}" for q in flows))

    print("\nrpm needed for 9 bar at 2 mL/s, by inlet °C:")
    print("  " + "  ".join(f"{t} °C: {rpm_for(9, 2, t):.0f}" for t in WATER_VISCOSITY))

    temps = (5, 20, 35)
    print("\nby speed: dead-head bar, and relief-valve flow mL/s at 11 bar, at "
          + ", ".join(f"{t} °C" for t in temps) + ":")
    for n in (2200, 2400, 2600, 2800, 3000, 3300):
        dead = " ".join(f"{dead_head_bar(n, t):5.1f}" for t in temps)
        relief = " ".join(f"{max(0.0, flow_at(n, 11, t)):4.1f}" for t in temps)
        print(f"  {n}: dead-head {dead}   relief {relief}")


if __name__ == "__main__":
    main()
