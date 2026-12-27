#!/usr/bin/env python3
"""FW-78.09 / FW-78.11: Versioned comparison eligibility specification, frozen-roster & support-bound checker.

Freezes comparison eligibility, frozen joint specimen/alias/source/event-to-group rosters, exact analytical
score-difference support-bound proofs (before inspecting any observation), strict chronology & structured
witness validation, §29.6 refusal-catalogue compliance, and clearly labelled Python diagnostic bets distinct
from the pinned Rust `fs_eproc::PairwiseRace`.

Keeps all 42 sealed forecast bodies, SEAL.toml, inventory.toml, the Merkle log, and requests.toml byte-identical.

Standard library only; run with `python3 -I`.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from datetime import date, datetime, timedelta, timezone
from fractions import Fraction
import functools
import json
from pathlib import Path
import re
import subprocess
import sys
import time
import tomllib
from typing import Any

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "docs/delivery/records")]
import log as merkle_log  # noqa: E402
import seal as fw78_seal  # noqa: E402
import verify_index as vi  # noqa: E402
from forecast_inventory import check_forecast_identity, index_quantities  # noqa: E402

SPEC_SCHEMA = "fchem.fw78-comparison-spec.v2"
CHECKER_VERSION = "2.1.0"
DEFAULT_SPEC_PATH = HERE / "comparison_spec.toml"
DEFAULT_INVENTORY_PATH = HERE / "inventory.toml"
DEFAULT_SEAL_PATH = HERE / "SEAL.toml"
DEFAULT_FORECASTS_DIR = HERE / "forecasts"
DEFAULT_LOG_DIR = HERE / "log"
DEFAULT_REQUESTS_PATH = ROOT / "data/chemreg/leads/requests.toml"
DEFAULT_CATALOGUE_PATH = ROOT / "plan/rendered/sec29_6_refusal_catalogue.md"
DEFAULT_EVENT_LOG = HERE / "fw78_11_log.jsonl"

DEFAULT_ALPHA = Fraction(1, 20)  # 0.05 -> single threshold 20
DEFAULT_EBH_ALPHA = Fraction(1, 10)  # 0.10 -> e-BH threshold m/(alpha*k)
DEFAULT_BET_FRACTION = Fraction(3, 4)  # 0.75 Python diagnostic fixed-bet fraction on d/B
COMMON_CENTRAL_LEVEL = Fraction(9, 10)  # 0.90 descriptive projection level

PINNED_FS_EPROC_COMMIT = "dca8bbb841e4f1303660983800cd6b8f6343fa16"

B3_DIGEST_RE = re.compile(r"^b3:[0-9a-f]{64}$")
NONFINITE_TOKENS = frozenset({"nan", "+nan", "-nan", "inf", "+inf", "-inf", "infinity", "+infinity", "-infinity"})

# Direct FW-78 quantities follow the observation convention of fchem score
# (annex/fchem-cli/src/score.rs). Energies per mass and stresses may be signed.
NONNEGATIVE_OBSERVATION_UNITS = frozenset({
    "K", "kg/m^3", "g/cm^3", "mol/m^3", "W/(m*K)", "W/(m K)", "J/(kg*K)", "J/(kg K)", "s",
})

PROPER_RULES_BY_KIND: dict[str, str] = {
    "Interval": "IntervalWinklerScore",
    "QuantileGrid": "WeightedIntervalScore",
}

ALLOWED_EVIDENCE_MODALITIES: dict[str, tuple[str, bool]] = {
    # modality -> (chronology_mode, is_synthetic)
    "prospective_witnessed": ("prospective", False),
    "blinded_archive_qualified": ("blinded_archive", False),
    "synthetic_prospective_witnessed": ("prospective", True),
    "synthetic_blinded_archive_qualified": ("blinded_archive", True),
}

ALLOWED_GROUP_COMPLETION_RULES = frozenset(
    {"any_registered_reading", "all_registered_specimens", "all_expected_events"}
)


def _git_rev() -> str:
    try:
        return subprocess.check_output(
            ["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True, timeout=30
        ).strip()
    except Exception:
        return "0" * 40


def _fraction_str(val: Fraction) -> str:
    return f"{val.numerator}/{val.denominator}" if val.denominator != 1 else str(val.numerator)


def _parse_finite_fraction(val: Any, field: str) -> tuple[Fraction | None, str | None]:
    """Parse an exact finite rational; returns `(Fraction, None)` or `(None, 'nonfinite'|'invalid')`."""
    if isinstance(val, bool) or val is None:
        return None, "invalid"
    if isinstance(val, float):
        if val != val or val in (float("inf"), float("-inf")):
            return None, "nonfinite"
        val = repr(val)
    s = str(val).strip()
    if not s:
        return None, "invalid"
    if s.lower() in NONFINITE_TOKENS:
        return None, "nonfinite"
    try:
        return Fraction(s), None
    except Exception:
        return None, "invalid"


def _parse_fraction(val: Any, field: str) -> Fraction:
    frac, err = _parse_finite_fraction(val, field)
    if err == "nonfinite":
        raise ValueError(f"non-finite value for {field}: {val!r}")
    if frac is None:
        raise ValueError(f"invalid exact rational for {field}: {val!r}")
    return frac


_EPOCH_UTC = datetime(1970, 1, 1, tzinfo=timezone.utc)
_UtcPoint = tuple[int, Fraction]
_UtcBounds = tuple[_UtcPoint, _UtcPoint, bool]


def _format_subsec_decimal(subsec: Fraction) -> str:
    """Format an exact base-10 fractional second in (0, 1) without float or microsecond truncation."""
    if subsec <= 0:
        return ""
    num, den = subsec.numerator, subsec.denominator
    p2 = 0
    rem = den
    while rem % 2 == 0:
        rem //= 2
        p2 += 1
    p5 = 0
    while rem % 5 == 0:
        rem //= 5
        p5 += 1
    if rem != 1:
        raise ValueError(f"non-terminating decimal subsecond: {subsec!r}")
    digits = max(p2, p5)
    scaled = num * (10**digits) // den
    return f"{scaled:0{digits}d}".rstrip("0")


def _parse_utc_interval(ts: Any) -> tuple[str, _UtcBounds] | None:
    """Parse canonical ISO-8601/RFC 3339 UTC timestamp or UTC date into `(canonical_str, bounds)`.

    Matches `seal._parse_utc_bounds`:
      - Zoned instant (`YYYY-MM-DD[Tt]HH:MM:SS(.frac)?(Z|z|±HH:MM[:SS])`) -> `[t, t]` (`end_inclusive=True`)
      - UTC calendar date (`YYYY-MM-DD`) -> `[d 00:00:00Z, (d+1) 00:00:00Z)` (`end_inclusive=False`)

    Rejects booleans, None, non-ASCII text, leading/trailing/internal whitespace, unpadded components
    (e.g. `2026-2-01T00:00:00Z` or `2026-12-22T9:00:00Z`), naive datetimes without a zone, and invalid dates.
    """
    if isinstance(ts, bool) or ts is None:
        return None
    if isinstance(ts, datetime):
        if ts.tzinfo is None:
            return None
        s = ts.isoformat()
    elif isinstance(ts, date):
        s = ts.isoformat()
    elif isinstance(ts, str):
        if not ts or ts != ts.strip() or not ts.isascii() or any(ch.isspace() for ch in ts):
            return None
        s = ts
    else:
        return None

    try:
        bounds = fw78_seal._parse_utc_bounds(s)
        if bounds is None:
            return None
        (lo_sec, lo_sub), _, end_inc = bounds
        dt_utc = _EPOCH_UTC + timedelta(seconds=lo_sec)
    except (ValueError, OverflowError):
        return None

    if not end_inc:
        return dt_utc.strftime("%Y-%m-%d"), bounds
    base = dt_utc.strftime("%Y-%m-%dT%H:%M:%S")
    frac = _format_subsec_decimal(lo_sub)
    return (f"{base}.{frac}Z" if frac else f"{base}Z"), bounds


def _bounds_strictly_after(later: _UtcBounds, earlier: _UtcBounds) -> bool:
    """True iff every instant in `later` is strictly after every instant in `earlier` (matches `seal.py`)."""
    later_lo, _, _ = later
    _, earlier_hi, earlier_end_inc = earlier
    return later_lo > earlier_hi if earlier_end_inc else later_lo >= earlier_hi


def _bounds_at_or_after(later: _UtcBounds, earlier: _UtcBounds) -> bool:
    """True iff every instant in `later` is at or after every instant in `earlier`."""
    later_lo, _, _ = later
    _, earlier_hi, _ = earlier
    return later_lo >= earlier_hi


def _effective_cutoff(*items: tuple[str, _UtcBounds] | None) -> tuple[str, _UtcBounds] | None:
    """Return the dominant (most restrictive) upper-bound cutoff among valid seal/witness intervals."""
    valid = [item for item in items if item is not None]
    if not valid:
        return None
    return max(valid, key=lambda item: (item[1][1], 1 if item[1][2] else 0))


def _parse_iso(ts: Any) -> str:
    """Validate and normalize a canonical ISO-8601/RFC 3339 UTC timestamp or UTC date."""
    if isinstance(ts, bool) or ts is None:
        return ""
    if isinstance(ts, str) and not ts:
        return ""
    parsed = _parse_utc_interval(ts)
    if parsed is None:
        raise ValueError(f"invalid or noncanonical ISO-8601 UTC timestamp: {ts!r}")
    return parsed[0]


def _safe_parse_iso(ts: Any) -> tuple[str, bool]:
    parsed = _parse_utc_interval(ts)
    if parsed is None:
        return "", False
    return parsed[0], True


def _reference(value: Any) -> str:
    """Keep a visible registration reference verbatim. Invalid values cannot be lookup keys."""
    return value if fw78_seal.label_error(value) is None else ""


def _field_names(value: Any) -> set[str] | None:
    if not isinstance(value, list) or not all(_reference(name) for name in value):
        return None
    return set(value)


_validate_unit_label = fw78_seal.validate_unit_label


def _canonical_json_bytes(obj: Any) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def compute_roster_digest(roster: dict[str, Any]) -> str:
    """Deterministic BLAKE3 digest of a frozen joint roster."""
    return vi.b3_bytes(_canonical_json_bytes(roster))


def compute_design_digest(design: dict[str, Any]) -> str:
    """Deterministic BLAKE3 digest of a comparison design."""
    return vi.b3_bytes(_canonical_json_bytes(design))


# ---------------------------------------------------------------------------
# §29.6 Refusal Catalogue loader & strict validator
# ---------------------------------------------------------------------------


@functools.lru_cache(maxsize=4)
def load_refusal_catalogue(catalogue_path: str = str(DEFAULT_CATALOGUE_PATH)) -> dict[str, Any]:
    """Parse `plan/rendered/sec29_6_refusal_catalogue.md` matching `annex/fchem-cli/src/explain.rs`."""
    path = Path(catalogue_path)
    if not path.is_file():
        raise FileNotFoundError(f"§29.6 refusal catalogue missing: {path}")
    canonical: dict[str, dict[str, Any]] = {}
    alias_to_canonical: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line[1:].split("|")]
        if len(cells) != 6 or cells[5] != "":
            continue
        code, area, aliases_raw, summary, deciding, _ = cells
        if not code.startswith("FCHEM-"):
            continue
        aliases = [a.strip() for a in aliases_raw.split(",") if a.strip()]
        canonical[code] = {
            "code": code,
            "area": area,
            "aliases": aliases,
            "summary": summary,
            "deciding_measurement": deciding,
        }
        for alias in aliases:
            alias_to_canonical[alias] = code
    return {
        "path": str(path),
        "digest": vi.b3_file(path),
        "canonical": canonical,
        "alias_to_canonical": alias_to_canonical,
    }


def resolve_catalogue_code(code: str, *, catalogue_path: Path = DEFAULT_CATALOGUE_PATH) -> str | None:
    """Resolve a canonical §29.6 refusal code or alias to its canonical code, or None if absent."""
    cat = load_refusal_catalogue(str(catalogue_path))
    if code in cat["canonical"]:
        return code
    return cat["alias_to_canonical"].get(code)


def make_refusal(
    code: str,
    *,
    reason: str,
    remedy: str,
    comparison_key: str,
    urgency: str = "blocking_before_update",
    category: str = "invalid_design",
    catalogue_path: Path = DEFAULT_CATALOGUE_PATH,
) -> dict[str, Any]:
    """Construct a structured §29.6 refusal; raises ValueError if `code` is not in the catalogue."""
    cat = load_refusal_catalogue(str(catalogue_path))
    canonical = resolve_catalogue_code(code, catalogue_path=catalogue_path)
    if canonical is None:
        raise ValueError(f"Refusal code {code!r} is absent from §29.6 catalogue ({catalogue_path})")
    entry = cat["canonical"][canonical]
    return {
        "code": canonical,
        "reason": reason,
        "remedy": remedy,
        "comparison_key": comparison_key,
        "urgency": urgency,
        "category": category,
        "catalogue_area": entry["area"],
        "catalogue_deciding_measurement": entry["deciding_measurement"],
    }


# ---------------------------------------------------------------------------
# Exact proper scores (IntervalWinklerScore, WeightedIntervalScore, descriptive 90% projection)
# ---------------------------------------------------------------------------


def winkler_interval_score(lo: Fraction, hi: Fraction, level: Fraction, y: Fraction) -> Fraction:
    """Exact rational Winkler interval score at central coverage `level` (alpha = 1 - level)."""
    if not (Fraction(0) < level < Fraction(1)):
        raise ValueError(f"invalid interval coverage level {level}")
    if hi < lo:
        raise ValueError(f"inverted interval [{lo}, {hi}]")
    alpha = Fraction(1) - level
    penalty = Fraction(0)
    if y < lo:
        penalty = (Fraction(2) / alpha) * (lo - y)
    elif y > hi:
        penalty = (Fraction(2) / alpha) * (y - hi)
    return (hi - lo) + penalty


def _default_wis_weights(levels: list[Fraction]) -> tuple[Fraction, list[Fraction], Fraction]:
    """Standard WIS weights: (median_weight=1/2, pair_weights=[q_k], denominator=K+1/2)."""
    pairs = len(levels) // 2
    pair_weights = [levels[k] for k in range(pairs)]
    return Fraction(1, 2), pair_weights, Fraction(pairs) + Fraction(1, 2)


def _validate_wis_grid(
    prediction: dict[str, Any],
) -> tuple[list[Fraction], list[Fraction], tuple[Fraction, list[Fraction], Fraction]]:
    """Validate a QuantileGrid prediction and return `(levels, values, (w_med, w_pairs, denom))`."""
    raw_levels = prediction.get("levels")
    raw_values = prediction.get("values")
    if not isinstance(raw_levels, list) or not isinstance(raw_values, list):
        raise ValueError("quantile grid must supply lists for levels and values")
    if len(raw_levels) != len(raw_values) or len(raw_levels) % 2 == 0 or not raw_levels:
        raise ValueError("quantile grid must be median plus symmetric pairs")
    levels = [_parse_fraction(x, "levels") for x in raw_levels]
    values = [_parse_fraction(x, "values") for x in raw_values]
    for i in range(len(levels) - 1):
        if not (levels[i] < levels[i + 1] and values[i] <= values[i + 1]):
            raise ValueError("levels must strictly increase and quantiles must be nondecreasing")
    pairs = len(levels) // 2
    if levels[pairs] != Fraction(1, 2):
        raise ValueError("middle quantile level must be 1/2")
    for k in range(pairs):
        if not (Fraction(0) < levels[k] < Fraction(1, 2)):
            raise ValueError("lower quantile levels must lie in (0, 1/2)")
        if levels[k] + levels[-1 - k] != Fraction(1):
            raise ValueError("quantile levels are not symmetric pairs")

    raw_weights = prediction.get("weights")
    if raw_weights is None:
        weights_spec = _default_wis_weights(levels)
    else:
        if not isinstance(raw_weights, dict):
            raise ValueError("quantile grid weights must be an object with median and pairs")
        if raw_weights.keys() - {"median", "pairs", "denominator"}:
            raise ValueError("unknown WIS weight field (expected median, pairs, optional denominator)")
        w_med = _parse_fraction(raw_weights.get("median"), "weights.median")
        raw_pair_w = raw_weights.get("pairs")
        if not isinstance(raw_pair_w, list) or len(raw_pair_w) != pairs:
            raise ValueError("weights.pairs must match number of symmetric quantile pairs")
        w_pairs = [_parse_fraction(x, "weights.pairs") for x in raw_pair_w]
        if w_med <= Fraction(0) or any(w <= Fraction(0) for w in w_pairs):
            raise ValueError("WIS weights must be strictly positive")
        denom = _parse_fraction(raw_weights.get("denominator", w_med + sum(w_pairs, Fraction(0))), "weights.denominator")
        if denom <= Fraction(0):
            raise ValueError("WIS weight denominator must be strictly positive")
        weights_spec = (w_med, w_pairs, denom)
    return levels, values, weights_spec


def weighted_interval_score_exact(
    levels: list[Fraction],
    values: list[Fraction],
    y: Fraction,
    weights_spec: tuple[Fraction, list[Fraction], Fraction] | None = None,
) -> Fraction:
    """Exact rational Weighted Interval Score (plan §10.2) matching annex/fchem-cli/src/score.rs."""
    if len(levels) != len(values) or len(levels) % 2 == 0 or not levels:
        raise ValueError("quantile grid must be median plus symmetric pairs")
    for i in range(len(levels) - 1):
        if not (levels[i] < levels[i + 1] and values[i] <= values[i + 1]):
            raise ValueError("levels must strictly increase and quantiles must be nondecreasing")
    pairs = len(levels) // 2
    if levels[pairs] != Fraction(1, 2):
        raise ValueError("middle quantile level must be 1/2")
    w_med, w_pairs, denom = _default_wis_weights(levels) if weights_spec is None else weights_spec
    total = w_med * abs(y - values[pairs])
    for k in range(pairs):
        q_lo, v_lo = levels[k], values[k]
        q_hi, v_hi = levels[-1 - k], values[-1 - k]
        if q_lo + q_hi != Fraction(1):
            raise ValueError("quantile levels are not symmetric pairs")
        cov = Fraction(1) - Fraction(2) * q_lo
        total += w_pairs[k] * winkler_interval_score(v_lo, v_hi, cov, y)
    return total / denom


def extract_descriptive_90_interval(prediction: dict[str, Any]) -> tuple[Fraction, Fraction] | None:
    """Extract the descriptive 90% central interval (`[q0.05, q0.95]` for a grid, `[lo, hi]` for a 0.90 interval).

    Never changes the registered scoring rule and never turns a grid forecast into a sealed Winkler test.
    """
    if not isinstance(prediction, dict):
        return None
    kind = prediction.get("kind")
    if kind == "Interval":
        lvl, err_l = _parse_finite_fraction(prediction.get("level"), "level")
        lo, err_lo = _parse_finite_fraction(prediction.get("lo"), "lo")
        hi, err_hi = _parse_finite_fraction(prediction.get("hi"), "hi")
        if err_l or err_lo or err_hi or lvl != COMMON_CENTRAL_LEVEL or lo is None or hi is None or hi < lo:
            return None
        return (lo, hi)
    if kind == "QuantileGrid":
        try:
            levels, values, _ = _validate_wis_grid(prediction)
        except ValueError:
            return None
        by_lvl = dict(zip(levels, values))
        lo = by_lvl.get(Fraction(1, 20))
        hi = by_lvl.get(Fraction(19, 20))
        if lo is not None and hi is not None and hi >= lo:
            return (lo, hi)
    return None


def score_prediction_registered(prediction: dict[str, Any], registered_rule: str, y: Fraction) -> Fraction:
    """Compute exact score strictly under the prediction's own registered proper scoring rule."""
    kind = prediction.get("kind")
    expected_rule = PROPER_RULES_BY_KIND.get(str(kind))
    if expected_rule != registered_rule:
        raise ValueError(
            f"rule {registered_rule!r} is improper for kind {kind!r} (requires {expected_rule!r})"
        )
    if kind == "Interval":
        if prediction.get("weights") is not None:
            raise ValueError("IntervalWinklerScore has no prediction weights")
        return winkler_interval_score(
            _parse_fraction(prediction.get("lo"), "lo"),
            _parse_fraction(prediction.get("hi"), "hi"),
            _parse_fraction(prediction.get("level"), "level"),
            y,
        )
    levels, values, weights_spec = _validate_wis_grid(prediction)
    return weighted_interval_score_exact(levels, values, y, weights_spec)


