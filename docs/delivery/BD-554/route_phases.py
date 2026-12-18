"""Explicit competitor inventory. No energetic default for an unmeasured phase."""

import sys
from copy import deepcopy
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_score as score
import route_cocrystal as crystal
from thermal_estimates import DomainError, check, report

FORMULAS = {k: (a, b, 0) for k, (a, b) in crystal.SOLIDS.items()} | {"C": (0, 0, 1)}
SOLUTIONS = ("M-in-T", "M-in-1:3")
PXRD = (*FORMULAS, *SOLUTIONS, "other_solid")
# Atom counts for the issued neutral molecules, in C,H,O order.
ATOMS = ((10, 20, 1), (10, 14, 1), (10, 22, 1))
KEYS = score.KEYS[:3]
LEAD = "10.1021/acs.cgd.1c00306"
FIX = "Identify dry phases, composition including vacancies and carrier, and measure Gibbs ranges on a common liquid reference."
REFERENCE = {"molecules": KEYS, "menthol": "L-menthol", "pressure_Pa": 101000, "zero": "pure_liquids"}


def atoms(counts):
    return [sum(k * n for k, n in zip(counts, axis, strict=True)) for axis in zip(*ATOMS, strict=True)]


def register():
    phases = {}
    for name in (*PXRD, "liquid_split"):
        formula = FORMULAS.get(name)
        binary = name in (*crystal.SEEDS, *SOLUTIONS)
        liquid = name == "liquid_split"
        missing = ["identified phase and independent signature", "temperature range", "Gibbs interval"]
        if not formula:
            missing += (
                ["composition domain", "site occupancy and solvent uptake"]
                if not liquid
                else ["coexisting compositions"]
            )
        phases[name] = {
            "reference": deepcopy(REFERENCE),
            "formula_MTC": list(formula) if formula else None,
            "atoms_CHO": atoms(formula) if formula else None,
            "mole_fraction_MTC": [str(F(k, sum(formula))) for k in formula] if formula else None,
            "domain": "fixed stoichiometry" if formula else "unknown subset of MTC simplex",
            "evidence": "binary lead only" if binary else "candidate only",
            "source": LEAD if binary else None,
            "temperature_support_K": None,
            "vacancies": 0 if formula else None,
            "g_J_mol_constituent": None,
            "signature_needed": "two assayed liquids and microscopy"
            if liquid
            else "phase-specific PXRD and composition independent of heat",
            "missing": missing,
        }
    return report(
        scope="candidate phases at 101 kPa",
        requested_K=list(crystal.trial.TEMPS),
        phases=phases,
        excluded=[],
        unresolved=list(phases),
        stop=DomainError("missing competitor energies", FIX).detail,
    )


def normalize(card):
    """Fixed dry stoichiometry only. Independent formula total guards the energy-unit conversion."""
    check(
        isinstance(card, dict)
        and set(card)
        == {
            "phase",
            "reference",
            "K",
            "MTC",
            "CHO",
            "vacancies",
            "trapped_g",
            "g",
            "unit",
            "formula_total_J_mol",
            "signature",
        }
        and isinstance(card["phase"], str)
        and card["phase"] in FORMULAS
        and card["reference"] == REFERENCE
        and card["K"] in crystal.trial.TEMPS
        and card["unit"] in ("J/mol_formula", "J/mol_constituent")
        and type(card["vacancies"]) is int
        and card["vacancies"] == 0
        and crystal.number(card["trapped_g"]) == 0
        and isinstance(card["signature"], str)
        and card["signature"].strip(),
        "unsupported phase, reference, occupancy or drying",
        FIX,
    )
    counts = FORMULAS[card["phase"]]
    check(
        card["MTC"] == list(counts)
        and card["CHO"] == atoms(counts)
        and all(type(x) is int for x in card["MTC"] + card["CHO"]),
        "formula or atom imbalance",
        FIX,
    )
    n = sum(counts)
    scale = n if card["unit"] == "J/mol_constituent" else 1
    total = tuple(scale * v for v in crystal.interval(card["g"]))
    check(total == crystal.interval(card["formula_total_J_mol"]), "inconsistent molar basis", FIX)
    return tuple(v / n for v in total)


def example():
    old = crystal.witness()
    rows = {}
    for name, v in old["solids"].items():
        f = FORMULAS[name]
        card = {
            "phase": name,
            "K": 281.15,
            "reference": deepcopy(REFERENCE),
            "MTC": list(f),
            "CHO": atoms(f),
            "vacancies": 0,
            "trapped_g": "0",
            "signature": "synthetic dry " + name,
            "g": v["g"],
            "unit": v["unit"],
            "formula_total_J_mol": v["g"].copy(),
        }
        g = normalize(card)
        m = tuple(map(F, old["tests"][name]["margin_J_mol_formula"]))
        rows[name] = {
            "card": card,
            "g_J_mol_constituent": crystal.strings(g),
            "margin_J_mol_constituent": crystal.strings([z / sum(f) for z in m]),
        }
    return report(scope="synthetic balanced controls only", rows=rows)


def main():
    check(len(sys.argv) == 1, "no arguments expected", FIX)
    return dict(register(), synthetic=example())


if __name__ == "__main__":
    crystal.trial.run(main)
