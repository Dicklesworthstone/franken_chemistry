"""Regenerate all four two-feed forecasts from an offline archive, without opening the score tables."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import mkdtemp

sys.path.insert(0, str(Path(__file__).resolve().parent))
from surface_trial import HERE, archive, check, digest, load, report


RUNS = (("freeze", "predict", "forecast"), ("phase", "phase", "bubbles"),
        ("transfer", "transfer", "transfer"), ("opt", "opt", "opt"))
# The published transfer.py reads coefficients separately. This additional
# input digest was recorded at replay, not during the historical freeze.
PDO = "2ab03f277fe8e24c4464f6bfc1641aa64f66e24e060c4271308cea4a70224a0f"


def expected_files():
    frozen = {}
    for freeze, _, _ in RUNS:
        for line in archive(f"original/{freeze}.sha256").decode().splitlines():
            expected, name = line.split("  ", 1)
            check(frozen.setdefault(name, expected) == expected, f"disagreement between locks for {name}")
    return frozen


def replay(workspace):
    root = HERE.parents[2]
    base = (Path(os.environ["BUILD_SSD"]) / "scratch").resolve()
    check(base.is_dir() and not base.is_relative_to(root) and not workspace.resolve().is_relative_to(root),
          "use private scratch and archive directories outside the repository")
    frozen = expected_files()
    # Read once. Only copy the exact buffers checked against public digests.
    staged = {}
    for name in ("src/surface.py", "predict.py", "phase.py", "opt.py", "transfer.py"):
        staged[name] = archive(name)
        if name != "transfer.py":
            check(digest(staged[name]) == frozen[name], f"{name} differs from the original")
    for name in ("src/coexist.py", "src/melt_window.py", "src/liquidus.py", "src/mixing.py",
                 "inputs/cases.json", "inputs/masses.json", "inputs/groups.json", "inputs/ps.json",
                 "inputs/phase.json", "inputs/new.json", "inputs/opt.json", "inputs/pdo-antoine.json"):
        staged[name] = load(workspace / name)
        expected = PDO if name == "inputs/pdo-antoine.json" else frozen[name]
        check(digest(staged[name]) == expected, f"source digest differs for {name}")
    run = Path(mkdtemp(dir=base, prefix="fchem-surface-check."))
    for name, data in staged.items():
        target = run / name
        target.parent.mkdir(exist_ok=True)
        with target.open("xb") as output:
            output.write(data)
    results = {}
    env = dict(os.environ, OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="1", MKL_NUM_THREADS="1",
               VECLIB_MAXIMUM_THREADS="1")
    for _, script, result in RUNS:
        name = result + ".json"
        subprocess.run([sys.executable, "-IB", "-Werror", script + ".py"], cwd=run, env=env,
                       check=True, stdout=subprocess.PIPE, timeout=60)
        data = load(run / name)
        check(digest(data) == frozen[name], f"forecast differs for {name}")
        value = json.loads(data)
        check(value["colour"] == "Estimated" and value["admitted"] is False and value["grants"] == [],
              "unexpected authority in forecast")
        results[name] = digest(data)
    return report(forecasts=results, adapted_transfer_sha256=digest(staged["transfer.py"]),
                  replay_only_pdo_sha256=PDO, scope="Previously exposed inputs. No fresh measurement or blind test.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("workspace", type=Path)
    try:
        print(json.dumps(replay(cli.parse_args().workspace), sort_keys=True))
    except (LookupError, TypeError, ValueError, OSError, subprocess.SubprocessError) as exc:
        print(json.dumps(report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                                cause=str(exc) if isinstance(exc, ValueError) else type(exc).__name__,
                                fix="Supply the exact source and input bundle described in surface/REPLAY.md.")))
        raise SystemExit(2) from None
