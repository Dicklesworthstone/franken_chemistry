"""Bead-graph check over §56 of the plan (from the R3 consolidation pass). Read-only: never writes to the plan.

usage: python3 -I check.py PLAN [--patch]
  --patch  apply the proposed C-GRAPH edges in memory (simulation before editing)

Checks:
  structure  duplicate ids, unknown or not-earlier deps, Kahn (cycles), sources, sinks
  phase      every bead reaches its own phase exit (week-1 asks/data clock BD-011..015 reach BD-075 by design)
  branches   the five fallback projections of §56.7 item 5 (WK0, WK1, D3, D3+WK0, D3+WK1) plus normal,
             with manifests parsed from the §56.5 text; the D-003 gated set is recomputed as the downstream
             closure and compared with the closure the text lists
  M2-in-M1   every live §56.5 bead except the by-design four descends from BD-143 in each projection
  controls   negative controls that must fail
"""
import re, sys
from collections import defaultdict, deque, Counter
sys.path.insert(0, str(__import__('pathlib').Path(__file__).resolve().parent))
from plan_beads_parse import load, ancestors

PATH = sys.argv[1]
PATCH = '--patch' in sys.argv
lines, rows, badcols, s56, e56 = load(PATH)

# ---- proposed C-GRAPH edges: dependent -> new dependencies
PROPOSED = {
    'BD-075': ['BD-450', 'BD-551', 'BD-552', 'BD-553', 'BD-561'],
    'BD-142': ['BD-300', 'BD-451', 'BD-453', 'BD-454', 'BD-554', 'BD-556'],
    'BD-558': ['BD-143'],
    'BD-562': ['BD-143'],
    'BD-172': ['BD-403', 'BD-404'],
    'BD-180': ['BD-301', 'BD-307', 'BD-308', 'BD-309', 'BD-310', 'BD-311', 'BD-400', 'BD-457', 'BD-458',
               'BD-459', 'BD-460', 'BD-562'],
}
if PATCH:
    for r in rows:
        for d in PROPOSED.get(r['id'], []):
            if d not in r['deps']:
                r['deps'].append(d)

ids = [r['id'] for r in rows]
pos = {b: k for k, b in enumerate(ids)}
deps = {r['id']: set(r['deps']) for r in rows}
sec = {r['id']: r['sec'] for r in rows}
wp = {r['id']: r['wp'] for r in rows}
ok_all = True


def fail(msg):
    global ok_all
    ok_all = False
    print('FAIL', msg)


# ---------------------------------------------------------------- structure
nedges = sum(len(v) for v in deps.values())
print(f'beads {len(rows)} edges {nedges} badcols {badcols}')
dup = [x for x, c in Counter(ids).items() if c > 1]
dupdep = [r['id'] for r in rows if len(r['deps']) != len(set(r['deps']))]
bad = [(r['id'], d, 'missing' if d not in pos else 'not-earlier') for r in rows for d in r['deps']
       if d not in pos or pos[d] >= pos[r['id']]]
print('duplicate ids', dup, '| duplicate deps in a row', dupdep, '| unknown or not-earlier deps', bad)
if dup or dupdep or bad or badcols:
    fail('structure')
succ = defaultdict(set)
for k, v in deps.items():
    for d in v:
        succ[d].add(k)


def kahn(g, live):
    indeg = {k: len(g[k] & live) for k in live}
    rd = defaultdict(list)
    for k in live:
        for d in g[k] & live:
            rd[d].append(k)
    q, seen = deque(k for k in live if indeg[k] == 0), 0
    while q:
        n = q.popleft(); seen += 1
        for m in rd[n]:
            indeg[m] -= 1
            if indeg[m] == 0:
                q.append(m)
    return seen


seen = kahn(deps, set(ids))
print(f'kahn visited {seen} of {len(ids)}', '(cycle-free)' if seen == len(ids) else '(CYCLE)')
if seen != len(ids):
    fail('cycle')
