#!/usr/bin/env python3
"""Check docs/decisions/ against ROADMAP.md §13 (decision index) and §5.2 (limits).

Fails (exit 1) when:
- a record has no §13 entry, or its title is not "# D-###: ...";
- a record mentions a D-### or L-## that does not exist;
- a record has a broken relative link;
- §13 and the records disagree about which decision supersedes which;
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
    index = {m.group(1): m.group(2) for m in re.finditer(r"^\| (D-\d{3}) \| (.*?) \|", log, re.M)}
    limits = set(re.findall(r"^\| (L-\d{2}) \|", roadmap, re.M))

    ddir = os.path.join(root, "docs", "decisions")
    records = sorted(f[:-3] for f in os.listdir(ddir) if re.fullmatch(r"D-\d{3}\.md", f))
    texts = {r: read(os.path.join(ddir, r + ".md")) for r in records}
    errors = []

    for r, txt in texts.items():
        if r not in index:
            errors.append(f"{r}: record has no §13 entry")
        if not txt.startswith(f"# {r}:"):
            errors.append(f"{r}: title must start with '# {r}:'")
        for d in sorted(set(re.findall(r"D-\d{3}", txt)) - set(index)):
            errors.append(f"{r}: references unknown {d}")
        for lim in sorted(set(re.findall(r"L-\d{2}", txt)) - limits):
            errors.append(f"{r}: references unknown {lim}")
        for link in re.findall(r"\]\(([^)#]+)", txt):
            if not os.path.exists(os.path.normpath(os.path.join(ddir, link))):
                errors.append(f"{r}: broken link {link}")
        m = re.search(r"Superseded by (D-\d{3})", index.get(r, ""))
        if m and f"Superseded by [{m.group(1)}]" not in txt:
            errors.append(f"{r}: §13 says superseded by {m.group(1)}, record does not")

    for d, row in index.items():
        m = re.search(r"Superseded by (D-\d{3})", row)
        if m and m.group(1) in texts and f"Supersedes [{d}]" not in texts[m.group(1)]:
            errors.append(f"{m.group(1)}: record does not say it supersedes {d}")

    listed = sorted(set(re.findall(r"\]\((D-\d{3})\.md\)", read(os.path.join(ddir, "README.md")))))
    if listed != records:
        errors.append(f"README lists {listed}, folder has {records}")

    print(f"{len(index)} decisions in §13, {len(records)} records, {len(limits)} limits")
    print("\n".join(errors) or "OK")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
