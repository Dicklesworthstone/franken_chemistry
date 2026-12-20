"""Evaluate fresh grand samples in whole four-stream groups, retaining all first-run failures."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import grand
import grand_check as gc
import populations
import repeat_grand
import score
import size_windows
from study import check, read_json, refusal, report

DATA = Path(__file__).resolve().parent / "diagnostics"
KEYS = ("gas", "dense", "gas_minus_dense")


def original(first, plan):
    def load(name):
        blob = (DATA / name).read_bytes()
        check(hashlib.sha256(blob).hexdigest() == first["input_sha256"][name], "changed initial sample")
        return read_json(blob)

    header, jobs, _, _ = plan[-1]
    L = size_windows.LARGE
    rows = gc.rows(load("N2.size.windows.json")[-1], header)
    x = populations.validated_blocks(rows, (L,), jobs)[L]
    protocol = grand.protocol(plan)
    initial = gc.rows(load("N2.grand.json"), protocol)[-4:]
    check(
        gc.compare(x, initial, protocol["jobs"][-4:]) == first["cases"][-1]["response"],
        "first test no longer reproduces",
    )
    return x, initial


def subgroup(rows, jobs):
    streams = np.array([gc.moments(r, j) for r, j in zip(rows, jobs, strict=True)])
    # Keep pairs together, so a replicate deletes both starting conditions.
    return streams.reshape(2, -1, streams.shape[-1])


def shifts(means, obs, jobs):
    gas = gc.branch(means, obs[0], jobs[0])[0]
    dense = gc.branch(means, obs[1], jobs[2])[0]
    return np.array([gas, dense, gas - dense])


def original_noise(means, blocks, jobs):
    # Independent initial grand blocks, without the canonical contribution.
    errors = []
    for series, job in zip(blocks, jobs[::2], strict=True):
        rep = [gc.branch(means, m, job)[0] for m in gc.omissions(series)]
        errors.append(gc.jackknife(rep))
    return np.array([*errors, math.hypot(*errors)])


def projection(rows, jobs, means):
    """How much of the dense energy difference remains at the actual sampled counts?"""
    n = np.arange(jobs[2]["lower"], jobs[2]["upper"] + 1)
    records = [b for i, r in enumerate(rows) if i % 4 >= 2 for b in r["records"]]
    freq = np.sum([b["counts"] for b in records], axis=0)
    obs = float(np.mean([b["mean_U_K"] for b in records]))
    conditional = float(freq @ means[n, 2] / freq.sum())
    return {
        "grand_U_K": obs,
        "canonical_at_observed_counts_K": conditional,
        "remaining_difference_K": conditional - obs,
    }


def compare(blob):
    plan = list(size_windows.cases())
    header = repeat_grand.protocol(plan)
    rows = gc.rows(read_json(blob), header)
    jobs = header["jobs"]
    check(len(rows) == len(jobs) == 4 * repeat_grand.REPEATS, "incomplete replication")
    first = score.load_diagnostic("size.json")
    case = first["cases"][-1]
    x, initial = original(first, plan)
    repeats = []
    groups = []
    for i in range(0, len(rows), 4):
        sample, subset = rows[i : i + 4], jobs[i : i + 4]
        repeats.append(gc.compare(x, sample, subset))
        groups.append(subgroup(sample, subset).mean(axis=1))
    groups = np.asarray(groups)
    blocks = x.reshape(len(x), -1, x.shape[-1]).transpose(1, 0, 2)
    means = blocks.mean(axis=0)
    fresh = groups.mean(axis=0)
    initial_jobs = grand.protocol(plan)["jobs"][-4:]
    base = subgroup(initial, initial_jobs)
    old = base.mean(axis=1)
    four = jobs[:4]
    delta = shifts(means, fresh, four)
    diff = shifts(means, old, four) - delta
    new_se = gc.jackknife([shifts(means, g, four) for g in gc.omissions(groups)])
    old_se = original_noise(means, base, four)
    deletions = gc.omissions(blocks)
    common = np.array([shifts(c, fresh, four) for c in deletions])
    canonical_se = gc.jackknife(common)
    change_se = gc.jackknife(np.array([shifts(c, old, four) for c in deletions]) - common)
    se = np.hypot(new_se, canonical_se)
    combined = np.hypot(change_se, np.hypot(new_se, old_se))
    pooled = {}
    for i, key in enumerate(KEYS):
        pooled[key] = {
            **gc.residual(delta[i], se[i]),
            "SE_grand_repeats": float(new_se[i]),
            "SE_canonical": float(canonical_se[i]),
            "first_minus_fresh": float(diff[i]),
            "SE_first_minus_fresh": float(combined[i]),
            "first_difference_beyond_3SE": bool(abs(diff[i]) > 3 * combined[i]),
            "repeats_within": sum(r[key]["within"] for r in repeats),
            "repeats_beyond_3SE": sum(r[key]["beyond_3SE"] for r in repeats),
        }
        if i < 2:
            pooled[key]["grand_N"] = float(fresh[i, 0])
            pooled[key]["SE_grand_N"] = float(gc.jackknife(gc.omissions(groups[:, i, 0])))
    result = report(
        schema="fchem.n2.grand-repeat-test.v1",
        numerical_only=True,
        finite_boxes_only=True,
        post_reveal=True,
        post_selection=True,
        writes_to_chemdb=False,
        T_K=case["T_K"],
        first_result_sha256=score.DIAGNOSTICS["size.json"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        first=case["response"],
        fresh_only=pooled,
        individual=repeats,
        dense_energy_diagnostic={
            "first": projection(initial, initial_jobs, means),
            "fresh": projection(rows, jobs, means),
        },
    )
    if not all(r["mobile"] for r in repeats):
        result.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="insufficient particle exchange",
            fix="Collect independent mobile trajectories from both starting conditions.",
        )
    return result


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("samples", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(compare(args.samples.read_bytes()), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(
            exc,
            "unresolved grand replication",
            "Check the first result, independent samples and group design.",
        )
