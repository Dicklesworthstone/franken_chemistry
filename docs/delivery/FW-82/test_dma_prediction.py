"""Independent controls for an unmeasured, in-window DMA reading."""
from decimal import Context, Decimal, localcontext
from fractions import Fraction as F
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
p = runpy.run_path(str(HERE / "dma_prediction.py"))
multi = runpy.run_path(str(HERE / "test_superpose.py"))
law = runpy.run_path(str(HERE / "test_shift_laws.py"))
check, direct = multi["check"], multi["direct"]
laws = law["laws"]
QUERY = ["305.60375", "1.41421356"]
OPTS = dict(reference="300", factors=["10000", "1", "0.001"], tau=["1"], laws=["0", "5"])


def synthetic(temp, rates, vertical):
    """Generate readings with one-mode dynamics and integer-Pa reporting intervals."""
    power = F(-12*(temp-300), temp-240)
    assert power.denominator == 1
    shift = F(10)**int(power)
    scale = F(temp, 300) if vertical else F(1)
    rows = [multi["oracle"]["HEADER"].decode()]
    for w in rates:
        s, l = direct(F(w)*shift, [F(1)], [F(1000000), F(9000000)])
        rows.append(f"GF-01,synthetic,tension,{temp},0.001,0.002,{w},"
                    f"{s*scale//1},{-(-s*scale//1)},{l*scale//1},{-(-l*scale//1)}")
    return "\n".join(rows).encode()


def training(vertical):
    return [synthetic(285, ["0.00005", "0.0001", "0.0002"], vertical),
            synthetic(300, ["0.5", "1", "2"], vertical), synthetic(320, ["500", "1000", "2000"], vertical)]


class Predictions(unittest.TestCase):
    def test_forecast_then_reveal_fourth_sweep(self):
        for vertical, s, l in [("none", 5500000, 4500000), ("t", 5720000, 4680000)]:
            raw = training(vertical == "t")
            args = OPTS | dict(vertical=vertical)
            result = check(raw, **args, predict=["312", "100"])
            forecast = result["prediction"]
            self.assertEqual(forecast["claim_class"], "Estimated")
            self.assertFalse(forecast["admitted"])
            self.assertEqual(forecast["grants"], [])
            self.assertNotIn("target", forecast)
            self.assertEqual(forecast["storage_Pa"], [str(s)]*2)
            self.assertEqual(forecast["loss_Pa"], [str(l)]*2)
            wlf = forecast["alternatives"][0]["families"]["wlf"]
            self.assertEqual(wlf["log10_a_T"], ["-2"]*2)
            self.assertEqual(wlf["reduced_omega_rad_s"], ["1"]*2)
            measured = raw + [synthetic(312, ["50", "100", "200"], vertical == "t")]
            observed = check(measured, **(args | dict(factors=["10000", "0.01", "0.001"])),
                             temperature="312", omega="100")
            self.assertEqual(observed["tested"], 27)
            self.assertEqual(len(observed["alternatives"]), 1)
            for key in ("storage_Pa", "loss_Pa"):
                self.assertEqual(forecast[key], observed[key])
            for w, status in [("50", "Estimated"), ("200", "Estimated"), ("201", "Refused")]:
                a = check(raw, **args, predict=["312", w])
                self.assertEqual(a["prediction"]["claim_class"], status)
                if status == "Refused":
                    self.assertEqual(a["prediction"]["code"], p["BAND"])
                self.assertEqual(a["storage_Pa"], ["5500000"]*2)

    def test_unbounded_coefficient_family_still_bounds_the_peak(self):
        a = check(laws=["0.001", "5"], predict=QUERY)
        self.assertIsNone(a["alternatives"][0]["laws"]["wlf"]["c2_outer_K"][1])
        out = a["prediction"]
        slo, shi = map(F, out["storage_Pa"])
        llo, lhi = map(F, out["loss_Pa"])
        self.assertTrue(0 < shi-slo < 40000)
        self.assertTrue(0 < lhi-llo < 500)
        self.assertEqual(lhi, 4612500)
        left, right = map(F, out["alternatives"][0]["families"]["wlf"]["reduced_omega_rad_s"])
        self.assertTrue(left < 1 < right)
        for w in [left, right]:
            self.assertLess(F(41, 40)*direct(w, [F(1)], [F(1000000), F(9000000)])[1], lhi)

    def test_density_must_be_for_the_new_temperature(self):
        kwargs = dict(laws=["0.001", "5"], predict=QUERY)
        plain = check(**kwargs)["prediction"]
        dense = check(**kwargs, vertical="rho_t", density=["994"]*3, predict_density="1491")["prediction"]
        for key in ("storage_Pa", "loss_Pa"):
            self.assertEqual(list(map(F, dense[key])), [F(3, 2)*F(x) for x in plain[key]])
        self.assertEqual(dense["density_kg_m3"], "1491")
        for params in [dict(predict=QUERY), dict(predict_density="1"), kwargs | dict(predict_density="1"),
                       kwargs | dict(vertical="rho_t", density=["994"]*3),
                       kwargs | dict(vertical="rho_t", density=["1"]*3, predict_density="0"),
                       kwargs | dict(predict=["300"]), kwargs | dict(predict=["300", "0"])]:
            with self.assertRaises(multi["Refused"]):
                check(**params)

    def test_never_drop_a_history_when_a_law_or_a_band_fails(self):
        for t in ("281", "298.15", "313.0575", "324"):
            a = check(predict=[t, "1"], laws=["0.02", "5"])
            self.assertEqual(a["prediction"]["code"], "FCHEM-PROT-OUT-OF-BOX")
        for tol in ("0", "0.001"):
            a = check(multi["WIDE"], **multi["TIED"], predict=["290", "1"], laws=[tol, "5"])
            self.assertEqual(len(a["alternatives"]), 9)
            self.assertEqual(a["prediction"]["code"], p["TTS"])
            self.assertNotIn("storage_Pa", a["prediction"])
        a = check(laws=["0", "5"], predict=QUERY)
        self.assertIn("unresolved", a["prediction"]["reason"])
        a = check(laws=["50", "5"], predict=QUERY)
        self.assertEqual(a["prediction"]["code"], p["BAND"])
        self.assertTrue(p["covered"](2, 8, [(5, 9), (2, 5)]))
        self.assertFalse(p["covered"](2, 8, [(5, 9), (2, F("4.999999999999"))]))

    def test_all_nine_spectra_and_laws_against_independent_feasible_weights(self):
        args = dict(laws=["0.03", "5"], predict=["290", "1"])
        a = check(multi["WIDE"], **multi["TIED"], **args)
        predictions = a["prediction"]["alternatives"]
        self.assertEqual(len(predictions), 9)
        for alt, bounds in zip(a["alternatives"], predictions, strict=True):
            self.assertEqual(alt["a_T"], bounds["a_T"])
            self.assertEqual(set(bounds["families"]), {"constant", "arrhenius", "wlf"})
            virtual = ["header"]
            for row in alt["master"]:
                line = ["0"]*6 + [row["omega_rad_s"], *row["storage_Pa"], *row["loss_Pa"]]
                virtual.append(",".join(line))
            table = "\n".join(virtual).encode()
            # At w=1 the imaginary component is half the Maxwell weight.
            points = set(multi["oracle"]["vertices"](table, [F(1)], F(1)))
            weights = [(s-l, 2*l) for s, l in points]
            self.assertTrue(weights)
            values = []
            for family in bounds["families"].values():
                low, high = map(F, family["reduced_omega_rad_s"])
                rates = (low, high, min(high, max(low, F(1))))
                values.extend(direct(w, [F(1)], v) for w in rates for v in weights)
            for key, column in zip(("storage_Pa", "loss_Pa"), zip(*values, strict=True), strict=True):
                self.assertEqual([min(column), max(column)], list(map(F, bounds[key])))
        for key in ("storage_Pa", "loss_Pa"):
            ends = [F(v) for b in predictions for v in b[key]]
            self.assertEqual([min(ends), max(ends)], list(map(F, a["prediction"][key])))


