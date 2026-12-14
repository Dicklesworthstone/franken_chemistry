"""Transient at a buried sensor for two sensible semi-infinite bodies in contact."""
import argparse
import json
from math import isfinite, pi, sqrt
from pathlib import Path
import runpy

import numpy as np
from scipy.optimize import least_squares
from scipy.special import erfc, erfcx

m = runpy.run_path(str(Path(__file__).with_name("melt_window.py")))
check = m["require"]


def positive_scalar(value):
    return (isinstance(value, (int, float, np.integer, np.floating)) and not isinstance(value, bool)
            and isfinite(value) and value > 0)


def positive_series(values):
    if isinstance(values, np.ndarray):
        check(values.dtype.kind in "iuf", "expected real numeric samples")
    else:
        check(isinstance(values, (list, tuple)) and all(positive_scalar(x) for x in values),
              "expected positive numeric samples")
    data = np.asarray(values, dtype=float)
    check(data.ndim == 1 and 0 < data.size <= 100000 and np.isfinite(data).all()
          and data.min() > 0, "expected a finite positive series")
    return data


def response(times_s, probe_effusivity, target_effusivity, resistance, beta):
    """Probe drop / initial temperature difference, flux and integral per kelvin.

    beta = sensor depth / (2 sqrt(probe diffusivity)), in sqrt(s). Positive
    flux runs from probe into target. Zero resistance recovers ideal contact.
    """
    t = positive_series(times_s)
    check((np.diff(t) > 0).all(), "expected increasing positive times")
    ep, et = probe_effusivity, target_effusivity
    check(all(type(x) in (int, float) and isfinite(x) for x in (ep, et, resistance, beta))
          and min(ep, et) > 0 and min(resistance, beta) >= 0, "check effusivities, resistance and depth")
    e = 1/(1/ep+1/et)
    check(isfinite(e) and e > 0, "unresolved combined effusivity")
    root = np.sqrt(t)
    # Beyond this depth erfc is already below the smallest binary64 value.
    z = np.minimum(beta, 28*root)/root
    delta = erfc(z)
    flux = e/(sqrt(pi)*root)
    energy = 2*e*root/sqrt(pi)
    if resistance:
        # Heat transfer at the interface has Laplace transform
        # 1/(R sqrt(s) (sqrt(s)+1/(R e))). Propagation to depth multiplies
        # the temperature transform by exp(-2 beta sqrt(s)).
        scale = resistance*e
        check(isfinite(scale), "unresolved interface scale")
        # At x > 1e8 the relative flux correction is below 1/(2*x²).
        # Keep the perfect-contact flux there to avoid overflow in x.
        x = np.full_like(root, np.inf)
        regular = scale >= root*1e-8
        np.divide(root, scale, out=x, where=regular)
        delta = delta-np.exp(-z*z)*erfcx(z+x)
        flux[regular] = erfcx(x[regular])/resistance
        # The temperature and energy corrections are O(1/x), not O(1/x²).
        # Retain them even when the perfect-contact flux is sufficient.
        large = ~regular
        delta[large] -= np.exp(-z[large]**2)*scale/(sqrt(pi)*root[large])
        small = x < .001
        energy[~small] -= scale*e*(1-erfcx(x[~small]))
        # As x -> 0 both surface terms vanish like sqrt(t). Expand their
        # difference to recover the finite initial flux and its integral.
        u = x[small]
        energy[small] = t[small]/resistance*(1 - 4*u/(3*sqrt(pi)) + u*u/2 - 8*u**3/(15*sqrt(pi)))
        # At weak contact the two erfc terms also nearly cancel. Integrate
        # -erfcx' on [z,z+x] by Simpson's rule instead of subtracting them.
        if u.size:
            v = z[small]

            def slope(w):
                return 2*(1/sqrt(pi)-w*erfcx(w))

            delta[small] = np.exp(-v*v)*u*(slope(v)+4*slope(v+u/2)+slope(v+u))/6
    fraction = delta*(e/ep)
    check(np.isfinite([fraction, flux, energy]).all() and (fraction >= -1e-13).all()
          and (fraction <= 1).all() and min(flux) >= 0 and min(energy) >= 0, "unresolved contact scale")
    return np.maximum(fraction, 0), flux, energy


def fit(times_s, probe_effusivity, calibration):
    """One shared beta and one shared resistance on explicitly identified traces."""
    check(1 <= len(calibration) <= 128 and 3 <= len(times_s) <= 5000, "invalid calibration size")
    times_s = positive_series(times_s)
    traces = m["unique"]((r["source"], r) for r in calibration)
    for key, row in traces.items():
        check(isinstance(key, str) and key.strip() and key == key.strip()
              and all(positive_scalar(row[k]) for k in ("probe_K", "target_K", "target_effusivity")),
              "each trace needs a source, temperature contrast and aligned readings")
        # Cast before subtraction so an unsigned logger can represent cooling.
        hot, cold = float(row["probe_K"]), float(row["target_K"])
        observed = positive_series(row["observed_K"])
        check(hot != cold and observed.shape == times_s.shape, "expected contrast and aligned readings")
        traces[key] = dict(probe_K=hot, target_K=cold, target_effusivity=float(row["target_effusivity"]),
                           observed_K=observed)

    def residual(v):
        errors = []
        factors = {}
        for r in traces.values():
            et = r["target_effusivity"]
            if et not in factors:
                factors[et] = response(times_s, probe_effusivity, et, float(v[0]), float(v[1]))[0]
            errors.append(r["probe_K"]+(r["target_K"]-r["probe_K"])*factors[et]-r["observed_K"])
        return np.concatenate(errors)

    result = least_squares(residual, [.001, .4], bounds=([1e-7, 0.], [.1, 5.]), x_scale="jac",
                           max_nfev=200)
    check(result.success and np.linalg.matrix_rank(result.jac) == 2, "unresolved transfer fit")
    return dict(resistance=float(result.x[0]), beta=float(result.x[1]), sources=list(traces),
                rmse_K=float(np.sqrt(np.mean(result.fun**2))), at_bound=bool(result.active_mask.any()),
                jacobian_condition=float(np.linalg.cond(result.jac)))


def predict(times_s, probe_K, target_K, probe_effusivity, target_effusivity, resistance, beta):
    check(positive_scalar(probe_K) and positive_scalar(target_K),
          "expected finite positive initial temperatures")
    fraction, flux, energy = response(times_s, probe_effusivity, target_effusivity, resistance, beta)
    probe_K, target_K = float(probe_K), float(target_K)
    d = probe_K-target_K
    with np.errstate(over="raise", invalid="raise"):
        temperatures, rates, totals = probe_K-d*fraction, flux*d, energy*d
    check(temperatures.min() > 0 and np.isfinite([temperatures, rates, totals]).all(),
          "unresolved sensor temperature or heat")
    return dict(colour="Estimated", admitted=False, grants=[], times_s=list(map(float, times_s)),
                sensor_K=temperatures.tolist(), flux_W_m2=rates.tolist(), transferred_J_m2=totals.tolist())


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input", help="JSON with times, initial temperatures, effusivities, resistance and beta")
    try:
        print(json.dumps(predict(**m["read"](cli.parse_args().input)), allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check time, sensible properties, sensor depth and interface resistance.")))
        raise SystemExit(2) from err
