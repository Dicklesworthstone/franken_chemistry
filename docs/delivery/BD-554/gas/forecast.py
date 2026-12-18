"""Gas acoustics from formula masses, molecular modes and pure critical constants.

Primary Peng–Robinson with equilibrium harmonic modes. Controls are an ideal gas
with the same modes and PR with frozen vibrations. Every study must individually
achieve mean absolute relative error <=1%, >=90% within 2% and improve on ideal.
The separate <=1 MPa test requires mean <=0.5% and >=90% within 1%. Report both
by study as well as combined for the low-pressure test. Count repeated points.
No dropped states, offsets, binary coefficients or post-reveal fitting.
"""
from math import exp, fsum, log1p, sqrt
import json
from pathlib import Path

R = 8.31446261815324
# Tc (K), pc (Pa), acentric factor, rigid Cv/R, fundamental wavenumbers (cm^-1).
# Repeat degeneracies explicitly. Critical inputs from CoolProp v7.1.0 fluid files.
DATA = {
    "N2": (126.192, 3395800, .0372, 2.5, (2330,)),
    "O2": (154.581, 5043000, .0222, 2.5, (1556,)),
    "He": (5.1953, 228326.06990902807, -.38353992538323034, 1.5, ()),
    "Ar": (150.687, 4863000, -.00219, 1.5, ()),
    "CO2": (304.1282, 7377300, .22394, 2.5, (667, 667, 1333, 2349)),
    "CH4": (190.564, 4599200, .01142, 3., (1306, 1306, 1306, 1534, 1534, 2917, 3019, 3019, 3019)),
}


def parameters(x, t):
    # Zero binary interactions, no volume shifts. Like FrankenSim fs-thermochem PR,
    # a_mix is the square of a mole-weighted sum of square roots here.
    b = s = ds = dds = rigid = vibrations = 0.
    for name, fraction in sorted(x.items()):
        tc, pc, w, cv, modes = DATA[name]
        k = .37464 + 1.54226*w - .26992*w*w
        q = sqrt(t/tc)
        amp = 1 + k*(1-q)
        if amp <= 0 or fraction < 0:
            raise ValueError("Outside the positive alpha or composition domain")
        weight = fraction * sqrt(.45724/pc) * R * tc
        s += weight * amp
        ds -= weight*k*q/(2*t)
        dds += weight*k*q/(4*t*t)
        b += fraction * .07780*R*tc/pc
        rigid += fraction * cv
        for mode in modes:
            u = 1.4387768775039338*mode/t
            z = exp(-u)
            vibrations += fraction * u*u*z/(1-z)**2
    return s*s, 2*s*ds, 2*(ds*ds+s*dds), b, R*rigid, R*vibrations


def pressure(t, v, params):
    a, _, _, b, *_ = params
    return R*t/(v-b) - a/(v*v+2*b*v-b*b)


def volume(t, target, params):
    # Use the outermost root. Stationary points of the cubic partition its monotone branches.
    a, _, _, b, *_ = params
    A, B = a*target/(R*t)**2, b*target/(R*t)
    c, d, e = B-1, A-3*B*B-2*B, -A*B+B*B+B**3

    def cubic(z):
        return ((z+c)*z+d)*z+e

    limits = [B, 2+max(abs(c), abs(d), abs(e))]
    if c*c > 3*d:
        limits += [v for v in ((-c+sqrt(c*c-3*d))/3, (-c-sqrt(c*c-3*d))/3) if v > B]
    limits.sort()
    brackets = [(u, v) for u, v in zip(limits, limits[1:]) if cubic(u) < 0 <= cubic(v)]
    lo, hi = brackets[-1]
    for _ in range(72):
        mid = (lo+hi)/2
        if cubic(mid) > 0:
            hi = mid
        else:
            lo = mid
    v = hi*R*t/target
    if v <= b or abs(pressure(t, v, params)/target-1) > 1e-9:
        raise ValueError("Unresolved state")
    return v


def state(x, t, mass, *, p=None, v=None):
    if abs(fsum(x.values())-1) > 1e-10 or (p is None) == (v is None):
        raise ValueError("Require normalized mole fractions and either pressure or molar volume")
    m = fsum(x[i]*mass[i] for i in x)
    params = parameters(x, t)
    if p is not None:
        v = volume(t, p, params)
    a, da, dda, b, rigid, vib = params
    den = v*v+2*b*v-b*b
    dpdt = R/(v-b)-da/den
    dpdv = -R*t/(v-b)**2+2*a*(v+b)/den**2
    delta = 2*sqrt(2)*b
    departure = t * dda * log1p(delta/(v+(1-sqrt(2))*b)) / delta
    if dpdv >= 0 or rigid+departure <= 0:
        raise ValueError("Unstable single phase")

    def sound(cv):
        return v * sqrt((t*dpdt**2/cv-dpdv)/m)

    return dict(pr=sound(rigid+vib+departure), ideal=sqrt((1+R/(rigid+vib))*R*t/m),
                frozen=sound(rigid+departure), rho=m/v, v=v, pressure=pressure(t, v, params))


def design(mass):
    """Match nitrogen at 300 K, 100 kPa by varying He and CO2. Seal equal rigid cells."""
    t, p = 300., 100000.
    target = state({"N2": 1.}, t, mass, p=p)
    he, gas = .38, .5

    def residual(a, b):
        trial = state({"He": a, "CO2": b, "Ar": 1-a-b}, t, mass, p=p)
        return (trial["rho"]/target["rho"]-1, trial["pr"]/target["pr"]-1)

    for _ in range(8):
        h = 1e-6
        u, v = residual(he, gas)
        a, b = residual(he+h, gas)
        c, d = residual(he, gas+h)
        a, b, c, d = (a-u)/h, (b-v)/h, (c-u)/h, (d-v)/h
        he -= (d*u-c*v)/(a*d-b*c)
        gas -= (a*v-b*u)/(a*d-b*c)
    if max(map(abs, residual(he, gas))) > 1e-9:
        raise ValueError("No acoustic twin")
    x = {"He": he, "CO2": gas, "Ar": 1-he-gas}
    mixed = state(x, t, mass, p=p)
    scan = []
    for temp in [270., 280., 290., 300., 310., 320., 330.]:
        ref = state({"N2": 1.}, temp, mass, v=target["v"])
        twin = state(x, temp, mass, v=mixed["v"])
        scan.append(dict(T=temp, reference=ref, twin=twin, shift_pct=100*(twin["pr"]/ref["pr"]-1)))
    return dict(x=x, mass_fractions={i: x[i]*mass[i]/(mixed["rho"]*mixed["v"]) for i in x},
                scan=scan, passes=scan[0]["shift_pct"] >= .5 and scan[-1]["shift_pct"] <= -.5)


def predict(cards, inputs):
    # Midpoints are a convention only. Do not confer formula verification on the gas estimates.
    mass = {k: (d["lo"]+d["hi"])/2000 for k, d in cards["masses"].items()}
    result = {k: [state(dict(x), t, mass, p=p) for x, t, p in rows] for k, rows in inputs.items()}
    return dict(colour="Estimated", admitted=False, grants=[], design=design(mass), predictions=result)


if __name__ == "__main__":
    print(json.dumps(predict(json.loads(Path("mass.json").read_bytes()),
                             json.loads(Path("conditions.json").read_bytes())), allow_nan=False, sort_keys=True))
