"""Replay full-counterpoise energies and score transfer from 36 to 92 spatial orbitals."""

import hashlib
import json
import math
import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fluid
import score
import triple
from study import check, number, read_json, refusal, report


def recover(data, plan):
    check(len(plan["jobs"]) == 19, "wrong triple-zeta schedule")
    return recover_jobs(data, plan, triple.LOCK, "fchem.h2.triple.v1")


def recover_jobs(data, plan, lock, schema):
    check(
        data["schema"] == schema
        and data["lock"] == score.DIAGNOSTICS[lock]
        and data["colour"] == "Estimated"
        and data["admitted"] is False
        and data["grants"] == []
        and data["post_reveal"] is True
        and data["numerical_only"] is True
        and data["writes_to_chemdb"] is False
        and data["pyscf"] == plan["pyscf"]
        and all(type(data[k]) is int and data[k] == plan[k] for k in ("workers", "blas_threads"))
        and type(data["prior_charge_s"]) is int
        and data["prior_charge_s"] >= 0
        and number(data["elapsed_s"])
        and 0 < data["elapsed_s"] < plan["max_s"] - data["prior_charge_s"]
        and isinstance(data["rows"], list)
        and len(data["rows"]) == len(plan["jobs"]),
        "incompatible triple-zeta calculation",
    )
    factor = plan["hartree_K"]
    limit = plan["limits"]
    previous = score.load_diagnostic("H2.excitation-score.json")
    err = symmetry = recovered = ratio = repeat = 0.0
    ref = 1.0
    peak = 0
    elapsed = Fraction()
    primary_ok = True
    interactions = {}
    seen = set()
    checked_symmetry = False
    for line, job in zip(data["rows"], plan["jobs"], strict=True):
        key, i, r = job
        check(
            key in triple.MODES
            and type(i) is int
            and 0 <= i < len(plan["orientations"])
            and number(r)
            and r in previous["r_A"]
            and line["job"] == job
            and type(line["job"][1]) is int
            and number(line["job"][2])
            and tuple(job) not in interactions
            and isinstance(line["hartree"], list)
            and len(line["hartree"]) == 3
            and number(line["wall_s"])
            and line["wall_s"] > 0
            and number(line["peak_MiB"])
            and peak <= line["peak_MiB"] < plan["max_MiB"]
            and line["peak_MiB"] > 0,
            "wrong geometry, order, fragments or cost",
        )
        peak = line["peak_MiB"]
        # Sum the reported durations exactly. Rounded partial sums can either
        # hide an overlap or invent one near the end of a long schedule.
        elapsed += Fraction(line["wall_s"])
        seen.add(key)
        basis, profile = triple.MODES[key]
        tol = plan["tolerances"][profile][-1]
        for f, n in zip(line["hartree"], (2, 2, 4), strict=True):
            e = f["energies"]
            check(
                type(f["electrons"]) is int
                and f["electrons"] == n
                and type(f["orbitals"]) is int
                and f["orbitals"] == plan["orbitals"][basis]
                and isinstance(e, list)
                and len(e) == 4
                and all(number(x) and x < 0 for x in e)
                and e[2] <= e[1] < e[0]
                and e[3] < e[0]
                and (n == 4 or e[1] == e[2])
                and all(number(f[k]) and f[k] >= 0 for k in ("residual", "independent", "reference"))
                and 0 < f["reference"] <= 1
                and (f["calls"] is None if n == 2 else type(f["calls"]) is int and 1 <= f["calls"] <= 55),
                "invalid electronic state",
            )
            # triple.fragment requires the primary solve to reach tol itself.
            # Only the independently recomputed residual gets the allowance.
            primary_ok = primary_ok and f["residual"] <= tol
            ratio = max(ratio, f["residual"] / tol, f["independent"] / tol)
            ref = min(ref, f["reference"])
            if n == 2:
                err = max(err, abs(e[3] - e[1]) * factor)
        a, b, d = [x["energies"] for x in line["hartree"]]
        if plan["orientations"][i][0] == plan["orientations"][i][1]:
            checked_symmetry = True
            symmetry = max(symmetry, max(abs(x - y) * factor for x, y in zip(a, b, strict=True)))
        values = [math.fsum((z, -x, -y)) * factor for x, y, z in zip(a, b, d, strict=True)]
        interactions[tuple(job)] = values
        if key == "dz":
            control = previous["interaction_K"][i][previous["r_A"].index(r)]
            recovered = max(
                recovered,
                max(abs(value - control[j]) for j, value in zip((4, 6, 7, 8), values, strict=True)),
            )
        if profile == "tight":
            check((basis, i, r) in interactions, "repeat has no matching earlier calculation")
            original = interactions[basis, i, r]
            repeat = max(repeat, max(abs(x - y) for x, y in zip(values, original, strict=True)))
    check({"dz", "tz", "tight"} <= seen and checked_symmetry, "missing electronic control")
    check(elapsed <= data["elapsed_s"], "fragment timing exceeds the run for sequential dispatch")
    checks = {
        "residual": primary_ok and ratio <= limit["residual_factor"],
        "monomer": err <= limit["ghost_K"],
        "symmetry": symmetry <= limit["ghost_K"],
        "recovery": recovered <= limit["replay_K"],
        "repeat": repeat <= limit["repeat_K"],
    }
    return interactions, {
        "checks": checks,
        "max_residual_ratio": ratio,
        "max_monomer_K": err,
        "max_symmetry_K": symmetry,
        "max_recovery_K": recovered,
        "max_repeat_K": repeat,
        "min_reference": ref,
    }


