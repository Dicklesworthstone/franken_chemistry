#!/usr/bin/env python3
"""Coverage of the 99 R3X deep-review entries.

Checks:
  (1) the OWNING integrator's log gives each entry a disposition, either in a section whose heading names the entry
      (directly or via a range such as A01-A10) or on a line naming the entry;
  (2) the plan carries an R3X citation for the entry (directly or via a range in an "(R3X review, ...)" citation).
Usage: r3x_coverage.py REVIEW.md PLAN.md LOG_DIR
"""
import re
import sys
from pathlib import Path

review, plan, logdir = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
ids = re.findall(r"^### ((?:S\d{2}|EP-\d{2}|D\d{2}|AR\d{2}|A\d{2})) ", review.read_text(), re.M)
assert len(ids) == 99, len(ids)

OWNER = {}
for i in ids:
    fam, n = re.match(r"([A-Z]+-?)(\d+)", i).groups()
    n = int(n)
    if fam == "S":
        OWNER[i] = "I-A" if n in (1, 13) else "I-S1" if 2 <= n <= 9 else "I-EP1" if n == 22 else "I-S2"
    elif fam == "EP-":
        OWNER[i] = "I-EP1" if n <= 4 or 11 <= n <= 14 or n >= 24 else "I-EP2"
    elif fam == "D":
        OWNER[i] = "I-D"
    elif fam == "AR":
        OWNER[i] = "I-AR"
    elif fam == "A":
        OWNER[i] = "I-A"

DASH = r"\s*(?:-|–|—|\.\.|…|to)\s*"
RANGE = re.compile(rf"\b(S|EP-|D|AR|A)(\d{{2}}){DASH}(?:\1)?(\d{{2}})\b")
SINGLE = re.compile(r"(?<![A-Za-z0-9-])(S\d{2}|EP-\d{2}|D\d{2}|AR\d{2}|A\d{2})(?![0-9])")
DISP = re.compile(r"Applied with correction|Applied|Adopted|OPEN|Disposition", re.I)


def mentioned(text):
    out = set(SINGLE.findall(text))
    for fam, a, b in RANGE.findall(text):
        for k in range(int(a), int(b) + 1):
            out.add(f"{fam}{k:02d}")
    return out


def log_dispositions(text):
    got = set()
    lines = text.splitlines()
    # line-level: id (or range) and a disposition word on the same line
    for l in lines:
        if DISP.search(l):
            got |= mentioned(l)
    # section-level: heading names the entry and the section body states a disposition
    heads = [k for k, l in enumerate(lines) if l.startswith("#")] + [len(lines)]
    for a, b in zip(heads, heads[1:]):
        body = "\n".join(lines[a + 1:b])
        if DISP.search(body):
            got |= mentioned(lines[a])
    return got


logs = {}
for p in sorted(logdir.glob("R3X_I-*_INTEGRATION.md")):
    who = re.match(r"R3X_(I-[A-Z0-9]+)_INTEGRATION", p.name).group(1)
    logs[who] = log_dispositions(p.read_text())

ptxt = plan.read_text()
cited = set()
for m in re.finditer(r"R3X(?: review)?[^)\n]{0,200}", ptxt):
    cited |= mentioned(m.group(0))

missing_log = [i for i in ids if OWNER[i] in logs and i not in logs[OWNER[i]]]
owner_absent = sorted({OWNER[i] for i in ids if OWNER[i] not in logs})
missing_plan = [i for i in ids if i not in cited]
print(f"entries={len(ids)} logs={sorted(logs)}")
print(f"owner logs not yet written: {owner_absent}")
print(f"no disposition in owner log ({len(missing_log)}): {missing_log}")
print(f"no R3X citation in plan ({len(missing_plan)}): {missing_plan}")
