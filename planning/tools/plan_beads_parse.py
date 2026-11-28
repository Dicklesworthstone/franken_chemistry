"""C-GRAPH: parse §56 bead tables of the plan. Read-only.
usage: python3 -I parse.py PLAN  -> prints a summary; import-able as module (load(path))."""
import re, sys
from collections import defaultdict, Counter


def load(path):
    lines = open(path).read().splitlines()
    start = next(i for i, l in enumerate(lines) if l.startswith('## 56. The first beads'))
    end = next(i for i, l in enumerate(lines) if l.startswith('# APPENDICES'))
    rows, section, bad = [], None, []
    for i in range(start, end):
        l = lines[i]
        if l.startswith('### 56.'):
            section = l.split(' ')[1]
        if re.match(r'^\| (BD-\d+) \|', l):
            cells = [c.strip() for c in l.strip().strip('|').split('|')]
            if len(cells) != 5:
                bad.append((i + 1, len(cells)))
                continue
            bid, title, wp, deps, done = cells
            rows.append(dict(id=bid, title=title, wp=wp, deps=re.findall(r'BD-\d+', deps), depcell=deps,
                             line=i + 1, sec=section, done=done))
    return lines, rows, bad, start, end


def ancestors(g, n):
    out, st = set(), list(g.get(n, ()))
    while st:
        x = st.pop()
        if x in out:
            continue
        out.add(x)
        st.extend(g.get(x, ()))
    return out


if __name__ == '__main__':
    lines, rows, bad, start, end = load(sys.argv[1])
    ids = [r['id'] for r in rows]
    deps = {r['id']: r['deps'] for r in rows}
    print('beads', len(rows), 'edges', sum(len(r['deps']) for r in rows), 'badcols', bad)
    print('dup ids', [x for x, c in Counter(ids).items() if c > 1])
    pos = {r['id']: k for k, r in enumerate(rows)}
    print('bad deps', [(r['id'], d, 'missing' if d not in pos else 'not-earlier') for r in rows for d in r['deps']
                       if d not in pos or pos[d] >= pos[r['id']]])
    succ = defaultdict(set)
    for k, v in deps.items():
        for d in v:
            succ[d].add(k)
    print('sources', [k for k in ids if not deps[k]])
    sinks = [k for k in ids if not succ[k]]
    print('sinks', sinks)
    print('per section', dict(Counter(r['sec'] for r in rows)))
    for r in rows:
        n = int(r['id'][3:])
        if n >= 194:
            print(f"{r['id']} [{r['sec']}] {r['wp']} deps={r['deps']} succ={sorted(succ[r['id']])} :: {r['title'][:90]}")
