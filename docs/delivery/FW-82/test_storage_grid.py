"""Storage at a declared set of conditions. Run from any directory with python3 -IB -Werror."""
from fractions import Fraction as F
from itertools import product
import hashlib
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
multi = runpy.run_path(str(HERE / "test_superpose.py"))
study = runpy.run_path(str(HERE / "storage_grid.py"))
dma = multi["module"]["dma"]
Refused, analyze = multi["Refused"], multi["analyze"]
FILES = [HERE / f"foam-{t}.csv" for t in ("cool", "reference", "warm")]
FOAM = [p.read_bytes() for p in FILES]
FIT = dict(multi["EXPORT"], at_hz=None, peaks_hz=["1"], laws=["0.001", "5"])
GRID = dict(storage_grid=["35000", "155000"], temperatures_c=["30", "33", "36"],
            frequencies_hz=["0.5", "1", "2"], unlisted_times=True)


def check(**options):
    return analyze(FOAM, **(FIT | GRID | options))["storage_grid"]


class StorageConditions(unittest.TestCase):
    def test_nine_conditions_against_each_original_command_and_analytic_response(self):
        doc = analyze(FOAM, **FIT, **GRID)
        self.assertEqual([row["input_sha256"] for row in doc["isotherms"]],
                         [hashlib.sha256(raw).hexdigest() for raw in FOAM])
        self.assertEqual(doc["claim_class"], "Estimated")
        self.assertFalse(doc["admitted"])
        self.assertEqual(doc["grants"], [])
        grid = doc["storage_grid"]
        self.assertEqual(grid["product_verdict"], "Indeterminate")
        self.assertEqual(len(grid["cells"]), 9)
        for row, (c, rate) in zip(grid["cells"], product(GRID["temperatures_c"], GRID["frequencies_hz"]), strict=True):
            single = analyze(FOAM, **(FIT | dict(at_hz=[c, rate], unlisted_times=True)))["prediction"]
            self.assertEqual((F(row["temperature_C"]), F(row["frequency_Hz"])), (F(c), F(rate)))
            self.assertEqual(row["recorded_temperature"], c == "33")
            for region, point in (("grid", single), ("arbitrary_times", single["arbitrary_times"])):
                self.assertEqual(row[region]["position"], "inside")
                self.assertEqual(row[region]["storage_Pa"], point["storage_Pa"])
                if c == "33":
                    f = F(rate)
                    exact = 10000 + 170000*f*f/(1+f*f)
                    self.assertEqual(list(map(F, row[region]["storage_Pa"])), [exact]*2)
        for key in ("grid", "arbitrary_times"):
            self.assertEqual(grid[key]["decision"], "inside")
            for edge, t, f in [("lower", "36", "1/2"), ("upper", "30", "2")]:
                limit = grid[key][edge]
                self.assertEqual((limit["temperature_C"], limit["frequency_Hz"]), (t, f))
                self.assertGreater(F(limit["clearance_Pa"]), 1900)

    def test_strict_margins_disagree_with_a_central_reading(self):
        narrow = check(storage_grid=["40000", "150000"])
        for key in ("grid", "arbitrary_times"):
            self.assertEqual(narrow[key]["decision"], "outside")
            self.assertEqual((narrow[key]["below"], narrow[key]["above"]), (1, 1))
            self.assertEqual(narrow["cells"][4][key]["position"], "inside")
        for low, high in ((95000, 100000), (80000, 95000)):
            touch = check(storage_grid=[str(low), str(high)], temperatures_c=["33"],
                          frequencies_hz=["1"], laws=None)
            self.assertEqual(touch["grid"]["decision"], "unresolved")
            self.assertEqual(touch["arbitrary_times"]["unresolved"], 1)
        # A touching point cannot erase a different point strictly outside.
        mixed = check(storage_grid=["95000", "150000"])
        self.assertEqual(mixed["grid"]["decision"], "outside")
        self.assertGreaterEqual(mixed["grid"]["unresolved"], 1)

    def test_density_in_requested_order_and_measured_only(self):
        # Constant rho*T during the three input sweeps. Vary rho independently at the two new temperatures.
        temps = list(map(F, ("291.15", "306.15", "321.15")))
        d = [dma["unit_value"](temps[0]*temps[1]*temps[2]/(100*t)) for t in temps]
        opts = dict(vertical="rho_t", density=d, temperatures_c=["36", "33", "30"],
                    grid_density=["900", d[1], "1030"], frequencies_hz=["1"])
        out = check(**opts)
        for row, c, rho in zip(out["cells"], opts["temperatures_c"], opts["grid_density"], strict=True):
            factor = F(rho)*(F(c)+F("273.15"))/(F(d[1])*F("306.15"))
            self.assertEqual(F(row["b_T"]), factor)
            self.assertEqual(F(row["density_kg_m3"]), F(rho))
            p = analyze(FOAM, **(FIT | dict(vertical="rho_t", density=d, at_hz=[c, "1"],
                                            predict_density=rho if c != "33" else None)))["prediction"]
            self.assertEqual(row["grid"]["storage_Pa"], p["storage_Pa"])
        recorded = check(**(opts | dict(temperatures_c=["33"], grid_density=None, laws=None)))
        self.assertEqual(F(recorded["cells"][0]["density_kg_m3"]), F(d[1]))
        for wrong in (None, ["1"], ["1", "1", "1"], ["0", d[1], "1"]):
            with self.assertRaises(Refused):
                check(**(opts | dict(grid_density=wrong)))

    def test_nine_ambiguous_histories_cannot_be_cherry_picked(self):
        files = [multi["oracle"]["export_rows"]("0.5,2.6,3,3.4,3.8", "2,8,8.4,3.4,3.8", temperature=t)
                 for t in ("18", "33", "48")]
        options = dict(FIT, factors=multi["TIED"]["factors"], laws=None)
        grid = analyze(files, **options, storage_grid=["5100000", "5700000"], temperatures_c=["48"],
                       frequencies_hz=["1"], unlisted_times=True)
        self.assertEqual(len(grid["alternatives"]), 9)
        cell = grid["storage_grid"]["cells"][0]
        single = analyze(files, **(options | dict(at_hz=["48", "1"])), unlisted_times=True)["prediction"]
        self.assertEqual(cell["grid"]["storage_Pa"], single["storage_Pa"])
        self.assertEqual(cell["arbitrary_times"]["storage_Pa"], single["arbitrary_times"]["storage_Pa"])
        self.assertEqual(cell["grid"]["position"], "unresolved")

    def test_no_partial_results_or_implicit_points(self):
        for bad in (dict(frequencies_hz=["1", "4"]), dict(temperatures_c=["33", "49"]),
                    dict(temperatures_c=[]), dict(temperatures_c=["33.0", "33"]), dict(frequencies_hz=["0"]),
                    dict(frequencies_hz=["1", "1.00"]), dict(frequencies_hz=list(map(str, range(1, 23)))),
                    dict(laws=None), dict(grid_density=["1"]*3), dict(storage_grid=["1", "1"]),
                    dict(omega="1"), dict(at_hz=["33", "1"]), dict(predict_hold=["300", "0.1", "10"]),
                    dict(target=["1", "2"]), dict(pair_bounds=True), dict(temperature="306.15"), dict(pivots=0)):
            with self.assertRaises(Refused) as ctx:
                check(**bad)
            self.assertRegex(ctx.exception.code, "^FCHEM-")
            self.assertTrue(ctx.exception.action)

    def test_public_command_preserves_every_cell_and_names_the_first_gap(self):
        def run(rates, *extra, code=0):
            proc = subprocess.run([sys.executable, "-IB", "-Werror", multi["SCRIPT"], *FILES, "--reference", "306.15",
                                   "--glass-events", "1", "--first-order", "none", "--vertical", "none",
                                   "--factors", "0.5", "1", "2", "--peaks-hz", "1", "--laws", "0.001", "5",
                                   "--storage-grid", "35000", "155000", "--temperatures-c", "30", "33", "36",
                                   "--frequencies-hz", *rates, "--unlisted-times", *extra], capture_output=True, timeout=60)
            self.assertEqual(proc.returncode, code, proc.stderr)
            return proc.stdout.decode()

        text = run(GRID["frequencies_hz"])
        for label in ("9 conditions", "36 °C  0.5 Hz", "95,000.00", "between grid points", "Unlisted times"):
            self.assertIn(label, text)
        doc = json.loads(run(GRID["frequencies_hz"], "--json"))
        self.assertEqual(doc["storage_grid"], check())
        refused = json.loads(run(["1", "4"], "--json", code=2))
        self.assertEqual(refused["code"], multi["module"]["BAND"])
        self.assertIn("30 °C and 4 Hz", refused["reason"])
        self.assertNotIn("storage_grid", refused)
        continuous = json.loads(run(GRID["frequencies_hz"], "--continuous", "--json"))
        self.assertEqual(continuous["storage_grid"], check(continuous=True))
        self.assertIn("Continuous · 30 to 36 °C and 0.5 to 2 Hz · inside",
                      run(GRID["frequencies_hz"], "--continuous"))
        self.assertFalse(refused["admitted"])