# ---------------------------------------------------------------------------
# Analytical support-bound proof (computed BEFORE inspecting any observation)
# ---------------------------------------------------------------------------


def prove_support_bound(
    *,
    model_pred: dict[str, Any] | None,
    ref_pred: dict[str, Any] | None,
    m_rule: str,
    r_rule: str,
    declared_support_bound: Any,
    design_unit: Any = None,
    design_loss_level: Any = None,
    design_loss_levels: Any = None,
    design_loss_weights: Any = None,
    observation_support: Any = None,
    comparison_key: str = "unknown",
) -> dict[str, Any]:
    """Analytically prove whether `declared_support_bound` covers `|loss_ref(y) - loss_model(y)|` over all y.

    For two IntervalWinklerScore predictions at the same coverage level `c`, `d(y) = W_ref(y) - W_model(y)`
    is piecewise affine between the four knots `{lo_m, hi_m, lo_r, hi_r}` and constant on both outer tails
    because the outer slopes `-2/(1-c)` and `+2/(1-c)` cancel identically.
    For two WeightedIntervalScore predictions with identical quantile levels and identical positive weights,
    `d(y) = WIS_ref(y) - WIS_model(y)` is piecewise affine between the union of all quantile knots and
    constant on both outer tails for the exact same reason.
    When a proved bounded `observation_support = {min, max, proof}` is supplied, the knots are restricted
    to `{min, max} U {k in knots : min <= k <= max}`.
    """
    refusals: list[dict[str, Any]] = []
    details: list[dict[str, str]] = []
    proof_out: dict[str, Any] = {
        "ok": False,
        "rule": m_rule if m_rule == r_rule else f"{m_rule}!={r_rule}",
        "observation_support_mode": "unconstrained_reals",
        "observation_support_bounds": None,
        "knots": [],
        "knot_diffs": {},
        "min_diff": None,
        "max_diff": None,
        "proved_min_support_bound": None,
        "declared_support_bound": None,
        "margin": None,
        "refusals": refusals,
        "details": details,
    }

    if not isinstance(model_pred, dict) or not isinstance(ref_pred, dict):
        return proof_out
    if not m_rule or m_rule != r_rule:
        return proof_out
    if PROPER_RULES_BY_KIND.get(str(model_pred.get("kind"))) != m_rule:
        return proof_out
    if PROPER_RULES_BY_KIND.get(str(ref_pred.get("kind"))) != r_rule:
        return proof_out

    # Verify prediction-arm units are valid unpadded strings matching each other (and design_unit if given).
    m_unit, m_uerr = _validate_unit_label(model_pred.get("unit"))
    r_unit, r_uerr = _validate_unit_label(ref_pred.get("unit"))
    if m_uerr is not None:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SCORING-TARGET",
                reason=f"model prediction unit {model_pred.get('unit')!r} is invalid ({m_uerr})",
                remedy="declare an exact non-empty unpadded physical unit on model_prediction matching the design unit",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "invalid_prediction_unit", "message": f"model: {model_pred.get('unit')!r}"})
    if r_uerr is not None:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SCORING-TARGET",
                reason=f"reference prediction unit {ref_pred.get('unit')!r} is invalid ({r_uerr})",
                remedy="declare an exact non-empty unpadded physical unit on reference_prediction matching the design unit",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "invalid_prediction_unit", "message": f"reference: {ref_pred.get('unit')!r}"})
    if m_uerr is not None or r_uerr is not None:
        return proof_out
    if m_unit != r_unit:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SCORING-TARGET",
                reason=f"incompatible prediction arm units: model {m_unit!r} != reference {r_unit!r}",
                remedy="express both model_prediction and reference_prediction in the exact registered design unit before comparison",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "prediction_unit_mismatch", "message": f"model={m_unit!r} != ref={r_unit!r}"})
        return proof_out
    if design_unit is not None:
        d_unit, d_uerr = _validate_unit_label(design_unit)
        if d_uerr is not None:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"design unit {design_unit!r} is invalid ({d_uerr})",
                    remedy="register an exact non-empty unpadded physical unit on the comparison design",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_design_unit", "message": repr(design_unit)})
            return proof_out
        if m_unit != d_unit:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"prediction arm unit {m_unit!r} contradicts registered design unit {d_unit!r}",
                    remedy="align model_prediction and reference_prediction units with the registered design unit",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "prediction_design_unit_mismatch", "message": f"arms={m_unit!r} != design={d_unit!r}"})
            return proof_out

    # Parse and check declared support bound first (finite & strictly positive).
    sb, sb_err = _parse_finite_fraction(declared_support_bound, "support_bound")
    if sb_err == "nonfinite":
        refusals.append(
            make_refusal(
                "FCHEM-NUM-NONFINITE",
                reason=f"declared support_bound {declared_support_bound!r} is non-finite",
                remedy="supply a finite strictly positive rational support_bound covering all exact score-difference knots",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "support_bound_nonfinite", "message": repr(declared_support_bound)})
    elif sb is None or sb <= Fraction(0):
        refusals.append(
            make_refusal(
                "FCHEM-CLM-BOUND-UNPROVEN",
                reason=f"declared support_bound {declared_support_bound!r} must be a strictly positive finite rational",
                remedy="register a strictly positive support_bound proved to cover all knots of |loss_ref(y) - loss_model(y)|",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "support_bound_nonpositive", "message": repr(declared_support_bound)})
    else:
        proof_out["declared_support_bound"] = _fraction_str(sb)

    # Validate observation_support if restricted.
    obs_bounds: tuple[Fraction, Fraction] | None = None
    if observation_support is not None:
        if not isinstance(observation_support, dict):
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-BOUND-UNPROVEN",
                    reason="observation_support must be a structured object with min, max, and proof",
                    remedy="declare observation_support = {min, max, proof} or leave unconstrained",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_observation_support", "message": "not a dict"})
            return proof_out
        y_min, err_min = _parse_finite_fraction(observation_support.get("min"), "observation_support.min")
        y_max, err_max = _parse_finite_fraction(observation_support.get("max"), "observation_support.max")
        supp_proof = observation_support.get("proof")
        if err_min == "nonfinite" or err_max == "nonfinite":
            refusals.append(
                make_refusal(
                    "FCHEM-NUM-NONFINITE",
                    reason="observation_support min/max must be finite rationals",
                    remedy="supply finite physical lower/upper support limits with a proof reference",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "observation_support_nonfinite", "message": repr(observation_support)})
            return proof_out
        if y_min is None or y_max is None or y_max < y_min or not _reference(supp_proof):
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-BOUND-UNPROVEN",
                    reason="restricted observation_support requires finite min <= max and a visible unpadded proof reference",
                    remedy="prove the physical observation domain [min, max] before restricting the score-difference knots",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "observation_support_unproven", "message": repr(observation_support)})
            return proof_out
        obs_bounds = (y_min, y_max)
        proof_out["observation_support_mode"] = "proved_restricted_interval"
        proof_out["observation_support_bounds"] = [_fraction_str(y_min), _fraction_str(y_max)]

    # An interval registers one coverage. A weighted grid registers quantile
    # levels and weights. Never certify a different loss by ignoring either.
    conflict = None
    if m_rule == "IntervalWinklerScore":
        if design_loss_levels is not None or design_loss_weights is not None:
            conflict = "loss_levels and loss_weights apply only to WeightedIntervalScore"
        elif model_pred.get("weights") is not None or ref_pred.get("weights") is not None:
            conflict = "IntervalWinklerScore has no prediction weights"
    elif m_rule == "WeightedIntervalScore" and design_loss_level is not None:
        conflict = "loss_level applies only to IntervalWinklerScore"
    if conflict:
        refusals.append(make_refusal(
            "FCHEM-GYM-SCORE-REPRESENTATION",
            reason=conflict,
            remedy="register one interval level or a common weighted grid on both arms",
            comparison_key=comparison_key,
        ))
        details.append({"detail_kind": "incompatible_loss_fields", "message": conflict})
        return proof_out

    # Build exact knot set and verify representation compatibility.
    raw_knots: set[Fraction] = set()
    if m_rule == "IntervalWinklerScore":
        m_lo, e1 = _parse_finite_fraction(model_pred.get("lo"), "model.lo")
        m_hi, e2 = _parse_finite_fraction(model_pred.get("hi"), "model.hi")
        m_lvl, e3 = _parse_finite_fraction(model_pred.get("level"), "model.level")
        r_lo, e4 = _parse_finite_fraction(ref_pred.get("lo"), "ref.lo")
        r_hi, e5 = _parse_finite_fraction(ref_pred.get("hi"), "ref.hi")
        r_lvl, e6 = _parse_finite_fraction(ref_pred.get("level"), "ref.level")
        if "nonfinite" in (e1, e2, e3, e4, e5, e6):
            refusals.append(
                make_refusal(
                    "FCHEM-NUM-NONFINITE",
                    reason="non-finite interval endpoint or coverage level",
                    remedy="supply finite rational endpoints and coverage level",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "prediction_nonfinite", "message": "IntervalWinklerScore"})
            return proof_out
        if None in (m_lo, m_hi, m_lvl, r_lo, r_hi, r_lvl):
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason="missing or invalid interval endpoints or level",
                    remedy="supply valid finite rational lo <= hi and level in (0, 1)",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_interval_fields", "message": "IntervalWinklerScore"})
            return proof_out
        if m_lo is None or m_hi is None or m_lvl is None or r_lo is None or r_hi is None or r_lvl is None:
            return proof_out
        if m_hi < m_lo or r_hi < r_lo or not (Fraction(0) < m_lvl < Fraction(1)) or not (Fraction(0) < r_lvl < Fraction(1)):
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason="inverted interval or coverage level outside (0, 1)",
                    remedy="supply ordered endpoints lo <= hi and coverage level in (0, 1)",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_interval_geometry", "message": "inverted or out-of-range level"})
            return proof_out
        want_lvl = m_lvl if design_loss_level is None else _parse_finite_fraction(design_loss_level, "loss_level")[0]
        if m_lvl != r_lvl or want_lvl is None or m_lvl != want_lvl:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason=f"interval level mismatch (model={m_lvl}, ref={r_lvl}, design={want_lvl})",
                    remedy="register identical central coverage levels on both arms and the comparison design",
                    comparison_key=comparison_key,
                )
            )
            details.append(
                {"detail_kind": "interval_level_mismatch", "message": f"model={m_lvl}, ref={r_lvl}, design={want_lvl}"}
            )
            return proof_out
        raw_knots.update((m_lo, m_hi, r_lo, r_hi))
    elif m_rule == "WeightedIntervalScore":
        try:
            m_lvls, m_vals, m_w = _validate_wis_grid(model_pred)
            r_lvls, r_vals, r_w = _validate_wis_grid(ref_pred)
            # Validate optional design declarations before inspecting observations.
            # Descriptive scores still use the intact arm-specific declarations.
            want_lvls, want_w = m_lvls, m_w
            if design_loss_levels is not None:
                if not isinstance(design_loss_levels, list):
                    raise ValueError("loss_levels must be a list of quantile levels")
                want_lvls = [_parse_fraction(x, "loss_levels") for x in design_loss_levels]
            if design_loss_weights is not None:
                _, _, want_w = _validate_wis_grid({**model_pred, "weights": design_loss_weights})
        except ValueError as exc:
            code = "FCHEM-NUM-NONFINITE" if str(exc).startswith("non-finite value for ") else "FCHEM-GYM-SCORE-REPRESENTATION"
            refusals.append(
                make_refusal(
                    code,
                    reason=f"invalid QuantileGrid representation: {exc}",
                    remedy="register symmetric strictly increasing quantile levels with nondecreasing finite values and positive WIS weights",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_quantile_grid", "message": str(exc)})
            return proof_out
        if m_lvls != r_lvls:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason=(
                        f"incompatible QuantileGrid levels despite matching WeightedIntervalScore enum: "
                        f"model={[_fraction_str(x) for x in m_lvls]} vs ref={[_fraction_str(x) for x in r_lvls]}"
                    ),
                    remedy="register identical quantile grids (levels and symmetric pairs) on both arms before subtraction",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "unequal_quantile_grids", "message": "model_levels != ref_levels"})
            return proof_out
        if m_lvls != want_lvls:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason="arm quantile levels do not match design loss_levels",
                    remedy="align model, reference, and design quantile levels identically",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "design_grid_mismatch", "message": "arm_levels != design.loss_levels"})
            return proof_out
        if m_w != r_w:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason="incompatible WIS weights between model and reference arms",
                    remedy="register identical positive WIS weights on both arms",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "unequal_wis_weights", "message": "model_weights != ref_weights"})
            return proof_out
        if m_w != want_w:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason="arm WIS weights do not match design loss_weights",
                    remedy="align model, reference, and design WIS weights identically",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "design_weights_mismatch", "message": "arm_weights != design.loss_weights"})
            return proof_out
        raw_knots.update(m_vals)
        raw_knots.update(r_vals)
    else:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SCORE-REPRESENTATION",
                reason=f"unsupported scoring rule {m_rule!r}",
                remedy="use IntervalWinklerScore or WeightedIntervalScore",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "unsupported_rule", "message": m_rule})
        return proof_out

    if obs_bounds is not None:
        y_min, y_max = obs_bounds
        eval_knots = sorted({y_min, y_max} | {k for k in raw_knots if y_min <= k <= y_max})
    else:
        eval_knots = sorted(raw_knots)

    knot_diffs: dict[str, str] = {}
    diff_vals: list[Fraction] = []
    for k in eval_knots:
        d_k = score_prediction_registered(ref_pred, r_rule, k) - score_prediction_registered(model_pred, m_rule, k)
        knot_diffs[_fraction_str(k)] = _fraction_str(d_k)
        diff_vals.append(d_k)

    min_d = min(diff_vals)
    max_d = max(diff_vals)
    min_bound = max(abs(min_d), abs(max_d))

    proof_out["knots"] = [_fraction_str(k) for k in eval_knots]
    proof_out["knot_diffs"] = knot_diffs
    proof_out["min_diff"] = _fraction_str(min_d)
    proof_out["max_diff"] = _fraction_str(max_d)
    proof_out["proved_min_support_bound"] = _fraction_str(min_bound)

    if sb is not None and sb > Fraction(0):
        margin = sb - min_bound
        proof_out["margin"] = _fraction_str(margin)
        if sb < min_bound:
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-BOUND-UNPROVEN",
                    reason=(
                        f"declared support_bound {_fraction_str(sb)} fails to cover exact signed score difference "
                        f"range [{_fraction_str(min_d)}, {_fraction_str(max_d)}] over knots {proof_out['knots']}; "
                        f"minimum valid symmetric bound is {_fraction_str(min_bound)}"
                    ),
                    remedy=(
                        f"set support_bound >= {_fraction_str(min_bound)} before inspecting any observation, "
                        f"or supply a proved physical observation_support enclosure"
                    ),
                    comparison_key=comparison_key,
                )
            )
            details.append(
                {
                    "detail_kind": "knot_bound_insufficient",
                    "message": f"declared={_fraction_str(sb)} < proved_min={_fraction_str(min_bound)}",
                }
            )
        else:
            proof_out["ok"] = len(refusals) == 0

    return proof_out


# ---------------------------------------------------------------------------
# Frozen joint roster & witness validators
# ---------------------------------------------------------------------------


def _synthetic_witness(witness: Any) -> bool:
    """Recognize explicit demonstration metadata even if the flag has been cleared."""
    if not isinstance(witness, dict):
        return False
    ref = witness.get("evidence_ref")
    kind = witness.get("witness_kind")
    return (
        witness.get("synthetic") is True
        or (isinstance(ref, str) and ref.strip().casefold().startswith("synthetic:"))
        or (isinstance(kind, str) and kind.strip().casefold() in ("synthetic_time_anchor", "synthetic_blinded_archive_escrow"))
    )