def compare(values, cfg):
    limits = cfg["limits"]
    rows = []
    grid = [t for t in cfg["jobs"] if t[0] == "tz"]
    for job, forecast in zip(grid, cfg["forecast_K"], strict=True):
        _, i, r = job
        u = values[tuple(job)]
        actual = u[3] - u[2]
        bound = max(limits["floor_K"], limits["relative"] * abs(forecast))
        error = forecast - actual
        rows.append(
            {
                "pose": i + 1,
                "r_A": r,
                "interaction_K": u,
                "forecast_K": forecast,
                "actual_K": actual,
                "error_K": error,
                "bound_K": bound,
                "hit": abs(error) <= bound,
            }
        )
    well = [z for z in rows if z["r_A"] == 3.32]
    weights = [a[3] for a in cfg["orientations"]]
    check(
        [x["pose"] for x in well] == list(range(1, 10)) and abs(math.fsum(weights) - 1) < 1e-12,
        "incomplete well quadrature",
    )
    actual = math.fsum(w * x["actual_K"] for w, x in zip(weights, well, strict=True))
    delta = cfg["well_forecast_K"] - actual
    hits = sum(x["hit"] for x in rows)
    tests = {
        "negative": all(x["actual_K"] < 0 for x in rows),
        "poses": hits >= limits["required"],
        "well": abs(delta) <= limits["well_K"],
    }
    return {
        "rows": rows,
        "hits": hits,
        "MAE_K": math.fsum(abs(x["error_K"]) for x in rows) / len(rows),
        "max_error_K": max(abs(x["error_K"]) for x in rows),
        "well_actual_K": actual,
        "well_error_K": delta,
        "tests": tests,
        "passed": all(tests.values()),
    }


def shell(rows, orientations, temperatures, radius=3.32):
    """Classical change per angstrom at a fully sampled radius. No radial interpolation."""
    well = [x for x in rows if x["r_A"] == radius]
    check([x["pose"] for x in well] == list(range(1, 10)), "no angular coverage for a radial integrand")

    def shift(t, key):
        return (
            -2
            * math.pi
            * radius**2
            / fluid.MOLAR
            * math.fsum(
                a[3] * math.exp(-x["interaction_K"][2] / t) * math.expm1(-x[key] / t)
                for a, x in zip(orientations, well, strict=True)
            )
        )

    return [
        {"T_K": t, "using_DZ": shift(t, "forecast_K"), "using_TZ": shift(t, "actual_K")}
        for t in temperatures
    ]


def evaluate(blob):
    cfg = triple.protocol()
    values, controls = recover(read_json(blob), cfg)
    good = all(controls["checks"].values())
    test = compare(values, cfg) if good else None
    temperatures = score.load_diagnostic("H2.excitation-lock.json")["T_K"]
    return report(
        schema="fchem.h2.triple-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[triple.LOCK],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        controls=controls,
        usable=good,
        comparison=test,
        classical_change_at_well_cm3_mol_A=shell(test["rows"], cfg["orientations"], temperatures)
        if good
        else None,
    )


def archived():
    """The displayed comparison must be reproducible from the original fragments."""
    raw = (Path(__file__).resolve().parent / "diagnostics" / triple.RAW).read_bytes()
    result = score.load_diagnostic(triple.SCORE)
    check(
        hashlib.sha256(raw).hexdigest() == score.DIAGNOSTICS[triple.RAW] and result == evaluate(raw),
        "changed triple-zeta inputs or score",
    )
    return result


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 2, "supply one raw calculation")
        print(json.dumps(evaluate(Path(sys.argv[1]).read_bytes()), indent=2, allow_nan=False))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc,
            "cannot reconstruct transfer",
            "Check the frozen geometry list, fragment energies and numerical controls.",
        )
