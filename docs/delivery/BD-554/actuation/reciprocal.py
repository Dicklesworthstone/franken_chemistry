"""Q53. Direct and converse shear of an unbiased film share the same rotating population."""
from math import isfinite, pi
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import solve_ivp

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
net = ev["model"]("network_shear")
EPS, K, check = (net[k] for k in ("EPS", "K", "check"))
H, AREA, PARASITIC, R = 5.e-6, 1.e-4, 100.e-12, 1.e7
FREQUENCIES = (1., 10., 100., 1000.)


def constants(row, r=1.5, tau_ms=5., order=1.):
    spec = net["specimen"](row, r, order, 5.)
    g = spec["modulus"]
    check(1. <= r <= 3. and .5 <= tau_ms <= 100. and g > 0., "unsupported shear susceptibility")
    return dict(A=g/r, B=g*(r-1.)/r, C=K+g*(r-1.)**2/r, eta=K*tau_ms*.001, P=spec["polar"],
                ea=3.*EPS, ei=30.*EPS, t=2.*50.e-9/H)


def harmonic(c, hz, sa=0., si=0.):
    """Inputs are signed applied strain and rail field. D* = total current density / (i omega)."""
    check(0. <= hz <= 1.e5 and 0. <= sa <= 1.e-7 and 0. <= si <= 1.e-7 and
          (hz > 0. or sa == si == 0.), "a conductor needs a finite frequency")
    s = 2j*pi*hz
    A, B, C, P = (c[k] for k in ("A", "B", "C", "P"))
    ea = c["ea"]+(sa/s if hz else 0.)
    ei = c["ei"]+(si/s if hz else 0.)
    z = c["t"]/ei
    factor = 1./(1.+ea*z)
    p = P*factor
    L = C+c["eta"]*s+P*p*z
    mech, e, dielectric = A-B*B/L, p*B/L, ea*factor+p*p/L
    check(mech.real > 0. and dielectric.real > 0., "nonpositive storage")
    # Independent complex linear solve. Columns are responses to unit strain and field.
    # Unknowns in order: angle, E_active, E_passive. Continuity includes conduction.
    M = np.array([[C+c["eta"]*s, -P, 0.], [P, ea, -ei], [0., 1., c["t"]]], complex)
    M[1] *= 1.e10
    theta, _, layer = np.linalg.solve(M, np.array([[B, 0.], [0., 0.], [0., 1.]]))
    direct = ei*layer[0]
    converse = B*theta[1]
    check(np.allclose([e, e, mech, dielectric], [direct, converse, A-B*theta[0], ei*layer[1]],
                      rtol=1.e-10, atol=1.e-20), "charge or cross response mismatch")
    # Work per cycle is pi times this Hermitian quadratic form on strain and field.
    # Scale E by 1 MV/m for the numerical eigenvalue comparison.
    loss = np.array([[mech.imag, -1.e6*e.imag], [-1.e6*e.imag, -1.e12*dielectric.imag]])
    check(np.linalg.eigvalsh(loss)[0] >= -1.e-7, "negative dissipation")
    return mech, e, dielectric


def nodes(e, dielectric, hz, shared, added=True, shunt=False, stray=PARASITIC):
    """Signed common strain or opposite strain on equal films, with opposite poling."""
    check(isfinite(stray) and stray >= 0. and hz >= 0. and (not shunt or hz > 0.)
          and all(type(b) is bool for b in (shared, added, shunt)), "invalid node")
    load = stray + (1./(2j*pi*hz*R) if shunt else 0.)
    if shared:
        slope = 2.*e if added else 0.
        return slope*slope/(2.*(2.*dielectric+H*load/AREA))
    return e*e/(dielectric+H*load/AREA)