def validate_witness_record(
    witness: Any,
    *,
    expected_synthetic: bool,
    kind_label: str,
    sealed_at: str,
    comparison_key: str,
    urgency: str = "blocking_before_update",
    category: str = "invalid_design",
    seal_witness_ts: str | None = None,
    acquisition_ts: str | None = None,
    first_access_ts: str | None = None,
    receipt_ts: str | None = None,
) -> tuple[bool, list[dict[str, Any]], list[dict[str, str]]]:
    """Validate a structured time-witness or blinded-archive witness; rejects bare booleans and strings."""
    refusals: list[dict[str, Any]] = []
    details: list[dict[str, str]] = []
    if not isinstance(witness, dict):
        refusals.append(
            make_refusal(
                "FCHEM-CLM-NO-TIME-WITNESS",
                reason=f"{kind_label} must be a structured witness evidence object (a bare boolean or timestamp is not a witness)",
                remedy=f"supply a structured {kind_label} with witness_kind, custodian_id, evidence_ref, commitment_digest, and synthetic flag",
                comparison_key=comparison_key,
                urgency=urgency,
                category=category,
            )
        )
        details.append({"detail_kind": f"forged_or_missing_{kind_label}", "message": f"type={type(witness).__name__}"})
        return False, refusals, details

    for req_key in ("witness_kind", "custodian_id", "evidence_ref"):
        problem = fw78_seal.label_error(witness.get(req_key))
        if problem:
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-NO-TIME-WITNESS",
                    reason=f"{kind_label}.{req_key} must be visible, unpadded text ({problem})",
                    remedy=f"populate {kind_label}.{req_key} from a qualifying witness artifact",
                    comparison_key=comparison_key,
                    urgency=urgency,
                    category=category,
                )
            )
            details.append({"detail_kind": f"incomplete_{kind_label}", "message": f"{req_key}: {problem}"})

    digest = witness.get("commitment_digest")
    if not isinstance(digest, str) or not B3_DIGEST_RE.fullmatch(digest):
        refusals.append(
            make_refusal(
                "FCHEM-CLM-NO-TIME-WITNESS",
                reason=f"{kind_label}.commitment_digest {digest!r} is not a valid b3:<64-hex> digest",
                remedy="bind a valid BLAKE3 commitment digest to the witness record",
                comparison_key=comparison_key,
                urgency=urgency,
                category=category,
            )
        )
        details.append({"detail_kind": f"invalid_{kind_label}_digest", "message": repr(digest)})

    syn = witness.get("synthetic")
    if not isinstance(syn, bool):
        refusals.append(
            make_refusal(
                "FCHEM-CLM-NO-TIME-WITNESS",
                reason=f"{kind_label}.synthetic must be an explicit boolean",
                remedy="explicitly mark synthetic witnesses with synthetic=true and real witnesses with synthetic=false",
                comparison_key=comparison_key,
                urgency=urgency,
                category=category,
            )
        )
        details.append({"detail_kind": f"missing_{kind_label}_synthetic_flag", "message": repr(syn)})
    elif syn != expected_synthetic or (not expected_synthetic and _synthetic_witness(witness)):
        refusals.append(
            make_refusal(
                "FCHEM-CLM-SYNTHETIC-PROVENANCE",
                reason=f"{kind_label} provenance contradicts the declared evidence modality",
                remedy="keep synthetic witness evidence explicitly labelled synthetic and never offer it as a real witness",
                comparison_key=comparison_key,
                urgency=urgency,
                category=category,
            )
        )
        details.append(
            {"detail_kind": f"mismatched_{kind_label}_synthetic_flag", "message": "check flag, witness kind and evidence reference"}
        )

    sealed_parsed = _parse_utc_interval(sealed_at) if sealed_at else None
    seal_witness_parsed = _parse_utc_interval(seal_witness_ts) if seal_witness_ts else None
    acq_parsed = _parse_utc_interval(acquisition_ts) if acquisition_ts else None
    access_parsed = _parse_utc_interval(first_access_ts) if first_access_ts else None
    receipt_parsed = _parse_utc_interval(receipt_ts) if receipt_ts else None

    if kind_label == "seal_witness":
        w_parsed = _parse_utc_interval(witness.get("witnessed_at"))
        if w_parsed is None:
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-NO-TIME-WITNESS",
                    reason="seal_witness.witnessed_at must be a valid ISO-8601 UTC timestamp",
                    remedy="record the independent witness timestamp attested for the seal",
                    comparison_key=comparison_key,
                    urgency=urgency,
                    category=category,
                )
            )
            details.append({"detail_kind": "invalid_seal_witness_ts", "message": repr(witness.get("witnessed_at"))})
        elif sealed_at and sealed_parsed is None:
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-NO-TIME-WITNESS",
                    reason=f"invalid or noncanonical ISO-8601 UTC sealed_at timestamp: {sealed_at!r}",
                    remedy="record a valid canonical UTC sealed_at timestamp bound to a structured seal_witness",
                    comparison_key=comparison_key,
                    urgency=urgency,
                    category=category,
                )
            )
            details.append({"detail_kind": "invalid_sealed_at", "message": repr(sealed_at)})
        elif sealed_parsed is not None and _bounds_strictly_after(sealed_parsed[1], w_parsed[1]):
            w_ts = w_parsed[0]
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-SEAL-AFTER-ACQUISITION",
                    reason=f"seal_witness.witnessed_at ({w_ts}) precedes sealed_at ({sealed_parsed[0]})",
                    remedy="supply a valid witness timestamp at or after sealed_at",
                    comparison_key=comparison_key,
                    urgency=urgency,
                    category=category,
                )
            )
            details.append({"detail_kind": "seal_witness_before_seal", "message": f"{w_ts} < {sealed_parsed[0]}"})
    elif kind_label == "blinded_archive_witness":
        rel_parsed = _parse_utc_interval(witness.get("release_ts"))
        if rel_parsed is None:
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-NO-TIME-WITNESS",
                    reason="blinded_archive_witness.release_ts must be a valid ISO-8601 UTC timestamp",
                    remedy="supply the custodian's post-seal release timestamp",
                    comparison_key=comparison_key,
                    urgency=urgency,
                    category=category,
                )
            )
            details.append({"detail_kind": "invalid_blinded_release_ts", "message": repr(witness.get("release_ts"))})
        else:
            rel_ts, rel_bounds = rel_parsed
            for arg_name, raw_arg, parsed_arg in (
                ("sealed_at", sealed_at, sealed_parsed),
                ("seal_witness_ts", seal_witness_ts, seal_witness_parsed),
                ("acquisition_ts", acquisition_ts, acq_parsed),
                ("first_access_ts", first_access_ts, access_parsed),
                ("receipt_ts", receipt_ts, receipt_parsed),
            ):
                if raw_arg and parsed_arg is None:
                    refusals.append(
                        make_refusal(
                            "FCHEM-CLM-NO-TIME-WITNESS",
                            reason=f"invalid or noncanonical ISO-8601 UTC timestamp for {arg_name}: {raw_arg!r}",
                            remedy=f"supply a valid canonical UTC timestamp for {arg_name}",
                            comparison_key=comparison_key,
                            urgency=urgency,
                            category=category,
                        )
                    )
                    details.append({"detail_kind": f"invalid_{arg_name}", "message": repr(raw_arg)})
            effective_cutoff = _effective_cutoff(sealed_parsed, seal_witness_parsed)
            if effective_cutoff is not None and not _bounds_strictly_after(rel_bounds, effective_cutoff[1]):
                eff_ts = effective_cutoff[0]
                s_disp = sealed_parsed[0] if sealed_parsed is not None else "none"
                w_disp = seal_witness_parsed[0] if seal_witness_parsed is not None else "none"
                refusals.append(
                    make_refusal(
                        "FCHEM-GYM-PRESEAL-INGEST",
                        reason=(
                            f"blinded_archive_witness.release_ts ({rel_ts}) is not strictly after "
                            f"effective witnessed seal cutoff ({eff_ts}; sealed_at={s_disp}, "
                            f"witnessed_at={w_disp})"
                        ),
                        remedy="historical records released at/before the witnessed seal cutoff cannot score a sealed forecast",
                        comparison_key=comparison_key,
                        urgency=urgency,
                        category=category,
                    )
                )
                details.append({"detail_kind": "preseal_blinded_release", "message": f"{rel_ts} <= {eff_ts}"})
            if acq_parsed is not None and _bounds_strictly_after(acq_parsed[1], rel_bounds):
                refusals.append(
                    make_refusal(
                        "FCHEM-CLM-SEAL-AFTER-ACQUISITION",
                        reason=f"blinded_archive_witness.release_ts ({rel_ts}) precedes acquisition_ts ({acq_parsed[0]})",
                        remedy="fix impossible archive release chronology",
                        comparison_key=comparison_key,
                        urgency=urgency,
                        category=category,
                    )
                )
                details.append({"detail_kind": "release_before_acquisition", "message": f"{rel_ts} < {acq_parsed[0]}"})
            if access_parsed is not None and not _bounds_at_or_after(access_parsed[1], rel_bounds):
                refusals.append(
                    make_refusal(
                        "FCHEM-GYM-PRESEAL-INGEST",
                        reason=f"first_access_ts ({access_parsed[0]}) precedes custodian release_ts ({rel_ts})",
                        remedy="first access cannot occur prior to blinded-archive custodian release",
                        comparison_key=comparison_key,
                        urgency=urgency,
                        category=category,
                    )
                )
                details.append({"detail_kind": "access_before_release", "message": f"{access_parsed[0]} < {rel_ts}"})
            if receipt_parsed is not None and not _bounds_at_or_after(receipt_parsed[1], rel_bounds):
                refusals.append(
                    make_refusal(
                        "FCHEM-GYM-PRESEAL-INGEST",
                        reason=f"receipt_ts ({receipt_parsed[0]}) precedes custodian release_ts ({rel_ts})",
                        remedy="receipt cannot occur prior to blinded-archive custodian release",
                        comparison_key=comparison_key,
                        urgency=urgency,
                        category=category,
                    )
                )
                details.append({"detail_kind": "receipt_before_release", "message": f"{receipt_parsed[0]} < {rel_ts}"})

    return len(refusals) == 0, refusals, details


def validate_frozen_roster(
    design: dict[str, Any],
    comparison_key: str,
) -> tuple[dict[str, Any] | None, list[dict[str, Any]], list[dict[str, str]]]:
    """Validate frozen authorization, joint roster, digest, group completion rule, and unique role resolution."""
    refusals: list[dict[str, Any]] = []
    details: list[dict[str, str]] = []

    # 1. Explicit non-empty authorization.
    auth = design.get("authorization")
    if not isinstance(auth, dict) or any(fw78_seal.label_error(auth.get(key)) for key in ("scope", "registration_id")):
        refusals.append(
            make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason="comparison authorization requires visible, unpadded scope and registration_id",
                remedy="freeze an explicit authorization block naming scope and prospective registration_id before evaluation",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "absent_or_empty_authorization", "message": repr(auth)})

    # 2. Frozen joint roster required; separate unlinked lists are explicitly insufficient.
    roster = design.get("roster")
    if not isinstance(roster, dict):
        has_legacy_lists = ("allowed_specimens" in design) or ("registered_dependence_groups" in design)
        msg = (
            "separate lists of allowed_specimens and registered_dependence_groups cannot prevent cross-group specimen reuse"
            if has_legacy_lists
            else "frozen joint roster is absent"
        )
        refusals.append(
            make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason=msg,
                remedy="register a frozen joint roster binding each canonical specimen, alias, source cluster, and event to a unique dependence group with a BLAKE3 roster_digest",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "separate_lists_or_missing_roster", "message": msg})
        return None, refusals, details

    # Verify frozen roster digest.
    declared_digest = design.get("roster_digest")
    actual_digest = compute_roster_digest(roster)
    if not declared_digest or declared_digest != actual_digest:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SEALED-LINEAGE",
                reason=f"roster_digest mismatch (declared={declared_digest!r}, actual={actual_digest!r})",
                remedy="commit the exact BLAKE3 roster_digest of the frozen joint roster before scoring",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "roster_digest_mismatch", "message": f"{declared_digest!r} != {actual_digest!r}"})

    # Verify group completion rule.
    completion_rule = _reference(roster.get("group_completion_rule"))
    if completion_rule not in ALLOWED_GROUP_COMPLETION_RULES:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason=f"invalid or missing group_completion_rule {completion_rule!r}",
                remedy=f"declare roster.group_completion_rule in {sorted(ALLOWED_GROUP_COMPLETION_RULES)}",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "invalid_group_completion_rule", "message": repr(completion_rule)})

    groups = roster.get("groups")
    specimens = roster.get("specimens")
    if not isinstance(groups, dict) or not groups:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-PSEUDOREPLICATION",
                reason="empty or missing dependence group register in frozen roster",
                remedy="pre-register one or more non-empty dependence groups in roster.groups",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "empty_group_register", "message": "roster.groups is empty"})
        return None, refusals, details

    if not isinstance(specimens, dict) or not specimens:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason="empty or missing specimen mapping in frozen roster",
                remedy="pre-register canonical specimens mapped to unique dependence groups in roster.specimens",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "empty_specimen_register", "message": "roster.specimens is empty"})
        return None, refusals, details

    # Resolve groups & enforce unique source_cluster_id -> dependence_group_id bijection.
    source_to_group: dict[str, str] = {}
    group_info: dict[str, dict[str, Any]] = {}
    for gid, gmeta in groups.items():
        if not isinstance(gid, str) or not gid.strip() or not isinstance(gmeta, dict):
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-DESIGN-INELIGIBLE",
                    reason=f"malformed group registration entry {gid!r}",
                    remedy="map each group ID to a structured object with source_cluster_id and weight",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "malformed_group_entry", "message": repr(gid)})
            continue
        if not _reference(gid):
            refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=f"group ID {gid!r} must be visible and unpadded",
                    remedy="register exact unpadded dependence group IDs in roster.groups",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_or_padded_group_id", "message": repr(gid)})
            continue
        src = _reference(gmeta.get("source_cluster_id"))
        if not src:
            refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=f"group {gid!r} requires a visible unpadded source_cluster_id",
                    remedy="bind each dependence group to a unique physical source_cluster_id",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "missing_group_source_cluster", "message": gid})
            continue
        if src in source_to_group and source_to_group[src] != gid:
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-SOURCE-DOUBLE-COUNT",
                    reason=f"source_cluster_id {src!r} is assigned to multiple dependence groups ({source_to_group[src]!r}, {gid!r})",
                    remedy="collapse shared physical sources into a single dependence group",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "duplicate_source_cluster", "message": f"{src}: {source_to_group[src]} vs {gid}"})
            continue
        source_to_group[src] = gid
        w_val, w_err = _parse_finite_fraction(gmeta.get("weight", "1"), f"groups.{gid}.weight")
        if w_err or w_val is None or w_val <= Fraction(0):
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-DESIGN-INELIGIBLE",
                    reason=f"group {gid!r} has non-positive or invalid weight {gmeta.get('weight')!r}",
                    remedy="declare strictly positive finite rational group weights",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_group_weight", "message": f"{gid}: {gmeta.get('weight')!r}"})
            continue
        event_list = gmeta.get("expected_events", [])
        expected = _field_names(event_list)
        rank = gmeta.get("release_order_rank", 0)
        if expected is None or len(expected) != len(event_list) or type(rank) is not int:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-DESIGN-INELIGIBLE",
                    reason=f"group {gid!r} has malformed expected_events or release_order_rank",
                    remedy="register distinct visible event IDs in a list and a whole-number release rank",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_group_schedule", "message": gid})
            continue
        group_info[gid] = {
            "source_cluster_id": src,
            "release_order_rank": rank,
            "weight": w_val,
            "expected_events": sorted(expected),
            "specimens": [],
        }

    # Resolve canonical specimens and aliases uniquely.
    alias_to_specimen: dict[str, str] = {}
    specimen_info: dict[str, dict[str, Any]] = {}
    canonical_ids = set(specimens.keys())
    for sid, smeta in specimens.items():
        if not isinstance(sid, str) or not sid.strip() or not isinstance(smeta, dict):
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-DESIGN-INELIGIBLE",
                    reason=f"malformed specimen entry {sid!r}",
                    remedy="bind every specimen to dependence_group_id, source_cluster_id, and role",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "malformed_specimen_entry", "message": repr(sid)})
            continue
        if not _reference(sid):
            refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=f"canonical specimen ID {sid!r} must be visible and unpadded",
                    remedy="register exact unpadded canonical specimen IDs in roster.specimens",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_or_padded_specimen_id", "message": repr(sid)})
            continue
        gid = _reference(smeta.get("dependence_group_id"))
        src = _reference(smeta.get("source_cluster_id"))
        role = _reference(smeta.get("role"))
        if role == "foil":
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-FOIL-AS-CANDIDATE",
                    reason=f"specimen {sid!r} has foil role and cannot enter candidate evaluation",
                    remedy="remove foil assignments from evaluation specimen roster",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "foil_in_evaluation_roster", "message": sid})
            continue
        if role != "evaluation_specimen":
            refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=f"specimen {sid!r} has missing or unsupported role {role!r}",
                    remedy="assign each evaluated specimen unique role 'evaluation_specimen'",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_specimen_role", "message": f"{sid}: {role!r}"})
            continue
        if gid not in group_info:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-CLUSTER-REUSE",
                    reason=f"specimen {sid!r} references unregistered dependence_group_id {gid!r}",
                    remedy="register every specimen's dependence group in roster.groups",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "specimen_unregistered_group", "message": f"{sid} -> {gid}"})
            continue
        if src != group_info[gid]["source_cluster_id"]:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-CLUSTER-REUSE",
                    reason=f"specimen {sid!r} source_cluster_id {src!r} contradicts group {gid!r} source {group_info[gid]['source_cluster_id']!r}",
                    remedy="align specimen source_cluster_id with its unique dependence group",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "specimen_source_mismatch", "message": f"{sid}: {src} != {group_info[gid]['source_cluster_id']}"})
            continue

        rev_set = _field_names(smeta.get("allowed_revisions", []))
        aliases = _field_names(smeta.get("aliases", []))
        if rev_set is None or aliases is None:
            refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=f"specimen {sid!r} has malformed aliases or allowed_revisions",
                    remedy="register aliases and revisions as lists of visible, unpadded identifiers",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "invalid_specimen_references", "message": sid})
            continue
        specimen_info[sid] = {
            "dependence_group_id": gid,
            "source_cluster_id": src,
            "role": role,
            "allowed_revisions": rev_set or None,
        }
        group_info[gid]["specimens"].append(sid)

        for a in sorted(aliases):
            if a in canonical_ids and a != sid:
                refusals.append(
                    make_refusal(
                        "FCHEM-ID-SOURCE-AMBIGUOUS",
                        reason=f"alias {a!r} on specimen {sid!r} collides with another canonical specimen ID",
                        remedy="ensure every alias resolves uniquely to one canonical specimen",
                        comparison_key=comparison_key,
                    )
                )
                details.append({"detail_kind": "alias_canonical_collision", "message": f"{a} on {sid}"})
                continue
            if a in alias_to_specimen and alias_to_specimen[a] != sid:
                refusals.append(
                    make_refusal(
                        "FCHEM-ID-SOURCE-AMBIGUOUS",
                        reason=f"alias {a!r} maps ambiguously to multiple specimens ({alias_to_specimen[a]!r}, {sid!r})",
                        remedy="assign every alias to at most one canonical specimen",
                        comparison_key=comparison_key,
                    )
                )
                details.append({"detail_kind": "ambiguous_specimen_alias", "message": f"{a}: {alias_to_specimen[a]} vs {sid}"})
                continue
            alias_to_specimen[a] = sid

    # Optional explicit event mapping.
    events_raw = roster.get("events")
    event_info: dict[str, dict[str, str]] = {}
    if events_raw is not None:
        if not isinstance(events_raw, dict):
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-DESIGN-INELIGIBLE",
                    reason="roster.events must be an object mapping event_id to specimen/group/source/role",
                    remedy="register each event_id uniquely or omit roster.events",
                    comparison_key=comparison_key,
                )
            )
            details.append({"detail_kind": "malformed_events_map", "message": type(events_raw).__name__})
        else:
            for eid, emeta in events_raw.items():
                if not _reference(eid):
                    refusals.append(
                        make_refusal(
                            "FCHEM-ID-SOURCE-AMBIGUOUS",
                            reason=f"event ID {eid!r} must be a visible unpadded string",
                            remedy="register exact non-empty unpadded event IDs in roster.events",
                            comparison_key=comparison_key,
                        )
                    )
                    details.append({"detail_kind": "invalid_or_padded_event_id", "message": repr(eid)})
                    continue
                if not isinstance(emeta, dict):
                    refusals.append(
                        make_refusal(
                            "FCHEM-GYM-DESIGN-INELIGIBLE",
                            reason=f"malformed event registration {eid!r}",
                            remedy="supply specimen_id, dependence_group_id, source_cluster_id, and role per event",
                            comparison_key=comparison_key,
                        )
                    )
                    details.append({"detail_kind": "malformed_event_entry", "message": repr(eid)})
                    continue
                raw_esid = emeta.get("specimen_id")
                if not _reference(raw_esid):
                    refusals.append(
                        make_refusal(
                            "FCHEM-ID-SOURCE-AMBIGUOUS",
                            reason=f"event {eid!r} specimen_id {raw_esid!r} must be visible and unpadded",
                            remedy="reference exact unpadded specimen IDs in roster.events",
                            comparison_key=comparison_key,
                        )
                    )
                    details.append({"detail_kind": "invalid_or_padded_event_specimen_id", "message": f"{eid}: {raw_esid!r}"})
                    continue
                esid = raw_esid
                esid = alias_to_specimen.get(esid, esid)
                egid = _reference(emeta.get("dependence_group_id"))
                esrc = _reference(emeta.get("source_cluster_id"))
                erole = _reference(emeta.get("role"))
                srec = specimen_info.get(esid)
                if srec is None or egid != srec["dependence_group_id"] or esrc != srec["source_cluster_id"] or erole != srec["role"]:
                    refusals.append(
                        make_refusal(
                            "FCHEM-GYM-CLUSTER-REUSE",
                            reason=f"event {eid!r} contradicts canonical specimen/group/source/role mapping",
                            remedy="ensure every registered event agrees with its canonical specimen's group and source cluster",
                            comparison_key=comparison_key,
                        )
                    )
                    details.append({"detail_kind": "event_roster_contradiction", "message": f"{eid} -> ({esid}, {egid}, {esrc})"})
                    continue
                event_info[eid] = {
                    "specimen_id": esid,
                    "dependence_group_id": egid,
                    "source_cluster_id": esrc,
                    "role": erole,
                }

    # Completeness is a property of the frozen schedule, including groups not yet observed.
    # Allow optional extra readings but never an empty requirement or a cross-group reference.
    if completion_rule == "all_expected_events":
        for gid, group in group_info.items():
            required = group["expected_events"]
            if not required or any(event_info.get(eid, {}).get("dependence_group_id") != gid for eid in required):
                refusals.append(
                    make_refusal(
                        "FCHEM-GYM-DESIGN-INELIGIBLE",
                        reason=f"group {gid!r} needs a nonempty list of its own registered events",
                        remedy="bind each required event to its group in roster.events before scoring",
                        comparison_key=comparison_key,
                    )
                )
                details.append({"detail_kind": "invalid_required_events", "message": gid})

    # Optional source_aliases mapping (source_alias -> source_cluster_id).
    src_aliases_raw = roster.get("source_aliases", {})
    source_alias_to_cluster: dict[str, str] = {}
    if not isinstance(src_aliases_raw, dict):
        refusals.append(
            make_refusal(
                "FCHEM-ID-SOURCE-AMBIGUOUS",
                reason="roster.source_aliases must be a dict mapping source_alias to registered source_cluster_id",
                remedy="map each source alias uniquely to a registered source_cluster_id",
                comparison_key=comparison_key,
            )
        )
        details.append({"detail_kind": "malformed_source_aliases", "message": type(src_aliases_raw).__name__})
    else:
        for sa, sc in src_aliases_raw.items():
            if not _reference(sa) or _reference(sc) not in source_to_group:
                refusals.append(
                    make_refusal(
                        "FCHEM-ID-SOURCE-AMBIGUOUS",
                        reason=f"invalid source alias or cluster reference {sa!r} -> {sc!r}",
                        remedy="map every source_alias to a registered source_cluster_id",
                        comparison_key=comparison_key,
                    )
                )
                details.append({"detail_kind": "dangling_source_alias", "message": f"{sa} -> {sc}"})
                continue
            source_alias_to_cluster[sa] = sc

    events_by_specimen: dict[str, list[str]] = defaultdict(list)
    for eid, erec in event_info.items():
        events_by_specimen[erec["specimen_id"]].append(eid)

    resolved = {
        "roster_digest": actual_digest,
        "group_completion_rule": completion_rule,
        "groups": group_info,
        "specimens": specimen_info,
        "alias_to_specimen": alias_to_specimen,
        "source_to_group": source_to_group,
        "events": event_info,
        "events_by_specimen": {sid: sorted(eids) for sid, eids in events_by_specimen.items()},
        "has_explicit_events": isinstance(events_raw, dict) and len(events_raw) > 0,
        "source_alias_to_cluster": source_alias_to_cluster,
    }
    return resolved, refusals, details