sources = [k for k in ids if not deps[k]]
sinks = [k for k in ids if not succ[k]]
print('sources', sources, '| sinks', sinks)
print('per section', dict(Counter(sec[b] for b in ids)))
mono = [b for b in ids if int(b[3:]) > 180]
print('ids > BD-180:', len(mono))

# ---------------------------------------------------------------- phase exits
EXIT = {'56.2': 'BD-016', '56.3': 'BD-075', '56.4': 'BD-142', '56.5': 'BD-180'}
RECORDS = ['BD-016', 'BD-075', 'BD-142', 'BD-143', 'BD-180']
WEEK1_BY_DESIGN = {'BD-011', 'BD-012', 'BD-013', 'BD-014', 'BD-015'}  # asks and data clock reach BD-075


def own_exit(b):
    return 'BD-075' if b in WEEK1_BY_DESIGN else EXIT[sec[b]]


anc_of = {x: ancestors(deps, x) for x in RECORDS}
miss = [b for b in ids if b not in RECORDS and b not in anc_of[own_exit(b)]]
print('beads not reaching their own phase exit:', miss)
if miss:
    fail('phase exits')
orph = sorted(set(ids) - anc_of['BD-180'] - {'BD-180'})
print('beads not reaching BD-180:', orph)
if orph:
    fail('orphans')
# no M2 work pulled into an M0/M1 exit (by row order this is structural; checked anyway)
pulled = sorted(b for b in anc_of['BD-142'] | anc_of['BD-075'] if sec[b] == '56.5')
print('M2 beads upstream of an M0/M1 exit:', pulled)
if pulled:
    fail('M2 pulled into M0/M1 exit')

# ---------------------------------------------------------------- chains
depth, pred = {}, {}
for b in ids:
    best, bp = 0, None
    for d in sorted(deps[b]):
        if depth[d] > best:
            best, bp = depth[d], d
    depth[b], pred[b] = best + 1, bp
for x in ('BD-016', 'BD-075', 'BD-142', 'BD-180'):
    ch, n = [], x
    while n:
        ch.append(n[3:]); n = pred[n]
    print(f'chain {x} {depth[x]}: ' + ' -> '.join(reversed(ch)))
    ties = [b for b in deps[x] if depth[b] == depth[x] - 1]
    print(f'   predecessors of {x} at depth {depth[x] - 1}: {sorted(ties)}')

# ---------------------------------------------------------------- branch manifests from the §56.5 text
txt = ' '.join(lines[s56:e56])


def expand(spec):
    """'BD-169…BD-172' and 'BD-144, BD-145' -> set of ids."""
    out = set()
    for a, b in re.findall(r'BD-(\d+)(?:…BD-(\d+))?', spec):
        if b:
            out |= {f'BD-{i:03d}' for i in range(int(a), int(b) + 1)}
        else:
            out.add(f'BD-{int(a):03d}')
    return out


m = re.search(r'Under the D-003 freeze branch,\s+(.*?) \(ADR-016\.3: kinetic MC waits for D-003\) and their downstream '
              r'closure \((.*?); computed by the §56\.1 graph check\)', txt)
d3_seeds = expand(m.group(1)) if m else set()
d3_listed = expand(m.group(2)) if m else set()
m = re.search(r'each edge from a live bead\s+into it released \((.*?)\); and the projected edges (.*?) added', txt)
rel_txt, add_txt = (m.group(1), m.group(2)) if m else ('', '')
d3_rel = set()
for part in rel_txt.split(';'):
    mm = re.match(r'\s*(BD-\d+) → (.*)', part)
    if mm:
        d3_rel |= {(mm.group(1), d) for d in expand(mm.group(2))}
