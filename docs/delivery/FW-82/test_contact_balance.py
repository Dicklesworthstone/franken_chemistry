"""Paired heat controls and an independent plane of attainable residual pairs."""
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
SCRIPT = HERE / "contact_balance.py"
PLATE = HERE / "foam-plate.json"
DATA = HERE / "contact-balance.json"
WET, RAW = PLATE.read_bytes(), DATA.read_bytes()
tool = runpy.run_path(str(SCRIPT))
analyze, Invalid = tool["analyze"], tool["Invalid"]


def encoded(doc):
    return json.dumps(doc).encode()


def evaluate(record, plate=None, tolerance=None):
    raw = WET if plate is None else encoded(plate)
    return analyze(encoded(dict(record, plate_sha256=sha256(raw).hexdigest())), raw, tolerance)


def command(*args, raw=None, code=0):
    proc = subprocess.run([sys.executable, "-IB", "-Werror", str(SCRIPT), *args],
                          input=raw, capture_output=True, check=False, timeout=60)
    if proc.returncode != code or b"Traceback" in proc.stderr:
        raise AssertionError((proc.returncode, proc.stdout[:360], proc.stderr[:350]))
    return proc.stdout


def distance(front, rear, stored):
    """Minimize distance to the origin on a convex hull, without eliminating the offsets."""
    def cross(a, b, c):
        return (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0])

    def chain(points):
        path = []
        for point in points:
            while len(path) > 1 and cross(path[-2], path[-1], point) <= 0:
                path.pop()
            path.append(point)
        return path

    def face(meter):
        gain, zero, intervals = meter
        return {(g*(a-z), g*(b-z)) for g, z, a, b in product(gain, zero, *intervals)}

    # Each face is affine in one input at a time. Mixing two calibrations
    # uses their mixed gain and gain-weighted indications and zero.
    cloud = sorted({(p-u-g, q-v-h)
                    for (p, q), (u, v), g, h in product(face(front), face(rear), *stored)})
    if len(cloud) == 1:
        return max(map(abs, cloud[0]))
    border = chain(cloud)[:-1] + chain(reversed(cloud))[:-1]
    edges = list(zip(border, border[1:]+border[:1], strict=True))
    if len(border) > 2 and all(cross(p, q, (0, 0)) >= 0 for p, q in edges):
        return F(0)
    # The smallest centered square touches a vertex or hits an edge on a diagonal.
    result = min(max(abs(x), abs(y)) for x, y in border)
    for (x, y), (a, b) in edges:
        for s in (-1, 1):
            u, v = x-s*y, a-s*b
            if u*v < 0:
                result = min(result, abs(x + (a-x)*u/(u-v)))
    return result


