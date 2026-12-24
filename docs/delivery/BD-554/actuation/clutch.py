"""Q25. Maxwell traction through a gap with uniform, striped or screened surface sources."""
from math import exp, expm1, isfinite, pi, tanh

import numpy as np
from scipy.linalg import solve_banded

EPS = 8.8541878128e-12
T, ER, FRICTION = 5., 10., .3
LOAD = 176.58


def transfer(k, gap, depth=0., thickness=T, er=ER):
    """Multiplier on sigma/epsilon0 to get the normal field at the opposing shorted plate.

    All geometric lengths are in µm. k in inverse µm. A fixed charge plane at depth d
    includes the attenuation sinh(k(t-d))/sinh(kt). Use decaying exponentials only.
    """
    if not (all(isfinite(x) for x in (gap, depth, thickness, k, er)) and k >= 0
            and 0 <= depth <= thickness and gap > 0 and thickness > 0 and er >= 1):
        raise ValueError("unsupported charge sheet or gap")
    if k == 0:
        return (thickness-depth)/(thickness+er*gap)
    source = exp(-k*depth)*expm1(-2*k*(thickness-depth))/expm1(-2*k*thickness)
    return source*2*exp(-k*gap)/(1+exp(-2*k*gap)-er*expm1(-2*k*gap)/tanh(k*thickness))


def finite(k, gap, depth=0., count=400):
    """Independent piecewise constant dielectric, finite volumes across film and gap."""
    node = round(count*(T-depth)/T)
    if not 1 <= node <= count or abs(T*(1-node/count)-depth) > 1.e-8:
        raise ValueError("need a grid-aligned sheet")
    h = np.repeat([T/count, gap/count], count)
    eps = np.repeat([ER, 1.], count)
    band = np.zeros((3, 2*count-1))
    face = eps/h
    band[0, 1:] = band[2, :-1] = -face[1:-1]
    diag = face+.5*eps*h*k*k
    band[1] = diag[1:]+diag[:-1]
    rhs = np.zeros(2*count-1)
    rhs[node-1] = 1.
    return float(solve_banded((1, 1), band, rhs)[-1]/h[-1])


def sheet(pitch, gap=.25, depth=0., source_mC_m2=1., terms=128):
    if not (1 <= terms <= 2048 and 0 < source_mC_m2 <= 10. and (pitch is None or .1 <= pitch <= 1000.)):
        raise ValueError("unsupported stripe spectrum or source magnitude")
    if pitch is None:
        factor = transfer(0., gap, depth)**2
        missing = 0.
    else:
        factor = sum((8./(pi*n)**2)*transfer(2*pi*n/pitch, gap, depth)**2 for n in range(1, 2*terms, 2))
        # Transfer <= 2 exp(-k g). Missing odd square-wave harmonics have total weight <= 1.
        missing = 4.*exp(-4.*pi*(2*terms+1)*gap/pitch)
    pressure = (source_mC_m2*.001)**2/(2*EPS)
    shear = pressure*factor*FRICTION
    return dict(pitch_um=pitch, gap_um=gap, depth_um=depth, residual_mC_m2=source_mC_m2, terms=terms,
                factor=factor, missing_shear_Pa=missing*pressure*FRICTION,
                pressure_kPa=pressure*factor/1000., shear_kPa=shear/1000.,
                min_area_cm2=LOAD/shear*1.e4 if shear else None)


def study():
    uniform, narrow, wide, tighter, buried = cases = [
        sheet(None), sheet(2.), sheet(20.), sheet(20., .125), sheet(None, depth=2.5)]
    tests = [sheet(p, gap, d) for p in (None, 2., 20., 50.) for gap in (.125, .25, .5, 1.)
             for d in (0., 2.5)]
    fields = []
    for pitch in (None, 2., 20.):
        for depth in (0., 2.5):
            k = 0 if pitch is None else 2*pi/pitch
            exact = transfer(k, .25, depth)
            coarse, fine = [finite(k, .25, depth, count) for count in (200, 800)]
            if abs(fine/exact-1.) > .001:
                raise ValueError("finite-volume surface field check failed")
            fields.append(dict(pitch_um=pitch, depth_um=depth, multiplier=exact,
                               coarse=coarse, fine=fine, relative_error=fine/exact-1.))
    def below(r):
        return r["shear_kPa"]+r["missing_shear_Pa"]/1000 < 5.
    score = dict(uniform=uniform["shear_kPa"] > 5., narrow=below(narrow), wide=below(wide),
                 smaller=tighter["shear_kPa"] > 5., depth=abs(buried["factor"]/uniform["factor"]-.25) < 1.e-10)
    return dict(score=score, cases=cases, sensitivities=tests, fields=fields,
                refinement=[sheet(p, terms=256) for p in (2., 20.)])
