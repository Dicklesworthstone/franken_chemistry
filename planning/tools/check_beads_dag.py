"""Read-only §56 graph, phase-exit and branch-projection checks with in-memory negative controls.

Usage: python3 -I check_beads_dag.py PLAN
"""
import re, sys
from collections import defaultdict, deque, Counter
sys.dont_write_bytecode = True
sys.path.insert(0, str(__import__('pathlib').Path(__file__).resolve().parent))
from plan_beads_parse import load, ancestors, table_cells

if len(sys.argv) != 2:
    sys.exit('usage: python3 -I check_beads_dag.py PLAN')
lines, rows, badcols, s56, e56 = load(sys.argv[1])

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
if not rows or dup or dupdep or bad or badcols:
    fail('structure')
    sys.exit(1)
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
    sys.exit(1)
sources = [k for k in ids if not deps[k]]
sinks = [k for k in ids if not succ[k]]
print('sources', sources, '| sinks', sinks)
# §56.1 states the graph's sources, sink and totals as FACT; a bead that loses its Depends-on cell or an edge that
# silently disappears must fail here, not import as a new source (AGENTS.md: beads without edges are a conversion bug).
facts = ' '.join(lines[s56:e56])
m_src = re.search(r'There are (\w+) sources, (BD-\d+) \([^)]*\) and (BD-\d+) \([^)]*\), and one sink, (BD-\d+)', facts)
m_tot = re.search(r'finds (\d+) beads \(week 1: (\d+); M0: (\d+); M1: (\d+); M2 outline: (\d+)\) and (\d+) dependency edges', facts)
def fact_issues(srcs, snks, per, n_edges):
    out = []
    if not m_src or sorted(srcs) != sorted([m_src[2], m_src[3]]) or snks != [m_src[4]]:
        out.append('sources/sinks')
    if not m_tot or [int(x) for x in m_tot.groups()] != [len(ids), per['56.2'], per['56.3'], per['56.4'],
                                                          per['56.5'], n_edges]:
        out.append('totals')
    return out


per = Counter(sec[b] for b in ids)
fi = fact_issues(sources, sinks, per, nedges)
if 'sources/sinks' in fi:
    fail(f'sources/sinks differ from §56.1: computed {sources} / {sinks}')
if 'totals' in fi:
    fail(f'bead/edge totals differ from §56.1: computed {len(ids)} {dict(per)} {nedges}')
print('per section', dict(per))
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
    """Read a comma/conjunction-separated list of IDs and ascending ranges."""
    out = set()
    for part in re.split(r',\s*(?:and\s+)?|\s+and\s+', spec.strip()):
        if re.fullmatch(r'BD-\d+', part):
            out.add(part)
            continue
        match = re.fullmatch(r'BD-(\d{3})…BD-(\d{3})', part)
        if not match:
            fail(f'unparsed bead token in manifest: {part!r}')
            continue
        lo, hi = map(int, match.groups())
        if lo > hi:
            fail(f'reversed bead range in manifest: {part!r}')
        else:
            out.update(f'BD-{i:03d}' for i in range(lo, hi + 1))
    return out


def parse_edges(spec):
    edges = set()
    for part in spec.split(';'):
        match = re.fullmatch(r'\s*(BD-\d+) → (.*)', part)
        if match:
            targets = expand(match[2])
            if targets:
                edges.update((match[1], target) for target in targets)
                continue
        fail(f'could not parse manifest edges: {part!r}')
    return edges


m = re.search(r'Under the D-003 freeze branch, at its widest,\s+(.*?) '
              r'\(ADR-016\.3: kinetic MC waits for D-003\) and their downstream '
              r'closure \((.*?); computed by the §56\.1 graph check\)', txt)
