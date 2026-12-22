#!/usr/bin/env python3
"""Forecast the M0 exit from the tracker (FW-80.02 calibration and estimates, FW-80.03 schedule).

Standard library only; run with `python3 -I`.

    m0_finish.py calibrate [--tracker T] [--now ISO] [--out calibration.toml] [--json]
    m0_finish.py check ESTIMATES.tsv [--classification C] [--tracker T] [--log PATH]
    m0_finish.py blind BLIND.tsv --calibration calibration.toml [--tracker T]
    m0_finish.py [forecast] --estimates ESTIMATES.tsv --agents N --seed S --runs R [--json] [--report PATH] [--log PATH]

Calibration. For every closed bead with an estimate, the ratio of ready-to-close time to the estimate, where a bead
is ready at the later of its creation and the close of its last `blocks` dependency (other edge types never delay
readiness). The conformal bound factor at level alpha is the ceil((n + 1)(1 - alpha))-th smallest ratio; it is refused
when that index exceeds n. Closed beads are the quick ones, so a Kaplan-Meier curve is also fitted with every open,
ready, estimated bead entered as censored at its current age over its estimate.

Forecast. Each agent bead's duration is its likely estimate times a ratio resampled from the calibration (the primary
model) or a PERT(least, likely, most) draw (the comparison). Owner and machine rows take their PERT draw in both models
and occupy no agent; milestones take zero time. The graph is list-scheduled on N agents: whenever an agent is free the
ready agent bead with the longest remaining path (likely values) starts; beads already in progress go first. Each run
records the finish and its critical sequence (the chain of dependency and agent hand-offs that set the finish).
A `retry` row stands for the candidate attempts that fail before one passes: with per-attempt pass probability q
(`--attempt-pass`), the number of failures F is geometric, P(F = f) = (1 - q)^f q, and the row lasts the sum of F
costs, each drawn like an agent row (fix and rerun). It occupies no agent: the attempts are a serial loop.
Every run is checked against Graham's bound, extended to rows that need no agent:
finish <= W/N + max over paths P of ((1 - 1/N) * agent time on P + other time on P), which is Graham's
W/N + (1 - 1/N) * L when every row needs an agent. Adding an agent can lengthen a list schedule (Graham 1969), so
nothing here assumes monotonicity in N.
"""
from __future__ import annotations

import argparse
import csv
import heapq
import io
import json
import math
import pathlib
import random
import statistics
import subprocess
import sys
import time
from dataclasses import dataclass, field
from datetime import datetime, timezone
from fractions import Fraction

ROOT = pathlib.Path(__file__).resolve().parents[2]
TRACKER = ROOT / '.beads/issues.jsonl'
CLASSIFICATION = ROOT / 'docs/delivery/FW-80/CLASSIFICATION.tsv'
DEADLINE = '2027-01-28T23:59:59Z'
OPEN_LIKE = {'open', 'in_progress', 'blocked', 'deferred'}
RESOURCES = {'agent', 'owner', 'machine', 'milestone', 'retry'}
EPS = 1e-9


class Refusal(Exception):
    """A typed refusal: the input cannot support the requested result."""


# --------------------------------------------------------------------------------------------------- tracker helpers

def parse_ts(s: str) -> float:
    return datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()


