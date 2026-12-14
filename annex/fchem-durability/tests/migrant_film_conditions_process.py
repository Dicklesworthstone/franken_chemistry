#!/usr/bin/env python3
"""Exercise retained molar temperature/D histories through the native command.

Build migrant_film first, then supply --bin and --work-dir. All authored inputs
and outputs are retained. This runner checks actual JSONL and physical ledger
relationships; it does not implement another diffusion solver.
"""

from __future__ import annotations

import argparse
from fractions import Fraction
from pathlib import Path
import tempfile

from migrant_film_history_process import (
    INITIAL_SCHEMA, SCHEMA, SPECIES, NativeRunner, exchange, near, require, stable_records,
)

STATE = "post-hydrolysis-fixed-film"
PREMISE = "synthetic imposed uniform temperature with fixed geometry and no swelling or advection"
HOT_D = {
    "acid": "1/2500000000000",
    "alcohol": "1/250000000000",
    "ester": "1/25000000000000",
    "water": "1/125000000000",
}


def retained(*, sink: bool = False, partition: str = "1") -> str:
    rows = []
    for species in SPECIES:
        rows.append(f"keep-sealed | {species} | substrate | same impermeable backing")
        if sink:
            rows.append(f"keep-sink | {species} | top | same absorbing contact")
        else:
            rows.append(f"retain-partition | {species} | top | {partition} | 1/1000000 | illustrative | explicit retained-contact coefficients")
    return "\n".join(rows)


def conditions(temperature: str, source: str, *, partition: str = "1") -> str:
    return "\n".join([
        f"change-conditions | {temperature} | {source} | {PREMISE}",
        retained(partition=partition), "end-conditions",
    ])


def transport(temperature: str, source: str, *, sink: bool = False, zero: bool = False) -> str:
    rows = [f"change-transport | {temperature} | {source} | {PREMISE}"]
    for species in SPECIES:
        d = "0" if zero else HOT_D[species]
        rows.append(
            f"phase-diffusion | {species} | fick-mutual | polymer | moles-per-current-volume | {d} | {d} | {d} | "
            f"320 | 340 | 0 | 100 | {STATE} | illustrative | independent hot D for {species} | "
            "constant over the complete selected hot T/c/state domain | explicit hot realization"
        )
        rows.append(f"phase-gamma | {species} | 1 | 2 | illustrative | stable hot support for {species}")
    rows.extend([retained(sink=sink), "end-transport"])
    return "\n".join(rows)


def sinks(text: str) -> str:
    rows = []
    for line in text.splitlines():
        if line.startswith("partition | "):
            species = line.split("|")[1].strip()
            line = f"sink | {species} | top | medium | 0 | synthetic absorbing receiver"
        rows.append(line)
    return "\n".join(rows) + "\n"


def payloads(records: list[dict]) -> tuple[dict, dict]:
    original = [row for row in records if row["schema"] == INITIAL_SCHEMA]
    current = [row for row in records if row["schema"] == SCHEMA]
    require(len(original) == len(current) == 1, "one initial and one continuing transport record required")
    require(current[0] is records[-1], "continuing record must be final")
    for record in (original[0], current[0]):
        require(record["outcome"] == "accepted", "history unexpectedly refused")
        require(record["colour"] == "Estimated", "a numerical phase must remain Estimated")
        require(record["authority"] == "unadmitted" and record["grants"] == [], "a new phase grants no authority")
    return original[0]["payload"], current[0]["payload"]


