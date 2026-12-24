"""Bind the molecular and contact views to saved atom orders, image indices, states and controls."""
import json
from pathlib import Path
import runpy

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
load = ev["replay"]["envelope"]


def require(condition):
    if not condition:
        raise ValueError("viewer record does not match the calculation")


def graph(identity, record):
    elements = [atom["el"] for atom in identity["atoms"]]
    require(identity["id"] == record["id"] and record["atoms"][:len(elements)] == elements)
    bonds = [[b["a"], b["b"], 1.5 if b["aromatic"] else b["o"]] for b in identity["bonds"]]
    return dict(elements=elements, bonds=bonds)


def near():
    guide = ev["model"]("guide")
    identity = json.loads((D/"isomer_identities.json").read_bytes())["molecules"][0]
    q, caps = load("excursion.json")["Q108"], load("caps.json")
    raw = [json.loads(line) for line in (D/"excursion_scan.jsonl").read_bytes().splitlines()]
    endpoints = {(x["seed"], x["index"], x["model"]): x["path"][16] for x in raw[1:] if x["n"] == 8}
    require(len(endpoints) == 4)
    cases = []
    for source, group in (("isomer_scan", caps["Q105"]["exposed"]), ("cap_scan", caps["Q106"]["groups"][0])):
        family = load(source+".json")["families"][0]
        record = family["record"]
        model = graph(identity, record)
        size = len(model["elements"])
        require(identity["name"] == record["name"] == group["name"] == "Near" and size == 49)
        for sample, row in zip(family["rows"], group["rows"], strict=True):
            key = row["seed"], row["index"]
            s = sample["minimum"]
            xyz = np.array(s["geometry"])
            arms = [a[:2] for a in s["arms"]]
            origin = xyz[arms].mean(axis=(0, 1))
            rot, pos = guide["frame"]({"xyz_A": xyz, "arms": arms}, record["ends"])
            last = row["cases"][-1]
            require(key == (sample["seed"], sample["trial"]["index"]) and last["k"] == 500.
                    and abs(np.linalg.norm(pos[:, 0])-row["x"]) < 1.e-8)
            case = dict(seed=key[0], index=key[1], x=row["x"], gap=row["gap"], arms=arms, tangent=last,
                        xyz=((xyz[:size]-origin)@rot).round(6).tolist(), paths={})
            for solve in q["rows"]:
                if key != (solve["seed"], solve["index"]):
                    continue
                charge = solve["charge_model"]
                end = endpoints[(*key, charge)]
                path = solve["path"][8:17]
                loaded = np.array(end["xyz_A"][0])
                require(abs(path[0]["voltage"]) < 1.e-7 and path[-1]["receiver_mm"] == 1.5
                        and abs(path[-1]["field"]-end["field"]) < 1.e-9 and len(end["xyz_A"]) == 8
                        and abs(path[-1]["voltage"]-solve["final_V"]) < 1.e-8
                        and loaded.shape == xyz.shape)
                case["paths"][charge] = dict(steps=path, linear=solve["linear_V"],
                                             xyz=((loaded[:size]-origin)@rot).round(6).tolist())
            cases.append(case)
    require(len(cases) == 96 and [len(c["paths"]) for c in cases if c["paths"]] == [2, 2])
    return dict(**model, cases=cases)


