"""Only synthetic first contacts. Independent calibration polygon and physical witnesses."""
from fractions import Fraction as F
from itertools import combinations
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
PROGRAM = HERE / "loaded_touch.py"
DATA = HERE / "loaded-touch.json"
PLATE = HERE / "foam-plate.json"
RAW = DATA.read_bytes()
WET = PLATE.read_bytes()
tool = runpy.run_path(str(PROGRAM))
analyze, Invalid = tool["analyze"], tool["Invalid"]
NARROW = ["306", "0.0038", "0.0042"]
BROAD = ["306", "0.003", "0.006"]


def encoded(doc):
    return json.dumps(doc).encode()


def invoke(*args, raw=None, code=0):
    got = subprocess.run([sys.executable, "-IB", "-Werror", str(PROGRAM), *args],
                         input=raw, capture_output=True, check=False, timeout=60)
    if got.returncode != code or b"Traceback" in got.stderr:
        raise AssertionError((got.returncode, got.stdout[:400], got.stderr[:500]))
    return got.stdout


def vertices(scale, rows, pressure, limits):
    """Use pressure per N and the additive pressure correction as coordinates."""
    (a, b), (g, h), (z, w) = scale
    u_min, u_max = 1000*g/b, 1000*h/a
    # A pressure reading at force f is f*u + v. Bound u, then -w*u <= v <= -z*u.
    lines = [(1, 0, u_max), (-1, 0, -u_min), (z, 1, 0), (-w, -1, 0)]
    c, d = limits[1]
    p, q = pressure
    for r in rows:
        e, f = r["strain"]
        lo, hi = r["force_N"]
        if e > d*q or f < c*p or r["touch_K"][0] > limits[0]:
            return []
        lines.extend([(lo, 1, q), (-hi, -1, -p), (c*lo, c, f), (-d*hi, -d, -e)])
    support = []
    for (a, b, k), (c, d, l) in combinations(lines, 2):
        det = a*d-b*c
        if det:
            u, v = F(d*k-b*l, det), F(a*l-c*k, det)
            if all(i*u + j*v <= x for i, j, x in lines):
                support.append((1/u, -v/u))
    return support


def verify(report):
    example = report["comparison"]["witness"]
    g, z, a = (example[k] for k in ("gain", "unloaded_N", "area_mm2"))
    def check(pair, x):
        return F(pair[0]) <= x <= F(pair[1])

    meter = report["axes"]["meter"]
    assert check(meter["gain"], g) and check(meter["unloaded_N"], z) and check(meter["area_mm2"], a)
    for r, got in zip(report["readings"], example["readings"], strict=True):
        assert r["coupon"] == got["coupon"] and check(r["touch_K"], got["touch_K"])
        assert check(r["force_N"], got["indicated_N"])
        p = 1000*g*(got["indicated_N"]-z)/a
        assert got["pressure_kPa"] == p and check(report["axes"]["pressure_kPa"], p)
        for field in ("unloaded_mm", "loaded_mm"):
            assert check(r[field], got[field])
        e = 1 - got["loaded_mm"]/got["unloaded_mm"]
        assert got["strain"] == e and got["compliance_per_kPa"] == e/p
        if report["limits"]:
            assert check(report["limits"]["compliance_per_kPa"], e/p)
            assert got["touch_K"] <= report["limits"]["max_K"]


