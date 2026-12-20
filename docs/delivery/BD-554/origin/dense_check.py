"""Cross new and previous nitrogen samples, measuring both mean count and adjacent probability flow."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import dense
import grand
import grand_check as gc
import populations
import repeat_check
import repeat_grand
import score
import size_windows
import windows
from study import check, number, read_json, refusal, report

METHODS = ("count", "flow", "count_double", "flow_double")


def infer(means, hist, z, lo):
    """Return required log(z*/z) from two identities for each set of trial odds."""
    h = np.asarray(hist, dtype=float)
    check(
        number(z)
        and z > 0
        and h.shape == (len(means),)
        and np.isfinite(h).all()
        and np.all(h >= 0)
        and h.sum() > 0,
        "invalid chemical activity or count histogram",
    )
    p = h / h.sum()
    n = np.arange(lo, lo + len(means))
    out = []
    for col, mult in ((0, 1), (3, 2)):
        ref = mult * windows.PARAMS["activity"]
        offset = math.log(z / ref)
        weights = populations.weights(means, double=mult == 2) + n * offset
        shift = gc.conditional(weights, means[:, 2], n, p @ n)[0]
        # Detailed balance at z* implies p[n+1] d[n+1] = (z*/ref) p[n] u[n].
        # Do not include attempts through either hard wall in the sum.
        up = p[:-1] @ means[:-1, col]
        down = p[1:] @ means[1:, col + 1]
        check(up > 0 and down > 0, "lost directional overlap")
        out.extend([shift, math.log(down / up) - offset])
    return np.asarray(out)


def histograms(rows, jobs):
    counts = []
    for row, job in zip(rows, jobs, strict=True):
        obs = gc.moments(row, job)
        check(
            obs[:, 3].sum() > 0 and obs[:, 4].sum() > 0 and obs[:, 1].mean() > obs[:, 0].mean() ** 2,
            "immobile dense trajectory",
            "Check both starting counts and the insertion probability.",
        )
        counts.append([r["counts"] for r in row["records"]])
    return np.asarray(counts)


def crossing(x, hist, job):
    z = job["activity"]
    lo = job["lower"]
    canonical = x.mean(axis=2).transpose(1, 0, 2)
    counts = hist.sum(axis=1)
    # The first trial has only one pair, hence only an individual-stream sensitivity.
    groups = counts.reshape(-1, 2, counts.shape[-1]).sum(axis=1) if len(counts) > 2 else counts
    m = canonical.mean(axis=0)
    h = groups.mean(axis=0)
    central = infer(m, h, z, lo)
    c = gc.jackknife([infer(r, h, z, lo) for r in gc.omissions(canonical)])
    g = gc.jackknife([infer(m, r, z, lo) for r in gc.omissions(groups)])
    combined = np.hypot(c, g)
    methods = {
        k: {**gc.residual(central[i], combined[i]), "SE_canonical": float(c[i]), "SE_grand": float(g[i])}
        for i, k in enumerate(METHODS)
    }
    n = np.arange(lo, job["upper"] + 1)
    weight = populations.weights(m) + n * math.log(z / windows.PARAMS["activity"])
    value = gc.conditional(weight, m[:, 2], n, (h / h.sum()) @ n)
    return {
        "canonical_streams": len(canonical),
        "grand_streams": len(hist),
        "grand_groups": len(groups),
        "grand_N": float((h / h.sum()) @ n),
        "canonical_N": float(value[1]),
        "grand_stream_N": ((counts @ n) / counts.sum(axis=1)).tolist(),
        "grand_halves_shift": [
            float(infer(m, r.sum(axis=(0, 1)), z, lo)[0]) for r in np.split(hist, 2, axis=1)
        ],
        "canonical_halves_shift": [
            float(infer(r.mean(axis=(1, 2)), h, z, lo)[0]) for r in np.split(x, 2, axis=2)
        ],
        "methods": methods,
    }


def compare(blob):
    plan = list(size_windows.cases())
    header, pairs = dense.protocol(plan)
    raw = read_json(blob)
    check(
        isinstance(raw, dict) and isinstance(raw.get("fixed"), list) and len(raw["fixed"]) == 2,
        "missing fixed-count controls",
    )
    fixed = raw.pop("fixed")
    rows = gc.rows(raw, header)
    L = size_windows.LARGE
    fresh = np.concatenate(
        [populations.block_arrays(part, (L,), jobs)[L] for part, jobs in zip(fixed, pairs, strict=True)],
        axis=1,
    )
    jobs = header["jobs"]
    new = histograms(rows, jobs)
    first = score.load_diagnostic("size.json")
    x, initial = repeat_check.original(first, plan)
    old_jobs = grand.protocol(plan)["jobs"][-2:]
    old = histograms(initial[-2:], old_jobs)
    repeat = score.load_diagnostic("grand-repeat.json")
    sample = (repeat_check.DATA / "N2.grand-repeat.json").read_bytes()
    check(hashlib.sha256(sample).hexdigest() == repeat["input_sha256"], "changed replication")
    rep_plan = repeat_grand.protocol(plan)
    rep_rows = gc.rows(read_json(sample), rep_plan)
    select = [i for i in range(len(rep_plan["jobs"])) if i % 4 >= 2]
    middle = histograms([rep_rows[i] for i in select], [rep_plan["jobs"][i] for i in select])
    lo = jobs[0]["lower"]
    matrix = {
        cname: {
            gname: crossing(c, h, jobs[0]) for gname, h in (("first", old), ("repeat", middle), ("new", new))
        }
        for cname, c in (("first", x[lo:]), ("new", fresh))
    }
    for key, earlier in (("first", first["cases"][-1]["response"]), ("repeat", repeat["fresh_only"])):
        check(
            abs(
                matrix["first"][key]["methods"]["count"]["delta_mu_over_kT"]
                - earlier["dense"]["delta_mu_over_kT"]
            )
            < 1e-10,
            "inconsistent original count response",
        )
    return report(
        schema="fchem.n2.dense-test.v1",
        numerical_only=True,
        finite_boxes_only=True,
        post_reveal=True,
        post_selection=True,
        writes_to_chemdb=False,
        T_K=jobs[0]["temperature"],
        activity_A3_inv=jobs[0]["activity"],
        absolute_limit=gc.LIMIT,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        reference_sha256={k: score.DIAGNOSTICS[k] for k in ("size.json", "grand-repeat.json")},
        primary=matrix["new"]["new"]["methods"]["count"],
        by_canonical_then_grand=matrix,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("samples", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(compare(args.samples.read_bytes()), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "unresolved dense response", "Check both sample types, branch bounds and trial odds.")
