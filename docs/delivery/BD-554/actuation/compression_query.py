"""Test how a bounded nominal stress observation would change the two static load decisions."""
import argparse
import json
from math import isfinite
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
m = ev["model"]("compression")
require = m["require"]
META = dict(schema="quiet.compression-query.v1", research="fc-bd-001-w55pw", admitted=False, grants=[])
GUIDE = ("Use one mounted state and its relaxed mechanical response. Supply compression in percent "
         "and both bounds of nominal resisting stress in Pa, with force divided by original area.")


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        raise ValueError(message)


def query(layers, units, gap_um, intervals):
    """Evaluate one installation. Keep each calibration constraint on the same allocation."""
    require(type(units) is int and 1 <= units <= 20, "expected 1 to 20 whole volume units")
    require(type(gap_um) in (float, int) and isfinite(gap_um) and 0. <= gap_um <= 400.,
            "expected a starting gap between 0 and 400 µm")
    gap = gap_um/1.e6
    _, ratios = m["geometry"](layers, gap)
    named = {row[0]: c for row, c in zip(m["TASKS"], ratios, strict=True)}
    readings = []
    for key, left, right in intervals:
        c = named[key] if key in named else 1.-float(key)/100.
        readings.append((c, float(left), float(right)))
    group = m["Support"](layers, readings, gap=gap)
    limits = group.thresholds()
    decision = m["verdict"](limits, units)
    targets = {}
    for i, (name, stiffness, force) in enumerate(m["TASKS"]):
        c = group.ratios[i]
        ceiling = float(m["S"]*c-group.demand[i]/units)
        low, high = map(float, limits["resistance_Pa"][i])
        classification = "none" if ceiling < low else ("all" if ceiling >= high else "mixed")
        targets[name] = dict(compression_percent=100.*(1.-c), goal_N=force, stiffness_N_m=stiffness,
                             ceiling_Pa=ceiling, resistance_Pa=[low, high], verdict=classification)
    # The LP checks its stress constraints to 1e-6 Pa. Do not let rounding at an active
    # joint constraint decide equality at the precision used by the solver.
    for key in ("possible_units", "robust_units"):
        cut = limits[key]
        if cut is not None:
            require(abs(1./units-1./cut)*min(group.demand) > 1.e-5,
                    "decision at the numerical tolerance of a static load boundary")
    if decision == "mixed":
        names = [k for k, row in targets.items() if row["verdict"] == "mixed"]
        next_test = ("Measure nominal resistance at the indicated "+" and ".join(names)+
                     " target compression. Compare both uncertainty bounds with the ceiling.")
    elif decision == "none":
        next_test = ("No common allocation meets both static targets. Check the mounted geometry, load and "
                     "available electric stress before transferring a free-film fit.")
    else:
        next_test = ("Check the full gap, charge and force through repeated commands. "
                     "The static comparison leaves release, hold duration and leakage open.")
    return dict(**META, status="Estimated", layers=layers, units=units, volume_cm3=units*m["UNIT"]*1.e6,
                gap_um=gap_um, bounds=[dict(compression_percent=100.*(1.-c), nominal_Pa=[lo, hi])
                                      for c, lo, hi in readings],
                targets=targets, joint=decision, possible_units=limits["possible_units"],
                robust_units=limits["robust_units"], scope="Q216 free-area family, fixed charge density, static",
                next=next_test)


def main(argv=None):
    parser = Arguments(description=__doc__, allow_abbrev=False,
                       epilog=GUIDE+" The default geometry is Q217. All results are conditional.")
    parser.add_argument("--layers", type=int, default=200)
    parser.add_argument("--units", type=int, default=11, help="whole active volume units per pad")
    parser.add_argument("--gap-um", type=float, default=100.)
    parser.add_argument("--bound", nargs=3, action="append", default=[], metavar=("AT", "LOW_PA", "HIGH_PA"),
                        help="AT is touch, grip or a percent thickness reduction. Repeat for the same state.")
    try:
        args = parser.parse_args(argv)
        response = query(args.layers, args.units, args.gap_um, args.bound)
        print(json.dumps(response, allow_nan=False, indent=2))
    except (ValueError, ArithmeticError, IndexError, KeyError, TypeError, RuntimeError) as exc:
        print(json.dumps(dict(**META, status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN",
                              reason=str(exc), next=GUIDE+" Recheck incompatible bounds and the free endpoint.")),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
