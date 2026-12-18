"""Blinded bidirectional phase challenge for the original inventory. See ROUTE_HISTORY.md."""

import json
import sys
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_cocrystal as crystal
import route_phases as phases
import route_uncertainty as ledger
from thermal_estimates import DomainError, check, report

ARMS = ("issued", "all_M", "all_T", "isolated")
TIMES = (0, 600, 1800, 3600)
REPEAT = "Complete the fixed holds in both directions with matched independent lots and retain every failed unit."
ASSAY = (
    "Measure dry crystal above seed carryover, both liquids, diffraction, microscopy and heat with joint bounds."
)
# Example equivalence widths on differences, fixed before generating synthetic reads.
WIDTH = {
    k: F(v)
    for k, v in {
        "T_K": "0.10",
        "P_kPa": "0.2",
        "recovered_g": "0.01",
        "water_g": "0.002",
        "crystal_g": "0.02",
        "second_liquid_g": "0.02",
        "x_M": "0.001",
        "x_T": "0.001",
        "x_C": "0.001",
        "work_residual_J": "0.02",
        "heat_J_g": "0.05",
    }.items()
}
STRUCTURE = {"pxrd", "polymorph", "microscopy", "split_assay"}
NO_PHASE_LIMIT = F("0.005")


def digest(x):
    return sha256(trial.encode(x)).hexdigest()


def schedule(bath, nonce):
    """Commit the entire private map. Release the masked sheet separately to the integration reader."""
    check(
        bath in tuple(map(str, trial.TEMPS)) and isinstance(nonce, str) and 16 <= len(nonce) <= 128,
        "invalid bath or randomization nonce",
        REPEAT,
    )
    spec = crystal.challenge()
    request = spec["request"]
    key, sheet = {}, []
    for block in range(1, 4):
        labels = product(ARMS, request["histories"], request["masked_controls"])
        ids = []
        for arm, path, seed in labels:
            uid = digest([nonce, bath, block, arm, path, seed])[:24]
            key[uid] = {"arm": arm, "history": path, "control": seed, "block": block}
            ids.append(uid)
        for uid in sorted(ids, key=lambda x: digest([nonce, "order", x])):
            sheet.append({"slot": len(sheet) + 1, "unit": uid, "sample_seconds": list(TIMES)})
    check(len(key) == 96, "duplicate unit", REPEAT)
    inv = spec["issued_split"]["carrier_fraction"]
    allocations = dict(
        zip(
            ARMS,
            ([inv[k] for k in ("menthol_bed", "thymol_bed")], ["1", "0"], ["0", "1"], ["0", "0"]),
            strict=True,
        )
    )
    protocol = {
        "nonce": nonce,
        "fractions_C": allocations,
        "bath_K": bath,
        "P_kPa": 101,
        "dose": spec["doses"]["original"],
        "seed_g": spec["illustrative_seed_g"],
        "rule": "last two fixed holds",
        "difference_limits": {k: str(v) for k, v in WIDTH.items()},
        "max_undetected_g": str(NO_PHASE_LIMIT),
        "analysis_sha256": sha256(Path(__file__).read_bytes()).hexdigest(),
        "crystal_assignments": list(phases.PXRD),
        "key": key,
        "sheet": sheet,
    }
    return report(scope="illustrative design only", private=protocol, commitment=digest(protocol))


def interval(raw, field):
    check(isinstance(raw, list) and len(raw) == 2, "missing bound on " + field, ASSAY)
    lo, hi = map(crystal.number, raw)
    check(lo <= hi and (field in ("heat_J_g", "work_residual_J") or lo >= 0), "invalid bound on " + field, ASSAY)
    return lo, hi


def check_span(records, ids, names):
    """Require the full difference interval within each margin, even if the bands overlap."""
    for name in sorted(names):
        i = min(range(len(records)), key=lambda j: records[j][name][0])
        j = max(range(len(records)), key=lambda k: records[k][name][1])
        check(
            records[j][name][1] - records[i][name][0] <= WIDTH[name],
            f"{name} equivalence failed for {ids[i]} and {ids[j]}",
            ASSAY,
        )


def read_point(sample, bath):
    check(
        isinstance(sample, dict)
        and set(sample) == set(WIDTH) | STRUCTURE | {"seconds", "censored"}
        and sample["censored"] is False,
        "missing or censored time point",
        ASSAY,
    )
    bands = {k: interval(sample[k], k) for k in WIDTH}
    for k, ref in (("T_K", F(bath)), ("P_kPa", 101), ("recovered_g", 100), ("work_residual_J", 0)):
        check(max(abs(v - ref) for v in bands[k]) <= WIDTH[k], "out of tolerance " + k, REPEAT)
    mole = [bands[k] for k in ("x_M", "x_T", "x_C")]
    check(
        max(v[1] for v in mole) <= 1 and sum(v[0] for v in mole) <= 1 <= sum(v[1] for v in mole),
        "liquid assay cannot close",
        ASSAY,
    )
    check(
        sum(bands[k][1] for k in ("crystal_g", "second_liquid_g", "water_g")) < bands["recovered_g"][0],
        "phase mass exceeds recovered charge",
        ASSAY,
    )
    check(
        sample["pxrd"] in ("none", *phases.PXRD)
        and ledger.identifier(sample["polymorph"])
        and (sample["pxrd"] == "none") == (sample["polymorph"] == "none")
        and sample["microscopy"] in ("clear", "solid", "two_liquids")
        and type(sample["split_assay"]) is bool,
        "unsupported structural observation",
        ASSAY,
    )
    return bands