# ---------------------------------------------------------------------------
# Immutable baseline verification (seal + Merkle log + inventory)
# ---------------------------------------------------------------------------


def verify_immutable_commitments(
    *,
    inventory_path: Path = DEFAULT_INVENTORY_PATH,
    seal_path: Path = DEFAULT_SEAL_PATH,
    forecasts_dir: Path = DEFAULT_FORECASTS_DIR,
    log_dir: Path = DEFAULT_LOG_DIR,
    requests_path: Path = DEFAULT_REQUESTS_PATH,
) -> dict[str, Any]:
    """Verify SEAL.toml, all 42 forecast bodies, Merkle log head/proofs, and inventory without modifying any file."""
    errors: list[str] = []
    with seal_path.open("rb") as fh:
        seal_doc = tomllib.load(fh)
    seal_errors = fw78_seal.verify_seal(seal_doc, forecasts_dir=forecasts_dir, requests_path=requests_path)
    errors.extend(f"seal: {e}" for e in seal_errors)

    leaves = merkle_log.read_leaves_tsv(log_dir)
    heads = merkle_log.read_heads_tsv(log_dir)
    if not heads:
        errors.append("merkle_log: no committed heads in log/heads.tsv")
        head_info = {"tree_size": 0, "root": "", "appended_at": "", "witness_status": "none"}
    else:
        head_info = heads[-1]
        if len(leaves) != head_info["tree_size"]:
            errors.append(f"merkle_log: leaf count {len(leaves)} != head tree_size {head_info['tree_size']}")
        leaf_hashes: list[bytes] = []
        for idx, rel_path, recorded_hex in leaves:
            fp = ROOT / rel_path
            if not fp.is_file():
                errors.append(f"merkle_log: leaf {idx} missing on disk ({rel_path})")
                continue
            lh = merkle_log.hash_leaf(fp.read_bytes())
            if lh.hex() != recorded_hex:
                errors.append(f"merkle_log: leaf {idx} hash mismatch ({rel_path})")
            leaf_hashes.append(lh)
        if len(leaf_hashes) == head_info["tree_size"]:
            computed_root = merkle_log.merkle_tree_hash_from_leaves(leaf_hashes).hex()
            if computed_root != head_info["root"]:
                errors.append(f"merkle_log: computed root {computed_root} != head root {head_info['root']}")
            for h_idx in range(len(heads) - 1):
                h1, h2 = heads[h_idx], heads[h_idx + 1]
                cproof = merkle_log.consistency_proof(leaf_hashes, h1["tree_size"], h2["tree_size"])
                if not merkle_log.verify_consistency(
                    h1["tree_size"], h2["tree_size"], bytes.fromhex(h1["root"]), bytes.fromhex(h2["root"]), cproof
                ):
                    errors.append(f"merkle_log: consistency proof failed between heads {h1['tree_size']}->{h2['tree_size']}")

    with inventory_path.open("rb") as fh:
        inv_doc = tomllib.load(fh)
    with requests_path.open("rb") as fh:
        req_doc = tomllib.load(fh)

    return {
        "ok": len(errors) == 0,
        "errors": errors,
        "inventory_digest": vi.b3_file(inventory_path),
        "seal_digest": vi.b3_file(seal_path),
        "seal_root_digest": seal_doc.get("root_digest", ""),
        "sealed_at": seal_doc.get("sealed_at", ""),
        "witness_status": seal_doc.get("witness_status", "unwitnessed"),
        "label": seal_doc.get("label", "Estimated, sealed-scored (unwitnessed)"),
        "requests_digest": vi.b3_file(requests_path),
        "merkle_head": head_info,
        "inventory": inv_doc,
        "seal": seal_doc,
        "requests": req_doc,
    }


# ---------------------------------------------------------------------------
# Inventory reconciliation, pair eligibility, and attainable e-value ceilings
# ---------------------------------------------------------------------------


def attainable_e_ceilings(
    distinct_groups: int,
    *,
    alpha: Fraction = DEFAULT_ALPHA,
    ebh_alpha: Fraction = DEFAULT_EBH_ALPHA,
    ebh_family_size: int = 12,
    bet_fraction: Fraction = DEFAULT_BET_FRACTION,
) -> dict[str, Any]:
    """Exact rational attainable e-value ceilings for `distinct_groups` independent dependence units.

    Explicitly separates the pinned Rust `fs_eproc::PairwiseRace` ceiling `(3/2)^(n-1)` from the two
    Python diagnostic helpers (fixed-bet `(1 + bet)^n` and zero-first `(1 + bet)^(n-1)`).
    """
    n = max(0, int(distinct_groups))
    threshold_single = Fraction(1) / alpha
    threshold_ebh_top1 = Fraction(ebh_family_size) / ebh_alpha
    max_fixed = (Fraction(1) + bet_fraction) ** n
    max_zero_first = Fraction(1) if n <= 1 else (Fraction(1) + bet_fraction) ** (n - 1)
    max_pinned_rust = Fraction(1) if n <= 1 else Fraction(3, 2) ** (n - 1)
    return {
        "distinct_dependence_groups": n,
        "alpha": _fraction_str(alpha),
        "single_comparison_threshold": _fraction_str(threshold_single),
        "ebh_alpha": _fraction_str(ebh_alpha),
        "ebh_family_size": ebh_family_size,
        "ebh_top1_threshold": _fraction_str(threshold_ebh_top1),
        "bet_fraction": _fraction_str(bet_fraction),
        "pinned_rust_pairwise_race": {
            "estimator": f"fs_eproc::PairwiseRace (FrankenSim {PINNED_FS_EPROC_COMMIT[:8]})",
            "computed_by_python_helper": False,
            "first_step": "lambda_1 = 0",
            "lambda_bounds": "[0, 1] on x = (1 + d/B)/2",
            "max_factor_after_first": "3/2",
            "max_e": _fraction_str(max_pinned_rust),
            "can_reach_single_threshold": max_pinned_rust >= threshold_single,
            "can_reach_ebh_top1": max_pinned_rust >= threshold_ebh_top1,
        },
        "python_diagnostic_helpers": {
            "fixed_bet_diagnostic": {
                "is_diagnostic_helper": True,
                "is_pinned_rust_pairwise_race": False,
                "bet_fraction": _fraction_str(bet_fraction),
                "first_step": "fixed_bet_from_group_1",
                "alpha": _fraction_str(alpha),
                "single_threshold": _fraction_str(threshold_single),
                "ebh_alpha": _fraction_str(ebh_alpha),
                "ebh_family_size": ebh_family_size,
                "ebh_top1_threshold": _fraction_str(threshold_ebh_top1),
                "max_e": _fraction_str(max_fixed),
                "can_reach_single_threshold": max_fixed >= threshold_single,
                "can_reach_ebh_top1": max_fixed >= threshold_ebh_top1,
            },
            "zero_first_diagnostic": {
                "is_diagnostic_helper": True,
                "is_pinned_rust_pairwise_race": False,
                "bet_fraction": _fraction_str(bet_fraction),
                "first_step": "zero_first_lambda1_zero",
                "alpha": _fraction_str(alpha),
                "single_threshold": _fraction_str(threshold_single),
                "ebh_alpha": _fraction_str(ebh_alpha),
                "ebh_family_size": ebh_family_size,
                "ebh_top1_threshold": _fraction_str(threshold_ebh_top1),
                "max_e": _fraction_str(max_zero_first),
                "can_reach_single_threshold": max_zero_first >= threshold_single,
                "can_reach_ebh_top1": max_zero_first >= threshold_ebh_top1,
            },
        },
        "max_e_pinned_rust_pairwise_race": _fraction_str(max_pinned_rust),
        "max_e_predictable_lambda1_zero": _fraction_str(max_zero_first),
        "max_e_fixed_bet": _fraction_str(max_fixed),
        "can_reach_single_threshold_pinned_rust": max_pinned_rust >= threshold_single,
        "can_reach_single_threshold_fixed_bet": max_fixed >= threshold_single,
        "can_reach_single_threshold_predictable": max_zero_first >= threshold_single,
        "can_reach_ebh_top1_fixed_bet": max_fixed >= threshold_ebh_top1,
    }


def _held_requests(
    requests: dict[str, Any], entries: list[dict[str, Any]], rows: list[dict[str, Any]],
) -> dict[str, dict[str, Any]]:
    """FW-78.11 describes the historical, pre-access, no-return design (ADR-129).

    A later reply can leave the original seal valid. It cannot make the
    all-queued statement on that register true. Check every request row
    before indexing so a later QUEUED line cannot erase a response.
    """
    for row in rows:
        if row["status"] != "pre-access" or row["excluded_from_sealed_scoring"]:
            raise ValueError(f"historical register excludes post-access forecasts for {row['lead_id']}")
    leads = {e["lead_id"] for e in entries} | {r["lead_id"] for r in rows}
    held = {}
    for request in requests.get("request", []):
        lead = request["lead_id"]
        if lead not in leads:
            continue
        if request["status"] != "QUEUED" or any(
            request.get(field, "") != "" for field in ("sent_on", "reply_received_on", "replied_on")
        ):
            raise ValueError(f"historical register requires a queued, unsent request with no reply for {lead}")
        held[lead] = request
    if missing := leads.difference(held):
        raise ValueError(f"historical register has no request for {sorted(missing)}")
    return held


def build_comparison_register(
    *,
    inventory_path: Path = DEFAULT_INVENTORY_PATH,
    seal_path: Path = DEFAULT_SEAL_PATH,
    forecasts_dir: Path = DEFAULT_FORECASTS_DIR,
    log_dir: Path = DEFAULT_LOG_DIR,
    requests_path: Path = DEFAULT_REQUESTS_PATH,
) -> dict[str, Any]:
    """Reconcile all 25 inventory quantities, 42 sealed bodies, and all 24 offered model-vs-baseline pairs."""
    base = verify_immutable_commitments(
        inventory_path=inventory_path,
        seal_path=seal_path,
        forecasts_dir=forecasts_dir,
        log_dir=log_dir,
        requests_path=requests_path,
    )
    if not base["ok"]:
        raise ValueError("immutable commitments verification failed: " + "; ".join(base["errors"]))

    cat = load_refusal_catalogue()
    by_id = index_quantities(base["inventory"])
    inv_entries = list(by_id.values())
    leads_meta = base["inventory"]["leads"]
    seal_rows = base["seal"]["row"]
    req_by_lead = _held_requests(base["requests"], inv_entries, seal_rows)

    bodies_by_entry: dict[str, dict[str, dict[str, Any]]] = defaultdict(dict)
    digest_by_file: dict[str, str] = {r["file"]: r["blake3"] for r in seal_rows}
    file_by_entry_arm: dict[tuple[str, str], str] = {}

    for r in seal_rows:
        fp = forecasts_dir / r["file"]
        try:
            body = json.loads(fp.read_bytes().decode("utf-8"))
        except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
            raise ValueError(f"failed to parse sealed forecast body {r['file']}: {exc}") from exc
        check_forecast_identity(body, by_id)
        bodies_by_entry[body["entry_id"]][body["arm"]] = body
        file_by_entry_arm[(body["entry_id"], body["arm"])] = r["file"]

    quantity_rows: list[dict[str, Any]] = []
    pair_rows: list[dict[str, Any]] = []

    counts: Counter[str] = Counter()
    counts["inventory_quantities"] = len(inv_entries)
    counts["sealed_bodies"] = len(seal_rows)

    for entry in inv_entries:
        eid = entry["entry_id"]
        lead_id = entry["lead_id"]
        lead_info = leads_meta[lead_id]
        arms = bodies_by_entry.get(eid, {})
        arm_names = sorted(arms.keys())
        has_model = "model" in arms
        has_null0 = "NULL-0" in arms
        has_null1 = "NULL-1" in arms
        target_class = entry["target_class"]

        if has_model and has_null0 and has_null1:
            coverage_kind = "triple"
            counts["triples"] += 1
            if target_class == "IndirectUnderModel":
                counts["conditional_triples"] += 1
            else:
                counts["direct_triples"] += 1
        elif (not has_model) and has_null0 and has_null1:
            coverage_kind = "baseline_pair_only"
            counts["baseline_only_pairs"] += 1
        elif not arm_names:
            coverage_kind = "no_forecast"
            counts["no_forecast_quantities"] += 1
        else:
            coverage_kind = "partial_arms"
            counts["partial_arm_quantities"] += 1

        req = req_by_lead[lead_id]
        excl_refusal = None
        excl_detail = None
        if coverage_kind == "baseline_pair_only":
            excl_refusal = make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason="baseline-only pair (no sealed model arm for this quantity)",
                remedy="seal a prospective model forecast arm before offering a model-vs-baseline comparison",
                comparison_key=eid,
                urgency="design_ineligible",
            )
            excl_detail = "baseline_only_pair_no_model_arm"
        elif coverage_kind == "no_forecast":
            excl_refusal = make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason="no sealed forecast body exists for this inventory quantity",
                remedy="seal model and null forecast arms prospectively before comparison",
                comparison_key=eid,
                urgency="design_ineligible",
            )
            excl_detail = "no_sealed_forecast_body"
        elif coverage_kind == "partial_arms":
            excl_refusal = make_refusal(
                "FCHEM-GYM-NULL-MISSING" if (not has_null0 or not has_null1) else "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason=f"incomplete arm set ({arm_names}) for quantity {eid}",
                remedy="provide both model and required null arms under a prospective seal",
                comparison_key=eid,
                urgency="design_ineligible",
            )
            excl_detail = "incomplete_arm_set"

        q_row = {
            "entry_id": eid,
            "lead_id": lead_id,
            "doi": lead_info["doi"],
            "dependence_group_id": lead_info["dependence_group_id"],
            "target_class": target_class,
            "method_key": entry["method_key"],
            "method_axis": entry["method_axis"],
            "unit": entry["unit"],
            "coverage_kind": coverage_kind,
            "arms_present": arm_names,
            "request_status": req.get("status", "UNKNOWN"),
            "distinct_eligible_dependence_groups": 1 if coverage_kind == "triple" else 0,
            "exclusion_refusal_code": excl_refusal["code"] if excl_refusal else "",
            "exclusion_reason": f"{excl_refusal['code']}: {excl_refusal['reason']}" if excl_refusal else None,
            "exclusion_detail": excl_detail,
        }
        quantity_rows.append(q_row)

        # Only a complete triple can offer both comparisons. The exclusion
        # above is the result for a partial entry, even if the model exists.
        if coverage_kind != "triple":
            continue

        model_body = arms["model"]
        model_file = file_by_entry_arm[(eid, "model")]
        for ref_arm in ("NULL-0", "NULL-1"):
            counts["offered_model_comparisons"] += 1
            comp_id = f"{eid}::model_vs_{ref_arm.lower().replace('-', '')}"
            ref_body = arms[ref_arm]
            ref_file = file_by_entry_arm[(eid, ref_arm)]
            m_rule = model_body["scoring_rule"]
            r_rule = ref_body["scoring_rule"]
            common_rule = m_rule == r_rule
            if common_rule:
                counts["common_registered_loss_pairs"] += 1
            else:
                counts["mismatched_registered_loss_pairs"] += 1

            m_90 = extract_descriptive_90_interval(model_body["prediction"])
            r_90 = extract_descriptive_90_interval(ref_body["prediction"])
            desc_90_available = (m_90 is not None) and (r_90 is not None)

            # Analytical support-bound inspection for common-rule sealed pairs (informational, no data used!).
            pair_bound_summary = None
            if common_rule:
                bcheck = prove_support_bound(
                    model_pred=model_body["prediction"],
                    ref_pred=ref_body["prediction"],
                    m_rule=m_rule,
                    r_rule=r_rule,
                    declared_support_bound="1",  # dummy only to inspect exact knot range
                    comparison_key=comp_id,
                )
                pair_bound_summary = {
                    "knots": bcheck["knots"],
                    "min_diff": bcheck["min_diff"],
                    "max_diff": bcheck["max_diff"],
                    "proved_min_support_bound": bcheck["proved_min_support_bound"],
                }

            pair_refusals: list[dict[str, Any]] = []
            pair_details: list[dict[str, str]] = []
            if not common_rule:
                pair_refusals.append(
                    make_refusal(
                        "FCHEM-GYM-SCORE-REPRESENTATION",
                        reason=f"model registers {m_rule} while {ref_arm} registers {r_rule}; raw scores cannot be subtracted",
                        remedy="score each arm under its own registered rule descriptively, or register a common proper scoring rule prospectively",
                        comparison_key=comp_id,
                        urgency="design_ineligible",
                    )
                )
                pair_details.append({"detail_kind": "rule_mismatch", "message": f"{m_rule} != {r_rule}"})
            if target_class == "IndirectUnderModel":
                pair_refusals.append(
                    make_refusal(
                        "FCHEM-DATA-CIRCULAR-TARGET",
                        reason="IndirectUnderModel conditional reduction kept distinct from independent direct endpoints (§34.7, G-DATA-99)",
                        remedy="keep conditional reduced quantities out of direct independent endpoint scoring",
                        comparison_key=comp_id,
                        urgency="design_ineligible",
                    )
                )
                pair_details.append({"detail_kind": "conditional_indirect_target", "message": target_class})

            pair_refusals.append(
                make_refusal(
                    "FCHEM-GYM-NO-PREANALYSIS",
                    reason="the 42 sealed bodies did not pre-register a sequential comparison, frozen joint roster, support bound, or stopping policy",
                    remedy="keep existing 42 bodies descriptive-only and register a fresh prospective sequential design before data arrival",
                    comparison_key=comp_id,
                    urgency="design_ineligible",
                )
            )
            pair_details.append({"detail_kind": "no_sealed_sequential_design", "message": "original_bodies_registered_sequential_comparison=false"})

            if base["witness_status"] == "unwitnessed":
                pair_refusals.append(
                    make_refusal(
                        "FCHEM-CLM-NO-TIME-WITNESS",
                        reason="author-held historical measurements require a qualifying BlindedArchive witness; file timestamps/hashes alone do not prove prior ignorance",
                        remedy="obtain a qualifying external time witness or report strictly under the unwitnessed descriptive ceiling",
                        comparison_key=comp_id,
                        urgency="design_ineligible",
                    )
                )
                pair_details.append({"detail_kind": "unwitnessed_historical_seal", "message": base["witness_status"]})

            ceilings = attainable_e_ceilings(1, ebh_family_size=12)
            if not ceilings["can_reach_single_threshold_fixed_bet"]:
                pair_refusals.append(
                    make_refusal(
                        "FCHEM-CLM-INSUFFICIENT-CLUSTERS",
                        reason=(
                            f"1 distinct dependence group ({lead_info['dependence_group_id']}) yields max pinned "
                            f"PairwiseRace E=1, diagnostic zero-first E=1, and diagnostic fixed-bet E={ceilings['max_e_fixed_bet']} "
                            f"< threshold {ceilings['single_comparison_threshold']} (e-BH top-1 requires {ceilings['ebh_top1_threshold']})"
                        ),
                        remedy="pre-register enough independent dependence groups to make the target threshold attainable before data arrival",
                        comparison_key=comp_id,
                        urgency="design_ineligible",
                    )
                )
                pair_details.append({"detail_kind": "single_dependence_group_underpowered", "message": lead_info["dependence_group_id"]})

            inelig = [f"{r['code']}: {r['reason']}" for r in pair_refusals]
            pair_rows.append(
                {
                    "comparison_id": comp_id,
                    "entry_id": eid,
                    "lead_id": lead_id,
                    "doi": lead_info["doi"],
                    "dependence_group_id": lead_info["dependence_group_id"],
                    "target_class": target_class,
                    "method_key": entry["method_key"],
                    "protocol_id": model_body["resolution"]["protocol_id"],
                    "unit": entry["unit"],
                    "specimen_nonces": list(model_body["resolution"]["specimen_nonces"]),
                    "horizon": model_body["horizon"],
                    "missingness_mode": model_body["missingness"]["mode"],
                    "excluded_if_author_omits": list(model_body["missingness"]["excluded_if_author_omits"]),
                    "model_arm": "model",
                    "reference_arm": ref_arm,
                    "model_file": model_file,
                    "model_blake3": digest_by_file[model_file],
                    "reference_file": ref_file,
                    "reference_blake3": digest_by_file[ref_file],
                    "model_scoring_rule": m_rule,
                    "reference_scoring_rule": r_rule,
                    "common_registered_loss": common_rule,
                    "raw_score_subtraction_allowed": common_rule,
                    "descriptive_90_projection_available": desc_90_available,
                    "descriptive_90_counts_as_sealed_test": False,
                    "weighting": "equal_per_dependence_group",
                    "direction": "lower_loss_is_better",
                    "registered_by_original_bodies": False,
                    "sequential_eligible": False,
                    "descriptive_eligible_upon_return": True,
                    "authority_ceiling": base["label"],
                    "attainable_ceilings": ceilings,
                    "analytical_support_summary": pair_bound_summary,
                    "refusals": pair_refusals,
                    "eligibility_details": pair_details,
                    "ineligibility_reasons": inelig,
                }
            )

    return {
        "schema": SPEC_SCHEMA,
        "checker_version": CHECKER_VERSION,
        "supersedes": "fchem.fw78-comparison-spec.v1",
        "bead": "FW-78.11",
        "origin_bead": "FW-78.09",
        "registered_separately_after_bodies": True,
        "original_bodies_registered_sequential_comparison": False,
        "witness_status": base["witness_status"],
        "authority_ceiling": base["label"],
        "bindings": {
            "inventory_path": "docs/delivery/FW-78/inventory.toml",
            "inventory_digest": base["inventory_digest"],
            "seal_path": "docs/delivery/FW-78/SEAL.toml",
            "seal_digest": base["seal_digest"],
            "seal_root_digest": base["seal_root_digest"],
            "sealed_at": base["sealed_at"],
            "requests_path": "data/chemreg/leads/requests.toml",
            "requests_digest": base["requests_digest"],
            "refusal_catalogue_path": "plan/rendered/sec29_6_refusal_catalogue.md",
            "refusal_catalogue_digest": cat["digest"],
            "merkle_log_tree_size": base["merkle_head"]["tree_size"],
            "merkle_log_root": base["merkle_head"]["root"],
            "merkle_log_appended_at": base["merkle_head"]["appended_at"],
        },
        "reconciliation": {
            "inventory_quantities": counts["inventory_quantities"],
            "triples": counts["triples"],
            "direct_triples": counts["direct_triples"],
            "conditional_triples": counts["conditional_triples"],
            "baseline_only_pairs": counts["baseline_only_pairs"],
            "no_forecast_quantities": counts["no_forecast_quantities"],
            "partial_arm_quantities": counts["partial_arm_quantities"],
            "sealed_bodies": counts["sealed_bodies"],
            "offered_model_comparisons": counts["offered_model_comparisons"],
            "common_registered_loss_pairs": counts["common_registered_loss_pairs"],
            "mismatched_registered_loss_pairs": counts["mismatched_registered_loss_pairs"],
            "distinct_dependence_groups_per_triple": 1,
            "sequential_eligible_pairs_in_sealed_42": 0,
            "data_received_count": 0,
            "no_data_result": "no observations returned; all three author requests remain QUEUED; zero scores computed",
        },
        "quantities": quantity_rows,
        "comparisons": pair_rows,
    }


