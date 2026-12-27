"""Synthetic isotherms, independent vertex enumeration and command-line checks."""
import hashlib
import json
import runpy
import subprocess
import sys
import unittest
from fractions import Fraction as F
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRIPT = HERE / "superpose.py"
module = runpy.run_path(str(SCRIPT))
analyze, Refused = module["analyze"], module["Refused"]
oracle = runpy.run_path(str(HERE / "test_dma.py"))
direct, vertices = oracle["direct"], oracle["vertices"]
FILES = [HERE / f"synthetic-dma{s}.csv" for s in ("-cool", "", "-warm")]
RAWS = [p.read_bytes() for p in FILES]
TEMPS = ["283.2425", "298.15", "313.0575"]
BASE = dict(reference=TEMPS[1], vertical="t", glass_events="1", first_order=["none"],
            factors=["0.5", "1", "2"], omega="1", tau=["0.1", "1", "10"], target=["5500000", "4500000"])
WIDE = [oracle["TWO"].replace(b"298.15", t.encode()) for t in TEMPS]
TIED = dict(vertical="none", factors=["0.95", "1", "1.05"], tau=["1"],
            target=["5300000", "4200000"], temperature=TEMPS[2])


def check(raws=RAWS, **params):
    return analyze(raws, **(BASE | params))


def sweep(t, points):
    rows = [f"GF-01,synthetic,tension,{t},0.001,0.002,{w},{s},{s},{l},{l}\n" for w, s, l in points]
    return oracle["HEADER"] + b"\n" + "".join(rows).encode()


