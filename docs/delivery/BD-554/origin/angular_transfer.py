"""Predict the full QZ interaction from a coarse calculation and a finer, cheaper surface."""

import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import increment
import score
import virial
import well
import well_lock as plan
import well_predict as predict
from study import check, read_json, refusal, report


def reference(lock):
    raw = increment.fixed_inputs()[0]
    virial.validate(raw)
    check(raw["bond_A"] == lock["bond_A"] and raw["r_A"] == lock["r_A"], "incompatible angular parent")
    return tuple(virial.grid(raw, k)[0]["composite"] for k in ("coarse", "fine"))


def transfer(lock, target, coarse, fine):
    """Fit the residual on the coarse grid, keeping the finer parent's angular structure."""
    check(
        target.shape == coarse.shape == (9,) and fine.shape == (24,) and np.isfinite(fine).all(),
        "unsupported angular transfer",
    )
    residual = predict.angles(lock, target - coarse)
    return fine + residual["predicted_K"]["harmonics"]


def grid(lock, values):
    coarse, fine = reference(lock)
    check(values.shape == coarse.shape, "incomplete angular transfer")
    return np.column_stack(
        [transfer(lock, x, a, b) for x, a, b in zip(values.T, coarse.T, fine.T, strict=True)]
    )


def design(rows):
    lock = well.protocol()
    check(predict.predict(rows) == score.load_diagnostic("H2.well-prediction.json"), "changed training set")
    r = 3.32
    j = plan.R.index(r)
    coarse, fine = reference(lock)
    target = np.array([row["energies_K"][3] for row in rows if row["job"][2] == r])
    direct = predict.angles(lock, target)["predicted_K"]
    hybrid = transfer(lock, target, coarse[:, j], fine[:, j])
    return report(
        schema="fchem.h2.angular-transfer.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.well-prediction.json"],
        parent=score.DIAGNOSTICS["comparison.json"],
        r_A=r,
        coarse_K=target.tolist(),
        predicted_K={"cells": direct["cells"], "harmonics": direct["harmonics"], "transfer": hybrid.tolist()},
        rms_K=0.15,
        max_K=0.4,
        B2_limit=0.2,
        quadrature_limit=0.001,
        rules=[
            "Require lower weighted RMS than either coarse alternative on 24 QZ CCSD(T) poses.",
            "Apply the transfer separately to MP2 5Z with QZ increment at all 26 distances.",
            "Compare the 24 cells and the smooth rank-four projection to the 9 cells on the same paths.",
            "Keep the 19 A cutoff. Include three paired SE at each temperature. Check order 6 against 8.",
        ],
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("anchors", type=Path)
    try:
        print(json.dumps(design(read_json(cli.parse_args().anchors.read_bytes())), indent=2, allow_nan=False))
    except (KeyError, TypeError, IndexError, ValueError, OSError, ArithmeticError) as exc:
        refusal(exc, "invalid angular transfer", "Check the training poses and the matched lower basis.")