def render_spec_toml(reg: dict[str, Any]) -> str:
    """Render deterministic TOML comparison specification linking all 42 sealed bodies and Merkle head."""
    def q(v: Any) -> str:
        return json.dumps(v, ensure_ascii=False)

    b = reg["bindings"]
    rc = reg["reconciliation"]
    lines = [
        "# FW-78.09 / FW-78.11: Separately versioned comparison eligibility specification for docs/delivery/FW-78.",
        "# Links the 42 immutable FW-78.02/03 forecast bodies and the FW-78.08 Merkle tree head.",
        "# Every refusal code is verified against plan/rendered/sec29_6_refusal_catalogue.md.",
        "# This specification NEVER claims the 42 bodies registered a sequential comparison and NEVER modifies them.",
        f"schema = {q(reg['schema'])}",
        f"checker_version = {q(reg['checker_version'])}",
        f"supersedes = {q(reg['supersedes'])}",
        f"bead = {q(reg['bead'])}",
        f"origin_bead = {q(reg['origin_bead'])}",
        "registered_separately_after_bodies = true",
        "original_bodies_registered_sequential_comparison = false",
        f"witness_status = {q(reg['witness_status'])}",
        f"authority_ceiling = {q(reg['authority_ceiling'])}",
        "",
        "[bindings]",
        f"inventory_path = {q(b['inventory_path'])}",
        f"inventory_digest = {q(b['inventory_digest'])}",
        f"seal_path = {q(b['seal_path'])}",
        f"seal_digest = {q(b['seal_digest'])}",
        f"seal_root_digest = {q(b['seal_root_digest'])}",
        f"sealed_at = {q(b['sealed_at'])}",
        f"requests_path = {q(b['requests_path'])}",
        f"requests_digest = {q(b['requests_digest'])}",
        f"refusal_catalogue_path = {q(b['refusal_catalogue_path'])}",
        f"refusal_catalogue_digest = {q(b['refusal_catalogue_digest'])}",
        f"merkle_log_tree_size = {b['merkle_log_tree_size']}",
        f"merkle_log_root = {q(b['merkle_log_root'])}",
        f"merkle_log_appended_at = {q(b['merkle_log_appended_at'])}",
        "",
        "[reconciliation]",
        f"inventory_quantities = {rc['inventory_quantities']}",
        f"triples = {rc['triples']}",
        f"direct_triples = {rc['direct_triples']}",
        f"conditional_triples = {rc['conditional_triples']}",
        f"baseline_only_pairs = {rc['baseline_only_pairs']}",
        f"no_forecast_quantities = {rc['no_forecast_quantities']}",
        f"partial_arm_quantities = {rc['partial_arm_quantities']}",
        f"sealed_bodies = {rc['sealed_bodies']}",
        f"offered_model_comparisons = {rc['offered_model_comparisons']}",
        f"common_registered_loss_pairs = {rc['common_registered_loss_pairs']}",
        f"mismatched_registered_loss_pairs = {rc['mismatched_registered_loss_pairs']}",
        f"distinct_dependence_groups_per_triple = {rc['distinct_dependence_groups_per_triple']}",
        f"sequential_eligible_pairs_in_sealed_42 = {rc['sequential_eligible_pairs_in_sealed_42']}",
        f"data_received_count = {rc['data_received_count']}",
        f"no_data_result = {q(rc['no_data_result'])}",
        "",
    ]
    for qr in reg["quantities"]:
        lines.extend(
            [
                "[[quantity]]",
                f"entry_id = {q(qr['entry_id'])}",
                f"lead_id = {q(qr['lead_id'])}",
                f"doi = {q(qr['doi'])}",
                f"dependence_group_id = {q(qr['dependence_group_id'])}",
                f"target_class = {q(qr['target_class'])}",
                f"method_key = {q(qr['method_key'])}",
                f"unit = {q(qr['unit'])}",
                f"coverage_kind = {q(qr['coverage_kind'])}",
                f"arms_present = {q(qr['arms_present'])}",
                f"distinct_eligible_dependence_groups = {qr['distinct_eligible_dependence_groups']}",
                f"exclusion_refusal_code = {q(qr['exclusion_refusal_code'])}",
                f"exclusion_detail = {q(qr['exclusion_detail'] or '')}",
                f"exclusion_reason = {q(qr['exclusion_reason'] or '')}",
                "",
            ]
        )
    for pr in reg["comparisons"]:
        ce = pr["attainable_ceilings"]
        ref_codes = [r["code"] for r in pr["refusals"]]
        detail_kinds = [d["detail_kind"] for d in pr["eligibility_details"]]
        lines.extend(
            [
                "[[comparison]]",
                f"comparison_id = {q(pr['comparison_id'])}",
                f"entry_id = {q(pr['entry_id'])}",
                f"lead_id = {q(pr['lead_id'])}",
                f"dependence_group_id = {q(pr['dependence_group_id'])}",
                f"target_class = {q(pr['target_class'])}",
                f"method_key = {q(pr['method_key'])}",
                f"protocol_id = {q(pr['protocol_id'])}",
                f"unit = {q(pr['unit'])}",
                f"horizon = {q(pr['horizon'])}",
                f"missingness_mode = {q(pr['missingness_mode'])}",
                f"model_file = {q(pr['model_file'])}",
                f"model_blake3 = {q(pr['model_blake3'])}",
                f"reference_arm = {q(pr['reference_arm'])}",
                f"reference_file = {q(pr['reference_file'])}",
                f"reference_blake3 = {q(pr['reference_blake3'])}",
                f"model_scoring_rule = {q(pr['model_scoring_rule'])}",
                f"reference_scoring_rule = {q(pr['reference_scoring_rule'])}",
                f"common_registered_loss = {'true' if pr['common_registered_loss'] else 'false'}",
                f"raw_score_subtraction_allowed = {'true' if pr['raw_score_subtraction_allowed'] else 'false'}",
                f"descriptive_90_projection_available = {'true' if pr['descriptive_90_projection_available'] else 'false'}",
                "descriptive_90_counts_as_sealed_test = false",
                f"weighting = {q(pr['weighting'])}",
                f"direction = {q(pr['direction'])}",
                "registered_by_original_bodies = false",
                "sequential_eligible = false",
                "descriptive_eligible_upon_return = true",
                f"distinct_dependence_groups = {ce['distinct_dependence_groups']}",
                f"max_e_pinned_rust_pairwise_race = {q(ce['max_e_pinned_rust_pairwise_race'])}",
                f"max_e_predictable_lambda1_zero = {q(ce['max_e_predictable_lambda1_zero'])}",
                f"max_e_fixed_bet = {q(ce['max_e_fixed_bet'])}",
                f"single_comparison_threshold = {q(ce['single_comparison_threshold'])}",
                f"ebh_top1_threshold = {q(ce['ebh_top1_threshold'])}",
                f"refusal_codes = {q(ref_codes)}",
                f"eligibility_detail_kinds = {q(detail_kinds)}",
                f"ineligibility_reasons = {q(pr['ineligibility_reasons'])}",
                "",
            ]
        )
    return "\n".join(lines)


# ---------------------------------------------------------------------------
# Registered-design eligibility evaluator (frozen roster + analytical bound + chronology)
# ---------------------------------------------------------------------------


