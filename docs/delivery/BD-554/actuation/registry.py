"""Q35. Isolated electronic correction and orientation averaging of the true chord."""
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import softmax

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
chord, planar = (ev["model"](name) for name in ("chord", "planar"))
film, drive, check, KT, CELL = (planar[k] for k in ("film", "drive", "check", "KT", "CELL"))


def load():
    samples, factor = chord["read"]((D/"planar_scan.jsonl").read_bytes(), planar=True)
    return samples, chord["profiles"](samples, factor)


def grid(samples, energy, charge, n=24):
    mu = np.array([r[charge][1:] for r in samples])
    ends = np.array([r["ends_A"] for r in samples])
    u, m, xy = chord["refine"](energy, mu[:, 0], ends, n, parity=1.)
    normal = chord["refine"](energy, mu[:, 1], ends, n)[1]
    data = [dict(energy_kJ_mol=k, mu_D=[None, a, b], ends_A=end)
            for k, a, b, end in zip(u, m, normal, xy, strict=True)]
    return dict(bins=n, samples=data)


def response(g, *, fraction=1., bias=250.e3, angle=0., diffusion=1.e4, finite=False, y=15.e6, volume=1.):
    check(0 <= fraction <= 1. and (not finite or fraction == 1.) and .5 <= volume <= 5., "invalid mixture")
    dphi, u, strain, moment = planar["features"](g, angle)
    w = softmax(-u)
    d0 = (strain-w@strain)@(w*(moment-w@moment))/KT
    coefficients = sum(weight*np.asarray(drive["susceptibility"](dphi, u, strain, sign*moment, False,
                       diffusion, 10., y, bias, volume*CELL))
                       for weight, sign in ((fraction, 1.), (1.-fraction, -1.)) if weight)
    result = dict(name="N2-35", bins=g["bins"], forward=fraction, zero_pm_V=d0*(2*fraction-1.)*1.e12,
                  angle_deg=angle, half=False, Y_MPa=y/1.e6, span_A=film["mean_span"](g, 0.), volume_nm3=volume,
                  hz=10., diffusion=diffusion, **drive["ports"](*coefficients, 10., bias))
    if finite:
        result["finite"] = drive["finite_response"](dphi, u, strain, moment, result, volume=volume*CELL)
    return result


def study():
    samples, laws = load()

    def run(energy="MP2", charge="dipole_D", n=24, **settings):
        g = grid(samples, laws[energy], charge, n)
        return dict(energy=energy, charge=charge, **response(g, **settings))

    ff, rhf, mp = rows = [run("MMFF", "mu_D"), run("RHF"), run(finite=True)]
    checks = [run("MMFF"), run(charge="mu_D"), run("MMFF", "alternate_D")]
    refined = [run(n=n) for n in (48, 96, 192)]
    controls = [run(**opt) for opt in (dict(bias=50.e3), dict(angle=90.), dict(angle=180.),
                dict(diffusion=100.), dict(diffusion=1000.), dict(diffusion=1.e5), dict(volume=2.),
                dict(y=1.e6), dict(y=10.7422942513e6), dict(y=5.e6))]
    mixed = [run(fraction=f) for f in (.90, .75, .50, .25, .10, 0.)]
    main = mp["output_J_m3"]
    check(main > 0, "unresolved scale")
    ratios = [r["output_J_m3"]/main for r in mixed]
    score = dict(negative=mp["zero_pm_V"] < -200., weak=main < ff["output_J_m3"],
                 loaded=main > 250. and mp["min_tension_kPa"] > 0 and mp["eta_95"] > .10,
                 finite=abs(mp["finite"]["work_relative_to_linear"]-1.) <= .05,
                 order=.5 <= ratios[0] <= .75, cancellation=ratios[2] < .01)
    profiles = {k: dict(near_normal_kJ_mol=min(u[5], u[6]), near_flat_kJ_mol=min(u[0], u[-1]),
                        sampled_kJ_mol=u.tolist()) for k, u in laws.items()}
    return ev["report"]("registry", ["REGISTRY_FORECAST.md", "planar_scan.jsonl", "planar.json"],
                        Q35=dict(score=score, cases=rows, charge_effects=checks, interpolation=refined,
                                 controls=controls, mixtures=mixed, ratios=ratios, profiles=profiles))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "registry.json"))