def verify_conservation(payload: dict) -> None:
    require(payload["checkpoint_steps"] == 2 and payload["water_species"] == "water", "original reaction checkpoint changed")
    require(payload["unchanged_charge_moles"] == "0", "temperature changed charge")
    require(payload["all_source_uncertainty_propagated"] is False, "selected cards overstate uncertainty propagation")
    require(payload["max_amount_balance_relative_error"] <= 1e-12, "molecular inventory fails conservation")
    require(payload["max_node_balance_relative_error"] <= 1e-12, "profile/flux conservation fails")
    require(payload["attempted_steps"] <= payload["max_attempts"], "shared work limit was exceeded")
    for row in payload["numerical_species_balance"]:
        require(Fraction(row["expected_mol"]) == Fraction(row["initial_mol"]) + Fraction(row["introduced_mol"]), "exact species totals do not add")
        near(row["final_mol"], float(Fraction(row["expected_mol"])), "physical species disappeared after a phase change")
        require(row["relative_error"] <= 1e-12, "species conservation exceeds tolerance")
    for row in payload["numerical_element_balance"]:
        require(Fraction(row["expected_mol"]) == Fraction(row["initial_mol"]) + Fraction(row["introduced_mol"]), "exact atom totals do not add")
        near(row["final_mol"], float(Fraction(row["expected_mol"])), "an element/isotope disappeared after a phase change")
        require(row["relative_error"] <= 1e-12, "element conservation exceeds tolerance")
    attempts = sum(
        row["attempted_steps"]
        for event in payload["events"] if event["kind"] == "advance"
        for row in event["species"]
    )
    require(payload["attempted_steps"] == attempts, "an instantaneous phase reset or spent solver work")


def verify_no_instantaneous_transport(initial: dict, final: dict) -> None:
    before = {row["id"]: row for row in initial["species"]}
    after = {row["id"]: row for row in final["species"]}
    require(set(before) == set(after) == set(SPECIES), "phase changed molecular identities")
    for species in SPECIES:
        a, b = before[species], after[species]
        require(a["top_mol"] > 0.0, "control must have an evolved nonempty receiver")
        require(b["cell_amounts_mol"] == a["final_cell_amounts_mol"], "instantaneous phase reset or changed the evolved profile")
        for name in ("bulk_mol", "substrate_mol", "top_mol", "face_net_transfers_mol"):
            require(b[name] == a[name], f"instantaneous phase changes {name}")
        for name in ("wiped_by_face_mol", "retired_by_face_mol", "introduced_by_face_mol"):
            require(b[name] == [0, 0], "retained receiver was silently replaced or recharged")
        for name in ("reservoir", "volume_m3", "initial_mol"):
            require(b["active_top"][name] == a["top"][name], "historical receiver identity/charge changed")
    require(final["retired"] == final["introduced"] == [], "phase books an undeclared receiver operation")
    require(final["elapsed_s"] == initial["duration_s"], "instantaneous phase advances time")
    verify_conservation(final)


