"""Reversible tagged-solute exchange. See ROUTE_EXCHANGE.md for the two standard states."""

import sys
from fractions import Fraction as F
from hashlib import sha256
from itertools import pairwise, permutations, product
from math import exp, fsum, log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_support as support
import thermal_crystal as crystal
from route_custody import matches
from route_uncertainty import log_bound
from thermal_estimates import DomainError, check, report

score = support.score
K = F("293.15")
RT = F(str(score.mw.R)) * K
FIX = "Match the thymol tag, crystal, liquid phase, mole fractions, temperature, pressure and density standard."
SAMPLE = "Resolve both directions with equilibrated intermediate states, overlap and a size study."
MISSING = (
    "Freeze a molecular potential on other compounds before transfer. Measure the two liquid molar "
    "densities and crystal forms, then check mixing, overlap and finite-size convergence at saturation."
)
SOLVENTS = (3, 6)  # 1-decanol to n-decane
BOX = {3: (F("0.50"), F("0.65")), 6: (F("0.05"), F("0.20"))}


def control():
    """Fixed dimensionless energies. One tag in an exactly factorized finite bath."""
    return {
        "origin": "synthetic",
        "states": [
            {
                "solvent": score.KEYS[j - 1],
                "tag": score.KEYS[1],
                "K": str(K),
                "pressure_Pa": 101000,
                "phase": "liquid",
                "copies": 1,
                "energies": e,
                "slope": "1/2",
                "mol_L": rho,
            }
            for j, e, rho in [(3, [0, 1, 2], "5"), (6, [2, 3, 1], "6")]
        ],
        "standard": "mole_fraction",
        "size_model": "independent_spectators",
        "start": "stationary",
        "refresh": "1/2",
        "steps": 4096,
    }


def ensemble(energies):
    weights = [exp(-e) for e in energies]
    total = fsum(weights)
    return total, [w / total for w in weights]


def exchange(model, x, box):
    """Full concentration transfer followed by a single conversion to the mole-fraction excess."""
    fixed = control()
    check(
        isinstance(model, dict)
        and model.keys() == fixed.keys()
        and all(model[k] == fixed[k] for k in ("origin", "standard", "size_model", "start", "steps"))
        and isinstance(model["states"], list)
        and len(model["states"]) == 2,
        "unsupported reference, size or sampling",
        SAMPLE,
    )
    energies = []
    for j, row, template in zip(SOLVENTS, model["states"], fixed["states"], strict=True):
        check(
            isinstance(row, dict)
            and row.keys() == template.keys()
            and all(row[k] == v for k, v in template.items() if k != "energies")
            and type(row["copies"]) is int
            and box[j][0] <= x[j] <= box[j][1]
            and BOX[j][0] <= box[j][0] <= box[j][1] <= BOX[j][1],
            "wrong endpoint, tag count or concentration",
            FIX,
        )
        e = row["energies"]
        check(
            isinstance(e, list) and len(e) == 3 and all(type(a) is int and abs(a) <= 20 for a in e),
            "unbalanced tagged states",
            FIX,
        )
        energies.append([a + float(F(row["slope"]) * x[j]) for a in e])
    a, b = energies
    za, pa = ensemble(a)
    zb, pb = ensemble(b)
    overlap = fsum(map(min, pa, pb))
    refresh = support.ledger.number(model["refresh"])
    check(0 < refresh <= 1, "invalid mixing probability", SAMPLE)
    tau = 2 / refresh - 1
    effective = model["steps"] / tau
    check(overlap >= 0.1 and effective * overlap >= 100, "poor effective overlap", SAMPLE)
    # Partition functions count the same tagged states in both liquids. Spectators cancel per endpoint.
    da, db = (F(row["mol_L"]) for row in model["states"])
    density = log(db / da)
    ideal = log(x[6] / x[3])
    work = [y - z for z, y in zip(a, b, strict=True)]

    def perturb(p, sign):
        return -log(fsum(q * exp(-sign * w) for q, w in zip(p, work, strict=True)))

    forward = perturb(pa, 1) + density + ideal
    reverse = perturb(pb, -1) - density - ideal
    target = log(za / zb) + density
    # In the two-box cycle, both endpoints have the same spectators in each box.
    # Count them in both partitions to check cancellation at finite size.
    size_check = {}
    for n_a, n_b in ((8, 8), (16, 32), (128, 64)):
        spectator = (1 + exp(-1)) ** n_a * (1 + exp(-2)) ** n_b
        size_check[f"{n_a}/{n_b}"] = float(RT) * (log((za * spectator) / (zb * spectator)) + density)

    def slope(lam):
        _, weights = ensemble([u * (1 - lam) + v * lam for u, v in zip(a, b, strict=True)])
        return fsum(q * w for q, w in zip(weights, work, strict=True))

    n = 1024
    integral = (
        fsum((1 if i in (0, n) else 4 if i % 2 else 2) * slope(i / n) for i in range(n + 1)) / (3 * n) + density
    )
    residual = float(RT) * max(abs(forward + reverse), abs(forward - ideal - target), abs(integral - target))
    check(residual < 1e-7, "exchange cycle failed", SAMPLE)
    return {
        "x": list(map(str, (x[3], x[6]))),
        "partition_J_mol": float(RT) * target,
        "finite_spectator_J_mol": size_check,
        "full_forward_J_mol": float(RT) * forward,
        "full_reverse_J_mol": float(RT) * reverse,
        "ideal_J_mol": float(RT) * ideal,
        "density_J_mol": float(RT) * density,
        "excess_J_mol": float(RT) * (forward - ideal),
        "integration_J_mol": float(RT) * integral,
        "max_residual_J_mol": residual,
        "overlap": overlap,
        "autocorrelation_factor": str(tau),
        "effective_steps_lower": str(effective),
        "integration_panels": n,
    }


