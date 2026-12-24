"""Q30–31. Flexible polar side groups, orientational order and a joint density budget."""
from collections import Counter
from fractions import Fraction
import json
from math import isfinite
from pathlib import Path
import re
import runpy
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
ev = runpy.run_path(str(HERE/"evaluate.py"))
NA, DEBYE, R, TEMP = 6.02214076e23, 3.33564e-30, 8.31446261815324, 298.15
RFM = "RFM-5"
NAMES = ("RFM-4", RFM, "RFM-6", "aryl-ether", "no-CN", "HDDA")
TARGET = .05


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def counts(formula):
    return Counter({k: int(v or "1") for k, v in re.findall(r"([A-Z][a-z]?)([0-9]*)", formula)})


def read():
    raw = ev["replay"]["envelope"]("mesogens.json")
    graph = json.loads((HERE/"mesogen_identities.json").read_bytes())
    check(raw["schema"] == "quiet.mesogens.v1" and raw["inventory_sha256"] == ev["sha"]("mesogen_identities.json")
          and graph["grants"] == [] and graph["admitted"] is False, "wrong inventory")
    records = {}
    for row, mol, name in zip(raw["rows"], graph["molecules"], NAMES, strict=True):
        check(row["id"] == mol["id"] and name == row["name"] == mol["name"]
              and counts(row["formula"]) == counts(mol["formula"]) and row["claim_class"] == "NoClaim"
              and row["refusal"] is None and row["mass"]["unit"] == "g/mol", "identity or scope changed")
        lo, hi = (float(Fraction(row["mass"][k]))*.001 for k in ("lo", "hi"))
        check(.20 < lo <= hi < .7 and hi-lo < .0002, "mass unresolved")
        records[name] = row
    return records


def inspect(row):
    atoms = row["atoms"]
    q = np.array(row["charges_e"])
    i, j = row["ends"]
    check(counts(row["formula"]) == Counter(atoms) and q.shape == (2, len(atoms))
          and max(abs(q.sum(axis=1))) < 1.e-7 and atoms[i] == atoms[j] == "C", "unresolved axis or charge")
    starts = []
    all_signed = []
    for data, seed in zip(row["batches"], (8191, 65537), strict=True):
        rows = data["outcomes"]
        check(data["seed"] == seed and [x["index"] for x in rows] == list(range(24)), "missing attempts")
        good = [x for x in rows if x["code"] == 0]
        check(len(good) >= 20 and all(isfinite(x["E_kcal_mol"]) and 9. < x["length_A"] < 30.
              and all(0. <= abs(a) <= b < 50. for a, b in zip(x["signed_D"], x["norm_D"], strict=True))
              for x in good), "unresolved molecular geometry")
        lowest = min(good, key=lambda r: r["E_kcal_mol"])
        xyz = np.asarray(data["xyz_A"])
        check(xyz.shape == (len(atoms), 3) and data["lowest"] == lowest["index"], "missing minimum")
        axis = xyz[j]-xyz[i]
        mu = q@xyz*4.803204713
        length = np.linalg.norm(axis)
        check(abs(lowest["length_A"]-length) < 1.e-7 and
              max(abs(mu@axis/length-lowest["signed_D"])) < 1.e-6 and
              max(abs(np.linalg.norm(mu, axis=1)-lowest["norm_D"])) < 1.e-6, "projection mismatch")
        starts.append(dict(seed=seed, accepted=len(good), lowest=lowest))
        all_signed.extend(r["signed_D"][0] for r in good)
    winner = min(starts, key=lambda q: q["lowest"]["E_kcal_mol"])
    best = winner["lowest"]["signed_D"][0]
    return dict(name=row["name"], starts=starts, seed=winner["seed"], primary_D=best,
                alternate_D=winner["lowest"]["signed_D"][1], norm_D=winner["lowest"]["norm_D"][0],
                range_D=[min(all_signed), max(all_signed)], max_change_D=max(abs(x-best) for x in all_signed))


def projection(samples):
    a, b, c, ether, control = samples
    md = [r["primary_D"] for r in samples]
    parity = [y["lowest"]["signed_D"][0]-.5*(x["lowest"]["signed_D"][0]+z["lowest"]["signed_D"][0])
              for x, y, z in zip(a["starts"], b["starts"], c["starts"], strict=True)]
    score = dict(large=abs(md[1]) > 7., nitrile=abs(md[1])-abs(md[4]) > 2., starts=b["max_change_D"] > 1.,
                 ether=abs(ether["primary_D"]-md[1]) > .5, parity=parity[0]*parity[1] > 0.)
    return dict(score=score, samples=samples, parity_D=parity)


def budget(masses, dipole=11.8, *, density=1200., fraction=.03, order=1., y_mpa=10.7422942513):
    """Microscopic source estimate and ideal phantom contribution share a mass inventory."""
    m, x = masses
    check(.4 < m < .8 and .2 < x < .3 and 1. <= dipole <= 30. and 0 < order <= 1
          and 500 <= density <= 2500 and 0 <= fraction < 1. and .05 <= y_mpa <= 50., "outside packing model")
    per_mass = dipole*DEBYE*NA/m
    junction = 3.*R*TEMP/x
    required_mesogen = TARGET/(per_mass*order)
    required_junction = y_mpa*1.e6/junction
    needed = required_junction+required_mesogen
    return dict(masses_kg_mol=list(masses), density=density, crosslinker_fraction=fraction, order=order,
                dipole_D=dipole, P_C_m2=density*(1.-fraction)*per_mass*order,
                required_order=TARGET/(density*(1.-fraction)*per_mass),
                Y_MPa=density*fraction*junction*1.e-6, target_Y_MPa=y_mpa,
                min_crosslinker=required_junction/density, max_crosslinker=1.-required_mesogen/density,
                simultaneous=needed <= density, min_density=needed,
                mesogen_kg_m3=required_mesogen, junction_kg_m3=required_junction,
                balanced_fraction=required_junction/needed)


def study():
    data = read()
    samples = [inspect(row) for name, row in data.items() if name != "HDDA"]
    by_mass = [tuple(float(Fraction(data[name]["mass"][k]))*.001 for name in (RFM, "HDDA")) for k in ("lo", "hi")]
    hi = by_mass[1]
    a = budget(hi)
    b = budget(hi, density=1400.)
    low = budget(by_mass[0], density=1400.)
    score = dict(dilute=a["P_C_m2"] < TARGET, dense=b["P_C_m2"] > TARGET,
                 soft=a["Y_MPa"] < 1.5, need=a["min_crosslinker"] > .2, simultaneous=not low["simultaneous"])
    cases = [dict(tag=tag, **budget(hi, v, density=d, fraction=f, order=p))
             for tag, v in (("reported_scale", 11.8), ("mmff", abs(samples[1]["primary_D"])))
             for d in (1000., 1200., 1400.) for f in (.03, .10) for p in (1., .8)]
    q31 = dict(score=score, nominal=a, favorable=low, mass_endpoints=[budget(m) for m in by_mass], cases=cases)
    return ev["report"]("inventory", ["MESOGEN_FORECAST.md", "mesogen_identities.json", "mesogens.json",
                                      "comparison.json"], Q30=projection(samples), Q31=q31)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "inventory.json"))
