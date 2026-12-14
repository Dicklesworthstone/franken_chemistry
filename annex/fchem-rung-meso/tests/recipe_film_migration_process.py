#!/usr/bin/env python3
"""Native JSON checks: pass the compiled recipe_film_migration executable.

This runner invokes an existing binary; it installs nothing and does not build.
All numeric fixtures and their expected values are synthetic.
"""
from fractions import Fraction
import json
from pathlib import Path
import subprocess
import sys


CRATE = Path(__file__).resolve().parents[1]
RECIPE = CRATE / "tests/data/recipe-network-migration/illustrative-ratio.toml"


def arguments():
    source = 'synthetic source with "quotes", a \\ slash and unicode μ'
    args = [
        "--film-basis", "retained-batch", "initial complete physical batch",
        "--inventory-source", source, "--select-nominals",
        "--conversion", "1", "1", "illustrative", "original chemical conversion",
        "--scission", "1/4", "1/4", "illustrative", "uniform independent bond deletion",
        "--scission-model", "uniform-independent-ab",
        "--functionality", "polyol", "3", "synthetic A3",
        "--functionality", "isocyanate", "3", "synthetic B3",
        "--diffusion-semantics", "fick-mutual", "polymer", "mass-per-current-volume",
    ]
    for slot, name in (("polyol", "polyol-sol"), ("isocyanate", "isocyanate-sol")):
        args += [
            "--network-bin", slot, "3", name, "0.1", "0.1", "illustrative", source,
            "--bin-support", name, "290", "310", "0", "1", "dry", source,
            "--bin-assumption", name, "precursor-attribution pseudobin", "nonreacting passive transport",
        ]
    args += [
        "--bound-pu", "--recipe", str(RECIPE), "--batch-g", "300",
        "--residual-water-g", "0", "0", "illustrative", "explicitly dry",
        "--film", "--area-m2", "1", "--thickness-m", "1", "--cells", "8",
        "--temperature-k", "300", "--state", "dry", "--geometry-source", source,
        "--fixed-domain", "1", "1", "1", "0", "nonswelling control",
        "--time-s", "100", "--time-control", "0.01", "0.1", "1e-10", "1e-5", "1e-12", "1e-12", "100000",
    ]
    iso = Fraction(6600, 11221) * Fraction(42017, 218)
    scale = Fraction(300) / (100 + iso)
    masses = {name: parts * scale / 27000 for name, parts in (
        ("polyol-sol", Fraction(100)), ("isocyanate-sol", iso)
    )}
    for name, mass in masses.items():
        args += [
            "--select", name, str(mass), "0.1", "explicit exact sol realization",
            "--stable-gamma", name, "1", "1", "illustrative", "positive stability support",
            "--sealed", name, "substrate", "impermeable substrate",
            "--reservoir", name, "top", "external-medium", "1", "0", "2", "0.3", source,
        ]
    return args, masses, source


def invoke(binary, args, text=None, code=0):
    result = subprocess.run(
        [binary, *args], input=text, text=True, capture_output=True, timeout=60, check=False
    )
    assert result.returncode == code, (result.returncode, result.stdout, result.stderr)
    lines = result.stdout.splitlines()
    assert len(lines) == 1, result.stdout
    def reject_constant(value):
        raise AssertionError(f"nonfinite JSON constant: {value}")
    obj = json.loads(lines[0], parse_constant=reject_constant)
    assert obj["ok"] is (code == 0), obj
    return obj


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: recipe_film_migration_process.py /absolute/path/to/recipe_film_migration")
    binary = str(Path(sys.argv[1]).resolve())
    args, masses, source = arguments()
    doc = invoke(binary, args)
    assert doc["schema"] == "fchem.recipe-film-migration.v1"
    assert doc["authority"] == "unadmitted" and doc["grants"] == []
    recipe = doc["recipe_inventory"]
    assert recipe["mobile_inventory"]["source"] == source
    assert recipe["bound_pu"]["batch_mass_g"] == "300"
    transport = doc["film_transport"]
    assert transport["inputs"]["film_mass"]["lo"] == "3/10"
    for row in transport["result"]["species"]:
        total = float(masses[row["id"]])
        remaining = sum(row["final_cell_masses_kg"])
        assert abs(remaining - total / 3) < 2e-8, row
        assert abs(remaining + row["top_mass_kg"] - total) < 1e-13, row

    stdin_args = args.copy()
    stdin_args[stdin_args.index("--recipe") + 1] = "-"
    from_stdin = invoke(binary, stdin_args, RECIPE.read_text(encoding="utf-8"))
    assert from_stdin["film_transport"]["result"]["species"] == transport["result"]["species"]
    assert from_stdin["recipe_inventory"]["bound_pu"]["expected_formulation"] == recipe["bound_pu"]["expected_formulation"]

    invalid = args + ["--film-mass-kg", "0.3"]
    refusal = invoke(binary, invalid, code=2)
    assert refusal["schema"] == "fchem.refusal.v1" and "recipe_inventory" not in refusal
    limited = args.copy()
    limited[limited.index("--time-control") + 7] = "1"
    invoke(binary, limited, code=2)
    help_doc = invoke(binary, ["--help"])
    assert help_doc["schema"] == "fchem.recipe-film-migration.help.v1"
    print("recipe_film_migration: native JSON, equilibrium, stdin and refusal checks passed")


if __name__ == "__main__":
    main()
