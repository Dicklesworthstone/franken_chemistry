#!/usr/bin/env python3
"""FW-75.08 deterministic refresh-policy simulator on the recorded commit stream.

Replays recorded git history (`TRACE.tsv`) against `registries/gate_inputs.toml` under five
refresh policies (`now`, `quiet`, `certify`, `quiet+certify`, `freeze`), checking four
protocol invariants (I1-I4) on every simulated step:

  I1: no candidate is declared all-green while any of its receipts was voided after its run;
  I2: a receipt's validity never extends past a commit that touches one of its declared paths;
  I3: a freeze never holds an input that no unrefreshed gate declares;
  I4: at most k gate jobs run at once.

Standard library only; run with `python3 -I`. Self-capped at 10 minutes wall time and 4 GiB RSS
(RULE 1.1). Never infers file reads beyond what `registries/gate_inputs.toml` declares.
"""
from __future__ import annotations

import argparse
from dataclasses import dataclass, field
from datetime import datetime, timezone
import heapq
import json
import math
from pathlib import Path
import random
import resource
import subprocess
import sys
import time
import tomllib
from typing import Callable

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE.parent / "records")]
import verify_index as vi  # noqa: E402

SCHEMA_TRACE = "fchem-commit-trace-v1"
SCHEMA_TIMES = "fchem-gate-times-v1"
SCHEMA_START_RULE = "fchem-start-rule-v1"

ALL_POLICIES = ("now", "quiet", "certify", "quiet+certify", "freeze")
DEFAULT_P_GRID_HOURS = (0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0)
DEFAULT_E_GRID_HOURS = (0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0)
DEFAULT_THETA = 0.6
DEFAULT_MIN_N = 20
DEFAULT_FALLBACK_E_HOURS = 2.0
CERTIFY_MAX_RERUN_ROUNDS = 3

MAX_WALL_S = 600.0
MAX_RSS_BYTES = 4 * 1024 * 1024 * 1024
WILSON_Z_90 = 1.6448536269514722  # two-sided 90% Wilson interval


class InvariantError(RuntimeError):
    """Raised immediately when protocol invariants I1-I4 fail on any simulated step."""

    def __init__(self, invariant: str, policy: str, attempt: int, step: int, detail: str) -> None:
        self.invariant = invariant
        self.policy = policy
        self.attempt = attempt
        self.step = step
        self.detail = detail
        super().__init__(
            f"invariant {invariant} violated (policy={policy}, attempt={attempt}, step={step}): {detail}"
        )


class ResourceCapError(RuntimeError):
    """Raised when the simulator hits its 10-minute / 4 GiB self-cap."""


@dataclass(frozen=True)
class Commit:
    index: int
    ts: float  # unix seconds
    sha: str
    paths: tuple[str, ...]


@dataclass
class Receipt:
    gate: str
    run_start: float
    run_end: float
    valid_from: float
    valid_to: float | None = None


@dataclass(frozen=True)
class RunningJob:
    gate: str
    start_ts: float
    end_ts: float
    eval_ts: float
    frozen: bool


@dataclass
class FreezeState:
    active: bool = False
    snapshot_ts: float = 0.0
    unrefreshed: set[str] = field(default_factory=set)
    reserved_inputs: set[str] = field(default_factory=set)


@dataclass(frozen=True)
class StartRuleRow:
    p_hours: float
    e_star_hours: float
    n: int
    k_survive: int
    survival_ratio: float
    wilson_90_lower: float
    status: str  # "ok" or "insufficient"
    fallback_used: bool


@dataclass(frozen=True)
class StartRuleTable:
    theta: float
    min_n: int
    fallback_e_hours: float
    rows: tuple[StartRuleRow, ...]


@dataclass(frozen=True)
class AttemptResult:
    policy: str
    attempt: int
    start_ts: float
    all_green_ts: float
    elapsed_hours: float
    within_24h: bool
    rch_hours: float
    blocked_hours: float
    rounds: int
    steps: int
    candidate_ts: float


@dataclass(frozen=True)
class PolicySummary:
    policy: str
    attempts: int
    share_within_24h: float
    median_time_h: float
    p90_time_h: float
    max_time_h: float
    median_rch_h: float
    p90_rch_h: float
    max_rch_h: float
    median_blocked_h: float
    p90_blocked_h: float
    max_blocked_h: float
    median_rounds: float
    p90_rounds: float
    max_rounds: int


def current_rss_bytes() -> int:
    usage = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    # macOS reports bytes; Linux reports KiB.
    return int(usage) if sys.platform == "darwin" else int(usage) * 1024


def check_resource_cap(started_monotonic: float) -> None:
    elapsed = time.monotonic() - started_monotonic
    if elapsed > MAX_WALL_S:
        raise ResourceCapError(f"simulator exceeded {MAX_WALL_S:.0f}s wall-time cap ({elapsed:.1f}s)")
    rss = current_rss_bytes()
    if rss > MAX_RSS_BYTES:
        raise ResourceCapError(f"simulator exceeded 4 GiB RSS cap ({rss / (1024**3):.2f} GiB)")


def install_cpu_rlimit() -> None:
    try:
        soft, hard = resource.getrlimit(resource.RLIMIT_CPU)
        cap = int(MAX_WALL_S)
        new_soft = cap if soft == resource.RLIM_INFINITY else min(soft, cap)
        new_hard = hard if hard == resource.RLIM_INFINITY else max(new_soft, hard)
        resource.setrlimit(resource.RLIMIT_CPU, (new_soft, new_hard))
    except (OSError, ValueError):
        pass


# ---------------------------------------------------------------------------
# Registry loading and path matching (strictly declared paths, zero inference)
# ---------------------------------------------------------------------------


def load_registry(
    registry_path: Path, expected_digest: str | None = None
) -> tuple[dict[str, tuple[str, ...]], str]:
    """Load `registries/gate_inputs.toml` via `verify_index.parse_gate_inputs` and verify its digest."""
    if not registry_path.is_file():
        raise ValueError(f"registry not found: {registry_path}")
    actual_digest = vi.b3_file(registry_path)
    if expected_digest is not None and actual_digest != expected_digest:
        raise ValueError(
            f"registry digest mismatch: expected {expected_digest}, got {actual_digest} ({registry_path})"
        )
    parsed = vi.parse_gate_inputs(registry_path)
    if not parsed:
        raise ValueError(f"registry {registry_path} contains no gates")
    gate_inputs: dict[str, tuple[str, ...]] = {}
    for gate_id in sorted(parsed):
        decl = parsed[gate_id]
        paths = tuple(sorted({rel for _, rel in decl["inputs"]}))
        gate_inputs[gate_id] = paths
    return gate_inputs, actual_digest


def path_matches_decl(changed_path: str, decl_path: str) -> bool:
    """Match a changed workspace-relative file against one declared registry entry.

    Mirrors `verify_index.compute_exec_digests`: directory entries end with `/` and ignore
    any path component named `receipts` (INV-WEDGE-04); file entries require exact match.
    """
    if decl_path.endswith("/"):
        return changed_path.startswith(decl_path) and "receipts" not in changed_path.split("/")
    return changed_path == decl_path


def commit_touched_inputs(paths: tuple[str, ...], all_decls: set[str]) -> set[str]:
    touched: set[str] = set()
    for decl in all_decls:
        for p in paths:
            if path_matches_decl(p, decl):
                touched.add(decl)
                break
    return touched


