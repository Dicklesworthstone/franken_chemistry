"""Independent controls for bounds on spectra with arbitrary positive times."""
from fractions import Fraction as F
from itertools import product
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
m = runpy.run_path(str(HERE / "modulus_bounds.py"))
iso = runpy.run_path(str(HERE / "test_dma.py"))
multi = runpy.run_path(str(HERE / "test_superpose.py"))
analyze, direct = iso["analyze"], iso["direct"]
TWO = iso["TWO"]


def observation(w, spectrum, error=F(0)):
    s, l = direct(w, *spectrum)
    return w, max(F(0), s-error), s+error, max(F(0), l-error), l+error


def corners(first, second, w):
    """Check the integer implementation by evaluating both tangents at all 16 corners."""
    x, y = first[0]/w, second[0]/w
    boxes = (first[1:3], first[3:], second[1:3], second[3:])
    alpha = (1-x*x)/(y*y-x*x)
    beta = alpha*(y*y-1)

    def moments(s, l, u, v):
        return l/x-v/y, u-s, y*v-x*l

    a, b, c = moments(*(sum(box)/2 for box in boxes))
    p, q = F(0), F(0)
    if a+c > 0:
        p, q = min(F(1), max(F(0), a/(a+c))), min(F(1, 2), max(F(0), b/(a+c)))

    storages, losses = [], []
    for data in product(*boxes):
        a, b, c = moments(*data)
        xlo = 2*p*a-p*p*(a+c)
        xhi = a-2*q*b+q*q*(a+c)
        ylo = (2*(p+q)*(a+b)-(p+q)**2*(a+c)-a)/2
        yhi = (a-2*(p-q)*(a-b)+(p-q)**2*(a+c))/2
        storages.append([data[0]+alpha*b+beta*z for z in (ylo, yhi)])
        losses.append([data[1]/x-alpha*a-beta*z for z in (xhi, xlo)])
    i = int(beta < 0)
    return tuple(k(row[j] for row in rows) for rows in (storages, losses)
                 for j, k in [(i, min), (1-i, max)])


