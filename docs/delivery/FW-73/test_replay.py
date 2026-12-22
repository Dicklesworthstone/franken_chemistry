"""FW-73.03. Independent calculations from the FW-73 records, with an optional offline panel replay."""
import argparse
import csv
import hashlib
import io
import json
import re
import subprocess
import sys
import time
import tomllib
import unittest
from datetime import UTC, datetime
from fractions import Fraction as F
from itertools import combinations, product
from pathlib import Path
from statistics import median
from xml.etree import ElementTree as ET
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import energy_balance as balance
from fw73_offline import RIGHTS, RULE, Denied, b3, workbook

RAW = (HERE / "neighbour_rule.toml").read_bytes()
if hashlib.sha256(RAW).hexdigest() != RULE:
    raise ValueError("Changed rule")
SPEC = tomllib.loads(RAW.decode(), parse_float=F)
DOMAIN = SPEC["domain"]
LIMIT = SPEC["model"]["limit_K"]
OFFSET = SPEC["model"]["offset"]


def identity(key):
    """Only the canonical grammar in the frozen record. Count the terminal carbon in an acid."""
    family, n = key
    if (family not in ("alkane", "alcohol", "acid") or type(n) is not int
            or not DOMAIN["carbon"][0] <= n <= DOMAIN["carbon"][1] or family == "acid" and n % 2):
        raise ValueError("Unsupported structure or parity")
    return "C" * n + {"acid": "(=O)O", "alcohol": "O", "alkane": ""}[family]


def nearby(n, counts):
    distances = [abs(k - n) for k in counts]
    return (min(distances) <= DOMAIN["near_distance_max"] and max(distances) <= DOMAIN["far_distance_max"]
            and max(counts) - min(counts) <= DOMAIN["pair_span_max"])


def independent(key, refs):
    """Fit L - A/(n+b) directly from two anchors. Use rational arithmetic throughout."""
    identity(key)
    family, n = key
    if key in refs or len(refs) not in (1, 2):
        raise ValueError("One or two non-target references required")
    lo, hi = DOMAIN["reference_K"]
    values = {}
    for (group, i), temp in refs.items():
        identity((group, i))
        if family != group or (n - i) % 2 or not lo <= temp <= hi:
            raise ValueError("Reference family, parity or value")
        values[i] = F(temp)
    ordered = sorted(values)
    if not nearby(n, ordered):
        raise ValueError("Remote references")
    nearest = min(values, key=lambda i: (abs(n-i), i))
    err = DOMAIN["reference_error_K"]
    if len(values) == 2:
        i, j = ordered
        if values[j] - values[i] <= max(1, 2 * err):
            raise ValueError("Unresolved trend")

    def solve(v):
        fixed = LIMIT - (LIMIT - v[nearest]) * F(nearest + OFFSET, n + OFFSET)
        if len(v) == 1:
            return fixed
        left, right = LIMIT - v[i], LIMIT - v[j]
        shift = (j * right - i * left) / (left - right)
        if n + shift <= 0:
            raise ValueError("Extrapolation crosses a pole")
        local = LIMIT - left * (i + shift) / (n + shift)
        if not lo <= local <= hi:
            raise ValueError("Local prediction outside support")
        if i < n < j:
            return local
        if not lo <= fixed <= hi:
            raise ValueError("Offset outside support")
        weight = F(j-i, abs(n-i) + abs(n-j))
        return fixed * (1 - weight) + local * weight

    corners = [solve({i: values[i] + d for i, d in zip(ordered, shifts, strict=True)})
               for shifts in product((-err, err), repeat=len(values))]
    nominal = solve(values)
    if not lo <= min(corners) <= nominal <= max(corners) <= hi:
        raise ValueError("Unsupported prediction")
    return nominal, min(corners), max(corners)


def from_bank(key, bank):
    identity(key)
    family, n = key
    pool = sorted(i for group, i in bank if group == family and (n-i) % 2 == 0 and n != i)
    ranked = []
    for i, j in combinations(pool, 2):
        if nearby(n, [i, j]):
            (a, first), (b, second) = sorted(((abs(n-i), i), (abs(n-j), j)))
            ranked.append((b, a, first, second))
    if not ranked:
        raise ValueError("No pair after holding out the target")
    _, _, i, j = min(ranked)
    refs = {(family, k): bank[family, k] for k in (i, j)}
    return independent(key, refs)[0]


