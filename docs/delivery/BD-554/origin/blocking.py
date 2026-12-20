"""Retrospective time and starting-state sensitivity for two archived crossing runs."""

import hashlib
import json
import math
import sys
from itertools import product
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bridge
import crossing_check as exchange
import grand_check as gc
import score
from study import check, read_json, refusal, report


def odds(weights):
    gas, liquid = weights
    check(
        min(gas, liquid) > 0,
        "incomplete phase support in a contrast",
        "Resolve both phases in each half and retained group.",
    )
    return math.log(liquid / gas)


def contrast(pairs):
    """Two groups per independent unit. Preserve total phase weights within each group."""

    def shift(x):
        left, right = x.sum(axis=0)
        return odds(right) - odds(left)

    observed = shift(pairs)
    reps = [shift(np.delete(pairs, i, axis=0)) for i in range(len(pairs))]
    # At stationarity, time reversal of any single reversible stream
    # exchanges its halves. For starts, swap only within matched bias pairs.
    changes = [
        shift(np.stack([pair[::-1] if flip else pair for pair, flip in zip(pairs, flips, strict=True)]))
        for flips in product((False, True), repeat=len(pairs))
    ]
    return {
        "log_odds_shift": observed,
        "paired_se": float(gc.jackknife(reps)),
        "by_pair": [odds(b) - odds(a) for a, b in pairs],
        "as_extreme": sum(abs(v) >= abs(observed) - 1e-12 for v in changes),
        "assignments": len(changes),
    }


def scan(weights, k, steps):
    """Preserve stream boundaries even in the shortest deletions."""
    check(
        weights.shape[:3] == (6, 32, 3)
        and 0 <= k < weights.shape[-1] - 1
        and np.isfinite(weights).all()
        and (weights[:, :, (0, 2)] >= 0).all(),
        "inconsistent crossing blocks",
    )

    def phases(h):
        return np.stack((h[..., : k + 1].sum(axis=-1), h[..., k + 1 :].sum(axis=-1)), axis=-1)

    w = phases(weights[:, :, 0])
    w2 = phases(weights[:, :, 2]).sum(axis=(0, 1))
    totals = w.sum(axis=(0, 1))
    ratio = odds(totals)
    check(min(w2) > 0, "missing squared phase weights")
    # Independent-sweep delta method for log(sum_l / sum_g). The groups
    # are disjoint, so the two centered terms cancel in the influence mean.
    iid_se = math.sqrt(float(np.sum(w2 / totals**2)))
    curve = []
    for blocks in (1, 2, 4, 8, 16, 32):
        groups = w.reshape(6, -1, blocks, 2).sum(axis=2).reshape(-1, 2)
        se = float(gc.jackknife([odds(row) for row in exchange.deletions(groups)]))
        check(
            se > 1e-14,
            "degenerate deletion variance",
            "Obtain independent realizations with nonzero phase variance.",
        )
        curve.append(
            {
                "sweeps": steps * blocks,
                "groups": len(groups),
                "se": se,
                "variance_over_independent": (se / iid_se) ** 2,
            }
        )
    return {
        "log_ratio": ratio,
        "independent_sweep_se": iid_se,
        "deletions": curve,
        "late_minus_early": contrast(w.reshape(6, 2, 16, 2).sum(axis=2)),
        "liquid_minus_vapor_start": contrast(w.sum(axis=1).reshape(3, 2, 2)),
    }


def diagnose():
    out = []
    for name, source in (("crossing", "crossing.json"), ("bridge", "bridge-score.json")):
        old = score.load_diagnostic(source)
        blob = (HERE / "diagnostics" / f"N2.{name}.json").read_bytes()
        check(
            old["resolved"] is True and old["input_sha256"] == hashlib.sha256(blob).hexdigest(),
            "unresolved or altered crossing record",
        )
        k = old["split_after"]
        if name == "crossing":
            header, weights, _ = exchange.sample_blocks(blob)
            reference_se = old["SE"]
        else:
            header, _, _ = bridge.protocol()
            design = header["crossing"]
            core = design["vapor"], design["liquid"]
            rows = gc.rows(read_json(blob), header)
            weights = np.stack(
                [
                    exchange.validate_stream(row, job, design, k, core)[0]
                    for row, job in zip(rows, header["jobs"], strict=True)
                ]
            )
            reference_se = old["log_ratio_error"]["se"]
        jobs = header["jobs"]
        check(
            all(
                j["steps"] == 20000 and j["blocks"] == 32 and (j["initial"] <= k) == (i % 2 == 0)
                for i, j in enumerate(jobs)
            )
            and all(a.get("tilt") == b.get("tilt") for a, b in zip(jobs[::2], jobs[1::2], strict=True)),
            "unmatched starting states",
        )
        row = scan(weights, k, jobs[0]["steps"])
        check(
            math.isclose(row["log_ratio"], old["log_ratio"], abs_tol=1e-12)
            and math.isclose(max(row["deletions"][i]["se"] for i in (2, 5)), reference_se, abs_tol=1e-12),
            "failed to reproduce the locked phase-weight score",
        )
        out.append(
            {
                "length_A": old["length_A"],
                "source_sha256": score.DIAGNOSTICS[source],
                "locked_se": reference_se,
                **row,
            }
        )
    return report(
        schema="fchem.n2.blocking.v1",
        post_reveal=True,
        exploratory=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        cases=out,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "unresolved time comparison", "Check the paired streams and phase support.")
