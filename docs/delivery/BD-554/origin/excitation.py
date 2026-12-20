"""Separate density fitting and excitation truncation in one counterpoise hydrogen study."""

import argparse
import gc
import json
import math
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import four_electron
import score
import stretch
import surface
from study import DomainError, check, refusal, report

LOCK = "H2.excitation-lock.json"
RAW = "H2.excitation.json"
SCORE = "H2.excitation-score.json"
GAS = "H2.excitation-gas.json"
OLD = "H2.matched.json"


def design():
    old = score.load_diagnostic(OLD)
    last, _, gas = score.hydrogen_six()
    curves = old["curves"][24:]
    check(
        gas is not None
        and old["methods"] == ["MP2_DZ", "CCSD_DZ", "CCSD(T)_DZ", "MP2_TZ"]
        and old["parent_sha256"] == score.FROZEN["H2"]
        and old["pyscf"] == last["pyscf"] == "2.15.0"
        and old["bond_A"] == last["bond_A"]
        and old["r_A"] == last["r_A"]
        and [c["orientation"] for c in curves] == last["orientations"]
        and all(c["index"] == i and c["grid"] == "coarse" for i, c in enumerate(curves)),
        "changed fitted double-zeta control",
    )
    energies = np.asarray([c["energies_K"] for c in curves])
    check(energies.shape == (9, 26, 4) and np.isfinite(energies).all(), "missing fitted energies")
    triples = energies[:, :, 2] - energies[:, :, 1]
    samples = [["main", i, r] for r in old["r_A"] for i in range(9)]
    repeat = [["tight", i, r] for r in (2.70, 3.32, 5.50) for i in (0, 4, 8)]
    return report(
        schema="fchem.h2.excitation-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            k: score.DIAGNOSTICS[k] for k in (OLD, "H2.six-lock.json", "H2.six-score.json", "H2.six-gas.json")
        },
        **{k: last[k] for k in ("orientations", "r_A", "bond_A", "pyscf", "T_K")},
        basis="aug-cc-pvdz",
        auxiliary="aug-cc-pvdz-ri",
        frozen=0,
        hartree_K=surface.HARTREE_K,
        orbitals=36,
        determinants=[1296, 396900],
        jobs=samples + repeat,
        workers=4,
        worker_MiB=2304,
        electronic_s=2100,
        gas_s=350,
        levels=["RHF", "MP2", "CCSD", "CCSD(T)", "FCI"],
        tolerances={"main": [1e-11, 1e-7, 1e-10, 1e-8, 1e-8], "tight": [1e-12, 1e-8, 1e-12, 1e-10, 1e-9]},
        limits={
            "old_K": 0.01,
            "repeat_K": 0.002,
            "ghost_K": 0.001,
            "residual_factor": 1.05,
            "hits": 211,
            "well_A": [3.15, 3.32, 3.48],
            "gas_fit": 0.05,
            "gas_post": 0.10,
            "slices": 0.05,
            "switch": 0.05,
            "tail": 0.001,
        },
        forecasts={
            k: {
                "prediction_K": (factor * triples).tolist(),
                "absolute_K": absolute,
                "relative": 0.5,
                "well_K": well,
            }
            for k, factor, absolute, well in [("fitting", 0.01, 0.05, 0.05), ("excitation", 0.10, 0.10, 0.25)]
        },
        rules=[
            "Earlier fitted energies, all gas comparisons and 6Z MP2 test exposed. Hold out conventional and full CI energies.",
            "Subtract fitted CCSD(T) from conventional, then conventional from full CI. Predict 1% and 10% of signed fitted triples.",
            "Each must hit 211/234 within max(absolute, 50% absolute prediction) and meet the weighted well error limits.",
            "Predict negative mean changes at each well distance. Score signs separately with no dead band.",
            "Independently check every eigenvector, exact two-electron CC, fitted replays and tight rotated repeats before integration.",
            "At 19 A compare native rigid DZ and diagnostic transfer to the previous full 6Z control with bond response fixed.",
            "For transfer update only CCSD(T) minus MP2 for fitting. Add the full CI remainder separately and together.",
            "Expect fitting within 0.05, excitation negative throughout and below -0.10 at 100 K, classical and coupled within each model.",
            "Use three paired SE. Check final slice changes, switches and matched tail as before. No extrapolation of the DZ difference as a fact.",
        ],
    )


def protocol():
    cfg = score.load_diagnostic(LOCK)
    check(cfg == design(), "changed excitation protocol")
    return cfg


def determinant(mf, tol, deadline):
    from pyscf import ao2mo, fci

    n, count = mf.mol.nao, mf.mol.nelectron
    mo = mf.mo_coeff
    h = mo.T @ mf.get_hcore() @ mo
    eri = ao2mo.restore(1, ao2mo.kernel(mf._eri, mo), n)
    if count == 2:
        solver = fci.direct_spin1.FCI()
        solver.conv_tol, solver.conv_tol_residual, solver.lindep = 1e-13, tol, 1e-24
        solver.max_cycle, solver.max_space, solver.pspace_size = 80, 24, 0
        e, vector = solver.kernel(h, eri, n, count)
        check(solver.converged, "unresolved two-electron determinant control")
        c = np.asarray(vector).reshape(n, n)
        # Product of spatial orbitals for opposite spins. No exchange between them.
        product = h @ c + c @ h.T + np.einsum("piqj,ij->pq", eri, c)
        residual = float(np.linalg.norm(product - e * c))
        calls = None
    else:
        e, vector, residual, calls = four_electron.solve(h, eri, tol, deadline)
        c = vector.reshape(630, 630)
    check(np.isfinite(e) and abs(np.linalg.norm(c) - 1) < 1e-9, "invalid determinant vector")
    effective = fci.direct_spin1.absorb_h1e(h, eri, n, count, 0.5)
    action = fci.direct_spin1.contract_2e(effective, c, n, count)
    independent = float(np.linalg.norm(action - e * c))
    return {
        "total": float(e + mf.energy_nuc()),
        "residual": residual,
        "independent": independent,
        "weight": float(c[0, 0] ** 2),
        "calls": calls,
    }


