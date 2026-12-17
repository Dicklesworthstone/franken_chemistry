"""Post-reveal inverse pressure test. No heat-capacity readings enter these calculations."""
import sys
from decimal import Decimal
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_curvature as curvature
from solvent_density import study
from thermal_estimates import check, report
from thermal_recheck import calorimetry_recheck, single_exceptions


def _panel(args, cells, rounding):
    xs, ts, ps = [sorted(set(axis)) for axis in zip(*cells)]
    check(cells.keys() == set(product(xs, ts, ps)), "incomplete density grid")

    def band(x, t, p):
        d, u = cells[x, t, p]
        if rounding:
            check(d*10 % 1 == 0, "changed density resolution")
            u = Decimal("0.05")
        return [float(d-u), float(d+u)]

    profiles = [{"x_first": float(x), "isobars": [
        {"pressure_Pa": p, "density_kg_m3": [band(x, t, p) for t in ts]} for p in ps]} for x in xs]
    return {"pair": args["pair"], "molar_mass_g_mol": args["molar_mass_g_mol"], "T_K": list(map(float, ts)),
            "profiles": profiles}


def recheck(data):
    study.locked(data, curvature.INPUTS)
    results = {}
    for solvent, group in data.items():
        cells = {}
        for grid in group.values():
            for profile in grid["profiles"]:
                for row in profile["isobars"]:
                    for t, band in zip(grid["T_K"], row["density_kg_m3"], strict=True):
                        key = profile["x_first"], t, row["pressure_Pa"]
                        a, b = (Decimal(str(v)) for v in band)
                        cell = (a+b)/2, (b-a)/2
                        check(cells.setdefault(key, cell) == cell, "different shared densities")
        args = next(iter(group.values()))
        rounded = _panel(args, cells, True)
        results[solvent] = {
            "reported": calorimetry_recheck(**_panel(args, cells, False)),
            "rounding": calorimetry_recheck(**rounded),
            "shared": calorimetry_recheck(**rounded, shared_offset_kg_m3=.65),
            "integration_001": calorimetry_recheck(**rounded, shared_offset_kg_m3=.65,
                                                   quadrature_error_J_mol_K=.001),
            "integration_010": calorimetry_recheck(**rounded, quadrature_error_J_mol_K=.01),
        }
    return report(studies=results, inputs=curvature.INPUTS,
                  basis="Exposed density knots only. Reported bands or closed nearest-tenth bins. "
                        "An offset from a printed center is relative to the original calibration.")


def density_cells(doc, solvent):
    # The standard projection verifies the species, units, method and axis
    # order. Also inspect the isotherms and pressures outside that projection.
    number, order, owner = curvature.DENSITY[solvent]
    g, = (g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == number)
    prop, = g["Property"]
    rows = {}
    for row in g["NumValues"]:
        v, = row["PropertyValue"]
        check(v["nPropDigits"] == 4 and 100 <= v["nPropValue"] < 1000, "changed density digits")
        fields = {k: v["nVarValue"] for k, v in zip(order, row["VariableValue"], strict=True)}
        x = fields["x"] if owner == 1 else 1-fields["x"]
        if 0 < x < 1:
            key = x, fields["t"], int(1000*fields["p"])
            check(key not in rows and key[-1] == 1000*fields["p"], "ambiguous density condition")
            rows[key] = row
    return dict(zip(sorted(rows), study.measure(rows, prop, 1), strict=True))


def _survey(doc, solvent, args):
    cells = density_cells(doc, solvent)
    results = []
    for p in sorted({k[-1] for k in cells}):
        group = {k: v for k, v in cells.items() if k[-1] == p}
        if len({k[1] for k in group}) < 3:
            continue
        item = {"pressure_Pa": p, "cells": len(group)}
        for label in ("reported", "rounding"):
            panel = _panel(args, group, label == "rounding")
            result = calorimetry_recheck(**panel)
            item[label] = {"joint_zero": result["joint_zero"], "absolute": result["absolute_isobars"]}
            if result["joint_zero"] == "excluded":
                item[label]["single_exceptions"] = single_exceptions(**panel)
        results.append(item)
    return {"interior_cells": len(cells), "isobars": results,
            "basis": "Separate local slope tests at measured pressures with at least three temperatures. "
                     "After exclusion, release one density at a time and keep all other bands. "
                     "Compatible offsets are conditional on the affine hypothesis. No readings corrected."}


def replay():
    docs = {s: study.nap.paper(*source) for s, source in curvature.SOURCES.items()}
    data = {s: curvature.project(doc, s) for s, doc in docs.items()}
    result = recheck(data)
    result["extended_isobar_survey"] = {
        s: _survey(doc, s, next(iter(data[s].values()))) for s, doc in docs.items()}
    return result


if __name__ == "__main__":
    if sys.argv[1:] == ["projected"]:
        output = recheck(study.trial.melt_window.document(sys.stdin))
    elif not sys.argv[1:]:
        output = replay()
    else:
        raise SystemExit("expected projected or no arguments")
    sys.stdout.buffer.write(study.trial.encode(output))
