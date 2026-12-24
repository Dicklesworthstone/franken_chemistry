"""Q105–107. Test an axial scatter bound across identified three-arm precursors on ordinary springs."""
from itertools import product
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
iso = ev["model"]("isomers")
g, load, check, tr, K0 = (iso[k] for k in ("g", "load", "check", "tr", "K0"))
SEEDS = (196613, 262147)
LEVELS = (10., 30., 50., 100., 300., 500.)
INPUTS = ["CAP_FORECAST.md", "cap_identities.json"]
FORMS = {"Near": (0, "C33H21F4NO11"), "Benzyl": (3, "C31H17F4NO10"), "Direct": (4, "C30H15F4NO10")}


def handles(diff):
    return [[0, 1, 2]]+[[a-diff for a in arm] for arm in iso["CONTACTS"]["Near"][1:]]


def read():
    raw = load("cap_scan.json")
    graphs = json.loads((D/INPUTS[1]).read_bytes())
    check(raw["schema"] == "quiet.cap-scan.v1" and raw["inputs"] == {s: ev["sha"](s) for s in INPUTS}
          and graphs["admitted"] is False and graphs["grants"] == [], "wrong cap authority")
    for name, fam, graph in zip(FORMS, raw["families"], graphs["molecules"], strict=True):
        d, formula = FORMS[name]
        jd, rows = fam["record"], fam["rows"]
        check(name == jd["name"] == graph["name"] and jd["id"] == graph["id"] and jd["formula"] == formula
              and iso["inv"]["counts"](formula) == iso["inv"]["counts"](graph["formula"])
              and jd["mass"]["unit"] == "g/mol" and jd["claim_class"] == "NoClaim" and jd["refusal"] is None
              and jd["ends"] == [33-d, 9-d] and [(r["seed"], r["trial"]["index"]) for r in rows] ==
              list(product(SEEDS, range(24))), "wrong molecule, starts or axis")
        yield jd, rows


def make(row, jd, ref):
    src = tr["validate"](row, ref, jd["ends"], contacts=handles(FORMS[jd["name"]][0]))
    src["density"] = 1200./iso["mass"](jd)
    xyz = np.array(row["minimum"]["geometry"])
    check(np.max(abs(np.array(jd["charges_e"])@xyz@src["rot"][:, 0]-src["axis"])) < 1.e-6,
          "wrong charge or geometry")
    return src


def test(src, f):
    norm = np.linalg.norm(src["pos"][:, 0])
    prior = None
    cases = []
    for k in LEVELS:
        mat = K0*k*np.eye(9)
        first, last = (tr["one"](src, f, mat, i) for i in (0, -1))
        h, y, work, _, _ = g["observe"](src["systems"][-1], mat)
        y0, w0 = g["su"]["solve"](*src["systems"][-1], K0*k)
        check(np.max(abs(w0-work)) < 1.e-6 and np.max(abs(y-y0[:, :4])) < 1.e-7,
              "independent spring solve failed")
        bound = K0*k*norm**2*4184.e-6*src["density"]
        curvature = work[:2, :2]*4184.e-6*src["density"]
        check(np.linalg.eigvalsh(curvature)[-1] <= bound+1.e-6, "rigid trial bound exceeded")
        if prior is not None:
            check(np.linalg.eigvalsh(work-prior[0])[0] >= -1.e-7
                  and np.linalg.eigvalsh(prior[1]-h)[0] >= -1.e-7, "stiffness monotonicity failed")
        prior = work, h
        if tr["passes_spacing"](last, first):
            cases.append(dict(k=k, bound=bound, **last))
        else:
            cases.append(dict(k=k, bound=bound, failure=dict(code="FCHEM-RUNG-OUT-OF-DOMAIN",
                              reason="spacing sensitivity", next="Measure the soft deformation separately.",
                              fine=last, coarse=first)))
    return norm, cases


def strict(v):
    return "failure" not in v and all(v[m]["five"] for m in g["MODELS"])


def resolved(group):
    return [r for r in group["rows"] if r.get("cases") and "failure" not in r["cases"][-1]]


