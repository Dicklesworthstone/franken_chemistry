"""Q149–152. Fixed head substitutions on one cage, from identity through conditional contact."""
from itertools import product
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
reg, raw = (ev["model"](k) for k in ("register", "axial_raw"))
so, room, lat, load, check, PHI, MODELS = (reg[t] for t in ("so", "room", "lat", "load", "check", "PHI", "MODELS"))
fa, tr, ca = so["fa"], so["tr"], so["ca"]
NAMES = ("F", "CF3", "CN", "YCN", "TC", "PhCN", "ArF")
INPUTS = [*raw["INPUTS"], *reg["INPUTS"], "axial_charges.jsonl", "axial_room.jsonl"]


def setup(family, row):
    jd, arms, xyz = family["record"], family["arms"], np.array(row["xyz"])
    density = 1200./tr["iso"]["mass"](jd)
    b = fa["body"](xyz, jd["ends"], arms, np.array(jd["charges_e"]), density)
    b["bonds"] = np.array([xyz[i]-xyz[j] for i, j in arms])
    radii = np.array([room["RADII"][k] for k in jd["atoms"]])
    x, y = b["n"], fa["around"](b["n"], 16)[0]
    points = (xyz-xyz[np.ravel(arms)].mean(axis=0))@np.column_stack([x, y, np.cross(x, y)])
    extent = max(points[:, 0]+radii)-min(points[:, 0]-radii)
    geom = dict(seed=row["seed"], index=row["index"], xyz=points, radii=radii, length=extent,
                period=(extent+1.e-5)*room["STRETCH"], volume=1.e30/(density*lat["NA"]))
    return b, geom


def validate():
    identities = json.loads((D/"axial_identities.json").read_bytes())
    doc = load("axial_scan.json")
    check(identities["schema"] == "quiet.identities.v1" and identities["admitted"] is False and identities["grants"] == []
          and len({t["id"] for t in identities["molecules"]}) == len(NAMES)
          and doc["schema"] == "quiet.axial-scan.v1" and doc["inputs"] == {t: ev["sha"](t) for t in raw["INPUTS"][:2]}
          and abs(doc["spring"]-tr["K"]) < 1.e-9 and doc["admitted"] is False and doc["grants"] == [],
          "changed graph inventory")
    counts = {}
    for name, f, graph in zip(NAMES, doc["families"], identities["molecules"], strict=True):
        jd = f["record"]
        check(jd["name"] == graph["name"] == name and jd["id"] == graph["id"] and jd["ends"] == [16, 13]
              and tr["iso"]["inv"]["counts"](jd["formula"]) == tr["iso"]["inv"]["counts"](graph["formula"])
              and jd["claim_class"] == "NoClaim" and jd["refusal"] is None and jd["mass"]["unit"] == "g/mol"
              and f["arms"] == [[2, 1], [6, 5], [10, 9]] and [(r["seed"], r["index"]) for r in f["rows"]]
              == [(524287, j) for j in range(24)], "unresolved structural record")
        good = [r for r in f["rows"] if "failure" not in r]
        for r in good:
            check(r["code"] == 0 and r["grad"] < 1.e-8 and r["movement"] < 1.e-7
                  and [t["step"] for t in r["grids"]] == [2.e-4, 1.e-4], "nonstationary geometry")
            for block in r["grids"]:
                tr["recover"](block)
        counts[name] = len(good)
    return counts


def read(which):
    header, *lines = [json.loads(q) for q in (D/("axial_"+which+".jsonl")).read_bytes().splitlines()]
    check(header["schema"] == "quiet.axial-"+which+".v1"
          and header["admitted"] is False and header["grants"] == [] and header["status"] == "Estimated"
          and header["inputs"] == {t: ev["sha"](t) for t in raw["INPUTS"]}, "unknown acquisition")
    if which == "charges":
        check(header["basis"] == "6-31g*" and header["aux"] == "def2-universal-jkfit", "different basis")
    else:
        check(header["n"] == room["N"] and abs(header["stretch"]-room["STRETCH"]) < 1.e-9, "different contact rule")
    return lines


