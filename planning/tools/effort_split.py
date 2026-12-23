#!/usr/bin/env python3
"""FW-79.05 weekly effort split by lane from bead hierarchy and labels, plus M0-exit net-flow e-process alarm.

Computes closures, arrivals, open and ready counts, and top-5 contributors per lane strictly from
tracker structure (parent-child epic ancestry, external_ref, labels, and import_beads.py kind rules),
never from title keywords.

Lanes (in fixed order):
  m0-exit, product, data, research, site, steering, other

Standard library only; run with `python3 -I`.
"""
from __future__ import annotations

import argparse
from collections import Counter
from dataclasses import dataclass
from datetime import date, datetime, timedelta, timezone
from fractions import Fraction
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from typing import Any

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(ROOT / "docs/delivery/records")]
import verify_index as vi  # noqa: E402

LANES: tuple[str, ...] = (
    "m0-exit",
    "product",
    "data",
    "research",
    "site",
    "steering",
    "other",
)

# Fixed betting e-process parameters (bridge plan §11 B3; FW-79.05, FW-79.19).
# Changing ALPHA, BET_FRACTION, SCALE, population, or UTC clock between runs is refused fail-closed.
ALARM_STATE_SCHEMA: str = "fchem-fw79-19-alarm-state-v2"
ALARM_CLOCK_TZ: str = "UTC"
ALARM_ALPHA_FRAC: Fraction = Fraction(1, 20)
ALARM_BET_FRAC: Fraction = Fraction(3, 4)
ALARM_SCALE_FRAC: Fraction = Fraction(25, 1)
ALARM_SLOPE_FRAC: Fraction = Fraction(3, 100)  # factor = (100 + 3*x_t) / 100
ALARM_THRESHOLD_FRAC: Fraction = Fraction(20, 1)
ALARM_SUPPORT_MIN_FRAC: Fraction = Fraction(-100, 3)

ALARM_ALPHA: float = float(ALARM_ALPHA_FRAC)  # 0.05
ALARM_BET_FRACTION: float = float(ALARM_BET_FRAC)  # 0.75
ALARM_SCALE: float = float(ALARM_SCALE_FRAC)  # 25.0; strictly > 0 for x_t > -100/3
ALARM_THRESHOLD: float = float(ALARM_THRESHOLD_FRAC)  # 20.0

# ---------------------------------------------------------------------------
# Explicit configuration table mapping epics (by external_ref) to lanes.
# Any epic present in the tracker and not covered by a row here (or by the
# explicit M1+ product/M0 plan-epic rules below) is reported in `unmapped_epics`.
# ---------------------------------------------------------------------------

M0_EXIT_NINE_PARENTS: frozenset[str] = frozenset(
    {
        "BD-027",
        "BD-062",
        "BD-063",
        "BD-068",
        "BD-069",
        "BD-074",
        "BD-075",
        "BD-561",
        "BD-603",
    }
)

M0_EXIT_FORWARD_EPICS: frozenset[str] = frozenset({"FW-74", "FW-75", "FW-80"})

M0_EXIT_EPICS: frozenset[str] = M0_EXIT_NINE_PARENTS | M0_EXIT_FORWARD_EPICS

# Structural markers for owner-only actions/rulings (never inferred from titles).
OWNER_ONLY_LABELS: frozenset[str] = frozenset(
    {"kind:owner-ruling", "kind:owner-action", "owner:required"}
)
OWNER_ONLY_REFS: frozenset[str] = frozenset(
    {"BD-561.05", "FW-79.02", "FW-79.03", "FW-79.09", "FW-79.10", "FW-79.13"}
)
ESTIMATES_PATH: Path = ROOT / "docs/delivery/FW-80/ESTIMATES.tsv"

PRODUCT_EPICS: frozenset[str] = frozenset(
    {
        "FW-51",
        "FW-76",
        "FW-77",
        "FW-81",
        "FW-82",
        # Barbell & M1+ product forward epics:
        "FW-52",
        "FW-53",
        "FW-54",
        "FW-55",
        *(f"FW-{n:02d}" for n in range(1, 50)),
    }
)

DATA_EPICS: frozenset[str] = frozenset({"FW-50", "FW-78"})

RESEARCH_EPICS: frozenset[str] = frozenset({"BD-554", "FW-73"})

SITE_EPICS: frozenset[str] = frozenset(
    {
        *(f"FW-{n:02d}" for n in range(56, 73)),  # FW-56..FW-72 (rigor / site / claims checks)
    }
)

STEERING_EPICS: frozenset[str] = frozenset({"FW-79"})

# Explicit static epic -> lane map combining the sets above in lane-precedence order.
EPIC_LANES: dict[str, str] = {}
for _lane, _epics in (
    ("m0-exit", M0_EXIT_EPICS),
    ("product", PRODUCT_EPICS),
    ("data", DATA_EPICS),
    ("research", RESEARCH_EPICS),
    ("site", SITE_EPICS),
    ("steering", STEERING_EPICS),
):
    for _ref in sorted(_epics):
        EPIC_LANES[_ref] = _lane

# Work-package epics (`WP-01`..`WP-41`) mapped explicitly by scope (never title keywords).
WP_LANES: dict[str, str] = {
    # Product WPs: CLI, worker, protocol, arena, IR, ledger, gym, rungs, durability, process
    "WP-05": "product",
    "WP-06": "product",
    "WP-07": "product",
    "WP-08": "product",
    "WP-09": "product",
    "WP-10": "product",
    "WP-11": "product",
    "WP-12": "product",
    "WP-13": "product",
    "WP-14": "product",
    "WP-15": "product",
    "WP-16": "product",
    "WP-17": "product",
    "WP-18": "product",
    "WP-19": "product",
    "WP-20": "product",
    "WP-21": "product",
    "WP-22": "product",
    "WP-25": "product",
    "WP-26": "product",
    "WP-29": "product",
    "WP-30": "product",
    "WP-32": "product",
    "WP-33": "product",
    "WP-40": "product",
    "WP-41": "product",
    # Data WPs
    "WP-34": "data",
    "WP-35": "data",
    "WP-36": "data",
    # M0/infra/governance/titration WPs
    "WP-01": "other",
    "WP-02": "other",
    "WP-03": "other",
    "WP-04": "other",
    "WP-23": "other",
    "WP-24": "other",
    "WP-27": "other",
    "WP-28": "other",
    "WP-31": "other",
    "WP-37": "steering",
    "WP-38": "steering",
    "WP-39": "other",
}

PRODUCT_CRATES: frozenset[str] = frozenset(
    {
        "crate:fchem-cli",
        "crate:fchem-fsim-worker",
        "crate:fchem-fsim-client",
        "crate:fchem-wire",
        "crate:fchem-protocol",
        "crate:fchem-arena",
        "crate:fchem-ir",
        "crate:fchem-ledger",
        "crate:fchem-gym",
        "crate:fchem-mcp",
        "crate:fchem-laws",
        "crate:fchem-io",
        "crate:fchem-durability",
        "crate:fchem-process",
        "crate:fchem-thermo-bridge",
        "crate:fchem-rung-gc",
        "crate:fchem-rung-network",
        "crate:fchem-rung-meso",
        "crate:fchem-rung-md",
        "crate:fchem-rung-qm",
        "crate:fchem-rung-cg",
        "crate:fchem-rung-mlip",
        "crate:fchem-rung-phasefield",
    }
)

PRODUCT_GROUPS: frozenset[str] = frozenset(
    {"group:hood", "group:bench", "group:ladder", "group:patina"}
)

M1_PLUS_PHASES: frozenset[str] = frozenset(
    {
        "phase:M1",
        "phase:M2",
        "phase:M3",
        "phase:M3-M4",
        "phase:M3-M5",
        "phase:M4",
        "phase:M4-M5",
        "phase:M4-M6",
        "phase:M4plus",
        "phase:M5",
        "phase:M5-M6",
        "phase:M6",
        "phase:after-open-own-02-admits-campaigns",
        "phase:at-srm-qm-entry",
    }
)

RESEARCH_LABELS: frozenset[str] = frozenset(
    {
        "track:research",
        "phase:research",
        "track:structure-to-phases",
        "bd-554",
        "thermal-route-research",
        "route-decision",
        "kind:research",
        "kind:external-lab",
    }
)

SITE_LABELS: frozenset[str] = frozenset(
    {"track:rigor", "phase:rigor", "crate:web", "crate:web-wasm", "kind:web"}
)

# Mirror import_beads.py kind rules (plan, child, wp, fw, fwchild, track_b).
TRACK_B_LABELS: frozenset[str] = frozenset(
    {"track:research", "track:rigor", "kind:external-lab", "route-decision", "thermal-route-research"}
)
TRACK_A_TITLE_PREFIX = re.compile(r"^(?:BD-\d{3}(?:\.\d{2})?|WP-\d{2}|FW-\d{2}(?:\.\d{2})?)\s+(?!\|)")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


def issue_kind(issue: dict) -> str:
    """Classify issue kind per `docs/delivery/import_beads.py` (plan, child, wp, fw, fwchild, track_b, unknown)."""
    ref = (issue.get("external_ref") or "").strip()
    if ref:
        for k, pat in (
            ("plan", r"BD-\d{3}"),
            ("child", r"BD-\d{3}\.\d{2}"),
            ("wp", r"WP-\d{2}"),
            ("fw", r"FW-\d{2}"),
            ("fwchild", r"FW-\d{2}\.\d{2}"),
        ):
            if re.fullmatch(pat, ref):
                return k
        return "unknown"
    # Track-B rule from import_beads.py::is_valid_track_b
    labels = set(issue.get("labels") or ())
    if (
        issue.get("status") == "closed"
        or issue.get("issue_type") == "bug"
        or bool(labels & TRACK_B_LABELS)
        or (
            str(issue.get("id", "")).startswith("fc-bd-001-")
            and not TRACK_A_TITLE_PREFIX.match(issue.get("title") or "")
        )
    ):
        return "track_b"
    return "unknown"


def load_owner_resource_ids(path: Path | None = None) -> tuple[frozenset[str], dict[str, Any]]:
    """Load bead IDs declared `resource == owner` in FW-80 ESTIMATES.tsv, with explicit provenance."""
    p = ESTIMATES_PATH if path is None else path
    if not p.is_file():
        return frozenset(), {"path": str(p), "available": False, "blake3": None, "owner_id_count": 0}
    ids: set[str] = set()
    for line in p.read_text(encoding="utf-8").splitlines()[1:]:
        parts = line.split("\t")
        if len(parts) >= 3 and parts[2].strip() == "owner":
            bid = parts[1].strip()
            if bid and bid != "-":
                ids.add(bid)
    try:
        rel = p.resolve().relative_to(ROOT.resolve()).as_posix()
    except ValueError:
        rel = p.as_posix()
    return frozenset(ids), {
        "path": rel,
        "available": True,
        "blake3": vi.b3_file(p),
        "owner_id_count": len(ids),
    }


def is_owner_only(issue: dict, owner_ids: frozenset[str] | set[str] = frozenset()) -> bool:
    """True when an issue requires owner action/ruling rather than contributor engineering work."""
    labels = set(issue.get("labels") or ())
    if labels & OWNER_ONLY_LABELS:
        return True
    ref = (issue.get("external_ref") or "").strip()
    if ref in OWNER_ONLY_REFS:
        return True
    return str(issue.get("id", "")) in owner_ids


def is_nine_parent_m0_exit(issue: dict, ancestors: list[dict]) -> bool:
    """True when an issue sits under one of the nine original M0-exit BD epics."""
    self_ref = ref_root(issue.get("external_ref"))
    anc_refs = [ref_root(a.get("external_ref")) for a in ancestors]
    return any(r in M0_EXIT_NINE_PARENTS for r in (self_ref, *anc_refs) if r)


def ref_root(ref: str | None) -> str:
    if not ref:
        return ""
    return ref.strip().split(".")[0]


def load_issues(path: Path) -> list[dict]:
    rows: list[dict] = []
    for raw in path.read_text(encoding="utf-8").splitlines():
        if raw.strip():
            rows.append(json.loads(raw))
    # Sort canonically by id so JSONL ordering never changes any output.
    rows.sort(key=lambda r: str(r.get("id", "")))
    return rows


