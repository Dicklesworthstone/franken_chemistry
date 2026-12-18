"""Reproduce all three historical tests from a private scratch directory. Write nothing."""
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from contact import external_score, mask, phase, phase_score, score, transfer, window


def bytes_for(script, mode, cwd):
    return subprocess.check_output([sys.executable, "-IB", "-Werror", str(HERE/script), mode],
                                   cwd=cwd, timeout=60)


def verify_projections():
    """Compare full file bytes. Poison actual PhaseID as well as response cells on the first panel."""
    for filename, mode, inputs, outputs in (
        ("mask.py", "pure", "pure", "minima"), ("mask.py", "design", "design", "forecast"),
        ("transfer.py", "project", "external", "external-forecast"),
        ("phase.py", "project", "identity", "phase-forecast"),
    ):
        assert bytes_for(filename, mode, ".") == Path("blind", inputs+".json").read_bytes()
        script, command = ("predict.py", mode) if filename == "mask.py" else (filename, "forecast")
        assert bytes_for(script, command, "blind") == Path("blind", outputs+".json").read_bytes()
    data = mask.poison(mask.sources())
    for groups in data.values():
        for g in groups:
            if len(g["Component"]) > 1:
                g["PhaseID"] = None
    for mode, name in [(False, "pure"), (True, "design")]:
        assert json.loads(json.dumps(mask.extract(data, mode))) == json.loads(Path("blind", name+".json").read_bytes())


def diagnostics():
    cards, minima, _, _ = score.locked()
    # Exposed diagnostic only, including both failed transfer cohorts.
    tags = {}
    for k, groups in mask.sources().items():
        hits = n = 0
        switches = {(i, j): d["ideal_K"]["x"][0] for i, j, d in minima[k]}
        for g in groups:
            if mask.property_name(g) != mask.SLE:
                continue
            i, j = mask.component_ids(g)
            label, = [s["RegNum"]["nOrgNum"] for s in g["PhaseID"] if s["ePhase"] == "Crystal"]
            for r in g["NumValues"]:
                x = mask.fraction(g, r)
                if 0 < x < 1:
                    n += 1
                    hits += (i if x > switches[i, j] else j) == label
        assert n == mask.N[k]
        tags[k] = [hits, n]
    # How many genuinely different temperature tests are in each group?
    counts = {}
    for k, groups in phase.records(mask).items():
        coords = [(mask.component_ids(g), phase.fraction(g, r, mask), mask.value(r))
                  for g in groups if mask.property_name(g) == mask.SLE for r in g["NumValues"]]
        interior = [v for v in coords if 0 < v[1] < 1]
        counts[k] = dict(all=len(coords), interior=len(interior), distinct=len(set(interior)))
    external = transfer.project()["rows"]
    recipe = json.loads(Path("recipe.json").read_bytes())
    return dict(posthoc_phase_hits=tags, counts=counts, external_boundary=sum(min(a, b) == 0 for _, a, b in external),
                window=window.analyze(recipe, cards[mask.ACID], minima["ranking"][0]))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required.")
    first, second, third = score.run(), external_score.run(), phase_score.run()
    verify_projections()
    print(json.dumps(dict(first=first, transfer=second, identity=third, diagnostic=diagnostics()),
                     sort_keys=True, allow_nan=False, indent=2))
