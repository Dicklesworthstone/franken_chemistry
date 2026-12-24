"""Q157–160. Interfacial force, row cancellation, finite ends and sensitivity to independent phase errors."""
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import quad
from scipy.special import k0

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
scan = ev["model"]("surface_scan")
st, check = scan["st"], scan["check"]
load = st["load"]
NAMES = ("mmff", "alternate", "vdw", "mmff_total", "alternate_total")
ACTIVE = NAMES[-2:]
SAMPLES = 4096
INPUTS = [*scan["INPUTS"], "surface_scan.json"]


def kernel_check():
    residuals = []
    for k, radius in ((.31, 3.1), (.67, 4.2), (1.11, 2.8)):
        c = 2.*k0(k*radius)
        a, b = scan["power"](k, radius)
        for j, val in zip((1, 6, 12), (c, a, b), strict=True):
            # Integrate dimensionless real-space potential on the whole axis, with no reciprocal recurrence.
            def real(x):
                return (1.+x*x)**(-.5*j)
            direct, error = quad(real, 0., np.inf, weight="cos", wvar=k*radius, epsabs=1.e-11, limlst=120)
            residuals.append(max(abs(2.*direct-val*radius**(j-1)), error))
    check(max(residuals) < 1.e-9, "real-space integral differs")
    return max(residuals)


def coefficients(row):
    z = np.array(row["real"])+1.j*np.array(row["imag"])
    left, right = row["left"], row["right"]
    m = int(left[1:])
    check(list(z.shape) == row["shape"] and z.shape[1:] == (2, 3) and m <= len(z) <= 200
          and np.isfinite(z).all() and abs(row["other"]/row["repeat"]-int(right[1:])/m) < 1.e-9
          and row["minimum"] > 2., "missing frequencies or changed interval")
    wave = 2.*np.pi*np.arange(1, len(z)+1)/row["repeat"]
    amplitude = np.concatenate([z, z[:, :, :2]+z[:, :, 2:]], axis=2)
    error = abs(amplitude[:, 0]-amplitude[:, 1])
    traction = np.max(np.sum(wave[:, None]*error, axis=0))*1.e4
    curvature = np.max(np.sum(wave[:, None]**2*error, axis=0))*1.e20
    check(traction < 1.e-7 and curvature < 1.e10, "unresolved reciprocal sum")
    return amplitude[:, 1], wave, dict(traction=traction, curvature=curvature)


def geometric(n, size, ratio):
    """Exact arithmetic for the indices that cancel, normalized to the right surface area."""
    check(n > 0 and int(n) == n and size > 0 and 1 <= ratio <= size, "invalid phase count")
    j = np.arange(1, size+1)
    residue = j % ratio
    tail = n % ratio
    result = np.zeros(size, dtype=complex)
    result[residue == 0] = 1.
    if tail:
        z = np.exp((-2.j*np.pi/ratio)*residue[:, None]*np.arange(tail))
        result[residue != 0] = z[residue != 0].sum(axis=1)/n
    return result


def peaks(coef, wave, count=SAMPLES):
    # Real part of a one-sided exponential expansion. The constants cancel in all measures.
    check(count > 2*len(wave) and len(wave) == len(coef), "undersampled interface")
    series = np.column_stack((coef, -1.j*wave[:, None]*coef, -wave[:, None]**2*coef))
    values = np.fft.ifft(np.vstack([np.zeros((1, series.shape[1])), series]), n=count, axis=0, norm="forward").real
    energy, force, stiffness = np.hsplit(values, 3)
    return np.column_stack((1.e3*np.ptp(energy, axis=0), 1.e4*np.max(abs(force), axis=0),
                            1.e20*np.max(abs(stiffness), axis=0)))


