"""Q61–62. Two-dimensional tilt compliance, charge response and rotation with prescribed supports."""
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
junction = ev["model"]("junction")
inv, check, load = (junction[k] for k in ("inv", "check", "load"))
NAMES = (*inv["NAMES"][:-1], "J2", "J3")
SEEDS = (8191, 65537)
SOURCES = ["PIN_FORECAST.md", "mesogens.json", "mesogen_identities.json", "junctions.json",
           "junction_identities.json"]
RT = inv["R"]*inv["TEMP"]*.001
FIELD = 96485.33212*1.e-4/4184.  # kcal/mol for 1 e Å at 1 MV/m
DEBYE = 4.803204713  # D per e Å


def validate(case, held):
    check(case["held"] == held and 0. < case["min_eig"] <= case["max_eig"] < 1.e5
          and 0. <= case["newton_max_A"] < 1.e-6 and 0. <= case["error"] < 1.e-8,
          "unresolved restraints, nonpositive curvature or displacement residual")
    m = np.asarray(case["transfer"])
    check(m.shape == (6, 6) and np.max(abs(m-m.T)) < 1.e-7 and np.linalg.eigvalsh(m)[0] > 0.,
          "invalid projected response")
    t = np.asarray(case["tests"])
    check(t.shape == (6, 6) and np.min(t) >= 0. and np.min(t[:, :4]) > 0. and np.max(t[:, 4:]) < 1.e-6
          and np.max(abs(t[:, 1]/t[:, 2]-1.)) < .01 and np.max(abs(t[:, 2]/t[:, 3]-1.)) < 1.e-6
          and np.max(abs(t[:, 3]/t[:, 0]**2/m.diagonal()-1.)) < 1.e-6,
          "direct energy, moment, displacement or angle test failed")
    return .5*(m+m.T)


def response(m, axial, k):
    s = slice(2+2*k, 4+2*k)
    tilt = FIELD*m[:2, s]
    mean = np.trace(tilt)*.5
    rigid = FIELD*axial[k]*np.trace(m[:2, :2])*.5
    electrical = m[s, s]
    # Extra diagnostic. Charge compliance if the core axis itself cannot turn.
    rest = electrical-m[s, :2]@np.linalg.solve(m[:2, :2], m[:2, s])
    fraction = np.trace(rest)/np.trace(electrical)
    check(abs(rigid) > 1.e-10 and np.linalg.eigvalsh(rest)[0] >= -1.e-9 and 0 <= fraction <= 1.,
          "unresolved torque or passive residual")
    return dict(tilt_per_MV_m=tilt.tolist(), mean=mean, rigid=rigid, mismatch=abs(mean/rigid-1.),
                mean_D_per_MV_m=FIELD*DEBYE*np.trace(electrical)*.5, fixed_axis_fraction=fraction)


