"""The contact reader must work from positions and electrical readings without event labels."""
from fractions import Fraction
import hashlib
from itertools import product
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

D = Path(__file__).resolve().parent/"actuation"
tool = D/"contact_trace.py"
contact = runpy.run_path(str(tool))


def trace():
    # Quiet at first compression, then still inside a 6 nm range, then clear.
    # The second compression starts after the rail went to zero.
    gaps = [12, -4, 0, 3, 11, 12, -2, 9, 13]
    return dict(schema="quiet.contact.v1", columns=contact["COLUMNS"], source="synthetic",
                positive_gap="separated", force_kind="signed_normal", specimen="toy", mounting="one",
                state="fresh", protocol="demonstrate a late hit", speed_source="test bound",
                range_source="toy law", uncertainty_source="exact knots", speed_mm_s=2,
                mount_nm=12, range_nm=[6, 6], receiver_mass_mg=[1000, 1000], spring_mN_m=[800000, 800000],
                end_velocity_um_s=0, energy_limit_pJ=40000, force_floor_uN=10,
                cutoff_us=20, shutdown_us=40, zero_rail_us=50,
                absolute_bounds={k: 0 for k in contact["ERRORS"]},
                samples=[[i*10, 12-g, 0, g, 10 if i == 1 else 0, -2*i, 5 if i < 5 else 0]
                         for i, g in enumerate(gaps)])


def analyze(doc):
    return contact["analyze"](json.dumps(doc).encode())


class Contact(unittest.TestCase):
    def test_late_hit_after_actual_removal_and_separate_escape(self):
        res = analyze(trace())
        self.assertEqual((res["status"], res["admitted"], res["grants"]), ("Estimated", False, []))
        self.assertEqual(res["compression"]["witnesses_us"], [10, 60])
        self.assertEqual(res["opening_witnesses_us"], [30, 70])
        self.assertEqual(res["escape_witnesses_us"], [40, 70])
        self.assertEqual(res["quiet_without_departure_us"], 10)
        self.assertEqual(res["quiet_inside_range_us"], 30)
        self.assertEqual(res["idle"]["new_compression_after_open_us"], 60)
        self.assertEqual(res["idle"]["clearance"], "nonpositive")
        self.assertEqual(res["idle_sampled_terminal_nC"], [-16, -10])
        self.assertEqual(res["end_terminal_nC"], [-16, -16])

    def test_zero_or_negative_force_does_not_override_the_gap(self):
        doc = trace()
        before = analyze(doc)
        for row in doc["samples"]:
            row[4] = -110
        after = analyze(doc)
        self.assertIsNone(after["quiet_inside_range_us"])
        self.assertIsNone(after["quiet_without_departure_us"])
        for key in ("compression", "opening_witnesses_us", "escape_witnesses_us", "idle"):
            self.assertEqual(after[key], before[key])
        doc["force_kind"] = "compressive_only"
        self.refusal(doc, "EXTRACT")

    def test_visible_pressure_and_kept_contact_do_not_prove_a_new_hit(self):
        doc = trace()
        for row in doc["samples"][1:]:
            row[1], row[3], row[4] = 14, -2, 100
        result = analyze(doc)
        self.assertEqual(result["compression"]["distinct_with_opening_at_least"], 1)
        self.assertIsNone(result["idle"]["new_compression_after_open_us"])
        self.assertEqual(result["escape_witnesses_us"], [])

    def test_interval_support_is_exact_against_all_cones(self):
        # Compare the claimed open interiors with all original cones, not
        # with the implementation's tightened node values. Half-step probes
        # avoid endpoints at which strict contact must be handled separately.
        times = [0, 2, 5, 6]
        for vals in product((-2, 0, 2), repeat=4):
            low, high = [x-1 for x in vals], [x+1 for x in vals]
            a, b = low[:], high[:]
            contact["gap"]["tighten"](times, a, b, 2)
            for inner, values in ((True, b), (False, a)):
                runs = contact["excursions"](times, values, 2, forced=inner)
                spans = [(Fraction(x), Fraction(y)) for x, y in runs]
                for j in range(1, 24, 2):
                    t = Fraction(j, 4)
                    top = min(v+2*abs(t-u) for v, u in zip(high, times, strict=True))
                    bottom = max(v-2*abs(t-u) for v, u in zip(low, times, strict=True))
                    self.assertEqual(any(x < t < y for x, y in spans), (top if inner else bottom) < 0,
                                     (t, vals, inner, spans))

    def test_tangency_and_subsample_contacts(self):
        runs = contact["excursions"]
        self.assertEqual(runs([0, 2], [-1, -1], 1, forced=True), [["0", "1"], ["1", "2"]])
        self.assertEqual(runs([0, 2], [1, 1], 1, forced=False), [])
        self.assertEqual(runs([0, 2], [1, 1], 3, forced=False), [["1/3", "5/3"]])
        self.assertEqual(runs([0, 1, 2], [-1, 0, -1], 1, forced=False), [["0", "1"], ["1", "2"]])
        self.assertEqual(runs([0, 1, 2], [-1, -1, -1], 1, forced=True), [["0", "2"]])

    def test_restart_is_not_needed_to_read_the_shutoff_wave(self):
        saved = json.loads((D/"restcurves.json").read_bytes())["waves"]["reference"]
        for kind in ("biased", "neutral"):
            doc = contact["example"](kind)
            report = analyze(doc)
            wave = saved[kind]
            self.assertEqual(len(doc["samples"]), 601)
            for j, name, scale in ((2, "load_mm", 10**6), (3, "gap_um", 1000), (4, "force_N", 10**6),
                                   (6, "rail_V", 1000)):
                for row, expected in zip(doc["samples"], wave[name], strict=True):
                    self.assertAlmostEqual(row[j], expected*scale, delta=1.01)
            self.assertIsNotNone(report["quiet_inside_range_us"])
            self.assertIsNone(report["idle"]["new_compression_after_open_us"])
            if kind == "biased":
                witness = report["after_request"]["new_compression_after_open_us"]
                true_hit = 100000+wave["hits_ms"][0]*1000
                self.assertTrue(true_hit <= witness < true_hit+500)
                self.assertLess(witness, doc["zero_rail_us"])
                self.assertEqual(report["receiver"]["result"], "exceeds")
                self.assertEqual(report["idle"]["clearance"], "nonpositive")
            else:
                self.assertEqual(wave["hits_ms"], [])
                self.assertIsNone(report["after_request"]["new_compression_after_open_us"])
                self.assertEqual(report["receiver"]["result"], "within")
                self.assertEqual(report["idle"]["interaction_clearance"], "outside")
                actual = json.loads((D/"zero.json").read_bytes())["Q52"]["groups"]["reference"][2]
                low, high = report["idle"]["minimum_gap_nm"]
                self.assertLessEqual(low, 1000*actual["min_idle_gap_um"])
                self.assertGreaterEqual(high, 1000*actual["min_idle_gap_um"])

    def test_external_errors_and_range_uncertainty_survive(self):
        doc = trace()
        doc.update(source="external", range_nm=[4, 40], absolute_bounds={k: 1 for k in contact["ERRORS"]})
        doc["samples"][6][1], doc["samples"][6][3] = 16, -4
        result = analyze(doc)
        self.assertEqual(result["source"], "external")
        self.assertFalse(result["admitted"])
        self.assertEqual(result["escape_witnesses_us"], [])
        self.assertEqual(result["receiver"]["result"], "within")

    def test_single_mount_cannot_change_between_samples(self):
        doc = trace()
        doc["absolute_bounds"]["mount_nm"] = 3
        for row in doc["samples"]:
            row[1] += 1
        self.assertEqual(analyze(doc)["mount_nm"], [13, 13])
        doc["absolute_bounds"]["time_us"] = 2
        doc["samples"][0][1] -= 2
        self.refusal(doc, "EXTRACT")

    def test_kinetic_energy_can_fail_with_zero_end_position(self):
        doc = trace()
        doc["end_velocity_um_s"] = -10000
        motion = analyze(doc)["receiver"]
        self.assertEqual(motion["energy_pJ"], [50000, 50000])
        self.assertAlmostEqual(motion["equivalent_amplitude_nm"][0], 1.e7/(800000**.5))
        self.assertEqual(motion["result"], "exceeds")
        doc["energy_limit_pJ"] = 50000
        self.assertEqual(analyze(doc)["receiver"]["result"], "within")
        doc["absolute_bounds"]["end_velocity_um_s"] = 1
        self.assertEqual(analyze(doc)["receiver"]["result"], "unresolved")

    def test_one_tick_over_the_energy_limit_survives_json_rounding(self):
        doc = contact["example"]("fresh")
        doc.update(spring_mN_m=[1, 1], speed_mm_s=300, end_velocity_um_s=200000, energy_limit_pJ=20000000)
        doc["samples"][-1][2] = 1
        answer = analyze(doc)["receiver"]
        self.assertEqual(answer["result"], "exceeds")
        squared = 4*10**16+1
        exact = Fraction(squared, 2*10**9)
        self.assertEqual(answer["exact_energy_pJ"], [str(exact)]*2)
        for result in (answer, json.loads(json.dumps(answer), parse_float=Fraction)):
            lo, hi = result["energy_pJ"]
            self.assertLessEqual(lo, exact)
            self.assertGreaterEqual(hi, exact)
            low, high = map(Fraction, result["equivalent_amplitude_nm"])
            self.assertLessEqual(low**2, squared)
            self.assertGreaterEqual(high**2, squared)

    def test_initial_amplitude_uses_the_opposite_stiffness_extreme(self):
        doc = trace()
        doc.update(receiver_mass_mg=[11, 13], spring_mN_m=[5, 7])
        doc["samples"][0][2] = -17
        doc["absolute_bounds"]["receiver_nm"] = 3
        box = contact["receiver"](doc, initial_velocity=-31, initial_error=2)
        for result in (box, json.loads(json.dumps(box), parse_float=Fraction)):
            low, high = map(Fraction, result["equivalent_amplitude_nm"])
            lo, hi = result["energy_pJ"]
            for x, v, m, k in product((14, 20), (29, 33), (11, 13), (5, 7)):
                twice = k*x*x+1000*m*v*v
                self.assertLessEqual(low**2*k, twice)
                self.assertGreaterEqual(high**2*k, twice)
                self.assertLessEqual(lo, Fraction(twice, 2*10**9))
                self.assertGreaterEqual(hi, Fraction(twice, 2*10**9))

    def test_spring_energy_and_common_translation_of_two_positions(self):
        doc = trace()
        original = analyze(doc)
        for row in doc["samples"]:
            row[1] -= 10000
            row[2] -= 10000
        result = analyze(doc)
        self.assertEqual(result["compression"], original["compression"])
        self.assertEqual(result["receiver"]["energy_pJ"], [40000, 40000])
        self.assertEqual(result["receiver"]["equivalent_amplitude_nm"], [10000, 10000])

    def refusal(self, doc, key):
        with self.assertRaises(contact["Refused"]) as caught:
            analyze(doc)
        res = caught.exception.result
        self.assertEqual(res["code"], contact["cycle"][key])
        self.assertTrue(res["next"])
        self.assertEqual((res["admitted"], res["grants"]), (False, []))

    def test_scope_clock_uncertainty_and_identity(self):
        doc = trace()
        for change in (dict(source="external"), dict(range_source=""), dict(uncertainty_source="")):
            self.refusal(doc | change, "UNCERTAIN")
        for change in (dict(columns=doc["columns"][::-1]), dict(positive_gap="closed"), dict(claim="verified"),
                       dict(source="generated"), dict(samples=doc["samples"][::-1])):
            self.refusal(doc | change, "CONVENTION")
        for change in (dict(cutoff_us=11), dict(shutdown_us=70), dict(zero_rail_us=80), dict(speed_mm_s=1)):
            self.refusal(doc | change, "EXTRACT")
        for change in (dict(receiver_mass_mg=[0, 0]), dict(end_velocity_um_s=False), dict(range_nm=[5, 4])):
            self.refusal(doc | change, "BOX")
        doc["samples"][5][-1] = 1
        self.refusal(doc, "EXTRACT")

    def test_cli_stdin_duplicate_and_malformed(self):
        def call(raw):
            return subprocess.run([sys.executable, "-IB", "-Werror", str(tool), "-"], input=raw,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30, check=False)
        raw = json.dumps(trace()).encode()
        passed = call(raw)
        self.assertEqual((passed.returncode, passed.stderr), (0, b""))
        self.assertEqual(json.loads(passed.stdout)["input_sha256"], hashlib.sha256(raw).hexdigest())
        for invalid in (b'{"source":"external",'+raw[1:], b"[", b"\xff", b" "*4194305):
            failed = call(invalid)
            self.assertEqual((failed.returncode, failed.stdout), (2, b""))
            self.assertEqual(json.loads(failed.stderr)["status"], "Refused")


