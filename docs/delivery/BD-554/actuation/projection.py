"""Q103. Compare permanent moments only on matched isolated isomer geometries."""
from collections import Counter
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
iso = ev["model"]("isomers")
check, load, mass = (iso[k] for k in ("check", "load", "mass"))


def analyze(raw, *, selected=False):
    head, *traces = [json.loads(s) for s in raw.splitlines()]
    digest = ({k: ev["sha"](k) for k in ("EXCURSION_FORECAST.md", "isomer_scan.json", "cap_scan.json")}
              if selected else ev["sha"]("isomer_scan.json"))
    schema = "quiet.selected-dipoles.v1" if selected else "quiet.isomer-dipoles.v1"
    check(head["reference"] == digest and head["schema"] == schema
          and head["grants"] == [] and head["status"] == "Estimated" and head["admitted"] is False
          and head["basis"] == "6-31g*" and head["aux"] == "def2-universal-jkfit", "wrong dipole provenance")
    parent = load("dipoles.json")["Q32"]["rows"][0]
    j3 = load("junction.json")["Q55"]["rows"][1]
    check(parent["name"] == "RFM-5" and j3["name"] == "J3", "different authorities for comparison")
    concentration = iso["g"]["roles"]["mat"]["sites"]
    ref = parent["axial_D"]*concentration
    j3specific = j3["axial_D"]/mass(iso["su"]["p"]["junction"]["read"]()["J3"])
    fixed = load("balance_roles.json")["Q93"]["fixed"]
    answers = []
    start = ev["model"]("isomer_dipoles")["selected" if selected else "geometries"]()
    groups = [next(iso["families"]())]*2 if selected else iso["families"]()
    for t, geometry, (jd, _) in zip(traces, start, groups, strict=True):
        check(all(t[k] == v for k, v in geometry.items()) and t["name"] == jd["name"],
              "electronic geometry changed")
        atoms = Counter(t["atoms"])
        check(atoms == Counter(C=33, H=21, F=4, N=1, O=11), "wrong composition")
        n = sum(dict(C=6, H=1, O=8, N=7, F=9)[a] for a in t["atoms"])
        nao = (len(t["atoms"])-atoms["H"])*14+atoms["H"]*2
        mu = np.array(t["dipole_D"])
        check(0 < t["cycles"] <= 70 and t["nao"] == nao and -5000. < t["Eh"] < -1000.
              and t["converged"] is True and 0. <= t["shift_error_D"] < 1.e-6
              and abs(t["population"]-n) < 1.e-6 and mu.shape == (3,) and np.linalg.norm(mu) < 35.,
              "unconverged, inconsistent or origin-dependent electronic result")
        xyz = np.array(t["xyz_A"])
        i, j = t["ends"]
        axis = xyz[j]-xyz[i]
        axis /= np.linalg.norm(axis)
        primary, alternate = np.array(jd["charges_e"])@xyz@axis*4.803204713
        axial = mu@axis
        p = axial*1200./mass(jd)
        check(p > 0., "cannot balance the assigned signs")
        imbalance = abs((1.-fixed)*ref-fixed*p)/((1.-fixed)*ref+fixed*p)
        answers.append(dict(name=jd["name"], seed=t["seed"], conformer=t["conformer"], cycles=t["cycles"],
                            error_D=t["shift_error_D"], primary_D=primary, alternate_D=alternate,
                            axial_D=axial, norm_D=np.linalg.norm(mu), per_mass_vs_J3=axial/mass(jd)/j3specific,
                            balancing=ref/(p+ref), fixed_imbalance=imbalance))
    s = [r["axial_D"] for r in answers]
    if selected:
        base = load("projection.json")["Q103"]["rows"][0]
        check(base["name"] == "Near", "different comparison")
        score = dict(convergence=len(answers) == 2, magnitude=all(8. < v < 13. for v in s),
                     span=abs(s[0]-s[1]) < 2.,
                     charge=all(abs(r["axial_D"]-r["primary_D"]) < abs(r["axial_D"]-r["alternate_D"])
                                for r in answers),
                     rest=all(r["fixed_imbalance"] > .05 for r in answers),
                     lowest=abs(np.mean(s)/base["axial_D"]-1.) < .15)
        return dict(score=score, fixed=fixed, parent_sites=concentration, rows=answers)
    score = dict(positive=min(s) > 0., span=max(s)-min(s) > 2., order=s[2] < s[0],
                 mass=any(r["per_mass_vs_J3"] > 1. for r in answers),
                 charge=all(abs(r["axial_D"]-r["primary_D"]) < abs(r["axial_D"]-r["alternate_D"]) for r in answers),
                 rest=sum(r["fixed_imbalance"] < .05 for r in answers) <= 1)
    return dict(score=score, fixed=fixed, parent_sites=concentration, rows=answers)


def study():
    return ev["report"]("projection", [*iso["INPUTS"], "isomer_scan.json", "isomer_dipoles.jsonl", "dipoles.json",
                                      "junction.json", "junctions.json", "junction_identities.json",
                                      "balance_roles.json", "coupled.json", "inventory.json"],
                        Q103=analyze((D/"isomer_dipoles.jsonl").read_bytes()))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "projection.json"))