d3_seeds = expand(m.group(1)) if m else set()
d3_listed = expand(m.group(2)) if m else set()
m = re.search(r'each edge from a live bead\s+into it released \((.*?)\); and the projected edges (.*?) added', txt)
rel_txt, add_txt = (m.group(1), m.group(2)) if m else ('', '')
d3_rel = parse_edges(rel_txt)
d3_add = parse_edges(add_txt)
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
             'On either worker projection BD-148, BD-161 and BD-169 are gated' in txt and
             'the released edges BD-177 → BD-169 and BD-178 → BD-148, BD-161' in txt)
print('worker manifest sentences found in §56.5:', wk_txt_ok)
if not wk_txt_ok:
    fail('worker manifest text not found')
B = lambda *xs: {f'BD-{x:03d}' for x in xs}
E = lambda a, *bs: {(f'BD-{a:03d}', f'BD-{b:03d}') for b in bs}
WK_COMMON_GATED = B(148, 161, 169)
WK_COMMON_REL = E(177, 169) | E(178, 148, 161)
done = {r['id']: r['done'] for r in rows}


def fallback_producers(label):
    match = re.search(rf'{label} D-003 producers: ([^.]+)\.', txt)
    if not match:
        fail(f'{label}: missing D-003 producer list')
        return {}
    producers = defaultdict(set)
    for form, producer in parse_edges(match[1]):
        producers[form].add(producer)
    if set(producers) != B(176, 177, 180):
        fail(f'{label}: incomplete D-003 producer list')
    return dict(producers)


declared_wk = {bead for bead, cell in done.items() if re.search(r'\*\*KILL-WK-03 form:?\*\*', cell)}


def worker_forms(recorder, ending, expected):
    match = re.search(r'; ([^;]+?) ' + ending, done[recorder])
    forms = expand(match[1]) if match else set()
    if not forms or forms != expected:
        fail(f'{recorder} worker manifest/form mismatch: listed-only={sorted(forms - expected)}, '
             f'bead-only={sorted(expected - forms)}')
    return forms


WK0 = dict(name='WK0', rec=B(16), seeds=B(78, 79) | WK_COMMON_GATED, released=E(81, 79) | WK_COMMON_REL,
           added=set(), forms=worker_forms('BD-016', r'run their KILL-WK-03 forms;', declared_wk))
WK1 = dict(name='WK1', rec=B(82), seeds=set(WK_COMMON_GATED), released=set(WK_COMMON_REL), added=set(),
           forms=worker_forms('BD-082', r'run their KILL-WK-03 or miss forms\)',
                              {bead for bead in declared_wk if 'BD-082' in ancestors(deps, bead)}))
D3 = dict(name='D3', rec={'BD-143'}, seeds=d3_seeds, released=d3_rel, added=d3_add,
          forms=B(176, 177, 178, 180, 187), producers=fallback_producers('Widest'))
if '**widest D-003 freeze form**' not in done.get('BD-187', ''):
    fail('BD-187 lacks its widest D-003 freeze form')
nr_match = re.search(r'(BD-\d+) records host availability\. The host-availability record changes the forms of (.*?)\.', txt)
nr_forms = expand(nr_match[2]) if nr_match else set()
declared_nr = {bead for bead, cell in done.items() if '**No-runner form**' in cell}
nr_rec = {nr_match[1]} if nr_match else set()
declared_nr_rec = {bead for bead in declared_nr
                   if f'{bead} writes the no-runner host-availability record' in done[bead]}
if not nr_forms or nr_forms != declared_nr:
    fail(f'no-runner manifest/form mismatch: listed-only={sorted(nr_forms - declared_nr)}, '
         f'bead-only={sorted(declared_nr - nr_forms)}')
if not nr_rec or nr_rec != declared_nr_rec:
    fail(f'no-runner recorder mismatch: manifest={sorted(nr_rec)}, declared={sorted(declared_nr_rec)}')


def build_path_issues(cells):
    missing = []
    if 'record the build-path disposition' not in cells.get('BD-003', ''):
        missing.append('BD-003')
    if "BD-003's build-path disposition" not in cells.get('BD-016', ''):
        missing.append('BD-016')
    return missing


