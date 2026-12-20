"""Supplementary forecast at intermediate distances. Read only the older electronic data."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import tilt
import triple
import triple_check
from study import check, refusal, report

LOCK = "H2.tilt-radial.json"


def interpolate(offsets, pose, r):
    """Interpolate r^6 times the basis change linearly in 1/r. Copy the scaled twist contrast."""
    mid = 3.32
    check(2.70 <= r <= 4.55 and 1 <= pose <= 9, "outside the old angular or radial grid")
    anchor = 2 + 3 * ((pose - 1) // 3)
    left, right = (2.70, mid) if r <= mid else (mid, 4.55)
    w = (1 / r - 1 / right) / (1 / left - 1 / right)
    center = w * left**6 * offsets[anchor, left] + (1 - w) * right**6 * offsets[anchor, right]
    contrast = mid**6 * (offsets[pose, mid] - offsets[anchor, mid])
    return (center + contrast) / r**6


def design():
    cfg = tilt.protocol()
    old = triple_check.archived()
    check(old["usable"], "unresolved original CI controls")
    offsets = {(x["pose"], x["r_A"]): -x["error_K"] for x in old["comparison"]["rows"]}
    rows = []
    for r, dz in zip(cfg["radii_A"], cfg["dz_K"], strict=True):
        for pose, base in enumerate(dz, start=1):
            check((pose, r) not in offsets, "previously observed radius")
            rows.append({"r_A": r, "pose": pose, "radial_K": base + interpolate(offsets, pose, r)})
    return report(
        schema="fchem.h2.tilt-radial.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in (triple.SCORE, tilt.LOCK)},
        rules=[
            "Supplementary test registered while the new 90 degree jobs were running, before inspecting any new energies or computing target twists.",
            "Hold the old scaled twist contrast fixed, interpolate the scaled right-angle offset in inverse distance, and add to DZ.",
            "Predict all six other twists negative at each radius. Use the same MAE, maximum, weighted mean and shell limits as the anchor study.",
            "Require at most half unchanged DZ MAE on the six twists at each radius. Report the six anchor errors and comparison with fresh anchors separately.",
            "No threshold against fresh or pooled anchors. Require both radii. No extrapolation or integrated gas conclusion.",
        ],
        limits=cfg["limits"],
        rows=rows,
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(design()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "cannot interpolate the correction", "Check the original 15 poses and the DZ grid.")
