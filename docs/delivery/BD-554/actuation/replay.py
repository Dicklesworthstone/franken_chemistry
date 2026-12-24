"""Offline chemistry replay from fixed computational traces. No downloads, ledgers or database writes."""
import argparse
import hashlib
import json
from math import isclose, isfinite
import os
from pathlib import Path
import runpy
import sys

# Avoid implicit BLAS fan-out on the research host.
for variable in ("OMP_NUM_THREADS", "MKL_NUM_THREADS", "OPENBLAS_NUM_THREADS", "VECLIB_MAXIMUM_THREADS",
                 "BLIS_NUM_THREADS", "NUMEXPR_NUM_THREADS"):
    os.environ[variable] = "1"

HERE = Path(__file__).resolve().parent
ARTIFACTS = ("identities.json", "rotor_identities.json", "substitutions.json", "dimers.jsonl",
             "rotors.json", "relax.json", "packing.json", "fixture.json", "phase.json",
             "reference.fsim", "fine.fsim", "close.fsim", "soft.fsim", "synthetic_shear.csv",
             "synthetic_cycle.json", "FORECAST.md", "ROTOR_FORECAST.md", "RELAX_FORECAST.md",
             "CYCLE_FORECAST.md", "DRIVE_FORECAST.md", "PACKING_FORECAST.md", "TRIMER_FORECAST.md",
             "TASK_FORECAST.md", "ASSEMBLY_FORECAST.md", "RELEASE_FORECAST.md")


def model(key):
    return runpy.run_path(str(HERE / (key+".py")))


def sha(file):
    return hashlib.sha256((HERE/file).read_bytes()).hexdigest()


# Original and public SHA-256 pairs. Five links in four forecasts pointed into a private
# session. See REPLAY.md for the semantic review. Never substitute a digest in new output.
FORECAST_LINKS = {
    "ANNULUS_FORECAST.md": ("65f25c4b80d8b52426a49cb0d9f81433a7167224d8dffbc4fb1be0a1f58d5742",
                            "5931b310985ca0d66d84f7e088c3c0ab7a5fcb51135c6c6997c035aee404ea7a"),
    "COMPRESSION_FORECAST.md": ("d8c9af6722aa96b607170449900d3ebc78461b6aa23c45e31d34f544122d3082",
                                "61646d64b5db6d65ff904647278ac91a67c507141d0f7d8e3d72887cc2df83a2"),
    "PULSE_FORECAST.md": ("a97bd779a00af73001bea4dd50eb7f087fd03400ef2dd94a41a91067400383bf",
                          "faf6a5fc16d62a8d0c009cfd8a982f4b49790ccc02aa7320eba0c974a24e711c"),
    "SHOULDER_FORECAST.md": ("2970dc1cbdf36fe3e41cc8cf2d2bb11faa329d5072e50b140f9733dc3955140f",
                             "eccf798a35bbcb7ff30cb060e00f3f4cb0405c37be561eb16efbab4da1075cfd"),
}


def comparison_reference(saved):
    """Translate only known historical link targets, in memory, on the reference side."""
    if not isinstance(saved, dict) or not isinstance(saved.get("inputs"), dict):
        raise ValueError("missing or malformed archived inputs")
    inputs = saved["inputs"].copy()
    for name in inputs.keys() & FORECAST_LINKS.keys():
        original, public = FORECAST_LINKS[name]
        if inputs[name] != original:
            raise ValueError("unexpected archived forecast digest for "+name)
        inputs[name] = public
    return {**saved, "inputs": inputs}


def compare(now, saved, location="results"):
    """Keep identities and scores exact, allow small floating differences across machines."""
    if isinstance(saved, dict):
        if not isinstance(now, dict) or now.keys() != saved.keys():
            raise ValueError(f"{location} keys changed")
        for k in saved:
            compare(now[k], saved[k], f"{location}.{k}")
    elif isinstance(saved, list):
        if not isinstance(now, list) or len(now) != len(saved):
            raise ValueError(f"{location} record count changed")
        for i, v in enumerate(saved):
            compare(now[i], v, f"{location}[{i}]")
    elif type(saved) is float:
        if type(now) not in (float, int) or not isclose(now, saved, abs_tol=2.e-8, rel_tol=2.e-6):
            raise ValueError(f"{location} changed from {saved} to {now}")
    elif type(now) is not type(saved) or now != saved:
        raise ValueError(f"{location} changed from {saved} to {now}")


