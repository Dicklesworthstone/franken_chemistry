"""Q55. Two multi-arm probes with the same cyano, difluoro and benzylic core."""
from collections import Counter
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
inv = ev["model"]("inventory")
check, load = inv["check"], ev["replay"]["envelope"]
DIGEST = "fbd0f02591882669006e84c6e53d4b94e3a601a66bcb5fb7f5e0957b3f08ade4"


def read():
    raw = load("junctions.json")
    ids = json.loads((D/"junction_identities.json").read_bytes())
    check(ev["sha"]("junctions.json") == DIGEST and raw["schema"] == "quiet.junctions.v1"
          and raw["inventory_sha256"] == ev["sha"]("junction_identities.json")
          and ids["admitted"] is False and ids["grants"] == [], "different junction probes")
    records = {}
    for name, row, graph, count in zip(("J2", "J3", "PETA"), raw["rows"], ids["molecules"], (2, 3, 3), strict=True):
        check(row["name"] == graph["name"] == name and row["id"] == graph["id"]
              and row["claim_class"] == "NoClaim" and row["refusal"] is None
              and inv["counts"](row["formula"]) == inv["counts"](graph["formula"])
              and row["mass"]["unit"] == "g/mol", "identity or authority mismatch")
        atoms = graph["atoms"]
        double_carbon = [b for b in graph["bonds"] if not b["aromatic"] and b["o"] == 2
                         and atoms[b["a"]]["el"] == atoms[b["b"]]["el"] == "C"]
        check(len(double_carbon) == count, "arm count mismatch")
        records[name] = row
    return records


def geometries():
    for name, row in read().items():
        if name == "PETA":
            continue
        check(row["ends"] == {"J2": [35, 16], "J3": [41, 22]}[name], "different core axis")
        seed = inv["inspect"](row)["seed"]
        batch = next(b for b in row["batches"] if b["seed"] == seed)
        yield dict(name=name, seed=seed, conformer=batch["lowest"], atoms=row["atoms"], ends=row["ends"],
                   xyz_A=batch["xyz_A"])


def analyze(raw):
    header, *rows = [json.loads(x) for x in raw.splitlines()]
    check(header["reference"] == DIGEST and header["schema"] == "quiet.junction-scan.v1"
          and header["basis"] == "6-31g*" and header["aux"] == "def2-universal-jkfit"
          and header["admitted"] is False and header["grants"] == [] and header["status"] == "Estimated",
          "wrong calculation or authority")
    probes = read()
    output = []
    for row, g in zip(rows, geometries(), strict=True):
        check(all(row[k] == v for k, v in g.items()), "different geometry")
        name = g["name"]
        counts = Counter(g["atoms"])
        electrons = sum(dict(C=6, H=1, O=8, N=7, F=9)[symbol] for symbol in g["atoms"])
        nao = 14*(len(g["atoms"])-counts["H"])+2*counts["H"]
        mu = np.array(row["dipole_D"])
        check(0 < row["cycles"] <= 70 and 600 <= row["nao"] == nao < 820 and -5000 < row["Eh"] < -1500
              and mu.shape == (3,) and np.linalg.norm(mu) < 35 and abs(row["population"]-electrons) < 1.e-6
              and 0 <= row["shift_error_D"] < 1.e-6 and row["converged"] is True, "incomplete electronic solution")
        xyz = np.array(g["xyz_A"])
        v = xyz[g["ends"][1]]-xyz[g["ends"][0]]
        old = inv["inspect"](probes[name])
        output.append(dict(name=name, conformers=old, axial_D=mu@v/np.linalg.norm(v), norm_D=np.linalg.norm(mu),
                           count=row["cycles"], origin_error_D=row["shift_error_D"]))
    first, second = output
    old = [q["conformers"] for q in output]
    one, two = (s["lowest"]["signed_D"][0] for s in old[1]["starts"])
    score = dict(converged=sum(b["accepted"] for x in old for b in x["starts"]) == 96,
                 projections=min(q["primary_D"] for q in old) > 8., uncertainty=abs(two-one) > 1.,
                 quantum=all(abs(row["axial_D"]/9.946-1.) <= .3 for row in output),
                 trend=abs(second["axial_D"]) < abs(first["axial_D"]),
                 charge=all(abs(e["axial_D"]-q["primary_D"]) < abs(e["axial_D"]-q["alternate_D"])
                            for e, q in zip(output, old, strict=True)))
    return dict(score=score, rows=output)


def study():
    return ev["report"]("junction", ["JUNCTION_FORECAST.md", "junctions.json", "junction_identities.json",
                                    "junction_scan.jsonl", "dipoles.json"],
                        Q55=analyze((D/"junction_scan.jsonl").read_bytes()))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "junction.json"))
