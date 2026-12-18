"""Finite site donor swap with an equally flexible nondirectional control."""

import sys
from fractions import Fraction as F
from math import log1p
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_baseline as io
import route_reference as affine
from route_custody import digest, matches
from route_exchange import RT
from thermal_estimates import DomainError, check, report

FIX = "Compare donor and blocked analogue across both solvents at common x,T,P with steric, polarity and conformer controls."
SPECTRUM = "Withhold an independent orientational spectrum and a fresh analogue transfer with matched references."
CELLS = ("DA", "DH", "BA", "BH")


def site(activity, weights, strengths):
    check(
        0 <= activity <= 1
        and len(weights) == len(strengths) == 2
        and min(weights) > 0
        and sum(weights) == 1
        and min(strengths) >= 0,
        "unbalanced conformers or occupancy",
        FIX,
    )
    weight = activity * sum(p * k for p, k in zip(weights, strengths, strict=True))
    return -float(RT) * log1p(float(weight)), weight / (1 + weight)


def freeze():
    # Synthetic off-family assumptions. Two conformers, one accessible site, one fitted-strength slot per model.
    weights = (F(1, 4), F(3, 4))
    strength = (F(4), F(0))
    values = {}
    for name, z in (("primary", F(1, 2)), ("transfer", F(1, 4))):
        energy, occupation = site(z, weights, strength)
        values[name] = {
            "available_fraction": str(z),
            "cycle_J_mol": str(round(energy, 9)),
            "predicted_sign": "negative",
            "occupied": str(occupation),
        }
    data = report(
        scope="synthetic substitution controls only",
        origin="synthetic",
        K="293.15",
        P_Pa="101000",
        standard="mole_fraction_excess",
        x_solute="0.1",
        identities={"D": "donor", "B": "blocked", "A": "alcohol", "H": "matched hydrocarbon"},
        rejected=["shared lots", "unmatched steric controls", "changed phase", "unbounded polarity difference"],
        parameter_source="fixed hypothetical off-family controls",
        parameters_per_model=1,
        geometry="one accessible contact in conformer 1, none in conformer 2, no simultaneous contacts",
        conformer_weights=list(map(str, weights)),
        strengths=list(map(str, strength)),
        predictions=values,
        orientation={"directional": values["primary"]["occupied"], "packing": "0"},
        release_pending=DomainError(
            "no independently frozen family or directional measurements", SPECTRUM
        ).detail,
    )
    return dict(data, commitment=digest(data))


def measured(panel, frozen):
    check(
        isinstance(panel, dict)
        and set(panel) == {"family", "cells", "steric", "polarity", "x_solute", "K", "P_Pa", "standard"}
        and all(panel[k] == frozen[k] for k in ("x_solute", "K", "P_Pa", "standard"))
        and isinstance(panel["cells"], dict)
        and set(panel["cells"]) == set(CELLS)
        and panel["family"] in ("synthetic-1", "synthetic-2"),
        "unmatched cycle",
        FIX,
    )
    terms = []
    for k, s in zip(CELLS, (1, -1, -1, 1), strict=True):
        row = panel["cells"][k]
        check(
            isinstance(row, dict)
            and set(row) == {"excess", "solid_correction", "solute", "solvent", "phase"}
            and row["solute"] == frozen["identities"][k[0]]
            and row["solvent"] == frozen["identities"][k[1]]
            and row["phase"] == "liquid",
            "changed substitution or phase",
            FIX,
        )
        # Signed correction puts each observation on the same pure-liquid reference.
        terms.extend([(s, affine.read(row["excess"])), (s, affine.read(row["solid_correction"]))])
    terms.extend([(-1, affine.read(panel[k])) for k in ("steric", "polarity")])
    return affine.linear_combination(*terms)


def compare(commitment, release):
    f = freeze()
    check(
        matches(commitment, f["commitment"])
        and isinstance(release, dict)
        and set(release) == {"origin", "primary", "transfer", "orientation", "independent_spectrum"}
        and release["origin"] == "synthetic",
        "changed predictions or non-synthetic release",
        SPECTRUM,
    )
    cycles = {}
    compatible = True
    for name, expected in (("primary", "synthetic-1"), ("transfer", "synthetic-2")):
        panel = release[name]
        if panel is None:
            compatible = False
            continue
        value = measured(panel, f)
        check(panel["family"] == expected, "reused analogue family", SPECTRUM)
        lo, hi = affine.band(value)
        predicted = F(f["predictions"][name]["cycle_J_mol"])
        fits = lo <= predicted <= hi < 0
        cycles[name] = dict(affine.describe(value), matches_both_energy_models=fits)
        compatible &= fits
    fits = []
    if release["orientation"] is not None and release["independent_spectrum"] is True:
        lo, hi = affine.band(affine.read(release["orientation"]))
        check(0 <= lo <= hi <= 1, "invalid orientation fraction", SPECTRUM)
        fits = [k for k, y in f["orientation"].items() if lo <= F(y) <= hi]
    resolved = compatible and len(fits) == 1
    return report(
        scope=f["scope"],
        commitment=commitment,
        release_sha256=digest(release),
        cycles=cycles,
        spectrum_compatible=fits,
        transfer_and_energy_agree=compatible,
        surviving_control=fits[0] if resolved else None,
        mechanism_identified=False,
        stop=None
        if resolved and fits == ["directional"]
        else DomainError("directionality unresolved", SPECTRUM).detail,
        physical_use=f["release_pending"],
    )


def main():
    if sys.argv[1:] == ["--freeze"]:
        return freeze()
    data = io.read()
    check(set(data) == {"commitment", "release"}, "expected a frozen synthetic cycle", FIX)
    return compare(**data)


if __name__ == "__main__":
    affine.history.trial.run(main)
