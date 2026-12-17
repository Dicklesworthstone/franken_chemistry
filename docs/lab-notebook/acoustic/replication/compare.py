"""FW-61.05: compare the clean-room acoustic replication with the original scores, field by field."""
# Usage: python3 -I compare.py [REPLICATION_RESULTS_JSON [ORIGINAL_SCORES_JSON]]
# Written by the verifier after the replicator reported; the replicator never saw the original scores.
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORIG = sys.argv[2] if len(sys.argv) > 2 else str(HERE.parent / "scores.json")
REP = sys.argv[1] if len(sys.argv) > 1 else str(HERE / "out" / "results.json")
o = json.load(open(ORIG))
r = json.load(open(REP))["metrics"]
PROPS = {"rho": "density", "n": "index", "c": "speed"}
# Relative tolerance: agreement to 1e-9 of the value, or 1e-12 absolute near zero.
REL, ABS = 1e-9, 1e-12
rows, worst = [], 0.0


KEYS = {("rho", "additive"): "additive_volume", ("rho", "mole"): "mole_average", ("rho", "mass"): "mass_average",
        ("n", "LL"): "lorentz_lorenz_volume", ("n", "mole"): "mole_average", ("n", "volume"): "volume_average",
        ("c", "Wood"): "wood_volume", ("c", "Nomoto"): "nomoto", ("c", "mole"): "mole_average",
        ("c", "volume"): "volume_average"}


def method_key(prop, orig_method):
    return KEYS[(prop, orig_method)]


def same(label, a, b, numeric=True):
    global worst
    if numeric:
        d = abs(float(a) - float(b))
        rel = d / max(abs(float(b)), 1e-300)
        worst = max(worst, rel if abs(float(b)) > ABS else 0.0)
        ok = d <= max(ABS, REL * abs(float(b)))
    else:
        ok = a == b
    rows.append((label, a, b, ok))


def compare(label, rep, orig):
    same(f"{label} count", rep["n"], orig["count"], numeric=False)
    same(f"{label} mae", rep["mae"], orig["mae"])
    same(f"{label} signed mean", rep["signed_mean"], orig["bias"])
    same(f"{label} worst", rep["worst_abs"], orig["worst"])
    same(f"{label} within", rep["n_within"], orig["within"], numeric=False)


for prop, methods in o["pooled"].items():
    for m, stats in methods.items():
        rep = r[PROPS[prop]][method_key(prop, m)]
        compare(f"{prop}/{m} pooled", rep["pooled"], stats)
        same(f"{prop}/{m} equal-paper mae", rep["equal_paper"]["mae"], o["equal_paper_mae"][prop][m])
        for doi, by in o["by_paper"].items():
            compare(f"{prop}/{m} {doi}", rep["by_paper"][doi], by[prop][m])

# Verdicts recomputed from the original numbers by the protocol's rule: beat each control on pooled and
# equal-paper MAE.
primary = {"rho": ("additive", ["mole", "mass"]), "n": ("LL", ["mole", "volume"]), "c": ("Wood", ["mole", "volume"])}
for prop, (p, controls) in primary.items():
    orig = all(o["pooled"][prop][p]["mae"] < o["pooled"][prop][c]["mae"]
               and o["equal_paper_mae"][prop][p] < o["equal_paper_mae"][prop][c] for c in controls)
    rep_m = r[PROPS[prop]]
    rk = method_key(prop, p)
    rep = all(rep_m[rk]["pooled"]["mae"] < rep_m[method_key(prop, c)]["pooled"]["mae"]
              and rep_m[rk]["equal_paper"]["mae"] < rep_m[method_key(prop, c)]["equal_paper"]["mae"]
              for c in controls)
    same(f"{prop} verdict ({p} beats {'/'.join(controls)})", rep, orig, numeric=False)

bad = [x for x in rows if not x[3]]
for label, a, b, ok in bad[:40]:
    print(f"DIFF {label}: replication {a} | original {b}")
print(f"{len(rows)} fields, {len(bad)} differ; worst relative difference {worst:.2e} (tolerance {REL:g})")
for label, a, b, ok in rows:
    if "verdict" in label:
        print(f"{'OK  ' if ok else 'DIFF'} {label}: {a}")
sys.exit(1 if bad else 0)
