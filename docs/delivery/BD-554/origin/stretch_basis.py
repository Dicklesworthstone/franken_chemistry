"""Measure the basis dependence of the H2 bond correction at matched displaced poses."""

import argparse
import gc
import hashlib
import json
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import charge
import five_zeta
import score
import stretch
import stretch_bond
import well
from study import check, read_json, refusal, report

TRAIN = (2.25, 2.7, 3.32, 4.12, 5.5, 7.7)
HOLD = (2.4, 2.95, 3.64, 4.8, 6.7, 11.0)
LOCK = "H2.stretch-basis-lock.json"
RAW = "H2.stretch-basis.json"
PRED = "H2.stretch-basis-prediction.json"
SCORE = "H2.stretch-basis-score.json"
PATHS = "H2.stretch-basis-paths.json"
SCHEMA = "fchem.h2.stretch-basis.v1"


def schedule(orientations):
    """Keep every polar pair in each reserve. Rotate the azimuthal index through all nine cells."""

    def jobs(tag, i, r):
        a, b, *_ = orientations[i]
        return [[tag, i, r, j, k] for j in range(2) for k in range(2) if a != b or j <= k]

    training = [job for r in TRAIN for i in range(9) for job in jobs("train", i, r)]
    control = [["rigid", i, r, 0, 0] for i, r in [(0, 2.7), (4, 3.32), (8, 5.5)]]
    control += [["repeat", i, r, 0, 1] for i, r in [(1, 2.7), (5, 3.32), (6, 4.12)]]
    reserved = [[3 * g + (g + j) % 3, r] for j, r in enumerate(HOLD) for g in range(3)]
    held = [job for i, r in reserved for job in jobs("hold", i, r)]
    return training, control, held, reserved


def design():
    old = stretch_bond.protocol()
    corr = well.protocol()
    mp = five_zeta.protocol()
    _, response, gas = score.hydrogen_stretch()
    check(
        old["coarse"] == corr["orientations"] == mp["orientations"]
        and old["r_A"] == corr["r_A"] == mp["r_A"]
        and old["pyscf"] == corr["pyscf"] == mp["pyscf"]
        and old["rigid_A"] == corr["bond_A"] == mp["bond_A"]
        and response["rotation"]["integrate"]
        and gas["cutoff_A"] == 19,
        "different bond conventions",
    )
    train, control, held, poses = schedule(old["coarse"])
    check(
        (len(train), len(control), len(held)) == (180, 6, 60)
        and all(r in old["r_A"] for r in (*TRAIN, *HOLD))
        and not set(TRAIN) & set(HOLD),
        "invalid basis response schedule",
    )
    return report(
        schema="fchem.h2.stretch-basis-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            key: score.DIAGNOSTICS[key]
            for key in (
                "H2.well.json",
                "H2.5z.json",
                "H2.stretch.json",
                "H2.stretch-lock.json",
                "H2.stretch-score.json",
                "H2.stretch-relax.json",
                "H2.stretch-paths.json",
            )
        },
        pyscf=old["pyscf"],
        qz=corr["basis"],
        five=mp["basis"],
        hartree_K=old["hartree_K"],
        rigid_A=old["rigid_A"],
        rule=score.load_diagnostic("H2.stretch-score.json")["bond"]["rules"]["2"],
        orientations=old["coarse"],
        r_A=old["r_A"],
        T_K=old["T_K"],
        training_A=list(TRAIN),
        reserved=poses,
        jobs=train + control + held,
        training_count=len(train),
        tolerances=old["tolerances"],
        repeat_tolerances=old["repeat_tolerances"],
        workers=6,
        max_worker_MiB=2280,
        time_limit_s=2850,
        repeat_K=0.002,
        rigid_K=0.01,
        shift_floor_K=0.05,
        spin_floor_K=0.005,
        fraction=0.10,
        gas_limit=0.1,
        spin_limit=0.01,
        rules=[
            "All-electron fitted RHF, RI-MP2 at 5Z and RI-MP2 through CCSD(T) at QZ. Subtract both ghosts.",
            "Recompute three rigid controls. Repeat mixed nodes with exchanged centers, rotated axes and tighter thresholds.",
            "At every node subtract the rigid value, then subtract the TZ displacement response. Separate MP2 and CCSD(T)-MP2.",
            "PCHIP on r^6 times each mixed difference at each orientation and node pair. Hold scaled ends constant. Use r^5 as sensitivity.",
            "Reserve 18 other poses. Predict the two weighted changes and their sum against the larger-basis response, within max(.05 K,10% absolute).",
            "For the change from J=0 to each of the six rotating laws require max(.005 K,10% absolute) on both terms and sum.",
            "Require numerical controls and all primary displacement checks before B2. Also require all rotation checks for centrifugal B2.",
            "Same 19 A boundary, proton masses, normal fractions, seeds, 16/32/64 slices and effective inertia as stretch. Pair within blocks.",
            "Predict that using larger-basis responses decreases B2 at 100 K by less than .1 cm3/mol, leaving it positive.",
            "Expect centrifugal change remains positive at 400 K. For signs and upper limits include three paired SE.",
            "Require r^5 vs r^6 shifts within .1 for averaged gas and .01 for centrifugal changes including three SE at all T.",
            "No new reference, fit to gas data or dense-fluid inference. Retain failures.",
        ],
    )


