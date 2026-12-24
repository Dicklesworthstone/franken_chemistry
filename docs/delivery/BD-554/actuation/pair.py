"""Q88–89. Compensated dipoles with opposite mechanical couplings, and the problem of selecting a sign."""
from math import atanh, ceil, pi, tanh
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
dom = ev["model"]("domains")
check, EPS, K, Z = (dom[k] for k in ("check", "EPS", "K", "SERIES"))
loss = ev["model"]("cancellation")
base = dom["material"]()
G = base["g"]
RATIOS = dict(pair=(1.5, 2./3.), identical=(1.5, 1.5))
SIGNS = dict(opposite=(1., -1.), reversed=(-1., 1.), same=(1., 1.))
LOCKS = (0., .5, 1., 2., 5., 10., 100.)
HZ = (0., 1., 10., 100., 1000.)


def coefficients(r):
    v = np.array(r)
    check(v.shape == (2,) and min(v) > .5 and max(v) < 2., "unsupported chain shape")
    return G/v, G*(v-1.)/v, K+G*(v-1.)**2/v


def harmonic(lock, hz, shape="pair", signs="opposite", scale=1.):
    check(0. <= lock <= 100. and 0. <= hz <= 1.e5 and shape in RATIOS and signs in SIGNS
          and 0. < scale <= 1., "unsupported pair hypothesis")
    a, b, c = coefficients(RATIOS[shape])
    p = scale*base["P"]*np.array(SIGNS[signs])
    check(abs(c[0]-c[1]) < 1.e-6, "common and differential coordinates not independent")
    viscosity = 2j*pi*hz*base["eta"]
    mode = np.array([[.5, .5], [.5, -.5]])
    h, q = mode@b, mode@p
    inv = 1./(c+[0., lock*1.e6]+viscosity)
    active = a.mean()-h@(inv*h)
    slope = h@(inv*q)
    dielectric = 3.*EPS+q@(inv*q)
    factor = 1./(1.+Z*dielectric)
    answer = np.array([active+Z*factor*slope*slope, factor*slope, factor*dielectric])
    # Original individual coordinates. Unknowns are two angles and the active field.
    # The two right hand sides correspond to unit shear and to unit nominal field.
    matrix = np.zeros((3, 3), complex)
    matrix[:2, :2] = np.diag(c+viscosity)+.5*lock*1.e6*np.array([[1., -1.], [-1., 1.]])
    matrix[:2, 2] = -p
    matrix[2] = [Z*p[0]*.5, Z*p[1]*.5, 1.+3.*EPS*Z]
    rhs = np.array([[b[0], 0.], [b[1], 0.], [0., 1.]])
    u = np.linalg.solve(matrix, rhs)
    stress = np.array([a.mean(), 0.])-.5*b@u[:2]
    charge = 3.*EPS*u[2]+.5*p@u[:2]
    check(np.allclose([stress[0], -stress[1], charge[0], charge[1]], answer[[0, 1, 1, 2]],
                      rtol=1.e-9, atol=1.e-16), "two-angle response mismatch")
    m, e, eps = answer
    gram = [[m.imag, -1.e6*e.imag], [-1.e6*e.imag, -1.e12*eps.imag]]
    check(m.real > 0. and eps.real > 0. and np.linalg.eigvalsh(gram)[0] >= -1.e-7,
          "unstable or active response")
    return answer


def summary(hz, response):
    m, e, eps = response
    def parts(z):
        return [z.real, z.imag]
    return dict(hz=hz, M_MPa=parts(m*1.e-6), e_mC_m2=parts(1.e3*e), relative=parts(eps/EPS),
                absolute_e_mC_m2=abs(e)*1.e3, absolute_d_pm_V=abs(e/m)*1.e12,
                remainder=loss["residual"](response)["remainder"] if hz else None)