def exposures(raw):
    rows = list(csv.DictReader(io.StringIO(raw.decode()), delimiter="\t"))
    ids = {row["input_smiles"]: row["MoleculeId"] for row in rows}
    for panel in SPEC["panels"].values():
        if "design" in panel:
            panel = SPEC["panels"][panel["design"]]
        for family in panel["families"]:
            for n in panel["targets"] + panel["references"]:
                if identity((family, n)) not in ids:
                    raise ValueError("Missing scored structure")
    if (len(rows) != len(ids) or len(set(ids.values())) != 59
            or any(not re.fullmatch("fchem:molecule:[0-9a-f]{64}", v) for v in ids.values())
            or hashlib.sha256(raw).hexdigest() != SPEC["exposed_sha256"]):
        raise ValueError("Changed exposure list")
    return ids


def medians(data):
    """Independently stream worksheet rows by column name. Retain no published text or individual records."""
    keys = {identity(("alkane", i)): ("alkane", i) for i in range(6, 25)}
    temps = {key: [] for key in keys.values()}
    with ZipFile(io.BytesIO(data)) as archive:
        strings = ["".join(el.itertext()) for el in ET.fromstring(archive.read("xl/sharedStrings.xml"))]
        with archive.open("xl/worksheets/sheet1.xml") as sheet:
            header = None
            count = 0
            for _, row in ET.iterparse(sheet):
                if not row.tag.endswith("}row"):
                    continue
                count += 1
                values = {}
                for cell in row:
                    col = cell.attrib["r"].rstrip("0123456789")
                    value = cell.findtext("{*}v", "")
                    values[col] = strings[int(value)] if cell.get("t") == "s" else value
                row.clear()
                if header is None:
                    header = {title: col for col, title in values.items()}
                    if not {"smiles", "mpC", "donotuse", "donotusebecause"} <= header.keys():
                        raise ValueError("Missing label or flags")
                    continue
                key = keys.get(values.get(header["smiles"]))
                if key and not any(values.get(header[flag]) for flag in ("donotuse", "donotusebecause")):
                    temps[key].append(F(values[header["mpC"]]) + F("273.15"))
    if count != 28646 or not all(temps.values()):
        raise ValueError("Incomplete worksheet")
    return {k: median(v) for k, v in temps.items()}, {k: len(v) for k, v in temps.items()}


def replay_panel(name, workspace, inputs):
    ids = exposures((HERE / "exposed_structures.tsv").read_bytes())
    data = workbook(workspace, name, inputs)
    panel = SPEC["panels"][name]
    values, counts = medians(data)
    anchors = {("alkane", i): values["alkane", i] for i in panel["references"]}
    targets = [("alkane", i) for i in panel["targets"]]
    held = {ids[identity(key)] for key in targets}
    if len(held) != panel["count"] or not held.isdisjoint(ids[identity(k)] for k in anchors):
        raise ValueError("Leakage or duplicate")
    prediction = {k: from_bank(k, anchors) for k in targets}
    errors = [abs(prediction[k] - values[k]) for k in targets]
    within = sum(e <= SPEC["scoring"]["within_K"] for e in errors)
    mae = sum(errors) / len(errors)
    delta = mae - panel["mae_K"]
    accepted = within == panel["within"] and abs(delta) <= SPEC["scoring"]["tolerance_K"]
    return {
        "outcome": "PASS" if accepted else "FAIL", "count": len(errors), "within": within,
        "expected_within": panel["within"], "expected": float(panel["mae_K"]), "recomputed": float(mae),
        "difference": float(delta), "reference_entries": sum(counts[k] for k in anchors),
        "target_entries": sum(counts[k] for k in targets), "units": "K",
        "attribution": "Bradley, Williams and Lang, version 2 (CC0 1.0)", "doi": SPEC["sources"]["bradley"]["doi"],
    }


