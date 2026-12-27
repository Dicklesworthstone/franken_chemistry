"""Compare melting forecasts to reports or to measurements of one declared specimen and event."""

import re
from copy import deepcopy
from decimal import ROUND_CEILING, ROUND_FLOOR, Decimal, localcontext

from joint import identifier
from thermal_crystal import chain
from thermal_estimates import check, report

MATCH = (
    "Link the lot, composition assay, identified solid, thermal history and protocol. "
    "Measure the same endpoint at the same pressure and identify each run. "
    "Use reported mode for a catalogue or an unassigned range."
)
EVENTS = ("equilibrium_fusion", "solid_transition", "dsc_onset", "dsc_peak", "dsc_end", "clear_melt")
RECORD = {"id", "smiles", "span_K"}


def _decimal(value):
    check(
        isinstance(value, str) and re.fullmatch(r"[0-9]{1,3}(?:\.[0-9]{1,18})?", value),
        "expected a decimal string in K",
        "Use decimal strings with up to 18 places, without exponents.",
    )
    return Decimal(value)


def _span(row):
    values = row["span_K"]
    check(isinstance(values, list) and len(values) == 2, "expected two temperature endpoints in K")
    a, b = map(_decimal, values)
    check(
        150 <= a <= b <= 500,
        "unordered or out-of-range temperature endpoints",
        "Supply both endpoints in increasing order from 150 to 500 K. Repeat the value for a point.",
    )
    return a, b


def _known(value):
    return identifier(value) and value.casefold() not in ("?", "-", "unknown", "none", "n/a", "unspecified")


def _target(t):
    fields = {"lot", "assay", "phase", "history", "protocol"}
    check(
        isinstance(t, dict)
        and t.keys() == fields | {"endpoint", "pressure_Pa"}
        and all(_known(t[k]) for k in fields)
        and t["endpoint"] in EVENTS
        and type(t["pressure_Pa"]) is int
        and 0 < t["pressure_Pa"] <= 10**12,
        "incomplete specimen or event",
        MATCH,
    )


def _outward_span(interval):
    """Never narrow a phase interval when converting binary endpoints to the decimal input grid."""
    values = []
    with localcontext() as ctx:
        ctx.prec = 32
        for endpoint, direction in zip(interval, (ROUND_FLOOR, ROUND_CEILING), strict=True):
            x = Decimal.from_float(endpoint).quantize(Decimal("1e-18"), rounding=direction)
            values.append(format(x, "f").rstrip("0").rstrip("."))
    return values


def compare_estimate(smiles, estimate, comparison):
    """Use the computed temperature verbatim. A homolog estimate has no specimen or event."""
    check(isinstance(comparison, dict), "expected a comparison object", MATCH)
    fields = {"id", "basis", "observations", "tolerance_K"}
    matched = comparison.get("basis") == "matched"
    if matched:
        fields.add("target")
    check(comparison.keys() == fields, "unexpected or missing comparison fields", MATCH)
    phase_result = "tm_interval_K" in estimate
    if phase_result:
        span = _outward_span(estimate["tm_interval_K"])
    else:
        # This is the published point, not the stress range of the reference measurements.
        span = [str(estimate["tm_K"])] * 2
    forecast = {"id": comparison["id"], "smiles": smiles, "span_K": span}
    if matched:
        target = comparison["target"]
        _target(target)
        check(
            phase_result
            and target["endpoint"] == "equilibrium_fusion"
            and target["pressure_Pa"] == estimate["pressure_Pa"]
            and estimate["possible_last_solids"] == [target["phase"]],
            "the calculation does not resolve that equilibrium event, pressure and unique last solid",
            "Use phase data at the measured pressure and identify the last solid. "
            "Use reported mode for homolog estimates or other events.",
        )
        forecast["target"] = target
    return _compare(
        computed=True,
        basis=comparison["basis"],
        forecast=forecast,
        observations=comparison["observations"],
        tolerance_K=comparison["tolerance_K"],
    )


def melting_comparison(*, basis, forecast, observations, tolerance_K):
    return _compare(computed=False, basis=basis, forecast=forecast,
                    observations=observations, tolerance_K=tolerance_K)


def _compare(*, computed, basis, forecast, observations, tolerance_K):
    """Closed intervals with inclusive tolerance. Never pool observations or reward a wider prediction."""
    check(basis in ("reported", "matched"), "choose reported or matched comparison", MATCH)
    matched = basis == "matched"
    fields = RECORD | {"target"} if matched else RECORD
    check(
        isinstance(forecast, dict) and forecast.keys() == fields and _known(forecast["id"]),
        "invalid forecast identity or target",
        MATCH,
    )
    # Keep the standalone forecast domain. A computed result has already
    # passed its own phase-data or homolog checks, including exploratory mode.
    if computed:
        check(_known(forecast["smiles"]), "missing substance identity", MATCH)
    else:
        chain(forecast["smiles"])
    if matched:
        _target(forecast["target"])
    check(
        isinstance(observations, list) and 1 <= len(observations) <= 1024,
        "supply 1–1024 observations, including conflicting reports",
    )
    tol = _decimal(tolerance_K)
    check(tol <= 350, "tolerance exceeds the temperature domain")
    p, q = _span(forecast)
    ids, runs = {forecast["id"]}, set()
    rows, lows, highs = [], [], []
    with localcontext() as ctx:
        ctx.prec = 32  # At most 21 input digits, one subtraction, and a possible factor 1/2.
        for row in observations:
            expected = fields | ({"kind", "run"} if matched else {"kind"})
            check(
                isinstance(row, dict)
                and row.keys() == expected
                and row["smiles"] == forecast["smiles"]
                and _known(row["id"])
                and row["id"] not in ids,
                "different molecule, repeated or missing record",
                MATCH,
            )
            ids.add(row["id"])
            a, b = _span(row)
            if matched:
                _target(row["target"])
                check(
                    row["kind"] == "measurement" and row["target"] == forecast["target"],
                    "specimen or event differs from forecast",
                    MATCH,
                )
                check(
                    _known(row["run"]) and row["run"] not in runs,
                    "missing or repeated measurement run",
                    MATCH,
                )
                runs.add(row["run"])
            else:
                check(
                    row["kind"] == ("reported_point" if a == b else "reported_range"),
                    "report type and endpoints disagree",
                    MATCH,
                )
            lo, hi = p - b, q - a
            if -tol <= lo and hi <= tol:
                verdict = "all_within"
            elif lo > tol or hi < -tol:
                verdict = "none_within"
            else:
                verdict = "unresolved"
            rows.append(
                dict(deepcopy(row), signed_error_K=[format(lo, "f"), format(hi, "f")], verdict=verdict)
            )
            lows.append(a)
            highs.append(b)
        # This intersection is about a hypothetical point, not an estimator or an uncertainty band.
        low, high = min(lows), max(highs)
        left, right = high - tol, low + tol
        feasible = [format(left, "f"), format(right, "f")] if left <= right else None
        # Disjoint reports can all miss even when the forecast lies inside their convex hull.
        outcomes = {r["verdict"] for r in rows}
        return report(
            basis=basis,
            forecast=deepcopy(forecast),
            tolerance_K=tolerance_K,
            observations=rows,
            verdict=next(iter(outcomes)) if len(outcomes) == 1 else "unresolved",
            point_cover_K=feasible,
            minimum_worst_error_K=format((high - low) / 2, "f"),
            limits=(
                "Conditional on supplied identities and measurement records. No independent authentication."
                if matched
                else "Reported values only. No specimen, endpoint or uncertainty inferred."
            ),
        )