mm = re.match(r'\s*(BD-\d+) → (.*)', add_txt)
d3_add = {(mm.group(1), d) for d in expand(mm.group(2))} if mm else set()
if PATCH:  # the manifest text C-GRAPH will write
    d3_rel |= {('BD-180', 'BD-307'), ('BD-180', 'BD-400')}
    d3_add |= {('BD-180', 'BD-500')}
    d3_listed |= {'BD-302', 'BD-303', 'BD-304', 'BD-305', 'BD-307', 'BD-400', 'BD-403', 'BD-404', 'BD-504',
                  'BD-506'}
print('\nD3 seeds (text)', sorted(d3_seeds))
print('D3 released (text)', len(d3_rel), sorted(d3_rel))
print('D3 added (text)', sorted(d3_add))
if not (d3_seeds and d3_rel and d3_add):
    fail('could not parse the D-003 manifest from §56.5')


def closure(seeds, released):
    gated = set(seeds)
    for b in ids:  # table order is topological
        if b in gated:
            continue
        if any(d in gated and (b, d) not in released for d in deps[b]):
            gated.add(b)
    return gated


d3_gated = closure(d3_seeds, d3_rel)
d3_closure = d3_gated - d3_seeds
print('D3 computed downstream closure', len(d3_closure), sorted(d3_closure))
print('   listed in text but not computed', sorted(d3_listed - d3_closure),
      '| computed but not listed', sorted(d3_closure - d3_listed))
if d3_listed != d3_closure:
    fail('D-003 closure listed in §56.5 differs from the computed closure')

# worker branches (§56.5 KILL-WK-03 paragraph)
wk_txt_ok = ('BD-016 keeps BD-078 and BD-079 open as gated and releases BD-081\'s edge to BD-079' in txt and
             'On either worker branch BD-148, BD-161 and\nBD-169 are gated'.replace('\n', ' ') in txt and
             'the released edges BD-177 → BD-169 and BD-178 → BD-148, BD-161' in txt)
print('worker manifest sentences found in §56.5:', wk_txt_ok)
if not wk_txt_ok:
    fail('worker manifest text not found')
B = lambda *xs: {f'BD-{x:03d}' for x in xs}
E = lambda a, *bs: {(f'BD-{a:03d}', f'BD-{b:03d}') for b in bs}
WK_COMMON_GATED = B(148, 161, 169)
WK_COMMON_REL = E(177, 169) | E(178, 148, 161)
WK0 = dict(name='WK0', rec={'BD-016'}, seeds=B(78, 79) | WK_COMMON_GATED, released=E(81, 79) | WK_COMMON_REL,
           added=set(), forms=B(81, 82, 88, 97, 110, 130, 135, 136, 173, 177, 178, 186))
WK1 = dict(name='WK1', rec={'BD-082'}, seeds=set(WK_COMMON_GATED), released=set(WK_COMMON_REL), added=set(),
           forms=B(130, 135, 136, 173, 177, 178, 186))
D3 = dict(name='D3', rec={'BD-143'}, seeds=d3_seeds, released=d3_rel, added=d3_add, forms=B(176, 177, 178, 180))
for br in (WK0, WK1, D3):
    br['parts'] = [br]
    br['gated'] = closure(br['seeds'], br['released'])
for br in (WK0, WK1):
    extra = br['gated'] - br['seeds']
    print(f"{br['name']} closure beyond the listed gated set: {sorted(extra)}")
    if extra:
        fail(f"{br['name']} closure has beads the text does not list")


def comb(a, b):
    out = {k: a[k] | b[k] for k in ('rec', 'seeds', 'released', 'added', 'forms')}
    out['name'] = a['name'] + '+' + b['name']
    out['parts'] = [a, b]
    out['gated'] = closure(out['seeds'], out['released'])
    return out


NORMAL = dict(name='normal', rec=set(), seeds=set(), released=set(), added=set(), forms=set(), parts=[], gated=set())
BRANCHES = [NORMAL, WK0, WK1, D3, comb(D3, WK0), comb(D3, WK1)]
BY_DESIGN_NOT_UNDER_143 = B(173, 174, 188, 189)  # §56.1 R3 FACT
M2 = [b for b in ids if sec[b] == '56.5' and b != 'BD-143']


