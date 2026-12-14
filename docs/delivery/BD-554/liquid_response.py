"""Single-state, one-phase liquid estimates from pure controls and binary response curves."""
import argparse
from bisect import bisect_right
from itertools import combinations
import json
from math import fsum, isfinite, sqrt
from pathlib import Path
import runpy

mix = runpy.run_path(str(Path(__file__).with_name("mixing.py")))
check = mix["check"]


def positive(value, name):
    check(type(value) in (int, float) and isfinite(value) and value > 0,
          f"{name} must be finite and positive")
    return value


def response(mass, sample, fields):
    """Molar volume, molar isentropic compression and molar refraction in SI."""
    check(set(sample) == fields, "need the same properties on all controls")
    v = positive(mass / positive(sample["rho"], "rho in kg/m³"), "molar volume")
    result = {"rho": v}
    if "c" in fields:
        speed = positive(sample["c"], "speed in m/s")
        result["c"] = positive(v / sample["rho"] / speed / speed, "molar compression")
    if "n" in fields:
        index = positive(sample["n"], "D-line index")
        check(index > 1, "expected a liquid index above 1")
        result["n"] = v * (1 - 3 / (index * index + 2))
    return result


def invert(mass, q):
    v = positive(q["rho"], "predicted molar volume")
    rho = positive(mass / v, "predicted density")
    out = {"rho": rho}
    if "c" in q:
        beta = positive(q["c"] / v, "predicted compressibility")
        out["c"] = positive(sqrt(1 / rho / beta), "predicted sound speed")
    if "n" in q:
        alpha = q["n"] / v
        check(0 < alpha < 1, "predicted molar refraction outside the liquid domain")
        out["n"] = sqrt((1 + 2 * alpha) / (1 - alpha))
    return out


def interpolate(curve, fraction, interpolation, volumes=None):
    """Interpolate the departure itself or its coefficient after factoring out x(1-x)."""
    knots, values = curve
    if interpolation in ("reduced", "volume_reduced"):
        # Use a constant reduced coefficient beyond the outer controls. With one
        # measured interior point this is a zeroth-order Redlich–Kister curve.
        hi = min(max(bisect_right(knots, fraction), 1), len(knots)-2)
        lo = max(1, hi-1)
        if fraction >= knots[hi]:
            lo = hi
        t = 0. if hi == lo else (fraction-knots[lo])/(knots[hi]-knots[lo])
        # In volume coordinates interpolate (departure / V) / (phi_i phi_j).
        # phi_i = x_i V_i / V, so the scale gains V(knot)/V(x).
        # Use differences in x to avoid subtracting nearby volume fractions.
        def ratio(j):
            if interpolation == "reduced":
                return 1.
            check(volumes is not None, "need reference molar volumes for both components")
            a, b = volumes
            return (knots[j]*a+(1-knots[j])*b)/(fraction*a+(1-fraction)*b)
        t *= ratio(hi)
        def scale(j):
            return fraction*(1-fraction)/(knots[j]*(1-knots[j]))*ratio(j)
        return {k: (1-t)*scale(lo)*values[lo][k] + t*scale(hi)*values[hi][k] for k in values[lo]}
    hi = min(bisect_right(knots, fraction), len(knots) - 1)
    lo = hi - 1
    t = (fraction - knots[lo]) / (knots[hi] - knots[lo])
    return {k: (1-t)*values[lo][k] + t*values[hi][k] for k in values[lo]}


