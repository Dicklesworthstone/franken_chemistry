"""Q124. Compare isolated neutral electronic moments on three fixed cage geometries."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
qm = ev["model"]("tripod_dipoles")
tr, check = qm["tr"], qm["check"]


def analyze(raw):
    head, *cases = [json.loads(s) for s in raw.splitlines()]
    check(head["schema"] == "quiet.tripod-dipoles.v1" and head["status"] == "Estimated"
          and head["grants"] == [] and head["admitted"] is False and head["basis"] == "6-31g*"
          and head["aux"] == "def2-universal-jkfit"
          and head["inputs"] == {k: ev["sha"](k) for k in qm["INPUTS"]}, "different basis or source")
    parent = tr["load"]("dipoles.json")["Q32"]["rows"][0]
    check(parent["name"] == "RFM-5", "wrong reference charge")
    ref = parent["axial_D"]*tr["g"]["roles"]["mat"]["sites"]
    f = np.arange(1, 1000)*.001
    good = np.ones_like(f, dtype=bool)
    records = []
    for t, (group, state, geom) in zip(cases, qm["controls"](), strict=True):
        check(all(t[k] == v for k, v in geom.items()), "different electron geometry")
        b = tr["geometry"](group, state)
        atoms = t["atoms"]
        n = sum(dict(C=6, H=1, O=8, F=9, N=7)[v] for v in atoms)
        expected = 14*(len(atoms)-atoms.count("H"))+2*atoms.count("H")
        mu = np.array(t["dipole_D"])
        check(t["converged"] is True and 0 < t["cycles"] <= 70 and 550 <= t["nao"] == expected < 820
              and -5000. < t["Eh"] < -1000. and 0. <= t["shift_error_D"] < 1.e-6
              and abs(t["population"]-n) < 1.e-6 and mu.shape == (3,) and np.linalg.norm(mu) < 35.,
              "electron, basis, energy or origin mismatch")
        v = mu@b["n"]
        p = v*b["density"]
        check(p > 0., "electronic polarity reversed")
        def imbalance(x):
            return abs((1.-x)*ref-x*p)/((1.-x)*ref+x*p)
        good &= imbalance(f) <= .05
        primary, alt = (b["dipole"]@b["n"])*tr["fa"]["DEBYE"]
        records.append(dict(name=t["name"], seed=t["seed"], index=t["conformer"], nao=t["nao"], cycles=t["cycles"],
                            normal_D=v, core_D=mu@b["core"], mmff_D=primary, alternate_D=alt,
                            balanced_f=ref/(ref+p), imbalance=imbalance(.4), error=t["shift_error_D"]))
    check([r["name"] for r in records] == ["A3", "A2", "A1"], "unexpected electronic comparison")
    normal = [r["normal_D"] for r in records]
    score = dict(range=7. < min(normal) and max(normal) < 14., order=normal[0] < normal[2],
                 gap=np.ptp(normal) < 2.,
                 closest=all(abs(v["mmff_D"]-v["normal_D"]) < abs(v["alternate_D"]-v["normal_D"]) for v in records),
                 missed=any(v["imbalance"] > .05 for v in records), fraction=good.any())
    return dict(score=score, rows=records, parent_D=parent["axial_D"], common=f[good].tolist())


def study():
    name = "tripod_dipoles.jsonl"
    return ev["report"]("tripod-moments", [*qm["INPUTS"], name, "dipoles.json", "inventory.json", "coupled.json",
                                           *tr["INPUTS"][2:]], Q124=analyze((D/name).read_bytes()))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "tripod_moments.json"))