class MomentBounds(unittest.TestCase):
    def contains(self, region, exact):
        s, l = exact
        self.assertTrue(region[0] <= s <= region[1] and region[2] <= l <= region[3], (region, exact))

    def test_single_time_and_spring_collapse_both_inside_and_outside_a_pair(self):
        for tau in map(F, ("0.00001", "1", "4.3", "100000")):
            for weight in (0, 1234567):
                spectrum = ([tau], [F(400003), F(weight)])
                for f, g in ((F(1, 3), F(2)), (F(1), F("1.000000000001"))):
                    rows = [observation(x, spectrum) for x in (f, g)]
                    for w in (f/2, f, (f+g)/2, g, 2*g):
                        s, l = direct(w, *spectrum)
                        self.assertEqual(m["point"](rows, w)[0], [s, s, l, l])

    def test_noisy_planes_against_all_corners_and_the_planted_modes(self):
        rng = Random(2646)
        for i in range(36):
            f, g = sorted(F(n, 100) for n in rng.sample(range(1, 400), 2))
            w = rng.choice((f/2, (f+g)/2, 2*g))
            times = [F(rng.randint(1, 600), 100) for _ in range(i % 5+1)]
            spectrum = times, [F(rng.randint(0, 10000)) for _ in range(len(times)+1)]
            rows = [observation(rate, spectrum, F(rng.randrange(3000))) for rate in (f, g)]
            nums, den = m["paired_planes"](*rows, w)
            pair = tuple(F(num, den) for num in nums)
            self.assertEqual(pair, corners(*rows, w))
            self.contains(pair, direct(w, *spectrum))
            self.contains(m["point"](rows, w)[0], direct(w, *spectrum))

    def test_exact_integral_of_continuous_rate_distributions(self):
        # On [0,2] take dG = product(r²+u²) dr over all frequencies u
        # here, plus a spring of 7 Pa. The denominator of either kernel
        # then cancels, leaving a polynomial with a rational integral.
        rates = list(map(F, ("0.125", "0.5", "0.9", "1", "1.1", "4", "17")))

        def measure(w):
            poly = [F(1)]
            for u in rates:
                if u != w:
                    poly = [l*u*u+r for l, r in zip(poly+[0, 0], [0, 0]+poly, strict=True)]
            def integral(k):
                return sum(c*2**(i+k+1)/(i+k+1) for i, c in enumerate(poly))
            return 7+w*w*integral(0), w*integral(1)

        rows = [(u, s, s, l, l) for u in rates[::2] for s, l in [measure(u)]]
        for w in rates[1::2]:
            self.contains(m["point"](rows, w)[0], measure(w))
            trial = m["SPRING"]["trial_polynomial"](rows)
            self.contains(m["SPRING"]["joint_reading"](trial, w), measure(w))

    def test_loss_can_peak_inside_the_frequency_range(self):
        spectrum = [F(1)], [F(1), F(9)]
        rows = [observation(w, spectrum) for w in (F(1, 3), F(3))]
        lo, hi = F(1, 2), F(2)
        limits = [m["point"](rows, w)[0] for w in (lo, hi)]
        self.assertLess(max(v[3] for v in limits), F(9, 2))
        result = m["band_limits"](lo, hi, *limits)
        for i in range(31):
            self.contains(result, direct(lo+i*(hi-lo)/30, *spectrum))

    def test_unlisted_mode_reverses_a_grid_only_conclusion(self):
        def run(time, ceiling="5700000", floor="4250000"):
            return analyze(TWO, "1", [time], target=[ceiling, floor], unlisted_times=True)
        first = run("1")
        outer = first["arbitrary_times"]
        self.assertEqual(first["target"]["satisfying_spectra"], "all")
        self.assertEqual(outer["box_decision"], "unresolved")
        self.assertEqual(outer["decision"], "opposite_witnesses")
        self.assertFalse(outer["counterexample"]["meets_both"])
        self.assertGreater(F(outer["counterexample"]["storage_Pa"]), 5700000)
        self.assertEqual(outer["storage_Pa"], ["5150000", "5850000"])
        self.assertEqual(outer["loss_Pa"], ["4190000", "4750000"])
        other = run("1.05")
        self.assertEqual(other["arbitrary_times"]["decision"], "opposite_witnesses")
        for key in ("passing", "failing"):
            witness = other["target"][key]
            params = [F("1.05")], [F(witness["equilibrium_Pa"]), *map(F, witness["weights_Pa"])]
            for row in iso["d"]["sweep"](TWO)[1]:
                self.contains(row[1:], direct(row[0], *params))
            s, l = direct(F(1), *params)
            self.assertEqual(s <= 5700000 and l >= 4250000, key == "passing")
        self.assertEqual(run("1", "5850000", "4190000")["arbitrary_times"]["decision"], "all")
        self.assertEqual(run("1", "5149999")["arbitrary_times"]["decision"], "none")
        self.assertEqual(run("1", "5850000", "4750000.1")["arbitrary_times"]["decision"], "none")

    def test_repeated_rows_ties_and_no_vacuous_all(self):
        head, a, b = TWO.splitlines()
        again = b"\n".join((head, b, a, b.replace(b",2,", b",2.00,")))
        result = analyze(again, "1", ["1"], unlisted_times=True)
        self.assertEqual(result["arbitrary_times"], analyze(TWO, "1", ["1"], unlisted_times=True)["arbitrary_times"])
        conflict = again.replace(b"8000000,8400000", b"1,2", 1)
        bad = analyze(conflict, "1", ["1"], target=["10000000", "0"], unlisted_times=True)
        self.assertEqual(bad["status"], "incompatible_on_grid")
        self.assertNotIn("arbitrary_times", bad)
        with self.assertRaises(iso["Refused"]) as ctx:
            analyze(TWO, "1", ["1"], unlisted_times=True, pivots=0)
        self.assertEqual(ctx.exception.code, "FCHEM-RUNG-BUDGET")


