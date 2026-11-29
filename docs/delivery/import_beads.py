#!/usr/bin/env python3
"""Import the plan's §56 bead tables into `br` (plan §56.7 rule 1), and verify the issue graph against the plan.

Usage:
  python3 -I docs/delivery/import_beads.py import PLAN [--workspace DIR]   # create issues in table order, then verify
  python3 -I docs/delivery/import_beads.py verify PLAN [--workspace DIR]   # compare the br graph with the plan
  python3 -I docs/delivery/import_beads.py lint PLAN [--workspace DIR]     # check bodies against the beads brief

DIR defaults to the repository root. It is the directory whose `.beads/` holds the issues and whose
`docs/delivery/` receives `bead_map.tsv` and `beads_graph.json`.

Rules (plan §56.0, §56.7):
- Every row of §56.2–§56.5 becomes one `br` issue. Its title starts with its BD id, `external_ref` is the BD id, and
  its slug is `bd-NNN`, so the br id reads `fc-bd-NNN-xyz`.
- Every Depends-on cell becomes the same `blocks` edges. The plan table is topological, so each dependency exists
  before its dependent is created.
- The import refuses to run if the §56.1 graph check (`planning/tools/check_beads_dag.py`) fails.
- It is resumable: `bead_map.tsv` records each created issue, and a rerun skips those already created.
- `verify` reads the flushed `.beads/issues.jsonl` (the tracked truth). It checks that the BD ids, titles and
  `blocks` edges equal the plan's, and that there are no cycles and no issue without a BD id. It then writes the
  exported graph to `beads_graph.json`.

The bodies created here are skeletons: the Done-when text verbatim plus the plan location. The beads-workflow
polishing rounds expand them from the cited sections (§56.7 rule 2) without changing ids or edges.
"""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / 'planning' / 'tools'))
from plan_beads_parse import load  # noqa: E402

PHASE = {'56.2': 'week1', '56.3': 'M0', '56.4': 'M1', '56.5': 'M2'}
PRIORITY = {'56.2': 1, '56.3': 1, '56.4': 2, '56.5': 3}
ENV = dict(os.environ, RUST_LOG='error')
WS = REPO


def br(*args, stdin=None, check=True):
    """Run br in the workspace. Output is captured whole, so a reader never closes a mutation's pipe early."""
    res = subprocess.run(['br', *args, '--lock-timeout', '60000'], cwd=WS, env=ENV, input=stdin,
                         capture_output=True, text=True)
    if check and res.returncode != 0:
        sys.exit(f'br {" ".join(args[:3])} failed ({res.returncode}): {res.stderr.strip()[:400]}')
    return res.stdout.strip()


def wp_register(lines):
    """WP id -> (group, scope) from the §55.1 register."""
    out = {}
    for line in lines:
        m = re.match(r'^\| (WP-\d{2}) \| ([^|]+) \| ([^|]+) \|', line)
        if m:
            out[m.group(1)] = (m.group(2).strip(), m.group(3).strip())
    return out


def refs(text):
    secs = sorted(set(re.findall(r'§\d+(?:\.\d+)*', text)), key=lambda s: [int(x) for x in s[1:].split('.')])
    ids = sorted(set(re.findall(r'\b(?:G|KILL|OPEN|INV|PD|GF|ADR|BET|UA|FD|CG\d|CGR|NL)-[A-Z0-9-]*\d+\b', text)))
    return secs, ids


def body(row, title_of, wps):
    group, scope = wps.get(row['wp'], ('?', '?'))
    secs, ids = refs(row['title'] + ' ' + row['done'])
    deps = '\n'.join(f'- {d} {title_of[d]}' for d in row['deps']) or '- none (a source of the graph)'
    return (
        f"# {row['id']} {row['title']}\n\n"
        f"**Plan source.** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` §{row['sec']} "
        f"({PHASE[row['sec']]}), table row at line {row['line']}. Work package {row['wp']} ({group}): {scope}.\n\n"
        f"**Depends on.**\n{deps}\n\n"
        f"**Done when (plan text, verbatim).** {row['done']}\n\n"
        f"**Cited sections:** {', '.join(secs) or 'none'}. **Cited IDs:** {', '.join(ids) or 'none'}.\n\n"
        "_Skeleton body. The beads-workflow elaboration and polishing rounds expand it from the cited sections "
        "(plan §56.7 rule 2), without changing this bead's id or edges._\n"
    )


def paths():
    d = WS / 'docs' / 'delivery'
    d.mkdir(parents=True, exist_ok=True)
    return d / 'bead_map.tsv', d / 'beads_graph.json'