def protocol():
    lock = score.load_diagnostic(LOCK)
    check(lock == design(), "changed response plan")
    return lock


def point(job, cfg, start):
    from pyscf import lib, mp

    tick = time.monotonic()
    check(
        lib.num_threads() == 1 and tick - start < cfg["time_limit_s"] - 120,
        "response resource limit",
    )
    mode, i, r, j, k = job
    angle = cfg["orientations"][i]
    y = cfg["rule"]["length_A"] if mode != "rigid" else [cfg["rigid_A"]]
    loc = stretch.geometry(angle, r, y[j], y[k])
    repeat = mode == "repeat"
    tol = cfg["repeat_tolerances" if repeat else "tolerances"]

    def state(a, b, high):
        atoms = list(zip((a, a, b, b), loc, strict=True))
        if not high:
            return well.state(
                atoms, cfg["qz"], mode="repeat" if repeat else "fit", tol=tol, incore_cc=cfg["incore_cc"]
            )
        if repeat:
            atoms = [(atom, np.roll(xyz, 1)) for atom, xyz in atoms[2:] + atoms[:2]]
        mf = charge.reference(atoms, cfg["five"])
        mf.conv_tol, mf.conv_tol_grad = tol[:2]
        hf = charge.solve(mf)
        second = mp.MP2(mf, frozen=0).density_fit(auxbasis=cfg["five"] + "-ri")
        second.kernel(with_t2=False)
        return np.array([hf, second.e_tot])

    key = cfg["stage"]
    values = []
    for a, b in (("H", "ghost-H"), ("ghost-H", "H"), ("H", "H")):
        values.append(state(a, b, key == "five"))
        gc.collect()
    check(np.isfinite(values).all(), "nonfinite counterpoise state")
    if j == k and angle[0] == angle[1]:
        check(
            max(abs(values[0] - values[1])) * cfg["hartree_K"] < cfg["rigid_K"],
            "fragment symmetry failure",
        )
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(
        peak < cfg["max_worker_MiB"] and time.monotonic() - start < cfg["time_limit_s"],
        "response budget exceeded",
    )
    row = {
        "job": job,
        "lock": cfg["_digest"],
        "hartree": {key: [v.tolist() for v in values]},
        "wall_s": time.monotonic() - tick,
        "peak_MiB": peak,
    }
    if key == "qz":
        first = cfg["five_rows"][tuple(job)]
        check(first["job"] == job, "different displacement")
        row["hartree"]["five"] = first["hartree"]["five"]
        row["wall_s"] += first["wall_s"]
        row["peak_MiB"] = max(peak, first["peak_MiB"])
    return row


