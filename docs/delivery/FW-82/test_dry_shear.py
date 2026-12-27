"""Synthetic PROT-AGE-05 dry-control checks using original direct shear and tack formats."""
import hashlib
import json
import runpy
import subprocess
import sys
import unittest
from fractions import Fraction as F
from itertools import combinations, product
from pathlib import Path
from random import Random

HERE = Path(__file__).resolve().parent
CMD = HERE / "dry_shear.py"
CSV = HERE / "dry-shear.csv"
PANEL = CSV.read_bytes()
study = runpy.run_path(str(CMD))
compare = study["comparison"]
solve = study["solve"]
Refused = study["Refused"]
VISITS = ("initial", "reference", "return")
PLAN = "B damp and A held dry. Both then one hour dry at 306.15 K."
BASIC = ("--exposed", "strip-B", "--dry-control", "strip-A", "--visits", *VISITS,
         "--origin", "synthetic", "--support", "Free strips", "--drying-plan", PLAN)
PULLS = ("--exposed-pulls", "film-B", HERE / "humid-reference.tack", HERE / "humid-return.tack",
         "--dry-pulls", "film-A", HERE / "paired-reference.tack", HERE / "paired-return.tack",
         "--matched-by", "Matched histories and free strips", "--shared-calibration", "Same zero and device")


def analyze(raw=PANEL):
    return study["analyze"](raw, "strip-B", "strip-A", VISITS, "synthetic", "Free strips", PLAN)


def command(*args, data=b""):
    return subprocess.run([sys.executable, "-IB", "-Werror", CMD, *args], input=data,
                          capture_output=True, timeout=60, check=False)


def oracle(rows):
    """Enumerate raw corners, then minimize the upper envelope at its breakpoints."""
    lines = [(F(0), F(0))]
    for row in rows:
        endpoints = []
        for b, w, d, x, y, z in product(*row["exposed_MPa"], *row["dry_MPa"]):
            # Predicted minus observed difference at fractions zero and one.
            endpoints.append(((w - d) - (y - z), (b - d) - (x - z)))
        left, right = zip(*endpoints, strict=True)
        lines.extend([(min(left), min(right)), (-max(left), -max(right))])

    knots = {F(0), F(1)}
    for (a, b), (x, y) in combinations(lines, 2):
        if b - a != y - x:
            r = (x - a) / ((b - a) - (y - x))
            if 0 < r < 1:
                knots.add(r)
    costs = {r: max((1-r)*a + r*b for a, b in lines) for r in knots}
    minimum = min(costs.values())
    best = [r for r, value in costs.items() if value == minimum]
    return minimum, (min(best), max(best))


def exact(wet, retest):
    def fixed(x):
        return F(x), F(x)
    return compare(F(1), "storage", [fixed(x) for x in (5, wet, retest)], [fixed(3)]*3)


