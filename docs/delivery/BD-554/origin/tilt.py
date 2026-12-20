"""Prospective rigid-H2 angular test. Seal predictions from six anchors before target jobs."""

import argparse
import hashlib
import json
import math
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import triple
from study import check, refusal, report

LOCK = "H2.tilt-lock.json"
PREDICTIONS = "H2.tilt-predictions.json"
RAW = "H2.tilt.json"
SCORE = "H2.tilt-score.json"
SCHEMA = "fchem.h2.tilt.v1"


def design():
    prior = triple.protocol()
    _, dz, _ = score.hydrogen_excitation()
    radii = [2.95, 3.96]
    check(not any(r in radii for _, _, r in prior["jobs"]), "previously exposed radius")
    anchors = [1, 4, 7]
    targets = [i for i in range(9) if i not in anchors]
    return report(
        schema="fchem.h2.tilt-lock.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        sources={**prior["sources"], triple.LOCK: score.DIAGNOSTICS[triple.LOCK]},
        **{
            k: prior[k]
            for k in (
                "orientations",
                "bond_A",
                "hartree_K",
                "pyscf",
                "basis",
                "orbitals",
                "frozen",
                "levels",
                "tolerances",
                "max_s",
                "max_MiB",
                "blas_threads",
                "workers",
            )
        },
        radii_A=radii,
        T_K=score.load_diagnostic("H2.excitation-lock.json")["T_K"],
        anchor_indices=anchors,
        dz_K=[[v[dz["r_A"].index(r)] for v in dz["errors"]["excitation"]["actual_K"]] for r in radii],
        jobs=[["dz", 0, radii[0]], ["dz", 8, radii[1]]]
        + [["tz", i, r] for r in radii for i in anchors]
        + [["tz", i, r] for r in radii for i in targets]
        + [["tight", 0, radii[0]]],
        limits={
            **{k: prior["limits"][k] for k in ("repeat_K", "replay_K", "ghost_K", "residual_factor")},
            "mae_K": 0.025,
            "max_K": 0.060,
            "fraction_of_each_mae": 0.5,
            "mean_K": 0.020,
            "relative_shell": 0.02,
        },
        rules=[
            "DZ grid, TZ changes at 2.70, 3.32 and 4.55 A, prior gas and experimental comparisons exposed.",
            "For each radius shift each DZ correction by the TZ minus DZ difference at the same tilts and 90 degree twist.",
            "Compare unchanged DZ and a single weighted mean offset. Write all estimates before any other TZ twist.",
            "At EACH radius require all six target changes negative, six-pose MAE <= 0.025 K and <= half each baseline MAE, max error <= 0.060 K.",
            "Also require absolute error of the nine-pose weighted change <= 0.020 K and <= 2% relative error in every local classical integrand change.",
            "Hold conventional TZ CCSD(T) fixed for the shell comparisons. Keep the original control limits and withhold scores if any fail.",
            "Both radii must pass. No integrated B2, basis convergence or experimental claim.",
        ],
    )


def protocol():
    cfg = score.load_diagnostic(LOCK)
    check(cfg == design(), "changed angular test plan")
    return cfg


def encode(data):
    return (json.dumps(data, indent=2, allow_nan=False) + "\n").encode()


def forecast(cfg, anchors):
    """No target energies, coordinates at other radii or averaged errors enter this function."""
    expected = [(i, r) for r in cfg["radii_A"] for i in cfg["anchor_indices"]]
    check(
        [(i, r) for k, i, r in (x["job"] for x in anchors) if k == "tz"] == expected
        and len(anchors) == len(expected),
        "unexpected forecast inputs",
    )
    shifts = {}
    for row in anchors:
        _, i, r = row["job"]
        a, b, d = [f["energies"] for f in row["hartree"]]
        cc, ci = [math.fsum((d[j], -a[j], -b[j])) * cfg["hartree_K"] for j in (2, 3)]
        shifts[i, r] = ci - cc
    rows = []
    for r, dz in zip(cfg["radii_A"], cfg["dz_K"], strict=True):
        delta = [shifts[i, r] - dz[i] for i in cfg["anchor_indices"]]
        weights = [a[3] for a in cfg["orientations"]]
        pooled = math.fsum(w * delta[i // 3] for i, w in enumerate(weights))
        for i, value in enumerate(dz):
            rows.append(
                {
                    "r_A": r,
                    "pose": i + 1,
                    "anchor": i in cfg["anchor_indices"],
                    "dz_K": value,
                    "pooled_K": value + pooled,
                    "polar_K": value + delta[i // 3],
                }
            )
    return report(
        schema="fchem.h2.tilt-predictions.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[LOCK],
        anchors_sha256=hashlib.sha256(encode(anchors)).hexdigest(),
        rows=rows,
    )


def calculate(folder, spent):
    cfg = protocol()
    predictions, raw = folder / PREDICTIONS, folder / RAW
    check(folder.is_dir() and not os.path.lexists(predictions), "need fresh prediction and output paths")
    digest = None

    def seal(job, rows):
        nonlocal digest
        if len(rows) == 8:
            check(job == cfg["jobs"][8] and digest is None, "wrong prediction boundary")
            blob = encode(forecast(cfg, rows[2:]))
            with predictions.open("xb") as f:
                f.write(blob)
                f.flush()
                os.fsync(f.fileno())
            digest = hashlib.sha256(blob).hexdigest()
            print("predictions before targets", digest, file=sys.stderr, flush=True)
        if len(rows) >= 8:
            check(digest == hashlib.sha256(predictions.read_bytes()).hexdigest(), "forecast changed")

    result = triple.run_jobs(raw, spent, cfg, LOCK, SCHEMA, seal)
    check(digest and digest == hashlib.sha256(predictions.read_bytes()).hexdigest(), "lost predictions")
    result["predictions_sha256"] = digest
    with raw.open("xb") as f:
        f.write(encode(result))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--spent-s", type=int, default=0)
    args = parser.parse_args()
    try:
        if args.output_dir:
            calculate(args.output_dir, args.spent_s)
        else:
            sys.stdout.buffer.write(encode(design()))
    except (
        ValueError,
        RuntimeError,
        TypeError,
        KeyError,
        IndexError,
        ArithmeticError,
        ImportError,
        OSError,
    ) as exc:
        refusal(
            exc, f"unsupported tilt test ({exc})", "Check the fixed inputs, paths and remaining budget."
        )