def finite(coef, wave, n, ratio):
    shifted = coef*geometric(n, len(wave), ratio)[:, None]
    values = peaks(shifted, wave)
    coarse = peaks(shifted, wave, SAMPLES//2)
    check(np.all(abs(values-coarse) < 1.e-3*values+np.array([1.e-10, 1.e-8, 1.e7])), "unresolved surface maximum")
    results = {}
    for name, (variation, peak, k) in zip(NAMES, values, strict=True):
        results[name] = dict(variation=variation, peak=peak, stiffness=k)
    return dict(cells=n, **results, passes=all(results[k]["peak"] <= .01 and results[k]["stiffness"] <= 1.e13
                                               for k in ACTIVE))


def noise(coef, wave, n, ratio, sigma, seed=None):
    """Integrate squared traction over translation and independent Gaussian longitudinal shifts."""
    base = abs(geometric(n, len(wave), ratio))**2
    variance = (sigma*wave)**2
    expected = np.exp(-variance)*base+(-np.expm1(-variance))/n
    power = .5e8*abs(wave[:, None]*coef[:, -2:])**2
    rms = np.sqrt(expected@power)
    if seed is None:
        return rms
    rng = np.random.Generator(np.random.PCG64(seed))
    # One shared random displacement per right period, common to every contributing atom and frequency.
    check(n == ratio, "sample only the first cancellation period")
    ensemble = np.zeros(2)
    for _ in range(64):
        noise_A = rng.normal(0., sigma, size=(64, n))
        phi = noise_A[:, :, None]*wave-2.*np.pi*np.outer(np.arange(n), np.arange(1, len(wave)+1))/ratio
        factor = np.mean(np.exp(1.j*phi), axis=1)
        ensemble += np.sum(abs(factor)**2@power, axis=0)
    return np.sqrt(ensemble/4096.)


def random_cells(coef, wave, m):
    first = {str(j): noise(coef, wave, m, m, j).tolist() for j in (.01, .1, .5)}
    eight = noise(coef, wave, 8*m, m, .1)
    seed = 655373+m
    observed = noise(coef, wave, m, m, .1, seed)
    check(max(abs(observed/first["0.1"]-1.)) < .06, "phase Monte Carlo does not agree")
    return dict(rms=first, eight=eight.tolist(), seed=seed, sample=observed.tolist())


def analyze(doc):
    check(doc["schema"] == "quiet.surface-scan.v1" and doc["inputs"] == {s: ev["sha"](s) for s in scan["INPUTS"]}
          and doc["cutoffs"] == list(scan["CUTOFFS"]) and doc["unit"] == "J/m2", "unknown surface sum")
    strips = load("strips.json")["Q156"]
    check(all(strips["score"].values()), "failed steric control")
    systems = {row["code"]: row for row in strips["rows"]}
    angle = kernel_check()
    equal, matched, ends, random, errors = {}, {}, {}, {}, {}
    for row, (a, b) in zip(doc["rows"], scan["CONTACTS"], strict=True):
        check((row["left"], row["right"]) == (a, b)
              and abs(systems[a]["period"]-row["repeat"]) < 1.e-8 and abs(systems[b]["period"]-row["other"]) < 1.e-8,
              "different surface pair")
        coef, wave, err = coefficients(row)
        errors[a+"_"+b] = err
        name = a[0]
        if a == b:
            equal[name] = finite(coef, wave, 1, 1)
            continue
        m = int(a[1:])
        matched[name] = dict(period=finite(coef, wave, m, m), seven=finite(coef, wave, 7, m))
        lengths = dict(pitch=round(10.*strips["geometry"]["a"]/row["other"]), film=round(50000./row["other"]),
                       before=m-1, after=m+1, two=2*m+1, eight=8*m+1)
        ends[name] = {k: finite(coef, wave, n, m) for k, n in lengths.items()}
        random[name] = random_cells(coef, wave, m)
    def large(k):
        return min(equal[k][t]["peak"] for t in ACTIVE) > .01
    one = dict(a=large("A"), b=large("B"), stiffness=all(x[t]["stiffness"] > 1.e13 for x in equal.values() for t in ACTIVE),
               high=max(x[t]["peak"] for x in equal.values() for t in ACTIVE) > 1.,
               model=any(max(x[t]["peak"] for t in ACTIVE) >= 1.5*min(x[t]["peak"] for t in ACTIVE)
                         for x in equal.values()))
    all_seven = [x["seven"][t] for x in matched.values() for t in ACTIVE]
    two = dict(peak=all(x["period"][t]["peak"] < .001 for x in matched.values() for t in ACTIVE),
               stiffness=all(x["period"][t]["stiffness"] < 1.e13 for x in matched.values() for t in ACTIVE),
               seven=max(t["peak"] for t in all_seven) > .01 and max(t["stiffness"] for t in all_seven) > 1.e13,
               ratio=all(max(x["period"][t]["peak"] for t in ACTIVE) < .001*max(x["seven"][t]["peak"] for t in ACTIVE)
                         for x in matched.values()))
    three = dict(pitch=any(not x["pitch"]["passes"] for x in ends.values()),
                 film=all(x["film"]["passes"] for x in ends.values()),
                 one=all(not x["before"]["passes"] for x in ends.values()),
                 eight=all(abs(x["eight"][t]["peak"]*x["eight"]["cells"]/(x["after"][t]["peak"]*x["after"]["cells"])-1.)
                           <= .01 for x in ends.values() for t in ACTIVE))
    four = dict(noise=any(max(x["rms"]["0.1"]) > .01 for x in random.values()),
                tiny=any(max(x["rms"]["0.01"]) < .01 for x in random.values()),
                length=all(max(abs(np.divide(x["eight"], x["rms"]["0.1"])*np.sqrt(8.)-1.)) < .01 for x in random.values()),
                sublinear=all(max(np.divide(x["rms"]["0.5"], x["rms"]["0.1"])) < 5. for x in random.values()))
    return ev["report"]("surface", INPUTS, Q157=dict(score=one, kernel_error=angle, cutoffs=errors, equal=equal),
                        Q158=dict(score=two, matched=matched), Q159=dict(score=three, lengths=ends),
                        Q160=dict(score=four, noise=random))


def study():
    return analyze(load("surface_scan.json"))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "surface.json"))