def build_ancestry(by_id: dict[str, dict]) -> dict[str, list[dict]]:
    """Map issue id -> list of parent-child ancestor dicts (nearest parent first, cycle-safe)."""
    ancestors: dict[str, list[dict]] = {}
    for iid in sorted(by_id):
        chain: list[dict] = []
        seen = {iid}
        cur = by_id[iid]
        while True:
            parent_ids = sorted(
                d["depends_on_id"]
                for d in (cur.get("dependencies") or ())
                if d.get("type") == "parent-child" and d.get("depends_on_id") in by_id
            )
            nxt = next((p for p in parent_ids if p not in seen), None)
            if nxt is None:
                break
            seen.add(nxt)
            cur = by_id[nxt]
            chain.append(cur)
        ancestors[iid] = chain
    return ancestors


def epic_configured_lane(epic: dict) -> str | None:
    """Return configured lane for an epic from explicit tables + structural labels, else None."""
    ref = ref_root(epic.get("external_ref"))
    labels = set(epic.get("labels") or ())
    if ref in EPIC_LANES:
        return EPIC_LANES[ref]
    if ref in WP_LANES:
        return WP_LANES[ref]
    if "track:m0-exit" in labels:
        return "m0-exit"
    if labels & {"track:staged-cli", "track:research-to-product"}:
        return "product"
    if (labels & M1_PLUS_PHASES) and (labels & (PRODUCT_CRATES | PRODUCT_GROUPS)):
        return "product"
    if "track:sealed-forecasts" in labels or "kind:data" in labels or "group:data" in labels:
        return "data"
    if labels & RESEARCH_LABELS:
        return "research"
    if labels & SITE_LABELS:
        return "site"
    if "track:steering" in labels:
        return "steering"
    for lbl in sorted(labels):
        if lbl.startswith("wp:"):
            wp_ref = lbl.split(":", 1)[1]
            if wp_ref in WP_LANES:
                return WP_LANES[wp_ref]
    return None


def classify_lane(issue: dict, ancestors: list[dict]) -> tuple[str, str]:
    """Return `(lane, contributor_key)` strictly from hierarchy, external_ref, and labels.

    Never inspects `issue['title']` or ancestor titles for keywords.
    """
    self_ref = ref_root(issue.get("external_ref"))
    self_labels = set(issue.get("labels") or ())
    anc_refs = [ref_root(a.get("external_ref")) for a in ancestors]
    anc_labels = {l for a in ancestors for l in (a.get("labels") or ())}
    all_refs = [r for r in (self_ref, *anc_refs) if r]
    all_labels = self_labels | anc_labels
    kind = issue_kind(issue)

    # Contributor key: nearest non-WP epic ref, else self_ref, else parent id, else kind bucket.
    contrib = next((r for r in anc_refs if r and not r.startswith("WP-")), "")
    if not contrib:
        contrib = self_ref or (ancestors[0]["id"] if ancestors else f"{kind}:{issue.get('issue_type', 'task')}")

    # 1. m0-exit: the nine M0-exit BD subtrees + FW-74, FW-75, FW-80 + track:m0-exit.
    if any(r in M0_EXIT_EPICS for r in all_refs) or "track:m0-exit" in all_labels:
        return "m0-exit", contrib

    # 2. product: FW-51, FW-76, FW-77, barbell/M1+ product epics, or M1+ plan beads for CLI/worker/protocol/arena/IR/ledger/gym.
    if (
        any(r in PRODUCT_EPICS for r in all_refs)
        or bool(all_labels & {"track:staged-cli", "track:research-to-product"})
        or (bool(all_labels & M1_PLUS_PHASES) and bool(all_labels & (PRODUCT_CRATES | PRODUCT_GROUPS)))
    ):
        return "product", contrib

    # 3. data: FW-78 and kind:data outside the M0 chain (m0-exit already matched above).
    if (
        any(r in DATA_EPICS for r in all_refs)
        or "track:sealed-forecasts" in all_labels
        or "kind:data" in self_labels
        or "kind:data" in anc_labels
    ):
        return "data", contrib

    # 4. research: Track-B track:research, BD-554 & FW-73 subtrees, phase:research, and unlabelled loose Track-B research tasks.
    if any(r in RESEARCH_EPICS for r in all_refs) or bool(all_labels & RESEARCH_LABELS):
        return "research", contrib
    if (
        kind == "track_b"
        and not ancestors
        and issue.get("issue_type") != "bug"
        and not (self_labels & (SITE_LABELS | {"track:steering"}))
    ):
        return "research", "track_b:unparented-task"

    # 5. site: FW-56..FW-72 and rigor/web labels.
    if any(r in SITE_EPICS for r in all_refs) or bool(all_labels & SITE_LABELS):
        return "site", contrib

    # 6. steering: FW-79 and track:steering.
    if any(r in STEERING_EPICS for r in all_refs) or "track:steering" in all_labels:
        return "steering", contrib

    # Fallback: WP-level lane if ancestor is a mapped WP epic (for non-M0-exit plan items).
    for r in anc_refs:
        if r in WP_LANES and WP_LANES[r] != "other":
            return WP_LANES[r], contrib

    return "other", contrib


def compute_ready_ids(by_id: dict[str, dict], ancestry: dict[str, list[dict]], as_of: date) -> set[str]:
    """Open, non-deferred, non-blocked, non-epic issues (matches `br ready` exactly)."""
    def has_open_blocker(r: dict) -> bool:
        for d in r.get("dependencies") or ():
            if d.get("type") == "blocks":
                dep = by_id.get(d.get("depends_on_id", ""))
                if dep is not None and dep.get("status") not in ("closed", "tombstone"):
                    return True
        return False

    ready: set[str] = set()
    for iid, r in by_id.items():
        if r.get("status") != "open" or r.get("issue_type") == "epic":
            continue
        defer = issue_day(r.get("defer_until"))
        if defer is not None and defer > as_of:
            continue
        if has_open_blocker(r):
            continue
        if any(has_open_blocker(anc) for anc in ancestry.get(iid, ())):
            continue
        ready.add(iid)
    return ready


def parse_day(text: str) -> date:
    if not DATE_RE.fullmatch(text):
        raise ValueError(f"expected YYYY-MM-DD date, got {text!r}")
    return date.fromisoformat(text)


def issue_day(ts: str | None) -> date | None:
    if not ts or len(ts) < 10 or not DATE_RE.fullmatch(ts[:10]):
        return None
    return date.fromisoformat(ts[:10])


def date_range(since: date, until: date) -> list[date]:
    if until < since:
        raise ValueError(f"--until ({until}) precedes --since ({since})")
    out: list[date] = []
    cur = since
    while cur <= until:
        out.append(cur)
        cur += timedelta(days=1)
    return out


# ---------------------------------------------------------------------------
# Betting e-process alarm for M0-exit daily net flow x_t = arrivals - closures
# ---------------------------------------------------------------------------


def _frac_str(val: Fraction) -> str:
    return f"{val.numerator}/{val.denominator}" if val.denominator != 1 else str(val.numerator)


def _canonical_json_bytes(obj: Any) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def _parse_rational_exact(val: Any, field: str) -> Fraction:
    if isinstance(val, Fraction):
        return val
    if isinstance(val, bool) or val is None:
        raise ValueError(f"invalid rational for {field}: {val!r}")
    if isinstance(val, float):
        if not math.isfinite(val):
            raise ValueError(f"nonfinite rational for {field}: {val!r}")
        return Fraction(str(val))
    try:
        return Fraction(str(val).strip())
    except Exception as exc:
        raise ValueError(f"invalid rational for {field}: {val!r}") from exc


def build_alarm_policy(population: str = "m0-exit") -> dict[str, Any]:
    """Canonical policy block committed into every v2 alarm state and daily digest chain."""
    return {
        "schema": ALARM_STATE_SCHEMA,
        "alpha": _frac_str(ALARM_ALPHA_FRAC),
        "bet_fraction": _frac_str(ALARM_BET_FRAC),
        "scale": _frac_str(ALARM_SCALE_FRAC),
        "threshold": _frac_str(ALARM_THRESHOLD_FRAC),
        "support_lower_bound": _frac_str(ALARM_SUPPORT_MIN_FRAC),
        "clock_tz": ALARM_CLOCK_TZ,
        "population": population,
        "cohort_definition": "wide_m0_exit_non_epic_excluding_tombstone",
        "bound_rule": "minus_opening_backlog_before_day_events",
    }


def _b3_inproc(data: bytes) -> str:
    """Exact in-process BLAKE3-256 digest (bit-identical to `b3sum` / `vi.b3_bytes`, zero subprocess overhead)."""
    return "b3:" + vi._b3_pure_hex(data)


def compute_alarm_genesis_digest(policy: dict[str, Any], origin_since: str) -> str:
    """Chunk-independent genesis digest binding policy, cohort, clock, and sequence origin UTC date."""
    return _b3_inproc(
        _canonical_json_bytes(
            {
                "schema": ALARM_STATE_SCHEMA,
                "policy": policy,
                "origin_since": origin_since,
            }
        )
    )


def step_daily_prefix_digest(prev_digest: str, day_record: dict[str, Any]) -> str:
    """Advance the canonical daily digest chain by exactly ONE UTC day (chunk-split invariant)."""
    return _b3_inproc(
        _canonical_json_bytes(
            {
                "prev": prev_digest,
                "day_record": day_record,
            }
        )
    )


def validate_reset_ruling(
    reset_decision: str | None,
    reset_ruling: dict[str, Any] | None,
) -> tuple[str | None, str | None]:
    """Require structured owner-ruling evidence for any alarm reset; bare strings alone are refused."""
    if reset_decision is None:
        return None, None
    ref = reset_decision.strip()
    if not ref:
        raise ValueError("refused unauthorized reset: reset_decision must be a non-empty owner decision reference")
    if not isinstance(reset_ruling, dict):
        raise ValueError(
            "refused unauthorized reset: an owner reference string alone is not evidence of a ruling; "
            "supply a verified reset_ruling / --reset-ruling-file"
        )
    r_id = str(reset_ruling.get("decision_id", "")).strip()
    r_by = str(reset_ruling.get("authorized_by", "")).strip()
    r_scope = str(reset_ruling.get("scope", "")).strip()
    r_reason = str(reset_ruling.get("reason", "")).strip()
    r_day = str(reset_ruling.get("effective_day", "")).strip()
    if r_id != ref:
        raise ValueError(
            f"refused unauthorized reset: ruling decision_id {r_id!r} does not match reset_decision {ref!r}"
        )
    if not r_by or not r_scope or not r_reason:
        raise ValueError(
            "refused unauthorized reset: reset_ruling requires non-empty authorized_by, scope, and reason"
        )
    parse_day(r_day)
    r_digest = str(reset_ruling.get("ruling_digest", "")).strip()
    if r_digest:
        if not vi.B3_RE.fullmatch(r_digest):
            raise ValueError(f"refused unauthorized reset: invalid ruling_digest {r_digest!r}")
    else:
        r_digest = _b3_inproc(_canonical_json_bytes(reset_ruling))
    return ref, r_digest


def _write_json_atomic(path: Path, payload: dict) -> None:
    """Crash-safe atomic JSON write via temp file in same directory + fsync + os.replace."""
    path.parent.mkdir(parents=True, exist_ok=True)
    data = (json.dumps(payload, indent=2, sort_keys=True) + "\n").encode("utf-8")
    fd, tmp_name = tempfile.mkstemp(prefix=f".{path.name}.tmp.", dir=str(path.parent))
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "wb") as fh:
            fh.write(data)
            fh.flush()
            os.fsync(fh.fileno())
        os.replace(tmp_path, path)
    except Exception:
        if tmp_path.exists():
            try:
                tmp_path.unlink()
            except OSError:
                pass
        raise


