"""Predict the next hydrogen correlation step, then evaluate it with an external, pinned orbital library."""

import argparse
import gc
import hashlib
import hmac
import itertools
import json
import math
import os
import resource
import sys
import time
import zipfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import five_zeta
import score
import stretch
import surface
from study import DomainError, check, read_json, refusal, report

LOCK = "H2.six-lock.json"
RAW = "H2.six.json"
SCORE = "H2.six-score.json"
WHEEL = "8d20ea9075fa100bff28f7562333c1fc75c9723215ba4d498e05e6fa8e1594a8"
JK = "aug-cc-pv5z-jkfit"
POWERS = {"primary": 3.0, "slow": 2.5, "fast": 3.5}


def library(path):
    """Read only hydrogen shells from the BSE 0.12 wheel. Never import code from it."""
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
        check(hmac.compare_digest(digest, WHEEL), "different basis library")
        with zipfile.ZipFile(stream) as archive:
            return tuple(shells(archive, k) for k in ("aug-cc-pV6Z", "aug-cc-pV6Z-RIFIT"))


def shells(archive, name):
    def hydrogen(key):
        return read_json(archive.read("basis_set_exchange/data/" + key))["elements"]["1"]

    parts = hydrogen(hydrogen(name + ".1.table.json"))["components"]
    result = []
    for key in parts:
        for shell in hydrogen(key)["electron_shells"]:
            (l,) = shell["angular_momentum"]
            exponents = shell["exponents"]
            # Keep generally contracted functions intact but drop primitive rows with no contribution.
            rows = []
            for values in zip(exponents, *shell["coefficients"], strict=True):
                row = list(map(float, values))
                if any(row[1:]):
                    rows.append(row)
            result.append([l, *rows])
    return sorted(result, key=lambda s: (s[0], -s[1][0]))


def extended(aux):
    """Add a logarithmic midpoint in every gap of an uncontracted auxiliary radial sequence."""
    result = list(aux)
    check(all(len(s) == 2 and len(s[1]) == 2 for s in aux), "contracted auxiliary shell")
    for l in sorted({s[0] for s in aux}):
        exps = sorted(s[1][0] for s in aux if s[0] == l)
        result.extend([l, [math.sqrt(a * b), 1.0]] for a, b in itertools.pairwise(exps))
    return sorted(result, key=lambda s: (s[0], -s[1][0]))