def envelope(name):
    data = json.loads((HERE/name).read_bytes())
    if data.get("grants") != [] or data.get("admitted") is not False or data.get("status") != "Estimated":
        raise ValueError("input changed authority")
    return data


def linked():
    a = json.loads((HERE/"rotor_identities.json").read_bytes())["molecules"]
    b = json.loads((HERE/"substitutions.json").read_bytes())["molecules"]
    rotors, relax, packing = [envelope(file+".json") for file in ("rotors", "relax", "packing")]
    for study, expected in [(rotors, a), (relax, a+b), (packing, [b[0], a[2], b[0]])]:
        if [(r["id"], r["name"]) for r in study["records"]] != [(r["id"], r["name"]) for r in expected]:
            raise ValueError("identity order mismatch")
    if rotors["inventory_sha256"] != sha("rotor_identities.json") or (
            relax["inputs_sha256"] != [sha("rotor_identities.json"), sha("substitutions.json")]):
        raise ValueError("identity digest changed")
    return rotors, relax, packing


def fixture(data):
    result = envelope("fixture.json")
    bridge = model("bridge")
    if result["packing_sha256"] != sha("packing.json"):
        raise ValueError("assembly uses another set of neighbors")
    for (name, eq, rate), row in zip(bridge["settings"](data), result["cases"], strict=True):
        compare(eq, {k: row[k] for k in eq}, "mechanical equivalent")
        target = bridge["assembly"](name, row, rate)
        if (sha(name+".fsim") != row["scene_sha256"] or (HERE/(name+".fsim")).read_text() != target
                or row["name"] != name or row["rate_Hz"] != rate
                or not isclose(row["range_mm"], row["max_mm"]-row["min_mm"], abs_tol=1.e-10)):
            raise ValueError("assembly receipt mismatch")
    compare(bridge["grade"](result["cases"]), result["score"], "ledger comparisons")
    return result


def replay():
    rotors, relax, packing = linked()
    fsim = fixture(packing)
    matrix = model("matrix")
    pickup = model("pickup")
    source = dict(schema="quiet.results.v1", status="Estimated", admitted=False, grants=[],
                  research="fc-bd-001-w55pw", base="557de92fa2f619040874e4a2fc4b3030bbe0e5a5",
                  inputs={name: sha(name) for name in ARTIFACTS})
    source.update(Q1=model("dimers")["study"]((HERE/"dimers.jsonl").read_bytes(), (HERE/"identities.json").read_bytes()),
                  Q2=model("switching")["study"](), Q3=model("strip")["study"](), Q4=model("hold")["study"](),
                  Q5=pickup["study"](rotors), Q6=pickup["relaxation"](relax), Q7=model("angular")["study"](relax),
                  Q8=model("drive")["study"](relax), Q9=model("rows")["study"](packing),
                  Q10=model("cluster")["study"](packing), Q11=model("tasks")["study"](packing),
                  Q12=fsim, Q13=model("release")["study"](fsim), portfolio=model("portfolio")["study"](),
                  phase=matrix["phase_check"](envelope("phase.json")), shear=matrix["shear"](),
                  sample=model("cycle")["analyze"]((HERE/"synthetic_cycle.json").read_bytes()))
    return source


def canonical(result):
    """Readably sized tables. The unrounded electronic and geometry receipts stay separate."""
    if isinstance(result, dict):
        return {k: canonical(v) for k, v in result.items()}
    if isinstance(result, (tuple, list)):
        return [canonical(v) for v in result]
    if hasattr(result, "item"):
        return canonical(result.item())
    if isinstance(result, float):
        if not isfinite(result):
            raise ValueError("nonfinite research result")
        return float(format(result, ".12g"))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--write", type=Path, help="save a new result file, refusing to overwrite")
    group.add_argument("--check", action="store_true", help="recompute and compare with results.json (default)")
    args = parser.parse_args()
    try:
        result = canonical(replay())
        if args.write:
            with args.write.open("x", encoding="utf8") as out:
                print(json.dumps(result, allow_nan=False, indent=2), file=out)
        else:
            compare(result, envelope("results.json"))
        for n in range(1, 14):
            score = result[f"Q{n}"]["score"]
            print(f"Q{n} {sum(score.values())}/{len(score)}", *(k for k, v in score.items() if not v))
        print("Offline replay complete. Estimated only. No grants.")
    except (ValueError, OSError, KeyError, TypeError, IndexError, ArithmeticError, RuntimeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Resolve the first input, calculation or receipt mismatch.")),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
