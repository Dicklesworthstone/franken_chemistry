"""FW-61.05: compare the clean-room pressure replication with the original scores, field by field."""
# Usage: python3 -I compare.py [REPLICATION_RESULTS_JSON [ORIGINAL_SCORES_JSON]]
# Written by the verifier after the replicator reported; the replicator never saw the original scores.
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORIG = sys.argv[2] if len(sys.argv) > 2 else str(HERE.parent / "scores.json")
REP = sys.argv[1] if len(sys.argv) > 1 else str(HERE / "out" / "results.json")
o = json.load(open(ORIG))
r = json.load(open(REP))
PAPERS = {"10.1016/j.tca.2015.12.010": "sugar", "10.1016/j.fluid.2014.09.007": "pressure",
          "10.1016/j.fluid.2013.10.024": "ternary", "10.1016/j.fluid.2016.01.044": "decane",
          "10.1016/j.fluid.2015.09.038": "cyclic", "10.1016/j.jct.2016.05.008": "acid"}
TOL = 0.0005  # K: RESULTS.md prints MAEs to 0.01 K; this asks for agreement three decimals deep.
rows, worst = [], 0.0


def same(label, a, b, numeric=True):
    global worst
    if numeric:
        d = abs(float(a) - float(b))
        worst = max(worst, d)
        ok = d <= TOL
    else:
        ok = a == b
    rows.append((label, a, b, ok))


def pick(d, *names):
    for n in names:
        if n in d:
            return d[n]
    raise KeyError(f"none of {names} in {sorted(d)}")


for doi, key in PAPERS.items():
    rp, op = r["per_paper"][doi], o[f"{key}_liquidus"]
    same(f"{key} rows", pick(rp, "n", "rows"), op["rows"], numeric=False)
    same(f"{key} model MAE", pick(rp, "mae_K"), op["mae"])
    same(f"{key} control MAE", pick(rp, "control_linear_mae_K"), op["linear"])
    same(f"{key} bias", pick(rp, "bias_K"), op["bias"])
    same(f"{key} worst", pick(rp, "worst_abs_K"), op["max"])
    v = pick(rp, "verdict")
    verdict = v["pass"] if isinstance(v, dict) else str(v).upper().startswith("PASS")
    same(f"{key} verdict", verdict, op["passed"], numeric=False)
t = r["ternary_true_rows"]
same("true ternary rows", t["n"], o["true_ternary"]["rows"], numeric=False)
same("true ternary MAE", t["mae_K"], o["true_ternary"]["mae"])
same("true ternary control", t["control_linear_mae_K"], o["true_ternary"]["linear"])
for doi, e in r["eutectic"]["per_paper"].items():
    key = PAPERS[doi]
    if f"{key}_eutectic" not in o:
        rows.append((f"{key} eutectic", e, "absent in original", "n" in e and e["n"] == 0))
        continue
    oe = o[f"{key}_eutectic"]
    same(f"{key} eutectic rows", pick(e, "n", "records", "rows"), oe["rows"], numeric=False)
    same(f"{key} eutectic MAE", pick(e, "mae_K"), oe["mae"])
    same(f"{key} eutectic control", pick(e, "control_mae_K", "control_lowest_pure_mae_K", "control_linear_mae_K"),
         oe["linear"])
pc, op = r["pressure_paper"], o["pressure_change"]
same("ablation MAE", pick(pc["ablation_all_pressures_with_0p1MPa_pure_inputs"], "mae_K"), op["ambient_model_mae"])
shift = pc["pressure_shift_vs_0p1MPa_matched_compositions"]["all"]
same("pressure shift n", pick(shift, "n"), op["n"], numeric=False)
same("pressure shift MAE", pick(shift, "mae_shift_K"), op["shift_mae"])
same("zero-shift comparator MAE", pick(shift, "zero_shift_comparator_mae_K"), op["zero_shift_mae"])
for label, a, b, ok in rows:
    print(f"{'OK  ' if ok else 'DIFF'} {label}: replication {a} | original {b}")
bad = [x for x in rows if not x[3]]
print(f"{len(rows)} fields, {len(bad)} differ; worst numeric difference {worst:.2e} K (tolerance {TOL} K)")
sys.exit(1 if bad else 0)