class PairedRecovery(unittest.TestCase):
    raw = (HERE / "foam-return.csv").read_bytes()
    defaults = dict(recovery=(raw, "0.95"), crossing_window=["3.9", "4.5", "0.25"], continuous=True)

    def test_counter_requirements_bind_independently(self):
        baseline = check(continuous=True)
        for update, expected, failures in (
                ({}, "inside", []),
                (dict(storage_grid=["40000", "150000"]), "outside", ["storage"]),
                (dict(crossing_window=["4.6", "5", "0.25"]), "outside", ["recovery"]),
                (dict(crossing_window=["4", "5", "0.25"]), "unresolved", []),
                (dict(storage_grid=["40000", "150000"], crossing_window=["0", "3", "0.25"]),
                 "outside", ["storage", "recovery"])):
            result = check(**(self.defaults | update))
            self.assertEqual(result["product_verdict"], "Indeterminate")
            data = result["recovery"]
            self.assertEqual(data["input_sha256"], hashlib.sha256(self.raw).hexdigest())
            self.assertEqual(data["protocol"]["specimen"], "foam-A")
            self.assertFalse(data["admitted"] or data["grants"])
            if "storage_grid" not in update:
                self.assertEqual(baseline["cells"], result["cells"])
            for region in (result, result["continuous"]):
                for key in ("grid", "arbitrary_times"):
                    row = region[key]
                    paired = row["paired"]
                    self.assertEqual(paired["decision"], expected)
                    self.assertEqual(paired["outside"], failures)
                    self.assertEqual(paired["unresolved"], ["recovery"] if expected == "unresolved" else [])
                    self.assertEqual(paired["storage"], row["decision"])
                    self.assertEqual(paired["recovery"], data["crossing"]["decision"])

    def test_pass_at_endpoints_does_not_qualify_the_interval_between(self):
        result = check(**self.defaults, storage_grid=["30000", "95100"],
                       temperatures_c=["33", "36"], frequencies_hz=["1"], unlisted_times=False)
        self.assertNotIn("arbitrary_times", result)
        self.assertEqual(result["grid"]["paired"]["decision"], "inside")
        self.assertEqual(result["continuous"]["grid"]["paired"]["unresolved"], ["storage"])

    def test_record_identity_temperature_thickness_and_units(self):
        for old, new in [(b"foam-A", b"foam-Y"), (b"synthetic-dry", b"wet"),
                         (b"306.15", b"304"), (b",5,5,", b",6,6,"),
                         (b"iso1856", b"iso7214"), (b"height_min_mm", b"height_min_cm")]:
            changed = self.raw.replace(old, new)
            self.assertNotEqual(changed, self.raw)
            with self.assertRaises(Refused) as caught:
                check(**(self.defaults | dict(recovery=(changed, "0.95"))))
            self.assertTrue(caught.exception.action)
            self.assertRegex(caught.exception.code, "^FCHEM-")
        for bad in (dict(recovery=None), dict(crossing_window=None), dict(storage_grid=None),
                    dict(crossing_window=["3", "4", "0.24"])):
            with self.assertRaises(Refused):
                check(**(self.defaults | bad))

    def test_actual_command_on_files_and_pipe(self):
        def run(name, *extra, data=None, code=0, sweeps=FILES):
            proc = subprocess.run([sys.executable, "-IB", "-Werror", multi["SCRIPT"], *sweeps,
                                   "--reference", "306.15", "--glass-events", "1", "--first-order", "none",
                                   "--vertical", "none", "--factors", "0.5", "1", "2", "--peaks-hz", "1",
                                   "--laws", "0.001", "5", "--storage-grid", "35000", "155000",
                                   "--temperatures-c", "30", "33", "36", "--frequencies-hz", "0.5", "1", "2",
                                   "--unlisted-times", "--continuous", "--recovery", name, "0.95",
                                   "--crossing-window", *self.defaults["crossing_window"], *extra],
                                  input=data, capture_output=True, timeout=60)
            self.assertEqual(proc.returncode, code, (proc.stderr, proc.stdout[:370]))
            return proc.stdout
        doc = json.loads(run("-", "--json", data=self.raw))
        self.assertEqual(doc["storage_grid"], check(**self.defaults))
        self.assertEqual(doc, json.loads(run(HERE / "foam-return.csv", "--json")))
        self.assertEqual(doc, json.loads(run(HERE / "foam-return.csv", "--json", data=FOAM[0],
                                             sweeps=["-", *FILES[1:]])))
        text = run("-", data=self.raw)
        self.assertIn(b"[4, 4.4] s", text)
        self.assertEqual(text.count(b"together inside"), 4)
        self.assertNotIn(b"Check recovery separately", text)
        changed = self.raw.replace(b"foam-A", b"foam-Z")
        refused = json.loads(run("-", "--json", data=changed, code=2))
        self.assertEqual(refused["code"], "FCHEM-ID-POOLED-METHOD")
        self.assertEqual(refused["recovery_sha256"], hashlib.sha256(changed).hexdigest())
        self.assertNotIn("storage_grid", refused)
        run("-", "--json", data=self.raw, code=2, sweeps=["-", *FILES[1:]])
        run("-", "--json", "--recovery", "-", "0.95", data=self.raw, code=2)