def _validate_prior_state_hard(
    prior_state: dict,
    *,
    alpha: float,
    bet_fraction: float,
    scale: float,
    population: str,
    next_since: date | None,
) -> date | None:
    """Enforce fail-closed parameter, policy, clock, population, corruption, and date continuity invariants."""
    if not isinstance(prior_state, dict):
        raise ValueError("refused corrupt prior_state: expected JSON object")
    try:
        p_alpha = float(prior_state.get("alpha", ALARM_ALPHA))
        p_bet = float(prior_state.get("bet_fraction", ALARM_BET_FRACTION))
        p_scale = float(prior_state.get("scale", ALARM_SCALE))
    except (TypeError, ValueError) as exc:
        raise ValueError(f"refused corrupt prior_state parameters: {exc}") from exc
    if not (math.isfinite(p_alpha) and math.isfinite(p_bet) and math.isfinite(p_scale)):
        raise ValueError("refused nonfinite prior_state parameters")
    if abs(p_alpha - alpha) > 1e-12 or abs(p_bet - bet_fraction) > 1e-12 or abs(p_scale - scale) > 1e-12:
        raise ValueError(
            f"refused alarm parameter change between runs: prior state locked "
            f"(alpha={p_alpha}, bet_fraction={p_bet}, scale={p_scale}), "
            f"attempted (alpha={alpha}, bet_fraction={bet_fraction}, scale={scale})"
        )

    expected_policy = build_alarm_policy(population)
    if "policy" in prior_state:
        p_policy = prior_state.get("policy")
        if not isinstance(p_policy, dict) or not p_policy:
            raise ValueError("refused empty or malformed policy in prior_state")
        if str(p_policy.get("clock_tz", "")) != ALARM_CLOCK_TZ:
            raise ValueError(
                f"refused clock change in prior_state: expected {ALARM_CLOCK_TZ!r}, got {p_policy.get('clock_tz')!r}"
            )
        for k, want in expected_policy.items():
            if p_policy.get(k) != want:
                raise ValueError(
                    f"refused policy mismatch in prior_state on {k!r}: prior={p_policy.get(k)!r} != expected={want!r}"
                )

    p_pop = prior_state.get("population")
    if p_pop is not None and str(p_pop) != population:
        raise ValueError(
            f"refused population switch without reset: prior={p_pop!r}, current={population!r}"
        )

    prior_alarmed = bool(prior_state.get("alarmed", False))
    prior_alarm_day = prior_state.get("alarm_day")
    if prior_alarmed and not prior_alarm_day:
        raise ValueError("refused corrupt prior_state: alarmed=True without alarm_day")

    if "e_value" in prior_state or "e_value_exact" in prior_state or "e_value_rational" in prior_state:
        raw_e = prior_state.get("e_value_exact", prior_state.get("e_value", 1.0))
        raw_max = prior_state.get("max_e_value_exact", prior_state.get("max_e_value", raw_e))
        if raw_e is not None and raw_max is not None:
            try:
                ev = float(raw_e)
                mv = float(raw_max)
            except (TypeError, ValueError) as exc:
                raise ValueError(f"refused corrupt prior_state e_value: {exc}") from exc
            if not (math.isfinite(ev) and math.isfinite(mv)) or ev < 0.0 or mv < 0.0 or mv + 1e-9 < ev:
                raise ValueError(f"refused inconsistent prior_state e_value={ev}, max_e_value={mv}")

    p_last = prior_state.get("last_accepted_day")
    if p_last is None and isinstance(prior_state.get("last_window"), dict):
        p_last = prior_state["last_window"].get("until")
    p_last_d: date | None = parse_day(str(p_last)) if p_last is not None else None
    if p_last_d is not None and next_since is not None:
        if next_since <= p_last_d:
            raise ValueError(
                f"refused overlapping alarm continuation: prior window ended {p_last_d.isoformat()}, "
                f"new window starts {next_since.isoformat()}"
            )
        if next_since != p_last_d + timedelta(days=1):
            raise ValueError(
                f"refused unverified date gap in continuation: prior ended {p_last_d.isoformat()}, "
                f"new window starts {next_since.isoformat()}"
            )
    return p_last_d


@dataclass(frozen=True)
class AlarmResult:
    alpha: float
    bet_fraction: float
    scale: float
    threshold: float
    support_lower_bound: float
    support_valid: bool
    support_violations: tuple[str, ...]
    alarm_status: str
    alarm_available: bool
    population: str
    policy: dict[str, Any]
    origin_since: str | None
    prefix_digest: str
    daily_digests: dict[str, str]
    first_valid_crossing_day: str | None
    last_accepted_day: str | None
    daily: tuple[dict, ...]
    e_value: float | None
    e_value_rational: str | None
    max_e_value: float | None
    max_e_value_rational: str | None
    alarmed: bool
    alarm_day: str | None
    reset_decision: str | None
    reset_ruling_digest: str | None
    history_verified: bool
    history_status: str
    first_affected_day: str | None
    affected_days: tuple[str, ...]
    prior_prefix_digest: str | None
    reconstructed_prefix_digest: str | None
    prior_report_scope: str | None
    prior_result: dict[str, Any] | None
    reconstructed_prefix_result: dict[str, Any] | None
    suppression_reason: str | None
    recovery_route: str | None
    state_should_persist: bool


def run_betting_eprocess(
    daily_net: list[tuple[str, int, int]],
    *,
    alpha: float = ALARM_ALPHA,
    bet_fraction: float = ALARM_BET_FRACTION,
    scale: float = ALARM_SCALE,
    prior_state: dict | None = None,
    reset_decision: str | None = None,
    reset_ruling: dict[str, Any] | None = None,
    daily_lower_bounds: list[float] | None = None,
    daily_member_digests: list[dict[str, Any]] | None = None,
    population: str = "m0-exit",
    history_verified: bool | None = None,
) -> AlarmResult:
    """Exact-rational betting e-process against H0: mean(x_t) <= 0 (lane is not growing).

    Factor per day: `f_t = (100 + 3 * x_t) / 100`.
    For Ville's inequality P_H0(sup_t E_t >= 1/alpha) <= alpha to hold without Jensen bias from
    clipping, a certified predictable lower bound `L_t` known before day `t` MUST satisfy
    `L_t >= -100/3` AND observed `x_t >= L_t` on every day.

    Updates the canonical daily digest chain ONCE per day from `(policy, origin_since)` so every
    legal split/partition of the same event stream yields the bit-identical `prefix_digest` and
    exact rational wealth.
    """
    if not (math.isfinite(alpha) and 0.0 < alpha < 1.0):
        raise ValueError(f"alpha must be finite in (0, 1), got {alpha}")
    if not (math.isfinite(bet_fraction) and 0.0 < bet_fraction < 1.0):
        raise ValueError(f"bet_fraction must be finite in (0, 1), got {bet_fraction}")
    if not (math.isfinite(scale) and scale > 0.0):
        raise ValueError(f"scale must be finite positive, got {scale}")
    if daily_lower_bounds is not None and len(daily_lower_bounds) != len(daily_net):
        raise ValueError(
            f"daily_lower_bounds length ({len(daily_lower_bounds)}) must match daily_net ({len(daily_net)})"
        )
    if daily_member_digests is not None and len(daily_member_digests) != len(daily_net):
        raise ValueError(
            f"daily_member_digests length ({len(daily_member_digests)}) must match daily_net ({len(daily_net)})"
        )

    if abs(alpha - ALARM_ALPHA) > 1e-12 or abs(bet_fraction - ALARM_BET_FRACTION) > 1e-12 or abs(scale - ALARM_SCALE) > 1e-12:
        raise ValueError(
            f"refused alarm parameter change: fixed constants are alpha={ALARM_ALPHA}, "
            f"bet_fraction={ALARM_BET_FRACTION}, scale={ALARM_SCALE}; got "
            f"alpha={alpha}, bet_fraction={bet_fraction}, scale={scale}"
        )

    parsed_days: list[date] = []
    for day_str, arr, clo in daily_net:
        d_obj = parse_day(day_str)
        if not isinstance(arr, int) or not isinstance(clo, int) or arr < 0 or clo < 0:
            raise ValueError(f"invalid counts on {day_str}: arrivals={arr!r}, closures={clo!r}")
        if parsed_days:
            prev_d = parsed_days[-1]
            if d_obj <= prev_d:
                raise ValueError(f"refused duplicate or out-of-order date {day_str} after {prev_d.isoformat()}")
            if d_obj != prev_d + timedelta(days=1):
                raise ValueError(f"refused unverified date gap between {prev_d.isoformat()} and {day_str}")
        parsed_days.append(d_obj)

    policy = build_alarm_policy(population)
    recorded_reset, recorded_ruling_digest = validate_reset_ruling(reset_decision, reset_ruling)

    e_frac = Fraction(1, 1)
    max_e_frac = Fraction(1, 1)
    alarmed = False
    alarm_day: str | None = None
    first_valid_crossing_day: str | None = None
    support_valid = True
    violations: list[str] = []
    origin_since: str | None = parsed_days[0].isoformat() if parsed_days else None
    chain_digest: str = compute_alarm_genesis_digest(policy, origin_since or "NONE")
    daily_digests: dict[str, str] = {}
    last_accepted_day: str | None = None
    h_status = "fresh"
    h_verified = True

    if prior_state is not None:
        if recorded_reset is not None:
            # Verify parameter consistency even on reset (cannot sneak parameter change via reset).
            _validate_prior_state_hard(
                prior_state,
                alpha=alpha,
                bet_fraction=bet_fraction,
                scale=scale,
                population=population,
                next_since=None,
            )
            h_status = "reset"
            h_verified = True
        else:
            p_last_d = _validate_prior_state_hard(
                prior_state,
                alpha=alpha,
                bet_fraction=bet_fraction,
                scale=scale,
                population=population,
                next_since=parsed_days[0] if parsed_days else None,
            )
            if p_last_d is not None:
                last_accepted_day = p_last_d.isoformat()
            if prior_state.get("e_value_rational") is not None:
                e_frac = _parse_rational_exact(prior_state["e_value_rational"], "e_value_rational")
            else:
                e_frac = _parse_rational_exact(
                    prior_state.get("e_value_exact", prior_state.get("e_value", 1.0)), "e_value"
                )
            if prior_state.get("max_e_value_rational") is not None:
                max_e_frac = _parse_rational_exact(prior_state["max_e_value_rational"], "max_e_value_rational")
            else:
                max_e_frac = _parse_rational_exact(
                    prior_state.get("max_e_value_exact", prior_state.get("max_e_value", float(e_frac))), "max_e_value"
                )
            if e_frac < Fraction(0) or max_e_frac < Fraction(0) or max_e_frac < e_frac:
                raise ValueError(f"refused inconsistent prior_state e_value={e_frac}, max_e_value={max_e_frac}")
            support_valid = bool(prior_state.get("support_valid", True))
            violations = [str(v) for v in (prior_state.get("support_violations") or ())]
            if prior_state.get("origin_since"):
                origin_since = parse_day(str(prior_state["origin_since"])).isoformat()
            if prior_state.get("prefix_digest"):
                chain_digest = str(prior_state["prefix_digest"])
            if isinstance(prior_state.get("daily_digests"), dict):
                daily_digests = {str(k): str(v) for k, v in prior_state["daily_digests"].items()}
            prior_alarmed = bool(prior_state.get("alarmed", False))
            prior_alarm_day = prior_state.get("alarm_day")
            prior_first_valid = prior_state.get("first_valid_crossing_day") or (
                prior_alarm_day if prior_alarmed and support_valid else None
            )
            if prior_alarmed and prior_first_valid:
                alarmed = True
                alarm_day = str(prior_alarm_day)
                first_valid_crossing_day = str(prior_first_valid)
            elif prior_alarmed and not support_valid:
                alarmed = False
                alarm_day = None
            h_status = "verified" if history_verified is not False else "unverified"
            h_verified = history_verified is not False

    rows: list[dict] = []
    for idx, (day_str, arr, clo) in enumerate(daily_net):
        x = arr - clo
        raw_factor_frac = Fraction(1, 1) + ALARM_SLOPE_FRAC * Fraction(x, 1)
        lb_frac: Fraction | None = None
        day_support_ok = True
        if daily_lower_bounds is None:
            day_support_ok = False
            support_valid = False
            violations.append(
                f"{day_str}: missing certified predictable lower bound (observing small closures cannot establish support)"
            )
        else:
            lb_frac = _parse_rational_exact(daily_lower_bounds[idx], f"lower_bound[{day_str}]")
            if lb_frac < ALARM_SUPPORT_MIN_FRAC:
                day_support_ok = False
                support_valid = False
                violations.append(
                    f"{day_str}: predictable lower bound {_frac_str(lb_frac)} < {_frac_str(ALARM_SUPPORT_MIN_FRAC)} (open backlog exceeds scale/bet_fraction)"
                )
            if Fraction(x, 1) < lb_frac:
                day_support_ok = False
                support_valid = False
                violations.append(
                    f"{day_str}: observed net_flow {x:+d} contradicted stated lower bound {_frac_str(lb_frac)}"
                )
        if raw_factor_frac < Fraction(0):
            day_support_ok = False
            support_valid = False
            violations.append(
                f"{day_str}: observed net_flow {x:+d} < {_frac_str(ALARM_SUPPORT_MIN_FRAC)} (factor {_frac_str(raw_factor_frac)} < 0)"
            )

        factor_frac = max(Fraction(0), raw_factor_frac)
        if support_valid:
            e_frac *= factor_frac
            if e_frac > max_e_frac:
                max_e_frac = e_frac
            if not alarmed and e_frac >= ALARM_THRESHOLD_FRAC:
                alarmed = True
                alarm_day = day_str
                if first_valid_crossing_day is None:
                    first_valid_crossing_day = day_str
        else:
            if first_valid_crossing_day is None:
                e_frac = Fraction(1, 1)
                max_e_frac = Fraction(1, 1)

        m_info = daily_member_digests[idx] if daily_member_digests is not None else {}
        day_canon = {
            "day": day_str,
            "arrivals": arr,
            "closures": clo,
            "net_flow": x,
            "lower_bound": _frac_str(lb_frac) if lb_frac is not None else None,
            "opening_count": m_info.get("opening_count"),
            "opening_ids_b3": m_info.get("opening_ids_b3"),
            "arrival_ids_b3": m_info.get("arrival_ids_b3"),
            "closure_ids_b3": m_info.get("closure_ids_b3"),
        }
        chain_digest = step_daily_prefix_digest(chain_digest, day_canon)
        daily_digests[day_str] = chain_digest
        last_accepted_day = day_str

        rows.append(
            {
                "day": day_str,
                "arrivals": arr,
                "closures": clo,
                "net_flow": x,
                "opening_count": m_info.get("opening_count"),
                "lower_bound": round(float(lb_frac), 4) if lb_frac is not None else None,
                "lower_bound_rational": _frac_str(lb_frac) if lb_frac is not None else None,
                "support_ok": day_support_ok,
                "raw_factor": round(float(raw_factor_frac), 6),
                "factor": round(float(factor_frac), 6),
                "factor_rational": _frac_str(factor_frac),
                "e_value": round(float(e_frac), 6) if support_valid else None,
                "e_value_rational": _frac_str(e_frac) if support_valid else None,
                "day_digest": chain_digest,
            }
        )

    if first_valid_crossing_day is not None and not support_valid:
        alarm_status = "latched_prior_valid_now_unsupported"
    elif not support_valid:
        alarm_status = "unsupported"
    elif alarmed:
        alarm_status = "alarmed"
    else:
        alarm_status = "active"

    alarm_available = support_valid or (first_valid_crossing_day is not None)
    eff_e = e_frac if alarm_available else Fraction(1, 1)
    eff_max = max_e_frac if alarm_available else Fraction(1, 1)
    return AlarmResult(
        alpha=alpha,
        bet_fraction=bet_fraction,
        scale=scale,
        threshold=float(ALARM_THRESHOLD_FRAC),
        support_lower_bound=float(ALARM_SUPPORT_MIN_FRAC),
        support_valid=support_valid,
        support_violations=tuple(violations),
        alarm_status=alarm_status,
        alarm_available=alarm_available,
        population=population,
        policy=policy,
        origin_since=origin_since,
        prefix_digest=chain_digest,
        daily_digests=daily_digests,
        first_valid_crossing_day=first_valid_crossing_day,
        last_accepted_day=last_accepted_day,
        daily=tuple(rows),
        e_value=float(eff_e),
        e_value_rational=_frac_str(eff_e),
        max_e_value=float(eff_max),
        max_e_value_rational=_frac_str(eff_max),
        alarmed=alarmed,
        alarm_day=alarm_day,
        reset_decision=recorded_reset,
        reset_ruling_digest=recorded_ruling_digest,
        history_verified=h_verified,
        history_status=h_status,
        first_affected_day=None,
        affected_days=(),
        prior_prefix_digest=str(prior_state.get("prefix_digest")) if (prior_state and prior_state.get("prefix_digest")) else None,
        reconstructed_prefix_digest=None,
        prior_report_scope=None,
        prior_result=None,
        reconstructed_prefix_result=None,
        suppression_reason=None,
        recovery_route=None,
        state_should_persist=True,
    )


