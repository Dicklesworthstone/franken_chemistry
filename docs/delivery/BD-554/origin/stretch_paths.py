"""Separate the interaction and inertia responses using paired quantum paths at fixed isotope mass."""

import json
import sys
import time
from pathlib import Path

import numpy as np
from scipy.special import logsumexp

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import coupled
import five_zeta_check
import nuclear
import rotor_paths
import score
import stretch_bond as bond
import stretch_check
import stretch_lock as plan
import stretch_relax
import triangle
import well
import well_paths
from study import check, refusal, report

NAMES = ("rigid", "equilibrium", "averaged")


def model_inputs(lock):
    record = score.load_diagnostic("H2.stretch-score.json")
    relax = score.load_diagnostic("H2.stretch-relax.json")
    check(
        record["input_sha256"] == score.DIAGNOSTICS["H2.stretch.json"]
        and record["integrate"] is True
        and record == stretch_check.evaluate((HERE / "diagnostics/H2.stretch.json").read_bytes())
        and relax == stretch_relax.evaluate(),
        "unresolved ground-state projection",
        "Review the monomer, counterpoise and higher-order checks before estimating the gas.",
    )
    props = record["bond"]["properties"]
    lengths = [lock["rigid_A"], props["equilibrium_A"], props["effective_A"]]
    _, grids = well_paths.surfaces(well.protocol())
    values = {k: np.asarray(record["CCSD_T_K"][k]) for k in NAMES}
    for k in NAMES:
        values["high_" + k] = grids["qz"] + (values[k] - values["rigid"])
    mp = record["MP2_K"]
    values["mp2_shift"] = values["rigid"] + np.subtract(mp["averaged"], mp["rigid"])
    if relax["integrate"]:
        values["relaxed"] = values["averaged"] + relax["relaxation_K"]
    rotation = relax["rotation"]
    temperatures = {row["T_K"]: row["shift_K"] for row in rotation["rows"]}
    check(list(temperatures) == lock["T_K"], "misaligned centrifugal controls")
    return lengths, values, temperatures if rotation["integrate"] else {}


class Potentials:
    """Share each spline interval and angular-cell lookup across all electronic models."""

    def __init__(self, values):
        self.surfaces = {k: angular.Surface(plan.R, v, 2, 3) for k, v in values.items()}
        self.coef = np.stack([s.coeff for s in self.surfaces.values()], axis=-1)
        self.bins = triangle.angular_bins(2, 3)
        self.knots = np.asarray(plan.R)

    def intervals(self, r):
        idx = np.clip(np.searchsorted(self.knots, r, side="right") - 1, 0, len(self.knots) - 2)
        return idx, (r - self.knots[idx])[..., None]

    def evaluate(self, r, intervals, u, v, direction):
        idx, dr = intervals
        check(u.shape == v.shape == direction.shape == (*r.shape, 3), "misaligned rotor paths")
        # triangle.cells consumes a matrix of directions with one vector per row.
        cells = triangle.cells(
            u.reshape(-1, 3), v.reshape(-1, 3), direction.reshape(-1, 3), *self.bins
        ).reshape(r.shape)
        a, b, c, d = self.coef[:, idx, cells]
        values = ((a * dr + b) * dr + c) * dr + d
        values[r < self.knots[0]] = np.inf
        values[r >= self.knots[-1]] = 0
        return values


def streams(bridge, seeds):
    return bridge.draw(coupled.BATCH, np.random.default_rng(seeds[0]), level_seeds=seeds[1:])


def batch(rng, temp, sigma, bridges, pot, grid, central, odd):
    r, direction, weight = coupled.separation(rng, coupled.BATCH, sigma)
    iso = coupled.gap(np.interp(r, grid, central, left=np.inf, right=0.0))
    baseline = weight @ iso
    intervals = pot.intervals(r)
    seeds = rng.integers(0, 2**63, size=(2, 1 + len(bridges[0].levels)), dtype=np.uint64)
    axes = direction.reshape(*r.shape, 3)
    values = []
    for bridge in bridges:
        a, sa = streams(bridge, seeds[0])
        b, sb = streams(bridge, seeds[1])
        normal = bridge.weight(sa, odd) * bridge.weight(sb, odd)
        energy = pot.evaluate(r, intervals, a, b, axes)
        # Reuse the same central control across every electronic and inertia choice.
        deltas = np.stack([coupled.gap(action / temp) - iso for action in np.moveaxis(energy, -1, 0)])
        values.append((weight * normal) @ deltas + baseline)
    return np.asarray(values)


