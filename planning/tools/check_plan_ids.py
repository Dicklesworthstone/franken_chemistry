#!/usr/bin/env python3
"""ID integrity over the assembled plan.

Definitions = first-cell IDs of Appendix K tables, plus first-cell IDs of any table row in Part IX (WP-*, BD-*).
Reports IDs referenced outside fenced code that are not defined, IDs defined twice in Appendix K, and, for BD
beads, dependency cycles and orphans (a bead nobody depends on and that no milestone exit names).
Usage: check_plan_ids.py PLAN.md
"""
import re
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from inventory import ID_RE  # noqa: E402

EXTRA = re.compile(r"\b(WP-\d{2}|BD-\d{3})\b")
SKIP = re.compile(r"^(FCHEM-|ADR-0(0\d|1[0-4])$|UA-(0\d|1\d|2[0-5])$|FD-(0\d|1[0-7])$|SR|DUR\d|ER-|NULL-|MVC-|W\d)")

text = Path(sys.argv[1]).read_text().split("\n")
k_start = next(i for i, l in enumerate(text) if l.startswith("## Appendix K"))
p9_start = next((i for i, l in enumerate(text) if l.startswith("# PART IX")), None)
p9_end = next((i for i, l in enumerate(text) if l.startswith("# APPENDICES")), len(text))

defined, dup = set(), []
for l in text[k_start:]:
    m = re.match(r"^\| ([A-Za-z0-9.\-]+) \|", l)
    if m and m.group(1) not in ("ID", "---"):
        if m.group(1) in defined:
            dup.append(m.group(1))
        defined.add(m.group(1))

deps, bead_rows = {}, {}
if p9_start is not None:
    for i in range(p9_start, p9_end):
        l = text[i]
        m = re.match(r"^\| \**((?:WP|BD)-\d+)\**[ |]", l)
        if m:
            defined.add(m.group(1))
            if m.group(1).startswith("BD-"):
                cells = [c.strip() for c in l.strip().strip("|").split("|")]
                bead_rows[m.group(1)] = i + 1
                # Depends-on column: the cell after the WP cell; take every BD id in cells[3] if present
                dcell = cells[3] if len(cells) > 3 else ""
                deps[m.group(1)] = set(re.findall(r"BD-\d{3}", dcell))

refs, fence = defaultdict(list), False
for n, l in enumerate(text[:k_start], 1):
    if l.startswith("```"):
        fence = not fence
        continue
    if fence:
        continue
    for m in list(ID_RE.finditer(l)) + list(EXTRA.finditer(l)):
        refs[m.group(1)].append(n)

undef = sorted(k for k in refs if k not in defined and not SKIP.match(k))
print(f"defined={len(defined)} referenced={len(refs)} undefined={len(undef)} dup_in_K={len(dup)}")
for k in undef:
    print(f"  UNDEF {k:18} x{len(refs[k]):<3} lines {refs[k][:5]}")
for k in dup:
    print(f"  DUP   {k}")

if deps:
    bad = sorted({d for ds in deps.values() for d in ds if d not in deps})
    print(f"beads={len(deps)} edges={sum(len(v) for v in deps.values())} unknown_deps={bad}")
    color, cyc = {}, []

    def dfs(u, stack):
        color[u] = 1
        for v in deps.get(u, ()):
            if color.get(v) == 1:
                cyc.append(stack + [v])
            elif not color.get(v):
                dfs(v, stack + [v])
        color[u] = 2

    sys.setrecursionlimit(10000)
    for u in deps:
        if not color.get(u):
            dfs(u, [u])
    print(f"cycles={len(cyc)} {cyc[:3]}")
    fwd = {d for ds in deps.values() for d in ds}
    p9_text = "\n".join(text[p9_start:p9_end])
    orphans = []
    for b in deps:
        if b in fwd:
            continue
        # named anywhere in Part IX outside its own row (e.g. a milestone exit)
        if len(re.findall(rf"\b{b}\b", p9_text)) > 1:
            continue
        orphans.append(b)
    print(f"sinks_not_named_elsewhere={len(orphans)} {orphans[:20]}")
    order_viol = [(b, d) for b, ds in deps.items() for d in ds
                  if d in bead_rows and bead_rows[d] > bead_rows[b]]
    print(f"topo_order_violations={len(order_viol)} {order_viol[:10]}")