def direct_node(c, hz, sa, si, shunt, direction, cross):
    """Explicit common potential solve with separate inner fields and both film torques."""
    check(direction in (-1, 1), "inconsistent shear direction")
    s = 2j*pi*hz
    wire = -1. if cross else 1.
    ea, ei = c["ea"]+sa/s, c["ei"]+si/s
    # theta1, Ea1, Ei1, theta2, Ea2, Ei2, E_node. Use 1 MV/m units for fields.
    M = np.zeros((7, 7), complex)
    b = np.zeros(7, complex)
    for j, sign, g, lead in ((0, 1., 1., 1.), (3, -1., direction, wire)):
        M[j, j:j+2] = (c["C"]+s*c["eta"])*1.e-6, -sign*c["P"]
        b[j] = c["B"]*g*1.e-6
        M[j+1, j:j+3] = sign*c["P"], 1.e6*ea, -1.e6*ei
        M[j+2, j+1:j+3] = 1., c["t"]
        M[j+2, -1] = -lead
        M[6, j+2] = lead*1.e6*ei
    M[6, 6] = 1.e6*H*(PARASITIC+(1./(s*R) if shunt else 0.))/AREA
    x = np.linalg.solve(M, b)
    return c["A"]-.5*c["B"]*(x[0]+direction*x[3])


def benchmark():
    table = {}
    for shunt in (False, True):
        for common in (False, True):
            inc = nodes(.00430, EPS*3., 10., common, shunt=shunt)
            table[("shared" if common else "separate")+("_shunt" if shunt else "")] = inc.real*.000001
    for key, target in zip(("separate", "shared", "separate_shunt", "shared_shunt"),
                           (.586, .636, .080, .221), strict=True):
        check(abs(table[key]-target) < .0006, "D-003 static coupon mismatch")
    return table


def equilibrium(row):
    c = constants(row)
    params = net["specimen"](row, 1.5, 1., 5.)
    m, e, eps = harmonic(c, 0.)
    load, field = 10., 1.e3
    a, b = (net["state"](**params, applied=x, stress=0.) for x in (-field, field))
    held = net["state"](**params, applied=0., stress=load)
    f = np.array([(b["shear"]-a["shear"])/(2.*field),
                  (b["D_C_m2"]-a["D_C_m2"])/(2.*field), -held["shear"]/load, -held["D_C_m2"]/load])
    linear = np.array([e/m, eps+e*e/m, 1./m, e/m])
    err = max(abs(f/linear-1.))
    isolation = nodes(e, eps, 0., False, stray=0.).real
    check(err < 1.e-6 and isolation < c["A"]-m.real and
          abs((m+isolation).imag) < 1.e-10, "nonlinear derivatives or static bound")
    return dict(relative=err, storage_MPa=m.real*1.e-6, slope_mC_m2=e.real*1.e3,
                clamped_relative=eps.real/EPS, free_relative=(eps+e*e/m).real/EPS,
                zero_stray_delta_MPa=isolation*1.e-6, angular_softening_MPa=(c["A"]-m.real)*1.e-6)


def time_check(c, hz, sigma):
    """Drive the two linear differential equations from rest. Compare the last complex harmonic."""
    m, e, eps = harmonic(c, hz, sigma, sigma)
    w = 2.*pi*hz
    strain, applied = .001, 1.e4*np.exp(.7j)
    C, B, P, ea, ei, t = (c[k] for k in ("C", "B", "P", "ea", "ei", "t"))

    def ports(x, y):
        theta, q = y
        ph = np.exp(1j*w*x)
        g = (strain*ph).real
        Ea = ((applied*ph).real-t*(q+P*theta)/ei)/(1.+t*ea/ei)
        Ei = (q+P*theta+ea*Ea)/ei
        dt, dq = (B*g+P*Ea-C*theta)/c["eta"], sigma*(Ea-Ei)
        j = sigma*Ea+(P*dt+ea*((1j*w*ph*applied).real-t*dq/ei))/(1.+ea*t/ei)
        return dt, dq, c["A"]*g-B*theta, j
    # More than 25 time constants for the slow interfacial mode.
    n = 80 if sigma else 5
    horizon = n/hz
    grid = (np.arange(1024)/1024+n-1)/hz
    sol = solve_ivp(lambda a, b: ports(a, b)[:2], (0., horizon), (0., 0.), t_eval=grid,
                    method="DOP853", rtol=1.e-10, atol=1.e-16, max_step=.02/hz)
    check(sol.success, "harmonic check failed")
    stress, current = ports(grid, sol.y)[2:]
    weight = 2.*np.exp(-1j*w*grid)/len(grid)
    s, j = m*strain-e*applied, 1j*w*(e*strain+eps*applied)
    errs = [abs((weight@signal)/target-1.) for signal, target in ((stress, s), (current, j))]
    check(max(errs) < 1.e-6, "time and frequency responses disagree")
    return errs


