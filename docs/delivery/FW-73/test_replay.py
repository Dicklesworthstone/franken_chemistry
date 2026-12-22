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
PANEL_INPUTS = ("neighbour_rule.toml", "exposed_structures.tsv", "fw73_offline.py")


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
        check_coverage(rows)
        for broken in (rows[1:], [*rows[:-1], rows[0]]):
            with self.assertRaisesRegex(ValueError, "Incomplete or repeated"):
                check_coverage(broken)
        self.assertLessEqual(worst, .001)
        self.assertTrue(all(r["reproduced"] and r["bracketed"] for r in rows))
        original["contact"]["1800"]["needed_J_g"]["1.0"] += 2 * balance.CLOSE["fusion_heat_J_g"]
        original["recharge"]["melting_point_minus_room_K_needed"]["0.9"][1] -= 2 * balance.CLOSE["melting_point_K"]
        changed, _ = balance.audit(original)
        expected = {("heat 1800 s", 1), ("recharge 0.9", 100)}
        for test in ("reproduced", "bracketed"):
            self.assertEqual({(r["decision"], r["fixed"]) for r in changed if not r[test]}, expected)

    def test_panel_agreement_requires_two_complete_sets_and_matching_sources(self):
        # Synthetic event fields only. No workbook, measurement or access to a refused source.
        inputs = dict.fromkeys(PANEL_INPUTS, "same")
        replayed = [dict(panel=p, git_rev="r", inputs=inputs, count=0, outcome="Unavailable", refusal=RIGHTS)
                    for p in SPEC["panels"]]
        pair_panels(replayed, replayed[::-1])
        for broken in (replayed[:-1], [*replayed, replayed[0]], [*replayed[:-1], replayed[0]]):
            with self.assertRaisesRegex(ValueError, "melting panel"):
                pair_panels(replayed, broken)
        for bad in ({"refusal": None}, {"count": 1}, {"outcome": "PASS"}, {"git_rev": "other"},
                    {"inputs": {**inputs, "fw73_offline.py": "other"}}, {"inputs": {}}):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                pair_panels(replayed, [{**replayed[0], **bad}, *replayed[1:]])

    def test_two_separately_passing_scores_can_still_disagree(self):
        rows = []
        for panel, spec in SPEC["panels"].items():
            inputs = dict.fromkeys(PANEL_INPUTS, "same")
            row = dict(panel=panel, git_rev="r", inputs=inputs, count=0, outcome="Unavailable", refusal=RIGHTS)
            if panel == "alkane_bradley":
                inputs["workbook"] = "synthetic"
                row.update(outcome="PASS", refusal=None, count=spec["count"], within=spec["within"],
                           reference_entries=8, target_entries=11, recomputed=.771, mae_K=.771)
            rows.append(row)
        pair_panels(rows, rows[::-1])
        # The stated 0.01 K tolerance includes equality, even when float subtraction would exceed it.
        def altered(**changes):
            return [{**r, **changes} if r["outcome"] == "PASS" else r for r in rows]

        pair_panels(altered(recomputed=.78), altered(mae_K=.79))
        for bad in ({"mae_K": .789}, {"mae_K": float("nan")}, {"within": 0}, {"target_entries": 12},
                    {"inputs": {**dict.fromkeys(PANEL_INPUTS, "same"), "workbook": "other"}}):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                pair_panels(rows, altered(**bad))


def events(workspace):
    start = time.monotonic()
    run = "fw-73.03-" + str(time.time_ns())
    rev = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=HERE, text=True).strip()
    common = {name: b3((HERE / name).read_bytes()) for name in ("test_replay.py", *PANEL_INPUTS)}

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
    check_coverage(decisions)
    for check in decisions:
        passed = check["reproduced"] and check["bracketed"]
        yield line(inputs, outcome="PASS" if passed else "FAIL", max_energy_residual_J_m2=maximum,
                   units="K" if check["decision"].startswith("recharge") else "J/g", **check)


def check_coverage(decisions):
    expected = {(f"heat {s} s", i) for s in balance.CONTACT["dwells_s"] for i in range(-1, 4)}
    expected.update((f"recharge {p}", h) for p in balance.RECHARGE["thresholds"] for h in balance.HEATS)
    if len(decisions) != len(expected) or {(d["decision"], d["fixed"]) for d in decisions} != expected:
        raise ValueError("Incomplete or repeated contact and recharge decisions")


