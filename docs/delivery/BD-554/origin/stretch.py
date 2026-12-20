"""Single-budget monomer plus counterpoise calculation for the independent H₂ bond displacements."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import FIRST_COMPLETED, ProcessPoolExecutor, wait
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import stretch_bond as bond
import well
from study import check, refusal, report


def geometry(angle, r, left, right):
    a, b, phi, _ = angle
    u = left / 2 * np.array([np.sqrt(1 - a * a), 0.0, a])
    v = right / 2 * np.array([np.sqrt(1 - b * b) * np.cos(phi), np.sqrt(1 - b * b) * np.sin(phi), b])
    z = np.array([0.0, 0.0, r])
    return (u, -u, z + v, z - v)


def point(job, cfg, start):
    from pyscf import lib

    tick = time.monotonic()
    check(lib.num_threads() == 1 and tick - start < cfg["time_limit_s"] - 60, "thread or time limit")
    if job[0] == "isolated":
        z = job[1] / 2
        atoms = [("H", (0, 0, z)), ("H", (0, 0, -z))]
        values = [float(well.state(atoms, cfg["basis"], tol=cfg["tolerances"])[3])]
    else:
        grid, i, r, n, j, k = job
        repeat = grid == "repeat"
        angle = cfg["coarse" if repeat else grid][i]
        lengths = cfg["rules"][str(n)]["length_A"]
        loc = geometry(angle, r, lengths[j], lengths[k])

        def energy(a, b):
            atoms = list(zip((a, a, b, b), loc, strict=True))
            return well.state(
                atoms,
                cfg["basis"],
                mode="repeat" if repeat else "fit",
                tol=cfg["repeat_tolerances" if repeat else "tolerances"],
            )

        ea = energy("H", "ghost-H")
        eb = energy("ghost-H", "H")
        both = energy("H", "H")
        if j == k and angle[0] == angle[1]:
            check(np.max(abs(ea - eb)) * cfg["hartree_K"] < 0.01, "unequal equivalent ghost energies")
        values = [e.tolist() for e in (ea, eb, both)]
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(
        peak < cfg["max_worker_MiB"]
        and time.monotonic() - start < cfg["time_limit_s"]
        and np.isfinite(values).all(),
        "electronic calculation exceeded limits or diverged",
    )
    return {"job": job, "hartree": values, "peak_MiB": peak, "wall_s": time.monotonic() - tick}


def collect(pool, jobs, cfg, start, log, *, worker=point, interval=36):
    data = [None] * len(jobs)
    it = iter(enumerate(jobs))
    pending = {}

    def submit():
        item = next(it, None)
        if item is not None:
            i, job = item
            pending[pool.submit(worker, job, cfg, start)] = i

    for _ in range(cfg["workers"]):
        submit()
    for count in range(1, len(jobs) + 1):
        task = next(iter(wait(pending, return_when=FIRST_COMPLETED).done))
        index = pending.pop(task)
        try:
            row = task.result()
        except Exception as exc:
            raise RuntimeError(f"Failed {jobs[index]}: {exc}") from exc
        check(row["job"] == jobs[index], "changed stretch geometry")
        data[index] = row
        print(json.dumps(row, allow_nan=False), file=log, flush=True)
        if count == 1 or count % interval == 0 or count == len(jobs):
            print(
                f"{count}/{len(jobs)} {row['job']} {time.monotonic() - start:.1f}s peak {row['peak_MiB']:.1f} MiB",
                file=sys.stderr,
                flush=True,
            )
        submit()
    return data


def calculate(log, spent):
    import pyscf

    start = time.monotonic() - spent
    lock = bond.protocol()
    check(
        pyscf.__version__ == lock["pyscf"] and type(spent) is int and 0 <= spent < lock["time_limit_s"] - 60,
        "unsupported environment or prior time",
    )
    cfg = {k: v for k, v in lock.items() if k != "jobs"}
    with ProcessPoolExecutor(max_workers=lock["workers"]) as pool:
        monomer = collect(pool, [["isolated", r] for r in lock["bond_A"]], cfg, start, log)
        state = bond.analyze(lock, [row["hartree"][0] for row in monomer])
        print(json.dumps(state, allow_nan=False), file=sys.stderr, flush=True)
        cfg["rules"] = state["rules"]
        pairs = collect(pool, lock["jobs"], cfg, start, log)
    elapsed = time.monotonic() - start
    check(elapsed < lock["time_limit_s"], "time budget exceeded")
    return report(
        schema="fchem.h2.stretch.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.stretch-lock.json"],
        pyscf=pyscf.__version__,
        previous_s=spent,
        workers=lock["workers"],
        elapsed_s=elapsed,
        peak_worker_MiB=max(r["peak_MiB"] for r in monomer + pairs),
        isolated=monomer,
        bond=state,
        pairs=pairs,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("output", type=Path)
    cli.add_argument("--spent-seconds", type=int, default=0)
    args = cli.parse_args()
    try:
        dest = args.output
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and dest.parent.is_dir()
            and not os.path.lexists(dest),
            "use fresh output and scratch",
        )
        with dest.with_suffix(".progress.jsonl").open("x") as log:
            data = json.dumps(calculate(log, args.spent_seconds), allow_nan=False, indent=2)
        with dest.open("x") as out:
            print(data, file=out)
    except (
        OSError,
        KeyError,
        IndexError,
        TypeError,
        ValueError,
        ArithmeticError,
        RuntimeError,
        ImportError,
    ) as exc:
        print(str(exc), file=sys.stderr)
        refusal(
            exc,
            "incomplete bond experiment",
            "Review the radial domain, CP convergence and execution budget.",
        )