def fixture(offset=0):
    d = trace()
    d["state"] = "aged" if offset else "fresh"
    d["mount_nm"] = 100
    d["absolute_bounds"].update(mount_nm=40, gap_nm=60)
    for i, row in enumerate(d["samples"]):
        row[3] = [30, 15, 15, 30, 45][i] if i < 5 else 50+offset
        row[1] = 100-row[3]
    return d


def compared(a, b):
    return contact["compare"](json.dumps(a).encode(), json.dumps(b).encode())


class ReleasePair(unittest.TestCase):
    def test_treat_one_mount_as_one_unknown(self):
        a, b = fixture(), fixture(15)
        ans = compared(a, b)
        self.assertEqual((ans["status"], ans["admitted"], ans["grants"]), ("Estimated", False, []))
        self.assertEqual(ans["reference"], analyze(a))
        self.assertEqual(ans["challenge"], analyze(b))
        self.assertEqual(ans["common_mount_nm"], [60, 140])
        self.assertFalse(ans["identical_records"])
        idle = ans["challenge_minus_reference"]["idle"]
        self.assertEqual(idle["reference_minimum_nm"], [0, 90])
        self.assertEqual(idle["challenge_minimum_nm"], [15, 105])
        # Independent origins would give [-75,105] nm. M cancels here.
        self.assertEqual(idle["minimum_change_nm"], [5, 25])
        self.assertEqual(idle["result"], "larger")
        swapped = compared(b, a)["challenge_minus_reference"]["idle"]
        self.assertEqual(swapped["minimum_change_nm"], [-25, -5])
        self.assertEqual(swapped["result"], "smaller")
        same = compared(a, a)
        self.assertTrue(same["identical_records"])
        # Even identical samples need not have identical paths between them.
        self.assertEqual(same["challenge_minus_reference"]["idle"]["minimum_change_nm"], [-10, 10])

    def test_interior_turn_and_zero_width_common_calibration(self):
        a, b = fixture(), fixture(8)
        # The highest possible gap in a rises with M until the independent
        # reading limits it. The minimum difference is at that turn.
        a["absolute_bounds"].update(pad_nm=8, gap_nm=15)
        result = compared(a, b)["challenge_minus_reference"]["idle"]
        self.assertEqual(result["lower"]["mount_nm"], 107)
        self.assertEqual(result["lower"]["change_nm"], -10)
        self.assertEqual(result["result"], "unresolved")
        a, b = fixture(), fixture(15)
        a["absolute_bounds"]["mount_nm"] = b["absolute_bounds"]["mount_nm"] = 5
        b["mount_nm"] = 110
        self.assertEqual(compared(a, b)["common_mount_nm"], [105, 105])
        b["mount_nm"] += 1
        self.assertTrue(analyze(a) and analyze(b))
        with self.assertRaisesRegex(contact["Refused"], "no common mounting"):
            compared(a, b)

    def test_different_grids_against_all_original_cones(self):
        a, b = trace(), trace()
        for d, timing, rows in (
            (a, 0, [(0, 2, 3), (2, 1, 1), (3, 2, 3), (5, 3, 4), (9, 5, 5)]),
            (b, 1, [(0, 1, 1), (2, 3, 2), (3, 4, 5), (5, 4, 5), (6, 6, 5), (9, 6, 6)]),
        ):
            d.update(cutoff_us=2, shutdown_us=3, zero_rail_us=5, speed_mm_s=1)
            d["absolute_bounds"].update(gap_nm=3, pad_nm=1, mount_nm=2, time_us=timing)
            d["samples"] = [[t, 12-position, 0, gap, 0, 0, 0] for t, position, gap in rows]

        # Enumerate half-nm offsets. At speed 1 and these observations every
        # pair of opposite raw cones crosses on the quarter-microsecond grid.
        # Intersect the cones directly without tightening or finding turns.
        def limits(d, offset, start):
            dt = d["absolute_bounds"]["time_us"]
            cones = [(t, max(g-3, offset-pad-1)-dt, min(g+3, offset-pad+1)+dt)
                     for t, pad, _, g, *_ in d["samples"]]
            times = [j/4 for j in range(4*start, 37)]
            low = min(max(y-abs(x-t) for t, y, _ in cones) for x in times)
            high = min(min(y+abs(x-t) for t, _, y in cones) for x in times)
            return low, high

        ans = compared(a, b)
        self.assertEqual(ans["common_mount_nm"], [10, 14])
        for name, start in (("after_command", 2), ("after_request", 3), ("idle", 5)):
            outcomes = [(limits(a, m/2, start), limits(b, m/2, start)) for m in range(20, 29)]
            expected = [min(y[0]-x[1] for x, y in outcomes), max(y[1]-x[0] for x, y in outcomes)]
            self.assertEqual(ans["challenge_minus_reference"][name]["minimum_change_nm"], expected)

    def test_motion_and_charge_use_separate_errors_and_common_receiver(self):
        a, b = trace(), trace()
        for d in (a, b):
            d["receiver_mass_mg"] = [800, 1200]
            d["spring_mN_m"] = [700000, 950000]
            d["end_velocity_um_s"] = 300
            d["samples"][-1][1] += 700
            d["samples"][-1][2] += 700
        b["samples"][-1][5] -= 4
        b["absolute_bounds"]["terminal_nC"] = 2
        b["samples"][0][-1] += 1
        ans = compared(a, b)
        change = ans["challenge_minus_reference"]
        self.assertEqual(change["end_receiver_energy_pJ"], ["0", "0"])
        self.assertEqual(change["end_terminal_nC"], [-6, -2])
        self.assertEqual(ans["first_rail_disagreement_us"], 0)
        b["end_velocity_um_s"] = 100
        change = compared(a, b)["challenge_minus_reference"]
        self.assertEqual(change["end_receiver_energy_pJ"], ["-48", "-32"])

    def test_unmatched_trials_do_not_share_calibration(self):
        for k, value in (("source", "external"), ("protocol", "different"), ("mounting", "new"),
                         ("specimen", "other"), ("force_floor_uN", 12), ("energy_limit_pJ", 4),
                         ("force_kind", "compressive_only"), ("zero_rail_us", 60), ("cutoff_us", 10),
                         ("receiver_mass_mg", [200, 350]), ("spring_mN_m", [40, 250])):
            with self.subTest(k=k), self.assertRaises(contact["Refused"]):
                compared(trace(), dict(trace(), **{k: value}))
        b = trace()
        b["samples"][-1][0] += 1
        with self.assertRaisesRegex(contact["Refused"], "unequal idle"):
            compared(trace(), b)

    def test_exact_pair_command_line_and_invalid_pair(self):
        tool = str(D/"contact_trace.py")
        def run(args, raw=b""):
            return subprocess.run([sys.executable, "-IB", "-Werror", tool, *args], input=raw,
                                  capture_output=True, timeout=30, check=False)
        a = run(["--example", "fresh", "--show-input"]).stdout
        b = run(["--example", "aged", "--show-input"]).stdout
        result = run(["--example", "fresh", "--against", "-"], b)
        self.assertEqual(result.returncode, 0, result.stderr)
        answer = json.loads(result.stdout)
        self.assertEqual(answer, contact["compare"](a, b))
        self.assertEqual(answer["challenge_minus_reference"]["idle"]["minimum_change_nm"], [5, 25])
        self.assertEqual(answer["reference"]["compression"]["witnesses_us"], [50])
        for args in (["-", "--against", "-"], ["--example", "fresh", "--against", "-", "--against", "-"],
                     ["--example", "neutral", "--show-input", "--against", "-"],
                     ["--example", "fresh", "--against", "-"]):
            refused = run(args, b"{}")
            self.assertEqual((refused.returncode, refused.stdout), (2, b""))
            self.assertEqual(json.loads(refused.stderr)["status"], "Refused")


power = runpy.run_path(str(D/"power_trace.py"))