def pair_panels(replayed, compared):
    """Never infer agreement from two incomplete sets, two refusals or the order in which panels ran."""
    def index(rows):
        by_name = {row["panel"]: row for row in rows}
        if len(rows) != len(by_name) or by_name.keys() != SPEC["panels"].keys():
            raise ValueError("Incomplete or repeated melting panel")
        return by_name

    first, second = index(replayed), index(compared)
    for name, spec in SPEC["panels"].items():
        a, b = first[name], second[name]
        if a["git_rev"] != b["git_rev"]:
            raise ValueError(f"{name} ran at different revisions")
        shared = a["inputs"].keys() & b["inputs"].keys()
        if not set(PANEL_INPUTS) <= shared:
            raise ValueError(f"{name} is missing the rule, exposures or permissions check")
        for key in shared:
            if a["inputs"][key] != b["inputs"][key]:
                raise ValueError(f"{name} used different {key} inputs")
        if a["outcome"] != b["outcome"]:
            raise ValueError(f"{name} had different outcomes")
        if a["outcome"] == "Unavailable":
            if any(r["refusal"] != RIGHTS or r["count"] for r in (a, b)):
                raise ValueError(f"{name} was scored despite a rights refusal")
        elif a["outcome"] == "PASS":
            if any(not r["inputs"].get("workbook") or r["refusal"] is not None
                   or r["count"] != spec["count"] or r["within"] != spec["within"] for r in (a, b)):
                raise ValueError(f"{name} has inconsistent counts or no workbook")
            if any(a[k] != b[k] for k in ("reference_entries", "target_entries")):
                raise ValueError(f"{name} used different numbers of measurements")
            scores = F(str(a["recomputed"])), F(str(b["mae_K"])), spec["mae_K"]
            if max(scores) - min(scores) > SPEC["scoring"]["tolerance_K"]:
                raise ValueError(f"{name} mean absolute errors disagree")
        elif a["outcome"] != "FAIL":
            raise ValueError(f"{name} has an unrecognized outcome")


def paired_log(replay, comparator):
    """The log schema names the plan consumer. Keep the actual FW task and the original run of each check."""
    panels = [r for r in replay if "panel" in r]
    pair_panels(panels, comparator)
    check_coverage([r for r in replay if "panel" not in r])
    driver = panels[0]["inputs"]["test_replay.py"]
    for row in [*replay, *comparator]:
        if row["git_rev"] != panels[0]["git_rev"] or row["inputs"].get("test_replay.py", driver) != driver:
            raise ValueError("The replay inputs changed during the run")
        if row["admitted"] is not False or row["grants"] != [] or row["colour"] != "Estimated":
            raise ValueError("A historical replay cannot grant admission")
        if "panel" in row:
            consumer = "BD-114.03"
        else:
            consumer = "BD-169" if row["decision"].startswith("recharge") else "BD-130"
        yield {**row, "bead": consumer, "detail": {"fw_bead": row["bead"]},
               "inputs": {**row["inputs"], "test_replay.py": driver}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", required=True, type=Path, help="offline workspace containing quarantine/")
    parser.add_argument("--with-comparator", action="store_true",
                        help="also run the original comparator and emit a checked section 56 log")
    args = parser.parse_args()
    rows = events(args.replay)
    if args.with_comparator:
        # Finish the independent calculations before importing the original implementation.
        replay = list(rows)
        import neighbour
        try:
            rows = list(paired_log(replay, list(neighbour.events(args.replay))))
        except (KeyError, ValueError) as exc:
            print(f"Cannot pair the two replays: {exc}", file=sys.stderr)
            return 1
    outcomes = set()
    for row in rows:
        print(json.dumps(row, sort_keys=True, allow_nan=False), flush=True)
        outcomes.add(row["outcome"])
    if "FAIL" in outcomes:
        return 1
    return 0 if outcomes == {"PASS"} else 2


if __name__ == "__main__":
    if "--replay" in sys.argv:
        sys.exit(main())
    unittest.main()
