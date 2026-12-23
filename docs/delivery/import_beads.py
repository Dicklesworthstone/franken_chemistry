#!/usr/bin/env python3
"""Import the plan's §56 bead tables into `br` (plan §56.7 rule 1), and verify the issue graph against the plan.

Usage:
  python3 -I docs/delivery/import_beads.py import PLAN [--workspace DIR]   # create issues in table order, then verify
  python3 -I docs/delivery/import_beads.py verify PLAN [--jsonl FILE] [--no-write] [--workspace DIR]
                                         # compare the br graph (or an immutable JSONL snapshot) with the plan
  python3 -I docs/delivery/import_beads.py lint PLAN [--jsonl FILE] [--no-write] [--decomposed] [--workspace DIR]
                                         # check bodies against the beads brief and DECOMPOSE_BRIEF.md
  python3 -I docs/delivery/import_beads.py epics PLAN [--workspace DIR]    # §55.1 work-package epics; plan beads
                                                                         # become features under them
  python3 -I docs/delivery/import_beads.py forward PLAN [--workspace DIR]  # §56.6 forward epics (M3 and later)
  python3 -I docs/delivery/import_beads.py contain PLAN [BD-NNN ...] [--check] [--workspace DIR]
                                         # decomposed plan beads become thin containers (old body archived);
                                         # --check only reports the drop-nothing check, and writes nothing
  python3 -I docs/delivery/import_beads.py nest PLAN [--workspace DIR]
                                         # decomposed beads become epics; parent -> own-child edges removed

Snapshot read-only commands (identify the exact plan and JSONL inputs by BLAKE3 digest, never launch `br`,
and never write `.beads/`, `bead_map.tsv`, `beads_graph.json`, or `hierarchy_map.tsv`):
  python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --jsonl FILE --no-write
  python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --jsonl FILE --no-write --decomposed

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
sys.path.insert(0, str(Path(__file__).resolve().parent / 'records'))
from plan_beads_parse import load  # noqa: E402
from verify_index import _b3_pure_hex  # noqa: E402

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


class SnapshotError(ValueError):
    """Raised when a selected JSONL or plan file is missing, unreadable, ambiguous, or malformed."""


def file_b3(path):
    """Immutable BLAKE3 digest (`b3:<64-lower-hex>`) of a file's raw bytes.

    Uses `b3sum --num-threads 1` for fast native hashing of multi-megabyte plans/JSONL snapshots,
    falling back to pure-Python BLAKE3 only if `b3sum` is unavailable on PATH.
    """
    p = Path(path)
    if not p.exists() or not p.is_file():
        raise SnapshotError(f'input file does not exist or is not a regular file: {p}')
    try:
        res = subprocess.run(
            ['b3sum', '--num-threads', '1', '--no-names', str(p)],
            capture_output=True,
            text=True,
            timeout=60,
            check=False,
        )
        if res.returncode == 0:
            digest = res.stdout.strip().split()[0]
            if re.fullmatch(r'[0-9a-f]{64}', digest):
                return 'b3:' + digest
    except (OSError, subprocess.SubprocessError):
        pass
    try:
        raw = p.read_bytes()
    except OSError as exc:
        raise SnapshotError(f'cannot read input file {p}: {exc}') from exc
    return 'b3:' + _b3_pure_hex(raw)


def _no_dup_object_pairs_hook(pairs):
    out = {}
    for k, v in pairs:
        if k in out:
            raise SnapshotError(f'duplicate JSON key {k!r}')
        out[k] = v
    return out


def load_jsonl_snapshot(path):
    """Strictly parse a JSONL tracker snapshot without calling `br` or hiding duplicate IDs.

    Returns `(records, source_b3, pre_problems)` where `pre_problems` captures duplicate internal IDs
    and duplicate non-empty `external_ref`s before any dictionary conversion can overwrite a row.
    """
    p = Path(path)
    if not p.exists() or not p.is_file():
        raise SnapshotError(f'JSONL input does not exist or is not a regular file: {p}')
    source_b3 = file_b3(p)
    try:
        raw = p.read_bytes()
    except OSError as exc:
        raise SnapshotError(f'cannot read JSONL input {p}: {exc}') from exc
    try:
        text = raw.decode('utf-8')
    except UnicodeDecodeError as exc:
        raise SnapshotError(f'JSONL input {p} is not valid UTF-8: {exc}') from exc
    records = []
    pre_problems = []
    seen_ids = {}
    seen_refs = {}
    for lineno, line in enumerate(text.splitlines(), 1):
        if not line.strip():
            continue
        try:
            obj = json.loads(line, object_pairs_hook=_no_dup_object_pairs_hook)
        except (json.JSONDecodeError, SnapshotError) as exc:
            raise SnapshotError(f'{p}:{lineno}: malformed JSONL record: {exc}') from exc
        if not isinstance(obj, dict):
            raise SnapshotError(f'{p}:{lineno}: expected JSON object, got {type(obj).__name__}')
        iid = obj.get('id')
        if not isinstance(iid, str) or not iid.strip():
            raise SnapshotError(f'{p}:{lineno}: missing or non-string internal issue id')
        if iid in seen_ids:
            pre_problems.append(f'duplicate internal issue id {iid!r} (first line {seen_ids[iid]}, repeated line {lineno})')
        else:
            seen_ids[iid] = lineno
        ref = obj.get('external_ref')
        if ref is not None and not isinstance(ref, str):
            raise SnapshotError(f'{p}:{lineno}: non-string external_ref on issue {iid!r}')
        ref = (ref or '').strip()
        if ref:
            seen_refs.setdefault(ref, []).append(iid)
        records.append(obj)
    for ref, iids in sorted(seen_refs.items()):
        if len(iids) > 1:
            pre_problems.append(f'duplicate external_ref {ref} across issues {sorted(iids)}')
    return records, source_b3, sorted(pre_problems)


def read_issues_source(jsonl_path=None, no_write=False):
    """Load issues from an explicit snapshot or the workspace tracker.

    Never launches `br` when `jsonl_path` is provided or `no_write` is True.
    """
    if jsonl_path is not None:
        src = Path(jsonl_path)
        records, src_b3, pre_probs = load_jsonl_snapshot(src)
        return records, src, src_b3, pre_probs
    f = WS / '.beads' / 'issues.jsonl'
    if not no_write:
        br('sync', '--flush-only')
    records, src_b3, pre_probs = load_jsonl_snapshot(f)
    return records, f, src_b3, pre_probs


def jsonl_issues():
    """Every issue in the flushed .beads/issues.jsonl."""
    br('sync', '--flush-only')
    f = WS / '.beads' / 'issues.jsonl'
    if not f.exists():
        return []
    records, _, _ = load_jsonl_snapshot(f)
    return records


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


TRACK_B_LABELS = frozenset({'track:research', 'track:rigor', 'kind:external-lab', 'route-decision', 'thermal-route-research'})
TRACK_A_TITLE_PREFIX = re.compile(r'^(?:BD-\d{3}(?:\.\d{2})?|WP-\d{2}|FW-\d{2}(?:\.\d{2})?)\s+(?!\|)')


def kind_of(ref):
    """Issue kinds (planning/beads/DECOMPOSE_BRIEF.md): plan bead, its child task, work-package epic, forward epic."""
    for kind, pat in (('plan', r'BD-\d{3}'), ('child', r'BD-\d{3}\.\d{2}'), ('wp', r'WP-\d{2}'),
                      ('fw', r'FW-\d{2}'), ('fwchild', r'FW-\d{2}\.\d{2}')):
        if re.fullmatch(pat, ref):
            return kind
    return None


def is_valid_track_b(issue):
    """Two-Track hygiene (BD-074.07): recognize documented Track-B research/bug issues with null external_ref.

    Malformed non-empty external_refs or open unlabelled orphans pretending to be Track-A IDs still fail closed.
    """
    if issue.get('external_ref'):
        return False
    if issue.get('status') == 'closed':
        return True
    if issue.get('issue_type') == 'bug':
        return True
    labels = set(issue.get('labels') or ())
    if labels & TRACK_B_LABELS:
        return True
    title = issue.get('title') or ''
    if issue.get('id', '').startswith('fc-bd-001-') and not TRACK_A_TITLE_PREFIX.match(title):
        return True
    return False


def find_graph_cycles(edges):
    """Deterministic DFS cycle detector across blocks + parent-child edges (catches cycles even offline)."""
    state = {}  # 0=unvisited, 1=visiting, 2=done
    cycles = []

    def dfs(node, stack):
        state[node] = 1
        stack.append(node)
        for nxt in sorted(edges.get(node, ())):
            st = state.get(nxt, 0)
            if st == 1:
                idx = stack.index(nxt)
                cycles.append(stack[idx:] + [nxt])
            elif st == 0:
                dfs(nxt, stack)
        stack.pop()
        state[node] = 2

    for n in sorted(edges):
        if state.get(n, 0) == 0:
            dfs(n, [])
    return cycles


def plan_ancestors(rows):
    deps = {r['id']: set(r['deps']) for r in rows}
    anc = {}

    def walk(b):
        if b not in anc:
            anc[b] = set()
            for d in deps.get(b, ()):
                anc[b] |= {d} | walk(d)
        return anc[b]
    for b in deps:
        walk(b)
    return anc


def hierarchy_checks(rows, issues, problems):
    """Rules for Track-A issues beyond the plan beads (DECOMPOSE_BRIEF.md) plus Two-Track hygiene (BD-074.07)."""
    by_id = {i['id']: i for i in issues}
    ref_of = {i['id']: i.get('external_ref') or '' for i in issues}
    by_ref = {v: k for k, v in ref_of.items() if v}
    kind = {}
    for i in issues:
        iid, ref = i['id'], i.get('external_ref') or ''
        k = kind_of(ref)
        if k is None and is_valid_track_b(i):
            k = 'track_b'
        kind[iid] = k
    wp_of = {r['id']: r['wp'] for r in rows}
    anc = plan_ancestors(rows)
    owner = {}  # issue -> the plan bead (or forward epic) it belongs to

    for iid, ref in ref_of.items():
        owner[iid] = ref.split('.')[0] if kind[iid] in ('plan', 'child', 'fw', 'fwchild') else None
    blocks, parents, all_edges = {}, {}, {}
    for i in issues:
        for dep in i.get('dependencies') or []:
            src, dst, t = dep.get('issue_id', i['id']), dep.get('depends_on_id'), dep.get('type')
            if dst not in by_id:
                problems.append(f'{ref_of.get(src) or src}: dangling {t} dependency target {dst}')
                continue
            if t == 'blocks':
                blocks.setdefault(src, set()).add(dst)
                all_edges.setdefault(src, set()).add(dst)
            elif t == 'parent-child':
                parents.setdefault(src, set()).add(dst)
                all_edges.setdefault(src, set()).add(dst)
    counts = {}
    for iid, k in kind.items():
        counts[k] = counts.get(k, 0) + 1
    print('issues by kind: ' + ', '.join(f'{k} {n}' for k, n in sorted(counts.items(), key=str)))
    tb_statuses = {}
    for i in issues:
        if kind[i['id']] == 'track_b':
            st = i.get('status') or 'unknown'
            tb_statuses[st] = tb_statuses.get(st, 0) + 1
    if tb_statuses:
        print('track_b summary: ' + ', '.join(f'{k} {n}' for k, n in sorted(tb_statuses.items())))
    have_wp = counts.get('wp', 0) > 0
    for iid, k in kind.items():
        ref = ref_of[iid]
        par = parents.get(iid, set())
        if k in ('child', 'fwchild'):
            want = by_ref.get(owner[iid])
            if par != {want}:
                problems.append(f'{ref}: parent-child must point to exactly {owner[iid]} ({want}), has {sorted(par)}')
            if want and iid in blocks.get(want, set()):
                problems.append(f'{ref}: its parent {owner[iid]} must not depend on its own child (br blocks a child '
                                f'whose parent is blocked, so the subtree would never be ready): br dep remove '
                                f'{want} {iid}')
        elif k == 'plan' and have_wp:
            want = by_ref.get(wp_of.get(ref, ''))
            if par != {want}:
                problems.append(f'{ref}: parent-child must point to its work-package epic {wp_of.get(ref)}, '
                                f'has {sorted(par)}')
        elif k == 'track_b':
            for p_id in sorted(par):
                pk = kind.get(p_id)
                if pk == 'track_b':
                    continue
                if pk == 'fw' and by_id[iid].get('status') == 'closed':
                    continue
                problems.append(f'{iid}: Track-B issue parent-child cannot point to {pk} ({ref_of.get(p_id) or p_id})')
        elif par:
            problems.append(f'{ref or iid}: a {k} issue has no parent, has {sorted(par)}')
    for src, dsts in blocks.items():
        ks, ps = kind.get(src), owner.get(src)
        for dst in dsts:
            kd, pd = kind.get(dst), owner.get(dst)
            if ks == 'plan' and kd == 'plan':
                continue  # compared with the plan's edges exactly
            if ks == 'track_b' and kd == 'track_b':
                continue
            if ks in ('plan', 'child') and kd == 'track_b':
                problems.append(f'illegal BD -> Track-B blocks edge: {ref_of[src]} -> {dst}')
                continue
            if ks == 'track_b' and kd in ('plan', 'child', 'fw', 'fwchild'):
                continue  # Track-B research/bug issues may be blocked by Track-A prerequisites
            if 'wp' in (ks, kd):
                problems.append(f'blocks edge touching an epic: {ref_of.get(src) or src} -> {ref_of.get(dst) or dst}')
            elif ks in ('fw', 'fwchild'):
                if ks == 'fw' and kd == 'fwchild' and pd == ps:
                    continue  # reported above: a parent must not depend on its own child
                if kd == 'track_b':
                    if by_id[src].get('status') == 'closed' and by_id[dst].get('status') == 'closed':
                        continue  # historical closed FW-60.02 / FW-61.07 closed Track-B sub-issues (BD-074.07)
                    problems.append(f'active forward issue {ref_of[src]} cannot depend on Track-B issue {dst}')
                elif kd is None:
                    problems.append(f'{ref_of[src]} depends on an unknown issue {dst}')
            elif kd in ('fw', 'fwchild'):
                problems.append(f'plan work depends on forward work: {ref_of[src]} -> {ref_of[dst]}')
            elif ks == 'child' and kd == 'plan' and pd == ps:
                problems.append(f'{ref_of[src]} depends on its own parent (a cycle with parent -> child)')
            elif ks == 'plan' and kd == 'child' and pd == ps:
                continue  # reported above: a parent must not depend on its own child
            elif pd == ps or pd in anc.get(ps, set()):
                continue  # sibling, or a bead (or its child) in the owner's plan ancestry
            else:
                problems.append(f'{ref_of[src] or src} -> {ref_of.get(dst) or dst}: {pd} is not in the plan ancestry of {ps}')
    for cyc in find_graph_cycles(all_edges)[:8]:
        problems.append(f'dependency cycle detected: {" -> ".join(ref_of.get(x) or x for x in cyc)}')
    # A child never becomes ready before its parent's dependencies close: br blocks a child whose parent is blocked
    # (containment), so no edge is needed for that. A container must be an epic, because br ready never offers an epic
    # while a child is open, while it does offer a feature or task that has open children.
    type_of = {i['id']: i.get('issue_type') for i in issues}
    desc_of = {i['id']: i.get('description') or '' for i in issues}  # finished decompositions only
    has_kids = {by_ref.get(owner[x]) for x, k in kind.items() if k in ('child', 'fwchild')}
    for iid, k in kind.items():
        if (k in ('plan', 'fw') and iid in has_kids and type_of.get(iid) != 'epic'
                and decomposition_section(desc_of.get(iid, '')) is not None):
            problems.append(f'{ref_of[iid]} has children, so it must be an epic, is {type_of.get(iid)} '
                            f'(import_beads.py nest)')
        elif k == 'plan' and iid not in has_kids and type_of.get(iid) == 'epic':
            problems.append(f'{ref_of[iid]} is an epic with no children; an undecomposed or Atomic bead is a feature')
    return {k: v for k, v in ref_of.items() if kind[k] not in ('plan', 'track_b', None)}, blocks


def do_verify(plan, jsonl_path=None, write_outputs=True, no_write=False):
    plan_b3 = file_b3(plan)
    _, rows, _, _, _ = load(plan)
    read_only = (jsonl_path is not None) or no_write
    if read_only:
        write_outputs = False
    issues, src_path, src_b3, pre_problems = read_issues_source(jsonl_path=jsonl_path, no_write=read_only)
    plan_ids = [r['id'] for r in rows]
    plan_edges = {(r['id'], d) for r in rows for d in r['deps']}
    problems, bd_of = list(pre_problems), {}
    for i in issues:
        ref = i.get('external_ref') or ''
        k = kind_of(ref)
        if k is None:
            if is_valid_track_b(i):
                continue
            problems.append(f"issue {i['id']} has no valid BD, WP, FW or Track-B id (external_ref={ref!r}, title {i.get('title', '')[:60]!r})")
            continue
        if not i.get('title', '').startswith(ref + ' '):
            problems.append(f"{i['id']}: title does not start with {ref}")
        if k == 'plan':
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
    extra_issues, blocks = hierarchy_checks(rows, issues, problems)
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
    if not read_only:
        cyc = br('dep', 'cycles', '--json', check=False)
        try:
            data = json.loads(cyc) if cyc else []
            cycles = data.get('cycles', []) if isinstance(data, dict) else data
        except json.JSONDecodeError:
            cycles = [cyc]
        if cycles:
            problems.append(f'br dep cycles reports: {str(cycles)[:300]}')
    rev = {v: k for k, v in bd_of.items()}
    ref_of = {i['id']: i.get('external_ref') for i in issues}
    if write_outputs:
        _, graph = paths()
        graph.write_text(json.dumps({
            'plan_beads': len(plan_ids), 'plan_edges': len(plan_edges),
            'br_issues': len(issues), 'br_blocks_edges': len(br_edges),
            'beads': [{'bd': r['id'], 'br': rev.get(r['id']), 'phase': PHASE[r['sec']], 'wp': r['wp'],
                       'depends_on': r['deps']} for r in rows],
            'other_issues': [{'ref': ref, 'br': iid, 'depends_on': sorted(ref_of.get(d) or d for d in blocks.get(iid, ()))}
                             for iid, ref in sorted(extra_issues.items(), key=lambda kv: kv[1])],
        }, indent=1, ensure_ascii=False) + '\n')
        hm = WS / 'docs' / 'delivery' / 'hierarchy_map.tsv'
        hm.write_text('# WP/FW epic or child ref -> br id, written by import_beads.py verify\n' +
                      ''.join(f'{ref}\t{iid}\n' for iid, ref in sorted(extra_issues.items(), key=lambda kv: kv[1])))
    print(f'source: {src_path} ({src_b3}, {len(issues)} records); plan: {plan} ({plan_b3}, {len(plan_ids)} beads)')
    print(f'plan: {len(plan_ids)} beads, {len(plan_edges)} edges; br: {len(issues)} issues, '
          f'{len(br_edges)} blocks edges between BD issues')
    problems = sorted(set(problems))
    if problems:
        print('VERIFY FAILED')
        for p in problems:
            print(' -', p)
        return 1
    print('VERIFY OK: br equals the plan (258 beads, 694 blocks edges); no cycles; no dangling deps; '
          'Track-A hierarchy strict and Track-B issues classified under Two-Track hygiene (BD-074.07)')
    return 0


REQUIRED = ['## Purpose and background', '## Scope', '## Inputs from dependencies', '## Design', '## Tests',
            '## Evidence required to close', '## Done when (plan text, verbatim)', '## Plan references']
KINDS = {'row', 'code', 'gate', 'journey', 'data', 'owner-ruling', 'ask', 'exit', 'probe', 'receipt', 'infra',
         'research'}


def norm(text):
    return re.sub(r'\s+', ' ', text).strip()


CHILD_REQUIRED = ['## Parent and clause delivered', '## Inputs', '## Design and steps', '## Tests',
                  '### End-to-end and logging', '## Done when', '## Evidence required to close', '## Plan references']
CHILD_KINDS = KINDS | {'test', 'schema', 'cli', 'doc', 'record'}


def decomposition_section(desc):
    m = re.search(r'^## Decomposition\b(.*?)(?=^## |\Z)', desc, re.M | re.S)
    return m.group(1) if m else None


def lint_hierarchy(rows, issues_by_ref, decomposed):
    """Children, the parent's Decomposition table, and epics (planning/beads/DECOMPOSE_BRIEF.md).

    `issues_by_ref` maps each non-empty `external_ref` to the list of all records carrying that ref
    (preserving duplicates so a valid duplicate can never mask a malformed record).
    Returns `(report, stats)` with strictly separated plan and forward denominators.
    """
    report = []
    plan_ids = [r['id'] for r in rows]
    plan_set = set(plan_ids)
    fw_ids = sorted(r for r in issues_by_ref if kind_of(r) == 'fw')
    kids = {}
    for ref in sorted(issues_by_ref):
        if kind_of(ref) in ('child', 'fwchild'):
            kids.setdefault(ref.split('.')[0], []).append(ref)

    id2ref = {}
    deps_of = {}
    for ref, recs in sorted(issues_by_ref.items()):
        for rec in recs:
            id2ref[rec['id']] = ref
    for ref, recs in sorted(issues_by_ref.items()):
        dep_refs = set()
        for rec in recs:
            for d in rec.get('dependencies') or []:
                if d.get('type') == 'blocks':
                    dep_refs.add(id2ref.get(d.get('depends_on_id')))
        deps_of[ref] = dep_refs

    plan_decomposed = 0
    fw_decomposed = 0
    for p in plan_ids + fw_ids:
        recs = issues_by_ref.get(p)
        if not recs:
            continue
        is_plan = p in plan_set
        mine = sorted(kids.get(p, []))
        probs = []
        any_dec = False
        for i in sorted(recs, key=lambda x: x.get('id', '')):
            sec = decomposition_section(i.get('description') or '')
            if sec is None:
                if mine or decomposed:
                    probs.append('no "## Decomposition" section' + (f' for its {len(mine)} children' if mine else ''))
            else:
                any_dec = True
                named = set(re.findall(r'\b' + re.escape(p) + r'\.\d{2}\b', sec))
                probs += [f'child {c} missing from the Decomposition table' for c in mine if c not in named]
                probs += [f'Decomposition names {c}, which does not exist' for c in sorted(named - set(mine))]
                if not mine and not re.search(r'\bAtomic:', sec):
                    probs.append('Decomposition lists no children and gives no "Atomic:" reason')
                if mine:
                    # Exactly one close-out child, and it depends (directly or through siblings) on every other child.
                    cos = [c for c in mine if any(re.search(r'\bClose-out\b', r.get('title') or '') for r in issues_by_ref[c])]
                    if len(cos) != 1:
                        probs.append(f'{len(cos)} close-out children (need exactly one, titled "{p}.NN Close-out: ...")')
                    else:
                        seen, stack = set(), [cos[0]]
                        while stack:
                            for d in deps_of.get(stack.pop(), ()):
                                if d in mine and d not in seen:
                                    seen.add(d)
                                    stack.append(d)
                        miss = [c for c in mine if c != cos[0] and c not in seen]
                        if miss:
                            probs.append(f'close-out {cos[0]} does not depend, directly or through siblings, on '
                                         f'{len(miss)} children: {miss[:8]}')
        if any_dec:
            if is_plan:
                plan_decomposed += 1
            else:
                fw_decomposed += 1
        if probs:
            report.append((p, sorted(set(probs))))

    plan_children = 0
    fw_children = 0
    for p, mine in sorted(kids.items()):
        for c in mine:
            if kind_of(c) == 'child':
                plan_children += 1
            else:
                fw_children += 1
            probs = []
            for i in sorted(issues_by_ref[c], key=lambda x: x.get('id', '')):
                desc = i.get('description') or ''
                probs += [f'heading missing: {h}' for h in CHILD_REQUIRED if h not in desc]
                items = re.findall(r'^\s*- \[[ x]\] ', i.get('acceptance_criteria') or '', re.M)
                if len(items) < 2:
                    probs.append(f'acceptance checklist has {len(items)} item(s)')
                kinds = [l.split(':', 1)[1] for l in i.get('labels') or [] if l.startswith('kind:')]
                if len(kinds) != 1 or kinds[0] not in CHILD_KINDS:
                    probs.append(f'kind label {kinds} (need exactly one of {sorted(CHILD_KINDS)})')
            if probs:
                report.append((c, sorted(set(probs))))

    stats = {
        'plan_total': len(plan_ids),
        'plan_decomposed': plan_decomposed,
        'plan_children': plan_children,
        'fw_total': len(fw_ids),
        'fw_decomposed': fw_decomposed,
        'fw_children': fw_children,
    }
    return sorted(report, key=lambda x: x[0]), stats


def do_lint(plan, decomposed=False, jsonl_path=None, no_write=False):
    """Check each BD issue's body against planning/beads/BEADS_BRIEF.md's template."""
    plan_b3 = file_b3(plan)
    _, rows, _, _, _ = load(plan)
    done = {r['id']: r['done'] for r in rows}
    read_only = (jsonl_path is not None) or no_write
    raw_issues, src_path, src_b3, pre_problems = read_issues_source(jsonl_path=jsonl_path, no_write=read_only)

    issues_by_ref = {}
    structural_report = []
    track_b_count = 0
    if pre_problems:
        structural_report.append(('<snapshot>', pre_problems))
    for i in sorted(raw_issues, key=lambda x: (x.get('id', ''), x.get('external_ref') or '')):
        ref = (i.get('external_ref') or '').strip()
        if not ref:
            if is_valid_track_b(i):
                track_b_count += 1
            else:
                structural_report.append((i['id'], [
                    f"issue {i['id']} has no valid BD, WP, FW or Track-B id (external_ref={ref!r}, title {i.get('title', '')[:60]!r})"
                ]))
            continue
        if kind_of(ref) is None:
            structural_report.append((i['id'], [
                f"issue {i['id']} has no valid BD, WP, FW or Track-B id (external_ref={ref!r}, title {i.get('title', '')[:60]!r})"
            ]))
            continue
        issues_by_ref.setdefault(ref, []).append(i)

    hreport, hstats = lint_hierarchy(rows, issues_by_ref, decomposed)
    report, skeletons = [], 0
    for r in rows:
        recs = issues_by_ref.get(r['id'])
        if not recs:
            report.append((r['id'], ['missing from br']))
            continue
        probs = []
        is_skeleton = False
        for i in sorted(recs, key=lambda x: x.get('id', '')):
            desc = i.get('description') or ''
            if '_Skeleton body.' in desc:
                is_skeleton = True
                probs.append('skeleton body')
                continue
            container = CONTAINER in desc
            probs += [f'heading missing: {h}' for h in (KEEP if container else REQUIRED) if h not in desc]
            if norm(done[r['id']]) not in norm(desc):
                probs.append('Done-when text not present verbatim')
            items = re.findall(r'^\s*- \[[ x]\] ', i.get('acceptance_criteria') or '', re.M)
            if len(items) < 2:
                probs.append(f'acceptance checklist has {len(items)} item(s)')
            first = re.split(r'\n\s*- \[[ x]\] ', '\n' + (i.get('acceptance_criteria') or '').lstrip())
            if len(first) > 1 and norm(done[r['id']]) not in norm(first[1]):
                probs.append('acceptance item 1 is not the Done-when verbatim')
            kinds = [l.split(':', 1)[1] for l in i.get('labels') or [] if l.startswith('kind:')]
            kid_text = '\n'.join(
                v.get('description') or ''
                for k, vlist in sorted(issues_by_ref.items())
                if kind_of(k) == 'child' and k.startswith(r['id'] + '.')
                for v in vlist
            ) if container else ''
            if len(kinds) != 1 or kinds[0] not in KINDS:
                probs.append(f'kind label {kinds} (need exactly one of {sorted(KINDS)})')
            elif container:
                if kinds[0] == 'gate' and not (re.search(r'planted', kid_text, re.I) and re.search(r'honest', kid_text, re.I)):
                    probs.append('gate container whose children carry no planted defect and honest control')
            elif kinds[0] == 'code' and '### End-to-end journey check' not in desc:
                probs.append('code bead without an end-to-end journey check')
            elif kinds[0] == 'gate' and not (re.search(r'planted', desc, re.I) and re.search(r'honest', desc, re.I)):
                probs.append('gate bead without both a planted defect and an honest control')
        if is_skeleton:
            skeletons += 1
        if probs:
            report.append((r['id'], sorted(set(probs))))

    full = len(rows) - len(report)
    print(f'source: {src_path} ({src_b3}, {len(raw_issues)} records); plan: {plan} ({plan_b3}, {len(rows)} beads)')
    print(f'lint: {len(rows)} plan beads; {full} pass; {skeletons} still skeletons; '
          f'{len(report) - skeletons} with problems')
    print(
        f'lint (hierarchy): {hstats["plan_decomposed"]} of {hstats["plan_total"]} plan beads decomposed '
        f'({hstats["plan_children"]} plan children); '
        f'{hstats["fw_decomposed"]} of {hstats["fw_total"]} forward epics decomposed '
        f'({hstats["fw_children"]} forward children); '
        f'{track_b_count} Track-B issues; '
        f'{len(hreport) + len(structural_report)} with problems'
        + (' (--decomposed: every plan bead must be decomposed)' if decomposed else '')
    )
    all_findings = sorted(structural_report + report + hreport, key=lambda x: x[0])
    for bid, probs in all_findings:
        if probs != ['skeleton body']:
            print(f' - {bid}: ' + '; '.join(probs))
    return 0 if not (structural_report or report or hreport) else 1


KEEP = ['## Purpose and background', '## Decomposition', '## Evidence required to close',
        '## Done when (plan text, verbatim)', '## Plan references']
CONTAINER = '**Container.**'
TOKEN = re.compile(r'\b(?:FCHEM|G|PD|OPEN|KILL|INV|GF|PROT|ADR|BET|UA|FD|NS|RISK|GOAL|CGR|CGX|CG\d|BD|WP|FW|NL|J)'
                   r'-[A-Za-z0-9-]*\d[A-Za-z0-9]*\b'
                   r'|[≤≥<>]\s*\d[\d,.]*(?:\s*[%a-zA-Zµ°]+)?'
                   r'|\b\d[\d,.]*\s*(?:%|ms|µs|ns|min|GiB|MiB|KiB|cores?|bytes?|-byte|days?|weeks?|months?|°C)(?!\w)')


def split_sections(desc):
    """(head, [(heading, text)]) for the `## ` sections of a body; `###` subsections stay inside their section."""
    parts = re.split(r'^(## .+)$', desc, flags=re.M)
    return parts[0], [(parts[k].strip(), parts[k] + parts[k + 1]) for k in range(1, len(parts), 2)]


def tokens(text):
    """The drop-nothing items of a text: IDs, numbers with a unit or comparator, and backticked code names.

    Each token is keyed with its whitespace removed, so a name or threshold wrapped across lines, or written
    `≤1 ms` in one place and `≤ 1 ms` in another, still matches. Code spans are read by splitting on backticks, so
    a span may wrap; spans over 160 characters (fenced blocks) are skipped.
    """
    out = {re.sub(r'\s+', '', m.group(0)) for m in TOKEN.finditer(text)}
    for span in re.split('`', text)[1::2]:
        span = re.sub(r'\s+', ' ', span).strip()
        if 3 <= len(span) <= 160:
            out.add(span.replace(' ', ''))
    return out


def contain_missing(i, kids, issues):
    """Items of a parent's lost sections, and of its acceptance items after item 1, that appear in no child.

    The kept sections other than the Decomposition count as coverage, since the container keeps them. The
    Decomposition table does not: quoting a name there does not deliver it.
    """
    desc = i.get('description') or ''
    _, secs = split_sections(desc)
    kept = [t for h, t in secs if h in KEEP and h != '## Decomposition']
    lost = [t for h, t in secs if h not in KEEP]
    items = re.findall(r'^\s*- \[[ x]\] .*$', i.get('acceptance_criteria') or '', re.M)
    covered = tokens('\n'.join(kept))
    for k in kids:
        covered |= tokens('\n'.join(str(issues[k].get(f) or '') for f in ('description', 'acceptance_criteria')))
    return sorted(tokens('\n'.join(lost + items[1:])) - covered)


def do_contain(plan, only=(), check=False):
    """Turn each decomposed plan bead into a thin container (DECOMPOSE_BRIEF.md, "The parent becomes a container").

    Its children carry the work. The full old body and acceptance list are archived first, under
    planning/beads/archive/, and the bead is converted only when every ID and code name in the sections it loses
    appears in a child (the drop-nothing check). It keeps its purpose, Decomposition, evidence, verbatim Done-when and
    plan references. Its acceptance list keeps item 1 (the Done-when) and gains the child-closure items.
    """
    _, rows, _, _, _ = load(plan)
    issues = {i.get('external_ref'): i for i in jsonl_issues() if i.get('external_ref')}
    arch = WS / 'planning' / 'beads' / 'archive'
    if not check:
        arch.mkdir(parents=True, exist_ok=True)
    done_n, skipped = 0, []
    for r in rows:
        p = r['id']
        if only and p not in only:
            continue
        i = issues[p]
        desc = i.get('description') or ''
        kids = sorted(k for k in issues if kind_of(k) == 'child' and k.startswith(p + '.'))
        if CONTAINER in desc or not kids or decomposition_section(desc) is None:
            continue
        head, secs = split_sections(desc)
        kept = [t for h, t in secs if h in KEEP]
        acc = i.get('acceptance_criteria') or ''
        missing = contain_missing(i, kids, issues)
        if missing:
            skipped.append((p, missing))
            continue
        if check:
            done_n += 1
            print(f'{p}: passes the drop-nothing check ({len(kids)} children)', flush=True)
            continue
        items = re.findall(r'^\s*- \[[ x]\] .*$', acc, re.M)
        first = items[0] if items else f"- [ ] {r['done']}"
        rng = f'{kids[0]}–{kids[-1]}'
        new_acc = '\n'.join([first, f'- [ ] Every child ({rng}) is closed with its cited evidence.',
                             f'- [ ] The close-out child {kids[-1]}\'s evidence bundle is cited in this bead\'s close '
                             'reason.'])
        (arch / f'{p}.md').write_text(f'# Archived body of {p}, before it became a container\n\n'
                                      f'br id `{i["id"]}`. Every item below is carried by a child listed in the '
                                      f'Decomposition section; `import_beads.py contain` checked that every ID and '
                                      f'code name of the removed sections appears in a child.\n\n'
                                      f'## Acceptance criteria (as archived)\n\n{acc}\n\n## Body (as archived)\n\n{desc}')
        note = (f'{CONTAINER} This plan bead is delivered by its {len(kids)} children ({rng}), listed in the '
                f'Decomposition section. It is never worked directly: it is an epic, so `br ready` never offers it while a '
                f'child is open, and its children inherit its dependencies. It closes on the close-out child\'s '
                f'evidence. Its earlier full body is archived at `planning/beads/archive/{p}.md`, '
                f'and every item of it is carried by a child.\n\n')
        body = head.rstrip('\n') + '\n\n' + note + ''.join(t.rstrip('\n') + '\n\n' for t in kept)
        br('update', i['id'], '--description-file', '-', '--acceptance-criteria', new_acc, '--force', stdin=body)
        br('update', i['id'], '--append-notes', f'container: earlier body archived at planning/beads/archive/{p}.md')
        done_n += 1
        print(f'{p}: container ({len(kids)} children); {len(desc)} -> {len(body)} chars', flush=True)
    print(f'contain{" --check" if check else ""}: {done_n} {"pass" if check else "converted"}; '
          f'{len(skipped)} refused by the drop-nothing check')
    for p, miss in skipped:
        print(f' - {p}: {len(miss)} items of the old body appear in no child: {miss[:15]}')
    return 1 if skipped else 0


OLD_NOTE = 'It is never worked directly: it depends on every child and closes on the close-out child\'s evidence.'
NEW_NOTE = ('It is never worked directly: it is an epic, so `br ready` never offers it while a child is open, and its '
            'children inherit its dependencies. It closes on the close-out child\'s evidence.')


def do_nest(plan):
    """Make every decomposed bead a proper container (DECOMPOSE_BRIEF.md, "Edges").

    For each plan bead or forward epic with children: remove its blocks edges to its own children (br blocks a child
    whose parent is blocked, so they would make the subtree unready forever), set its type to epic (br ready never
    offers an epic while a child is open), and reword an older container note. Idempotent.
    """
    _, rows, _, _, _ = load(plan)
    issues = jsonl_issues()
    ref_of = {i['id']: i.get('external_ref') or '' for i in issues}
    by_ref = {v: k for k, v in ref_of.items()}
    kids = {}
    for iid, ref in ref_of.items():
        if kind_of(ref) in ('child', 'fwchild'):
            kids.setdefault(by_ref.get(ref.split('.')[0]), set()).add(iid)
    removed = retyped = renoted = 0
    for i in issues:
        pid = i['id']
        if pid not in kids:
            continue
        for dep in i.get('dependencies') or []:
            if dep.get('type') == 'blocks' and dep.get('depends_on_id') in kids[pid]:
                br('dep', 'remove', pid, dep['depends_on_id'])
                removed += 1
        if i.get('issue_type') != 'epic':
            br('update', pid, '--type', 'epic')
            retyped += 1
        desc = i.get('description') or ''
        if OLD_NOTE in norm_space(desc) and CONTAINER in desc:
            body = re.sub(r'It is never worked directly: it depends on every child and closes on the\s+close-out '
                          r"child's evidence\.", NEW_NOTE, desc)
            if body != desc:
                br('update', pid, '--description-file', '-', stdin=body)
                renoted += 1
    print(f'nest: {len(kids)} parents with children; {removed} parent -> child edges removed; {retyped} set to epic; '
          f'{renoted} container notes reworded')
    return 0


def norm_space(text):
    return re.sub(r'\s+', ' ', text)


def section_rows(lines, start, stop):
    """Table rows between two headings, as lists of stripped cells."""
    a = next(k for k, l in enumerate(lines) if l.startswith(start))
    b = next(k for k, l in enumerate(lines) if l.startswith(stop))
    return [[c.strip() for c in l.strip().strip('|').split('|')] for l in lines[a:b] if l.startswith('| ')]


def do_epics(plan):
    """One epic per §55.1 work package; each plan bead becomes a feature under its epic (DECOMPOSE_BRIEF.md)."""
    lines, rows, _, _, _ = load(plan)
    reg = [r for r in section_rows(lines, '### 55.1', '### 55.2') if re.fullmatch(r'WP-\d{2}', r[0])]
    have = {i.get('external_ref'): i for i in jsonl_issues()}
    beads_of = {}
    for r in rows:
        beads_of.setdefault(r['wp'], []).append(r)
    for wp, group, scope, owners, phases, entry, exits, draws in (r[:8] for r in reg):
        if wp in have:
            continue
        mine = beads_of.get(wp, [])
        pri = min((PRIORITY[r['sec']] for r in mine), default=2)
        short = re.sub(r'\s*\([^)]*\)', '', scope).split(':')[0].split(';')[0][:90].rstrip(' ,')
        text = (f"# {wp} {group}: {short}\n\n"
                f"Work-package epic, from §55.1 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Its plan beads are "
                f"its children; each plan bead's own children are the granular tasks.\n\n"
                f"## Scope (plan text)\n{scope}\n\n## Owner crates or artefacts\n{owners}\n\n"
                f"## Phases\n{phases}\n\n## Entry\n{entry}\n\n## Exit gates\n{exits}\n\n"
                f"## Draws on (from §56 edges; not an order)\n{draws}\n\n"
                f"## Plan beads\n" + ''.join(f"- {r['id']} {r['title']} ({PHASE[r['sec']]})\n" for r in mine))
        gl = re.sub(r'[^a-z0-9_-]+', '-', group.lower()).strip('-')
        out = br('create', f'{wp} {group}: {short}', '--slug', wp.lower(), '-t', 'epic', '-p', str(pri),
                 '--external-ref', wp, '--description-file', '-', '-l', f'wp:{wp},group:{gl},kind:epic',
                 '--silent', stdin=text)
        print(f'created {wp} -> {out.splitlines()[-1].strip()}', flush=True)
    have = {i.get('external_ref'): i for i in jsonl_issues()}
    for r in rows:
        i, e = have[r['id']], have.get(r['wp'])
        if e is None:
            sys.exit(f"{r['id']}: no epic for {r['wp']}")
        if not any(d.get('type') == 'parent-child' for d in i.get('dependencies') or []):
            br('dep', 'add', i['id'], e['id'], '-t', 'parent-child')
        if i.get('issue_type') != 'feature':
            br('update', i['id'], '--type', 'feature')
    return do_verify(plan)


def do_forward(plan):
    """One forward epic per §56.6 row (M3 and later), blocked by the M2 exit and the beads its Opens-on names."""
    lines, rows, _, _, _ = load(plan)
    allrows = [r for r in section_rows(lines, '### 56.6', '### 56.7') if r[0] not in ('Phase', '---')]
    mrows = [r for r in allrows if re.match(r'M\d', r[0])]
    # FW-01.. follow the milestone rows in table order; rows whose phase is a condition ("At SRM-QM entry", "Every
    # phase") come after them, so the existing ids never change.
    fw = mrows + [r for r in allrows if not re.match(r'M\d', r[0])]
    have = {i.get('external_ref'): i for i in jsonl_issues()}
    plan_ids = {r['id'] for r in rows}
    line_of = {}
    a = next(k for k, l in enumerate(lines) if l.startswith('### 56.6'))
    for n, (phase, work, wps, opens, closes) in enumerate((r[:5] for r in fw), 1):
        ref = f'FW-{n:02d}'
        if ref in have:
            continue
        ln = next(k + 1 for k in range(a, len(lines)) if lines[k].startswith(f'| {phase} | {work[:40]}'))
        line_of[ref] = ln
        short = re.sub(r'\s*\([^)]*\)', '', work).split(';')[0].split(':')[0][:90].rstrip(' ,.')
        deps = ['BD-180'] + [b for b in dict.fromkeys(re.findall(r'\bBD-\d{3}\b', opens)) if b in plan_ids
                             and b != 'BD-180']
        text = (f"# {ref} {phase}: {short}\n\n"
                f"Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line {ln} (\"Beyond M2: "
                f"the work the next bead rounds mint\"). It exists now at the owner's request, so the bead set covers "
                f"the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, "
                f"and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still "
                f"minted at the exit record that opens it (§56.0, §56.6).\n\n"
                f"## Phase\n{phase}\n\n## Work (plan text)\n{work}\n\n## Work packages\n{wps}\n\n"
                f"## Opens on\n{opens}\n\n## Closes on\n{closes}\n\n"
                f"## Plan references\n§56.6; §54.5–§54.9 for the phase's exit rows; the IDs named above.\n")
        pri = 3 if phase.startswith('M3') else 4
        m = re.match(r'M\d(?:[–-]M?\d)?\+?', phase)
        plabel = (m.group(0).replace('–', '-').replace('+', 'plus') if m
                  else re.sub(r'[^a-z0-9]+', '-', phase.lower()).strip('-')[:40])
        out = br('create', f'{ref} {phase}: {short}', '--slug', ref.lower(), '-t', 'epic', '-p', str(pri),
                 '--external-ref', ref, '--description-file', '-', '-l',
                 'phase:' + plabel + ',kind:forward', '--deps',
                 ','.join(f"blocks:{have[d]['id']}" for d in deps), '--silent', stdin=text)
        print(f'created {ref} -> {out.splitlines()[-1].strip()} (blocked by {", ".join(deps)})', flush=True)
    return do_verify(plan)


def main(argv=None):
    global WS
    raw_argv = list(sys.argv[1:] if argv is None else argv)
    pos = []
    jsonl_override = None
    no_write = False
    dec = False
    chk = False
    ws_seen = False
    i = 0
    while i < len(raw_argv):
        a = raw_argv[i]
        if a == '--workspace':
            if ws_seen or i + 1 >= len(raw_argv):
                print('error: --workspace requires a single directory argument', file=sys.stderr)
                return 2
            WS = Path(raw_argv[i + 1]).resolve()
            ws_seen = True
            i += 2
        elif a == '--jsonl':
            if jsonl_override is not None or i + 1 >= len(raw_argv):
                print('error: --jsonl requires a single file argument (ambiguous or missing value)', file=sys.stderr)
                return 2
            jsonl_override = raw_argv[i + 1]
            i += 2
        elif a == '--no-write':
            no_write = True
            i += 1
        elif a == '--decomposed':
            dec = True
            i += 1
        elif a == '--check':
            chk = True
            i += 1
        elif a.startswith('-'):
            print(f'error: unknown option {a!r}', file=sys.stderr)
            return 2
        else:
            pos.append(a)
            i += 1

    if not pos:
        print(__doc__, file=sys.stderr)
        return 2
    cmd = pos[0]
    if cmd not in ('import', 'verify', 'lint', 'epics', 'forward', 'contain', 'nest'):
        print(__doc__, file=sys.stderr)
        return 2
    if (jsonl_override is not None or no_write) and cmd not in ('verify', 'lint'):
        print(f'error: --jsonl and --no-write are supported only for verify and lint, not {cmd!r}', file=sys.stderr)
        return 2
    if dec and cmd != 'lint':
        print(f'error: --decomposed is supported only for lint, not {cmd!r}', file=sys.stderr)
        return 2
    if chk and cmd != 'contain':
        print(f'error: --check is supported only for contain, not {cmd!r}', file=sys.stderr)
        return 2

    try:
        if cmd == 'contain' and len(pos) >= 2:
            return do_contain(pos[1], set(pos[2:]), chk)
        if cmd == 'nest' and len(pos) == 2:
            return do_nest(pos[1])
        if len(pos) != 2:
            print(__doc__, file=sys.stderr)
            return 2
        if cmd == 'lint':
            return do_lint(pos[1], decomposed=dec, jsonl_path=jsonl_override, no_write=no_write)
        if cmd == 'verify':
            return do_verify(pos[1], jsonl_path=jsonl_override, write_outputs=not no_write, no_write=no_write)
        return {'import': do_import, 'epics': do_epics, 'forward': do_forward}[cmd](pos[1])
    except SnapshotError as exc:
        print(f'error: {exc}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
