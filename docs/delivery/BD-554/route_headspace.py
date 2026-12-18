"""Four carrier-specific vapor measurements. Conditional instrument feasibility, never a point heat."""

import sys
from decimal import Decimal, localcontext
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import melt_window as mw
import route_baseline as io
import route_history as history
import route_inventory as inv
import route_uncertainty as ledger
from thermal_estimates import DomainError, check, report

COLD, WARM = map(str, (ledger.trial.TEMPS[0], ledger.trial.TEMPS[-1]))
R = F(str(mw.R))
C_MASS = F(str(ledger.trial.MASS[3]))
DU = 1 / F(COLD) - 1 / F(WARM)
FALLBACK = "Measure matched isothermal binary preparation heats with the same dry forms and carrier inventory."
FIX = (
    "Resolve carrier-specific fugacity, gas composition, matrix drift, water, depletion and branch evidence. "
    + FALLBACK
)
ARMS = ("M", "T", "C")
num = ledger.number


def factor():
    data = inv.inventory()
    return F(data["total_carrier_g"]) * R / (C_MASS * F(data["active_fill_g"]) * DU)


def limits(A, budget):
    """Display sensitivities only. Acceptance uses the outward log enclosure."""
    with localcontext() as ctx:
        ctx.prec = 36
        r = budget / A
        threshold = (Decimal(r.numerator) / Decimal(r.denominator)).exp()
        root = threshold.sqrt()
        return {"ratio_factor": str(threshold), "individual_fraction": str((root - 1) / (root + 1))}


def convert(row, pair, forms, scale):
    check(
        isinstance(row, dict)
        and set(row)
        == {
            "arm",
            "K",
            "event",
            "specimen",
            "method",
            "calibration",
            "form",
            "phase",
            "equilibrated",
            "gas_y",
            "P_Pa",
            "standard_Pa",
            "phi_C",
            "Z",
            "volume_mL",
            "sorbed_g",
            "water_g",
            "loss_upper_g",
            "correction_Pa",
            "bounds_include_matrix_and_loss",
            "lod_Pa",
            "individual_Pa",
            "offset_Pa",
            "gain",
            "censored",
        },
        "unknown or missing calibration fields",
        FIX,
    )
    arm, k = row["arm"], row["K"]
    check(
        arm in pair
        and k in (COLD, WARM)
        and row["equilibrated"] is True
        and row["form"] == forms[arm]
        and row["phase"] == ("pure_liquid" if arm == "C" else "excess_crystal_and_saturated_liquid")
        and row["method"] == "calibrated_1_decanol"
        and ledger.identifier(row["calibration"])
        and row["bounds_include_matrix_and_loss"] is True,
        "unsupported assay or phase",
        FIX,
    )
    check(row["censored"] is False, "censored carrier response", FIX)
    gas = row["gas_y"]
    check(isinstance(gas, dict) and set(gas) == {"M", "T", "C", "water", "inert"}, "incomplete gas analysis", FIX)
    y = {key: num(x) for key, x in gas.items()}
    p, standard, phi, z, volume, sorbed, water, loss, lod = (
        num(row[x])
        for x in (
            "P_Pa",
            "standard_Pa",
            "phi_C",
            "Z",
            "volume_mL",
            "sorbed_g",
            "water_g",
            "loss_upper_g",
            "lod_Pa",
        )
    )
    check(
        p == 101000
        and standard == 100000
        and min(phi, z, volume, lod) > 0
        and min(sorbed, water) >= 0
        and min(y.values()) >= 0
        and sum(y.values()) == 1
        and y["C"] > 0
        and all(y[a] == 0 for a in ("M", "T") if a != arm)
        and (arm != "C" or water == y["water"] == 0),
        "inconsistent matrix, pressure, gas or standard",
        FIX,
    )
    vapor = y["C"] * p * volume * C_MASS / (10**6 * z * R * F(k))
    check(vapor + sorbed <= loss <= F("0.001") and water <= F("0.002"), "uncovered loss or water", FIX)
    value = y["C"] * p * phi + num(row["correction_Pa"])
    check(value > 0, "nonpositive corrected fugacity", FIX)
    # The existing uncertainty ledger uses M and T as the first and second slots.
    slot = ("M" if arm == pair[0] else "T") + ("_cold" if k == COLD else "_warm")
    event = {
        "role": slot,
        "event": row["event"],
        "specimen": row["specimen"],
        "unit": "Pa",
        "value": value,
        "individual": row["individual_Pa"],
        "gain": row["gain"],
        "offset": row["offset_Pa"],
        "censored": False,
    }
    return event, {
        "arm": arm,
        "K": k,
        "nominal_Pa": str(value),
        "lod_Pa": str(lod),
        "vapor_g": str(vapor),
        "common_scale_low": str(1 - scale),
        "loss_upper_g": str(loss),
        "calibration": row["calibration"],
    }