class Spectra(unittest.TestCase):
    def witness(self, result, alt, raws, point):
        times = list(map(F, result["tau_s"]))
        weights = [F(point["equilibrium_Pa"]), *map(F, point["weights_Pa"])]
        self.assertGreaterEqual(min(weights), 0)
        for iso, shift, raw in zip(result["isotherms"], alt["a_T"], raws, strict=True):
            b = F(iso["b_T"])
            for line in raw.decode().splitlines()[1:]:
                w, a, h, c, d = map(F, line.split(",")[6:])
                s, l = direct(F(shift)*w, times, weights)
                self.assertTrue(a <= b*s <= h and c <= b*l <= d)
            if iso["temperature_K"] == result["temperature_K"]:
                w = F(shift)*F(result["omega_rad_s"])
                self.assertEqual(w, F(alt["reduced_omega_rad_s"]))
                s, l = direct(w, times, weights)
                self.assertEqual((b*s, b*l), (F(point["storage_Pa"]), F(point["loss_Pa"])))
        return weights

    def test_unique_shifts_and_original_units_on_each_isotherm(self):
        for t, w, s, l in zip(TEMPS, ("0.5", "1", "2"), (5225000, 5500000, 5775000),
                             (4275000, 4500000, 4725000), strict=True):
            result = check(temperature=t, omega=w, target=[str(s), str(l)])
            self.assertEqual((result["claim_class"], result["admitted"], result["grants"]), ("Estimated", False, []))
            self.assertEqual(result["tested"], 9)
            self.assertEqual(result["target"]["satisfying_spectra"], "all")
            self.assertEqual(result["storage_Pa"], [str(s)]*2)
            self.assertEqual(result["loss_Pa"], [str(l)]*2)
            self.assertEqual([x["b_T"] for x in result["isotherms"]], ["19/20", "1", "21/20"])
            self.assertEqual([x["input_sha256"] for x in result["isotherms"]],
                             [hashlib.sha256(b).hexdigest() for b in RAWS])
            alt, = result["alternatives"]
            self.assertEqual(alt["a_T"], ["2", "1", "1/2"])
            self.assertEqual(alt["reduced_bands_rad_s"], [["1/2", "2"]]*3)
            self.assertEqual([row["omega_rad_s"] for row in alt["master"]], ["1/2", "1", "2"])
            for point in [*alt["storage"].values(), *alt["loss"].values(), alt["target"]["passing"]]:
                self.assertEqual(self.witness(result, alt, RAWS, point), [1000000, 0, 9000000, 0])
            self.assertIsNone(alt["target"]["failing"])

    def test_density_follows_input_order_and_scaling_is_not_assumed(self):
        doubled = sweep(TEMPS[2], [(1, 5880000, 7560000), (2, 11550000, 9450000), (4, 17220000, 7560000)])
        raws = RAWS[:2] + [doubled]
        args = dict(vertical="rho_t", temperature=TEMPS[2], omega="2")
        a = check(raws, density=["997", "997", "1994"], **args)
        self.assertEqual(a, check(raws[::-1], density=["1994", "997", "997"], factors=["2", "1", "0.5"], **args))
        self.assertEqual(a["isotherms"][2]["b_T"], "21/10")
        self.assertEqual(a["storage_Pa"], ["11550000"]*2)
        self.assertEqual(a["target"]["satisfying_spectra"], "none")
        self.witness(a, a["alternatives"][0], raws, a["alternatives"][0]["target"]["failing"])
        with self.assertRaises(Refused):
            check(raws)
        self.assertEqual(check(vertical="rho_t", density=["997"]*3)["alternatives"], check()["alternatives"])

    def test_each_viable_assignment_and_joint_limit_against_exact_vertices(self):
        result = check(WIDE, **TIED)
        alts = {tuple(map(F, a["a_T"])): a for a in result["alternatives"]}
        self.assertEqual(len(alts), 9)
        self.assertIn("next_action", result)
        self.assertEqual(result["target"]["satisfying_spectra"], "some")
        cap, floor = map(F, TIED["target"])
        all_values, verdicts = [], set()
        for cold, warm in product(map(F, TIED["factors"]), repeat=2):
            shifts = cold, F(1), warm
            lines = ["header"]
            for raw, shift in zip(WIDE, shifts, strict=True):
                for line in raw.decode().splitlines()[1:]:
                    cols = line.split(",")
                    cols[6] = str(F(cols[6])*shift)
                    lines.append(",".join(cols))
            table = "\n".join(lines).encode()
            values = list(vertices(table, [F(1)], warm))
            self.assertTrue(values)
            all_values.extend(values)
            alt = alts[shifts]
            for prop, projected in zip(("storage", "loss"), zip(*values, strict=True), strict=True):
                for side, bound in [("low", min(projected)), ("high", max(projected))]:
                    point = alt[prop][side]
                    self.assertEqual(F(point[prop+"_Pa"]), bound)
                    self.witness(result, alt, WIDE, point)
            best = max((l for _, l in vertices(table, [F(1)], warm, cap)), default=None)
            target = alt["target"]
            reported = target["best_loss_under_ceiling"]
            self.assertEqual(best, None if reported is None else F(reported["loss_Pa"]))
            good = best is not None and best >= floor
            bad = any(s > cap or l < floor for s, l in values)
            verdict = "none" if not good else "some" if bad else "all"
            verdicts.add(verdict)
            self.assertEqual(target["satisfying_spectra"], verdict)
            for key, present in [("passing", good), ("failing", bad), ("best_loss_under_ceiling", best is not None)]:
                self.assertEqual(target[key] is not None, present)
                if present:
                    self.witness(result, alt, WIDE, target[key])
        self.assertEqual(verdicts, {"none", "some"})
        for prop, projected in zip(("storage_Pa", "loss_Pa"), zip(*all_values, strict=True), strict=True):
            self.assertEqual(list(map(F, result[prop])), [min(projected), max(projected)])

    def test_dense_sweeps_fit_every_shift_and_both_hold_ends_in_one_allowance(self):
        # Three sweeps with nearly coincident frequencies. All histories
        # admit the constructed weights. No additional tolerance is needed.
        raws = []
        for offset, temp in enumerate(("280", "300", "320"), 1):
            lines = [oracle["HEADER"].decode()]
            for j in range(1, 17):
                w = f"{1250000*j+offset:08d}"
                freq = w[0]+"."+w[1:]
                s, loss = direct(F(freq), [F(1)], [F(1000000), F(9000000)])
                lines.append(f"F,synthetic,tension,{temp},0.001,0.002,{freq},"
                             f"{int(s)-2000},{int(s)+2001},{int(loss)-2000},{int(loss)+2001}")
            raws.append(("\n".join(lines)+"\n").encode())
        factors = ["0.99997", "0.99998", "0.99999", "1", "1.00001", "1.00002", "1.00003", "1.00004"]
        out = check(raws, reference="300", vertical="none", tau=["1"], factors=factors, target=None,
                    laws=["0.01", "5"], predict_hold=["290", "1", "4400000"])
        histories = set(product(map(F, factors), [F(1)], map(F, factors)))
        self.assertEqual(len(out["alternatives"]), 64)
        self.assertTrue(all(len(alt["master"]) == 48 for alt in out["alternatives"]))
        self.assertEqual({tuple(map(F, alt["a_T"])) for alt in out["alternatives"]}, histories)
        held = out["prediction"]["alternatives"]
        self.assertEqual({tuple(map(F, alt["a_T"])) for alt in held}, histories)
        for alt, prediction in zip(out["alternatives"], held, strict=True):
            self.assertEqual(alt["a_T"], prediction["a_T"])
            for row in alt["master"]:
                s, loss = direct(F(row["omega_rad_s"]), [F(1)], [F(1000000), F(9000000)])
                self.assertTrue(F(row["storage_Pa"][0]) <= s <= F(row["storage_Pa"][1]))
                self.assertTrue(F(row["loss_Pa"][0]) <= loss <= F(row["loss_Pa"][1]))
            # The unshifted one-second response is 1 + 9/e MPa.
            lo, hi = map(F, prediction["grid_Pa"])
            self.assertLess(lo, 4310914)
            self.assertGreater(hi, 4310915)