def restored(lock, spent, source, digest, *, five_only=False):
    from stretch_basis_check import validate

    if source is None:
        check(digest is None, "digest without ledger")
        return {}
    blob = source.read_bytes()
    check(
        spent > 0 and hashlib.sha256(blob).hexdigest() == digest,
        "unverified prior ledger",
    )
    available = {tuple(job): job for job in lock["jobs"]}
    completed = {}
    for line in blob.splitlines():
        row = read_json(line)
        # A genuine digest of a different experiment still cannot identify the basis or bond rule.
        check(
            isinstance(row, dict) and row.get("lock") == lock.get("_digest", score.DIAGNOSTICS[LOCK]),
            "different response ledger protocol",
        )
        key = tuple(row["job"])
        check(key in available and key not in completed, "changed or repeated job")
        validate(row, available[key], lock, five_only=five_only)
        check(row["wall_s"] <= spent, "uncharged previous computation")
        completed[key] = row
    check(
        completed and sum(z["wall_s"] for z in completed.values()) <= spent * lock["workers"],
        "inconsistent previous work",
    )
    return completed


def recover_five(lock, spent, source, digest, completed):
    first = restored(lock, spent, source, digest, five_only=True)
    for key in first.keys() & completed.keys():
        check(
            first[key]["hartree"]["five"] == completed[key]["hartree"]["five"]
            and first[key]["wall_s"] <= completed[key]["wall_s"]
            and first[key]["peak_MiB"] <= completed[key]["peak_MiB"],
            "inconsistent overlapping 5Z records",
        )
    pending = {key: row for key, row in first.items() if key not in completed}
    check(not first or pending, "no additional first-stage rows")
    check(
        sum(row["wall_s"] for row in (pending | completed).values()) <= spent * lock["workers"],
        "inconsistent combined work",
    )
    return pending


def calculate(
    log,
    first_log,
    spent,
    source,
    digest,
    *,
    load=protocol,
    name=LOCK,
    schema=SCHEMA,
    five_source=None,
    five_digest=None,
    incore_cc=False,
    publish=None,
):
    import pyscf

    start = time.monotonic() - spent
    lock = dict(load(), _digest=score.DIAGNOSTICS[name])
    check(
        ("forecast_count" in lock) == (publish is not None)
        and (publish is None or (not spent and source is None and five_source is None)),
        "a prospective run requires a fresh calculation and a forecast before the reserve",
    )
    check(
        type(spent) is int and 0 <= spent < lock["time_limit_s"] - 120 and pyscf.__version__ == lock["pyscf"],
        "unsupported solver or retry time",
    )
    completed = restored(lock, spent, source, digest)
    first = recover_five(lock, spent, five_source, five_digest, completed)
    resumed_five = len(first)
    resumed_count = len(completed)
    for row in completed.values():
        print(json.dumps(row, allow_nan=False), file=log, flush=True)
    pending = [job for job in lock["jobs"] if tuple(job) not in completed]
    check(pending, "all response jobs already finished")
    # Separate processes keep one basis's high-water allocations out of the other.
    cfg = {k: v for k, v in lock.items() if k != "jobs"}
    cfg["incore_cc"] = incore_cc
    for row in first.values():
        print(json.dumps(row, allow_nan=False), file=first_log, flush=True)

    def paired_batch(jobs):
        missing = [job for job in jobs if tuple(job) not in first]
        if missing:
            with ProcessPoolExecutor(max_workers=lock["workers"]) as pool:
                new = stretch.collect(
                    pool, missing, dict(cfg, stage="five"), start, first_log, worker=point, interval=12
                )
            first.update({tuple(z["job"]): z for z in new})
        with ProcessPoolExecutor(max_workers=lock["workers"]) as pool:
            rest = stretch.collect(
                pool, jobs, dict(cfg, stage="qz", five_rows=first), start, log, worker=point, interval=6
            )
        completed.update({tuple(z["job"]): z for z in rest})
        return rest

    if publish is None:
        paired_batch(pending)
    else:
        forecast_first(pending, lock["forecast_count"], paired_batch, publish)
    rows = [completed[tuple(job)] for job in lock["jobs"]]
    elapsed = time.monotonic() - start
    check(elapsed < lock["time_limit_s"], "response time limit")
    return report(
        schema=schema,
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=lock["_digest"],
        elapsed_s=elapsed,
        previous_s=spent,
        recovered=resumed_count,
        previous_sha256=digest,
        recovered_five=resumed_five,
        previous_five_sha256=five_digest,
        incore_cc=incore_cc,
        workers=lock["workers"],
        pyscf=pyscf.__version__,
        peak_worker_MiB=max(z["peak_MiB"] for z in rows),
        rows=rows,
    )