def read_map(mp):
    out = {}
    if mp.exists():
        for line in mp.read_text().splitlines():
            if line and not line.startswith('#'):
                bd, brid = line.split('\t')
                out[bd] = brid
    return out


def jsonl_issues():
    """Every issue in the flushed .beads/issues.jsonl."""
    br('sync', '--flush-only')
    f = WS / '.beads' / 'issues.jsonl'
    return [json.loads(line) for line in f.read_text().splitlines() if line.strip()] if f.exists() else []


def do_import(plan):
    chk = subprocess.run([sys.executable, '-I', str(REPO / 'planning/tools/check_beads_dag.py'), plan],
                         capture_output=True, text=True)
    if chk.returncode != 0:
        sys.exit('refusing to import: the §56.1 graph check fails:\n' + chk.stdout[-2000:] + chk.stderr[-1000:])
    lines, rows, bad, _, _ = load(plan)
    if bad:
        sys.exit(f'refusing to import: malformed bead rows {bad[:5]}')
    if not (WS / '.beads').is_dir():
        br('init', '--prefix', 'fc')
    mp, _ = paths()
    wps = wp_register(lines)
    title_of = {r['id']: r['title'] for r in rows}
    mapping = read_map(mp)
    existing = {i.get('external_ref'): i['id'] for i in jsonl_issues() if i.get('external_ref')}
    for bd, brid in mapping.items():
        if existing.get(bd) != brid:
            sys.exit(f'bead_map.tsv says {bd} -> {brid}, but br has {existing.get(bd)}; reconcile before resuming')
    stray = sorted(set(existing) - set(mapping))
    if stray:
        sys.exit(f'br holds BD issues not in bead_map.tsv: {stray[:10]}; reconcile before resuming')
    if not mp.exists():
        mp.write_text('# BD id -> br id, written by docs/delivery/import_beads.py\n')
    for n, row in enumerate(rows, 1):
        if row['id'] in mapping:
            continue
        group = re.sub(r'[^a-z0-9_-]+', '-', wps.get(row['wp'], ('unknown',))[0].lower()).strip('-')
        args = ['create', f"{row['id']} {row['title']}", '--slug', row['id'].lower(), '-t', 'task',
                '-p', str(PRIORITY[row['sec']]), '--external-ref', row['id'], '--description-file', '-',
                '--acceptance-criteria', f"- [ ] {row['done']}",
                '-l', f"phase:{PHASE[row['sec']]},wp:{row['wp']},group:{group}", '--silent']
        if row['deps']:
            args += ['--deps', ','.join(f'blocks:{mapping[d]}' for d in row['deps'])]
        brid = br(*args, stdin=body(row, title_of, wps)).splitlines()[-1].strip()
        if not re.fullmatch(r'fc-bd-\d{3}-[0-9a-z]+', brid):
            sys.exit(f'unexpected br id {brid!r} for {row["id"]}')
        mapping[row['id']] = brid
        with mp.open('a') as fh:
            fh.write(f"{row['id']}\t{brid}\n")
        if n % 25 == 0:
            print(f'created {n}/{len(rows)}', flush=True)
    return do_verify(plan)


