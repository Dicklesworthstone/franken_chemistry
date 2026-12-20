"""Compare two finite nitrogen boxes at the same reservoir activity, without refitting either law."""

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
import bridge
import crossing_check as exchange
import crossing_response as inverse
import grand_check as gc
import score
from study import check, number, refusal, report

ACTIVITIES = tuple(i / 1e6 for i in range(693, 718))


def at_activity(hist, split, z, target):
    check(
        number(target) and number(z) and z > 0 and target > 0 and abs(target / z - 1) <= 0.03,
        "activity outside the local comparison",
    )
    weights = hist * np.exp(np.arange(len(hist)) * math.log(target / z))
    vapor, liquid = weights[: split + 1], weights[split + 1 :]
    check(
        np.isfinite(weights).all() and weights.min() >= 0 and min(vapor.sum(), liquid.sum()) > 0,
        "incomplete phase distribution",
    )
    return float(liquid.sum() / weights.sum())


def summarize(hist, split, z, temperature, activities):
    deciles = [inverse.response(hist, p, z, temperature, split) for p in inverse.TARGETS]
    low, mid, high = deciles
    # d log(p_l / p_v) / d log z = <N>_l - <N>_v. At equal mass this is 4 dp_l/d log z.
    gap = 4 * mid["d_probability_d_log_activity"]
    width = high["delta_mu_J_mol"] - low["delta_mu_J_mol"]
    check(gap > 0 and width > 0, "degenerate transition")
    tangent = 2 * math.log(9) * R * temperature / gap
    return {
        "z10": low["activity_A3_inv"],
        "z50": mid["activity_A3_inv"],
        "z90": high["activity_A3_inv"],
        "width_J_mol": width,
        "gap_molecules": gap,
        "tangent_width_J_mol": tangent,
        "width_minus_tangent_J_mol": width - tangent,
        "liquid": [at_activity(hist, split, z, a) for a in activities],
    }


def archived():
    """Recover weighted block histograms from the two independent exchange studies."""
    small = score.load_diagnostic("crossing.json")
    large = score.load_diagnostic("bridge-score.json")
    header, _, lock = bridge.protocol()
    check(
        small["interaction"] == lock["interaction"]
        and small["cutoff_A"] == lock["cutoff_A"] == 9
        and small["T_K"] == large["T_K"] == lock["T_K"]
        and small["length_A"] == 18.5
        and large["length_A"] == 21.5
        and large["lock_sha256"] == header["lock_sha256"]
        and large["input_sha256"] == score.DIAGNOSTICS["N2.bridge.json"]
        and {s["seed"] for s in small["streams"]}.isdisjoint(s["seed"] for s in large["streams"]),
        "incompatible exchange archives",
    )
    blob = (HERE / "diagnostics/N2.crossing.json").read_bytes()
    check(hashlib.sha256(blob).hexdigest() == small["input_sha256"], "changed small-box draws")
    _, x, _ = exchange.sample_blocks(blob)
    design = header["crossing"]
    core = design["vapor"], design["liquid"]
    rows = gc.rows(score.load_diagnostic("N2.bridge.json"), header)
    y = np.stack(
        [
            exchange.validate_stream(r, j, design, lock["split_after"], core)[0]
            for r, j in zip(rows, header["jobs"], strict=True)
        ]
    )
    for data, blocks in ((small, x), (large, y)):
        hist = blocks[:, :, 0]
        law = hist.sum(axis=(0, 1))
        check(
            data["resolved"] is True
            and all(data["gates"].values())
            and hist.shape[:2] == (6, 32)
            and np.allclose(law / law.sum(), data["unbiased_probability"], rtol=1e-11, atol=0),
            "unresolved or changed exchange law",
        )
        yield data, hist


def uncertainty(samples):
    """Keep the larger error of whole-stream and contiguous 80k deletions for each output."""
    errors = [np.asarray(gc.jackknife(group)) for group in samples]
    result = np.maximum(*errors)
    check(np.isfinite(result).all(), "nonfinite sampling error")
    return result.tolist()


def series(hist, split, z, temperature, activities):
    def measure(h):
        return summarize(h, split, z, temperature, activities)

    row = measure(hist.sum(axis=(0, 1)))
    reps = [[measure(h) for h in group] for group in exchange.omissions(hist)]
    # Recompute width and the tangent residual *before* taking each jackknife.
    row["se"] = {k: uncertainty([[r[k] for r in group] for group in reps]) for k in row}
    return row, reps


def ratio(a, b, volume_ratio):
    return volume_ratio * b["width_J_mol"] / a["width_J_mol"]


def compare(activities=ACTIVITIES):
    check(
        len(activities) > 0 and all(number(v) and ACTIVITIES[0] <= v <= ACTIVITIES[-1] for v in activities),
        "activity outside the shared central range",
        "Supply a nitrogen activity from 0.000693 through 0.000717 in inverse cubic angstroms.",
    )
    boxes, deletions = [], []
    for data, hist in archived():
        args = data["split_after"], data["activity_A3_inv"], data["T_K"]
        out, reps = series(hist, *args, activities)
        check(out["z10"] <= min(activities) <= max(activities) <= out["z90"], "unbracketed activity")
        boxes.append({**out, "length_A": data["length_A"], "split_after": data["split_after"]})
        deletions.append(reps)
    a, b = boxes
    scale = (b["length_A"] / a["length_A"]) ** 3
    # Each box is a separate stratum: varying the first never deletes draws from the second.
    left = uncertainty([[ratio(r, b, scale) for r in group] for group in deletions[0]])
    right = uncertainty([[ratio(a, r, scale) for r in group] for group in deletions[1]])
    return report(
        schema="fchem.n2.rounding.v1",
        post_reveal=True,
        exploratory=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        inputs={n: score.DIAGNOSTICS[n] for n in ("crossing.json", "bridge-score.json")},
        T_K=data["T_K"],
        activity_A3_inv=list(activities),
        boxes=boxes,
        large_minus_small=(np.array(b["liquid"]) - a["liquid"]).tolist(),
        difference_se=np.hypot(b["se"]["liquid"], a["se"]["liquid"]).tolist(),
        volume_ratio=scale,
        scaled_width_ratio=ratio(a, b, scale),
        scaled_width_ratio_se=math.hypot(left, right),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--activity", help="Common reservoir activity in Å⁻³, 0.000693 to 0.000717.")
    args = cli.parse_args()
    try:
        query = ACTIVITIES if args.activity is None else [float(args.activity)]
        print(json.dumps(compare(query), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "cannot compare phase weights", "Check nitrogen samples, conditions and activity.")
