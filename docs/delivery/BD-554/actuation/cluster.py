"""Q10. Coupled restricted rotors, one angular step at a time. No kinetic coarse graining."""
import runpy
from math import pi
from pathlib import Path

import numpy as np
from scipy.sparse import coo_matrix, diags, eye
from scipy.sparse.linalg import spsolve
from scipy.special import exprel, softmax

HERE = Path(__file__).resolve().parent
drive = runpy.run_path(str(HERE / "drive.py"))
rows = runpy.run_path(str(HERE / "rows.py"))
D, KT, NA, CELL = (rows[k] for k in ("D", "KT", "NA", "CELL"))
check = drive["check"]


def generator(record, pair, n, mode, diffusion, er, angle, tension):
    bins = record["states"]
    check(isinstance(n, int) and 1 <= n <= 3 and bins in (12, 24) and bins**n <= 1728,
          "outside finite joint-state budget")
    check(diffusion > 0 and tension >= 0, "invalid drag or tension")
    volume = n*CELL
    alpha = np.deg2rad(angle)
    axes = np.array([[0., np.cos(alpha), -np.sin(alpha)], [0., np.sin(alpha), np.cos(alpha)]])
    moments = np.array(record["moments_D"])
    marker = np.array(record["marker_A"])
    interaction = rows["coupling"](moments, pair, mode, er)
    ids = np.arange(bins**n)
    strides = bins**np.arange(n)
    state = (ids[:, None]//strides) % bins
    strain = (marker @ axes[0])[state].mean(axis=1)/10
    mu = D*(moments @ axes[1])[state].sum(axis=1)
    u = np.array(record["U_kJ_mol"])[state].sum(axis=1)*(1000/NA/KT)
    u += interaction[state[:, :-1], state[:, 1:]].sum(axis=1)
    u += (tension*volume*strain - drive["BIAS"]*mu)/KT
    equilibrium = softmax(-u)
    # All faces are generated once. The finite-volume rates give a reflecting end at each gate.
    source, dimension = np.where(state < bins-1)
    target = source + strides[dimension]
    delta = u[target] - u[source]
    rate = diffusion/(pi/bins)**2
    values = rate/exprel(np.r_[delta, -delta])
    q = coo_matrix((values, (np.r_[source, target], np.r_[target, source])),
                   shape=(len(ids), len(ids))).tocsc()
    q -= diags(np.asarray(q.sum(axis=1)).ravel(), format="csc")
    check(np.max(abs(q.T @ equilibrium))/rate < 1.e-10, "joint generator violates detailed balance")
    return equilibrium, q, strain, mu, source, target, delta, rate


def response(record, pair, *, n=3, mode="atomic", hz=10., diffusion=1.e4, er=3., angle=45.,
             tension=50000., modulus=15.e6, fixed_b=None):
    check(hz > 0 and modulus > 0, "invalid frequency or modulus")
    eq_data = generator(record, pair, n, mode, diffusion, er, angle, tension)
    equilibrium, q, strain, mu = eq_data[:4]
    volume, bins = n*CELL, record["states"]
    # Two responses share the same resolvent. Use scaled drives to keep right-hand sides well conditioned.
    features = np.column_stack((mu*1.e6/KT, -volume*strain*1.e5/KT))
    eq = equilibrium[:, None]*(features - equilibrium @ features)
    operator = 2j*pi*hz*eye(len(mu), format="csc") - q.T
    rhs = -q.T @ eq
    dyn = spsolve(operator.tocsc(), rhs)
    residual = float(np.max(abs(operator@dyn-rhs)) / max(np.max(abs(rhs)), 1.e-16))
    check(residual < 1.e-8, "unresolved joint response")
    dyn -= equilibrium[:, None]*dyn.sum(axis=0)
    electric, mechanical = dyn[:, 0]*1.e-6, dyn[:, 1]*1.e-5
    d = strain @ electric
    c = 1/modulus - strain @ mechanical
    chi = drive["PERM"] + mu @ electric/volume
    check(abs(d+mu @ mechanical/volume) < 2.e-15 and chi.real > 0 and c.real > 0, "nonreciprocal response")
    static = float(strain @ eq[:, 0] * 1.e6)
    return dict(name=record["name"], n=n, bins=bins, joint_states=len(mu), gap_A=pair["spacing_A"],
                axis=pair["axis"], mode=mode, medium=er, angle=angle, hz=hz, diffusion=diffusion,
                Y_MPa=modulus/1e6, residual=residual, static_pm_V=static,
                **drive["ports"](d, c, chi, hz, tension, fixed_b))


def study(data):
    main, control, refined = data["records"]

    def run(record, axis, gap=10., **options):
        pair = next(p for p in record["pairs"] if p["spacing_A"] == gap and p["axis"] == axis)
        return response(record, pair, **options)

    base = [run(main, axis, mode=mode) for axis in ("v", "u") for mode in ("none", "atomic", "point")]
    independent, v, point, _, u, _ = base
    key = "output_J_m3"
    check(not any(r["slack"] for r in base), "slack in main comparison")
    scores = dict(v_gain=v[key] > 1.5*independent[key], u_loss=u[key] < .75*independent[key],
                  lower_efficiency=v["eta_95"] < independent["eta_95"],
                  point_too_high=point[key] >= 1.2*v[key])
    tests = [run(main, "v", n=1), run(main, "v", n=2), run(refined, "v", n=2),
             run(main, "v", gap=8.), run(main, "v", gap=12.), run(control, "v"),
             run(main, "v", er=6.), run(main, "v", angle=-45.),
             run(main, "v", fixed_b=independent["B_Pa_s"]), run(main, "v", modulus=1.e6)]
    rates = [run(main, "v", diffusion=value) for value in (1.e2, 1.e3, 1.e5, 1.e6)]
    return dict(cases=base, score=scores, sensitivity=tests, rates=rates)
