"""Q21. Generate conditional probe-tack curves and call the native FrankenChemistry extractors."""
import argparse
from fractions import Fraction as F
import hashlib
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
CLI = HERE.parents[3]/"annex/target/release/fchem"
FAMILIES = {"A": (F(1, 2), F(1, 2)), "B": (F(1, 4), F(1))}
SPEEDS = (F(1, 4), F(1), F(4))
AREA = F(1, 100000)
WIDTH = F(20, 1000000)
N = 40


def amplitude(w, loss, speed, scale=F(1)):
    """Effective energy in µJ for the assumed saturating opening loss. Speeds in mm/s."""
    return w+loss*speed/(speed+scale)


def samples(name, speed):
    if speed <= 0 or name not in FAMILIES:
        raise ValueError("inadmissible synthetic pull")
    e = amplitude(*FAMILIES[name], speed)/1000000
    for i in range(N+1):
        t = F(i, N)
        yield t*WIDTH, 6*t*(1-t)*e/WIDTH


def trace(name, speed):
    header = f"""origin=synthetic-control
specimen=conditional interface {name}
checkpoint=illustrative withdrawal
trace_source=authored smooth opening law sampled over 20 micrometres
baseline_source=analytic zero force
original_area_m2={AREA}
area_source=declared effective area
failure_mode=unknown
residue=unknown
probe_material=steel
probe_geometry=flat punch with 10 square mm area
probe_surface_finish=polished
contact_time_s=2
contact_pressure_pa=10000
debond_rate_m_s={speed/1000}
temperature_k=298
relative_humidity=1/2
film_thickness_m=1/10000
substrate=glass
contamination=clean
"""
    return header+"".join(f"sample={x},{y}\n" for x, y in samples(name, speed))


def invoke(args, raw=None, *, refusal=None):
    proc = subprocess.run([CLI, *args], input=raw, capture_output=True, timeout=45)
    obj = json.loads(proc.stdout)
    if (obj.get("grants") != [] or obj.get("admitted") is not False or obj.get("writes_to_chemdb") is not False
            or bool(proc.returncode) != bool(refusal) or (obj.get("refusal") or {}).get("code") != refusal):
        raise ValueError(f"native result outside requested scope on {args}: {obj.get('refusal')}")
    return {k: obj[k] for k in ("git_rev", "claim_class", "inputs_blake3", "payload", "refusal")}


def acquire():
    cases = []
    for name in FAMILIES:
        for speed in SPEEDS:
            raw = trace(name, speed).encode()
            extraction = invoke(["tack", "trace", "-"], raw)
            payload = extraction.pop("payload")
            if payload["origin"] != "synthetic-control" or payload["product_verdict"] != "Indeterminate":
                raise ValueError("invalid synthetic tack authority")
            cases.append(dict(name=name, speed=str(speed), sha256=hashlib.sha256(raw).hexdigest(),
                              **extraction, exact=payload["exact"], samples=payload["samples"],
                              origin=payload["origin"], product_verdict=payload["product_verdict"]))
    reject = invoke(["tack", "trace", "-", "--product"], trace("A", F(1)).encode(),
                    refusal="FCHEM-GYM-THRESHOLD-UNSET")
    with CLI.open("rb") as f:
        binary = hashlib.file_digest(f, "sha256").hexdigest()
    return dict(schema="quiet.pulls.v1", status="Estimated", admitted=False, grants=[],
                executable_sha256=binary, cases=cases, product_request=reject)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        obj = acquire()
        with args.output.open("x", encoding="utf8") as out:
            print(json.dumps(obj, allow_nan=False, indent=2), file=out)
    except (OSError, ValueError, subprocess.SubprocessError, KeyError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-PROT-EXTRACT-UNDEFINED", reason=str(exc), grants=[],
                              next="Inspect the first authored pull, native binary or protocol mismatch.")),
              file=sys.stderr)
        sys.exit(2)
