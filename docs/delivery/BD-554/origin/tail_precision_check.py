"""Keep direct and tightened shell tests distinct. No extrapolation of either past 40 Å."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import long_range as experiment
import long_range_check as shell
import score
import tail_precision
from study import check, number, read_json, refusal, report


def channels(curves):
    values = [r["energies_K"] for r in curves]
    five = np.array([[p[0] for p in group] for group in values])
    tz = np.array([[p[1] for p in group] for group in values])
    return {
        "HF_5Z": five[:, :, 0],
        "MP2_5Z": five[:, :, 1],
        "correction_TZ": tz[:, :, 3] - tz[:, :, 1],
        "triples_TZ": tz[:, :, 3] - tz[:, :, 2],
    }


def evaluate(blob):
    raw = read_json(blob)
    lock = score.load_diagnostic("H2.tail-lock.json")
    check(lock == experiment.design(), "different shell design")
    values = shell.validate(raw, lock, precision=True)
    check(
        raw["tolerances"] == tail_precision.TOLERANCES
        and type(raw["unfitted_index"]) is int
        and raw["unfitted_index"] == 0
        and raw["unfitted_A"] == list(tail_precision.CONTROL)
        and isinstance(raw["unfitted_5Z_HF_K"], list)
        and len(raw["unfitted_5Z_HF_K"]) == 2
        and all(map(number, raw["unfitted_5Z_HF_K"])),
        "invalid convergence or RHF control",
    )
    base = score.load_diagnostic("H2.tail.json")
    reference = shell.validate(base, lock)
    _, weights, interior = experiment.parent()
    old = channels(base["curves"])
    new = channels(raw["curves"])
    changes = {k: new[k][:, 1:] - old[k] for k in old}
    check(
        np.allclose(
            values[:, 1:] - reference, changes["MP2_5Z"] + changes["correction_TZ"], atol=1e-15, rtol=0
        ),
        "inconsistent basis change",
    )
    mean = {k: float(abs(v[:, -1]).mean()) for k, v in changes.items()}
    unfitted = raw["unfitted_5Z_HF_K"] - new["HF_5Z"][0, [0, -1]]
    errors = np.asarray(lock["predicted_K"]) - values[:, 1:]
    within = abs(errors) <= np.maximum(lock["tolerance_K"], lock["relative"] * abs(values[:, 1:]))
    shells = {
        "old": shell.Shell(np.column_stack((interior[:, -1], reference))),
        "same_edge": shell.Shell(np.column_stack((interior[:, -1], values[:, 1:]))),
        "tight": shell.Shell(values),
    }
    rows = []
    prior = score.load_diagnostic("H2.tail-score.json")
    check(prior["input_sha256"] == score.DIAGNOSTICS["H2.tail.json"], "mismatched baseline")
    for t, ref in zip(lock["T_K"], prior["rows"], strict=True):
        row = {name: obj.integrate(t, weights) for name, obj in shells.items()}
        check(
            ref["T_K"] == t and abs(ref["direct"]["classical"] - row["old"]["classical"]) < 1e-12,
            "different old shell",
        )
        rows.append({"T_K": t, **row})
    return report(
        schema="fchem.h2.precision-score.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock=score.DIAGNOSTICS["H2.tail-lock.json"],
        source=score.DIAGNOSTICS["H2.tail.json"],
        B2_unit="cm3/mol",
        r_A=list(tail_precision.RADII),
        tighter_K=values.tolist(),
        edge_change_K=(values[:, 0] - interior[:, -1]).tolist(),
        changes_K={k: v.tolist() for k, v in changes.items()},
        mean_abs_at_40_K=mean,
        unfitted_minus_fitted_HF_K=unfitted.tolist(),
        predictions={
            "correction_TZ": mean["correction_TZ"] > 0.0002,
            "MP2_5Z": mean["MP2_5Z"] < 0.00002,
            "HF_5Z": bool(abs(unfitted[1]) > 0.00005),
        },
        signed_K=errors.tolist(),
        within=within.tolist(),
        within_count=int(within.sum()),
        rows=rows,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("record", type=Path)
    try:
        print(json.dumps(evaluate(cli.parse_args().record.read_bytes()), allow_nan=False, indent=2))
    except (OSError, KeyError, IndexError, ValueError, TypeError, ArithmeticError, RuntimeError) as exc:
        refusal(
            exc,
            "invalid precision comparison",
            "Inspect both electronic protocols and the two RHF evaluations.",
        )
