"""C-GRAPH: parse §56 bead tables of the plan. Read-only.
usage: python3 -I parse.py PLAN  -> prints a summary; import-able as module (load(path))."""
import re, sys
from collections import defaultdict, Counter


def table_cells(line, width):
    row = line.strip()
    if not row.startswith('|') or not row.endswith('|'):
        return []
    cells = [cell.strip() for cell in row[1:-1].split('|')]
    return cells if len(cells) == width else []


def load(path):
    with open(path, encoding="utf-8") as source:
        lines = source.read().splitlines()
    start = next(i for i, l in enumerate(lines) if l.startswith('## 56. The first beads'))
    end = next(i for i, l in enumerate(lines) if l.startswith('# APPENDICES'))
    rows, section, bad = [], None, []
    for i in range(start, end):
        l = lines[i]
        if l.startswith('### 56.'):
            section = l.split(' ')[1]
        if section not in ('56.2', '56.3', '56.4', '56.5'):
            continue
        if not (l.lstrip().startswith('|') or re.match(r'^\s*BD-\S+\s*\|', l)):
            continue
        cells = table_cells(l, 5)
        if cells == ['Bead', 'Title', 'WP', 'Depends on', 'Done when'] or (
                cells and all(re.fullmatch(r':?-{3,}:?', cell) for cell in cells)):
            continue
        if (not cells or not re.fullmatch(r'BD-\d+', cells[0]) or not cells[1]
                or not re.fullmatch(r'WP-\d+', cells[2]) or not cells[4]):
            bad.append((i + 1, 'malformed bead row', l.split('|', 2)[:2]))
            continue
        bid, title, wp, deps, done = cells
        dep_list = [] if deps in ('—', '-') else [token.strip() for token in deps.split(',')]
        bad_deps = [token for token in dep_list if not re.fullmatch(r'BD-\d+', token)]
        if bad_deps:
            bad.append((i + 1, 'malformed dependency tokens', bid, bad_deps))
            continue
        rows.append(dict(id=bid, title=title, wp=wp, deps=dep_list, depcell=deps,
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
    if bad:
        sys.exit(1)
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
