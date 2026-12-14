#!/usr/bin/env python3
"""Run real recipe-film-history JSON/stdin/ledger checks on an existing binary."""
from pathlib import Path
import runpy
import sys


BASE = runpy.run_path(str(Path(__file__).with_name("recipe_film_migration_process.py")))


def arguments():
    args, masses, source = BASE["arguments"]()
    args += [
        "--history", "--replace-receiver", "top", "0.5", source,
        "--advance", "100", "--change-boundary", "top", "retire used liquid and dry",
    ]
    for name in masses:
        args += ["--evaporating", name, "top", "0.3", "0", "explicit dry-air sink"]
    args += [
        "--end-boundary", "--advance", "100",
        "--change-boundary", "top", "new independently charged exposure",
    ]
    for name in masses:
        args += [
            "--reservoir", name, "top", "external-medium", "1", "0.01", "2", "0.3",
            "explicit new 0.01 kg charge for this bin",
        ]
    args += ["--end-boundary", "--advance", "100"]
    return args, masses, source


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: recipe_film_history_process.py /absolute/path/to/recipe_film_history")
    binary = str(Path(sys.argv[1]).resolve())
    args, masses, source = arguments()
    invoke = BASE["invoke"]
    doc = invoke(binary, args)
    assert doc["schema"] == "fchem.recipe-film-history.v1"
    assert doc["authority"] == "unadmitted" and doc["grants"] == []
    history = doc["history"]
    initial = doc["initial"]
    assert initial["schema"] == "fchem.recipe-film-migration.v1"
    assert history["initial"]["schema"] == "fchem.film-migration.v1"
    assert history["initial"] == initial["film_transport"]
    assert initial["recipe_inventory"]["mobile_inventory"]["source"] == source
    assert initial["recipe_inventory"]["bound_pu"]["batch_mass_g"] == "300"
    assert history["result"]["elapsed"]["lo"] == "400"
    assert [event["kind"] for event in history["events"]] == [
        "advance", "receiver-replacement", "advance", "boundary-change",
        "advance", "boundary-change", "advance",
    ]
    for row in history["result"]["species"]:
        original = float(masses[row["id"]])
        assert abs(row["initial_accounted_mass_kg"] - original) < 1e-14, row
        assert abs(row["wiped_mass_kg"] - original / 3) < 1e-7, row
        assert row["retired_mass_kg"] > 0, row
        assert row["introduced_by_face_kg"] == [0.0, 0.01], row
        assert abs(row["expected_accounted_mass_kg"] - original - 0.01) < 1e-14, row
        assert abs(row["accounted_mass_kg"] - original - 0.01) < 1e-12, row
        assert all(value >= 0 for value in row["cell_masses_kg"]), row
        # The final equal-volume K=2 bath owns only its new explicit charge
        # plus the small residual still in the film after the dry segment.
        assert abs(sum(row["cell_masses_kg"]) - 0.01 / 3) < 1e-7, row

    stdin_args = args.copy()
    stdin_args[stdin_args.index("--recipe") + 1] = "-"
    stdin_doc = invoke(binary, stdin_args, BASE["RECIPE"].read_text(encoding="utf-8"))
    assert stdin_doc["history"]["result"] == history["result"]
    assert stdin_doc["history"]["events"] == history["events"]

    limited = args.copy()
    limited[limited.index("--time-control") + 7] = str(history["result"]["attempted_steps"] - 1)
    refusal = invoke(binary, limited, code=2)
    assert refusal["schema"] == "fchem.refusal.v1" and "history" not in refusal
    help_doc = invoke(binary, ["--help"])
    assert help_doc["schema"] == "fchem.recipe-film-history.help.v1"
    print("recipe_film_history: native JSON, chronology, mass ledgers, stdin and cumulative budget checks passed")


if __name__ == "__main__":
    main()