def do_verify(plan):
    _, rows, _, _, _ = load(plan)
    _, graph = paths()
    plan_ids = [r['id'] for r in rows]
    plan_edges = {(r['id'], d) for r in rows for d in r['deps']}
    issues = jsonl_issues()
    problems, bd_of = [], {}
    for i in issues:
        ref = i.get('external_ref') or ''
        if not re.fullmatch(r'BD-\d+', ref):
            problems.append(f"issue {i['id']} has no BD id (title {i.get('title', '')[:60]!r})")
            continue
        if not i.get('title', '').startswith(ref + ' '):
            problems.append(f"{i['id']}: title does not start with {ref}")
        bd_of[i['id']] = ref
    br_ids = sorted(bd_of.values())
    missing = sorted(set(plan_ids) - set(br_ids))
    extra = sorted(set(br_ids) - set(plan_ids))
    dup = sorted({b for b in br_ids if br_ids.count(b) > 1})
    br_edges = set()
    for i in issues:
        for dep in i.get('dependencies') or []:
            if dep.get('type') != 'blocks':
                continue
            src, dst = dep.get('issue_id', i['id']), dep.get('depends_on_id')
            if src in bd_of and dst in bd_of:
                br_edges.add((bd_of[src], bd_of[dst]))
            else:
                problems.append(f'blocks edge with an endpoint outside the BD set: {src} -> {dst}')
    if missing:
        problems.append(f'plan beads missing from br ({len(missing)}): {missing[:12]}')
    if extra:
        problems.append(f'br BD issues not in the plan ({len(extra)}): {extra[:12]}')
    if dup:
        problems.append(f'BD ids held by more than one issue: {dup[:12]}')
    if br_edges - plan_edges:
        problems.append(f'edges in br but not the plan: {sorted(br_edges - plan_edges)[:12]}')
    if plan_edges - br_edges:
        problems.append(f'edges in the plan but not br: {sorted(plan_edges - br_edges)[:12]}')
    cyc = br('dep', 'cycles', '--json', check=False)
    try:
        data = json.loads(cyc) if cyc else []
        cycles = data.get('cycles', []) if isinstance(data, dict) else data
    except json.JSONDecodeError:
        cycles = [cyc]
    if cycles:
        problems.append(f'br dep cycles reports: {str(cycles)[:300]}')
    rev = {v: k for k, v in bd_of.items()}
    graph.write_text(json.dumps({
        'plan_beads': len(plan_ids), 'plan_edges': len(plan_edges),
        'br_issues': len(issues), 'br_blocks_edges': len(br_edges),
        'beads': [{'bd': r['id'], 'br': rev.get(r['id']), 'phase': PHASE[r['sec']], 'wp': r['wp'],
                   'depends_on': r['deps']} for r in rows],
    }, indent=1, ensure_ascii=False) + '\n')
    print(f'plan: {len(plan_ids)} beads, {len(plan_edges)} edges; br: {len(issues)} issues, '
          f'{len(br_edges)} blocks edges between BD issues')
    if problems:
        print('VERIFY FAILED')
        for p in problems:
            print(' -', p)
        return 1
    print('VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id')
    return 0


REQUIRED = ['## Purpose and background', '## Scope', '## Inputs from dependencies', '## Design', '## Tests',
            '## Evidence required to close', '## Done when (plan text, verbatim)', '## Plan references']
KINDS = {'row', 'code', 'gate', 'journey', 'data', 'owner-ruling', 'ask', 'exit', 'probe', 'receipt', 'infra',
         'research'}


def norm(text):
    return re.sub(r'\s+', ' ', text).strip()


def do_lint(plan):
    """Check each BD issue's body against planning/beads/BEADS_BRIEF.md's template."""
    _, rows, _, _, _ = load(plan)
    done = {r['id']: r['done'] for r in rows}
    issues = {i.get('external_ref'): i for i in jsonl_issues() if i.get('external_ref')}
    report, skeletons = [], 0
    for r in rows:
        i = issues.get(r['id'])
        if i is None:
            report.append((r['id'], ['missing from br']))
            continue
        desc = i.get('description') or ''
        probs = []
        if '_Skeleton body.' in desc:
            skeletons += 1
            report.append((r['id'], ['skeleton body']))
            continue
        probs += [f'heading missing: {h}' for h in REQUIRED if h not in desc]
        if norm(done[r['id']]) not in norm(desc):
            probs.append('Done-when text not present verbatim')
        items = re.findall(r'^\s*- \[[ x]\] ', i.get('acceptance_criteria') or '', re.M)
        if len(items) < 2:
            probs.append(f'acceptance checklist has {len(items)} item(s)')
        kinds = [l.split(':', 1)[1] for l in i.get('labels') or [] if l.startswith('kind:')]
        if len(kinds) != 1 or kinds[0] not in KINDS:
            probs.append(f'kind label {kinds} (need exactly one of {sorted(KINDS)})')
        elif kinds[0] == 'code' and '### End-to-end journey check' not in desc:
            probs.append('code bead without an end-to-end journey check')
        elif kinds[0] == 'gate' and not (re.search(r'planted', desc, re.I) and re.search(r'honest', desc, re.I)):
            probs.append('gate bead without both a planted defect and an honest control')
        if probs:
            report.append((r['id'], probs))
    full = len(rows) - len(report)
    print(f'lint: {len(rows)} beads; {full} pass; {skeletons} still skeletons; '
          f'{len(report) - skeletons} with problems')
    for bid, probs in report:
        if probs != ['skeleton body']:
            print(f' - {bid}: ' + '; '.join(probs))
    return 0 if not report else 1


if __name__ == '__main__':
    argv = sys.argv[1:]
    if '--workspace' in argv:
        k = argv.index('--workspace')
        WS = Path(argv[k + 1]).resolve()
        del argv[k:k + 2]
    if len(argv) != 2 or argv[0] not in ('import', 'verify', 'lint'):
        sys.exit(__doc__)
    sys.exit({'import': do_import, 'verify': do_verify, 'lint': do_lint}[argv[0]](argv[1]))