def precompute_commit_voids(
    commits: list[Commit], gate_inputs: dict[str, tuple[str, ...]]
) -> tuple[dict[int, frozenset[str]], dict[int, frozenset[str]]]:
    """Map commit.index -> (voided gates, touched declared inputs)."""
    all_decls = {d for decls in gate_inputs.values() for d in decls}
    input_to_gates: dict[str, set[str]] = {d: set() for d in all_decls}
    for g, decls in gate_inputs.items():
        for d in decls:
            input_to_gates[d].add(g)

    commit_gates: dict[int, frozenset[str]] = {}
    commit_decls: dict[int, frozenset[str]] = {}
    for c in commits:
        touched = commit_touched_inputs(c.paths, all_decls)
        voided: set[str] = set()
        for d in touched:
            voided.update(input_to_gates[d])
        commit_decls[c.index] = frozenset(touched)
        commit_gates[c.index] = frozenset(voided)
    return commit_gates, commit_decls


# ---------------------------------------------------------------------------
# Trace I/O (`--emit-trace` and loader)
# ---------------------------------------------------------------------------


def emit_trace_from_git(
    out_path: Path,
    *,
    rev: str = "origin/main",
    since: str | None = None,
    days: int = 14,
) -> tuple[str, int]:
    """Export `git log` commit timestamps and changed paths into a reproducible `TRACE.tsv`."""
    head_sha = subprocess.check_output(
        ["git", "--no-replace-objects", "rev-parse", rev], text=True, timeout=60
    ).strip()
    head_ts = int(
        subprocess.check_output(
            ["git", "--no-replace-objects", "show", "-s", "--format=%ct", head_sha],
            text=True,
            timeout=60,
        ).strip()
    )
    if since is not None:
        since_arg = since
    else:
        since_ts = head_ts - days * 86400
        since_arg = datetime.fromtimestamp(since_ts, tz=timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    raw = subprocess.check_output(
        [
            "git",
            "--no-replace-objects",
            "--literal-pathspecs",
            "log",
            "--first-parent",
            f"--since={since_arg}",
            "--format=COMMIT\t%H\t%ct",
            "--name-only",
            head_sha,
        ],
        text=True,
        timeout=120,
    )
    rows: list[tuple[int, str, list[str]]] = []
    cur: tuple[int, str, list[str]] | None = None
    for line in raw.splitlines():
        if line.startswith("COMMIT\t"):
            _, sha, ts_s = line.split("\t")
            cur = (int(ts_s), sha, [])
            rows.append(cur)
        elif line.strip() and cur is not None:
            cur[2].append(line.strip())
    rows.sort(key=lambda r: (r[0], r[1]))

    out_path.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        f"# schema = {SCHEMA_TRACE}",
        f"# rev = {rev}",
        f"# head_sha = {head_sha}",
        f"# since = {since_arg}",
        "ts\tsha\tpaths",
    ]
    for ts_i, sha, ps in rows:
        uniq = "|".join(sorted(set(ps)))
        lines.append(f"{ts_i}\t{sha}\t{uniq}")
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return vi.b3_file(out_path), len(rows)


def load_trace(trace_path: Path) -> tuple[list[Commit], dict[str, str], str]:
    text = trace_path.read_text(encoding="utf-8")
    meta: dict[str, str] = {}
    commits: list[Commit] = []
    header_seen = False
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if not line:
            continue
        if line.startswith("#"):
            body = line[1:].strip()
            if "=" in body:
                k, v = body.split("=", 1)
                meta[k.strip()] = v.strip()
            continue
        if not header_seen:
            if line != "ts\tsha\tpaths":
                raise ValueError(f"unexpected TRACE.tsv header: {line!r}")
            header_seen = True
            continue
        parts = raw_line.rstrip("\r\n").split("\t")
        if len(parts) < 2 or len(parts) > 3:
            raise ValueError(f"malformed TRACE.tsv row: {raw_line!r}")
        ts_val = float(parts[0])
        sha = parts[1].strip()
        raw_paths = parts[2].strip() if len(parts) == 3 else ""
        paths = tuple(p for p in raw_paths.split("|") if p)
        commits.append(Commit(index=0, ts=ts_val, sha=sha, paths=paths))
    commits.sort(key=lambda c: (c.ts, c.sha))
    indexed = [Commit(index=i, ts=c.ts, sha=c.sha, paths=c.paths) for i, c in enumerate(commits)]
    return indexed, meta, vi.b3_file(trace_path)


# ---------------------------------------------------------------------------
# Gate times loader
# ---------------------------------------------------------------------------


@dataclass(frozen=True)
class TimesConfig:
    source: str
    note: str
    default_seconds: float
    per_gate: dict[str, float]
    jitter_rel: float
    registry_digest: str | None
    digest: str


def load_times(times_path: Path) -> TimesConfig:
    with times_path.open("rb") as f:
        doc = tomllib.load(f)
    source = str(doc.get("source", "synthetic"))
    note = str(doc.get("note", ""))
    default_seconds = float(doc.get("default_seconds", 1200.0))
    if default_seconds <= 0.0:
        raise ValueError(f"default_seconds must be positive, got {default_seconds}")
    per_gate: dict[str, float] = {}
    for g, v in dict(doc.get("gates", {})).items():
        fv = float(v)
        if fv <= 0.0:
            raise ValueError(f"gate time for {g} must be positive, got {fv}")
        per_gate[str(g)] = fv
    jitter_rel = float(doc.get("jitter_rel", 0.0))
    if not (0.0 <= jitter_rel < 1.0):
        raise ValueError(f"jitter_rel must be in [0, 1), got {jitter_rel}")
    reg_digest = doc.get("registry_digest")
    if reg_digest is not None:
        reg_digest = str(reg_digest)
    return TimesConfig(
        source=source,
        note=note,
        default_seconds=default_seconds,
        per_gate=per_gate,
        jitter_rel=jitter_rel,
        registry_digest=reg_digest,
        digest=vi.b3_file(times_path),
    )


def gate_durations_for_attempt(
    gates: list[str], times_cfg: TimesConfig, rng: random.Random
) -> dict[str, float]:
    out: dict[str, float] = {}
    for g in gates:
        base = times_cfg.per_gate.get(g, times_cfg.default_seconds)
        if times_cfg.jitter_rel > 0.0:
            factor = 1.0 + rng.uniform(-times_cfg.jitter_rel, times_cfg.jitter_rel)
            out[g] = max(1.0, base * factor)
        else:
            out[g] = base
    return out


# ---------------------------------------------------------------------------
# A3 quiet-start rule table (`start_rule.toml`)
# ---------------------------------------------------------------------------


def wilson_lower(k: int, n: int, z: float = WILSON_Z_90) -> float:
    if n <= 0:
        return 0.0
    phat = k / n
    z2 = z * z
    denom = 1.0 + z2 / n
    center = phat + z2 / (2.0 * n)
    rad = z * math.sqrt((phat * (1.0 - phat) + z2 / (4.0 * n)) / n)
    return max(0.0, (center - rad) / denom)