class JointReadings(unittest.TestCase):
    control = runpy.run_path(str(HERE / "test_permanent.py"))
    mixed = control["MIXED"].read_bytes()
    api = m["SPRING"]

    def test_restores_the_question_with_or_without_a_grid(self):
        expected = (F(130525000, 17), F(54795000, 17))
        for raw in (self.mixed, self.control["padded"](1000)):
            rows = iso["d"]["sweep"](raw)[1]
            pair, _ = m["point"](rows, F(30))
            self.assertLess(pair[0], 7700000)
            self.assertGreater(pair[1], 7700000)
            for tau, status in [(None, "unlisted_only"), (["1"], "incompatible_on_grid"),
                                (["0.1", "0.02"], "feasible")]:
                out = analyze(raw, "30", tau, target=["7700000", "3200000"], unlisted_times=True)
                self.assertEqual(out["status"], status)
                general = out["arbitrary_times"]
                self.assertEqual(general["joint"]["anchors_rad_s"], ["10", "20", "50"])
                self.assertEqual(general["decision"], "all")
                for name, exact in zip(("storage_Pa", "loss_Pa"), expected, strict=True):
                    low, high = map(F, general[name])
                    self.assertTrue(low <= exact <= high)
                    self.assertLess(high-low, 4300)
                    if raw == self.mixed:
                        self.assertEqual(low, high)
                if tau is not None:
                    old = analyze(raw, "30", tau, target=["7700000", "3200000"])
                    self.assertNotIn("arbitrary_times", old)
                    self.assertEqual(out.get("target"), old.get("target"))
                    self.assertEqual(out.get("storage"), old.get("storage"))
            self.assertEqual(analyze(raw, "30", target=["7600000", "3200000"], unlisted_times=True)
                             ["arbitrary_times"]["decision"], "none")

    def test_no_grid_cannot_drop_domain_checks_or_assert_a_vacuous_decision(self):
        for args, opts in [
                (("30",), {}), (("9",), dict(unlisted_times=True)),
                (("30",), dict(unlisted_times=True, temperature="299")),
                (("30",), dict(unlisted_times=True, resolution=["1", "1"], probes=[["30", "0", "0"]])),
                (("30", []), dict(unlisted_times=True)), (("30",), dict(unlisted_times=True, target=["7e6", "0"]))]:
            with self.assertRaises(iso["Refused"]):
                analyze(self.mixed, *args, **opts)
        inconsistent = self.mixed.replace(b"4745000,4745000", b"4744999,4744999")
        possible = inconsistent.replace(b"4744999,4744999", b"4744998,4745000")
        duplicate = self.mixed + inconsistent.splitlines()[1] + b"\n"
        for raw, expected in [(inconsistent, "inconsistent"), (duplicate, "inconsistent"), (possible, "unresolved")]:
            for tau in (None, ["1"]):
                result = analyze(raw, "30", tau, unlisted_times=True, target=["12000000", "0"])
                self.assertEqual(result["unlisted_fit"]["status"], expected)
                self.assertNotIn("arbitrary_times", result)
                self.assertNotIn("target", result)
                self.assertTrue(result["next_action"])
        fitted = analyze(possible, "30", ["0.02", "0.1"], unlisted_times=True, target=["12000000", "0"])
        self.assertEqual(fitted["arbitrary_times"]["decision"], "all")

    def test_an_off_centre_example_and_inclusive_ties(self):
        raw = self.control["sweep"](b"10,0,8,0,0", b"20,3,4,0,2")
        out = analyze(raw, "10", target=["8", "0"], unlisted_times=True)
        proof = out["unlisted_fit"]
        self.assertEqual(proof["status"], "feasible")
        self.assertEqual(proof["weight_Pa"], "0")
        self.assertTrue(3 <= F(proof["equilibrium_Pa"]) <= 4)
        self.assertEqual((proof["spring"]["lower_Pa"], proof["spring"]["upper_Pa"]), ("3", "4"))
        for frequency in ("10", "15", "20"):
            constant = analyze(raw, frequency, target=["4", "0"], unlisted_times=True)
            self.assertEqual(constant["arbitrary_times"]["storage_Pa"], ["3", "4"])
            self.assertEqual(constant["arbitrary_times"]["loss_Pa"], ["0", "0"])
            self.assertEqual(constant["arbitrary_times"]["decision"], "all")
            below = analyze(raw, frequency, target=["2.99", "0"], unlisted_times=True)
            self.assertEqual(below["arbitrary_times"]["decision"], "none")
        self.assertEqual(out["arbitrary_times"]["decision"], "all")
        for floor, result in (("3380000", "all"), ("3380000.000000000001", "none")):
            out = analyze(self.mixed, "20", unlisted_times=True, target=["6680000", floor])
            self.assertEqual(out["arbitrary_times"]["decision"], result)

    def test_random_discrete_mixtures_and_widened_boxes(self):
        rng = Random(22289)
        for case in range(128):
            frequencies = sorted(F(w, 31) for w in rng.sample(range(1, 205), 3+case%4))
            w = sum(frequencies[:2])/2
            times = [F(1, k) for k in rng.sample(range(1, 40), (case//4) % 8)]
            spectrum = times, [F(rng.randrange(1, 90), 7) for _ in range(1+len(times))]
            expected = direct(w, *spectrum)
            for error in [F(0), F(1, 1000000)]:
                rows = [observation(v, spectrum, error) for v in frequencies]
                trial = self.api["trial_polynomial"](rows)
                raw = self.api["joint_reading"](trial, w)
                new, _ = m["point"](rows, w, trial)
                old, _ = m["point"](rows, w)
                for i, value in enumerate(expected):
                    a, b = 2*i, 2*i+1
                    self.assertTrue(raw[a] <= value <= raw[b])
                    self.assertTrue(old[a] <= new[a] <= value <= new[b] <= old[b])
                    if not error and len(times) < len(rows):
                        self.assertEqual(new[a], new[b])

    def test_one_sided_boxes_need_the_correct_sign_for_each_reading(self):
        # The planted spectrum lies at a corner rather than the centre
        # that chose the polynomial. Allow unrelated error directions.
        rng = Random(8069)
        rates = list(map(F, ("0.1", "1", "10")))
        times = list(map(F, ("0.02", "0.25", "1.5", "20")))
        model = (times, list(map(F, (20, 10, 4, 8, 15))))
        planted = [direct(w, *model) for w in rates]
        for signs in product([-1, 1], repeat=6):
            rows = []
            for i, (w, (s, l)) in enumerate(zip(rates, planted, strict=True)):
                a, b = sorted((s, s+F(signs[2*i]*rng.randint(1, 100), 10000)))
                c, d = sorted((l, l+F(signs[2*i+1]*rng.randint(1, 100), 10000)))
                rows.append((w, a, b, c, d))
            trial = self.api["trial_polynomial"](rows)
            self.assertIsNotNone(trial)
            for w in map(F, ("0.25", "4", "13")):
                box = self.api["joint_reading"](trial, w)
                s, l = direct(w, *model)
                self.assertTrue(box[0] <= s <= box[1] and box[2] <= l <= box[3])
                # Verify scale and the reported endpoints independently of the fit.
                out = m["ranges"](rows, [(w, w)], scale=F(5, 4))
                for name, x in (("storage_Pa", s), ("loss_Pa", l)):
                    lo, hi = map(F, out[name])
                    self.assertTrue(lo <= x*F(5, 4) <= hi)

    def test_problem_size_does_not_exceed_integer_printing_limit(self):
        rng = Random(1001)
        freq = sorted(F(rng.randrange(10**(12+i*12//8), 10**(13+i*12//8)), 10**12) for i in range(8))
        model = [1/f for f in freq], [F(10000)]+[F(13000000)]*8
        rows = []
        for w in freq:
            s, l = [F(int(x*10**12), 10**12) for x in direct(w, *model)]
            rows.append((w, s-1, s+1, l-1, l+1))
        target = F("230.497530437522")
        result = m["ranges"](rows, [(target, target)])
        self.assertEqual(result["outward_decimal_places_Pa"], 30)
        values = m["point"](rows, target, self.api["trial_polynomial"](rows))[0]
        for i, key in enumerate(("storage_Pa", "loss_Pa")):
            lo, hi = map(F, result[key])
            self.assertTrue(0 <= values[2*i]-lo <= F(1, 10**30))
            self.assertTrue(0 <= hi-values[2*i+1] <= F(1, 10**30))
            self.assertTrue(lo <= direct(target, *model)[i] <= hi)

    def test_angular_and_hertz_commands_without_invented_times(self):
        def run(*opts):
            out = subprocess.run([sys.executable, "-IB", "-Werror", HERE/"dma.py", "-", "--unlisted-times", *opts],
                                 input=self.mixed, capture_output=True, timeout=60)
            self.assertEqual((out.returncode, out.stderr), (0, b""))
            return out.stdout
        opts = ("--omega", "30", "--target", "7700000", "3200000")
        self.assertIn(b"All meet both limits", run(*opts))
        self.assertIn(b"No nonnegative spectrum on this grid", run(*opts, "--tau", "1"))
        self.assertEqual(json.loads(run(*opts, "--json"))["tau_s"], [])
        text = run("--at-hz", "26.85", "5")
        self.assertIn(b"5 Hz", text)
        self.assertNotIn(b"on the grid", text)
        hz = json.loads(run("--at-hz", "26.85", "5", "--json"))
        self.assertEqual(hz["temperature_K"], "300")
        for w in map(F, hz["omega_bounds_rad_s"]):
            target = direct(w, [F(1, 10), F(1, 50)], [F(2000000), F(5200000), F(3770000)])
            for key, exact in zip(("storage_Pa", "loss_Pa"), target, strict=True):
                lo, hi = map(F, hz["arbitrary_times"][key])
                self.assertTrue(lo <= exact <= hi)

class Counterexamples(unittest.TestCase):
    def test_fixed_time_feasibility_against_independent_vertex_enumeration(self):
        rng = Random(5571)
        for i in range(34):
            tau, w = F(rng.randrange(1, 30), 10), F(rng.randrange(1, 20), 10)
            spectrum = ([tau], [F(rng.randrange(100)), F(rng.randrange(1, 250))])
            rows = [observation(f, spectrum, F(i % 11)) for f in (F(1, 3), F(1), F(3))]
            s, l = direct(w, *spectrum)
            ceiling = max(F(0), s + (0 if i%3 == 0 else rng.randrange(-18, 18)))
            floor = max(F(0), l + (0 if i%3 == 0 else rng.randrange(-20, 20)))
            # The independent vertex reader also accepts exact fractions.
            raw = ("header\n"+"".join(",,,,,,"+",".join(map(str, row))+"\n" for row in rows)).encode()
            for t in (tau, tau*F(21, 20)):
                for passing in (True, False):
                    vertices = iso["vertices"](raw, [t], w, cap=ceiling if passing else None)
                    expected = any((a <= ceiling and b >= floor) == passing for a, b in vertices)
                    result = m["one_mode"](rows, w, t, ceiling, floor, passing)
                    self.assertEqual(result is not None, expected, (i, t, w, passing))
                    if result is None:
                        continue
                    self.assertGreaterEqual(min(result), 0)
                    for f, x, y, u, v in rows:
                        a, b = direct(f, [t], result)
                        self.assertTrue(x <= a <= y and u <= b <= v)
                    a, b = direct(w, [t], result)
                    self.assertEqual(a <= ceiling and b >= floor, passing)

    def test_find_a_pass_and_keep_a_miss_inconclusive(self):
        def question(ceiling, floor):
            return analyze(TWO, "1", ["1"], target=[ceiling, floor], unlisted_times=True)
        result = question("5250000", "4250000")
        self.assertEqual(result["target"]["satisfying_spectra"], "none")
        out = result["arbitrary_times"]
        self.assertEqual(out["decision"], "opposite_witnesses")
        witness = out["counterexample"]
        self.assertTrue(witness["meets_both"])
        self.assertLessEqual(F(witness["storage_Pa"]), 5250000)
        self.assertGreaterEqual(F(witness["loss_Pa"]), 4250000)
        self.assertTrue(1 <= out["trial_count"] <= 9)
        self.assertEqual(result["tau_s"], ["1"])
        miss = question("5300000", "4700000")
        self.assertEqual(miss["target"]["satisfying_spectra"], "none")
        self.assertEqual(miss["arbitrary_times"]["decision"], "unresolved")
        self.assertNotIn("counterexample", miss["arbitrary_times"])
        self.assertNotIn("trial_count", question("5850000", "4190000")["arbitrary_times"])

    def test_trial_times_rescale_and_can_collapse_to_one_point(self):
        for factor in (F(1, 10**8), F(1), F(10**10)):
            spec = [F(3, 2)/factor], [F(100), F(50)]
            rows = [observation(w*factor, spec) for w in (F(1, 2), F(2))]
            self.assertEqual(list(m["trial_times"](rows, factor)), spec[0])
            flat = [(w*factor, F(1), F(1), F(0), F(0)) for w in (1, 2)]
            self.assertTrue(all(t > 0 for t in m["trial_times"](flat, factor)))
            self.assertIsNone(m["one_mode"](flat, factor, F(1), F(1), F(0), False))
            self.assertEqual(m["one_mode"](flat, factor, F(1), F(1), F(0), True), (1, 0))

    def test_master_time_and_weights_are_in_reference_units(self):
        rows = TWO.decode().splitlines()
        def sweep(t, frequencies, pct):
            data = [rows[0]]
            for line, w in zip(rows[1:], frequencies, strict=True):
                fields = line.split(",")
                fields[3], fields[6] = t, w
                fields[7:] = [str(int(v)*pct//100) for v in fields[7:]]
                data.append(",".join(fields))
            return ("\n".join(data)+"\n").encode()
        raw = [sweep("283.2425", ["0.25", "1"], 95), TWO,
               sweep("313.0575", ["1", "4"], 105)]
        result = multi["check"](raw, temperature="313.0575", omega="2", tau=["1"],
                                target=["5985000", "4462500"], unlisted_times=True)
        self.assertEqual(result["target"]["satisfying_spectra"], "all")
        witness = result["arbitrary_times"]["counterexample"]
        self.assertEqual(witness["a_T"], ["2", "1", "1/2"])
        self.assertFalse(witness["meets_both"])
        tau = F(witness["tau_s"])
        weights = [F(witness["equilibrium_Pa"]), *map(F, witness["weights_Pa"])]
        for sweep_raw, shift, pct in zip(raw, map(F, witness["a_T"]), [95, 100, 105], strict=True):
            for w, a, b, c, d in iso["d"]["sweep"](sweep_raw)[1]:
                s, l = direct(w, [shift*tau], [v*pct/100 for v in weights])
                self.assertTrue(a <= s <= b and c <= l <= d)
        s, l = direct(F(2), [tau/2], [v*105/100 for v in weights])
        self.assertEqual((s, l), (F(witness["storage_Pa"]), F(witness["loss_Pa"])))
        self.assertGreater(s, 5985000)

    def test_replay_rejects_false_witnesses(self):
        rows = iso["d"]["sweep"](TWO)[1]
        target = dict(storage_max_Pa="5700000", loss_min_Pa="4250000", satisfying_spectra="all")
        trial = m["challenge"](rows, F(1), F(1), target)[1]
        tau, spring, weight = trial
        replay = iso["d"]["verify_counterexample"]
        for altered in [(-tau, spring, weight), (tau, -spring, weight), (tau, spring, -weight),
                        (tau, spring+1000000, weight), (F(1), F(1000000), F(9000000))]:
            with self.assertRaises(ValueError):
                replay(rows, F(1), F(1), target, altered)
        with self.assertRaises(ValueError):
            replay([*rows, (F(1), F(1), F(1), F(0), F(0))], F(1), F(1), target, trial)

    def test_cli_includes_the_spectrum_only_with_unlisted_times(self):
        args = ["--omega", "1", "--tau", "1", "--target", "5700000", "4250000"]
        def run(*extra):
            cmd = [sys.executable, "-IB", "-Werror", HERE/"dma.py", "-", *args, *extra]
            r = subprocess.run(cmd, input=TWO, capture_output=True, timeout=60)
            self.assertEqual(r.returncode, 0, r.stderr)
            return r.stdout.decode()
        baseline = json.loads(run("--json"))
        result = json.loads(run("--unlisted-times", "--json"))
        self.assertNotIn("arbitrary_times", baseline)
        self.assertEqual(result["target"], baseline["target"])
        witness = result["arbitrary_times"]["counterexample"]
        self.assertIn("time of "+witness["tau_s"]+" s · fails", run("--unlisted-times"))


class Readings(unittest.TestCase):
    def encloses(self, bound, exact):
        for key, value in zip(("storage_Pa", "loss_Pa"), exact, strict=True):
            lo, hi = map(F, bound[key])
            self.assertLessEqual(lo, value)
            self.assertLessEqual(value, hi)

    def test_cycle_rate_at_recorded_temperature_and_both_cli_formats(self):
        raw = iso["wide_sweep"]()
        opts = ["--at-hz", "33", "1", "--tau", "1", "--unlisted-times"]
        def run(*extra):
            r = subprocess.run([sys.executable, "-IB", "-Werror", HERE/"dma.py", "-", *opts, *extra],
                               capture_output=True, input=raw, timeout=60)
            self.assertEqual(r.returncode, 0, r.stderr)
            return r.stdout.decode()
        text = run()
        self.assertIn("Unlisted times allowed", text)
        self.assertIn("9,777,659.29", text)
        answer = json.loads(run("--json"))
        outer = answer.pop("arbitrary_times")
        self.assertEqual(len(outer["endpoints"]), 2)
        for w in iso["cycle_bounds"]():
            self.encloses(outer, direct(w, [F(1)], [F(1000000), F(9000000)]))
        for key in ("storage_Pa", "loss_Pa"):
            lo, hi = map(F, outer[key])
            self.assertLess(hi-lo, F(1, 1000))
        original = analyze(raw, None, ["1"], at_hz=["33", "1"])
        self.assertEqual({**answer, "scope": original["scope"]}, original)
        self.assertIn("arbitrary_times", answer["scope"])

    def test_every_retained_shift_witness_remains_possible_and_sources_named(self):
        raw, args = multi["WIDE"], multi["TIED"]
        result = multi["check"](raw, **args, unlisted_times=True)
        self.assertEqual(len(result["alternatives"]), 9)
        for alt in result["alternatives"]:
            outer = alt["arbitrary_times"]
            for prop, side in product(("storage", "loss"), ("low", "high")):
                w = F(alt["reduced_omega_rad_s"])
                point = alt[prop][side]
                exact = direct(w, [F(1)], [F(point["equilibrium_Pa"]), *map(F, point["weights_Pa"])])
                self.encloses(outer, exact)
                self.encloses(result["arbitrary_times"], exact)
            endpoint, = outer["endpoints"]
            self.assertEqual(endpoint["omega_rad_s"], alt["reduced_omega_rad_s"])
            freqs = {row["omega_rad_s"] for row in alt["master"]}
            for key in ("storage_sources_rad_s", "loss_sources_rad_s"):
                for sources in endpoint[key]:
                    self.assertTrue(1 <= len(sources) == len(set(sources)) <= 2)
                    self.assertLessEqual(set(sources), freqs)

    def test_temperature_density_and_shift_envelopes_in_master_units(self):
        opts = dict(omega=None, target=None, at_hz=["33", "0.2"], laws=["0.001", "5"], unlisted_times=True)
        result = multi["check"](**opts, vertical="rho_t", density=["994"]*3, predict_density="1491")
        answer = result["prediction"]
        self.assertEqual(answer["claim_class"], "Estimated")
        self.assertFalse(answer["admitted"])
        self.assertEqual(answer["grants"], [])
        factor = F("306.15")/F("298.15")*F(3, 2)
        for item in answer["alternatives"]:
            bounds = item["arbitrary_times"]
            for family in item["families"].values():
                a, b = map(F, family["reduced_omega_rad_s"])
                for j in range(9):
                    w = a+(b-a)*j/8
                    values = direct(w, [F(1)], [1000000*factor, 9000000*factor])
                    self.encloses(bounds, values)
                    self.encloses(answer["arbitrary_times"], values)
        failed = multi["check"](**(opts | dict(at_hz=["33", "1"])))
        self.assertEqual(failed["code"], "FCHEM-PROT-OUT-OF-BAND")
        self.assertNotIn("arbitrary_times", failed["prediction"])
        with self.assertRaises(multi["Refused"]):
            multi["check"](laws=opts["laws"], predict_hold=["305", "1", "100"], unlisted_times=True)

    def test_forecast_and_recorded_question_do_not_pool_their_answers(self):
        opts = dict(laws=["0.001", "5"], predict=["305.60375", "1.41421356"], unlisted_times=True)
        out = multi["check"](**opts)
        self.assertEqual(out["arbitrary_times"]["decision"], "all")
        self.assertNotIn("decision", out["prediction"]["arbitrary_times"])
        self.assertNotEqual(out["arbitrary_times"]["storage_Pa"], out["prediction"]["arbitrary_times"]["storage_Pa"])
        for args in ([], ["--json"]):
            r = subprocess.run(
                [sys.executable, "-IB", "-Werror", HERE/"superpose.py", *multi["FILES"],
                 "--reference", "298.15", "--vertical", "t", "--glass-events", "1", "--first-order", "none",
                 "--factors", "0.5", "1", "2", "--tau", "0.1", "1", "10", "--omega", "1",
                 "--target", "5500000", "4500000", "--unlisted-times", "--laws", *opts["laws"],
                 "--predict", *opts["predict"], *args],
                capture_output=True, timeout=60)
            self.assertEqual(r.returncode, 0, r.stderr)
            if args:
                self.assertEqual(json.loads(r.stdout), out)
            else:
                self.assertEqual(r.stdout.count(b"Unlisted times allowed"), 2)


if __name__ == "__main__":
    unittest.main()
