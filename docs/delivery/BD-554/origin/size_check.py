"""Test finite-volume transfer and local activity response of the locked N₂ interaction."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_fluid
import grand
import grand_check
import isobar
import isobar_check
import populations
import score
import size_windows
from study import check, read_json, refusal, report


def differences(values, errors, large):
    result = {}
    for k, limit in isobar.LIMITS.items():
        r = isobar_check.evaluate(
            float(values[k]), float(large["primary"][k]), float(errors[k]), large["block_SE"][k], limit
        )
        result[k] = {**r, "beyond_3SE": abs(r["difference"]) > 3 * r["SE_difference"]}
    return result


def reference(t, identity, pred):
    if pred is None:
        anchor = score.load_diagnostic("basis-fluid.json")
        small = anchor["systems"]["QZ"]
        check(
            t == anchor["temperature_K"] and identity["grid_sha256"] == small["grid_sha256"],
            "changed 100 K reference",
        )
        return small
    original = score.load_diagnostic("isobar-test.json")
    check(original["prediction_sha256"] == score.DIAGNOSTICS["isobar.json"], "changed original predictions")
    (case,) = [c for c in original["cases"] if c["T_K"] == t and c["target_Pa"] == pred["target_Pa"]]
    return case["simulation"]


def challenge(sample, plan, streams, jobs):
    header, scheduled, _, pred = plan
    t = header["parameters"]["temperature"]
    small = reference(t, header["interaction"], pred)
    L = size_windows.LARGE
    check(
        small["length_A"] == isobar.L < L and all(j["temperature"] == t and j["length"] == L for j in jobs),
        "incompatible simulation boxes",
    )
    rows = grand_check.rows(sample, header)
    x = populations.validated_blocks(rows, (L,), scheduled)[L]
    large = populations.summarize(L, x, temp=t)
    resolved = all(basis_fluid.resolved(box) for box in (small, large))
    activity = grand_check.compare(x, streams, jobs)
    out = {
        "T_K": t,
        "small": small,
        "large": large,
        "resolved": resolved,
        "volume": differences(small["primary"], small["block_SE"], large),
        "response": activity,
    }
    if pred is not None:
        out.update(
            target_Pa=pred["target_Pa"],
            transfer=differences(pred["prediction"], pred["SE_fixed_temperature"], large),
        )
    if not resolved or not activity["mobile"]:
        out.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="unresolved peaks or branch mobility",
            fix="Check support, count exchanges, time halves and block omissions in longer independent runs.",
        )
    return out


def compare(blob, independent):
    planned = list(size_windows.cases())
    samples = read_json(blob)
    protocol = grand.protocol(planned)
    streams = grand_check.rows(read_json(independent), protocol)
    check(
        isinstance(samples, list) and len(samples) == len(planned) == 3 and len(streams) == 12,
        "incomplete volume or independent branch tests",
    )
    results = [
        challenge(sample, plan, streams[i : i + 4], protocol["jobs"][i : i + 4])
        for i, sample, plan in zip(range(0, 12, 4), samples, planned, strict=True)
    ]
    return report(
        schema="fchem.n2.size.v1",
        post_reveal=True,
        finite_boxes_only=True,
        numerical_only=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        input_sha256={
            name: hashlib.sha256(data).hexdigest()
            for name, data in (("N2.size.windows.json", blob), ("N2.grand.json", independent))
        },
        reference_sha256={
            k: score.DIAGNOSTICS[k] for k in ("isobar.json", "isobar-test.json", "basis-fluid.json")
        },
        interaction=protocol["interaction"],
        cutoff_A=9,
        cases=results,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("samples", type=Path)
    cli.add_argument("independent", type=Path)
    args = cli.parse_args()
    try:
        print(
            json.dumps(
                compare(args.samples.read_bytes(), args.independent.read_bytes()), allow_nan=False, indent=2
            )
        )
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(
            exc,
            "unresolved nitrogen volume test",
            "Check both raw files, schedules, activity and count support.",
        )