def build_start_rule_table(
    voiding_timestamps: list[float],
    *,
    p_grid_hours: tuple[float, ...] = DEFAULT_P_GRID_HOURS,
    e_grid_hours: tuple[float, ...] = DEFAULT_E_GRID_HOURS,
    theta: float = DEFAULT_THETA,
    min_n: int = DEFAULT_MIN_N,
    fallback_e_hours: float = DEFAULT_FALLBACK_E_HOURS,
) -> StartRuleTable:
    ts_sorted = sorted(voiding_timestamps)
    gaps_h = [(ts_sorted[i + 1] - ts_sorted[i]) / 3600.0 for i in range(len(ts_sorted) - 1)]
    rows: list[StartRuleRow] = []
    for p_h in p_grid_hours:
        chosen: StartRuleRow | None = None
        best_e_n = 0
        best_e_k = 0
        best_ratio = 0.0
        for e_h in e_grid_hours:
            n = sum(1 for g in gaps_h if g >= e_h)
            k_surv = sum(1 for g in gaps_h if g >= e_h + p_h)
            ratio = (k_surv / n) if n > 0 else 0.0
            if e_h == fallback_e_hours:
                best_e_n, best_e_k, best_ratio = n, k_surv, ratio
            if n >= min_n and ratio >= theta:
                chosen = StartRuleRow(
                    p_hours=p_h,
                    e_star_hours=e_h,
                    n=n,
                    k_survive=k_surv,
                    survival_ratio=round(ratio, 6),
                    wilson_90_lower=round(wilson_lower(k_surv, n), 6),
                    status="ok",
                    fallback_used=False,
                )
                break
        if chosen is None:
            rows.append(
                StartRuleRow(
                    p_hours=p_h,
                    e_star_hours=fallback_e_hours,
                    n=best_e_n,
                    k_survive=best_e_k,
                    survival_ratio=round(best_ratio, 6),
                    wilson_90_lower=round(wilson_lower(best_e_k, best_e_n), 6),
                    status="insufficient",
                    fallback_used=True,
                )
            )
        else:
            rows.append(chosen)
    return StartRuleTable(
        theta=theta,
        min_n=min_n,
        fallback_e_hours=fallback_e_hours,
        rows=tuple(rows),
    )


def write_start_rule_toml(
    path: Path, table: StartRuleTable, *, trace_digest: str, registry_digest: str
) -> str:
    lines = [
        f"# A3 quiet-start guard table (FW-75.08; bridge plan §11.3).",
        f'schema = "{SCHEMA_START_RULE}"',
        f'trace_digest = "{trace_digest}"',
        f'registry_digest = "{registry_digest}"',
        f"theta = {table.theta}",
        f"min_n = {table.min_n}",
        f"fallback_e_hours = {table.fallback_e_hours}",
        "",
    ]
    for r in table.rows:
        lines.extend(
            [
                "[[row]]",
                f"p_hours = {r.p_hours}",
                f"e_star_hours = {r.e_star_hours}",
                f"n = {r.n}",
                f"k_survive = {r.k_survive}",
                f"survival_ratio = {r.survival_ratio:.6f}",
                f"wilson_90_lower = {r.wilson_90_lower:.6f}",
                f'status = "{r.status}"',
                f"fallback_used = {'true' if r.fallback_used else 'false'}",
                "",
            ]
        )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines), encoding="utf-8")
    return vi.b3_file(path)


def load_start_rule_toml(path: Path) -> StartRuleTable:
    with path.open("rb") as f:
        doc = tomllib.load(f)
    theta = float(doc.get("theta", DEFAULT_THETA))
    min_n = int(doc.get("min_n", DEFAULT_MIN_N))
    fallback = float(doc.get("fallback_e_hours", DEFAULT_FALLBACK_E_HOURS))
    rows = []
    for r in doc.get("row", []):
        n = int(r["n"])
        status = str(r.get("status", "ok" if n >= min_n else "insufficient"))
        fb = bool(r.get("fallback_used", n < min_n or status != "ok"))
        rows.append(
            StartRuleRow(
                p_hours=float(r["p_hours"]),
                e_star_hours=float(r["e_star_hours"]),
                n=n,
                k_survive=int(r.get("k_survive", 0)),
                survival_ratio=float(r.get("survival_ratio", 0.0)),
                wilson_90_lower=float(r.get("wilson_90_lower", 0.0)),
                status=status,
                fallback_used=fb,
            )
        )
    rows.sort(key=lambda x: x.p_hours)
    return StartRuleTable(theta=theta, min_n=min_n, fallback_e_hours=fallback, rows=tuple(rows))


def lookup_quiet_age_seconds(table: StartRuleTable, p_seconds: float) -> float:
    """Look up e*(p) in seconds, applying the 2-hour fallback when n < min_n or status != 'ok'."""
    p_h = p_seconds / 3600.0
    if not table.rows:
        return table.fallback_e_hours * 3600.0
    chosen = table.rows[-1]
    for r in table.rows:
        if r.p_hours >= p_h - 1e-12:
            chosen = r
            break
    if chosen.n < table.min_n or chosen.status != "ok" or chosen.fallback_used:
        return table.fallback_e_hours * 3600.0
    return chosen.e_star_hours * 3600.0


# ---------------------------------------------------------------------------
# Scheduling orders: longest-first (FW-75.05) and Sidney freeze_order (§10.2)
# ---------------------------------------------------------------------------


def longest_first_order(gates: list[str], durations: dict[str, float]) -> list[str]:
    return sorted(gates, key=lambda g: (-durations[g], g))


def estimate_makespan_seconds(
    gates: list[str], durations: dict[str, float], k: int
) -> float:
    if not gates:
        return 0.0
    ordered = longest_first_order(gates, durations)
    runners = [0.0] * max(1, k)
    heapq.heapify(runners)
    for g in ordered:
        t = heapq.heappop(runners)
        heapq.heappush(runners, t + durations[g])
    return max(runners)


def compute_input_edit_rates(
    commits: list[Commit], commit_decls: dict[int, frozenset[str]]
) -> dict[str, float]:
    """Edit rate r_f (voiding commits per week touching input f)."""
    if len(commits) >= 2:
        span_weeks = max((commits[-1].ts - commits[0].ts) / (7.0 * 86400.0), 1.0 / 7.0)
    else:
        span_weeks = 1.0
    counts: dict[str, int] = {}
    for c in commits:
        for d in commit_decls[c.index]:
            counts[d] = counts.get(d, 0) + 1
    return {d: cnt / span_weeks for d, cnt in counts.items()}


def freeze_order(
    unrefreshed: list[str],
    gate_inputs: dict[str, tuple[str, ...]],
    durations: dict[str, float],
    edit_rates: dict[str, float],
) -> list[str]:
    """Greedy Sidney / Smith-ratio freeze order (bridge plan §10.2).

    Repeatedly selects the subset of remaining gates D(f) whose completion releases the highest
    edit rate per hour of run time, ordering gates inside each selected subset longest-first.
    """
    remaining = set(unrefreshed)
    ordered: list[str] = []
    while remaining:
        active_inputs = {d for g in remaining for d in gate_inputs[g]}
        input_deps: dict[str, frozenset[str]] = {
            d: frozenset(g for g in remaining if d in gate_inputs[g]) for d in active_inputs
        }
        # Candidate subsets: each unique dependency closure D(f) for inputs with positive rate,
        # plus singletons so zero-rate gates fall back to longest-first.
        candidates: set[frozenset[str]] = set()
        for d, deps in input_deps.items():
            if edit_rates.get(d, 0.0) > 0.0:
                candidates.add(deps)
        if not candidates:
            ordered.extend(longest_first_order(list(remaining), durations))
            break
        best_subset: frozenset[str] | None = None
        best_key: tuple[float, float, float, tuple[str, ...]] | None = None
        for subset in candidates:
            released_rate = sum(
                edit_rates.get(d, 0.0) for d, deps in input_deps.items() if deps <= subset
            )
            total_time_h = sum(durations[g] for g in subset) / 3600.0
            ratio = released_rate / total_time_h if total_time_h > 0.0 else 0.0
            longest = max(durations[g] for g in subset)
            key = (ratio, released_rate, longest, tuple(sorted(subset)))
            if best_key is None or key > best_key:
                best_key = key
                best_subset = subset
        assert best_subset is not None
        ordered.extend(longest_first_order(list(best_subset), durations))
        remaining -= best_subset
    return ordered


# ---------------------------------------------------------------------------
# Protocol invariants I1-I4 checked on every simulated step
# ---------------------------------------------------------------------------


