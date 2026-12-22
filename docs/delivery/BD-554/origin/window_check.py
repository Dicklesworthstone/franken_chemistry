"""Score the finite-support quantum response using paired block differences throughout."""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coupled
import exterior_gas as gas
import score
import tilt
import window_paths as paths
from study import check, number, refusal, report


def statistics(blocks, limits):
    check(blocks.shape == (8, 3) and np.isfinite(blocks).all(), "incomplete paired block statistic")
    last = coupled.summary(blocks[:, 2] - blocks[:, 1])
    return {
        **coupled.summary(blocks[:, 2]),
        "slice_means": blocks.mean(axis=0).tolist(),
        "last": {**last, "within": abs(last["mean"]) + limits["SE"] * last["SE"] <= limits["slices"]},
    }


def screen(stat, direction, threshold, limits):
    """The sampling margin is strict. The step tolerance includes equality."""
    check(direction in (-1, 1), "unknown response direction")
    margin = direction * (stat["mean"] - threshold) - limits["SE"] * stat["SE"]
    return {
        "margin": margin,
        "step": stat["last"]["within"],
        "passed": bool(margin > 0 and stat["last"]["within"]),
    }


def screens(t, method, stats, limits):
    tests = {"negative_total": screen(stats["total"], -1, 0.0, limits)}
    if t == 100 and method == "scaled":
        tests["weaker"] = screen(stats["quantum_minus_classical"], 1, limits["weakening"], limits)
    if t in (100, 400):
        for key in ("inner", "outer"):
            tests["negative_" + key] = screen(stats[key], -1, 0.0, limits)
        tests["ordering"] = screen(stats["outer_minus_inner"], -1 if t == 100 else 1, 0.0, limits)
    return tests


def bands(x):
    """Form contrasts before computing an SE, including both parts of the outer contribution."""
    terms = dict(zip(paths.BANDS, np.moveaxis(x, -1, 0), strict=True))
    terms["outer"] = terms["near"] + terms["far"]
    terms["total"] = x.sum(axis=-1)
    terms["outer_minus_inner"] = terms["outer"] - terms["inner"]
    return terms


def array(values, shape):
    x = np.asarray(values, dtype=object)
    check(x.shape == shape and all(map(number, x.flat)), "invalid response shape or nonnumeric block value")
    return x.astype(float)


def inspect_blocks(blocks, limits):
    shapes = {"parts": (3, 3, 4), "whole": (3, 3), "direct": (4,), "anchor": (5,)}
    check(len(blocks) == 8 and all(set(b) == set(shapes) for b in blocks), "missing path blocks")
    data = {k: array([b[k] for b in blocks], (8, *shape)) for k, shape in shapes.items()}
    parts, whole, direct, anchor = (data[k] for k in shapes)
    error = max(
        np.max(abs(parts.sum(axis=-1) - whole)),
        np.max(abs(direct.sum(axis=1) - anchor.sum(axis=1))),
    )
    check(
        error <= limits["closure"],
        "the perturbation was lost or counted twice",
        "Restore all four simultaneous changes, including paths anchored outside the perturbed range.",
    )
    return parts, direct, anchor, float(error)


def summarize(t, method, classical, blocks, limits):
    parts, direct, anchor, error = inspect_blocks(blocks, limits)
    shifts, tests = {}, {}
    for j, scenario in enumerate(paths.SCENARIOS):
        c = np.array([classical[key][scenario] for key in paths.BANDS])
        raw = parts[:, j, :, :] + c
        paired = bands(raw)
        paired["quantum_minus_classical"] = parts[:, j].sum(axis=-1)
        stats = {k: statistics(x, limits) for k, x in paired.items()}
        shifts[scenario] = {"classical": {k: float(v) for k, v in bands(c).items()}, "quantum": stats}
        if scenario == "signed":
            tests = screens(t, method, stats, limits)
            control = bands(raw[:, -1])
    # Both raw estimators use signed rotor weights. They omit the single-slice control.
    direct_terms, by_anchor = bands(direct), bands(anchor[:, :4])
    diagnostic = {
        key: {
            "direct": coupled.summary(x),
            "direct_minus_controlled": coupled.summary(x - control[key]),
            "anchor": coupled.summary(by_anchor[key]),
            "anchor_minus_direct": coupled.summary(by_anchor[key] - x),
        }
        for key, x in direct_terms.items()
    }
    return {
        "scenarios": shifts,
        "tests": tests,
        "raw64": diagnostic,
        "anchor_outside": coupled.summary(anchor[:, 4]),
        "max_block_error": error,
    }


def analyze(raw, plan, previous, classical):
    header = report(
        schema="fchem.h2.window-blocks.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[paths.LOCK],
        unit=plan["unit"],
    )
    check(
        set(raw) == {*header, "rows"}
        and all(type(raw[k]) is type(v) and raw[k] == v for k, v in header.items())
        and [r["T_K"] for r in raw["rows"]] == plan["T_K"]
        and [r["T_K"] for r in previous["rows"]] == [r["T_K"] for r in classical["rows"]] == plan["T_K"],
        "changed quantum window metadata or temperatures",
    )
    limits = plan["limits"]
    rows = []
    counts = {}
    for row, ref, gas_row in zip(raw["rows"], previous["rows"], classical["rows"], strict=True):
        t = row["T_K"]
        check(
            set(row) == {"T_K", "controls", "max_batch_error", "blocks"}
            and type(t) is int
            and set(row["controls"]) == set(row["blocks"]) == set(paths.MODELS)
            and number(row["max_batch_error"])
            and 0 <= row["max_batch_error"] <= limits["closure"],
            "wrong references or unresolved batch closure",
        )
        result = {"T_K": t}
        for model, key in paths.MODELS.items():
            base = array(row["controls"][model], (8, 3))
            baseline_error = float(np.max(abs(base - ref["blocks"][key])))
            check(
                baseline_error < limits["baseline"] and set(row["blocks"][model]) == set(gas.METHODS),
                "changed reference blocks or missing method",
            )
            result[model] = {"baseline_error": baseline_error}
            for method in gas.METHODS:
                summary = summarize(
                    t, method, gas_row[model][method]["bands"], row["blocks"][model][method], limits
                )
                for name, test in summary["tests"].items():
                    count = counts.setdefault(name, {"tested": 0, "passed": 0})
                    count["tested"] += 1
                    count["passed"] += int(test["passed"])
                result[model][method] = summary
        rows.append(result)
    return report(
        schema="fchem.h2.window-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in (paths.LOCK, paths.RAW, *paths.SOURCES)},
        scope="Finite perturbation of each slice. Common shifts are sensitivity cases only.",
        unit=plan["unit"],
        control_values=len(rows) * len(paths.MODELS) * plan["blocks"] * len(plan["slices"]),
        max_batch_error=max(row["max_batch_error"] for row in raw["rows"]),
        pose_forecast_passed=classical["pose_forecast_passed"],
        tests=counts,
        passed=all(c["passed"] == c["tested"] for c in counts.values()),
        rows=rows,
    )


def evaluate():
    return analyze(
        score.load_diagnostic(paths.RAW),
        paths.protocol(),
        score.hydrogen_excitation()[2],
        score.load_diagnostic(gas.ARCHIVE),
    )


def archived():
    saved = score.load_diagnostic(paths.SCORE)
    check(
        tilt.encode(saved) == tilt.encode(evaluate()),
        "stored quantum window result differs from the paired score",
        "Verify the original lock, classical terms, raw blocks and step tests.",
    )
    return saved


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 1, "use only the pinned window blocks")
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "unresolved paired blocks", "Check the pinned paired streams and band definitions.")
