"""Resolve cage identities, crystal pairs and the full mounting grid from the same offline calculations."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
view = ev["model"]("viewer_samples")
load, require = view["load"], view["require"]


def graphs():
    ref = {}
    for source in ("axial", "tripod"):
        ids = json.loads((D/(source+"_identities.json")).read_bytes())["molecules"]
        for family in load(source+"_scan.json")["families"]:
            record = family["record"]
            match = next(k for k in ids if k["id"] == record["id"])
            g = view["graph"](match, record)
            ref[record["name"]] = g, family
    return ref


def molecules(ref, axial):
    trip = load("tripod_moments.json")["Q124"]["rows"][0]
    q = load("axial.json")
    result = {}
    for name, data in list(q["Q149"]["groups"].items())+[("A3", trip)]:
        g, fam = ref[name]
        rec = fam["record"]
        row = next(t for t in fam["rows"] if t["index"] == data["index"] and t["seed"] == data.get("seed", 524287))
        body, geom = axial["setup"](fam, row)
        projection = body["dipole"]@body["n"]*axial["fa"]["DEBYE"]
        if name == "A3":
            moments = [trip[k] for k in ("mmff_D", "alternate_D", "normal_D")]
            density = q["Q150"]["A3"]
            extra = {}
        else:
            moments = data["axial_D"]
            density = data["polarization"][-1]
            shape = q["Q151"]["groups"][name]
            costs = q["Q152"]["groups"][name]["rows"]
            v = [min(min(t["volts"][i], t["second"][i][0]) for t in costs) for i in (0, 1)]
            extra = dict(available=shape["available"], volts=v, core=data["core"])
        xyz = geom["xyz"][:len(g["elements"])]
        require(np.max(abs(projection-moments[:2])) < 1.e-6 and np.max(abs(xyz[fam["arms"]].mean(axis=1)[:, 0])) < 1.e-6)
        result[name] = dict(**g, arms=fam["arms"], xyz=xyz.round(6).tolist(), formula=rec["formula"],
                            seed=row["seed"], index=row["index"], axial=moments, density=density, **extra)
    require(len(result) == 8)
    return result


def crystals(ref):
    lp = ev["model"]("lattice_pair")
    g, _ = ref["CN"]
    n = len(g["elements"])
    bonds = g["bonds"]+[[a+n, b+n, k] for a, b, k in g["bonds"]]
    potential = load("vibration.json")["Q193"]["comparisons"]
    cases = load("piezo.json")["Q196"]["rows"]
    rows = []
    for j, (s, trial) in enumerate(zip(lp["selected"](), cases, strict=True)):
        t = potential[j//2]
        require((s["law"], s["name"], s["label"]) == (trial["law"], trial["model"], trial["label"])
                and t["law"] == trial["law"] and t["model"] == trial["model"])
        # Pick the nearest second-site centroid image. Rotate around the first molecular
        # axis so that the line joining centroids is in the screen plane at zero roll.
        a = s["cell"]
        p = s["p"]
        bound = np.ceil(np.linalg.norm(p)*np.linalg.norm(np.linalg.inv(a), axis=0)+1.).astype(int)
        require(max(bound) < 9)
        grid = np.indices(2*bound+1).reshape(3, -1).T-bound
        adjacent = p+grid@a
        vector = adjacent[np.argmin(np.linalg.norm(adjacent, axis=1))]
        x = s["xyz"].copy()
        x[1] += vector-p
        y = np.array([0., *vector[1:]])
        require(np.linalg.norm(y) > .01)
        y /= np.linalg.norm(y)
        u = np.array([1., 0., 0.])
        xyz = x[:, :n].reshape(-1, 3)@np.stack([u, y, np.cross(u, y)], axis=1)
        require(all(1. < np.linalg.norm(xyz[i]-xyz[k]) < 1.72 for i, k, _ in bonds))
        rows.append(dict(xyz=xyz.round(6).tolist(), order=s["order"], energy=s["energy"], gap=t["energy"],
                         harmonic=t["corrected"], bias=load("competition.json")["Q187"]["results"][j//2 % 2]["bias"],
                         levels=[dict(odd=h["odd"], even=h["even"], field=h["mv"]) for h in trial["levels"]],
                         travel=trial["travel_mm"]*1000., work=trial["work_mJ"], blocked=trial["blocked_MPa"],
                         slope=trial["free"][0], cell_volume=np.linalg.det(a)*.5, label=s["label"]))
    for x, y in zip(rows[::2], rows[1::2], strict=True):
        require(abs(y["energy"]-x["energy"]-x["gap"]) < 1.e-7 and x["order"] >= .8 and y["order"] <= .2)
    return dict(elements=g["elements"]*2, bonds=bonds, rows=rows)


def mounts():
    center = ev["model"]("center")
    en, biases = center["en"], center["BIAS"]
    doc = load("center.json")
    laws = en["materials"]()
    groups = []
    for option, work in zip(doc["Q177"]["settings"], doc["Q178"]["comparison"], strict=True):
        volume, slip = option["volume_cm3"]*1.e-6, option["slip"]
        starts = [en["mount"](law, slip, biases) for law in laws]
        rows = []
        for length, line in zip(center["LENGTHS"], option["table"], strict=True):
            values = center["common"](laws, slip, volume, length, biases, start=starts)
            require(abs(line["length_mm"]-length*1000.) < 1.e-8)
            j = np.argmin(np.where(values["possible"], values["voltage"], np.inf))
            require(abs(values["voltage"][j]-line["worst"]) < 1.e-6 and abs(biases[j]*1000.-line["bias_kPa"]) < 1.e-6
                    and int(np.sum(values["allowed"])) == line["passes"]["count"])
            rows.append(dict(length=line["length_mm"], optimum=int(j), layers=line["layers"], area=line["area_mm2"],
                             volt=(1000.*values["voltage"]).round().astype(int).tolist(),
                             peak=(10000.*values["peak"]).round().astype(int).tolist(),
                             valid=(values["possible"].astype(int)+values["allowed"].astype(int)).tolist()))
        best = option["best"]
        require(len(rows) == 21 and len(biases) == 201 and abs(work["length_mm"]-best["length_mm"]) < 1.e-7)
        groups.append(dict(volume=option["volume_cm3"], slip=slip, rows=rows, count=option["count"],
                           best=int(round((best["length_mm"]-40.)/2.5)), spring=work["rows"][0]["released"],
                           receiver=work["rows"][0]["receiver"]))
    return groups


def study():
    ref = graphs()
    axial = ev["model"]("axial")
    inputs = ["axial_scan.json", "tripod_scan.json", "axial_identities.json", "tripod_identities.json",
              "axial.json", "tripod_moments.json", "vibration.json", "competition.json", "fair_scan.jsonl",
              "fair.json", "piezo.json", "free_cell.json", "center.json", "strain_path.json", "fill.json", "strips.json"]
    return ev["report"]("viewer-crystal", inputs, cages=molecules(ref, axial), crystal=crystals(ref), mounts=mounts())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "viewer_crystal.json"))