def activity_band(groups, bounds, bath=K):
    """For a stable binary d ln(a_1)/dx = (1-x) (g_mix/RT)''. Bound over whole segments."""
    a, b = map(float, bounds)
    check(0 < a < b < 1, "missing activity bracket", FIX)
    floor = crystal._binary_curvature_floor(groups, float(bath))
    knots = [a + (b - a) * i / 64 for i in range(64)] + [b]
    minimum = min(floor(low, high) for low, high in pairwise(knots))
    check(
        minimum > 0,
        "uncertain liquid curvature",
        "Resolve binary phase stability throughout the saturation bracket.",
    )

    def value(x):
        return float(bath * F(str(score.mw.R))) * (log(x) + groups.log_gamma([x, 1 - x], float(bath))[0])

    return [value(a), value(b)], minimum, value


def separation(bands):
    """Distance between the most restrictive endpoints. No solid reference appears here."""
    lower = max(bands, key=lambda j: bands[j][0])
    upper = min(bands, key=lambda j: bands[j][1])
    gap = bands[lower][0] - bands[upper][1]
    return {
        "highest_floor": lower,
        "lowest_ceiling": upper,
        "gap_J_mol": max(0.0, gap),
        "minimum_uniform_allowance_J_mol": max(0.0, gap / 2),
    }


def critical_dx(intervals, evaluate, maximum=F(".02")):
    """Nested brackets, monotone on the widest domain already checked by the caller."""

    def gap(width):
        return separation(
            {j: [evaluate[j](float(a - width)), evaluate[j](float(b + width))] for j, (a, b) in intervals.items()}
        )["gap_J_mol"]

    if not gap(0):
        return [0.0, 0.0]
    if gap(maximum) > 0:
        return None
    lo, hi = F(0), maximum
    for _ in range(36):
        mid = (lo + hi) / 2
        if gap(mid) > 0:
            lo = mid
        else:
            hi = mid
    return [float(lo), float(hi)]