bp_missing = build_path_issues(done)
if bp_missing:
    fail(f'build-path disposition clause missing in: {bp_missing}')
NR_HOST = dict(name='NRh', rec=nr_rec, seeds=set(), released=set(),
               added=set(), forms=nr_forms)
for br in (WK0, WK1, D3, NR_HOST):
    br['parts'] = [br]
    br['gated'] = closure(br['seeds'], br['released'])
for br in (WK0, WK1):
    extra = br['gated'] - br['seeds']
    print(f"{br['name']} closure beyond the listed gated set: {sorted(extra)}")
    if extra:
        fail(f"{br['name']} closure has beads the text does not list")


def combine(*branches):
    out = {key: set().union(*(branch[key] for branch in branches))
           for key in ('rec', 'seeds', 'released', 'added', 'forms')}
    out['name'] = '+'.join(branch['name'] for branch in branches)
    out['parts'] = [part for branch in branches for part in branch['parts']]
    out['gated'] = closure(out['seeds'], out['released'])
    return out


NORMAL = dict(name='normal', rec=set(), seeds=set(), released=set(), added=set(), forms=set(), parts=[], gated=set())
NR = combine(NR_HOST, WK1)
NR['name'] = 'NR'
NR_WK0 = combine(NR_HOST, WK0)
WORKER_BRANCHES = [WK0, WK1, NR, NR_WK0]
BRANCHES = [NORMAL, *WORKER_BRANCHES, D3, *(combine(D3, worker) for worker in WORKER_BRANCHES)]
BY_DESIGN_NOT_UNDER_143 = B(173, 174, 188, 189)  # §56.1 R3 FACT
M2 = [b for b in ids if sec[b] == '56.5' and b != 'BD-143']
QUALIFICATION_PREDECESSORS = {
    'BD-081': 'BD-606', 'BD-120': 'BD-606', 'BD-189': 'BD-606', 'BD-451': 'BD-505',
}


def project(br, dep=None):
    dep = dep or deps
    return {k: (v - {d for (a, d) in br['released'] if a == k}) | {d for (a, d) in br['added'] if a == k}
            for k, v in dep.items()}


def check(br, dep=None, quiet=False):
    dep = dep or deps
    g = project(br, dep)
    live = set(ids) - br['gated']
    edge_ids = {bead for edge in br['released'] | br['added'] for bead in edge}
    unknown = (edge_ids | br['seeds'] | br['gated'] | br['rec'] | br['forms']) - set(ids)
    ordinary_anc = {b: ancestors(dep, b) for b in live}
    projected_anc = {b: ancestors(g, b) for b in live}
    seen = kahn(g, live)
    late_ord, late_proj, bad_producers, missing_recorder = [], [], [], []
    for part in br['parts']:
        changed = {a for (a, d) in part['released'] | part['added']} | part['forms']
        for cb in sorted(changed & live):
            if not part['rec']:
                missing_recorder.append(cb)
            for r in part['rec']:
                if r != cb and r not in ordinary_anc[cb]:
                    late_ord.append((cb, r))
                if r not in live or (r != cb and r not in projected_anc[cb]):
                    late_proj.append((cb, r))
        for form in sorted(part['forms'] & live):
            producers = part.get('producers', {}).get(form, {form})
            available = (projected_anc[form] | {form}) & live
            if not producers or producers - available:
                bad_producers.append((form, sorted(producers - available)))
    to180 = projected_anc.get('BD-180', set()) | {'BD-180'}
    own = {x: projected_anc.get(x, set()) | {x} for x in EXIT.values()}
    issues = {
        'unknown-bead': sorted(unknown),
        'released-not-edge': sorted((a, d) for a, d in br['released'] if d not in dep.get(a, ())),
        'released-not-live-to-gated': sorted((a, d) for a, d in br['released']
                                             if a not in live or d not in br['gated']),
        'live->gated': sorted((b, d) for b in live for d in g[b] & br['gated']),
        'added-touching-gated': sorted((a, d) for a, d in br['added'] if {a, d} & br['gated']),
        'not-reaching-BD-180': sorted(live - to180),
        'not-reaching-own-exit': sorted(b for b in live if b not in own[own_exit(b)]),
        'missing-recorder': missing_recorder,
        'recorder-not-ancestor-ordinary': late_ord,
        'recorder-not-ancestor-projected': late_proj,
        'fallback-no-live-producer': bad_producers,
        'qualification-predecessor-not-ancestor': sorted(
            (bead, owner) for bead, owner in QUALIFICATION_PREDECESSORS.items()
            if bead in live and (owner not in live or owner not in projected_anc[bead])),
        'phase-record-lost': sorted((b, x) for b in live for x in RECORDS[:4]
                                    if x in live and x in ordinary_anc[b] - projected_anc[b]),
        'exits-gated': sorted(set(RECORDS) & br['gated']),
        'M2-ready-in-M1': sorted(b for b in M2 if b in live and b not in BY_DESIGN_NOT_UNDER_143
                                 and 'BD-143' not in projected_anc[b]),
        'cycle': len(live) - seen,
    }
    ok = not any(issues.values())
    if not quiet:
        print(f"{br['name']:8s} live={len(live)} gated={len(br['gated'])} released={len(br['released'])} "
              f"added={len(br['added'])} forms={len(br['forms'])} kahn={seen}/{len(live)} -> {'OK' if ok else 'FAIL'}")
        for predicate, detail in issues.items():
            if detail:
                print(f'   {predicate}={detail}')
    return ok, issues


