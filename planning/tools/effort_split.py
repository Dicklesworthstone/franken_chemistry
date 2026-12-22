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
import json
from pathlib import Path
import re
import subprocess
import sys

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

# Fixed betting e-process parameters (bridge plan §11 B3; FW-79.05).
# Changing ALPHA, BET_FRACTION, or BET_SCALE between runs is refused fail-closed.
ALARM_ALPHA: float = 0.05
ALARM_BET_FRACTION: float = 0.75
ALARM_SCALE: float = 25.0  # factor = 1 + (0.75 / 25.0) * x_t = 1 + 0.03 * x_t; strictly > 0 for x_t > -33.33
ALARM_THRESHOLD: float = 1.0 / ALARM_ALPHA  # 20.0

# ---------------------------------------------------------------------------
# Explicit configuration table mapping epics (by external_ref) to lanes.
# Any epic present in the tracker and not covered by a row here (or by the
# explicit M1+ product/M0 plan-epic rules below) is reported in `unmapped_epics`.
# ---------------------------------------------------------------------------

M0_EXIT_EPICS: frozenset[str] = frozenset(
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
        "FW-74",
        "FW-75",
        "FW-80",
    }
)

PRODUCT_EPICS: frozenset[str] = frozenset(
    {
        "FW-51",
        "FW-76",
        "FW-77",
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


@dataclass(frozen=True)
class AlarmResult:
    alpha: float
    bet_fraction: float
    scale: float
    threshold: float
    daily: tuple[dict, ...]
    e_value: float
    max_e_value: float
    alarmed: bool
    alarm_day: str | None
    reset_decision: str | None


def run_betting_eprocess(
    daily_net: list[tuple[str, int, int]],
    *,
    alpha: float = ALARM_ALPHA,
    bet_fraction: float = ALARM_BET_FRACTION,
    scale: float = ALARM_SCALE,
    prior_state: dict | None = None,
    reset_decision: str | None = None,
) -> AlarmResult:
    """Betting e-process against H0: mean(x_t) <= 0 (lane is not growing).

    Factor per day: `f_t = max(0.0, 1.0 + (bet_fraction / scale) * x_t)`.
    For any daily net flow bounded below by `-scale / bet_fraction` with E[x_t] <= 0,
    E[f_t | F_{t-1}] <= 1, so by Ville's inequality P_H0(sup_t E_t >= 1/alpha) <= alpha.

    Refuses any change to `alpha`, `bet_fraction`, or `scale` relative to the fixed script
    constants or any persisted prior state. Once alarmed, latches until `reset_decision` is
    recorded.
    """
    if not (0.0 < alpha < 1.0):
        raise ValueError(f"alpha must be in (0, 1), got {alpha}")
    if not (0.0 < bet_fraction < 1.0):
        raise ValueError(f"bet_fraction must be in (0, 1), got {bet_fraction}")
    if scale <= 0.0:
        raise ValueError(f"scale must be positive, got {scale}")

    # Refuse parameter changes relative to the fixed script constants.
    if abs(alpha - ALARM_ALPHA) > 1e-12 or abs(bet_fraction - ALARM_BET_FRACTION) > 1e-12 or abs(scale - ALARM_SCALE) > 1e-12:
        raise ValueError(
            f"refused alarm parameter change: fixed constants are alpha={ALARM_ALPHA}, "
            f"bet_fraction={ALARM_BET_FRACTION}, scale={ALARM_SCALE}; got "
            f"alpha={alpha}, bet_fraction={bet_fraction}, scale={scale}"
        )

    if prior_state is not None:
        p_alpha = float(prior_state.get("alpha", ALARM_ALPHA))
        p_bet = float(prior_state.get("bet_fraction", ALARM_BET_FRACTION))
        p_scale = float(prior_state.get("scale", ALARM_SCALE))
        if abs(p_alpha - alpha) > 1e-12 or abs(p_bet - bet_fraction) > 1e-12 or abs(p_scale - scale) > 1e-12:
            raise ValueError(
                f"refused alarm parameter change between runs: prior state locked "
                f"(alpha={p_alpha}, bet_fraction={p_bet}, scale={p_scale}), "
                f"attempted (alpha={alpha}, bet_fraction={bet_fraction}, scale={scale})"
            )

    threshold = 1.0 / alpha
    e_val = 1.0
    max_e = 1.0
    alarmed = False
    alarm_day: str | None = None
    recorded_reset: str | None = None

    if prior_state is not None:
        if prior_state.get("alarmed") and not reset_decision:
            alarmed = True
            alarm_day = prior_state.get("alarm_day")
            e_val = float(prior_state.get("e_value", 1.0))
            max_e = float(prior_state.get("max_e_value", e_val))
        elif reset_decision:
            recorded_reset = reset_decision.strip()
            if not recorded_reset:
                raise ValueError("reset_decision must be a non-empty owner decision reference")

    rows: list[dict] = []
    slope = bet_fraction / scale
    for day_str, arr, clo in daily_net:
        x = arr - clo
        factor = max(0.0, 1.0 + slope * float(x))
        e_val *= factor
        if e_val > max_e:
            max_e = e_val
        if not alarmed and e_val >= threshold:
            alarmed = True
            alarm_day = day_str
        rows.append(
            {
                "day": day_str,
                "arrivals": arr,
                "closures": clo,
                "net_flow": x,
                "factor": round(factor, 6),
                "e_value": round(e_val, 6),
            }
        )

    return AlarmResult(
        alpha=alpha,
        bet_fraction=bet_fraction,
        scale=scale,
        threshold=threshold,
        daily=tuple(rows),
        e_value=e_val,
        max_e_value=max_e,
        alarmed=alarmed,
        alarm_day=alarm_day,
        reset_decision=recorded_reset,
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
) -> dict:
    by_id = {r["id"]: r for r in issues}
    ancestry = build_ancestry(by_id)
    ready_ids = compute_ready_ids(by_id, ancestry, as_of=until)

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
    lane_contribs: dict[str, Counter[str]] = {l: Counter() for l in LANES}
    overall_contribs: Counter[tuple[str, str]] = Counter()
    missing_closed_at: list[dict] = []

    m0_daily_arr: Counter[str] = Counter()
    m0_daily_clo: Counter[str] = Counter()

    for r in issues:
        if r.get("issue_type") == "epic":
            continue
        lane, contrib = classify_lane(r, ancestry[r["id"]])
        status = r.get("status")

        if status not in ("closed", "tombstone"):
            lane_open[lane] += 1
        if r["id"] in ready_ids:
            lane_ready[lane] += 1

        c_day = issue_day(r.get("created_at"))
        if c_day is not None and since <= c_day <= until:
            lane_arrivals[lane] += 1
            if lane == "m0-exit":
                m0_daily_arr[c_day.isoformat()] += 1

        if status == "closed":
            cl_day = issue_day(r.get("closed_at"))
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
                if lane == "m0-exit":
                    m0_daily_clo[cl_day.isoformat()] += 1

    days = date_range(since, until)
    daily_net = [
        (d.isoformat(), m0_daily_arr[d.isoformat()], m0_daily_clo[d.isoformat()]) for d in days
    ]
    alarm = run_betting_eprocess(
        daily_net,
        alpha=alpha,
        bet_fraction=bet_fraction,
        scale=scale,
        prior_state=prior_state,
        reset_decision=reset_decision,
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
                "top_contributors": top5,
            }
        )

    top5_overall = [
        {"lane": lane, "contributor": c, "closures": n}
        for (lane, c), n in sorted(overall_contribs.items(), key=lambda x: (-x[1], x[0]))[:5]
    ]

    return {
        "schema": "fchem-fw79-05-effort-split-v1",
        "window": {"since": since.isoformat(), "until": until.isoformat(), "days": len(days)},
        "totals": {
            "non_epic_issues": sum(1 for r in issues if r.get("issue_type") != "epic"),
            "epics": sum(1 for r in issues if r.get("issue_type") == "epic"),
            "closures": total_closures,
            "arrivals": total_arrivals,
            "open": sum(lane_open.values()),
            "ready": sum(lane_ready.values()),
        },
        "lanes": lane_rows,
        "top_contributors": top5_overall,
        "missing_closed_at": missing_closed_at,
        "unmapped_epics": unmapped_epics,
        "m0_exit_alarm": {
            "alpha": alarm.alpha,
            "bet_fraction": alarm.bet_fraction,
            "scale": alarm.scale,
            "threshold": alarm.threshold,
            "e_value": round(alarm.e_value, 6),
            "max_e_value": round(alarm.max_e_value, 6),
            "alarmed": alarm.alarmed,
            "alarm_day": alarm.alarm_day,
            "reset_decision": alarm.reset_decision,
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
            rec["alarm_e_value"] = report["m0_exit_alarm"]["e_value"]
            rec["alarmed"] = report["m0_exit_alarm"]["alarmed"]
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

    lines.extend(
        [
            "",
            "## M0-exit net-flow betting e-process alarm (Bridge Plan §11 B3)",
            "",
            f"- **Null hypothesis:** M0-exit lane is not growing (`E[arrivals - closures] <= 0`).",
            f"- **Fixed parameters (locked across runs):** `alpha = {al['alpha']}`, "
            f"`bet_fraction = {al['bet_fraction']}`, `scale = {al['scale']}`, "
            f"`threshold = 1/alpha = {al['threshold']:.1f}`.",
            f"- **Current `E_t`:** `{al['e_value']:.4f}` (peak `{al['max_e_value']:.4f}`).",
            f"- **Alarm state:** `{'ALARMED (day ' + str(al['alarm_day']) + ')' if al['alarmed'] else 'not alarmed'}` "
            "(reset only by a recorded owner decision).",
            "",
            "| Day | Arrivals | Closures | Net `x_t` | Factor | `E_t` |",
            "|---|---:|---:|---:|---:|---:|",
        ]
    )
    for d in al["daily"]:
        lines.append(
            f"| {d['day']} | {d['arrivals']} | {d['closures']} | {d['net_flow']:+d} | "
            f"{d['factor']:.4f} | {d['e_value']:.4f} |"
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


def compute_ready_supply(
    ready_items: list[dict],
    tracker_issues: list[dict] | None = None,
) -> dict:
    """Classify a `br ready --json` list by lane, reporting any unmapped parent epics by name."""
    by_id: dict[str, dict] = {}
    for r in tracker_issues or ():
        by_id[str(r["id"])] = r
    for r in ready_items:
        by_id[str(r["id"])] = r
    ancestry = build_ancestry(by_id)

    # Sort canonically by id so input order never changes output.
    non_epic_ready = sorted(
        (r for r in ready_items if r.get("issue_type") != "epic"),
        key=lambda r: str(r.get("id", "")),
    )

    counts: dict[str, int] = {lane: 0 for lane in LANES}
    unmapped_ready_epics: list[dict] = []
    items_out: list[dict] = []

    for r in non_epic_ready:
        ancs = ancestry.get(str(r["id"]), [])
        unmapped_ancs = [
            a for a in ancs if a.get("issue_type") == "epic" and epic_configured_lane(a) is None
        ]
        lane, contrib = classify_lane(r, ancs)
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
        items_out.append(
            {
                "id": r["id"],
                "external_ref": r.get("external_ref"),
                "lane": lane,
                "contributor": contrib,
            }
        )

    total = len(non_epic_ready)
    product_n = counts["product"]
    m0_n = counts["m0-exit"]
    lane_summary = ", ".join(f"{lane}={counts[lane]}" for lane in LANES)
    unmapped_names = sorted(
        {
            str(u["epic_ref"] or u["epic_id"])
            for u in unmapped_ready_epics
        }
    )

    if total == 0:
        exit_code = 1
        message = "ready queue empty (0 ready beads; product=0, m0-exit=0)"
    elif product_n == 0 and m0_n == 0:
        exit_code = 1
        suffix = f"; unmapped epics: {', '.join(unmapped_names)}" if unmapped_names else ""
        message = f"WARN ready queue has no product or m0-exit bead ({lane_summary}{suffix})"
    else:
        exit_code = 0
        suffix = f"; unmapped epics: {', '.join(unmapped_names)}" if unmapped_names else ""
        message = f"OK ready queue supply ({lane_summary}{suffix})"

    return {
        "schema": "fchem-fw79-06-ready-supply-v1",
        "total": total,
        "counts": counts,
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
        "total": supply["total"],
        "counts": supply["counts"],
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
    parser.add_argument("--since", default=None, help="Start date YYYY-MM-DD (inclusive; required unless --ready)")
    parser.add_argument("--until", default=None, help="End date YYYY-MM-DD (inclusive; default: today UTC)")
    parser.add_argument("--issues", type=Path, default=ROOT / ".beads/issues.jsonl", help="Path to issues.jsonl")
    parser.add_argument("--state", type=Path, default=None, help="Optional persisted alarm state JSON (locks alpha/bet_fraction)")
    parser.add_argument("--alpha", type=float, default=ALARM_ALPHA, help="Alarm significance level (locked to 0.05)")
    parser.add_argument("--bet-fraction", type=float, default=ALARM_BET_FRACTION, help="Bet fraction (locked to 0.75)")
    parser.add_argument("--scale", type=float, default=ALARM_SCALE, help="Bet scale (locked to 25.0)")
    parser.add_argument("--reset-decision", default=None, help="Recorded owner decision reference to reset a latched alarm")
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
        supply = compute_ready_supply(ready_items, tracker_issues)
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

    if not args.since:
        parser.error("--since is required unless --ready is set")

    since = parse_day(args.since)
    until = parse_day(args.until) if args.until else datetime.now(timezone.utc).date()

    prior_state: dict | None = None
    if args.state is not None and args.state.is_file():
        prior_state = json.loads(args.state.read_text(encoding="utf-8"))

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
    )

    if args.state is not None:
        args.state.parent.mkdir(parents=True, exist_ok=True)
        al = report["m0_exit_alarm"]
        state_payload = {
            "alpha": al["alpha"],
            "bet_fraction": al["bet_fraction"],
            "scale": al["scale"],
            "e_value": al["e_value"],
            "max_e_value": al["max_e_value"],
            "alarmed": al["alarmed"],
            "alarm_day": al["alarm_day"],
            "reset_decision": al["reset_decision"],
            "last_window": report["window"],
        }
        args.state.write_text(json.dumps(state_payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")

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