def check_step_invariants(
    *,
    policy: str,
    attempt: int,
    step: int,
    k: int,
    all_gates: tuple[str, ...],
    gate_inputs: dict[str, tuple[str, ...]],
    running: list[RunningJob],
    receipts: dict[str, Receipt],
    freeze: FreezeState,
    applied_commits: list[Commit],
    commit_gates: dict[int, frozenset[str]],
    all_green_candidate: float | None = None,
) -> None:
    # I4: at most k gate jobs run at once.
    if len(running) > k:
        raise InvariantError(
            "I4", policy, attempt, step, f"{len(running)} concurrent jobs exceeds runner cap k={k}"
        )

    # I3: a freeze never holds an input that no unrefreshed gate declares.
    if freeze.active:
        required_inputs = {d for g in freeze.unrefreshed for d in gate_inputs[g]}
        stale = sorted(freeze.reserved_inputs - required_inputs)
        if stale:
            raise InvariantError(
                "I3",
                policy,
                attempt,
                step,
                f"freeze still holds {len(stale)} released input(s): {stale[:3]}",
            )

    # I2: a receipt's validity never extends past a commit that touches one of its declared paths.
    for gate, rec in receipts.items():
        for c in applied_commits:
            if c.ts > rec.valid_from and gate in commit_gates[c.index]:
                if rec.valid_to is None or rec.valid_to > c.ts:
                    raise InvariantError(
                        "I2",
                        policy,
                        attempt,
                        step,
                        f"receipt for {gate} (valid_from={rec.valid_from}, valid_to={rec.valid_to}) "
                        f"extends past voiding commit {c.sha[:8]} at {c.ts}",
                    )
                break

    # I1: no candidate is declared all-green while any of its receipts was voided after its run.
    if all_green_candidate is not None:
        for gate in all_gates:
            rec = receipts.get(gate)
            if rec is None:
                raise InvariantError(
                    "I1", policy, attempt, step, f"all-green candidate missing receipt for {gate}"
                )
            if rec.valid_from > all_green_candidate:
                raise InvariantError(
                    "I1",
                    policy,
                    attempt,
                    step,
                    f"receipt for {gate} valid_from={rec.valid_from} > candidate={all_green_candidate}",
                )
            if rec.valid_to is not None and rec.valid_to <= all_green_candidate:
                raise InvariantError(
                    "I1",
                    policy,
                    attempt,
                    step,
                    f"receipt for {gate} was voided at {rec.valid_to} <= candidate={all_green_candidate}",
                )
            for c in applied_commits:
                if rec.valid_from < c.ts <= all_green_candidate and gate in commit_gates[c.index]:
                    raise InvariantError(
                        "I1",
                        policy,
                        attempt,
                        step,
                        f"receipt for {gate} (valid_from={rec.valid_from}) voided by commit "
                        f"{c.sha[:8]} at {c.ts} <= candidate={all_green_candidate}",
                    )


# ---------------------------------------------------------------------------
# Single-attempt simulation engine
# ---------------------------------------------------------------------------


def _next_quiet_start(
    now: float,
    required_quiet_s: float,
    voiding_commits: list[Commit],
) -> float:
    """Earliest t >= now such that no voiding commit lies in (t - required_quiet_s, t]."""
    if required_quiet_s <= 0.0:
        return now
    t = now
    # Find latest voiding commit at or before t.
    idx = 0
    n = len(voiding_commits)
    while idx < n and voiding_commits[idx].ts <= t:
        idx += 1
    last_void = voiding_commits[idx - 1].ts if idx > 0 else float("-inf")
    while True:
        target = max(t, last_void + required_quiet_s)
        # Check if any voiding commit arrives in (t, target].
        if idx < n and voiding_commits[idx].ts <= target:
            last_void = voiding_commits[idx].ts
            t = last_void
            idx += 1
        else:
            return target


