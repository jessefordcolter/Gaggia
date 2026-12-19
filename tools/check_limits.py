#!/usr/bin/env python3
"""Check crates/control/src/limits.rs against ROADMAP.md §5.2 (limits and thresholds).

Every constant documented as `/// L-##...` must have a value that appears,
with its unit, in that limit's Value or Limit cell in §5.2. Catches a
constant that drifted from the roadmap (hard rule 1 in CLAUDE.md).

Fails (exit 1) when:
- a constant's L-## is not in §5.2;
- a constant's value (converted to the §5.2 unit) is not in the row;
- a constant can't be read (written in another form, or split over lines);
- a constant cites no L-## and doesn't say "Not an `L-##`" in its comment.

Usage: python3 -I tools/check_limits.py [repo-root]   (default: this script's repo)
Standard library only; run by CI.
"""
import os
import re
import sys

# Rust type of a limit constant → the unit §5.2 writes it in.
UNIT_OF_TYPE = {"Bar": "bar", "BarDelta": "bar", "Celsius": "°C", "CelsiusDelta": "°C", "Millis": "ms", "Millilitres": "ml", "Rpm": "rpm", "f32": "%"}
# §5.2 time units, in ms.
MS_PER = {"ms": 1, "s": 1_000, "min": 60_000}


def row_values(cell):
    """Every (number, unit) in a §5.2 cell, times converted to ms."""
    found = set()
    # Case-insensitive: §5.2 writes both "rpm" and "RPM".
    # A range ("1.0–2.5 bar") gives both its ends.
    number = r"\d+(?:\.\d+)?"
    for low, high, unit in re.findall(rf"(?:({number})–)?({number})\s*((?:bar|°C|ms|s|min|rpm|mL)\b|%)", cell, re.I):
        unit = unit if unit == "°C" else unit.lower()
        for num in filter(None, (low, high)):
            value = float(num)
            found.add((value * MS_PER[unit], "ms") if unit in MS_PER else (value, unit))
    return found


def code_value(expr):
    """The value of a constant's literal: digits, '_', '.', and '*' only."""
    if not re.fullmatch(r"[\d_.\s*]+", expr):
        raise ValueError(f"unsupported expression {expr!r}")
    value = 1.0
    for factor in expr.replace("_", "").split("*"):
        value *= float(factor)
    return value


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    with open(os.path.join(root, "ROADMAP.md"), encoding="utf-8") as f:
        roadmap = f.read()
    with open(os.path.join(root, "crates", "control", "src", "limits.rs"), encoding="utf-8") as f:
        code = f.read()

    rows = {m.group(1): m.group(2) for m in re.finditer(r"^\| (L-\d\d) \|(.*)$", roadmap, re.M)}
    errors, checked, limit, exempt = [], 0, None, False
    for line in code.splitlines():
        doc = re.match(r"\s*/// (L-\d\d)\b", line)
        if doc:
            limit = doc.group(1)
            continue
        if line.strip().startswith("///"):
            exempt = exempt or "Not an `L-##`" in line
            continue
        const = re.match(r"pub const (\w+): (\w+) = (?:\w+::(?:new|from_millis)\((.+)\)|([\d.]+));", line.strip())
        if not const:
            # Every other mention of a constant is one this script can't check.
            if re.search(r"\b(const|static)\b", line.split("//")[0]):
                errors.append(f"can't read this line: {line.strip()}")
            limit, exempt = None, False
            continue
        name, ty, expr, share = const.groups()
        # A bare f32 is a share, which §5.2 writes in %.
        expr = expr or f"{share} * 100"
        if limit is None:
            if not exempt:
                errors.append(f"{name}: cites no L-## and doesn't say \"Not an `L-##`\"")
            exempt = False
            continue
        if limit not in rows:
            errors.append(f"{name}: {limit} is not in §5.2")
            continue
        try:
            value = (code_value(expr), UNIT_OF_TYPE[ty])
        except (ValueError, KeyError):
            errors.append(f"can't read this line: {line.strip()}")
            limit = None
            continue
        if not any(abs(value[0] - v) < 1e-9 and value[1] == u for v, u in row_values(rows[limit])):
            errors.append(f"{name} = {value[0]:g} {value[1]}: not in the §5.2 row for {limit}")
        checked += 1
        limit, exempt = None, False

    print(f"{checked} limit constants checked against §5.2")
    print("\n".join(errors) or "OK")
    return 1 if errors or checked == 0 else 0


if __name__ == "__main__":
    sys.exit(main())
