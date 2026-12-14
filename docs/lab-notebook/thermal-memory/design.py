"""Size two cells by inverting the ideal saturation law. No mixture observations required."""
import json
from pathlib import Path
from runpy import run_path

HERE = Path(__file__).resolve().parent
BD = HERE.parents[1] / "delivery" / "BD-554"
melt = run_path(str(BD / "melt_window.py"))
calc = run_path(str(BD / "liquidus.py"))["forecast"]
SMILES = ("C" * 12 + "(=O)O", "C" * 14 + "O")


def pair(data, year, ids):
    return [data[year]["pure"][str(i)] for i in ids]


def design_inputs(data):
    inputs = pair(data, "2019", (3, 9))
    assert [p["key"] for p in inputs] == [p["key"] for p in pair(data, "2014", (1, 4))]
    assert [p["formula"] for p in inputs] == ["C12H24O2", "C14H30O"]
    return inputs


def eutectic(solids):
    lo, hi = 100., min(p.tm_K for p in solids)
    for _ in range(60):
        t = (lo + hi) / 2
        if sum(p.at(t)[0] for p in solids) > 1:
            hi = t
        else:
            lo = t
    assert abs(sum(p.at(hi)[0] for p in solids) - 1) < 1e-10
    return hi, solids[0].at(hi)[0]


def design(data):
    solids = [melt["Solid"](mw, p["tm_K"], p["fusion_J_mol"])
              for mw, p in zip((200.322, 214.393), design_inputs(data), strict=True)]
    acid, alcohol = solids
    a = 1 - alcohol.at(273.15 + 36)[0]
    b = acid.at(273.15 + 40)[0]
    te, target = eutectic(solids)
    assert 0 < a < target < b < 1
    share = (b - target) / (b - a)
    weights = [s * x * p.g_mol for s, r in [(share, a), (1 - share, b)]
               for p, x in zip(solids, (r, 1 - r))]
    mg = [round(100000 * w / sum(weights)) for w in weights[:3]]
    mg.append(100000 - sum(mg))
    assert min(mg) > 0
    return solids, mg, te, target


def recipe(mg, pooled):
    slots = []
    for i, g in enumerate(mg):
        pkg, species = "AB"[i // 2], ("acid", "alcohol")[i % 2]
        slots.append(f'  {{ name = "{pkg}_{species}", package = "{pkg}", role = "matrix", '
                     f'smiles = "{SMILES[i % 2]}", amount = "{g / 1000:.3f}" }},')
    ops = ["premix A_acid+A_alcohol", "premix B_acid+B_alcohol"] + ["mix A:B"] * pooled
    return "\n".join(['schema = "fchem.recipe.v1"', 'values = "illustrative"', 'entry_basis = "mass_g"',
                      'conversions = "PU-CONV-1"', 'slot = [', *slots, ']', '[route]', 'ops = ' + json.dumps(ops), ''])


if __name__ == "__main__":
    _, mg, _, _ = design(json.loads(Path("quarantine/masked.json").read_bytes()))
    for pooled, name in enumerate(("split", "pooled")):
        doc = recipe(mg, pooled)
        path = HERE / (name + ".toml")
        if path.exists():
            assert path.read_text() == doc
        else:
            with path.open("x") as f:
                f.write(doc)
    print("mg", mg)