def simulate_attempt(
    *,
    policy: str,
    attempt: int,
    start_ts: float,
    all_gates: tuple[str, ...],
    gate_inputs: dict[str, tuple[str, ...]],
    durations: dict[str, float],
    k: int,
    commits: list[Commit],
    commit_gates: dict[int, frozenset[str]],
    commit_decls: dict[int, frozenset[str]],
    edit_rates: dict[str, float],
    start_rule: StartRuleTable,
    started_monotonic: float,
    fault: str | None = None,
) -> AttemptResult:
    """Simulate one refresh attempt under `policy` starting from opportunity `start_ts`.

    `fault` is exclusively for unit/planted-defect tests (`"I1"`, `"I2"`, `"I3"`, `"I4"`).
    """
    if policy not in ALL_POLICIES:
        raise ValueError(f"unknown policy: {policy}")

    voiding_commits = [c for c in commits if commit_gates[c.index]]
    full_makespan_s = estimate_makespan_seconds(list(all_gates), durations, k)
    quiet_wait_s = (
        lookup_quiet_age_seconds(start_rule, full_makespan_s)
        if policy in ("quiet", "quiet+certify")
        else 0.0
    )

    step = 0
    rounds = 0
    rch_seconds = 0.0
    blocked_seconds = 0.0

    # Commits already on main strictly before or at start_ts.
    next_commit_idx = 0
    while next_commit_idx < len(commits) and commits[next_commit_idx].ts <= start_ts:
        next_commit_idx += 1
    applied_commits: list[Commit] = list(commits[:next_commit_idx])

    receipts: dict[str, Receipt] = {}
    running: list[RunningJob] = []
    freeze = FreezeState()
    now = start_ts

    def apply_commit(c: Commit, land_ts: float) -> None:
        nonlocal step
        landed = Commit(index=c.index, ts=land_ts, sha=c.sha, paths=c.paths)
        applied_commits.append(landed)
        if fault != "I2":
            for g in commit_gates[c.index]:
                rec = receipts.get(g)
                if rec is not None and rec.valid_to is None and land_ts > rec.valid_from:
                    rec.valid_to = land_ts
        step += 1
        if step % 100 == 0:
            check_resource_cap(started_monotonic)
        check_step_invariants(
            policy=policy,
            attempt=attempt,
            step=step,
            k=k,
            all_gates=all_gates,
            gate_inputs=gate_inputs,
            running=running,
            receipts=receipts,
            freeze=freeze,
            applied_commits=applied_commits,
            commit_gates=commit_gates,
        )

    def advance_commits_up_to(target_ts: float) -> None:
        nonlocal next_commit_idx
        while next_commit_idx < len(commits) and commits[next_commit_idx].ts <= target_ts:
            c = commits[next_commit_idx]
            next_commit_idx += 1
            apply_commit(c, c.ts)

    def run_unfrozen_round(gates_to_run: list[str], round_start: float) -> float:
        nonlocal step, rch_seconds, next_commit_idx
        advance_commits_up_to(round_start)
        queue = longest_first_order(gates_to_run, durations)
        t = round_start
        held_running = running

        def dispatch(at_ts: float) -> None:
            nonlocal step, rch_seconds
            cap = k + 1 if fault == "I4" else k
            while queue and len(held_running) < cap:
                g = queue.pop(0)
                dur = durations[g]
                rch_seconds += dur
                held_running.append(
                    RunningJob(
                        gate=g,
                        start_ts=at_ts,
                        end_ts=at_ts + dur,
                        eval_ts=round_start,
                        frozen=False,
                    )
                )
                step += 1
                if step % 100 == 0:
                    check_resource_cap(started_monotonic)
                check_step_invariants(
                    policy=policy,
                    attempt=attempt,
                    step=step,
                    k=k,
                    all_gates=all_gates,
                    gate_inputs=gate_inputs,
                    running=held_running,
                    receipts=receipts,
                    freeze=freeze,
                    applied_commits=applied_commits,
                    commit_gates=commit_gates,
                )

        dispatch(t)
        while held_running:
            next_job_end = min(j.end_ts for j in held_running)
            next_c_ts = (
                commits[next_commit_idx].ts if next_commit_idx < len(commits) else float("inf")
            )
            if next_c_ts <= next_job_end:
                c = commits[next_commit_idx]
                next_commit_idx += 1
                t = c.ts
                apply_commit(c, c.ts)
            else:
                t = next_job_end
                finished = [j for j in held_running if j.end_ts <= t + 1e-12]
                held_running[:] = [j for j in held_running if j.end_ts > t + 1e-12]
                for job in sorted(finished, key=lambda x: x.gate):
                    # Check if any already-applied commit after job.eval_ts voided this gate.
                    void_ts: float | None = None
                    if fault != "I2":
                        for ac in applied_commits:
                            if ac.ts > job.eval_ts and job.gate in commit_gates[ac.index]:
                                void_ts = ac.ts
                                break
                    receipts[job.gate] = Receipt(
                        gate=job.gate,
                        run_start=job.start_ts,
                        run_end=job.end_ts,
                        valid_from=job.eval_ts,
                        valid_to=void_ts,
                    )
                    step += 1
                    if step % 100 == 0:
                        check_resource_cap(started_monotonic)
                    check_step_invariants(
                        policy=policy,
                        attempt=attempt,
                        step=step,
                        k=k,
                        all_gates=all_gates,
                        gate_inputs=gate_inputs,
                        running=held_running,
                        receipts=receipts,
                        freeze=freeze,
                        applied_commits=applied_commits,
                        commit_gates=commit_gates,
                    )
                dispatch(t)
        return t

    def run_frozen_round(gates_to_run: list[str], freeze_start: float) -> tuple[float, float]:
        """Run `gates_to_run` under a freeze at snapshot `freeze_start`, returning (end_ts, candidate_ts)."""
        nonlocal step, rch_seconds, blocked_seconds, next_commit_idx
        advance_commits_up_to(freeze_start)
        queue = freeze_order(gates_to_run, gate_inputs, durations, edit_rates)
        freeze.active = True
        freeze.snapshot_ts = freeze_start
        freeze.unrefreshed = set(gates_to_run)
        freeze.reserved_inputs = {d for g in freeze.unrefreshed for d in gate_inputs[g]}
        held_commits: list[Commit] = []

        step += 1
        check_step_invariants(
            policy=policy,
            attempt=attempt,
            step=step,
            k=k,
            all_gates=all_gates,
            gate_inputs=gate_inputs,
            running=running,
            receipts=receipts,
            freeze=freeze,
            applied_commits=applied_commits,
            commit_gates=commit_gates,
        )

        t = freeze_start

        def dispatch(at_ts: float) -> None:
            nonlocal step, rch_seconds
            cap = k + 1 if fault == "I4" else k
            while queue and len(running) < cap:
                g = queue.pop(0)
                dur = durations[g]
                rch_seconds += dur
                running.append(
                    RunningJob(
                        gate=g,
                        start_ts=at_ts,
                        end_ts=at_ts + dur,
                        eval_ts=freeze_start,
                        frozen=True,
                    )
                )
                step += 1
                if step % 100 == 0:
                    check_resource_cap(started_monotonic)
                check_step_invariants(
                    policy=policy,
                    attempt=attempt,
                    step=step,
                    k=k,
                    all_gates=all_gates,
                    gate_inputs=gate_inputs,
                    running=running,
                    receipts=receipts,
                    freeze=freeze,
                    applied_commits=applied_commits,
                    commit_gates=commit_gates,
                )

        def release_eligible_commits(at_ts: float) -> None:
            nonlocal blocked_seconds
            still_held: list[Commit] = []
            for hc in held_commits:
                if commit_decls[hc.index] & freeze.reserved_inputs:
                    still_held.append(hc)
                else:
                    blocked_seconds += max(0.0, at_ts - hc.ts)
                    # Commit lands strictly after freeze_start so it never voids snapshot_ts.
                    apply_commit(hc, max(at_ts, freeze_start + 1e-6))
            held_commits[:] = still_held

        dispatch(t)
        while running:
            next_job_end = min(j.end_ts for j in running)
            next_c_ts = (
                commits[next_commit_idx].ts if next_commit_idx < len(commits) else float("inf")
            )
            if next_c_ts <= next_job_end:
                c = commits[next_commit_idx]
                next_commit_idx += 1
                t = c.ts
                if commit_decls[c.index] & freeze.reserved_inputs:
                    held_commits.append(c)
                else:
                    # Non-reserved commit does not block and lands strictly after freeze_start.
                    apply_commit(c, max(c.ts, freeze_start + 1e-6))
            else:
                t = next_job_end
                finished = [j for j in running if j.end_ts <= t + 1e-12]
                running[:] = [j for j in running if j.end_ts > t + 1e-12]
                for job in sorted(finished, key=lambda x: x.gate):
                    receipts[job.gate] = Receipt(
                        gate=job.gate,
                        run_start=job.start_ts,
                        run_end=job.end_ts,
                        valid_from=freeze_start,
                        valid_to=None,
                    )
                    freeze.unrefreshed.discard(job.gate)
                    if fault != "I3":
                        freeze.reserved_inputs = {
                            d for g in freeze.unrefreshed for d in gate_inputs[g]
                        }
                    step += 1
                    if step % 100 == 0:
                        check_resource_cap(started_monotonic)
                    check_step_invariants(
                        policy=policy,
                        attempt=attempt,
                        step=step,
                        k=k,
                        all_gates=all_gates,
                        gate_inputs=gate_inputs,
                        running=running,
                        receipts=receipts,
                        freeze=freeze,
                        applied_commits=applied_commits,
                        commit_gates=commit_gates,
                    )
                release_eligible_commits(t)
                dispatch(t)

        # All frozen gates are refreshed; release any remaining held commits and clear freeze.
        if fault != "I3":
            freeze.reserved_inputs.clear()
        release_eligible_commits(t)
        freeze.active = False
        return t, freeze_start

    def fresh_at(cand_ts: float) -> set[str]:
        fresh: set[str] = set()
        for g in all_gates:
            rec = receipts.get(g)
            if (
                rec is not None
                and rec.valid_from <= cand_ts
                and (rec.valid_to is None or rec.valid_to > cand_ts)
            ):
                fresh.add(g)
        return fresh

    # ---- Policy dispatch ----
    if policy == "freeze":
        rounds = 1
        end_ts, cand_ts = run_frozen_round(list(all_gates), now)
    elif policy in ("now", "quiet"):
        while True:
            if policy == "quiet":
                now = _next_quiet_start(now, quiet_wait_s, voiding_commits)
                advance_commits_up_to(now)
            rounds += 1
            now = run_unfrozen_round(list(all_gates), now)
            cand_ts = now
            missing = [g for g in all_gates if g not in fresh_at(cand_ts)]
            if not missing or fault == "I1":
                end_ts = now
                break
            if rounds > 500:
                raise RuntimeError(f"policy {policy} exceeded 500 rounds without convergence")
    else:
        # `certify` or `quiet+certify` (bridge plan §11.3 A2 + A3):
        # Round 0 runs all gates; up to CERTIFY_MAX_RERUN_ROUNDS (3) rerun only voided gates;
        # if a round needs > half the gates rerun or voided gates remain after round 3, freeze the rest.
        if policy == "quiet+certify":
            now = _next_quiet_start(now, quiet_wait_s, voiding_commits)
            advance_commits_up_to(now)
        rounds = 1
        now = run_unfrozen_round(list(all_gates), now)
        cand_ts = now
        rerun_round = 0
        while True:
            missing = [g for g in all_gates if g not in fresh_at(cand_ts)]
            if not missing or fault == "I1":
                end_ts = now
                break
            if rerun_round >= CERTIFY_MAX_RERUN_ROUNDS or len(missing) > len(all_gates) / 2.0:
                rounds += 1
                # Freeze only the remaining unrefreshed gates at snapshot `now`;
                # already-fresh gates remain valid at `now` because no commit lands <= `now`.
                end_ts, cand_ts = run_frozen_round(missing, now)
                break
            rerun_round += 1
            rounds += 1
            now = run_unfrozen_round(missing, now)
            cand_ts = now

    # Final I1 check on declared all-green candidate.
    step += 1
    check_step_invariants(
        policy=policy,
        attempt=attempt,
        step=step,
        k=k,
        all_gates=all_gates,
        gate_inputs=gate_inputs,
        running=running,
        receipts=receipts,
        freeze=freeze,
        applied_commits=applied_commits,
        commit_gates=commit_gates,
        all_green_candidate=cand_ts,
    )
    elapsed_h = (end_ts - start_ts) / 3600.0
    return AttemptResult(
        policy=policy,
        attempt=attempt,
        start_ts=start_ts,
        all_green_ts=end_ts,
        elapsed_hours=elapsed_h,
        within_24h=(elapsed_h <= 24.0 + 1e-12),
        rch_hours=rch_seconds / 3600.0,
        blocked_hours=blocked_seconds / 3600.0,
        rounds=rounds,
        steps=step,
        candidate_ts=cand_ts,
    )