def qualify(request):
    check(
        isinstance(request, dict)
        and set(request) == {"origin", "pair", "forms", "rows", "budget_J_g", "common_relative_scale", "support"}
        and request["origin"] in ("synthetic", "observed")
        and request["support"] == "simultaneous_box",
        "unsupported calibration panel",
        FIX,
    )
    pair, forms, rows = request["pair"], request["forms"], request["rows"]
    check(
        isinstance(pair, list)
        and len(pair) == 2
        and all(k in ARMS for k in pair)
        and pair[0] != pair[1]
        and isinstance(forms, dict)
        and set(forms) == set(pair)
        and all(map(ledger.identifier, forms.values()))
        and isinstance(rows, list)
        and len(rows) == 4,
        "expected two arms at two temperatures",
        FIX,
    )
    A = factor()
    budget = num(request["budget_J_g"])
    scale = num(request["common_relative_scale"])
    check(0 < budget <= 100 and 0 <= scale < 1, "invalid error budget", FIX)
    events = []
    log = {}
    owners = {}
    for row in rows:
        try:
            event, info = convert(row, pair, forms, scale)
            specimen = event["specimen"]
            check(
                ledger.identifier(specimen) and owners.setdefault(specimen, row["arm"]) == row["arm"],
                "specimen crosses arms",
                FIX,
            )
            log[event["role"]] = info
            events.append(event)
        except DomainError as exc:
            raise DomainError(str(exc), FIX) from exc
    check(
        not scale or len({row["calibration"] for row in rows}) == 1,
        "shared scale spans different calibration records",
        FIX,
    )
    panel = {"operation": "log_ratio", "support": "simultaneous_box", "rows": events}
    try:
        terms = ledger.read_events("log_ratio", events)
        evaluated = ledger.evaluate(panel)
    except DomainError as exc:
        raise DomainError(str(exc), FIX) from exc
    for slot, term in terms.items():
        low = ledger.bounds(term)[0] * (1 - scale)
        check(low > F(log[slot]["lod_Pa"]), "carrier interval reaches detection limit", FIX)
        log[slot]["minimum_Pa"] = str(low)
    lo, hi = map(F, evaluated["interval"])
    nominal = F(evaluated["subtracted_factor"])
    l, h = (F(ledger.log_bound(nominal, x)) for x in (False, True))
    worst = A * max(h - lo, hi - l)
    # Full multiplicative calibration applies after additive corrections and cancels exactly.
    return report(
        scope="conditional headspace precision only",
        origin=request["origin"],
        pair=pair.copy(),
        attempted=4,
        measurements=log,
        formulation=inv.inventory()["formulation_id"],
        source_sha256=history.digest(request),
        coefficient_J_g=str(A),
        budget_J_g=str(budget),
        absolute_error_bound_J_g=str(worst),
        minimum_reduction_J_g=str(max(F(), worst - budget)),
        standalone=limits(A, budget),
        residual_precision=limits(A, max(F(0), budget - worst)),
        log_ratio=evaluated,
        stop=None if worst < budget else DomainError("insufficient headspace precision", FALLBACK).detail,
    )


def assess(request):
    try:
        return qualify(request)
    except DomainError as exc:
        rows = request.get("rows") if isinstance(request, dict) else None
        attempts = rows if isinstance(rows, list) else []
        return report(
            scope="unresolved headspace",
            attempted=len(attempts),
            scheduled=4,
            detection=[
                {k: row.get(k) for k in ("event", "lod_Pa", "censored")}
                for row in attempts
                if isinstance(row, dict)
            ],
            stop=DomainError(str(exc), FIX).detail,
        )


def main():
    return assess(io.read())


if __name__ == "__main__":
    ledger.trial.run(main)