def _build_m0_daily_inputs(
    m0_items: list[tuple[str, str, date | None, str | None, date | None]],
    days: list[date],
) -> tuple[list[tuple[str, int, int]], list[float], list[dict[str, Any]]]:
    """Build canonical per-day counts, predictable opening bounds, and member-ID digests effective through each day.

    Hashes ONLY membership and events effective on or before each day `d`:
      - opening_members(d): cohort items with created_day < d and (not closed or closed_day >= d)
      - arrival_members(d): cohort items with created_day == d
      - closure_members(d): cohort items with status == 'closed' and closed_day == d
    A later closure on day d' > d leaves day d's opening, arrival, and closure sets bit-identical.
    """
    daily_net: list[tuple[str, int, int]] = []
    daily_lower_bounds: list[float] = []
    daily_member_digests: list[dict[str, Any]] = []
    for d in days:
        ds = d.isoformat()
        opening = sorted(
            [iid, series]
            for iid, series, c_day, st, cl_day in m0_items
            if c_day is not None and c_day < d and (st != "closed" or cl_day is None or cl_day >= d)
        )
        arrivals = sorted(
            [iid, series]
            for iid, series, c_day, _st, _cl_day in m0_items
            if c_day == d
        )
        closures = sorted(
            [iid, series]
            for iid, series, _c_day, st, cl_day in m0_items
            if st == "closed" and cl_day == d
        )
        daily_net.append((ds, len(arrivals), len(closures)))
        daily_lower_bounds.append(-float(len(opening)))
        daily_member_digests.append(
            {
                "opening_count": len(opening),
                "opening_ids_b3": _b3_inproc(_canonical_json_bytes(opening)),
                "arrival_ids_b3": _b3_inproc(_canonical_json_bytes(arrivals)),
                "closure_ids_b3": _b3_inproc(_canonical_json_bytes(closures)),
            }
        )
    return daily_net, daily_lower_bounds, daily_member_digests


def _build_unavailable_alarm_result(
    *,
    alpha: float,
    bet_fraction: float,
    scale: float,
    population: str,
    policy: dict[str, Any],
    daily_net: list[tuple[str, int, int]],
    daily_lower_bounds: list[float],
    daily_member_digests: list[dict[str, Any]],
    prior_state: dict,
    alarm_status: str,
    history_status: str,
    first_affected_day: str | None,
    affected_days: list[str],
    reconstructed_prefix: AlarmResult | None,
    prior_report_scope: str,
    suppression_reason: str,
    recovery_route: str,
) -> AlarmResult:
    """Return an explicitly unavailable alarm result while preserving raw daily counts, prior result, and recovery path."""
    rows: list[dict] = []
    for idx, (day_str, arr, clo) in enumerate(daily_net):
        x = arr - clo
        lb_frac = _parse_rational_exact(daily_lower_bounds[idx], f"lower_bound[{day_str}]")
        raw_factor_frac = Fraction(1, 1) + ALARM_SLOPE_FRAC * Fraction(x, 1)
        day_support_ok = (lb_frac >= ALARM_SUPPORT_MIN_FRAC) and (Fraction(x, 1) >= lb_frac) and (raw_factor_frac >= Fraction(0))
        rows.append(
            {
                "day": day_str,
                "arrivals": arr,
                "closures": clo,
                "net_flow": x,
                "opening_count": daily_member_digests[idx]["opening_count"],
                "lower_bound": round(float(lb_frac), 4),
                "lower_bound_rational": _frac_str(lb_frac),
                "support_ok": day_support_ok,
                "raw_factor": round(float(raw_factor_frac), 6),
                "factor": round(float(max(Fraction(0), raw_factor_frac)), 6),
                "factor_rational": _frac_str(max(Fraction(0), raw_factor_frac)),
                "e_value": None,
                "e_value_rational": None,
                "day_digest": None,
            }
        )

    prior_first_crossing = prior_state.get("first_valid_crossing_day") or (
        prior_state.get("alarm_day") if prior_state.get("alarmed") and prior_state.get("support_valid", True) else None
    )
    prior_result = {
        "schema": prior_state.get("schema", "legacy-v1"),
        "origin_since": prior_state.get("origin_since") or (
            prior_state.get("last_window", {}).get("since") if isinstance(prior_state.get("last_window"), dict) else None
        ),
        "last_accepted_day": prior_state.get("last_accepted_day") or (
            prior_state.get("last_window", {}).get("until") if isinstance(prior_state.get("last_window"), dict) else None
        ),
        "prefix_digest": prior_state.get("prefix_digest"),
        "e_value": prior_state.get("e_value"),
        "e_value_rational": prior_state.get("e_value_rational"),
        "max_e_value": prior_state.get("max_e_value"),
        "max_e_value_rational": prior_state.get("max_e_value_rational"),
        "alarmed": bool(prior_state.get("alarmed", False)),
        "alarm_day": prior_state.get("alarm_day"),
        "first_valid_crossing_day": prior_first_crossing,
        "crossing_scope": "valid_on_prior_snapshot_only" if prior_first_crossing else None,
        "support_valid": prior_state.get("support_valid"),
    }
    recon_summary = (
        {
            "origin_since": reconstructed_prefix.origin_since,
            "last_accepted_day": reconstructed_prefix.last_accepted_day,
            "prefix_digest": reconstructed_prefix.prefix_digest,
            "e_value": round(reconstructed_prefix.e_value, 6) if reconstructed_prefix.e_value is not None else None,
            "e_value_rational": reconstructed_prefix.e_value_rational,
            "max_e_value_rational": reconstructed_prefix.max_e_value_rational,
            "alarmed": reconstructed_prefix.alarmed,
            "alarm_day": reconstructed_prefix.alarm_day,
            "first_valid_crossing_day": reconstructed_prefix.first_valid_crossing_day,
            "support_valid": reconstructed_prefix.support_valid,
            "alarm_status": reconstructed_prefix.alarm_status,
        }
        if reconstructed_prefix is not None
        else None
    )
    return AlarmResult(
        alpha=alpha,
        bet_fraction=bet_fraction,
        scale=scale,
        threshold=float(ALARM_THRESHOLD_FRAC),
        support_lower_bound=float(ALARM_SUPPORT_MIN_FRAC),
        support_valid=False,
        support_violations=(suppression_reason,),
        alarm_status=alarm_status,
        alarm_available=False,
        population=population,
        policy=policy,
        origin_since=prior_result["origin_since"],
        prefix_digest=str(prior_state.get("prefix_digest") or ""),
        daily_digests={},
        first_valid_crossing_day=None,
        last_accepted_day=prior_result["last_accepted_day"],
        daily=tuple(rows),
        e_value=None,
        e_value_rational=None,
        max_e_value=None,
        max_e_value_rational=None,
        alarmed=False,
        alarm_day=None,
        reset_decision=None,
        reset_ruling_digest=None,
        history_verified=False,
        history_status=history_status,
        first_affected_day=first_affected_day,
        affected_days=tuple(affected_days),
        prior_prefix_digest=str(prior_state.get("prefix_digest")) if prior_state.get("prefix_digest") else None,
        reconstructed_prefix_digest=reconstructed_prefix.prefix_digest if reconstructed_prefix else None,
        prior_report_scope=prior_report_scope,
        prior_result=prior_result,
        reconstructed_prefix_result=recon_summary,
        suppression_reason=suppression_reason,
        recovery_route=recovery_route,
        state_should_persist=False,
    )


# ---------------------------------------------------------------------------
# Core report computation
# ---------------------------------------------------------------------------


