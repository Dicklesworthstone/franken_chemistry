"""Reconstruct nitrogen number probabilities from canonical windows. Finite boxes only."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.constants import R
from scipy.optimize import brentq
from scipy.special import logsumexp

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import forecast
import score
import virial
import windows
from study import check, number, read_json, refusal, report

P = windows.PARAMS
DIVIDER = 0.006
FIELDS = (
    "activity_A3_inv",
    "pressure_Pa",
    "low_mol_L",
    "high_mol_L",
    "energy_gap_J_mol",
    "enthalpy_gap_J_mol",
    "low_mechanical_Pa",
    "high_mechanical_Pa",
    "edge_barrier_kT",
    "upper_mass",
    "B2_cm3_mol",
)


def samples(record, temperature=135):
    lengths = windows.LENGTHS if temperature == 135 else windows.LENGTHS[:1]
    check(
        record["schema"] == "fchem.n2.windows.v1"
        and record["colour"] == "Estimated"
        and record["admitted"] is False
        and record["post_reveal"] is True
        and record["writes_to_chemdb"] is False
        and record["grants"] == []
        and record["model"] == "cutoff_9A"
        and record["parent_sha256"] == score.FROZEN["N2"]
        and record["parameters"] == {**P, "temperature": temperature}
        and record["lengths_A"] == list(lengths)
        and record["columns"] == windows.COLUMNS,
        "incompatible canonical run",
    )
    return validated_blocks(record["rows"], lengths, windows.tasks(temperature))


def block_arrays(samples, lengths, jobs):
    """Validate moments on the scheduled counts, including intervals without vacuum."""
    rows = {length: [] for length in lengths}
    for row, job in zip(samples, jobs, strict=True):
        block = row["blocks"]
        check(
            type(row["n"]) is int
            and row["n"] == job["n"]
            and type(row["seed"]) is int
            and row["seed"] == job["seed"]
            and len(block) == P["blocks"]
            and all(
                isinstance(b, list) and len(b) == len(windows.COLUMNS) and all(map(number, b)) for b in block
            ),
            "window order, seed or moments changed",
        )
        rows[job["length"]].append(block)
    for length, array in rows.items():
        # N, seed, chronological block, moment
        x = (
            np.array(array, dtype=float)
            .reshape(2, -1, P["blocks"], len(windows.COLUMNS))
            .transpose(1, 0, 2, 3)
        )
        probs = x[..., [0, 1, 3, 4, 7]]
        check(
            np.all((probs >= 0) & (probs <= 1))
            and np.all(x[..., 5:7] >= 0)
            and np.all(x[..., 8] + 1e-6 >= x[..., 2] ** 2),
            "inconsistent canonical moments",
        )
        rows[length] = x
    return rows


def validated_blocks(samples, lengths, jobs):
    rows = block_arrays(samples, lengths, jobs)
    for length, x in rows.items():
        check(
            np.all(x[:2, ..., 2] == 0)
            and np.all(x[0, ..., 1] == 0)
            and np.all(x[0, ..., 4] == 0)
            and np.all(x[:2, ..., 5:7] == 1)
            and np.all(x[0, ..., 7] == 0)
            and np.all(x[1, ..., 7] == 1),
            "inconsistent canonical moments",
        )
        for col, multiple in ((0, 1), (3, 2)):
            odds = multiple * P["activity"] * length**3
            check(
                np.allclose(x[0, ..., col], odds / (1 + odds), atol=1e-11, rtol=0)
                and np.allclose(x[1, ..., col + 1], 1 / (1 + odds), atol=1e-11, rtol=0),
                "vacuum normalization failed",
            )
    return rows


def weights(means, double=False):
    """log Π(N) relative to the first count. Trial odds already include zV/(N+1)."""
    col = 3 if double else 0
    up, down = means[:-1, col], means[1:, col + 1]
    check(
        np.all(up > 0) and np.all(down > 0),
        "lost adjacent overlap",
        "Obtain independent insertion and removal samples across every populated window.",
    )
    return np.r_[0.0, np.cumsum(np.log(up) - np.log(down))]


def balance(logw, k):
    """Solve for equal integrated mass on either side of the fixed edge."""
    n = np.arange(len(logw))
    check(1 <= k < len(n) - 2 and np.isfinite(logw).all() and logw[0] == 0, "invalid branch split or anchor")

    def imbalance(t):
        x = logw + t * n
        return logsumexp(x[: k + 1]) - logsumexp(x[k + 1 :])

    t = brentq(imbalance, -30, 30, xtol=1e-14)
    x = logw + t * n
    p = np.exp(x - logsumexp(x))
    check(abs(p[: k + 1].sum() - 0.5) < 1e-10 and abs(p.sum() - 1) < 1e-10, "unbalanced populations")
    return t, float(logsumexp(x[: k + 1])), p


def screen(p, k):
    lo = int(np.argmax(p[: k + 1]))
    hi = k + 1 + int(np.argmax(p[k + 1 :]))
    edge = max(p[k], p[k + 1])
    check(edge > 0, "unresolved dividing edge")
    barrier = math.log(min(p[lo], p[hi]) / edge)
    upper = float(p[-4:].sum())
    screens = {
        "interior": 0 < lo < k and k + 1 < hi < len(p) - 1,
        "contrast": barrier >= math.log(2),
        "tail": upper < 0.001,
    }
    return {
        "low_peak": lo,
        "high_peak": hi,
        "edge_barrier_kT": barrier,
        "upper_mass": upper,
        "screens": screens,
        "resolved": all(screens.values()),
    }


def estimate(means, length, divider=DIVIDER, double=False, curve=False, *, temp=135):
    volume = length**3
    k = math.floor(divider * volume)
    z = P["activity"] * (2 if double else 1)
    logw = weights(means, double)
    t, branch, p = balance(logw, k)
    n = np.arange(len(p))
    factor = fluid.PA_PER_K_A3 * temp / volume
    width = P["width"]

    def conditional(sel):
        probability = p[sel] / p[sel].sum()
        count = probability @ n[sel]
        energy = probability @ means[sel, 2] / count
        # Hold the branch membership fixed during the two volume perturbations.
        plus = probability @ (np.exp(width * n[sel]) * means[sel, 5])
        minus = probability @ (np.exp(-width * n[sel]) * means[sel, 6])
        mechanical = factor * math.log(plus / minus) / (2 * width)
        return count, energy, mechanical

    g, ug, pg = conditional(n <= k)
    l, ul, pl = conditional(n > k)
    scale = 1000 * fluid.MOLAR / volume
    b2 = volume / 2 * (1 - 2 * math.exp(logw[2] - logw[1]) / (z * volume)) / fluid.MOLAR
    out = dict(
        divider_A3_inv=divider,
        split_after=k,
        activity_A3_inv=z * math.exp(t),
        pressure_Pa=factor * branch,
        low_mol_L=g * scale,
        high_mol_L=l * scale,
        low_mechanical_Pa=pg,
        high_mechanical_Pa=pl,
        energy_gap_J_mol=R * (ug - ul),
        enthalpy_gap_J_mol=R * (ug - ul + temp * branch * (1 / g - 1 / l)),
        B2_cm3_mol=b2,
        **screen(p, k),
    )
    if curve:
        out.update(probability=p.tolist(), mol_L_per_particle=scale)
    if not out["resolved"]:
        out.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="forced partition without resolved peaks",
            fix="Sample larger boxes and longer independent runs or extend the populated range.",
        )
    return out


def summarize(length, x, temp=135):
    def evaluate(values, *args, **kwargs):
        return estimate(values, length, *args, temp=temp, **kwargs)

    means = x.mean(axis=(1, 2))
    primary = evaluate(means, curve=True)
    blocks = x.reshape(len(x), -1, x.shape[-1])
    m = blocks.shape[1]
    total = blocks.sum(axis=1)
    replicates = [evaluate((total - blocks[:, i]) / (m - 1)) for i in range(m)]
    se = {key: float(np.std([a[key] for a in replicates], ddof=0) * math.sqrt(m - 1)) for key in FIELDS}
    seeds = [evaluate(x[:, i].mean(axis=1)) for i in range(x.shape[1])]
    halves = [evaluate(half.mean(axis=(1, 2))) for half in np.split(x, 2, axis=2)]
    # Ratio of variance of block means to frame variance. This can miss long-lived modes.
    variance = means[:, 8] - means[:, 2] ** 2
    scale = np.divide(
        P["steps"] * blocks[:, :, 2].var(axis=1, ddof=1),
        variance,
        out=np.zeros_like(variance),
        where=variance > 0,
    )
    at = int(np.argmax(scale))
    k = primary["split_after"]
    active = np.array(primary["probability"]) > 1e-5
    support = np.flatnonzero(active)
    return {
        "length_A": length,
        "primary": primary,
        "seed_runs": seeds,
        "chronological_halves": halves,
        "double_reference": evaluate(means, double=True),
        "other_dividers": [evaluate(means, d) for d in (0.005, 0.007)],
        "block_SE": se,
        "jackknife_resolved_count": sum(e["resolved"] for e in replicates),
        "mixing": {
            "block_count": m,
            "block_sweeps": P["steps"],
            "worst_energy_scale_sweeps": scale[at],
            "worst_at_N": at,
            "worst_populated_scale_sweeps": float(scale[active].max()),
            "energy_scale_at_split_sweeps": scale[k],
            "population_support_above_1e5_inverse": [int(support[0]), int(support[-1])],
            "minimum_up": float(means[:-1, 0].min()),
            "minimum_down": float(means[1:, 1].min()),
            "minimum_move_fraction": float(means[1:, 7].min()),
        },
    }


def diagnose(blob):
    boxes = [summarize(length, x) for length, x in samples(read_json(blob)).items()]
    # The original approximate closure enters only after reconstructing both distributions.
    pair = forecast.model(virial.frozen("N2", "primary"), stop=-2)
    temp = P["temperature"]
    closure = fluid.sat(pair, temp)
    closure["energy_gap_J_mol"] = closure["heat_J_mol"] - closure["pressure_Pa"] * 0.001 * (
        1 / closure["vapor_mol_L"] - 1 / closure["liquid_mol_L"]
    )
    closure["B2_cm3_mol"] = pair.state(temp).b2 / fluid.MOLAR
    return report(
        schema="fchem.n2.populations.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        model="cutoff_9A",
        temperature_K=temp,
        finite_boxes_only=True,
        boxes=boxes,
        closure=closure,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(diagnose(args.samples.read_bytes()), allow_nan=False, indent=2))
    except (OSError, ValueError, ArithmeticError, KeyError, IndexError, TypeError, RuntimeError) as exc:
        refusal(exc, "unresolved number weights", "Check finite window support, normalization and mixing.")
