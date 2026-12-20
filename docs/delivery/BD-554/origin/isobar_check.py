"""Challenge the fixed-pressure predictions with numerical holdouts. No reference fluid data."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_fluid
import fluid
import isobar
import isobar_windows
import populations
import score
from study import check, number, read_json, refusal, report


def evaluate(value, observed, pred_se, obs_se, limit):
    check(
        all(map(number, (value, observed, pred_se, obs_se, limit)))
        and observed > 0
        and pred_se >= 0
        and obs_se >= 0
        and 0 < limit < 1,
        "invalid numerical comparison",
    )
    delta = value - observed
    se = math.hypot(pred_se, obs_se)
    return {
        "prediction": value,
        "simulation": observed,
        "difference": delta,
        "signed_pct": 100 * delta / observed,
        "SE_difference": se,
        "relative_limit": limit,
        "within": abs(delta) <= limit * observed,
    }


def closure(pair, t):
    row = fluid.sat(pair, t)
    return {
        "pressure_Pa": row["pressure_Pa"],
        "low_mol_L": row["vapor_mol_L"],
        "high_mol_L": row["liquid_mol_L"],
        "enthalpy_gap_J_mol": row["heat_J_mol"],
    }


def challenge(samples, case):
    header, jobs, locked, pair, _ = case
    check(
        isinstance(samples, dict)
        and json.dumps({k: v for k, v in samples.items() if k != "rows"}, sort_keys=True)
        == json.dumps(header, sort_keys=True),
        "wrong isotherm or changed protocol",
        "Use the exact temperature and independent seeds in the lock.",
    )
    x = populations.validated_blocks(samples["rows"], (isobar.L,), jobs)[isobar.L]
    prediction = locked["prediction"]
    t = prediction["T_K"]
    box = populations.summarize(isobar.L, x, temp=t)
    resolved = basis_fluid.resolved(box)
    direct = box["primary"]
    # The new simulation temperature was fixed at the pooled prediction.
    # Propagate training errors at that SAME temperature, not fixed pressure.
    comparisons = {
        field: evaluate(
            float(prediction[field]),
            float(direct[field]),
            locked["SE_fixed_temperature"][field],
            box["block_SE"][field],
            limit,
        )
        for field, limit in isobar.LIMITS.items()
    }
    conventional = closure(pair, t)
    controls = {
        k: evaluate(float(v), float(direct[k]), 0, box["block_SE"][k], isobar.LIMITS[k])
        for k, v in conventional.items()
    }
    result = {
        "T_K": t,
        "target_Pa": locked["target_Pa"],
        "simulation": box,
        "resolved": resolved,
        "comparisons": comparisons,
        "closure_at_same_T": controls,
        "within_all_limits": resolved and all(row["within"] for row in comparisons.values()),
    }
    if not resolved:
        result.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="unresolved numerical holdout",
            fix="Check both independent seeds, count support, time halves and omissions.",
        )
    return result


def compare(blob):
    raw = read_json(blob)
    check(isinstance(raw, list) and len(raw) == len(isobar.TARGETS), "missing numerical isotherm")
    results = [challenge(sample, case) for sample, case in zip(raw, isobar_windows.cases(), strict=True)]
    return report(
        schema="fchem.n2.isobar-test.v1",
        post_reveal=True,
        finite_boxes_only=True,
        numerical_only=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        prediction_sha256=score.DIAGNOSTICS["isobar.json"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        cases=results,
        within_all_limits=all(c["within_all_limits"] for c in results),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("samples", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(compare(args.samples.read_bytes()), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(
            exc, "unresolved fixed-pressure test", "Check both simulation records and the prediction digest."
        )