class Balances(unittest.TestCase):
    def refuses(self, data, plate=WET, code=None):
        with self.assertRaises(Invalid) as failure:
            analyze(data if isinstance(data, bytes) else encoded(data), plate)
        err = failure.exception
        self.assertTrue(err.code.startswith("FCHEM-") and err.action)
        if code:
            self.assertEqual(err.code, code)

    def test_front_can_improve_while_latent_falls(self):
        answer = analyze(RAW, WET, "1")
        self.assertEqual(answer["trial"]["status"], "inside")
        self.assertEqual(analyze(RAW, WET, "0")["trial"]["status"], "unresolved")
        self.assertIsNone(analyze(RAW, WET)["trial"])
        delta = answer["candidate_minus_reference"]
        for key, n in (("front", 130), ("sensible", 190), ("latent", -60), ("rear", 0), ("residual", 0)):
            self.assertEqual(delta[key+"_J_m2"], (n, n))
        self.assertEqual(answer["maximum_worst_J_m2"], 0)
        self.assertEqual(answer["product_verdict"], "Indeterminate")
        self.assertFalse(answer["admitted"] or answer["grants"] or answer["writes_to_chemdb"])
        self.assertEqual(answer["claim_class"], "Estimated")
        # A very different reading on a remelt sister must leave the contact balance alone.
        plate = json.loads(WET)
        plate["candidate"]["return_J_kg"] = ["1", "2"]
        self.assertEqual(evaluate(json.loads(RAW), plate)["samples"], answer["samples"])

    def test_unshared_solution_requires_two_different_gains(self):
        doc, plate = json.loads(RAW), json.loads(WET)
        plate["contact"]["meter"]["gain"] = ["0.8", "1.2"]
        doc["reference"]["matrix_J_m2"] = ["40", "40"]
        doc["candidate"]["matrix_J_m2"] = ["293", "293"]
        result = evaluate(doc, plate, "45")
        for row in result["samples"].values():
            lo, hi = row["residual_J_m2"]
            self.assertLess(lo, 0)
            self.assertGreater(hi, 0)
        self.assertEqual(result["trial"]["status"], "outside")
        self.assertEqual(evaluate(doc, plate, "46")["trial"]["status"], "unresolved")
        self.assertEqual(result["minimum_worst_J_m2"], F(4240, 93))
        setting = result["closest_readings"]
        self.assertEqual(setting["front_gain"], F(943, 930))
        self.assertEqual(setting["samples"]["candidate"]["residual_J_m2"], -F(4240, 93))
        self.assertEqual(setting["samples"]["reference"]["residual_J_m2"], F(4240, 93))

    def test_unchanged_front_extra_heat_through_back(self):
        doc, plate = json.loads(RAW), json.loads(WET)
        plate["duty"]["rear_boundary"] = "Second calibrated plate"
        doc["rear"]["interval_means_W_m2"] = [["0", "6", "0", "10"], ["6", "10", "0", "-5"]]
        result = evaluate(doc, plate)
        self.assertEqual(result["minimum_worst_J_m2"], 40)
        self.assertEqual(result["samples"]["candidate"]["residual_J_m2"], (-40, -40))
        self.assertEqual(result["candidate_minus_reference"]["front_J_m2"], (130, 130))
        doc["candidate"]["matrix_J_m2"] = ["200", "200"]
        self.assertEqual(evaluate(doc, plate)["maximum_worst_J_m2"], 0)
        doc["rear"]["meter"].update(gain=["1", "1.5"], zero_W_m2=["-2", "6"])
        result = evaluate(doc, plate)
        self.assertEqual(result["samples"]["candidate"]["rear_J_m2"], (-30, 90))
        self.assertEqual(result["candidate_minus_reference"]["rear_J_m2"], (40, 60))
        self.assertEqual(result["candidate_minus_reference"]["residual_J_m2"], (-20, 0))
        self.assertEqual(result["minimum_worst_J_m2"], 0)

    def test_zero_melt_and_bounded_per_cut_errors(self):
        doc, plate = json.loads(RAW), json.loads(WET)
        doc["reference"].update(melted_kg_m2=["0", "0"], matrix_J_m2=["320", "320"])
        plate["reference"]["residual_J_m2"] = ["-10", "12"]
        doc["reference"]["rear_residual_J_m2"] = ["-11", "5"]
        result = evaluate(doc, plate)
        self.assertEqual(result["samples"]["reference"]["residual_J_m2"], (-15, 23))
        used = result["closest_readings"]["samples"]["reference"]
        self.assertEqual(used["latent_J_m2"], 0)
        self.assertEqual(used["front_J_m2"]-used["rear_J_m2"], 400)
        self.assertEqual(used["residual_J_m2"], 0)

    def test_exact_against_residual_plane_geometry(self):
        rng = Random(1905)

        def band(a, b, divisor=1):
            lo = rng.randint(a, b)
            hi = rng.randint(lo, b) if rng.randrange(4) else lo
            return F(lo, divisor), F(hi, divisor)

        def meter():
            return band(6, 14, 10), band(-9, 10), (band(-20, 100), band(-10, 105))

        exact = missed = 0
        for _ in range(90):
            front, rear = meter(), meter()
            stored = band(-20, 51), band(-10, 62)
            expected = distance(front, rear, stored)
            worst, (x, a), (y, b) = tool["align"](front, rear, stored)
            self.assertEqual(worst, expected)
            for (low, high), value in zip((*front[:2], *rear[:2]), (x, a, y, b), strict=True):
                self.assertLessEqual(low, value)
                self.assertLessEqual(value, high)
            for f, r, s in zip(front[2], rear[2], stored, strict=True):
                self.assertLessEqual(x*(f[0]-a)-y*(r[1]-b)-s[1], worst)
                self.assertGreaterEqual(x*(f[1]-a)-y*(r[0]-b)-s[0], -worst)
            if worst:
                missed += 1
            else:
                exact += 1
        self.assertGreater(min(exact, missed), 2)

    def test_reconstruct_every_channel(self):
        doc, plate = json.loads(RAW), json.loads(WET)
        plate["contact"]["meter"].update(zero_W_m2=["-0.2", "0.7"], gain=["0.95", "1.05"])
        doc["rear"]["meter"].update(zero_W_m2=["-0.3", "0.4"], gain=["0.99", "1.02"])
        doc["rear"]["interval_means_W_m2"][1][-1] = "-2"
        for k in ("reference", "candidate"):
            plate[k]["residual_J_m2"] = ["-11", "6"]
            doc[k].update(matrix_J_m2=["100", "220"], solid_J_m2=["15", "31"], liquid_J_m2=["31", "59"],
                          melted_kg_m2=["0.0008", "0.0014"], transition_J_kg=["183000", "210000"],
                          rear_residual_J_m2=["-2", "7"])
        result = evaluate(doc, plate)
        w = result["closest_readings"]
        self.assertEqual(result["minimum_worst_J_m2"], 0)
        for k, front, rear in (("reference", 400, 0), ("candidate", 530, -10)):
            row = w["samples"][k]
            for field in (*tool["PHASES"], "melted_kg_m2", "transition_J_kg"):
                low, high = map(F, doc[k][field])
                self.assertTrue(low <= row[field] <= high)
            for face, lo, hi in (("front", front-11, front+6), ("rear", rear-2, rear+7)):
                value = row[face+"_indicated_J_m2"]
                self.assertTrue(lo <= value <= hi)
                self.assertEqual(row[face+"_J_m2"], w[face+"_gain"]*(value-10*w[face+"_zero_W_m2"]))
            self.assertEqual(row["latent_J_m2"], row["melted_kg_m2"]*row["transition_J_kg"])
            self.assertEqual(row["front_J_m2"]-row["rear_J_m2"],
                             sum(row[field] for field in tool["PHASES"])+row["latent_J_m2"])

    def test_bind_contact_clock_orientation_and_observations(self):
        self.refuses(RAW, WET+b" ", tool["POOLED"])
        for k, value in (("origin", "reported"), ("contact_s", "11"), ("area_m2", "1")):
            self.refuses(dict(json.loads(RAW), **{k: value}), code=tool["POOLED"])
        for k, value in (("coupon", "R-5"), ("melted_kg_m2", ["-0.5", "0"]),
                         ("transition_J_kg", ["0", "1"]), ("sensible_source", ""),
                         ("matrix_J_m2", ["20", "2"]), ("latent_J_m2", ["400", "400"])):
            doc = json.loads(RAW)
            doc["reference"][k] = value
            self.refuses(doc)
        for k, value in (("direction", "into-foam"), ("gain", ["0", "1"]), ("source", "")):
            doc = json.loads(RAW)
            doc["rear"]["meter"][k] = value
            self.refuses(doc)
        for bins in ([], [["1", "10", "0", "0"]], [["0", "8", "7", "8"]],
                     [["0", "6", "0", "1"], ["5", "10", "1", "2"]]):
            doc = json.loads(RAW)
            doc["rear"]["interval_means_W_m2"] = bins
            self.refuses(doc)
        doc = json.loads(RAW)
        doc["rear"]["flux_columns"].reverse()
        self.refuses(doc)
        for raw in (b"{}", b"\xff", b'{"a": "2", "a": "2"}', b'{"x": 0.1}', b"x"*524289):
            self.refuses(raw)

    def test_command_replays_only_faithful_answers(self):
        args = [str(PLATE), str(DATA), "--tolerance", "3"]
        self.assertIn(b"Candidate minus reference", command(*args))
        saved = command(*args, "--json")
        self.assertEqual(saved, command("-", *args[1:], "--json", raw=WET))
        self.assertEqual(saved, command(str(PLATE), "-", *args[2:], "--json", raw=RAW))
        replay = [*args, "--replay", "-"]
        self.assertIn(b"Replay matched.", command(*replay, raw=saved))
        for a, b in ((b"Estimated", b"Verified"), (b"180", b"181"), (b"Indeterminate", b"pass")):
            self.assertIn(b"REPLAY-DIFFERS", command(*replay, "--json", raw=saved.replace(a, b), code=2))
        for words in (["-", "-"], [*args, "--product"], [*args, "--tolerance", "3"], [*args[:3], "-1"]):
            result = json.loads(command(*words, "--json", code=2))
            self.assertEqual(result["claim_class"], "Refused")
            self.assertTrue(result["code"].startswith("FCHEM-") and result["next_actions"])


