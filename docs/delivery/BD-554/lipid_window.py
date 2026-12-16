"""Post-reveal comparison only. Recheck liquid stability and a divided two-domain reference."""
from decimal import Decimal as D
from math import fsum, isfinite
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_trial as trial
import thermal
from thermal_equilibrium import outward
from thermal_estimates import check, report

NAMES = ["menthol", "thymol", "trimyristin", "tripalmitin", "tristearin"]


def reading(doc, group_number, position, width):
    group, = [g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == group_number]
    item = group["NumValues"][position-1]
    x = D(str(trial.conditions(group, item, 94.6)))
    check(trial.prop(group) == (trial.SLE, "DTA") and
          group["Property"][0]["CombinedUncertainty"]["nCombUncertLevOfConfid"] == 95,
          "different event or uncertainty level")
    t = D(str(trial.value(group, item)))
    u = D(item["PropertyValue"][0]["CombinedUncertainty"]["nCombExpandUncertValue"])
    check(u >= 0, "negative uncertainty")
    return dict(pair=[NAMES[i-1] for i in trial.ids(group)], pressure_Pa=94600,
                x_first=[outward(x-width, True), outward(x+width, False)] if width else float(x),
                temperature_K=[outward(t-u, True), outward(t+u, False)])


def contrast(doc, last_row, width):
    # Each of the two candidates for the warmer event must be undersaturated
    # in a different colder liquid. Deliberately supply no crystal IDs.
    rows = [reading(doc, g, i, width) for g, i in [(14, 8), (12, 9), (18, last_row)]]
    result = thermal.estimate(dict(operation="liquidus_transfer",
                                   inputs=dict(pressure_Pa=94600, observations=rows)))
    return result["ideal"]["conflicts"]


def window(cold, warm, bath_error):
    """Strictly between full melting limits for both domains, including bath error."""
    check(all(type(v) in (int, float) and isfinite(v) for v in (*cold, *warm, bath_error))
          and len(cold) == len(warm) == 2 and bath_error >= 0
          and 0 < cold[0] <= cold[1] and 0 < warm[0] <= warm[1], "invalid bands")
    left = D(cold[1])+D(bath_error)
    right = D(warm[0])-D(bath_error)
    check(left < right, "no separating bath",
          "Reduce bath gradients and uncertainty or measure narrower simultaneous melting bands.")
    band = [outward(left-D("273.15"), False), outward(right-D("273.15"), True)]
    setting = round(float((left+right)/2-D("273.15")), 6)
    check(band[0] < setting < band[1], "insufficient setpoint resolution",
          "Choose domains with more widely separated transitions.")
    nominal = D(setting)+D("273.15")
    return dict(open_band_C=band, setpoint_C=setting,
                remaining_margin_K=outward(min(nominal-left, right-nominal), True))


def divided():
    # Basis: one mole of lipid total, half per domain. Pairing the
    # domains recovers exactly the inventory of the original middle cell.
    a, b, _, fat, _ = trial.MASS
    masses = [[2*a, 0., fat/2], [0., 2*b, fat/2]]
    total = fsum(map(fsum, masses))
    return dict(domain_g_per_100g=[[round(100*m/total, 6) for m in cell] for cell in masses],
                component_order=["L-menthol", "thymol", "tripalmitin"])


def diagnostic():
    doc = trial.documents()[trial.LIPID]
    warm = reading(doc, 14, 8, D(0))
    cold = reading(doc, 18, 8, D(0))
    check(warm["x_first"] == cold["x_first"] == .8 and warm["pair"] == ["menthol", "tripalmitin"]
          and cold["pair"] == ["thymol", "tripalmitin"], "unmatched substitution")
    cases = {str(w): {str(row): contrast(doc, row, w) for row in (8, 7)}
             for w in (D(0), D(".01"), D(".04"))}
    limits = {str(e): window(cold["temperature_K"], warm["temperature_K"], e) for e in (0, 1)}
    return report(contrasts=cases, windows=limits, divided=divided(),
                  basis="Post-reveal. Simultaneous expanded bands as a scenario. The interval compares "
                        "last-solid limits only. No inference of optical clarity, rates or cycling.")


if __name__ == "__main__":
    sys.stdout.buffer.write(trial.encode(diagnostic()))
