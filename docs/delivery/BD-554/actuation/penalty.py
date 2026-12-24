"""Q104. First and finite penalties for incomplete release of a collective support."""
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
iso = ev["model"]("isomers")
g, check, load, tr, K0 = (iso[k] for k in ("g", "check", "load", "tr", "K0"))
A = .70


def slope(src):
    x = src["pos"][:, 0]
    p = src["pos"][:, 1:]
    geom = .5*(1.-A)**2*np.sum(p*p)+A*A*(x@x)
    return geom*src["density"]*4184.e-6*K0


def comparison(src, fraction):
    derivative = slope(src)
    def stiffness(t):
        return g["plane"](src["target"], A, t, tr["CEILING"])
    # A soft rotation can make two large terms in the direct work almost equal.
    # Add the residual stiffness to the known zero-work solution in its two free directions.
    h, _, work, _, _ = g["observe"](src["systems"][-1], stiffness(0.))
    unit = .5*src["density"]*4184.e-6
    bottom = unit*np.trace(work[:2, :2])
    t = src["target"]
    w = (1.-A)*t[:, :2]+A*t[:, 2:]
    z, upper = np.linalg.qr(w)
    delta = K0*z.T@h[:9, :9]@z
    def modulus(t):
        return unit*t*K0*np.trace(upper.T@np.linalg.solve(np.eye(2)+t*delta, upper))
    step = 1.e-4/max(1., np.linalg.eigvalsh(delta)[-1])
    half = modulus(step*.5)/(step*.5)
    full = modulus(step)/step
    numerical = 2.*half-full
    check(abs(bottom) < .000001 and abs(numerical/derivative-1.) < .001,
          "zero energy or one-sided slope failed")
    answers = []
    for t in (0., .1, 1.):
        prev, now = (tr["one"](src, fraction, stiffness(t), k) for k in (0, -1))
        r = dict(t=t, modulus=now["M_MPa"])
        if t:
            check(now["M_MPa"] <= derivative*t+.000001 and abs(modulus(t)-now["M_MPa"]) < .00001,
                  "rigid trial bound or two-direction update failed")
            r["ratio"] = now["M_MPa"]/(derivative*t)
        if tr["passes_spacing"](now, prev):
            r["result"] = now
        else:
            r["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason="spacing sensitivity",
                                next="Resolve the displacement response at a new Cartesian spacing.",
                                fine=now, coarse=prev)
        answers.append(r)
    check(answers[1]["ratio"]+.000001 >= answers[2]["ratio"], "nonconcave compliance penalty")
    return dict(slope=derivative, numerical=numerical, step=step, cases=answers)


def study():
    ref = g["read"]()[0]
    q = load("isomers.json")["Q102"]
    groups = []
    for (jd, batch), stored in zip(iso["families"](), q["groups"], strict=True):
        name = jd["name"]
        rows = []
        for trial, comparison_row in zip(batch, stored["rows"], strict=True):
            check(stored["name"] == name and trial["seed"] == comparison_row["seed"]
                  and trial["trial"]["index"] == comparison_row["index"], "changed isomer ordering")
            if not comparison_row["cases"]:
                continue
            src = iso["source"](trial, jd, ref)
            row = comparison(src, q["fraction"])
            new = row["cases"][0]
            old = comparison_row["cases"]["scalar"]
            check(("failure" in new) == ("failure" in old), "support decision mismatch")
            if "result" in new:
                ev["replay"]["compare"](ev["replay"]["canonical"](new["result"]), old, name)
            rows.append(dict(seed=trial["seed"], index=trial["trial"]["index"], **row))
        counts = [iso["counts"]([r["cases"][j]["result"] for r in rows if "result" in r["cases"][j]])
                  for j in range(3)]
        groups.append(dict(name=name, denominator=len(batch), median=np.median([r["slope"] for r in rows]),
                           counts=counts, rows=rows))
    def hits(i, j):
        return groups[i]["counts"][j]["mmff"]["four"]
    far = groups[2]["median"]
    score = dict(ratio=far >= 3.*groups[0]["median"], scale=far > 10.,
                 nonlinear=any(r["cases"][2]["ratio"] < .8 for u in groups for r in u["rows"]
                               if "result" in r["cases"][2]),
                 change=any(hits(i, 0) >= hits(i, 2)+10 for i in range(3)),
                 useful=any(hits(i, 1) >= 10 for i in range(3)),
                 rest=all(u["counts"][2]["both"]["five"] <= 2 for u in groups))
    return ev["report"]("penalty", [*iso["INPUTS"], "isomer_scan.json", "isomers.json", "pins.json",
                                   "junctions.json", "junction_identities.json", "support_scan.json",
                                   "balance_roles.json", "coupled.json", "inventory.json"],
                        Q104=dict(score=score, groups=groups))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "penalty.json"))
