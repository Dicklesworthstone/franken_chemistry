"""One hydrogen transfer experiment with all 92 orbitals, independent of experimental tables."""

import argparse
import gc
import json
import math
import os
import resource
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import excitation_check
import score
import spin_pairs
import stretch
from study import check, refusal, report

LOCK = "H2.triple-lock.json"
RAW = "H2.triple.json"
SCORE = "H2.triple-score.json"

# (basis, convergence profile). Tight repeats also exchange and rotate the molecules.
MODES = {
    "dz": ("dz", "main"),
    "tz": ("tz", "main"),
    "tight": ("tz", "tight"),
    "dz_tight": ("dz", "tight"),
}


def design():
    old, results, _ = score.hydrogen_excitation()
    blob = (Path(__file__).resolve().parent / "diagnostics/H2.excitation.json").read_bytes()
    check(
        results == excitation_check.evaluate(blob) and results["integrate"],
        "unresolved double-zeta baseline",
    )
    # Preserve a full angular rule at the well. At the two flanking radii probe
    # each distinct polar pair at a common azimuth, without asserting a mean.
    grid = [[i, r] for r in (2.70, 3.32, 4.55) for i in (range(9) if r == 3.32 else (1, 4, 7))]
    reference = results["errors"]["excitation"]["actual_K"]
    estimates = [reference[i][old["r_A"].index(r)] for i, r in grid]
    return report(
        schema="fchem.h2.triple-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            f: score.DIAGNOSTICS[f]
            for f in ("H2.excitation-lock.json", "H2.excitation-score.json", "H2.excitation.json")
        },
        **{k: old[k] for k in ("orientations", "bond_A", "hartree_K", "pyscf")},
        basis={"dz": "aug-cc-pvdz", "tz": "aug-cc-pvtz"},
        orbitals={"dz": 36, "tz": 92},
        frozen=0,
        levels=["RHF", "CCSD", "CCSD(T)", "FCI"],
        jobs=[["dz", i, r] for i, r in ((1, 2.70), (4, 3.32), (7, 4.55))]
        + [["tz", *x] for x in grid]
        + [["tight", 4, 3.32]],
        forecast_K=estimates,
        well_forecast_K=results["errors"]["excitation"]["angular_K"][old["r_A"].index(3.32)],
        tolerances={"main": [1e-11, 1e-7, 1e-10, 1e-8, 1e-8], "tight": [1e-12, 1e-8, 1e-12, 1e-10, 1e-9]},
        limits={
            "floor_K": 0.02,
            "relative": 0.15,
            "required": 14,
            "well_K": 0.15,
            "ghost_K": 0.001,
            "replay_K": 0.002,
            "repeat_K": 0.002,
            "residual_factor": 1.05,
        },
        max_s=2480,
        max_MiB=13000,
        blas_threads=5,
        workers=1,
        rules=[
            "Existing fitted, long-range conventional, DZ full CI, gas and phase results exposed. Hold out the 92-orbital full CI corrections.",
            "At fixed bond, subtract both ghost fragments separately at each level. Compare FCI minus conventional CCSD(T) with the signed DZ estimate.",
            "Predict all 15 negative and at least 14 within max(0.02 K, 15% of absolute prediction). Require weighted well shift within 0.15 K of DZ.",
            "Check full-space residuals, two-electron exactness, DZ recovery and a tighter rotated and swapped well repeat before interpretation.",
            "Only the 3.32 A grid supports an angular mean. No integrated B2, complete-basis or experimental conclusion.",
        ],
    )


def protocol():
    cfg = score.load_diagnostic(LOCK)
    check(cfg == design(), "changed triple-zeta plan")
    return cfg


def two(h, v, tol, deadline):
    """One electron of each spin. Check the result by direct spatial contraction."""
    from pyscf import lib

    n = len(h)
    a = v.transpose(0, 2, 1, 3).reshape(n * n, n * n)
    d = h.diagonal()
    diag = (d[:, None] + d).ravel() + a.diagonal()
    guess = np.zeros(n * n)
    guess[0] = 1

    def op(x):
        check(time.monotonic() < deadline, "monomer deadline")
        c = x.reshape(n, n)
        return (h @ c + c @ h.T).ravel() + a @ x

    done, e, x = lib.davidson1(
        lambda vs: [op(i) for i in vs],
        [guess],
        diag,
        tol=1e-13,
        tol_residual=tol,
        max_cycle=60,
        max_space=22,
        lindep=1e-24,
        verbose=0,
    )
    check(done[0], "unresolved monomer")
    c = x[0].reshape(n, n)
    y = h @ c + c @ h.T + np.einsum("piqj,ij->pq", v, c)
    return (
        float(e[0]),
        c,
        float(np.linalg.norm(op(x[0]) - e[0] * x[0])),
        float(np.linalg.norm(y - e[0] * c)),
    )


def peak():
    return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        2**20 if sys.platform == "darwin" else 1024
    )


