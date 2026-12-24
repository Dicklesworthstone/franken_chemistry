"""Q54. A two-input loss minimum and an alternative passive realization of the same response."""
import json
from math import pi
from pathlib import Path
import runpy
import sys

import numpy as np

DIR = Path(__file__).resolve().parent
ev = runpy.run_path(str(DIR/"evaluate.py"))
tests, reciprocal = (ev["model"](name) for name in ("film_null", "reciprocal"))
check = reciprocal["check"]
SHEAR = .001


def source(hz, *, reversed_fraction=0., sigma=0., parallel_S=0.):
    c = reciprocal["constants"](reciprocal["net"]["source"]()[.32])
    m, e, eps = reciprocal["harmonic"](c, hz, sigma, sigma)
    check(0 <= reversed_fraction <= 1. and parallel_S >= 0., "inadmissible fraction or conductance")
    return m, (1.-2.*reversed_fraction)*e, eps+parallel_S*reciprocal["H"]/(2j*pi*hz*reciprocal["AREA"])


def cycle_work(values, field):
    """Numerical mean from real strain, stress, current and rail field over a cycle of angular time."""
    m, e, eps = values
    stress, q = m*SHEAR-e*field, e*SHEAR+eps*field
    circle = np.exp(2j*pi*np.arange(2048)/2048)
    mechanical = (circle*stress).real*(circle*1j*SHEAR).real
    electrical = (circle*field).real*(circle*1j*q).real
    return 2.*pi*np.mean(mechanical+electrical)


def residual(values):
    m, e, eps = values
    check(m.imag > 0. and eps.imag < 0., "need positive losses")
    field = SHEAR*e.imag/(-eps.imag)
    fraction = 1.-e.imag**2/(m.imag*(-eps.imag))
    short = pi*m.imag*SHEAR**2
    work = cycle_work(values, field)
    check(-1.e-10 <= fraction <= 1. and abs(work/short-fraction) < 1.e-10
          and abs(cycle_work(values, 0.)/short-1.) < 1.e-10
          and all(cycle_work(values, x) >= work-1.e-10 for x in
                  (field+500., field-500., field-800.j, field*1j, -field)), "inconsistent power minimum")
    return dict(field_V_m=field, terminal_V=field*reciprocal["H"], short_J_m3=short, minimum_J_m3=work,
                remainder=fraction)


def components(c, hz, m):
    """No reversed patches. Split the angular mode into three independent passive responses."""
    check(0. <= m <= 1., "direction order outside comparison")
    z = c["t"]/c["ei"]
    base = c["ea"]/(1.+z*c["ea"])
    p = c["P"]/(1.+z*c["ea"])
    k = c["C"]+p*c["P"]*z
    root, rest = np.sqrt(m), np.sqrt(1.-m)
    # Generalized drives are B*strain+p*field. All three have the same drag and restoring force.
    b = np.array([c["B"]*root, c["B"]*rest, 0.])
    a = np.array([p*root, 0., p*rest])
    check(c["eta"] > 0. and k > 0. and np.min(b) >= 0. and np.min(a) >= 0.
          and c["A"]-b@b/k > 0., "impostor lacks a stable static limit")
    relaxation = np.diag(np.full(3, k+2j*pi*hz*c["eta"]))
    shear, field = np.linalg.solve(relaxation, np.column_stack((b, a))).T
    return c["A"]-b@shear, a@shear, base+a@field


def simulated(reversed_fraction, error):
    m, e, eps = source(10., reversed_fraction=reversed_fraction)
    pairs = {k: [z.real, z.imag] for k, z in zip(tests["KEYS"], (m, e, e, eps), strict=True)}
    errors = {k: [error*abs(x) for x in z] for k, z in pairs.items()}
    return dict(schema="quiet.film-loss.v1", convention=tests["SIGN"], source="synthetic", frequency_Hz=10.,
                specimen="synthetic trace network", protocol="Q54 common strain and common voltage",
                state=f"zero bias, 32% inventory, {100*reversed_fraction:g}% reversed",
                uncertainty_source="Illustrative simultaneous componentwise sensitivity, no instrument data.",
                values=pairs, absolute_bounds=errors)


def study():
    primary = source(10.)
    target = residual(source(10., reversed_fraction=.1))["remainder"]
    c = reciprocal["constants"](reciprocal["net"]["source"]()[.32])
    # Fit a pure parallel shunt to the residual alone, then hold its conductance fixed.
    w = 2.*pi*10.
    extra = primary[1].imag**2/((1.-target)*primary[0].imag)+primary[2].imag
    shunt = extra*w*reciprocal["AREA"]/reciprocal["H"]
    rows, errors = [], []
    for f in reciprocal["FREQUENCIES"]:
        base, mixed = source(f), source(f, reversed_fraction=.1)
        comparison = components(c, f, .8)
        errors.append([abs(a-b)/abs(ref) for a, b, ref in zip(mixed, comparison, base, strict=True)])
        rows.append(dict(hz=f, aligned=residual(base), reverse10=residual(mixed),
                         reverse50=residual(source(f, reversed_fraction=.5)),
                         conducting=residual(source(f, sigma=1.e-9)), shunt=residual(source(f, parallel_S=shunt))))
    boxes = []
    for size in (.02, .10):
        a, b = [tests["solve"](simulated(r, size)) for r in (0., .1)]
        boxes.append(dict(relative=size, aligned=a, reverse10=b,
                          separate=a["passive_residual"][1] < b["passive_residual"][0]))
    example = tests["analyze"]((DIR/"synthetic_film.json").read_bytes())
    check(example["passive_residual"] == boxes[0]["reverse10"]["passive_residual"], "different example")
    one, ten = rows[:2]
    x = ten["aligned"]
    score = dict(zero=abs(x["remainder"]) < 1.e-8 and abs(x["field_V_m"]) < 6.e4,
                 patches=abs(target-.36) < 1.e-6 and abs(ten["reverse50"]["remainder"]-1.) < 1.e-6,
                 alternative=max(map(max, errors)) < 1.e-8,
                 leakage=one["conducting"]["remainder"] > .5 and .05 < ten["conducting"]["remainder"] < .30,
                 intervals=boxes[0]["separate"] and not boxes[1]["separate"],
                 resistive=abs(ten["shunt"]["remainder"]-target) < 1.e-8 and
                 abs(one["shunt"]["remainder"]-one["reverse10"]["remainder"]) > .2)
    return ev["report"]("cancellation", ["NULL_FORECAST.md", "reciprocal.json", "coupled.json", "synthetic_film.json"],
                        Q54=dict(score=score, cases=rows, shunt_S=shunt, relative_errors=errors,
                                 boxes=boxes, example=example))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "cancellation.json"))