# ---------------------------------------------------------------------------
# Multi-attempt driver, summary stats, winner selection, and §56.0 logging
# ---------------------------------------------------------------------------


def percentile(values: list[float], pct: float) -> float:
    if not values:
        return 0.0
    s = sorted(values)
    idx = max(0, min(len(s) - 1, math.ceil((pct / 100.0) * len(s)) - 1))
    return s[idx]


def median(values: list[float]) -> float:
    if not values:
        return 0.0
    s = sorted(values)
    n = len(s)
    mid = n // 2
    if n % 2 == 1:
        return s[mid]
    return 0.5 * (s[mid - 1] + s[mid])


def summarize_policy(policy: str, results: list[AttemptResult]) -> PolicySummary:
    times = [r.elapsed_hours for r in results]
    rchs = [r.rch_hours for r in results]
    blks = [r.blocked_hours for r in results]
    rnds = [float(r.rounds) for r in results]
    within = sum(1 for r in results if r.within_24h)
    return PolicySummary(
        policy=policy,
        attempts=len(results),
        share_within_24h=(within / len(results)) if results else 0.0,
        median_time_h=median(times),
        p90_time_h=percentile(times, 90.0),
        max_time_h=max(times) if times else 0.0,
        median_rch_h=median(rchs),
        p90_rch_h=percentile(rchs, 90.0),
        max_rch_h=max(rchs) if rchs else 0.0,
        median_blocked_h=median(blks),
        p90_blocked_h=percentile(blks, 90.0),
        max_blocked_h=max(blks) if blks else 0.0,
        median_rounds=median(rnds),
        p90_rounds=percentile(rnds, 90.0),
        max_rounds=max((r.rounds for r in results), default=0),
    )


def choose_winner(summaries: list[PolicySummary]) -> tuple[str, str]:
    """FW-75.08 step 5 stated selection rule.

    Least median time to all-green among policies with zero blocked peer hours (reaching
    all-green within 24 h in >= 90% of attempts); if none reaches 90% with zero blocked hours,
    the policy with the fewest blocked hours that does.
    """
    zero_block_90 = [
        s for s in summaries if s.max_blocked_h == 0.0 and s.share_within_24h >= 0.90
    ]
    if zero_block_90:
        w = min(zero_block_90, key=lambda s: (s.median_time_h, s.median_rch_h, s.policy))
        return (
            w.policy,
            f"least median time to all-green ({w.median_time_h:.2f} h) among policies with zero "
            f"blocked peer hours and >= 90% all-green within 24 h ({w.share_within_24h*100:.1f}%)",
        )
    any_90 = [s for s in summaries if s.share_within_24h >= 0.90]
    if any_90:
        w = min(
            any_90,
            key=lambda s: (s.median_blocked_h, s.max_blocked_h, s.median_time_h, s.policy),
        )
        return (
            w.policy,
            f"no zero-block policy reached >= 90% within 24 h; fewest blocked peer hours "
            f"(median {w.median_blocked_h:.2f} h, max {w.max_blocked_h:.2f} h) among policies "
            f"with >= 90% all-green within 24 h ({w.share_within_24h*100:.1f}%)",
        )
    w = max(summaries, key=lambda s: (s.share_within_24h, -s.median_blocked_h, -s.median_time_h))
    return (
        w.policy,
        f"no policy reached 90% within 24 h; highest 24 h share ({w.share_within_24h*100:.1f}%)",
    )


def start_opportunities(commits: list[Commit], stride_hours: float = 6.0) -> list[float]:
    if not commits:
        return [0.0]
    t0 = commits[0].ts
    t_end = commits[-1].ts
    stride_s = stride_hours * 3600.0
    # Prefer full 24h windows inside the trace; fall back to [t0, t_end) for short synthetic traces.
    cutoff = t_end - 24.0 * 3600.0 if (t_end - t0) >= 24.0 * 3600.0 else t_end
    if cutoff <= t0:
        return [t0]
    out: list[float] = []
    t = t0
    while t <= cutoff + 1e-9:
        out.append(t)
        t += stride_s
    return out