def regressions(runner: NativeRunner) -> None:
    source = 'hot card "batch" \\ temperature Ω'
    text = runner.document("60", conditions("310", source, partition="2"))
    text = text.replace("| 300 | 300 | 0 | 100 |", "| 290 | 310 | 0 | 100 |")
    _, records = runner.run("retained-conditions", text)
    initial, final = payloads(records)
    verify_no_instantaneous_transport(initial, final)
    event = final["events"][-1]
    require(event["kind"] == "conditions-change", "missing conditions receipt")
    require(event["time_s"] == "60" and event["previous_temperature_k"] == "300" and event["temperature_k"] == "310", "condition time/temperature changed")
    require(event["source"] == source and event["fixed_geometry_premise"] == PREMISE, "source or fixed-mesh premise lost")
    require(event["previous_transport"] is None and event["transport"] is None, "conditions inferred a new D law")
    original = {row["id"]: row for row in initial["species"]}
    active = {row["id"]: row for row in final["species"]}
    for species in SPECIES:
        require(event["previous_boundaries"][species] == [original[species]["substrate"], original[species]["top"]], "old boundary evidence is missing")
        require(event["boundaries"][species] == [active[species]["active_substrate"], active[species]["active_top"]], "new boundary evidence is incomplete")
        require(active[species]["active_top"]["partition_reservoir_over_film"]["selected"] == "2", "partition coefficient did not change")
    for mode in ("ledger-stdin", "transport-stdin"):
        _, alternative = runner.run("conditions-" + mode, text, mode=mode)
        require(stable_records(alternative) == stable_records(records), "file/stdin phase records differ")

    text = runner.document("60", transport("330", source))
    _, records = runner.run("retained-new-transport", text)
    initial, final = payloads(records)
    verify_no_instantaneous_transport(initial, final)
    event = final["events"][-1]
    require(event["kind"] == "transport-change" and event["source"] == source, "new transport lacks its event/source")
    require(final["active_conditions"]["temperature_k"] == "330" and final["active_conditions"]["state"] == STATE, "active physical context changed")
    require(final["active_conditions"]["transport"] == event["transport"], "active phase differs from its receipt")
    for species, phase in event["transport"].items():
        require(phase["selected_d_m2_s"] == HOT_D[species], "explicit D selection changed")
        require(phase["selection_source"] == "explicit hot realization", "selection source omitted")
        require(phase["diffusion"]["state"] == STATE, "new card material state omitted")
        require(phase["diffusion"]["support"]["source"] == f"independent hot D for {species}", "new sourced D support omitted")
        require((phase["gamma"]["lo"], phase["gamma"]["hi"]) == ("1", "2"), "full Gamma support collapsed")
        old_d = Fraction(event["previous_transport"][species]["selected_d_m2_s"])
        require(Fraction(phase["selected_d_m2_s"]) == old_d * 4, "previous active D was lost")
    verify_conservation(final)

    _, phased = runner.run("integrated-diffusion-time", sinks(runner.document("60", transport("330", "independent hot card", sink=True) + "\nadvance | 60")))
    _, reference = runner.run("independent-time-control", sinks(runner.document("300", "advance | 0")))
    _, final = payloads(phased)
    _, expected = payloads(reference)
    require(final["elapsed_s"] == "120", "changing D reinterpreted physical time")
    for a, b in zip(final["species"], expected["species"]):
        require(a["id"] == b["id"], "phase permuted identities")
        for av, bv in zip(a["cell_amounts_mol"] + [a["top_mol"]], b["cell_amounts_mol"] + [b["top_mol"]]):
            require(abs(av - bv) <= 2e-11, "D1*t1+D2*t2 does not match the independent diffusion-time control")
    verify_conservation(final)

    hot = transport("330", "new hot card")
    _, domain_records = runner.run("current-card-upper-edge", runner.document("0", hot + "\n" + conditions("340", "within active support")))
    _, domain_final = payloads(domain_records)
    require(domain_final["active_conditions"]["temperature_k"] == "340", "active card cannot continue to its domain edge")
    runner.refused("old-card-cannot-heat", runner.document("0", conditions("330", "outside original support")), "T/c/state", initial_solved=True)
    runner.refused("old-card-cannot-return", runner.document("0", hot + "\n" + conditions("300", "outside active support")), "T/c/state", initial_solved=True)
    runner.refused("wrong-phase-state", runner.document("0", hot.replace(STATE, "different-state")), "T/c/state", initial_solved=True)
    charged = exchange("1", "9/1000", "explicit supplied water") + "\n" + conditions("300", "new partition on retained charge", partition="1/10")
    runner.refused("charged-receiver-domain", runner.document("0", charged), "T/c/state", initial_solved=True)
    stale = runner.document("0", hot).replace("mobile | water | uniform | 3/10000", "mobile | water | uniform | 1/10000")
    runner.refused("stale-exact-checkpoint", stale, "bulk amount", initial_solved=False)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", type=Path, required=True)
    parser.add_argument("--work-dir", type=Path, required=True)
    args = parser.parse_args()
    binary = args.bin.resolve()
    require(binary.is_file(), f"native executable missing: {binary}")
    args.work_dir.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix="migrant-film-conditions-", dir=args.work_dir.resolve()))
    print(f"Retaining process inputs and outputs in {directory}", flush=True)
    fixtures = Path(__file__).resolve().parents[1] / "examples" / "inputs"
    runner = NativeRunner(binary, directory, (fixtures / "hydrolysis.ledger").read_text(), (fixtures / "hydrolysis-film.transport").read_text())
    regressions(runner)
    print(f"Passed {runner.count} native CLI invocations with strict JSONL, retained-state, source and conservation checks.")


if __name__ == "__main__":
    main()
