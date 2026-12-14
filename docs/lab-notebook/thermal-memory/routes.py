"""Post-reveal. Verify two issued Rust reports and model incomplete redistribution at fixed cell masses."""
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from design import HERE, design, melt, recipe
from predict import estimate, save
from score import application, observations, verified
from transfer import FIRST


def check_report(report, pooled, solids, mg, frozen):
    name = "pooled" if pooled else "split"
    path = HERE / (name + ".toml")
    assert path.read_text() == recipe(mg, pooled)
    stamp = subprocess.check_output(["b3sum", str(path)], text=True).split()[0]
    assert stamp == report["input"]["document_blake3"]
    amounts, groups, slots = melt["mass_feed"](report)
    expected = [["A_acid", "A_alcohol"], ["B_acid", "B_alcohol"]]
    names = expected[0] + expected[1]
    assert [amounts[k] * 1000 for k in names] == mg
    assert {frozenset(g) for g in groups} == {frozenset(g) for g in ([names] if pooled else expected)}
    keys = [slots[k]["ingredient"]["id"] for k in names]
    assert keys[:2] == keys[2:] and keys[0] != keys[1]
    cards = {key: vars(s) for key, s in zip(keys[:2], solids, strict=True)}
    result = melt["simulate"](report, cards, 293.15, 305.15)
    hot = result["command"]["hot"]
    targets = [frozen["pooled"]] if pooled else [frozen["A"], frozen["B"]]
    assert result["command"]["cold"]["liquid_mass_fraction"] == 0
    assert abs(100 * hot["liquid_mass_fraction"] - sum(p["liquid_g"] for p in targets)) < 1e-8
    assert abs(100 * hot["excess_J_g"] - sum(p["latent_J"] for p in targets)) < 1e-8
    return dict(report=result, species=keys[:2], route=report["route"]["id"],
                candidate=report["candidate_design_id"])


def residual(solids, weights, pct, t):
    a, b, c, d = weights
    acid = (a + c) / sum(weights)
    cells = []
    for g, h in ((a, b), (c, d)):
        target = g + pct / 100 * ((g + h) * acid - g)
        feed = [target, g + h - target]
        n, m = [w / p.g_mol for w, p in zip(feed, solids)]
        x = n / (n + m)
        _, liquid = melt["equilibrium"](solids, feed, t + 273.15)
        cells.append(dict(x_acid=x, acid_g=target, solid_g=max(0., g + h - liquid),
                          last_C=estimate(solids, x)["ideal"] - 273.15))
    assert abs(sum(p["acid_g"] for p in cells) - a - c) < 1e-10
    return dict(zip(("A", "B"), cells))


def sensitivity(data):
    solids, mg, _, _ = design(data)
    weights = [g / 1000 for g in mg]
    obs = observations(data)
    by_degree = {}
    sweeps = []
    crossings = {"ideal": {}, "chord": {}}
    for pct in range(101):
        cells = residual(solids, weights, pct, 32)
        chord = application({**cells, "pooled": residual(solids, weights, 100, 32)["A"]}, obs)
        for k, p in cells.items():
            if p["last_C"] <= 32:
                crossings["ideal"].setdefault(k, pct)
            if chord["cells"][k]["interp_C"] <= 32:
                crossings["chord"].setdefault(k, pct)
        if pct in (0, 25, 50, 75, 100):
            by_degree[str(pct)] = cells
        # Reuse the reference equilibrium solver. The grid excludes exact ideal coexistence.
        line = []
        for step in range(240, 431):
            t = step / 10
            solid = 0.
            for k, total in (("A", sum(weights[:2])), ("B", sum(weights[2:]))):
                g = cells[k]["acid_g"]
                _, liquid = melt["equilibrium"](solids, [g, total - g], t + 273.15)
                solid += max(0., total - liquid)
            assert -1e-9 <= solid <= 100 + 1e-9 and (not line or solid <= line[-1] + .0001)
            line.append(round(solid, 4))
        sweeps.append(line)
    return dict(first_clear_pct_at_32=crossings, intermediate=by_degree), sweeps


def run(split, pooled):
    data, pred = verified(FIRST)
    solids, mg, _, _ = design(data)
    outputs = [check_report(doc, bool(i), solids, mg, pred["design"]["cells"])
               for i, doc in enumerate((split, pooled))]
    assert outputs[0]["species"] == outputs[1]["species"]
    assert outputs[0]["route"] != outputs[1]["route"]
    # The recipe compiler keeps inventory identity independent of route.
    assert outputs[0]["report"]["formulation_id"] == outputs[1]["report"]["formulation_id"]
    assert outputs[0]["candidate"] != outputs[1]["candidate"]
    extra, _ = sensitivity(data)
    return dict(colour="Estimated", admitted=False, grants=[], split=outputs[0], pooled=outputs[1], **extra)


if __name__ == "__main__":
    split, pooled = sys.argv[1:]
    out = run(json.loads(Path(split).read_bytes()), json.loads(Path(pooled).read_bytes()))
    save(Path("routes.json"), out)
    print(out["first_clear_pct_at_32"])