def project(br, dep=None):
    dep = dep or deps
    return {k: (v - {d for (a, d) in br['released'] if a == k}) | {d for (a, d) in br['added'] if a == k}
            for k, v in dep.items()}


def check(br, dep=None, quiet=False):
    dep = dep or deps
    g = project(br, dep)
    live = set(ids) - br['gated']
    bad_rel = sorted((a, d) for (a, d) in br['released'] if d not in dep.get(a, set()))
    viol = sorted((k, d) for k in live for d in g[k] if d in br['gated'])
    added_bad = sorted((a, d) for (a, d) in br['added'] if a in br['gated'] or d in br['gated'])
    to180 = ancestors(g, 'BD-180') | {'BD-180'}
    orph = sorted(live - to180)
    own = {x: ancestors(g, x) | {x} for x in EXIT.values()}
    own_miss = sorted(b for b in live if b not in RECORDS and b not in own[own_exit(b)])
    seen = kahn(g, live)
    late_ord, late_proj = [], []
    for part in br['parts']:
        changed = {a for (a, d) in part['released'] | part['added']} | part['forms']
        for cb in sorted(changed):
            if cb not in live:
                continue
            for r in part['rec']:
                if r != cb and r not in ancestors(dep, cb):
                    late_ord.append((cb, r))
                if r != cb and r not in ancestors(g, cb):
                    late_proj.append((cb, r))
    lost = sorted((b, x) for b in live for x in RECORDS[:4]
                  if x in live and x in ancestors(dep, b) and x not in ancestors(g, b))
    gated_exits = [x for x in RECORDS if x in br['gated']]
    m2_early = sorted(b for b in M2 if b in live and b not in BY_DESIGN_NOT_UNDER_143
                      and 'BD-143' not in ancestors(g, b))
    ok = not (bad_rel or viol or added_bad or orph or own_miss or late_ord or late_proj or lost or gated_exits
              or m2_early) and seen == len(live)
    if not quiet:
        print(f"{br['name']:8s} live={len(live)} gated={len(br['gated'])} released={len(br['released'])} "
              f"added={len(br['added'])} forms={len(br['forms'])} kahn={seen}/{len(live)} -> {'OK' if ok else 'FAIL'}")
        if not ok:
            print(f'   released-not-edge={bad_rel} live->gated={viol} added-touching-gated={added_bad}\n'
                  f'   not-reaching-BD-180={orph} not-reaching-own-exit={own_miss}\n'
                  f'   recorder-not-ancestor ordinary={late_ord} projected={late_proj}\n'
                  f'   phase-record-lost={lost} exits-gated={gated_exits} M2-ready-in-M1={m2_early}')
    return ok, dict(orph=orph, own_miss=own_miss, m2_early=m2_early, g=g, live=live)


print('\nbranch projections:')
res = {}
for br in BRANCHES:
    ok, info = check(br)
    res[br['name']] = info
    if not ok:
        fail('branch ' + br['name'])
for br in BRANCHES:
    g = res[br['name']]['g']
    print(f"   BD-178 projected deps under {br['name']}: {sorted(g['BD-178'])}")

# ---------------------------------------------------------------- negative controls (each must fail)
print('\nnegative controls (each must FAIL):')
controls = []
br = dict(D3); br['added'] = set(); br['parts'] = [br]
ok, info = check(br, quiet=True)
print('  D3 without its added edges -> orphans', info['orph'], '->', 'refused' if not ok else 'NOT REFUSED')
controls.append(not ok)
for name, base in (('D3+WK0', comb(D3, WK0)), ('D3+WK1', comb(D3, WK1))):
    d2 = {k: set(v) for k, v in deps.items()}; d2['BD-178'] -= {'BD-143'}
    ok, info = check(base, dep=d2, quiet=True)
    print(f'  {name} with BD-178 -> BD-143 removed -> M2-ready-in-M1', info['m2_early'], '->',
          'refused' if not ok else 'NOT REFUSED')
    controls.append(not ok)
