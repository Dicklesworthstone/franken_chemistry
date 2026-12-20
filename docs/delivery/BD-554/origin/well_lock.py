"""Fixed energy, angular and rotor tests for the first H₂ QZ correlation calculation."""

import json
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import quintet_lock
import score
import surface
from study import check, refusal, report

R = quintet_lock.cc.R
T = quintet_lock.cc.TEMPS
ANCHORS = (2.7, 3.32, 4.8)
PROBE = (2.95, 3.32, 3.64)
WELL = (2.95, 3.15, 3.32, 3.48, 3.64)
EXTRA = quintet_lock.cc.EXTRA
TZ = "aug-cc-pvtz"
QZ = "aug-cc-pvqz"
RATIO = (4**-3 - 3**-3) / (3**-3 - 2**-3)


def schedule():
    train = [["fit", i, r] for r in ANCHORS for i in range(9)]
    return (
        train
        + [["stock", 4, 3.32]]
        + [[mode, i, r] for r in PROBE for i in (0, 4, 8) for mode in ("direct", "repeat", "tz", "direct_tz")]
        + [["fit", i, r] for r in R if r not in ANCHORS for i in range(9)]
        + [["radial", i, r] for r in EXTRA for i in range(9)]
        + [[mode, i, 3.32] for i in range(24) for mode in ("fine", "fine_tz")]
    )


def prior():
    _, raw, w, grids, mp2, _, tz = quintet_lock.inputs()
    dz = grids["TZ_dDZ"][1] - mp2
    return raw, w, tz, dz


def sparse(tz, samples):
    """Interpolate fractional change relative to the known TZ increment, holding endpoints outside."""
    j = [R.index(r) for r in ANCHORS]
    base = tz[:, j]
    check(
        tz.shape == (9, len(R))
        and samples.shape == base.shape
        and np.isfinite(samples).all()
        and np.isfinite(tz).all()
        and np.all(abs(base) > 0.1),
        "invalid correlation anchors",
    )
    scale = PchipInterpolator(ANCHORS, samples / base, axis=1)
    return tz * scale(np.clip(R, ANCHORS[0], ANCHORS[-1]))


def design():
    raw, _, tz, dz = prior()
    old = score.load_diagnostic("H2.5z-lock.json")
    check(
        raw["r_A"] == list(R)
        and raw["bond_A"] == old["bond_A"]
        and raw["basis"] == TZ
        and raw["pyscf"] == old["pyscf"]
        and raw["frozen_core_per_H"] == 0,
        "changed input family",
    )
    return report(
        schema="fchem.h2.well-plan.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        prior=score.DIAGNOSTICS["H2.correlation.json"],
        inner=score.DIAGNOSTICS["H2.5z.json"],
        outer=score.DIAGNOSTICS["H2.matched-tail.json"],
        bond_A=raw["bond_A"],
        pyscf=raw["pyscf"],
        basis=QZ,
        control_basis=TZ,
        methods=["RHF", "RI-MP2", "RI-CCSD", "RI-CCSD(T)"],
        frozen_core_per_H=0,
        orientations=old["orientations"],
        fine=[list(row) for row in surface.orientations(3, 4)],
        r_A=list(R),
        extra_A=list(EXTRA),
        anchors_A=list(ANCHORS),
        T_K=list(T),
        jobs=schedule(),
        workers=6,
        time_limit_s=2700,
        max_worker_MiB=2380,
        tolerances=[1e-11, 1e-8, 1e-12, 1e-10],
        repeat_tolerances=[1e-12, 1e-9, 1e-13, 1e-11],
        ratio=RATIO,
        inverse_cube_K=(tz + RATIO * (tz - dz)).tolist(),
        floor_K=0.2,
        relative=0.10,
        noise_K=1e-4,
        mp2_replay_K=0.01,
        reference_K=0.05,
        angular_mean_K=0.05,
        B2_tolerance=0.2,
        slice_tolerance=0.05,
        samples=8192,
        blocks=8,
        slices=[16, 32, 64],
        odd_fraction=0.75,
        rules=[
            "QZ all-electron dimer minus both ghosts. Fitted RHF and RI correlation. Stock vs factorized at index 4, 3.32 A.",
            "Strict cyclic rotation and swap repeats and unfitted RHF controls on 0,4,8 at 2.95/3.32/3.64. Recompute TZ reference effects.",
            "Require stock and repeat components within 0.0001 K, prior QZ MP2 and repeated TZ components within 0.01 K. Refuse integration on numerical failure.",
            "Compare QZ-TZ increment shifts with and without reference fitting within 0.05 K. Compare weighted 9 and 24 pose means at 3.32 A within 0.05 K.",
            "Predict QZ CCSD(T) minus MP2 from TZ, inverse cube and PCHIP of QZ/TZ increment ratios per angle on the three anchors, constant ratio outside.",
            "Expect the three-anchor prediction within max(0.2 K, 10% absolute QZ increment) on 207 reserved poses. Also score all 27 extra radii by radial PCHIP.",
            "Apply each increment to the same MP2 5Z. Compare classical and normal rotor B2 at the original cutoff with all 234 QZ increments.",
            "Expect all sparse errors within 0.2 cm3/mol and same sign. Include three paired SE for quantum errors. Check 64 vs 32 step shifts to 0.05 including three SE.",
            "Predict a 0.05 to 1.0 cm3/mol decrease of quantum B2 at 100 K from changing TZ to QZ increments at 19 A cutoff.",
            "Repeat the direct comparison with the fixed 11 to 19 A switch to the conventional TZ outer expansion. Keep prior fit and seed rules, recompute crossing paths.",
            "Measure inner and outer shifts independently. No adjustments after a failure. No measured data, validation or inference about the liquid.",
        ],
    )


if __name__ == "__main__":
    try:
        print(json.dumps(design(), allow_nan=False, indent=2))
    except (KeyError, TypeError, IndexError, OSError, ValueError, ArithmeticError) as exc:
        refusal(
            exc, "unresolved QZ experiment", "Inspect the matched bond, basis and prior hydrogen controls."
        )
