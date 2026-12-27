"""Exact, synthetic plate and contact checks for the two arms. No corpus access."""
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
COMMAND = HERE / "breathe.py"
SAMPLE = HERE / "foam-plate.json"
plate = runpy.run_path(str(COMMAND))
analyze, Invalid = plate["analyze"], plate["Invalid"]
LIMITS = ["20", "306", "500", "0.7"]


def point(value):
    return (F(value),)*2


class Pair(unittest.TestCase):
    def setUp(self):
        self.doc = json.loads(SAMPLE.read_bytes())

    def result(self, limits=LIMITS):
        return analyze(json.dumps(self.doc).encode(), limits)

    def rejected(self, code=None):
        with self.assertRaises(Invalid) as caught:
            self.result()
        self.assertTrue(caught.exception.action)
        if code:
            self.assertEqual(caught.exception.code, code)

    def test_distinct_sister_cuts_keep_their_original_ids(self):
        cuts = self.doc["reference"]["coupons"]
        cuts["air"] = "湿/é-7"
        cuts["dry"] = "湿/e\u0301-8"
        self.assertEqual(self.result()["samples"]["reference"]["coupons"], cuts)
        for alias in (" 湿/é-7", "湿/é-7 ", "湿/é-7\u034f", "湿/é-7\U000e0100", "湿/e\u0301-7"):
            with self.subTest(alias=alias):
                cuts["dry"] = alias
                self.rejected(plate["POOLED"])

    def test_two_layers_and_the_cooling_counterexample(self):
        result = self.result()
        a, b = (result["samples"][role] for role in plate["ROLES"])
        # Reference = one layer. Candidate = the reference plus a
        # second layer adding 0.05 dry, 20 wet in the stated SI units.
        for sample, expected in ((a, ("1/20", 10, 50, "1/100", 307, 400, "9/10")),
                                 (b, ("1/10", 30, 25, "1/200", 305, 530, "3/4"))):
            self.assertEqual(list(sample["readings"].values()), [point(x) for x in expected])
        self.assertEqual(result["plate_support"]["water_supply_W_m2"], 200)
        self.assertEqual(result["comparison"]["gains_with_moisture_penalty"], ["touch_K", "front_J_m2"])
        self.assertEqual(result["comparison"]["clear_leader_by_readout"]["remelt_ratio"], "reference")
        self.assertEqual([x["status"] for x in b["limits"].values()], ["outside", "inside", "inside", "inside"])
        self.assertEqual([x["status"] for x in a["limits"].values()], ["inside", "outside", "outside", "inside"])
        self.assertNotIn("limits", self.result(None)["samples"]["candidate"])
        self.assertEqual(result["product_verdict"], "Indeterminate")
        self.assertFalse(result["admitted"] or result["grants"] or result["writes_to_chemdb"])

    def test_swapping_the_arms_reverses_every_change_and_preserves_the_tradeoff(self):
        a = self.result()
        self.doc["candidate"], self.doc["reference"] = self.doc["reference"], self.doc["candidate"]
        for line in self.doc["contact"]["interval_means_W_m2"]:
            line[2], line[3] = line[3], line[2]
        b = self.result()
        for key, (x, y) in a["candidate_minus_reference"].items():
            self.assertEqual(b["candidate_minus_reference"][key], (-y, -x))
        self.assertEqual(b["comparison"]["higher_vapour_resistance"], "reference")
        self.assertEqual(b["comparison"]["gains_with_moisture_penalty"], ["touch_K", "front_J_m2"])

    def test_marginals_overlap_but_one_blank_and_one_gain_force_a_penalty(self):
        self.doc["plate"].update(wet_blank_W_m2=["50", "100"], wet_gain=["0.8", "1.2"])
        self.doc["candidate"]["wet_W_m2"] = ["40", "40"]
        r = self.result()
        a, b = (r["samples"][role]["readings"]["R_et_m2_Pa_W"] for role in plate["ROLES"])
        self.assertGreater(a[1], b[0])
        self.assertEqual(r["candidate_minus_reference"]["R_et_m2_Pa_W"], (F(25, 6), F(25, 4)))
        self.assertEqual(r["comparison"]["higher_vapour_resistance"], "candidate")

    def test_a_different_coupon_can_rule_out_the_only_blank_that_would_pass(self):
        self.doc["plate"]["wet_blank_W_m2"] = ["30", "100"]
        self.doc["reference"]["wet_W_m2"] = ["25", "25"]
        def candidate():
            return self.result()["samples"]["candidate"]["limits"]["R_et_m2_Pa_W"]

        self.assertEqual(candidate()["status"], "unresolved")  # 1000*(1/25 - 1/30) to 30
        self.doc["reference"]["wet_W_m2"] = ["80", "80"]
        self.assertEqual(candidate()["status"], "outside")
        self.assertEqual(candidate()["margin"], (F(-10), F(-15, 2)))

    def test_steady_supply_bounds_and_no_shared_solution(self):
        # Feed permits 60 W/m² on a bare plate and each covered plate.
        self.doc["conditions"]["sweat_rate_g_m2_h"] = "90"
        self.doc["plate"].update(wet_gain=["0.5", "1.2"], wet_blank_W_m2=["80", "100"])
        r = self.result()
        self.assertEqual(r["plate_support"]["wet_gain"], (F(1, 2), F(3, 4)))
        self.assertTrue(r["plate_support"]["wet_bounds_restricted"])
        self.assertEqual(r["samples"]["reference"]["readings"]["evaporation_W_m2"], (F(25), F(75, 2)))
        self.doc["plate"].update(wet_gain=["0.7", "1.2"])
        self.doc["reference"]["wet_W_m2"] = ["90", "90"]
        self.rejected(plate["DOMAIN"])  # blank >= 90 and gain >= .7 imply at least 63

    def test_empty_or_restricted_blank_and_no_air_motion(self):
        self.doc["candidate"]["dry_W_m2"] = ["121", "122"]
        self.rejected(plate["DOMAIN"])
        self.doc["candidate"].update(dry_W_m2=["110", "122"], air_L_min=["0", "0"])
        r = self.result()
        self.assertTrue(r["plate_support"]["dry_bounds_restricted"])
        c = r["samples"]["candidate"]["readings"]
        self.assertEqual(c["R_ct_m2_K_W"], (0, F(1, 220)))
        self.assertEqual(c["air_m_s"], point(0))

    def test_shared_contact_zero_cancels_before_the_paired_comparison(self):
        self.doc["contact"]["meter"].update(zero_W_m2=["-100", "100"], gain=["0.95", "1.05"])
        self.doc["reference"]["residual_J_m2"] = ["-5", "15"]
        self.doc["candidate"]["residual_J_m2"] = ["-15", "5"]
        r = self.result()
        self.assertEqual(r["candidate_minus_reference"]["front_J_m2"], (95, 147))
        for item in r["samples"].values():
            self.assertEqual(item["limits"]["front_J_m2"]["status"], "unresolved")

    def test_exact_limit_contacts_and_monotone_thresholds(self):
        query = ["30", "305", "530", "0.75"]
        for change, expected in ((0, "unresolved"), (1, "inside"), (-1, "outside")):
            args = [str(int(query[k])+change) for k in range(2)]
            args += [str(530-change), "0."+str(75-change)]
            result = self.result(args)
            self.assertEqual({x["status"] for x in result["samples"]["candidate"]["limits"].values()}, {expected})
        self.doc["candidate"]["return_J_kg"] = ["10000", "10500"]
        # Apparent remelt ratio is a signal. It must not be clipped to one.
        self.assertEqual(self.result()["samples"]["candidate"]["readings"]["remelt_ratio"], (1, F(21, 20)))

    def test_all_six_axes_are_mandatory(self):
        for name in ("temperature_K", "RH_percent", "air_velocity_m_s", "compressive_strain",
                     "specimen_thickness_mm", "sweat_rate_g_m2_h"):
            val = self.doc["conditions"].pop(name)
            self.rejected(plate["AXIS"])
            self.doc["conditions"][name] = val

    def test_incompatible_specimens_duties_and_meter_records(self):
        for path, val in (
            ("candidate.coupons.wet", " R-3 "), ("candidate.state", " "),
            ("conditions.temperature_K", "27"), ("conditions.RH_percent", "100"),
            ("conditions.specimen_thickness_mm", "0"), ("conditions.flow_pressure_drop_Pa", "-10"),
            ("candidate.touch_K", ["27", "29"]), ("duty.initial_probe_K", "35"),
            ("duty.compressive_strain", "0.25"), ("remelt.mass_basis", "final"),
            ("remelt.hold_K", "291"), ("remelt.hold_s", "3599"), ("remelt.window_K", ["300", "300"]),
            ("plate.method", "pumped"), ("plate.wet_gain", ["0", "1"]), ("plate.dry_drop_K", ["6", "1"]),
            ("reference.wet_W_m2", ["0", "2"]), ("reference.full_J_kg", ["0", "10000"]),
            ("candidate.air_L_min", ["-1", "1"]), ("candidate.return_J_kg", ["-4", "0"]),
            ("contact.meter.direction", "out"), ("contact.temperature_at_s", "11"),
            ("contact.interval_means_W_m2", [["0", "3", "100", "200"], ["4", "10", "10", "20"]]),
            ("contact.flux_columns", ["start_s", "end_s", "candidate_W_m2", "reference_W_m2"])
        ):
            with self.subTest(path=path):
                self.setUp()
                target = self.doc
                *names, last = path.split(".")
                for name in names:
                    target = target[name]
                target[last] = val
                self.rejected()

    def test_serialization_origin_and_binding(self):
        raw = SAMPLE.read_bytes()
        for data in (b"", b"\xff", b"{}", b'{"origin":"reported",'+raw[1:], raw.replace(b'"300"', b'300', 1),
                     raw.replace(b'"300"', b'NaN', 1), b" "*(plate["LIMIT"]+1)):
            with self.assertRaises(Invalid):
                analyze(data)
        self.doc["origin"] = "reported"
        report = self.result()
        self.assertEqual(report["origin"], "reported")
        self.assertFalse(report["source_documents_verified"] or report["admitted"])
        self.assertNotEqual(report["input_sha256"], analyze(raw)["input_sha256"])

    def test_bounds_against_direct_gain_and_blank_grid(self):
        for limit in (None, F(6), F(8)):
            result = plate["plate_pair"]((F(3), F(7)), (F(1), F(2)), (F(3), F(6)), (F(1), F(3)), (F(2), F(4)), limit)
            for d, g, blank, a, b in product((3, 7), (F(i, 6) for i in range(6, 13)), range(3, 7),
                                             range(1, 4), range(2, 5)):
                if max(a, b) > blank or (limit and g*blank > limit):
                    continue
                u, v = (d*(F(1, x)-F(1, blank))/g for x in (a, b))
                for label, values in (("resistance", (u, v, v-u)), ("flux", (g*a, g*b, g*(b-a)))):
                    for value, (lo, hi) in zip(values, result[label], strict=True):
                        self.assertTrue(lo <= value <= hi)