if PATCH or 'BD-500' in {d for (_, d) in d3_add}:
    br = dict(D3); br['added'] = D3['added'] - {('BD-180', 'BD-500')}; br['parts'] = [br]
    ok, info = check(br, quiet=True)
    print('  D3 without BD-180 -> BD-500 added ->', info['orph'], '->', 'refused' if not ok else 'NOT REFUSED')
    controls.append(not ok)
for name, base in (('WK0', WK0), ('WK1', WK1)):
    d2 = {k: set(v) for k, v in deps.items()}; d2['BD-180'] -= {'BD-400'}
    ok, info = check(base, dep=d2, quiet=True)
    print(f'  {name} without BD-180 -> BD-400 -> orphans {info["orph"]} ->', 'refused' if not ok else 'NOT REFUSED')
    controls.append(not ok)
for x in ('BD-558', 'BD-562'):
    d2 = {k: set(v) for k, v in deps.items()}; d2[x] -= {'BD-143'}
    ok, info = check(NORMAL, dep=d2, quiet=True)
    print(f'  normal with {x} -> BD-143 removed -> M2-ready-in-M1 {info["m2_early"]} ->',
          'refused' if not ok else 'NOT REFUSED')
    controls.append(not ok)
if not all(controls):
    fail('a negative control was not refused')

# ---------------------------------------------------------------- §55.1 Draws on
PHASE_CTRL = set(RECORDS)
derived = defaultdict(set)
for b in ids:
    for d in deps[b]:
        if d in PHASE_CTRL or b in PHASE_CTRL:
            continue
        if wp[d] != wp[b]:
            derived[wp[b]].add(wp[d])
s = next(i for i, l in enumerate(lines) if l.startswith('### 55.1 Register'))
e = next(i for i, l in enumerate(lines) if l.startswith('### 55.2'))
listed = {}
for i in range(s, e):
    if re.match(r'^\| (WP-\d+) \|', lines[i]):
        cells = [c.strip() for c in lines[i].strip().strip('|').split('|')]
        listed[cells[0]] = set(re.findall(r'WP-\d+', cells[-1]))
mism = [(w, sorted(listed[w] - derived.get(w, set())), sorted(derived.get(w, set()) - listed[w]))
        for w in sorted(listed) if listed[w] != derived.get(w, set())]
print('\n§55.1 WPs', len(listed), '| draws-on mismatches (wp, listed-only, derived-only):')
for x in mism:
    print('  ', x, '-> derived:', ', '.join(sorted(derived.get(x[0], set()))) or '—')
if mism:
    fail('draws-on drift')
print('WPs without beads', sorted(set(listed) - set(wp.values())), '| bead WPs unknown',
      sorted(set(wp.values()) - set(listed)))
p9 = next(i for i, l in enumerate(lines) if l.startswith('# PART IX'))
cited = set(re.findall(r'BD-\d+', '\n'.join(lines[p9:e56])))
print('BD ids cited in Part IX but missing', sorted(cited - set(ids)))
# WP SCC
gw = {w: derived.get(w, set()) & set(listed) for w in listed}
idx, low, onst, stk, comps, c = {}, {}, set(), [], [], [0]
sys.setrecursionlimit(10000)


def sc(v):
    idx[v] = low[v] = c[0]; c[0] += 1; stk.append(v); onst.add(v)
    for w in gw[v]:
        if w not in idx:
            sc(w); low[v] = min(low[v], low[w])
        elif w in onst:
            low[v] = min(low[v], idx[w])
    if low[v] == idx[v]:
        comp = []
        while True:
            w = stk.pop(); onst.discard(w); comp.append(w)
            if w == v:
                break
        comps.append(comp)


for v in gw:
    if v not in idx:
        sc(v)
big = max(comps, key=len)
print('largest WP SCC', len(big), 'outside', sorted(set(gw) - set(big)))
print('\nALL OK' if ok_all else '\nFAILURES')