def state(atoms, cfg, mode, deadline):
    from pyscf import cc, gto, mp, scf

    mol = gto.M(atom=atoms, basis=cfg["basis"], unit="Angstrom", verbose=0, max_memory=850)
    check(mol.nao == 36 and mol.nelectron in (2, 4), "wrong orbital or electron count")
    energy, grad, cc_energy, cc_norm, tol = cfg["tolerances"][mode]
    item = {}
    for fitted in (True, False):
        check(time.monotonic() < deadline, "excitation deadline")
        mf = scf.RHF(mol)
        if fitted:
            mf = mf.density_fit()
        mf.chkfile = None
        mf.conv_tol, mf.conv_tol_grad = energy, grad
        mf.max_cycle = 100
        mf.kernel()
        check(mf.converged and bool(getattr(mf, "with_df", None)) == fitted, "reference or fitting mode")
        second = mp.MP2(mf, frozen=0)
        high = cc.CCSD(mf, frozen=0)
        if fitted:
            second = second.density_fit(auxbasis=cfg["auxiliary"])
            high = high.density_fit(auxbasis=cfg["auxiliary"])
        check(
            all(bool(getattr(x, "with_df", None)) == fitted for x in (second, high)),
            "correlation fitting mode",
        )
        second.kernel(with_t2=False)
        high.conv_tol, high.conv_tol_normt = cc_energy, cc_norm
        high.max_cycle = 100
        high.kernel()
        check(high.converged, "unresolved coupled cluster")
        triple = high.ccsd_t() if mol.nelectron == 4 else 0.0
        values = list(map(float, (mf.e_tot, second.e_tot, high.e_tot, high.e_tot + triple)))
        check(all(map(math.isfinite, values)), "nonfinite coupled cluster result")
        item["fit" if fitted else "direct"] = values
        if not fitted:
            item["ci"] = determinant(mf, tol, deadline)
        del high, second, mf
        gc.collect()
    return item


def point(task):
    from pyscf import lib

    job, cfg, deadline = task
    mode, i, r = job
    tick = time.monotonic()
    check(lib.num_threads() == 1 and tick < deadline - 60, "excitation time or thread budget")
    xyz = stretch.geometry(cfg["orientations"][i], r, cfg["bond_A"], cfg["bond_A"])
    rows = []
    for a, b in (("H", "ghost-H"), ("ghost-H", "H"), ("H", "H")):
        atoms = list(zip((a, a, b, b), xyz, strict=True))
        if mode == "tight":
            atoms = [(s, np.roll(x, 1)) for s, x in atoms[2:] + atoms[:2]]
        rows.append(state(atoms, cfg, mode, deadline))
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(peak < cfg["worker_MiB"] and time.monotonic() < deadline, "excitation worker budget")
    return {"job": job, "hartree": rows, "wall_s": time.monotonic() - tick, "peak_MiB": peak}


def worker(task):
    try:
        return point(task)
    except DomainError as exc:
        raise ValueError(f"{task[0]} {exc}") from None


def calculate(path, spent):
    import pyscf

    start = time.monotonic()
    cfg = protocol()
    check(
        0 <= spent < cfg["electronic_s"] - 60
        and pyscf.__version__ == cfg["pyscf"]
        and os.getenv("PYSCF_TMPDIR")
        and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
        and path.parent.is_dir()
        and not os.path.lexists(path),
        "check budget, solver, scratch and fresh output",
    )
    deadline = start + cfg["electronic_s"] - spent
    jobs = cfg["jobs"]
    rows = []
    with ProcessPoolExecutor(max_workers=cfg["workers"]) as pool:
        # Keep at most one extra group queued in case a worker refuses.
        pending = []
        for job in jobs:
            pending.append(pool.submit(worker, (job, cfg, deadline)))
            if len(pending) == 2 * cfg["workers"]:
                rows.append(pending.pop(0).result())
                if len(rows) == 1 or len(rows) % 9 == 0:
                    print(
                        len(rows),
                        "of",
                        len(jobs),
                        "in",
                        round(time.monotonic() - start, 1),
                        "s, peak MiB",
                        math.ceil(max(x["peak_MiB"] for x in rows)),
                        file=sys.stderr,
                        flush=True,
                    )
        rows.extend(f.result() for f in pending)
    elapsed = time.monotonic() - start
    check(time.monotonic() < deadline, "excitation budget exhausted")
    result = report(
        schema="fchem.h2.excitation.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[LOCK],
        pyscf=pyscf.__version__,
        workers=cfg["workers"],
        prior_charge_s=spent,
        elapsed_s=elapsed,
        rows=rows,
    )
    blob = json.dumps(result, indent=2, allow_nan=False)
    with path.open("x") as out:
        print(blob, file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--spent-s", type=int, default=0)
    args = parser.parse_args()
    try:
        if args.output:
            calculate(args.output, args.spent_s)
        else:
            print(json.dumps(design(), indent=2, allow_nan=False))
    except (
        ValueError,
        TypeError,
        KeyError,
        IndexError,
        RuntimeError,
        ArithmeticError,
        ImportError,
        OSError,
    ) as exc:
        refusal(
            exc,
            f"unsupported excitation study ({exc})",
            "Verify prior grids, solver convergence, fresh SSD path and cumulative budget.",
        )