class Refusals(unittest.TestCase):
    def denied(self, code, raws=RAWS, **params):
        with self.assertRaises(Refused) as error:
            check(raws, **params)
        self.assertEqual(error.exception.code, code)
        self.assertTrue(error.exception.action)
        return str(error.exception)

    def test_require_adequate_overlap_in_both_diagrams_before_fitting(self):
        common = [(1, 3, 4), (2, 6, 8), (3, 9, 12)]
        for point, expected, absent in [((1, 3, 5), "Cole-Cole", "van Gurp-Palmen"),
                                        ((1, 4, 3), "van Gurp-Palmen", "Cole-Cole")]:
            raws = [sweep(t, common) for t in TEMPS]
            raws[-1] = sweep(TEMPS[-1], [point, *common[1:]])
            msg = self.denied(module["TTS"], raws, vertical="none", pivots=0)
            self.assertIn(expected+" · inconsistent ordinates", msg)
            self.assertNotIn(absent, msg)
        for points in ([(1, 3, 4), (2, 3, 4)], [(1, 11, 15), (2, 19, 20)], [(1, 0, 0), (2, 4, 5)]):
            raws = [sweep(t, common) for t in TEMPS[:2]] + [sweep(TEMPS[2], points)]
            self.denied(module["TTS"], raws, vertical="none", pivots=0)
        self.denied(module["TTS"], vertical="none", pivots=0)

    def test_overlap_does_not_replace_a_joint_nonnegative_fit(self):
        rows = [(1, 6, 8), (2, 3, 4)]
        msg = self.denied(module["TTS"], [sweep(t, rows) for t in TEMPS], vertical="none")
        self.assertIn("nonnegative spectrum", msg)
        self.denied(module["TTS"], factors=["1"])
        self.assertIsNone(module["master"]([(1, 0, 1, 0, 1), (1, 1, 2, 2, 3)]))
        self.assertEqual(module["master"]([(1, 0, 1, 0, 1), (1, 1, 2, 1, 3)]), [(1, 1, 1, 1, 1)])

    def test_phase_transitions_and_declarations_precede_any_fit(self):
        self.denied("FCHEM-PROT-TWO-TG", glass_events="2", pivots=0)
        for band in ("150:283.2425", "313.0575:330", "298:299", "281:335"):
            self.assertIn("first-order-in-window", self.denied(module["TTS"], first_order=[band], pivots=0))
        a = check(first_order=["100:280", "314:320"], glass_events="0")
        self.assertEqual(a["first_order_bands_K"], [["100", "280"], ["314", "320"]])
        for band in ([], ["unknown"], ["none", "150:170"], ["293:270"], ["90:100"], ["280:300:320"]):
            self.denied(module["dma"]["INVALID"], first_order=band)

    def test_an_outside_solution_cannot_disappear_from_the_union(self):
        self.denied(module["dma"]["OUTSIDE"], temperature="300")
        self.denied(module["dma"]["OUTSIDE"], reference="300")
        self.denied(module["BAND"], omega="0.5", temperature=TEMPS[2])
        self.denied(module["BAND"], WIDE, **TIED, omega="0.49")
        self.assertEqual(check(WIDE, **(TIED | {"factors": ["1.05"]}), omega="0.49")["tested"], 1)
        self.assertEqual(check(temperature=TEMPS[2], omega="4")["storage_Pa"], ["8610000"]*2)
        self.assertEqual(check(WIDE, **(TIED | {"factors": ["0.9", "1", "1.1"]}),
                               omega="2")["alternatives"][0]["a_T"], ["1"]*3)

    def test_mixed_specimen_state_mode_strain_and_linear_limit(self):
        for old, new in [(b"GF-01", b"other"), (b"synthetic", b"cycled"), (b"tension", b"shear"),
                         (b"0.001", b"0.0005"), (b"0.002", b"0.003")]:
            self.denied("FCHEM-ID-POOLED-METHOD", RAWS[:2]+[RAWS[2].replace(old, new)])
        self.denied("FCHEM-PROT-STRAIN-DOMAIN", RAWS[:2]+[RAWS[2].replace(b"0.001", b"0.004")])

    def test_bad_inputs_and_no_partial_fit_on_budget_exhaustion(self):
        bad = module["dma"]["INVALID"]
        for options in [dict(glass_events="1.2"), dict(vertical="auto"), dict(temperature="25"),
                        dict(density=["1"]*3), dict(vertical="rho_t"), dict(vertical="rho_t", density=["1"]),
                        dict(vertical="rho_t", density=["1", "0", "1"]), dict(omega="0"),
                        dict(factors=["1", "1.00"]), dict(factors=["-1"]), dict(tau=["1"]*2),
                        dict(target=["1"]), dict(tau=["1"]*9)]:
            self.denied(bad, **options)
        dense = [b"\n".join([raw.splitlines()[0]]+raw.splitlines()[1:]*6) for raw in RAWS]
        for raws in (RAWS[:2], RAWS*3, RAWS+[RAWS[1]], dense, RAWS[:2]+[b"\xff"], RAWS[:2]+[b"x"*65537]):
            self.denied(bad, raws)
        budget = module["dma"]["BUDGET"]
        self.denied(budget, factors=list("123456789"))
        self.denied(budget, pivots=0)
        self.denied(budget, WIDE, **TIED, pivots=15)


