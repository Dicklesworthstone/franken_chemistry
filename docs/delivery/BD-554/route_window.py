"""Carrier activity ratios to preparation heat differences over a reciprocal-temperature window."""

import sys
from fractions import Fraction as F
from hashlib import sha256
from math import fsum, log1p
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_score as score
import route_headspace as h
from route_headspace import COLD, WARM, history, ledger, num
from thermal_estimates import DomainError, check, report

FIX = (
    "Confirm matched pure crystals, excess solid and a connected equilibrium path with no reaction. " + h.FALLBACK
)
THERMAL = "Integrate independent preparation calorimetry on the same reciprocal-temperature intervals with bounded interpolation."


def verify_beds(panel, evidence, inventory):
    rows = panel["rows"]
    check(
        isinstance(evidence, dict) and set(evidence) == {v["event"] for v in rows}, "missing endpoint assays", FIX
    )
    witnesses = set()
    for row in rows:
        bed = row["arm"]
        e = evidence[row["event"]]
        check(
            isinstance(e, dict)
            and set(e)
            == {
                "assay",
                "specimen",
                "arm",
                "phase",
                "K",
                "P_Pa",
                "form",
                "x_solute_upper",
                "closed_inventory",
                "loss_correction_included",
                "reaction",
                "same_dry_form",
                "pure_carrier_liquid",
            }
            and ledger.identifier(e["assay"])
            and e["assay"] not in witnesses
            and e["assay"] not in evidence
            and all(e[k] == row[k] for k in ("specimen", "arm", "phase", "K"))
            and num(e["P_Pa"]) == num(row["P_Pa"])
            and e["form"] == panel["forms"][bed]
            and e["closed_inventory"] is True
            and e["loss_correction_included"] is True
            and e["reaction"] is False
            and e["same_dry_form"] is True
            and (bed != "C" or e["pure_carrier_liquid"] is True),
            "unmatched dose, history, phase or reaction",
            FIX,
        )
        witnesses.add(e["assay"])
        if bed == "C":
            check(e["x_solute_upper"] is None, "pure carrier contains solute", FIX)
            continue
        i = 1 if bed == "M" else 2
        n = F(inventory["menthol_g" if i == 1 else "thymol_g"]) / F(str(ledger.trial.MASS[i]))
        c = F(inventory["total_carrier_g"]) / h.C_MASS
        x = num(e["x_solute_upper"])
        check(0 < x < n / (n + c), "excess solid unconfirmed", FIX)


def freeze(request):
    check(
        isinstance(request, dict)
        and set(request)
        == {
            "headspace",
            "assays",
            "MTC_g",
            "connected_G_over_T",
            "common_final_state",
            "corrected_work",
            "transitions_K",
            "thermal_control",
        },
        "missing path or outcome supplied early",
        FIX,
    )
    panel = request["headspace"]
    gas = h.assess(panel)
    if gas["stop"]:
        return report(scope="unsupported heat contrast", stop=gas["stop"], headspace=gas)
    inventory = h.inv.inventory()
    expected = [F(inventory[k]) for k in ("menthol_g", "thymol_g", "total_carrier_g")]
    check(
        isinstance(request["MTC_g"], list)
        and list(map(num, request["MTC_g"])) == expected
        and request["connected_G_over_T"] is True
        and request["common_final_state"] is True
        and request["corrected_work"] is True,
        "incompatible path or work basis",
        FIX,
    )
    verify_beds(panel, request["assays"], inventory)
    hold = request["thermal_control"]
    seen = {r[k] for r in panel["rows"] for k in ("specimen", "event", "calibration")}
    seen.update(r["assay"] for r in request["assays"].values())
    check(ledger.identifier(hold) and hold not in seen, "thermal comparison not disjoint", THERMAL)
    jumps = request["transitions_K"]
    check(isinstance(jumps, list) and len(jumps) <= 16, "unresolved path breaks", FIX)
    temps = [WARM, *jumps, COLD]
    kelvin = list(map(num, temps))
    check(
        min(kelvin) > 0 and kelvin == sorted(set(kelvin), reverse=True),
        "reversed or repeated reciprocal temperature",
        FIX,
    )
    us = [1 / t for t in kelvin]
    lo, hi = (F(x) * F(gas["coefficient_J_g"]) for x in gas["log_ratio"]["interval"])
    first, second = gas["pair"]
    result = report(
        scope="conditional reciprocal-temperature average only",
        origin=gas["origin"],
        order="q_" + second + " minus q_" + first,
        headspace=gas,
        pressure_Pa="101000",
        inputs_sha256=history.digest(request),
        issued_sha256=inventory["reports_sha256"],
        code_sha256={
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (__file__, h.__file__, ledger.__file__)
        },
        knots_K=temps,
        knots_inverse_K=list(map(str, us)),
        undefined_at_K=jumps.copy(),
        point_heat=None,
        mean_J_active_g=[str(lo), str(hi)],
        sign="positive" if lo > 0 else "negative" if hi < 0 else "zero" if lo == hi == 0 else "unresolved",
        thermal_control=hold,
        independent_comparison=DomainError("thermal data pending", THERMAL).detail,
        stop=None,
    )
    return dict(result, commitment=history.digest(result))


