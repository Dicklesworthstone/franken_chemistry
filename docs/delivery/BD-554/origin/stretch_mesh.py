"""Compare angular representations on the archived hydrogen bond-motion paths."""

import json
import sys
import time
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import angular_transfer
import score
import stretch_angles as angles
import stretch_basis as plan
import stretch_basis_paths as gas
import stretch_paths
import well
from study import check, refusal, report

METHODS = ("coarse", "fine", "smooth")


class Mesh:
    """Adapt the three angular representations to the existing paired path integrator."""

    def __init__(self, r, reference, coarse, fine):
        self.surfaces = {"rigid": angular.Surface(r, reference, 2, 3)}
        for name in METHODS:
            pair = coarse if name == "coarse" else fine
            n, m = (2, 3) if name == "coarse" else (3, 4)
            for key, grid in zip((name, name + "_rotating"), pair, strict=True):
                self.surfaces[key] = angular.Surface(r, grid, n, m, smooth=name == "smooth")

    def intervals(self, r):
        # Surface.energy locates its intervals directly on the flattened batch.
        return r.ravel()

    def evaluate(self, r, intervals, u, v, direction):
        check(u.shape == v.shape == direction.shape == (*r.shape, 3), "different rotation samples")
        args = (intervals, u.reshape(-1, 3), v.reshape(-1, 3), direction.reshape(-1, 3))
        return np.stack([s.energy(*args).reshape(r.shape) for s in self.surfaces.values()], axis=-1)


def permitted(checks):
    check(
        checks["integrate"] is True
        and checks["fine_TZ"]["within"] is True
        and len(checks["held"]) == 6
        and all(row["transfer"]["within"] is True for row in checks["held"]),
        "unresolved angular transfer",
        "Test the rigid and displaced angular grids independently.",
    )


def mesh_inputs(context):
    lock, old = context.design, context.bond
    op = angles.transform(old["coarse"], old["fine"])
    rigid = context.surfaces["high_rigid"]
    refined = angular_transfer.grid(well.protocol(), rigid)
    changes = context.composite[..., 2]
    projected = angles.transfer(op, changes)
    mean9 = np.asarray(lock["orientations"])[:, 3]
    mean24 = np.asarray(old["fine"])[:, 3]
    check(
        np.max(abs(np.einsum("i,ijk->jk", mean9, changes) - np.einsum("i,ijk->jk", mean24, projected)))
        < 1e-10,
        "different mean response",
    )
    return rigid, changes, refined, projected


def potential(context, fields, j):
    def pair(rigid, shifts):
        average = rigid + shifts[:, :, 0]
        return average, average + shifts[:, :, j + 1]

    return Mesh(context.design["r_A"], context.surfaces["rigid"], pair(*fields[:2]), pair(*fields[2:]))


def effects(values):
    spin = {k: values[k + "_rotating"] - values[k] for k in METHODS}
    return {
        k: {
            "rotation": spin[k],
            "shift": values[k + "_rotating"] - values["coarse_rotating"],
            "rotation_shift": spin[k] - spin["coarse"],
        }
        for k in METHODS
    }


def summarize(previous, mesh, computed, blocks):
    """Subtract before averaging. The eight seeds are the units for uncertainty."""
    t = previous["T_K"]
    for k, prior in (("coarse", "corrected"), ("coarse_rotating", "rotating")):
        check(
            abs(computed[k] - previous["classical"][prior]) < 1e-10
            and np.max(abs(blocks[k] - previous["blocks"][prior])) < 1e-10,
            "different nine-cell control paths",
        )
    quadrature = {
        k: mesh.surfaces[k].classical(t, order=8) - computed[k] for k in ("smooth", "smooth_rotating")
    }
    return {
        "T_K": t,
        "seeds": previous["seeds"],
        "classical": computed,
        "classical_effects": effects(computed),
        "quadrature": quadrature,
        "quantum": {k: gas.statistics(z) for k, z in blocks.items()},
        "terms": {k: {term: gas.statistics(v) for term, v in d.items()} for k, d in effects(blocks).items()},
        "blocks": {k: v.tolist() for k, v in blocks.items()},
    }


def assess(rows):
    check([r["T_K"] for r in rows] == [100, 150, 200, 250, 300, 400], "incomplete angular paths")

    def small(name, limit):
        return all(
            abs(v[name]["mean"]) + 3 * v[name]["SE"] < limit for r in rows for v in r["terms"].values()
        )

    return {
        "gas_shift": small("shift", 0.2),
        "rotation_shift": small("rotation_shift", 0.002),
        "negative_400": {
            k: v["rotation"]["mean"] + 3 * v["rotation"]["SE"] < 0 for k, v in rows[-1]["terms"].items()
        },
        "quadrature": all(abs(x) <= 0.001 for r in rows for x in r["quadrature"].values()),
        "slices": all(v["last_step"]["within"] for r in rows for v in r["quantum"].values()),
    }


def evaluate():
    start = time.monotonic()
    checks = score.load_diagnostic(angles.SCORE)
    permitted(checks)
    context = angles.inputs()
    check(angles.assess(context) == checks, "changed angular tests")
    old, baseline, lengths = context.bond, context.baseline, context.lengths
    fields = mesh_inputs(context)
    rows = []
    for j, prior in enumerate(baseline["rows"]):
        mesh = potential(context, fields, j)
        t = prior["T_K"]
        values, blocks = stretch_paths.simulate(
            old, lengths, mesh, t, prior["seeds"], start + 480, effective_only=True
        )
        rows.append(summarize(prior, mesh, values, {k: v[:, 0, :] for k, v in blocks.items()}))
        print(f"Angular paths at {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    check(time.monotonic() - start < 480, "angular path time limit")
    return report(
        schema="fchem.h2.stretch-mesh.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        direct_fine_large_basis=False,
        source=score.DIAGNOSTICS[angles.SCORE],
        baseline=score.DIAGNOSTICS[plan.PATHS],
        B2_unit="cm3/mol",
        methods=list(METHODS),
        rows=rows,
        checks=assess(rows),
        **{
            k: baseline[k]
            for k in ("molecular_g_mol", "effective_A", "samples", "cutoff_A", "slices", "odd_fraction")
        },
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(
            exc,
            "unsupported angular gas result",
            "Check the energy comparison, matching seeds and nine-cell controls.",
        )
