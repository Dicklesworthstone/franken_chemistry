"""Bound a shared saturating withdrawal law and predict work at one unused speed."""
import argparse
from fractions import Fraction as F
import hashlib
from itertools import product
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
reader = runpy.run_path(str(HERE/"measurement.py"))
pull = runpy.run_path(str(HERE/"pull.py"))
check, Refused, cycle = (reader[k] for k in ("check", "Refused", "cycle"))
# The springs of contact.py in series, on the Q16 gap and assumed range.
REFERENCE = (F(100), F(20), 1/(1/F("355.55556")+1/F("829.23123")))


def project(rows, target):
    """Exact image of W + L v/(v+v0) at h=target. No bounds on v0 beyond 0<v0<infinity.

    Set H=E(h), c=1/(v0+h) and z=(W+L)c. At d=v-h,
        lo (1+c d) <= H + z d <= hi (1+c d).
    Eliminate z then c by pairing their lower and upper bounds. The missing
    constraint z >= H c enforces L >= 0. It only has to hold against each
    *upper* bound on z. That is exactly H <= hi at v>h, H >= lo at v<h
    and H >= 0 for the extra W >= 0 constraint. All cuts are linear.
    """
    h = F(target)
    low, high = (F(0), False), None  # endpoint and whether it is strict
    lower_z, upper_z = [], []  # slope on H, slope on c, constant
    upper_c, lower_c = [], [(F(0), F(0), True)]  # slope on H, constant, strict
    if h:
        upper_c.append((F(0), 1/h, True))
        upper_z.append((1/h, F(0), F(0)))  # E(0) >= 0

    def cut(a, b, strict=False):
        """Intersect the target interval with a H <= b (or < b)."""
        nonlocal low, high
        if a > 0:
            x = b/a
            if high is None or x < high[0] or (x == high[0] and strict):
                high = x, strict
        elif a < 0:
            low = max(low, (b/a, strict))
        elif b < 0 or (strict and b == 0):
            return False
        return high is None or low[0] < high[0] or (low[0] == high[0] and not (low[1] or high[1]))

    for rate, lo, hi in rows:
        d = F(rate)-h
        if d <= 0 and not cut(-1, -F(lo)):
            return None
        if d >= 0 and not cut(1, F(hi)):
            return None
        if d:
            a, b = (lo, hi) if d > 0 else (hi, lo)
            lower_z.append((-1/d, a, a/d))
            upper_z.append((-1/d, b, b/d))
    for (a, b, k), (x, y, t) in product(lower_z, upper_z):
        if b == y:
            if not cut(a-x, t-k):
                return None
        else:
            terms = upper_c if b > y else lower_c
            terms.append(((x-a)/(b-y), (t-k)/(b-y), False))
    for (a, b, p), (x, y, q) in product(lower_c, upper_c):
        if not cut(a-x, y-b, p or q):
            return None
    if high is None:
        raise ArithmeticError("no finite bound from the supplied positive speeds")

    def law(edge, opposite):
        # For an excluded endpoint give a realizable interior example and
        # mark the limit explicitly. Never report v0=0 or v0=infinity as a law.
        value, strict = edge
        if strict:
            value += (opposite[0]-value)/10000
        start = max(a*value+b for a, b, _ in lower_c)
        end = min((a*value+b for a, b, _ in upper_c), default=start+1)
        c = (start+end)/2
        z = max([value*c]+[a*value+b*c+k for a, b, k in lower_z])
        w = (value-h*z)/(1-h*c)
        loss, scale = z/c-w, 1/c-h
        if (w < 0 or loss < 0 or scale <= 0 or pull["amplitude"](w, loss, h, scale) != value
                or not all(lo <= pull["amplitude"](w, loss, v, scale) <= hi for v, lo, hi in rows)):
            raise ArithmeticError("inconsistent withdrawal witness")
        return dict(W_uJ=str(w), L_uJ=str(loss), v0_mm_s=str(scale), value_uJ=str(value))

    return dict(range_uJ=[str(low[0]), str(high[0])], attained=[not low[1], not high[1]],
                laws=[law(low, high), law(high, low)])


def stationary(band, fixture):
    """Sign of W-Wcrit without rounding the square root in Q16."""
    gap, width, stiffness = fixture

    def side(value):
        x = 6_000_000*F(value)/(stiffness*width) - (2*gap-width)
        delta = x*x-4*gap*(gap-width)
        return -1 if x <= 0 or delta < 0 else (0 if delta == 0 else 1)

    low, high = map(side, band["range_uJ"])
    if low > 0 or (low == 0 and not band["attained"][0]):
        return "present"
    if high < 0 or (high == 0 and not band["attained"][1]):
        return "absent"
    return "unresolved"