def compute_effort_report(
    issues: list[dict],
    *,
    since: date,
    until: date,
    alpha: float = ALARM_ALPHA,
    bet_fraction: float = ALARM_BET_FRACTION,
    scale: float = ALARM_SCALE,
    prior_state: dict | None = None,
    reset_decision: str | None = None,
    reset_ruling: dict[str, Any] | None = None,
    owner_ids: frozenset[str] | set[str] | None = None,
) -> dict:
    by_id = {r["id"]: r for r in issues}
    ancestry = build_ancestry(by_id)
    ready_ids = compute_ready_ids(by_id, ancestry, as_of=until)
    if owner_ids is None:
        resolved_owner_ids, owner_meta = load_owner_resource_ids()
    else:
        resolved_owner_ids = frozenset(owner_ids)
        owner_meta = {"path": "explicit-override", "available": True, "blake3": None, "owner_id_count": len(resolved_owner_ids)}

    # Identify unmapped epics (never silently dropped).
    unmapped_epics: list[dict] = []
    for r in issues:
        if r.get("issue_type") == "epic" and epic_configured_lane(r) is None:
            unmapped_epics.append(
                {
                    "id": r["id"],
                    "external_ref": r.get("external_ref"),
                    "status": r.get("status"),
                    "labels": sorted(r.get("labels") or ()),
                }
            )

    lane_closures: dict[str, int] = {l: 0 for l in LANES}
    lane_arrivals: dict[str, int] = {l: 0 for l in LANES}
    lane_open: dict[str, int] = {l: 0 for l in LANES}
    lane_ready: dict[str, int] = {l: 0 for l in LANES}
    lane_owner_ready: dict[str, int] = {l: 0 for l in LANES}
    lane_contribs: dict[str, Counter[str]] = {l: Counter() for l in LANES}
    overall_contribs: Counter[tuple[str, str]] = Counter()
    missing_closed_at: list[dict] = []

    m0_items_for_backlog: list[tuple[str, str, date | None, str | None, date | None]] = []

    series_keys = ("nine_parent", "forward_only")
    m0_series: dict[str, dict[str, int]] = {
        k: {"closures": 0, "arrivals": 0, "open": 0, "ready": 0, "owner_only_ready": 0}
        for k in series_keys
    }

    for r in issues:
        if r.get("issue_type") == "epic":
            continue
        ancs = ancestry[r["id"]]
        lane, contrib = classify_lane(r, ancs)
        status = r.get("status")
        owner_only = is_owner_only(r, resolved_owner_ids)
        s_key = (
            "nine_parent"
            if (lane == "m0-exit" and is_nine_parent_m0_exit(r, ancs))
            else ("forward_only" if lane == "m0-exit" else None)
        )

        if status not in ("closed", "tombstone"):
            lane_open[lane] += 1
            if s_key:
                m0_series[s_key]["open"] += 1
        if r["id"] in ready_ids:
            lane_ready[lane] += 1
            if owner_only:
                lane_owner_ready[lane] += 1
            if s_key:
                m0_series[s_key]["ready"] += 1
                if owner_only:
                    m0_series[s_key]["owner_only_ready"] += 1

        c_day = issue_day(r.get("created_at"))
        cl_day = issue_day(r.get("closed_at")) if status == "closed" else None
        if lane == "m0-exit" and status != "tombstone":
            m0_items_for_backlog.append((str(r["id"]), s_key or "forward_only", c_day, status, cl_day))

        if c_day is not None and since <= c_day <= until:
            lane_arrivals[lane] += 1
            if s_key:
                m0_series[s_key]["arrivals"] += 1

        if status == "closed":
            if cl_day is None:
                missing_closed_at.append(
                    {
                        "id": r["id"],
                        "external_ref": r.get("external_ref"),
                        "lane": lane,
                        "contributor": contrib,
                    }
                )
            elif since <= cl_day <= until:
                lane_closures[lane] += 1
                lane_contribs[lane][contrib] += 1
                overall_contribs[(lane, contrib)] += 1
                if s_key:
                    m0_series[s_key]["closures"] += 1

    days = date_range(since, until)
    daily_net, daily_lower_bounds, daily_member_digests = _build_m0_daily_inputs(m0_items_for_backlog, days)
    policy = build_alarm_policy("m0-exit")

    if prior_state is None or reset_decision is not None:
        alarm = run_betting_eprocess(
            daily_net,
            alpha=alpha,
            bet_fraction=bet_fraction,
            scale=scale,
            prior_state=prior_state,
            reset_decision=reset_decision,
            reset_ruling=reset_ruling,
            daily_lower_bounds=daily_lower_bounds,
            daily_member_digests=daily_member_digests,
        )
    else:
        # 1. Fail-closed parameter, policy, clock, population, corruption, and continuity checks.
        prior_last_d = _validate_prior_state_hard(
            prior_state,
            alpha=alpha,
            bet_fraction=bet_fraction,
            scale=scale,
            population="m0-exit",
            next_since=since,
        )
        p_schema = prior_state.get("schema")
        p_origin_raw = prior_state.get("origin_since")
        p_daily_digests = prior_state.get("daily_digests")
        p_prefix_digest = prior_state.get("prefix_digest")
        if p_schema != ALARM_STATE_SCHEMA:
            rec_start = (
                str(p_origin_raw)
                if p_origin_raw
                else (
                    str(prior_state["last_window"]["since"])
                    if isinstance(prior_state.get("last_window"), dict) and prior_state["last_window"].get("since")
                    else since.isoformat()
                )
            )
            alarm = _build_unavailable_alarm_result(
                alpha=alpha,
                bet_fraction=bet_fraction,
                scale=scale,
                population="m0-exit",
                policy=policy,
                daily_net=daily_net,
                daily_lower_bounds=daily_lower_bounds,
                daily_member_digests=daily_member_digests,
                prior_state=prior_state,
                alarm_status="unavailable_legacy_state",
                history_status="legacy_unverifiable",
                first_affected_day=None,
                affected_days=[],
                reconstructed_prefix=None,
                prior_report_scope="unverifiable_legacy_state",
                suppression_reason=(
                    f"legacy alarm state schema ({p_schema!r}) lacks canonical daily prefix digests ({ALARM_STATE_SCHEMA}); "
                    "cannot verify prefix against current tracker snapshot without silent splicing"
                ),
                recovery_route=(
                    f"python3 -I planning/tools/effort_split.py --since {rec_start} --until {until.isoformat()} "
                    "--issues <tracker.jsonl> --state <fresh_state_v2.json>"
                ),
            )
        elif (
            prior_last_d is None
            or not p_origin_raw
            or not isinstance(p_daily_digests, dict)
            or not p_prefix_digest
        ):
            alarm = _build_unavailable_alarm_result(
                alpha=alpha,
                bet_fraction=bet_fraction,
                scale=scale,
                population="m0-exit",
                policy=policy,
                daily_net=daily_net,
                daily_lower_bounds=daily_lower_bounds,
                daily_member_digests=daily_member_digests,
                prior_state=prior_state,
                alarm_status="unavailable_truncated_state",
                history_status="truncated_state",
                first_affected_day=None,
                affected_days=[],
                reconstructed_prefix=None,
                prior_report_scope="unverifiable_truncated_state",
                suppression_reason=(
                    "saved v2 alarm state is truncated or missing origin_since/last_accepted_day/daily_digests/prefix_digest; "
                    "cannot verify history before continuing"
                ),
                recovery_route=(
                    f"python3 -I planning/tools/effort_split.py --since {since.isoformat()} --until {until.isoformat()} "
                    "--issues <tracker.jsonl> --state <fresh_state_v2.json>"
                ),
            )
        else:
            origin_d = parse_day(str(p_origin_raw))
            if origin_d > prior_last_d:
                raise ValueError(
                    f"refused corrupt prior_state: origin_since ({origin_d.isoformat()}) > last_accepted_day ({prior_last_d.isoformat()})"
                )
            prefix_days = date_range(origin_d, prior_last_d)
            missing_digest_days = [d.isoformat() for d in prefix_days if d.isoformat() not in p_daily_digests]
            if missing_digest_days:
                alarm = _build_unavailable_alarm_result(
                    alpha=alpha,
                    bet_fraction=bet_fraction,
                    scale=scale,
                    population="m0-exit",
                    policy=policy,
                    daily_net=daily_net,
                    daily_lower_bounds=daily_lower_bounds,
                    daily_member_digests=daily_member_digests,
                    prior_state=prior_state,
                    alarm_status="unavailable_truncated_state",
                    history_status="truncated_state",
                    first_affected_day=missing_digest_days[0],
                    affected_days=missing_digest_days,
                    reconstructed_prefix=None,
                    prior_report_scope="unverifiable_truncated_state",
                    suppression_reason=(
                        f"saved v2 alarm state is truncated: missing daily_digests for {len(missing_digest_days)} day(s) "
                        f"starting at {missing_digest_days[0]}"
                    ),
                    recovery_route=(
                        f"python3 -I planning/tools/effort_split.py --since {origin_d.isoformat()} --until {until.isoformat()} "
                        "--issues <tracker.jsonl> --state <fresh_state_v2.json>"
                    ),
                )
            else:
                # 2. Reconstruct entire prefix [origin_since .. prior_last_d] from current tracker snapshot!
                pre_net, pre_lb, pre_mem = _build_m0_daily_inputs(m0_items_for_backlog, prefix_days)
                recon = run_betting_eprocess(
                    pre_net,
                    alpha=alpha,
                    bet_fraction=bet_fraction,
                    scale=scale,
                    daily_lower_bounds=pre_lb,
                    daily_member_digests=pre_mem,
                )
                affected_days = [
                    d.isoformat()
                    for d in prefix_days
                    if str(p_daily_digests.get(d.isoformat())) != recon.daily_digests[d.isoformat()]
                ]
                mismatch_reasons: list[str] = []
                if affected_days:
                    mismatch_reasons.append(
                        f"canonical daily history diverged starting on {affected_days[0]} "
                        f"({len(affected_days)} affected day(s): {affected_days[0]}..{affected_days[-1]})"
                    )
                if str(p_prefix_digest) != recon.prefix_digest:
                    mismatch_reasons.append(
                        f"prefix_digest mismatch (saved={p_prefix_digest} != reconstructed={recon.prefix_digest})"
                    )
                saved_e_rat = (
                    _frac_str(_parse_rational_exact(prior_state["e_value_rational"], "e_value_rational"))
                    if prior_state.get("e_value_rational") is not None
                    else None
                )
                saved_max_rat = (
                    _frac_str(_parse_rational_exact(prior_state["max_e_value_rational"], "max_e_value_rational"))
                    if prior_state.get("max_e_value_rational") is not None
                    else None
                )
                if saved_e_rat is not None and saved_e_rat != recon.e_value_rational:
                    mismatch_reasons.append(
                        f"prefix e_value_rational mismatch (saved={saved_e_rat} != reconstructed={recon.e_value_rational})"
                    )
                if saved_max_rat is not None and saved_max_rat != recon.max_e_value_rational:
                    mismatch_reasons.append(
                        f"prefix max_e_value_rational mismatch (saved={saved_max_rat} != reconstructed={recon.max_e_value_rational})"
                    )
                if bool(prior_state.get("support_valid", True)) != recon.support_valid:
                    mismatch_reasons.append(
                        f"prefix support_valid mismatch (saved={prior_state.get('support_valid')} != reconstructed={recon.support_valid})"
                    )
                if bool(prior_state.get("alarmed", False)) != recon.alarmed:
                    mismatch_reasons.append(
                        f"prefix alarmed state mismatch (saved={prior_state.get('alarmed')} != reconstructed={recon.alarmed})"
                    )
                if prior_state.get("alarm_day") != recon.alarm_day:
                    mismatch_reasons.append(
                        f"prefix alarm_day mismatch (saved={prior_state.get('alarm_day')!r} != reconstructed={recon.alarm_day!r})"
                    )
                if prior_state.get("first_valid_crossing_day") != recon.first_valid_crossing_day:
                    mismatch_reasons.append(
                        f"prefix first_valid_crossing_day mismatch (saved={prior_state.get('first_valid_crossing_day')!r} != reconstructed={recon.first_valid_crossing_day!r})"
                    )
                extra_digest_days = sorted(set(p_daily_digests.keys()) - {d.isoformat() for d in prefix_days})
                if extra_digest_days:
                    mismatch_reasons.append(
                        f"unexpected extra daily_digests outside [{origin_d.isoformat()}..{prior_last_d.isoformat()}]: {extra_digest_days[:5]}"
                    )

                if mismatch_reasons:
                    first_aff = affected_days[0] if affected_days else origin_d.isoformat()
                    alarm = _build_unavailable_alarm_result(
                        alpha=alpha,
                        bet_fraction=bet_fraction,
                        scale=scale,
                        population="m0-exit",
                        policy=policy,
                        daily_net=daily_net,
                        daily_lower_bounds=daily_lower_bounds,
                        daily_member_digests=daily_member_digests,
                        prior_state=prior_state,
                        alarm_status="unavailable_history_mismatch",
                        history_status="history_mismatch",
                        first_affected_day=first_aff,
                        affected_days=affected_days,
                        reconstructed_prefix=recon,
                        prior_report_scope="refers_to_different_snapshot",
                        suppression_reason="; ".join(mismatch_reasons),
                        recovery_route=(
                            f"python3 -I planning/tools/effort_split.py --since {origin_d.isoformat()} --until {until.isoformat()} "
                            "--issues <tracker.jsonl> --state <fresh_state_v2.json>"
                        ),
                    )
                else:
                    # Verified prefix matches current tracker snapshot 100%; continue cleanly!
                    alarm = run_betting_eprocess(
                        daily_net,
                        alpha=alpha,
                        bet_fraction=bet_fraction,
                        scale=scale,
                        prior_state=prior_state,
                        daily_lower_bounds=daily_lower_bounds,
                        daily_member_digests=daily_member_digests,
                        history_verified=True,
                    )

    total_closures = sum(lane_closures.values())
    total_arrivals = sum(lane_arrivals.values())

    lane_rows = []
    for lane in LANES:
        top5 = [
            {"contributor": c, "closures": n}
            for c, n in sorted(lane_contribs[lane].items(), key=lambda x: (-x[1], x[0]))[:5]
        ]
        share = (lane_closures[lane] / total_closures) if total_closures > 0 else 0.0
        lane_rows.append(
            {
                "lane": lane,
                "closures": lane_closures[lane],
                "closure_share": round(share, 6),
                "arrivals": lane_arrivals[lane],
                "net_flow": lane_arrivals[lane] - lane_closures[lane],
                "open": lane_open[lane],
                "ready": lane_ready[lane],
                "contributor_ready": lane_ready[lane] - lane_owner_ready[lane],
                "owner_only_ready": lane_owner_ready[lane],
                "top_contributors": top5,
            }
        )

    top5_overall = [
        {"lane": lane, "contributor": c, "closures": n}
        for (lane, c), n in sorted(overall_contribs.items(), key=lambda x: (-x[1], x[0]))[:5]
    ]

    for k in series_keys:
        row = m0_series[k]
        row["net_flow"] = row["arrivals"] - row["closures"]
        row["contributor_ready"] = row["ready"] - row["owner_only_ready"]

    return {
        "schema": "fchem-fw79-05-effort-split-v1",
        "snapshot_caveat": "Derived from latest tracker snapshot (.beads/issues.jsonl) without full historical event log; reopenings/reparentings reflect final state.",
        "owner_estimates_source": owner_meta,
        "window": {"since": since.isoformat(), "until": until.isoformat(), "days": len(days)},
        "totals": {
            "non_epic_issues": sum(1 for r in issues if r.get("issue_type") != "epic"),
            "epics": sum(1 for r in issues if r.get("issue_type") == "epic"),
            "closures": total_closures,
            "arrivals": total_arrivals,
            "open": sum(lane_open.values()),
            "ready": sum(lane_ready.values()),
            "contributor_ready": sum(lane_ready.values()) - sum(lane_owner_ready.values()),
            "owner_only_ready": sum(lane_owner_ready.values()),
        },
        "lanes": lane_rows,
        "m0_exit_series": m0_series,
        "top_contributors": top5_overall,
        "missing_closed_at": missing_closed_at,
        "unmapped_epics": unmapped_epics,
        "m0_exit_alarm": {
            "schema": ALARM_STATE_SCHEMA,
            "policy": alarm.policy,
            "alpha": alarm.alpha,
            "bet_fraction": alarm.bet_fraction,
            "scale": alarm.scale,
            "threshold": alarm.threshold,
            "support_lower_bound": round(alarm.support_lower_bound, 6),
            "support_lower_bound_rational": _frac_str(ALARM_SUPPORT_MIN_FRAC),
            "support_valid": alarm.support_valid,
            "support_violations": list(alarm.support_violations),
            "alarm_status": alarm.alarm_status,
            "alarm_available": alarm.alarm_available,
            "population": alarm.population,
            "origin_since": alarm.origin_since,
            "prefix_digest": alarm.prefix_digest,
            "daily_digests": dict(alarm.daily_digests),
            "first_valid_crossing_day": alarm.first_valid_crossing_day,
            "last_accepted_day": alarm.last_accepted_day,
            "e_value": round(alarm.e_value, 6) if alarm.e_value is not None else None,
            "e_value_exact": alarm.e_value,
            "e_value_rational": alarm.e_value_rational,
            "max_e_value": round(alarm.max_e_value, 6) if alarm.max_e_value is not None else None,
            "max_e_value_exact": alarm.max_e_value,
            "max_e_value_rational": alarm.max_e_value_rational,
            "alarmed": alarm.alarmed,
            "alarm_day": alarm.alarm_day,
            "reset_decision": alarm.reset_decision,
            "reset_ruling_digest": alarm.reset_ruling_digest,
            "history_verified": alarm.history_verified,
            "history_status": alarm.history_status,
            "first_affected_day": alarm.first_affected_day,
            "affected_days": list(alarm.affected_days),
            "prior_prefix_digest": alarm.prior_prefix_digest,
            "reconstructed_prefix_digest": alarm.reconstructed_prefix_digest,
            "prior_report_scope": alarm.prior_report_scope,
            "prior_result": alarm.prior_result,
            "reconstructed_prefix_result": alarm.reconstructed_prefix_result,
            "suppression_reason": alarm.suppression_reason,
            "recovery_route": alarm.recovery_route,
            "state_should_persist": alarm.state_should_persist,
            "daily": list(alarm.daily),
        },
    }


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