def joint(groups, inputs, cards, i, dx, bath=K):
    # The same solid must give ONE activity in every solvent, even without a fusion model.
    bands = {}
    evaluate, absent, nominal = {}, {}, {}
    rt = float(bath * F(str(score.mw.R)))
    for j in (3, 4, 6):
        branch = support.branches(groups, solvent=j)[support.SPECIES[i - 1]]
        try:
            sat = support.saturation(branch, bath, F(dx))
        except DomainError as exc:
            # Only an absent anchor justifies partial coverage. Disagreement or a malformed
            # source must still stop the calculation.
            curve = branch[1]
            if str(exc) != "unbracketed or inconsistent saturation" or (
                any(y + u < bath for _, y, u in curve) and any(y - u > bath for _, y, u in curve)
            ):
                raise
            absent[str(j)] = exc.detail
            continue
        limits = tuple(map(F, sat["saturation_x"]))
        binary = score.trial.liquidus.Groups(
            counts=[score.trial.GROUPS[i], score.trial.GROUPS[j]], **inputs["parameters"]
        )
        band, minimum, evaluate[j] = activity_band(binary, limits, bath)
        nominal[j] = limits[0] + F(dx), limits[1] - F(dx)
        a, b = nominal[j]
        _, wide_minimum, _ = activity_band(binary, (a - F(".02"), b + F(".02")), bath)
        bands[str(j)] = {
            "solvent": score.KEYS[j - 1],
            "branch_sha256": sat["branch_sha256"],
            "x": sat["saturation_x"],
            "activity_J_mol": band,
            "curvature_floor": minimum,
            "curvature_floor_at_0_02": wide_minimum,
            "ideal_J_mol": [rt * log(x) for x in limits],
        }

    def common(key):
        low = max(row[key][0] for row in bands.values())
        high = min(row[key][1] for row in bands.values())
        return [low, high] if low <= high else None

    check(len(bands) >= 2, "insufficient matched solvents", FIX)
    shared = common("activity_J_mol")
    threshold = critical_dx(nominal, evaluate)
    if 0 <= F(dx) <= F(".02"):
        check(
            (not shared and (threshold is None or float(dx) <= threshold[1]))
            or (shared and threshold is not None and float(dx) >= threshold[0]),
            "non-nested composition stress",
            FIX,
        )
    pure = rt * log(cards[i].at(float(bath))[0])
    witnesses = {}
    if shared:
        witness = sum(shared) / 2
        for j, f in evaluate.items():
            lo, hi = (float(F(v)) for v in bands[str(j)]["x"])
            for _ in range(56):
                x = (lo + hi) / 2
                if f(x) > witness:
                    hi = x
                else:
                    lo = x
            check(abs(f(x) - witness) < 1e-7, "activity witness failed", FIX)
            witnesses[str(j)] = x
    pair = None
    if "6" in bands and "3" in bands:
        d, a = (bands[j]["activity_J_mol"] for j in ("6", "3"))
        pair = [d[0] - a[1], d[1] - a[0]]
    return {
        "solute": score.KEYS[i - 1],
        "bath_K": str(float(bath)),
        "unavailable": absent,
        "domain": "supported solvents only" if absent else "all three solvents",
        "separation": separation({row["solvent"]: row["activity_J_mol"] for row in bands.values()}),
        "first_overlap_dx_within_0_02": threshold,
        "dx": dx,
        "solvents": bands,
        "ideal_common_J_mol": common("ideal_J_mol"),
        "group_common_J_mol": shared,
        "common_activity_witness_x": witnesses,
        "locked_fusion_J_mol": pure,
        "required_change_J_mol": None if not shared else [v - pure for v in shared],
        "decane_minus_decanol_residual_J_mol": pair,
    }


def verify_windows(panel, parameters):
    """Reorder the binaries. Solve all ordered pairs separately before intersecting the widths."""
    points = witnesses = pairs = 0
    for row in panel:
        temp = float(row["bath_K"])
        i = score.KEYS.index(row["solute"]) + 1
        stress = float(row["dx"])
        profiles = {}
        for key, data in row["solvents"].items():
            g = score.trial.liquidus.Groups(
                counts=[score.trial.GROUPS[int(key)], score.trial.GROUPS[i]], **parameters
            )

            def energy(x, groups=g, temperature=temp):
                return score.mw.R * temperature * (groups.log_gamma([1 - x, x], temperature)[1] + log(x))

            a, b = (float(F(x)) for x in data["x"])
            profiles[key] = (energy, a + stress, b - stress)
            low, high = data["activity_J_mol"]
            for n in range(257):
                check(
                    low - 1e-8 <= energy(a + (b - a) * n / 256) <= high + 1e-8,
                    "reversed solvent band mismatch",
                    FIX,
                )
                points += 1
            if row["group_common_J_mol"]:
                x = row["common_activity_witness_x"][key]
                check(
                    a <= x <= b and abs(energy(x) - sum(row["group_common_J_mol"]) / 2) < 1e-7,
                    "reversed solvent witness mismatch",
                    FIX,
                )
                witnesses += 1

        root = gap = 0.0
        for left, right in permutations(profiles, 2):
            f, x0, _ = profiles[left]
            h, _, x1 = profiles[right]
            pairs += 1
            gap = max(gap, f(x0 - stress) - h(x1 + stress))
            if f(x0) <= h(x1):
                continue
            if f(x0 - 0.02) > h(x1 + 0.02):
                root = float("inf")
                continue
            lo, hi = 0.0, 0.02
            for _ in range(50):
                w = (lo + hi) / 2
                if f(x0 - w) > h(x1 + w):
                    lo = w
                else:
                    hi = w
            root = max(root, hi)
        threshold = row["first_overlap_dx_within_0_02"]
        check(
            abs(gap - row["separation"]["gap_J_mol"]) < 1e-8
            and (root > 0.02 if threshold is None else threshold[0] - 1e-12 <= root <= threshold[1] + 1e-12),
            "pairwise solvent comparison mismatch",
            FIX,
        )
    return {"points": points, "witnesses": witnesses, "ordered_pairs": pairs, "thresholds": len(panel)}