def predict(rows, speed, fixture=None):
    check(1 <= len(rows) <= 12, "withdrawal count", "Use 1 to 12 fit curves.", cycle["BUDGET"])
    check(speed > 0 and all(v > 0 and 0 <= lo <= hi for v, lo, hi in rows),
          "invalid speed or work interval", "Check positive speeds and ordered nonnegative work bounds.")
    check(all(v != speed for v, _, _ in rows), "prediction speed already used",
          "Hold out a distinct speed before examining that curve.", cycle["EXTRACT"])
    w = project(rows, 0)
    check(w is not None, "no common nonnegative saturating law fits the work intervals",
          "Recheck state and rate, then challenge the assumed law. Keep conflicting pulls.", cycle["EXTRACT"])
    return dict(zero_speed=w, prediction_mm_s=str(speed), prediction=project(rows, speed),
                passive_well=stationary(w, fixture) if fixture else None)


def checked(rows, forecast, withheld, fixture=None):
    """Only intersect after predicting. A failed challenge leaves the prediction intact."""
    speed, lo, hi = withheld
    check(speed == F(forecast["prediction_mm_s"]), "wrong withheld speed",
          "Use a separate pull at the declared prediction speed.", cycle["EXTRACT"])
    band = forecast["prediction"]
    a, b = map(F, band["range_uJ"])
    overlap = not (hi < a or lo > b or (hi == a and not band["attained"][0])
                   or (lo == b and not band["attained"][1]))
    updated = project([*rows, withheld], 0)
    if overlap != (updated is not None):
        raise ArithmeticError("joint region and held-out prediction disagree")
    return dict(observed_uJ=[str(lo), str(hi)], compatible=overlap, joint_zero_speed=updated,
                joint_passive_well=stationary(updated, fixture) if updated and fixture else None,
                next=("Test another state separately. Agreement does not prove this law."
                      if overlap else "Keep the failed prediction. Check the trace and challenge the rate law."))


def number(text):
    """Bound the size of exact CLI numbers without accepting exponent notation."""
    check(len(text) <= 50 and re.fullmatch(r"[0-9]+(?:\.[0-9]+|/[1-9][0-9]*)?", text),
          "expected an unsigned decimal or fraction", "Use numbers such as 1/8 or 0.125 in the stated units.")
    return F(text)


def energy(work, areas):
    # ProbeTackTrace::reduce_with_calibration divides the lower total by
    # the largest area, and the upper total by the smallest. Undo that
    # same scaling. Using a second independent footprint counts it twice.
    lo, hi = [w*a*1_000_000 for w, a in zip(work, reversed(areas), strict=True)]
    check(0 <= lo <= hi, "inconsistent area normalization", "Check the trace calibration.", cycle["EXTRACT"])
    return lo, hi


def native(raw, extra, program=pull["CLI"]):
    """Read the bytes once. Use the actual PROT-TACK-01 extractor, never the rounded table."""
    check(0 < len(raw) <= reader["LIMIT"], "trace size", "Use one complete trace up to 4 MiB.", cycle["BUDGET"])
    proc = subprocess.run([program, "tack", "trace", "-"], input=raw, capture_output=True, timeout=45)
    result = reader["decode"](proc.stdout)
    check(type(result) is dict and result.get("schema") == "fchem.cli-envelope.v1"
          and result.get("command") == ["tack", "trace"] and result.get("admitted") is False
          and result.get("grants") == [] and result.get("writes_to_chemdb") is False,
          "unexpected native response", "Check the staged fchem tack trace build.", cycle["EXTRACT"])
    refusal = result.get("refusal")
    if proc.returncode and refusal:
        raise Refused(refusal["code"], refusal["what"], refusal["fix"])
    check(proc.returncode == 0 and refusal is None and result["claim_class"] == "NoClaim",
          "failed native extraction", "Run fchem tack trace on this pull.", cycle["EXTRACT"])
    data = result["payload"]
    check(data["schema"] == "fchem.tack-trace.v1" and data["product_verdict"] == "Indeterminate"
          and data["origin"] in ("synthetic-control", "declared-measurement"),
          "unexpected tack response", "Check the staged fchem tack trace version.", cycle["EXTRACT"])
    measurement = data["origin"] == "declared-measurement"
    method = dict(data["method"])
    speed = F(method.pop("debond_rate_m_s"))*1000
    area = F(data["original_area_m2"])
    calibrated, exact = data["with_calibration"], data["exact"]
    if measurement:
        check(calibrated and extra > 0 and data["probe_site"] and data["exposure_protocol"],
              "a measured trace needs calibration, a fresh site, protocol and extra error",
              "Supply calibration bounds, name a fresh site and budget sampling and rate errors in pJ.",
              cycle["UNCERTAIN"])
    if calibrated:
        work = list(map(F, exact["with_calibration"]["work_j_m2"]))
        areas = list(map(F, calibrated["original_area_m2"]))
    else:
        check(exact["work_j_m2"] is not None, "no exact work or calibrated range",
              "Include supported calibration bounds.", cycle["UNCERTAIN"])
        work, areas = [F(exact["work_j_m2"])]*2, [area]*2
    check(len(work) == len(areas) == 2 and 0 <= work[0] <= work[1] and 0 < areas[0] <= area <= areas[1],
          "unexpected calibration range", "Inspect the original extraction.", cycle["EXTRACT"])
    lo, hi = energy(work, areas)
    common = {k: data[k] for k in ("origin", "specimen", "checkpoint", "exposure_protocol",
                                  "original_area_m2", "failure_mode", "residue")}
    common.update(method=method, git_rev=result["git_rev"])
    info = dict(input_sha256=hashlib.sha256(raw).hexdigest(), inputs_blake3=result["inputs_blake3"],
                site=data["probe_site"], samples=data["samples"], calibrated=bool(calibrated),
                area_m2=list(map(str, areas)), sampled_J_m2=list(map(str, work)))
    return (speed, max(F(0), lo-extra), hi+extra), common, info