def pair(z, factor):
    return dict(real=z.real*factor, imag=z.imag*factor, magnitude=abs(z)*factor)


def case(row, hz, sigma):
    c = constants(row)
    m, e, eps = harmonic(c, hz, sigma, sigma)
    nodes_fit, null = {}, []
    for shunt in (False, True):
        arrangement = {}
        for direction in (1, -1):
            for cross in (False, True):
                adding = (direction == -1) != cross
                delta = nodes(e, eps, hz, True, adding, shunt)
                full = direct_node(c, hz, sigma, sigma, shunt, direction, cross)
                check(abs(full-m-delta) < 1.e-6 and full.imag >= -1.e-7 and full.real > 0.,
                      "negative total loss or independent network mismatch")
                if not adding:
                    null.append(abs(full-m))
                key = ("same" if direction == 1 else "opposite")+("_cross" if cross else "_like")
                arrangement[key] = pair(delta, .000001)
        sep = nodes(e, eps, hz, False, shunt=shunt)
        check((m+sep).imag >= -1.e-7 and (m+sep).real > 0., "invalid isolated response")
        nodes_fit["shunt" if shunt else "open"] = dict(**arrangement, separate=pair(sep, .000001))
    return dict(f=row["f"], hz=hz, sigma=sigma, modulus_MPa=pair(m, 1.e-6), slope_mC_m2=pair(e, 1.e3),
                d_pm_V=pair(e/m, 1.e12), clamped=pair(eps, 1./EPS), free=pair(eps+e*e/m, 1./EPS),
                clamped_nF=pair(eps, AREA/H*1.e9), direct_nA=2*pi*hz*abs(e)*.001*AREA*1.e9,
                naive_MPa=abs(e)**2/(3*EPS+H*PARASITIC/AREA)*.000001, networks_MPa=nodes_fit,
                max_null_Pa=max(null))


def study():
    source = net["source"]()
    rows = [case(source[f], hz, sigma) for f in (.32, .03) for sigma in (0., 1.e-9) for hz in FREQUENCIES]
    x, y = rows[1], rows[9]
    n = x["networks_MPa"]

    def delta(r):
        return r["networks_MPa"]["open"]["separate"]["real"]
    score = dict(coupled=x["clamped"]["real"] > 30. and x["slope_mC_m2"]["magnitude"] > 10.,
                 overestimate=x["naive_MPa"] > 8.*delta(x),
                 shunt=n["shunt"]["same_cross"]["real"] > .7*n["open"]["same_cross"]["real"],
                 dilute=abs(delta(y)) < .1*abs(delta(x)), sign=min(map(delta, rows[2:4])) < 0.,
                 null=max(r["max_null_Pa"] for r in rows) < 1., current=x["direct_nA"] > 50.)
    return ev["report"]("reciprocal", ["RECIPROCAL_FORECAST.md", "coupled.json", "zero.json"],
                        Q53=dict(score=score, cases=rows, original_MPa=benchmark(),
                                 static=[equilibrium(source[f]) for f in (.32, .03)],
                                 time_error=[time_check(constants(source[.32]), 10., s) for s in (0., 1.e-9)]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "reciprocal.json"))
