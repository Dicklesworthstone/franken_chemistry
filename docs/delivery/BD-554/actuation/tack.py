"""Q21. Which of the *assumed* separation laws could the authored pull-offs distinguish?"""
from fractions import Fraction as F
import hashlib
from pathlib import Path
import runpy
import sys

evaluate = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
pull = evaluate["model"]("pull")
trap = evaluate["model"]("trap")
speeds = pull["SPEEDS"]
critical = trap["wells"](.5, 20.)["critical_uJ"]


def read():
    record = evaluate["replay"]["envelope"]("pulls.json")
    if record["product_request"]["refusal"]["code"] != "FCHEM-GYM-THRESHOLD-UNSET":
        raise ValueError("no product threshold expected")
    curves = {}
    for r in record["cases"]:
        name, s = r["name"], F(r["speed"])
        raw = pull["trace"](name, s).encode()
        points = list(pull["samples"](name, s))
        if (hashlib.sha256(raw).hexdigest() != r["sha256"] or len(points) != r["samples"]
                or r["origin"] != "synthetic-control" or r["product_verdict"] != "Indeterminate"
                or (name, s) in curves):
            raise ValueError("pull receipt mismatch")
        measured = r["exact"]
        numerator = sum((b-a)*(f+g)/2 for (a, f), (b, g) in zip(points, points[1:]))
        peak = max(f for _, f in points)/pull["AREA"]
        if (F(measured["work_j_m2"]) != numerator/pull["AREA"] or F(measured["max_stress_pa"]) != peak):
            raise ValueError("independent rational extraction disagrees")
        # Only this specific quadratic shape justifies the sampling correction.
        curves[name, s] = numerator*1000000/(1-F(1, pull["N"]**2))
    if len(curves) != 6:
        raise ValueError("six synthetic traces required")
    return {k: [curves[k, s] for s in speeds] for k in pull["FAMILIES"]}


def pair(y, scale):
    a, _, c = speeds
    loss = (y[2]-y[0])/(c/(c+scale)-a/(a+scale))
    w = y[0]-loss*a/(a+scale)
    if min(w, loss, scale) < 0 or any(pull["amplitude"](w, loss, s, scale) != v
                                     for s, v in zip(speeds[::2], y[::2], strict=True)):
        raise ValueError("no positive alternative")
    return dict(W_uJ=float(w), L_uJ=float(loss), rate_mm_s=float(scale),
                well=float(w) > critical,
                omitted_middle_uJ=float(pull["amplitude"](w, loss, speeds[1], scale)))


def interval(y, fraction):
    """Outer bounds under independent relative errors around each supplied integral."""
    if not 0 <= fraction < 1 or len(y) != 3 or min(y) <= 0:
        raise ValueError("invalid work intervals")
    result = dict(error_fraction=float(fraction), verdict="unresolved")
    lo = [v*(1-fraction) for v in y]
    hi = [v*(1+fraction) for v in y]
    d1 = lo[1]-hi[0], hi[1]-lo[0]
    d2 = lo[2]-hi[1], hi[2]-lo[1]
    if min(d1[0], d2[0]) <= 0:
        return result
    r0, r1 = d1[0]/d2[1], d1[1]/d2[0]
    a, b, c = speeds
    k = (b-a)/(c-b)
    if r0 <= k or r1 >= k*c/a:
        return result

    def inverse(r):
        return (k*c-r*a)/(r-k)
    lower, upper = inverse(r1), inverse(r0)
    w0 = max(F(0), lo[0]-d1[1]*a*(1+b/lower)/(b-a))
    w1 = hi[0]-d1[0]*a*(1+b/upper)/(b-a)
    if w1 < w0:
        raise ValueError("infeasible opening law")
    if float(w1) < critical:
        result["verdict"] = "no_well"
    if float(w0) > critical:
        result["verdict"] = "well_possible"
    return dict(**result, scale_mm_s=[float(lower), float(upper)], W_uJ=[float(w0), float(w1)])


def study():
    curves = read()
    a, b = [pair(curves[k], s) for k, s in (("A", F(1, 4)), ("B", F(4)))]
    bands = {name: [interval(vals, f) for f in (F(0), F(1, 100), F(1, 50), F(1, 20), F(1, 10))]
             for name, vals in curves.items()}
    cases = []
    for name, (w, loss) in pull["FAMILIES"].items():
        h = trap["contact"]["pulses"](2., float(w), float(loss), fine=True)
        cases.append(dict(name=name, middle_uJ=float(curves[name][1]),
                          fourth_at_half_mm_s_uJ=float(pull["amplitude"](w, loss, F(1, 2))),
                          last_interaction_ms=h["pulses"][1]["last_interaction_ms"], **trap["classify"](h)))
    matches = all(curves[n] == [pull["amplitude"](w, loss, s) for s in speeds]
                  for n, (w, loss) in pull["FAMILIES"].items())
    scores = dict(identity=matches and list(pull["samples"]("A", F(1))) == list(pull["samples"]("B", F(1))),
                  release=cases[0]["outcome"] == "trapped" and cases[1]["last_interaction_ms"] < 100.,
                  ambiguity_a=not a["well"], ambiguity_b=b["well"],
                  three=bands["A"][1]["verdict"] == "well_possible" and bands["B"][1]["verdict"] == "no_well")
    q21 = dict(score=scores, critical_uJ=critical, cases=cases, alternative_a=a, alternative_b=b, intervals=bands)
    return evaluate["report"]("tack", ["TACK_FORECAST.md", "pulls.json", "challenge.json"], Q21=q21)


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "tack.json"))
