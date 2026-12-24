"""Passive ring in a flat incompressible film. Scale stresses by G and radii by electrode radius."""
from functools import lru_cache
from pathlib import Path
import runpy

import numpy as np
from scipy.integrate import solve_ivp
from scipy.linalg import solveh_banded
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
check = ev["model"]("match")["check"]
INPUTS = ["ANNULUS_FORECAST.md", "debit.json"]
EPS = 8.8542e-12
RATIO = 8./25.
TANGENT = 1.+2./1.1**3

# Numerical challenges motivated by Adeli et al., doi:10.1021/acsami.2c23026,
# Tables 2–4 and the text on exo-ME50'. These are exposed comparison inputs.
# Key, 10% nominal slope kPa, quoted spread, dielectric ratio, initial thickness µm,
# terminal volts, assumed radius expansion, stated corrected field for the Table 3 audit.
SETTINGS = (("mix41", 55., 8., 2.94, 66.6, 1200., .100, 21.8),
            ("exo62", 30., 3., 3.24, 67.8, 1200., .070, 20.3),
            ("exo62p", 19., 5., 3.02, 66., 1000., .121, 20.9),
            ("exo50", 27., 11., 3.09, 63., 1300., .070, 23.7),
            ("exo50p", 11., 1., 3.02, 113.4, 1800., .044, 17.3),
            ("modified50p", 127., 18., 5.5, 32., 800., .054, None))
REF = SETTINGS[2]
PRESSURE = EPS*REF[3]*(1.e6*REF[5]/REF[4])**2
UNIT = .010*2.65626e-9/(3.*EPS*667**2)
KL = 829.23123
KH = 1.e5


def stresses(h, k):
    """Nominal radial and circumferential stresses, then rr, rt and tt tangents."""
    inv = 1./(k*h)**2
    return h-inv/h, k-inv/k, 1.+3.*inv/h**2, 2.*inv/(k*h), 1.+3.*inv/k**2


def rhs(t, flat):
    """State k=r/R, h=dr/dR vs t=log R and variation with respect to both initial values."""
    k, h, a, b, c, d = flat.reshape(6, -1)
    f = k-h
    # dh/dt = (k-h) (1+3/(h^3 k^3)) / (1+3/(h^4 k^2)).
    y, z = 3./(h*k)**3, 3./(h**4*k*k)
    factor = (1.+y)/(1.+z)
    fk = factor+f*(2.*factor*z-3.*y)/(k*(1.+z))
    fh = -factor+f*(4.*factor*z-3.*y)/(h*(1.+z))
    return np.array([-f, f*factor, c-a, d-b, fk*a+fh*c, fk*b+fh*d]).ravel()


def advance(alpha, h, ratio, fine=False, dense=False):
    init = np.zeros((6, len(alpha)))
    init[0], init[1], init[2], init[5] = alpha, h, 1., 1.
    end = -np.log(ratio)
    sol = solve_ivp(rhs, (0., end), init.ravel(), method="DOP853", dense_output=dense,
                    rtol=2.e-12 if fine else 2.e-10, atol=2.e-14 if fine else 2.e-12)
    check(sol.success and np.min(sol.y[:2*len(alpha)]) > 0., "collapsed annulus")
    return sol.y[:, -1].reshape(6, -1), sol.sol


def shoot(alpha, ratio=RATIO, fine=False):
    alpha = np.atleast_1d(np.asarray(alpha, float))
    check(alpha.ndim == 1 and np.min(alpha) >= 1. and np.max(alpha) <= 1.26 and
          0. <= ratio <= .75, "outside the flat ring study")
    if not ratio:
        return np.zeros_like(alpha), np.zeros_like(alpha), np.full_like(alpha, np.nan)
    lo, hi = np.zeros_like(alpha), np.ones_like(alpha)
    h = np.maximum(.15, 1.-(alpha-1.)*(1.+ratio**2)/(1.-ratio**2))
    for _ in range(30):
        result, _ = advance(alpha, h, ratio, fine)
        error, a, b = result[0]-1., result[2], result[3]
        check(min(b) > 0., "nonunique shooting response")
        done = abs(error) < (2.e-13 if fine else 2.e-11)
        if np.all(done):
            break
        lo, hi = np.where(error < 0., h, lo), np.where(error >= 0., h, hi)
        step = h-error/b
        h = np.where(done, h, np.where((step > lo) & (step < hi), step, .5*(lo+hi)))
    else:
        raise ValueError("ring boundary did not converge")
    pressure, _, rr, rt, _ = stresses(h, alpha)
    return pressure, rt-rr*a/b, h


def curve(alpha, ratio=RATIO, fine=False):
    """Squared dim'less voltage, charge and slopes. Charge per initial electrode area."""
    p, dp, h = shoot(alpha, ratio, fine)
    alpha = np.atleast_1d(np.asarray(alpha, float))
    f = alpha-alpha**-5-p
    df = 1.+5.*alpha**-6-dp
    return dict(h=h, radial=p, derivative=dp, s=f/alpha**3, v_slope=(df-3.*f/alpha)/alpha**3,
                q2=f*alpha**5, q_slope=(df+5.*f/alpha)*alpha**5)


