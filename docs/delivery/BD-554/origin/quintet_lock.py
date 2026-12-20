"""Predeclare the next matched MP2 basis and an inexpensive alternative before calculating it."""

import hashlib
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import correlation_check as cc
import score
from study import check, read_json, refusal, report

BASIS = "aug-cc-pv5z"
ANCHOR = 3.32
RATIO = (5**-3 - 4**-3) / (4**-3 - 3**-3)
WORKERS = 4


def inputs():
    old = score.load_diagnostic("H2.correlation.json")
    blob = (HERE / "diagnostics/H2.cc-tz.json").read_bytes()
    check(hashlib.sha256(blob).hexdigest() == old["input_sha256"], "changed hydrogen reference")
    raw = read_json(blob)
    weights, grids, _, _ = cc.prepare(raw)
    triple = np.asarray([r["energies_K"] for r in raw["curves"]])
    correction = triple[:, :, 3] - triple[:, :, 1]
    mp2 = triple[:, :, 1]
    # Use the stored MP2 values directly to avoid subtracting a rounded increment.
    qz = read_json((HERE / "diagnostics/H2.qz.json").read_bytes())
    four = np.asarray([r["energies_K"] for r in qz["curves"]])[:, :, 1]
    check(np.array_equal(four + correction, grids["QZ_dTZ"][1]), "changed pair correction")
    return old, raw, weights, grids, mp2, four, correction


def predict(three, four, anchors=None):
    check(
        three.shape == four.shape == (9, len(cc.R)) and np.isfinite([three, four]).all(),
        "invalid basis geometry",
    )
    delta = four - three
    if anchors is None:
        return four + RATIO * delta
    index = cc.R.index(ANCHOR)
    check(
        anchors.shape == (9,) and np.isfinite(anchors).all() and np.all(abs(delta[:, index]) > 1e-6),
        "unsupported calibration pose",
    )
    return four + ((anchors - four[:, index]) / delta[:, index])[:, None] * delta


def design():
    old, raw, _, _, three, four, _ = inputs()

    # Predict the bulk of the change at the observable level as a separate control.
    def extrapolate(a, b):
        return b + RATIO * (b - a)

    def classical(key, t):
        return old["classical"][key]["B2_cm3_mol"][str(t)]

    return report(
        schema="fchem.h2.5z-plan.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.correlation.json"],
        parent=score.FROZEN["H2"],
        basis=BASIS,
        pyscf=raw["pyscf"],
        bond_A=raw["bond_A"],
        r_A=list(cc.R),
        orientations=[r["orientation"] for r in raw["curves"]],
        methods=["DF-RHF", "DF-MP2"],
        frozen_core_per_H=0,
        correction="CCSD(T) - MP2 at TZ at each pose",
        ratio=RATIO,
        MP2_forecast_K=predict(three, four).tolist(),
        calibration_A=ANCHOR,
        calibration_count=9,
        reserved_count=225,
        surrogate="Scale the QZ minus TZ MP2 curve by the 5Z minus QZ / QZ minus TZ ratio at 3.32 A per angle.",
        T_K=list(cc.TEMPS),
        classical_forecast=[extrapolate(classical("TZ_direct", t), classical("QZ_dTZ", t)) for t in cc.TEMPS],
        quantum_forecast=[
            extrapolate(*(r["B2"][k][-1]["mean"] for k in ("TZ_direct", "QZ_dTZ"))) for r in old["paired"]
        ],
        energy_floor_K=0.2,
        energy_relative=0.10,
        B2_tolerance=0.2,
        stability_floor=1.0,
        stability_relative=0.05,
        gates=[
            "Signed error is prediction minus direct. Every MP2 pose must meet max(0.2 K, 10% absolute direct).",
            "Report no change, inverse cubic and nine-anchor results on the same 225 reserved poses.",
            "For each prediction require all six classical and quantum B2 errors within 0.20 cm3/mol and no sign change.",
            "Apply 0.20 to absolute mean plus three paired SE for quantum differences.",
            "Report 5Z versus QZ stability separately at max(1 cm3/mol, 5% absolute 5Z), and record each sign reversal.",
            "No refit, no new experimental claim. Do not infer convergence of correlation or nuclear motion.",
        ],
        workers=WORKERS,
        time_limit_s=2150,
        max_worker_MiB=2400,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(design(), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, KeyError, IndexError, TypeError, ValueError, RuntimeError) as exc:
        refusal(exc, "invalid basis forecast", "Check the original hydrogen surfaces and geometry.")