class Bounds(unittest.TestCase):
    def test_outward_powers_crossing_decimal_boundaries(self):
        for exponent in [F(0), F(-40), F(40), F(1, 7), F(-2, 9), F(-7, 10**18), F(1, 10**55),
                         F("39.999999999999"), F("-39.999999999999")]:
            low, high = p["exponential"](exponent)
            with localcontext(Context(prec=132)):
                power = Decimal(exponent.numerator)/Decimal(exponent.denominator)
                direct_power = F(Decimal(10)**power)
            self.assertLessEqual(low, direct_power)
            self.assertLessEqual(direct_power, high)
            self.assertEqual(low == high, exponent.denominator == 1)

    def test_envelope_extrema_against_polygon_vertices_and_recession_slopes(self):
        rng = Random(548)
        total = unbounded = 0
        for _ in range(160):
            ts = list(map(F, sorted(rng.sample([260, 289, 294, 309, 322, 360], rng.randint(2, 5))+[300])))
            logs = [F(0) if t == 300 else F(rng.randrange(4))*(1 if t < 300 else -1) for t in ts]
            shifts = [F(10)**int(y) for y in logs]
            gap, tol = F(rng.randint(1, 25)), F(rng.randint(1, 8), 3)
            vertices = list(law["vertices"](list(zip(ts, logs, strict=True)), tol, gap))
            if not vertices:
                continue
            fitted = laws["diagnose"](ts, shifts, F(300), tol, gap)["wlf"]
            domain = [None if z is None else F(z) for z in fitted["c2_outer_K"]]
            t = (ts[0]+ts[-1])/2
            if t == 300:
                t += 1
            delta = t-300
            expected = [-x*delta/(z+delta) for x, z in vertices]
            zero_ok = all(abs(y) <= tol for y in logs)
            if zero_ok:
                expected.append(F(0))
            if any(z == 10**7 for x, z in vertices):
                unbounded += 1
                # At infinity a limiting C1/C2 is admissible precisely
                # when a line through the reference meets all log boxes.
                for t0, y0 in zip(ts, logs, strict=True):
                    if t0 != 300:
                        for y in (y0-tol, y0+tol):
                            k = y/(300-t0)
                            if k >= 0 and all(abs(k*(300-u)-v) <= tol for u, v in zip(ts, logs, strict=True)):
                                expected.append(-k*delta)
            coords = laws["coordinates"](ts, shifts, F(300))[2]
            self.assertEqual(laws["wlf_envelope"](coords, domain, tol, delta), (min(expected), max(expected)))
            total += 1
        self.assertGreater(total, 40)
        self.assertTrue(10 < unbounded < total)

    def test_two_loss_peaks_between_disjoint_bands_and_mixed_spectra(self):
        dma = multi["module"]["dma"]
        times = [F("0.1"), F(1), F(10)]
        bands = [(F("0.09"), F("0.2")), (F(8), F(11))]
        lo, hi, left, right = dma["frequency_objectives"](bands, times)
        self.assertEqual(right[1:], (F(1, 2), F(5, 26), F(1, 2)))
        # Neither 1 rad/s nor the loss peak for the 1 s mode is in support.
        self.assertLess(right[2], F(1, 2))
        rng = Random(25)
        for _ in range(48):
            spectrum = [F(rng.randrange(10**6)) for _ in range(4)]
            def value(row):
                return sum(a*b for a, b in zip(row, spectrum, strict=True))
            for a, b in bands:
                for j in range(11):
                    s, l = direct(a+(b-a)*j/10, times, spectrum)
                    self.assertTrue(value(lo) <= s <= value(hi))
                    self.assertTrue(value(left) <= l <= value(right))

    def test_budget_is_shared_with_the_measured_question(self):
        args = dict(laws=["0.001", "5"])
        # Locate the smallest real budget for the original question.
        lo, used = 0, multi["module"]["dma"]["PIVOTS"]
        while lo+1 < used:
            mid = (lo+used)//2
            try:
                check(**args, pivots=mid)
            except multi["Refused"] as exc:
                self.assertEqual(exc.code, "FCHEM-RUNG-BUDGET")
                lo = mid
            else:
                used = mid
        check(**args, pivots=used)
        with self.assertRaises(multi["Refused"]) as ctx:
            check(**args, predict=QUERY, pivots=used)
        self.assertEqual(ctx.exception.code, "FCHEM-RUNG-BUDGET")
        with self.assertRaises(multi["Refused"]) as ctx:
            check(**args, predict_hold=["305.60375", "0.7071", "4400000"], pivots=used)
        self.assertEqual(ctx.exception.code, "FCHEM-RUNG-BUDGET")

    def test_cli_stdin_and_off_band_exit(self):
        def run(args, status):
            cmd = [sys.executable, "-IB", "-Werror", HERE/"superpose.py", "-", *multi["FILES"][1:],
                   "--reference", "298.15", "--vertical", "t", "--glass-events", "1", "--first-order", "none",
                   "--factors", "0.5", "1", "2", "--omega", "1", "--tau", "0.1", "1", "10",
                   "--target", "5500000", "4500000", *args]
            r = subprocess.run(cmd, input=multi["RAWS"][0], capture_output=True, timeout=60)
            self.assertEqual(r.returncode, status, r.stderr)
            self.assertNotIn(b"Traceback", r.stderr)
            return r.stdout
        opts = ["--laws", "0.001", "5", "--predict"]
        self.assertIn(b"Predicted reading", run(opts+QUERY, 0))
        self.assertEqual(json.loads(run(opts+QUERY+["--json"], 0)), check(laws=["0.001", "5"], predict=QUERY))
        refused = json.loads(run(opts+["300", "55", "--json"], 2))
        self.assertEqual(refused["prediction"]["code"], p["BAND"])
        self.assertEqual(refused["target"]["satisfying_spectra"], "all")
        hold = ["305.60375", "0.7071", "4400000"]
        held = [*opts[:3], "--predict-hold", *hold]
        self.assertIn(b"Unlisted modes allowed", run(held, 0))
        self.assertEqual(json.loads(run(held+["--json"], 0)), check(laws=["0.001", "5"], predict_hold=hold))
        combined = json.loads(run(held+["--pair-bounds", "--json"], 0))
        self.assertEqual(combined, check(laws=["0.001", "5"], predict_hold=hold, pair_bounds=True))
        self.assertIn(b"paired storage and loss", run(held+["--pair-bounds"], 0))
        self.assertIn(b"--pair-bounds", run(["--help"], 0))
        unsupported = json.loads(run([*held[:5], "100", "1", "--json"], 2))
        self.assertEqual(unsupported["prediction"]["code"], p["BAND"])
        self.assertIn("alternatives", unsupported)
        for bad in [held+["--predict", *QUERY], held+["--predict-hold", *hold], opts+QUERY+["--pair-bounds"],
                    ["--predict", *QUERY], ["--predict-density", "990"], opts+QUERY+["--predict", *QUERY]]:
            self.assertEqual(json.loads(run(bad+["--json"], 2))["claim_class"], "Refused")


