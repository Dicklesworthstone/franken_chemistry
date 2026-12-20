"""Compare factorized and stock full-counterpoise energies on an exposed hydrogen pose."""

import sys
import time
from pathlib import Path

import numpy as np
from pyscf import lib

sys.path.insert(0, str(Path(__file__).resolve().parent))
import correlation
import quintet_lock
import well
from study import check, refusal


def run():
    check(lib.num_threads() == 1, "use one thread")
    _, raw, *_ = quintet_lock.inputs()
    row = raw["curves"][4]
    r = 3.32
    prior = row["energies_K"][raw["r_A"].index(r)]
    times = []
    cpu = []
    for evaluate in [well.state, correlation.point]:
        t = time.monotonic()
        started = time.process_time()
        energy = correlation.interaction("H", raw["bond_A"], row["orientation"], r, raw["basis"], evaluate)
        times.append(time.monotonic() - t)
        cpu.append(time.process_time() - started)
        error = float(np.max(abs(energy - prior)))
        print(evaluate.__module__, "wall_s", times[-1], "cpu_s", cpu[-1], "max_K", error, flush=True)
        check(error < 1e-4, "unmatched counterpoise energies")
    print("Wall time ratio", times[1] / times[0])
    print("CPU time ratio", cpu[1] / cpu[0])


if __name__ == "__main__":
    try:
        run()
    except (OSError, KeyError, ValueError, ArithmeticError, RuntimeError, TypeError) as exc:
        refusal(exc, "unresolved RI control", "Check PySCF, one-thread execution and the frozen TZ inputs.")