def classify(sample, bands, seed_max, limit):
    solid, second = bands["crystal_g"], bands["second_liquid_g"]
    phase, image, split = (sample[k] for k in ("pxrd", "microscopy", "split_assay"))
    if (
        solid[0] > max(seed_max, limit)
        and phase != "none"
        and image == "solid"
        and second[0] == 0
        and second[1] <= NO_PHASE_LIMIT
        and not split
    ):
        return phase
    if (
        second[0] > limit
        and image == "two_liquids"
        and split
        and solid[0] == 0
        and solid[1] <= NO_PHASE_LIMIT
        and phase == "none"
    ):
        return "liquid_split"
    if (
        phase == "none"
        and image == "clear"
        and not split
        and solid[0] == second[0] == 0
        and max(solid[1], second[1]) <= NO_PHASE_LIMIT
    ):
        return "below_detection"
    raise DomainError("unresolved phase, seed survival or discordant assays", ASSAY)


def timeline(record, label, protocol):
    check(
        isinstance(record, dict)
        and set(record)
        == {
            "unit",
            "lot",
            "preparation",
            "feed_MTC_g",
            "seed_upper_g",
            "detection_g",
            "samples",
            "approach_from_K",
            "fraction_C",
        }
        and ledger.identifier(record["lot"])
        and ledger.identifier(record["preparation"]),
        "incomplete history",
        REPEAT,
    )
    start = interval(record["approach_from_K"], "approach_from_K")
    bath = F(protocol["bath_K"])
    check(
        (start[0] > bath if label["history"] == "warm_to_cold" else start[1] < bath)
        and record["fraction_C"] == protocol["fractions_C"][label["arm"]],
        "wrong temperature direction or carrier split",
        REPEAT,
    )
    seed = label["control"]
    dose = protocol["dose"]
    expected = dose["seeded_feed_g"][seed] if seed in crystal.SEEDS else dose["total_g"]
    check(record["feed_MTC_g"] == expected, "unmatched charge or seed outside budget", REPEAT)
    seed_max = ledger.number(record["seed_upper_g"])
    check(
        F(protocol["seed_g"]) <= seed_max <= 100 if seed in crystal.SEEDS else seed_max == 0,
        "unbounded seed mass",
        ASSAY,
    )
    limit = ledger.number(record["detection_g"])
    check(0 < limit <= NO_PHASE_LIMIT, "insufficient detection limit", ASSAY)
    samples = record["samples"]
    check(
        isinstance(samples, list)
        and all(isinstance(s, dict) and type(s.get("seconds")) is int for s in samples)
        and [s["seconds"] for s in samples] == list(TIMES),
        "incomplete fixed schedule",
        REPEAT,
    )
    rows = [read_point(s, protocol["bath_K"]) for s in samples]
    for r in rows:
        for k in ("crystal_g", "second_liquid_g"):
            lo, hi = r[k]
            if lo <= limit:
                r[k] = (F(0), max(hi, limit))
    phases = [classify(s, r, seed_max, limit) for s, r in zip(samples[-2:], rows[-2:], strict=True)]
    check(phases[0] == phases[1], "late phase switch", ASSAY)
    phase = phases[-1]
    form = samples[-1]["polymorph"]
    check(form == samples[-2]["polymorph"], "late polymorph switch", ASSAY)
    try:
        check_span(rows[-2:], [str(t) for t in TIMES[-2:]], WIDTH)
    except DomainError as exc:
        # A persistent observed phase still vetoes the product if the heat has not settled.
        return {"phase": phase, "polymorph": form, "unresolved": exc.detail}
    return {"phase": phase, "polymorph": form, "endpoint": {k: list(map(str, v)) for k, v in rows[-1].items()}}


