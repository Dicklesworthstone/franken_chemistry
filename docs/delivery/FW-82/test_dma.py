"""Run with python3 -IB -Werror docs/delivery/FW-82/test_dma.py."""
import hashlib
import json
import runpy
import subprocess
import sys
import tomllib
import unittest
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROGRAM = HERE / "dma.py"
d = runpy.run_path(str(PROGRAM))
analyze, Refused = d["analyze"], d["Refused"]
TABLE = HERE / "synthetic-dma.csv"
FULL = TABLE.read_bytes()
HEADER, LEFT, RIGHT, MIDDLE = FULL.splitlines()
TWO = b"\n".join((HEADER, LEFT, RIGHT)) + b"\n"
GRID = ["0.1", "1", "10"]
TARGET = ["5600000", "4400000"]
ORACLE = HERE.parents[2] / "data/mvc0-oracles/fchem-oracle-maxwell-wlf-gf01.toml"


def direct(w, times, weights):
    """Evaluate from the real and imaginary parts of 1 - 1/(1 + i*w*tau)."""
    real, imaginary = weights[0], F(0)
    for tau, weight in zip(times, weights[1:], strict=True):
        u = w * tau
        real += weight - weight / (1 + u ** 2)
        imaginary += weight * u / (1 + u ** 2)
    return real, imaginary


def face_intersection(equations):
    """Gauss-Jordan elimination on one candidate vertex, with no optimizer or tolerances."""
    rows = [[*a, b] for a, b in equations]
    for col in range(len(rows)):
        pivot = next((i for i in range(col, len(rows)) if rows[i][col]), None)
        if pivot is None:
            return None
        rows[col], rows[pivot] = rows[pivot], rows[col]
        rows[col] = [x / rows[col][col] for x in rows[col]]
        for i, row in enumerate(rows):
            if i != col:
                rows[i] = [a - row[col] * b for a, b in zip(row, rows[col], strict=True)]
    return tuple(row[-1] for row in rows)


def vertices(raw, times, query, cap=None):
    n = len(times) + 1
    axes = [tuple(F(i == j) for j in range(n)) for i in range(n)]
    faces = [(axis, F(0)) for axis in axes]
    def coefficients(w):
        return tuple(zip(*(direct(w, times, axis) for axis in axes), strict=True))
    rows = [tuple(map(F, row.split(",")[6:])) for row in raw.decode().splitlines()[1:]]
    for w, a, b, c, e in rows:
        storage, loss = coefficients(w)
        faces.extend(((storage, a), (storage, b), (loss, c), (loss, e)))
    if cap is not None:
        faces.append((coefficients(query)[0], cap))
    for choice in combinations(faces, n):
        p = face_intersection(choice)
        if p is None or min(p) < 0:
            continue
        for w, a, b, c, e in rows:
            s, l = direct(w, times, p)
            if not (a <= s <= b and c <= l <= e):
                break
        else:
            s, l = direct(query, times, p)
            if cap is None or s <= cap:
                yield s, l


def single_mode_oracle(chosen, errors):
    """At tau=1, use x=S(0.5), y=S(2) as coordinates instead of Maxwell weights.

    The outer readings give a box cut by 5.1 <= y-x <= 5.7 MPa, symmetric
    around (2.8, 8.2). The spring (4x-y)/3 is positive throughout, hence the
    differences form twice the centered polygon. Intersect the edges exactly.
    """
    strips = [(1, 0, 400000), (0, 1, 400000), (-1, 1, 600000)]
    for w in chosen:
        a = (5 * w**2 / (1 + w**2) - 1) / 3
        b = 5 * w / (3 * (1 + w**2))
        s, l = errors[w]
        strips.extend(((1-a, a, 2*s), (-b, b, 2*l)))
    edges = [(p, q, sign*k) for p, q, k in strips for sign in (1, -1)]
    vertices = []
    for (a, b, c), (d, e, f) in combinations(edges, 2):
        det = a*e - b*d
        if det:
            dx, dy = F(c*e-b*f) / det, F(a*f-c*d) / det
            if all(abs(p*dx + q*dy) <= k for p, q, k in strips):
                vertices.append((dx, dy))
    return max((x+y)/2 for x, y in vertices), max(5*(y-x)/6 for x, y in vertices)


