"""After the paper reveal, search two stocks and a pooled fill at equal mean carbon number."""
import sys
from fractions import Fraction
from itertools import product
from math import exp, fsum, log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chain
from trial import R, dump, liquidus, require

TARGETS = (30., 40., 50.)
TOL = 0.005


def clear(cards, x):
    return max(1/(1/card.tm_K-R*log(z)/card.fusion_J_mol)
               for card, z in zip(cards, x, strict=True) if z > 0)-273.15


def commands(a, b, fraction):
    # fraction is the MOLE share of A. The output order is pool, B, A.
    # On the matched search grid (only) the mole and mass shares coincide.
    return ((a*fraction, (1-a)*fraction, b*(1-fraction), (1-b)*(1-fraction)),
            (0, 0, b, 1-b), (a, 1-a, 0, 0))


def weighed(a, b, f):
    """Convert mass share f of A to molecules for the two actual stock compositions."""
    chain.estimates.check(all(type(v) in (float, int, Fraction) and 0 <= v <= 1 for v in (a, b, f)),
                          "invalid stock or mass fraction",
                          "Measure mole fractions of C8 in A and C12 in B, and the mass share of A.")
    # Nominal mg/mol for C_n H_2n O_2, using the same atom masses as thermal_estimates.
    # Work exactly when supplied rational stock fractions.
    ma = 14027*(14-6*a) + 31998
    mb = 14027*(18-6*b) + 31998
    return commands(a, b, (f*mb)/(f*mb+(1-f)*ma))


def prediction(cards, a, b, f):
    """For molar mixing or exactly matched stocks. Use weighed() for stock errors."""
    return [clear(cards, x) for x in commands(a, b, f)]


def screen(source):
    pure = chain.references(source)
    ca, cb = [chain.components((k, k+6), pure)[1] for k in (8, 12)]
    models = {name: ca[name]+cb[name] for name in ("neighbor", "affine")}
    # Restrict to the measured binary composition spans. No mixture values enter the objective.
    def objective(i, j):
        return max(abs(t-y) for cards in models.values()
                   for t, y in zip(prediction(cards, i/300, (200+i)/300, j/100), TARGETS, strict=True))

    options = [(objective(i, j), i, j) for i in range(30, 91) for j in range(1, 100)]
    error, ia, jf = min(options)
    a, b, f = ia/300, (200+ia)/300, jf/100
    xs = commands(a, b, f)
    carbons = (8, 14, 12, 18)
    avg = [fsum(n*z for n, z in zip(carbons, x, strict=True)) for x in xs]
    require(max(avg)-min(avg) < 1e-12, "different mean formulas")
    grams = [p.g_mol for p in models["neighbor"]]
    mass = [[m*z for m, z in zip(grams, x, strict=True)] for x in xs]
    require(max(map(fsum, mass))-min(map(fsum, mass)) < 1e-10, "different mean molar masses")
    tests = {}
    for name, cards in models.items():
        expected = prediction(cards, a, b, f)
        for x, value in zip(xs, expected, strict=True):
            nz = [i for i, z in enumerate(x) if z]
            checked = liquidus.forecast([x[i] for i in nz], [cards[i].tm_K for i in nz],
                                        [cards[i].fusion_J_mol for i in nz], [200, 500])
            require(abs(checked["ideal_K"]-273.15-value) < 1e-8 and not checked["admitted"], "root mismatch")
        stress = [[clear(cards, x) for x in weighed(a+da, b+db, f+df)]
                  for da, db, df in product((-TOL, TOL), repeat=3)]
        # A liquid at 35 C must be undersaturated with respect to every pure solid.
        # This test cannot exclude a mixed crystal or a second liquid phase.
        gamma = [exp(p.fusion_J_mol/R*(1/p.tm_K-1/308.15))/x for p, x in zip(cards, xs[0], strict=True)]
        tests[name] = {"nominal_C": expected, "equal_pool_C": prediction(cards, a, b, .5)[0],
                       "saturation_gamma_at_35C": gamma,
                       "corner_span_C": [[min(t), max(t)] for t in zip(*stress, strict=True)]}
    return {"colour": "Estimated", "admitted": False, "grants": [], "post_reveal": True,
            "ordered_by": ["pool", "B", "A"], "carbons": carbons, "mean_n": avg[0],
            "n_commands": len(options), "rank": [error, ia, jf], "x8_in_A": a, "x12_in_B": b,
            "A_in_pool": f, "mass_fractions": [[m/fsum(row) for m in row] for row in mass],
            "tests": tests, "equal_pool_best": min(row for row in options if row[2] == 50),
            "corner_basis": "independent stock mole fractions and A mass share"}


if __name__ == "__main__":
    dump(sys.argv[2], screen(Path(sys.argv[1])))