class ContinuousConditions(unittest.TestCase):
    def test_continuum_preserves_the_grid_and_encloses_direct_curve(self):
        answer = check(continuous=True)
        ordinary = check()
        self.assertNotIn("continuous", ordinary)
        self.assertEqual(answer["cells"], ordinary["cells"])
        self.assertEqual(answer["product_verdict"], "Indeterminate")
        region = answer["continuous"]
        self.assertEqual(region["temperature_C"], ["30", "36"])
        self.assertEqual(region["frequency_Hz"], ["1/2", "2"])
        narrower = check(continuous=True, storage_grid=["40000", "150000"])
        # At Tr the exact law is pinned. Away from Tr the WLF coefficients
        # C2=9000 K and C1=60*10*log10(2) give the two observed factor
        # changes within 0.001 log units. Both discrepancy signs are allowed.
        for key in ("grid", "arbitrary_times"):
            self.assertEqual(answer[key], ordinary[key])
            self.assertEqual(region[key]["decision"], "inside")
            low, high = map(F, region[key]["storage_Pa"])
            self.assertTrue(36952 < low < 36953 and 153047 < high < 153048)
            for i, j in product(range(-30, 31), range(31)):
                for error in ((-0.001, 0.001) if i else (0,)):
                    delta = i/10
                    a = 2**(-600*delta/(9000+delta))*10**error
                    x = a*(0.5+j/20)
                    self.assertLessEqual(low, 10000+170000*x*x/(1+x*x))
                    self.assertGreaterEqual(high, 10000+170000*x*x/(1+x*x))
            refused = narrower["continuous"][key]
            self.assertEqual(refused["decision"], "outside")
            c = refused["counterexample"]
            self.assertEqual((c["temperature_C"], c["frequency_Hz"], c["position"]), ("30", "2", "above"))
            self.assertGreater(F(c["storage_Pa"][0]), 150000)

    def test_law_limit_next_to_an_exact_sweep_can_cross_a_limit_or_leave_support(self):
        request = dict(temperatures_c=["36", "33"], frequencies_hz=["1"], storage_grid=["30000", "95100"])
        answer = check(**request, continuous=True)
        for key in ("grid", "arbitrary_times"):
            self.assertEqual(answer[key]["decision"], "inside")
            region = answer["continuous"][key]
            self.assertEqual(region["decision"], "unresolved")
            self.assertNotIn("counterexample", region)
            self.assertGreater(F(region["storage_Pa"][1]), 95100)
        # Both requested points fit. The one-sided limit at the recorded
        # isotherm can require a reduced frequency just above 4 Hz.
        at_edge = dict(request, frequencies_hz=["4"], storage_grid=["0", "200000"])
        self.assertEqual(check(**at_edge)["grid"]["decision"], "inside")
        with self.assertRaises(Refused) as exc:
            check(**at_edge, continuous=True)
        self.assertEqual(exc.exception.code, multi["module"]["BAND"])
        self.assertIn("33 to 36 °C", str(exc.exception))
        self.assertIn("wlf", str(exc.exception))

    def test_one_sweep_needs_no_temperature_law_but_a_frequency_gap_still_matters(self):
        one = dict(temperatures_c=["33"], frequencies_hz=["2", "0.5"], laws=None, continuous=True)
        doc = check(**one)
        self.assertEqual(doc["continuous"]["grid"]["storage_Pa"], ["44000", "146000"])
        touch = check(**one, storage_grid=["0", "146000"])
        for key in ("grid", "arbitrary_times"):
            self.assertEqual(touch["continuous"][key]["decision"], "unresolved")
        # Plant two disjoint reduced ranges in an otherwise usable master.
        # Both individual ends still work but no connected band covers them.
        master = analyze(FOAM, **(FIT | GRID | one))
        for alt in master["alternatives"]:
            alt["reduced_bands_rad_s"] = [["1/2", "7/8"], ["9/8", "2"]]
        forecast = runpy.run_path(str(HERE / "dma_prediction.py"))
        cells = master["storage_grid"]["cells"]
        for cell in cells:
            _, pending = forecast["prepare_query"](master, (F(cell["temperature_K"]), None, None),
                                                    None, dma, lab=cell)
            self.assertTrue(pending)
        with self.assertRaises(Refused) as exc:
            study["continuous_plans"](master, cells, None, None, dma, forecast)
        self.assertEqual(exc.exception.code, forecast["BAND"])

    def test_angular_clock_and_temperature_scale_enclose_all_direct_projections(self):
        options = dict(omega=None, target=None, laws=["0.001", "5"], storage_grid=["0", "11000000"],
                       unlisted_times=True)
        window = multi["check"](**options, temperatures_c=["33", "25"], frequencies_hz=["0.2", "0.15"],
                                continuous=True)["storage_grid"]["continuous"]
        grid = multi["check"](**options, temperatures_c=["25", "26", "28", "30", "31", "33"],
                              frequencies_hz=["0.15", "0.17", "0.19", "0.2"])["storage_grid"]
        self.assertEqual(list(map(F, window["sections"][0]["b_T"])), [1, F("306.15")/F("298.15")])
        for key in ("grid", "arbitrary_times"):
            low, high = map(F, window[key]["storage_Pa"])
            self.assertTrue(3658212 < low < 3658213 and 6695247 < high < 6695248)
            for cell in grid["cells"]:
                a, b = map(F, cell[key]["storage_Pa"])
                self.assertTrue(low <= a <= b <= high)

    def test_a_disputed_law_on_one_retained_master_refuses_the_continuum(self):
        files = [multi["oracle"]["export_rows"]("0.5,2.6,3,3.4,3.8", "2,8,8.4,3.4,3.8", temperature=t)
                 for t in ("18", "33", "48")]
        opts = dict(FIT, factors=multi["TIED"]["factors"], storage_grid=["4700000", "6300000"],
                    temperatures_c=["18", "48"], frequencies_hz=["0.95", "1.05"])
        self.assertEqual(len(analyze(files, **opts)["alternatives"]), 9)
        with self.assertRaises(Refused) as exc:
            analyze(files, **opts, continuous=True)
        self.assertEqual(exc.exception.code, multi["module"]["TTS"])
        self.assertIn("shift vector", str(exc.exception))
        opts.update(temperatures_c=["30", "36"], laws=["0.025", "5"])
        doc = analyze(files, **opts, continuous=True)
        self.assertEqual(len(doc["alternatives"]), 9)
        window = doc["storage_grid"]["continuous"]["grid"]
        low, high = map(F, window["storage_Pa"])
        self.assertTrue(4749459 < low < 4749460 and 6227962 < high < 6227963)
        self.assertEqual(window["decision"], "inside")

    def test_temperature_shifts_need_laws_and_all_density_bounds(self):
        with self.assertRaisesRegex(Refused, "laws"):
            check(temperatures_c=["18", "48"], continuous=True, laws=None)
        temps = list(map(F, ("291.15", "306.15", "321.15")))
        d = [dma["unit_value"](temps[0]*temps[1]*temps[2]/(100*t)) for t in temps]
        opts = dict(continuous=True, vertical="rho_t", density=d, temperatures_c=["36", "30"],
                    grid_density=["950", "950"], frequencies_hz=["1"], storage_grid=["62000", "125000"])
        for bad in (None, ["870", "0"], ["980", "900"], ["950", "1000"], ["870", "949"]):
            with self.assertRaises(Refused):
                check(**opts, density_band=bad)
        narrow = check(**opts, density_band=["870", "1000"])
        wide = check(**opts, density_band=["600", "1250"])
        self.assertEqual(narrow["cells"], wide["cells"])
        for key in ("grid", "arbitrary_times"):
            self.assertEqual(narrow["continuous"][key]["decision"], "inside")
            self.assertEqual(wide["continuous"][key]["decision"], "unresolved")
        strips = narrow["continuous"]["sections"]
        self.assertEqual([s["temperature_C"] for s in strips], [["30", "33"], ["33", "36"], ["33", "33"]])
        self.assertEqual(strips[-1]["b_T"], ["1", "1"])
        self.assertEqual(F(strips[0]["b_T"][0]), F("303.15")*870/(F("306.15")*F(d[1])))
        for other in (dict(continuous=True), dict(continuous=False), opts | dict(temperatures_c=["33"],
                                                                                 grid_density=None)):
            with self.assertRaisesRegex(Refused, "density-band"):
                check(**other, density_band=["870", "1030"])