class Isotherm(unittest.TestCase):
    def check_witness(self, point, answer, raw):
        times = list(map(F, answer["tau_s"]))
        weights = [F(point["equilibrium_Pa"]), *map(F, point["weights_Pa"])]
        self.assertGreaterEqual(min(weights), 0)
        for row in raw.decode().splitlines()[1:]:
            w, a, b, c, e = map(F, row.split(",")[6:])
            s, l = direct(w, times, weights)
            self.assertTrue(a <= s <= b and c <= l <= e)
        values = direct(F(answer["omega_rad_s"]), times, weights)
        self.assertEqual(values, (F(point["storage_Pa"]), F(point["loss_Pa"])))
        return values

    def test_reference_moduli_recovered_at_the_reference_temperature(self):
        fixture = tomllib.loads(ORACLE.read_text())
        self.assertTrue(fixture["meta"]["synthetic"])
        self.assertFalse(fixture["meta"]["measured_corpus_eligible"])
        x, ref = fixture["inputs"], fixture["closed_form_reference"]
        exact = TWO.replace(b"2600000,3000000,3400000,3800000", b"2800000,2800000,3600000,3600000")
        exact = exact.replace(b"8000000,8400000,3400000,3800000", b"8200000,8200000,3600000,3600000")
        r = analyze(exact, x["omega_rad_s"], [x["tau_1_s"]], temperature=x["wlf_t_ref_k"],
                    target=["5500000", "4500000"])
        self.assertEqual(r["target"]["satisfying_spectra"], "all")
        for channel in ("storage", "loss"):
            for p in r[channel].values():
                self.assertEqual(self.check_witness(p, r, exact),
                                 (F(ref["e_storage_ref_pa"]), F(ref["e_loss_ref_pa"])))
                self.assertEqual(F(p["equilibrium_Pa"]), F(x["e_inf_pa"]))
                self.assertEqual(list(map(F, p["weights_Pa"])), [F(x["e_1_pa"])])
        self.assertFalse(r["admitted"])
        self.assertEqual(r["grants"], [])
        self.assertEqual(r["claim_class"], "Estimated")
        with self.assertRaises(Refused) as error:
            analyze(exact, "1", GRID, temperature=x["wlf_t_eval_k"])
        self.assertEqual(error.exception.code, "FCHEM-PROT-OUT-OF-BOX")

    def test_bounds_and_joint_ceiling_match_every_vertex(self):
        for grid, omega, limit in ((GRID, "1", 5300000), (["0.5", "2"], "0.75", 4300000),
                                   (["1"], "0.5", 2800000), (["1", "5"], "2", 8300000)):
            with self.subTest(times=grid, omega=omega):
                times = list(map(F, grid))
                points = list(vertices(TWO, times, F(omega)))
                answer = analyze(TWO, omega, grid, target=[str(limit), "4400000"])
                if not points:
                    self.assertEqual(answer["status"], "incompatible_on_grid")
                    continue
                for index, name in enumerate(("storage", "loss")):
                    expected = [xy[index] for xy in points]
                    for edge, value in (("low", min(expected)), ("high", max(expected))):
                        self.assertEqual(self.check_witness(answer[name][edge], answer, TWO)[index], value)
                cap = list(vertices(TWO, times, F(omega), F(limit)))
                best = answer["target"]["best_loss_under_ceiling"]
                self.assertEqual(self.check_witness(best, answer, TWO)[1] if best else None,
                                 max((l for _, l in cap), default=None))

    def test_more_readings_shrink_the_set_and_decide_both_thresholds(self):
        pair = analyze(TWO, "1", GRID, target=TARGET)
        full = analyze(FULL, "1", GRID, target=TARGET)
        self.assertEqual(pair["target"]["satisfying_spectra"], "some")
        for key, expected in (("passing", True), ("failing", False)):
            s, l = self.check_witness(pair["target"][key], pair, TWO)
            self.assertEqual(s <= 5600000 and l >= 4400000, expected)
        self.assertEqual(full["target"]["satisfying_spectra"], "all")
        self.assertIsNone(full["target"]["failing"])
        self.check_witness(full["target"]["passing"], full, FULL)
        for name, expected in (("storage", (5480000, 5520000)), ("loss", (4480000, 4520000))):
            low, high = (F(full[name][side][name + "_Pa"]) for side in ("low", "high"))
            self.assertEqual((low, high), expected)
            self.assertLess(F(pair[name]["low"][name + "_Pa"]), low)
            self.assertGreater(F(pair[name]["high"][name + "_Pa"]), high)

    def test_two_individually_possible_targets_are_incompatible_together(self):
        r = analyze(TWO, "1", GRID, target=["5300000", "4700000"])
        self.assertLess(F(r["storage"]["low"]["storage_Pa"]), 5300000)
        self.assertGreater(F(r["loss"]["high"]["loss_Pa"]), 4700000)
        self.assertEqual(r["target"]["satisfying_spectra"], "none")
        self.assertIsNone(r["target"]["passing"])
        best = r["target"]["best_loss_under_ceiling"]
        s, l = self.check_witness(best, r, TWO)
        self.assertEqual(s, 5300000)
        self.assertTrue(4634014 < l < 4634015)
        too_low = analyze(TWO, "1", GRID, target=["1000000", "0"])
        self.assertIsNone(too_low["target"]["best_loss_under_ceiling"])
        self.assertEqual(too_low["target"]["satisfying_spectra"], "none")

    def test_empty_is_conditional_and_a_budget_miss_never_becomes_empty(self):
        for raw, grid in ((TWO, ["0.1"]), (FULL + MIDDLE.replace(b"4480000,4520000", b"0,1") + b"\n", GRID)):
            r = analyze(raw, "1", grid, target=TARGET)
            self.assertEqual(r["status"], "incompatible_on_grid")
            self.assertNotIn("target", r)
            self.assertNotIn("storage", r)
            self.assertIn("Other relaxation grids", r["next_action"])
        for n in (0, 1):
            with self.assertRaises(Refused) as error:
                analyze(TWO, "1", GRID, target=TARGET, pivots=n)
            self.assertEqual(error.exception.code, "FCHEM-RUNG-BUDGET")

    def test_units_mode_history_temperature_and_linear_range_cannot_drift(self):
        def reject(raw, suffix):
            with self.assertRaises(Refused) as error:
                analyze(raw, "1", GRID)
            self.assertTrue(error.exception.code.endswith(suffix), error.exception.code)
            self.assertTrue(error.exception.action)
        for old, changed, suffix in (
                (b"tension", b"shear", "POOLED-METHOD"), (b"GF-01", b"GF-02", "POOLED-METHOD"),
                (b"synthetic", b"aged", "POOLED-METHOD"), (b"0.001", b"0.002", "POOLED-METHOD"),
                (b"298.15", b"308.15", "TTS-INVALID"), (b"0.001", b"0.02", "STRAIN-DOMAIN"),
                (b"3400000", b"", "UNSTATED-UNCERTAINTY")):
            reject(TWO.replace(old, changed, 1), suffix)
        for raw in (b"", b" ", b"\xff", b"1" * 65537, TWO.replace(b"rad_s", b"Hz"),
                    TWO.replace(b"Pa", b"MPa"), TWO.replace(b"2,8000000", b"2,-8000000"),
                    TWO.replace(b"3400000", b"NaN"), TWO.replace(b"3800000", b"0"),
                    TWO.replace(b"0.5,", b"2,"), TWO + (LEFT + b"\n")*31):
            reject(raw, "ANALYTICAL-CONVENTION")
        shear = analyze(TWO.replace(b"tension", b"shear"), "1", GRID)
        self.assertEqual(shear["mode"], "shear")
        # Celsius-sized temperatures (< 100 K) are refused in CSV rows and --temperature; 100 K is allowed.
        self.assertEqual(analyze(TWO.replace(b"298.15", b"100"), "1", GRID, temperature="100")["temperature_K"], "100")
        for bad_t in (b"25", b"99.999999999999"):
            with self.assertRaises(Refused) as error:
                analyze(TWO.replace(b"298.15", bad_t), "1", GRID)
            self.assertEqual(error.exception.code, "FCHEM-IO-ANALYTICAL-CONVENTION")
            self.assertIn("100 K", str(error.exception))
            self.assertIn("298.15 K", error.exception.action)
        for bad_arg in ("25", "99.999999999999"):
            with self.assertRaises(Refused) as error:
                analyze(TWO, "1", GRID, temperature=bad_arg)
            self.assertEqual(error.exception.code, "FCHEM-IO-ANALYTICAL-CONVENTION")
            self.assertIn("100 K", str(error.exception))

    def test_out_of_band_unusable_times_and_permutations(self):
        for w in ("0.499999999999", "2.000000000001"):
            with self.assertRaises(Refused) as error:
                analyze(FULL, w, GRID)
            self.assertEqual(error.exception.code, "FCHEM-PROT-OUT-OF-BAND")
        for times in ([], ["0"], ["-1"], ["NaN"], ["1", "1.0"], ["1e6"], ["2"] * 9):
            with self.assertRaises(Refused):
                analyze(FULL, "1", times)
        original = analyze(TWO, "1", GRID, target=TARGET)
        reordered = analyze(b"\n".join((HEADER, RIGHT, LEFT)), "1", GRID[::-1], target=TARGET)
        self.assertNotEqual(original.pop("input_sha256"), reordered.pop("input_sha256"))
        self.assertEqual(original, reordered)

    def check_trials(self, result, raw=TWO):
        grid = list(map(F, result["tau_s"]))
        plan = result["resolution"]
        limits = F(plan["max_storage_width_Pa"]), F(plan["max_loss_width_Pa"])
        errors = {F(r["omega_rad_s"]): (F(r["storage_half_error_Pa"]), F(r["loss_half_error_Pa"]))
                  for r in plan["offered"]}
        trials, enough = {}, []
        for trial in plan["trials"]:
            chosen = tuple(map(F, trial["frequencies_rad_s"]))
            self.assertNotIn(chosen, trials)
            widths = []
            for index, key in enumerate(("storage", "loss")):
                gap = trial[key]
                pair = (gap["lower"], gap["upper"])
                x, y = [self.check_witness(p, result, raw)[index] for p in pair]
                self.assertEqual(F(gap["width_Pa"]), y-x)
                widths.append(y-x)
                self.assertEqual(tuple(F(r["omega_rad_s"]) for r in gap["common_readings"]), chosen)
                for r in gap["common_readings"]:
                    w = F(r["omega_rad_s"])
                    for p in pair:
                        weights = [F(p["equilibrium_Pa"]), *map(F, p["weights_Pa"])]
                        s, l = direct(w, grid, weights)
                        self.assertLessEqual(abs(F(r["storage_Pa"])-s), errors[w][0])
                        self.assertLessEqual(abs(F(r["loss_Pa"])-l), errors[w][1])
            self.assertEqual(trial["sufficient"], widths[0] <= limits[0] and widths[1] <= limits[1])
            if trial["sufficient"]:
                enough.append(trial["frequencies_rad_s"])
            trials[chosen] = tuple(widths)
            if grid == [1]:
                self.assertEqual(single_mode_oracle(chosen, errors), trials[chosen])
        self.assertEqual(plan["choices_rad_s"], enough)
        self.assertEqual(plan["minimum_count"], len(enough[0]) if enough else None)
        size = len(enough[0]) if enough else len(errors)
        self.assertEqual(list(trials), [c for n in range(size+1) for c in combinations(sorted(errors), n)])
        return trials

    def test_all_sixteen_subsets_match_an_independent_polygon_and_have_common_readings(self):
        offered = [["0.5", "2400", "10000"], ["1.2", "23000", "9000"],
                   ["1.4", "1750", "540"], ["2", "1", "12"]]
        result = analyze(TWO, "1", ["1"], probes=offered, resolution=["0", "0"])
        widths = self.check_trials(result)
        self.assertEqual(len(widths), 16)
        self.assertEqual(widths[()], (400000, 500000))
        self.assertIsNone(result["resolution"]["minimum_count"])
        for small, x in widths.items():
            for large, y in widths.items():
                if set(small) <= set(large):
                    self.assertTrue(x[0] >= y[0] and x[1] >= y[1])

    def test_precise_enough_at_equality_but_not_one_pascal_tighter(self):
        probes = [["1", "20000", "20000"]]
        for requested, count in (("40000", 1), ("39999", None)):
            result = analyze(TWO, "1", GRID, probes=probes, resolution=[requested, "40000"], target=TARGET)
            self.assertEqual(self.check_trials(result)[(1,)], (40000, 40000))
            self.assertEqual(result["resolution"]["minimum_count"], count)
            self.assertEqual(result["target"]["satisfying_spectra"], "some")
            self.assertIn("target sides", result["next_action"])
            self.assertIn("next_action", result["resolution"])
        loose = analyze(TWO, "1", GRID, probes=[["1", "10000000", "10000000"]], resolution=["0", "0"])
        widths = self.check_trials(loose)
        self.assertEqual(widths[()], widths[(1,)])

    def test_two_followups_all_shortest_choices_and_no_measurements_needed(self):
        offers = [["1.25", "20000", "20000"], ["0.8", "20000", "20000"]]
        for limit, count, ties in (("40000", None, []), ("50000", 2, [["4/5", "5/4"]]),
                                   ("140000", 1, [["4/5"], ["5/4"]]), ("600000", 0, [[]])):
            res = analyze(TWO, "1", GRID, probes=offers, resolution=[limit, limit])
            self.check_trials(res)
            self.assertEqual(res["resolution"]["minimum_count"], count)
            self.assertEqual(res["resolution"]["choices_rad_s"], ties)
            self.assertEqual(res["grants"], [])
            self.assertFalse(res["admitted"])
        exact = analyze(TWO, "1", GRID, probes=[[w, "0", "0"] for w, *_ in offers], resolution=["0", "0"])
        widths = self.check_trials(exact)
        self.assertEqual(widths[(F(4, 5), F(5, 4))], (0, 0))
        self.assertEqual(exact["resolution"]["minimum_count"], 2)

    def test_no_truncated_or_out_of_band_design(self):
        offer = ["1", "5", "3"]
        for probes, limits in (([offer], None), (None, ["1", "2"]), ([], ["1", "2"]), ([offer], ["1"]),
                               ([offer, ["1.0", "2", "0"]], ["1", "1"]), ([offer], ["-1", "0"]),
                               ([offer[:2]], ["1", "1"]), ([["1", "-2", "0"]], ["1", "1"]),
                               ([["2.01", "2", "0"]], ["1", "1"]), ([offer]*5, ["1", "1"])):
            with self.subTest(probes=probes, limits=limits), self.assertRaises(Refused):
                analyze(TWO, "1", GRID, probes=probes, resolution=limits)
        # Give the two-spectrum calculation exactly enough pivots for the original sweep only.
        def can_finish(n):
            try:
                analyze(TWO, "1", GRID, pivots=n)
                return True
            except Refused:
                return False
        before = next(n for n in range(1, 100) if can_finish(n))
        with self.assertRaises(Refused) as error:
            analyze(TWO, "1", GRID, probes=[offer], resolution=["0", "0"], pivots=before)
        self.assertEqual(error.exception.code, "FCHEM-RUNG-BUDGET")

    def cli(self, args, status, raw=TWO):
        child = subprocess.run([sys.executable, "-IB", "-Werror", str(PROGRAM), *args],
                               input=raw, cwd=HERE.parents[3], check=False, capture_output=True, timeout=45)
        self.assertEqual(child.returncode, status, child.stderr)
        self.assertEqual(child.stderr, b"")
        return child.stdout

    def test_followup_widths_in_both_cli_formats(self):
        def run(*extra, storage="50000", loss="50000", status=0):
            return self.cli(["-", "--omega", "1", "--tau", *GRID, "--resolution", storage, loss,
                             "--probe", "0.8", "20000", "20000", "--probe", "1.25", "20000", "20000",
                             *extra], status).decode()

        text = run()
        self.assertIn("0.8, 1.25 rad/s", text)
        self.assertIn("41,782.18", text)
        self.assertIn("49,152.38", text)
        self.assertIn("Fewest new readings · 2", text)
        self.check_trials(json.loads(run("--json")))
        limited = run(storage="40000")
        self.assertIn("differ too much in storage", limited)
        self.assertNotIn("differ too much in loss", limited)
        self.assertIn("No new measurement is needed", run(storage="600000", loss="600000"))
        refused = json.loads(run("--json", "--probe", "5", "0", "0", status=2))
        self.assertEqual(refused["code"], "FCHEM-PROT-OUT-OF-BAND")
        self.assertNotIn("resolution", refused)

    def test_terminal_json_and_refusals_from_outside_checkout(self):
        run = self.cli
        args = ["-", "--omega", "1", "--tau", *GRID, "--target", *TARGET]
        msg = run(args, 0).decode()
        self.assertIn("5,287,433.35 to 5,712,566.65 Pa", msg)
        self.assertIn("both · some", msg)
        rec = json.loads(run([*args, "--json"], 0))
        self.assertEqual(rec, analyze(TWO, "1", GRID, target=TARGET))
        self.assertEqual(rec["input_sha256"], hashlib.sha256(TWO).hexdigest())
        self.assertEqual(json.loads(run([str(TABLE), *args[1:], "--json"], 0))["target"]["satisfying_spectra"], "all")
        for argv in ([*args, "--omega", "0.6"], [*args, "--target", "0", "0"],
                     [*args, "--temperature", "300"], [*args, "--temperature", "25"],
                     ["-", "--omega", "5", "--tau", "1"],
                     [str(HERE / "missing.csv"), *args[1:]], ["--om", "1"]):
            problem = json.loads(run([*argv, "--json"], 2))
            self.assertEqual(problem["claim_class"], "Refused")
            self.assertTrue(problem["code"].startswith("FCHEM-"))
            self.assertNotIn("target", problem)
        c_problem = json.loads(run([*args, "--temperature", "25", "--json"], 2))
        self.assertEqual(c_problem["code"], "FCHEM-IO-ANALYTICAL-CONVENTION")
        self.assertIn("100 K", c_problem["reason"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
