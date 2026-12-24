"""Q45. Rate trace-network shear, electrical rails, compression, release and repeatability together."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
net, skin = (ev["model"](name) for name in ("network_shear", "skin"))
graded, check = skin["graded"], net["check"]
SURFACES = (("bare", 0.), ("A", 1.), ("B", 1.), ("A", .1), ("B", .1))


class Chain:
    """Equilibrium and dynamic derivatives with a common step-length ratio."""
    def __init__(self, r):
        check(1 <= r <= 3., "unknown step-length ratio")
        self.r = r
        self.a = (r-1.)/r

    def reference(self, modulus, polar, ratio, applied, stress):
        return net["state"](modulus, polar, self.r, ratio, applied, stress)

    def energy(self, theta, gamma, modulus):
        return net["energy"](theta, gamma, self.r, modulus)


def run(row, law, fraction, *, r=1.5, volume=.6, length=20., order=1., d_nm=5., duration=80., tau=5.,
        fine=False, wave_cycle=None, drive=None, soft=.5625, gap=250., **fixture):
    command = graded["pulse"](duration, soft) if drive is None else drive
    return graded["fixture"](row, law, command, dict(length_mm=length, order=order, d_nm=d_nm, tau_ms=tau),
                             volume=volume, chain=Chain(r), contact_fraction=fraction, fine=fine,
                             wave_cycle=wave_cycle, gap=gap, **fixture)


def summary(data, f, law, fraction):
    return dict(f=f, law=law, fraction=fraction, volume_cm3=data.get("volume_cm3", 5.),
                **{k: data[k] for k in ("d_nm", "step_ratio", "initial_strain", "min_strain", "max_strain",
                                        "min_shear_kPa", "max_shear_kPa", "tau_ms", "length_mm",
                                        "gap_um", "P_C_m2", "residual_Pa", "fine")},
                **skin["inspect"](data))


def case(row, law, fraction, **kwargs):
    return summary(run(row, law, fraction, **kwargs), row["f"], law, fraction)


def study():
    source = net["source"]()
    all_rows, fine = [], []
    for f, volume, order in ((.32, .60, 1.), (.1, .60, 1.), (.32, .60, .8), (.32, .40, 1.),
                             (.32, 1., 1.), (.03, 1.5, 1.)):
        for law, fraction in (SURFACES if volume == .6 else SURFACES[:1]):
            coarse = case(source[f], law, fraction, volume=volume, order=order)
            all_rows.append(coarse)
            if (f == .32 and volume == .6 and order == 1.) or coarse["strict"]:
                ref = case(source[f], law, fraction, volume=volume, order=order, fine=True)
                skin["resolved"](coarse, ref)
                fine.append(ref)
    main = all_rows[0]

    def firm(row):
        return all(s["stroke"] for s in row["states"] if s["level"] == "firm")
    score = dict(firm=firm(main), soft=all(s["stroke"] for s in main["states"] if s["level"] == "soft"),
                 heat=main["angular_W"] < .3, current=main["peak_A"] < .08, light=not firm(all_rows[5]),
                 reset=not any(q["strict"] for q in all_rows[:5]), small=not firm(all_rows[15]))
    return ev["report"]("microstack", ["MICROSTACK_FORECAST.md", "network_shear.json", "skin.json", "coupled.json"],
                        Q45=dict(score=score, geometry=net["shear"]["geometry"](20., .6, 5.),
                                 cases=all_rows, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "microstack.json"))
