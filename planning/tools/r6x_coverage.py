#!/usr/bin/env python3
"""Coverage of the R6X external deep review: 79 items plus its integration order.

Items: R01-R07, S01-S20, ED-01-ED-24, E01-E20 (71 revision items) and X01-X08 (8 extensions), taken from the
"### <ID> — " headings of the review. The pseudo-item ORDER is the review's "Integration order that preserves the
full ambition" with the summary's §1 central assessment and §8 revision order.

Checks:
  (1) the OWNING integrator's log R6X_<OWNER>_LOG.md gives each item a disposition, either on a line naming the
      item (or a range such as E05-E07) together with a disposition word, or in a section whose heading names it;
  (2) the plan carries an "(R6X review, <item>)" citation for each item, directly or via a range. ORDER is cited as
      "(R6X review, integration order)".
R6X IDs collide with R3X names (S01, A01 ...), so only text inside an R6X citation counts.
Usage: r6x_coverage.py REVIEW.md PLAN.md LOG_DIR
Exit status: 0 when every item has both, 1 otherwise (2 when a log is not yet written).
"""
import re
import sys
from pathlib import Path

review, plan, logdir = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
ids = re.findall(r"^### ((?:R\d{2}|S\d{2}|ED-\d{2}|E\d{2}|X\d{2})) — ", review.read_text(), re.M)
assert len(ids) == 79, len(ids)
ids.append("ORDER")

PART = {
    "K-SCI1": "S01 S02 S06 S07 S08 S09 S13 S15 S16 X01",
    "K-SCI2": "S03 S04 S05 S10 S11 S12 S14 S17 S18 S19 S20 X03 X04",
    "K-STAT": "ED-02 ED-03 ED-04 ED-05 ED-06 ED-10 ED-11 ED-12 ED-17 ED-18 ED-19 ED-20 ED-22 X02 X05",
    "K-DATA": "ED-01 ED-07 ED-08 ED-09 ED-13 ED-14 ED-15 ED-16 ED-23 ED-24 X06 X08",
    "K-GOV": "R01 R02 R03 R04 R05 R06 ED-21 X07 ORDER",
    "K-ENG": "R07 " + " ".join(f"E{k:02d}" for k in range(1, 21)),
}
OWNER = {i: who for who, s in PART.items() for i in s.split()}
assert sorted(OWNER) == sorted(ids), sorted(set(ids) ^ set(OWNER))

DASH = r"\s*(?:-|–|—|\.\.|…|to)\s*"
RANGE = re.compile(rf"(?<![A-Za-z0-9-])(R|S|ED-|E|X)(\d{{2}}){DASH}(?:\1)?(\d{{2}})(?![0-9])")
SINGLE = re.compile(r"(?<![A-Za-z0-9-])(R\d{2}|S\d{2}|ED-\d{2}|E\d{2}|X\d{2})(?![0-9])")
ORDER_RX = re.compile(r"integration order|\bORDER\b", re.I)
DISP = re.compile(r"Applied with correction|Applied|Merged into|Rejected|Disposition", re.I)


def mentioned(text):
    out = set(SINGLE.findall(text))
    for fam, a, b in RANGE.findall(text):
        for k in range(int(a), int(b) + 1):
            out.add(f"{fam}{k:02d}")
    if ORDER_RX.search(text):
        out.add("ORDER")
    return out


def log_dispositions(text):
    got = set()
    lines = text.splitlines()
    for line in lines:
        if DISP.search(line):
            got |= mentioned(line)
    heads = [k for k, line in enumerate(lines) if line.startswith("#")] + [len(lines)]
    for a, b in zip(heads, heads[1:]):
        if DISP.search("\n".join(lines[a + 1:b])):
            got |= mentioned(lines[a])
    return got


logs = {}
for p in sorted(logdir.glob("R6X_K-*_LOG.md")):
    who = re.match(r"R6X_(K-[A-Z0-9]+)_LOG", p.name).group(1)
    logs[who] = log_dispositions(p.read_text())

cited = set()
for m in re.finditer(r"R6X review,([^)\n]{0,240})", plan.read_text()):
    cited |= mentioned(m.group(1))

missing_log = [i for i in ids if OWNER[i] in logs and i not in logs[OWNER[i]]]
owner_absent = sorted({OWNER[i] for i in ids if OWNER[i] not in logs})
missing_plan = [i for i in ids if i not in cited]
print(f"items={len(ids)} logs={sorted(logs)}")
print(f"owner logs not yet written: {owner_absent}")
print(f"no disposition in owner log ({len(missing_log)}): {missing_log}")
print(f"no R6X citation in plan ({len(missing_plan)}): {missing_plan}")
sys.exit(2 if owner_absent else (1 if missing_log or missing_plan else 0))
