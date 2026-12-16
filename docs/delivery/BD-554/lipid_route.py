"""Choose one dose for three indicator cells, across two liquid models. No mixture observations."""
from math import fsum
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_trial as trial


def scenarios(cards, dose):
    for lipid in (3, 4, 5):
        for carriers in ([(1, 2), (1,), (2,)] if lipid == 4 else [(1, 2), (1,)]):
            indices = (*carriers, lipid)
            components = [cards[i-1] for i in indices]
            for model in trial.MODELS:
                for factor in (.98, 1., 1.02):
                    moles = [factor*dose/len(carriers)]*len(carriers)+[1.]
                    fractions = [n/fsum(moles) for n in moles]
                    temp, branches = trial.predict(components, fractions, model)
                    yield dict(components=list(indices), model=model, relative_dose=factor,
                               last=indices[branches.index(max(branches))], K=temp,
                               margin_K=round(trial.margin(temp, lipid-2), 8))


def optimize(projection):
    cards = projection[trial.LIPID]["cards"]
    def worst(dose):
        return min(s["margin_K"] for s in scenarios(cards, dose))
    grid = [(step/100, worst(step/100)) for step in range(100, 901)]
    dose, score = max(grid, key=lambda item: item[1])
    cells = []
    for i in (3, 4, 5):
        mass = [dose*trial.MASS[0]/2, dose*trial.MASS[1]/2, trial.MASS[i-1]]
        cells.append(dict(lipid=i, mass_percent=[round(g/fsum(mass)*100, 6) for g in mass]))
    return trial.report(dose=dose, minimum_margin_K=score, passes=score >= 1,
                        solvent_fraction=round(dose/(dose+1), 9), cells=cells,
                        count_meeting_margin=sum(v >= 1 for _, v in grid),
                        scenarios=list(scenarios(cards, dose)))


if __name__ == "__main__":
    sys.stdout.buffer.write(trial.encode(optimize(trial.melt_window.document(sys.stdin))))