def report(rows, speed, fixture, source, inputs, holdout):
    forecast = predict(rows, speed, fixture)
    result = dict(schema="quiet.withdrawal.result.v1", status="Estimated", admitted=False, grants=[],
                  product_verdict="Indeterminate", source=source, fit=inputs, **forecast,
                  fixture=None, withheld=None,
                  scope="Feasibility of W + L v/(v+v0) in supplied work intervals. "
                        "A static well alone cannot establish release, product suitability or a mechanism.",
                  next="Check a separate site at the unused speed before changing the fit.")
    for info, (v, lo, hi) in zip(inputs, rows, strict=True):
        info.update(speed_mm_s=str(v), work_uJ=[str(lo), str(hi)])
    if fixture:
        result["fixture"] = dict(zip(("gap_um", "range_um", "effective_N_m"), map(str, fixture), strict=True))
    # Delay reading the extra pull until after the prediction has been fixed.
    if holdout:
        row, info = holdout()
        result["withheld"] = dict(**checked(rows, forecast, row, fixture), **info)
        result["next"] = result["withheld"]["next"]
    return result


def example(values, name, error, speed, *, reveal):
    """Only these Q21 controls use the quadratic sampling correction in tack.read()."""
    check(0 <= error < 1, "invalid relative error", "Use less than one million ppm.", cycle["BOX"])
    rows = [(v, y*(1-error), y*(1+error)) for v, y in zip(pull["SPEEDS"], values, strict=True)]
    inputs = [dict(corrected_uJ=str(y)) for y in values]
    source = dict(origin="synthetic-control", example=name, relative_error=str(error),
                  correction="Q21 authored quadratic only",
                  pulls_sha256=hashlib.sha256((HERE/"pulls.json").read_bytes()).hexdigest())

    def additional():
        center = pull["amplitude"](*pull["FAMILIES"][name], speed)
        return (speed, center*(1-error), center*(1+error)), {}

    return report(rows, speed, REFERENCE, source, inputs, additional if reveal else None)