class LiquidResponse:
    """One temperature, nominal pressure and measurement protocol per instance.

    Keys are stable chemical identifiers. A binary sample's x refers to its first named
    component. Missing interactions are refused for active pairs, including trace pairs.
    """
    def __init__(self, temperature_K, pressure_kPa, components, pairs, frequency_MHz=None,
                 interpolation="linear"):
        check(interpolation in ("linear", "reduced", "volume_reduced"),
              "expected linear, reduced or volume_reduced interpolation")
        self.interpolation = interpolation
        self.temperature = positive(temperature_K, "temperature_K")
        self.reference_temperature = self.temperature
        self.pressure = positive(pressure_kPa, "pressure_kPa")
        self.frequency = None if frequency_MHz is None else positive(frequency_MHz, "frequency_MHz")
        check(isinstance(components, dict) and 1 <= len(components) <= 64, "expected 1 to 64 components")
        check(all(isinstance(i, str) and i.strip() for i in components), "invalid component identifier")
        self.ids = sorted(components)
        self.mass, self.pure, self.q = {}, {}, {}
        self.fields = set(components[self.ids[0]]) - {"kg_mol"}
        check("rho" in self.fields and self.fields <= {"rho", "c", "n"}, "expected rho and optional c, n")
        check(self.frequency is None or "c" in self.fields, "frequency requires sound measurements")
        for i in self.ids:
            sample = dict(components[i])
            mass = positive(sample.pop("kg_mol"), "kg_mol")
            self.mass[i], self.pure[i] = mass, sample
            self.q[i] = response(mass, sample, self.fields)
        self.reference_volumes = {i: self.q[i]["rho"] for i in self.ids}
        self.curves = {}
        check(isinstance(pairs, list), "expected a list of binary curves")
        for pair in pairs:
            check(set(pair) == {"ids", "samples"}, "binary curve requires ids and samples")
            names = pair["ids"]
            check(isinstance(names, (list, tuple)) and len(names) == 2, "expected two component ids")
            a, b = names
            check(a in components and b in components and a != b, "invalid binary identities")
            i, j = sorted(names)
            check((i, j) not in self.curves, "duplicate binary curve")
            zero = dict.fromkeys(self.fields, 0.)
            nodes = {0.: zero, 1.: zero}
            for point in pair["samples"]:
                sample = dict(point)
                x = positive(sample.pop("x"), "binary mole fraction")
                check(x < 1, "binary samples must be interior")
                x = x if a == i else 1-x
                check(x not in nodes, "duplicate binary fraction or indistinguishable from endpoint")
                mass = x*self.mass[i] + (1-x)*self.mass[j]
                q = response(mass, sample, self.fields)
                nodes[x] = {k: q[k] - (x*self.q[i][k] + (1-x)*self.q[j][k]) for k in self.fields}
            check(len(nodes) >= 3, "need interior binary observations")
            knots = sorted(nodes)
            self.curves[i, j] = knots, [nodes[x] for x in knots]

    def at_temperature(self, temperature_K, components):
        """Sensitivity case: update pure controls, hold absolute molar departures fixed."""
        check(self.temperature == self.reference_temperature, "transfer from the original state only")
        target = LiquidResponse(temperature_K, self.pressure, components, [], self.frequency, self.interpolation)
        check(target.fields == self.fields and target.mass == self.mass,
              "temperature transfer requires the same identities, masses and properties")
        target.curves = self.curves.copy()
        target.reference_volumes = self.reference_volumes.copy()
        target.reference_temperature = self.temperature
        return target

    def estimate(self, x, rule="kohler"):
        check(rule in ("kohler", "muggianu", "additive"), "unknown pair projection")
        check(isinstance(x, dict) and set(x) == set(self.ids), "specify every component mole fraction")
        check(all(type(v) in (int, float) and 0 <= v <= 1 for v in x.values()), "invalid mole fraction")
        mix["simplex"](list(x.values()))
        mass = fsum(x[i]*self.mass[i] for i in self.ids)
        q = {k: fsum(x[i]*self.q[i][k] for i in self.ids) for k in sorted(self.fields)}
        if rule != "additive":
            for i, j in combinations((i for i in self.ids if x[i] > 0), 2):
                check((i, j) in self.curves, f"measure binary response of {i} with {j} at this state")
                # Project to the i,j edge. Both rules reproduce a measured binary in the absence of others.
                total = x[i] + x[j]
                if rule == "kohler" or total >= 1:
                    fraction = x[i] / total
                    weight = total*total
                else:
                    rest = (1-total)/2
                    fraction = x[i] + rest
                    weight = (x[i]/fraction) * (x[j]/(x[j]+rest))
                volumes = self.reference_volumes[i], self.reference_volumes[j]
                delta = interpolate(self.curves[i, j], fraction, self.interpolation, volumes)
                for k in q:
                    q[k] += weight * delta[k]
        return invert(mass, q)

    def report(self, x, rule="kohler"):
        values = self.estimate(x, rule)
        if "c" in values:
            values["impedance_Rayl"] = positive(values["rho"]*values["c"], "impedance")
            values["delay_10mm_us"] = positive(10000/values["c"], "delay")
        return dict(colour="Estimated", admitted=False, grants=[], projection=rule,
                    interpolation=self.interpolation, reference_temperature_K=self.reference_temperature,
                    temperature_K=self.temperature, pressure_kPa=self.pressure,
                    frequency_MHz=self.frequency, mole_fractions=x, estimates=values)


def unique(pairs):
    result = dict(pairs)
    check(len(result) == len(pairs), "duplicate input key")
    return result


def predict(x, rule="kohler", target=None, **kwargs):
    model = LiquidResponse(**kwargs)
    if target is not None:
        model = model.at_temperature(**target)
    return model.report(x, rule)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    args = parser.parse_args()
    try:
        with args.input.open() as source:
            out = predict(**json.load(source, object_pairs_hook=unique))
        print(json.dumps(out, allow_nan=False, sort_keys=True))
    except (OSError, LookupError, TypeError, ArithmeticError, ValueError) as error:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", admitted=False, grants=[],
                              reason=str(error), needed="Supply pure and pair controls at one state or measure the target mixture.")))
        raise SystemExit(2) from None