class Retest(unittest.TestCase):
    def test_return_to_baseline_in_storage_can_conflict_with_loss(self):
        result = analyze()
        self.assertEqual(result["input_sha256"], hashlib.sha256(PANEL).hexdigest())
        self.assertEqual([q["fraction"] for q in result["rows"]],
                         [(F(19,20), 1), (F(3,10), F(2,5)), (F(3,4), F(11,12)), (F(1,2), 1)])
        self.assertIsNone(result["common_fraction"])
        self.assertEqual(result["minimum_retest_gap_MPa"], F(11,60))
        self.assertEqual(result["minimizing_fraction"], (F(23,30),)*2)
        self.assertEqual({(x["frequency_Hz"], x["channel"]) for x in result["lower_bound"]},
                         {(1,"storage"), (1,"loss")})
        self.assertFalse(result["unchanged_contrast_possible"])
        self.check_solution(result["rows"], result)

    def test_full_partial_overshoot_wrong_direction_and_zero_exposure(self):
        for wet, retest, allowed, gap in [
                (4, 5, (1,1), 0), (6, 6, (0,0), 0), (3, 4, (F(1,2),)*2, 0),
                (5, 5, (0,1), 0), (5, 7, None, 2), (4, 6, None, 1), (4, 3, None, 1)]:
            row = exact(wet, retest)
            result = solve([row])
            self.assertEqual(result["common_fraction"], allowed)
            self.assertEqual(result["unchanged_contrast_possible"], wet == retest == 5)
            self.assertEqual(result["minimum_retest_gap_MPa"], gap)
            self.check_solution([row], result)
        # Every fraction fits a different retest. A constant three-visit contrast does not fit.
        free = compare(F(1), "loss", [(F(0),F(0)), (F(2),F(2)), (F(0),F(2))], [(F(0),F(0))]*3)
        self.assertEqual(free["fraction"], (0,1))
        self.assertFalse(solve([free])["unchanged_contrast_possible"])

    def check_solution(self, rows, result):
        minimum, best = oracle(rows)
        self.assertEqual(result["common_fraction"], None if minimum else best)
        self.assertEqual(result["minimizing_fraction"], best)
        self.assertEqual(result["minimum_retest_gap_MPa"], minimum)
        self.assertEqual([x["fraction"] for x in result["witnesses"]], sorted(set(best)))
        for example in result["witnesses"]:
            r = example["fraction"]
            gaps = []
            for x, row in zip(example["readings"], rows, strict=True):
                for key in ("frequency_Hz", "channel"):
                    self.assertEqual(x[key], row[key])
                for key in ("exposed_MPa", "dry_MPa"):
                    for v, (lo, hi) in zip(x[key], row[key], strict=True):
                        self.assertTrue(lo <= v <= hi)
                b, w, d = [e - c for e, c in zip(x["exposed_MPa"], x["dry_MPa"], strict=True)]
                target = w + r * (b - w)
                self.assertEqual(x["target_contrast_MPa"], target)
                self.assertEqual(x["retest_gap_MPa"], target - d)
                gaps.append(abs(target - d))
            self.assertEqual(max(gaps), minimum)
        proof = result["lower_bound"]
        if minimum == 0:
            self.assertFalse(proof)
            return
        self.assertIn(len(proof), (1,2))
        self.assertEqual(sum(term["weight"] for term in proof), 1)
        self.assertTrue(all(term["weight"] > 0 for term in proof))
        for r in (0,1):
            bound = F(0)
            for term in proof:
                row = next(x for x in rows if all(x[k] == term[k] for k in ("channel", "frequency_Hz")))
                goal, d = row["contrast_MPa"][1-r], row["contrast_MPa"][2]
                value = goal[0] - d[1] if term["side"] == "above_retest" else d[0] - goal[1]
                self.assertEqual(value, term["intercept"] + term["slope"] * r)
                bound += term["weight"] * value
            self.assertGreaterEqual(bound, minimum)

    def test_256_random_panels_against_the_original_six_reading_boxes(self):
        rng = Random(80391)

        def strip():
            return [tuple(sorted((F(rng.randrange(24), 10), F(rng.randrange(24), 10)))) for _ in VISITS]

        compatible = 0
        for _ in range(256):
            rows = [compare(F(i+1), "storage", strip(), strip()) for i in range(rng.randrange(1, 6))]
            result = solve(rows)
            self.check_solution(rows, result)
            compatible += result["common_fraction"] is not None
            swapped = solve([compare(x["frequency_Hz"], x["channel"], x["dry_MPa"], x["exposed_MPa"])
                             for x in rows])
            for key in ("minimizing_fraction", "common_fraction", "unchanged_contrast_possible",
                        "minimum_retest_gap_MPa"):
                self.assertEqual(result[key], swapped[key])
        self.assertTrue(0 < compatible < 256)


