"""Q49. Fixed post-selection design over both dipole scales, angular errors and covers."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
stack = ev["model"]("stack")
micro, check = stack["micro"], stack["check"]
load = ev["replay"]["envelope"]
V, LENGTH, DURATION = 1.05, 22.5, 60.
PRIMARY = (("bare", 0.), ("A", .1), ("B", .1))


def geometry(length=LENGTH, volume=V):
    row = micro["net"]["shear"]["geometry"](length, volume, 50.)
    a, n = row["layer_area_mm2"]*1.e-6, row["layers"]
    mass = a*((n+1)*100.e-9*2700.+n*2.*50.e-9*2000.)+volume*1.e-6*1200.
    check(abs(stack["series"](50., 30.)-stack["series"](5., 3.)) < 1.e-15
          and abs(n*5.e-6-length/1000.) < 1.e-10, "invalid ideal equivalent")
    return dict(**row, mass_kg=mass, effective_pad_kg=.009+mass/3., active_cm3=volume, active_mm=length,
                passive_nm=50., passive_relative_permittivity=30., equivalent_nm_at_3=5.)


def settings():
    parent = load("dipoles.json")["Q32"]["rows"][0]
    return dict(reference={}, norm=dict(r=1.45, tau=6., order=parent["norm_D"]/11.8),
                axial=dict(r=1.45, tau=6., order=parent["axial_D"]/11.8), high=dict(r=1.55, tau=4.),
                twice={}, full={})


def covers(key):
    if key == "full":
        return (("A", 1.), ("B", 1.))
    if key == "twice":
        return (("A", .2), ("B", .2))
    return PRIMARY


def trial(mat, geo, law, fraction, changes, fine=False, **opts):
    return micro["run"](mat, law, fraction, duration=DURATION, volume=V, length=LENGTH, d_nm=5.,
                        pad_mass=geo["effective_pad_kg"], fine=fine, **changes, **opts)


def summary(row, mat, law, fraction):
    result = micro["summary"](row, mat["f"], law, fraction)
    result["equivalent_nm_at_3"] = result.pop("d_nm")
    result["physical_interlayer_nm"] = 50.
    result["interlayer_MVm"] *= .1
    return result


def study():
    geo, mat, changes = geometry(), micro["net"]["source"]()[.32], settings()
    rows, fine, common = {}, [], {}
    for key, change in changes.items():
        group = rows[key] = [summary(trial(mat, geo, law, f, change), mat, law, f) for law, f in covers(key)]
        common[key] = all(r["strict"] for r in group)
        if key in ("reference", "axial") or common[key]:
            for r in group:
                law, f = r["law"], r["fraction"]
                precise = summary(trial(mat, geo, law, f, change, fine=True), mat, law, f)
                micro["skin"]["resolved"](r, precise)
                fine.append(dict(name=key, result=precise))
    score = dict(reference=common["reference"], norm=common["norm"], axial=not common["axial"],
                 strong=max(s["peak_mm"] for s in rows["high"][0]["states"] if s["level"] == "soft") > 1.15,
                 full=not any(q["strict"] for q in rows["full"]),
                 power=max(q["source95_W"] for q in rows["reference"]) < .50,
                 cover=max(q["worst_um"] for q in rows["twice"]) < 10.)
    return ev["report"]("package", ["PACKAGE_FORECAST.md", "margin.json", "stack.json", "dipoles.json",
                                    "coupled.json"], Q49=dict(score=score, common=common, geometry=geo,
                                                             changes=changes, groups=rows, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "package.json"))
