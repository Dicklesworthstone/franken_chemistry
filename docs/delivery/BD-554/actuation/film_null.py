"""Bound residual reciprocal loss from calibrated small-signal film coefficients. SI throughout."""
from fractions import Fraction as F
import hashlib
import json
import math
from pathlib import Path
import runpy
import sys

cycle = runpy.run_path(str(Path(__file__).resolve().with_name("cycle.py")))
check, Refused, number = (cycle[k] for k in ("check", "Refused", "number"))
LIMIT = 32768
SIGN = "exp(+iwt); stress=G*shear-e_converse*field; current/(iw)=e_direct*shear+epsilon*field"
KEYS = ("G_Pa", "direct_C_m2", "converse_Pa_m_V", "clamped_F_m")
TEXT = ("specimen", "state", "protocol", "uncertainty_source")
FIELDS = {"schema", "convention", "source", "frequency_Hz", "values", "absolute_bounds", *TEXT}


def interval(z, k):
    a, b = F(str(z)), F(str(k))
    return a-b, a+b


def common(a, b):
    lo, hi = max(a[0], b[0]), min(a[1], b[1])
    check(lo <= hi, "incompatible direct and converse signs or magnitudes",
          "Recheck polarity, equilibrium, clamping, voltage division and phase on the same sample.", cycle["EXTRACT"])
    return lo, hi


def enclosure(lo, hi):
    """Enclose exact endpoints both as binary floats and as their JSON decimals."""
    try:
        a, b = float(lo), float(hi)
        if max(F(a), F(str(a))) > lo:
            a = math.nextafter(a, -math.inf)
        if min(F(b), F(str(b))) < hi:
            b = math.nextafter(b, math.inf)
    except OverflowError:
        a, b = -math.inf, math.inf
    check(math.isfinite(a) and math.isfinite(b), "unrepresentable interval endpoint",
          "Resolve signal and loss scales and tighten simultaneous coefficient bounds.", cycle["EXTRACT"])
    return [a, b]


def loss_terms(doc):
    """Validate once and retain the unrounded terms of 1 - coupled/dielectric."""
    check(isinstance(doc, dict) and set(doc) == FIELDS and doc["schema"] == "quiet.film-loss.v1"
          and doc["convention"] == SIGN and doc["source"] in ("synthetic", "external"),
          "missing paired response or incompatible convention",
          "Supply signed, paired peak-phasor coefficients referenced to field V per active thickness.")
    check(number(doc["frequency_Hz"]) and 0. < doc["frequency_Hz"] <= 1.e5,
          "unresolved frequency", "Use a single nonzero frequency at which the film is linear.", cycle["BOX"])
    check(all(isinstance(doc[k], str) and 0 < len(doc[k].strip()) <= 300 for k in TEXT),
          "missing state, protocol or calibration", "Identify the specimen, state, common clock and bounds.",
          cycle["UNCERTAIN"])
    for k in ("values", "absolute_bounds"):
        a = doc[k]
        check(isinstance(a, dict) and set(a) == set(KEYS) and
              all(type(z) is list and len(z) == 2 and all(number(v) for v in z) for z in a.values()),
              "incomplete real and imaginary coefficients",
              "Provide [real, imaginary] pairs and simultaneous error bounds in SI.", cycle["UNCERTAIN"])
    err = doc["absolute_bounds"]
    check(all(x >= 0. and (x > 0. or doc["source"] == "synthetic") for r in err.values() for x in r),
          "missing bound", "Include phase, thermal drift, electrical loading and residual fixture errors.",
          cycle["UNCERTAIN"])
    g, direct, converse, eps = [[interval(z, a) for z, a in zip(doc["values"][k], err[k], strict=True)]
                                 for k in KEYS]
    real, imag = [common(a, b) for a, b in zip(direct, converse, strict=True)]
    m, d = g[1], (-eps[1][1], -eps[1][0])
    check(m[0] > 0 and d[0] > 0, "unresolved or nonpositive diagonal loss",
          "Resolve both the shorted shear loss and clamped electrical loss away from zero.", cycle["EXTRACT"])
    emin = F(0) if imag[0] <= 0 <= imag[1] else min(abs(x) for x in imag)
    emax = max(abs(x) for x in imag)
    coupled = emin**2/m[1], emax**2/m[0]
    lo = 1-coupled[1]/d[0]
    hi = 1-coupled[0]/d[1]
    check(hi >= 0, "no reciprocal passive response in the error box",
          "Recheck time alignment, passive state, sign and both coefficient normalizations.", cycle["EXTRACT"])
    # Keep the unconstrained interval and flag the intersection with passivity explicitly.
    result = dict(status="Estimated", admitted=False, grants=[], schema="quiet.film-loss.result.v1",
                source=doc["source"], frequency_Hz=doc["frequency_Hz"], model="linear reciprocal aggregate",
                overlap_C_m2=[enclosure(*r) for r in (real, imag)],
                raw_residual=enclosure(lo, hi), passive_residual=enclosure(max(F(0), lo), hi),
                intersects_nonpassive=lo < 0, extra_loss_required=lo > 0,
                next="Check frequency dependence, independent background losses and local polarization signs.")
    return result, d, coupled


def solve(doc):
    return loss_terms(doc)[0]


def analyze(raw):
    check(0 < len(raw) <= LIMIT, "record size", "Use one UTF-8 JSON record up to 32 KiB.", cycle["BUDGET"])
    try:
        doc = json.loads(raw.decode("utf8"), object_pairs_hook=cycle["unique"])
    except Refused:
        raise
    except (ValueError, RecursionError) as exc:
        raise Refused(cycle["CONVENTION"], "invalid record", "Supply one UTF-8 JSON object.") from exc
    return dict(**solve(doc), input_sha256=hashlib.sha256(raw).hexdigest())


def main():
    try:
        check(len(sys.argv) == 2, "expected one record", "Pass a path or - for standard input.")
        if sys.argv[1] == "-":
            raw = sys.stdin.buffer.read(LIMIT+1)
        else:
            with Path(sys.argv[1]).open("rb") as f:
                raw = f.read(LIMIT+1)
        print(json.dumps(analyze(raw), allow_nan=False, indent=2))
    except Refused as exc:
        print(json.dumps(exc.result), file=sys.stderr)
        return 2
    except (OSError, ValueError, ArithmeticError, TypeError, KeyError, IndexError) as exc:
        print(json.dumps(dict(status="Refused", code=cycle["CONVENTION"], grants=[], admitted=False,
                              reason=str(exc), next="Check the source, units and numerical scale.")), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
