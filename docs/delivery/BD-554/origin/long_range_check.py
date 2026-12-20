"""Test the outer shell on frozen short-range interactions with a common quantum path estimator."""

import argparse
import hashlib
import json
import math
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import basis_check
import coupled
import fluid
import long_range as experiment
import nuclear
import rotor_paths
import score
import triangle
from study import check, number, read_json, refusal, report

EDGE = experiment.EDGE
KNOTS = np.asarray((EDGE, *experiment.RADII))
FACTOR = 2 * math.pi / fluid.MOLAR


def validate(raw, lock, *, precision=False):
    radii = KNOTS.tolist() if precision else lock["r_A"]
    check(
        isinstance(raw, dict)
        and raw["schema"] == ("fchem.h2.precision.v1" if precision else "fchem.h2.tail.v1")
        and raw["lock"] == score.DIAGNOSTICS["H2.tail-lock.json"]
        and raw["colour"] == "Estimated"
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["post_reveal"] is True
        and raw["writes_to_chemdb"] is False
        and raw["numerical_only"] is True
        and type(raw["frozen_core_per_H"]) is int
        and type(raw["workers"]) is int
        and raw["r_A"] == radii
        and all(
            raw[k] == lock[k] for k in ("basis", "pyscf", "bond_A", "methods", "workers", "frozen_core_per_H")
        )
        and number(raw["peak_worker_MiB"])
        and 0 < raw["peak_worker_MiB"] < lock["max_worker_MiB"]
        and number(raw["elapsed_s"])
        and 0 < raw["elapsed_s"] < (1500 if precision else lock["time_limit_s"])
        and isinstance(raw["curves"], list)
        and len(raw["curves"]) == 9,
        "different outer-shell protocol",
    )
    values = []
    for row, angle in zip(raw["curves"], lock["orientations"], strict=True):
        basis_check.geometry(row, angle)
        pairs = row["energies_K"]
        check(isinstance(pairs, list) and len(pairs) == len(radii), "incomplete long-range grid")
        curve = []
        for pair in pairs:
            check(
                isinstance(pair, list)
                and len(pair) == 2
                and basis_check.pair(pair[0])
                and isinstance(pair[1], list)
                and len(pair[1]) == 4
                and all(map(number, pair[1])),
                "invalid electronic channels",
            )
            curve.append(pair[0][1] + (pair[1][3] - pair[1][1]))
        values.append(curve)
    return np.asarray(values)


class Shell:
    """Use U = x^5 (a + b x) on each interval, x = 19 Å / r. No smoothing across the old cutoff."""

    def __init__(self, values):
        check(values.shape == (9, len(KNOTS)) and np.isfinite(values).all(), "invalid radial knots")
        x = EDGE / KNOTS
        scaled = values / x**5
        self.b = np.diff(scaled, axis=1) / np.diff(x)
        self.a = scaled[:, :-1] - self.b * x[:-1]
        check(np.isfinite([self.a, self.b]).all(), "unresolved long-range coefficients")

    def energy(self, r, cells):
        check(np.all((r >= EDGE) & (r <= KNOTS[-1])), "outside measured shell")
        i = np.minimum(np.searchsorted(KNOTS, r, side="right") - 1, len(KNOTS) - 2)
        x = EDGE / r
        return x**5 * (self.a[cells, i] + x * self.b[cells, i])

    def integrate(self, t, weights):
        """Exact first-order integral and full classical correction by independent Gaussian quadrature."""
        x = EDGE / KNOTS
        linear = -(EDGE**3) * (self.a * np.diff(x**2) / 2 + self.b * np.diff(x**3) / 3) / t
        z, w = np.polynomial.legendre.leggauss(16)
        step = np.diff(KNOTS)[:, None] / 2
        r = KNOTS[:-1, None] + step * (1 + z)
        values = self.energy(r, np.arange(9)[:, None, None])
        terms = weights @ (-np.expm1(-values / t)).reshape(9, -1)
        bands = FACTOR * (step * w * r**2 * terms.reshape(r.shape)).sum(axis=1)
        return {
            "bands": bands.tolist(),
            "classical": float(bands.sum()),
            "first_order": float(FACTOR * (weights @ linear).sum()),
        }


def gap_delta(base, tail):
    """Subtract before summing to retain small changes even when the absolute action is large."""
    changes = []
    for step in (4, 2, 1):
        u, v = -base[:, ::step], -tail[:, ::step]
        changes.append(
            (np.exp(u) * np.expm1(v)).mean(axis=1) - np.exp(u.mean(axis=1)) * np.expm1(v.mean(axis=1))
        )
    return np.stack(changes, axis=1)