class LoadedTouch(unittest.TestCase):
    def refuses(self, doc, linked=None, code=None):
        with self.assertRaises(Invalid) as cm:
            analyze(doc if isinstance(doc, bytes) else encoded(doc), NARROW, linked)
        self.assertTrue(cm.exception.code.startswith("FCHEM-"))
        self.assertTrue(cm.exception.action)
        if code is not None:
            self.assertEqual(cm.exception.code, code)

    def test_cannot_change_gain_with_initial_temperature(self):
        result = analyze(RAW, NARROW, WET)
        self.assertEqual(result["comparison"]["status"], "outside")
        self.assertEqual(result["comparison"]["conflict"], ["C-4", "C-6"])
        gains = [cut["calibration"]["gain"] for cut in result["comparison"]["separate"]]
        self.assertEqual(gains, [(F(20, 21), F(20, 19)), (F(25, 21), F(6, 5))])
        self.assertEqual(result["plate"]["at_declared_load"]["conflict"], ["C-6"])
        for row in json.loads(RAW)["readings"]:
            doc = dict(json.loads(RAW), readings=[row], foam_K=[row["initial_foam_K"]])
            part = analyze(encoded(doc), NARROW)
            self.assertEqual(part["comparison"]["status"], "unresolved")
            verify(part)
        wide = analyze(RAW, BROAD, WET)
        verify(wide)
        self.assertEqual(wide["comparison"]["witness"]["gain"], F(5, 6))
        self.assertEqual(wide["comparison"]["status"], "unresolved")
        self.assertEqual(wide["comparison"]["calibration"]["gain"], (F(5, 6), F(6, 5)))
        self.assertEqual(wide["plate"]["at_declared_load"]["witness"]["gain"], 1)
        self.assertEqual(wide["plate"]["at_declared_load"]["status"], "inside")
        self.assertEqual(wide["plate"]["conditional_ranges"][1]["pressure_kPa"], (50, 50))
        self.assertEqual(wide["plate"]["loaded_mm"], 20)
        self.assertEqual(wide["plate"]["role"], "candidate")
        self.assertEqual(wide["readings"][0]["strain"], (F(1, 5),)*2)
        self.assertEqual(wide["readings"][1]["strain"], (F(1, 4),)*2)
        self.assertEqual(wide["readings"][0]["pressure_kPa"], (40, 60))
        self.assertEqual(wide["readings"][0]["mean_flux_W_m2"], (150, 150))
        self.assertEqual(wide["product_verdict"], "Indeterminate")
        self.assertFalse(wide["admitted"] or wide["grants"] or wide["writes_to_chemdb"])
        self.assertEqual(wide["claim_class"], "Estimated")

    def test_fixed_load_limits_other_pressures_with_moving_zero(self):
        doc = json.loads(RAW)
        m = doc["meter"]
        m.update(area_mm2=["9900", "10100"], unloaded_N=["-24", "16"])
        doc["readings"][0]["force_N"] = ["490", "512"]
        doc["readings"][1]["force_N"] = ["500", "501"]
        linked = analyze(encoded(doc), BROAD, WET)["plate"]
        expected = linked["conditional_ranges"][1]
        # With the declared pressure, p2 = 50 (f2-z)/(f1-z). Over this box
        # the declaration allows every f1,z. The ratio has extrema at corners.
        p = [50*F(b-z, a-z) for a in (490, 512) for b in (500, 501) for z in (-24, 16)]
        self.assertEqual(expected["pressure_kPa"], (min(p), max(p)))
        self.assertEqual(expected["compliance_per_kPa"], (F(1, 4)/max(p), F(1, 4)/min(p)))
        self.assertEqual(linked["at_declared_load"]["calibration"]["unloaded_N"], (-24, 16))
        self.assertEqual(linked["at_declared_load"]["status"], "inside")

    def test_signed_flux_calibration_and_matching_entire_bin(self):
        doc, record = json.loads(RAW), json.loads(WET)
        record["contact"]["meter"].update(gain=["0.9", "1.1"], zero_W_m2=["-2", "4"])
        record["contact"]["interval_means_W_m2"][0][-1] = "-1"
        doc["readings"][0]["mean_flux_W_m2"] = ["-5.5", "1.1"]
        got = analyze(encoded(doc), BROAD, encoded(record))
        self.assertEqual(got["readings"][0]["mean_flux_W_m2"], (F(-11, 2), F(11, 10)))
        doc["readings"][0]["mean_flux_W_m2"] = ["-5.5", "0.9"]
        self.refuses(doc, encoded(record), tool["POOLED"])

    def test_average_signed_whole_bins_with_unequal_widths_only(self):
        doc, record = json.loads(RAW), json.loads(WET)
        bins = record["contact"]["interval_means_W_m2"]
        bins[:1] = [["0", "0.5", "120", "-30"], ["0.5", "2", "120", "210"]]
        linked = analyze(encoded(doc), BROAD, encoded(record))
        self.assertEqual(linked["readings"][0]["mean_flux_W_m2"], (150, 150))
        # Same mean in a window strictly inside the dwell, at two bin boundaries.
        bins[:2] = [["0", "0.25", "120", "0"], ["0.25", "0.5", "120", "-30"],
                    ["0.5", "1.25", "120", "210"], ["1.25", "2", "120", "0"]]
        doc["flux_bin_s"] = ["0.25", "1.25"]
        analyze(encoded(doc), BROAD, encoded(record))
        for interval in (["0.24", "1.25"], ["0.25", "1.26"], ["0.25", "11"]):
            with self.subTest(interval=interval):
                self.refuses(dict(doc, flux_bin_s=interval), encoded(record), tool["POOLED"])
        bins[1][-1] = "-29.999999999999"
        self.refuses(doc, encoded(record), tool["POOLED"])

    def test_full_grid_and_impossible_single_cut(self):
        doc = json.loads(RAW)
        sample = doc["readings"][0]
        doc["foam_K"] = [str(220+i) for i in range(8)]
        doc["probe_K"] = [str(310+i) for i in range(8)]
        doc["readings"] = [dict(sample, coupon=f"{a}/{b}", initial_foam_K=a, initial_probe_K=b)
                           for a in doc["foam_K"] for b in doc["probe_K"]]
        verify(analyze(encoded(doc), BROAD))
        doc["readings"][33]["force_N"] = ["200", "201"]
        bad = analyze(encoded(doc))["comparison"]
        self.assertEqual(bad["conflict"], [doc["readings"][33]["coupon"]])
        self.assertIsNone(bad["separate"][0]["calibration"])
        doc["probe_K"].append("320")
        self.refuses(doc, code="FCHEM-WK-BUDGET")
        for name in ("foam_K", "probe_K"):
            oversized = dict(json.loads(RAW), **{name: [str(200+i) for i in range(65)]})
            self.refuses(oversized, code="FCHEM-WK-BUDGET")

    def test_declaration_cannot_make_a_raw_grid_pass(self):
        # 41.67 kPa on both cuts would fit but the plate declares 50 kPa on C-4.
        limits = ["306", "0.0045", "0.006"]
        grid = analyze(RAW, limits, WET)
        self.assertEqual(grid["comparison"]["status"], "unresolved")
        verify(grid)
        self.assertEqual(grid["plate"]["at_declared_load"]["status"], "outside")
        self.assertEqual(grid["plate"]["at_declared_load"]["reason"], "strain at the requested pressure")
        self.assertEqual(grid["comparison"], analyze(RAW, limits)["comparison"])

    def test_declared_plate_pressure_outside_band_names_pressure_not_strain(self):
        for band, limits in ((["51", "61"], None), (["39", "49"], None), (["51", "61"], BROAD)):
            doc = dict(json.loads(RAW), pressure_kPa=band)
            got = analyze(encoded(doc), limits, WET)
            self.assertEqual(got["comparison"]["status"], "unresolved")
            self.assertEqual(got["plate"]["conditional_ranges"][0]["pressure_kPa"], (50, 50))
            self.assertEqual(got["plate"]["at_declared_load"],
                             dict(status="outside", conflict=["C-4"], reason="pressure outside the requested band"))
        for band in (["50", "61"], ["39", "50"], ["50", "50"]):
            doc = dict(json.loads(RAW), pressure_kPa=band)
            linked = analyze(encoded(doc), None, WET)["plate"]["at_declared_load"]
            self.assertEqual(linked["status"], "unresolved")
            self.assertEqual(linked["witness"]["gain"], 1)
            self.assertEqual([r["pressure_kPa"] for r in linked["witness"]["readings"]], [50, 50])
        strain_fail = analyze(RAW, ["306", "0", "0"])["comparison"]
        self.assertEqual(strain_fail, dict(status="outside", conflict=["C-4"], reason="strain at the requested pressure"))

    def test_cold_rigid_control_and_heat_failure(self):
        doc = json.loads(RAW)
        doc["meter"]["gain"] = ["1", "1"]
        good = analyze(encoded(doc), BROAD)
        verify(good)
        self.assertEqual(good["comparison"]["status"], "inside")
        cold = dict(doc["readings"][0], loaded_mm=["25", "25"], touch_K=["291", "291"])
        foil = dict(doc, readings=[cold, doc["readings"][1]])
        self.assertEqual(analyze(encoded(foil), BROAD)["comparison"]["status"], "outside")
        self.assertEqual(analyze(encoded(foil))["comparison"]["status"], "inside")
        hot = analyze(encoded(doc), ["305", "0.003", "0.006"])
        self.assertEqual(hot["comparison"], dict(status="outside", conflict=["C-6"], reason="temperature"))
        for band in (["305.5", "0.003", "0.006"], ["306", "0.004", "0.005"]):
            tied = analyze(encoded(doc), band)
            self.assertEqual(tied["comparison"]["status"], "unresolved")
            verify(tied)

    def test_exact_pressure_projection_against_independent_vertices(self):
        random = Random(8501)
        yes = no = 0
        for _ in range(80):
            doc = json.loads(RAW)
            meter = doc["meter"]
            meter.update(area_mm2=["9700", "10300"], unloaded_N=["-7", "5"])
            for row in doc["readings"]:
                load = random.randint(366, 629)
                row["force_N"] = [str(load-7), str(load+8)]
                row["loaded_mm"] = [str(random.randint(17, 20)), "21"]
                row["unloaded_mm"] = ["24", "25"]
            doc["readings"][0]["loaded_mm"] = ["19.99", "20.01"]
            m = random.randint(26, 46)
            limits = ["306", f"0.00{m}", f"0.00{m+6}"]
            raw = encoded(doc)
            _, scale, rows, pressure = tool["grid"](raw)
            trial = F(306), tuple(map(F, limits[1:]))
            choices = vertices(scale, rows, pressure, trial)
            got = analyze(raw, limits)
            decision = got["comparison"]
            if choices:
                x, z = zip(*choices, strict=True)
                self.assertEqual(decision["scale_N_per_kPa"], (min(x), max(x)))
                self.assertEqual(decision["calibration"]["unloaded_N"], (min(z), max(z)))
                (a, b), (g, h), _ = scale
                self.assertEqual(decision["calibration"]["gain"],
                                 (max(g, a/(1000*max(x))), min(h, b/(1000*min(x)))))
                verify(got)
                yes += 1
            else:
                self.assertEqual(decision["status"], "outside")
                self.assertNotIn("witness", decision)
                no += 1
        self.assertGreater(min(yes, no), 5)

    def test_zero_strain_and_singleton_intervals(self):
        doc = json.loads(RAW)
        doc["pressure_kPa"] = ["50", "50"]
        for row in doc["readings"]:
            row["loaded_mm"] = row["unloaded_mm"]
        exact = analyze(encoded(doc), ["306", "0", "0"])
        self.assertEqual(exact["comparison"]["status"], "unresolved")
        verify(exact)
        self.assertEqual(analyze(RAW, ["306", "0", "0"])["comparison"]["status"], "outside")

    def test_one_shared_contact_even_with_padded_or_equivalent_ids(self):
        for grid_id, plate_id in (("C-6", "C-6"), ("C-6", " C-6 "), ("C-6", "C-6\u3164"),
                                  ("C-6\ufe0f", "C-6"), ("C-é", "C-e\u0301")):
            with self.subTest(grid_id=grid_id, plate_id=plate_id):
                grid, plate = json.loads(RAW), json.loads(WET)
                grid["readings"][1]["coupon"] = grid_id
                plate["reference"]["coupons"]["air"] = plate_id
                self.refuses(grid, encoded(plate), tool["POOLED"])

        grid, plate = json.loads(RAW), json.loads(WET)
        grid["readings"][0]["coupon"] = "C-é"
        grid["readings"][1]["coupon"] = "C-e\u0301"
        self.refuses(grid, code=tool["POOLED"])

        grid["readings"][0]["coupon"] = plate["candidate"]["coupons"]["contact"] = "試料/é-4"
        linked = analyze(encoded(grid), BROAD, encoded(plate))["plate"]
        self.assertEqual(linked["coupon"], "試料/é-4")
        self.assertEqual(linked["at_declared_load"]["status"], "inside")
        plate["reference"], plate["candidate"] = plate["candidate"], plate["reference"]
        for row in plate["contact"]["interval_means_W_m2"]:
            row[2], row[3] = row[3], row[2]
        linked = analyze(encoded(grid), BROAD, encoded(plate))["plate"]
        self.assertEqual((linked["role"], linked["coupon"]), ("reference", "試料/é-4"))

    def test_mismatched_plate(self):
        for key, new in (("origin", "reported"), ("contact_condition", "another face"),
                         ("flux_bin_s", ["0", "1.9"]), ("temperature_at_s", "1.2"),
                         ("state", "wet"), ("material", "other foam")):
            self.refuses(dict(json.loads(RAW), **{key: new}), WET, tool["POOLED"])
        for key, other in (("coupon", "C-7"), ("loaded_mm", ["18", "18"]),
                           ("mean_flux_W_m2", ["130", "150"]), ("touch_K", ["301", "302"]),
                           ("unloaded_mm", ["25.1", "25.2"]), ("force_N", ["625.001", "625.001"])):
            doc = json.loads(RAW)
            doc["readings"][0][key] = other
            with self.subTest(axis=key):
                self.refuses(doc, WET)
        # For 500 N true load, a minimum gain of 0.8 allows readings up to and including 625 N.
        for value in ("620", "625"):
            doc = json.loads(RAW)
            doc["readings"][0]["force_N"] = [value, value]
            linked = analyze(encoded(doc), None, WET)["plate"]["at_declared_load"]
            self.assertEqual(linked["witness"]["gain"], F(500)/F(value))
        for key, other in (("area_m2", "0.02"), ("initial_probe_K", "309"), ("pressure_Pa", "5000")):
            data = json.loads(WET)
            data["duty"][key] = other
            self.refuses(RAW, encoded(data), tool["POOLED"])
        data = json.loads(WET)
        data["candidate"]["residual_J_m2"] = ["0", "15"]
        self.refuses(RAW, encoded(data), "FCHEM-PROT-EXTRACT-UNDEFINED")

    def test_no_hidden_extrapolation_or_repeat(self):
        for key, value in (("foam_K", ["290", "290.0"]), ("probe_K", ["310", "315"]),
                           ("temperature_at_s", "0"), ("flux_bin_s", ["1.1", "2"]),
                           ("flux_direction", "out"), ("other", "extrapolate"), ("loading_mm_s", 5),
                           ("pressure_kPa", ["-1", "1"]), ("pressure_kPa", ["51", "50"])):
            self.refuses(dict(json.loads(RAW), **{key: value}))
        for key in ("coupon", "initial_foam_K"):
            doc = json.loads(RAW)
            doc["readings"][1][key] = doc["readings"][0][key]
            self.refuses(doc, code=tool["POOLED"])
        for key, side in (("force_N", ["0", "3"]), ("loaded_mm", ["24", "26"]),
                          ("unloaded_mm", ["-2", "2"]), ("touch_K", ["21", "24"]),
                          ("temperature", ["305", "306"]), ("mean_flux_W_m2", ["1", "2.0e5"])):
            doc = json.loads(RAW)
            doc["readings"][0][key] = side
            self.refuses(doc)
        for value in (b"{", b"\xff", b"x"*(128*1024+1), b'{"a":"1","a":"2"}', b'{"x":NaN}'):
            self.refuses(value)

    def test_real_command_and_replay(self):
        args = ["--plate", str(PLATE), "--limits", *NARROW]
        printed = invoke("-", *args, raw=RAW)
        self.assertIn(b"[0.0038, 0.0042]", printed)
        self.assertIn(b"C-4, C-6", printed)
        self.assertIn(b"C-4 alone", printed)
        self.assertIn(b"[1.1904761, 1.2]", printed)
        saved = invoke(str(DATA), *args, "--json")
        self.assertEqual(invoke("-", *args, "--json", raw=RAW), saved)
        self.assertEqual(invoke(str(DATA), "--plate", "-", *args[2:], "--json", raw=WET), saved)
        command = [str(DATA), *args, "--replay", "-"]
        self.assertIn(b"Replay matched", invoke(*command, raw=saved))
        duplicate = b'{"admitted":false,' + saved[1:]
        reply = json.loads(invoke(*command, "--json", raw=duplicate, code=2))
        self.assertEqual(reply["claim_class"], "Refused")
        self.assertIn("LOADED_TOUCH.md", reply["next_actions"][0])
        for a, b in ((b"Estimated", b"Verified"), (b"outside", b"inside"), (b"false", b"true")):
            self.assertIn(b"REPLAY-DIFFERS", invoke(*command, "--json", raw=saved.replace(a, b), code=2))
        for words in (["-", "--plate", "-"], [str(DATA), "--product"], ["-", *args, *args],
                      ["-", "--limits", "25", "3", "4"]):
            obj = json.loads(invoke(*words, "--json", raw=RAW, code=2))
            self.assertEqual(obj["claim_class"], "Refused")
            self.assertTrue(obj["code"].startswith("FCHEM-") and obj["next_actions"])


if __name__ == "__main__":
    unittest.main()
