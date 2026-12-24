"""Recompute the electronic comparisons, subsequent contact dynamics and passive escape screen."""
import json
import math
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
evaluate = runpy.run_path(str(HERE/"evaluate.py"))
replay, model, sha = (evaluate[k] for k in ("replay", "model", "sha"))
LEAD = "N2-2,3-CN"
TARGETS = [(LEAD, None), (LEAD, 0), (LEAD, 90), ("2,3-CN", None), ("3-CN", None)]
FILES = ("ELECTRONIC_FORECAST.md", "CONTACT_FORECAST.md", "TRAP_FORECAST.md",
         "electronic.jsonl", "relax.json", "results.json")


def electronic(raw, relax):
    head, *points = [json.loads(line) for line in raw.splitlines()]
    if (head.get("schema") != "quiet.electronic.v1" or head["reference"] != sha("relax.json")
            or head["status"] != "Estimated" or head["admitted"] is not False or head["grants"] != []
            or not math.isclose(head["hartree_kJ_mol"], 2625.49964, rel_tol=1.e-6)
            or [(p["name"], p["target_deg"]) for p in points] != TARGETS):
        raise ValueError("need the complete unadmitted electronic challenge")
    records = {r["name"]: r for r in relax["records"]}
    contrasts, endpoints = {}, []
    base = points[0]
    for p in points:
        name = p["name"]
        atoms, xyz = p["atoms"], p["xyz_A"]
        if (p["id"] != records[name]["id"] or not 0 < p["cycles"] <= 80 or not 0 < p["nao"] <= 275
                or p["core"] != sum(k in ("C", "N") for k in atoms) or len(atoms) != len(xyz)
                or not 10 <= len(atoms) <= 25 or not all(k in ("C", "N", "H") for k in atoms)
                or not all(len(v) == 3 and all(map(math.isfinite, v)) for v in xyz + [p["dipole_D"]])
                or not (-2000 < p["Eh"] < 0 and -30 < p["corr_Eh"] < 0)
                or max(abs(xyz[i][2]) for i in (4, 5, 6)) > 1.e-8):
            raise ValueError("invalid fixed geometry receipt")
        if p["target_deg"] is None:
            approx = model("pickup")["profile"](records[name])
            contrasts[name] = dict(RHF_D=math.sqrt(2.)*abs(p["dipole_D"][2]),
                                   MMFF_D=approx["mirror_D"], alternate_D=approx["alternate_D"])
        else:
            factor = head["hartree_kJ_mol"]
            hf = factor*(p["Eh"]-base["Eh"])
            mp2 = hf+factor*(p["corr_Eh"]-base["corr_Eh"])
            endpoints.append(dict(target_deg=p["target_deg"], RHF_kJ_mol=hf, MP2_kJ_mol=mp2,
                                  MMFF_kJ_mol=approx_lead(relax, p["target_deg"])))
    m = contrasts[LEAD]
    x = m["RHF_D"]
    score = dict(large=x > 4., nearer=abs(x-m["MMFF_D"]) < abs(x-m["alternate_D"]),
                 ordering=contrasts["2,3-CN"]["RHF_D"] > x > contrasts["3-CN"]["RHF_D"])
    for method in ("RHF", "MP2"):
        for row in endpoints:
            score[method+"_"+str(row["target_deg"])] = row[method+"_kJ_mol"] > 0
    return dict(score=score, contrast=contrasts, endpoints=endpoints)


def approx_lead(relax, target):
    record = next(r for r in relax["records"] if r["name"] == LEAD)
    return model("pickup")["profile"](record)["relaxed_kJ_mol"][target//15]


def study():
    _, relax, _ = replay["linked"]()
    q14 = electronic((HERE/"electronic.jsonl").read_bytes(), relax)
    q15 = model("contact")["study"]()
    q16 = model("trap")["study"](q15)
    return evaluate["report"]("challenge", FILES, Q14=q14, Q15=q15, Q16=q16)


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "challenge.json"))