def mutate(branch, **changes):
    mutated = dict(branch, **changes)
    mutated['parts'] = [mutated]
    return mutated

# ---------------------------------------------------------------- negative controls (each must fail)
controls = []


def control(label, br, *predicates, dep=None):
    ok, issues = check(br, dep=dep, quiet=True)
    result = not ok and all(issues[predicate] for predicate in predicates)
    controls.append(result)
    observed = {predicate: issues[predicate] for predicate in predicates}
    print(f'  {label}: {observed} -> {"refused" if result else "CONTROL FAILED"}')


print('\nR2 and R3 negative controls:')
control('D3 without its added edges', mutate(D3, added=set()), 'not-reaching-BD-180')
for worker in (WK0, WK1):
    cut = dict(deps, **{'BD-178': deps['BD-178'] - B(143)})
    control(f'D3+{worker["name"]} without BD-178 → BD-143', combine(D3, worker),
            'M2-ready-in-M1', 'recorder-not-ancestor-projected', 'phase-record-lost', dep=cut)
control('D3 without BD-180 → BD-500', mutate(D3, added=D3['added'] - E(180, 500)), 'not-reaching-BD-180')
# BD-400's routes to the exit on a worker branch (BD-169 gated). C-GRAPH's control cut BD-180 -> BD-400, then the
# only route. R4-agy_1-05 added BD-303 -> BD-400 (the exposure consumer), a second route, so cutting one edge no
# longer orphans BD-400. The control now cuts every edge into BD-400 from a bead live on the branch; on the pre-R4
# graph that is exactly BD-180 -> BD-400, the original control (R4 review, I-DEL).
for worker in (WK0, WK1):
    cut = {b: deps[b] - B(400) for b in succ['BD-400'] if b not in worker['gated']}
    control(f'{worker["name"]} without the live routes to BD-400', worker, 'not-reaching-BD-180',
            dep=dict(deps, **cut))
for x in ('BD-558', 'BD-562'):
    control(f'normal without {x} → BD-143', NORMAL, 'M2-ready-in-M1',
            dep=dict(deps, **{x: deps[x] - B(143)}))