def packing():
    """Display the two neighboring images that actually set the contact, including hydrogen."""
    c = ev["model"]("cell")
    record = c["wd"]["t"]["nb"]["inv"]["read"]()["RFM-5"]
    identity = json.loads((D/"mesogen_identities.json").read_bytes())["molecules"][1]
    mol = graph(identity, record)
    n = len(mol["elements"])
    cases = []
    for (geom, atoms, prior), row in zip(c["source"](), load("cell.json")["Q83"]["cases"], strict=True):
        seed = row["seed"]
        require(seed == prior["seed"] and record["atoms"] == atoms and set(atoms[n:]) == {"H"})
        group = {}
        for mode in ("parallel", "fixed", "opposite"):
            config = row["parallel" if mode == "fixed" else mode]
            center = c["center"](config)
            value, hit = c["explicit"](geom, center, mode != "parallel", 8., atoms)
            saved = row[mode]["contact"]
            require(abs(row[mode]["low"]-value) < 1.e-8 and hit["pair"] == "AB"
                    and hit["atoms"] == saved["atoms"] and hit["image"] == saved["image"])
            i, j, k = hit["image"]
            a, b = c["coordinates"](geom, center, mode != "parallel")
            b += [config["shift_A"]+config["period_A"]*k, 8.*i, 8.*j]
            u, v = hit["atoms"]
            require(abs(np.linalg.norm(a[u]-b[v])-saved["distance_A"]) < 1.e-8)
            group[mode] = dict(xyz=np.vstack([a, b]).round(6).tolist(), hit=[u, len(b)+v],
                               distance=saved["distance_A"], sum=saved["sum_A"], ratio=value,
                               shift=config["shift_A"], image=hit["image"])
        links = list(mol["bonds"])
        for h in range(n, len(atoms)):
            d = np.linalg.norm(a[:n]-a[h], axis=1)
            require(.8 < min(d) < 1.25 and (d < 1.25).sum() == 1)
            links.append([int(np.argmin(d)), h, 1])
        frac = {str(t["opposite"]): t["fine"] for t in load("clear_cells.json")["Q85"]["cases"]
                if t["seed"] == seed}
        group["allowed"] = [frac["False"], frac["True"]]
        group["seed"] = seed
        group["energies"] = []
        for charge in (0, 1):
            def pick(rows):
                matches = [r for r in rows if r["charge"] == charge and r["seed"] == seed]
                require(len(matches) == 1)
                return matches[0]
            ew = pick(load("ewald.json")["Q84"]["cases"])
            sample = pick(load("cell_sample.json")["Q86"]["results"])
            group["energies"].append(dict(gap=ew["conducting"], logZ=sample["log_ratio"]))
        cases.append(group)
    require(len(cases) == 2 and len(atoms) == 65)
    return dict(elements=atoms*2, radii=geom[2].tolist()*2, cases=cases,
                bonds=links+[[i+65, j+65, o] for i, j, o in links])


def counter():
    q = load("twin.json")
    matched = q["Q92"]["results"][2]
    pair = q["Q92"]["pair"]
    wave = matched["plot"]
    require(matched["law"] == "B" and matched["fraction"] == .1 and all(len(w) == 401 for w in wave.values()))
    for i, slot in enumerate(matched["states"][-2:]):
        require(abs(max(wave["load_mm"][200*i:201+200*i])-slot["peak_mm"]) < .003)
    require(abs(pair["gross_W"]-.95*pair["returned_W"]-matched["source95_W"]) < 1.e-8)
    locks = []
    for example in load("pair.json")["Q88"]["studies"]:
        r = example["rows"][2]["pair"]
        require(r["hz"] == 10.)
        locks.append(dict(k=example["lock"], e=r["absolute_e_mC_m2"], d=r["absolute_d_pm_V"],
                          heat=r["remainder"]))
    sensitivity = {}
    for name, trial in q["Q91"]["results"].items():
        sensitivity[name] = dict(strict=trial["strict"], idle=trial["idle"], price=trial["source95_W"],
                                 peaks=[s["peak_mm"] for s in trial["states"][-2:]], residual=trial["worst_um"])
    return dict(wave=wave, power=pair, locks=locks, sensitivity=sensitivity)


def mixture():
    a = load("mixture.json")
    groups = {k: [a[q]["regular"], *a["Q113"][k]] for k, q in (("side", "Q111"), ("stack", "Q112"))}
    for rows in groups.values():
        require([r["extra"] for r in rows] == [0., .5, 1.])
        for g in rows:
            require([r["r"] for r in g["rows"]] == [0., .25, .5, .75, .9, .95, .97, .98, .99, .995, .999, 1.])
    return groups