def iso(t: float) -> str:
    return datetime.fromtimestamp(t, timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')


def iso_us(t: float) -> str:
    """Microsecond time, so a stored ratio can be recomputed exactly from its stored times."""
    return datetime.fromtimestamp(t, timezone.utc).strftime('%Y-%m-%dT%H:%M:%S.%fZ')


def load_tracker(path: pathlib.Path) -> dict[str, dict]:
    rows = {}
    with open(path, encoding='utf-8') as fh:
        for line in fh:
            if line.strip():
                r = json.loads(line)
                rows[r['id']] = r
    return rows


def short(row: dict) -> str:
    return row['title'].split()[0]


def kind_of(row: dict) -> str:
    for lab in row.get('labels') or []:
        if lab.startswith('kind:'):
            return lab[5:]
    return 'unlabelled'


def ready_time(row: dict, rows: dict[str, dict], edge_types: tuple[str, ...] = ('blocks',)) -> float | None:
    """Later of creation and the close of the last dependency of the given types; None while one is still open."""
    t = parse_ts(row['created_at'])
    for d in row.get('dependencies') or []:
        if d.get('type') not in edge_types:
            continue
        b = rows.get(d['depends_on_id'])
        if b is None:
            continue
        if b['status'] != 'closed' or not b.get('closed_at'):
            return None
        t = max(t, parse_ts(b['closed_at']))
    return t


def b3_file(path: pathlib.Path) -> str:
    sys.path.insert(0, str(ROOT / 'docs/delivery/records'))
    import verify_index  # noqa: PLC0415  (std-only BLAKE3 used across docs/delivery)
    return verify_index.b3_file(pathlib.Path(path))


def git_rev() -> str:
    try:
        return subprocess.run(['git', '-C', str(ROOT), 'rev-parse', 'HEAD'], capture_output=True, text=True,
                              check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return '0' * 40


def self_cap(cpu_s: int = 600) -> None:
    """RULE 1.1: cap this process well inside 3600 s of CPU and 16 GiB."""
    try:
        import resource  # noqa: PLC0415
        resource.setrlimit(resource.RLIMIT_CPU, (cpu_s, cpu_s + 5))
        try:
            resource.setrlimit(resource.RLIMIT_AS, (4 << 30, 4 << 30))
        except (ValueError, OSError):
            pass
    except ImportError:
        pass


def rss_mib() -> float:
    try:
        import resource  # noqa: PLC0415
        r = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
        return round(r / (1 << 20) if sys.platform == 'darwin' else r / 1024, 2)
    except ImportError:
        return 1.0


def log_line(*, run: str, stage: str, fw_bead: str, inputs: dict, rev: str, elapsed_ms: int, **extra) -> str:
    """One §56.0 non-journey line. `bead` must be a plan bead, so FW work cites BD-601 (the capacity layer)."""
    row = {
        'ts': datetime.now(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'), 'run': run, 'bead': 'BD-601',
        'journey': None, 'stage': stage, 'crate': None, 'git_rev': rev, 'inputs': inputs, 'outcome': 'PASS',
        'refusal': None, 'colour': None, 'grants': [], 'policy': None,
        'budget': {'wall_s': 600, 'rss_mib': min(4096, max(1, rss_mib())), 'cores': 1},
        'elapsed_ms': max(1, elapsed_ms), 'fw_bead': fw_bead,
    }
    row.update(extra)
    return json.dumps(row, sort_keys=True)


# --------------------------------------------------------------------------------------------------- calibration

def conformal_index(n: int, alpha: str | float) -> int | None:
    """ceil((n + 1)(1 - alpha)), or None when it exceeds n (the bound is then infinite and refused)."""
    k = math.ceil((n + 1) * (1 - Fraction(str(alpha))))
    return k if 1 <= k <= n else None


def conformal_factor(ratios: list[float], alpha: str | float) -> float | None:
    k = conformal_index(len(ratios), alpha)
    return None if k is None else sorted(ratios)[k - 1]


def own_factor(ratios: list[float], alpha: str | float, min_n: int = 20) -> float:
    """A kind gets its own factor only with at least min_n beads."""
    if len(ratios) < min_n:
        raise Refusal(f'a kind with {len(ratios)} beads cannot have its own factor (needs {min_n}); use the pooled one')
    f = conformal_factor(ratios, alpha)
    if f is None:
        raise Refusal('conformal index exceeds n')
    return f


def kaplan_meier(obs: list[tuple[float, bool]]) -> list[tuple[float, float, int, int]]:
    """Product-limit curve: (event time, S after it, at risk, events). Censored at t count as at risk at t."""
    obs = sorted(obs)
    at_risk = len(obs)
    s = 1.0
    curve = []
    i = 0
    while i < len(obs):
        t = obs[i][0]
        d = c = 0
        while i < len(obs) and obs[i][0] == t:
            if obs[i][1]:
                d += 1
            else:
                c += 1
            i += 1
        if d:
            s *= 1 - d / at_risk
            curve.append((t, s, at_risk, d))
        at_risk -= d + c
    return curve


def km_quantile(curve: list[tuple[float, float, int, int]], p: float) -> float | None:
    """Smallest event time with S <= 1 - p; None when the curve never falls that far (beyond the data)."""
    for t, s, _, _ in curve:
        if s <= 1 - p + 1e-12:
            return t
    return None


@dataclass
class CalRow:
    name: str
    id: str
    kind: str
    estimate_h: float
    ready: float
    closed: float

    @property
    def ratio(self) -> float:
        return (self.closed - self.ready) / 3600 / self.estimate_h


# An owner ruling's open-to-close time is the owner's reply time, not agent work: the forecast gives those rows their
# own calendar waits, so they stay out of the agent-duration calibration (closed and censored alike).
EXCLUDED_KINDS = ('owner-ruling',)


def calibration_rows(rows: dict[str, dict], exclude_ids: set[str] = frozenset(),
                     exclude_kinds: tuple[str, ...] = EXCLUDED_KINDS) -> tuple[list[CalRow], dict]:
    out, excluded = [], {'closed_before_ready': 0, 'blocker_open': 0, 'epic': 0, 'blind': 0, 'excluded_kind': 0}
    for r in rows.values():
        if r['status'] != 'closed' or not r.get('estimated_minutes') or not r.get('closed_at'):
            continue
        if r['id'] in exclude_ids:
            excluded['blind'] += 1
            continue
        if kind_of(r) in exclude_kinds:
            excluded['excluded_kind'] += 1
            continue
        if r.get('issue_type') == 'epic':
            excluded['epic'] += 1
            continue
        rt = ready_time(r, rows)
        if rt is None:
            excluded['blocker_open'] += 1
            continue
        ct = parse_ts(r['closed_at'])
        if ct < rt:
            excluded['closed_before_ready'] += 1
            continue
        out.append(CalRow(short(r), r['id'], kind_of(r), r['estimated_minutes'] / 60, rt, ct))
    out.sort(key=lambda c: (c.ratio, c.name))
    return out, excluded


def censored_rows(rows: dict[str, dict], now: float,
                  exclude_kinds: tuple[str, ...] = EXCLUDED_KINDS) -> list[tuple[str, str, float, float, float]]:
    out = []
    for r in rows.values():
        if r['status'] not in {'open', 'in_progress', 'blocked'} or not r.get('estimated_minutes'):
            continue
        if r.get('issue_type') == 'epic' or kind_of(r) in exclude_kinds:
            continue
        rt = ready_time(r, rows)
        if rt is None or rt > now:
            continue
        est_h = r['estimated_minutes'] / 60
        out.append((short(r), r['id'], est_h, rt, (now - rt) / 3600 / est_h))
    out.sort(key=lambda c: (c[4], c[0]))
    return out


def fnum(x: float | None) -> str:
    return '"beyond the data"' if x is None else f'{x:.6g}'


def calibrate(rows: dict[str, dict], now: float, tracker_digest: str, rev: str,
              exclude_ids: set[str] = frozenset()) -> tuple[str, dict]:
    cal, excluded = calibration_rows(rows, exclude_ids)
    if len(cal) < 2:
        raise Refusal(f'only {len(cal)} closed beads with estimates; no calibration')
    ratios = [c.ratio for c in cal]
    cen = censored_rows(rows, now)
    curve = kaplan_meier([(x, True) for x in ratios] + [(c[4], False) for c in cen])
    by_kind: dict[str, list[float]] = {}
    for c in cal:
        by_kind.setdefault(c.kind, []).append(c.ratio)
    summary = {
        'n': len(cal), 'excluded': excluded, 'median': statistics.median(ratios),
        'share_within_estimate': sum(r <= 1 for r in ratios) / len(ratios),
        'factor_0_2': conformal_factor(ratios, '0.2'), 'index_0_2': conformal_index(len(cal), '0.2'),
        'factor_0_1': conformal_factor(ratios, '0.1'), 'index_0_1': conformal_index(len(cal), '0.1'),
        'km_events': len(ratios), 'km_censored': len(cen),
        'km_q50': km_quantile(curve, 0.5), 'km_q80': km_quantile(curve, 0.8), 'km_q90': km_quantile(curve, 0.9),
        'kinds': {},
    }
    for k, rs in sorted(by_kind.items()):
        try:
            summary['kinds'][k] = {'n': len(rs), 'factor_0_2': own_factor(rs, '0.2'), 'source': 'own'}
        except Refusal:
            summary['kinds'][k] = {'n': len(rs), 'factor_0_2': summary['factor_0_2'], 'source': 'pooled'}
    o = io.StringIO()
    w = o.write
    w('# Calibration of bead estimates (FW-80.02). Generated by planning/tools/m0_finish.py calibrate; do not edit.\n')
    w('# ratio = (close - ready) / estimate, ready = later of creation and the close of the last `blocks` dependency.\n')
    w('schema = "fchem-m0-calibration-v1"\nsource = "ready-to-close"\n')
    w('excluded_kinds = [' + ', '.join(f'"{k}"' for k in EXCLUDED_KINDS) + ']  # owner reply time, modelled apart\n')
    w(f'now = "{iso(now)}"\ntracker = "{tracker_digest}"\ngit_rev = "{rev}"\n')
    w(f'n = {len(cal)}\n')
    w('excluded = {' + ', '.join(f'{k} = {v}' for k, v in excluded.items()) + '}\n\n')
    w('[closed_only]\n# A lower estimate of the tail: the slow beads are still open.\n')
    w(f'median = {fnum(summary["median"])}\nshare_within_estimate = {fnum(summary["share_within_estimate"])}\n')
    w(f'factor_alpha_0_2 = {fnum(summary["factor_0_2"])}\nindex_alpha_0_2 = {summary["index_0_2"] or 0}\n')
    w(f'factor_alpha_0_1 = {fnum(summary["factor_0_1"])}\nindex_alpha_0_1 = {summary["index_0_1"] or 0}\n\n')
    w('[kaplan_meier]\n# Open, ready, estimated beads censored at their current age over their estimate.\n')
    w(f'events = {len(ratios)}\ncensored = {len(cen)}\n')
    w(f'q50 = {fnum(summary["km_q50"])}\nq80 = {fnum(summary["km_q80"])}\nq90 = {fnum(summary["km_q90"])}\n\n')
    for k, v in summary['kinds'].items():
        w(f'[kind."{k}"]\nn = {v["n"]}\nfactor_alpha_0_2 = {fnum(v["factor_0_2"])}\nsource = "{v["source"]}"\n\n')
    for c in cal:
        w(f'[[bead]]\nname = "{c.name}"\nid = "{c.id}"\nkind = "{c.kind}"\nestimate_h = {c.estimate_h:.9g}\n')
        w(f'ready = "{iso_us(c.ready)}"\nclosed = "{iso_us(c.closed)}"\nratio = {c.ratio:.9g}\n\n')
    for name, i, est_h, rt, age in cen:
        w(f'[[censored]]\nname = "{name}"\nid = "{i}"\nestimate_h = {est_h:.9g}\nready = "{iso_us(rt)}"\n')
        w(f'age_ratio = {age:.6g}\n\n')
    return o.getvalue(), summary


def load_calibration(path: pathlib.Path) -> dict:
    import tomllib  # noqa: PLC0415
    with open(path, 'rb') as fh:
        return tomllib.load(fh)


def check_calibration(cal: dict, rows: dict[str, dict] | None) -> list[float]:
    """Refuse anything but ready-to-close ratios; with the tracker, recompute every row's ready time."""
    if cal.get('source') != 'ready-to-close':
        raise Refusal(f'calibration source is {cal.get("source")!r}, not "ready-to-close"')
    beads = cal.get('bead') or []
    if len(beads) < 2:
        raise Refusal('calibration has fewer than two beads')
    bad = []
    for b in beads:
        want = (parse_ts(b['closed']) - parse_ts(b['ready'])) / 3600 / b['estimate_h']
        if abs(want - b['ratio']) > 1e-6 * max(1.0, abs(want)):
            bad.append(f'{b["name"]}: ratio does not follow from its times')
            continue
        if rows is not None:
            r = rows.get(b['id'])
            rt = None if r is None else ready_time(r, rows)
            if r is None or rt is None or abs(rt - parse_ts(b['ready'])) > 1e-3:
                bad.append(f'{b["name"]}: ready {b["ready"]} is not its ready time in the tracker '
                           f'({iso(rt) if rt else "none"})')
    if bad:
        raise Refusal('calibration-source check failed: ' + '; '.join(bad[:5]) + (' …' if len(bad) > 5 else ''))
    return [b['ratio'] for b in beads]


# --------------------------------------------------------------------------------------------------- estimates

@dataclass
class Est:
    name: str
    id: str
    resource: str
    a: float
    m: float
    b: float
    runs: list[str] = field(default_factory=list)
    after: list[str] = field(default_factory=list)
    basis: str = ''


def read_estimates(path: pathlib.Path) -> list[Est]:
    out = []
    with open(path, encoding='utf-8') as fh:
        for r in csv.DictReader(fh, delimiter='\t'):
            out.append(Est(r['bead'].strip(), r['id'].strip(), r['resource'].strip(), float(r['least_h']),
                           float(r['likely_h']), float(r['most_h']),
                           [x for x in (r.get('runs') or '').replace('-', '').split() if x],
                           [x.strip() for x in (r.get('after') or '').split(',') if x.strip() and x.strip() != '-'],
                           (r.get('basis') or '').strip()))
    return out


def check_estimates(est: list[Est], rows: dict[str, dict] | None, classification: list[dict] | None) -> list[str]:
    problems = []
    names = {e.name for e in est}
    if len(names) != len(est):
        problems.append('duplicate bead names')
    for e in est:
        if not (0 <= e.a <= e.m <= e.b):
            problems.append(f'{e.name}: needs 0 <= least <= likely <= most, has {e.a}, {e.m}, {e.b}')
        if e.resource not in RESOURCES:
            problems.append(f'{e.name}: resource {e.resource!r} not one of {sorted(RESOURCES)}')
        if e.resource == 'milestone' and e.b != 0:
            problems.append(f'{e.name}: a milestone takes no time')
        if e.resource != 'milestone' and e.m == 0:
            problems.append(f'{e.name}: likely 0 outside a milestone')
        if not e.basis:
            problems.append(f'{e.name}: no basis')
        for x in e.runs:
            if f'RUN-{x}' not in names:
                problems.append(f'{e.name}: run {x} has no RUN-{x} row')
        for x in e.after:
            if x not in names:
                problems.append(f'{e.name}: after {x}, which has no row')
        if rows is not None and e.id != '-':
            r = rows.get(e.id)
            if r is None:
                problems.append(f'{e.name}: id {e.id} not in the tracker')
            elif short(r) != e.name:
                problems.append(f'{e.name}: id {e.id} is {short(r)}')
    if classification is not None and rows is not None:
        have = {e.id for e in est}
        for c in classification:
            if c['serves'] == 'none':
                continue
            r = rows.get(c['id'])
            if r is not None and r['status'] in OPEN_LIKE and c['id'] not in have:
                problems.append(f'{c["bead"]}: exit-required and open, but no estimate row')
    return problems


# --------------------------------------------------------------------------------------------------- graph

@dataclass
class Graph:
    names: list[str]                 # topological order
    preds: dict[str, set[str]]
    succs: dict[str, set[str]]
    est: dict[str, Est]
    in_progress: set[str]
    dropped_closed: list[str]


def find_cycle(nodes: list[str], preds: dict[str, set[str]]) -> list[str]:
    color = dict.fromkeys(nodes, 0)
    stack: list[str] = []

    def dfs(u: str) -> list[str] | None:
        color[u] = 1
        stack.append(u)
        for v in sorted(preds[u]):
            if color[v] == 1:
                return stack[stack.index(v):] + [v]
            if color[v] == 0:
                c = dfs(v)
                if c:
                    return c
        stack.pop()
        color[u] = 2
        return None

    sys.setrecursionlimit(max(10000, 4 * len(nodes)))
    for n in sorted(nodes):
        if color[n] == 0:
            c = dfs(n)
            if c:
                return list(reversed(c))
    return []


def toposort(nodes: list[str], preds: dict[str, set[str]]) -> list[str]:
    indeg = {n: len(preds[n]) for n in nodes}
    succs: dict[str, set[str]] = {n: set() for n in nodes}
    for n in nodes:
        for p in preds[n]:
            succs[p].add(n)
    q = sorted(n for n in nodes if indeg[n] == 0)
    heapq.heapify(q)
    out = []
    while q:
        u = heapq.heappop(q)
        out.append(u)
        for v in succs[u]:
            indeg[v] -= 1
            if indeg[v] == 0:
                heapq.heappush(q, v)
    if len(out) != len(nodes):
        cyc = find_cycle(nodes, preds)
        raise Refusal('dependency cycle: ' + ' -> '.join(cyc))
    return out


def build_graph(est: list[Est], rows: dict[str, dict] | None) -> Graph:
    by_name = {e.name: e for e in est}
    by_id = {e.id: e.name for e in est if e.id != '-'}
    dropped = []
    live = {}
    for e in est:
        if rows is not None and e.id != '-' and rows.get(e.id, {}).get('status') == 'closed':
            dropped.append(e.name)
            continue
        live[e.name] = e
    preds: dict[str, set[str]] = {n: set() for n in live}
    missing = []
    in_progress = set()
    if rows is not None:
        children: dict[str, list[str]] = {}
        for r in rows.values():
            for d in r.get('dependencies') or []:
                if d.get('type') == 'parent-child':
                    children.setdefault(d['depends_on_id'], []).append(r['id'])
        for n, e in live.items():
            if e.id == '-':
                continue
            r = rows[e.id]
            if r['status'] == 'in_progress':
                in_progress.add(n)
            deps = [d['depends_on_id'] for d in r.get('dependencies') or [] if d.get('type') == 'blocks']
            if e.resource == 'milestone':   # an epic closes when its open children close
                deps += children.get(e.id, [])
            for dep in deps:
                b = rows.get(dep)
                if b is None or b['status'] == 'closed':
                    continue
                if dep not in by_id:
                    missing.append(f'{short(b)} (needed by {n})')
                    continue
                if by_id[dep] in live:
                    preds[n].add(by_id[dep])
    for n, e in live.items():
        for x in e.runs:
            if f'RUN-{x}' in live:
                preds[n].add(f'RUN-{x}')
        for x in e.after:
            if x in live:
                preds[n].add(x)
            elif x not in by_name:
                missing.append(f'{x} (named in after of {n})')
    if missing:
        raise Refusal('beads without an estimate (never treated as zero): ' + ', '.join(sorted(set(missing))))
    order = toposort(list(live), preds)
    succs: dict[str, set[str]] = {n: set() for n in live}
    for n in live:
        for p in preds[n]:
            succs[p].add(n)
    return Graph(order, preds, succs, live, in_progress, dropped)


# --------------------------------------------------------------------------------------------------- scheduling

@dataclass
class Schedule:
    start: dict[str, float]
    finish: dict[str, float]
    agent: dict[str, int]
    prev_on_agent: dict[str, str | None]
    makespan: float
    critical: list[str]


def list_schedule(order: list[str], preds: dict[str, set[str]], succs: dict[str, set[str]], dur: dict[str, float],
                  needs_agent: dict[str, bool], n_agents: int | None, prio: dict[str, tuple]) -> Schedule:
    """Event-driven list scheduling; never leaves an agent idle while an agent row is ready. n_agents None = unlimited."""
    left = {n: len(preds[n]) for n in order}
    start: dict[str, float] = {}
    finish: dict[str, float] = {}
    agent: dict[str, int] = {}
    prev_on_agent: dict[str, str | None] = {}
    last_task = {}
    free = list(range(n_agents)) if n_agents is not None else []
    heapq.heapify(free)
    ready_agent: list[tuple] = []
    events: list[tuple[float, int, str]] = []
    seq = 0
    pending_now = [n for n in order if left[n] == 0]
    t = 0.0
    done = 0

    def complete_due() -> None:
        nonlocal done
        while events and events[0][0] <= t + EPS:
            _, _, n = heapq.heappop(events)
            done += 1
            if n in agent and n_agents is not None:
                heapq.heappush(free, agent[n])
            for s in sorted(succs[n]):
                left[s] -= 1
                if left[s] == 0:
                    pending_now.append(s)

    while True:
        # Settle everything that happens at time t (rows needing no agent start at once, zero-length rows finish at
        # once and release their successors) before any agent is handed out, so priorities compare all rows ready at t.
        while True:
            for n in pending_now:
                if needs_agent[n]:
                    heapq.heappush(ready_agent, (prio[n], n))
                else:
                    start[n] = t
                    finish[n] = t + dur[n]
                    heapq.heappush(events, (finish[n], seq, n))
                    seq += 1
            pending_now.clear()
            complete_due()
            if not pending_now:
                break
        while ready_agent and (n_agents is None or free):
            _, n = heapq.heappop(ready_agent)
            a = heapq.heappop(free) if n_agents is not None else seq
            start[n] = t
            finish[n] = t + dur[n]
            agent[n] = a
            prev_on_agent[n] = last_task.get(a)
            last_task[a] = n
            heapq.heappush(events, (finish[n], seq, n))
            seq += 1
        if not events:
            break
        t = events[0][0]
        complete_due()
    if done != len(order):
        raise Refusal('schedule did not finish every row (a cycle or a dangling edge)')
    makespan = max(finish.values(), default=0.0)
    return Schedule(start, finish, agent, prev_on_agent, makespan,
                    critical_sequence(order, preds, start, finish, prev_on_agent))


def critical_sequence(order, preds, start, finish, prev_on_agent) -> list[str]:
    if not finish:
        return []
    x = max(order, key=lambda n: (finish[n], n))
    chain = []
    seen = set()
    while x is not None and x not in seen:
        chain.append(x)
        seen.add(x)
        s = start[x]
        if s <= EPS:
            break
        p = sorted(q for q in preds[x] if abs(finish[q] - s) <= 1e-7)
        if p:
            x = p[0]
            continue
        y = prev_on_agent.get(x)
        x = y if y is not None and abs(finish[y] - s) <= 1e-7 else None
    return chain


def bottom_levels(order: list[str], succs: dict[str, set[str]], dur: dict[str, float]) -> dict[str, float]:
    bl = {}
    for n in reversed(order):
        bl[n] = dur[n] + max((bl[s] for s in succs[n]), default=0.0)
    return bl


def longest_path(order: list[str], preds: dict[str, set[str]], weight: dict[str, float]) -> float:
    best = {}
    for n in order:
        best[n] = weight[n] + max((best[p] for p in preds[n]), default=0.0)
    return max(best.values(), default=0.0)


def graham_bound(order, preds, dur, needs_agent, n_agents: int) -> float:
    w = sum(dur[n] for n in order if needs_agent[n])
    k = 1 - 1 / n_agents
    lp = longest_path(order, preds, {n: (k * dur[n] if needs_agent[n] else dur[n]) for n in order})
    return w / n_agents + lp


def pert(rng: random.Random, a: float, m: float, b: float) -> float:
    if b - a <= EPS:
        return m
    al = 1 + 4 * (m - a) / (b - a)
    be = 1 + 4 * (b - m) / (b - a)
    return a + (b - a) * rng.betavariate(al, be)


@dataclass
class ModelResult:
    model: str
    finishes: list[float]
    crit_counts: dict[str, int]
    graham_violations: int
    runs: int


def failures_before_pass(rng: random.Random, q: float) -> int:
    if not 0 < q <= 1:
        raise Refusal(f'attempt pass probability {q} is not in (0, 1]')
    f = 0
    while rng.random() >= q:
        f += 1
        if f > 10_000:
            raise Refusal('attempt loop did not end')
    return f


def simulate(g: Graph, model: str, ratios: list[float], n_agents: int | None, runs: int, seed: int,
             attempt_pass: float = 1.0) -> ModelResult:
    if model not in {'calibrated', 'pert'}:
        raise Refusal(f'unknown model {model}')
    rng = random.Random(f'{seed}:{model}:{n_agents}:{attempt_pass}')
    needs = {n: g.est[n].resource == 'agent' for n in g.names}
    likely = {n: (g.est[n].m if g.est[n].resource != 'milestone' else 0.0) for n in g.names}
    bl = bottom_levels(g.names, g.succs, likely)
    prio = {n: (0 if n in g.in_progress else 1, -bl[n], n) for n in g.names}
    finishes = []
    crit: dict[str, int] = dict.fromkeys(g.names, 0)
    viol = 0
    for _ in range(runs):
        dur = {}
        for n in g.names:
            e = g.est[n]
            if e.resource == 'milestone':
                dur[n] = 0.0
            elif e.resource == 'retry':
                dur[n] = sum((e.m * ratios[rng.randrange(len(ratios))]) if model == 'calibrated'
                             else pert(rng, e.a, e.m, e.b) for _ in range(failures_before_pass(rng, attempt_pass)))
            elif e.resource == 'agent' and model == 'calibrated':
                dur[n] = e.m * ratios[rng.randrange(len(ratios))]
            else:
                dur[n] = pert(rng, e.a, e.m, e.b)
        s = list_schedule(g.names, g.preds, g.succs, dur, needs, n_agents, prio)
        finishes.append(s.makespan)
        for n in s.critical:
            crit[n] += 1
        if n_agents is not None and s.makespan > graham_bound(g.names, g.preds, dur, needs, n_agents) + 1e-6:
            viol += 1
    return ModelResult(model, finishes, crit, viol, runs)


def quantile(xs: list[float], q: float) -> float:
    ys = sorted(xs)
    if not ys:
        return float('nan')
    k = min(len(ys) - 1, max(0, math.ceil(q * len(ys)) - 1))
    return ys[k]


# --------------------------------------------------------------------------------------------------- Little's law

M0_EPICS = ('BD-027', 'BD-062', 'BD-063', 'BD-068', 'BD-069', 'BD-074', 'BD-075', 'BD-561', 'BD-603')


def littles_law(rows: dict[str, dict], now: float, days: int = 14) -> dict:
    epic_ids = {r['id'] for r in rows.values() if short(r) in M0_EPICS}
    kids = [r for r in rows.values() if r.get('issue_type') != 'epic' and any(
        d.get('type') == 'parent-child' and d['depends_on_id'] in epic_ids for d in r.get('dependencies') or [])]
    lo = now - days * 86400
    arr = sum(1 for r in kids if lo <= parse_ts(r['created_at']) <= now)
    clo = sum(1 for r in kids if r.get('closed_at') and lo <= parse_ts(r['closed_at']) <= now)
    wip = sum(1 for r in kids if r['status'] in OPEN_LIKE)
    a, c = arr / days, clo / days
    return {'window_days': days, 'arrivals': arr, 'closures': clo, 'arrival_rate': a, 'closure_rate': c,
            'open': wip, 'days_if_arrivals_stop': (wip / c) if c > 0 else None,
            'days_at_current_net_rate': (wip / (c - a)) if c > a else None}


# --------------------------------------------------------------------------------------------------- commands

def cmd_calibrate(args) -> int:
    rows = load_tracker(args.tracker)
    now = parse_ts(args.now) if args.now else time.time()
    exclude = set()
    if args.exclude:
        exclude = {x.strip() for x in pathlib.Path(args.exclude).read_text().split() if x.strip()}
    text, summary = calibrate(rows, now, b3_file(args.tracker), git_rev(), exclude)
    if args.out:
        pathlib.Path(args.out).write_text(text, encoding='utf-8')
    if args.json:
        print(json.dumps(summary, indent=2, sort_keys=True))
    else:
        print(f'n={summary["n"]} median={summary["median"]:.3g} within-estimate={summary["share_within_estimate"]:.2f} '
              f'factor(0.2)={summary["factor_0_2"]} [index {summary["index_0_2"]}] factor(0.1)={summary["factor_0_1"]} '
              f'KM q80={summary["km_q80"]} q90={summary["km_q90"]} (censored {summary["km_censored"]})')
    return 0


def cmd_check(args) -> int:
    t0 = time.time()
    rows = load_tracker(args.tracker)
    est = read_estimates(args.estimates)
    cls = list(csv.DictReader(open(args.classification, encoding='utf-8'), delimiter='\t'))
    problems = check_estimates(est, rows, cls)
    for p in problems:
        print('FAIL', p)
    if not problems:
        build_graph(est, rows)   # raises on a missing estimate or a cycle
        print(f'OK {len(est)} rows; every open exit-required bead has an estimate; the graph is acyclic')
    if args.log and not problems:
        rev, d_est, d_tr = git_rev(), b3_file(args.estimates), b3_file(args.tracker)
        ms = int((time.time() - t0) * 1000)
        lines = [log_line(run=f'fw80-02-estimates-{rev[:12]}', stage='FW-80.02/estimate', fw_bead='FW-80.02',
                          inputs={'estimates': d_est, 'tracker': d_tr}, rev=rev, elapsed_ms=ms, subject=e.name,
                          resource=e.resource, least_h=e.a, likely_h=e.m, most_h=e.b) for e in est]
        pathlib.Path(args.log).write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return 1 if problems else 0


def cmd_blind(args) -> int:
    rows = load_tracker(args.tracker)
    cal = load_calibration(args.calibration)
    f80 = cal['closed_only']['factor_alpha_0_2']
    by_name = {short(r): r for r in rows.values()}
    inside = 0
    out = []
    with open(args.blind, encoding='utf-8') as fh:
        for r in csv.DictReader(fh, delimiter='\t'):
            row = by_name[r['bead']]
            if any(b['id'] == row['id'] for b in cal.get('bead') or []):
                raise Refusal(f'{r["bead"]} is in the calibration set; the blind check needs held-out beads')
            rt, ct = ready_time(row, rows), parse_ts(row['closed_at'])
            actual = (ct - rt) / 3600
            bound = float(r['likely_h']) * f80
            ok = actual <= bound
            inside += ok
            out.append((r['bead'], float(r['likely_h']), bound, actual, ok))
    for b, m, bound, actual, ok in out:
        print(f'{b:10} likely {m:5.1f} h  80% bound {bound:6.1f} h  ready-to-close {actual:7.1f} h  {"inside" if ok else "OUTSIDE"}')
    print(f'{inside} of {len(out)} inside their 80% bound (factor {f80}); at least {math.ceil(0.7 * len(out))} expected')
    return 0


def fmt_h(h: float, now: float) -> str:
    return f'{h:,.0f} h ({iso(now + h * 3600)[:10]})'


def cmd_forecast(args) -> int:
    t0 = time.time()
    rows = load_tracker(args.tracker)
    now = parse_ts(args.now) if args.now else time.time()
    deadline_h = (parse_ts(args.deadline) - now) / 3600
    cal = load_calibration(args.calibration)
    ratios = check_calibration(cal, rows)
    est = read_estimates(args.estimates)
    problems = check_estimates(est, rows, None)
    if problems:
        raise Refusal('estimates fail their check: ' + '; '.join(problems[:5]))
    g = build_graph(est, rows)
    q = args.attempt_pass
    res = {m: simulate(g, m, ratios, args.agents, args.runs, args.seed, q) for m in ('calibrated', 'pert')}

    def brief(r: ModelResult) -> dict:
        return {'p_by_deadline': sum(f <= deadline_h for f in r.finishes) / r.runs,
                'median_h': statistics.median(r.finishes), 'p90_h': quantile(r.finishes, 0.9)}

    sens = {}
    for n in args.sensitivity:
        nn = None if n == 0 else n
        sens['unlimited' if nn is None else str(n)] = brief(
            simulate(g, 'calibrated', ratios, nn, args.sensitivity_runs, args.seed, q))
    stress = {f'{x:g}': brief(simulate(g, 'calibrated', ratios, args.agents, args.sensitivity_runs, args.seed, x))
              for x in args.stress_pass}
    med_ratio = statistics.median(ratios)
    prim = res['calibrated']
    ci = {n: prim.crit_counts[n] / prim.runs for n in g.names}
    ready_now = [n for n in g.names if not g.preds[n] and g.est[n].resource == 'agent']
    staffing = sorted(ready_now, key=lambda n: (-(ci[n] / max(EPS, g.est[n].m * med_ratio)), n))
    out = {
        'now': iso(now), 'deadline': args.deadline, 'deadline_h': deadline_h, 'agents': args.agents,
        'seed': args.seed, 'runs': args.runs, 'rows': len(g.names), 'dropped_closed': g.dropped_closed,
        'in_progress': sorted(g.in_progress), 'calibration_n': len(ratios), 'primary': 'calibrated',
        'attempt_pass': q, 'retry_rows': [n for n in g.names if g.est[n].resource == 'retry'],
        'models': {}, 'sensitivity': sens, 'stress': stress, 'littles_law': littles_law(rows, now),
        'owner_rows': [{'bead': n, 'index': ci[n]} for n in g.names if g.est[n].resource == 'owner'],
        'staffing_order': [{'bead': n, 'criticality': ci[n], 'calibrated_median_h': g.est[n].m * med_ratio,
                            'in_progress': n in g.in_progress} for n in staffing],
    }
    for m, r in res.items():
        crit = sorted(g.names, key=lambda n: (-r.crit_counts[n], n))
        out['models'][m] = {
            'p_by_deadline': sum(f <= deadline_h for f in r.finishes) / r.runs,
            'mean_h': statistics.fmean(r.finishes), 'median_h': statistics.median(r.finishes),
            'p90_h': quantile(r.finishes, 0.9), 'graham_violations': r.graham_violations,
            'top_criticality': [{'bead': n, 'index': r.crit_counts[n] / r.runs} for n in crit[:10]],
        }
    if prim.graham_violations or res['pert'].graham_violations:
        raise Refusal(f'Graham bound violated in {prim.graham_violations + res["pert"].graham_violations} runs')
    if args.json:
        print(json.dumps(out, indent=2, sort_keys=True))
    else:
        for m in ('calibrated', 'pert'):
            x = out['models'][m]
            print(f'{m:10} P(by {args.deadline[:10]})={x["p_by_deadline"]:.3f} median={fmt_h(x["median_h"], now)} '
                  f'p90={fmt_h(x["p90_h"], now)}')
    if args.report:
        pathlib.Path(args.report).write_text(render_report(out, g, est, args, now), encoding='utf-8')
    if args.log:
        rev = git_rev()
        inputs = {'estimates': b3_file(args.estimates), 'calibration': b3_file(args.calibration),
                  'tracker': b3_file(args.tracker), 'seed': f'seed:{args.seed}'}
        ms = int((time.time() - t0) * 1000)
        lines = []
        for m, x in out['models'].items():
            for stat in ('p_by_deadline', 'median_h', 'p90_h', 'mean_h', 'graham_violations'):
                lines.append(log_line(run=f'fw80-03-forecast-s{args.seed}', stage=f'FW-80.03/forecast/{m}/{stat}',
                                      fw_bead='FW-80.03', inputs=inputs, rev=rev, elapsed_ms=ms, model=m,
                                      statistic=stat, value=x[stat], agents=args.agents, runs=args.runs))
        pathlib.Path(args.log).write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return 0


def render_report(out: dict, g: Graph, est: list[Est], args, now: float) -> str:
    c, p = out['models']['calibrated'], out['models']['pert']
    ll = out['littles_law']
    L = []
    w = L.append
    w(f'# M0 finish forecast, {out["now"][:10]} (FW-80.03)\n')
    w(f'Generated by `planning/tools/m0_finish.py` at {out["now"]}: {out["runs"]:,} runs per model, seed {out["seed"]}, '
      f'{out["agents"]} agents, {out["rows"]} rows in the graph, deadline {out["deadline"]}, candidate attempt pass '
      f'probability {out["attempt_pass"]:g} (retry rows: {", ".join(out["retry_rows"]) or "none"}).\n')
    w('| Duration model | P(finish by 28 Jan) | Median finish | 90th percentile |')
    w('|---|---:|---|---|')
    w(f'| **Calibrated (primary)**: likely × a resampled ready-to-close ratio | **{c["p_by_deadline"]:.2f}** | '
      f'{fmt_h(c["median_h"], now)} | {fmt_h(c["p90_h"], now)} |')
    w(f'| PERT(least, likely, most), for comparison | {p["p_by_deadline"]:.2f} | {fmt_h(p["median_h"], now)} | '
      f'{fmt_h(p["p90_h"], now)} |\n')
    ll0 = out['littles_law']
    w('## What this forecast assumes\n')
    w('It is conditional, and its conditions are where the risk is. Read it with the Little\'s law figures below.\n')
    w(f'1. **No new beads join the chain.** The nine M0-exit epics gained {ll0["arrivals"]} beads in the last '
      f'{ll0["window_days"]} days and closed {ll0["closures"]}. The graph holds only today\'s beads.')
    w(f'2. **{out["agents"]} agents work the chain whenever a bead is ready.** In practice agents also work other lanes.')
    w('3. **The candidate\'s runs can start.** rch admits the jobs (on 22 December jobs were refused or queued near '
      'position 82), and either FW-79.10 rules that the remote-test exception covers the refresh or `sbh check` passes '
      '(FW-79.11). The owner rows below wait only for an answer, not for disk.')
    w(f'4. **Failures are modelled only by the retry row**: each candidate attempt passes with probability '
      f'{out["attempt_pass"]:g}. A run bead\'s own estimate assumes its code works at the candidate.')
    w('5. **Owner rows are calendar waits** (sending the three data requests, BD-561.05; the FW-79.10 ruling), drawn '
      'from their PERT ranges in both models.\n')
    owner = [x for x in out.get('owner_rows', [])]
    if owner:
        w('Owner rows on the critical sequence (calibrated model): '
          + ', '.join(f'{x["bead"]} {x["index"]:.2f}' for x in owner) + '.\n')
    w('## Criticality (calibrated model)\n')
    w('Share of runs in which the bead lies on the critical sequence, the chain of dependency and agent hand-offs '
      'that set the finish.\n')
    w('| Bead | Index |\n|---|---:|')
    for x in c['top_criticality']:
        w(f'| {x["bead"]} | {x["index"]:.2f} |')
    w('\n## Staffing order\n')
    w('Ready agent beads, by criticality index over calibrated median duration (Smith\'s ratio rule): the beads that '
      'most often set the finish and are quickest to clear go first.\n')
    w('| Bead | Criticality | Calibrated median | In progress |\n|---|---:|---:|---|')
    for x in out['staffing_order']:
        w(f'| {x["bead"]} | {x["criticality"]:.2f} | {x["calibrated_median_h"]:.1f} h | {"yes" if x["in_progress"] else ""} |')
    w('\n## Agents\n')
    w('Calibrated model with fewer runs. List schedules are not monotone in the agent count (Graham 1969), so each '
      'row is computed, not inferred.\n')
    w('| Agents | P(by 28 Jan) | Median | 90th percentile |\n|---|---:|---|---|')
    for k, v in out['sensitivity'].items():
        w(f'| {k} | {v["p_by_deadline"]:.2f} | {fmt_h(v["median_h"], now)} | {fmt_h(v["p90_h"], now)} |')
    if out.get('stress'):
        w('\n## Candidate attempts\n')
        w('Calibrated model, same agents, by the probability that one candidate attempt passes every run. The bridge '
          'plan\'s figures: 34 gates passing at 0.98 each give 0.50, at 0.95 each 0.17.\n')
        w('| Attempt pass probability | P(by 28 Jan) | Median | 90th percentile |\n|---|---:|---|---|')
        for k, v in out['stress'].items():
            w(f'| {k} | {v["p_by_deadline"]:.2f} | {fmt_h(v["median_h"], now)} | {fmt_h(v["p90_h"], now)} |')
    w('\n## Little\'s law cross-check\n')
    w(f'Over the last {ll["window_days"]} days the nine M0-exit epics gained {ll["arrivals"]} beads and closed '
      f'{ll["closures"]} ({ll["arrival_rate"]:.1f} and {ll["closure_rate"]:.1f} a day); {ll["open"]} are open. '
      + (f'At that closure rate with no arrivals the chain empties in {ll["days_if_arrivals_stop"]:.0f} days; '
         if ll['days_if_arrivals_stop'] else 'Nothing closed in the window; ')
      + (f'at the net rate, in {ll["days_at_current_net_rate"]:.0f} days.' if ll['days_at_current_net_rate']
         else 'at the net rate it does not empty, because arrivals match or exceed closures.') + '\n')
    w('## Checks\n')
    w(f'Graham\'s bound (extended to rows that need no agent) held in every run: {c["graham_violations"]} and '
      f'{p["graham_violations"]} violations. Rows already closed and dropped: {", ".join(out["dropped_closed"]) or "none"}. '
      f'In progress at the start: {", ".join(out["in_progress"]) or "none"}.\n')
    return '\n'.join(L) + '\n'


def main(argv: list[str] | None = None) -> int:
    argv = list(sys.argv[1:] if argv is None else argv)
    self_cap()
    sub = argv[0] if argv and argv[0] in {'calibrate', 'check', 'blind', 'forecast'} else 'forecast'
    if argv and argv[0] == sub:
        argv = argv[1:]
    ap = argparse.ArgumentParser(prog=f'm0_finish.py {sub}')
    ap.add_argument('--tracker', type=pathlib.Path, default=TRACKER)
    ap.add_argument('--now')
    ap.add_argument('--json', action='store_true')
    if sub == 'calibrate':
        ap.add_argument('--out')
        ap.add_argument('--exclude', help='file of tracker ids held out (the blind check)')
    elif sub == 'check':
        ap.add_argument('estimates', type=pathlib.Path)
        ap.add_argument('--classification', type=pathlib.Path, default=CLASSIFICATION)
        ap.add_argument('--log')
    elif sub == 'blind':
        ap.add_argument('blind', type=pathlib.Path)
        ap.add_argument('--calibration', type=pathlib.Path, required=True)
    else:
        ap.add_argument('--estimates', type=pathlib.Path, required=True)
        ap.add_argument('--calibration', type=pathlib.Path, default=ROOT / 'docs/delivery/FW-80/calibration.toml')
        ap.add_argument('--agents', type=int, default=4)
        ap.add_argument('--seed', type=int, required=True)
        ap.add_argument('--runs', type=int, default=10000)
        ap.add_argument('--deadline', default=DEADLINE)
        ap.add_argument('--sensitivity', type=int, nargs='*', default=[2, 4, 6, 0], help='agent counts; 0 = unlimited')
        ap.add_argument('--sensitivity-runs', type=int, default=2000)
        ap.add_argument('--attempt-pass', type=float, default=1.0,
                        help='probability that one candidate attempt passes every run (retry rows)')
        ap.add_argument('--stress-pass', type=float, nargs='*', default=[1.0, 0.5, 0.17])
        ap.add_argument('--report')
        ap.add_argument('--log')
    args = ap.parse_args(argv)
    try:
        return {'calibrate': cmd_calibrate, 'check': cmd_check, 'blind': cmd_blind,
                'forecast': cmd_forecast}[sub](args)
    except Refusal as e:
        print(f'REFUSED: {e}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
