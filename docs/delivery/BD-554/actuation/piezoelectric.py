"""Static electromechanical response of two neutral, rigid molecules with reference electrodes."""
from pathlib import Path
import runpy

import numpy as np
from scipy.linalg import eigh

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
vib = ev["model"]("vibration")
lp, EPS, EA, KT, check, I = (vib[t] for t in ("lp", "EPS", "EA", "KT", "check", "I"))
sc, spin = lp["sc"], lp["sc"]["SPIN"]
INPUTS = [*lp["INPUTS"], "vibration.json", "PIEZO_FORECAST.md"]
FIELD, VOLUME = 1.e7, 5.e-6
ZERO = np.zeros(15)


def kelvin():
    symmetric = [np.outer(e, e) for e in I]
    skew = []
    for i, j in ((1, 2), (0, 2), (0, 1)):
        a = np.outer(I[i], I[j])
        symmetric.append((a+a.T)/np.sqrt(2.))
        skew.append((a-a.T)/np.sqrt(2.))
    q = np.eye(15)
    q[:9, :9] = np.stack([*symmetric, *skew], axis=-1).reshape(9, 9)
    check(np.max(abs(q.T@q-np.eye(15))) < 1.e-12, "invalid strain metric")
    return q


Q = kelvin()


def problem(sample):
    initial = sample["cell"], sample["p"], sample["r"]
    volume = np.linalg.det(initial[0])*1.e-30
    mu = (sample["model"]["q"]@sample["xyz"][0])*EA
    return dict(sample=sample, initial=initial, volume=volume, factor=2.*KT/volume, mu=mu)


def flux(system, u):
    """Refer dipole to the undeformed cell using F^{-1}, leaving out the field-independent background."""
    cell, p, rotation = sc["pose"](system["initial"], u)
    f = I+u[:9].reshape(3, 3)
    inverse = np.linalg.inv(f)
    a = system["mu"]/system["volume"]
    b = system["sample"]["sign"]*rotation@a
    density = inverse@(a+b)
    jac = np.zeros((3, 15))
    jac[:, :9] = -np.einsum("li,j->lij", inverse, density).reshape(3, 9)
    turn = spin*sc["rotation_gradient"](spin*u[12:])
    jac[:, 12:] = inverse@np.cross(turn.T, b).T
    return density, jac


def electric(system, u, field):
    """Reference electric enthalpy per undeformed volume and its 15 derivatives, SI units."""
    m, j = flux(system, u)
    f = I+u[:9].reshape(3, 3)
    factor = 3.*EPS*np.linalg.det(f)
    check(factor > 0., "invalid electric deformation")
    e = np.linalg.solve(f.T, field)
    g = -j.T@field
    g[:9] += (factor*(np.outer(e, np.linalg.solve(f, e))-.5*(e@e)*np.linalg.inv(f).T)).ravel()
    return -m@field-.5*factor*(e@e), g


def value(system, u, field):
    sample = system["sample"]
    y, g = sc["value"](sample["model"], system["initial"], sample["sign"], u)
    t, w = electric(system, u, field)
    return y+t/system["factor"], g+w/system["factor"]


def curvature(system, u, field, step):
    h = np.zeros((15, 15))
    for j, v in enumerate(np.eye(15)):
        a, b = (value(system, u+s*step*v, field)[1] for s in (1., -1.))
        h[:, j] = (a-b)*(.5/step)
    err = np.max(abs(h-h.T))
    check(err < .005, "asymmetric electric curvature")
    return .5*(h+h.T), err


def spectrum(x):
    return np.linalg.svd(x, compute_uv=False)


def first(v):
    # Choose one sign for the leading field axis. Only its span matters.
    return v*np.sign(v[np.argmax(abs(v))])


def operators(system, h):
    """Integrate out antisymmetric F, relative translations and the second molecular turn at fixed strain."""
    m, jac = flux(system, ZERO)
    jac = jac@Q
    w = (Q.T@h@Q)*system["factor"]
    fixed, inner, mixed = w[:6, :6], w[6:, 6:], w[6:, :6]
    relaxation = -np.linalg.solve(inner, mixed)
    elastic = fixed+mixed.T@relaxation
    electrical = jac[:, :6]+jac[:, 6:]@relaxation
    compliance = np.linalg.inv(elastic)
    d = compliance@electrical.T
    strain_release = electrical@d
    locked = jac[:, :6]
    # Current-volume density in a nonrotating lab includes +S m − tr(S) m
    # relative to the reduced charge, for a symmetric infinitesimal strain S.
    basis = Q[:9, :6].T.reshape(6, 3, 3)
    raw = electrical+(basis@m-np.trace(basis, axis1=1, axis2=2)[:, None]*m).T
    increment = jac[:, 6:]@np.linalg.solve(inner, jac[:, 6:].T)
    permittivity = 3.*EPS*I+increment+strain_release
    coupling = eigh(strain_release, permittivity, eigvals_only=True)
    check(np.linalg.eigvalsh(elastic)[0] > 0. and np.linalg.eigvalsh(inner)[0] > 0.
          and np.linalg.eigvalsh(fixed-elastic)[0] > -.1 and coupling[0] > -1.e-9 and coupling[-1] < 1.,
          "inconsistent electroelastic response")
    direct = np.linalg.solve(h, (jac@Q.T).T/system["factor"])
    check(np.max(abs((Q.T@direct)[:6]-d)) < 1.e-18, "different free-strain derivatives")
    u, singular, vh = np.linalg.svd(d, full_matrices=False)
    field_axis = first(vh[0]) if system["sample"]["label"] == "polar" else I[0]
    return dict(fixed=fixed, c=elastic, e=electrical, d=d, raw=raw, locked=locked,
                increment=increment, strain_release=strain_release, k2=coupling[-1], polarization=m,
                direction=field_axis, derivative=direct, relaxation=relaxation)