class LabRequests(unittest.TestCase):
    def ask(self, temp, hz, raw=multi["RAWS"], **opts):
        return check(raw, **(dict(target=None, omega=None, at_hz=[temp, hz]) | opts))

    def check_mode(self, prediction, factor, scale):
        self.assertEqual(prediction["claim_class"], "Estimated")
        self.assertFalse(prediction["admitted"])
        self.assertEqual(prediction["grants"], [])
        self.assertEqual(F(prediction["b_T"]), scale)
        for rate in multi["oracle"]["cycle_bounds"]():
            w = F(prediction["frequency_Hz"])*rate*factor
            exact = direct(w, [F(1)], [1000000*scale, 9000000*scale])
            for key, value in zip(("storage_Pa", "loss_Pa"), exact, strict=True):
                lo, hi = map(F, prediction[key])
                self.assertLessEqual(lo, value)
                self.assertLessEqual(value, hi)
                self.assertLess(hi-lo, 1)

    def test_33_C_one_Hz_on_a_supported_master_and_an_isolated_sweep(self):
        raw = [multi["oracle"]["wide_sweep"](t) for t in ("320", "300", "285")]
        opts = dict(reference="300", vertical="none", factors=["1"], tau=["1"], laws=["0", "5"])
        answer = self.ask("33", "1", raw, **opts)
        result = answer["prediction"]
        self.check_mode(result, F(1), F(1))
        self.assertFalse(result["recorded_temperature"])
        self.assertEqual(set(result["alternatives"][0]["families"]), {"constant"})
        self.assertNotIn("omega_rad_s", answer)
        self.assertNotIn("temperature_K", answer)
        self.assertNotIn("target", answer)
        for change, code in [(dict(glass_events="2"), "FCHEM-PROT-TWO-TG"),
                             (dict(first_order=["305:306"]), p["TTS"])]:
            with self.assertRaises(multi["Refused"]) as ctx:
                self.ask("33", "1", raw, **opts, **change)
            self.assertEqual(ctx.exception.code, code)
            self.assertIn("dma.py", ctx.exception.action)
        # A local fit remains available at its own temperature only.
        dma = multi["module"]["dma"]
        alone = dma["analyze"](raw[1], None, ["1"], at_hz=["26.85", "1"])
        for key in ("storage_Pa", "loss_Pa"):
            self.assertEqual(result[key], alone[key])
        with self.assertRaises(multi["Refused"]) as ctx:
            dma["analyze"](raw[1], None, ["1"], at_hz=["33", "1"])
        self.assertEqual(ctx.exception.code, dma["OUTSIDE"])
        with self.assertRaises(multi["Refused"]) as ctx:
            self.ask("33", "1", raw, **opts, pivots=0)
        self.assertEqual(ctx.exception.code, dma["BUDGET"])

    def test_recorded_shift_uses_its_own_density_even_if_files_are_unsorted(self):
        cold, ref, hot = multi["RAWS"]
        rows = hot.decode().splitlines()
        for i in range(1, len(rows)):
            fields = rows[i].split(",")
            rows[i] = ",".join(fields[:7]+[str(int(x)*3//2) for x in fields[7:]])
        raw = [("\n".join(rows)+"\n").encode(), cold, ref]
        opts = dict(vertical="rho_t", density=["1491", "994", "994"])
        result = self.ask("39.9075", "0.4", raw, **opts)["prediction"]
        self.check_mode(result, F(1, 2), F(21, 20)*F(3, 2))
        self.assertTrue(result["recorded_temperature"])
        self.assertEqual(result["density_kg_m3"], "1491")
        alt, = result["alternatives"]
        self.assertNotIn("families", alt)
        self.assertEqual(list(map(F, alt["reduced_omega_rad_s"])),
                         [F(w)/2 for w in result["omega_bounds_rad_s"]])
        with self.assertRaises(multi["Refused"]):
            self.ask("39.9075", "0.4", raw, **opts, predict_density="994")

    def test_new_density_and_nontrivial_shift_apply_to_both_hz_endpoints(self):
        opts = OPTS | dict(vertical="rho_t", density=["994"]*3, predict_density="1491")
        result = self.ask("38.85", "18", training(True), **opts)["prediction"]
        self.check_mode(result, F(1, 100), F(312, 300)*F(3, 2))
        wlf = result["alternatives"][0]["families"]["wlf"]
        self.assertEqual(list(map(F, wlf["reduced_omega_rad_s"])),
                         [F(w)/100 for w in result["omega_bounds_rad_s"]])

    def test_every_compatible_shift_needs_coverage_including_interior_gaps(self):
        opts = multi["TIED"] | dict(target=None, temperature=None)
        ok = self.ask("39.9075", "0.31", multi["WIDE"], **opts)
        self.assertEqual(len(ok["prediction"]["alternatives"]), 9)
        edge = self.ask("39.9075", "0.32", multi["WIDE"], **opts)
        self.assertEqual(len(edge["alternatives"]), 9)
        self.assertEqual(edge["prediction"]["code"], p["BAND"])
        self.assertNotIn("storage_Pa", edge["prediction"])
        # A hole inside the tiny 2π interval cannot be spanned by rounding.
        lo, hi = map(F, ok["prediction"]["alternatives"][0]["reduced_omega_rad_s"])
        ok["alternatives"][0]["reduced_bands_rad_s"] = [["0.1", str(lo)], [str(hi), "10"]]
        dma = multi["module"]["dma"]
        query = dma["lab_query"](["39.9075", "0.31"])
        fail = p["predict"](ok, (F("313.0575"), None, None), None, dma, iter(()), lab=query)
        self.assertEqual(fail["code"], p["BAND"])

    def test_no_mixed_queries_or_undeclared_laws(self):
        for t in ("0", "44"):
            with self.assertRaises(multi["Refused"]) as ctx:
                self.ask(t, "0.2")
            self.assertEqual(ctx.exception.code, "FCHEM-PROT-OUT-OF-BOX")
        for extra in (dict(omega="1"), dict(temperature="298.15"), dict(target=["1", "2"]),
                      dict(predict=QUERY), dict(predict_hold=["312", "1", "1"]), dict(pair_bounds=True),
                      dict(predict_density="994"), dict(vertical="rho_t", density=["994"]*3),
                      dict(laws=None)):
            with self.assertRaises(multi["Refused"]):
                self.ask("33", "1", **(dict(laws=["0.001", "5"]) | extra))

    def test_1_Hz_refuses_the_same_band_where_1_rad_s_passes(self):
        flags = ["0.001", "5"]
        self.assertEqual(check(laws=flags, predict=["306.15", "1"])["prediction"]["claim_class"], "Estimated")
        cmd = [sys.executable, "-IB", "-Werror", HERE/"superpose.py", "-", *multi["FILES"][1:],
               "--reference", "298.15", "--vertical", "t", "--glass-events", "1", "--first-order", "none",
               "--factors", "0.5", "1", "2", "--tau", "0.1", "1", "10", "--laws", *flags, "--at-hz", "33"]
        def run(hz, *args, code=0):
            r = subprocess.run([*cmd, hz, *args], input=multi["RAWS"][0], capture_output=True, timeout=60)
            self.assertEqual(r.returncode, code, r.stderr)
            return r.stdout.decode()
        text = run("0.2")
        for item in ("E′ storage", "E″ loss", "33 °C", "306.15 K", "0.2 Hz"):
            self.assertIn(item, text)
        self.assertEqual(json.loads(run("0.2", "--json")), self.ask("33", "0.2", laws=flags))
        failure = json.loads(run("1", "--json", code=2))
        self.assertNotIn("storage_Pa", failure)
        self.assertEqual(failure["claim_class"], "Refused")
        self.assertEqual(failure["code"], p["BAND"])
        self.assertTrue(failure["alternatives"])
        result = failure["prediction"]
        self.assertEqual(result["code"], p["BAND"])
        self.assertEqual(result["frequency_Hz"], "1")
        self.assertNotIn("loss_Pa", result)
        self.assertTrue(result["next_actions"])


class CyclicStep(unittest.TestCase):
    def test_decimal_decay_at_both_law_endpoints_and_seconds_after_reduction(self):
        def forecast(duration):
            return multi["instrument"](at_hz=None, predict_hold=["313.65", duration, "3000000"],
                                       laws=["0.001", "5"], pair_bounds=True)

        report = forecast("0.1")
        q = report["prediction"]
        self.assertEqual(q["seconds"], "1/10")
        self.assertFalse(q["admitted"])
        self.assertEqual(q["product_verdict"], "Indeterminate")
        self.assertEqual(q["single_reading"]["decision"], "unresolved")
        alt = q["alternatives"][0]
        self.assertEqual(alt["bound_frequencies_Hz"], [["1/2", "2"]]*2)
        family = alt["families"]["wlf"]
        for name in ("tau_s", "rad_s", "rad/s"):
            self.assertNotIn(name, json.dumps(report))
        with localcontext() as ctx:
            ctx.prec = 70
            turn = Decimal("6.28318530717958647692528676655900576839433879875021164194988918461563281")
            def dec(v):
                x = F(v)
                return Decimal(x.numerator) / Decimal(x.denominator)

            early, late = map(dec, alt["reduced_seconds"])
            self.assertTrue(Decimal("0.140") < early < Decimal("0.142") and early < late)
            a, b = map(dec, q["reciprocal_frequency_bounds_Hz"])
            self.assertTrue(a < 10/turn < b)
            lo, hi = map(dec, family["reduced_frequency_Hz"])
            for power in family["log10_a_T"]:
                shift = 10**dec(power)
                seconds = dec("0.1")/shift
                self.assertTrue(early <= seconds <= late)
                self.assertTrue(lo <= 1/(turn*seconds) <= hi)
                expected = 1000000 + 4000000*(-turn*seconds).exp()
                for key in ("grid", "arbitrary_times"):
                    self.assertEqual(q[key]["decision"], "all_below")
                    s, t = map(dec, q[key]["relaxation_Pa"])
                    self.assertTrue(s <= expected <= t)
                    self.assertLess(t-s, 11000)
                    self.assertEqual(list(map(dec, q[key]["step_stress_Pa"])), [s/1000, t/1000])
        for seconds in ("0.01", "0.5"):
            bad = forecast(seconds)
            self.assertEqual(bad["claim_class"], "Refused")
            self.assertEqual(bad["code"], p["BAND"])
            self.assertIn("1/(2πt)", bad["next_actions"][0])
            self.assertNotIn("grid", bad["prediction"])

    def test_exact_factor_one_hundred_and_density_scaling_around_both_band_edges(self):
        # Same WLF example as training(), now with a 1 Hz peak and constant rho*T on the input sweeps.
        def export(temp, low, high):
            return multi["oracle"]["export_rows"](f"{low},1.8,1.8,1.6,1.6", f"{high},4.2,4.2,1.6,1.6",
                                                 temperature=temp)
        raws = [export("11.85", "0.00005", "0.0002"), export("26.85", "0.5", "2"), export("46.85", "500", "2000")]

        def ask(seconds):
            return multi["instrument"](raws, at_hz=None, reference="300", factors=OPTS["factors"], peaks_hz=["1"],
                                       vertical="rho_t", density=["3200", "3040", "2850"], predict_density="1520",
                                       laws=["0", "5"], predict_hold=["312", seconds, "1600000"], pair_bounds=True)

        result = ask("0.001")["prediction"]
        self.assertEqual(result["b_T"], "13/25")
        self.assertEqual(result["alternatives"][0]["reduced_seconds"], ["1/10"]*2)
        for field in ("grid", "arbitrary_times"):
            low, high = map(F, result[field]["relaxation_Pa"])
            self.assertTrue(1629655 < low <= high < 1629656)
            self.assertEqual(result[field]["decision"], "all_meet")
        for seconds in ("0.000795774716", "0.003183098861"):
            self.assertEqual(ask(seconds)["claim_class"], "Estimated")
        for seconds in ("0.000795774715", "0.003183098862"):
            self.assertEqual(ask(seconds)["code"], p["BAND"])

    def test_hold_without_an_unrelated_modulus_query(self):
        opts = dict(laws=["0.001", "5"], predict_hold=["305.60375", "0.7071", "4400000"], pair_bounds=True)
        self.assertEqual(check(**opts)["prediction"], check(omega=None, target=None, **opts)["prediction"])
        for bad in (dict(temperature="298.15"), dict(target=["1", "1"]), dict(unlisted_times=True),
                    dict(predict=QUERY), dict(laws=None), dict(pivots=0)):
            with self.assertRaises(multi["Refused"]):
                multi["instrument"](at_hz=None, **(opts | bad))

        def run(seconds, *flags, code=0):
            cmd = [sys.executable, "-IB", "-Werror", multi["SCRIPT"], *multi["STRIPS"], "--reference", "306.15",
                   "--vertical", "none", "--glass-events", "1", "--first-order", "none", "--factors", "0.5", "1", "2",
                   "--peaks-hz", "0.1", "1", "10", "--laws", "0.001", "5", "--predict-hold", "313.65", seconds,
                   "3000000", "--pair-bounds", *flags]
            proc = subprocess.run(cmd, timeout=60, capture_output=True)
            self.assertEqual(proc.returncode, code, proc.stderr)
            return proc.stdout.decode()

        self.assertIn("All below at the end", run("0.1"))
        self.assertEqual(json.loads(run("0.1", "--json"))["prediction"]["seconds"], "1/10")
        self.assertEqual(json.loads(run("1", "--json", code=2))["claim_class"], "Refused")


class HeldStep(unittest.TestCase):
    def test_step_at_fourth_temperature_against_exact_mode_and_two_different_floors(self):
        for vertical in [False, True]:
            raw = training(vertical)
            scale = F(26, 25) if vertical else F(1)
            def forecast(seconds, floor):
                return check(raw, **OPTS, vertical="t" if vertical else "none",
                             predict_hold=["312", seconds, floor])["prediction"]

            # At 312 K the WLF shift is 1/100. A one-second mode at the
            # reference therefore decays by exp(-1) in ten milliseconds.
            for seconds in ["0.005", "0.01", "0.02"]:
                h = forecast(seconds, "4400000")
                self.assertEqual(h["claim_class"], "Estimated")
                self.assertEqual(h["grants"], [])
                self.assertFalse(h["admitted"])
                self.assertEqual(h["alternatives"][0]["reduced_seconds"], [str(F(seconds)*100)]*2)
                with localcontext(Context(prec=75)):
                    g = scale * (1000000 + 9000000 * F((-100*Decimal(seconds)).exp()))
                for key in ("arbitrary_times", "grid"):
                    lo, hi = map(F, h[key]["relaxation_Pa"])
                    self.assertLessEqual(lo, g)
                    self.assertGreaterEqual(hi, g)
                    self.assertEqual(list(map(F, h[key]["step_stress_Pa"])), [lo/1000, hi/1000])
                    if key == "grid":
                        self.assertLess(hi-lo, F(1, 10**25))
                if seconds == "0.01":
                    self.assertEqual(h["grid"]["decision"], "all_meet" if vertical else "all_below")
                    self.assertEqual(h["arbitrary_times"]["decision"], "unresolved")
                    self.assertEqual(list(map(F, h["arbitrary_times"]["relaxation_Pa"])),
                                     [scale*1000000, scale*5500000])
            self.assertEqual(forecast("0.01", "1000000")["arbitrary_times"]["decision"], "all_meet")
            self.assertEqual(forecast("0.01", "6000000")["arbitrary_times"]["decision"], "all_below")
            for sec in ("0.004", "0.020000000001"):
                self.assertEqual(forecast(sec, "0")["code"], p["BAND"])

    def test_two_frequencies_settle_the_hold_without_selecting_modal_times(self):
        for vertical in (False, True):
            raw = training(vertical)
            kwargs = dict(**OPTS, vertical="t" if vertical else "none", predict_hold=["312", "0.01", "4400000"])
            ordinary = check(raw, **kwargs)["prediction"]
            paired = check(raw, **kwargs, pair_bounds=True)["prediction"]
            self.assertEqual(paired["single_reading"], ordinary["arbitrary_times"])
            self.assertEqual(paired["single_reading"]["decision"], "unresolved")
            general = paired["arbitrary_times"]
            self.assertEqual(general["decision"], "all_meet" if vertical else "all_below")
            lo, hi = map(F, general["relaxation_Pa"])
            with localcontext(Context(prec=80)):
                g = (F("1.04") if vertical else F(1)) * (1000000+9000000*F(Decimal(-1).exp()))
            self.assertTrue(lo <= g <= hi)
            self.assertLess(hi-lo, F(1, 10**25))
            self.assertFalse(paired["admitted"])
            self.assertEqual(paired["grants"], [])
        refused = check(raw, **(kwargs | dict(predict_hold=["312", "0.004", "1"])), pair_bounds=True)
        self.assertEqual(refused["prediction"]["code"], p["BAND"])
        self.assertNotIn("arbitrary_times", refused["prediction"])

    def test_full_law_interval_and_density_are_used_for_both_pair_bounds(self):
        args = dict(laws=["0.001", "5"], predict_hold=["305.60375", "0.7071", "4400000"], pair_bounds=True)
        normal = check(**args)["prediction"]
        dense = check(**args, vertical="rho_t", density=["994"]*3, predict_density="1491")["prediction"]
        self.assertEqual(normal["single_reading"]["decision"], "unresolved")
        self.assertEqual(normal["arbitrary_times"]["decision"], "all_meet")
        for values in normal["alternatives"]:
            self.assertEqual(list(map(len, values["bound_frequencies_rad_s"])), [2, 2])
            early, late = map(F, values["reduced_seconds"])
            self.assertLess(early, late)
            with localcontext(Context(prec=75)):
                def step(t):
                    return F("1.025")*(1000000+9000000*F((-Decimal(t.numerator)/t.denominator).exp()))
                lo, hi = map(F, values["arbitrary_times_Pa"])
                self.assertTrue(0 <= step(late)-lo < F(1, 10**24))
                self.assertTrue(0 <= hi-step(early) < F(1, 10**24))
        for key in ("single_reading", "arbitrary_times", "grid"):
            self.assertEqual(list(map(F, dense[key]["relaxation_Pa"])),
                             [F(s)*F(3, 2) for s in normal[key]["relaxation_Pa"]])

    def test_unbounded_c2_and_vertical_density_use_the_same_time_range(self):
        args = dict(laws=["0.001", "5"], predict_hold=["305.60375", "0.7071", "4400000"])
        a = check(**args)
        self.assertIsNone(a["alternatives"][0]["laws"]["wlf"]["c2_outer_K"][1])
        hold = a["prediction"]
        self.assertEqual(hold["grid"]["decision"], "all_meet")
        self.assertEqual(hold["arbitrary_times"]["decision"], "unresolved")
        self.assertEqual(hold["reciprocal_duration_rad_s"], str(1/F("0.7071")))
        lo, hi = map(F, hold["grid"]["relaxation_Pa"])
        self.assertLess(4400000, lo)
        self.assertTrue(lo < 4420000 < hi < 4440000)
        dense = check(**args, vertical="rho_t", density=["994"]*3, predict_density="1491")["prediction"]
        self.assertEqual(dense["alternatives"][0]["families"], hold["alternatives"][0]["families"])
        for key in ("arbitrary_times", "grid"):
            self.assertEqual(list(map(F, dense[key]["relaxation_Pa"])),
                             [F(s)*F(3, 2) for s in hold[key]["relaxation_Pa"]])

    def test_no_shift_or_law_is_lost_at_the_hold(self):
        config = dict(predict_hold=["290", "1", "4500000"])
        a = check(multi["WIDE"], **multi["TIED"], laws=["0.03", "5"], **config)
        out = a["prediction"]
        self.assertEqual(len(out["alternatives"]), 9)
        paired = check(multi["WIDE"], **multi["TIED"], laws=["0.03", "5"], **config, pair_bounds=True)["prediction"]
        self.assertEqual(paired["single_reading"], out["arbitrary_times"])
        self.assertEqual([x["a_T"] for x in paired["alternatives"]], [x["a_T"] for x in out["alternatives"]])
        all_values = []
        for alt, item in zip(a["alternatives"], out["alternatives"], strict=True):
            self.assertEqual(item["a_T"], alt["a_T"])
            self.assertEqual(set(item["families"]), {"arrhenius", "wlf", "constant"})
            # Enumerate the vertices independently. For one mode at one rad/s
            # the weight is twice the loss and the spring is storage minus loss.
            lines = ["header"]
            for row in alt["master"]:
                lines.append(",".join(["0"]*6 + [row["omega_rad_s"], *row["storage_Pa"], *row["loss_Pa"]]))
            points = set(multi["oracle"]["vertices"]("\n".join(lines).encode(), [F(1)], F(1)))
            values = []
            for band in item["families"].values():
                for w in map(F, band["reduced_omega_rad_s"]):
                    with localcontext(Context(prec=75)):
                        decay = F((-Decimal(w.denominator)/Decimal(w.numerator)).exp())
                    values.extend(s-l+2*l*decay for s, l in points)
            self.assertTrue(values)
            self.assertLessEqual(F(item["arbitrary_times_Pa"][0]), min(values))
            self.assertGreaterEqual(F(item["arbitrary_times_Pa"][1]), max(values))
            all_values.extend(values)
        lower, upper = map(F, paired["arbitrary_times"]["relaxation_Pa"])
        self.assertTrue(lower <= min(all_values) <= max(all_values) <= upper)
        lo, hi = map(F, out["grid"]["relaxation_Pa"])
        self.assertTrue(0 <= min(all_values)-lo < F(1, 10**25))
        self.assertTrue(0 <= hi-max(all_values) < F(1, 10**25))
        denied = check(multi["WIDE"], **multi["TIED"], laws=["0.001", "5"], **config)
        self.assertEqual(len(denied["alternatives"]), 9)
        self.assertEqual(denied["prediction"]["code"], p["TTS"])
        self.assertNotIn("grid", denied["prediction"])

    def test_a_hole_inside_the_law_range_withholds_the_hold(self):
        record = check(laws=["0.001", "5"])
        # Both endpoints are covered. Leave a gap around a_T/t = 1
        # strictly inside the WLF interval at the midpoint temperature.
        record["alternatives"][0]["reduced_bands_rad_s"] = [["0.1", "0.99999"], ["1.00001", "10"]]
        result = p["predict"](record, (F("305.60375"), 1/F("0.7071"), None),
                              laws, multi["module"]["dma"], iter(()), hold_floor=F(0))
        self.assertEqual(result["code"], p["BAND"])
        self.assertIn("frequency coverage for wlf", result["reason"])
        self.assertNotIn("grid", result)

    def test_a_grid_cannot_exclude_an_unlisted_mode(self):
        a = check(multi["WIDE"], **multi["TIED"], laws=["0.03", "5"], predict_hold=["290", "1", "1"])
        alt = next(x for x in a["alternatives"] if list(map(F, x["a_T"])) == [1, 1, 1])
        lo, hi = map(F, a["prediction"]["arbitrary_times"]["relaxation_Pa"])
        tested = 0
        for tau in (F(1, 10**15), F(1, 16), F(3, 2), F(11), F(10**15)):
            for d in (1000, 5000, 20000):
                weights = [F(1000000), F(9000000-d), F(d)]
                for row in alt["master"]:
                    s, l = direct(F(row["omega_rad_s"]), [F(1), tau], weights)
                    if not (F(row["storage_Pa"][0]) <= s <= F(row["storage_Pa"][1]) and
                            F(row["loss_Pa"][0]) <= l <= F(row["loss_Pa"][1])):
                        break
                else:
                    with localcontext(Context(prec=75)):
                        fixed = F(Decimal(-1).exp())
                        if tau < F(1, 1000):
                            decay = (F(0), F(1, 2**128))
                        else:
                            decay = (F((-Decimal(tau.denominator)/tau.numerator).exp()),)
                    for extra in decay:
                        self.assertTrue(lo <= weights[0]+weights[1]*fixed+weights[2]*extra <= hi)
                    tested += 1
        self.assertGreaterEqual(tested, 5)

    def test_bad_inputs_and_temperature_support(self):
        hold = ["305.60375", "0.7071", "4400000"]
        opts = dict(laws=["0.001", "5"], predict_hold=hold)
        for bad in [dict(laws=None), dict(predict=QUERY), dict(predict_hold=hold[:2]),
                    dict(predict_density="1"), dict(vertical="rho_t", density=["1"]*3),
                    dict(predict_hold=["295", "0", "1"]), dict(predict_hold=["295", "1", "-1"])]:
            with self.assertRaises(multi["Refused"]):
                check(**(opts | bad))
        for seconds in ("0.000000000001", "9999999999999"):
            a = check(**(opts | dict(predict_hold=[hold[0], seconds, hold[2]])))
            self.assertEqual(a["prediction"]["code"], p["BAND"])
            self.assertNotIn("grid", a["prediction"])
        for t in ("280", "298.15", "313.0575", "314"):
            a = check(**(opts | dict(predict_hold=[t, *hold[1:]])))
            self.assertEqual(a["prediction"]["code"], "FCHEM-PROT-OUT-OF-BOX")
            self.assertNotIn("arbitrary_times", a["prediction"])
            self.assertEqual(a["target"]["satisfying_spectra"], "all")


if __name__ == "__main__":
    unittest.main()
