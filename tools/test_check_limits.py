#!/usr/bin/env python3
"""Tests for check_limits.py: each plants one mistake and expects a failure.

Usage: python3 -I tools/test_check_limits.py
Standard library only; run by CI.
"""
import os
import subprocess
import sys
import tempfile
import unittest

CHECKER = os.path.join(os.path.dirname(os.path.abspath(__file__)), "check_limits.py")
ROADMAP = "| L-02 | Over-pressure | > **10.8 bar** for 200 ms |\n| L-05 | Steam | **2.0 bar** default, settable 1.0–2.5 bar |\n| L-09 | TC | ≥ 50 % for 30 s, 40 mL |\n"
GOOD = "/// L-02: over-pressure.\npub const A: Bar = Bar::new(10.8);\n"


def check(limits):
    """Runs the checker on a small repo; returns (exit code, output)."""
    with tempfile.TemporaryDirectory() as root:
        src = os.path.join(root, "crates", "control", "src")
        os.makedirs(src)
        for path, text in [(os.path.join(root, "ROADMAP.md"), ROADMAP), (os.path.join(src, "limits.rs"), limits)]:
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
        run = subprocess.run([sys.executable, "-I", CHECKER, root], capture_output=True, text=True)
        return run.returncode, run.stdout + run.stderr


class CheckLimits(unittest.TestCase):
    def assert_fails(self, extra, message):
        code, output = check(GOOD + extra)
        self.assertEqual(code, 1, output)
        self.assertIn(message, output)

    def test_matching_limits_pass(self):
        code, output = check(GOOD + "/// L-02 (over-pressure): hold.\npub const B: Millis = Millis::from_millis(200);\n")
        self.assertEqual(code, 0, output)

    def test_a_drifted_value_fails(self):
        self.assert_fails("/// L-02: x.\npub const B: Bar = Bar::new(10.9);\n", "not in the §5.2 row")

    def test_both_ends_of_a_range_count_and_nothing_between_them(self):
        for value, ok in [("1.0", True), ("2.5", True), ("1.5", False)]:
            code, output = check(GOOD + f"/// L-05: x.\npub const B: BarDelta = BarDelta::new({value});\n")
            self.assertEqual(code == 0, ok, output)

    def test_a_share_is_checked_in_percent_and_a_volume_in_ml(self):
        for line, ok in [
            ("pub const B: f32 = 0.5;", True),
            ("pub const B: f32 = 0.3;", False),
            ("pub const B: Millilitres = Millilitres::new(40.0);", True),
            ("pub const B: Millilitres = Millilitres::new(50.0);", False),
        ]:
            code, output = check(GOOD + f"/// L-09: x.\n{line}\n")
            self.assertEqual(code == 0, ok, output)

    def test_an_unknown_limit_fails(self):
        self.assert_fails("/// L-99: x.\npub const B: Bar = Bar::new(10.8);\n", "L-99 is not in §5.2")

    def test_unreadable_constants_fail(self):
        for line in [
            "pub const B: Bar = OTHER;",
            "pub const B: u32 = OTHER;",
            "pub const B: Bar =\n    Bar::new(10.8);",
            "const B: Bar = Bar::new(10.8);",
            "pub(crate) const B: Bar = Bar::new(10.8);",
            "pub const B: Bar = Bar::new(5.0 + 5.8);",
            "pub const B: Grams = Grams::new(10.8);",
            "pub static B: Bar = Bar::new(10.8);",
        ]:
            with self.subTest(line):
                self.assert_fails(f"/// L-02: x.\n{line}\n", "can't read this line")

    def test_a_constant_without_a_limit_must_say_so(self):
        const = "pub const B: Millis = Millis::from_millis(3_000);\n"
        self.assert_fails("/// Some hold time.\n" + const, "cites no L-##")
        code, output = check(GOOD + "/// Some hold time. Not an `L-##`: why.\n" + const)
        self.assertEqual(code, 0, output)


if __name__ == "__main__":
    unittest.main()
