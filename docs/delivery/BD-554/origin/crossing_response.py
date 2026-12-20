"""Which activity gives a requested liquid probability in the 103.91 K nitrogen box?"""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.constants import R

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import crossing_check as analysis
import grand_check
import score
from study import check, number, refusal, report

TARGETS = (0.1, 0.5, 0.9)


def response(hist, target, z, t, k=analysis.K):
    check(
        number(target) and 0.1 <= target <= 0.9,
        "probability outside the finite-box study",
        "Choose a liquid probability between 0.10 and 0.90.",
    )
    s = analysis.shift_for_probability(hist, target, k)
    n = np.arange(len(hist))
    p = hist * np.exp(n * s)
    p /= p.sum()
    liquid = n > k
    mass = p[liquid].sum()
    check(abs(mass - target) < 1e-10, "unresolved phase probability")
    # Differentiating the normalized weights gives Cov(1_liquid, N).
    derivative = p[liquid] @ n[liquid] - mass * (p @ n)
    return {
        "probability": target,
        "activity_A3_inv": z * math.exp(s),
        "change_pct": 100 * math.expm1(s),
        "delta_mu_J_mol": R * t * s,
        "d_probability_d_log_activity": float(derivative),
    }


def estimates(targets, hist, groups, z, t, split):
    rows = []
    for target in targets:
        row = response(hist, target, z, t, split)
        reps = [[response(a, target, z, t, split) for a in group] for group in groups]
        row["SE"] = {
            k: max(float(grand_check.jackknife([r[k] for r in samples])) for samples in reps)
            for k in row
            if k != "probability"
        }
        rows.append(row)
    return rows


def query(targets):
    archived = score.load_diagnostic("crossing.json")
    raw = (HERE / "diagnostics/N2.crossing.json").read_bytes()
    check(
        archived["resolved"] is True
        and all(archived["gates"].values())
        and archived["input_sha256"] == hashlib.sha256(raw).hexdigest(),
        "unresolved or changed crossing study",
        "Use the original resolved exchange samples.",
    )
    header, x, _ = analysis.sample_blocks(raw)
    z = header["jobs"][0]["activity"]
    t = header["jobs"][0]["temperature"]
    hist = x[:, :, 0].sum(axis=(0, 1))
    groups = analysis.omissions(x[:, :, 0])
    rows = estimates(targets, hist, groups, z, t, analysis.K)
    return report(
        schema="fchem.n2.crossing-response.v1",
        post_reveal=True,
        exploratory=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        crossing_sha256=score.DIAGNOSTICS["crossing.json"],
        T_K=t,
        length_A=header["jobs"][0]["length"],
        reference_activity_A3_inv=z,
        targets=rows,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--liquid-probability", help="Decimal from 0.10 to 0.90. Default reports 0.10, 0.50 and 0.90."
    )
    args = parser.parse_args()
    try:
        targets = TARGETS if args.liquid_probability is None else [float(args.liquid_probability)]
        print(json.dumps(query(targets), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "unresolved response", "Check the archived run and the target probability.")
