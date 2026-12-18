"""Exposed design diagnostic. Compare unequal local supply with and without the shared acid."""
from fractions import Fraction
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from contact import mask, predict, score


def analyze(recipe, card, selected):
    # Verify that the rounded recipe is the frozen one. Never source the mass from a measured table.
    report = recipe["contact"]
    assert not report["admitted"] and selected["ids"] == [2, 4, 5] and selected["common"] == 5
    assert recipe["separate"]["slots"] == report["slots"]
    assert recipe["separate"]["route"]["id"] != report["route"]["id"]
    slots = report["slots"]
    assert [s["name"] for s in slots] == ["A_methyl", "A_sebacic", "B_dimethyl", "B_sebacic"]
    masses = [Fraction(s["commanded_amount"]["value"]) for s in slots]
    assert sum(masses) == 100 and all(s["commanded_amount"]["unit"] == "g" for s in slots)
    theory = [row[k] for row in selected["films_per_mol"] for k in ("other_g", "common_g")]
    assert all(abs(100*w-g) <= .0005 for w, g in zip(predict.normalized(theory), masses, strict=True))
    molar = []
    for structure in recipe["structures"]:
        mass = structure["mass"]
        assert mass["colour"] == "Verified" and mass["unit"] == "g/mol"
        # Arithmetic midpoints are a design convention, not a probability law.
        molar.append((mass["admitted"]["lo"]+mass["admitted"]["hi"])/2)
    assert molar[1] == molar[3]
    a, c, b, d = map(float, masses)
    first, second = c/(a+c), d/(b+d)

    def evaluate(ternary, fraction_a):
        u, v = fraction_a, 1-fraction_a
        if ternary:
            moles = [u*(1-first)/molar[0], v*(1-second)/molar[2], (u*first+v*second)/molar[1]]
            ids = [2, 4, 5]
        else:
            moles = [u/molar[0], v/molar[2]]
            ids = [2, 4]
        return predict.fc.forecast(x=predict.normalized(moles), **predict.setup(card, ids))

    cases = {}
    for ternary, name, center in [(True, "contact", (a+c)/100), (False, "no_sebacic", a/(a+b))]:
        values = [evaluate(ternary, i/1000) for i in range(1, 1000)]
        case = cases[name] = dict(nominal_A_mass_fraction=center, nominal=evaluate(ternary, center),
                                  probes={str(i): values[i-1] for i in (510, 520, 540, 695, 745, 750, 755, 760)})
        for margin in (0, 3):
            passing = [i for i, row in enumerate(values, 1)
                       if max(row["ideal_K"], row["unifac_K"]) <= selected["test_C"]+273.15-margin]
            assert passing == list(range(min(passing), max(passing)+1))
            case[f"margin_{margin}K"] = dict(A_mass_fraction=[min(passing)/1000, max(passing)/1000],
                                            passing=len(passing), tested=len(values))
    return dict(colour="Estimated", grants=[], admitted=False, cases=cases)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required.")
    controls, minima, _, _ = score.locked()
    print(json.dumps(analyze(json.loads(Path("recipe.json").read_bytes()), controls[mask.ACID],
                             minima["ranking"][0]), sort_keys=True, allow_nan=False, indent=2))