class Power(unittest.TestCase):
    def setUp(self):
        self.doc = power["example"]("matched")

    def result(self):
        return power["analyze"](json.dumps(self.doc).encode())

    def refusal(self, code):
        with self.assertRaises(power["Refused"]) as exc:
            self.result()
        error = exc.exception.result
        self.assertEqual(error["code"], power["cycle"][code])
        self.assertTrue(error["next"])
        self.assertEqual((error["admitted"], error["grants"]), (False, []))

    def test_analytic_metered_and_repriced_energy_are_distinct(self):
        r = self.result()
        self.assertEqual((r["status"], r["source"], r["grants"], r["admitted"]), ("Estimated", "synthetic", [], False))
        for name, cost, returned in [("polar", 30, 10), ("ordinary", 50, 50)]:
            for key, value in [("source_net_pJ", cost), ("driver_heat_pJ", returned), ("film_gross_pJ", cost),
                               ("film_returned_pJ", returned), ("pad_heat_pJ", cost-returned),
                               ("common_film_net_pJ", cost-returned), ("receiver_work_pJ", 0)]:
                self.assertEqual(r[name][key], [str(value*10**6)]*2)
            self.assertEqual(r[name]["unassigned_transfer_nC"], ["0", "0"])
            self.assertEqual(r[name]["compression_us"], ["20000"]*2)
        self.assertEqual(r["comparison"]["modeled"]["possible_equal_cost_fraction"], ["1/2"]*2)
        before = r["comparison"]["metered_ordinary_minus_polar_pJ"]
        self.assertEqual(before, ["20000000"]*2)
        self.doc["polar"]["overhead_pJ"] = [10000000]*2
        changed = self.result()["comparison"]
        self.assertEqual(changed["modeled"]["possible_equal_cost_fraction"], ["1/4"]*2)
        self.assertEqual(changed["metered_ordinary_minus_polar_pJ"], before)

    def test_two_interior_sign_changes_with_exact_arithmetic(self):
        # (t-1/4)(t-3/4)*16 over 3 µs. A crossing inside a single
        # integration segment matters even when both end powers are positive.
        result = power["port"]([(0, -1, -3), (3, 3, 1)], 0, 0, 0)
        self.assertEqual(result["gross"], [Fraction(2, 1000)]*2)
        self.assertEqual(result["returned"], [Fraction(1, 1000)]*2)
        self.assertEqual(result["net"], [Fraction(1, 1000)]*2)
        self.assertEqual(result["charge_nC"], Fraction(-3, 1000))

    def test_all_port_error_corners_inside_enclosures(self):
        measured = power["port"]([(0, 27, -3), (9, -12, 8)], 2, 1, 0)
        for a, b, c, d in product([-1, 1], repeat=4):
            trial = power["port"]([(0, 27+2*a, -3+b), (9, -12+2*c, 8+d)], 0, 0, 0)
            for name in ("gross", "returned", "net"):
                lo, hi = measured[name]
                self.assertLessEqual(lo, trial[name][0])
                self.assertGreaterEqual(hi, trial[name][1])

    def test_shared_film_input_prevents_two_individually_plausible_answers(self):
        run = self.doc["polar"]
        run["absolute_bounds"]["film_pJ"] = 2
        run["pad_storage_pJ"] = [1, 1]
        # One ledger now needs 20000001 pJ and the other 19999999 pJ.
        run["driver_storage_pJ"] = [1, 1]
        self.refusal("EXTRACT")
        run["driver_storage_pJ"] = [-1, -1]
        result = self.result()
        self.assertEqual(result["polar"]["common_film_net_pJ"], ["20000001"]*2)
        self.assertFalse(result["comparison"]["matched"])
        self.doc["storage_tolerance_pJ"] = 1
        self.assertTrue(self.result()["comparison"]["matched"])

    def test_extra_heat_or_inverted_meter_cannot_create_energy(self):
        run = self.doc["polar"]
        run["samples"][4][5] += 1
        self.refusal("EXTRACT")
        run["samples"][4][5] -= 1
        for row in run["samples"]:
            row[3] *= -1
        self.refusal("EXTRACT")

    def test_force_during_motion_has_the_receiver_sign(self):
        a = [[0, 0, 0, 0, 30], [1, 0, 1000, 0, -10], [2, 0, 0, 0, -30]]
        self.assertEqual(power["mechanical"](a, 0, 0, 0), [30, 30])
        self.assertEqual(power["mechanical"](list(reversed(a)), 0, 0, 0), [-30, -30])
        self.assertEqual(power["mechanical"](a, 2, 1, 3), [Fraction(24872, 1000), Fraction(35128, 1000)])

    def test_common_efficiency_interval_and_exposed_q59(self):
        cross = power["crossing"]
        source = json.loads((D/"match.json").read_text(), parse_float=Fraction)["Q59"]["rows"][2]
        a, b = (source["ordinary"][key]-source["polar"][key] for key in ("gross_W", "returned_W"))
        low, high = cross([a]*2, [b]*2)
        self.assertLess(Fraction(584, 1000), low)
        self.assertLess(high, Fraction(585, 1000))
        self.assertEqual(low, high)
        self.assertAlmostEqual(low, source["crossover"], delta=Fraction(1, 10**10))
        self.assertIsNone(cross([1, 1], [0, 0]))
        self.assertEqual(cross([0, 0], [0, 0]), [0, 1])
        self.assertEqual(cross([-2, -1], [-5, -4]), [Fraction(1, 5), Fraction(1, 2)])
        self.assertEqual(cross([1, 2], [-1, 1]), [1, 1])
        self.assertEqual(cross([-1, 0], [1, 1]), [0, 0])

    def test_unequal_recovery_changes_the_choice_without_changing_the_meter(self):
        base = self.result()["comparison"]
        self.assertNotIn("drivers", base)
        self.doc["recovery_ppm"] = dict(polar=[950000]*2, ordinary=[400000]*2)
        c = self.result()["comparison"]
        self.assertEqual(c["modeled"], base["modeled"])
        self.assertEqual(c["metered_ordinary_minus_polar_pJ"], ["20000000"]*2)
        d = c["drivers"]
        self.assertEqual(d["polar_pJ"], ["20500000"]*2)
        self.assertEqual(d["ordinary_pJ"], ["30000000"]*2)
        self.assertEqual(d["ordinary_minus_polar_pJ"], ["9500000"]*2)
        self.assertEqual(d["possible_equal_ordinary_fraction"], ["59/100"]*2)
        self.assertEqual(d["lower_modeled_cost"], "polar")
        self.doc["recovery_ppm"]["ordinary"] = [950000]*2
        result = self.result()["comparison"]
        self.assertEqual(result["drivers"]["lower_modeled_cost"], "ordinary")
        self.assertEqual(result["drivers"]["ordinary_minus_polar_pJ"], ["-18000000"]*2)
        self.assertEqual(result["metered_ordinary_minus_polar_pJ"], ["20000000"]*2)

    def test_driver_uncertainty_endpoints_tie_and_mismatch(self):
        self.doc["recovery_ppm"] = dict(polar=[940000, 960000], ordinary=[580000, 600000])
        d = self.result()["comparison"]["drivers"]
        self.assertEqual(d["possible_equal_ordinary_fraction"], ["147/250", "74/125"])
        self.assertEqual(d["ordinary_minus_polar_pJ"], ["-600000", "600000"])
        self.assertEqual(d["lower_modeled_cost"], "unresolved")
        for endpoints, verdict in (([590000, 590000], "tie"), ([590000, 590001], "unresolved"),
                                   ([590001]*2, "ordinary"), ([589999]*2, "polar")):
            self.doc["recovery_ppm"] = dict(polar=[950000]*2, ordinary=endpoints)
            self.assertEqual(self.result()["comparison"]["drivers"]["lower_modeled_cost"], verdict)
        self.doc = dict(power["example"]("mismatch"), recovery_ppm=self.doc["recovery_ppm"])
        c = self.result()["comparison"]
        self.assertIsNone(c["drivers"])
        self.assertFalse(c["matched"])
        self.assertIn("peak_travel_nm mismatch", c["reasons"])

    def test_driver_charge_and_heat_must_describe_the_same_net(self):
        self.doc["recovery_ppm"] = dict(polar=[1000000]*2, ordinary=[1000000]*2)
        # Gross and returned readings each have ±1 µJ integration error.
        # The independent work, heat, storage and supply readings fix G-R.
        for name in ("polar", "ordinary"):
            self.doc[name]["absolute_bounds"]["film_pJ"] = 1000000
        answer = self.result()
        self.assertEqual(answer["polar"]["film_gross_pJ"], ["29000000", "31000000"])
        self.assertEqual(answer["polar"]["film_returned_pJ"], ["9000000", "11000000"])
        d = answer["comparison"]["drivers"]
        self.assertEqual(d["polar_pJ"], ["20000000"]*2)
        self.assertEqual(d["ordinary_pJ"], ["0"]*2)
        self.assertEqual(d["ordinary_minus_polar_pJ"], ["-20000000"]*2)
        common = answer["comparison"]["modeled"]
        self.assertEqual(common["ordinary_minus_polar_at_full_pJ"], ["-20000000"]*2)
        self.assertEqual(common["possible_equal_cost_fraction"], ["9/19", "11/21"])
        without_bands = {k: v for k, v in self.doc.items() if k != "recovery_ppm"}
        self.assertEqual(power["analyze"](json.dumps(without_bands).encode())["comparison"]["modeled"], common)

    def test_setting_both_drivers_equal_recovers_the_common_range(self):
        for name, budget, eta in [("polar", 1200000, 880000), ("ordinary", 2300000, 970000)]:
            arm = self.doc[name]
            arm["absolute_bounds"]["film_pJ"] = budget
            arm["forward_ppm"] = [eta, 1000000]
            arm["overhead_pJ"] = [0, budget//2]
        baseline = self.result()["comparison"]["modeled"]
        left, right = map(Fraction, baseline["possible_equal_cost_fraction"])
        self.assertTrue(0 < left < right < 1)
        zero = list(map(Fraction, baseline["ordinary_minus_polar_at_zero_pJ"]))
        full = list(map(Fraction, baseline["ordinary_minus_polar_at_full_pJ"]))
        for ppm in range(0, 1000001, 50000):
            self.doc["recovery_ppm"] = {k: [ppm, ppm] for k in power["ARMS"]}
            answers = self.result()["comparison"]
            self.assertEqual(answers["modeled"], baseline)
            c = Fraction(ppm, 1000000)
            gap = [x*(1-c)+y*c for x, y in zip(zero, full, strict=True)]
            self.assertEqual(list(map(Fraction, answers["drivers"]["ordinary_minus_polar_pJ"])), gap)
            self.assertEqual(gap[0] <= 0 <= gap[1], left <= c <= right)

    def test_joint_cost_agrees_with_feasible_vertices(self):
        # Explicitly intersect the six boundary lines of the (G,R) polygon.
        for gross, returned, net in product(((0, 4), (5, 6), (6, 6)), ((0, 0), (0, 6), (2, 4)),
                                            ((-1, 3), (3, 6), (-4, 6), (0, 0))):
            points = set(product(gross, returned))
            points.update((g, g-n) for g, n in product(gross, net))
            points.update((r+n, r) for r, n in product(returned, net))
            points = [(g, r) for g, r in points if gross[0] <= g <= gross[1] and returned[0] <= r <= returned[1]
                      and net[0] <= g-r <= net[1]]
            arm = dict(film_gross_pJ=gross, film_returned_pJ=returned, common_film_net_pJ=net,
                       forward_ppm=(500000, 900000), overhead_pJ=(1, 4))
            if not points:
                with self.assertRaises(power["Refused"]):
                    power["driver_lines"](arm)
                continue
            lines = power["driver_lines"](arm)
            for k in range(11):
                c = Fraction(k, 10)
                costs = [Fraction(g*1000000, eta)-c*r+idle for (g, r), eta, idle in
                         product(points, arm["forward_ppm"], arm["overhead_pJ"])]
                self.assertEqual([base-c*ret for base, ret in lines], [min(costs), max(costs)])

    def test_no_return_has_either_no_tie_or_every_tie(self):
        arms = {k: dict(film_gross_pJ=["7"]*2, film_returned_pJ=["0"]*2, common_film_net_pJ=["7"]*2,
                        forward_ppm=[1000000]*2, overhead_pJ=[0]*2) for k in power["ARMS"]}
        recovery = dict(polar=[0, 730000], ordinary=[230000, 1000000])
        test = power["independent"](arms, recovery)
        self.assertEqual(test["possible_equal_ordinary_fraction"], ["0", "1"])
        self.assertEqual(test["lower_modeled_cost"], "tie")
        arms["ordinary"]["overhead_pJ"] = [1, 2]
        test = power["independent"](arms, recovery)
        self.assertIsNone(test["possible_equal_ordinary_fraction"])
        self.assertEqual(test["lower_modeled_cost"], "polar")

    def test_tie_must_use_the_same_amount_for_gross_and_returned(self):
        # At G-R=1, ordinary cost is 1+(1-c)R, 1<=R<=3. The other
        # driver costs 1.5. Solving for c gives 1/2..5/6, not 1/6..1.
        common = dict(forward_ppm=[1000000]*2, overhead_pJ=[0]*2)
        arms = dict(polar=dict(**common, film_gross_pJ=["3/2"]*2, film_returned_pJ=["0"]*2,
                               common_film_net_pJ=["3/2"]*2),
                    ordinary=dict(**common, film_gross_pJ=["2","4"], film_returned_pJ=["1","3"],
                                  common_film_net_pJ=["1"]*2))
        result = power["independent"](arms, dict(polar=[0, 1000000], ordinary=[470000, 480000]))
        self.assertEqual(result["possible_equal_ordinary_fraction"], ["1/2", "5/6"])
        self.assertEqual(result["ordinary_minus_polar_pJ"], ["1/50", "109/100"])
        self.assertEqual(result["lower_modeled_cost"], "polar")

    def test_separate_drivers_example_is_a_complete_input(self):
        cmd = [sys.executable, "-IB", "-Werror", D/"power_trace.py"]
        raw = subprocess.check_output([*cmd, "--example", "drivers", "--show-input"], timeout=30)
        self.assertEqual(power["example"]("drivers"), json.loads(raw))
        result = subprocess.check_output([*cmd, "-"], input=raw, timeout=30)
        self.assertEqual(json.loads(result), power["analyze"](raw))
        self.assertEqual(json.loads(result)["comparison"]["drivers"]["possible_equal_ordinary_fraction"],
                         ["59/100"]*2)

    def test_recovery_needs_two_complete_ordered_ppm_bands(self):
        for wrong in (None, [], {}, {"polar": [0, 1000000]}, {"polar": [1, 2], "ordinary": [1, 2], "unused": 1}):
            self.doc["recovery_ppm"] = wrong
            self.refusal("BOX")
        for wrong in ([False, True], [0, 1000001], [-1, 0], [1], [90, 89], [0, .2]):
            self.doc["recovery_ppm"] = dict(polar=[1, 2], ordinary=wrong)
            self.refusal("BOX")

    def test_forward_conversion_and_idle_overhead_can_reverse_the_choice(self):
        self.doc["polar"]["forward_ppm"] = [500000, 750000]
        c = self.result()["comparison"]["modeled"]
        self.assertEqual(c["possible_equal_cost_fraction"], ["0", "1/4"])
        self.doc["polar"]["overhead_pJ"] = [20000000]*2
        self.assertIsNone(self.result()["comparison"]["modeled"]["possible_equal_cost_fraction"])

    def test_equal_duration_at_the_wrong_time_withholds_both_prices(self):
        baseline = self.result()
        self.doc = power["example"]("shifted")
        result = self.result()
        for role in power["ARMS"]:
            self.assertEqual(result[role], baseline[role])
        c = result["comparison"]
        self.assertEqual(c["absolute_mismatch"], {"peak_travel_nm": ["0"]*2, "compression_us": ["0"]*2})
        self.assertEqual(c["metered_ordinary_minus_polar_pJ"], ["20000000"]*2)
        self.assertFalse(c["matched"])
        self.assertIsNone(c["modeled"])
        self.assertIsNone(c["drivers"])
        self.assertEqual(c["reasons"], ["contact timing mismatch"])
        self.assertEqual(c["contact_timing"], {
            "tolerance_us": 100, "result": "mismatch",
            "both_compressing_us": ["10000"]*2, "only_one_compressing_us": ["20000"]*2,
            "first_forced_only": {"arm": "polar", "interval_us": ["10000", "20000"]},
        })
        self.doc["timing_tolerance_us"] = 19999
        self.assertFalse(self.result()["comparison"]["matched"])
        self.doc["timing_tolerance_us"] = 20000
        relaxed = self.result()["comparison"]
        self.assertTrue(relaxed["matched"])
        self.assertEqual(relaxed["modeled"], baseline["comparison"]["modeled"])
        self.assertIsNotNone(relaxed["drivers"])

    def test_timing_is_separate_from_duration_and_clock_grid(self):
        arm = self.doc["ordinary"]
        original = self.result()["comparison"]
        # Put an extra point halfway along one segment of just one arm.
        for rows in (arm["samples"], arm["contact"]["samples"]):
            rows.insert(2, [(a+b)//2 for a, b in zip(rows[1], rows[2], strict=True)])
        self.assertEqual(self.result()["comparison"], original)
        self.doc = power["example"]("matched")
        self.doc["ordinary"]["contact"]["speed_mm_s"] = 11
        self.doc["duration_tolerance_us"] = 2000
        c = self.result()["comparison"]
        self.assertEqual(c["absolute_mismatch"]["compression_us"], ["0", "20000/11"])
        self.assertEqual(c["contact_timing"]["only_one_compressing_us"], ["0", "40000/11"])
        self.assertEqual(c["reasons"], ["contact timing unresolved"])
        self.assertIsNone(c["modeled"])
        self.doc["timing_tolerance_us"] = 4000
        self.assertTrue(self.result()["comparison"]["matched"])
        self.doc["duration_tolerance_us"] = 1800
        self.assertEqual(self.result()["comparison"]["reasons"], ["compression_us unresolved"])

    def test_contact_timing_matches_every_instantaneous_combination(self):
        # Each cell can be open, uncertain or compressed. Enumerate its
        # actual states instead of repeating the interval sweep.
        times = [Fraction(0), Fraction(1, 3), Fraction(7, 4), Fraction(11, 2)]
        cells = [b-a for a, b in zip(times, times[1:])]

        def schedules(states):
            def spans(threshold):
                return [[str(times[j]), str(times[j+1])] for j, state in enumerate(states) if state >= threshold]
            return dict(forced_us=spans(2), possible_us=spans(1))

        choices = [(False,), (False, True), (True,)]
        for states in product(range(3), repeat=6):
            result = power["contact_timing"]({"polar": schedules(states[:3]), "ordinary": schedules(states[3:])}, 1)
            totals = []
            for actual in product(*(choices[state] for state in states)):
                totals.append(tuple(sum(dt for j, dt in enumerate(cells) if actual[j]+actual[j+3] == count)
                                    for count in (1, 2)))
            for i, key in enumerate(("only_one_compressing_us", "both_compressing_us")):
                values = [row[i] for row in totals]
                self.assertEqual(result[key], [str(min(values)), str(max(values))], states)
            self.assertEqual(result["first_forced_only"] is None, min(pair[0] for pair in totals) == 0)

    def test_timing_limit_and_command_line(self):
        for wrong in (None, False, -1, 0.1, "100", 10**9+1):
            self.doc["timing_tolerance_us"] = wrong
            self.refusal("BOX")
        cmd = [sys.executable, "-IB", "-Werror", D/"power_trace.py"]
        record = subprocess.run([*cmd, "--example", "shifted", "--show-input"], check=True, timeout=30,
                                capture_output=True).stdout
        result = subprocess.run([*cmd, "-"], input=record, capture_output=True, timeout=30, check=True)
        self.assertEqual(json.loads(result.stdout), power["analyze"](record))
        self.assertEqual(json.loads(result.stdout)["comparison"]["contact_timing"]["result"], "mismatch")

    def test_stroke_duration_and_return_eligibility(self):
        for name, change, reason in [
                ("ordinary", lambda r: r.update(start_velocity_um_s=10000), "initial state"),
                ("polar", lambda r: r["contact"].update(end_velocity_um_s=-10000), "receiver return"),
                ("ordinary", lambda r: r["contact"].update(speed_mm_s=11), "compression_us unresolved"),
                ("polar", lambda r: r["absolute_bounds"].update(peak_underread_nm=501), "peak_travel_nm unresolved")]:
            self.doc = power["example"]("matched")
            change(self.doc[name])
            comparison = self.result()["comparison"]
            self.assertFalse(comparison["matched"])
            self.assertIsNone(comparison["modeled"])
            self.assertIn(reason, " ".join(comparison["reasons"]))
        self.doc = power["example"]("mismatch")
        self.assertEqual(self.result()["comparison"]["reasons"], ["peak_travel_nm mismatch"])

    def test_padding_a_film_id_does_not_make_a_second_specimen(self):
        self.doc = power["example"]("drivers")
        first = self.doc["polar"]["contact"]["specimen"]
        other = self.doc["ordinary"]["contact"]
        for name in (first+" ", "\t"+first, "\u00a0"+first+"\n"):
            with self.subTest(name=name):
                other["specimen"] = name
                self.refusal("CONVENTION")
        other["specimen"] = first+" B"
        self.assertIsNotNone(self.result()["comparison"]["drivers"])

    def test_identity_missing_error_and_force_type(self):
        other = self.doc["ordinary"]
        for k, value in (("mounting", "a different arm"), ("protocol", "faster"), ("specimen", "polar control")):
            old = other["contact"][k]
            other["contact"][k] = value
            self.refusal("CONVENTION")
            other["contact"][k] = old
        other["samples"][2][0] += 1
        self.refusal("CONVENTION")
        other["samples"][2][0] -= 1
        other["contact"]["force_kind"] = "compressive_only"
        self.refusal("EXTRACT")
        other["contact"]["force_kind"] = "signed_normal"
        other["forward_ppm"] = [0, 900000]
        self.refusal("BOX")
        del other["absolute_bounds"]["pad_heat_pJ"]
        self.refusal("UNCERTAIN")

    def test_raw_cli_and_invalid_claim(self):
        def call(payload):
            return subprocess.run([sys.executable, "-IB", "-Werror", str(D/"power_trace.py"), "-"],
                                  input=payload, capture_output=True, timeout=30, check=False)
        payload = json.dumps(self.doc).encode()
        tested = call(payload)
        self.assertEqual(tested.returncode, 0, tested.stderr)
        self.assertEqual(self.result(), json.loads(tested.stdout))
        wrong = call(b'{"grants":["product"],'+payload[1:])
        self.assertEqual(wrong.returncode, 2)
        self.assertEqual(json.loads(wrong.stderr)["status"], "Refused")


class RestSeries(unittest.TestCase):
    def setUp(self):
        self.doc = power["example"]("rests")

    def result(self):
        return power["analyze"](json.dumps(self.doc).encode())

    def test_padded_copy_of_one_film_cannot_rank_the_three_rests(self):
        for rest in power["RESTS"]:
            pair = self.doc[rest]
            pair["ordinary"]["contact"]["specimen"] = " "+pair["polar"]["contact"]["specimen"]+" "
        with self.assertRaises(power["Refused"]) as exc:
            self.result()
        self.assertEqual(exc.exception.result["code"], power["cycle"]["CONVENTION"])

    def test_the_same_film_ports_reverse_at_the_supply(self):
        raw = json.dumps(self.doc).encode()
        r = power["analyze"](raw)
        self.assertEqual((r["status"], r["admitted"], r["grants"], r["source"]), ("Estimated", False, [], "synthetic"))
        self.assertEqual(r["input_sha256"], hashlib.sha256(raw).hexdigest())
        self.assertEqual(r["common_mount_nm"], [100000]*2)
        self.assertEqual(r["reasons"], [])
        self.assertEqual(r["cross_condition_mismatches"], [])
        self.assertTrue(r["ranking"]["reversal_resolved"])
        self.assertEqual(r["ranking"]["lower_net_source"], dict(open="ordinary", short="polar", biased="equal"))
        self.assertEqual(r["ranking"]["change_in_ordinary_minus_polar_pJ"]["short_minus_open"], ["40000000"]*2)
        for rest, delta in (("open", -20), ("short", 20), ("biased", 0)):
            standalone = power["analyze"](json.dumps(self.doc[rest]).encode())
            standalone.pop("input_sha256")
            self.assertEqual(r["runs"][rest], standalone)
            self.assertEqual(standalone["comparison"]["modeled"]["possible_equal_cost_fraction"], ["1/2"]*2)
            self.assertEqual(r["ordinary_minus_polar_pJ"][rest], [str(delta*10**6)]*2)
            for name, gross, returned in (("polar", 30, 10), ("ordinary", 50, 50)):
                arm = standalone[name]
                self.assertEqual(arm["film_gross_pJ"], [str(gross*10**6)]*2)
                self.assertEqual(arm["film_returned_pJ"], [str(returned*10**6)]*2)
                self.assertEqual(arm["source_net_pJ"], r["balanced_source_pJ"][rest][name])
                self.assertEqual(int(arm["source_returned_pJ"][0])+int(arm["driver_heat_pJ"][0]), returned*10**6)

    def test_tighter_joint_cost_without_replacing_the_meter_or_imputing_a_tie(self):
        m = self.doc["open"]["ordinary"]["absolute_bounds"]
        m["supply_pJ"] = 25000000
        r = self.result()
        self.assertEqual(r["runs"]["open"]["ordinary"]["source_net_pJ"], ["-15000000", "35000000"])
        self.assertEqual(r["balanced_source_pJ"]["open"]["ordinary"], ["10000000"]*2)
        self.assertTrue(r["ranking"]["reversal_resolved"])
        # Let both meter and ledger reach equality exactly. Strict ranking no longer follows.
        m["driver_heat_pJ"] = 20000000
        r = self.result()
        self.assertEqual(r["ordinary_minus_polar_pJ"]["open"], ["-40000000", "0"])
        self.assertEqual(r["ranking"]["lower_net_source"]["open"], "unresolved")
        self.assertFalse(r["ranking"]["reversal_resolved"])

    def test_nontransitive_travel_checks_all_six_records(self):
        # All three resting pairs match internally. Both also match open within 500 nm.
        for rest, shift in (("short", -400), ("biased", 400)):
            for role in power["ARMS"]:
                peak = self.doc[rest][role]["contact"]["samples"][2]
                peak[1] += shift
                peak[2] += shift
        r = self.result()
        self.assertTrue(all(a["comparison"]["matched"] for a in r["runs"].values()))
        self.assertIsNone(r["ranking"])
        self.assertEqual(len(r["cross_condition_mismatches"]), 4)
        for mismatch in r["cross_condition_mismatches"]:
            self.assertEqual(mismatch["absolute_mismatch"]["peak_travel_nm"], ["800"]*2)
            self.assertEqual(mismatch["reasons"], ["peak_travel_nm mismatch"])
        for rest in power["RESTS"]:
            self.doc[rest]["peak_tolerance_nm"] = 800
        self.assertTrue(self.result()["ranking"]["reversal_resolved"])

    def test_both_late_touches_match_one_another_but_not_the_other_conditions(self):
        for role in power["ARMS"]:
            motion = self.doc["biased"][role]["contact"]["samples"]
            for i in range(5, 0, -1):
                motion[i][1:5] = motion[i-1][1:5]
        r = self.result()
        self.assertIsNone(r["ranking"])
        self.assertTrue(r["runs"]["biased"]["comparison"]["matched"])
        self.assertEqual(len(r["cross_condition_mismatches"]), 8)
        for failure in r["cross_condition_mismatches"]:
            timing = failure["contact_timing"]
            self.assertEqual(timing["first_forced_only"]["arm"], failure["pair"][0])
            self.assertEqual(timing["only_one_compressing_us"], ["20000"]*2)

    def test_a_rest_label_cannot_hide_incompatible_current_voltage_or_drive(self):
        self.doc["short"]["polar"]["contact"]["samples"][7][6] = 1
        self.doc["biased"]["ordinary"]["contact"]["samples"][7][6] = 0
        self.doc["biased"]["polar"]["contact"]["samples"][7][6] = -1000
        self.doc["open"]["polar"]["contact"]["samples"][0][6] = 1
        self.doc["open"]["ordinary"]["samples"][7][1] = 1
        self.doc["open"]["ordinary"]["absolute_bounds"]["film_pJ"] = 10000
        r = self.result()
        self.assertIsNone(r["ranking"])
        self.assertEqual(len(r["runs"]), 3)
        self.assertTrue(all(report["comparison"]["modeled"] is None for report in r["runs"].values()))
        for reason in ("open film carries", "shorted film has", "bias not resolved", "bias changes", "drive voltages"):
            self.assertIn(reason, " ".join(r["reasons"]))
        for mode in power["RESTS"]:
            run = self.doc[mode]["ordinary"]
            run["contact"]["absolute_bounds"]["time_us"] = 5000
            self.assertIn("no sample", power["rest_readings"](run))

    def test_mixed_rest_preserves_metering_but_withholds_both_prices(self):
        doc = power["example"]("drivers")
        doc["ordinary"]["rest"] = "biased"
        r = power["analyze"](json.dumps(doc).encode())["comparison"]
        self.assertFalse(r["matched"])
        self.assertEqual(r["metered_ordinary_minus_polar_pJ"], ["20000000"]*2)
        self.assertEqual(r["reasons"], ["different electrical rest conditions"])
        self.assertIsNone(r["modeled"])
        self.assertIsNone(r["drivers"])

    def test_condition_order_common_fixtures_and_no_six_way_mount(self):
        pair = self.doc["short"]
        for target, key, value in [(pair["polar"], "rest", "open"), (pair, "storage_tolerance_pJ", 1),
                                   (pair, "timing_tolerance_us", 1), (pair["ordinary"]["contact"], "specimen", "other"),
                                   (pair["polar"]["contact"], "state", "aged"), (self.doc, "admitted", True)]:
            saved = target.copy()
            target[key] = value
            with self.assertRaises(power["Refused"]):
                self.result()
            target.clear()
            target.update(saved)
        # Every run has the same nominal mounting value. The simultaneous gap readings disallow it.
        for mode in power["RESTS"]:
            for role in power["ARMS"]:
                motion = self.doc[mode][role]["contact"]
                motion["absolute_bounds"]["mount_nm"] = 1
                for row in motion["samples"]:
                    row[1] += int(mode == "biased")
        with self.assertRaises(power["Refused"]) as exc:
            self.result()
        self.assertIn("no common mounting zero", str(exc.exception.result))

    def test_three_original_records_retain_their_individual_digests_and_refuse_duplicates(self):
        files = [json.dumps(self.doc[k]).encode()+b"\n" for k in power["RESTS"]]
        r = power["rest_files"](files)
        expected = self.result()
        expected.pop("input_sha256")
        for name, blob in zip(power["RESTS"], files, strict=True):
            self.assertEqual(r["input_sha256_by_rest"][name], hashlib.sha256(blob).hexdigest())
        r.pop("input_sha256_by_rest")
        self.assertEqual(r, expected)
        files[0] = b'{"schema":"quiet.power.v1",'+files[0][1:]
        with self.assertRaises(power["Refused"]):
            power["rest_files"](files)
        cmd = [sys.executable, "-IB", "-Werror", D/"power_trace.py", "--rests"]
        for args in (["one", "-", "-"], ["a", "b", "c", "--rests", "d", "e", "f"]):
            wrong = subprocess.run([*cmd, *args], input=b"", capture_output=True, timeout=30)
            self.assertEqual((wrong.returncode, wrong.stdout), (2, b""))
            self.assertIn("expected one set", str(json.loads(wrong.stderr)))

    def test_rest_input_and_broken_ledger_through_the_cli(self):
        cmd = [sys.executable, "-IB", "-Werror", D/"power_trace.py"]
        raw = subprocess.check_output([*cmd, "--example", "rests", "--show-input"], timeout=30)
        self.assertEqual(self.doc, json.loads(raw))
        result = subprocess.check_output([*cmd, "-"], input=raw, timeout=30)
        self.assertEqual(json.loads(result), power["analyze"](raw))
        self.doc["short"]["polar"]["samples"][7][5] += 1
        bad = subprocess.run([*cmd, "-"], input=json.dumps(self.doc).encode(), capture_output=True, timeout=30)
        self.assertEqual((bad.returncode, bad.stdout), (2, b""))
        self.assertEqual(json.loads(bad.stderr)["code"], power["cycle"]["EXTRACT"])


film = runpy.run_path(str(D/"film_sweep.py"))


class PhasorArithmetic(unittest.TestCase):
    def test_inverse_near_zero_contains_radial_limit(self):
        from decimal import Decimal, localcontext
        disc = film["Disc"]
        with localcontext() as ctx:
            ctx.prec = 100
            root = Decimal(2).sqrt()
            for z in (1+1j, -1+1j, -1-1j, 1-1j):
                radius = 1.414213562373095
                q = disc(1+0j, 0.) / disc(z, radius)
                self.assertEqual(q.z, 1/z)
                for read in (Decimal.from_float, lambda v: Decimal(str(v))):
                    far = 1/(root-read(radius)) - 1/root
                    self.assertGreaterEqual(read(q.r), far)
                self.assertLess(q.r, 2.05e16)

    def test_center_cancellation_preserves_uncertainty(self):
        disc = film["Disc"]
        tiny = 2**-55
        add = disc(1+1j, 1.) + disc(-1-1j, tiny)
        mul = disc(0j, 1.) * disc(1+0j, tiny)
        for result in (add, mul):
            self.assertEqual(result.z, 0j)
            for read in (Fraction, lambda v: Fraction(str(v))):
                self.assertGreaterEqual(read(result.r), 1 + read(tiny))

    def test_zero_boundary_and_ambiguous_reversal(self):
        disc = film["Disc"]
        for z, r in ((0j, 0.), (3+4j, 5.), (1+1j, 1.4142135623730951)):
            with self.assertRaises(film["Refused"]) as caught:
                disc(1+0j, 0.) / disc(z, r)
            self.assertEqual(caught.exception.result["code"], film["cycle"]["EXTRACT"])
        self.assertFalse(disc(3+4j, 1.).dominates(disc(4+0j, 0.)))
        self.assertTrue(disc(3+4j, .99).dominates(disc(4+0j, 0.)))

    def test_reversal_preserves_small_peak_margin_and_zero_channel(self):
        ulp = film["ulp"]
        errors = dict(zip(film["COLUMNS"], (1., 1.e-4, 1.e-4, 1.e-10, 1.e-4, .01), strict=True))
        waves = (2**-6, 0., 5.e-7, 0., 0.)
        pair = [[[sign*v*(1 if j == 0 else -1 if j == 4 else 0) for v in waves]+[298.15]
                 for j in range(8)] for sign in (1, -1)]
        odd, even = film["reversal"](pair, errors, 8)
        self.assertEqual(32*ulp(2**-6), 2**-53)
        self.assertEqual(1. + 2**-53, 1.)
        self.assertEqual(1.e-4 + 32*ulp(5.e-7), 1.e-4)
        for channel in (odd, even):
            for idx, err, peak in ((0, 1., 2**-6), (2, 1.e-4, 5.e-7)):
                self.assertGreater(channel[idx].r, err)
                for read in (Fraction, lambda v: Fraction(str(v))):
                    self.assertGreaterEqual(read(channel[idx].r), read(err) + Fraction(32*ulp(peak)))
            self.assertEqual(channel[4].r, 1.e-4)


class Film(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.records = {k: json.dumps(film["example"](k)).encode() for k in ("aligned", "reversed", "shunt")}
        cls.answers = {k: film["analyze"](raw) for k, raw in cls.records.items()}

    def setUp(self):
        self.doc = json.loads(self.records["reversed"])
        self.loops = self.doc["frequencies"][1]["loops"]

    def result(self):
        return film["analyze"](json.dumps(self.doc).encode())

    def refusal(self, key):
        with self.assertRaises(film["Refused"]) as caught:
            self.result()
        result = caught.exception.result
        self.assertEqual(result["code"], film["cycle"][key])
        self.assertTrue(result["next"])
        self.assertEqual((result["admitted"], result["grants"]), (False, []))

    def test_peak_phase_and_sign_convention(self):
        # exp(+iwt) gives a negative sine from a positive imaginary coefficient.
        self.assertAlmostEqual(film["harmonic"]([6., -1., 0., 7.]), 3+4j, places=13)
        self.assertEqual(film["harmonic"]([200.]*16), 0j)
        self.assertAlmostEqual(film["harmonic"]([0., 1., 0., -1.]), -1j, places=13)

    def test_loss_endpoints_cover_binary_and_printed_values(self):
        loss = film["loss"]
        coeff = self.answers["reversed"]["results"][0]["coefficients"]
        doc = dict(coeff, values=dict(G_Pa=[1, 3], clamped_F_m=[1, -3],
                                      direct_C_m2=[.1, -1], converse_Pa_m_V=[.1, -1]),
                   absolute_bounds={key: [0, 0] for key in loss["KEYS"]})
        result = loss["analyze"](json.dumps(doc).encode())
        for pair, exact in ((result["raw_residual"], Fraction(8, 9)),
                            (result["passive_residual"], Fraction(8, 9)),
                            (result["overlap_C_m2"][0], Fraction(1, 10))):
            for convert in (Fraction, lambda x: Fraction(str(x))):
                self.assertLessEqual(convert(pair[0]), exact)
                self.assertGreaterEqual(convert(pair[1]), exact)
        self.assertEqual(result["overlap_C_m2"][1], [-1., -1.])
        self.assertTrue(result["extra_loss_required"])
        self.assertFalse(result["admitted"])

        # A passive intersection still exists, but its unconstrained
        # residual has no finite lower float bound.
        doc["values"].update(G_Pa=[1, 2.e-200], clamped_F_m=[1, -2.e-200])
        doc["absolute_bounds"].update(direct_C_m2=[0, 1], converse_Pa_m_V=[0, 1])
        with self.assertRaises(loss["Refused"]) as caught:
            loss["analyze"](json.dumps(doc).encode())
        refused = caught.exception.result
        self.assertEqual(refused["code"], film["cycle"]["EXTRACT"])
        self.assertTrue(refused["next"])
        self.assertEqual((refused["admitted"], refused["grants"]), (False, []))

    def test_phase_and_storage_resolve_the_same_tiny_positive_corner(self):
        values = dict(G_Pa=[1, 3], clamped_F_m=[1, -3],
                      direct_C_m2=[1.e-12, -1], converse_Pa_m_V=[1.e-12, -1])
        coeff = dict(values=values, absolute_bounds={key: [0, 0] for key in values})
        row = dict(frequency_Hz=1, coefficients=coeff)
        omega = Fraction(str(film["tau"]))
        band = film["LossBand"]((3*omega,)*2, (omega/3,)*2)
        phase, storage = film["pole_tests"]([(row, band)], [])
        self.assertEqual(phase["corner_Hz"], storage["corner_Hz"])
        lo, hi = phase["corner_Hz"]
        self.assertTrue(0 < lo <= Fraction(1, 10**12) <= hi)

    def test_independent_loss_reader_and_published_coefficients(self):
        old = json.loads((D/"synthetic_film.json").read_bytes())
        row = self.answers["reversed"]["results"][1]
        coef = row["coefficients"]
        self.assertEqual(row["loss"], film["loss"]["solve"](coef))
        for name, ref in old["values"].items():
            for x, y, err in zip(coef["values"][name], ref, coef["absolute_bounds"][name], strict=True):
                self.assertAlmostEqual(x, y, delta=err)
        self.assertTrue(row["controls_consistent"])
        for name in ("free_m_V", "free_F_m", "isolated_Pa", "shunted_Pa"):
            self.assertTrue(row["tests"][name]["overlaps"])
            self.assertTrue(row["tests"][name]["boundary_includes_zero"])

    def test_frequency_discrimination_does_not_identify_the_structure(self):
        for ans in self.answers.values():
            self.assertEqual((ans["status"], ans["admitted"], ans["grants"]), ("Estimated", False, []))
            self.assertTrue(ans["controls_consistent"])
        aligned = self.answers["aligned"]["results"][1]["loss"]
        self.assertEqual(aligned["passive_residual"][0], 0.)
        for name in ("shunt", "reversed"):
            lo, hi = self.answers[name]["results"][1]["loss"]["passive_residual"]
            self.assertTrue(lo <= .36 <= hi and hi-lo < .02)
        mixed = self.answers["reversed"]["hypotheses"]
        lo, hi = mixed["constant_residual"]["common"]
        self.assertTrue(lo <= .36 <= hi)
        self.assertIsNone(mixed["constant_parallel_S_m"]["common"])
        shunt = self.answers["shunt"]["hypotheses"]
        self.assertIsNone(shunt["constant_residual"]["common"])
        self.assertTrue(shunt["constant_parallel_S_m"]["common"][0] > 0)

    def test_compare_10_hz_before_adding_a_different_challenge(self):
        # Keep the 10 Hz calibration unchanged when the challenge changes.
        for name in ("reversed", "shunt"):
            doc = json.loads(self.records[name])
            early = doc["frequencies"][1]
            base = self.answers[name]["results"][1]
            for j in (0, 2):
                other = dict(doc["frequencies"][j], role="challenge")
                ans = film["analyze"](json.dumps(dict(doc, frequencies=[early, other])).encode())
                self.assertEqual(ans["results"][0], base)
                self.assertEqual(ans["hypotheses"]["constant_residual"]["common"] is None, name == "shunt")

    def test_forecast_never_needs_a_challenge_current(self):
        # The forecast record contains no 100 Hz measurements at all.
        self.doc = film["example"]("forecast")
        target = self.doc["frequencies"][-1]
        self.assertEqual(target, {"frequency_Hz": 100, "role": "forecast"})
        before = self.result()
        self.assertIsNone(before["hypotheses"])
        self.assertEqual(len(before["results"]), 2)
        forecast = before["single_pole"]
        self.assertEqual(forecast["checks"], [])
        self.assertNotIn("combined", forecast)
        self.assertEqual(forecast["result"], "forecast")
        self.assertTrue(44 < forecast["corner_Hz"][0] < forecast["corner_Hz"][1] < 45)
        only, = forecast["predictions"]
        self.assertEqual(only["frequency_Hz"], 100)
        self.assertTrue(.38 < only["residual"][0] < only["residual"][1] < .382)
        self.assertLess(only["e_imag_C_m2"][1], 0)
        self.assertGreater(only["e_real_C_m2"][0], 0)
        mixed = film["example"]("mixed")
        self.doc["frequencies"][-1] = mixed["frequencies"][-1]
        after = self.result()["single_pole"]
        for key in ("predictions", "forecast_input_sha256", "corner_Hz"):
            self.assertEqual(after[key], forecast[key])
        self.doc["state"] += " changed"
        self.assertNotEqual(self.result()["single_pole"]["forecast_input_sha256"], after["forecast_input_sha256"])
        for r in [after, *(a["single_pole"] for a in self.answers.values())]:
            self.assertEqual(r["checks"], [{"frequency_Hz": 100, "disjoint": []}])
            self.assertEqual(r["combined"]["result"], "not_excluded")

    def test_challenge_sign_and_scale_changes_invisible_to_loss_fraction(self):
        base = self.answers["reversed"]["single_pole"]
        for switch in (True, False):
            self.setUp()
            row = self.doc["frequencies"][-1]
            for pair in row["loops"].values():
                for leg in pair:
                    for v in leg:
                        if switch:
                            v[0], v[2] = -v[0], -v[2]  # both directions, leaving power unchanged
                        else:
                            v[2], v[3] = 2*v[2], 2*v[3]
            if not switch:
                row["load_F_m"] = [2*x for x in row["load_F_m"]]
            ans = self.result()
            self.assertTrue(ans["controls_consistent"])
            self.assertIsNotNone(ans["hypotheses"]["mixed"]["common"])
            score = ans["single_pole"]
            for k in ("predictions", "forecast_input_sha256"):
                self.assertEqual(score[k], base[k])
            self.assertEqual(score["combined"]["result"], "excluded")
            expected = ["e_real_C_m2", "e_imag_C_m2"]
            if not switch:
                expected += ["G_imag_Pa", "coupled_loss_S_m", "total_loss_S_m"]
            self.assertEqual(score["checks"][0]["disjoint"], expected)

    def test_pole_projection_at_an_exact_point_and_on_both_frequency_sides(self):
        # Exact rational, signed, one-pole model. No trace generator or floating point fit.
        def sample(f, sign, corner, error):
            g = Fraction(f, corner**2+f*f)
            e = [sign*corner*g/f, -sign*g]
            vals = dict(G_Pa=[10, g], direct_C_m2=e, converse_Pa_m_V=e)
            errors = {k: [abs(v)*error for v in values] for k, values in vals.items()}
            # Normalized 2*pi factor in this independent algebraic control.
            x, y = f*g, 2*f*g+Fraction(1, 8)
            band = film["LossBand"]((y*(1-error), y*(1+error)), (x*(1-error), x*(1+error)))
            return dict(frequency_Hz=f, coefficients=dict(values=vals, absolute_bounds=errors)), band

        for sign, corner, err in product((1, -1), (1, 17, 1000), (0, Fraction(1, 100))):
            inputs = [sample(f, sign, corner, err) for f in (2, 6, 100)]
            result = film["one_pole"](inputs, [1, 3, 1000])
            self.assertEqual(result["result"], "forecast")
            for f, bounds in result["predictions"]:
                exact = film["observables"](*sample(f, sign, corner, 0))
                for k, (low, high) in bounds.items():
                    self.assertTrue(low <= exact[k][0] == exact[k][1] <= high, (k, sign, corner, err))
                    if not err:
                        self.assertEqual(low, high)
            self.assertEqual(result, film["one_pole"](inputs[::-1], [1, 3, 1000]))

    def test_storage_from_unmeasured_frequency_to_complete_sweep(self):
        before = film["analyze"](json.dumps(film["example"]("forecast")).encode())["single_pole"]
        mixed = film["analyze"](json.dumps(film["example"]("mixed")).encode())
        for key in ("predictions", "corner_Hz"):
            self.assertEqual(before["storage"][key], mixed["single_pole"]["storage"][key])
        self.assertEqual(before["storage"]["checks"], [])
        self.assertNotIn("combined", before["storage"])
        for ans in [mixed, *self.answers.values()]:
            fit = ans["single_pole"]["storage"]
            self.assertEqual(fit["combined"]["result"], "not_excluded")
            self.assertEqual(fit["checks"], [dict(frequency_Hz=100, disjoint=[])])
            _, ten, hundred = [r["coefficients"]["values"] for r in ans["results"]]
            g, e = ten["G_Pa"][0], ten["clamped_F_m"][0]
            pred, = fit["predictions"]
            lo, hi = pred["G_real_Pa"]
            self.assertTrue(g < lo <= hundred["G_Pa"][0] <= hi)
            lo, hi = pred["clamped_real_F_m"]
            self.assertTrue(lo <= hundred["clamped_F_m"][0] <= hi < e)

    def test_stiffer_challenge_passes_all_loss_and_signed_checks(self):
        self.doc = film["example"]("stiffer")
        changed = self.result()
        self.assertTrue(changed["controls_consistent"])
        fit = changed["single_pole"]
        self.assertEqual(fit["combined"]["result"], "not_excluded")
        self.assertEqual(fit["checks"][0]["disjoint"], [])
        self.assertEqual(fit["storage"]["checks"][0]["disjoint"], ["G_real_Pa"])
        self.assertEqual(fit["storage"]["combined"]["result"], "excluded")
        self.doc["frequencies"][-1] = dict(role="forecast", frequency_Hz=100)
        before = self.result()["single_pole"]
        self.assertEqual(fit["forecast_input_sha256"], before["forecast_input_sha256"])
        self.assertEqual(fit["storage"]["predictions"], before["storage"]["predictions"])

    def test_real_dielectric_change_at_one_or_every_frequency(self):
        records = [film["reduce_frequency"](self.doc, row) for row in self.doc["frequencies"]]
        for stage, idx in enumerate((2, 1, 0)):
            # A lossless parallel capacitor in the inferred coefficients.
            records[idx][0]["coefficients"]["values"]["clamped_F_m"][0] += 1.e-10
            fit = film["spectrum"](self.doc, records, [100])
            storage = fit["storage"]
            self.assertEqual(fit["combined"]["result"], "not_excluded")
            if stage == 0:
                self.assertEqual(storage["checks"][0]["disjoint"], ["clamped_real_F_m"])
                self.assertEqual(storage["combined"]["result"], "excluded")
            elif stage == 1:
                self.assertEqual(storage["result"], "excluded")
                self.assertEqual(storage["predictions"], [])
            else:
                self.assertEqual(storage["checks"][0]["disjoint"], [])
                self.assertEqual(storage["combined"]["result"], "not_excluded")

    def test_unresolved_challenge_cannot_undo_an_exclusion_in_comparisons(self):
        records = [film["reduce_frequency"](self.doc, row) for row in self.doc["frequencies"]]
        records[1][0]["coefficients"]["values"]["G_Pa"][0] += 1.e5
        c = records[2][0]["coefficients"]
        for key in ("direct_C_m2", "converse_Pa_m_V"):
            c["absolute_bounds"][key][0] = abs(c["values"][key][0])
        fit = film["spectrum"](self.doc, records, [100])
        self.assertEqual(fit["combined"]["result"], "unresolved")
        self.assertEqual(fit["storage"]["result"], "excluded")
        self.assertEqual(fit["storage"]["combined"]["result"], "excluded")

    def test_storage_intersects_rates_even_for_zero_width_and_a_single_point(self):
        def row(f, g, eps):
            values = dict(G_Pa=g, clamped_F_m=eps)
            c = dict(values=values, absolute_bounds={k: [0, 0] for k in values})
            return dict(frequency_Hz=f, coefficients=c), None

        # 7+2r=9+r forces r=2. The dielectric alone admits r=3 for -2 and r=2 for -1.5.
        first = row(1, [7, 2], [10, -1])
        for loss, expected in ((-2, "excluded"), (-1.5, "not_excluded")):
            records = [first, row(2, [9, 2], [9, loss])]
            fit = film["storage_forecast"](records, (Fraction(1), Fraction(16)), [])
            self.assertEqual(fit["result"], expected)
            self.assertEqual(fit, film["storage_forecast"](records[::-1], (Fraction(1), Fraction(16)), []))
        self.assertEqual(fit["corner_Hz"], [2., 2.])
        result = film["storage_forecast"](records, (Fraction(4)+Fraction(1, 10**18), Fraction(16)), [])
        self.assertEqual(result["result"], "excluded")

    def test_either_polarity_and_subnanohertz_corner(self):
        doc = film["example"]("forecast")
        baseline = film["analyze"](json.dumps(doc).encode())["single_pole"]["storage"]
        for row in doc["frequencies"][:-1]:
            for pair in row["loops"].values():
                for leg in pair:
                    for sample in leg:
                        sample[0], sample[2] = -sample[0], -sample[2]
        self.assertEqual(film["analyze"](json.dumps(doc).encode())["single_pole"]["storage"], baseline)
        tiny = Fraction(1, 10**16)
        record = film["reduce_frequency"](doc, doc["frequencies"][0])
        answer = film["storage_forecast"]([record], (tiny**2, tiny**2), [])
        self.assertTrue(0 < answer["corner_Hz"][0] <= tiny <= answer["corner_Hz"][1])

    def test_unresolved_comparison_and_failed_blanks_cannot_support_a_forecast(self):
        doc = film["example"]("forecast")
        first = film["reduce_frequency"](doc, doc["frequencies"][0])
        c = first[0]["coefficients"]
        for k in ("direct_C_m2", "converse_Pa_m_V"):
            c["absolute_bounds"][k][0] = abs(c["values"][k][0])
        fit = film["one_pole"]([first], [100])
        self.assertEqual(fit["result"], "unresolved")
        self.assertEqual(fit["predictions"], [])
        self.assertEqual(film["pole_tests"]([first], [100])[1], fit)
        self.doc = doc
        for sign, leg in zip((1, -1), doc["frequencies"][0]["loops"]["neutral_short"], strict=True):
            leg[0][3] += sign*.01
        ans = self.result()
        self.assertFalse(ans["controls_consistent"])
        self.assertIsNone(ans["single_pole"])

    def test_forecast_only_fields_and_multiple_targets(self):
        target = dict(role="forecast", frequency_Hz=3)
        self.doc["frequencies"].append(target)
        self.refusal("CONVENTION")  # cannot blur a planned sweep with a measured challenge
        self.doc = film["example"]("forecast")
        self.doc["frequencies"].append(target)
        predictions = self.result()["single_pole"]["predictions"]
        self.assertEqual([p["frequency_Hz"] for p in predictions], [100, 3])
        for bad in (False, None, -1, 1.e-5, 1, 100, 100001, "5"):
            target["frequency_Hz"] = bad
            self.refusal("CONVENTION")
        target.update(frequency_Hz=3, loops={})
        self.refusal("CONVENTION")
        self.doc["frequencies"] = [dict(role="forecast", frequency_Hz=f) for f in (1, 2)]
        self.refusal("CONVENTION")

    def test_forecast_command_line(self):
        command = [sys.executable, "-IB", "-Werror", str(D/"film_sweep.py")]
        raw = subprocess.run([*command, "--example", "forecast", "--show-input"], check=True, timeout=30,
                             capture_output=True).stdout
        self.assertEqual(json.loads(raw)["frequencies"][-1], dict(role="forecast", frequency_Hz=100))
        out = subprocess.run([*command, "-"], input=raw, check=True, timeout=30, capture_output=True)
        ans = json.loads(out.stdout)
        self.assertEqual(ans, film["analyze"](raw))
        self.assertEqual((ans["status"], ans["admitted"], ans["grants"]), ("Estimated", False, []))

    def test_two_sources_of_loss_survive_when_each_alone_fails(self):
        doc = film["example"]("mixed")
        answer = film["analyze"](json.dumps(doc).encode())
        self.assertEqual((answer["status"], answer["admitted"], answer["grants"]), ("Estimated", False, []))
        cases = answer["hypotheses"]
        self.assertIsNone(cases["constant_residual"]["common"])
        self.assertIsNone(cases["constant_parallel_S_m"]["common"])
        # Q54 adds a lumped conductance across a 5 um, 1 cm² coupon.
        sigma = json.loads((D/"cancellation.json").read_bytes())["Q54"]["shunt_S"]*5.e-6/1.e-4
        mix = cases["mixed"]
        for stage in ("comparison", "common"):
            for key, value in (("parallel_S_m", sigma), ("intrinsic_residual", .36)):
                lo, hi = mix[stage][key]
                self.assertTrue(lo <= value <= hi and hi-lo < .001*value)
        _, ten, hundred = answer["results"]
        lo, hi = ten["loss"]["passive_residual"]
        self.assertTrue(lo <= .5904 <= hi)
        observed = hundred["loss"]["passive_residual"]
        self.assertTrue(.378 < observed[0] <= observed[1] < .382)
        pred, = mix["predictions"]
        left, right = pred["conditional_residual"]
        self.assertTrue(left <= observed[0] < observed[1] <= right and right-left < .02)
        self.assertTrue(pred["consistent_with_comparison"])
        self.assertEqual(pred["frequency_Hz"], 100)

        # Change the cross response at the same nominal dielectric loss. Propagated
        # electrical uncertainty includes imperfect clamping, so it can change too.
        doc["frequencies"][-1] = json.loads(self.records["shunt"])["frequencies"][-1]
        other = film["analyze"](json.dumps(doc).encode())
        self.assertTrue(other["controls_consistent"])
        changed = other["hypotheses"]["mixed"]
        self.assertEqual(changed["comparison"], mix["comparison"])
        self.assertFalse(changed["predictions"][0]["consistent_with_comparison"])
        self.assertIsNone(changed["common"])
        self.assertLess(other["results"][-1]["loss"]["passive_residual"][1],
                        changed["predictions"][0]["conditional_residual"][0])

    def test_pure_limits_and_common_parameters_are_distinct(self):
        for name in ("reversed", "shunt", "aligned"):
            fits = self.answers[name]["hypotheses"]
            both = fits["mixed"]["common"]
            self.assertEqual(both["parallel_S_m"][0] == 0, name != "shunt")
            self.assertEqual(both["intrinsic_residual"][0] == 0, name != "reversed")
            self.assertEqual(fits["constant_residual"]["common"] is None, name == "shunt")
            self.assertEqual(fits["constant_parallel_S_m"]["common"] is None, name == "reversed")
        # A single pair of responses admits a continuum of two-channel explanations.
        band = film["LossBand"]((4, 4), (1, 1))
        _, fits = film["fit"]([band])
        self.assertEqual(fits["mixed"], dict(intrinsic_residual=[0., .75], parallel_S_m=[0., 3.]))
        self.assertEqual(fits["constant_residual"], [.75, .75])
        self.assertEqual(fits["constant_parallel_S_m"], [3., 3.])

    def test_conditional_prediction_respects_total_loss_and_passivity(self):
        band = film["LossBand"]
        # X = (Y-2)/2. Use the held-out electrical loss only.
        a, b = band((4, 4), (1, 1)), band((8, 8), (3, 3))
        points, fit = film["fit"]([a, b])
        self.assertEqual(points, [(Fraction(1, 2), Fraction(1))])
        self.assertEqual(fit["mixed"], dict(intrinsic_residual=[.5, .5], parallel_S_m=[2., 2.]))
        self.assertIsNone(film["predict"](points, (1, 1)))
        self.assertEqual(film["predict"](points, (1, 2)), [1., 1.])
        lo, hi = film["predict"](points, (1, 3))
        self.assertTrue(lo <= Fraction(5, 6) < lo+1.e-15 and hi == 1.)
        self.assertEqual(film["predict"](points, (4, 8)), [.625, .75])
        # With zero cross loss at two distinct Y, the conductivity is unidentified.
        dark, fit = film["fit"]([band((2, 2), (0, 0)), band((4, 4), (0, 0))])
        self.assertEqual(fit["mixed"], dict(intrinsic_residual=[1., 1.], parallel_S_m=[0., 2.]))
        self.assertEqual(film["predict"](dark, (1, 4)), [1., 1.])

    def test_consistency_is_joint_across_all_challenges(self):
        def row(hz, x, role="challenge"):
            return dict(frequency_Hz=hz, role=role), film["LossBand"]((hz, hz), (x, x))
        # Each pair of points lies on an allowed line, but the slopes differ.
        records = [row(4, 1, "comparison"), row(8, 3), row(10, 5)]
        fits = film["hypotheses"](records)["mixed"]
        self.assertTrue(all(p["consistent_with_comparison"] for p in fits["predictions"]))
        self.assertIsNotNone(fits["challenge"])
        self.assertIsNone(fits["common"])
        impossible = [row(4, 2, "comparison"), *records]
        mixed = film["hypotheses"](impossible)["mixed"]
        self.assertIsNone(mixed["comparison"])
        self.assertTrue(all(p["conditional_residual"] is None for p in mixed["predictions"]))
        self.assertIsNone(mixed["common"])
        self.assertEqual(film["hypotheses"](records[::-1])["mixed"]["common"], fits["common"])

    def test_exact_joint_fit_matches_two_point_lines(self):
        # Enumerate all integer coupled losses on two distinct supports. Compute the
        # line independently, including forbidden slopes and negative intercept losses.
        band = film["LossBand"]
        for a, b in product(range(5), range(9)):
            left, right = band((4, 4), (a, a)), band((8, 8), (b, b))
            points, fits = film["fit"]([left, right])
            self.assertEqual(fits, film["fit"]([right, left])[1])
            s = Fraction(b-a, 4)
            expected = 0 <= s <= 1 and 4*s >= a
            self.assertEqual(bool(points), expected, (a, b))
            self.assertEqual(fits["mixed"] is not None, expected)
            if expected and s:
                self.assertEqual(points, [(s, 4*s-a)])
                lo, hi = fits["mixed"]["parallel_S_m"]
                self.assertTrue(lo <= 4-a/s <= hi)

    def test_shared_dielectric_loss_limits_both_terms(self):
        # Y in [5,10] and X in [3,4] require Y-X in [1,7]. Multiplying
        # independent bounds of Y and 1-X/Y would allow inconsistent pairs.
        a = film["LossBand"]((5, 10), (3, 4))
        self.assertEqual(a.parallel_only(), [1., 7.])
        p, fits = film["fit"]([a])
        self.assertEqual(fits["constant_parallel_S_m"], [1., 7.])
        # The next frequency has its own Y. At s=1 and sigma=1, the first
        # point can have Y=5, X=4, and the next can have Y=10, X=9.
        self.assertIn((1, 1), p)
        self.assertEqual(film["predict"](p, (5, 10)), film["interval"]([Fraction(1, 10), 1]))
        self.assertEqual(film["predict"](p, (5, 5)), film["interval"]([Fraction(1, 5), 1]))
        b = film["LossBand"]((5, 10), (10, 12))
        self.assertEqual(film["fit"]([b])[0], [(1, 0)])

    def test_wrong_current_sign_fails_reciprocity(self):
        for leg in self.loops["short"]:
            for row in leg:
                row[3] *= -1
        self.refusal("EXTRACT")

    def test_singular_or_unresolved_excitation(self):
        self.loops["clamped"] = self.loops["short"]
        self.refusal("EXTRACT")
        self.doc = json.loads(self.records["reversed"])
        self.doc["phasor_errors"]["shear"] = .001
        self.refusal("EXTRACT")

    def test_each_drive_requires_two_resolved_opposing_legs(self):
        # Make a self-consistent linear response to an invalid pair of drives.
        # An odd response alone would still invert to the original material.
        for key in film["DRIVES"]:
            for factor, shift in ((0., 0), (.5, 0), (2., 0), (1., 4), (-1.e-12, 0)):
                with self.subTest(drive=key, factor=factor, shift=shift):
                    self.setUp()
                    first, second = self.loops[key]
                    second[:] = [[factor*x for x in row[:4]]+row[4:] for row in first[shift:]+first[:shift]]
                    self.refusal("EXTRACT")

    def test_reversal_allows_unequal_amplitude_and_common_clock_rotation(self):
        for first, second in self.loops.values():
            first[:] = first[4:]+first[:4]
            second[:] = [[.5*x for x in row[:4]]+row[4:] for row in second[4:]+second[:4]]
        # A small, non-reversing field on the shorted port is not a drive.
        # Mix the corresponding measured response into that port as well.
        for leg in self.loops["short"]:
            for row, field in zip(leg, self.loops["clamped"][0], strict=True):
                for j in range(4):
                    row[j] += .0002*field[j]
        result = self.result()
        self.assertTrue(result["results"][1]["controls_consistent"])
        self.assertIsNotNone(result["hypotheses"])

    def test_mixed_drive_with_residual_field_and_moving_clamp(self):
        a, b = self.loops["short"], self.loops["clamped"]
        for first, second in zip(a, b, strict=True):
            for x, y in zip(first, second, strict=True):
                for j in range(4):
                    x[j], y[j] = x[j]+.07*y[j], y[j]-.05*x[j]
        observed = self.result()["results"][1]
        ref = self.answers["reversed"]["results"][1]
        self.assertTrue(observed["controls_consistent"])
        for k, expected in ref["coefficients"]["values"].items():
            for a, b in zip(observed["coefficients"]["values"][k], expected, strict=True):
                self.assertAlmostEqual(a, b, delta=abs(b)*1.e-9+1.e-19)

    def test_control_leak_and_open_node_current_stop_hypothesis_checks(self):
        self.loops["neutral_short"] = self.loops["short"]
        r = self.result()
        self.assertFalse(r["results"][1]["controls"]["neutral"]["includes_zero"])
        self.assertIsNone(r["hypotheses"])
        self.setUp()
        for sign, leg in zip((1, -1), self.loops["isolated"], strict=True):
            leg[0][3] += sign*.1
        r = self.result()
        self.assertFalse(r["results"][1]["tests"]["isolated_Pa"]["boundary_includes_zero"])
        self.assertIsNone(r["hypotheses"])

    def test_common_mode_lead_motion_is_visible_even_when_the_odd_loss_passes(self):
        for leg in self.loops["short"]:
            leg[0][3] += .1
            leg[0][5] += .8
        r = self.result()
        row = r["results"][1]
        self.assertFalse(row["tests"]["short_even_A_m2"]["overlaps"])
        self.assertAlmostEqual(row["reversal"]["short"]["even_temperature_K"]["peak"][0], .1)
        self.assertIsNone(r["hypotheses"])
        self.assertEqual(row["loss"]["status"], "Estimated")

    def test_wrong_frequency_blank_and_phase_metadata(self):
        self.doc["frequencies"][2]["frequency_Hz"] = 1
        self.refusal("EXTRACT")  # changing the rate without changing current invalidates reciprocity
        self.setUp()
        self.doc["frequencies"][2]["role"] = "comparison"
        self.refusal("CONVENTION")
        self.setUp()
        self.doc["neutral"] = self.doc["specimen"]
        self.refusal("UNCERTAIN")
        self.setUp()
        self.doc["clock"] = " "
        self.refusal("UNCERTAIN")
        self.setUp()
        self.loops["clamped"][0].pop()
        self.refusal("CONVENTION")
        self.setUp()
        del self.loops["capacitor_clamped"]
        self.refusal("EXTRACT")

    def test_external_input_requires_positive_bounds_and_never_earns_authority(self):
        self.doc["source"] = "external"
        r = self.result()
        self.assertEqual((r["source"], r["admitted"], r["grants"]), ("external", False, []))
        self.doc["phasor_errors"]["current_A_m2"] = 0
        self.refusal("UNCERTAIN")

    def test_cli_roundtrip_and_duplicate_key(self):
        def call(payload):
            return subprocess.run([sys.executable, "-IB", "-Werror", str(D/"film_sweep.py"), "-"],
                                  input=payload, capture_output=True, timeout=30, check=False)
        raw = self.records["reversed"]
        good = call(raw)
        self.assertEqual(good.returncode, 0, good.stderr)
        self.assertEqual(json.loads(good.stdout), self.answers["reversed"])
        bad = call(b'{"clock":"bad",'+raw[1:])
        self.assertEqual((bad.returncode, bad.stdout), (2, b""))
        self.assertEqual(json.loads(bad.stderr)["status"], "Refused")


if __name__ == "__main__":
    unittest.main()