def fragment(atoms, cfg, mode, deadline):
    from pyscf import ao2mo, cc, gto, scf

    key, profile = MODES[mode]
    scf_tol, grad, energy, amplitude, tol = cfg["tolerances"][profile]
    mol = gto.M(atom=atoms, basis=cfg["basis"][key], unit="Angstrom", verbose=0, max_memory=2800)
    n = mol.nao
    check(n == cfg["orbitals"][key] and mol.nelectron in (2, 4), "wrong orbital space")
    mol.incore_anyway = True
    mf = scf.RHF(mol)
    mf.chkfile = None
    mf.conv_tol, mf.conv_tol_grad = scf_tol, grad
    mf.max_cycle = 100
    mf.kernel()
    check(
        mf.converged and mf.mo_coeff.shape == (n, n) and not hasattr(mf, "with_df"),
        "unresolved conventional RHF",
    )
    high = cc.CCSD(mf, frozen=0)
    high.conv_tol, high.conv_tol_normt = energy, amplitude
    high.max_cycle = 100
    high.async_io = False
    check(high.nmo == n and not hasattr(high, "with_df"), "unexpected CC space")
    eris = high.ao2mo()
    high.kernel(eris=eris)
    check(high.converged, "unresolved coupled cluster")
    triple = high.ccsd_t(eris=eris) if mol.nelectron == 4 else 0.0
    values = list(map(float, (mf.e_tot, high.e_tot, high.e_tot + triple)))
    del eris, high
    gc.collect()
    check(time.monotonic() < deadline and peak() < cfg["max_MiB"], "coupled cluster budget")
    mo = mf.mo_coeff
    h = mo.T @ mf.get_hcore() @ mo
    v = ao2mo.restore(1, ao2mo.kernel(mf._eri, mo), n)
    if mol.nelectron == 2:
        e, c, res, ind = two(h, v, tol, deadline)
        calls = None
    else:
        e, c, res, calls = spin_pairs.solve(h, v, tol, deadline)
        gc.collect()
        check(time.monotonic() < deadline and peak() < cfg["max_MiB"], "determinant budget")
        ind = float(np.linalg.norm(spin_pairs.labelled(h, v, c) - e * c))
    check(abs(np.linalg.norm(c) - 1) < 1e-9 and res <= tol and math.isfinite(ind), "unresolved CI residual")
    values.append(float(e + mf.energy_nuc()))
    return {
        "energies": values,
        "orbitals": n,
        "electrons": mol.nelectron,
        "residual": res,
        "independent": ind,
        "calls": calls,
        "reference": float(c[0, 0] ** 2),
    }


def calculate(path, spent):
    return run_jobs(path, spent, protocol(), LOCK, "fchem.h2.triple.v1")


def fragments(cfg, job):
    """Actual Angstrom inputs in solver order, including both labelled counterpoise fragments."""
    mode, i, r = job
    pos = stretch.geometry(cfg["orientations"][i], r, cfg["bond_A"], cfg["bond_A"])
    for a, b in (("H", "ghost-H"), ("ghost-H", "H"), ("H", "H")):
        atoms = list(zip((a, a, b, b), pos, strict=True))
        if MODES[mode][1] == "tight":
            atoms = [(s, np.roll(x, 1)) for s, x in atoms[2:] + atoms[:2]]
        yield atoms


def run_jobs(path, spent, cfg, lock, schema, before_job=None, *, record_geometry=False):
    """Execute a pinned schedule. A forecast can be sealed between two jobs."""
    import pyscf
    from pyscf import lib

    start = time.monotonic()
    check(
        0 <= spent < cfg["max_s"] - 180
        and pyscf.__version__ == cfg["pyscf"]
        and lib.num_threads() == 1
        and all(
            os.getenv(k) == str(cfg["blas_threads"])
            for k in (
                "VECLIB_MAXIMUM_THREADS",
                "OPENBLAS_NUM_THREADS",
                "MKL_NUM_THREADS",
                "BLIS_NUM_THREADS",
            )
        )
        and path.parent.is_dir()
        and not os.path.lexists(path)
        and os.getenv("PYSCF_TMPDIR")
        and Path(os.environ["PYSCF_TMPDIR"]).is_dir(),
        "check solver, fresh path, scratch, threads and prior time",
    )
    end = start + cfg["max_s"] - spent
    rows = []
    for job in cfg["jobs"]:
        if before_job is not None:
            before_job(job, rows)
        tick = time.monotonic()
        check(tick < end - 100, "insufficient time for another geometry")
        states = []
        for atoms in fragments(cfg, job):
            if record_geometry:
                positions = [[symbol, *xyz.tolist()] for symbol, xyz in atoms]
            state = fragment(atoms, cfg, job[0], end)
            if record_geometry:
                state["atoms_A"] = positions
            states.append(state)
            gc.collect()
            check(time.monotonic() < end and peak() < cfg["max_MiB"], "fragment budget")
        rows.append({"job": job, "hartree": states, "wall_s": time.monotonic() - tick, "peak_MiB": peak()})
        print(
            len(rows),
            job,
            round(time.monotonic() - start, 1),
            "s",
            round(peak(), 1),
            "MiB",
            states[-1]["calls"],
            "actions",
            file=sys.stderr,
            flush=True,
        )
    return report(
        schema=schema,
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[lock],
        prior_charge_s=spent,
        elapsed_s=time.monotonic() - start,
        pyscf=pyscf.__version__,
        workers=1,
        blas_threads=cfg["blas_threads"],
        rows=rows,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--spent-s", type=int, default=0)
    opts = parser.parse_args()
    try:
        if opts.output:
            result = calculate(opts.output, opts.spent_s)
            with opts.output.open("x") as f:
                print(json.dumps(result, allow_nan=False, indent=2), file=f)
        else:
            print(json.dumps(design(), allow_nan=False, indent=2))
    except (
        ValueError,
        RuntimeError,
        TypeError,
        KeyError,
        IndexError,
        ArithmeticError,
        ImportError,
        OSError,
    ) as exc:
        refusal(
            exc,
            f"unsupported basis transfer ({exc})",
            "Check the integral space, solver limits and remaining single-run budget.",
        )