def group(jd, rows, ref, f):
    samples = []
    low = min(r["trial"].get("E_kcal_mol", float("inf")) for r in rows)
    for r in rows:
        trial = dict(seed=r["seed"], index=r["trial"]["index"], best=r["best"])
        problem = iso["refusal"](r)
        if problem:
            samples.append(dict(**trial, failure=problem))
            continue
        src = make(r, jd, ref)
        check(min(src["axis"]) > 0., "opposed polarity unavailable")
        x, cases = test(src, f)
        samples.append(dict(**trial, gap=r["trial"]["E_kcal_mol"]-low, axis_D=src["axis"][0]*4.803204713,
                            x=x, cases=cases))
    valid = [r for r in samples if r.get("cases")]
    measured = [r for r in valid if "failure" not in r["cases"][-1]]
    stats = dict(name=jd["name"], denominator=len(samples), geometries=len(valid),
                 mass_g_mol=iso["mass"](jd)*1.e3, low_kcal_mol=low,
                 median_angle=np.median([r["cases"][-1]["core_rad"] for r in measured]),
                 median_D=np.median([r["axis_D"] for r in valid]), median_x=np.median([r["x"] for r in valid]),
                 near=sum(r["x"] < .5 for r in valid), low_near=sum(r["x"] < .5 and r["gap"] <= 2. for r in valid),
                 any_strict=sum(any(strict(c) for c in r["cases"]) for r in valid))
    counts = []
    for i, k in enumerate(LEVELS):
        vals = [r["cases"][i] for r in valid]
        counts.append(dict(k=k, **iso["counts"](vals), low_strict=sum(
            r["gap"] <= 2. and strict(r["cases"][i]) for r in valid), unresolved=len(samples)-
            sum("failure" not in v for v in vals)))
    return dict(**stats, counts=counts, rows=samples)


def hits(group, k=500.):
    return group["counts"][LEVELS.index(k)]["mmff"]["four"]


def study():
    ref = g["read"]()[0]
    f = load("balance_roles.json")["Q93"]["fixed"]
    near, rows = next(iso["families"]())
    past = group(near, rows, ref, f)
    order = sorted(resolved(past), key=lambda r: r["x"])
    check(len(order) == 48, "unresolved exposed examples")
    pair = [r for r in order if r["seed"] == 104729 and r["index"] in (3, 4)]
    idx = next(r for r in pair if r["index"] == 3)
    def price(group):
        return np.median([r["cases"][-1]["M_MPa"] for r in group])
    cheap, costly = price(order[:12]), price(order[-12:])
    score = dict(rank=pair == order[:2], small=max(r["x"] for r in pair) < .50,
                 price=costly >= 5.*cheap, stable=strict(idx["cases"][4]),
                 relaxed=hits(past, 100.) > hits(past), rare=past["any_strict"] <= 4)
    values = [group(jd, batch, ref, f) for jd, batch in read()]
    old, benzyl, direct = values
    short = values[1:]
    two = dict(minimum=direct["median_x"] < min(old["median_x"], benzyl["median_x"]),
               common=max(v["near"] for v in short) >= 8, repeat=old["near"] > 0,
               angle=max(v["median_angle"] for v in short) < .25,
               energy=max(v["low_near"] for v in short) >= 4, moment=min(v["median_D"] for v in short) < old["median_D"]-1.)
    active = [r for v in values for r in resolved(v)]
    def groupcount(which):
        cases = [r for r in active if bool(r["x"] < .50) == which]
        return dict(hits=sum(bool(r["cases"][-1]["mmff"]["four"]) for r in cases), n=len(cases))
    flat, others = groupcount(True), groupcount(False)
    rate = (min(flat["n"], others["n"], flat["hits"]) > 0 and
            flat["hits"]*others["n"] >= 5*others["hits"]*flat["n"])
    three = dict(near=hits(old) > 0, better=max(hits(v) for v in short) > hits(old),
                 both=max(v["counts"][-1]["both"]["five"] for v in short) >= 2,
                 energy=not any(v["counts"][-1]["low_strict"] for v in values), concentration=rate,
                 moderate=any(hits(v, 100.) > 2*hits(v) for v in short))
    return ev["report"]("caps", [*INPUTS, "cap_scan.json", "isomer_scan.json", "isomer_identities.json",
                                "isomers.json", "balance_roles.json", "pins.json", "junctions.json",
                                "junction_identities.json", "support_scan.json", "coupled.json", "inventory.json"],
                        Q105=dict(score=score, cheapest=cheap, highest=costly, exposed=past),
                        Q106=dict(score=two, groups=values), Q107=dict(score=three, fixed=f, flat=flat, other=others))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "caps.json"))
