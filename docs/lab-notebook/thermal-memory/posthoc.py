"""After exposure only. Distinguish pure pressure extrapolation from mixture error."""
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from audit import FIRST, SECOND
from predict import design, estimate, melt, molar_mass, save
from score import verified
from transfer import library
from transfer_score import unmask, verified_transfer


def diagnose():
    inputs = library()
    data, pred = verified_transfer(SECOND)
    obs = unmask(data)
    pure = {(p["keys"][0], p["p"]): p["t"] for p in obs.values()
            if len(p["keys"]) == 1}
    anchors = data["pressure"]["anchor"]
    err = {}
    for row in pred["forecasts"]:
        if row["study"] != "pressure":
            continue
        pt = obs["pressure", row["group"], row["row"]]
        press, x = pt["p"], pt["x"]
        if len(pt["keys"]) != 2 or press in (101, 20000):
            continue
        solids = []
        for k in pt["keys"]:
            p = inputs[k]
            t0 = anchors[k]["100"]
            tm = t0 if press == 100 else pure[k, press]
            solids.append(melt["Solid"](molar_mass(p["formula"]), tm, p["fusion_J_mol"] * tm / t0))
        err[tuple(pt["keys"]), x, press] = estimate(solids, x)["ideal"] - pt["t"]
    shifts = [abs(e - err[k, x, 100]) for (k, x, p), e in err.items() if p > 100]
    assert len(shifts) == 117
    # Unfilled TD/LA comparison only. MDPI Materials 6 (2013) 4758, Tables 2 and 5.
    solids, _, _, _ = design(verified(FIRST)[0])
    weights = [46.4, 53.6]
    n, m = [g / p.g_mol for g, p in zip(weights, solids)]
    t = estimate(solids, n / (n + m))["ideal"]
    h, mass = melt["equilibrium"](solids, weights, 305.15)
    assert abs(mass - 100) < 1e-8
    return dict(colour="Estimated", admitted=False, grants=[], post_reveal=True,
                supplied_high_pure=dict(shift_mae_K=mean(shifts), n=len(shifts)),
                other_ratio=dict(last_C=t - 273.15, latent_J_g=h / 100))


if __name__ == "__main__":
    report = diagnose()
    print(report)
    save(Path("posthoc.json"), report)