STRIPS = [HERE / f"instrument-shear{tag}.csv" for tag in ("-cool", "", "-warm")]
STRIP_BYTES = [p.read_bytes() for p in STRIPS]
EXPORT = dict(reference="306.15", vertical="none", glass_events="1", first_order=["none"],
              factors=["0.5", "1", "2"], peaks_hz=["0.1", "1", "10"], at_hz=["33", "1"])


def instrument(raws=STRIP_BYTES, **options):
    return analyze(raws, **(EXPORT | options))


class InstrumentMaster(unittest.TestCase):
    def test_exact_shift_and_target_across_three_files(self):
        for t, frequency in (("18", "0.5"), ("33", "1"), ("48", "2")):
            for cap, floor, verdict in (("3000000", "2000000", "all"), ("2999999.999999", "2000000", "none"),
                                        ("3000000", "2000000.000001", "none")):
                doc = instrument(at_hz=[t, frequency], target=[cap, floor], unlisted_times=True)
                self.assertEqual(doc["peak_Hz"], ["10", "1", "1/10"])
                self.assertEqual(doc["tested"], 9)
                self.assertEqual([a["a_T"] for a in doc["alternatives"]], [["2", "1", "1/2"]])
                self.assertEqual(doc["alternatives"][0]["reduced_bands_Hz"], [["1/2", "2"]]*3)
                self.assertEqual([m["frequency_Hz"] for m in doc["alternatives"][0]["master"]], ["1/2", "2"])
                self.assertEqual([r["input_sha256"] for r in doc["isotherms"]],
                                 [hashlib.sha256(raw).hexdigest() for raw in STRIP_BYTES])
                self.assertEqual(doc["instrument"]["dimensions_mm"]["width"], "5")
                text = json.dumps(doc).replace("omega_bounds_rad_s", "")
                for wrong in ("rad_s", "rad/s", "tau_s", "rate_polynomial"):
                    self.assertNotIn(wrong, text)
                q = doc["prediction"]
                self.assertTrue(q["recorded_temperature"])
                self.assertFalse(q["admitted"])
                self.assertEqual(q["grants"], [])
                self.assertEqual(q["target"]["satisfying_spectra"], verdict)
                self.assertEqual(q["arbitrary_times"]["decision"], verdict)
                point = q["alternatives"][0]
                self.assertEqual(point["reduced_frequency_Hz"], ["1", "1"])
                witness = point["target"]["passing" if verdict == "all" else "failing"]
                self.assertEqual(witness["equilibrium_Pa"], "1000000")
                self.assertEqual(witness["weights_Pa"], ["0", "4000000", "0"])
                for case in (q, q["arbitrary_times"], point):
                    self.assertEqual(case["storage_Pa"], ["3000000"]*2)
                    self.assertEqual(case["loss_Pa"], ["2000000"]*2)

    def test_sixty_four_shifted_reference_modes(self):
        # Two readings at f/p = 1/2, 2 have loss 2G/5 and storage C+G/5, C+4G/5.
        # Here p is the reference peak. Check a distinct physical query on the warm sweep.
        for p, c, g in product((4, 8, 12, 16), (0, 1, 2, 3), (5, 10, 15, 20)):
            def rows(t, peak):
                l = 2*g//5
                return oracle["export_rows"](f"{peak//2},{c+g//5},{c+g//5},{l},{l}",
                                             f"{2*peak},{c+4*g//5},{c+4*g//5},{l},{l}", temperature=t)

            raws = [rows("18", p//2), rows("33", p), rows("48", 2*p)]
            f = p + c + 1
            q = instrument(raws, at_hz=["48", str(f)], peaks_hz=[str(p)],
                           factors=["0.5", "2"], unlisted_times=True)["prediction"]
            s = (c + F(g*f*f, f*f + 4*p*p))*10**6
            l = F(2*g*p*f, f*f + 4*p*p)*10**6
            for name, expected in (("storage_Pa", s), ("loss_Pa", l)):
                self.assertEqual(list(map(F, q[name])), [expected]*2)
                lo, hi = map(F, q["arbitrary_times"][name])
                self.assertTrue(lo <= expected <= hi)

    def test_vertical_density_and_paired_rows_in_file_order(self):
        rows = oracle["export_rows"]
        a = rows("0.25,1.62,1.62,1.44,1.44", "1,3.78,3.78,1.44,1.44", temperature="-3.15")
        b = rows("0.5,1.8,1.8,1.6,1.6", "2,4.2,4.2,1.6,1.6", temperature="26.85")
        c = rows("1,3.96,3.96,3.52,3.52", "1.0,3,4,3,4", "4,9.24,9.24,3.52,3.52", temperature="56.85")
        opts = dict(reference="300", vertical="rho_t", at_hz=["56.85", "2"], unlisted_times=True,
                    target=["6600000", "4400000"])
        ans = instrument([c, a, b], density=["2000", "1000", "1000"], **opts)
        self.assertEqual(ans, instrument([a, b, c], density=["1000", "1000", "2000"], **opts))
        q = ans["prediction"]
        self.assertEqual((q["b_T"], q["density_kg_m3"]), ("11/5", "2000"))
        self.assertEqual(q["storage_Pa"], ["6600000"]*2)
        self.assertEqual(q["loss_Pa"], ["4400000"]*2)
        self.assertEqual(q["target"]["satisfying_spectra"], "all")
        self.assertEqual(q["arbitrary_times"]["decision"], "all")

    def test_all_nine_alternatives_and_opposite_joint_answers(self):
        # Same dimensionless frequency products as the independent vertex test.
        files = [oracle["export_rows"]("0.5,2.6,3,3.4,3.8", "2,8,8.4,3.4,3.8", temperature=t)
                 for t in ("18", "33", "48")]
        angular = check(WIDE, **TIED)
        q = instrument(files, peaks_hz=["1"], factors=TIED["factors"], at_hz=["48", "1"],
                       target=TIED["target"])["prediction"]
        self.assertEqual(len(q["alternatives"]), 9)
        self.assertEqual(q["target"]["satisfying_spectra"], "some")
        for a, b in zip(angular["alternatives"], q["alternatives"], strict=True):
            for name in ("a_T", "storage", "loss", "target"):
                self.assertEqual(a[name], b[name])

    def test_all_law_intervals_need_coverage(self):
        def ask(hz):
            return instrument(laws=["0.001", "5"], at_hz=["40.5", hz], unlisted_times=True)

        result = ask("1.41421356")
        q = result["prediction"]
        self.assertFalse(q["recorded_temperature"])
        family = q["alternatives"][0]["families"]["wlf"]
        low, high = map(F, family["reduced_frequency_Hz"])
        self.assertTrue(F(1, 2) <= low < 1 < high <= 2)
        for key, x in (("storage_Pa", 3000000), ("loss_Pa", 2000000)):
            for answer in (q, q["arbitrary_times"]):
                lo, hi = map(F, answer[key])
                self.assertTrue(lo <= x <= hi)
                self.assertLess(hi-lo, 14000 if key == "storage_Pa" else 50)
        for result in (ask("4"), instrument(at_hz=["48", "4.000000000001"])):
            self.assertEqual(result["claim_class"], "Refused")
            self.assertEqual(result["code"], module["BAND"])
            self.assertNotIn("storage_Pa", result["prediction"])
            self.assertTrue(result["next_actions"])

    def test_mixed_profiles_and_wrong_physical_settings_are_refused(self):
        for bad in (RAWS[2], STRIP_BYTES[2].replace(b",20,5,1", b",20,6,1"),
                    STRIP_BYTES[2].replace(b"shear", b"tension"), STRIP_BYTES[2].replace(b"0.1,", b"0.11,")):
            with self.assertRaises(Refused) as ctx:
                instrument([*STRIP_BYTES[:2], bad])
            self.assertEqual(ctx.exception.code, "FCHEM-ID-POOLED-METHOD")
        for bad in (dict(omega="1", at_hz=None), dict(temperature="306.15"), dict(tau=["1"]),
                    dict(peaks_hz=None), dict(peaks_hz=["1", "1.00"]), dict(predict=["300", "0.2"]),
                    dict(at_hz=["40.5", "1"], laws=["0.001", "5"], target=["3000000", "2000000"])):
            with self.assertRaises(Refused):
                instrument(**bad)
        with self.assertRaises(Refused):
            check(peaks_hz=["1"])

    def test_terminal_shows_units_verdict_and_covered_limits(self):
        def run(*args, code=0):
            cmd = [sys.executable, "-IB", "-Werror", SCRIPT, *STRIPS, "--reference", "306.15", "--vertical", "none",
                   "--glass-events", "1", "--first-order", "none", "--factors", "0.5", "1", "2", "--peaks-hz",
                   "0.1", "1", "10", *args]
            proc = subprocess.run(cmd, capture_output=True, timeout=60)
            self.assertEqual(proc.returncode, code, proc.stderr)
            return proc.stdout.decode()

        args = ["--at-hz", "33", "1", "--target", "3000000", "2000000", "--unlisted-times"]
        text = run(*args)
        for wanted in ("Reference loss peaks 10, 1, 0.1 Hz", "G′ storage", "G″ loss", "1 Hz", "both limits · all"):
            self.assertIn(wanted, text)
        self.assertEqual(json.loads(run(*args, "--json")), instrument(target=args[4:6], unlisted_times=True))
        refusal = run("--at-hz", "40.5", "4", "--laws", "0.001", "5", "--json", code=2)
        self.assertEqual(json.loads(refusal)["code"], module["BAND"])


class Terminal(unittest.TestCase):
    def invoke(self, *args, files=FILES, stdin=b"", status=0):
        settings = []
        for key, value in BASE.items():
            settings.append("--"+key.replace("_", "-"))
            settings.extend([value] if isinstance(value, str) else value)
        proc = subprocess.run([sys.executable, "-IB", "-Werror", SCRIPT, *files, *settings, *args],
                              input=stdin, capture_output=True, timeout=60)
        self.assertEqual(proc.returncode, status, proc.stderr)
        self.assertNotIn(b"Traceback", proc.stderr)
        return proc.stdout

    def test_command_and_pipe_use_the_same_bytes(self):
        self.assertIn(b"1 of 9", self.invoke())
        self.assertEqual(json.loads(self.invoke("--json")), check())
        altered = RAWS[0].replace(b"\n", b"\r\n")
        piped = json.loads(self.invoke("--json", files=["-", *FILES[1:]], stdin=altered))
        self.assertEqual(piped, check([altered, *RAWS[1:]]))
        self.assertNotEqual(piped["isotherms"][0]["input_sha256"], check()["isotherms"][0]["input_sha256"])

    def test_unreadable_ambiguous_or_oversized_requests(self):
        for files, args in [([HERE, *FILES[1:]], []), (["-", "-", FILES[2]], []),
                            (["-", *FILES[1:]], []), (FILES, ["--omega", "2"]), (FILES, ["--vert", "t"])]:
            result = json.loads(self.invoke(*args, "--json", files=files, stdin=b"x"*65537, status=2))
            self.assertEqual(result["claim_class"], "Refused")
            self.assertFalse(result["admitted"])
            self.assertNotIn("alternatives", result)
            self.assertTrue(result["next_actions"])


if __name__ == "__main__":
    unittest.main()