# ---------------------------------------------------------------- scoped D-003 and ADR-063 shelving
m = re.search(r'the scoped manifest seeds (.*?) \(ADR-016\.3[^)]*\), gates its downstream closure \((.*?)\), '
              r'releases each edge from a live bead into it \((.*?)\) and adds (.*?) projected edges?\b', txt)
if m:
    d3s_seeds, d3s_listed, d3s_rel = expand(m.group(1)), expand(m.group(2)), parse_edges(m.group(3))
    d3s_add = set() if m.group(4).strip() == 'no' else parse_edges(m.group(4))
else:
    d3s_seeds, d3s_listed, d3s_rel, d3s_add = set(), set(), set(), set()
    fail('could not parse the scoped D-003 manifest from §56.5')
D3S = dict(name='D3s', rec={'BD-143'}, seeds=d3s_seeds, released=d3s_rel, added=d3s_add,
           forms=B(176, 177, 178, 180), producers=fallback_producers('Scoped'))
D3S['parts'] = [D3S]
D3S['gated'] = closure(D3S['seeds'], D3S['released'])
print('D3s seeds (text)', sorted(d3s_seeds), '| released', len(d3s_rel), sorted(d3s_rel), '| added', sorted(d3s_add))
d3s_closure = D3S['gated'] - D3S['seeds']
print('D3s computed downstream closure', sorted(d3s_closure), '| listed', sorted(d3s_listed))
SYNTH = B(148, 169, 400, 190, 353)  # G-VV-101: PCM crystallization and coating transport (R3X review, AR19)


def scoped_issues(branch, listed):
    return {
        'missing-seed': not branch['seeds'],
        'closure-drift': sorted((branch['gated'] - branch['seeds']) ^ listed),
        'seed-outside-widest': sorted(branch['seeds'] - D3['seeds']),
        'G-VV-101': sorted(SYNTH & branch['gated']),
    }


for name, detail in scoped_issues(D3S, d3s_listed).items():
    if detail:
        fail(f'scoped D-003 {name}: {detail}')


m = re.search(r'whose bead lies on an exit path \(today (.*?)\)', txt)
SHELVABLE = sorted(expand(m.group(1))) if m else []
print('ADR-063 module beads on an exit path (§56.7 item 5):', SHELVABLE)
if not SHELVABLE:
    fail('could not parse the ADR-063 module beads from §56.7 item 5')
SHELVED_INPUT = re.compile(r'\*\*shelved-input form\*\*\s*\((BD-\d+(?: or BD-\d+)*) shelved[;)]')
SHELVING_RECORD = re.compile(r"\b(BD-\d+)'s §54\.9 shelving record\b")


def shelving(mod, cells, records=RECORDS):
    """Resolve the input-form header and the distinct acceptance clause of each record edge."""
    rec_edges = succ[mod] & set(records)
    sci = succ[mod] - rec_edges
    with_form = {b for b in sci if any(mod in clause.split(' or ') for clause in SHELVED_INPUT.findall(cells[b]))}
    missing_records = sorted(b for b in rec_edges if mod not in SHELVING_RECORD.findall(cells[b]))
    br = dict(name='S' + mod[3:], rec={mod}, seeds=set(sci) - with_form, released=set(), added=set(),
              forms={mod} | with_form)
    br['parts'] = [br]
    br['gated'] = closure(br['seeds'], br['released'])
    return br, sorted(rec_edges), sorted(sci), missing_records


SH = {}
for mod in SHELVABLE:
    if '**Shelved form**' not in done.get(mod, ''):
        fail(f'{mod} has no shelved form in its Done when')
    br, rec_edges, sci, missing_records = shelving(mod, done)
    SH[mod] = br
    print(f'  {mod}: record edges from {rec_edges}; science edges from {sci}; '
          f'without a shelved-input form: {sorted(br["seeds"])}')
    if br['seeds']:
        fail(f'{mod}: a science dependent has no shelved-input form, so a shelving would gate it')
    if missing_records:
        fail(f'{mod}: record edge from {missing_records} whose Done when does not accept its shelving record')

