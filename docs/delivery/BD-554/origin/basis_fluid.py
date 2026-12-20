"""Did an approximate closure capture the same change as the finite nitrogen boxes?"""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import matched_fluid as protocol
import populations
import score
import windows
from study import check, read_json, refusal, report

FIELDS = ("pressure_Pa", "low_mol_L", "high_mol_L", "enthalpy_gap_J_mol")
T = protocol.TEMP


def samples(raw):
    check(isinstance(raw, dict) and isinstance(raw.get("systems"), list), "missing systems")
    header = {k: v for k, v in raw.items() if k != "systems"}
    # Distinguish false from zero even in nested protocol records.
    check(
        json.dumps(header, sort_keys=True) == json.dumps(protocol.header(), sort_keys=True), "wrong protocol"
    )
    for system, (identity, pair, _, jobs) in zip(raw["systems"], protocol.cases(), strict=True):
        check(
            isinstance(system, dict) and {k: v for k, v in system.items() if k != "rows"} == identity,
            "wrong basis, seed set or interaction",
        )
        blocks = populations.validated_blocks(system["rows"], protocol.LENGTHS, jobs)
        yield identity, blocks, pair


def resolved(box):
    trials = [box["primary"], *box["seed_runs"], *box["chronological_halves"]]
    return (
        all(e["resolved"] for e in trials) and box["jackknife_resolved_count"] == 2 * windows.PARAMS["blocks"]
    )


def closure(pair):
    state = fluid.sat(pair, T)
    return {
        "pressure_Pa": state["pressure_Pa"],
        "low_mol_L": state["vapor_mol_L"],
        "high_mol_L": state["liquid_mol_L"],
        "enthalpy_gap_J_mol": state["heat_J_mol"],
        "B2_cm3_mol": pair.state(T).b2 / fluid.MOLAR,
    }


def contrast(tz, qz, key):
    simulated = float(qz["primary"][key] - tz["primary"][key])
    predicted = float(qz["closure"][key] - tz["closure"][key])
    se = math.hypot(tz["block_SE"][key], qz["block_SE"][key])
    limit = max(3 * se, 0.10 * abs(simulated))
    significant = resolved(tz) and resolved(qz) and abs(simulated) > 3 * se
    return {
        "simulation": simulated,
        "SE": se,
        "closure": predicted,
        "mismatch": predicted - simulated,
        "limit": limit,
        "resolved": significant,
        "reproduced": significant and predicted * simulated > 0 and abs(predicted - simulated) <= limit,
    }


def diagnose(blob):
    systems = {}
    for identity, blocks, pair in samples(read_json(blob)):
        (length,) = protocol.LENGTHS
        box = populations.summarize(length, blocks[length], temp=T)
        box["closure"] = closure(pair)
        box["grid_sha256"] = identity["grid_sha256"]
        box["all_peaks_resolved"] = resolved(box)
        systems[identity["basis"]] = box
    tests = {key: contrast(systems["TZ"], systems["QZ"], key) for key in FIELDS}
    result = report(
        schema="fchem.n2.basis-fluid.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        finite_boxes_only=True,
        temperature_K=T,
        cutoff_A=protocol.KNOTS[-1],
        bond_sha256=score.DIAGNOSTICS["bond.json"],
        parent_sha256=score.FROZEN["N2"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        systems=systems,
        QZ_minus_TZ=tests,
    )
    if not all(row["resolved"] for row in tests.values()):
        result.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="unresolved peak or change in a finite box",
            fix="Inspect peak contrast and extend independent count samples for the unresolved changes.",
        )
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(diagnose(args.samples.read_bytes()), allow_nan=False, indent=2))
    except (OSError, TypeError, ArithmeticError, IndexError, KeyError, ValueError, RuntimeError) as exc:
        refusal(
            exc, "unresolved basis comparison", "Check the interaction digests, seeds and population windows."
        )
