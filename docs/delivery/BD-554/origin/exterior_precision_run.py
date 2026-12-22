"""Prepare the sealed H2 study. Only an explicit one-shot invocation starts the solver."""

import argparse
import hashlib
import math
import os
import sys
import time
from pathlib import Path

START = time.monotonic()
sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_precision as proposal
import exterior_precision_check as audit
import tilt
import triple
from study import DomainError, check, refusal, report

SCHEDULE = "29f18294153fde21f1b60f76aeae64b691b5745711455f087a01ac410eafaff0"
BLAS = ("VECLIB_MAXIMUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "BLIS_NUM_THREADS")


def prepare():
    plan = audit.protocol()
    check(audit.schedule_digest(plan) == SCHEDULE, "precision schedule differs from the sealed proposal")
    for job in plan["jobs"]:
        for atoms, pair in zip(triple.fragments(plan, job), audit.FRAGMENTS, strict=True):
            expected = audit.atoms(plan, job, pair)
            for (symbol, xyz), row in zip(atoms, expected, strict=True):
                check(
                    symbol == row[0]
                    and all(abs(x - y) <= 5e-12 for x, y in zip(xyz, row[1:], strict=True)),
                    "solver inputs differ from registered geometry",
                    "Check both ghost labels, molecule exchange and the tight-profile rotation.",
                )
    return plan


def charge(plan, spent, startup):
    """The plan already charges 20 seconds for startup. Round any excess up, never down."""
    check(type(spent) is int and spent >= 0 and math.isfinite(startup) and startup >= 0, "invalid charge")
    prior = spent + max(0, math.ceil(startup - 20))
    check(
        prior < plan["max_s"] - 180,
        "insufficient remaining precision budget",
        "Keep prior charges and withhold the experiment if the complete study no longer fits.",
    )
    return prior


def calculate(plan, directory, spent, expected):
    check(expected == SCHEDULE == audit.schedule_digest(plan), "wrong schedule digest")
    charge(plan, spent, 0)
    check(not os.path.lexists(directory) and directory.parent.is_dir(), "use a fresh run directory")
    check(
        os.environ.get("OMP_NUM_THREADS") == os.environ.get("OMP_THREAD_LIMIT") == "1"
        and all(os.environ.get(key) == str(plan["blas_threads"]) for key in BLAS),
        "wrong thread limits",
        "Use one worker, one OpenMP thread and five BLAS threads.",
    )
    # Set scratch before importing PySCF, which reads its configuration at import.
    directory.mkdir(mode=0o700)
    scratch = directory / "scratch"
    scratch.mkdir(mode=0o700)
    os.environ["PYSCF_TMPDIR"] = str(scratch.resolve())
    with (directory / "schedule.json").open("xb") as f:
        f.write(tilt.encode(plan))
    import pyscf

    check(pyscf.__version__ == plan["pyscf"], "wrong PySCF version")
    prior = charge(plan, spent, time.monotonic() - START)
    path = directory / "ledger.json"
    data = triple.run_jobs(path, prior, plan, proposal.ARCHIVE, audit.LEDGER, record_geometry=True)
    data.update(input_kind="unverified", schedule_sha256=SCHEDULE)
    audit.check_layout(data, plan)
    check(data["elapsed_s"] + prior < plan["max_s"], "precision budget exhausted")
    blob = tilt.encode(data)
    check(len(blob) <= audit.READ_LIMIT, "precision ledger exceeds the checker limit")
    with path.open("xb") as f:
        f.write(blob)
    return report(
        ledger=str(path),
        sha256=hashlib.sha256(blob).hexdigest(),
        input_kind=data["input_kind"],
        charged_s=data["elapsed_s"] + prior + plan["fixed_charge_s"],
        peak_MiB=max(row["peak_MiB"] for row in data["rows"]),
    )


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        raise DomainError(
            "unsupported precision run arguments",
            "Use no arguments for a dry check. Execution needs --directory, --schedule-sha256 and --spent-s.",
        )


class Once(argparse.Action):
    """Never let a later option silently reset the prior charge or the experiment identity."""

    def __call__(self, parser, namespace, values, option_string=None):
        check(
            getattr(namespace, self.dest) is None,
            f"repeated precision option {option_string}",
            "Supply each option once and include all prior charges.",
        )
        setattr(namespace, self.dest, values)


def main():
    parser = Arguments(description=__doc__, allow_abbrev=False)
    parser.add_argument("--directory", type=Path, action=Once)
    parser.add_argument("--schedule-sha256", action=Once)
    parser.add_argument("--spent-s", type=int, action=Once)
    args = parser.parse_args()
    plan = prepare()
    if not any(v is not None for v in vars(args).values()):
        return report(
            dry_run=True,
            schedule_sha256=SCHEDULE,
            jobs=len(plan["jobs"]),
            fragments=len(plan["jobs"]) * len(audit.FRAGMENTS),
            max_solver_s=plan["max_s"],
            total_limit_s=plan["total_limit_s"],
        )
    if any(v is None for v in vars(args).values()):
        parser.error("execution requires --directory, --schedule-sha256 and --spent-s")
    return calculate(plan, args.directory, args.spent_s, args.schedule_sha256)


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(main()))
    except (ValueError, OSError, ImportError, RuntimeError, ArithmeticError, KeyError, TypeError) as exc:
        refusal(
            exc,
            f"precision run unavailable ({exc})",
            "Keep the failure and charges. Check the schedule, environment and complete budget before any run.",
        )