class JointGains(unittest.TestCase):
    plate = HERE / "gain-plate.json"
    balance = HERE / "gain-balance.json"

    def paired(self, tolerance, floors=("103", "3")):
        raw, wet = self.balance.read_bytes(), self.plate.read_bytes()
        baseline = analyze(raw, wet, tolerance)
        extended = analyze(raw, wet, tolerance, min_gains=floors)
        gain = extended.pop("paired_gains")
        self.assertEqual(extended, baseline)
        return gain

    def test_independent_maxima_miss_the_shared_meter(self):
        result = self.paired("0")
        self.assertEqual(result["status"], "outside")
        self.assertFalse(result["compatible"])
        self.assertEqual(sorted(result["vertices_J_m2"]), [(95, 5), (105, -5)])
        self.assertEqual(result["front_J_m2"], (95, 105))
        self.assertEqual(result["latent_J_m2"], (-5, 5))
        self.assertEqual(result["minimum_margin_J_m2"], (-8, -3))
        self.assertEqual(result["best_pair_J_m2"], (100, 0))
        self.assertEqual(self.paired("0", ("94", "-6"))["status"], "inside")

    def test_least_tolerance_with_both_floors_is_independent_of_trial(self):
        expected = self.paired("0")["closest_with_floors"]
        self.assertEqual(expected["minimum_worst_J_m2"], F(3, 2))
        self.assertEqual(expected["pair_J_m2"], (103, 3))
        self.assertEqual(self.paired("50")["closest_with_floors"], expected)
        witness = expected["readings"]
        self.assertEqual((witness["front_gain"], witness["rear_gain"]), (F(103, 100), F(41, 40)))
        self.assertEqual(self.paired("0", ("100", "0"))["closest_with_floors"]["minimum_worst_J_m2"], 0)
        for floors, causes in [(("106", "0"), ["front"]), (("0", "11"), ["latent"]),
                               (("106", "11"), ["front", "latent"])]:
            best = self.paired("1000", floors)["closest_with_floors"]
            self.assertEqual(best, {"minimum_worst_J_m2": None, "excluded_by": causes})

    def test_threshold_crossing_can_be_on_a_residual_edge(self):
        # Residuals (r, 4-r) on the segment [-1,4]. Corners alone give
        # errors of 5 and 4. The minimizing square touches the edge at (2,2).
        error = tool["gains"]["least_error"]
        zero = [(F(0), F(0))]
        self.assertEqual(error([(F(-1), F(5)), (F(4), F(0))], zero, zero), 2)
        self.assertEqual(error([(F(-2), F(-3))], zero, zero), 3)

    def test_one_tie_between_two_impossible_sides(self):
        for tol, top in (("1.49", -F(1, 50)), ("1.5", 0), ("1.51", F(1, 50))):
            result = self.paired(tol)
            self.assertEqual(result["minimum_margin_J_m2"][1], top)
            self.assertEqual(result["best_pair_J_m2"], (103+top, 3+top))
            self.assertEqual(result["compatible"], top >= 0)
            self.assertEqual(result["status"], "outside" if top < 0 else "unresolved")
            for x, y in result["vertices_J_m2"]:
                self.assertLessEqual(abs(x+y-100), 4*F(tol))
            w = result["best_readings"]
            for role, a, b, sign in (("reference", 100, 60, 1), ("candidate", 200, 180, -1)):
                r = w["samples"][role]
                self.assertEqual(r["front_J_m2"], a*w["front_gain"])
                self.assertEqual(r["rear_J_m2"], b*w["rear_gain"])
                self.assertEqual(r["residual_J_m2"], sign*F(tol))
                self.assertEqual(r["latent_J_m2"], r["melted_kg_m2"]*r["transition_J_kg"])
                self.assertEqual(r["front_J_m2"]-r["rear_J_m2"]-r["latent_J_m2"]-r["residual_J_m2"],
                                 sum(r[k] for k in tool["PHASES"]))

    def test_inconsistent_balance_has_no_conditional_winner(self):
        data = json.loads(RAW)
        data["candidate"]["matrix_J_m2"] = ["241", "241"]
        pair = analyze(encoded(data), WET, "0", min_gains=("0", "-100"))["paired_gains"]
        self.assertEqual(pair["status"], "inconsistent")
        self.assertIsNone(pair["compatible"])
        self.assertFalse(pair["vertices_J_m2"])
        self.assertNotIn("best_readings", pair)
        exact = analyze(RAW, WET, "0", min_gains=("0", "0"))["paired_gains"]
        self.assertEqual(exact["vertices_J_m2"], [(130, -60)])
        self.assertFalse(exact["compatible"])

    def test_signed_signals_and_degenerate_support(self):
        # Adding an indicated offset to a trace and its zero together must
        # preserve the joint polygon, even with a negative indicated rear.
        doc, plate = json.loads(self.balance.read_bytes()), json.loads(self.plate.read_bytes())
        expected = self.paired("2")
        for meter, shift in ((plate["contact"], 13), (doc["rear"], -23)):
            meter["meter"]["zero_W_m2"] = [str(shift)]*2
            row = meter["interval_means_W_m2"][0]
            row[2:] = [str(int(value)+shift) for value in row[2:]]
        wet = encoded(plate)
        doc["plate_sha256"] = sha256(wet).hexdigest()
        got = analyze(encoded(doc), wet, "2", min_gains=("103", "3"))["paired_gains"]
        self.assertEqual(got["vertices_J_m2"], expected["vertices_J_m2"])
        self.assertEqual(got["best_pair_J_m2"], expected["best_pair_J_m2"])
        self.assertEqual(got["best_readings"]["rear_zero_W_m2"], -23)
        self.assertEqual(got["best_readings"]["front_zero_W_m2"], 13)

    def test_command_binds_both_floors_and_tolerance(self):
        paths = [str(self.plate), str(self.balance)]
        args = [*paths, "--min-gains", "103", "3", "--tolerance", "1.5"]
        self.assertIn(b"best common margin 0", command(*args))
        saved = command(*args, "--json")
        self.assertEqual(saved, command(args[0], "-", *args[2:], "--json", raw=self.balance.read_bytes()))
        self.assertIn(b"Replay matched.", command(*args, "--replay", "-", raw=saved))
        for k, value in [(3, "104"), (4, "4"), (6, "1.6")]:
            changed = args.copy()
            changed[k] = value
            self.assertIn(b"REPLAY-DIFFERS", command(*changed, "--replay", "-", "--json", raw=saved, code=2))
        for bad in (args[:-2], [*args, "--min-gains", "1", "2"], [*args[:3], "NaN", *args[4:]]):
            failure = json.loads(command(*bad, "--json", code=2))
            self.assertEqual(failure["claim_class"], "Refused")
            self.assertTrue(failure["next_actions"] and failure["code"].startswith("FCHEM-"))


if __name__ == "__main__":
    unittest.main()
