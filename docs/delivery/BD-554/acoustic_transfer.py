"""Temperature sensitivity of liquid sound speed using a dimensionless mixture correction."""
import argparse
import json
from math import fsum
from pathlib import Path
import runpy

base = runpy.run_path(str(Path(__file__).with_name("liquid_response.py")))
LiquidResponse = base["LiquidResponse"]
check, positive = base["check"], base["positive"]


def volume_speed(state, x):
    """Reference scale based on ideal volume fractions, not an acoustic identity."""
    shares = {i: x[i]*state.q[i]["rho"] for i in state.ids}
    return positive(fsum(shares[i]*state.pure[i]["c"] for i in state.ids)/fsum(shares.values()),
                    "volume-weighted speed")


def transfer(reference, x, temperature_K, components, rule="kohler"):
    """Hold molar volume and refraction departures fixed. Transfer the speed ratio."""
    check("c" in reference.fields, "measure density and speed together")
    check(rule in ("kohler", "muggianu"), "supply measured pair curves")
    state = reference.at_temperature(temperature_K, components)
    check(state.temperature != reference.temperature or state.pure == reference.pure,
          "conflicting pure controls at the same temperature")
    report = reference.report(x, rule)
    original = report["estimates"]
    before = volume_speed(reference, x)
    after = volume_speed(state, x)
    factor = positive(original["c"]/before, "speed ratio")
    if state.temperature != reference.temperature:
        mass = fsum(x[i]*reference.mass[i] for i in reference.ids)
        # Reconstruct V and R from the original prediction. No extrapolation of
        # the compression term is needed to carry those two departures forward.
        fields = reference.fields - {"c"}
        q = base["response"](mass, {k: original[k] for k in fields}, fields)
        for k in q:
            q[k] += fsum(x[i]*(state.q[i][k]-reference.q[i][k]) for i in reference.ids)
        y = base["invert"](mass, q)
        y["c"] = positive(after*factor, "speed")
        y["impedance_Rayl"] = positive(y["rho"]*y["c"], "impedance")
        y["delay_10mm_us"] = positive(10000/y["c"], "delay")
        report.update(estimates=y, temperature_K=state.temperature)
    return dict(report, transfer="volume_weighted_speed_ratio", speed_ratio=factor,
                reference_volume_speed_m_s=before, target_volume_speed_m_s=after)


def predict(x, target, rule="kohler", **config):
    check(isinstance(target, dict) and set(target) == {"temperature_K", "components"},
          "supply temperature_K and pure components at the target state")
    return transfer(LiquidResponse(**config), x, rule=rule, **target)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    args = parser.parse_args()
    try:
        with args.input.open() as source:
            report = predict(**json.load(source, object_pairs_hook=base["unique"]))
        print(json.dumps(report, sort_keys=True, allow_nan=False))
    except (OSError, LookupError, TypeError, ArithmeticError, ValueError) as error:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", admitted=False, grants=[],
                              reason=str(error), needed="Supply compatible pure and pair measurements or measure the target.")))
        raise SystemExit(2) from None