def compare(request, commitment, release):
    f = freeze(request)
    check(not f["stop"] and f["commitment"] == commitment, "changed prediction", THERMAL)
    knots = f["knots_K"]
    check(
        isinstance(release, dict)
        and set(release)
        == {
            "origin",
            "specimen",
            "order",
            "pressure_Pa",
            "MTC_g",
            "unit",
            "segments",
            "forms",
            "corrected_work",
            "independent_preparation",
        }
        and release["origin"] == f["origin"]
        and release["specimen"] == f["thermal_control"]
        and release["order"] == f["order"]
        and release["pressure_Pa"] == f["pressure_Pa"]
        and release["forms"] == request["headspace"]["forms"]
        and release["MTC_g"] == request["MTC_g"]
        and release["unit"] == "J/active_g"
        and release["corrected_work"] is True
        and release["independent_preparation"] is True
        and isinstance(release["segments"], list)
        and len(release["segments"]) == len(knots) - 1,
        "mismatched thermal comparison",
        THERMAL,
    )
    values = [F(), F()]
    for j, row in enumerate(release["segments"]):
        check(
            isinstance(row, dict)
            and set(row) == {"from_K", "to_K", "left", "right", "remainder"}
            and [row["from_K"], row["to_K"]] == knots[j : j + 2],
            "wrong temperature support",
            THERMAL,
        )
        left, right = row["left"], row["right"]
        check(
            all(isinstance(x, list) and len(x) == 2 and num(x[0]) <= num(x[1]) for x in (left, right)),
            "missing one-sided heat",
            THERMAL,
        )
        radius = num(row["remainder"])
        check(radius >= 0, "unbounded interpolation", THERMAL)
        weight = (1 / F(knots[j + 1]) - 1 / F(knots[j])) / h.DU
        for i in (0, 1):
            values[i] += weight * ((num(left[i]) + num(right[i])) / 2 + (2 * i - 1) * radius)
    lo, hi = map(F, f["mean_J_active_g"])
    residual = values[0] - hi, values[1] - lo
    compatible = residual[0] <= 0 <= residual[1]
    resolved = max(map(abs, residual)) < F(f["headspace"]["budget_J_g"])
    return report(
        scope=f["scope"],
        origin=f["origin"],
        order=f["order"],
        commitment=commitment,
        release_sha256=history.digest(release),
        thermal_J_active_g=list(map(str, values)),
        prediction_J_active_g=f["mean_J_active_g"],
        residual_J_active_g=list(map(str, residual)),
        compatible=compatible,
        within_budget=resolved,
        stop=None
        if compatible and resolved
        else DomainError(
            "disjoint heat contrast" if not compatible else "unresolved thermal residual", THERMAL
        ).detail,
        independent_validation="pending",
    )


def ideal(cards):
    """Exposed arithmetic only. Integrate dissolution enthalpies without computing a final ternary."""
    inv = h.inv.inventory()
    n_c = float(F(inv["total_carrier_g"]) / h.C_MASS)
    u0, u1 = 1 / float(WARM), 1 / float(COLD)

    def parts(u):
        T = 1 / u
        check(cards[3].at(T)[0] > 1, "pure carrier is not liquid", FIX)
        results = []
        for i, key in ((1, "menthol_g"), (2, "thymol_g")):
            x, heat = cards[i].at(T)
            n = float(F(inv[key])) / cards[i].g_mol
            check(0 < x < n / (n + n_c), "exhausted ideal bed", FIX)
            results.append((log1p(-x), n_c * x / (1 - x) * heat / 100))
        return tuple(a - b for a, b in zip(*results, strict=True))

    predicted = float(h.factor()) * (parts(u1)[0] - parts(u0)[0])
    n = 2048
    heat = fsum(
        (1 if j in (0, n) else 4 if j % 2 else 2) * parts(u0 + j * (u1 - u0) / n)[1] for j in range(n + 1)
    ) / (3 * n)
    check(abs(predicted - heat) < 1e-8, "ideal route identity failed", FIX)
    return report(
        scope="ideal arithmetic only",
        order="q_T minus q_M",
        endpoint_J_g=predicted,
        integral_J_g=heat,
        panels=n,
        absolute_difference_J_g=abs(predicted - heat),
        independent_comparison=DomainError("no physical thermal release", THERMAL).detail,
    )


def main():
    if sys.argv[1:] == ["--ideal"]:
        return dict(ideal(ledger.trial.pure(score.fusion())), exposed_fusion_sha256=ledger.trial.FUSION)
    data = h.io.read()
    if set(data) == {"request", "commitment", "release"}:
        return compare(**data)
    return freeze(data)


if __name__ == "__main__":
    ledger.trial.run(main)