def analyze(plan, data):
    protocol = plan["private"]
    check(
        plan == schedule(protocol["bath_K"], protocol["nonce"])
        and isinstance(data, dict)
        and set(data) == {"origin", "commitment", "records"}
        and data["origin"] in ("synthetic", "observed")
        and data["commitment"] == plan["commitment"]
        and isinstance(data["records"], list),
        "missing or changed protocol commitment",
        REPEAT,
    )
    key = protocol["key"]
    records = data["records"]
    check(
        len(records) == len(key)
        and all(isinstance(r, dict) and ledger.identifier(r.get("unit")) for r in records)
        and {r["unit"] for r in records} == set(key),
        "duplicate, omitted or unassigned unit",
        REPEAT,
    )
    by_id = {r["unit"]: r for r in records}
    results, prep, lots = {}, set(), set()
    for uid, label in key.items():
        r = by_id[uid]
        try:
            item = timeline(r, label, protocol)
        except DomainError as exc:
            item = {"unresolved": exc.detail}
        else:
            check(r["preparation"] not in prep, "reused preparation " + uid, REPEAT)
            prep.add(r["preparation"])
            lots.add(r["lot"])
        results[uid] = item
    veto = [uid for uid, v in results.items() if v.get("phase") not in (None, "below_detection")]
    missing = [uid for uid, v in results.items() if "unresolved" in v]
    refusal = None
    try:
        check(not missing, "unresolved histories " + ",".join(missing), ASSAY)
        check(len(lots) == 1, "unmatched material lots", REPEAT)
        first = next(iter(results.values()))
        for uid, r in results.items():
            check(
                first["phase"] == r["phase"] and first["polymorph"] == r["polymorph"],
                "phase or polymorph disagreement at " + uid,
                ASSAY,
            )
        endpoints = [{k: tuple(map(F, b)) for k, b in r["endpoint"].items()} for r in results.values()]
        check_span(endpoints, list(results), WIDTH.keys() - {"heat_J_g"})
    except DomainError as exc:
        refusal = exc.detail
    return report(
        scope="fixed-duration phase challenge",
        origin=data["origin"],
        bath_K=protocol["bath_K"],
        commitment=plan["commitment"],
        inputs_sha256=digest(data),
        attempted=len(key),
        persistent_units=veto,
        unresolved_units=missing,
        timelines=results,
        agreement_refusal=refusal,
        single_liquid="rejected" if veto else "unresolved" if refusal else "no_detection_within_limits",
    )


def example(plan, phase="below_detection"):
    """Fully fabricated timeline. Values and timings are arithmetic controls, not measurements."""
    check(phase in ("below_detection","liquid_split",*crystal.SOLIDS), "unsupported synthetic phase", ASSAY)
    proto = plan["private"]
    masses = tuple(map(F, proto["dose"]["total_g"]))
    m, t, c = masses
    if phase in crystal.SOLIDS:
        dm, dt = crystal.seed_parts(phase, F(1))
        m, t = m - dm, t - dt
    x = crystal.coordinates(m, t, c)

    def sample(seconds):
        solid = phase in crystal.SOLIDS
        split = phase == "liquid_split"
        values = {
            "T_K": proto["bath_K"],
            "P_kPa": "101",
            "water_g": "0",
            "recovered_g": "100",
            "heat_J_g": "3" if seconds < TIMES[-2] else "4",
            "work_residual_J": "0",
            "x_M": str(x["x_M"]),
            "x_T": str(x["x_T"]),
            "x_C": str(x["z"]),
        }
        return {
            **{k: [v, v] for k, v in values.items()},
            "seconds": seconds,
            "censored": False,
            "crystal_g": ["1", "1"] if solid else ["0", "0.003"],
            "second_liquid_g": ["1", "1"] if split else ["0", "0.003"],
            "pxrd": phase if solid else "none",
            "polymorph": "pattern-1" if solid else "none",
            "split_assay": split,
            "microscopy": "solid" if solid else "two_liquids" if split else "clear",
        }

    records = []
    for uid, label in proto["key"].items():
        seed = label["control"]
        dose = proto["dose"]
        seeded = seed in crystal.SEEDS
        records.append(
            {
                "unit": uid,
                "lot": "illustrative",
                "preparation": "prep-" + uid,
                "approach_from_K": [str(F(proto["bath_K"]) + (5 if label["history"] == "warm_to_cold" else -5))]
                * 2,
                "fraction_C": list(proto["fractions_C"][label["arm"]]),
                "feed_MTC_g": list(dose["seeded_feed_g"][seed] if seeded else dose["total_g"]),
                "seed_upper_g": "0.011" if seeded else "0",
                "detection_g": "0.003",
                "samples": [sample(s) for s in TIMES],
            }
        )
    return {"origin": "synthetic", "commitment": plan["commitment"], "records": records}


def read_json():
    raw = sys.stdin.buffer.read(1048577)
    check(len(raw) <= 1048576, "panel exceeds one MiB", REPEAT)
    try:
        data = json.loads(raw, object_pairs_hook=ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid timeline panel", REPEAT) from exc
    check(isinstance(data, dict), "expected a timeline panel", REPEAT)
    return data


def main():
    check(len(sys.argv) == 3, "expected mode and bath K", REPEAT)
    mode, bath = sys.argv[1:]
    if mode == "--example":
        plan = schedule(bath, "demo-only-not-secret")
        return analyze(plan, example(plan))
    data = read_json()
    check("nonce" in data, "missing private nonce", REPEAT)
    plan = schedule(bath, data["nonce"])
    if mode == "--schedule" and set(data) == {"nonce"}:
        return plan
    if mode == "--masked" and set(data) == {"nonce"}:
        return report(scope="integration reader", commitment=plan["commitment"], sheet=plan["private"]["sheet"])
    check(mode == "--assess" and set(data) == {"nonce", "panel"}, "invalid arguments", REPEAT)
    return analyze(plan, data["panel"])


if __name__ == "__main__":
    trial.run(main)
