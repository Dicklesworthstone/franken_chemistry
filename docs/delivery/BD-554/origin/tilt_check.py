"""Score the sealed tilt predictions without refitting. Keep both radii and every miss."""

import hashlib
import sys
from math import fsum
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import tilt
import tilt_radial
import triple_check
from study import check, read_json, refusal, report

METHODS = ("dz_K", "pooled_K", "polar_K", "radial_K")


def judge(rows, methods, limits, method):
    """Use only the other twists in the pointwise tests and all nine poses for angular tests."""
    stats = methods[method]
    check(
        len(rows) == 9 and sum(not x["anchor"] for x in rows) == 6 and len(stats["shell"]) == 6,
        "incomplete angular or temperature comparison",
    )
    mae = stats["mae_K"]
    fraction = limits["fraction_of_each_mae"]
    tests = {
        "negative": all(x["actual_K"] < 0 for x in rows if not x["anchor"]),
        "absolute": mae <= limits["mae_K"],
        "unchanged": mae <= fraction * methods["dz_K"]["mae_K"],
        "maximum": stats["max_K"] <= limits["max_K"],
        "mean": abs(stats["mean_error_K"]) <= limits["mean_K"],
        "shell": all(
            x["relative_error"] is not None and x["relative_error"] <= limits["relative_shell"]
            for x in stats["shell"]
        ),
    }
    if method == "polar_K":
        tests["pooled"] = mae <= fraction * methods["pooled_K"]["mae_K"]
    return tests


def compare(cfg, values, predictions, radial, radius):
    rows = []
    for p, old in zip(predictions["rows"], radial["rows"], strict=True):
        check((p["pose"], p["r_A"]) == (old["pose"], old["r_A"]), "misaligned predictions")
        if p["r_A"] == radius:
            u = values["tz", p["pose"] - 1, radius]
            rows.append({**p, "radial_K": old["radial_K"], "interaction_K": u, "actual_K": u[3] - u[2]})
    targets = [x for x in rows if not x["anchor"]]
    check([x["pose"] for x in targets] == [1, 3, 4, 6, 7, 9], "incomplete target poses")
    angles = cfg["orientations"]

    def mean(key):
        return fsum(x[key] * a[3] for x, a in zip(rows, angles, strict=True))

    direct = mean("actual_K")
    methods = {}
    for method in METHODS:
        errors = [abs(x[method] - x["actual_K"]) for x in targets]
        changes = triple_check.shell(
            [{**x, "forecast_K": x[method]} for x in rows], angles, cfg["T_K"], radius
        )
        shell = []
        for point in changes:
            estimate, actual = point["using_DZ"], point["using_TZ"]
            shell.append(
                {
                    "T_K": point["T_K"],
                    "estimate": estimate,
                    "direct": actual,
                    "relative_error": abs((estimate - actual) / actual) if actual else None,
                }
            )
        methods[method] = {
            "mae_K": fsum(errors) / len(targets),
            "max_K": max(errors),
            "mean_K": mean(method),
            "mean_error_K": mean(method) - direct,
            "shell": shell,
        }
    check(
        abs(methods["pooled_K"]["mean_K"] - methods["polar_K"]["mean_K"]) < 1e-12,
        "weighted offsets disagree",
    )
    tests = judge(rows, methods, cfg["limits"], "polar_K")
    extra = judge(rows, methods, cfg["limits"], "radial_K")
    anchor_errors = [x["radial_K"] - x["actual_K"] for x in rows if x["anchor"]]
    return {
        "r_A": radius,
        "rows": rows,
        "direct_mean_K": direct,
        "methods": methods,
        "tests": tests,
        "passed": all(tests.values()),
        "radial": {
            "anchor_errors_K": anchor_errors,
            "tests": extra,
            "passed": all(extra.values()),
        },
    }


def evaluate(raw, sealed):
    plan = tilt.protocol()
    data, predictions = read_json(raw), read_json(sealed)
    values, controls = triple_check.recover_jobs(data, plan, tilt.LOCK, tilt.SCHEMA)
    check(
        data["predictions_sha256"] == hashlib.sha256(sealed).hexdigest()
        and sealed == tilt.encode(tilt.forecast(plan, data["rows"][2:8])),
        "predictions disagree with the six anchors",
    )
    good = all(controls["checks"].values())
    radial = score.load_diagnostic(tilt_radial.LOCK)
    check(radial == tilt_radial.design(), "changed radial forecast")
    radii = [compare(plan, values, predictions, radial, r) for r in plan["radii_A"]] if good else []
    return report(
        schema="fchem.h2.tilt-score.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        lock=data["lock"],
        radial_sha256=score.DIAGNOSTICS[tilt_radial.LOCK],
        predictions_sha256=data["predictions_sha256"],
        input_sha256=hashlib.sha256(raw).hexdigest(),
        controls=controls,
        usable=good,
        shell_unit="cm3/(mol A)",
        radii=radii,
        passed=all(r["passed"] for r in radii) if good else None,
        radial_passed=all(r["radial"]["passed"] for r in radii) if good else None,
    )


def archived():
    root = Path(__file__).resolve().parent / "diagnostics"
    result = score.load_diagnostic(tilt.SCORE)
    check(
        result["input_sha256"] == score.DIAGNOSTICS[tilt.RAW]
        and result["predictions_sha256"] == score.DIAGNOSTICS[tilt.PREDICTIONS]
        and result == evaluate((root / tilt.RAW).read_bytes(), (root / tilt.PREDICTIONS).read_bytes()),
        "changed tilt analysis",
    )
    return result


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 3, "supply raw results and sealed predictions")
        result = evaluate(Path(sys.argv[1]).read_bytes(), Path(sys.argv[2]).read_bytes())
        sys.stdout.buffer.write(tilt.encode(result))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "cannot score tilt transfer", "Check the two original files and frozen inputs.")
