"""Liquid response with a ternary departure constrained to vanish on all binary edges."""
import argparse
import json
from math import fsum, isfinite, prod
from pathlib import Path
import runpy

base = runpy.run_path(str(Path(__file__).with_name("liquid_response.py")))
LiquidResponse = base["LiquidResponse"]
check = base["check"]


def area(a, b, c):
    """Signed area ratio against the full composition triangle."""
    return (a[0]-c[0])*(b[1]-c[1]) - (a[1]-c[1])*(b[0]-c[0])


def positions(model, x):
    check(isinstance(x, dict) and set(x) == set(model.ids), "specify all three mole fractions")
    values = tuple(x[i] for i in model.ids)
    check(all(type(v) in (int, float) and 0 <= v <= 1 for v in values)
          and abs(fsum(values)-1) <= 1e-12, "expected three mole fractions summing to one")
    return values


def mass(model, x):
    return fsum(x[i]*model.mass[i] for i in model.ids)


class TernaryResponse:
    """Interpolate a constant or affine reduced residual with one or three controls.

    All controls must be measurements at the reference state. A separate target state
    may supply its own pure and binary measurements at a different temperature.
    """
    def __init__(self, reference, anchors, rule="kohler"):
        check(len(reference.ids) == 3, "ternary response requires three components")
        check(rule in ("kohler", "muggianu"), "expected a binary projection")
        check(len(reference.curves) == 3, "measure all three binary curves")
        check(reference.temperature == reference.reference_temperature,
              "supply binary measurements at the anchor temperature")
        check(isinstance(anchors, list) and len(anchors) in (1, 3),
              "supply one interior control or three non-collinear controls")
        self.reference = reference
        self.rule = rule
        self.nodes, self.deltas = [], []
        for anchor in anchors:
            check(isinstance(anchor, dict) and set(anchor) == {"x", "observed"},
                  "each control needs x and observed")
            x, obs = anchor["x"], anchor["observed"]
            coords = positions(reference, x)
            check(min(coords) >= 1e-4, "move ternary controls away from the binary edges")
            check(isinstance(obs, dict), "expected a measured response")
            measured = base["response"](mass(reference, x), obs, reference.fields)
            pair = base["response"](mass(reference, x), reference.estimate(x, rule), reference.fields)
            self.nodes.append(coords)
            self.deltas.append({k: measured[k]-pair[k] for k in measured})
        if len(self.nodes) == 3:
            check(abs(area(*self.nodes)) >= 1e-3,
                  "collect separated non-collinear ternary controls")

    def weights(self, x):
        coords = positions(self.reference, x)
        if len(self.nodes) == 1:
            affine = [1.]
        else:
            a, b, c = self.nodes
            det = area(a, b, c)
            affine = [area(coords, b, c)/det, area(a, coords, c)/det, area(a, b, coords)/det]
        return [w*prod(coords)/prod(node) for w, node in zip(affine, self.nodes, strict=True)]

    def report(self, x, target=None):
        model = self.reference if target is None else target
        ref = self.reference
        check(model.mass == ref.mass and model.fields == ref.fields and
              model.pressure == ref.pressure and model.frequency == ref.frequency and
              model.interpolation == ref.interpolation, "incompatible target identities, units or protocol")
        check(model.temperature == model.reference_temperature and len(model.curves) == 3,
              "supply all three binary curves at the target temperature")
        weights = self.weights(x)
        pair = model.estimate(x, self.rule)
        prediction = pair.copy()
        if any(weights):
            molar = mass(model, x)
            q = base["response"](molar, pair, model.fields)
            for k in q:
                q[k] += fsum(w*delta[k] for w, delta in zip(weights, self.deltas, strict=True))
            prediction = base["invert"](molar, q)
        check(all(isfinite(v) and v > 0 for v in prediction.values()), "invalid reconstructed property")
        if "c" in prediction:
            prediction["impedance_Rayl"] = base["positive"](prediction["rho"]*prediction["c"], "impedance")
            prediction["delay_10mm_us"] = base["positive"](10000/prediction["c"], "delay")
        return dict(colour="Estimated", admitted=False, grants=[], temperature_K=model.temperature,
                    anchor_temperature_K=ref.temperature, pressure_kPa=model.pressure,
                    frequency_MHz=model.frequency, mole_fractions=dict(x), projection=self.rule,
                    interpolation=model.interpolation, binary_only=pair, estimates=prediction,
                    residual_weights=weights, weight_l1=fsum(map(abs, weights)))


def predict(reference, anchors, x, target=None, rule="kohler"):
    model = TernaryResponse(LiquidResponse(**reference), anchors, rule)
    return model.report(x, None if target is None else LiquidResponse(**target))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    args = parser.parse_args()
    try:
        with args.input.open() as source:
            result = predict(**json.load(source, object_pairs_hook=base["unique"]))
        print(json.dumps(result, sort_keys=True, allow_nan=False))
    except (OSError, LookupError, TypeError, ArithmeticError, ValueError) as exc:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", admitted=False, grants=[],
                              reason=str(exc), needed="Measure compatible pure, binary and interior controls or the target itself.")))
        raise SystemExit(2) from None
