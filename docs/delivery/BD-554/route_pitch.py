"""Synthetic fixed-geometry forecast from raw traces at the two coarser pitches."""

import json
import sys
from fractions import Fraction as F
from hashlib import sha256
from itertools import pairwise, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_history as history
import route_stack as stack
import route_trace as trace
from thermal_estimates import DomainError, check, report

SUPPORT = "Record a complete monotone pulse with matched blank, negligible missing tail and bounded clock error."
IMAGE = "Observe a liquid front and a calibrated nonmelting tracer on the same clock at both conductances."
LOCK = "Use four assigned calibration units. Keep both independent quarter-pitch units sealed until prediction."
HYPOTHESES = ("diffusion", "wicking", "through_wall", "partition_storage", "fixed_delay")
# Only the final two cells belong to the independent reveal.
CELLS = tuple((name, g) for name in ("coarse", "half", "quarter") for g in (1, 2))
CLOCK = F(1, 10)


def protocol(nonce):
    register = stack.schedule("281.15", nonce)
    settings = {
        "bath_K": "281.15",
        "register": register["commitment"],
        "zero": "trigger",
        "open_s": "5",
        "clock_radius_s": str(CLOCK),
        "terminal_s": "240",
        "front": "fraction of target distance",
        "tracer": "fraction of nonmelting tracer contrast relaxed",
        "heat": "first attainment of half the corrected 240 s integral",
        "code_sha256": {
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (__file__, trace.__file__, stack.__file__)
        },
    }
    units = {}
    for i, (name, g) in enumerate(CELLS):
        spec = register["arms"][name]
        uid = "pitch36-" + history.digest([nonce, name, g])[:24]
        units[uid] = {
            "stage": "train" if i < 4 else "held",
            "pitch": name,
            "ratio": str(F(stack.STACKS[name], 8)),
            "conductance_ratio": str(g),
            "blank": "blank-" + uid,
            "hardware": history.digest([spec["design_sha256"], "conductance", g]),
        }
    check(len(units) == 6, "colliding assignments", LOCK)
    return report(
        scope="disjoint synthetic devices only",
        settings=settings,
        units=units,
        commitment=history.digest([settings, units]),
    )


def crossing_pair(lower, upper):
    return max(F(0), lower - CLOCK), upper + CLOCK


def image_time(rows):
    if rows is None:
        return None
    check(
        isinstance(rows, list)
        and 2 <= len(rows) <= 256
        and all(isinstance(r, list) and len(r) == 2 for r in rows),
        "incomplete imaging trace",
        IMAGE,
    )
    curve = [tuple(map(trace.number, r)) for r in rows]
    check(
        curve[0] == (0, 0)
        and curve[-1][0] == 240
        and curve[-1][1] <= 1
        and all(a < b and 0 <= u <= v for (a, u), (b, v) in pairwise(curve)),
        "invalid imaging support",
        IMAGE,
    )
    # Bracket without assuming linear front propagation between frames.
    for (a, u), (b, v) in pairwise(curve):
        if u < F(1, 2) <= v:
            return crossing_pair(a, b)
    return None


def heat_time(record, integrated):
    # Matched offset and a single multiplicative calibration cancel from the normalized integral.
    cal = record["calibration"]
    check(
        all(trace.number(v) == 0 for k, v in cal.items() if k != "common_gain")
        and trace.band(record["activation_s"]) == (0, 0),
        "unsupported asynchronous power",
        SUPPORT,
    )
    for w in record["budgets"].values():
        check(
            all(trace.band(w[k]) == (0, 0) for k in ("leak_in_J", "wall_storage_J", "work_in_J"))
            and all(
                trace.number(w[k]) == 0
                for k in ("response_device_J", "response_blank_J", "tail_device_J", "tail_blank_J")
            ),
            "unresolved energy or missing tail",
            SUPPORT,
        )
    window = integrated["windows"]["terminal"]
    check(F(window["cutoff_s"]) == 240, "different observation horizon", SUPPORT)
    base = F(window["differential"]["baseline_W"])
    knots = [
        (t, p - b - base)
        for t, p, b in (tuple(map(trace.number, r)) for r in record["samples_s_W_W"])
        if 0 <= t <= 240
    ]
    check(
        len(knots) >= 3
        and knots[0][0] == 0
        and knots[-1] == (240, 0)
        and all(p >= 0 for _, p in knots)
        and any(t == 5 for t, _ in knots)
        and all(p == 0 for t, p in knots if t <= 5),
        "censored, nonmonotone or pre-opening integral",
        SUPPORT,
    )
    t, q = zip(*knots, strict=True)
    area = trace.primitive(t, q)
    target = area(240) / 2
    check(target > 0 and 2 * target == F(window["differential"]["center_J"]), "no closed positive pulse", SUPPORT)
    lo, hi = F(5), F(240)
    while hi - lo > F(1, 1000):
        mid = (lo + hi) / 2
        if area(mid) >= target:
            hi = mid
        else:
            lo = mid
    return crossing_pair(lo, hi)


