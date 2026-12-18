"""Private replay, independent isentropic derivative check, and inventory accounting."""
from fractions import Fraction
import json
from math import expm1, log, sqrt
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import blends
import density_score
import forecast as f
from inputs import check, verified
import score


def entropy(x, t, v):
    """Entropy up to constants at fixed composition. No sound speed or Cv expression used."""
    _, da, _, b, rigid, _ = f.parameters(x, t)
    r = sqrt(2)
    total = rigid*log(t) + f.R*log(v-b) + da*log((v+(1+r)*b)/(v+(1-r)*b))/(2*r*b)
    for i, y in x.items():
        for mode in f.DATA[i][-1]:
            u = 1.4387768775039338*mode/t
            total += f.R*y*(u/expm1(u) - log(-expm1(-u)))
    return total


def numerical(x, t, v, rho):
    """Perturb volume. Find T at fixed entropy and take a pressure difference."""
    initial = entropy(x, t, v)
    eps = 1e-5

    def p(u):
        lo, hi = t*.999, t*1.001
        for _ in range(45):
            mid = (lo+hi)/2
            if entropy(x, mid, u) > initial:
                hi = mid
            else:
                lo = mid
        check(abs(entropy(x, hi, u)-initial) < 1e-9, "Entropy residual")
        return f.pressure(hi, u, f.parameters(x, hi))

    return sqrt((p(v*(1-eps))-p(v*(1+eps)))/(2*eps*rho))


def accounting(runs, designs):
    reports = runs["reports"]
    check(set(reports) == set(designs) | {"speed_pool", "density_pool"}, "Missing route")
    worst = 0.
    for key, data in reports.items():
        expected = designs["center" if key.endswith("_pool") else key]["grams_per_mol"]
        report = data["result"]
        check(report["authority"] == "unadmitted" and report["entry_basis"]["amount_unit"] == "g",
              "Wrong basis")
        mass = {i: Fraction(0) for i in expected}
        for slot in report["slots"]:
            gas = slot["name"].split("_")[1]
            mass[gas] += Fraction(slot["commanded_amount"]["value"])
        check(sum(mass.values()) == Fraction(report["bases"]["feed"]["total"]), "Wrong inventory sum")
        worst = max(worst, *(abs(float(g)-expected[i]) for i, g in mass.items()))
    check(worst <= 1.01e-9, "Rounding error too large")
    return worst


def run():
    result = score.run()
    rho_result = density_score.run()
    _, conditions, saved = score.load()
    errors = []
    for key, states in conditions.items():
        for (mix, t, _), model in zip(states, saved["predictions"][key], strict=True):
            speed = numerical(dict(mix), t, model["v"], model["rho"])
            errors.append(abs(speed/model["pr"]-1))
    check(len(errors) == 576 and max(errors) < 1e-6, "Speed verification failed")
    saved_design = json.loads(verified(Path("blends.json"),
        "66b3f0948800de03e54f01e7d90872d559e330e8c9b07f36fda7041e73b0764b"))
    current = blends.recipes()
    check(dict(**current, estimate=blends.predictions(current)) == saved_design, "Design mismatch")
    mass_error = accounting(json.loads(Path("routes.json").read_bytes()), current["recipes"])
    return dict(speed=result, density=rho_result, states=len(errors), max_relative_discrepancy=max(errors),
                max_mass_error_g=mass_error, routes=7, admitted=False, grants=[], colour="Estimated")


if __name__ == "__main__":
    print(json.dumps(run(), sort_keys=True, allow_nan=False, indent=2))