cases = [*BRANCHES, D3S, *(combine(D3S, worker) for worker in WORKER_BRANCHES)]
if SH:
    all_shelved = combine(*SH.values())
    all_shelved['name'] = 'Sall'
    unshelved = [br for br in cases if br is not NORMAL]
    for shelf in [*SH.values(), all_shelved]:
        cases += [shelf, *(combine(shelf, br) for br in unshelved)]

print('\nBranch projections:')
passing = 0
for br in cases:
    ok, _ = check(br)
    passing += ok
    if not ok:
        fail('branch ' + br['name'])
print(f'Projections: {passing} of {len(cases)} OK')

print('\nR4 negative controls:')
wrong_list = scoped_issues(D3S, d3s_listed - B(155))
result = wrong_list['closure-drift'] == ['BD-155']
print(f'  D3s without BD-155 in its listed closure: {wrong_list["closure-drift"]} -> '
      f'{"refused" if result else "CONTROL FAILED"}')
controls.append(result)
short_release = D3S['released'] - E(180, 155)
control('D3s without releasing BD-180 → BD-155',
        mutate(D3S, released=short_release, gated=closure(D3S['seeds'], short_release)), 'exits-gated')
for mod in SHELVABLE:
    _, record_edges, science_edges, _ = shelving(mod, done)
    for consumer in science_edges:
        # Remove the module only from the form header, leaving all ordinary text in place.
        pattern = rf'(\*\*shelved-input form\*\*\s*\([^;)]*?)\b{mod}\b'
        cell, count = re.subn(pattern, r'\1', done[consumer])
        br, _, _, _ = shelving(mod, dict(done, **{consumer: cell}))
        controls.append(count > 0 and consumer in br['seeds'])
        control(f'{mod} shelved with its ID removed from {consumer}\'s input form', br, 'exits-gated')
    if record_edges:
        as_science, _, _, _ = shelving(mod, done, records=())
        for br in [as_science, *(combine(as_science, worker) for worker in (WK0, WK1))]:
            control(f'{br["name"]} with record edges read as science edges', br, 'exits-gated')

print('\nR5 negative controls:')
control('WK1 releases a non-edge', mutate(WK1, released=WK1['released'] | E(162, 161)), 'released-not-edge')
control('WK1 releases a live-to-live edge', mutate(WK1, released=WK1['released'] | E(162, 143)),
        'released-not-live-to-gated')
control('WK1 leaves BD-177 dependent on gated BD-169',
        mutate(WK1, released=WK1['released'] - E(177, 169)), 'live->gated')
control('D3 adds an edge to gated BD-155', mutate(D3, added=D3['added'] | E(180, 155)), 'added-touching-gated')
control('D3 adds an edge to an unknown bead', mutate(D3, added=D3['added'] | {('BD-180', 'BD-99999')}),
        'unknown-bead')
control('D3 adds a cyclic edge', mutate(D3, added=D3['added'] | E(75, 142)), 'cycle')
control('D3 names gated BD-169 as a fallback producer',
        mutate(D3, producers=dict(D3['producers'], **{'BD-177': B(169)})), 'fallback-no-live-producer')
control('D3 omits every producer for a fallback',
        mutate(D3, producers=dict(D3['producers'], **{'BD-177': set()})), 'fallback-no-live-producer')
control('no-runner host forms use the later BD-082 recorder', combine(mutate(NR_HOST, rec=B(82)), WK1),
        'recorder-not-ancestor-ordinary', 'recorder-not-ancestor-projected')
control('no-runner host forms omit their recorder', combine(mutate(NR_HOST, rec=set()), WK1), 'missing-recorder')
control('BD-110 reaches BD-180 but cannot reach its own exit', NORMAL, 'not-reaching-own-exit',
        dep=dict(deps, **{'BD-142': deps['BD-142'] - B(110), 'BD-180': deps['BD-180'] | B(110)}))