def simulate(lock, lengths, pot, t, seeds, deadline, *, effective_only=False):
    check(
        len(seeds) == len(set(seeds)) == lock["blocks"] == coupled.BLOCKS
        and lock["samples"] == coupled.SAMPLES
        and lock["slices"] == [16, 32, coupled.SLICES]
        and lock["odd_fraction"] == 0.75
        and len(lengths) == 3,
        "changed path schedule",
    )
    sigma = nuclear.scale(lock["molecular_g_mol"], t)
    # batch draws all stream seeds before the first bridge. A subset sees identical paths.
    if effective_only:
        lengths = lengths[2:]
    bridges = [rotor_paths.Bridge((sigma / r) ** 2, coupled.SLICES) for r in lengths]
    surface = pot.surfaces["rigid"]
    grid = np.linspace(plan.R[0], plan.R[-1], 8193)
    central = -logsumexp(-surface.spline(grid) / t, b=surface.w[:, None], axis=0)
    classical = {k: s.classical(t) for k, s in pot.surfaces.items()}
    blocks = []
    for seed in seeds:
        check(time.monotonic() < deadline, "stretch path time budget")
        rng = np.random.default_rng(seed)
        draws = [
            batch(rng, t, sigma, bridges, pot, grid, central, lock["odd_fraction"])
            for _ in range(coupled.SAMPLES // coupled.BATCH)
        ]
        blocks.append(np.mean(draws, axis=0))
    data = np.asarray(blocks) + np.asarray(list(classical.values()))[None, None, :, None]
    check(
        data.shape == (8, len(lengths), len(classical), 3) and np.isfinite(data).all(),
        "incomplete paired paths",
    )
    return classical, {k: data[:, :, i, :] for i, k in enumerate(classical)}


def split(blocks, before, after, prefix=""):
    """Share the cross term equally between both orders of changing interaction and inertia."""
    old, new = blocks[prefix + NAMES[before]], blocks[prefix + NAMES[after]]
    interaction0 = new[:, before] - old[:, before]
    interaction1 = new[:, after] - old[:, after]
    inertia0 = old[:, after] - old[:, before]
    inertia1 = new[:, after] - new[:, before]
    total = new[:, after] - old[:, before]
    interaction = (interaction0 + interaction1) / 2
    inertia = (inertia0 + inertia1) / 2
    check(np.max(abs(interaction + inertia - total)) < 1e-10, "inconsistent switch orders")
    return {
        "interaction": interaction,
        "inertia": inertia,
        "total": total,
        "cross": interaction1 - interaction0,
    }


def summarize(lock, t, seeds, classical, blocks, grids):
    changes = {}
    for key, a, b, prefix in [
        ("minimum", 0, 1, ""),
        ("motion", 1, 2, ""),
        ("net", 0, 2, ""),
        ("transfer", 0, 2, "high_"),
    ]:
        terms = split(blocks, a, b, prefix)
        changes[key] = {k: coupled.summary(v[:, -1]) for k, v in terms.items()}
        changes[key]["classical"] = classical[prefix + NAMES[b]] - classical[prefix + NAMES[a]]
        # A path can visit several distance bands. Resolve only the classical reference.
        changes[key]["bands"] = five_zeta_check.bands(
            (plan.R, grids[prefix + NAMES[a]]),
            (plan.R, grids[prefix + NAMES[b]]),
            np.asarray(lock["coarse"])[:, 3],
            t,
            changes[key]["classical"],
        )
        changes[key]["slices"] = well_paths.slices(terms["total"], lock["slice_limit"])
    direct = blocks["averaged"][:, 2]
    shifts = {
        key: coupled.summary((blocks[key][:, 2] - direct)[:, -1])
        for key in ("mp2_shift", "relaxed", "rotating")
        if key in blocks
    }
    estimates = {key: [coupled.summary(arr[:, i, -1]) for i in range(3)] for key, arr in blocks.items()}
    steps = {k: well_paths.slices(blocks[k][:, i], lock["slice_limit"]) for i, k in enumerate(NAMES)}
    net = changes["net"]
    return {
        "T_K": t,
        "seeds": seeds,
        "classical": classical,
        "quantum": estimates,
        "changes": changes,
        "shifts": shifts,
        "slice_changes": steps,
        "blocks": {k: x.tolist() for k, x in blocks.items()},
        "paired_within": net["total"]["SE"] <= lock["paired_limit"],
        "slices_within": net["slices"]["within"] and all(z["within"] for z in steps.values()),
    }


def rotation_bands(lock, control, rotation, rows):
    """Post-score diagnostic for the unexpected sign. Resolve the classical contribution only."""
    check(rotation["integrate"] is True, "unresolved rotational correction")
    base = np.asarray(control["CCSD_T_K"]["averaged"])
    estimates = []
    for response, row in zip(rotation["rows"], rows, strict=True):
        check(response["T_K"] == row["T_K"], "misaligned rotational response")
        change = row["classical"]["rotating"] - row["classical"]["averaged"]
        terms = five_zeta_check.bands(
            (plan.R, base),
            (plan.R, base + response["shift_K"]),
            np.asarray(lock["coarse"])[:, 3],
            row["T_K"],
            change,
        )
        paired = np.subtract(row["blocks"]["rotating"], row["blocks"]["averaged"])[:, 2]
        estimates.append(
            {
                "short": sum(terms["signed"][:2]),
                "long": sum(terms["signed"][2:]),
                "classical": change,
                "slices": paired.mean(axis=0).tolist(),
                "positive": int((paired[:, -1] > 0).sum()),
                "blocks": len(paired),
            }
        )
    return estimates


def assess(rows):
    first = rows[0]["changes"]
    check([r["T_K"] for r in rows] == list(plan.T), "incorrect temperature grid")
    relaxation = [r["shifts"].get("relaxed") for r in rows]
    rotation = [r["shifts"].get("rotating") for r in rows]
    return {
        "minimum_increases": first["minimum"]["total"]["mean"] > 0,
        "motion_decreases": first["motion"]["total"]["mean"] < 0,
        "net_within": -3.0 <= first["net"]["total"]["mean"] <= -0.1,
        "inertia_within": abs(first["net"]["inertia"]["mean"]) < 0.2,
        "slices_within": all(row["slices_within"] for row in rows),
        "paired_within": all(row["paired_within"] for row in rows),
        "rotation_within": all(
            -0.3 < r["mean"] - 3 * r["SE"] and r["mean"] + 3 * r["SE"] < 0 for r in rotation
        )
        if all(rotation)
        else None,
        "relaxation_within": all(abs(r["mean"]) + 3 * r["SE"] < 0.1 for r in relaxation)
        if all(relaxation)
        else None,
    }


def evaluate():
    start = time.monotonic()
    lock = bond.protocol()
    lengths, base, rotation = model_inputs(lock)
    rows = []
    for t, seeds in zip(lock["T_K"], lock["seeds"], strict=True):
        values = base.copy()
        if rotation:
            values["rotating"] = base["averaged"] + rotation[t]
        pot = Potentials(values)
        classical, blocks = simulate(lock, lengths, pot, t, seeds, start + 690)
        rows.append(summarize(lock, t, seeds, classical, blocks, values))
        print(f"H2 stretch {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.stretch-paths.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.stretch-score.json"],
        relax=score.DIAGNOSTICS["H2.stretch-relax.json"],
        baseline=lock["well_sha256"],
        B2_unit="cm3/mol",
        cutoff_A=plan.R[-1],
        bands_A=five_zeta_check.BANDS,
        inertia_order=list(NAMES),
        effective_lengths_A=lengths,
        molecular_g_mol=lock["molecular_g_mol"],
        odd_fraction=lock["odd_fraction"],
        samples=lock["samples"],
        slices=lock["slices"],
        checks=assess(rows),
        rows=rows,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (TypeError, KeyError, IndexError, OSError, ValueError, ArithmeticError, RuntimeError) as exc:
        refusal(
            exc,
            "unresolved stretch paths",
            "Inspect electronic and radial checks, free rotors, normalization and budget.",
        )
