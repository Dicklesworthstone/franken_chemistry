"""Predict a nine-direction H2 mean before evaluating the last four directions."""

import hashlib
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import sparse_mean
import stretch_basis as plan
import stretch_basis_check as basis
from study import check, report

R = 3.48
LOCK = "H2.sparse-trial-lock.json"
RAW = "H2.sparse-trial.json"
PRED = "H2.sparse-trial.prediction.json"
SCORE = "H2.sparse-trial-score.json"
SCHEMA = "fchem.h2.sparse-trial.v1"


def design():
    old = plan.protocol()
    grid = old["orientations"]
    rule = sparse_mean.quadrature(grid)
    known = rule["indices"]
    held = [i for i in range(9) if i not in known]
    check(
        rule == score.load_diagnostic(sparse_mean.ARCHIVE)["rule"]
        and R in old["r_A"]
        and all(job[2] != R for job in old["jobs"])
        and held == [2, 4, 6, 7],
        "changed sparse rule or reserved displacements",
    )
    reference = basis.inputs(old)
    five, qz, _, weights = reference
    training = score.load_diagnostic(plan.RAW)["rows"][: old["training_count"]]
    idx = old["r_A"].index(R)
    baseline = basis.fit(training, old, reference)["6"][:, idx]
    w = np.array(grid)[:, 3]

    def jobs(label, indices):
        return [
            [label, i, R, j, k]
            for i in indices
            for j in (0, 1)
            for k in (0, 1)
            if grid[i][0] != grid[i][1] or j <= k
        ]

    first = jobs("train", known)
    reserve = jobs("hold", held)
    controls = [
        ["rigid", 1, R, 0, 0],
        ["rigid", 7, R, 0, 0],
        ["control", 4, 3.32, 0, 1],
        ["repeat", 0, R, 0, 1],
        ["repeat", 3, R, 1, 0],
        ["repeat", 4, R, 0, 1],
    ]
    check(len(first) == 17 and len(reserve) == 13, "changed displacement cost")
    keys = (
        "pyscf",
        "qz",
        "five",
        "hartree_K",
        "rigid_A",
        "rule",
        "T_K",
        "tolerances",
        "repeat_tolerances",
        "workers",
        "max_worker_MiB",
        "repeat_K",
        "rigid_K",
        "shift_floor_K",
        "spin_floor_K",
        "fraction",
    )
    return report(
        schema="fchem.h2.sparse-trial-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in (plan.LOCK, plan.RAW, sparse_mean.ARCHIVE)},
        **{k: old[k] for k in keys},
        r_A=R,
        orientations=grid,
        weights=weights.tolist(),
        fixed_K=basis.parts(five[:, idx], qz[:, idx]).tolist(),
        original_K=baseline.tolist(),
        original_mean_K=np.einsum("i,itc->tc", w, baseline).tolist(),
        sparse=rule,
        held=held,
        forecast_count=len(first),
        jobs=first + reserve + controls,
        time_limit_s=900,
        min_combined=6,
        min_total=14,
        rules=[
            "Already seen rigid and TZ response. Hold out large-basis displacements. Single attempt.",
            "Complete only the 17 selected pairs before saving the mean and the implied reserve mean.",
            "Compare against all nine using the original rigid reference, 5Z MP2 and QZ increment.",
            "Require three repeat controls within 0.002 K and two rigid and one mixed within 0.01 K.",
            "Require at least 6/7 combined and 14/21 total absolute mean errors halved against the original.",
            "Require all 21 sparse errors within max(10% absolute direct mean, 0.05 K ground or 0.005 K thermal).",
            "Report signed errors, four-direction conditional means and all point regressions. No gas update.",
        ],
    )


def protocol():
    saved = score.load_diagnostic(LOCK)
    check(saved == design(), "changed sparse prediction design")
    return saved


def responses(data, lock, tag, indices):
    energies = {job: basis.parts(pair["five"], pair["qz"]) for job, pair in data.items()}
    displaced = np.array([basis.field(energies, lock, tag, i, R) for i in indices])
    fixed = np.array(lock["fixed_K"])[indices]
    return basis.project(displaced - fixed[:, None, None, :], np.array(lock["weights"]))


def predict(prefix):
    lock = dict(protocol(), _digest=score.DIAGNOSTICS[LOCK])
    data = basis.extract(prefix, lock["jobs"][: lock["forecast_count"]], lock)
    selected = lock["sparse"]["indices"]
    direct = responses(data, lock, "train", selected)
    change = sparse_mean.correction(lock["sparse"], np.array(lock["original_K"]), direct)
    mean = np.array(lock["original_mean_K"]) + change
    w = np.array(lock["orientations"])[:, 3]
    measured = np.einsum("i,itc->tc", w[selected], direct)
    reserve = (mean - measured) / w[lock["held"]].sum()
    return report(
        schema="fchem.h2.sparse-trial-prediction.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=lock["_digest"],
        prefix_sha256=hashlib.sha256(
            json.dumps(prefix, sort_keys=True, allow_nan=False).encode()
        ).hexdigest(),
        mean_K=mean.tolist(),
        offset_K=change.tolist(),
        reserve_mean_K=reserve.tolist(),
    )


if __name__ == "__main__":
    plan.run(design, protocol, LOCK, SCHEMA, forecast=predict)
