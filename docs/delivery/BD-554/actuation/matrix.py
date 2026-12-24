"""Existing FrankenChemistry checks for alternative phase and lifetime explanations.

The generated and synthetic inputs are illustrative and are never measured cards.
"""
from fractions import Fraction
import hashlib
import json
from math import log
from pathlib import Path
import runpy
import subprocess

HERE = Path(__file__).resolve().parent
FAMILY = HERE.parents[1] / "FW-82"
SOURCE = "Hypothetical precursors before crosslinking. Sensitivity only."
BINARY = HERE.parents[3] / "annex/target/release/fchem"


def acquire(output):
    records = []
    with BINARY.open("rb") as source:
        binary_sha = hashlib.file_digest(source, "sha256").hexdigest()
    for chi in ("0.01", "0.03"):
        args = ["meso", "phase-stability", "--segments", "100", "100", "--chi", chi,
                "--feed", "0.1", "0.9", "--source", SOURCE]
        raw = json.loads(subprocess.check_output([BINARY, *args], timeout=45))
        if raw["claim_class"] != "Estimated" or raw["grants"] or raw["payload"]["admitted"] is not False:
            raise ValueError("unexpected phase provenance")
        records.append(dict(chi=chi, arguments=args, **{key: raw[key] for key in
                       ("git_rev", "claim_class", "grants", "inputs_blake3", "payload")}))
    result = dict(schema="quiet.phase.v1", status="Estimated", admitted=False, grants=[],
                  executable_sha256=binary_sha, cases=records)
    with output.open("x", encoding="utf8") as out:
        print(json.dumps(result, allow_nan=False, indent=2), file=out)


def phase_check(data):
    def f(x, chi):
        return (x*log(x)+(1-x)*log(1-x))/100 + chi*x*(1-x)

    rows = []
    for item in data["cases"]:
        chi = float(item["chi"])
        result = item["payload"]
        feed = .1
        gradient = log(feed/(1.-feed))/100 + chi*(1.-2.*feed)
        curvature = (1/feed+1/(1-feed))/100 - 2*chi
        row = dict(chi=chi, curvature=curvature, global_min_curvature=.04-2*chi, verdict=result["verdict"])
        if "lower_phase" in result:
            split = float(Fraction(result["lower_phase"][0]))
            d = f(split, chi)-f(feed, chi)-gradient*(split-feed)
            lo, hi = result["tangent_plane_distance"]
            if not (lo <= d <= hi < 0 and curvature > 0):
                raise ValueError("failed phase separation witness")
            row.update(witness=split, distance=d)
        elif result["verdict"] != "stable" or .04-2*chi <= 0:
            raise ValueError("global convexity not established")
        rows.append(row)
    if len(rows) != 2:
        raise ValueError("missing phase comparison")
    return rows


def shear():
    h = runpy.run_path(str(FAMILY / "hold.py"))
    raw = (HERE / "synthetic_shear.csv").read_bytes()
    times = ["1", "10", "1000"]
    dma = h["dma"]["analyze"](raw, "62.8318530718", times, temperature="298.15")
    result = h["analyze"](raw, ["60"], times, "500000", temperature="298.15")
    if result["status"] != "feasible" or dma["status"] != "feasible":
        raise ValueError("inconsistent synthetic inputs")
    hold = result["holds"][0]
    fits = []
    for name in ("min_upper_fit", "max_lower_fit"):
        witness = hold[name]
        e = float(Fraction(witness["equilibrium_Pa"]))
        g = [float(Fraction(x)) for x in witness["weights_Pa"]]
        def moduli(omega):
            wt = [float(t)*omega for t in times]
            return [e+sum(c*w*w/(1+w*w) for c, w in zip(g, wt, strict=True)),
                    sum(c*w/(1+w*w) for c, w in zip(g, wt, strict=True))]
        fits.append(dict(equilibrium_Pa=e, weights_Pa=g,
                         relaxation_60s_Pa=float(Fraction(witness["relaxation_Pa"][0])),
                         response_Pa=[moduli(w) for w in (10., 62.8318530718, 100.)]))
    return dict(scope="Synthetic shear, step strain only", status=hold["decision"],
                frequencies_rad_s=[10., 62.8318530718, 100.], times_s=times, fits=fits,
                input_sha256=result["input_sha256"], grid_status=dma["status"])


if __name__ == "__main__":
    import sys
    if len(sys.argv) != 2:
        raise SystemExit("Specify one new phase receipt path")
    acquire(Path(sys.argv[1]))