def charges(jd, row, b, data, tensor):
    electrons = sum(dict(C=6, H=1, O=8, F=9, N=7)[x] for x in jd["atoms"])
    expected = 14*(len(jd["atoms"])-jd["atoms"].count("H"))+2*jd["atoms"].count("H")
    check(data["name"] == jd["name"] and data["conformer"] == row["index"] and data["seed"] == row["seed"]
          and jd["atoms"] == data["atoms"] and jd["ends"] == data["ends"]
          and np.max(abs(np.subtract(row["xyz"], data["xyz_A"]))) < 1.e-8 and data["converged"]
          and 0 < data["cycles"] <= 70 and 250 <= data["nao"] == expected <= 550
          and abs(data["population"]-electrons) < 1.e-6 and data["shift_error_D"] < 1.e-6,
          "changed molecular electronic calculation")
    mu = np.array(data["dipole_D"])
    x = b["n"]
    y = fa["around"](x, 16)[0]
    xyz = mu@np.column_stack([x, y, np.cross(x, y)])
    unit = b["density"]*so["g"]["charge"]/fa["DEBYE"]
    dipoles = np.vstack([tensor[0]/unit, xyz])
    return dict(axial_D=dipoles[:, 0].tolist(), transverse_D=np.linalg.norm(dipoles[:, 1:], axis=1).tolist(),
                polarization=(dipoles[:, 0]*unit*1.e3).tolist(), electronic_D=xyz.tolist(), cycles=data["cycles"])


def local(row, b):
    _, grips, _, matrices, shell = so["prepare"](row, b)
    spring = 500.*so["spring"](1.5)*shell[1.5]
    tests = []
    for base in matrices:
        h = so["replace"](base, so["K"]*so["I"], spring)
        tests.append(so["widths"](h[np.ix_(so["ENDS"], so["ENDS"])], h[9:11, 9:11]))
    check(np.max(abs(tests[0]-tests[1])) < .002 and np.array_equal(tests[0][:2] <= [.3, 1.], tests[1][:2] <= [.3, 1.]),
          "unresolved thermal widths")
    return dict(core=tests[1][0], drift=tests[1][1], max_A=max(np.linalg.norm(grips, axis=1)))


def thermal(b, tensor, widths, pitch, basis, volume=reg["V"]):
    _, test = ca["directions"](b, 32)
    x = b["n"]
    y = fa["around"](x, 16)[0]
    u = test@np.column_stack([x, y, np.cross(x, y)])
    number = b["density"]*lat["NA"]
    fixed = np.sqrt(np.mean((u@tensor[0].T)**2, axis=0))
    ct = np.mean(np.sum((u@tensor[1])*u, axis=2), axis=1)
    harmonic = np.sqrt(lat["KT"]*number*ct*1.e-6)
    spread = dict(number=number, fixed=fixed, harmonic=harmonic)
    contacts = {m: dict(p=tensor[0][i, 0]*np.cos(np.deg2rad(2.)), ct=ct[i]) for i, m in enumerate(MODELS)}
    motion, charge = [], []
    for vec in basis.values():
        metric = lat["metrics"](vec, pitch, widths, widths["max_A"])
        fields = lat["fields"](contacts, spread, pitch, volume, metric["xy"])
        motion.append(metric["lever"])
        charge.append(fields["passes"])
    return all(motion) and all(charge)