def evaluate_registered_comparison(
    design: dict[str, Any],
    observations: list[dict[str, Any]],
    *,
    expected_merkle_root: str | None = None,
) -> dict[str, Any]:
    """Evaluate a pre-registered comparison design against observations with fail-closed enforcement.

    Checks performed BEFORE any evidence update:
      1. Frozen authorization, joint roster, BLAKE3 roster digest, group completion rule, unique
         specimen/alias/source-cluster/event resolution (separate lists refused).
      2. Exact analytical score-difference support-bound proof over all knots of `|loss_ref - loss_model|`
         (and proved restricted observation_support boundary if declared); incompatible grids/levels/weights
         refused even when the score enum matches; observed differences are NEVER trimmed.
      3. Strict chronology (`acquisition_ts <= first_access_ts`, `acquisition_ts <= receipt_ts`, post-seal
         access/receipt, prospective vs blinded-archive modality) and structured witness verification (bare
         booleans or timestamps alone are refused).
      4. Cross-group specimen/alias/source reuse and conflicting repeated readings prevent any update.
      5. Only §29.6-catalogued refusal codes are emitted, with separate non-code `eligibility_details`,
         preserving descriptive scores, raw/effective counts, and explicitly labelled Python diagnostic
         bets distinct from pinned Rust `fs_eproc::PairwiseRace`.
    """
    refusals: list[dict[str, Any]] = []
    eligibility_details: list[dict[str, str]] = []
    cid = _reference(design.get("comparison_id")) or "unknown"
    model_pred = design.get("model_prediction")
    ref_pred = design.get("reference_prediction")
    m_rule = str(design.get("model_scoring_rule", ""))
    r_rule = str(design.get("reference_scoring_rule", ""))
    target_class = design.get("target_class")

    # Modality & synthetic status (never inferred from user booleans alone).
    auth = design.get("authorization")
    scope = auth.get("scope") if isinstance(auth, dict) else None
    demo_only = isinstance(scope, str) and scope.strip().casefold() == "synthetic_demonstration_only"
    evidence_basis = str(design.get("evidence_basis", "unknown"))
    modality_info = ALLOWED_EVIDENCE_MODALITIES.get(evidence_basis)
    if modality_info is None:
        chronology_mode = "unqualified"
        is_synthetic = bool(design.get("is_synthetic", False))
        refusals.append(
            make_refusal(
                "FCHEM-CLM-NO-TIME-WITNESS",
                reason=f"evidence_basis={evidence_basis!r} is not a qualifying witnessed sequential modality",
                remedy="declare prospective_witnessed, blinded_archive_qualified, or their explicit synthetic demonstration counterparts with structured witness evidence",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "unqualified_evidence_basis", "message": evidence_basis})
    else:
        chronology_mode, is_synthetic = modality_info
        declared = design.get("is_synthetic", is_synthetic)
        if declared is not is_synthetic or (demo_only and not is_synthetic):
            refusals.append(
                make_refusal(
                    "FCHEM-CLM-SYNTHETIC-PROVENANCE",
                    reason="evidence_basis conflicts with the boolean is_synthetic flag or the authorized scope",
                    remedy="use the registered evidence modality and keep demonstration-only scope synthetic",
                    comparison_key=cid,
                )
            )
            eligibility_details.append({"detail_kind": "synthetic_flag_contradiction", "message": evidence_basis})

    # Report the strictest provenance seen, even on refused evidence. It cannot change
    # the modality against which this or any subsequent witness is checked.
    report_synthetic = (
        is_synthetic or demo_only or design.get("is_synthetic") is True or _synthetic_witness(design.get("seal_witness"))
    )

    # 1. Design-level arm, lineage, target, and parameter checks.
    # Missing fields on both sides must not count as a successful match.
    required_fields = _field_names(design.get("required_conditioning_fields", []))
    ebh_family_size = design.get("ebh_family_size", 1)
    invalid = [key for key in ("comparison_id", "method_key", "protocol_id") if not _reference(design.get(key))]
    if "pressure_band" in design and not _reference(design["pressure_band"]):
        invalid.append("pressure_band")
    if required_fields is None:
        invalid.append("required_conditioning_fields")
        required_fields = set()
    if type(ebh_family_size) is not int or ebh_family_size < 1:
        invalid.append("ebh_family_size")
        ebh_family_size = 1  # Only to render the zero-update diagnostics of a refused design.
    if invalid:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason=f"missing or malformed registration fields: {', '.join(invalid)}",
                remedy="register nonempty identifiers, conditioning names as a list and a positive integer family size",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "invalid_registration_fields", "message": ", ".join(invalid)})

    if not isinstance(model_pred, dict):
        model_pred = None
        refusals.append(
            make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason="model_prediction is required for paired comparison",
                remedy="supply a valid model_prediction",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "missing_model_arm", "message": "model_prediction is None"})
    if not isinstance(ref_pred, dict):
        ref_pred = None
        refusals.append(
            make_refusal(
                "FCHEM-GYM-NULL-MISSING",
                reason="reference_prediction (null arm) is required for paired comparison",
                remedy="supply a registered null reference arm prediction",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "missing_reference_arm", "message": "reference_prediction is None"})

    if expected_merkle_root and str(design.get("merkle_log_root", "")) != expected_merkle_root:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SEALED-LINEAGE",
                reason=f"design merkle_log_root {design.get('merkle_log_root')!r} != committed {expected_merkle_root!r}",
                remedy="bind the design to the exact committed Merkle log root",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "merkle_root_mismatch", "message": str(design.get("merkle_log_root"))})

    if target_class == "IndirectUnderModel":
        refusals.append(
            make_refusal(
                "FCHEM-DATA-CIRCULAR-TARGET",
                reason="IndirectUnderModel cannot enter direct independent sequential scoring",
                remedy="keep conditional model-reduced quantities separate from direct independent endpoints",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "circular_indirect_target", "message": target_class})
    elif target_class != "IndependentEndpoint":
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SCORING-TARGET",
                reason=f"target_class={target_class!r} does not identify an independent endpoint",
                remedy="register an explicit IndependentEndpoint before scoring a direct comparison",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "unknown_target_class", "message": repr(target_class)})

    # Loss rule compatibility checks.
    common_rule = bool(m_rule) and (m_rule == r_rule)
    if not common_rule:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SCORE-REPRESENTATION",
                reason=f"incompatible registered scoring rules {m_rule!r} vs {r_rule!r}; subtraction refused",
                remedy="register an identical proper scoring rule on both arms before comparison",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "incompatible_scoring_rules", "message": f"{m_rule!r} != {r_rule!r}"})
    elif model_pred is not None and ref_pred is not None:
        if PROPER_RULES_BY_KIND.get(str(model_pred.get("kind"))) != m_rule:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason=f"model prediction kind {model_pred.get('kind')!r} is improper for {m_rule!r}",
                    remedy="match prediction representation kind to its proper scoring rule",
                    comparison_key=cid,
                )
            )
            eligibility_details.append({"detail_kind": "improper_model_rule", "message": f"{model_pred.get('kind')} vs {m_rule}"})
        if PROPER_RULES_BY_KIND.get(str(ref_pred.get("kind"))) != r_rule:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORE-REPRESENTATION",
                    reason=f"reference prediction kind {ref_pred.get('kind')!r} is improper for {r_rule!r}",
                    remedy="match reference representation kind to its proper scoring rule",
                    comparison_key=cid,
                )
            )
            eligibility_details.append({"detail_kind": "improper_reference_rule", "message": f"{ref_pred.get('kind')} vs {r_rule}"})

    # Design-level unit validation (and prediction-arm unit checks even when scoring rules differ).
    design_unit, design_uerr = _validate_unit_label(design.get("unit"))
    if design_uerr is not None:
        refusals.append(
            make_refusal(
                "FCHEM-GYM-SCORING-TARGET",
                reason=f"design unit {design.get('unit')!r} is invalid ({design_uerr})",
                remedy="register an exact non-empty unpadded physical unit on the comparison design",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "invalid_design_unit", "message": repr(design.get("unit"))})

    # Analytical support-bound proof (runs BEFORE any observation is inspected!).
    bound_proof = prove_support_bound(
        model_pred=model_pred,
        ref_pred=ref_pred,
        m_rule=m_rule,
        r_rule=r_rule,
        declared_support_bound=design.get("support_bound"),
        design_unit=design.get("unit"),
        design_loss_level=design.get("loss_level"),
        design_loss_levels=design.get("loss_levels"),
        design_loss_weights=design.get("loss_weights"),
        observation_support=design.get("observation_support"),
        comparison_key=cid,
    )
    refusals.extend(bound_proof["refusals"])
    eligibility_details.extend(bound_proof["details"])
    support_bound, _ = _parse_finite_fraction(design.get("support_bound"), "support_bound")

    # When prove_support_bound returned early (missing arm or mismatched/improper rules), still check arm units.
    arms_checked_in_proof = (
        model_pred is not None
        and ref_pred is not None
        and common_rule
        and PROPER_RULES_BY_KIND.get(str(model_pred.get("kind"))) == m_rule
        and PROPER_RULES_BY_KIND.get(str(ref_pred.get("kind"))) == r_rule
    )
    if not arms_checked_in_proof:
        arm_units: dict[str, str] = {}
        for arm_label, pred in (("model", model_pred), ("reference", ref_pred)):
            if not isinstance(pred, dict):
                continue
            p_unit, p_uerr = _validate_unit_label(pred.get("unit"))
            if p_uerr is not None:
                refusals.append(
                    make_refusal(
                        "FCHEM-GYM-SCORING-TARGET",
                        reason=f"{arm_label} prediction unit {pred.get('unit')!r} is invalid ({p_uerr})",
                        remedy=f"declare an exact non-empty unpadded physical unit on {arm_label}_prediction matching the design unit",
                        comparison_key=cid,
                    )
                )
                eligibility_details.append({"detail_kind": "invalid_prediction_unit", "message": f"{arm_label}: {pred.get('unit')!r}"})
            else:
                assert p_unit is not None
                arm_units[arm_label] = p_unit
                if design_unit is not None and p_unit != design_unit:
                    refusals.append(
                        make_refusal(
                            "FCHEM-GYM-SCORING-TARGET",
                            reason=f"{arm_label} prediction unit {p_unit!r} contradicts registered design unit {design_unit!r}",
                            remedy=f"align {arm_label}_prediction unit with the registered design unit",
                            comparison_key=cid,
                        )
                    )
                    eligibility_details.append(
                        {"detail_kind": "prediction_design_unit_mismatch", "message": f"{arm_label}={p_unit!r} != design={design_unit!r}"}
                    )
        if "model" in arm_units and "reference" in arm_units and arm_units["model"] != arm_units["reference"]:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"incompatible prediction arm units: model {arm_units['model']!r} != reference {arm_units['reference']!r}",
                    remedy="express both model_prediction and reference_prediction in the exact registered design unit before comparison",
                    comparison_key=cid,
                )
            )
            eligibility_details.append(
                {"detail_kind": "prediction_unit_mismatch", "message": f"model={arm_units['model']!r} != ref={arm_units['reference']!r}"}
            )

    # Alpha & diagnostic bet fraction checks.
    alpha, err_a = _parse_finite_fraction(design.get("alpha", DEFAULT_ALPHA), "alpha")
    bet_fraction, err_b = _parse_finite_fraction(design.get("bet_fraction", DEFAULT_BET_FRACTION), "bet_fraction")
    if err_a == "nonfinite" or err_b == "nonfinite":
        refusals.append(
            make_refusal(
                "FCHEM-NUM-NONFINITE",
                reason="alpha or bet_fraction is non-finite",
                remedy="supply finite rational alpha and bet_fraction in (0, 1)",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "nonfinite_bet_params", "message": "alpha/bet_fraction"})
        alpha = DEFAULT_ALPHA
        bet_fraction = DEFAULT_BET_FRACTION
    elif alpha is None or bet_fraction is None or not (Fraction(0) < alpha < Fraction(1)) or not (Fraction(0) < bet_fraction < Fraction(1)):
        refusals.append(
            make_refusal(
                "FCHEM-GYM-DESIGN-INELIGIBLE",
                reason="alpha and bet_fraction must lie strictly in (0, 1)",
                remedy="register valid rational alpha and bet_fraction in (0, 1)",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "invalid_bet_params", "message": f"alpha={alpha}, bet={bet_fraction}"})
        alpha = DEFAULT_ALPHA
        bet_fraction = DEFAULT_BET_FRACTION

    # Seal timestamp & structured seal witness check.
    sealed_parsed = _parse_utc_interval(design.get("sealed_at"))
    sealed_at = sealed_parsed[0] if sealed_parsed is not None else ""
    if sealed_parsed is None:
        refusals.append(
            make_refusal(
                "FCHEM-CLM-NO-TIME-WITNESS",
                reason="missing or invalid ISO-8601 sealed_at timestamp",
                remedy="record a valid UTC sealed_at timestamp bound to a structured seal_witness",
                comparison_key=cid,
            )
        )
        eligibility_details.append({"detail_kind": "missing_sealed_at", "message": repr(design.get("sealed_at"))})
    else:
        _, sw_refs, sw_dets = validate_witness_record(
            design.get("seal_witness"),
            expected_synthetic=is_synthetic,
            kind_label="seal_witness",
            sealed_at=sealed_at,
            comparison_key=cid,
        )
        refusals.extend(sw_refs)
        eligibility_details.extend(sw_dets)
    seal_witness_parsed = (
        _parse_utc_interval(design["seal_witness"].get("witnessed_at"))
        if isinstance(design.get("seal_witness"), dict)
        else None
    )
    seal_witness_ts = seal_witness_parsed[0] if seal_witness_parsed is not None else ""
    effective_seal = _effective_cutoff(sealed_parsed, seal_witness_parsed)
    effective_seal_ts = effective_seal[0] if effective_seal is not None else ""

    # Frozen joint roster & authorization validation.
    resolved_roster, r_refs, r_dets = validate_frozen_roster(design, cid)
    refusals.extend(r_refs)
    eligibility_details.extend(r_dets)

    design_valid = len(refusals) == 0

    # 2. Validate observations & resolve uniquely against the frozen joint roster (order-invariant!).
    obs_bounds_pair: tuple[Fraction, Fraction] | None = None
    if bound_proof["observation_support_bounds"] is not None:
        obs_bounds_pair = (
            Fraction(bound_proof["observation_support_bounds"][0]),
            Fraction(bound_proof["observation_support_bounds"][1]),
        )

    def _obs_sort_key(o: dict[str, Any]) -> tuple[str, str, str, str, str, str]:
        raw_sid = _reference(o.get("specimen_id"))
        canon_sid = resolved_roster["alias_to_specimen"].get(raw_sid, raw_sid) if resolved_roster else raw_sid
        return (
            _reference(o.get("dependence_group_id")),
            canon_sid,
            _reference(o.get("event_id")),
            str(o.get("value", "")),
            str(o.get("acquisition_ts", "")),
            str(o.get("receipt_ts", "")),
        )

    canon_obs = sorted(observations, key=_obs_sort_key)

    obs_rejections: list[dict[str, Any]] = []
    valid_by_group: dict[str, list[dict[str, Any]]] = defaultdict(list)
    descriptive_by_group: dict[str, list[Fraction]] = defaultdict(list)
    seen_values_by_spec_event: dict[tuple[str, str], Fraction] = {}
    seen_events_by_specimen: dict[str, dict[str, set[Fraction]]] = defaultdict(lambda: defaultdict(set))
    seen_groups_by_specimen: dict[str, set[str]] = defaultdict(set)

    for idx, obs in enumerate(canon_obs):
        o_refusals: list[dict[str, Any]] = []
        o_details: list[dict[str, str]] = []

        # Target & conditioning checks.
        if obs.get("method_key") != design.get("method_key"):
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"method_key {obs.get('method_key')!r} != {design.get('method_key')!r}",
                    remedy="score only observations matching the registered method_key",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "method_key_mismatch", "message": repr(obs.get("method_key"))})
        obs_unit, obs_uerr = _validate_unit_label(obs.get("unit"))
        if obs_uerr is not None or obs_unit != design.get("unit"):
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=(
                        f"unit {obs.get('unit')!r} is invalid ({obs_uerr})"
                        if obs_uerr is not None
                        else f"unit {obs.get('unit')!r} != {design.get('unit')!r}"
                    ),
                    remedy="convert or match units to the registered unpadded unit before scoring",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "unit_mismatch", "message": repr(obs.get("unit"))})
        if "pressure_band" in design and obs.get("pressure_band") != design.get("pressure_band"):
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"pressure_band {obs.get('pressure_band')!r} != {design.get('pressure_band')!r}",
                    remedy="match the registered pressure_band",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "pressure_band_mismatch", "message": repr(obs.get("pressure_band"))})
        if design.get("protocol_id") and obs.get("protocol_id") != design.get("protocol_id"):
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"protocol_id {obs.get('protocol_id')!r} != {design.get('protocol_id')!r}",
                    remedy="match the registered protocol_id",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "protocol_id_mismatch", "message": repr(obs.get("protocol_id"))})
        # These checks establish whether a value measures the forecast target.
        # Timing, missingness and roster checks below govern sequential use.
        same_target = not o_refusals

        present_cond = _field_names(obs.get("conditioning_fields_present", []))
        if present_cond is None:
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-CENSORED-SCOPE",
                    reason="conditioning_fields_present is not a list of field names",
                    remedy="list the recorded conditioning fields for each observation",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "invalid_conditioning_fields", "message": "expected a list of names"})
        elif missing_cond := sorted(required_fields - present_cond):
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-CENSORED-SCOPE",
                    reason=f"excluded by missingness policy: omitted required conditioning fields {', '.join(missing_cond)}",
                    remedy="supply all required conditioning fields or keep excluded under RestrictedPopulation missingness",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "missing_conditioning_fields", "message": ",".join(missing_cond)})

        # Value finiteness and optional proved observation_support bounds (NEVER trim!).
        y_val, y_err = _parse_finite_fraction(obs.get("value"), "value")
        if y_err == "nonfinite":
            o_refusals.append(
                make_refusal(
                    "FCHEM-NUM-NONFINITE",
                    reason=f"observation value {obs.get('value')!r} is non-finite",
                    remedy="supply a finite measured value",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "nonfinite_observation_value", "message": repr(obs.get("value"))})
        elif y_val is None:
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"observation value {obs.get('value')!r} is not a valid exact rational",
                    remedy="supply an exact decimal or rational measurement value",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "invalid_observation_value", "message": repr(obs.get("value"))})
        elif obs_bounds_pair is not None and not (obs_bounds_pair[0] <= y_val <= obs_bounds_pair[1]):
            o_refusals.append(
                make_refusal(
                    "FCHEM-CLM-BOUND-UNPROVEN",
                    reason=(
                        f"observation value {_fraction_str(y_val)} lies outside declared observation_support "
                        f"[{_fraction_str(obs_bounds_pair[0])}, {_fraction_str(obs_bounds_pair[1])}]; never trimmed"
                    ),
                    remedy="do not clip observations; register an unconstrained or valid support bound before use",
                    comparison_key=cid,
                    urgency="blocking_before_update",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "observation_outside_declared_support", "message": _fraction_str(y_val)})

        # Retain the original value in descriptive summaries. Only the eligibility
        # check folds internal whitespace, never the exact arm/observation unit match.
        # The Kelvin sign is canonically equivalent to K. Normalize only
        # the sign check, preserving the declared unit for exact matching.
        sign_unit = " ".join(obs_unit.split()).replace("\u212a", "K") if obs_unit else ""
        if y_val is not None and y_val < 0 and sign_unit in NONNEGATIVE_OBSERVATION_UNITS:
            o_refusals.append(
                make_refusal(
                    "FCHEM-GYM-SCORING-TARGET",
                    reason=f"negative observation {_fraction_str(y_val)} {obs_unit} for a nonnegative quantity",
                    remedy="verify the recorded sign and physical unit against the measurement before scoring",
                    comparison_key=cid,
                    urgency="observation_excluded",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "negative_observation", "message": f"{_fraction_str(y_val)} {obs_unit}"})

        # Chronology & witness validation.
        acq_parsed = _parse_utc_interval(obs.get("acquisition_ts"))
        access_parsed = _parse_utc_interval(obs.get("first_access_ts"))
        receipt_parsed = _parse_utc_interval(obs.get("receipt_ts"))
        if acq_parsed is None or access_parsed is None or receipt_parsed is None:
            o_refusals.append(
                make_refusal(
                    "FCHEM-CLM-NO-TIME-WITNESS",
                    reason="must record valid ISO-8601 UTC acquisition_ts, first_access_ts, and receipt_ts",
                    remedy="supply complete UTC acquisition, first-access, and receipt timestamps",
                    comparison_key=cid,
                    urgency="blocking_before_update",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "missing_or_invalid_timestamps", "message": "acquisition/access/receipt"})
        else:
            acq_ts, acq_bounds = acq_parsed
            access_ts, access_bounds = access_parsed
            receipt_ts, receipt_bounds = receipt_parsed
            if _bounds_strictly_after(acq_bounds, access_bounds) or _bounds_strictly_after(acq_bounds, receipt_bounds):
                o_refusals.append(
                    make_refusal(
                        "FCHEM-CLM-SEAL-AFTER-ACQUISITION",
                        reason=(
                            f"impossible chronology: acquisition_ts ({acq_ts}) is later than "
                            f"first_access_ts ({access_ts}) or receipt_ts ({receipt_ts})"
                        ),
                        remedy="correct and verify physical measurement timeline before any evaluation",
                        comparison_key=cid,
                        urgency="blocking_before_update",
                        category="invalid_observation",
                    )
                )
                o_details.append(
                    {"detail_kind": "impossible_chronology", "message": f"acq={acq_ts}, access={access_ts}, receipt={receipt_ts}"}
                )
            if effective_seal is not None:
                effective_seal_bounds = effective_seal[1]
                if not _bounds_strictly_after(access_bounds, effective_seal_bounds) or not _bounds_strictly_after(
                    receipt_bounds, effective_seal_bounds
                ):
                    o_refusals.append(
                        make_refusal(
                            "FCHEM-GYM-PRESEAL-INGEST",
                            reason=(
                                f"first_access_ts ({access_ts}) or receipt_ts ({receipt_ts}) is not strictly after "
                                f"effective witnessed seal cutoff ({effective_seal_ts}; sealed_at={sealed_at or 'none'}, "
                                f"witnessed_at={seal_witness_ts or 'none'})"
                            ),
                            remedy="observations accessed or received at/before the witnessed seal cutoff cannot score a sealed forecast",
                            comparison_key=cid,
                            urgency="blocking_before_update",
                            category="invalid_observation",
                        )
                    )
                    o_details.append(
                        {
                            "detail_kind": "preseal_access_or_receipt",
                            "message": f"access={access_ts}, receipt={receipt_ts}, cutoff={effective_seal_ts}",
                        }
                    )
                if chronology_mode == "prospective":
                    if not _bounds_strictly_after(acq_bounds, effective_seal_bounds):
                        o_refusals.append(
                            make_refusal(
                                "FCHEM-CLM-SEAL-AFTER-ACQUISITION",
                                reason=(
                                    f"prospective modality requires acquisition_ts ({acq_ts}) strictly after "
                                    f"effective witnessed seal cutoff ({effective_seal_ts}; sealed_at={sealed_at or 'none'}, "
                                    f"witnessed_at={seal_witness_ts or 'none'})"
                                ),
                                remedy="use a fresh prospective acquisition after sealing and external witness, or a qualified blinded-archive witness",
                                comparison_key=cid,
                                urgency="blocking_before_update",
                                category="invalid_observation",
                            )
                        )
                        o_details.append(
                            {"detail_kind": "prospective_preseal_acquisition", "message": f"acq={acq_ts}, cutoff={effective_seal_ts}"}
                        )
                elif chronology_mode == "blinded_archive":
                    if not _bounds_strictly_after(acq_bounds, effective_seal_bounds):
                        archive = obs.get("blinded_archive_witness")
                        report_synthetic |= _synthetic_witness(archive)
                        _, baw_refs, baw_dets = validate_witness_record(
                            archive,
                            expected_synthetic=is_synthetic,
                            kind_label="blinded_archive_witness",
                            sealed_at=sealed_at,
                            seal_witness_ts=seal_witness_ts,
                            comparison_key=cid,
                            urgency="blocking_before_update",
                            category="invalid_observation",
                            acquisition_ts=acq_ts,
                            first_access_ts=access_ts,
                            receipt_ts=receipt_ts,
                        )
                        o_refusals.extend(baw_refs)
                        o_details.extend(baw_dets)
                elif not _bounds_strictly_after(acq_bounds, effective_seal_bounds):
                    o_refusals.append(
                        make_refusal(
                            "FCHEM-CLM-NO-TIME-WITNESS",
                            reason="historical measurement acquired at/before effective witnessed seal cutoff without qualified blinded-archive modality",
                            remedy="supply a qualifying blinded-archive witness under blinded_archive_qualified modality",
                            comparison_key=cid,
                            urgency="blocking_before_update",
                            category="invalid_observation",
                        )
                    )
                    o_details.append({"detail_kind": "unwitnessed_historical_observation", "message": f"acq={acq_ts} <= cutoff={effective_seal_ts}"})

        # Frozen joint roster resolution (specimen, alias, group, source_cluster, source_alias, event, revision).
        raw_sid_in = obs.get("specimen_id")
        raw_dg_in = obs.get("dependence_group_id")
        raw_sid = _reference(raw_sid_in)
        obs_dg = _reference(raw_dg_in)
        canon_sid = raw_sid
        resolved_dg = obs_dg or "unassigned"
        if raw_sid_in is not None and not raw_sid:
            o_refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=f"specimen_id {raw_sid_in!r} must be visible and unpadded",
                    remedy="supply exact unpadded canonical specimen_id or registered alias",
                    comparison_key=cid,
                    urgency="blocking_before_update",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "invalid_or_padded_specimen_id", "message": repr(raw_sid_in)})
        if raw_dg_in is not None and not obs_dg:
            o_refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=f"dependence_group_id {raw_dg_in!r} must be visible and unpadded",
                    remedy="supply exact unpadded dependence_group_id from the frozen roster",
                    comparison_key=cid,
                    urgency="blocking_before_update",
                    category="invalid_observation",
                )
            )
            o_details.append({"detail_kind": "invalid_or_padded_dependence_group_id", "message": repr(raw_dg_in)})

        if resolved_roster is not None:
            canon_sid = resolved_roster["alias_to_specimen"].get(raw_sid, raw_sid)
            srec = resolved_roster["specimens"].get(canon_sid)
            if not obs_dg:
                o_refusals.append(
                    make_refusal(
                        "FCHEM-GYM-PSEUDOREPLICATION",
                        reason="observation is missing dependence_group_id",
                        remedy="bind every observation to its unique registered dependence_group_id",
                        comparison_key=cid,
                        urgency="blocking_before_update",
                        category="invalid_observation",
                    )
                )
                o_details.append({"detail_kind": "missing_dependence_group", "message": raw_sid})
            elif obs_dg not in resolved_roster["groups"]:
                o_refusals.append(
                    make_refusal(
                        "FCHEM-GYM-PSEUDOREPLICATION",
                        reason=f"unregistered self-asserted dependence_group_id {obs_dg!r}",
                        remedy="score only groups declared in the frozen joint roster",
                        comparison_key=cid,
                        urgency="blocking_before_update",
                        category="invalid_observation",
                    )
                )
                o_details.append({"detail_kind": "unregistered_dependence_group", "message": obs_dg})

            if srec is None:
                o_refusals.append(
                    make_refusal(
                        "FCHEM-ID-REFERENCE-SCOPE",
                        reason=f"specimen_id {raw_sid!r} is outside the frozen joint roster (neither canonical nor registered alias)",
                        remedy="register all evaluated specimens and aliases in the frozen joint roster before scoring",
                        comparison_key=cid,
                        urgency="blocking_before_update",
                        category="invalid_observation",
                    )
                )
                o_details.append({"detail_kind": "unregistered_specimen", "message": raw_sid})
            else:
                expected_dg = srec["dependence_group_id"]
                expected_src = srec["source_cluster_id"]
                resolved_dg = expected_dg
                seen_groups_by_specimen[canon_sid].add(obs_dg)
                if obs_dg and obs_dg != expected_dg:
                    o_refusals.append(
                        make_refusal(
                            "FCHEM-GYM-CLUSTER-REUSE",
                            reason=(
                                f"cross-group specimen reuse: specimen {raw_sid!r} (canonical {canon_sid!r}) is frozen "
                                f"to dependence group {expected_dg!r}, cannot be scored under {obs_dg!r}"
                            ),
                            remedy="keep every specimen and its replicates strictly within its frozen dependence group",
                            comparison_key=cid,
                            urgency="blocking_before_update",
                            category="invalid_observation",
                        )
                    )
                    o_details.append(
                        {"detail_kind": "cross_group_specimen_reuse", "message": f"{canon_sid}: frozen={expected_dg} vs claimed={obs_dg}"}
                    )

                obs_src = obs.get("source_cluster_id")
                if obs_src is not None and obs_src != expected_src:
                    o_refusals.append(
                        make_refusal(
                            "FCHEM-GYM-CLUSTER-REUSE",
                            reason=f"source_cluster_id {obs_src!r} contradicts specimen {canon_sid!r} frozen cluster {expected_src!r}",
                            remedy="align source_cluster_id with the frozen joint roster",
                            comparison_key=cid,
                            urgency="blocking_before_update",
                            category="invalid_observation",
                        )
                    )
                    o_details.append({"detail_kind": "source_cluster_contradiction", "message": f"{canon_sid}: {obs_src} != {expected_src}"})

                if "source_alias" in obs and obs["source_alias"] is not None:
                    sa = _reference(obs["source_alias"])
                    mapped_src = resolved_roster["source_alias_to_cluster"].get(sa)
                    if mapped_src is None:
                        o_refusals.append(
                            make_refusal(
                                "FCHEM-ID-SOURCE-AMBIGUOUS",
                                reason=f"unregistered source_alias {sa!r} does not resolve in frozen roster",
                                remedy="register all source aliases in roster.source_aliases before scoring",
                                comparison_key=cid,
                                urgency="blocking_before_update",
                                category="invalid_observation",
                            )
                        )
                        o_details.append({"detail_kind": "unregistered_source_alias", "message": sa})
                    elif mapped_src != expected_src:
                        o_refusals.append(
                            make_refusal(
                                "FCHEM-GYM-CLUSTER-REUSE",
                                reason=f"source_alias {sa!r} resolves to {mapped_src!r}, contradicting specimen cluster {expected_src!r}",
                                remedy="resolve source aliases consistently to the specimen's frozen source cluster",
                                comparison_key=cid,
                                urgency="blocking_before_update",
                                category="invalid_observation",
                            )
                        )
                        o_details.append({"detail_kind": "source_alias_cluster_mismatch", "message": f"{sa}->{mapped_src} != {expected_src}"})

                if "event_id" in obs and obs["event_id"] is not None:
                    raw_eid = obs["event_id"]
                    if not _reference(raw_eid):
                        o_refusals.append(
                            make_refusal(
                                "FCHEM-ID-SOURCE-AMBIGUOUS",
                                reason=f"event_id {raw_eid!r} must be a visible unpadded string",
                                remedy="supply a registered unpadded event_id from roster.events",
                                comparison_key=cid,
                                urgency="blocking_before_update",
                                category="invalid_observation",
                            )
                        )
                        o_details.append({"detail_kind": "invalid_or_padded_event_id", "message": repr(raw_eid)})
                    else:
                        eid_val = raw_eid
                        erec = resolved_roster["events"].get(eid_val)
                        if erec is None:
                            o_refusals.append(
                                make_refusal(
                                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                                    reason=f"unregistered event_id {eid_val!r}",
                                    remedy="register all expected replicate event IDs in roster.events before scoring",
                                    comparison_key=cid,
                                    urgency="blocking_before_update",
                                    category="invalid_observation",
                                )
                            )
                            o_details.append({"detail_kind": "unregistered_event_id", "message": eid_val})
                        elif erec["specimen_id"] != canon_sid or erec["dependence_group_id"] != expected_dg:
                            o_refusals.append(
                                make_refusal(
                                    "FCHEM-GYM-CLUSTER-REUSE",
                                    reason=f"event_id {eid_val!r} belongs to ({erec['specimen_id']!r}, {erec['dependence_group_id']!r}), not ({canon_sid!r}, {expected_dg!r})",
                                    remedy="bind each event uniquely to its frozen specimen and dependence group",
                                    comparison_key=cid,
                                    urgency="blocking_before_update",
                                    category="invalid_observation",
                                )
                            )
                            o_details.append({"detail_kind": "event_specimen_mismatch", "message": f"{eid_val} vs {canon_sid}/{expected_dg}"})
                else:
                    reg_events = resolved_roster["events_by_specimen"].get(canon_sid, ())
                    if len(reg_events) > 1:
                        o_refusals.append(
                            make_refusal(
                                "FCHEM-ID-SOURCE-AMBIGUOUS",
                                reason=(
                                    f"specimen {canon_sid!r} has multiple registered replicate events "
                                    f"{list(reg_events)}; observations must declare event_id"
                                ),
                                remedy="supply the registered event_id for every replicate reading of a multi-event specimen",
                                comparison_key=cid,
                                urgency="blocking_before_update",
                                category="invalid_observation",
                            )
                        )
                        o_details.append(
                            {"detail_kind": "ambiguous_omitted_event_id", "message": f"{canon_sid}: {list(reg_events)}"}
                        )

                if "revision" in obs and obs["revision"] is not None:
                    rev_val = obs["revision"]
                    allowed = srec["allowed_revisions"]
                    if not _reference(rev_val) or (allowed is not None and rev_val not in allowed):
                        o_refusals.append(
                            make_refusal(
                                "FCHEM-ID-HISTORY-MISMATCH",
                                reason=f"specimen {canon_sid!r} has an invalid or unregistered revision {rev_val!r}",
                                remedy="use a registered specimen revision",
                                comparison_key=cid,
                                urgency="blocking_before_update",
                                category="invalid_observation",
                            )
                        )
                        o_details.append({"detail_kind": "unregistered_revision", "message": f"{canon_sid}: {rev_val}"})

        # Conflicting repeated results check on the same (canonical_specimen, event_id).
        if y_val is not None and canon_sid:
            ev_tag = _reference(obs.get("event_id"))
            ev_key = (canon_sid, ev_tag)
            seen_events_by_specimen[canon_sid][ev_tag].add(y_val)
            if ev_key in seen_values_by_spec_event and seen_values_by_spec_event[ev_key] != y_val:
                o_refusals.append(
                    make_refusal(
                        "FCHEM-ID-HISTORY-MISMATCH",
                        reason=(
                            f"conflicting repeated results for specimen {canon_sid!r} (event={ev_key[1]!r}): "
                            f"{_fraction_str(seen_values_by_spec_event[ev_key])} vs {_fraction_str(y_val)}"
                        ),
                        remedy="reconcile conflicting repeated readings or register distinct replicate event IDs before scoring",
                        comparison_key=cid,
                        urgency="blocking_before_update",
                        category="invalid_observation",
                    )
                )
                o_details.append(
                    {
                        "detail_kind": "conflicting_repeated_result",
                        "message": f"{canon_sid}/{ev_key[1]}: {_fraction_str(seen_values_by_spec_event[ev_key])} != {_fraction_str(y_val)}",
                    }
                )
            else:
                seen_values_by_spec_event[ev_key] = y_val

        if y_val is not None and same_target:
            descriptive_by_group[resolved_dg].append(y_val)

        if o_refusals:
            obs_rejections.append(
                {
                    "index": str(idx),
                    "dependence_group_id": obs_dg,
                    "canonical_specimen_id": canon_sid,
                    "codes": [r["code"] for r in o_refusals],
                    "refusals": o_refusals,
                    "details": o_details,
                    "reason": "; ".join(f"{r['code']}: {r['reason']}" for r in o_refusals),
                }
            )
            refusals.extend(o_refusals)
            eligibility_details.extend(o_details)
        else:
            valid_by_group[resolved_dg].append(
                {
                    **obs,
                    "_canonical_specimen_id": canon_sid,
                    "_event_key": _reference(obs.get("event_id")),
                    "_value_frac": y_val,
                }
            )

    # Order-invariant check: a canonical specimen cannot mix event-tagged and untagged readings.
    for canon_sid, ev_map in sorted(seen_events_by_specimen.items()):
        tagged_keys = sorted(k for k in ev_map if k)
        if "" in ev_map and tagged_keys:
            refusals.append(
                make_refusal(
                    "FCHEM-ID-SOURCE-AMBIGUOUS",
                    reason=(
                        f"specimen {canon_sid!r} mixes event-tagged readings ({tagged_keys}) "
                        f"with untagged readings; cannot deduplicate or reconcile event identity"
                    ),
                    remedy="supply registered event_id consistently across all readings of the specimen",
                    comparison_key=cid,
                    urgency="blocking_before_update",
                    category="invalid_observation",
                )
            )
            eligibility_details.append(
                {"detail_kind": "mixed_tagged_and_untagged_events", "message": f"{canon_sid}: {tagged_keys}"}
            )
            all_vals = set().union(*ev_map.values())
            if len(all_vals) > 1:
                sorted_vals = sorted(_fraction_str(v) for v in all_vals)
                refusals.append(
                    make_refusal(
                        "FCHEM-ID-HISTORY-MISMATCH",
                        reason=(
                            f"conflicting repeated results for specimen {canon_sid!r} across tagged "
                            f"({tagged_keys}) and untagged readings: {sorted_vals}"
                        ),
                        remedy="reconcile conflicting repeated readings or register distinct replicate event IDs before scoring",
                        comparison_key=cid,
                        urgency="blocking_before_update",
                        category="invalid_observation",
                    )
                )
                eligibility_details.append(
                    {"detail_kind": "conflicting_repeated_result", "message": f"{canon_sid}: {sorted_vals}"}
                )

    # 3. Ineligible timing can still be described. Never subtract unlike physical units.
    descriptive_scores: list[dict[str, Any]] = []
    if design_unit is not None and model_pred is not None and ref_pred is not None:
        model_matches = model_pred.get("unit") == design_unit
        reference_matches = ref_pred.get("unit") == design_unit
        m90 = extract_descriptive_90_interval(model_pred) if model_matches else None
        r90 = extract_descriptive_90_interval(ref_pred) if reference_matches else None
        for dg in sorted(descriptive_by_group.keys()):
            ys = descriptive_by_group[dg]
            if not ys:
                continue
            desc_entry: dict[str, Any] = {
                "dependence_group_id": dg,
                "descriptive_only": True,
                "observation_count": len(ys),
                "note": "descriptive summary only; never counted as a sealed sequential test",
            }
            if m90 is not None and r90 is not None:
                m_desc = sum((winkler_interval_score(m90[0], m90[1], COMMON_CENTRAL_LEVEL, y) for y in ys), Fraction(0)) / len(ys)
                r_desc = sum((winkler_interval_score(r90[0], r90[1], COMMON_CENTRAL_LEVEL, y) for y in ys), Fraction(0)) / len(ys)
                desc_entry["level"] = "9/10"
                desc_entry["model_winkler_90"] = _fraction_str(m_desc)
                desc_entry["reference_winkler_90"] = _fraction_str(r_desc)
            if model_matches and PROPER_RULES_BY_KIND.get(str(model_pred.get("kind"))) == m_rule:
                try:
                    ms = sum((score_prediction_registered(model_pred, m_rule, y) for y in ys), Fraction(0)) / len(ys)
                    desc_entry["model_registered_score"] = _fraction_str(ms)
                except ValueError:
                    pass
            if reference_matches and PROPER_RULES_BY_KIND.get(str(ref_pred.get("kind"))) == r_rule:
                try:
                    rs = sum((score_prediction_registered(ref_pred, r_rule, y) for y in ys), Fraction(0)) / len(ys)
                    desc_entry["reference_registered_score"] = _fraction_str(rs)
                except ValueError:
                    pass
            if len(desc_entry) > 4:
                descriptive_scores.append(desc_entry)

    # 4. Enforce group completion rule and collapse duplicates within each dependence group.
    # ANY design refusal or observation contradiction prevents sequential updating!
    ordered_valid_groups: list[str] = []
    if resolved_roster is not None:
        ordered_valid_groups = sorted(
            valid_by_group.keys(),
            key=lambda gid: (resolved_roster["groups"][gid]["release_order_rank"], gid),
        )
        completion_rule = resolved_roster["group_completion_rule"]
        incomplete_groups: list[str] = []
        for gid in ordered_valid_groups:
            rows = valid_by_group[gid]
            if completion_rule == "all_registered_specimens":
                present_specs = {r["_canonical_specimen_id"] for r in rows}
                expected_specs = set(resolved_roster["groups"][gid]["specimens"])
                if not expected_specs.issubset(present_specs):
                    incomplete_groups.append(gid)
            elif completion_rule == "all_expected_events":
                present_evs = {r["_event_key"] for r in rows if r["_event_key"]}
                expected_evs = set(resolved_roster["groups"][gid]["expected_events"])
                if expected_evs and not expected_evs.issubset(present_evs):
                    incomplete_groups.append(gid)
        if incomplete_groups:
            refusals.append(
                make_refusal(
                    "FCHEM-GYM-PANEL-INCOMPLETE",
                    reason=f"groups {incomplete_groups} do not satisfy group_completion_rule={completion_rule!r}",
                    remedy="supply all required specimens/events for each completed group before sequential updating",
                    comparison_key=cid,
                    urgency="blocking_before_update",
                    category="invalid_observation",
                )
            )
            eligibility_details.append({"detail_kind": "incomplete_dependence_groups", "message": ",".join(incomplete_groups)})

    can_update = len(refusals) == 0 and len(ordered_valid_groups) > 0
    group_updates: list[dict[str, Any]] = []
    collapsed_duplicates = 0
    e_fixed = Fraction(1)
    e_pred = Fraction(1)

    if can_update and support_bound is not None and model_pred is not None and ref_pred is not None:
        for g_idx, dg in enumerate(ordered_valid_groups):
            rows = valid_by_group[dg]
            dedup_rows: list[dict[str, Any]] = []
            seen_sig: set[tuple[str, str, Fraction]] = set()
            for r in rows:
                sig = (r["_canonical_specimen_id"], r["_event_key"], r["_value_frac"])
                if sig in seen_sig:
                    collapsed_duplicates += 1
                    continue
                seen_sig.add(sig)
                dedup_rows.append(r)

            if len(dedup_rows) > 1:
                collapsed_duplicates += len(dedup_rows) - 1

            ys = [r["_value_frac"] for r in dedup_rows]
            m_scores = [score_prediction_registered(model_pred, m_rule, y) for y in ys]
            r_scores = [score_prediction_registered(ref_pred, r_rule, y) for y in ys]
            d_raw = sum((rs - ms for ms, rs in zip(m_scores, r_scores)), Fraction(0)) / len(ys)
            if abs(d_raw) > support_bound:
                refusals.append(
                    make_refusal(
                        "FCHEM-CLM-BOUND-UNPROVEN",
                        reason=f"group {dg} observed paired difference {_fraction_str(d_raw)} exceeds support_bound {_fraction_str(support_bound)}; never trimmed",
                        remedy="do not trim observed losses; prove a valid support bound before running",
                        comparison_key=cid,
                    )
                )
                eligibility_details.append({"detail_kind": "observed_diff_exceeded_bound", "message": f"{dg}: {_fraction_str(d_raw)}"})
                can_update = False
                group_updates = []
                e_fixed = Fraction(1)
                e_pred = Fraction(1)
                break

            factor_fixed = Fraction(1) + (bet_fraction / support_bound) * d_raw
            e_fixed *= factor_fixed
            factor_pred = Fraction(1) if g_idx == 0 else factor_fixed
            e_pred *= factor_pred
            group_updates.append(
                {
                    "dependence_group_id": dg,
                    "source_cluster_id": resolved_roster["groups"][dg]["source_cluster_id"] if resolved_roster else "",
                    "raw_rows_in_group": len(rows),
                    "unique_readings_in_group": len(dedup_rows),
                    "group_mean_diff": _fraction_str(d_raw),
                    "diagnostic_factor_fixed": _fraction_str(factor_fixed),
                    "diagnostic_e_fixed_after": _fraction_str(e_fixed),
                    "diagnostic_e_zero_first_after": _fraction_str(e_pred),
                }
            )

    eligible = can_update and len(refusals) == 0 and len(group_updates) > 0
    effective_groups = len(group_updates) if eligible else 0
    ceilings = attainable_e_ceilings(
        effective_groups,
        alpha=alpha,
        bet_fraction=bet_fraction,
        ebh_family_size=ebh_family_size,
    )

    # Deduplicate refusal list preserving order.
    dedup_refusals: list[dict[str, Any]] = []
    seen_ref_keys: set[tuple[str, str]] = set()
    for r in refusals:
        rk = (r["code"], r["reason"])
        if rk not in seen_ref_keys:
            seen_ref_keys.add(rk)
            dedup_refusals.append(r)

    ineligibility_reasons = [f"{r['code']}: {r['reason']}" for r in dedup_refusals]
    e_fixed_str = _fraction_str(e_fixed) if eligible else "1"
    e_pred_str = _fraction_str(e_pred) if eligible else "1"

    return {
        "comparison_id": cid,
        "checker_version": CHECKER_VERSION,
        "design_valid": design_valid,
        "eligible_for_sequential": eligible,
        "no_data_yet": design_valid and len(observations) == 0,
        "synthetic_demonstration": report_synthetic,
        "authority_ceiling": (
            "Synthetic demonstration only — zero admitted or measured claims"
            if report_synthetic
            else "Estimated, sealed-scored (unwitnessed)"
        ),
        "raw_observation_count": len(observations),
        "distinct_dependence_groups": effective_groups,
        "resolved_unique_clusters_descriptive": len(descriptive_by_group),
        "collapsed_within_group_rows": collapsed_duplicates,
        "support_bound_proof": {k: v for k, v in bound_proof.items() if k not in ("refusals", "details")},
        "refusals": dedup_refusals,
        "eligibility_details": eligibility_details,
        "ineligibility_reasons": ineligibility_reasons,
        "rejected_observations": obs_rejections,
        "group_updates": group_updates,
        "diagnostic_estimators": {
            "pinned_rust_reference": {
                **ceilings["pinned_rust_pairwise_race"],
                "value": None,
                "note": "Pinned Rust fs_eproc::PairwiseRace is not executed by this Python design checker",
            },
            "fixed_bet_diagnostic": {
                **ceilings["python_diagnostic_helpers"]["fixed_bet_diagnostic"],
                "value": e_fixed_str,
            },
            "zero_first_diagnostic": {
                **ceilings["python_diagnostic_helpers"]["zero_first_diagnostic"],
                "value": e_pred_str,
            },
        },
        "e_value_fixed_bet": e_fixed_str,
        "e_value_predictable": e_pred_str,
        "attainable_ceilings": ceilings,
        "descriptive_scores": descriptive_scores,
    }