def project(row, record, batch):
    name = record["name"]
    inv["inspect"](record)
    atoms = record["atoms"]
    arms = [[0, 1, 2], [12, 11, 9], [18, 17, 15]][:{"J2": 2, "J3": 3}.get(name, 1)]
    check(row["arms"] == arms and all(atoms[i] == "C" for a in arms for i in a), "different support")
    groups = [sum(arms, [])]+(arms if len(arms) > 1 else [])
    xyz = np.array(row["xyz_A"])
    i, j = record["ends"]
    v = xyz[j]-xyz[i]
    axial = np.array(record["charges_e"])@xyz@v/np.linalg.norm(v)
    check(row["name"] == name and row["seed"] == batch["seed"] and row["conformer"] == batch["lowest"]
          and row["tightened"] == 0 and row["max_grad"] < 1.e-8
          and abs(row["initial"]-batch["outcomes"][batch["lowest"]]["E_kcal_mol"]) < 1.e-6
          and row["energy"] <= row["initial"]+1.e-8 and 0. <= row["step_A"] < .05
          and abs(np.max(np.linalg.norm(xyz-batch["xyz_A"], axis=1))-row["step_A"]) < 1.e-8
          and np.max(abs(axial-row["axial_eA"])) < 1.e-8, "minimum, core or moment mismatch")
    mech, field = [], []
    coarse, fine = row["grid"]
    check(coarse["h_A"] == 2.e-4 and fine["h_A"] == 1.e-4 and
          all(0. <= g["asym"] < .001 for g in (coarse, fine)), "unresolved spacing or asymmetry")
    first = None
    for held, a, b in zip(groups, coarse["cases"], fine["cases"], strict=True):
        one, two = validate(a, held), validate(b, held)
        if first is None:
            first = (one, two)
        check(min(np.linalg.eigvalsh(one-first[0])[0], np.linalg.eigvalsh(two-first[1])[0]) >= -1.e-8,
              "additional restraints increased the joint compliance")
        c, d = [np.linalg.eigvalsh(m[:2, :2])[::-1] for m in (one, two)]
        change = max(abs(c/d-1.))
        check(change < .01, "spacing-sensitive angular compliance")
        soft, hard = 4.184/d
        mech.append(dict(held=held, soft=soft, hard=hard, ratio=hard/soft, rms_rad=(RT/soft)**.5,
                         spacing=change, min_eig=b["min_eig"]))
        field.append(dict(held=held, mmff=response(two, axial, 0), alternate=response(two, axial, 1)))
    return dict(name=name, seed=batch["seed"], modes=mech), dict(name=name, seed=batch["seed"], modes=field)


def analyze(raw):
    check(raw["schema"] == "quiet.pins.v1" and raw["inputs"] == {f: ev["sha"](f) for f in SOURCES}
          and raw["status"] == "Estimated" and raw["admitted"] is False and raw["grants"] == [],
          "different molecular inputs or scope")
    records = inv["read"]() | junction["read"]()
    mechanical, field = {}, {}
    pairs = [(n, b) for n in NAMES for b in records[n]["batches"]]
    for (n, b), row in zip(pairs, raw["rows"], strict=True):
        key = n, b["seed"]
        mechanical[key], field[key] = project(row, records[n], b)
    def primary(k):
        return mechanical[k]["modes"][0]
    def slope(k):
        return field[k]["modes"][0]["mmff"]["mean"]
    j = [("J3", seed) for seed in SEEDS]
    soft = [primary(key)["soft"] for key in j]
    stiffening = [primary(key)["soft"]/min(m["soft"] for m in mechanical[key]["modes"][1:]) for key in j]
    loss = [1.-field[k]["modes"][0]["mmff"]["mean_D_per_MV_m"]/
            max(m["mmff"]["mean_D_per_MV_m"] for m in field[k]["modes"][1:]) for k in j]
    score61 = dict(
        scale=min(soft) > 2.,
        twice=all(primary(k)["soft"] > 2*primary(("RFM-5", k[1]))["soft"] for k in j),
        support=min(stiffening) >= 1.5,
        two=all(primary(("J2", k[1]))["soft"] < primary(k)["soft"] for k in j),
        swing=max(primary(k)["rms_rad"] for k in mechanical if k[0].startswith("RFM-")) > .30,
        anisotropy=max(primary(k)["ratio"] for k in j) > 3.)
    score62 = dict(
        scale=max(abs(slope(k)) for k in j) < .005,
        flexible=max(abs(slope(("RFM-5", s))) for s in SEEDS) > max(abs(slope(k)) for k in j),
        rigid=max(x["modes"][0]["mmff"]["mismatch"] for x in field.values()) > .30,
        alternate=all(abs(slope(k)) > abs(field[k]["modes"][0]["alternate"]["mean"])
                      for k in field if k[0] in ("J2", "J3")),
        sign=any(np.prod([slope((n, s))-slope(("J3", s)) for s in SEEDS]) < 0. for n in NAMES[:3]),
        electrical=min(loss) > .20)
    return (dict(score=score61, rows=list(mechanical.values()), J3_stiffening=stiffening, unresolved=0),
            dict(score=score62, rows=list(field.values()), J3_reduction=loss, unresolved=0))


def study():
    a, b = analyze(load("pins.json"))
    return ev["report"]("pinned", SOURCES+["pins.json"], Q61=a, Q62=b)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "pinned.json"))
