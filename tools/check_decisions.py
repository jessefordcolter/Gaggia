#!/usr/bin/env python3
"""Check docs/decisions/ against ROADMAP.md §13 (decision index) and §5.2 (limits).

Fails (exit 1) when:
- a record has no §13 entry, or its title is not "# D-###: ...";
- a record mentions a D-### or L-## that does not exist;
- a record has a broken relative link;
- §13's *Replaced* line and the records disagree about which decision supersedes which;
- docs/decisions/README.md does not list exactly the records in the folder.

Usage: python3 -I tools/check_decisions.py [repo-root]   (default: this script's repo)
Standard library only; run by CI (P0.7).
"""
import os
import re
import sys


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    roadmap = read(os.path.join(root, "ROADMAP.md"))
    log = roadmap[roadmap.index("## 13. Decision log"):roadmap.index("## 14. Documentation map")]
    index = set(re.findall(r"^\| (D-\d{3}) \|", log, re.M))
    # "*Replaced, numbers not reused:* D-021 → D-065 · D-023 → D-058, D-060 · ..."
    line = re.search(r"^\*Replaced, numbers not reused:\* (.*)$", log, re.M)
    replaced = {old: re.findall(r"D-\d{3}", new) for old, new in re.findall(r"(D-\d{3}) → ([D\d, -]+)", line.group(1) if line else "")}
    # Active limits, plus the retired ones ("*Retired, number not reused:* L-12, ...").
    limits = set(re.findall(r"^\| (L-\d{2}) \|", roadmap, re.M))
    known_limits = limits | set(re.findall(r"^\*Retired, number not reused:\* (L-\d{2})", roadmap, re.M))
    known = index | set(replaced)

    ddir = os.path.join(root, "docs", "decisions")
    records = sorted(f[:-3] for f in os.listdir(ddir) if re.fullmatch(r"D-\d{3}\.md", f))
    texts = {r: read(os.path.join(ddir, r + ".md")) for r in records}
    errors = []

    for r, txt in texts.items():
        if r not in known:
            errors.append(f"{r}: record has no §13 entry")
        if not txt.startswith(f"# {r}:"):
            errors.append(f"{r}: title must start with '# {r}:'")
        for d in sorted(set(re.findall(r"D-\d{3}", txt)) - known):
            errors.append(f"{r}: references unknown {d}")
        for lim in sorted(set(re.findall(r"L-\d{2}", txt)) - known_limits):
            errors.append(f"{r}: references unknown {lim}")
        for link in re.findall(r"\]\(([^)#]+)", txt):
            if not os.path.exists(os.path.normpath(os.path.join(ddir, link))):
                errors.append(f"{r}: broken link {link}")
        for new in replaced.get(r, []):
            if f"Superseded by [{new}]" not in txt:
                errors.append(f"{r}: §13 says replaced by {new}, record does not")

    if not replaced:
        errors.append("§13: can't read the *Replaced* line")
    for d in sorted(index & set(replaced)):
        errors.append(f"{d}: is both active and replaced in §13")
    for d, news in replaced.items():
        for new in news:
            if new not in index:
                errors.append(f"{d}: replaced by {new}, which is not active in §13")
            if new in texts and f"Supersedes [{d}]" not in texts[new]:
                errors.append(f"{new}: record does not say it supersedes {d}")
    for d in sorted(set(re.findall(r"D-\d{3}", roadmap)) - known):
        errors.append(f"ROADMAP.md: references unknown {d}")

    listed = sorted(set(re.findall(r"\]\((D-\d{3})\.md\)", read(os.path.join(ddir, "README.md")))))
    if listed != records:
        errors.append(f"README lists {listed}, folder has {records}")

    print(f"{len(index)} decisions in §13, {len(replaced)} replaced, {len(records)} records, {len(limits)} limits")
    print("\n".join(errors) or "OK")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