def block(seed, t, sigma, bridge, inner, shells, odd):
    rng = np.random.default_rng(seed)
    shifts = []
    for _ in range(coupled.SAMPLES // coupled.BATCH):
        r, direction, w = coupled.separation(rng, coupled.BATCH, sigma, cutoff=KNOTS[-1])
        a, sa = bridge.draw(coupled.BATCH, rng)
        b, sb = bridge.draw(coupled.BATCH, rng)
        active = (r >= EDGE) & (r < KNOTS[-1])
        # Retain every contributing path and divide by the full number of batches.
        use = active.any(axis=1)
        window = active[use]
        pos = r[use]
        u, v = a[use], b[use]
        axis = direction.reshape(a.shape)[use]
        cells = triangle.cells(u[window], v[window], axis[window], *inner.bins)
        base = np.zeros_like(pos)
        inside = pos < EDGE
        if inside.any():
            base[inside] = inner.energy(pos[inside], u[inside], v[inside], axis[inside]) / t
        weight = (w * bridge.weight(sa, odd) * bridge.weight(sb, odd))[use]
        batch = []
        for shell in shells:
            tail = np.zeros_like(pos)
            tail[window] = shell.energy(pos[window], cells) / t
            batch.append(weight @ gap_delta(base, tail))
        shifts.append(batch)
    return np.mean(shifts, axis=0)


def summarize(shells, weights, t, blocks):
    check(blocks.shape == (8, 2, 3) and np.isfinite(blocks).all(), "invalid shell paths")
    results = {}
    for i, (name, shell) in enumerate(zip(("predicted", "direct"), shells, strict=True)):
        data = shell.integrate(t, weights)
        values = blocks[:, i, :] + data["classical"]
        results[name] = {
            **data,
            "quantum": [coupled.summary(a) for a in values.T],
            "step": coupled.summary(values[:, 2] - values[:, 1]),
        }
    direct = results["direct"]
    y = direct["quantum"][-1]
    error = results["predicted"]["classical"] - direct["classical"]
    contrast = coupled.summary(error + blocks[:, 0, -1] - blocks[:, 1, -1])
    return dict(
        T_K=t,
        **results,
        quantum_minus_classical=blocks.tolist(),
        classical_error=error,
        quantum_error=contrast,
        within_size=-0.25 < direct["classical"] < 0
        and -0.25 < y["mean"] - 3 * y["SE"]
        and y["mean"] + 3 * y["SE"] < 0,
        within_prediction=abs(error) <= 0.01 and abs(contrast["mean"]) + 3 * contrast["SE"] <= 0.01,
    )


def evaluate(blob):
    start = time.monotonic()
    lock = score.load_diagnostic("H2.tail-lock.json")
    check(
        lock == experiment.design()
        and (lock["blocks"], lock["samples"], lock["slices"])
        == (coupled.BLOCKS, coupled.SAMPLES, [16, 32, coupled.SLICES]),
        "changed shell forecast or schedule",
    )
    actual = validate(read_json(blob), lock)
    parent, weights, values = experiment.parent()
    forecast = np.asarray(lock["predicted_K"])
    errors = forecast - actual
    passed = abs(errors) <= np.maximum(lock["tolerance_K"], lock["relative"] * abs(actual))
    shells = [Shell(np.column_stack([values[:, -1], extra])) for extra in (forecast, actual)]
    inner = angular.Surface(parent["r_A"], values, 2, 3)
    check(np.array_equal(inner.w, weights), "different angular weights")
    mass = score.load_diagnostic("rotors.json")["mass_g_mol"]
    rows = []
    for t, seeds in zip(lock["T_K"], lock["seeds"], strict=True):
        sigma = nuclear.scale(mass, t)
        bridge = rotor_paths.Bridge((sigma / lock["bond_A"]) ** 2, coupled.SLICES)
        samples = []
        for seed in seeds:
            check(time.monotonic() - start < 400, "long-range integration budget")
            samples.append(block(seed, t, sigma, bridge, inner, shells, lock["odd_fraction"]))
        rows.append(summarize(shells, weights, t, np.asarray(samples)))
        print(f"H2 shell {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.tail-score.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock=score.DIAGNOSTICS["H2.tail-lock.json"],
        source=lock["source"],
        B2_unit="cm3/mol",
        r_A=KNOTS.tolist(),
        direct_K=actual.tolist(),
        signed_K=errors.tolist(),
        within=passed.tolist(),
        within_count=int(passed.sum()),
        rows=rows,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("record", type=Path)
    try:
        print(json.dumps(evaluate(cli.parse_args().record.read_bytes()), allow_nan=False, indent=2))
    except (OSError, KeyError, IndexError, ValueError, TypeError, ArithmeticError, RuntimeError) as exc:
        refusal(exc, "invalid long-range study", "Inspect shell knots, weights, energies and path blocks.")
