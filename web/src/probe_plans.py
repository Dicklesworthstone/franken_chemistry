"""Replay the public, paired 50 kPa simulations with the BD-554 measurement planner."""
import json
import runpy
import sys
from pathlib import Path

REPLAY = Path(__file__).resolve().parents[2] / "docs/delivery/BD-554/probe_replay.py"
PROBE = (1, "probe_center", 60)
REST = (1, "rest_face", 300)
THREE = [PROBE, REST, (2, "probe_center", 300)]
FIVE = sorted([*THREE, (1, "probe_center", 10), (2, "probe_center", 60)])


def check(condition, message):
    if not condition:
        raise ValueError(message)


def plans(base, fine):
    for run, cells in ((base, 24), (fine, 48)):
        check(run["colour"] == "Estimated" and run["admitted"] is False and run["grants"] == []
              and run["readings"] is None, "expected unadmitted simulations without observations")
        test = run["base_test"]
        duty = test["protocol"]
        check(run["specimen"] == "PUF-PCM5.0" and run["foil"] == "PUF" and test["cells"] == cells
              and duty["pressure_Pa"] == 50000 and duty["rest_s"] == 300 and duty["cycles"] == 3
              and duty["contact_resistance"] == .005 and min(run["study"]["face_grid_m2K_W"]) == .03
              and max(run["study"]["face_grid_m2K_W"]) == .04
              and test["times_s"] == [0, 1, 10, 60, 300] and run["study"]["error_K"] == .01
              and len(run["cases"]) == 132, "unexpected foam protocol")
        # signals() reads by column position. Check the clock on every article,
        # including the control, before taking the first row's times as labels.
        for article in (*run["cases"], *run["uniform"]):
            for contact in article["contacts"][:2]:
                check(contact["rest_s"] == duty["rest_s"]
                      and [p["time_s"] for p in contact["trace"]] == test["times_s"][1:],
                      "misaligned probe sampling times")
        for case in run["cases"]:
            i = case["uniform_index"]
            check(type(i) is int and 0 <= i < len(run["uniform"]), "invalid uniform control")
            control = run["uniform"][i]
            check(len(case["contacts"]) == len(control["contacts"]) == len(case["gain_J_m2"]) == 3
                  and case["gain_J_m2"][2] == case["contacts"][2]["front_J_m2"] - control["contacts"][2]["front_J_m2"],
                  "inconsistent third-contact gain")
    # Reject malformed records before importing the numerical solver.
    replay = runpy.run_path(str(REPLAY))
    study = replay["study"]
    test = base["base_test"]
    finer, protocol = study["cycles"]["resolution_grids"](test, test["protocol"], 2)[1]
    check(fine["base_test"] == dict(finer, protocol=protocol), "grid refinement changed the physical test")
    # refinement checks resistance, interface, mixing law and freezing time case by case.
    check(all(base[k] == fine[k] for k in ("study", "layout", "inventory", "compression"))
          and study["refinement"](base, fine) == base["refinement"], "inconsistent grid refinement")
    # After matching grids, also verify the two alternatives named on the page.
    check({c["interface_m2K_W"] for c in base["cases"]} == {0, .01}, "unexpected buried interface")
    grids = [([c["gain_J_m2"][2] for c in run["cases"]], study["signals"](run["cases"], run["uniform"]))
             for run in (base, fine)]
    expected = {(use, "probe_center", t) for use in (1, 2) for t in (10, 60, 300)}
    expected.update((use, "rest_face", 300) for use in (1, 2))
    check(all(columns.keys() == expected for _, columns in grids), "unexpected resolved channels")
    error = base["study"]["error_K"]
    model = replay["segment_model"](base, grids)

    def compare(keys, offset=0):
        result = replay["compare_schedule"](model, keys, offset)
        for method in ("points", "between"):
            counts = result[method]["counts"]
            check(not counts["no_fit"] and not counts["incorrect"],
                  "revisit the display for missing fits or incorrect calls")
        return result

    # Each stage uses only observations available by that point. Longer
    # schedules below are alternatives chosen before starting the experiment.
    early = [compare([PROBE]), compare([PROBE, REST])]

    # For this one pair of grids the remaining schedule depends only on
    # the last sample and the surviving histories on each grid separately.
    schedules_by_history = {}

    def stage(samples, key):
        # Match each history on one grid throughout. For every surviving case,
        # retain both heat predictions even if only one grid matched the readings.
        matches = [study["compatible"](g, c, error, samples)["case_indices"] for g, c in grids]
        history = key, tuple(tuple(indices) for indices in matches)
        if history not in schedules_by_history:
            schedules_by_history[history] = study["minimum_samples"](grids, error, matches=matches, after=key)
        plan = schedules_by_history[history]
        keep = sorted(set().union(*matches))
        outcome = study["range_summary"](keep, [g[i] for i in keep for g, _ in grids])
        return dict(**outcome, samples=[s.copy() for s in plan["samples"]], opposite_pairs=plan["opposite_pairs"],
                    indistinguishable_pairs=plan["indistinguishable_pairs"], sign_changes=plan["sign_changes"].copy())

    rows = []
    for i in range(len(fine["cases"])):
        readings, stages = [], []
        for key in (PROBE, REST):
            a, b = grids[1][1][key][i]
            readings.append({"use": key[0], "channel": key[1], "time_s": key[2], "candidate_K": a, "uniform_K": b})
            plan = stage(readings, key)
            replayed = early[len(stages)]["cases"][i]
            check(plan["last_use"] == replayed["points"]["last_use"]
                  and [plan["minimum_gain_J_m2"], plan["maximum_gain_J_m2"]] == replayed["points"]["gain_range_J_m2"],
                  "sampled heat range changed during continuous replay")
            stages.append(dict(**plan, between=replayed["between"]))
        rows.append({"index": i, "readings": readings, "probe": stages[0], "rest": stages[1]})
    schedules = [{"free": compare(keys), "stable": compare(keys, .008)}
                 for keys in (THREE, FIVE, sorted(expected))]
    for assumption in ("free", "stable"):
        five, full = (s[assumption]["cases"] for s in schedules[1:])
        check(all(a["between"]["last_use"] == b["between"]["last_use"] for a, b in zip(five, full, strict=True)),
              "revisit the five-pair schedule")
    # Export the very columns and adjacent cases used above. No third-contact
    # thermometer channel enters the fit. Its heat is a target on each grid.
    keys = sorted(expected)
    replay_inputs = {
        "protocol": {"specimen": base["specimen"], "profile": base["study"]["profile"],
                     "pressure_Pa": test["protocol"]["pressure_Pa"], "contact_s": test["times_s"][-1],
                     "rest_s": test["protocol"]["rest_s"]},
        "archive_sha256": replay["SHA256"],
        "channels": schedules[-1]["free"]["samples"],
        "pairs": model.pairs,
        "resistance_m2K_W": [c["face_resistance_m2K_W"] for c in base["cases"]],
        "interface_m2K_W": [c["interface_m2K_W"] for c in base["cases"]],
        "uniform_face_m2K_W": test["protocol"]["contact_resistance"],
        "grids": [{
            "gain_J_m2": gains,
            "pairs_K": [columns[key] for key in keys],
            "front_J_m2": [[c["contacts"][2]["front_J_m2"],
                            run["uniform"][c["uniform_index"]]["contacts"][2]["front_J_m2"]]
                           for c in run["cases"]],
        } for run, (gains, columns) in zip((base, fine), grids, strict=True)],
    }
    return {"colour": "Estimated", "admitted": False, "grants": [], "cases": rows,
            "schedules": schedules, "error_K": error, "replay": replay_inputs}


if __name__ == "__main__":
    # The caller has verified the notebook SHA-256 before supplying records 4 and 5.
    print(json.dumps(plans(*(json.loads(line) for line in sys.stdin)), allow_nan=False, separators=(",", ":")))