def observations(plan, stage, rows):
    expected = {k: v for k, v in plan["units"].items() if v["stage"] == stage}
    check(isinstance(rows, dict) and rows.keys() == expected.keys(), "unassigned or missing pitch", LOCK)
    result = {}
    for uid, spec in expected.items():
        raw = rows[uid]
        check(
            isinstance(raw, dict)
            and set(raw) == {"trace", "front", "tracer", "opened_s"}
            and raw["opened_s"] == plan["settings"]["open_s"],
            "postprocessed feature or unmatched trigger",
            LOCK,
        )
        data = raw["trace"]
        output = trace.integrate(data)
        check(
            data["origin"] == "synthetic"
            and data["device"] == uid
            and data["blank"] == spec["blank"]
            and data["hardware"] == spec["hardware"]
            and data["active_g"] == ["100"] * 2
            and data["dead_g"] == ["30"] * 2,
            "unmatched device or blank",
            LOCK,
        )
        bounds = heat_time(data, output)
        item = {
            "heat_s": trace.strings(bounds),
            "Q60_J": output["windows"]["60"]["corrected_heat_J"],
            "Q240_J": output["windows"]["terminal"]["corrected_heat_J"],
            "record_sha256": history.digest(raw),
        }
        for k in ("front", "tracer"):
            interval = image_time(raw[k])
            item[k + "_s"] = trace.strings(interval) if interval else None
        result[uid] = item
    check(common_heat(result), "terminal heat differs between units", SUPPORT)
    return result


def common_heat(features):
    return max(F(r["Q240_J"][0]) for r in features.values()) <= min(F(r["Q240_J"][1]) for r in features.values())


def factor(model, spec):
    r, g = F(spec["ratio"]), F(spec["conductance_ratio"])
    return {
        "diffusion": r * r,
        "wicking": r * r,
        "through_wall": 1 / g,
        "partition_storage": 1 / (r * g),
        "fixed_delay": F(1),
    }[model]


def fit(plan, features, model):
    # Intersect the scale intervals of all four training cells. No least-squares fallback.
    lower, upper = [], []
    for uid, row in features.items():
        lo, hi = map(F, row["heat_s"])
        multiplier = factor(model, plan["units"][uid])
        lower.append((lo - 5) / multiplier)
        upper.append((hi - 5) / multiplier)
    a, b = max(0, max(lower)), min(upper)
    if a > b:
        return None
    return {
        uid: trace.strings(5 + x * factor(model, v) for x in (a, b))
        for uid, v in plan["units"].items()
        if v["stage"] == "held"
    }


def freeze(nonce, training):
    plan = protocol(nonce)
    features = observations(plan, "train", training)
    predictions = {m: fit(plan, features, m) for m in HYPOTHESES}
    return report(
        scope="synthetic univariate timing limits only",
        protocol_sha256=plan["commitment"],
        features=features,
        predicted_s=predictions,
        commitment=history.digest([plan["commitment"], features, predictions]),
    )


def coherent(plan, features, model, field=None):
    """Test fixed timing ratios across all pairs. Never update the fitted scale on a release."""
    limits = []
    for uid, row in features.items():
        for name in ("heat_s", field):
            if name and row[name] is not None:
                lo, hi = map(F, row[name])
                limits.append((max(0, lo - 5), hi - 5, factor(model, plan["units"][uid])))
    return all(lo * g <= hi * f for (lo, _, f), (_, hi, g) in product(limits, repeat=2))


def score(nonce, training, commitment, release):
    frozen = freeze(nonce, training)
    check(commitment == frozen["commitment"], "changed forecast", LOCK)
    plan = protocol(nonce)
    actual = observations(plan, "held", release)
    panel = {**frozen["features"], **actual}
    check(common_heat(panel), "held heat is not matched", SUPPORT)
    matches = [k for k, p in frozen["predicted_s"].items() if p and coherent(plan, panel, k)]
    compatible = matches.copy()
    unknown = []
    for model, field in (("diffusion", "tracer_s"), ("wicking", "front_s")):
        if model not in matches:
            continue
        if not coherent(plan, panel, model, field):
            compatible.remove(model)
        elif any(row[field] is None for row in panel.values()):
            unknown.append(model)
    return report(
        scope="compatibility with specified synthetic timing signatures only",
        commitment=commitment,
        observed=actual,
        heat_only=matches,
        compatible=compatible,
        missing_or_censored=unknown,
        release_sha256=history.digest(release),
        unresolved=DomainError("no unique timing signature", IMAGE).detail
        if len(compatible) != 1 or unknown
        else None,
        physical_use=DomainError("mechanism unverified", IMAGE).detail,
    )


def main():
    raw = sys.stdin.buffer.read(2097153)
    check(len(sys.argv) == 1 and len(raw) <= 2097152, "expected one private pitch panel", LOCK)
    try:
        args = json.loads(raw, object_pairs_hook=history.ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid pitch panel", LOCK) from exc
    check(isinstance(args, dict), "missing pitch panel", LOCK)
    if set(args) == {"nonce"}:
        return protocol(**args)
    if set(args) == {"nonce", "training"}:
        return freeze(**args)
    check(set(args) == {"nonce", "training", "commitment", "release"}, "unlocked pitch release", LOCK)
    return score(**args)


if __name__ == "__main__":
    trial.run(main)