class Readings(unittest.TestCase):
    def test_direct_hz_is_not_interpolated_and_repeats_use_both_channels(self):
        head, *body = PANEL.splitlines()
        second = [line for line in body if line.split(b",")[6] == b"2"]
        direct = b"\n".join([head, *reversed(second)]) + b"\n"
        result = analyze(direct)
        self.assertEqual([row["frequency_Hz"] for row in result["rows"]], [2, 2])
        self.assertEqual(result["common_fraction"], (F(3,4), F(11,12)))
        self.assertEqual(result["minimum_retest_gap_MPa"], 0)
        self.assertEqual(result["method"]["temperature_K"], F("306.15"))
        self.assertEqual(result["method"]["strain_fraction"], F(1,1000))
        more = second[-1].replace(b"4.15,4.25,1.10,1.20", b"4.2,4.3,1.0,1.15")
        self.assertNotEqual(more, second[-1])
        narrowed = analyze(direct + more)
        self.assertEqual(narrowed["rows"][0]["exposed_MPa"][-1], (F("4.2"), F("4.25")))
        self.assertEqual(narrowed["rows"][1]["exposed_MPa"][-1], (F("1.1"), F("1.15")))
        self.assertEqual(narrowed["common_fraction"], (F(5,6), F(11,12)))
        self.assertEqual(sum(x["readings"] for x in narrowed["counts"]), 7)
        for changed in (more.replace(b"4.2,4.3", b"4.3,4.3"), more.replace(b"1.0,1.15", b"1.0,1.01")):
            with self.assertRaises(Refused) as error:
                analyze(direct + changed)
            self.assertEqual(error.exception.code, study["UNDEFINED"])

    def test_incomplete_controls_and_axes_cannot_change_the_question(self):
        lines = PANEL.splitlines(keepends=True)
        for raw in (b"", b"\xff", b"x"*65537, b"".join(lines[:-1]), b"".join(lines[0:1]+lines[3:]),
                    PANEL + 31*lines[1], PANEL + b"\n", PANEL + b"surplus\n"):
            with self.assertRaises(Refused):
                analyze(raw)
        for old, new in (
                (b"frequency_Hz", b"omega_rad_s"), (b"storage_max_MPa", b"storage_max_Pa"),
                (b"strip-B", b"third"), (b"return", b"unobserved"), (b"initial", b"reference"),
                (b"shear", b"tension"), (b",33,", b",34,"), (b",33,", b",-200,"),
                (b",0.1,", b",0.3,"), (b",0.1,", b",0.09,"), (b",0.2,", b",0.4,"),
                (b"20,5,1", b"20,5,0"), (b"20,5,1", b"20,5,2"), (b",0.2,1,", b",0.2,1.1,"),
                (b",0.2,1,", b",0.2,0,"), (b"3.05,3.15", b"3.05,"), (b"3.05,3.15", b"3.25,3.15")):
            self.assertIn(old, PANEL)
            with self.subTest(old=old,new=new), self.assertRaises(Refused):
                analyze(PANEL.replace(old, new, 1))
        # A whole valid isotherm with different geometry or strain still cannot be pooled.
        for before, after in ((b"20,5,1",b"20,6,1"), (b",33,",b",35,"), (b"0.1,0.2",b"0.15,0.2"),
                              (b",shear,",b",tension,")):
            with self.assertRaises(Refused) as error:
                analyze(b"".join(lines[:-2]) + b"".join(lines[-2:]).replace(before,after))
            self.assertEqual(error.exception.code, study["POOLED"])

    def test_joint_command_preserves_the_shear_result_and_separate_observations(self):
        shear = command("-", *BASIC, "--json", data=PANEL)
        self.assertEqual(shear.returncode, 0, shear.stdout)
        report = json.loads(shear.stdout)
        self.assertEqual(report["schema"], "fchem.dry-shear.v1")
        self.assertEqual(report["input_sha256"], hashlib.sha256(PANEL).hexdigest())
        self.assertEqual(report["claim_class"], "NoClaim")
        self.assertEqual(report["product_verdict"], "Indeterminate")
        self.assertFalse(report["admitted"] or report["grants"] or report["source_documents_verified"])
        self.assertIsNone(report["common_fraction"])
        self.assertEqual(report["minimum_retest_gap_MPa"], "11/60")
        both = command(CSV, *BASIC, *PULLS, "--json")
        self.assertEqual(both.returncode, 0, both.stdout)
        merged = json.loads(both.stdout)
        self.assertEqual(merged.pop("matched_by"), PULLS[-3])
        pulls = merged.pop("withdrawals")
        self.assertEqual(merged, report)
        self.assertEqual(pulls["adjusted"]["work_j_m2"]["shared_change"], ["114/2525", "119/150"])
        self.assertEqual(pulls["drying_plan"], PLAN)
        self.assertEqual(pulls["dry_control"]["second"]["checkpoint"], VISITS[-1])
        self.assertFalse(pulls["admitted"] or pulls["grants"])
        shown = command(CSV, *BASIC, *PULLS)
        self.assertEqual(shown.returncode, 0)
        for text in ("33 °C", "0.1%", "1 Hz storage", "11/60 MPa", "23/30", "1 Hz loss",
                     "Indeterminate", "0.045148514", "force curves do not enter"):
            self.assertIn(text, shown.stdout.decode())

    def test_mismatched_companions_refuse_without_a_partial_fit(self):
        result = analyze()
        files = [PULLS[i].read_text() for i in (2,3,6,7)]
        films = ("film-B", "film-A")
        for mismatch, names, old, new in (
                (result, films[::-1], "", ""), (result, ("strip-B","film-A"), "", ""),
                (dict(result, origin="instrument"), films, "", ""),
                (result, films, "306.15", "307.15"), (result, films, "thickness_m=0.001", "thickness_m=0.002"),
                (result, films, "checkpoint=reference", "checkpoint=late")):
            with self.assertRaises(Refused) as error:
                study["with_pulls"](mismatch, [s.replace(old,new) for s in files], names, "same", "matched")
            self.assertEqual(error.exception.code, study["POOLED"])
        pipe = list(PULLS)
        pipe[2] = "-"
        for args, data in (
                ((CSV,*BASIC,*PULLS[:4]), b""), ((CSV,*BASIC,*PULLS[:-2]), b""),
                ((CSV,*BASIC,"--origin","instrument"), b""), (("-",*BASIC,*pipe), PANEL),
                ((CSV,*BASIC,*pipe), files[0].replace("original_area_m2=0.0001","original_area_m2=100").encode()),
                ((CSV,*BASIC,*pipe), files[0].replace("checkpoint=reference\n","").encode()),
                ((CSV,*BASIC,*pipe), b" "+b"x"*2**20),
                ((CSV,*BASIC,*PULLS[:2],PULLS[3],*PULLS[3:]), b"")):
            refusal = command(*args, "--json", data=data)
            self.assertEqual(refusal.returncode, 2, refusal.stdout)
            result = json.loads(refusal.stdout)
            self.assertEqual(result["claim_class"], "Refused")
            self.assertTrue(result["reason"] and result["code"].startswith("FCHEM-") and result["next_actions"])
            self.assertFalse(result["grants"] or result["admitted"])
            self.assertNotIn("rows", result)


if __name__ == "__main__":
    unittest.main()