def run_simulation(
    *,
    commits: list[Commit],
    gate_inputs: dict[str, tuple[str, ...]],
    times_cfg: TimesConfig,
    k: int,
    seed: int,
    policies: tuple[str, ...] = ALL_POLICIES,
    start_rule: StartRuleTable | None = None,
    stride_hours: float = 6.0,
    trace_digest: str = "",
    registry_digest: str = "",
) -> dict:
    started_monotonic = time.monotonic()
    if k < 1:
        raise ValueError(f"k must be >= 1, got {k}")
    all_gates = tuple(sorted(gate_inputs))
    commit_gates, commit_decls = precompute_commit_voids(commits, gate_inputs)
    edit_rates = compute_input_edit_rates(commits, commit_decls)
    voiding_ts = [c.ts for c in commits if commit_gates[c.index]]
    rule = start_rule if start_rule is not None else build_start_rule_table(voiding_ts)
    opps = start_opportunities(commits, stride_hours=stride_hours)

    all_attempts: list[AttemptResult] = []
    summaries: list[PolicySummary] = []

    for pol in policies:
        pol_results: list[AttemptResult] = []
        for idx, opp_ts in enumerate(opps):
            check_resource_cap(started_monotonic)
            rng = random.Random(f"{seed}:{pol}:{idx}")
            durs = gate_durations_for_attempt(list(all_gates), times_cfg, rng)
            res = simulate_attempt(
                policy=pol,
                attempt=idx,
                start_ts=opp_ts,
                all_gates=all_gates,
                gate_inputs=gate_inputs,
                durations=durs,
                k=k,
                commits=commits,
                commit_gates=commit_gates,
                commit_decls=commit_decls,
                edit_rates=edit_rates,
                start_rule=rule,
                started_monotonic=started_monotonic,
            )
            pol_results.append(res)
            all_attempts.append(res)
        summaries.append(summarize_policy(pol, pol_results))

    winner, winner_reason = choose_winner(summaries)
    canonical_payload = {
        "schema": "fchem-fw75-08-simulation-v1",
        "seed": seed,
        "k": k,
        "stride_hours": stride_hours,
        "trace_digest": trace_digest,
        "registry_digest": registry_digest,
        "times_digest": times_cfg.digest,
        "times_source": times_cfg.source,
        "gate_count": len(all_gates),
        "commit_count": len(commits),
        "voiding_commit_count": len(voiding_ts),
        "attempt_count": len(opps),
        "winner": winner,
        "winner_reason": winner_reason,
        "summaries": [
            {
                "policy": s.policy,
                "attempts": s.attempts,
                "share_within_24h": round(s.share_within_24h, 6),
                "median_time_h": round(s.median_time_h, 6),
                "p90_time_h": round(s.p90_time_h, 6),
                "max_time_h": round(s.max_time_h, 6),
                "median_rch_h": round(s.median_rch_h, 6),
                "p90_rch_h": round(s.p90_rch_h, 6),
                "max_rch_h": round(s.max_rch_h, 6),
                "median_blocked_h": round(s.median_blocked_h, 6),
                "p90_blocked_h": round(s.p90_blocked_h, 6),
                "max_blocked_h": round(s.max_blocked_h, 6),
                "median_rounds": round(s.median_rounds, 6),
                "p90_rounds": round(s.p90_rounds, 6),
                "max_rounds": s.max_rounds,
            }
            for s in summaries
        ],
        "attempts": [
            {
                "policy": a.policy,
                "attempt": a.attempt,
                "start": round(a.start_ts, 3),
                "all_green_at": round(a.all_green_ts, 3),
                "elapsed_hours": round(a.elapsed_hours, 6),
                "within_24h": a.within_24h,
                "rch_hours": round(a.rch_hours, 6),
                "blocked_hours": round(a.blocked_hours, 6),
                "rounds": a.rounds,
            }
            for a in all_attempts
        ],
    }
    output_digest = vi.b3_bytes(
        json.dumps(canonical_payload, sort_keys=True, separators=(",", ":")).encode("utf-8")
    )
    return {
        "payload": canonical_payload,
        "output_digest": output_digest,
        "summaries": summaries,
        "attempts": all_attempts,
        "start_rule": rule,
        "elapsed_ms": int((time.monotonic() - started_monotonic) * 1000),
    }


def format_summary_table(summaries: list[PolicySummary]) -> str:
    lines = [
        "| Policy | Attempts | <=24h | Med time (h) | P90 time (h) | Max time (h) | Med rch (h) | P90 rch (h) | Med blocked (h) | P90 blocked (h) | Max blocked (h) | Med/P90/Max rounds |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|",
    ]
    for s in summaries:
        lines.append(
            f"| `{s.policy}` | {s.attempts} | {s.share_within_24h*100:.1f}% | "
            f"{s.median_time_h:.2f} | {s.p90_time_h:.2f} | {s.max_time_h:.2f} | "
            f"{s.median_rch_h:.2f} | {s.p90_rch_h:.2f} | "
            f"{s.median_blocked_h:.2f} | {s.p90_blocked_h:.2f} | {s.max_blocked_h:.2f} | "
            f"{s.median_rounds:.1f} / {s.p90_rounds:.1f} / {s.max_rounds} |"
        )
    return "\n".join(lines)


