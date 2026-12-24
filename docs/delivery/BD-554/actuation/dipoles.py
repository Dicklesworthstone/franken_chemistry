"""Q32. Compare frozen nitrile deletion with independently selected conformations."""
from collections import Counter
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
inv = ev["model"]("inventory")
check = inv["check"]
DIGEST = "2d9ca2ca70c15eb4b3635e5c0dd04848add8d7f8548d1fde9555bbcf59a2ef07"


def geometries():
    check(ev["sha"]("mesogens.json") == DIGEST, "different set of conformers")
    rows = inv["read"]()
    for name in ("RFM-5", "matched-H", "no-CN"):
        row = rows["no-CN" if name == "no-CN" else "RFM-5"]
        seed = inv["inspect"](row)["seed"]
        batch = next(b for b in row["batches"] if b["seed"] == seed)
        atoms, xyz = row["atoms"].copy(), np.array(batch["xyz_A"])
        check(row["ends"] == [31, 12], "unknown atom ordering")
        if name == "matched-H":
            check(atoms[31:34] == ["C", "C", "N"] and 1.3 < np.linalg.norm(xyz[31]-xyz[32]) < 1.55 and
                  1.05 < np.linalg.norm(xyz[32]-xyz[33]) < 1.3, "unknown nitrile orientation")
            v = xyz[32]-xyz[31]
            xyz[32] = xyz[31]+1.08*v/np.linalg.norm(v)
            atoms[32:34] = ["H"]
            xyz = np.delete(xyz, 33, axis=0)
            check(Counter(atoms) == Counter(rows["no-CN"]["atoms"]), "H replacement changed composition")
        yield dict(name=name, seed=seed, conformer=batch["lowest"], atoms=atoms, ends=row["ends"], xyz_A=xyz.tolist())


def analyze(raw):
    head, *traces = [json.loads(line) for line in raw.splitlines()]
    check(head["schema"] == "quiet.dipoles.v1" and head["reference"] == DIGEST and head["grants"] == [] and
          head["status"] == "Estimated" and head["admitted"] is False and head["basis"] == "6-31g*"
          and head["aux"] == "def2-universal-jkfit", "dipole provenance")
    out = []
    for row, geom in zip(traces, geometries(), strict=True):
        check(all(row[k] == v for k, v in geom.items()), "electronic geometry changed")
        xyz = np.asarray(row["xyz_A"])
        a, b = row["ends"]
        v = xyz[b]-xyz[a]
        mu = np.asarray(row["dipole_D"])
        electrons = sum(dict(C=6, H=1, O=8, N=7, F=9)[symbol] for symbol in row["atoms"])
        check(0 < row["cycles"] <= 70 and 550 <= row["nao"] < 680 and -4000 < row["Eh"] < -1000
              and mu.shape == (3,) and np.linalg.norm(mu) < 35 and abs(row["population"]-electrons) < 1.e-6
              and 0 <= row["shift_error_D"] < 1.e-6 and row["converged"] is True,
              "incomplete SCF, normalization or origin check")
        out.append(dict(name=row["name"], norm_D=np.linalg.norm(mu), axial_D=mu@v/np.linalg.norm(v),
                        cycle_count=row["cycles"], origin_error_D=row["shift_error_D"]))
    x, y, z = [r["axial_D"] for r in out]
    old = inv["inspect"](inv["read"]()["RFM-5"])
    score = dict(charge=abs(x-old["primary_D"]) < abs(x-old["alternate_D"]), fixed=x-y > 2.,
                 geometry=z-y >= 1., scale=abs(out[0]["norm_D"]/11.8-1.) <= .25)
    return dict(score=score, rows=out, fixed_decrease_D=x-y, separate_decrease_D=x-z, geometry_D=z-y)


def study():
    return ev["report"]("dipoles", ["DIPOLE_FORECAST.md", "inventory.json", "dipoles.jsonl"],
                        Q32=analyze((D/"dipoles.jsonl").read_bytes()))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "dipoles.json"))