def forecast_first(jobs, count, compute, publish):
    """Do not dispatch even the first basis of any reserved pair until publication succeeds."""
    check(type(count) is int and 0 < count < len(jobs), "invalid prospective split")
    prefix = compute(jobs[:count])
    check([row["job"] for row in prefix] == jobs[:count], "different prospective prefix")
    publish(prefix)
    compute(jobs[count:])


def run(make=design, load=protocol, name=LOCK, schema=SCHEMA, *, forecast=None):
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--design", action="store_true")
    group.add_argument("--output", type=Path)
    parser.add_argument("--spent-seconds", type=int, default=0)
    parser.add_argument("--resume", type=Path, help="complete paired rows from the same locked run")
    parser.add_argument("--sha256", help="digest of the prior progress log")
    parser.add_argument("--resume-five", type=Path, help="reuse matching first-stage 5Z rows")
    parser.add_argument("--five-sha256", help="digest of the prior 5Z log")
    parser.add_argument("--incore-cc", action="store_true", help="hold CC iteration scratch in memory")
    args = parser.parse_args()
    try:
        if args.design:
            print(json.dumps(make(), allow_nan=False, indent=2))
        else:
            dest = args.output
            prediction = dest.with_suffix(".prediction.json")
            if forecast is not None:
                check(
                    args.spent_seconds == 0
                    and args.resume is None
                    and args.resume_five is None
                    and not os.path.lexists(prediction),
                    "prospective forecasts require a fresh run",
                )

            def publish(prefix):
                blob = (json.dumps(forecast(prefix), allow_nan=False, indent=2) + "\n").encode()
                with prediction.open("xb") as handle:
                    handle.write(blob)
                    handle.flush()
                    os.fsync(handle.fileno())
                check(prediction.read_bytes() == blob, "unreadable prospective forecast")
                print(
                    "Forecast before reserve", hashlib.sha256(blob).hexdigest(), file=sys.stderr, flush=True
                )

            check(
                os.getenv("PYSCF_TMPDIR")
                and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
                and dest.parent.is_dir()
                and not os.path.lexists(dest),
                "fresh paths required",
            )
            with (
                dest.with_suffix(".progress.jsonl").open("x") as log,
                dest.with_suffix(".five.jsonl").open("x") as first_log,
            ):
                payload = json.dumps(
                    calculate(
                        log,
                        first_log,
                        args.spent_seconds,
                        args.resume,
                        args.sha256,
                        load=load,
                        name=name,
                        schema=schema,
                        five_source=args.resume_five,
                        five_digest=args.five_sha256,
                        incore_cc=args.incore_cc,
                        publish=publish if forecast is not None else None,
                    ),
                    allow_nan=False,
                    indent=2,
                )
            with dest.open("x") as f:
                print(payload, file=f)
    except (
        ValueError,
        KeyError,
        IndexError,
        TypeError,
        OSError,
        RuntimeError,
        ArithmeticError,
        ImportError,
    ) as exc:
        print(str(exc), file=sys.stderr)
        refusal(
            exc,
            "incomplete basis response",
            "Check both bases, displacement order, fragment energies and budget.",
        )


if __name__ == "__main__":
    run()
