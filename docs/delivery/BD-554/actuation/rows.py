"""Finite open rows of gated molecules. Exact summation on the chosen angular grid."""
from math import cos, isfinite, radians, sin

import numpy as np
from scipy.special import logsumexp, softmax

KT = 1.380649e-23 * 298.15
NA = 6.02214076e23
D = 3.33564e-30
COULOMB = 8.9875517923e9
CELL = 1.e-27


def distribution(onsite, interaction, n):
    """Log-space forward/backward recurrence, including both free ends and oriented pairs."""
    if not (isinstance(n, int) and 1 <= n <= 64 and 1 < len(onsite) <= 64
            and interaction.shape == (len(onsite), len(onsite)) and
            np.isfinite(onsite).all() and np.isfinite(interaction).all()):
        raise ValueError("invalid row dimensions or interaction")
    left = [-onsite]
    right = [np.zeros_like(onsite)]
    for _ in range(n-1):
        left.append(-onsite+logsumexp(left[-1][:, None]-interaction, axis=0))
        right.append(logsumexp((right[-1]-onsite)[None, :]-interaction, axis=1))
    right.reverse()
    p = softmax(np.array(left) + np.array(right), axis=1)
    pairs = np.array([softmax(left[i][:, None]-interaction+(right[i+1]-onsite)[None, :])
                      for i in range(n-1)])
    if n > 1 and max(abs(pairs.sum(axis=2)-p[:-1]).max(), abs(pairs.sum(axis=1)-p[1:]).max()) > 1.e-10:
        raise ValueError("inconsistent neighbor marginals")
    return float(logsumexp(left[-1])), p, pairs


def coupling(moments, pair, mode, er):
    if not isfinite(er) or er < 1. or pair["axis"] not in ("u", "v"):
        raise ValueError("invalid medium or axis")
    full, vdw = (np.array(pair[key]) for key in ("full_kJ_mol", "vdw_kJ_mol"))
    if mode == "none":
        return np.zeros_like(full)
    if mode == "point":
        along = moments[:, 1 if pair["axis"] == "u" else 2]
        return (moments @ moments.T-3*np.outer(along, along))*COULOMB*D**2/(
            KT*er*(pair["spacing_A"]*1.e-10)**3)
    if mode == "vdw":
        return vdw * (1000/NA/KT)
    if mode == "atomic":
        return (vdw+(full-vdw)*(3./er)) * (1000/NA/KT)
    raise ValueError("unknown row interaction")


def evaluate(record, pair, mode="atomic", n=8, er=3., angle=45.):
    alpha = radians(angle)
    moments = np.array(record["moments_D"])
    mu = (moments[:, 1]*sin(alpha) + moments[:, 2]*cos(alpha)) * D
    marker = np.array(record["marker_A"])
    strain = (marker[:, 1]*cos(alpha) - marker[:, 2]*sin(alpha)) / 10
    potential = np.array(record["U_kJ_mol"])*1000/NA/KT
    pair_energy = coupling(moments, pair, mode, er)

    def state(field, stress):
        onsite = potential + (stress*CELL*strain - field*mu)/KT
        _, p, bonds = distribution(onsite, pair_energy, n)
        close = np.array(pair["distance_A"]) < 2.
        # Test if the idealized point/independent law puts weight on very close contacts.
        mass = float((bonds * close).sum()/(n-1)) if n > 1 else 0.
        return float(p.mean(axis=0) @ strain), float(p.mean(axis=0) @ mu / CELL), mass

    e0, p0, m0 = state(-10.e6, 0.)
    e1, p1, m1 = state(20.e6, 0.)
    load = 20000.
    e2, _, _ = state(20.e6, load)
    return dict(name=record["name"], states=record["states"], axis=pair["axis"],
                spacing_A=pair["spacing_A"], n=n, medium=er, mode=mode, angle_deg=angle,
                free=e1-e0, delta_P_mC_m2=(p1-p0)*1000, static_J_m3=load*(e2-e0-load/15.e6),
                nearest_A=float(np.min(pair["distance_A"])), prob_below_2A=max(m0, m1))


def study(data):
    main, control, refined = data["records"]
    base = []
    for record in (main, control, refined):
        for pair in record["pairs"]:
            ref = evaluate(record, pair, "none")
            if ref["free"] <= 0:
                raise ValueError("invalid zero-load reference")
            for typ in ("none", "point", "atomic", "vdw"):
                x = ref if typ == "none" else evaluate(record, pair, typ)
                base.append(dict(**x, gain=x["free"]/ref["free"]))
    gains = {(x["axis"], x["mode"]): x["gain"] for x in base
             if x["states"] == 12 and x["name"] == "N2-2,3-CN" and x["spacing_A"] == 10.}
    score = dict(point_v=gains["v", "point"] > 1.5, explicit_v=gains["v", "atomic"] > 1.2,
                 explicit_u=gains["u", "atomic"] < .9,
                 discrepancy=max(abs(gains[k, "point"]-gains[k, "atomic"]) for k in ("u", "v")) > .2)
    tests = [evaluate(main, pair, **settings) for pair in main["pairs"] if pair["spacing_A"] == 10.
             for settings in ({"n": 1}, {"n": 2}, {"n": 16}, {"n": 32}, {"er": 6.}, {"angle": -45.})]
    return dict(cases=base, score=score, sensitivity=tests)