def design():
    old = five_zeta.protocol()
    four, five = [score.load_diagnostic(name) for name in ("H2.qz.json", "H2.5z.json")]
    check(
        all(
            b["r_A"] == old["r_A"]
            and b["bond_A"] == old["bond_A"]
            and b["frozen_core_per_H"] == 0
            and b["pyscf"] == old["pyscf"]
            and [c["orientation"] for c in b["curves"]] == old["orientations"]
            for b in (four, five)
        )
        and four["basis"] == "aug-cc-pvqz"
        and five["basis"] == "aug-cc-pv5z",
        "different rigid counterpoise inputs",
    )

    def correlation(b):
        pair = np.array([c["energies_K"] for c in b["curves"]])
        check(pair.shape == (9, 26, 2) and np.isfinite(pair).all(), "incomplete earlier grid")
        return pair[:, :, 1] - pair[:, :, 0]

    previous = correlation(five) - correlation(four)
    predictions = {"zero": np.zeros_like(previous).tolist()}
    for name, p in POWERS.items():
        predictions[name] = (previous * ((5**-p - 6**-p) / (4**-p - 5**-p))).tolist()
    controls = [[i, r] for r in (2.70, 3.32, 5.50) for i in (0, 4, 8)]
    jobs = [["six", i, r] for r in old["r_A"] for i in range(9)]
    jobs += [[tag, i, r] for i, r in controls for tag in ("five", "repeat", "wide5", "wide6")]
    return report(
        schema="fchem.h2.six-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            k: score.DIAGNOSTICS[k]
            for k in (
                "H2.qz.json",
                "H2.5z.json",
                "H2.5z-lock.json",
                "H2.basis-limit-lock.json",
                "H2.basis-limit.json",
            )
        },
        **{k: old[k] for k in ("orientations", "r_A", "bond_A", "pyscf", "T_K")},
        hartree_K=surface.HARTREE_K,
        wheel_sha256=WHEEL,
        orbital="aug-cc-pV6Z",
        auxiliary="aug-cc-pV6Z-RIFIT",
        revision=1,
        jk=JK,
        dimensions=[508, 476, 756],
        jobs=jobs,
        controls=controls,
        workers=4,
        max_worker_MiB=3456,
        time_limit_s=2500,
        gas_limit_s=380,
        powers=POWERS,
        predictions_K=predictions,
        limits={
            "repeat_K": 0.002,
            "replay_K": 0.01,
            "fit_K": 0.05,
            "absolute_K": 0.15,
            "relative": 0.3,
            "min_hits": 211,
            "well_mean_K": 0.1,
            "gas": 0.10,
            "slice": 0.05,
            "switch": 0.05,
            "tail": 0.001,
        },
        rules=[
            "Hold out all 234 rigid 6Z correlation energies. Previous electronic and gas comparisons exposed.",
            "Test p=3. Also publish p=2.5,3.5 and no additional shift. Predict the correlation step only.",
            "At least 211 steps within max(0.15 K, 30% absolute step). Mean signed error within 0.10 K at each of 3.15, 3.32, 3.48 A.",
            "Expect primary MAE below half the no-shift MAE. Report every signed error including each radial region.",
            "Tighter rotated repeats and 5Z replays on nine poses. Compare the correlation step with both fits enlarged.",
            "Integrate only after repeat, replay and fit checks pass. Keep the previous rotating response and QZ increment.",
            "At 19 A keep 5Z RHF. Require classical and coupled primary B2 errors within 0.10 cm3/mol at each temperature including three paired SE.",
            "Also use full 6Z MP2 and a new 5/6 p=3 correlation extrapolation. Report matched values with the original tail for both.",
            "Predict negative full 6Z matched B2 at 100 K and positive at other temperatures by three SE. Report every residual without tuning.",
        ],
    )


def protocol():
    lock = score.load_diagnostic(LOCK)
    check(lock == design(), "changed sixth-basis experiment")
    return lock


def point(job, cfg, bases, start):
    from pyscf import df, gto, lib, mp, scf

    tick = time.monotonic()
    check(lib.num_threads() == 1 and tick - start < cfg["time_limit_s"] - 90, "worker count or time exceeded")
    tag, i, r = job
    orbital, ri = bases
    small = tag in ("five", "wide5")
    repeat = tag == "repeat"
    wide = tag.startswith("wide")
    basis = "aug-cc-pv5z" if small else orbital
    jk = extended(gto.basis.load(JK, "H")) if wide else JK
    aux = extended(ri) if wide else ("aug-cc-pv5z-ri" if small else ri)
    xyz = stretch.geometry(cfg["orientations"][i], r, cfg["bond_A"], cfg["bond_A"])
    shared = None
    results = []
    for a, b in (("H", "ghost-H"), ("ghost-H", "H"), ("H", "H")):
        atoms = list(zip((a, a, b, b), xyz, strict=True))
        if repeat:
            atoms = [(s, np.roll(x, 1)) for s, x in atoms[2:] + atoms[:2]]
        mol = gto.M(atom=atoms, basis=basis, unit="Angstrom", verbose=0, max_memory=1100)
        check(
            mol.nao == (320 if small else 508) and mol.nelectron == (4 if a == b else 2),
            "incorrect orbital or electron count",
        )
        # The three fragments share the Gaussian functions and centres. Only nuclear charges change.
        # Independently rebuild the rotated repeats without this optimization.
        if shared is None or repeat:
            shared = df.DF(mol, auxbasis=jk)
            shared.build()
        else:
            check(
                np.array_equal(mol.atom_coords(), shared.mol.atom_coords())
                and np.array_equal(
                    mol.intor_symmetric("int1e_ovlp"), shared.mol.intor_symmetric("int1e_ovlp")
                ),
                "incompatible ghost basis",
            )
        mf = scf.RHF(mol).density_fit(with_df=shared)
        mf.chkfile = None
        mf.conv_tol, mf.conv_tol_grad = (1e-12, 1e-8) if repeat or wide else (1e-10, 1e-6)
        mf.max_cycle = 100
        hf = mf.kernel()
        check(mf.converged and math.isfinite(hf), "unresolved hydrogen reference")
        second = mp.MP2(mf, frozen=0).density_fit(auxbasis=aux)
        # Bound the auxiliary batch separately from the persistent JK tensor.
        second.max_memory = 350
        second.kernel(with_t2=False)
        check(math.isfinite(second.e_corr) and second.e_corr < 0, "unresolved MP2 correlation")
        results.append([float(hf), float(second.e_corr), float(second.e_tot)])
        del second, mf, mol
        if repeat:
            shared = None
        gc.collect()
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(
        peak < cfg["max_worker_MiB"] and time.monotonic() - start < cfg["time_limit_s"],
        "sixth-basis resource limit",
    )
    return {"job": job, "hartree": results, "wall_s": time.monotonic() - tick, "peak_MiB": peak}


