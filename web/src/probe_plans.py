"""Replay the public, paired 50 kPa simulations with the BD-554 measurement planner."""
import json
import runpy
import sys
from pathlib import Path

study = runpy.run_path(str(Path(__file__).resolve().parents[2] / "docs/delivery/BD-554/probe_study.py"))
check = study["check"]
PROBE = (1, "probe_center", 60)
REST = (1, "rest_face", 300)


def plans(base, fine):
    for run, cells in ((base, 24), (fine, 48)):
        check(run["colour"] == "Estimated" and run["admitted"] is False and run["grants"] == []
              and run["readings"] is None, "expected unadmitted simulations without observations")
        test = run["base_test"]
        duty = test["protocol"]
        check(run["specimen"] == "PUF-PCM5.0" and run["foil"] == "PUF" and test["cells"] == cells
              and duty["pressure_Pa"] == 50000 and duty["rest_s"] == 300 and duty["cycles"] == 3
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
    test = base["base_test"]
    finer, protocol = study["cycles"]["resolution_grids"](test, test["protocol"], 2)[1]
    check(fine["base_test"] == dict(finer, protocol=protocol), "grid refinement changed the physical test")
    # refinement checks resistance, interface, mixing law and freezing time case by case.
    check(all(base[k] == fine[k] for k in ("study", "layout", "inventory", "compression"))
          and study["refinement"](base, fine) == base["refinement"], "inconsistent grid refinement")
    grids = [([c["gain_J_m2"][2] for c in run["cases"]], study["signals"](run["cases"], run["uniform"]))
             for run in (base, fine)]
    expected = {(use, "probe_center", t) for use in (1, 2) for t in (10, 60, 300)}
    expected.update((use, "rest_face", 300) for use in (1, 2))
    check(all(columns.keys() == expected for _, columns in grids), "unexpected resolved channels")
    error = base["study"]["error_K"]

    def stage(samples, key):
        # Match each history on one grid throughout. For every surviving case,
        # retain both heat predictions even if only one grid matched the readings.
        matches = [study["compatible"](g, c, error, samples)["case_indices"] for g, c in grids]
        plan = study["minimum_samples"](grids, error, matches=matches, after=key)
        keep = sorted(set().union(*matches))
        outcome = study["range_summary"](keep, [g[i] for i in keep for g, _ in grids])
        return dict(**outcome, samples=plan["samples"], opposite_pairs=plan["opposite_pairs"],
                    indistinguishable_pairs=plan["indistinguishable_pairs"], sign_changes=plan["sign_changes"])

    rows = []
    for i in range(len(fine["cases"])):
        readings, stages = [], []
        for key in (PROBE, REST):
            a, b = grids[1][1][key][i]
            readings.append({"use": key[0], "channel": key[1], "time_s": key[2], "candidate_K": a, "uniform_K": b})
            stages.append(stage(readings, key))
        rows.append({"index": i, "readings": readings, "probe": stages[0], "rest": stages[1]})
    return {"colour": "Estimated", "admitted": False, "grants": [], "cases": rows}


if __name__ == "__main__":
    # The caller has verified the notebook SHA-256 before supplying records 4 and 5.
    print(json.dumps(plans(*(json.loads(line) for line in sys.stdin)), allow_nan=False, separators=(",", ":")))