def experiment(args):
    # Bound both the number of native calls and the projection work.
    check((args.example and not args.traces) or (not args.example and 1 <= len(args.traces) <= 12),
          "expected one example or 1–12 fit files", "Use --example A or supply the individual .tack files.",
          cycle["BUDGET"])
    check(args.predict_mm_s or args.example, "no prediction speed", "Choose a distinct --predict-mm-s before fitting.")
    speed = number(args.predict_mm_s if args.predict_mm_s is not None else "1/2")
    check(speed > 0, "nonpositive prediction speed", "Use a positive speed in mm/s.")
    if args.example:
        check(args.extra_pJ is None and args.withheld is None and not args.fixture and args.fchem is None,
              "mixed example and measured options",
              "Use --error-ppm and optionally --check-example on the Q21 controls.")
        error = number(args.error_ppm if args.error_ppm is not None else "0")/1_000_000
        values = runpy.run_path(str(HERE/"tack.py"))["read"]()[args.example]
        return example(values, args.example, error, speed, reveal=args.check_example)

    rows, inputs = [], []
    check(args.error_ppm is None and not args.check_example and args.extra_pJ is not None,
          "missing independent work allowance or example-only option",
          "Set --extra-pJ for each trace in addition to calibration. Use zero only on exact controls.",
          cycle["UNCERTAIN"])
    check(args.traces.count("-")+(args.withheld == "-") <= 1, "standard input used twice",
          "Use - for only one complete pull.")
    extra = number(args.extra_pJ)/1_000_000
    fixture = None
    if args.fixture:
        fixture = tuple(map(number, args.fixture))
        check(fixture[0] > fixture[1] > 0 and fixture[2] > 0, "invalid series spring fixture",
              "Supply gap > range > 0 in µm and positive effective stiffness in N/m.", cycle["BOX"])
    program = Path(args.fchem).absolute() if args.fchem is not None else pull["CLI"]
    check(program.is_file() and os.access(program, os.X_OK), "native fchem executable unavailable",
          "Supply --fchem PATH to a trusted executable supporting tack trace -.", cycle["EXTRACT"])
    with program.open("rb") as handle:
        executable_sha256 = hashlib.file_digest(handle, "sha256").hexdigest()
    source = {}
    sites, digests = set(), set()

    def read(name):
        if name == "-":
            raw = sys.stdin.buffer.read(reader["LIMIT"]+1)
        else:
            with Path(name).open("rb") as handle:
                raw = handle.read(reader["LIMIT"]+1)
        label = "withheld pull" if len(rows) == len(args.traces) else f"pull {len(rows)+1}"
        try:
            row, identity, info = native(raw, extra, program)
            identity["extractor_sha256"] = executable_sha256
        except Refused as exc:
            reason = exc.result["reason"].removeprefix("-: ")
            raise Refused(exc.result["code"], f"{label}: {reason}", exc.result["next"]) from exc
        check(not source or identity == source, label+": different specimen, state, area, protocol or method",
              "Fit one method and checkpoint at a time. Vary only withdrawal speed on fresh sites.",
              cycle["EXTRACT"])
        check(info["input_sha256"] not in digests and (not info["site"] or info["site"] not in sites),
              label+": pull or site reused", "Use separate files from untouched sites.", cycle["EXTRACT"])
        source.update(identity)
        sites.add(info["site"])
        digests.add(info["input_sha256"])
        return row, info

    for name in args.traces:
        row, info = read(name)
        rows.append(row)
        inputs.append(info)

    holdout = (lambda: read(args.withheld)) if args.withheld is not None else None
    result = report(rows, speed, fixture, source, inputs, holdout)
    result["extra_pJ"] = str(extra*1_000_000)
    return result


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        if getattr(namespace, self.dest) is not None:
            parser.error(f"repeated {option_string}")
        setattr(namespace, self.dest, values)


def main(argv=None):
    parser = reader["Arguments"](description=__doc__, allow_abbrev=False)
    parser.add_argument("traces", nargs="*", metavar="TRACE", help="one .tack file per pull, or - for stdin")
    parser.add_argument("--fchem", action=Once, metavar="PATH", help="trusted native fchem executable for .tack files")
    parser.add_argument("--predict-mm-s", action=Once, help="positive unused withdrawal speed (decimal or fraction)")
    parser.add_argument("--extra-pJ", action=Once, help="extra absolute work error per pull for sampling, rate and state")
    parser.add_argument("--fixture", action=Once, nargs=3, metavar=("GAP_UM", "RANGE_UM", "K_N_M"),
                        help="optional static well on a two-spring fixture with effective stiffness K")
    parser.add_argument("--withheld", action=Once, metavar="TRACE", help="check a separate pull after prediction")
    parser.add_argument("--example", action=Once, choices=("A", "B"), help="offline Q21 control, Q16 fixture, default 1/2 mm/s")
    parser.add_argument("--error-ppm", action=Once, help="relative error on the corrected example works")
    parser.add_argument("--check-example", action="store_true", help="include the extra authored point")
    try:
        print(json.dumps(experiment(parser.parse_args(argv)), allow_nan=False, indent=2))
    except Refused as exc:
        print(json.dumps(exc.result), file=sys.stderr)
        return 2
    except (OSError, TypeError, KeyError, ValueError, ArithmeticError, subprocess.SubprocessError, ImportError) as exc:
        print(json.dumps(Refused(cycle["EXTRACT"], str(exc),
                                 "Check fchem tack trace on each file and inspect the first refusal.").result),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
