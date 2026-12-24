"""Q87. Four states per independent cell, or a block constrained to one state. Longitudinal bias only."""
from math import atanh, tanh
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq
from scipy.special import logsumexp

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
tilt = ev["model"]("tilt")
check = tilt["check"]
FIELD = 1.e6*tilt["dom"]["DEBYE"]/(1.380649e-23*298.15)


def order(delta, h, copies=1):
    check(type(copies) is int and 1 <= copies <= 1000 and np.isfinite(delta) and abs(delta) <= 500.
          and np.isfinite(h) and abs(h) <= 500., "outside independent-cell model")
    x = 2.*copies*h
    logits = np.array([x+copies*delta, 0., 0., -x+copies*delta])
    weights = np.exp(logits-logsumexp(logits))
    result = weights[0]-weights[-1]
    # Factor the conditional order in the parallel sector from the chance of entering it.
    log_parallel = np.logaddexp(x, -x)+copies*delta
    other = tanh(x)*np.exp(log_parallel-np.logaddexp(np.log(2.), log_parallel))
    check(abs(other-result) < 1.e-10 and abs(result) <= 1.+1.e-12, "inconsistent field weights")
    return float(result)


def bias(r, moment):
    scale = FIELD*moment
    delta = r["log_ratio"]
    check(.0001 < scale < .1, "zero or reversed convention")
    first = brentq(lambda h: order(delta, h)-.9, 0., 300.)
    locked = .5*atanh(.90)
    check(first >= locked-1.e-12, "greater than the locked limit")
    rows = []
    for field in (0., 10., 20.):
        h = scale*field
        p = [order(delta, h, m) for m in (1, 2, 4, 8, 16, 32)]
        check(abs(order(0., h)-tanh(h)) < 1.e-10 and abs(order(delta, -h)+p[0]) < 1.e-10
              and p[0] <= tanh(2.*h)+1.e-10, "failed small-cell control")
        rows.append(dict(field_MVm=field, single=p[0], locked=tanh(2.*h), independent=tanh(h), block=p))
    return dict(seed=r["seed"], charge=r["charge"], inherited=r["unresolved"], axial_D=moment, per_MVm=scale,
                required_MVm=first/scale, locked_MVm=locked/scale, balance_MVm=max(0., -.5*delta)/scale, rows=rows)


def study():
    rows = ev["replay"]["envelope"]("cell_sample.json")["Q86"]["results"]
    moments = {(m["seed"], m["charge"]): tilt["nb"]["moment"](p)
               for m, p in tilt["st"]["roster"]() if m["name"] == "RFM-5"}
    check(len(moments) == len(rows) == 4, "missing polar profile")
    examples = [bias(r, moments[r["seed"], r["charge"]]) for r in rows]
    score = dict(low=all(r["rows"][1]["single"] < .2 for r in examples),
                 weak=any(r["rows"][2]["single"] < .05 for r in examples),
                 fields=all(r["required_MVm"] > 80. for r in examples),
                 ratio=any(r["required_MVm"] > 2.*r["locked_MVm"] for r in examples),
                 balance=any(r["balance_MVm"] > 20. for r in examples),
                 coherence=any(r["rows"][1]["block"][3] < r["rows"][1]["single"] for r in examples))
    return ev["report"]("poling", ["ENSEMBLE_FORECAST.md", "cell_sample.json", "mesogens.json",
                                  "mesogen_identities.json", "junctions.json", "junction_identities.json"],
                        Q87=dict(score=score, examples=examples, copies=[1, 2, 4, 8, 16, 32]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "poling.json"))