class WholeSpectrum(unittest.TestCase):
    def test_single_mode_against_vertices_on_noisy_exact_and_degenerate_boxes(self):
        rng = Random(6421)
        for i in range(48):
            tau = F(rng.randrange(1, 9), rng.randrange(1, 11))
            weights = (F(0 if i%4 == 0 else rng.randrange(50)), F(0 if i%5 == 0 else rng.randrange(60)))
            rows = []
            for j, w in enumerate(map(F, (1, 3, 3, 5))):
                s, l = multi["direct"](w, [tau], weights)
                a = F(0 if i%3 == 0 or j == 1 else rng.randrange(15))
                b = F(0 if i%3 == 0 or j == 2 else rng.randrange(14))
                rows.append((w, max(F(0), s-a), s+a, max(F(0), l-b), l+b))
            raw = ("header\n" + "\n".join("a,b,c,d,e,f," + ",".join(map(str, r)) for r in rows)).encode()
            windows = [[(F(1), F(3))], [(F(2), F(4))], [(F(3), F(3)), (F(5), F(5))]]
            bounds = study["master_limits"](rows, windows, [tau], dma, iter(range(1500)))
            for (low, high), window in zip(bounds, windows, strict=True):
                for selector, edge, answer in ((min, window[0][0], low), (max, window[-1][1], high)):
                    oracle = multi["vertices"](raw, [tau], edge)
                    self.assertEqual(answer, selector(s for s, _ in oracle))

    def test_multiple_modes_and_angular_axis_use_the_original_coverage(self):
        opts = dict(omega=None, target=None, laws=["0.001", "5"])
        settings = dict(storage_grid=["0", "11000000"], temperatures_c=["25", "33"],
                        frequencies_hz=["0.15", "0.2"], unlisted_times=True)
        result = multi["check"](**opts, **settings)
        for cell in result["storage_grid"]["cells"]:
            point = list(map(dma["unit_value"], (cell["temperature_C"], cell["frequency_Hz"])))
            single = multi["check"](**opts, at_hz=point, unlisted_times=True)["prediction"]
            self.assertEqual(cell["grid"]["storage_Pa"], single["storage_Pa"])
            self.assertEqual(cell["arbitrary_times"]["storage_Pa"], single["arbitrary_times"]["storage_Pa"])
        for unsupported in ("0.1", "1"):
            with self.assertRaises(Refused) as ctx:
                multi["check"](**opts, **(settings | dict(frequencies_hz=["0.15", unsupported])))
            self.assertEqual(ctx.exception.code, multi["module"]["BAND"])
            if unsupported == "0.1":
                self.assertIn("33 °C and 0.1 Hz", str(ctx.exception))

    def test_64_shift_histories_and_all_48_readings_under_original_pivot_limit(self):
        raws = []
        for i, temp in enumerate(("280", "300", "320"), 1):
            lines = [multi["oracle"]["HEADER"].decode()]
            for j in range(1, 17):
                w = f"{1250000*j+i:08d}"
                freq = w[0]+"."+w[1:]
                s, l = multi["direct"](F(freq), [F(1)], [F(1000000), F(9000000)])
                lines.append(f"F,synthetic,tension,{temp},0.001,0.002,{freq},"
                             f"{int(s)-2000},{int(s)+2001},{int(l)-2000},{int(l)+2001}")
            raws.append(("\n".join(lines)+"\n").encode())
        factors = ["0.99997", "0.99998", "0.99999", "1", "1.00001", "1.00002", "1.00003", "1.00004"]
        opts = dict(reference="300", vertical="none", factors=factors, laws=["0.01", "5"],
                    storage_grid=["1000000", "7500000"], temperatures_c=["15", "25", "35"],
                    frequencies_hz=["0.05", "0.1", "0.2"], tau=["1"], omega=None, target=None)
        answer = multi["check"](raws, **opts, pivots=1500)
        self.assertEqual(len(answer["alternatives"]), 64)
        self.assertTrue(all(len(a["master"]) == 48 for a in answer["alternatives"]))
        grid = answer["storage_grid"]
        self.assertEqual(len(grid["cells"]), 9)
        self.assertEqual(grid["grid"]["decision"], "inside")
        for row in grid["cells"]:
            # a_T = 1 at every temperature is among the allowed assignments.
            floor, ceiling = map(F, row["grid"]["storage_Pa"])
            for turn in multi["oracle"]["cycle_bounds"]():
                s, _ = multi["direct"](turn*F(row["frequency_Hz"]), [F(1)], [F(1000000), F(9000000)])
                self.assertTrue(floor <= s <= ceiling)
        with self.assertRaises(Refused) as ctx:
            multi["check"](raws, **opts, pivots=10)
        self.assertEqual(ctx.exception.code, dma["BUDGET"])


if __name__ == "__main__":
    unittest.main()