class Terminal(unittest.TestCase):
    def call(self, *args, code=0):
        p = subprocess.run([sys.executable, "-IB", "-Werror", COMMAND, *args], input=SAMPLE.read_bytes(),
                           capture_output=True, timeout=30)
        self.assertEqual(p.returncode, code, p.stderr)
        return p.stdout

    def test_real_file_pipe_and_display(self):
        a = self.call(SAMPLE, "--limits", *LIMITS, "--json")
        self.assertEqual(a, self.call("-", "--limits", *LIMITS[:3], ".7", "--json"))
        report = json.loads(a)
        self.assertEqual(report["input_sha256"], sha256(SAMPLE.read_bytes()).hexdigest())
        self.assertEqual(report["candidate_minus_reference"]["front_J_m2"], ["130", "130"])
        text = self.call("-", "--limits", *LIMITS)
        self.assertIn(b"higher vapour resistance despite gains in touch_K, front_J_m2", text)
        self.assertIn(b"R_et_m2_Pa_W outside", text)

    def test_no_merge_pumping_perception_or_inference(self):
        for name, expected in (("aggregate", "FCHEM-GYM-SPEC-LOOPHOLE"), ("pumping", "FCHEM-PROT-NO-PHYSICS"),
                               ("perception", "FCHEM-CLM-PERCEPTION-UNQUALIFIED"), ("virtual", "FCHEM-WK-NOT-ADMITTED"),
                               ("product", "FCHEM-GYM-THRESHOLD-UNSET")):
            result = json.loads(self.call("-", "--request", name, "--json", code=2))
            self.assertEqual((result["code"], result["claim_class"]), (expected, "Refused"))
            self.assertTrue(result["next_actions"])
            self.assertFalse(result["admitted"] or result["grants"])
        for args in (("--limits", "3"), ("--limits", "-1", "306", "200", "0.8"), ("--unknown",)):
            self.assertTrue(json.loads(self.call("-", *args, "--json", code=2))["next_actions"])


if __name__ == "__main__":
    unittest.main()