def report(sample, system, h, fields, ref):
    t = operators(system, h)
    axis = t["direction"]
    response = t["increment"]/EPS
    locked = np.max(abs(response-np.asarray(ref["electric"]["tensor"])))
    check((sample["name"], sample["law"], sample["label"]) == (ref["name"], ref["law"], ref["label"])
          and locked < 1.e-6, "different fixed-lattice susceptibility")
    out = dict(model=sample["name"], law=sample["law"], label=sample["label"], electric_check=locked,
               fixed_GPa=(np.linalg.eigvalsh(t["fixed"])*1.e-9).tolist(),
               elastic_GPa=(np.linalg.eigvalsh(t["c"])*1.e-9).tolist(),
               polarization=t["polarization"].tolist(), stiffness_GPa=(t["c"]*1.e-9).tolist(),
               e=t["e"].tolist(), d_pm_V=(t["d"]*1.e12).tolist(),
               proper=spectrum(t["e"]).tolist(), density=spectrum(t["raw"]).tolist(),
               locked=spectrum(t["locked"]).tolist(), free=(spectrum(t["d"])*1.e12).tolist(), coupling=t["k2"],
               field_axis=axis.tolist(), strain=(t["d"]@axis*FIELD).tolist())
    out.update(blocked_MPa=out["proper"][0]*FIELD*1.e-6, travel_mm=out["free"][0]*FIELD*1.e-12*75.,
               work_mJ=.5*FIELD**2*np.linalg.eigvalsh(t["strain_release"])[-1]*VOLUME*1.e3)
    if fields:
        out["levels"] = nonlinear(system, h, t)
    return out


def relax(system, h0, drive, init):
    """Apply the small field by a chord iteration, checking the final Hessian independently."""
    v = init.copy()
    for i in range(24):
        y, g = value(system, v, drive)
        step = np.linalg.solve(h0, g)
        if np.max(abs(g)) < 1.e-8 and np.linalg.norm(step) < 2.e-12:
            break
        check(np.linalg.norm(v) < .015 and np.max(abs(step)) < .01, "out of local field basin")
        v -= step
    else:
        raise ValueError("finite field did not converge")
    h, error = curvature(system, v, drive, 6.e-6)
    smallest = np.linalg.eigvalsh(h)[0]
    check(smallest > 1.e-5, "finite-field curvature negative")
    f = I+v[:9].reshape(3, 3)
    _, s, vh = np.linalg.svd(f)
    stretch = vh.T@np.diag(s)@vh-I
    strain = (Q[:9, :6].T@stretch.ravel())
    return v, strain, dict(field=drive.tolist(), internal=v.tolist(), strain=strain.tolist(), minimum=smallest,
                           steps=i, residual=np.max(abs(g)), symmetry=error, potential=y)


def nonlinear(system, h, t):
    baseline, ref, _ = relax(system, h, np.zeros(3), ZERO)
    levels = []
    for mv in (5., 10.):
        field = t["direction"]*mv*1.e6
        perturb = t["derivative"]@field
        prediction = t["d"]@field
        try:
            _, a, plus = relax(system, h, field, baseline+perturb)
            _, b, minus = relax(system, h, -field, baseline-perturb)
        except (ValueError, ArithmeticError, np.linalg.LinAlgError) as e:
            levels.append(dict(mv=mv, failure=lp["iv"]["refusal"](e)))
            continue
        odd, even = .5*(a-b), .5*(a+b)-ref
        row = dict(mv=mv, plus=plus, minus=minus, odd=np.linalg.norm(odd), even=np.linalg.norm(even),
                   discrepancy=np.linalg.norm(odd-prediction))
        if system["sample"]["label"] == "polar":
            row["relative"] = row["discrepancy"]/np.linalg.norm(prediction)
        levels.append(row)
    return levels