def emit_jsonl(
    out_path: Path,
    *,
    report: dict,
    issues_digest: str,
    script_digest: str,
    git_rev: str,
    ts_utc: str,
) -> str:
    """Write one §56.0-conformant JSON line per lane (passing `xtask check-log`)."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    win = report["window"]
    run_id = f"fw79-05-effort-{win['since']}-to-{win['until']}"
    lines: list[str] = []
    for row in report["lanes"]:
        rec = {
            "ts": ts_utc,
            "run": run_id,
            "bead": "BD-001",
            "journey": None,
            "stage": f"FW-79.05/effort/{row['lane']}",
            "crate": None,
            "git_rev": git_rev,
            "inputs": {
                "issues": issues_digest,
                "effort_split": script_digest,
            },
            "outcome": "PASS",
            "refusal": None,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 60, "rss_mib": 256, "cores": 1},
            "elapsed_ms": 1,
            "fw_bead": "FW-79.05",
            "lane": row["lane"],
            "window_since": win["since"],
            "window_until": win["until"],
            "closures": row["closures"],
            "closure_share": row["closure_share"],
            "arrivals": row["arrivals"],
            "net_flow": row["net_flow"],
            "open": row["open"],
            "ready": row["ready"],
            "missing_closed_at_count": len(report["missing_closed_at"]),
            "unmapped_epics_count": len(report["unmapped_epics"]),
        }
        if row["lane"] == "m0-exit":
            al = report["m0_exit_alarm"]
            rec["alarm_e_value"] = al["e_value"]
            rec["alarm_e_value_rational"] = al["e_value_rational"]
            rec["alarmed"] = al["alarmed"]
            rec["alarm_available"] = al["alarm_available"]
            rec["alarm_support_valid"] = al["support_valid"]
            rec["alarm_status"] = al["alarm_status"]
            rec["alarm_history_status"] = al["history_status"]
            rec["alarm_origin_since"] = al["origin_since"]
            rec["alarm_prefix_digest"] = al["prefix_digest"]
            rec["alarm_prior_prefix_digest"] = al["prior_prefix_digest"]
            rec["alarm_reconstructed_prefix_digest"] = al["reconstructed_prefix_digest"]
            rec["alarm_first_affected_day"] = al["first_affected_day"]
            rec["alarm_policy"] = al["policy"]
        lines.append(json.dumps(rec, sort_keys=True))
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return vi.b3_file(out_path)


def format_markdown(
    report: dict,
    *,
    issues_path: Path,
    issues_digest: str,
    script_digest: str,
    jsonl_path: Path | None = None,
    jsonl_digest: str | None = None,
    git_rev: str = "",
) -> str:
    w = report["window"]
    t = report["totals"]
    al = report["m0_exit_alarm"]
    lines = [
        f"# Weekly Effort Split by Lane ({w['since']} to {w['until']}, FW-79.05)",
        "",
        "Computed strictly from tracker structure (parent-child epic ancestry, `external_ref`, labels, and "
        "`docs/delivery/import_beads.py` kind rules) over `.beads/issues.jsonl`; zero title-keyword rules.",
        "",
        "## Lane summary",
        "",
        "| Lane | Closures | Share | Arrivals | Net flow | Open | Ready | Top contributors (closures) |",
        "|---|---:|---:|---:|---:|---:|---:|---|",
    ]
    for row in report["lanes"]:
        top_str = ", ".join(f"`{c['contributor']}` ({c['closures']})" for c in row["top_contributors"]) or "—"
        lines.append(
            f"| `{row['lane']}` | {row['closures']} | {row['closure_share']*100:.1f}% | "
            f"{row['arrivals']} | {row['net_flow']:+d} | {row['open']} | {row['ready']} | {top_str} |"
        )
    lines.append(
        f"| **Total** | **{t['closures']}** | **100.0%** | **{t['arrivals']}** | "
        f"**{t['arrivals'] - t['closures']:+d}** | **{t['open']}** | **{t['ready']}** | — |"
    )

    m0s = report.get("m0_exit_series")
    if m0s:
        np = m0s["nine_parent"]
        fw = m0s["forward_only"]
        lines.extend(
            [
                "",
                "## M0-exit baseline series (nine BD parents vs wider forward lane)",
                "",
                "| Scope | Closures | Arrivals | Net flow | Open | Ready (contributor / owner) |",
                "|---|---:|---:|---:|---:|---:|",
                f"| Nine BD exit parents (`BD-027..603`) | {np['closures']} | {np['arrivals']} | "
                f"{np['net_flow']:+d} | {np['open']} | {np['ready']} ({np['contributor_ready']} / {np['owner_only_ready']}) |",
                f"| Forward exit work (`FW-74`, `FW-75`, `FW-80`, `track:m0-exit`) | {fw['closures']} | {fw['arrivals']} | "
                f"{fw['net_flow']:+d} | {fw['open']} | {fw['ready']} ({fw['contributor_ready']} / {fw['owner_only_ready']}) |",
            ]
        )

    lines.extend(
        [
            "",
            "## Five largest contributors overall (closures)",
            "",
            "| Rank | Lane | Contributor | Closures |",
            "|---:|---|---|---:|",
        ]
    )
    for idx, c in enumerate(report["top_contributors"], 1):
        lines.append(f"| {idx} | `{c['lane']}` | `{c['contributor']}` | {c['closures']} |")

    if al["alarmed"]:
        alarm_state_label = f"ALARMED (day {al['alarm_day']})"
    elif not al.get("alarm_available", True):
        alarm_state_label = f"UNAVAILABLE ({al.get('alarm_status', 'unavailable')}; suppressed, never clear or alarming)"
    elif not al.get("support_valid", True):
        alarm_state_label = "UNSUPPORTED (alarm kept off; support bound violated)"
    else:
        alarm_state_label = "not alarmed"
    e_val_fmt = f"{al['e_value']:.4f} ({al.get('e_value_rational')})" if al.get("e_value") is not None else "unavailable"
    max_e_fmt = f"{al['max_e_value']:.4f} ({al.get('max_e_value_rational')})" if al.get("max_e_value") is not None else "unavailable"
    lines.extend(
        [
            "",
            "## M0-exit net-flow betting e-process alarm (Bridge Plan §11 B3)",
            "",
            f"- **Null hypothesis:** M0-exit lane is not growing (`E[arrivals - closures] <= 0`).",
            f"- **Fixed parameters (locked across runs):** `alpha = {al['alpha']}`, "
            f"`bet_fraction = {al['bet_fraction']}`, `scale = {al['scale']}`, "
            f"`threshold = 1/alpha = {al['threshold']:.1f}`, `support_lower_bound = {al.get('support_lower_bound_rational', '-100/3')}`.",
            f"- **History verification:** `{al.get('history_status', 'fresh')}` "
            f"(origin `{al.get('origin_since')}`, prefix digest `{al.get('prefix_digest')}`).",
            f"- **Support validity:** `{'valid' if al.get('support_valid', True) else 'UNSUPPORTED'}` "
            f"({len(al.get('support_violations', ()))} violation(s)).",
            f"- **Current `E_t`:** `{e_val_fmt}` (peak `{max_e_fmt}`).",
            f"- **Alarm state:** `{alarm_state_label}` "
            "(reset only by a recorded verified owner ruling).",
        ]
    )
    if al.get("suppression_reason"):
        lines.extend(
            [
                f"- **Prior report scope:** `{al.get('prior_report_scope')}` (first affected day: `{al.get('first_affected_day')}`).",
                f"- **Prior vs reconstructed prefix digest:** `{al.get('prior_prefix_digest')}` vs `{al.get('reconstructed_prefix_digest')}`.",
                f"- **Suppression reason:** {al['suppression_reason']}",
                f"- **Safe recovery route:** `{al.get('recovery_route')}`",
            ]
        )
    lines.extend(
        [
            "",
            "| Day | Arrivals | Closures | Net `x_t` | Lower bound | Support | Factor | `E_t` |",
            "|---|---:|---:|---:|---:|---|---:|---:|",
        ]
    )
    for d in al["daily"]:
        lb_str = f"{d['lower_bound']:.0f}" if d.get("lower_bound") is not None else "—"
        e_str = f"{d['e_value']:.4f}" if d.get("e_value") is not None else "off"
        lines.append(
            f"| {d['day']} | {d['arrivals']} | {d['closures']} | {d['net_flow']:+d} | "
            f"{lb_str} | {'ok' if d.get('support_ok', True) else 'violated'} | {d['factor']:.4f} | {e_str} |"
        )

    lines.extend(
        [
            "",
            "## Structural integrity checks",
            "",
            f"- **Closed beads missing `closed_at`:** {len(report['missing_closed_at'])} "
            "(reported explicitly, never silently dropped).",
            f"- **Epics outside explicit lane mapping (`unmapped_epics`):** {len(report['unmapped_epics'])} "
            "(historical completed M0/week-1 plan epics not in the 9 M0-exit epics or M1+ product crates; "
            "reported explicitly, never dropped).",
        ]
    )
    if report["missing_closed_at"]:
        lines.append("")
        for m in report["missing_closed_at"][:20]:
            lines.append(f"  - `{m['id']}` (`{m['external_ref']}`, lane `{m['lane']}`)")

    open_unmapped = [e for e in report["unmapped_epics"] if e["status"] not in ("closed", "tombstone")]
    lines.append(f"- **Open unmapped epics:** {len(open_unmapped)}")
    for e in open_unmapped[:20]:
        lines.append(f"  - `{e['external_ref'] or e['id']}` (`{e['id']}`, labels={e['labels']})")

    try:
        rel_issues = issues_path.resolve().relative_to(ROOT.resolve()).as_posix()
    except ValueError:
        rel_issues = issues_path.as_posix()
    lines.extend(
        [
            "",
            "## Reproducibility",
            "",
            f"- **Tracker:** `{rel_issues}` (`{issues_digest}`)",
            f"- **Script:** `planning/tools/effort_split.py` (`{script_digest}`)",
            f"- **Git rev:** `{git_rev}`",
        ]
    )
    if jsonl_path is not None and jsonl_digest is not None:
        lines.append(f"- **§56.0 JSONL log:** `{jsonl_path.as_posix()}` (`{jsonl_digest}`, {len(LANES)} rows)")
    lines.append("")
    return "\n".join(lines)


def _merge_ready_record(ready_row: dict, tracker_row: dict | None) -> tuple[dict, list[str]]:
    """Resolve a sparse `br ready --json` record against the full `.beads/issues.jsonl` row by id.

    The full tracker is authoritative for structural fields (`external_ref`, `dependencies`,
    `issue_type`, `labels`). Missing optional fields in the sparse row cannot erase structure,
    and contradictory structural hints in the sparse row are exposed as conflicts rather than
    silently overriding tracker truth (FW-79.16).
    """
    if tracker_row is None:
        return dict(ready_row), []
    conflicts: list[str] = []
    iid = str(tracker_row.get("id", ready_row.get("id", "")))
    merged = dict(tracker_row)

    # Contradictory external_ref in sparse row must NEVER overwrite canonical tracker external_ref!
    t_ref = (tracker_row.get("external_ref") or "").strip()
    r_ref = (ready_row.get("external_ref") or "").strip()
    if r_ref and t_ref and r_ref != t_ref:
        conflicts.append(f"{iid}: contradictory external_ref (ready={r_ref!r} != tracker={t_ref!r})")
    elif r_ref and not t_ref:
        conflicts.append(f"{iid}: sparse row injected external_ref {r_ref!r} absent from tracker")

    # Closed/tombstone status in tracker contradicts ready membership (stale snapshot!).
    t_status = str(tracker_row.get("status") or "")
    if t_status in ("closed", "tombstone"):
        conflicts.append(f"{iid}: ready membership contradicts tracker status={t_status!r} (stale snapshot)")

    # Contradictory parent-child edge in sparse row cannot overwrite tracker hierarchy.
    t_parents = {
        d.get("depends_on_id")
        for d in (tracker_row.get("dependencies") or ())
        if isinstance(d, dict) and d.get("type") == "parent-child"
    }
    r_parents = {
        d.get("depends_on_id")
        for d in (ready_row.get("dependencies") or ())
        if isinstance(d, dict) and d.get("type") == "parent-child"
    }
    if r_parents and r_parents != t_parents:
        conflicts.append(f"{iid}: contradictory parent-child edges (ready={sorted(r_parents)} != tracker={sorted(t_parents)})")

    # Contradictory issue_type.
    t_type = str(tracker_row.get("issue_type") or "")
    r_type = str(ready_row.get("issue_type") or "")
    if r_type and t_type and r_type != t_type:
        conflicts.append(f"{iid}: contradictory issue_type (ready={r_type!r} != tracker={t_type!r})")

    # Keep tracker's canonical labels/dependencies/external_ref/issue_type intact (never let sparse hints alter lane!).
    return merged, conflicts


def compute_ready_supply(
    ready_items: list[dict],
    tracker_issues: list[dict] | None = None,
    *,
    owner_ids: frozenset[str] | set[str] | None = None,
    strict_contributor: bool = False,
    estimates_path: Path | None = None,
) -> dict:
    """Classify a `br ready --json` list by lane after joining sparse rows against tracker issues.

    Reports both the literal supply test (`m0-exit + product > 0`) and the operational count of
    contributor-startable ready engineering work, preserving owner-only items (e.g. `BD-561.05`)
    even when contributor work is also available. Rejects unknown IDs (against full tracker),
    conflicting duplicate membership, and contradictory structural metadata as stale/invalid
    snapshots (`exit_code = 2`), never letting them create positive supply (FW-79.16, FW-79.18).
    """
    if owner_ids is None:
        resolved_owner_ids, owner_meta = load_owner_resource_ids(estimates_path)
    else:
        resolved_owner_ids = frozenset(owner_ids)
        owner_meta = {"path": "explicit-override", "available": True, "blake3": None, "owner_id_count": len(resolved_owner_ids)}

    by_id: dict[str, dict] = {}
    duplicate_tracker_conflicts: list[str] = []
    for r in tracker_issues or ():
        if not isinstance(r, dict) or not r.get("id"):
            raise ValueError("malformed tracker issue row (missing id)")
        iid = str(r["id"])
        if iid in by_id and json.dumps(by_id[iid], sort_keys=True) != json.dumps(r, sort_keys=True):
            duplicate_tracker_conflicts.append(f"{iid}: conflicting duplicate rows in tracker")
        by_id[iid] = r

    has_full_tracker = any(r.get("issue_type") != "epic" for r in by_id.values())

    # Deduplicate identical membership rows; expose conflicting duplicates or malformed rows.
    seen_ready_raw: dict[str, dict] = {}
    resolved_ready: dict[str, dict] = {}
    unknown_ready_ids: list[str] = []
    structural_conflicts: list[str] = list(duplicate_tracker_conflicts)

    for r in ready_items:
        if not isinstance(r, dict) or not r.get("id"):
            raise ValueError("malformed ready item (missing id)")
        iid = str(r["id"])
        if iid in seen_ready_raw:
            if json.dumps(seen_ready_raw[iid], sort_keys=True) != json.dumps(r, sort_keys=True):
                structural_conflicts.append(f"{iid}: conflicting duplicate ready membership rows")
            continue
        seen_ready_raw[iid] = r
        tracker_row = by_id.get(iid)
        if tracker_row is None and has_full_tracker:
            unknown_ready_ids.append(iid)
            continue
        merged, row_conflicts = _merge_ready_record(r, tracker_row)
        if row_conflicts:
            structural_conflicts.extend(row_conflicts)
            continue
        by_id[iid] = merged
        resolved_ready[iid] = merged

    unknown_ready_ids.sort()
    structural_conflicts.sort()
    ancestry = build_ancestry(by_id)

    # Sort canonically by id so input order never changes output.
    non_epic_ready = sorted(
        (r for r in resolved_ready.values() if r.get("issue_type") != "epic"),
        key=lambda r: str(r.get("id", "")),
    )

    counts: dict[str, int] = {lane: 0 for lane in LANES}
    owner_only_counts: dict[str, int] = {lane: 0 for lane in LANES}
    contributor_counts: dict[str, int] = {lane: 0 for lane in LANES}
    unmapped_ready_epics: list[dict] = []
    owner_only_items: list[dict] = []
    items_out: list[dict] = []

    for r in non_epic_ready:
        ancs = ancestry.get(str(r["id"]), [])
        unmapped_ancs = [
            a for a in ancs if a.get("issue_type") == "epic" and epic_configured_lane(a) is None
        ]
        lane, contrib = classify_lane(r, ancs)
        owner_only = is_owner_only(r, resolved_owner_ids)
        if unmapped_ancs:
            for ua in unmapped_ancs:
                unmapped_ready_epics.append(
                    {
                        "bead_id": r["id"],
                        "bead_ref": r.get("external_ref"),
                        "epic_id": ua["id"],
                        "epic_ref": ua.get("external_ref"),
                        "epic_title": ua.get("title", ""),
                    }
                )
        counts[lane] += 1
        if owner_only:
            owner_only_counts[lane] += 1
            owner_only_items.append(
                {
                    "id": r["id"],
                    "external_ref": r.get("external_ref"),
                    "lane": lane,
                    "contributor": contrib,
                }
            )
        else:
            contributor_counts[lane] += 1
        items_out.append(
            {
                "id": r["id"],
                "external_ref": r.get("external_ref"),
                "lane": lane,
                "contributor": contrib,
                "owner_only": owner_only,
                "contributor_startable": not owner_only,
            }
        )

    total = len(non_epic_ready)
    product_n = counts["product"]
    m0_n = counts["m0-exit"]
    snapshot_valid = (len(unknown_ready_ids) == 0) and (len(structural_conflicts) == 0)
    literal_supply_ok = snapshot_valid and ((product_n + m0_n) > 0)
    operational_engineering_ready = (contributor_counts["product"] + contributor_counts["m0-exit"]) if snapshot_valid else 0
    contributor_can_start = operational_engineering_ready > 0
    owner_eng_n = owner_only_counts["product"] + owner_only_counts["m0-exit"]
    owner_eng_names = [
        str(x["external_ref"] or x["id"])
        for x in owner_only_items
        if x["lane"] in ("m0-exit", "product")
    ]
    lane_summary = ", ".join(f"{lane}={counts[lane]}" for lane in LANES)
    unmapped_names = sorted(
        {
            str(u["epic_ref"] or u["epic_id"])
            for u in unmapped_ready_epics
        }
    )
    suffix_parts: list[str] = []
    if unmapped_names:
        suffix_parts.append(f"unmapped epics: {', '.join(unmapped_names)}")
    if owner_only_items:
        all_owner_names = ", ".join(str(x["external_ref"] or x["id"]) for x in owner_only_items)
        suffix_parts.append(f"owner-only: {len(owner_only_items)} [{all_owner_names}]")
    if not owner_meta.get("available"):
        suffix_parts.append("owner-estimates-source: UNAVAILABLE")
    suffix = ("; " + "; ".join(suffix_parts)) if suffix_parts else ""

    membership_ids = sorted(seen_ready_raw.keys())
    membership_digest = _b3_inproc(("\n".join(membership_ids) + "\n").encode("utf-8"))

    if not snapshot_valid:
        exit_code = 2
        prob_parts: list[str] = []
        if unknown_ready_ids:
            prob_parts.append(f"unknown ready IDs: {', '.join(unknown_ready_ids)}")
        if structural_conflicts:
            prob_parts.append(f"structural conflicts: {'; '.join(structural_conflicts)}")
        message = f"INVALID/STALE ready snapshot ({'; '.join(prob_parts)}; {lane_summary}{suffix})"
    elif total == 0:
        exit_code = 1
        message = "ready queue empty (0 ready beads; product=0, m0-exit=0; contributor-startable=0)"
    elif not literal_supply_ok:
        exit_code = 1
        message = (
            f"WARN ready queue has no product or m0-exit bead "
            f"({lane_summary}; contributor-startable product+m0-exit=0{suffix})"
        )
    elif not contributor_can_start:
        exit_code = 1 if strict_contributor else 0
        owner_tag = ", ".join(owner_eng_names) if owner_eng_names else "owner-only"
        message = (
            f"OK literal ready supply, WARN no contributor-startable product/m0-exit work "
            f"({lane_summary}; contributor-startable product+m0-exit=0; owner-only product+m0-exit={owner_eng_n} [{owner_tag}]{suffix})"
        )
    else:
        exit_code = 0
        message = (
            f"OK ready queue supply ({lane_summary}; "
            f"contributor-startable product+m0-exit={operational_engineering_ready}{suffix})"
        )

    return {
        "schema": "fchem-fw79-06-ready-supply-v1",
        "snapshot_valid": snapshot_valid,
        "unknown_ready_ids": unknown_ready_ids,
        "structural_conflicts": structural_conflicts,
        "membership_digest": membership_digest,
        "owner_estimates_source": owner_meta,
        "total": total,
        "counts": counts,
        "contributor_counts": contributor_counts,
        "owner_only_counts": owner_only_counts,
        "literal_supply_ok": literal_supply_ok,
        "operational_engineering_ready": operational_engineering_ready,
        "contributor_can_start": contributor_can_start,
        "owner_only_items": owner_only_items,
        "exit_code": exit_code,
        "ok": exit_code == 0,
        "message": message,
        "unmapped_ready_epics": unmapped_ready_epics,
        "items": items_out,
    }


def emit_ready_jsonl(
    out_path: Path,
    *,
    supply: dict,
    source_digest: str,
    script_digest: str,
    git_rev: str,
    ts_utc: str,
) -> str:
    """Write one §56.0-conformant JSON line for `FW-79.06` (`stage = FW-79.06/ready-supply`)."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    rec = {
        "ts": ts_utc,
        "run": f"fw79-06-ready-supply-{ts_utc}",
        "bead": "BD-001",
        "journey": None,
        "stage": "FW-79.06/ready-supply",
        "crate": None,
        "git_rev": git_rev,
        "inputs": {
            "ready_queue": source_digest,
            "effort_split": script_digest,
        },
        "outcome": "PASS" if supply["ok"] else "FAIL",
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": 60, "rss_mib": 256, "cores": 1},
        "elapsed_ms": 1,
        "fw_bead": "FW-79.06",
        "snapshot_valid": supply["snapshot_valid"],
        "unknown_ready_ids": supply["unknown_ready_ids"],
        "structural_conflicts": supply["structural_conflicts"],
        "membership_digest": supply["membership_digest"],
        "owner_estimates_source": supply["owner_estimates_source"],
        "total": supply["total"],
        "counts": supply["counts"],
        "contributor_counts": supply["contributor_counts"],
        "owner_only_counts": supply["owner_only_counts"],
        "literal_supply_ok": supply["literal_supply_ok"],
        "operational_engineering_ready": supply["operational_engineering_ready"],
        "contributor_can_start": supply["contributor_can_start"],
        "owner_only_items": [str(x["external_ref"] or x["id"]) for x in supply["owner_only_items"]],
        "unmapped_ready_epics": [
            str(u["epic_ref"] or u["epic_id"]) for u in supply["unmapped_ready_epics"]
        ],
        "message": supply["message"],
    }
    out_path.write_text(json.dumps(rec, sort_keys=True) + "\n", encoding="utf-8")
    return vi.b3_file(out_path)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="FW-79.05/FW-79.06 hierarchy-based effort split and ready-queue supply check")
    parser.add_argument("--ready", action="store_true", help="Check `br ready --json` (or --ready-file) supply by lane (FW-79.06)")
    parser.add_argument("--ready-file", type=Path, default=None, help="Optional saved `br ready --json` file for --ready")
    parser.add_argument("--strict-contributor", action="store_true", help="With --ready, exit 1 unless contributor-startable product/m0-exit work exists")
    parser.add_argument("--since", default=None, help="Start date YYYY-MM-DD (inclusive; required unless --ready or --days)")
    parser.add_argument("--days", type=int, default=None, help="Inclusive UTC day count ending at --until (e.g. 7 gives until-6d..until)")
    parser.add_argument("--until", default=None, help="End date YYYY-MM-DD (inclusive; default: today UTC)")
    parser.add_argument("--issues", type=Path, default=ROOT / ".beads/issues.jsonl", help="Path to issues.jsonl")
    parser.add_argument("--state", type=Path, default=None, help="Optional persisted alarm state JSON (locks alpha/bet_fraction)")
    parser.add_argument("--alpha", type=float, default=ALARM_ALPHA, help="Alarm significance level (locked to 0.05)")
    parser.add_argument("--bet-fraction", type=float, default=ALARM_BET_FRACTION, help="Bet fraction (locked to 0.75)")
    parser.add_argument("--scale", type=float, default=ALARM_SCALE, help="Bet scale (locked to 25.0)")
    parser.add_argument("--reset-decision", default=None, help="Recorded owner decision reference to reset a latched alarm (requires --reset-ruling-file)")
    parser.add_argument("--reset-ruling-file", type=Path, default=None, help="JSON owner-ruling evidence file authorizing --reset-decision")
    parser.add_argument("--jsonl", type=Path, default=None, help="Write §56.0 JSONL output here")
    parser.add_argument("--report", type=Path, default=None, help="Write Markdown report here")
    parser.add_argument("--json", action="store_true", help="Emit canonical JSON output to stdout")
    args = parser.parse_args(argv)

    if args.ready:
        if args.ready_file is not None:
            raw_ready = args.ready_file.read_bytes()
        else:
            raw_ready = subprocess.check_output(
                ["br", "ready", "--json", "--lock-timeout", "60000"], timeout=60
            )
        parsed = json.loads(raw_ready.decode("utf-8"))
        ready_items = parsed["issues"] if isinstance(parsed, dict) and "issues" in parsed else parsed
        if not isinstance(ready_items, list):
            raise ValueError("expected a JSON list from ready input")
        tracker_issues = load_issues(args.issues) if args.issues.is_file() else []
        supply = compute_ready_supply(
            ready_items, tracker_issues, strict_contributor=args.strict_contributor
        )
        if args.jsonl is not None:
            emit_ready_jsonl(
                args.jsonl,
                supply=supply,
                source_digest=vi.b3_bytes(raw_ready),
                script_digest=vi.b3_file(Path(__file__).resolve()),
                git_rev=current_git_rev(),
                ts_utc=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
            )
        if args.json:
            print(json.dumps(supply, indent=2, sort_keys=True))
        else:
            print(supply["message"])
        return int(supply["exit_code"])

    until = parse_day(args.until) if args.until else datetime.now(timezone.utc).date()
    if args.since and args.days is not None:
        parser.error("pass either --since or --days, not both")
    if args.days is not None:
        if args.days < 1:
            parser.error("--days must be >= 1")
        since = until - timedelta(days=args.days - 1)
    elif args.since:
        since = parse_day(args.since)
    else:
        parser.error("--since or --days is required unless --ready is set")

    prior_state: dict | None = None
    if args.state is not None and args.state.is_file():
        try:
            prior_state = json.loads(args.state.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            raise ValueError(f"refused corrupt or truncated prior_state JSON ({args.state}): {exc}") from exc

    reset_ruling: dict | None = None
    if args.reset_ruling_file is not None:
        if not args.reset_ruling_file.is_file():
            raise ValueError(f"reset ruling file not found: {args.reset_ruling_file}")
        try:
            reset_ruling = json.loads(args.reset_ruling_file.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            raise ValueError(f"invalid reset ruling JSON ({args.reset_ruling_file}): {exc}") from exc
        if isinstance(reset_ruling, dict) and not reset_ruling.get("ruling_digest"):
            reset_ruling["ruling_digest"] = vi.b3_file(args.reset_ruling_file)

    issues = load_issues(args.issues)
    report = compute_effort_report(
        issues,
        since=since,
        until=until,
        alpha=args.alpha,
        bet_fraction=args.bet_fraction,
        scale=args.scale,
        prior_state=prior_state,
        reset_decision=args.reset_decision,
        reset_ruling=reset_ruling,
    )

    if args.state is not None and report["m0_exit_alarm"].get("state_should_persist", False):
        al = report["m0_exit_alarm"]
        state_payload = {
            "schema": ALARM_STATE_SCHEMA,
            "policy": al["policy"],
            "alpha": al["alpha"],
            "bet_fraction": al["bet_fraction"],
            "scale": al["scale"],
            "support_lower_bound": al["support_lower_bound"],
            "support_lower_bound_rational": al["support_lower_bound_rational"],
            "support_valid": al["support_valid"],
            "support_violations": al["support_violations"],
            "alarm_status": al["alarm_status"],
            "alarm_available": al["alarm_available"],
            "population": al["population"],
            "origin_since": al["origin_since"],
            "prefix_digest": al["prefix_digest"],
            "daily_digests": al["daily_digests"],
            "first_valid_crossing_day": al["first_valid_crossing_day"],
            "last_accepted_day": al["last_accepted_day"],
            "e_value": al["e_value"],
            "e_value_exact": al["e_value_exact"],
            "e_value_rational": al["e_value_rational"],
            "max_e_value": al["max_e_value"],
            "max_e_value_exact": al["max_e_value_exact"],
            "max_e_value_rational": al["max_e_value_rational"],
            "alarmed": al["alarmed"],
            "alarm_day": al["alarm_day"],
            "reset_decision": al["reset_decision"],
            "reset_ruling_digest": al["reset_ruling_digest"],
            "last_window": report["window"],
        }
        _write_json_atomic(args.state, state_payload)

    issues_digest = vi.b3_file(args.issues)
    script_digest = vi.b3_file(Path(__file__).resolve())
    git_rev = current_git_rev()
    ts_utc = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    jsonl_digest: str | None = None
    if args.jsonl is not None:
        jsonl_digest = emit_jsonl(
            args.jsonl,
            report=report,
            issues_digest=issues_digest,
            script_digest=script_digest,
            git_rev=git_rev,
            ts_utc=ts_utc,
        )

    md = format_markdown(
        report,
        issues_path=args.issues,
        issues_digest=issues_digest,
        script_digest=script_digest,
        jsonl_path=args.jsonl,
        jsonl_digest=jsonl_digest,
        git_rev=git_rev,
    )
    if args.report is not None:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(md, encoding="utf-8")

    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        print(md)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except ValueError as exc:
        sys.stderr.write(f"ERROR: {exc}\n")
        sys.exit(2)
