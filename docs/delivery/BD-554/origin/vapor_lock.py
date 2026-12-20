"""Predict confined nitrogen pressure from earlier windows before drawing new vapor samples."""

import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.special import logsumexp

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import grand
import grand_check as gc
import populations
import score
import size_windows
import windows
from study import check, read_json, refusal, report

L = size_windows.LARGE
PAIRS = 32
TOP = 59


def prediction(means, temperature, activity):
    logw = populations.weights(means[: TOP + 1])
    check(len(logw) == TOP + 1, "incomplete vapor windows")
    tilt = math.log(activity / windows.PARAMS["activity"])
    logsum = logsumexp(logw + np.arange(TOP + 1) * tilt)
    return float(fluid.PA_PER_K_A3 * temperature * logsum / L**3)


def design():
    plan = list(size_windows.cases())
    header, jobs, grid, _ = plan[-1]
    old = score.load_diagnostic("size.json")
    original = grand.protocol(plan)["jobs"][-4:-2]
    targets = [{**original[i % 2], "seed": (0x9E3779B1 * (10241 + i)) % 2**32} for i in range(2 * PAIRS)]
    t, z = original[0]["temperature"], original[0]["activity"]
    check(
        all(
            j["length"] == L
            and j["temperature"] == t
            and j["activity"] == z
            and j["lower"] == 0
            and j["upper"] == TOP
            for j in targets
        )
        and old["interaction"] == header["interaction"]
        and old["cases"][-1]["T_K"] == t
        and len({j["seed"] for j in targets}) == len(targets),
        "incompatible vapor jobs",
    )
    name = "N2.size.windows.json"
    blob = (HERE / "diagnostics" / name).read_bytes()
    check(hashlib.sha256(blob).hexdigest() == old["input_sha256"][name], "changed canonical data")
    rows = gc.rows(read_json(blob)[-1], header)
    x = populations.validated_blocks(rows, (L,), jobs)[L]
    blocks = x.reshape(len(x), -1, x.shape[-1]).transpose(1, 0, 2)
    p = prediction(blocks.mean(axis=0), t, z)
    se = gc.jackknife([prediction(b, t, z) for b in gc.omissions(blocks)])
    return report(
        schema="fchem.n2.vapor-lock.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        source_sha256=old["input_sha256"][name],
        dilute_sha256=score.DIAGNOSTICS["dilute.json"],
        interaction=header["interaction"],
        cutoff_A=grid["knots"][-1],
        length_A=L,
        T_K=t,
        activity_A3_inv=z,
        upper=TOP,
        pressure_Pa=p,
        SE_Pa=se,
        relative_limit=0.02,
        max_SE_ratio=0.8,
        max_relative_SE=0.01,
        max_sigma=3,
        jobs=targets,
    ), grid


if __name__ == "__main__":
    try:
        print(json.dumps(design()[0], allow_nan=False, indent=2))
    except (ValueError, KeyError, TypeError, IndexError, OSError, ArithmeticError, RuntimeError) as exc:
        refusal(exc, "invalid vapor prediction", "Check the original fixed-count windows and activity.")
