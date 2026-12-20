"""Bound whole-molecule exchange in the dilute cell models without sampling permutation paths."""

import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import nuclear
import score
import stretch_basis as plan
import stretch_basis_check as response
import stretch_basis_paths as gas
import stretch_bond
import stretch_paths
from study import check, number, refusal, report

# Rounded outwards for the two hydrogen mass conventions in this study.
K = 49.0
AREA = 3.79
IDEAL = 0.60
SOFT = 1500.0
LOW = 100.0
HIGH = 400.0


def constants(mass):
    scale = nuclear.scale(mass, LOW) ** 2 * LOW
    check(
        0 < scale < K and 2 * math.pi / fluid.MOLAR < AREA and math.pi**1.5 / (2**2.5 * fluid.MOLAR) < IDEAL,
        "incompatible exchange units",
    )
    return scale


def ideal(scale, t):
    """Spinless ideal exchange magnitude, with the relative-coordinate scale σ²T."""
    return math.pi**1.5 * (scale / t) ** 1.5 / (2**2.5 * fluid.MOLAR)


def kernel_tail(a, floor, low, high):
    """Envelope for 2π/M ∫_a^∞ r² exp(-2Tr²/K - floor/T) dr over the T interval.

    Integration by parts and r/a >= 1 give an upper bound on the Gaussian tail.
    The prefactor decreases. The smallest exponent penalty occurs at the
    critical temperature clipped to the interval, or at its lower endpoint.
    """
    check(
        all(map(number, (a, floor, low, high))) and a > 0 and LOW <= low <= high <= HIGH,
        "invalid exchange interval",
    )
    slope = 2 * a * a / K
    active = min(high, max(low, math.sqrt(max(0.0, floor) / slope)))
    penalty = slope * active + floor / active
    check(penalty > -600, "unresolved attractive exchange bound")
    c = 2 * low / K
    # Replacing more extreme negative exponents by -600 overestimates negligible tails.
    return AREA * (a + 1 / (2 * c * a)) / (2 * c) * math.exp(-min(600.0, penalty))


def core_bound(barrier, low, high):
    """For a finite assumed lower bound inside the core, extend its Gaussian to all radii."""
    check(number(barrier) and barrier >= 0 and LOW <= low <= high <= HIGH, "invalid core model")
    t = min(high, max(low, 2 * barrier / 3))
    return IDEAL * (K / t) ** 1.5 * math.exp(-min(600.0, barrier / t))


def bounds(radii, energies, low=LOW, high=HIGH):
    # Valid for the angular cells with shape-preserving radial interpolation.
    # On each interval every cell value lies between its two endpoint values.
    r = np.asarray(radii, dtype=float)
    u = np.asarray(energies, dtype=float)
    check(
        r.ndim == 1
        and len(r) >= 2
        and np.isfinite(r).all()
        and r[0] > 0
        and np.all(np.diff(r) > 0)
        and u.ndim == 2
        and u.shape[0] > 0
        and u.shape[1] == len(r)
        and np.isfinite(u).all(),
        "invalid exchange surface",
    )
    floors = [math.floor(min(col)) for col in np.minimum(u[:, :-1], u[:, 1:]).T] + [0]
    shell = math.fsum(kernel_tail(float(a), v, low, high) for a, v in zip(r, floors, strict=True))
    global_limit = kernel_tail(float(r[0]), min(floors), low, high)
    best = min(shell, global_limit)
    return {
        "global": global_limit,
        "shells": shell,
        "hard": best,
        "finite": best + core_bound(SOFT, low, high),
    }


def models(include_basis):
    lock = stretch_bond.protocol()
    _, grids, rotation = stretch_paths.model_inputs(lock)
    # Keep the equilibrium, MP2-only and relaxed controls as well as the principal surfaces.
    result = dict(grids)
    result["transfer"] = result.pop("high_averaged")
    # Include every fixed temperature law even when screening a whole temperature interval.
    for t, d in rotation.items():
        result[f"rotating_{t}"] = grids["averaged"] + d
        result[f"transfer_rotating_{t}"] = grids["high_averaged"] + d
    if include_basis:
        control = score.load_diagnostic(plan.SCORE)
        check(
            control == response.evaluate((HERE / "diagnostics" / plan.RAW).read_bytes()),
            "changed basis controls",
        )
        if control["integrate"]:
            design = plan.protocol()
            ref = response.inputs(design)
            five, qz, tz, weights = ref
            prior = response.project(tz, weights)
            fixed = response.parts(five, qz).sum(axis=-1)
            raw = score.load_diagnostic(plan.RAW)
            mixed = response.fit(raw["rows"][: design["training_count"]], design, ref)
            for j, t in enumerate(lock["T_K"]):
                values = gas.grids(fixed, prior, mixed, control, j)
                if j == 0:
                    result.update({k: values[k] for k in ("mp2", "increment", "corrected", "alternate")})
                if control["rotation"]:
                    for k in ("rotating", "rotating_alt"):
                        result[f"corrected_{k}_{t}"] = values[k]
    return lock, result


def evaluate(include_basis=True):
    lock, values = models(include_basis)
    scales = [
        constants(m) for m in (lock["molecular_g_mol"], score.load_diagnostic("rotors.json")["mass_g_mol"])
    ]
    r = lock["r_A"]
    check(
        r[0] == 1.8 and r[-1] == 19 and all(v.shape == (9, len(r)) for v in values.values()),
        "different core, cutoff or angular grid",
    )
    intervals = {k: bounds(r, v) for k, v in values.items()}
    maxima = {k: max(b[k] for b in intervals.values()) for k in ("global", "shells", "hard", "finite")}
    rows = []
    for t in lock["T_K"]:
        by_model = [bounds(r, v, t, t) for v in values.values()]
        rows.append(
            {"T_K": t, "free": ideal(scales[0], t), **{k: max(b[k] for b in by_model) for k in maxima}}
        )
    return report(
        schema="fchem.h2.exchange.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.stretch-paths.json"],
        basis=score.DIAGNOSTICS[plan.SCORE] if include_basis else None,
        B2_unit="cm3/mol",
        range_K=[LOW, HIGH],
        scale_K_A2=scales,
        core_A=r[0],
        cutoff_A=r[-1],
        assumed_core_K=SOFT,
        min_core_knot_K=min(float(np.min(v[:, 0])) for v in values.values()),
        min_energy_K=min(float(v.min()) for v in values.values()),
        models=intervals,
        maxima=maxima,
        rows=rows,
        checks={
            "global": maxima["global"] < 1e-5,
            "shells": maxima["shells"] < 1e-8,
            "finite": maxima["finite"] < 0.001,
        },
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--baseline", action="store_true", help="use only the previous bond-motion study")
    args = cli.parse_args()
    try:
        print(json.dumps(evaluate(not args.baseline), allow_nan=False, indent=2))
    except (ValueError, KeyError, IndexError, TypeError, OSError, ArithmeticError) as exc:
        refusal(
            exc, "unresolved molecular exchange", "Check the radial cell envelopes, masses and path archive."
        )