# ---------------------------------------------------------------------------
# Spec file verification & §56.0 logging
# ---------------------------------------------------------------------------


def _spec_difference(actual: Any, expected: Any, path: str = "spec") -> str | None:
    """Return the first changed field, distinguishing TOML booleans, integers and floats."""
    if type(actual) is not type(expected):
        return path
    if isinstance(expected, dict):
        for key, value in expected.items():
            if key not in actual:
                return f"{path}.{key}"
            if difference := _spec_difference(actual[key], value, f"{path}.{key}"):
                return difference
        for key in actual:
            if key not in expected:
                return f"{path}.{key}"
    elif isinstance(expected, list):
        if len(actual) != len(expected):
            return f"{path} length"
        for i, (got, want) in enumerate(zip(actual, expected)):
            if difference := _spec_difference(got, want, f"{path}[{i}]"):
                return difference
    elif actual != expected:
        return path
    return None


def _spec_errors(raw: bytes, reg: dict[str, Any]) -> list[str]:
    try:
        raw_text = raw.decode("utf-8")
        doc = tomllib.loads(raw_text)
    except (UnicodeDecodeError, tomllib.TOMLDecodeError, RecursionError) as exc:
        return [f"invalid comparison spec: {exc}"]

    # The committed 2.0.0 register and the current renderer use the same v2 layout.
    # Only the producer version may differ. Derive every decision from the inputs.
    expected = tomllib.loads(render_spec_toml(reg))
    if doc.get("checker_version") == "2.0.0":
        expected["checker_version"] = "2.0.0"
    errors: list[str] = []
    if difference := _spec_difference(doc, expected):
        errors.append(f"comparison spec disagrees with immutable inputs at {difference}")
    for tok in sorted(set(re.findall(r"FCHEM-[A-Z0-9-]+", raw_text))):
        if resolve_catalogue_code(tok) is None:
            errors.append(f"uncatalogued refusal code in spec: {tok}")
    return errors


def _read_checked_spec(spec_path: Path, reg: dict[str, Any]) -> tuple[list[str], bytes | None]:
    try:
        raw = spec_path.read_bytes()
    except OSError as exc:
        return [f"cannot read comparison spec: {exc}"], None
    return _spec_errors(raw, reg), raw