for mod in SHELVABLE:
    _, record_edges, _, _ = shelving(mod, done)
    for record in record_edges:
        cell = done[record].replace(f"{mod}'s §54.9 shelving record", 'the §54.9 shelving record')
        _, _, _, missing = shelving(mod, dict(done, **{record: cell}))
        result = missing == [record]
        print(f'  {mod} removed from {record}\'s shelving-record clause -> '
              f'{"refused" if result else "CONTROL FAILED"}')
        controls.append(result)
print('\nR7 negative controls:')
for bead, phrase in (('BD-003', 'record the build-path disposition'), ('BD-016', "BD-003's build-path disposition")):
    mut_missing = build_path_issues(dict(done, **{bead: done[bead].replace(phrase, '')}))
    result = bead in mut_missing
    print(f'  {bead} build-path disposition clause removed: {mut_missing} -> '
          f'{"refused" if result else "CONTROL FAILED"}')
    controls.append(result)
for label, args, expected in (
    ('a Depends-on cell emptied (a new source, one edge fewer)',
     (sources + ['BD-675'], sinks, per, nedges - 1), {'sources/sinks', 'totals'}),
    ('a dropped edge', (sources, sinks, per, nedges - 1), {'totals'}),
):
    got = fact_issues(*args)
    result = expected <= set(got)
    print(f'  {label}: {got} -> {"refused" if result else "CONTROL FAILED"}')
    controls.append(result)
if not all(controls):
    fail('a negative control did not exercise its required predicate')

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
wp_header = ['WP', 'Group', 'Package and scope', 'Owner crate(s) or artefacts', 'Phases', 'Entry', 'Exit gates',
             'Draws on (from §56 edges; not an order)']
for i in range(s, e):
    line = lines[i]
    if not (line.lstrip().startswith('|') or re.match(r'^\s*WP-\S+\s*\|', line)):
        continue
    cells = table_cells(line, 8)
    if cells == wp_header or (cells and all(re.fullmatch(r':?-{3,}:?', cell) for cell in cells)):
        continue
    if not cells or not re.fullmatch(r'WP-\d+', cells[0]):
        fail(f'malformed work-package row at line {i + 1}')
        continue
    package, draws_on = cells[0], cells[-1]
    if package in listed:
        fail(f'duplicate work-package row: {package}')
    if not re.fullmatch(r'—|WP-\d+(?:,\s*WP-\d+)*', draws_on):
        fail(f'malformed Draws on cell for {package}: {draws_on!r}')
    listed[package] = set(re.findall(r'WP-\d+', draws_on))
mism = [(w, sorted(listed[w] - derived.get(w, set())), sorted(derived.get(w, set()) - listed[w]))
        for w in sorted(listed) if listed[w] != derived.get(w, set())]
print('\n§55.1 WPs', len(listed), '| draws-on mismatches (wp, listed-only, derived-only):')
for x in mism:
    print('  ', x, '-> derived:', ', '.join(sorted(derived.get(x[0], set()))) or '—')
if mism:
    fail('draws-on drift')
unknown_wp = sorted(set(wp.values()) - set(listed))
empty_wp = sorted(set(listed) - set(wp.values()))
print('WPs without beads', empty_wp, '| bead WPs unknown', unknown_wp)
if empty_wp:
    fail('empty work package')
if unknown_wp:
    fail('unknown work package')
p9 = next(i for i, l in enumerate(lines) if l.startswith('# PART IX'))
cited = set(re.findall(r'BD-\d+', '\n'.join(lines[p9:e56])))
print('BD ids cited in Part IX but missing', sorted(cited - set(ids)))
if cited - set(ids):
    fail('unknown bead cited in Part IX')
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
big = max(comps, key=len, default=[])
print('largest WP SCC', len(big), 'outside', sorted(set(gw) - set(big)))
print('\nALL OK' if ok_all else '\nFAILURES')
sys.exit(0 if ok_all else 1)