def series(record, b, tensor, widths, basis):
    choice = reg["choose"](tensor)
    orientations = [reg["roll"](tensor, choice["angle"]+flip) for flip in (0., np.pi)]
    rows = []
    for n in reg["REPEATS"]:
        case, phi = reg["shape"](record, n)
        common = thermal(b, tensor, widths, case["a"], basis)
        for slip in reg["SLIP"]:
            trials = [[reg["limits"](u, case, slip) for u in units] for units in orientations]
            movement = any(all(t[-1] for t in group) for group in trials)
            ready = movement and case["dimensions"] and common
            rows.append(dict(m=n, pitch=case["a"], available=phi, Ks=slip, thermal=common,
                             size=case["dimensions"], movement=movement, other=ready, complete=ready and phi >= PHI,
                             volts=[t[0] for t in trials[0]], peak=[t[1] for t in trials[0]],
                             second=[[t[0], t[1]] for t in trials[1]]))
    return dict(angle=choice["angle"], motion=any(r["movement"] for r in rows),
                success=any(r["complete"] for r in rows), rows=rows)


def study():
    counts = validate()
    qm, rooms = read("charges"), read("room")
    lattice = load("lattice.json")
    basis = next(t["by_size"] for t in lattice["Q134"]["sizes"] if t["G"] == reg["G"] and t["B"] == reg["B"])
    details, pack, test = {}, {}, {}
    for (family, row, compact), electronic, result in zip(raw["selection"](), qm, rooms, strict=True):
        name = compact["name"]
        check(result["name"] == name, "changed packing identity")
        b, geom = setup(family, row)
        tensor = reg["tensors"]((row, b))
        widths = local(row, b)
        moments = charges(family["record"], row, b, electronic, tensor)
        details[name] = dict(index=row["index"], **moments, **widths)
        record = room["inspect"](geom, result)
        fraction = reg["shape"](record, 24)[1]
        pack[name] = dict(**record, available=fraction)
        test[name] = series(record, b, tensor, widths, basis)
    simple = [t for k, t in details.items() if k in NAMES[:5]]
    all_rows = list(details.values())
    a = dict(resolved=sum(c >= 20 for c in counts.values()) >= 6,
             symmetric=sum(max(t["transverse_D"][:2]) < .01 for t in simple) >= 4,
             aryl=any(max(t["transverse_D"][:2]) > .01 for k, t in details.items() if k in NAMES[5:]),
             enough=sum(min(t["polarization"][:2]) > 22. for t in all_rows) >= 2,
             local=len(all_rows) >= 6 and all(t["core"] <= .3 and t["drift"] <= 1. for t in all_rows))
    density = ca["population"]()[2][0][1]["density"]
    reference = load("tripod_moments.json")["Q124"]["rows"][0]["normal_D"]*density*so["g"]["charge"]*1.e3/fa["DEBYE"]
    second = dict(converged=len(all_rows) >= 6,
                  longer={"CN", "YCN"}.issubset(details) and details["YCN"]["axial_D"][-1] > details["CN"]["axial_D"][-1],
                  density=sum(t["polarization"][-1] > reference for t in all_rows) >= 2,
                  closer=sum(abs(u-w) < abs(v-w) for u, v, w in (t["axial_D"] for t in all_rows)) >= 5,
                  axial=any(t["axial_D"][-1] > 5. and t["transverse_D"][-1] < .05 for t in simple))
    three = dict(edge=any(t["available"] >= .64 for t in pack.values()),
                 bulk=any(t["fraction"]["fraction"] >= .8 for t in pack.values()),
                 flat=bool(pack) and all(t["flat"]["fraction"] < .64 for t in pack.values()),
                 gain=sum(t["fraction"]["fraction"] > 1.1*t["flat"]["fraction"] for t in pack.values()) >= 4)
    four = dict(motion=sum(t["motion"] for t in test.values()) >= 2, any=any(t["success"] for t in test.values()),
                aryl=all(k in test and not test[k]["success"] for k in NAMES[5:]),
                price=any(v["other"] and not v["complete"] for t in test.values() for v in t["rows"]),
                cyano="TC" in test and not test["TC"]["success"])
    return ev["report"]("axial", INPUTS, Q149=dict(score=a, resolved=counts, groups=details),
                        Q150=dict(score=second, A3=reference), Q151=dict(score=three, groups=pack),
                        Q152=dict(score=four, groups=test))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "axial.json"))