def worker(job, cfg, bases, start):
    # DomainError needs two constructor arguments, which exception pickling loses.
    try:
        return point(job, cfg, bases, start)
    except DomainError as exc:
        raise ValueError(f"{job}: {exc}") from None


def calculate(path, output, spent):
    import pyscf

    start = time.monotonic()
    cfg = protocol()
    check(0 <= spent < cfg["time_limit_s"] - 90, "exhausted cumulative electronic budget")
    cfg["time_limit_s"] -= spent
    check(
        pyscf.__version__ == cfg["pyscf"]
        and os.environ.get("PYSCF_TMPDIR")
        and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
        and not output.exists(),
        "check solver version, scratch and new output path",
    )
    bases = library(path)
    rows = []
    with ProcessPoolExecutor(max_workers=cfg["workers"]) as pool:
        pending = []
        for job in cfg["jobs"]:
            pending.append(pool.submit(worker, job, cfg, bases, start))
            if len(pending) == cfg["workers"] * 2:
                rows.append(pending.pop(0).result())
                if len(rows) == 1 or len(rows) % 9 == 0:
                    print(
                        len(rows),
                        "of",
                        len(cfg["jobs"]),
                        "in",
                        round(time.monotonic() - start, 1),
                        "s, peak MiB",
                        math.ceil(max(x["peak_MiB"] for x in rows)),
                        file=sys.stderr,
                        flush=True,
                    )
        rows.extend(f.result() for f in pending)
    elapsed = time.monotonic() - start
    check(elapsed < cfg["time_limit_s"], "sixth-basis deadline exceeded")
    raw = report(
        schema="fchem.h2.six.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[LOCK],
        pyscf=pyscf.__version__,
        wheel_sha256=WHEEL,
        workers=cfg["workers"],
        prior_charge_s=spent,
        elapsed_s=elapsed,
        rows=rows,
    )
    blob = json.dumps(raw, indent=2, allow_nan=False)
    with output.open("x") as f:
        print(blob, file=f)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wheel", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--spent-s", type=int, default=0, help="seconds already charged to this run")
    args = parser.parse_args()
    try:
        if args.wheel is None and args.output is None:
            print(json.dumps(design(), indent=2, allow_nan=False))
        else:
            check(args.wheel and args.output, "supply a wheel and a new output path")
            calculate(args.wheel, args.output, args.spent_s)
    except (
        ValueError,
        RuntimeError,
        ArithmeticError,
        KeyError,
        IndexError,
        TypeError,
        OSError,
        ImportError,
    ) as exc:
        refusal(
            exc,
            f"unsupported sixth-basis study ({exc})",
            "Check the archived grids, wheel version, resources and solver.",
        )
