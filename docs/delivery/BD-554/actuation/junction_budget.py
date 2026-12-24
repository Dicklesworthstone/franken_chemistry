"""Q56. Matched effective junction counts with and without a polar group on the junction."""
from fractions import Fraction
from math import comb, isfinite
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
net, junction = (ev["model"](k) for k in ("network_shear", "junction"))
inv, check, load = (junction[k] for k in ("inv", "check", "load"))
NAMES = {"HDDA": 2, "PETA": 3, "J2": 2, "J3": 3}
DENSITY = 1200.
RT = inv["R"]*inv["TEMP"]
MOMENT = inv["DEBYE"]*inv["NA"]


def equivalents(arms, q, efficiency):
    check(type(arms) is int and arms in (2, 3) and 0 < q <= 1. and 0 < efficiency <= 1.,
          "unidentified functionality, participation or efficiency")
    count = sum(max(0, k-1)*comb(arms, k)*q**k*(1.-q)**(arms-k) for k in range(arms+1))
    check(abs(count-(arms*q-1.+(1.-q)**arms)) < 2.e-14, "enumeration disagrees with excess arm identity")
    return count*efficiency


def inventory(endpoint):
    check(endpoint in ("hi", "lo"), "unknown mass endpoint")
    data = inv["read"]() | junction["read"]()
    masses = {k: float(Fraction(data[k]["mass"][endpoint]))*.001 for k in ("RFM-5", *NAMES)}
    moments = {"RFM-5": load("dipoles.json")["Q32"]["rows"][0]["axial_D"], "HDDA": 0., "PETA": 0.}
    moments.update({r["name"]: r["axial_D"] for r in load("junction.json")["Q55"]["rows"]})
    check(all(.2 <= m <= .8 for m in masses.values()) and all(abs(x) < 35 for x in moments.values()),
          "bad molecular scale")
    return masses, moments


def recipe(name, masses, moments, modulus, *, q=1., efficiency=1., order=1.):
    check(name in NAMES and 0. <= order <= 1. and isfinite(modulus) and 0. < modulus <= 1.e7,
          "outside junction screen")
    count = equivalents(NAMES[name], q, efficiency)
    desired = modulus/RT
    mol_x = desired/count
    f = mol_x*masses[name]/DENSITY
    base = dict(name=name, arms=NAMES[name], q=q, efficiency=efficiency, order=order, equivalents_per_molecule=count,
                target_G_MPa=modulus*1.e-6, required_fraction=f, feasible=f <= 1.,
                maximum_G_MPa=DENSITY/masses[name]*count*RT*1.e-6)
    if f > 1.:
        return dict(**base, reason="The junction mass alone exceeds the inventory.")
    mol_parent = (1.-f)*DENSITY/masses["RFM-5"]
    p_m = MOMENT*mol_parent*moments["RFM-5"]
    p_x = MOMENT*mol_x*moments[name]
    check(abs(mol_x*count*RT-modulus) < 1.e-6 and
          abs(mol_parent*masses["RFM-5"]+mol_x*masses[name]-DENSITY) < 1.e-7,
          "mass or stiffness mismatch")
    p = p_m+order*p_x
    return dict(**base, parent_mol_m3=mol_parent, junction_mol_m3=mol_x, parent_P=p_m, max_junction_P=p_x,
                P_C_m2=p, Y_MPa=3.e-6*modulus, f=f)


def group(endpoint, q, efficiency, order, *, rate=False):
    masses, moments = inventory(endpoint)
    modulus = net["source"]()[.32]["Y_MPa"]*1.e6/3.
    rows = {k: recipe(k, masses, moments, modulus, q=q, efficiency=efficiency, order=order) for k in NAMES}
    for k in ("J2", "J3"):
        r = rows[k]
        if r["feasible"]:
            check(r["max_junction_P"] > 0., "zero or adverse junction moment, revisit the orientation convention")
            r["match_order"] = {t: (rows[t]["P_C_m2"]-r["parent_P"])/r["max_junction_P"]
                                for t in ("HDDA", "PETA") if rows[t]["feasible"]}
    if rate:
        for r in rows.values():
            if r["feasible"]:
                r["static"] = net["rating"](r, 1.5, d_nm=5.)
                # This is electrically equivalent to 50 nm/30 at fixed active height in the ideal static model.
    return dict(masses_kg_mol=masses, moments_D=moments, rows=rows)


def study():
    sets = {}
    for end in ("hi", "lo"):
        sets[end] = {k: group(end, *args, rate=end == "hi")
                     for k, args in (("ideal", (1., 1., 1.)), ("half", (1., 1., .5)),
                                      ("imperfect", (.9, .8, 1.)))}
    full, low, cost = (sets["hi"][key]["rows"] for key in ("ideal", "half", "imperfect"))
    original = full["HDDA"]["P_C_m2"]
    check(abs(full["HDDA"]["required_fraction"]-.32) < 1.e-10 and
          abs(original-net["source"]()[.32]["P_C_m2"]*sets["hi"]["ideal"]["moments_D"]["RFM-5"]/11.8) < 1.e-10,
          "original inventory changed")
    score = dict(lighter=full["PETA"]["P_C_m2"] > 1.12*original, tri=full["J3"]["P_C_m2"] > 1.1*original,
                 control=max(full[k]["P_C_m2"] for k in ("J2", "J3")) <= full["PETA"]["P_C_m2"],
                 disorder=max(low[k]["P_C_m2"] for k in ("J2", "J3")) < original,
                 feasible=all(v["feasible"] == (k != "J2") for k, v in cost.items()),
                 sizing=full["J3"]["static"]["min_cm3"] < .9*full["HDDA"]["static"]["min_cm3"])
    return ev["report"]("junction_budget", ["JUNCTION_FORECAST.md", "junction.json", "dipoles.json",
                                            "mesogens.json", "mesogen_identities.json", "coupled.json",
                                            "junctions.json", "junction_identities.json"],
                        Q56=dict(score=score, sets=sets))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "junction_budget.json"))
