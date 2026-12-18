"""Cross-check the numerical phase, path and history decisions on independent analytic cases."""

import sys
from fractions import Fraction as F
from math import fsum, prod
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_decision as decision
import route_observables as obs
import route_paths as paths
import route_stability as solver
import test_route_decision as fixture
from thermal_estimates import DomainError, check, report

FIX = "Reconcile the Gibbs derivative, full phase list, mass balance and both endpoint histories."
K = 9000
T = obs.STAR


def validate(r):
    check(
        isinstance(r, dict)
        and r.get("colour") == "Estimated"
        and r.get("grants") == []
        and r.get("admitted") is False,
        "unexpected scientific authority",
        FIX,
    )
    return r


def path(reverse):
    req = paths.example(reverse)
    req["anchor"]["g"]["value"] = str(F(K) * F(".45") ** 2 * F(".1"))
    for key, leg in req["tracks"].items():
        for corner, value in zip(key, leg["readings"], strict=True):
            r, z = map(F, req["vertices"][corner])
            x = ((1 - z) * r, (1 - z) * (1 - r), z)
            expected = (
                K * (1 - z) * z * (1 - 2 * r) if leg["direction"] == "M-T" else K * prod(x[:2]) * (1 - 2 * z)
            )
            mu = obs.twins.shifts(tuple(map(float, x)), T, entropy=K)[2]
            check(
                abs((mu[0] - mu[1] if leg["direction"] == "M-T" else mu[2]) - float(expected)) < 1e-9,
                "partial potential mismatch",
                FIX,
            )
            value["value"] = str(expected)
    f = validate(paths.freeze(req))
    for corner, point in req["vertices"].items():
        r, z = map(F, point)
        check(f["g"][corner] == [str(K * r * (1 - r) * z * (1 - z) ** 2)] * 2, "nonintegrable cubic", FIX)
    return f


def derivatives():
    check(K < 4 * solver.RT, "missing sufficient convexity margin", FIX)
    x = obs.twins.composition(obs.MOLES)
    results = {}
    for name, terms in (("entropy", {"entropy": K}), ("heat", {"heat": 10000})):
        g, h, mu = obs.twins.shifts(x, T, **terms)
        check(abs(fsum(v * m for v, m in zip(x, mu, strict=True)) - g) < 1e-10, "Euler failure", FIX)
        for i in range(3):
            n = list(x)
            n[i] = 0
            check(obs.twins.shifts(n, T, **terms)[0] == 0, "binary leak", FIX)

            # Differentiate total G at fixed amounts of the other two species.
            def extensive(step, i=i, name=name):
                v = list(x)
                v[i] += step
                return (K if name == "entropy" else 0) * prod(v) / sum(v) ** 2

            check(abs((extensive(1e-6) - extensive(-1e-6)) / 2e-6 - mu[i]) < 1e-6, "mole derivative failure", FIX)
        check(
            (h == 0 and 140 - mu[1] < 0) if name == "entropy" else (h > 0 and g == 0 and not any(mu)),
            "incorrect sign or hidden heat",
            FIX,
        )
        results[name] = {"g_J_mol": g, "h_J_mol": h, "mu_J_mol": mu, "illustrative_margin_J_mol": 140 - mu[1]}
    return results


def histories():
    packet = decision.endpoint.support.illustration()
    sample = fixture.case(packet)
    plan = decision.history.schedule(decision.BATH, sample["nonce"])
    roster = plan["private"]["key"]
    results = {}
    for case, status in (
        ("clear", "no_detection_within_limits"),
        ("crystal", "rejected"),
        ("seed", "unresolved"),
        ("noise", "unresolved"),
        ("late", "unresolved"),
        ("hysteresis", "rejected"),
    ):
        req = fixture.case(packet, "3:2" if case == "crystal" else "below_detection")
        records = req["screen"]["history"]["records"]
        unit = next(r for r in records if roster[r["unit"]]["control"] == "3:2")
        last = unit["samples"][-2:]
        if case == "seed":
            for item in last:
                item.update(pxrd="3:2", polymorph="pattern-1", microscopy="solid", crystal_g=["0.008", "0.011"])
        elif case == "noise":
            for item in last:
                item.update(pxrd="1:3", polymorph="noise")
        elif case == "late":
            last[1]["heat_J_g"] = ["5"] * 2
        elif case == "hysteresis":
            other = decision.history.example(plan, "1:3")
            by_id = {r["unit"]: r for r in other["records"]}
            for i, r in enumerate(records):
                if roster[r["unit"]]["history"] == "warm_to_cold":
                    records[i] = by_id[r["unit"]]
        f = validate(decision.freeze(packet, req))
        phase = validate(f["phase"])
        check(
            phase["single_liquid"] == status and bool(f["forecast"]) == (case == "clear"), "plateau promoted", FIX
        )
        results[case] = {
            "attempted": phase["attempted"],
            "persistent": len(phase["persistent_units"]),
            "unresolved": len(phase["unresolved_units"]),
            "liquid": status,
            "stop": f["stop"],
            "histories_sha256": phase["histories_sha256"],
        }
    check(results["hysteresis"]["persistent"] == 48, "lost one direction", FIX)
    return results


def replay():
    forward, reverse = path(False), path(True)
    check(forward["g"]["C"] == reverse["g"]["C"], "orientation dependence", FIX)
    stability = validate(solver.controls())
    rows = stability["controls"]
    for row in rows.values():
        validate(row)
    check(
        rows["stable"]["status"] == "conditional support"
        and rows["mixed"]["witness"]["phase"] == "3:2"
        and rows["remote"]["witness"]["phase"] == solver.LIQ
        and rows["unknown"]["stop"]
        and rows["cutoff"]["stop"],
        "missed phase challenge",
        FIX,
    )
    card = solver.phases.example()["rows"]["3:2"]["card"]
    card["unit"] = "J/mol_constituent"
    try:
        solver.phases.normalize(card)
    except DomainError as exc:
        check(exc.detail["cause"] == "inconsistent molar basis", "unexpected formula error", FIX)
        rejected = exc.detail
    else:
        raise DomainError("accepted factor-of-five error", FIX)
    return report(
        scope="distinct synthetic stress cases only",
        paths=[forward, reverse],
        derivatives=derivatives(),
        sufficient_limit_J_mol=str(4 * solver.RT),
        histories=histories(),
        stability=stability,
        formula_refusal=rejected,
        physical_use=stability["physical"]["stop"],
    )


if __name__ == "__main__":

    def main():
        check(len(sys.argv) == 1, "expected no arguments", FIX)
        return replay()

    decision.trial.run(main)