def emit_jsonl(
    out_path: Path,
    *,
    result: dict,
    git_rev: str,
    trace_digest: str,
    registry_digest: str,
    times_digest: str,
    start_rule_digest: str | None,
    seed: int,
    k: int,
    ts_utc: str,
) -> str:
    """Write one §56.0-conformant JSON line per policy and attempt (passing `xtask check-log`)."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    run_id = f"fw75-08-sim-s{seed}-k{k}"
    rss_mib = round(current_rss_bytes() / (1024 * 1024), 2)
    base_inputs: dict[str, str] = {
        "trace": trace_digest,
        "registry": registry_digest,
        "times": times_digest,
        "seed": f"seed:{seed}",
    }
    if start_rule_digest is not None:
        base_inputs["start_rule"] = start_rule_digest

    lines: list[str] = []
    for a in result["attempts"]:
        row = {
            "ts": ts_utc,
            "run": run_id,
            "bead": "BD-063.11",
            "journey": None,
            "stage": f"FW-75.08/simulate/{a.policy}/attempt-{a.attempt:03d}",
            "crate": None,
            "git_rev": git_rev,
            "inputs": base_inputs,
            "outcome": "PASS",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 600, "rss_mib": min(4096, max(1, rss_mib)), "cores": 1},
            "elapsed_ms": max(1, result["elapsed_ms"]),
            "fw_bead": "FW-75.08",
            "sim_policy": a.policy,
            "attempt": a.attempt,
            "start": round(a.start_ts, 3),
            "all_green_at": round(a.all_green_ts, 3),
            "elapsed_hours": round(a.elapsed_hours, 6),
            "within_24h": a.within_24h,
            "rch_hours": round(a.rch_hours, 6),
            "blocked_hours": round(a.blocked_hours, 6),
            "rounds": a.rounds,
            "output_digest": result["output_digest"],
        }
        lines.append(json.dumps(row, sort_keys=True))
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return vi.b3_file(out_path)


def write_markdown_report(
    report_path: Path,
    *,
    result: dict,
    trace_path: Path,
    trace_meta: dict[str, str],
    trace_digest: str,
    registry_path: Path,
    registry_rev: str,
    registry_digest: str,
    times_cfg: TimesConfig,
    start_rule_path: Path | None,
    start_rule_digest: str | None,
    jsonl_path: Path | None,
    jsonl_digest: str | None,
    k: int,
    seed: int,
) -> str:
    p = result["payload"]
    rule: StartRuleTable = result["start_rule"]
    lines = [
        "# Refresh Policy Simulation (FW-75.08)",
        "",
        "Deterministic replay of the five refresh policies over the recorded commit stream against "
        "`registries/gate_inputs.toml`, with invariants I1–I4 checked on every simulated step.",
        "",
        "## Winner",
        "",
        f"- **Selected policy for FW-74.04:** `{p['winner']}`",
        f"- **Rule and basis:** {p['winner_reason']}.",
        f"- **Times source:** `{times_cfg.source}` — {times_cfg.note}",
        "",
        "## Summary table",
        "",
        format_summary_table(result["summaries"]),
        "",
        "## Quiet-start table (A3, `start_rule.toml`)",
        "",
        f"Policy constants: `theta = {rule.theta}`, `min_n = {rule.min_n}`, "
        f"`fallback_e_hours = {rule.fallback_e_hours}`.",
        "",
        "| Refresh length p (h) | e*(p) (h) | n | k surviving | S_hat(e+p)/S_hat(e) | Wilson 90% LB | Status |",
        "|---:|---:|---:|---:|---:|---:|---|",
    ]
    for r in rule.rows:
        lines.append(
            f"| {r.p_hours:.2f} | {r.e_star_hours:.2f} | {r.n} | {r.k_survive} | "
            f"{r.survival_ratio:.3f} | {r.wilson_90_lower:.3f} | `{r.status}` |"
        )
    lines.extend(
        [
            "",
            "## Reproducibility and digests",
            "",
            f"- **Trace:** `{trace_path.as_posix()}` (`{trace_digest}`; rev `{trace_meta.get('head_sha', 'unknown')}`, "
            f"since `{trace_meta.get('since', 'unknown')}`, {p['commit_count']} commits, {p['voiding_commit_count']} voiding)",
            f"- **Registry:** `{registry_path.as_posix()}` at `{registry_rev}` (`{registry_digest}`, {p['gate_count']} gates)",
            f"- **Times:** `{times_cfg.source}` (`{times_cfg.digest}`, default {times_cfg.default_seconds:.0f} s per gate)",
            f"- **Runners (`k`):** `{k}`",
            f"- **Seed:** `{seed}`",
            f"- **Start opportunities:** {p['attempt_count']} (every {p['stride_hours']:.0f} h with full 24 h horizon)",
            f"- **Canonical simulation output digest:** `{result['output_digest']}`",
        ]
    )
    if start_rule_path is not None and start_rule_digest is not None:
        lines.append(f"- **Start-rule table:** `{start_rule_path.as_posix()}` (`{start_rule_digest}`)")
    if jsonl_path is not None and jsonl_digest is not None:
        lines.append(f"- **§56.0 JSONL log:** `{jsonl_path.as_posix()}` (`{jsonl_digest}`, {len(result['attempts'])} rows)")
    lines.extend(
        [
            "",
            "## Invariants checked on every simulated step",
            "",
            "- **I1:** No candidate is declared all-green while any of its receipts was voided after its run.",
            "- **I2:** No receipt's validity interval extends past a commit touching any declared input path.",
            "- **I3:** No freeze holds an input that no unrefreshed gate declares.",
            "- **I4:** At most `k` gate jobs run concurrently.",
            "",
            "## What this does not show",
            "",
            "- Synthetic 20-minute gate durations are used until FW-75.01 records real per-gate wall and queue times; "
            "FW-74.04 must rerun `simulate.py` with FW-75.01's measured `TIMES.toml` before finalizing the live policy.",
            "- The simulator assumes past commit arrival bursts over the recorded 14-day window represent the next refresh.",
            "- Only paths declared in `registries/gate_inputs.toml` void gates; undeclared reads are checked separately by "
            "FW-75.02 / FW-75.06.",
            "",
        ]
    )
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text("\n".join(lines), encoding="utf-8")
    return vi.b3_file(report_path)


def current_git_rev() -> str:
    try:
        sha = subprocess.check_output(
            ["git", "--no-replace-objects", "rev-parse", "HEAD"], text=True, timeout=30
        ).strip()
        if vi.HEX40_RE.fullmatch(sha):
            return sha
    except Exception:
        pass
    return "0" * 40


def main(argv: list[str] | None = None) -> int:
    install_cpu_rlimit()
    parser = argparse.ArgumentParser(description="FW-75.08 deterministic refresh-policy simulator")
    parser.add_argument("--emit-trace", type=Path, help="Emit TRACE.tsv from git log and exit (or continue if --registry given)")
    parser.add_argument("--rev", default="origin/main", help="Git rev for --emit-trace (default: origin/main)")
    parser.add_argument("--since", default=None, help="ISO date/time for --emit-trace (overrides --days)")
    parser.add_argument("--days", type=int, default=14, help="Window in days for --emit-trace (default: 14)")
    parser.add_argument("--trace", type=Path, help="Path to TRACE.tsv")
    parser.add_argument("--registry", type=Path, help="Path to registries/gate_inputs.toml")
    parser.add_argument("--registry-digest", default=None, help="Expected b3:<hex64> of registry; refuses mismatch")
    parser.add_argument("--times", type=Path, help="Path to TIMES.toml")
    parser.add_argument("--start-rule", type=Path, default=None, help="Optional precomputed start_rule.toml")
    parser.add_argument("--emit-start-rule", type=Path, default=None, help="Write computed start_rule.toml here")
    parser.add_argument("--k", type=int, default=4, help="Parallel gate runners (default: 4)")
    parser.add_argument("--seed", type=int, default=7508, help="Deterministic RNG seed (default: 7508)")
    parser.add_argument("--stride-hours", type=float, default=6.0, help="Hours between start opportunities (default: 6)")
    parser.add_argument("--policy", action="append", choices=ALL_POLICIES, help="Policy to run (repeatable; default: all 5)")
    parser.add_argument("--jsonl", type=Path, default=None, help="Write §56.0 JSONL rows here")
    parser.add_argument("--report", type=Path, default=None, help="Write Markdown report here")
    parser.add_argument("--verify-replay", default=None, help="Expected output b3:<hex64>; fails exit 2 on mismatch")
    parser.add_argument("--json", action="store_true", help="Print full canonical JSON summary to stdout")
    args = parser.parse_args(argv)

    if args.emit_trace is not None:
        digest, count = emit_trace_from_git(args.emit_trace, rev=args.rev, since=args.since, days=args.days)
        sys.stderr.write(f"emitted {args.emit_trace} ({count} commits, {digest})\n")
        if args.trace is None and args.registry is None:
            return 0
        if args.trace is None:
            args.trace = args.emit_trace

    if args.trace is None or args.registry is None or args.times is None:
        parser.error("--trace, --registry, and --times are required unless only --emit-trace is used")

    times_cfg = load_times(args.times)
    expected_reg_digest = args.registry_digest or times_cfg.registry_digest
    gate_inputs, reg_digest = load_registry(args.registry, expected_digest=expected_reg_digest)
    commits, trace_meta, trace_digest = load_trace(args.trace)
    rule_in = load_start_rule_toml(args.start_rule) if args.start_rule is not None else None
    policies = tuple(args.policy) if args.policy else ALL_POLICIES

    result = run_simulation(
        commits=commits,
        gate_inputs=gate_inputs,
        times_cfg=times_cfg,
        k=args.k,
        seed=args.seed,
        policies=policies,
        start_rule=rule_in,
        stride_hours=args.stride_hours,
        trace_digest=trace_digest,
        registry_digest=reg_digest,
    )

    if args.verify_replay is not None and result["output_digest"] != args.verify_replay:
        sys.stderr.write(
            f"replay verification failed: expected {args.verify_replay}, got {result['output_digest']}\n"
        )
        return 2

    start_rule_digest: str | None = None
    if args.emit_start_rule is not None:
        start_rule_digest = write_start_rule_toml(
            args.emit_start_rule,
            result["start_rule"],
            trace_digest=trace_digest,
            registry_digest=reg_digest,
        )
    elif args.start_rule is not None:
        start_rule_digest = vi.b3_file(args.start_rule)

    git_rev = current_git_rev()
    ts_utc = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    jsonl_digest: str | None = None
    if args.jsonl is not None:
        jsonl_digest = emit_jsonl(
            args.jsonl,
            result=result,
            git_rev=git_rev,
            trace_digest=trace_digest,
            registry_digest=reg_digest,
            times_digest=times_cfg.digest,
            start_rule_digest=start_rule_digest,
            seed=args.seed,
            k=args.k,
            ts_utc=ts_utc,
        )

    if args.report is not None:
        write_markdown_report(
            args.report,
            result=result,
            trace_path=args.trace,
            trace_meta=trace_meta,
            trace_digest=trace_digest,
            registry_path=args.registry,
            registry_rev=git_rev,
            registry_digest=reg_digest,
            times_cfg=times_cfg,
            start_rule_path=args.emit_start_rule or args.start_rule,
            start_rule_digest=start_rule_digest,
            jsonl_path=args.jsonl,
            jsonl_digest=jsonl_digest,
            k=args.k,
            seed=args.seed,
        )

    sys.stderr.write(format_summary_table(result["summaries"]) + "\n")
    sys.stderr.write(
        f"winner={result['payload']['winner']} digest={result['output_digest']} "
        f"elapsed_ms={result['elapsed_ms']}\n"
    )
    if args.json:
        out = dict(result["payload"])
        out["output_digest"] = result["output_digest"]
        print(json.dumps(out, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (InvariantError, ResourceCapError, ValueError) as exc:
        sys.stderr.write(f"ERROR: {exc}\n")
        sys.exit(2)
