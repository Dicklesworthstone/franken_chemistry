"""Predict fluid coexistence from the quantum surface, before experimental lookup."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import surface
from study import check, number, read_json, refusal, report


def model(raw, method=1, stop=None, linear=False, order=16):
    fix = "Regenerate the entire unmodified dimer grid."
    check(
        isinstance(raw, dict)
        and isinstance(raw.get("grid"), str)
        and {
            "molecule",
            "schema",
            "basis",
            "methods",
            "r_A",
            "admitted",
            "grants",
            "colour",
            "bond_A",
            "curves",
            "pyscf",
        }
        <= raw.keys(),
        "incomplete pair record",
        fix,
    )
    surface.species(raw["molecule"])
    grid = raw["grid"]
    check(grid in surface.GRIDS, "unknown quadrature")
    basis, n, m = surface.GRIDS[grid]
    check(
        raw["schema"] == "fchem.pair.v1"
        and raw["basis"] == basis
        and type(raw.get("frozen_core_per_N")) is int
        and raw["frozen_core_per_N"] == 1
        and raw.get("writes_to_chemdb") is False
        and isinstance(raw["pyscf"], str)
        and raw["pyscf"].strip()
        and raw["methods"] == ["DF-RHF", "frozen-core DF-MP2"]
        and raw["r_A"] == list(surface.RADII)
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["colour"] == "Estimated"
        and number(raw["bond_A"])
        and 0.701 < raw["bond_A"] < 1.799
        and isinstance(raw["curves"], list)
        and len(raw["curves"]) == n * (n + 1) * m // 2,
        "surface method or coverage mismatch",
        fix,
    )
    check(
        type(method) is int and method in (0, 1) and type(linear) is bool,
        "unknown electronic method or attraction rule",
        fix,
    )
    for row in raw["curves"]:
        check(
            isinstance(row, dict)
            and isinstance(row.get("orientation"), list)
            and len(row["orientation"]) == 4
            and all(map(number, row["orientation"]))
            and isinstance(row.get("energies_K"), list)
            and len(row["energies_K"]) == len(surface.RADII)
            and all(
                isinstance(pair, list) and len(pair) == 2 and all(map(number, pair))
                for pair in row["energies_K"]
            ),
            "missing or invalid pair samples",
            fix,
        )
    angles = np.array([c["orientation"] for c in raw["curves"]])
    expected = np.array(list(surface.orientations(n, m)))
    check(
        angles.shape == expected.shape and np.allclose(angles, expected, rtol=0, atol=1e-13),
        "orientation mismatch",
        "Recompute the specified rotational quadrature.",
    )
    u = np.array([c["energies_K"] for c in raw["curves"]])
    check(u.shape == (len(angles), len(surface.RADII), 2) and np.isfinite(u).all(), "missing pair samples")
    return fluid.PairFluid(raw["r_A"][:stop], u[:, :stop, method], angles[:, -1], linear=linear, order=order)


def solve(pair, floor=30):
    critical = fluid.critical(pair, low=floor)
    result = {
        "B2_cm3_mol": {str(t): pair.state(t).b2 / fluid.MOLAR for t in (100, 150, 200, 250, 300, 400)},
        "critical": None,
        "normal": None,
        "coexistence": [],
    }
    if critical is None:
        result.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause=f"No subcritical loop detected on the {floor} to 600 K scan.",
            fix="Examine the attractive pair energies and resolve the critical interval.",
        )
        return result
    tc = critical.t
    result["critical"] = {
        "T_K": tc,
        "pressure_Pa": critical.pascals(fluid.ETA_C),
        "mol_L": 1000 * fluid.MOLAR * fluid.ETA_C / critical.volume,
    }
    result["normal"] = fluid.boiling(pair, tc)
    result["coexistence"] = [fluid.sat(pair, tc * f) for f in (0.70, 0.80, 0.90, 0.95, 0.99)]
    if result["normal"] is None:
        result.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="No 1 atm crossing in range.",
            fix="Check whether atmospheric pressure lies below critical pressure.",
        )
    return result


def forecast(files):
    return from_blobs(file.read_bytes() for file in files)


def from_blobs(blobs):
    estimates, hashes, lengths = {}, {}, {}
    source = None
    for blob in blobs:
        raw = read_json(blob)
        pair = model(raw)
        identity = (raw["molecule"], raw["pyscf"])
        if source is None:
            source = identity
        check(
            identity == source,
            "mixed graph or electronic implementations across grids",
            "Use one graph export and PySCF version for the entire calculation.",
        )
        length = lengths.setdefault(raw["basis"], raw["bond_A"])
        check(
            abs(length - raw["bond_A"]) <= 1e-6,
            "inconsistent geometry at the same basis",
            "Recompute all same-basis pose grids at one optimized bond.",
        )
        floor = 8 if surface.species(raw["molecule"]) == "H" else 30
        grid = raw["grid"]
        check(grid not in hashes, "repeated surface")
        hashes[grid] = hashlib.sha256(blob).hexdigest()
        estimates[grid] = solve(pair, floor)
        if grid == "primary":
            estimates["hf"] = solve(model(raw, method=0), floor)
            estimates["linear_attraction"] = solve(model(raw, linear=True), floor)
            estimates["cutoff_9A"] = solve(model(raw, stop=-2), floor)
            estimates["quadrature_32"] = solve(model(raw, order=32), floor)
    check("primary" in estimates, "missing primary grid")
    return report(
        schema="fchem.fluid.v1",
        input_sha256=hashes,
        predictions=estimates,
        writes_to_chemdb=False,
        independent_custody=False,
        classical_rigid=True,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("surfaces", nargs="+", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(forecast(args.surfaces), sort_keys=True, indent=2, allow_nan=False))
    except (ValueError, KeyError, TypeError, IndexError, OSError, ArithmeticError, RuntimeError) as error:
        refusal(
            error,
            "invalid surface or unresolved equilibrium",
            "Inspect the file paths, graph, electronic energies and coexistence residuals.",
        )
