"""Compare the Rust graph inventories and optional fresh chemistry and simulator records."""
import argparse
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys

D = Path(__file__).resolve().parent
checks = runpy.run_path(str(D/"check.py"))
INVENTORIES = (("identities", None), ("rotor_identities", "rotors"), ("substitutions", "substitutions"),
               ("anchor_identities", "anchors"), ("mesogen_identities", "mesogens"), ("planar_identities", "planar"),
               ("junction_identities", "junctions"), ("isomer_identities", "isomers"), ("cap_identities", "caps"),
               ("tripod_identities", "tripods"), ("axial_identities", "axial"))
# Derived from the original raw_sha256-checked files. Only the top-level, absolute
# input scene pathname is omitted. All sample times and values remain in the digest.
ARM_DATA = {8: "54c45c1e06818fca1383a5ee4a0e7e919cb67131476d54f9c2a296e291f35099",
            16: "d7d9678dba7af17d9451782368251b83c2bf5fd5118bf84b604e1b2f3df05e9d"}
CLI_RECORDS = {"phase": "cases", "host": "rows", "pulls": "cases"}


def canonical(obj):
    return json.dumps(obj, sort_keys=True, allow_nan=False, separators=(",", ":")).encode()


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return checks["load"](path.read_bytes())


def graphs():
    entries = 0
    ids = set()
    for filename, option in INVENTORIES:
        args = ["bun", "--no-install", str(D/"identities.ts")]
        if option:
            args.append("--"+option)
        now = subprocess.check_output(args, timeout=35)
        require(now == (D/(filename+".json")).read_bytes(), filename+" graph or WebAssembly identity changed")
        molecules = checks["load"](now)["molecules"]
        entries += len(molecules)
        ids.update(x["id"] for x in molecules)
    return dict(groups=len(INVENTORIES), entries=entries, distinct=len(ids), identical_bytes=True)


def compare_chemistry(records):
    """Compare all saved fields. Report build identity separately from every other field."""
    digests, revisions = set(), set()
    total = 0
    for name, key in CLI_RECORDS.items():
        file = name+".json"
        old, now = read(D/file), deepcopy(records[name])
        digests.add((old.pop("executable_sha256"), now.pop("executable_sha256")))
        for a, b in zip(old[key], now[key], strict=True):
            revisions.add((a.pop("git_rev"), b.pop("git_rev")))
            total += 1
        if name == "pulls":
            revisions.add((old["product_request"].pop("git_rev"), now["product_request"].pop("git_rev")))
            total += 1
        require(canonical(now) == canonical(old), "changed input, output or claim scope in "+file)
    require(len(digests) == len(revisions) == 1, "mixed CLI builds")
    before, after = digests.pop()
    ref, current = revisions.pop()
    require(all(isinstance(v, str) and re.fullmatch("[0-9a-f]{64}", v) for v in (before, after)),
            "invalid executable SHA-256")
    require(all(isinstance(v, str) and re.fullmatch("[0-9a-f]{40}", v) for v in (ref, current)),
            "invalid git revision")
    return dict(comparisons=total, identical_nonbuild_fields=True, identical_build=before == after and ref == current,
                archived_sha256=before, compared_sha256=after, archived_git_rev=ref, compared_git_rev=current)


def chemistry(path):
    records = {}
    for name in CLI_RECORDS:
        file = name+".json"
        require(not (path/file).samefile(D/file), "need a new "+file+" from the local CLI")
        records[name] = read(path/file)
    return compare_chemistry(records)


def arm_samples(raw, digest, source, expected):
    require(sha256(raw).hexdigest() == digest, "wrong raw arm digest")
    data = checks["load"](raw)
    require(data.pop("scene") == str(source.resolve()), "wrong raw scene path")
    require(sha256(canonical(data)).hexdigest() == expected, "different arm fields or samples")
    return len(data["samples"])


def simulator(path):
    fixture, arm = path/"fixture", path/"arm"
    require(not (fixture/"fixture.json").samefile(D/"fixture.json") and not (arm/"arm.json").samefile(D/"arm.json"),
            "supply separate simulator outputs")
    require((fixture/"fixture.json").read_bytes() == (D/"fixture.json").read_bytes(), "different fixture result")
    for case in read(D/"fixture.json")["cases"]:
        scene = case["name"]+".fsim"
        require(sha256((fixture/scene).read_bytes()).hexdigest() == case["scene_sha256"], "changed "+scene)
    old, now = read(D/"arm.json"), read(arm/"arm.json")
    checks["replay"]["model"]("arm_bridge")["verify"](now)
    totals, same_raw = [], []
    for original, row in zip(old["runs"], now["runs"], strict=True):
        rate = row["rate_per_ms"]
        source = arm/f"arm-{rate}.json"
        require(sha256(source.read_bytes()).hexdigest() == row["scene_sha256"], "changed arm scene")
        raw = (arm/f"arm-{rate}-samples.json").read_bytes()
        digest = row.pop("raw_sha256")
        same_raw.append(digest == original.pop("raw_sha256"))
        totals.append(arm_samples(raw, digest, source, ARM_DATA[rate]))
    require(canonical(old) == canonical(now), "different arm summary or executable")
    return dict(fixture_identical_bytes=True, arm_samples=totals, identical_arm_data=True,
                identical_raw_arm_files=same_raw)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chemistry", type=Path, help="directory of newly generated phase, host and pulls JSON")
    parser.add_argument("--simulator", type=Path, help="directory containing fresh fixture/ and arm/ runs")
    args = parser.parse_args()
    try:
        result = dict(status="Estimated", admitted=False, grants=[], research="fc-bd-001-w55pw", graphs=graphs())
        if args.chemistry:
            result["chemistry"] = chemistry(args.chemistry.resolve())
        if args.simulator:
            result["simulator"] = simulator(args.simulator.resolve())
        print(json.dumps(result, indent=2))
    except (ValueError, OSError, KeyError, TypeError, IndexError, AttributeError, RuntimeError,
            subprocess.SubprocessError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", admitted=False, grants=[],
                              reason=str(exc), next="Inspect the first differing build, data file or case.")),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
