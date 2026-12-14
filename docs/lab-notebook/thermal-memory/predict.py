"""Prediction process. The only research input this process reads is the masked file."""
from hashlib import sha256
import json
from math import exp, log
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from design import BD, HERE, calc, design, design_inputs, eutectic, melt, pair, recipe


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def save(path, obj):
    with path.open("x") as f:
        json.dump(obj, f, allow_nan=False, sort_keys=True, indent=1)
        f.write("\n")


def molar_mass(formula):
    atoms = re.fullmatch(r"C(\d+)H(\d+)O(\d*)", formula)
    c, h, o = atoms.groups()
    return int(c) * 12.011 + int(h) * 1.008 + int(o or 1) * 15.999


def estimate(solids, x):
    xs = (x, 1 - x)
    result = calc(xs, [p.tm_K for p in solids], [p.fusion_J_mol for p in solids], [100., 450.])
    # Direct inverse, first as a cross-check and then with a size-entropy correction.
    avg = sum(f * p.g_mol for f, p in zip(xs, solids))

    def inverse(size):
        values = []
        for f, p in zip(xs, solids):
            r = p.g_mol / avg if size else 1.
            log_activity = log(f * r) + 1 - r
            values.append(1 / (1 / p.tm_K - melt["R"] * log_activity / p.fusion_J_mol))
        return max(values)

    assert abs(inverse(False) - result["ideal_K"]) < 1e-8
    return dict(ideal=result["ideal_K"], linear=result["linear_K"],
                high=max(p.tm_K for p in solids), size=inverse(True))


def forecast(data):
    rows = []
    goals = []
    for year, source in data.items():
        for row in source["points"]:
            x = row["x"]
            if x in (0, 1):
                continue
            inputs = pair(data, year, row["ids"])
            solids = [melt["Solid"](molar_mass(p["formula"]), p["tm_K"], p["fusion_J_mol"]) for p in inputs]
            key = dict(year=year, group=row["group"], row=row["row"])
            if x is None:
                t, _ = eutectic(solids)
                values = dict(ideal=t, low=min(p.tm_K for p in solids))
            else:
                values = estimate(solids, x)
            rows.append(dict(**key, K=values))
            if year == "2014" and row["ids"] == [1, 4]:
                goals.append((key, x))
    solids, mg, te, target = design(data)
    for i, name in enumerate(("split", "pooled")):
        assert (HERE / (name + ".toml")).read_text() == recipe(mg, i)
    primary = [dict(**key, K=estimate(solids, x) if x is not None else
                    dict(ideal=te, low=min(p.tm_K for p in solids))) for key, x in goals]

    def cell(weights):
        n = [g / p.g_mol for g, p in zip(weights, solids)]
        x = n[0] / sum(n)
        h, liquid = melt["equilibrium"](solids, weights, 305.15)
        return dict(x_acid=x, last_C=estimate(solids, x)["ideal"] - 273.15,
                    liquid_g=liquid, solid_g=sum(weights) - liquid, latent_J=h)

    a, b, c, d = [g / 1000 for g in mg]
    cells = dict(A=cell([a, b]), B=cell([c, d]), pooled=cell([a + c, b + d]))
    assert len(rows) == 144 and len({(r["year"], r["group"], r["row"]) for r in rows}) == 144
    return dict(colour="Estimated", admitted=False, grants=[], survey=rows, independent_inputs=primary,
                design=dict(target_x=target, eutectic_C=te - 273.15, cells=cells, mg=mg, read_C=32))


def manifest(data):
    code = [HERE / fn for fn in ("mask.py", "design.py", "predict.py", "score.py", "protocol.md",
                                 "split.toml", "pooled.toml")] + [BD / fn for fn in ("melt_window.py", "liquidus.py")]
    return dict(sources={k: v["sha256"] for k, v in data.items()},
                code={str(p.relative_to(HERE.parents[2])): digest(p) for p in code},
                mask=digest(Path("quarantine/masked.json")), prediction=digest(Path("predictions.json")))


if __name__ == "__main__":
    data = json.loads(Path("quarantine/masked.json").read_bytes())
    report = forecast(data)
    save(Path("predictions.json"), report)
    print(report["design"])
    save(Path("lock.json"), manifest(data))
    print("SHA256", digest(Path("lock.json")))
