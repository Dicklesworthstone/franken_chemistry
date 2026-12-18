"""Estimate a new liquidus from pure inputs, or compare two models of a withheld system."""
import argparse
import json
import sys
from dataclasses import replace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phase
import records
import study
from phase import Phase, Solid, check, predict, report

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from thermal_estimates import DomainError


def comparison(models, keys, x):
    check(len(keys) >= 2 and len(set(keys)) == len(keys) and all(k in models["ideal"] for k in keys),
          "unknown or duplicate species", "Resolve the structure keys and pure inputs for the complete system.")
    check(all(phase.bounded(v, 0, 1) and v > 0 for v in x), "remove absent species before finding a eutectic")
    estimates = {name: predict([m[k] for k in keys], x) for name, m in models.items()}
    identities = {tuple(r["last_solid_indices"]) for r in estimates.values()}
    out = report(models=estimates, component_order=list(keys), mole_fractions=x,
                 calibrated="transfer" in models, validation="None")
    low, high = min(r["liquidus_K"] for r in estimates.values()), max(r["liquidus_K"] for r in estimates.values())
    out["spread_K"] = high-low
    if len(identities) > 1 or high-low > 3:
        out.update(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause="Crystal disagreement or liquidus spread above 3 K.",
                   fix="Measure the final crystal identity and disappearance temperature for this exact mixture.")
    return out


def calculate(request):
    check(set(request) == {"components", "x"} and isinstance(request["components"], list),
          "expected components and x")
    keys, ideal, path = [], {}, {}
    for row in request["components"]:
        key = row["id"]
        check(isinstance(key, str) and key.strip() and key not in keys and
              set(row) <= {"id", "tm_K", "g_mol", "fusion_J_mol", "steps", "delta_cp_J_mol_K"},
              "ambiguous component")
        p = Solid(row["g_mol"], row["tm_K"], row["fusion_J_mol"])
        ideal[key] = Phase(p)
        cp = row.get("delta_cp_J_mol_K", p.fusion_J_mol/p.tm_K)
        path[key] = Phase(replace(p, delta_cp_J_mol_K=cp), tuple(tuple(v) for v in row.get("steps", ())))
        keys.append(key)
    return comparison({"ideal": ideal, "path": path}, keys, request["x"])


def withheld(folder, name, key, x):
    check(name in records.PINS and len(key) == 2, "supply paper suffix and two component codes")
    papers = {n: records.read(folder, n) for n in records.PINS}
    check("".join(sorted(key)) in papers[name].diagrams, "pair absent from this paper")
    models, provenance = study.for_paper(papers, name, records.transitions(folder))
    out = comparison({k: models[k] for k in ("ideal", "path", "transfer")}, key, [x, 1-x])
    out.update(excluded_paper=name, training={k: provenance[k] for k in key})
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--withheld", nargs=4, metavar=("QUARANTINE", "PAPER", "PAIR", "X_FIRST"))
    args = parser.parse_args()
    try:
        if args.withheld:
            root, paper, pair, amount = args.withheld
            result = withheld(Path(root), paper, pair, float(amount))
        else:
            result = calculate(json.load(sys.stdin))
    except DomainError as exc:
        result = exc.detail
    except (ValueError, KeyError, TypeError, OSError, OverflowError) as exc:
        result = report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=str(exc),
                        fix="Check the file, identity, mole fractions, kelvin temperatures and molar heats.")
    print(json.dumps(result, sort_keys=True, allow_nan=False))
    if "refusal" in result:
        sys.exit(2)