def verify_spec_file(spec_path: Path = DEFAULT_SPEC_PATH) -> tuple[bool, list[str], dict[str, Any]]:
    """Check every recorded decision against the register and the §29.6 catalogue."""
    try:
        reg = build_comparison_register()
    except (OSError, ValueError) as exc:
        return False, [str(exc)], {}
    errors, _ = _read_checked_spec(spec_path, reg)
    return not errors, errors, reg


def emit_section56_log(
    out_path: Path,
    *,
    cases: list[dict[str, Any]],
    spec_digest: str,
    checker_digest: str,
    seal_digest: str,
    catalogue_digest: str,
    git_rev: str,
) -> str:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    run_id = f"fw78-11-comparison-checker-{git_rev[:12]}"
    lines: list[str] = []
    for c in cases:
        inputs = {
            "comparison_spec": spec_digest,
            "comparison_checker": checker_digest,
            "seal_manifest": seal_digest,
            "refusal_catalogue": catalogue_digest,
        }
        if c.get("design_digest"):
            inputs["design"] = c["design_digest"]
        if c.get("fixture_digest"):
            inputs["fixture"] = c["fixture_digest"]
        if c.get("seed") is not None:
            inputs["seed"] = int(c["seed"])
        refusal = c.get("refusal")
        if refusal is not None and resolve_catalogue_code(refusal) is None:
            raise ValueError(f"cannot log uncatalogued refusal code {refusal!r}")
        rec = {
            "ts": ts,
            "run": run_id,
            "bead": "BD-561",
            "journey": None,
            "stage": f"FW-78.11/{c['stage']}",
            "crate": None,
            "git_rev": git_rev,
            "inputs": inputs,
            "outcome": "PASS" if c["ok"] else "FAIL",
            "refusal": refusal,
            "colour": None,
            "grants": [],
            "policy": None,
            "budget": {"wall_s": 60, "rss_mib": 256, "cores": 1},
            "elapsed_ms": int(c.get("elapsed_ms", 1)),
            "fw_bead": "FW-78.11",
            "command": c.get("command"),
            "expected": c.get("expected"),
            "actual": c.get("actual"),
            "first_diff": c.get("first_diff"),
            "exit_code": int(c.get("exit_code", 0)),
            "skipped_cases": list(c.get("skipped_cases") or ()),
        }
        lines.append(json.dumps(rec, sort_keys=True))
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return vi.b3_file(out_path)


def make_synthetic_roster(
    n_groups: int = 9,
    *,
    group_completion_rule: str = "any_registered_reading",
) -> tuple[dict[str, Any], str]:
    """Build a canonical frozen joint roster with `n_groups` independent synthetic groups/specimens."""
    groups: dict[str, Any] = {}
    specimens: dict[str, Any] = {}
    events: dict[str, Any] = {}
    source_aliases: dict[str, str] = {}
    for i in range(1, n_groups + 1):
        gid = f"dg-lab-{i}"
        sid = f"spec-{i}"
        src = f"src-lab-{i}"
        eid = f"evt-{i}"
        groups[gid] = {
            "source_cluster_id": src,
            "release_order_rank": i,
            "weight": "1",
            "expected_events": [eid],
        }
        specimens[sid] = {
            "dependence_group_id": gid,
            "source_cluster_id": src,
            "role": "evaluation_specimen",
            "aliases": [f"spec-alias-{i}"],
            "allowed_revisions": ["rev-1"],
        }
        events[eid] = {
            "specimen_id": sid,
            "dependence_group_id": gid,
            "source_cluster_id": src,
            "role": "evaluation_specimen",
        }
        source_aliases[f"lab-src-alias-{i}"] = src
    roster = {
        "group_completion_rule": group_completion_rule,
        "groups": groups,
        "specimens": specimens,
        "events": events,
        "source_aliases": source_aliases,
    }
    return roster, compute_roster_digest(roster)


def make_synthetic_seal_witness(
    *,
    witnessed_at: str = "2026-12-22T10:33:00Z",
    synthetic: bool = True,
) -> dict[str, Any]:
    return {
        "witness_kind": "synthetic_time_anchor" if synthetic else "external_tsa_anchor",
        "custodian_id": "synthetic-tsa-custodian",
        "evidence_ref": "synthetic://fw78-11/seal-witness-01",
        "commitment_digest": vi.b3_bytes(b"synthetic-seal-witness-01"),
        "witnessed_at": witnessed_at,
        "synthetic": synthetic,
    }


def make_synthetic_blinded_archive_witness(
    *,
    release_ts: str = "2026-12-26T11:00:00Z",
    synthetic: bool = True,
) -> dict[str, Any]:
    return {
        "witness_kind": "synthetic_blinded_archive_escrow" if synthetic else "blinded_archive_escrow",
        "custodian_id": "independent-archive-custodian",
        "evidence_ref": "synthetic://fw78-11/blinded-archive-release-01",
        "commitment_digest": vi.b3_bytes(b"synthetic-blinded-archive-01"),
        "release_ts": release_ts,
        "synthetic": synthetic,
    }


def run_synthetic_family_suite(merkle_root: str) -> list[dict[str, Any]]:
    """Run synthetic honest controls and planted-defect regressions for end-to-end logging."""
    t0 = time.monotonic()
    roster, roster_digest = make_synthetic_roster(9)
    base_design = {
        "comparison_id": "synthetic-family/tm::model_vs_null1",
        "method_key": "melting_onset_temperature_dsc",
        "unit": "K",
        "pressure_band": "101325_Pa",
        "protocol_id": "synth-dsc-10k-min-v1",
        "target_class": "IndependentEndpoint",
        "model_scoring_rule": "IntervalWinklerScore",
        "reference_scoring_rule": "IntervalWinklerScore",
        "loss_level": "9/10",
        "model_prediction": {"kind": "Interval", "level": "0.90", "lo": "290", "hi": "310", "unit": "K"},
        "reference_prediction": {"kind": "Interval", "level": "0.90", "lo": "298", "hi": "302", "unit": "K"},
        "support_bound": "144",
        "alpha": "1/20",
        "bet_fraction": "3/4",
        "ebh_family_size": 1,
        "sealed_at": "2026-12-22T10:32:33Z",
        "evidence_basis": "synthetic_prospective_witnessed",
        "is_synthetic": True,
        "seal_witness": make_synthetic_seal_witness(),
        "merkle_log_root": merkle_root,
        "authorization": {
            "scope": "synthetic_demonstration_only",
            "registration_id": "fw78-11-synth-reg-01",
        },
        "roster": roster,
        "roster_digest": roster_digest,
        "required_conditioning_fields": ["recipe_mass_basis"],
    }

    def _mk_obs(dg: str, sid: str, val: str = "310", **extra: Any) -> dict[str, Any]:
        rec: dict[str, Any] = {
            "dependence_group_id": dg,
            "specimen_id": sid,
            "value": val,
            "method_key": "melting_onset_temperature_dsc",
            "unit": "K",
            "pressure_band": "101325_Pa",
            "protocol_id": "synth-dsc-10k-min-v1",
            "acquisition_ts": "2026-12-25T12:00:00Z",
            "first_access_ts": "2026-12-26T12:00:00Z",
            "receipt_ts": "2026-12-26T12:05:00Z",
            "conditioning_fields_present": ["recipe_mass_basis"],
        }
        rec.update(extra)
        return rec

    # 1. Honest 9 independent synthetic groups at y=310 K -> d=+144 -> fixed=(7/4)^9, zero_first=(7/4)^8.
    obs_9_honest = [_mk_obs(f"dg-lab-{i}", f"spec-{i}", "310") for i in range(1, 10)]
    r_honest = evaluate_registered_comparison(base_design, obs_9_honest, expected_merkle_root=merkle_root)
    want_fixed_9 = _fraction_str(Fraction(7, 4) ** 9)
    want_zero_9 = _fraction_str(Fraction(7, 4) ** 8)

    # 2. Nine-copy spec-1 across 9 different dg-lab labels -> REFUSED FCHEM-GYM-CLUSTER-REUSE, e=1!
    obs_9_swap = [_mk_obs(f"dg-lab-{i}", "spec-1", "310") for i in range(1, 10)]
    r_swap = evaluate_registered_comparison(base_design, obs_9_swap, expected_merkle_root=merkle_root)

    # 3. Original invalid support_bound=25 (before any observation!) -> REFUSED FCHEM-CLM-BOUND-UNPROVEN!
    d_bad25 = dict(
        base_design,
        comparison_id="synthetic-family/tm::invalid_bound_25",
        model_prediction={"kind": "Interval", "level": "0.90", "lo": "298", "hi": "302", "unit": "K"},
        reference_prediction={"kind": "Interval", "level": "0.90", "lo": "290", "hi": "310", "unit": "K"},
        support_bound="25",
    )
    r_bad25 = evaluate_registered_comparison(d_bad25, [], expected_merkle_root=merkle_root)

    # 4. Impossible chronology: 30 Dec acquisition with 26 Dec access & receipt -> REFUSED FCHEM-CLM-SEAL-AFTER-ACQUISITION!
    obs_bad_ts = [
        _mk_obs(
            "dg-lab-1",
            "spec-1",
            "310",
            acquisition_ts="2026-12-30T12:00:00Z",
            first_access_ts="2026-12-26T12:00:00Z",
            receipt_ts="2026-12-26T12:05:00Z",
        )
    ]
    r_bad_ts = evaluate_registered_comparison(base_design, obs_bad_ts, expected_merkle_root=merkle_root)

    # 5. Incomparable registered scoring rules -> REFUSED FCHEM-GYM-SCORE-REPRESENTATION, descriptive 90% preserved!
    d_incomp = dict(
        base_design,
        comparison_id="synthetic-family/tm::model_vs_null0_incompatible",
        reference_scoring_rule="WeightedIntervalScore",
        reference_prediction={
            "kind": "QuantileGrid",
            "levels": ["0.05", "0.25", "0.5", "0.75", "0.95"],
            "values": ["290", "295", "300", "305", "310"],
            "unit": "K",
        },
    )
    r_incomp = evaluate_registered_comparison(d_incomp, obs_9_honest[:2], expected_merkle_root=merkle_root)

    elapsed = max(1, round(1000 * (time.monotonic() - t0)))
    return [
        {
            "stage": "synthetic/honest-9-independent-groups",
            "ok": r_honest["eligible_for_sequential"]
            and r_honest["distinct_dependence_groups"] == 9
            and r_honest["e_value_fixed_bet"] == want_fixed_9
            and r_honest["e_value_predictable"] == want_zero_9
            and r_honest["synthetic_demonstration"] is True,
            "design_digest": compute_design_digest(base_design),
            "fixture_digest": vi.b3_bytes(_canonical_json_bytes(obs_9_honest)),
            "command": "comparison_checker.py check --include-synthetic",
            "expected": f"eligible=True, groups=9, fixed={want_fixed_9}, zero_first={want_zero_9}",
            "actual": f"eligible={r_honest['eligible_for_sequential']}, groups={r_honest['distinct_dependence_groups']}, fixed={r_honest['e_value_fixed_bet']}, zero_first={r_honest['e_value_predictable']}",
            "first_diff": None,
            "exit_code": 0,
            "elapsed_ms": elapsed,
        },
        {
            "stage": "synthetic/regression-9-copy-cross-group-swap-refused",
            "ok": (not r_swap["eligible_for_sequential"])
            and r_swap["e_value_fixed_bet"] == "1"
            and r_swap["e_value_predictable"] == "1"
            and any(r["code"] == "FCHEM-GYM-CLUSTER-REUSE" for r in r_swap["refusals"]),
            "design_digest": compute_design_digest(base_design),
            "fixture_digest": vi.b3_bytes(_canonical_json_bytes(obs_9_swap)),
            "command": "comparison_checker.py check --include-synthetic",
            "expected": "eligible=False, refusal=FCHEM-GYM-CLUSTER-REUSE, fixed=1, zero_first=1",
            "actual": f"eligible={r_swap['eligible_for_sequential']}, codes={sorted({r['code'] for r in r_swap['refusals']})}, fixed={r_swap['e_value_fixed_bet']}, zero_first={r_swap['e_value_predictable']}",
            "first_diff": None,
            "refusal": "FCHEM-GYM-CLUSTER-REUSE",
            "exit_code": 0,
            "elapsed_ms": elapsed,
        },
        {
            "stage": "synthetic/regression-bound-25-refused-before-outcome",
            "ok": (not r_bad25["design_valid"])
            and (not r_bad25["eligible_for_sequential"])
            and r_bad25["support_bound_proof"]["proved_min_support_bound"] == "144"
            and any(r["code"] == "FCHEM-CLM-BOUND-UNPROVEN" for r in r_bad25["refusals"]),
            "design_digest": compute_design_digest(d_bad25),
            "command": "comparison_checker.py check --include-synthetic",
            "expected": "design_valid=False, proved_min_support_bound=144, refusal=FCHEM-CLM-BOUND-UNPROVEN",
            "actual": f"design_valid={r_bad25['design_valid']}, proved_min={r_bad25['support_bound_proof']['proved_min_support_bound']}, codes={[r['code'] for r in r_bad25['refusals']]}",
            "first_diff": None,
            "refusal": "FCHEM-CLM-BOUND-UNPROVEN",
            "exit_code": 0,
            "elapsed_ms": elapsed,
        },
        {
            "stage": "synthetic/regression-impossible-chronology-30dec-vs-26dec",
            "ok": (not r_bad_ts["eligible_for_sequential"])
            and r_bad_ts["e_value_fixed_bet"] == "1"
            and any(r["code"] == "FCHEM-CLM-SEAL-AFTER-ACQUISITION" for r in r_bad_ts["refusals"]),
            "design_digest": compute_design_digest(base_design),
            "fixture_digest": vi.b3_bytes(_canonical_json_bytes(obs_bad_ts)),
            "command": "comparison_checker.py check --include-synthetic",
            "expected": "eligible=False, refusal=FCHEM-CLM-SEAL-AFTER-ACQUISITION",
            "actual": f"eligible={r_bad_ts['eligible_for_sequential']}, codes={sorted({r['code'] for r in r_bad_ts['refusals']})}",
            "first_diff": None,
            "refusal": "FCHEM-CLM-SEAL-AFTER-ACQUISITION",
            "exit_code": 0,
            "elapsed_ms": elapsed,
        },
        {
            "stage": "synthetic/incomparable-rule-refused-descriptive-preserved",
            "ok": (not r_incomp["eligible_for_sequential"])
            and any(r["code"] == "FCHEM-GYM-SCORE-REPRESENTATION" for r in r_incomp["refusals"])
            and len(r_incomp["descriptive_scores"]) == 2,
            "design_digest": compute_design_digest(d_incomp),
            "fixture_digest": vi.b3_bytes(_canonical_json_bytes(obs_9_honest[:2])),
            "command": "comparison_checker.py check --include-synthetic",
            "expected": "eligible=False (FCHEM-GYM-SCORE-REPRESENTATION), descriptive_scores=2",
            "actual": f"eligible={r_incomp['eligible_for_sequential']}, codes={[r['code'] for r in r_incomp['refusals']]}, descriptive_scores={len(r_incomp['descriptive_scores'])}",
            "first_diff": None,
            "refusal": "FCHEM-GYM-SCORE-REPRESENTATION",
            "exit_code": 0,
            "elapsed_ms": elapsed,
        },
    ]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    p_gen = sub.add_parser("generate", help="Generate comparison_spec.toml from immutable FW-78 commitments")
    p_gen.add_argument("--out", type=Path, default=DEFAULT_SPEC_PATH)
    p_gen.add_argument("--log", type=Path, default=None)

    p_chk = sub.add_parser("check", help="Verify immutable seal/log and comparison_spec.toml")
    p_chk.add_argument("--spec", type=Path, default=DEFAULT_SPEC_PATH)
    p_chk.add_argument("--log", type=Path, default=None)
    p_chk.add_argument("--include-synthetic", action="store_true", help="Also run and log synthetic honest & planted-defect suite")
    p_chk.add_argument("--json", action="store_true")

    args = parser.parse_args(argv)
    t0 = time.monotonic()
    rev = _git_rev()
    cat = load_refusal_catalogue()

    try:
        reg = build_comparison_register()
    except (OSError, ValueError) as exc:
        if args.cmd == "check" and args.json:
            print(json.dumps({"ok": False, "errors": [str(exc)], "register": None}, sort_keys=True))
        else:
            print(f"FW-78.11: {exc}", file=sys.stderr)
        return 1

    if args.cmd == "generate":
        args.out.write_text(render_spec_toml(reg), encoding="utf-8")
        spec_b3 = vi.b3_file(args.out)
        if args.log is not None:
            emit_section56_log(
                args.log,
                cases=[
                    {
                        "stage": "generate",
                        "ok": True,
                        "command": "comparison_checker.py generate",
                        "expected": "25 quantities, 12 triples, 42 bodies, 24 pairs, 0 uncatalogued codes",
                        "actual": json.dumps(reg["reconciliation"], sort_keys=True),
                        "first_diff": None,
                        "exit_code": 0,
                        "elapsed_ms": max(1, round(1000 * (time.monotonic() - t0))),
                    }
                ],
                spec_digest=spec_b3,
                checker_digest=vi.b3_file(Path(__file__).resolve()),
                seal_digest=reg["bindings"]["seal_digest"],
                catalogue_digest=cat["digest"],
                git_rev=rev,
            )
        print(f"wrote {args.out} ({spec_b3})")
        return 0

    errors, spec_bytes = _read_checked_spec(args.spec, reg)
    ok = not errors
    elapsed = max(1, round(1000 * (time.monotonic() - t0)))
    log_cases: list[dict[str, Any]] = [
        {
            "stage": "immutable-seal-log-and-spec-check",
            "ok": ok,
            "command": "comparison_checker.py check",
            "expected": "25 quantities, 12 triples (10 direct + 2 conditional), 3 baseline-only, 10 no-forecast, 42 bodies, 24 pairs (12 common-rule), 0 data received",
            "actual": json.dumps(reg["reconciliation"], sort_keys=True) if ok else "; ".join(errors),
            "first_diff": errors[0] if errors else None,
            "exit_code": 0 if ok else 1,
            "elapsed_ms": elapsed,
        },
        {
            "stage": "no-data-result",
            "ok": reg["reconciliation"]["data_received_count"] == 0 and reg["reconciliation"]["sequential_eligible_pairs_in_sealed_42"] == 0,
            "command": "comparison_checker.py check",
            "expected": "data_received=0, sequential_eligible=0, authority=Estimated, sealed-scored (unwitnessed)",
            "actual": reg["reconciliation"]["no_data_result"],
            "first_diff": None,
            "exit_code": 0,
            "elapsed_ms": 1,
        },
    ]
    if args.include_synthetic:
        synth = run_synthetic_family_suite(reg["bindings"]["merkle_log_root"])
        log_cases.extend(synth)
        ok = ok and all(c["ok"] for c in synth)
    if args.log is not None and spec_bytes is not None:
        emit_section56_log(
            args.log,
            cases=log_cases,
            spec_digest=vi.b3_bytes(spec_bytes),
            checker_digest=vi.b3_file(Path(__file__).resolve()),
            seal_digest=reg["bindings"]["seal_digest"],
            catalogue_digest=cat["digest"],
            git_rev=rev,
        )
    if args.json:
        print(json.dumps({"ok": ok, "errors": errors, "register": reg}, indent=2, sort_keys=True))
    else:
        rc = reg["reconciliation"]
        print(
            f"FW-78.11 check (v{CHECKER_VERSION}): {'PASS' if ok else 'FAIL'} "
            f"(quantities={rc['inventory_quantities']}, triples={rc['triples']} "
            f"[direct={rc['direct_triples']}, conditional={rc['conditional_triples']}], "
            f"baseline_only={rc['baseline_only_pairs']}, no_forecast={rc['no_forecast_quantities']}, "
            f"bodies={rc['sealed_bodies']}, offered_pairs={rc['offered_model_comparisons']}, "
            f"common_rule={rc['common_registered_loss_pairs']}, sequential_eligible={rc['sequential_eligible_pairs_in_sealed_42']})"
        )
        for e in errors:
            print(f"  ERROR: {e}", file=sys.stderr)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
