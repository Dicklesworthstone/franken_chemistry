"""Q26. Mean periodic uptake for a prescribed one-face step. No reaction or ion generation."""
from math import isfinite, pi, sqrt

import numpy as np
from scipy.linalg import eigh_tridiagonal
from scipy.optimize import brentq


def swing(fourier, modes=128):
    """Fo = D*dwell/L². Sum the deficit so the fast-mode tail remains in the unit step."""
    if not (1.e-5 <= fourier <= 1.e5 and 1 <= modes <= 2048):
        raise ValueError("unresolved diffusion regime or modal budget")
    x = (np.arange(modes)+.5)*pi
    weights = 2./x**2
    deficit = 1.-np.tanh(.5*x*x*fourier)
    remaining = (1.-weights.sum())*(1.-np.tanh(.5*((modes+.5)*pi)**2*fourier))
    if remaining > 1.e-10:
        raise ValueError("insufficient modes for inventory")
    return 1.-float(weights@deficit)


def finite(fourier, n=192):
    """Cell centers. Half a cell to the prescribed face, zero flux on the other."""
    if not (4 <= n <= 1024 and 0. < fourier <= 1.e5):
        raise ValueError("unsupported diffusion discretization")
    diag = np.full(n, 2.)
    diag[0], diag[-1] = 3., 1.
    rates, modes = eigh_tridiagonal(diag, -np.ones(n-1))
    decay = np.exp(-rates*n*n*fourier)
    # In orthonormal coordinates, one complete cycle is p -> D[1 + D(p-1)].
    uniform = modes.sum(axis=0)
    before = decay*uniform/(1.+decay)
    after = uniform+(before-uniform)*decay
    if min(rates) <= 0 or np.max(abs(after*decay-before)) > 1.e-10:
        raise ValueError("discrete periodic state mismatch")
    return float(uniform@(after-before)/n)


def uptake(record, factor=1., dwell=.05):
    length = record["length_um"]*1.e-6*factor
    d = record["D_m2_s"]
    if not (all(isfinite(x) and x > 0 for x in (length, d, dwell)) and factor in (.25, .5, 1., 2.)):
        raise ValueError("unsupported path, diffusivity or time")
    fo = d*dwell/length**2
    a = swing(fo)
    discrete = finite(fo)
    if abs(a-discrete) > .0001:
        raise ValueError("diffusion discretization changed the result")
    return dict(name=record["case"], path_factor=factor, length_um=length*1.e6, diffusivity=d, dwell_s=dwell,
                fourier=fo, fraction=a, cell_check=discrete, change_C=record["charge_C"]*a,
                mean_current_A=record["charge_C"]*a/dwell, full_current_A=record["charge_C"]/dwell,
                shift_if_proportional_mV=record["shift_mV_100kPa"])


def study(portfolio):
    refs = portfolio["ionic"]
    cases = [uptake(r) for r in refs]
    tests = [uptake(r, f) for r in refs for f in (.25, .5, 2.)]
    half = next(r for r in tests if r["name"] == "AGYM4-pairs" and r["path_factor"] == .5)
    fo = brentq(lambda x: swing(x)-.9, .001, 10.)
    length = sqrt(1.e-12*.05/fo)*1.e6
    a, b, c = (cases[i]["fraction"] for i in (0, 2, 3))
    score = dict(small=a < .30, pairing=b < .50, interphase=c > .99,
                 doubles=half["fraction"] > 2*b, short=length < .3)
    return dict(score=score, fourier_90=fo, max_path_um_90_D1e12=length, cases=cases, sensitivity=tests)