def finite_elements(alpha, n, ratio=RATIO):
    """Independent discrete energy minimization with radial linear elements and two-point Gauss rule."""
    check(1. < alpha < 1./ratio and 8 <= n <= 2048, "invalid ring mesh")
    R = np.linspace(1., 1./ratio, n+1)
    d = R[1]-R[0]
    w = np.array([.5-.5/np.sqrt(3.), .5+.5/np.sqrt(3.)])[:, None]
    radius = R[:-1]+d*w
    interpolation = [(1.-w)/radius, w/radius]
    derivative = [-1./d, 1./d]
    # Linearized elasticity: r-R = A R + B/R.
    r = R+(alpha-1.)*(1./R-ratio**2*R)/(1.-ratio**2)
    def integral(f):
        return .5*d*(radius*f).sum(axis=0)
    for it in range(25):
        h = np.diff(r)/d
        k = ((1.-w)*r[:-1]+w*r[1:])/radius
        check(min(h) > 0., "inverted radial element")
        ph, pk, rr, rt, tt = stresses(h, k)
        f = [integral(a*ph+b*pk) for a, b in zip(derivative, interpolation, strict=True)]
        residual = f[0][1:]+f[1][:-1]
        if max(abs(residual)) < 5.e-10:
            energy = .5*sum(integral((h-1.)**2+(k-1.)**2+((h*k)**-1-1.)**2+
                                      2.*(h+k+(h*k)**-1-3.)))
            return dict(n=n, steps=it, energy=energy, pull=f[0][0], residual=max(abs(residual)))
        def hessian(i, j):
            a, b = derivative[i], derivative[j]
            u, v = interpolation[i], interpolation[j]
            return integral(a*b*rr+(a*v+b*u)*rt+u*v*tt)
        band = np.zeros((2, n-1))
        band[0] = hessian(0, 0)[1:]+hessian(1, 1)[:-1]
        band[1, :-1] = hessian(0, 1)[1:-1]
        r[1:-1] -= solveh_banded(band, residual, lower=True)
    raise ValueError("no annulus equilibrium in mesh budget")


def calibration(case):
    code, y, spread, eps, d, voltage, strain, printed = case
    a = 1.+strain
    s = EPS*eps*(1.e6*voltage/d)**2*.001
    values = curve(a, fine=True)
    pull = -values["radial"][0]
    active = a-a**-5
    free, frame = [s*a**3/u for u in (active, active+pull)]
    # Linearization of the ring only, holding the inner nonlinear disk at the same radius.
    linear = 2.*(1.+3.*RATIO**2)/(1.-RATIO**2)*strain
    slope = frame*TANGENT
    check(pull > 0. and abs(frame*values["s"][0]-s) < 1.e-9, "force disagreement")
    return dict(code=code, reported_slope_kPa=y, spread=spread, stretch=a, pressure_kPa=s,
                corrected_MVm=voltage*a*a/d, field_ratio=voltage*a*a/(d*printed) if printed else None,
                active=active, pull=pull, linear=linear, inner_radial=values["h"][0],
                slope_voltage=values["v_slope"][0], free_G_kPa=free, ring_G_kPa=frame, free_E_kPa=3.*free,
                free_slope=free*TANGENT, ring_slope=slope, linear_slope=TANGENT*s*a**3/(active+linear),
                ratio=slope/y, free_ratio=free*TANGENT/y, within=abs(slope-y) <= spread)


def energy(lam, b):
    """Incompressible uniaxial energy. Thickness stretch lam<1 also describes biaxial actuation."""
    check(np.min(lam) > 0. and 0. <= b <= 1000., "strain or invariant coefficient out of range")
    # I2-I1 = (1-lam)^3(1+lam)/lam^2. Vanishes after clipping for all axial tension.
    g = np.maximum((1.-lam)**3*(1.+lam)/lam**2, 0.)
    dg = 2.*(1.-lam)*(1.-lam**-3)
    ddg = -2.+6./lam**4-4./lam**3
    y = .5*(lam-1.)**2*(lam+2.)/lam+b*g*g
    slope = lam-lam**-2+2.*b*g*dg
    tangent = 1.+2./lam**3+np.where(lam < 1., 2.*b*(dg*dg+g*ddg), 0.)
    return y, slope, tangent


def load_point(layers, count, G, b, load, pressure=PRESSURE, pitch=66.e-6, volume=UNIT):
    """Static displacement of the independent support under the campaign's compressive law."""
    height = layers*pitch
    area = count*volume/height
    check(min(G, height, area, load, pressure) > 0., "positive material and geometry required")
    def residual(x):
        r = x*load
        move = .0001+x+.00025*(r/5.)**(2./3.)
        lam = 1.-move/height
        if lam <= 0.:
            return -r
        return area*(pressure*lam+G*energy(lam, b)[1])-r
    if residual(0.) <= 0.:
        return 0.
    y = brentq(residual, 0., height, xtol=1.e-15)
    check(abs(residual(y)) < 1.e-7, "handle equilibrium")
    return y
