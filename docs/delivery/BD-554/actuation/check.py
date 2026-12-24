"""Replay the chemistry studies from local receipts, preserving the individual forecasts and misses."""
import argparse
from concurrent.futures import ProcessPoolExecutor, as_completed
import json
from math import isfinite
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
replay = runpy.run_path(str(HERE/"replay.py"))
STUDIES = (("replay", "results"), ("challenge", "challenge"), ("anchor", "anchor"), ("chord", "chord"),
           ("handoff", "handoff"), ("taper", "taper"), ("tack", "tack"), ("dwell", "dwell"),
           ("film", "film"), ("alternatives", "alternatives"), ("compare", "comparison"), ("pad", "pad"),
           ("shoulder", "shoulder"), ("inventory", "inventory"), ("dipoles", "dipoles"),
           ("coupled", "coupled"), ("planar", "planar"), ("registry", "registry"), ("shear", "shear"),
           ("clearance", "clearance"), ("impact", "impact"), ("swivel", "swivel"),
           ("tolerance", "tolerance"), ("graded", "graded"), ("skin", "skin"),
           ("network_shear", "network_shear"), ("microstack", "microstack"), ("cadence", "cadence"),
           ("curves", "curves"), ("margin", "margin"), ("stack", "stack"),
           ("package", "package"), ("leakage", "leakage"), ("off", "off"), ("zero", "zero"),
           ("restcurves", "restcurves"), ("reciprocal", "reciprocal"), ("cancellation", "cancellation"),
           ("junction", "junction"), ("junction_budget", "junction_budget"),
           ("ordinary", "ordinary"), ("ordinary_pad", "ordinary_pad"), ("match", "match"),
           ("power_loss", "power_loss"), ("pinned", "pinned"), ("support", "support"),
           ("domains", "domains"), ("domain_pad", "domain_pad"), ("dispersion", "dispersion"),
           ("neighbors", "neighbors"), ("columns", "columns"), ("stagger", "stagger"), ("tilt", "tilt"),
           ("slide", "slide"), ("width", "width"), ("cell", "cell"), ("ewald", "ewald"),
           ("clear_cells", "clear_cells"), ("cell_sample", "cell_sample"), ("poling", "poling"),
           ("pair", "pair"), ("pair_pad", "pair_pad"), ("twin", "twin"), ("balance_roles", "balance_roles"),
           ("guide", "guide"), ("limit", "limit"), ("transfer", "transfer"), ("isomers", "isomers"),
           ("projection", "projection"), ("penalty", "penalty"), ("caps", "caps"),
           ("excursion", "excursion"), ("selected", "selected"), ("mixture", "mixture"),
           ("faces", "faces"), ("tripods", "tripods"), ("grip", "grip"), ("tripod_moments", "tripod_moments"),
           ("cage", "cage"), ("solid", "solid"), ("frame", "frame"), ("lattice", "lattice"),
           ("pivot", "pivot"), ("room", "room"), ("register", "register"), ("loaded_roll", "loaded_roll"),
           ("axial", "axial"), ("fill", "fill"), ("strips", "strips"), ("surface", "surface"), ("elastic", "elastic"),
           ("elastic_repeat", "elastic_repeat"),
           ("crystal", "crystal"), ("prestress", "prestress"),
           ("neighborhood", "neighborhood"),
           ("waves", "waves"), ("strain_path", "strain_path"),
           ("center", "center"),
           ("free_cell", "free_cell"),
           ("inversion", "inversion"), ("competition", "competition"),
           ("fair", "fair"),
           ("vibration", "vibration"),
           ("piezo", "piezo"),
           ("viewer_crystal", "viewer_crystal"),
           ("taps", "taps"),
           ("debit", "debit"),
           ("frame_test", "frame_test"),
           ("buckling", "buckling"),
           ("compression_study", "compression_study"), ("pulse_study", "pulse_study"),
           ("train_study", "train_study"))


def reject_duplicate(pairs):
    result = {}
    for k, v in pairs:
        if k in result:
            raise ValueError("duplicate key " + k)
        result[k] = v
    return result


def load(text):
    def reject(value):
        raise ValueError("nonfinite value " + value)
    def finite(value):
        number = float(value)
        return number if isfinite(number) else reject(value)
    return json.loads(text, object_pairs_hook=reject_duplicate, parse_constant=reject, parse_float=finite)


def inventory():
    saved, scores = {}, {}
    for module, basename in STUDIES:
        name = basename+".json"
        row = replay["comparison_reference"](load((HERE/name).read_bytes()))
        if (row["status"] != "Estimated" or row["admitted"] is not False or row["grants"] != []
                or row["research"] != "fc-bd-001-w55pw"):
            raise ValueError("authority or research key changed in "+name)
        for k, digest in row["inputs"].items():
            if k != Path(k).name or replay["sha"](k) != digest:
                raise ValueError(f"{name} has a different input {k}")
        saved[module] = row
        for key, q in row.items():
            if key.startswith("Q") and key[1:].isdecimal():
                if key in scores or not q["score"] or not all(type(v) is bool for v in q["score"].values()):
                    raise ValueError("duplicate or malformed score "+key)
                scores[key] = q["score"]
    if tuple(scores) != tuple(f"Q{i}" for i in range(1, 226)):
        raise ValueError("incomplete score roster")
    return saved, scores


def calculate(item):
    name, reference = item
    now = replay["replay"]() if name == "replay" else replay["model"](name)["study"]()
    replay["compare"](replay["canonical"](now), reference, name)
    return name


def run(receipts_only, brief=False, jobs=1):
    saved, scores = inventory()
    replay["model"]("arm_bridge")["verify"](replay["envelope"]("arm.json"))
    if not receipts_only:
        def announce(done):
            for name in done:
                if not brief:
                    print(f"{name} calculation matches", flush=True)
        if jobs == 1:
            announce(map(calculate, saved.items()))
        else:
            with ProcessPoolExecutor(max_workers=jobs) as pool:
                # Each reduction reads fixed inputs. Start the long trajectories early and
                # show progress even when the first worker is still busy. Scores stay in order.
                long_runs = {"train_study", "pulse_study", "competition", "piezo"}
                queue = sorted(saved.items(), key=lambda item: item[0] not in long_runs)
                futures = [pool.submit(calculate, item) for item in queue]
                announce(future.result() for future in as_completed(futures))
    if not brief:
        for q, row in scores.items():
            print(q, f"{sum(row.values())}/{len(row)}", *(k for k, v in row.items() if not v))
    total = sum(len(row) for row in scores.values())
    hits = sum(sum(row.values()) for row in scores.values())
    print("Receipts only." if receipts_only else "Offline replay complete.",
          f"{hits}/{total} coded conditions. Estimated. No grants.")
    print("Q7 uses a signed ratio. See MOLECULES.md for the separate magnitude result.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipts-only", action="store_true", help="check result inputs and scores without re-solving")
    parser.add_argument("--brief", action="store_true")
    parser.add_argument("-j", "--jobs", type=int, choices=range(1, 6), default=1,
                        help="independent workers, each with single-threaded numerical libraries")
    args = parser.parse_args()
    try:
        run(args.receipts_only, args.brief, args.jobs)
    except (ValueError, OSError, KeyError, TypeError, IndexError, ArithmeticError, RuntimeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Resolve the first receipt, solver or scoring mismatch.")),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
