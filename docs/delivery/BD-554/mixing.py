"""Excess Gibbs energy, enthalpy and heat capacity of one liquid phase."""
from math import exp, fsum, isfinite, log
from pathlib import Path
import argparse
import json
import runpy

_common = runpy.run_path(str(Path(__file__).with_name("liquidus.py")))
dot = _common["dot"]
check = _common["check"]
R = 8.31446261815324


def simplex(x):
    check(len(x) > 0 and all(isfinite(v) and v >= 0 for v in x)
          and abs(fsum(x) - 1) <= 1e-10, "expected nonnegative mole fractions summing to one")


class Mixture:
    """Use original or Dortmund subgroup parameters, never a blend of the two conventions."""

    def __init__(self, counts, subgroups, interaction_K, model="original"):
        check(model in ("original", "dortmund") and 0 < len(counts) <= 64, "invalid model or component count")
        self.count = len(counts)
        self.modified = model == "dortmund"

        def term(value, index):
            if self.modified:
                check(isinstance(value, (list, tuple)) and len(value) == 3,
                      "Dortmund needs directed [A, B, C] triples")
                return value[index]
            check(type(value) in (float, int), "original UNIFAC needs scalar interaction temperatures")
            return value if index == 0 else 0.

        # Share the liquidus model's subgroup projection and directed missing-pair checks.
        def projection(index):
            params = {i: {j: term(v, index) for j, v in row.items()} for i, row in interaction_K.items()}
            return _common["Groups"](counts, subgroups, params)

        base = projection(0)
        self.r, self.q, self.areas = base.r, base.q, base.areas
        self.volume = [r**.75 for r in base.r] if self.modified else base.r
        self.columns = list(zip(*base.areas))
        b, c = projection(1).a, projection(2).a
        self.interactions = [list(zip(*col)) for col in zip(zip(*base.a), zip(*b), zip(*c))]

    def at(self, temperature):
        """Bind a temperature once when searching many possible coexisting compositions."""
        t = temperature
        check(isfinite(t) and t > 0, "expected a positive temperature in K")
        factors = []
        for column in self.interactions:
            psi = [exp(-a / t - b - c * t) for a, b, c in column]
            e = [a - c * t * t for a, _, c in column]
            de = [-2 * t * c for _, _, c in column]
            check(min(psi) > 0 and all(map(isfinite, psi)), "interaction factor out of range")
            factors.append((psi, e, de))

        def residual(area):
            # Surface-weighted log partition sums. Their derivatives w.r.t. 1/T
            # give the mean interaction energy and its temperature response.
            q = fsum(area)
            g = h = cp = 0.
            for weight, (psi, energy, slope) in zip(area, factors, strict=True):
                if not weight:
                    continue
                terms = [v * p for v, p in zip(area, psi)]
                den = fsum(terms)
                g -= weight * log(den / q)
                mean = dot(terms, energy) / den
                h += weight * mean
                cp += weight * fsum(v * (dc + ((e - mean) / t) ** 2)
                                    for v, dc, e in zip(terms, slope, energy)) / den
            return g, h, cp

        pure = list(zip(*(residual(area) for area in self.areas)))

        def properties(x):
            simplex(x)
            check(len(x) == self.count, "component count mismatch")
            r, q, v = (dot(x, values) for values in (self.r, self.q, self.volume))
            comb = fsum(y * (log(vi / v) - 5 * qi * log((ri / r) / (qi / q)))
                        for y, vi, ri, qi in zip(x, self.volume, self.r, self.q))
            mix = residual([dot(x, col) for col in self.columns])
            g, h, cp = (z - dot(x, ref) for z, ref in zip(mix, pure))
            result = (R * t * (comb + g), R * h, R * cp)
            check(all(map(isfinite, result)), "nonfinite excess property")
            return result

        return properties


def predict(x, temperature_K, activity):
    g, h, cp = Mixture(**activity).at(temperature_K)(x)
    return dict(colour="Estimated", admitted=False, grants=[], excess_G_J_mol=g,
                excess_H_J_mol=h, excess_Cp_J_mol_K=cp)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input")
    try:
        with open(parser.parse_args().input, encoding="utf8") as source:
            print(json.dumps(predict(**json.load(source)), allow_nan=False))
    except (ArithmeticError, ValueError, TypeError, KeyError, AttributeError, OSError) as err:
        print(json.dumps(dict(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE", reason=str(err), admitted=False,
                              repair="Check composition, temperature and directed interaction data. "
                                     "Measure excess heat for missing group pairs.")))
        raise SystemExit(2) from err