class IndependentChecks(unittest.TestCase):
    def test_closed_form_examples(self):
        a = ("acid", 10)
        b = ("acid", 14)
        self.assertEqual(independent(b, {a: F("300.3")})[0], F("324.3"))
        refs = {a: F("294.3"), b: F("334.3")}
        self.assertEqual(independent(("acid", 12), refs)[0], F("318.3"))
        self.assertEqual(independent(("acid", 18), refs)[0], LIMIT - F(4420, 69))
        for key in (("acid", 12), ("acid", 18)):
            self.assertEqual(from_bank(key, dict(reversed(refs.items()))), from_bank(key, refs))
            self.assertEqual(from_bank(key, {**refs, ("acid", 6): 205, key: 400}), from_bank(key, refs))

    def test_explicit_target_and_odd_acid_refuse(self):
        with self.assertRaisesRegex(ValueError, "non-target"):
            independent(("alkane", 10), {("alkane", 10): 240})
        with self.assertRaisesRegex(ValueError, "parity"):
            independent(("acid", 11), {("acid", 9): 245})

    def test_missing_scored_identity(self):
        content = (HERE / "exposed_structures.tsv").read_bytes()
        self.assertEqual(len(exposures(content)), 59)
        reduced = [row for row in content.splitlines(keepends=True) if b"\talkane\t23\t" not in row]
        with self.assertRaisesRegex(ValueError, "Missing scored"):
            exposures(b"".join(reduced))

    def test_invalid_inputs_cannot_return_zero_heat_or_a_zero_residual(self):
        for seconds in (-1, 0, float("nan"), float("inf")):
            with self.subTest(seconds=seconds), self.assertRaises(ValueError):
                balance.direct(25.69, 100, seconds)
        for tm, fusion in ((float("nan"), 100), (27, -1), (27, float("inf"))):
            with self.subTest(tm=tm, fusion=fusion), self.assertRaises(ValueError):
                balance.direct(tm, fusion, 60)

    def test_complete_melting_at_long_dwell(self):
        # 2.955 kg/m², 12 K rise, 0.2955 kg PCM/m² with 100 kJ/kg latent heat.
        value, residual = balance.direct(25.69, 100, 400000)
        self.assertAlmostEqual(value, 2.955 * 1.62 * 12 + 29.55, places=6)
        self.assertLess(residual, .001)

    def test_replay_and_twice_resolution_defect(self):
        original = balance.published()
        rows, worst = balance.audit(original)
        self.assertEqual(len(rows), 30)
        self.assertEqual(len({(r["decision"], r["fixed"]) for r in rows}), 30)
        self.assertLessEqual(worst, .001)
        self.assertTrue(all(r["reproduced"] and r["bracketed"] for r in rows))
        original["contact"]["1800"]["needed_J_g"]["1.0"] += 2 * balance.CLOSE["fusion_heat_J_g"]
        original["recharge"]["melting_point_minus_room_K_needed"]["0.9"][1] -= 2 * balance.CLOSE["melting_point_K"]
        changed, _ = balance.audit(original)
        expected = {("heat 1800 s", 1), ("recharge 0.9", 100)}
        for test in ("reproduced", "bracketed"):
            self.assertEqual({(r["decision"], r["fixed"]) for r in changed if not r[test]}, expected)


def events(workspace):
    start = time.monotonic()
    run = "fw-73.03-" + str(time.time_ns())
    rev = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=HERE, text=True).strip()
    common = {name: b3((HERE / name).read_bytes()) for name in
              ("test_replay.py", "fw73_offline.py", "neighbour_rule.toml", "exposed_structures.tsv")}

    def line(inputs, *, outcome, refusal=None, **detail):
        return dict(ts=datetime.now(UTC).isoformat(timespec="seconds"), run=run, bead="FW-73.03",
                    journey=None, stage="replay", crate=None, git_rev=rev, inputs=inputs, outcome=outcome,
                    refusal=refusal, colour="Estimated", admitted=False, grants=[], policy=None,
                    budget={"cores": 1, "rss_mib": 2048, "wall_s": 180},
                    elapsed_ms=round(1000 * (time.monotonic() - start)), **detail)

    for name, design in SPEC["panels"].items():
        inputs = dict(common)
        try:
            result = replay_panel(name, workspace, inputs)
        except Denied as exc:
            result = {
                "outcome": "Unavailable", "refusal": RIGHTS, "count": 0, "expected": float(design["mae_K"]),
                "recomputed": None, "difference": None, "cause": str(exc),
                "fix": "Review the release-specific rights and supply a permitted offline copy.",
            }
        except (ValueError, KeyError, OSError) as exc:
            result = {
                "outcome": "FAIL", "refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "cause": type(exc).__name__,
                "fix": "Check the frozen inputs and the complete target and reference sets.",
            }
        yield line(inputs, panel=name, expected_count=design["count"], **result)
    inputs = {name: b3((HERE / name).read_bytes()) for name in
              ("test_replay.py", "energy_balance.py", "scenario.toml", "result.json")}
    decisions, maximum = balance.audit(balance.published())
    if len(decisions) != 30:
        raise ValueError("Incomplete set of contact and recharge decisions")
    for check in decisions:
        passed = check["reproduced"] and check["bracketed"]
        yield line(inputs, outcome="PASS" if passed else "FAIL", max_energy_residual_J_m2=maximum,
                   units="K" if check["decision"].startswith("recharge") else "J/g", **check)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", required=True, type=Path, help="offline workspace containing quarantine/")
    args = parser.parse_args()
    outcomes = set()
    for row in events(args.replay):
        print(json.dumps(row, sort_keys=True, allow_nan=False), flush=True)
        outcomes.add(row["outcome"])
    if "FAIL" in outcomes:
        return 1
    return 0 if outcomes == {"PASS"} else 2


if __name__ == "__main__":
    if "--replay" in sys.argv:
        sys.exit(main())
    unittest.main()
