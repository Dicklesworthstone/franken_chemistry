#!/usr/bin/env python3
"""Run real migrant_film process regressions against an explicitly built binary.

Example, from the repository root after building the native example:
  python3 annex/fchem-durability/tests/migrant_film_history_process.py \
      --bin annex/target/debug/examples/migrant_film --work-dir /path/to/retained-test-output

Only Python's standard library is used. Each run keeps a newly created input
directory under --work-dir so failures are reproducible; no files are deleted.
This is process/JSON validation, not an alternative chemistry implementation.
"""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
import subprocess
import tempfile


SPECIES = ("acid", "alcohol", "ester", "water")
SCHEMA = "fchem.migrant-film-history.v1"
INITIAL_SCHEMA = "fchem.migrant-film.v1"


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def finite_number(text: str) -> float:
    value = float(text)
    require(math.isfinite(value), f"non-finite JSON number: {text}")
    return value


def reject_constant(text: str) -> None:
    raise AssertionError(f"non-standard JSON constant: {text}")


def unique_object(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON object key: {key}")
        result[key] = value
    return result


def read_records(stdout: str) -> list[dict]:
    require(stdout.endswith("\n"), "the native command must terminate its JSONL output")
    records = [
        json.loads(
            line,
            parse_float=finite_number,
            parse_constant=reject_constant,
            object_pairs_hook=unique_object,
        )
        for line in stdout.splitlines()
    ]
    require(bool(records), "the native command emitted no records")
    require(all(isinstance(record, dict) for record in records), "JSONL records must be objects")
    return records


def stable_records(records: list[dict]) -> list[dict]:
    """Compare scientific/provenance data, retaining independent runtime telemetry."""
    stable = []
    for record in records:
        row = dict(record)
        if row.get("schema") == "fchem.migrant-ledger.result.v1":
            for name in ("ts", "elapsed_ms"):
                value = row[name]
                require(type(value) is int and value >= 0, f"invalid ledger telemetry {name}: {value!r}")
                del row[name]
        stable.append(row)
    return stable


def drying(source: str = "remove liquid and start drying") -> str:
    rows = [
        f"evaporating | {species} | top | 0 | 1/1000000 | 0 | illustrative | dry boundary"
        for species in SPECIES
    ]
    return "\n".join([f"change-boundary | top | {source}", *rows, "end-boundary"])


class NativeRunner:
    def __init__(self, binary: Path, directory: Path, ledger: str, transport: str):
        self.binary = binary
        self.directory = directory
        self.ledger = ledger
        self.transport = transport
        self.count = 0

    def document(self, duration: str, actions: str | None = None) -> str:
        initial = self.transport.replace("duration | 3600", f"duration | {duration}")
        return initial if actions is None else f"{initial}\nhistory\n{actions}\n"

    def run(
        self,
        name: str,
        text: str,
        *,
        mode: str = "files",
        expected_code: int = 0,
    ) -> tuple[str, list[dict]]:
        self.count += 1
        prefix = self.directory / f"{self.count:02d}-{name}"
        ledger_path = prefix.with_suffix(".ledger")
        transport_path = prefix.with_suffix(".transport")
        ledger_path.write_text(self.ledger, encoding="utf-8")
        transport_path.write_text(text, encoding="utf-8")
        stdin = None
        ledger_arg, transport_arg = str(ledger_path), str(transport_path)
        if mode == "transport-stdin":
            transport_arg, stdin = "-", text
        elif mode == "ledger-stdin":
            ledger_arg, stdin = "-", self.ledger
        else:
            require(mode == "files", f"unsupported test input mode: {mode}")
        result = subprocess.run(
            [str(self.binary), "--ledger", ledger_arg, "--transport", transport_arg],
            input=stdin,
            capture_output=True,
            encoding="utf-8",
            timeout=60,
            check=False,
        )
        prefix.with_suffix(".stdout.jsonl").write_text(result.stdout, encoding="utf-8")
        prefix.with_suffix(".stderr.txt").write_text(result.stderr, encoding="utf-8")
        require(
            result.returncode == expected_code,
            f"{name}: expected exit {expected_code}, got {result.returncode}; "
            f"inspect {prefix}.stdout.jsonl and {prefix}.stderr.txt",
        )
        require(not result.stderr, f"{name}: unexpected stderr: {result.stderr}")
        return result.stdout, read_records(result.stdout)

    def refused(self, name: str, text: str, reason: str, *, initial_solved: bool) -> None:
        _, records = self.run(name, text, expected_code=2)
        last = records[-1]
        require(last["outcome"] == "refused", f"{name}: no final refusal record")
        require(last["refusal"]["code"].startswith("FCHEM-"), f"{name}: untyped refusal")
        require(reason in last["refusal"]["reason"], f"{name}: unexpected reason: {last}")
        require(last["transport_document"] == text, f"{name}: refused input did not round-trip through JSON")
        require(not any(row["schema"] == SCHEMA for row in records), f"{name}: accepted history leaked")
        solved = [
            row for row in records
            if row["schema"] == INITIAL_SCHEMA and row["outcome"] == "accepted"
        ]
        require(len(solved) == int(initial_solved), f"{name}: unexpected initial solve")


def verify_history(records: list[dict], source: str) -> None:
    finals = [row for row in records if row["schema"] == SCHEMA]
    require(len(finals) == 1 and finals[0] is records[-1], "exactly one final history record is required")
    final = finals[0]
    require(final["outcome"] == "accepted", "history was not accepted")
    require(final["authority"] == "unadmitted" and final["grants"] == [], "transport granted authority")
    require(final["colour"] == "Estimated", "numerical history lost its Estimated qualification")
    payload = final["payload"]
    require(payload["checkpoint_steps"] == 2, "exact reaction checkpoint steps changed")
    require(payload["water_species"] == "water", "water identity changed")
    require(payload["elapsed_s"] == "3", "physical exposure time is wrong")
    require(payload["unchanged_charge_moles"] == "0", "charge changed")
    require(payload["all_source_uncertainty_propagated"] is False, "scenario overstates uncertainty propagation")
    require(payload["attempted_steps"] <= payload["max_attempts"], "cumulative attempt limit was reset")
    events = payload["events"]
    require(
        [event["kind"] for event in events]
        == ["advance", "receiver-replacement", "advance", "boundary-change", "advance"],
        "history actions were reordered, dropped or duplicated",
    )
    require(events[0]["start_time_s"] == "0" and events[0]["duration_s"] == "1", "initial advance is missing")
    require(events[1]["time_s"] == "1" and events[1]["fraction"] == "1/2", "rinse timing/fraction changed")
    require(events[1]["source"] == source, "quoted/backslash/unicode source did not round-trip through JSON")
    require(events[2]["start_time_s"] == "1", "second wet segment restarts from zero time")
    require(events[3]["time_s"] == "2", "dry boundary was applied at the wrong time")
    require(events[4]["start_time_s"] == "2", "dry segment restarts from zero time")
    require(payload["introduced"] == [], "a clean carrier or zero ambient introduced molecules")
    require(len(payload["retired"]) == 4, "old liquid compartments were lost")
    require(all(row["location"] == "medium" and row["event_index"] == 3 for row in payload["retired"]), "retired liquid was relabelled as vapour")

    balance = {row["species"]: row for row in payload["numerical_species_balance"]}
    require(len(balance) == 4 and balance["water"]["initial_mol"] == "3/10000", "water inventory was duplicated or reset")
    require(balance["acid"]["initial_mol"] == "1/5000", "the earlier exact acid wipe was omitted")
    for row in balance.values():
        require(row["introduced_mol"] == "0" and row["expected_mol"] == row["initial_mol"], "closed history creates or destroys declared species")
        require(row["relative_error"] <= 1e-12, "species balance exceeds its declared tolerance")
    for row in payload["numerical_element_balance"]:
        require(row["introduced_mol"] == "0" and row["relative_error"] <= 1e-12, "atom balance failed")
    states = {row["id"]: row for row in payload["species"]}
    require(set(states) == set(SPECIES), "mobile species set changed")
    require(states["water"]["wiped_by_face_mol"][1] > 0, "rinse did not retain removed water")
    require(states["water"]["top_mol"] > 0, "dry exposure did not produce vapour")
    for species, state in states.items():
        require(all(value >= 0 for value in state["cell_amounts_mol"]), "negative film amount")
        require(math.isclose(sum(state["cell_amounts_mol"]), state["bulk_mol"], rel_tol=1e-12, abs_tol=1e-15), "cell profile and bulk disagree")
        advances = [next(row for row in event["species"] if row["id"] == species) for event in events if event["kind"] == "advance"]
        for face in (0, 1):
            require(
                math.isclose(
                    sum(row["face_net_transfers_mol"][face] for row in advances),
                    state["face_net_transfers_mol"][face],
                    rel_tol=1e-12,
                    abs_tol=1e-15,
                ),
                "continuation discarded or duplicated an earlier segment flux",
            )


def regressions(runner: NativeRunner) -> None:
    source = 'rinse "batch" \\ tank Ω'
    actions = f"replace-receiver | top | 1/2 | {source}\nadvance | 1\n{drying()}\nadvance | 1"
    document = runner.document("1", actions)
    _, records = runner.run("wet-rinse-dry", document)
    verify_history(records, source)
    for mode in ("ledger-stdin", "transport-stdin"):
        _, mode_records = runner.run(mode, document, mode=mode)
        require(stable_records(mode_records) == stable_records(records), f"{mode}: file/stdin scientific records differ")

    _, original = runner.run("original-no-history", runner.document("1"))
    require(original[-1]["schema"] == INITIAL_SCHEMA, "old no-history command changed its last schema")
    require(not any(row["schema"] == SCHEMA for row in original), "no-history input adds a history record")
    require(stable_records(original[:-1]) == stable_records(records[:-2]), "continuation altered exact ledger/checkpoint records")
    require(
        any(row["species"] == "acid" and row["location"] == "wipe" and row["amount"] == "1/20000" for row in records[-2]["payload"]["retained"]),
        "the original exact wipe was lost",
    )

    charges = "\n".join(
        f"partition | {species} | top | medium | 1/10000 | "
        f"{'1/100000' if species == 'water' else '0'} | 1 | 1/1000000 | illustrative | new carrier charge"
        for species in SPECIES
    )
    _, charged = runner.run("new-water-charge", runner.document("0", f"change-boundary | top | wet again\n{charges}\nend-boundary\nadvance | 0"))
    payload = charged[-1]["payload"]
    water = next(row for row in payload["numerical_species_balance"] if row["species"] == "water")
    require((water["initial_mol"], water["introduced_mol"], water["expected_mol"]) == ("3/10000", "1/100000", "31/100000"), "new receiver charge lacks exact accounting")
    require(payload["introduced"] == [{"species": "water", "face": "top", "location": "medium", "amount_mol": "1/100000", "source": "new carrier charge", "event_index": 1}], "new material receipt is missing or inexact")

    for name, actions, reason in (
        ("unclosed", "change-boundary | top | missing end\nsealed | water | top | card", "missing end-boundary"),
        ("nested", "change-boundary | top | outer\nchange-boundary | top | inner\nend-boundary", "expected a sealed, sink, partition or evaporating face row"),
        ("duplicate-species", "change-boundary | top | duplicate\nsealed | water | top | first\nsealed | water | top | second\nend-boundary", "same species twice"),
        ("contradictory-face", "change-boundary | top | wrong face\nsealed | water | substrate | card\nend-boundary", "only its declared face"),
    ):
        runner.refused(name, runner.document("1", actions), reason, initial_solved=False)
    runner.refused("incomplete-map", runner.document("0", "change-boundary | top | incomplete\nsealed | water | top | card\nend-boundary"), "exactly one boundary for every existing species", initial_solved=True)
    runner.refused("invalid-fraction", runner.document("0", "replace-receiver | top | 11/10 | impossible fraction"), "fraction in [0,1]", initial_solved=True)
    for name, control_source in (("tab-source", "tab\tinside"), ("bell-source", "bell\x07inside")):
        runner.refused(name, runner.document("0", f"replace-receiver | top | 1/2 | {control_source}"), "non-control source or identity text", initial_solved=True)
    runner.refused("dry-then-rinse", runner.document("0", drying() + "\nreplace-receiver | top | 1/2 | impossible rinse"), "history action 2 refused", initial_solved=True)
    budget = runner.document("1/100000000", "advance | 1/100000000").replace("1e-12 | 100000", "1e-12 | 4")
    runner.refused("shared-budget", budget, "budget", initial_solved=True)
    runner.refused("too-many-actions", runner.document("0", "advance | 0\n" * 128), "at most 128 actions", initial_solved=False)
    stale = runner.document("0", "advance | 0").replace("mobile | water | uniform | 3/10000", "mobile | water | uniform | 1/10000")
    runner.refused("stale-checkpoint", stale, "bulk amount", initial_solved=False)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", type=Path, required=True, help="already built native migrant_film executable")
    parser.add_argument("--work-dir", type=Path, required=True, help="parent for a new retained test input directory")
    args = parser.parse_args()
    binary = args.bin.resolve()
    require(binary.is_file(), f"native executable does not exist: {binary}")
    args.work_dir.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix="migrant-film-history-", dir=args.work_dir.resolve()))
    print(f"Retaining process regression inputs and outputs in {directory}", flush=True)
    fixtures = Path(__file__).resolve().parents[1] / "examples" / "inputs"
    runner = NativeRunner(
        binary,
        directory,
        (fixtures / "hydrolysis.ledger").read_text(encoding="utf-8"),
        (fixtures / "hydrolysis-film.transport").read_text(encoding="utf-8"),
    )
    regressions(runner)
    print(f"Passed {runner.count} native CLI invocations, including strict JSONL and file/stdin equivalence.")


if __name__ == "__main__":
    main()