def exposed():
    old = score.replay()["post_reveal"]["contrasts"]["0.01"]["2"]
    groups = score.study()
    inputs = score.locked(score.project(score.masked(groups)), score.INPUT)
    cards = score.trial.pure(score.fusion())
    contrasts = [
        joint(groups, inputs, cards, i, dx, F(str(bath)))
        for bath in score.trial.TEMPS
        for i in (1, 2)
        for dx in ("0.001", "0.01")
    ]
    records = {j: support.saturation(support.branches(groups, solvent=j)["T"], K, F("0.01")) for j in SOLVENTS}
    box = {j: tuple(map(F, r["saturation_x"])) for j, r in records.items()}
    for j, record in records.items():
        check(
            record["phase_ids"]["crystal"] == score.KEYS[1]
            and record["phase_ids"]["liquid"] == [score.KEYS[1], score.KEYS[j - 1]]
            and all(abs(float(u) - v) < 1e-14 for u, v in zip(box[j], old["saturation_x"][j], strict=True)),
            "saturation bracket mismatch",
            FIX,
        )
    return box, {
        "source_sha256": score.SOURCE,
        "input_sha256": score.INPUT,
        "forecast_sha256": score.FORECAST,
        "model": "archived original UNIFAC, post-reveal",
        "joint": contrasts,
        "crosscheck": verify_windows(contrasts, inputs["parameters"]),
        "fusion_sha256": score.trial.FUSION,
        "branches": {str(j): r["branch_sha256"] for j, r in records.items()},
    }


def compare(with_archive=False):
    model = control()
    pin = support.digest(model)
    box, archive = exposed() if with_archive else (BOX, None)
    rows = [exchange(model, dict(zip(SOLVENTS, point, strict=True)), box) for point in product(box[3], box[6])]
    # Both endpoint energy slopes are positive. Excess increases with x_D and decreases with x_A.
    prediction = [fn(r["excess_J_mol"] for r in rows) for fn in (min, max)]
    ratios = box[3][0] / box[6][1], box[3][1] / box[6][0]
    bounds = [RT * F(log_bound(v, bool(i))) for i, v in enumerate(ratios)]
    residual = [prediction[0] - float(bounds[1]), prediction[1] - float(bounds[0])]
    check(matches(pin, support.digest(model)), "changed synthetic control", FIX)
    return report(
        scope="exposed saturation diagnostic" if archive else "synthetic exchange only",
        direction="1-decanol to n-decane",
        K=str(K),
        pressure_Pa=101000,
        conditional_on="same pure thymol crystal and monotone liquidus branches",
        archive=archive,
        model=model,
        control_sha256=pin,
        code_sha256={
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (__file__, support.__file__, score.__file__, crystal.__file__, score.trial.liquidus.__file__)
        },
        corners=rows,
        gamma_ratio=list(map(str, ratios)),
        target_J_mol=list(map(str, bounds)),
        synthetic_J_mol=prediction,
        synthetic_minus_target_J_mol=residual,
        same_direction=prediction[0] > 0 and bounds[0] > 0,
        magnitude_compatible=residual[0] <= 0 <= residual[1],
        physical_exchange=DomainError("no independent microscopic prediction", MISSING).detail,
    )


def main():
    check(sys.argv[1:] in ([], ["--exposed"]), "choose synthetic or --exposed", FIX)
    try:
        return compare(bool(sys.argv[1:]))
    except OSError as exc:
        raise DomainError("inaccessible study", "Restore the pinned private clearing archive.") from exc


if __name__ == "__main__":
    support.trial.run(main)
