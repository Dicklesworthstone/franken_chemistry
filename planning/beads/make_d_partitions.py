#!/usr/bin/env python3
"""Partitions for the decomposition rounds (planning/beads/DECOMPOSE_BRIEF.md).

Usage: make_d_partitions.py PLAN ROUND WAVE AGENT... [--exclude FILE] [--only FILE] [--forward]
  Plan beads in table order, minus those already decomposed (with children or a Decomposition section), minus
  --exclude (one BD id per line, e.g. beads another pass is editing), or only those in --only. With --forward, the
  FW epics instead. The beads are split into contiguous chunks of roughly equal body size, one per agent, so
  dependency chains mostly stay in one chunk. Writes planning/beads/partitions/D<ROUND><WAVE>_<agent>.txt
  (ref <TAB> br id), with WAVE a letter.
"""
import json
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / 'planning' / 'tools'))
from plan_beads_parse import load  # noqa: E402

argv = sys.argv[1:]


def opt(name):
    if name in argv:
        k = argv.index(name)
        val = argv[k + 1]
        del argv[k:k + 2]
        return {l.strip() for l in Path(val).read_text().split() if l.strip()}
    return None


exclude, only = opt('--exclude') or set(), opt('--only')
forward = '--forward' in argv
argv = [a for a in argv if a != '--forward']
if len(argv) < 4:
    sys.exit(__doc__)
plan, rnd, wave, agents = argv[0], argv[1], argv[2], argv[3:]
issues = {i.get('external_ref'): i for i in
          (json.loads(l) for l in (REPO / '.beads' / 'issues.jsonl').read_text().splitlines() if l.strip())}
if forward:
    order = sorted(r for r in issues if re.fullmatch(r'FW-\d{2}', r or ''))
else:
    _, rows, _, _, _ = load(plan)
    order = [r['id'] for r in rows]


def decomposed(ref):
    desc = issues[ref].get('description') or ''
    return '## Decomposition' in desc or any(k and k.startswith(ref + '.') for k in issues)


todo = [b for b in order if not decomposed(b) and b not in exclude and (only is None or b in only)]
size = {b: max(len(issues[b].get('description') or ''), 3000) for b in todo}
total, n = sum(size.values()), len(agents)
chunks, cur, acc = [[] for _ in agents], 0, 0
for b in todo:
    if acc >= total * (cur + 1) / n and cur < n - 1:
        cur += 1
    chunks[cur].append(b)
    acc += size[b]
out = REPO / 'planning' / 'beads' / 'partitions'
for a, c in zip(agents, chunks):
    f = out / f'D{rnd}{wave}_{a}.txt'
    f.write_text(''.join(f"{b}\t{issues[b]['id']}\n" for b in c))
    print(f'{f.relative_to(REPO)}: {len(c)} beads, {sum(size[b] for b in c)} body chars, '
          f'{c[0] if c else "-"} … {c[-1] if c else "-"}')
