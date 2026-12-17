"""Check the 1-hexene composition labels against the lead author's later dissertation."""
import re
import subprocess
import sys
from decimal import Decimal
from fractions import Fraction
from hashlib import sha256
from itertools import combinations, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from solvent_recheck import _panel, curvature, density_cells, study
from solvent_resolution import line_fit
from thermal_estimates import check, report
from thermal_recheck import calorimetry_recheck, single_exceptions

THESIS = "e33d3d2652e012d3491d0c6c124457581d23f0eebf432b55e0cb3adeb32df9fd"
TEMPS = tuple(map(Decimal, ("273.15", "293.15", "313.15", "333.15")))
PRESSURES = (100000, 1000000, 2000000, 5000000, 10000000, 15000000, 20000000, 30000000, 40000000, 50000000)


def _table(text, digits):
    cells = {}
    pair = None
    check("1-Butanol (x1) + 1-Hexeno (1-x1)" in text and "p/MPa" in text
          and " ".join(map(str, TEMPS*2)) in " ".join(text.split()), "different table axes")
    for line in text.splitlines():
        labels = re.findall(r"x1=\s*(0\.\d{4})", line)
        if labels:
            check(len(labels) == 2, "ambiguous composition labels")
            pair = tuple(map(Decimal, labels))
        elif pair and re.match(r"^\s*\d+\.\d\s", line):
            pressure, *values = line.split()
            p = Decimal(pressure)*1000000
            check(p in PRESSURES and len(values) == 8, "incomplete pressure row")
            for (x, t), value in zip(product(pair, TEMPS), values, strict=True):
                key = x, t, int(p)
                check(key not in cells and re.fullmatch(rf"-?\d+\.\d{{{digits}}}", value),
                      "repeated or malformed cell")
                cells[key] = Decimal(value)
    xs = {k[0] for k in cells}
    check(len(xs) == 6 and cells.keys() == set(product(xs, TEMPS, PRESSURES)), "incomplete thesis grid")
    return cells


def tables(pdf):
    check(sha256(pdf).hexdigest() == THESIS, "different dissertation",
          "Use the Universidad de Valladolid deposit 10324/39299, Tesis1601-191120.pdf.")
    pages = subprocess.run(["pdftotext", "-layout", "-f", "92", "-l", "96", "-", "-"],
                           input=pdf, stdout=subprocess.PIPE, check=True, timeout=20).stdout.decode().split("\f")
    density = "\n".join(pages[:2]).partition("Tabla 3.26.")[2]
    excess = pages[4].partition("Tabla 3.27.")[2]
    check("densidad" in density and "0.7 kg" in density and "Volúmenes molares de exceso" in excess,
          "missing thesis property or uncertainty")
    a, b = _table(density, 1), _table(excess, 3)
    check(a.keys() == b.keys(), "different table coordinates")
    return a, b


def match_series(source, density):
    """Require a unique match on every pressure and temperature, independent of the labels."""
    axes = {k[0] for k in source}
    choices = {k[0] for k in density}
    check(source.keys() == set(product(axes, TEMPS, PRESSURES)), "incomplete ThermoML series")
    matches = {}
    for x in sorted(axes):
        candidates = [z for z in choices if all(source[x, t, p][0] == density[z, t, p]
                                                for t, p in product(TEMPS, PRESSURES))]
        check(len(candidates) == 1 and candidates[0] not in matches.values(), "no unique density series match")
        matches[x] = candidates[0]
    return matches


def reference_possible(readings):
    """V - V^E must be a straight line in x even for completely unknown pure volumes."""
    cells = {}
    for x, (density, excess) in readings.items():
        mass = 84162-10039*Fraction(x)  # same molar masses and cm³/mol convention as the projection
        d, e = Fraction(density), Fraction(excess)
        check(d > Fraction(7, 10), "invalid density")
        low = mass/(d+Fraction(7, 10))-e-Fraction(1, 2000)
        high = mass/(d-Fraction(7, 10))-e+Fraction(1, 2000)
        cells[Fraction(x)] = (low+high)/2, (high-low)/2
    return line_fit(cells)[0] <= 1


def sensitivity(args, density, excess, xs):
    cells = {k: (d, Decimal("0.7")) for k, d in density.items() if k[0] in xs}
    original = {k: v for k, v in cells.items() if k[2] in {p*1000 for p in curvature.TARGETS}}
    results = {}
    for label in ("reported", "rounding"):
        out = calorimetry_recheck(**_panel(args, original, label == "rounding"))
        results[label] = {
            "cells": len(original), "joint_zero": out["joint_zero"],
            "absolute": out["absolute_isobars"]["excludes_zero"],
            "windows": out["absolute_isobars"]["windows"],
            "exclusions": None if out["projections"] is None else
            [r for r in out["projections"] if r["center_excluded"]],
        }
    results["local_rounding"] = []
    for p in PRESSURES[-3:]:
        panel = _panel(args, {k: v for k, v in cells.items() if k[2] == p}, True)
        status = calorimetry_recheck(**panel)["joint_zero"]
        results["local_rounding"].append({
            "pressure_Pa": p, "joint_zero": status,
            "omissions": single_exceptions(**panel) if status == "excluded" else None,
        })
    feasible = sum(reference_possible({x: (density[x, t, p], excess[x, t, p]) for x in xs})
                   for t, p in product(TEMPS, PRESSURES))
    results["pure_reference"] = {"compatible": feasible, "conditions": len(TEMPS)*len(PRESSURES)}
    return results


def replay():
    density, excess = tables(Path("quarantine/Tesis1601-191120.pdf").read_bytes())
    doc = study.nap.paper(*curvature.SOURCES["1-hexene"])
    args = next(iter(curvature.project(doc, "1-hexene").values()))
    source = density_cells(doc, "1-hexene")
    mapping = match_series(source, density)
    all_feeds = sorted({k[0] for k in density})
    duplicates = [[float(x), float(z)] for x, z in combinations(all_feeds, 2)
                  if all(excess[x, t, p] == excess[z, t, p] for t, p in product(TEMPS, PRESSURES))]
    return report(thesis_sha256=THESIS, thermoml_sha256=curvature.SOURCES["1-hexene"][1],
                  matched_cells=len(source), labels=[[float(k), float(v)] for k, v in mapping.items()],
                  duplicate_excess_series=duplicates,
                  relabeled=sensitivity(args, density, excess, set(mapping.values())),
                  all_thesis_feeds=sensitivity(args, density, excess, all_feeds),
                  basis="Post-reveal comparison of the same series. Label pairs are ThermoML and Table 3.26 "
                        "1-butanol mole fractions. Test Table 3.27 separately using density ±0.7 kg/m³ and "
                        "excess volume rounding ±0.0005 cm³/mol. No extra independent measurements inferred. "
                        "Confirm preparation records before assigning a feed. Original comparison unchanged.")


if __name__ == "__main__":
    sys.stdout.buffer.write(study.trial.encode(replay()))