def response():
    studies = []
    cancel = []
    for lock in LOCKS:
        rows = []
        for hz in HZ:
            ref = dom["rec"]["harmonic"](base, hz)
            shared = harmonic(lock, hz, "identical", "same")
            opposite = harmonic(lock, hz, "identical", "opposite")
            forward = harmonic(lock, hz)
            reverse = harmonic(lock, hz, signs="reversed")
            mean = .5*(forward+reverse)
            check(np.allclose(ref, shared, rtol=1.e-9, atol=1.e-16)
                  and abs(opposite[1]) < 1.e-15, "broken single-angle control")
            cancel.append(abs(mean[1]) < 1.e-15 and max(abs(mean[[0, 2]]/forward[[0, 2]]-1.)) < 1.e-10)
            rows.append(dict(pair=summary(hz, forward), parallel=summary(hz, harmonic(lock, hz, signs="same")),
                             identical=summary(hz, opposite), reference=summary(hz, ref)))
        studies.append(dict(lock=lock, rows=rows))
    free = studies[0]["rows"][2]
    p, r, m = (free[k] for k in ("pair", "reference", "parallel"))
    two, five = [s["rows"][2]["pair"] for s in studies[3:5]]
    ratio = p["absolute_e_mC_m2"]/r["absolute_e_mC_m2"]
    stroke = p["absolute_d_pm_V"]/r["absolute_d_pm_V"]
    scores = dict(slope=abs(ratio-1.25) < 1.e-9, travel=stroke < .8,
                  loss=.02 < p["remainder"] < .06 and two["remainder"] > .1,
                  same=m["absolute_e_mC_m2"] < .25*p["absolute_e_mC_m2"],
                  locking=two["absolute_e_mC_m2"] >= 10. > five["absolute_e_mC_m2"],
                  cancel=all(cancel))
    return dict(score=scores, slope_ratio=ratio, d_ratio=stroke, studies=studies)


def equilibrated(r, n, strain, field):
    check(type(n) is int and n >= 2 and n % 2 == 0 and abs(strain) <= .1 and abs(field) <= 2.e7,
          "incompatible biased cell")
    m, e, eps = r
    scale = n/base["rt"]
    x = e*strain*field*scale
    p = tanh(x)
    var = max(0., 1.-p*p)
    soft = m-scale*(e*field)**2*var
    return dict(N=n, order=p, stress=m*strain-e*field*p, charge=eps*field+e*strain*p,
                modulus_MPa=soft*1.e-6, active_stable=soft > 0., slope_mC_m2=1.e3*e*(p+x*var),
                relative=(eps+scale*(e*strain)**2*var)/EPS)


def selection(lock):
    r = harmonic(lock, 0.).real
    g, u = .05, 1.e7
    per = r[1]*g*u/base["rt"]
    need = 2*ceil(atanh(.9)/per/2.)
    limit = r[0]*base["rt"]/(u*r[1])**2
    errors = []
    rows = []
    for i in range(1, 13):
        n = 2**i
        def at(strain, field):
            return equilibrated(r, n, strain, field)
        row = at(g, u)
        gp, gm = at(g+.000001, u), at(g-.000001, u)
        ep, em = at(g, u+100.), at(g, u-100.)
        errors.extend([abs(.5*(gp["stress"]-gm["stress"])-row["modulus_MPa"]),
                       abs(5.e8*(gp["charge"]-gm["charge"])-row["slope_mC_m2"]),
                       abs(5.*(em["stress"]-ep["stress"])-row["slope_mC_m2"]),
                       abs((ep["charge"]-em["charge"])/(200.*EPS)-row["relative"])])
        rows.append(dict(**row, zero_MPa=at(0., u)["modulus_MPa"], ratio=row["slope_mC_m2"]/(1.e3*r[1])))
    verify = lambda a, b: equilibrated(r, 512, a, b)["order"]
    sign = all(verify(g*i, u*j)*i*j > 0. for i in (1, -1) for j in (1, -1))
    sign = sign and verify(g, 0.) == verify(0., u) == 0.
    check(max(errors) < 1.e-5 and equilibrated(r, need, g, u)["order"] >= .90 >
          equilibrated(r, need-2, g, u)["order"], "biased susceptibility or rounding error")
    phases = np.arange(512)*2.*pi/512
    stresses = [equilibrated(r, 512, g, u*np.cos(x))["stress"] for x in phases]
    amplitudes = 2.*abs(np.fft.rfft(stresses))/len(phases)
    return dict(lock=lock, sign=sign, needed=need, critical_sites=limit, per_site=per, rows=rows,
                first_Pa=amplitudes[1], second_Pa=amplitudes[2], finite_error=max(errors))


def domain():
    curves = [selection(l) for l in (0., .5, 1., 2., 5.)]
    a = curves[0]
    score = dict(sign=all(r["sign"] for r in curves), size=250 <= a["needed"] <= 1000,
                 locked=curves[3]["needed"] > 800, stability=a["critical_sites"] < a["needed"],
                 gain=max(row["ratio"] for row in a["rows"]) > 1.1,
                 even=a["first_Pa"] < 1.e-6 and a["second_Pa"] > 1.)
    return dict(score=score, curves=curves)


def study():
    return ev["report"]("pair", ["PAIR_FORECAST.md", "coupled.json", "inventory.json", "poling.json",
                                 "reciprocal.json", "cancellation.json", "support.json"],
                        Q88=response(), Q89=domain())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "pair.json"))
