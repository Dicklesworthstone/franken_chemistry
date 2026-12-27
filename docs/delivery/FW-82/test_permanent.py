"""Independent shear checks. Run with --fchem PATH for the live network and ledger checks."""
import argparse
from copy import deepcopy
from fractions import Fraction as F
from hashlib import sha256
from itertools import combinations, product
from math import prod
import json
from pathlib import Path
import random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
PROGRAM = HERE / "permanent.py"
SAMPLE = HERE / "synthetic-shear.csv"
COATING = HERE / "synthetic-shear-recipe.csv"
NETWORK = HERE / "dry-network.args"
RECIPE = HERE.parents[2] / "annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml"
FRESH = "Same synthetic whole dry batch before any damage and with no additional permanent terms"
PU = runpy.run_path(str(HERE / "recipe_shear.py"))
LEDGER = HERE.parents[2] / "annex/fchem-durability/examples/inputs/network-plateau.ledger"
P = runpy.run_path(str(PROGRAM))
DRY = runpy.run_path(str(HERE / "dry_reference.py"))
DMA = P["DMA"]
analyze, pair_cap, compare = P["analyze"], P["pair_cap"], P["compare"]
Refused = P["Refused"]
# Independent complex-modulus arithmetic and brute-force intersections, no optimizer.
iso = runpy.run_path(str(HERE / "test_dma.py"))
direct, vertices = iso["direct"], iso["vertices"]
RAW = SAMPLE.read_bytes()
Q = "after-quarter-cleavage"
PREMISE = "Synthetic shear on the declared dry film after the first cleavage, with no other permanent spring"


def sweep(*readings):
    header, first, _ = RAW.splitlines()
    prefix = first.rsplit(b",", 5)[0]
    return header + b"\n" + b"".join(prefix + b"," + row + b"\n" for row in readings)


def check_fit(test, fit, times, raw=RAW):
    point = tuple(map(F, [fit["equilibrium_Pa"], *fit["weights_Pa"]]))
    test.assertGreaterEqual(min(point), 0)
    for line in raw.splitlines()[1:]:
        w, a, b, c, d = map(F, line.decode().split(",")[6:])
        s, l = direct(w, times, point)
        test.assertTrue(a <= s <= b and c <= l <= d, (line, point, s, l))


def run(*args, raw=None):
    return subprocess.run([sys.executable, "-IB", "-Werror", PROGRAM, *args], input=raw,
                          capture_output=True, timeout=60)


def answer(test, *args, raw=None, error=None):
    result = run(*args, "--json", raw=raw)
    test.assertEqual(result.returncode, 2 if error else 0, (result.stderr, result.stdout[:400]))
    test.assertFalse(result.stderr)
    doc = json.loads(result.stdout)
    test.assertIs(doc["admitted"], False)
    test.assertEqual(doc["grants"], [])
    if error:
        test.assertEqual(doc["claim_class"], "Refused")
        test.assertEqual(doc["code"], error, doc)
        test.assertTrue(doc["next_actions"][0])
    else:
        test.assertEqual(doc["claim_class"], "Estimated")
        test.assertEqual(doc["product_verdict"], "Indeterminate")
    return doc


class AnyTimes(unittest.TestCase):
    def test_sharp_on_single_mode_even_when_extremely_fast_or_slow(self):
        for tau in map(F, ("1e-14", "0.1", "1", "1e13")):
            for spring, weight in ((F(0), F(0)), (F(4), F(0)), (F(0), F(6)), (F(7, 3), F(17, 5))):
                rows = []
                for w in map(F, ("1e-12", "1", "1.000000000001", "1e12")):
                    s, l = direct(w, [tau], [spring, weight])
                    rows.append((w, s, s, l, l))
                for first, second in combinations(rows, 2):
                    self.assertEqual(pair_cap(first, second), spring)

    def test_contains_exact_and_widened_multimode_spectra(self):
        rng = random.Random(97009)
        for case in range(96):
            times = [F(rng.randrange(1, 40), rng.randrange(1, 40)) for _ in range(2 + case % 6)]
            weights = [F(rng.randrange(0, 30), rng.randrange(1, 40)) for _ in range(len(times)+1)]
            readings = []
            for w in map(F, ("0.001", "0.999999999999", "1", "10000")):
                s, l = direct(w, times, weights)
                readings.append((w, s, s, l, l))
            for first, second in combinations(readings, 2):
                exact = pair_cap(first, second)
                self.assertGreaterEqual(exact, weights[0])
                def widen(row):
                    w, a, b, c, d = row
                    ds, dl = F(rng.randrange(0, 6), 31), F(rng.randrange(0, 7), 37)
                    return w, max(F(0), a-ds), b+ds, max(F(0), c-dl), d+dl
                self.assertGreaterEqual(pair_cap(widen(first), widen(second)), exact)

    def test_cross_frequency_contradictions_and_lossless_cases(self):
        for first, second in [
                ((1, 1, 1, 0, 1), (2, 3, 3, 0, 1)),  # step too large
                ((1, 1, 1, 1, 1), (2, 1, 1, 1, 1)),  # strictly increasing
                ((1, 1, 2, 1, 1), (2, 1, 2, 2, 2)),  # maximum possible loss ratio is strict
                ((1, 1, 2, 2, 2), (2, 1, 2, 1, 1)),
                ((1, 2, 3, 1, 2), (2, 0, 1, 1, 2)),  # storage decreases
                ((1, 0, 1, 4, 4), (2, 2, 2, 3, 3)),  # requires negative spring
                ((1, 1, 3, 0, 0), (2, 1, 4, 1, 1))]:
            self.assertIsNone(pair_cap(tuple(map(F, first)), tuple(map(F, second))), (first, second))
        result = analyze(sweep(b"10,0,3,0,0", b"20,1,4,0,2"), ["1", "2"])
        self.assertEqual(result["arbitrary_times"]["upper_Pa"], "3")
        for end, value in (("low", "1"), ("high", "3")):
            self.assertEqual(result["grid"][end], {"equilibrium_Pa": value, "weights_Pa": ["0", "0"]})
        bad = analyze(sweep(b"10,1,3,0,0", b"20,1,4,1,1"), ["1"])
        self.assertEqual(bad["arbitrary_times"]["status"], "inconsistent")
        self.assertEqual(bad["grid"], {"status": "no_sweep_fit"})
        self.assertEqual(compare(None, bad["arbitrary_times"], (F(0), F(1)))["arbitrary_times"],
                         "inconsistent_sweep")

    def test_all_pairs_including_nonadjacent(self):
        raw = RAW + RAW.splitlines()[1].replace(b"10,2738000,2740000,2000000,2000000",
                                                b"15,0,5000000,0,5000000") + b"\n"
        general = analyze(raw, ["0.1"])["arbitrary_times"]
        self.assertEqual((general["upper_Pa"], general["status"], general["pair_rad_s"]),
                         ("740000", "necessary_only", ["10", "20"]))


class ListedTimes(unittest.TestCase):
    def test_exact_projection_matches_all_vertices_and_both_fits(self):
        for raw in (RAW, sweep(b"1,2,7,1,4", b"2,4,10,0,6", b"3,6,9,2,4"),
                    sweep(b"1,2,8,1,1", b"2,2,6,1,4"), sweep(b"1,1,3,1,2", b"2,1,3,0,1")):
            for grid in (["0.1"], ["1"], ["0.1", "1"], ["0.5", "2"]):
                times = list(map(F, grid))
                expected = [s for s, _ in vertices(raw, times, F(0))]
                result = analyze(raw, grid)["grid"]
                if not expected:
                    self.assertEqual(result, dict(status="no_sweep_fit"))
                    continue
                for end, value in (("low", min(expected)), ("high", max(expected))):
                    self.assertEqual(F(result[end]["equilibrium_Pa"]), value)
                    check_fit(self, result[end], times, raw)

    def test_interpolation_and_scope(self):
        times = [F(1, 10)]
        left, right = (F(738000), F(4000000)), (F(740000), F(4000000))
        limit = analyze(RAW, ["0.1"])["arbitrary_times"]
        for lo, hi, grid, general in [
                (738000, 740000, "compatible", "compatible"), (740000, 740000, "compatible", "compatible"),
                (737999, 738000, "partial_overlap", "compatible"),
                (739063, 740001, "partial_overlap", "partial_overlap"),
                (739063, 739064, "compatible", "compatible"),
                (0, 737999, "excluded", "compatible"), (740001, 2700000, "excluded", "excluded")]:
            row = compare((left, right), limit, (F(lo), F(hi)))
            self.assertEqual((row["grid"], row["arbitrary_times"]), (grid, general))
            if grid == "excluded":
                self.assertNotIn("overlap", row)
                continue
            for end, value in (("low", max(738000, lo)), ("high", min(740000, hi))):
                fit = row["overlap"][end]
                self.assertEqual(F(fit["equilibrium_Pa"]), value)
                check_fit(self, fit, times)
        self.assertEqual(compare((left, left), limit, (left[0], left[0]))["grid"], "compatible")

    def test_repeated_rows_intersected_strain_and_budget(self):
        line = RAW.splitlines()[1] + b"\n"
        narrower = analyze(RAW + line.replace(b"2740000", b"2739000"), ["0.1"])
        self.assertEqual(narrower["readings"], 3)
        self.assertEqual(narrower["grid"]["high"]["equilibrium_Pa"], "739000")
        for raw, code in ((RAW + line.replace(b"2738000,2740000", b"1,2"), DMA["INVALID"]),
                          (RAW.replace(b"shear", b"tension"), P["MISMATCH"]),
                          (RAW.replace(b",0.001,", b",0.003,"), "FCHEM-PROT-STRAIN-DOMAIN"),
                          (RAW.replace(b",0.001,", b",0.002,", 1), P["MISMATCH"]),
                          (RAW.replace(b",300,", b",301,", 1), "FCHEM-PROT-TTS-INVALID"),
                          (RAW.replace(b",300,", b",300,1,", 1), DMA["INVALID"])):
            with self.assertRaises(Refused) as raised:
                analyze(raw, ["0.1"])
            self.assertEqual(raised.exception.code, code)
        with self.assertRaises(Refused) as raised:
            analyze(RAW, ["0.1"], pivots=0)
        self.assertEqual(raised.exception.code, DMA["BUDGET"])

    def test_public_replay_uses_all_inputs_and_calculations(self):
        base = (SAMPLE, "--tau", "0.1")
        result = answer(self, "-", "--tau", "0.1", raw=RAW)
        self.assertNotIn("members", result)
        self.assertEqual(result["input_sha256"], sha256(RAW).hexdigest())
        payload = json.dumps(result).encode()
        self.assertEqual(answer(self, *base, "--check", "-", raw=payload), result)
        for bad in (payload.replace(b"738000", b"0"), b'{"admitted":false,' + payload[1:],
                    payload.replace(b"false", b"0"), payload + b" " * 1048576):
            answer(self, *base, "--check", "-", raw=bad, error="FCHEM-GYM-WITNESS-SCOPE")
        answer(self, SAMPLE, "--tau", "0.1", "1", "--check", "-", raw=payload, error="FCHEM-GYM-WITNESS-SCOPE")
        for arg in (("--tau", "1"), ("--query", Q), ("--product",), ("--ledger", "-", "--check", "-")):
            answer(self, *base, *arg, error=DMA["INVALID"])
        self.assertIn(b"738,000.00 to 740,000.00 Pa", run(*base).stdout)


MIXED = HERE / "synthetic-shear-mixed.csv"
JOINT = P["SPRING"]


def joint(rows):
    return JOINT["assess"](rows, P["arbitrary_cap"](rows))


def padded(margin):
    header, *points = MIXED.read_bytes().splitlines()
    result = [header]
    for point in points:
        prefix, a, b, c, d = point.rsplit(b",", 4)
        bounds = int(a)-margin, int(b)+margin, int(c)-margin, int(d)+margin
        result.append(prefix + b"," + ",".join(map(str, bounds)).encode())
    return b"\n".join(result) + b"\n"


def independently_replay_move(test, rows, move):
    """Build and solve the complex response equations directly, then eliminate in ascending order."""
    delta = move["sign"] * F(2)**move["power_of_two_Pa"]
    n = len(rows)
    equations = []
    for w, a, b, c, d in rows:
        storage, loss = (a+b)/2, (c+d)/2
        if F(move["omega_rad_s"]) == w:
            if move["channel"] == "storage":
                storage += delta
            else:
                loss += delta
        test.assertTrue(a <= storage <= b and c <= loss <= d)
        # Multiply the other n-1 denominators into each of the two kernels.
        poly = [F(1)]
        for v, *_ in rows:
            if v != w:
                poly = [u+z/(v*v) for u, z in zip([*poly, 0], [0, *poly], strict=True)]
        equations.append(([k for q in poly for k in (q, F(0))], storage))
        equations.append(([k for q in poly for k in (F(0), q/w)], loss))
    m = iso["face_intersection"](equations)
    for start in (0, 1):
        h = [[m[i+j+start] for j in range(n)] for i in range(n)]
        for i in range(n):
            test.assertGreater(h[i][i], 0)
            for j in range(i+1, n):
                factor = h[j][i]/h[i][i]
                h[j] = [a-factor*b for a, b in zip(h[j], h[i], strict=True)]


def off_grid_fit(test, spring, raw):
    # An independent pair of rational rates. Solve for the two weights from the two
    # loss equations alone. Check storage at both ends and for convex combinations.
    times = [F(100), F(125000, 1250289), F(1, 10)]
    a, b, c, d = [w*t/(1+(w*t)**2) for w, t in product((10, 20), times[:2])]
    h = (2000000*d-1600000*b)/(a*d-b*c)
    k = (1600000*a-2000000*c)/(a*d-b*c)
    r = F(spring)/740000
    check_fit(test, dict(equilibrium_Pa=spring, weights_Pa=[(1-r)*h, (1-r)*k, r*4000000]), times, raw)


class UncertainReadings(unittest.TestCase):
    def test_exact_losses_both_endpoints_and_direct_three_mode_mixtures(self):
        raw = COATING.read_bytes()
        result = analyze(raw)
        projection = result["arbitrary_times"]
        self.assertEqual((projection["status"], projection["lower_Pa"], projection["upper_Pa"],
                          projection["upper_included"]), ("exact_projection", "0", "740000", True))
        move = projection["attainable"]["zero_spring_move"]
        independently_replay_move(self, DMA["sweep"](raw)[1], move)
        for spring in (0, 1, 727633, 735500, 738000, 739000, 740000):
            off_grid_fit(self, spring, raw)
        self.assertEqual(JOINT["membership"](740000, 740001, projection), "partial_overlap")
        self.assertEqual(JOINT["membership"](740001, 740001, projection), "excluded")

    def test_move_respects_the_actual_uncertain_channel_in_128_planted_sweeps(self):
        rng = random.Random(56201)
        modes = set()
        for case in range(128):
            n = 2 + (case % 4)
            # Rates well above the band keep both real and imaginary parts of
            # the vanishing polynomial nonzero at every observation.
            rates = list(map(F, rng.sample(range(220, 441), n-1)))
            times = [1/x for x in rates]
            freq = list(map(F, sorted(rng.sample(range(2, 50), n))))
            weights = [F(100)] + [F(rng.randrange(100, 501), 7) for _ in rates]
            rows = []
            for w in freq:
                s, l = direct(w, times, weights)
                rows.append((w, s, s, l, l))
            orig = joint(rows)
            self.assertEqual((orig["lower_Pa"], orig["upper_Pa"]), ("100", "100"))
            i = rng.randrange(n)
            w, s, _, l, _ = rows[i]
            room = min(s, l, F(1, 10**(case % 12)))/2
            if rng.choice((True, False)):
                rows[i] = (w, s-room, s+room, l, l)
                channel = "storage"
            else:
                rows[i] = (w, s, s, l-room, l+room)
                channel = "loss"
            report = joint(rows)
            move = report["attainable"]["zero_spring_move"]
            self.assertEqual((F(move["omega_rad_s"]), move["channel"]), (w, channel))
            self.assertEqual(JOINT["membership"](0, 100, report), "compatible")
            independently_replay_move(self, rows, move)
            modes.add((channel, move["sign"]))
        self.assertEqual(len(modes), 4)

    def test_no_unearned_softening_at_zero_slope_or_missing_readings(self):
        # One uncertain loss at the mode's peak has zero first derivative
        # on the null direction. Its width cannot be used as storage slack.
        rows = [(w, (a+b)/2, (a+b)/2, c, d) for w, a, b, c, d in DMA["sweep"](RAW)[1]]
        centre = joint(rows)
        self.assertEqual((centre["lower_Pa"], centre["upper_Pa"]), ("739000", "739000"))
        rows[0] = (*rows[0][:3], F(1999999), F(2000001))
        result = joint(rows)
        self.assertEqual(result["attainable"]["lower_Pa"], "739000")
        self.assertEqual(JOINT["membership"](0, 0, result), "unresolved")
        # With a third exact storage and loss, the central forms are both singular.
        rows[0] = (F(10), F(2738000), F(2740000), F(2000000), F(2000000))
        s, l = direct(F(40), [F(1, 10)], [F(739000), F(4000000)])
        rows.append((F(40), s, s, l, l))
        self.assertNotIn("zero_spring_move", joint(rows)["attainable"])
        # One exact zero loss forces a spring. A central storage interval alone cannot replace it.
        zero = joint([(F(w), F(6), F(8), F(0), F(0)) for w in (1, 2)])
        self.assertEqual(zero["attainable"]["lower_Pa"], "6")
        self.assertNotIn("zero_spring_move", zero["attainable"])

    def test_lossless_measurement_forces_a_positive_floor_even_outside_the_anchors(self):
        raw = sweep(b"10,0,3,0,0", b"20,1,4,0,2")
        region = analyze(raw)["arbitrary_times"]
        self.assertEqual((region["lower_Pa"], region["upper_Pa"]), ("1", "3"))
        self.assertEqual(JOINT["membership"](0, 0, region), "excluded")
        self.assertEqual(JOINT["membership"](1, 3, region), "compatible")
        self.assertIn(b"from 1.00 through 3.00", run("-", raw=raw).stdout)
        rows = [(F(i), F(1), F(5), F(0), F(3)) for i in range(1, 33)]
        rows[1] = (F(2), F(3), F(4), F(0), F(3))
        rows[2] = (F(3), F(2), F(3), F(0), F(2))
        result = joint(rows)
        self.assertEqual(result["pure_spring_rad_s"], ["2", "3"])
        self.assertEqual((result["lower_Pa"], result["upper_Pa"]), ("3", "3"))
        rows[-1] = (F(32), F(4), F(5), F(0), F(3))
        self.assertEqual(joint(rows)["status"], "inconsistent")

    def test_move_is_checked_and_visible(self):
        base = answer(self, COATING)
        text = run(COATING)
        self.assertIn(b"512 Pa above", text.stdout)
        self.assertIn(b"through 740,000.00 Pa", text.stdout)
        base["arbitrary_times"]["attainable"]["zero_spring_move"]["sign"] *= -1
        answer(self, COATING, "--check", "-", raw=json.dumps(base).encode(), error="FCHEM-GYM-WITNESS-SCOPE")


class WholeSweep(unittest.TestCase):
    def test_recover_the_weighted_rate_moments_and_identified_spring(self):
        rng = random.Random(7731)
        for case in range(128):
            count = 2 + case % 5
            frequencies = sorted(F(x, 10) for x in rng.sample(range(1, 111), count))
            rates = [F(0)] + [F(x, 23) for x in rng.sample(range(1, 83), (case//5) % (count+2))]
            weights = [F(0) if case % 3 == 0 else F(37)] + [F(rng.randrange(1, 81), 17) for _ in rates[1:]]
            denom = [prod(1+(x/w)**2 for w in frequencies) for x in rates]
            moments = [sum(mass*x**i/d for x, mass, d in zip(rates, weights, denom, strict=True))
                       for i in range(2*count)]
            rows, boxes = [], []
            for w in frequencies:
                s, l = direct(w, [1/r for r in rates[1:]], weights)
                rows.append((w, s, s, l, l))
                eps = F(rng.randrange(1, 5), 101)
                boxes.append((w, max(F(0), s-eps), s+eps, max(F(0), l-eps), l+eps))
            self.assertEqual(JOINT["moments"](rows)[0], moments)
            exact = joint(rows)
            self.assertEqual(exact["status"], "exact_projection")
            self.assertEqual(exact["rate_rank"], min(count, len(rates)-1))
            self.assertEqual(JOINT["membership"](weights[0], weights[0], exact), "compatible")
            if len(rates)-1 < count:
                self.assertTrue(exact["upper_included"])
                self.assertEqual(F(exact["lower_Pa"]), weights[0])
                self.assertEqual(F(exact["upper_Pa"]), weights[0])
            else:
                self.assertFalse(exact["upper_included"])
                self.assertEqual(F(exact["lower_Pa"]), 0)
                self.assertGreater(F(exact["upper_Pa"]), weights[0])
            widened = joint(boxes)
            self.assertGreaterEqual(F(widened["upper_Pa"]), F(exact["upper_Pa"]))
            self.assertLessEqual(F(widened["upper_Pa"]), F(widened["pair_upper_Pa"]))
            self.assertNotEqual(JOINT["membership"](weights[0], weights[0], widened), "excluded")

    def test_continuous_rate_distribution_and_strict_limit(self):
        # Take dW = product(1+x^2/w_i^2) dx on [0,1]. Integrating each
        # response cancels a different factor, leaving an ordinary polynomial.
        # The normalized moments are 1/(k+1). The minimum integral of p^2
        # with p(0)=1 follows from the shifted Legendre norms, 1/n^2.
        for n in range(2, 9):
            freq = list(map(F, range(1, n+1)))
            readings = []
            for w in freq:
                poly = [F(1)]
                for v in freq:
                    if v != w:
                        poly = [a+b/v**2 for a, b in zip([*poly, 0], [0, *poly], strict=True)]
                s = sum(a/(2*i+1) for i, a in enumerate(poly))
                l = sum(a/(w*(2*i+2)) for i, a in enumerate(poly))
                readings.append((w, s, s, l, l))
            result = joint(readings)
            self.assertEqual(result["status"], "exact_projection")
            self.assertEqual(F(result["upper_Pa"]), F(1, n*n))
            self.assertFalse(result["upper_included"])

    def test_dashpot_is_not_a_finite_rate_mode(self):
        rows = []
        for w in map(F, (1, 2, 3)):
            s, l = direct(w, [F(1)], [F(4), F(2)])
            l += w/10
            rows.append((w, s, s, l, l))
        self.assertEqual(P["arbitrary_cap"](rows)["status"], "necessary_only")
        general = joint(rows)
        self.assertEqual(general["status"], "inconsistent")
        self.assertIn("zero squared norm", general["reason"])

    def test_closed_and_open_endpoints_and_no_false_compatibility(self):
        portions = MIXED.read_bytes().splitlines(keepends=True)
        two = analyze(b"".join(portions[:3]))["arbitrary_times"]
        self.assertEqual((two["lower_Pa"], two["upper_Pa"], two["upper_included"]),
                         ("0", "291280000/129", False))
        cap = F(two["upper_Pa"])
        for interval, status in [((0, 0), "compatible"), ((0, cap-1), "compatible"),
                                 ((0, cap), "partial_overlap"), ((cap, cap+1), "excluded")]:
            self.assertEqual(JOINT["membership"](*interval, two), status)
        result = analyze(MIXED.read_bytes(), ["0.1", "0.02"])
        self.assertEqual(result["grid"]["low"], result["grid"]["high"])
        check_fit(self, result["grid"]["high"], [F(1, 50), F(1, 10)], MIXED.read_bytes())
        all_three = result["arbitrary_times"]
        self.assertEqual(all_three["lower_Pa"], all_three["upper_Pa"])
        self.assertEqual(all_three["upper_Pa"], "2000000")
        self.assertEqual(all_three["square_coefficients"], ["1", "-3/25", "1/500"])
        _, rows = DMA["sweep"](MIXED.read_bytes())
        for selected in combinations(rows, 2):
            self.assertEqual(JOINT["membership"](2217190, 2217191, joint(list(selected))), "compatible")
        self.assertEqual(JOINT["membership"](0, 1999999, all_three), "excluded")
        self.assertEqual(JOINT["membership"](2000000, 2000000, all_three), "compatible")

    def test_uncertainty_keeps_upper_exclusion_but_allows_zero(self):
        raw = padded(1000)
        result = analyze(raw, ["0.02", "0.1"])
        self.assertEqual(result["grid"]["low"]["equilibrium_Pa"], "1997500")
        general = result["arbitrary_times"]
        self.assertEqual(general["status"], "necessary_only")
        self.assertEqual(general["upper_Pa"], "126439000/63")
        self.assertEqual(general["attainable"], dict(lower_Pa="0", upper_Pa="2001000", upper_included=True,
                                                     replacement_rate_per_s="1/200", replaced_spring_Pa="2000000"))
        for g in (0, 739063, 2000000):
            check_fit(self, {"equilibrium_Pa": g, "weights_Pa": [5200000, 3770000, 2000000-g]},
                      [F(1, 10), F(1, 50), F(200)], raw)
        self.assertEqual(JOINT["membership"](0, 2001000, general), "compatible")
        self.assertEqual(JOINT["membership"](2001001, 2001002, general), "unresolved")
        self.assertEqual(JOINT["membership"](2217190, 2217191, general), "excluded")
        # Independently reconstruct the integral of (1-x/10)^2 (1-x/50)^2
        # from the measured moments, visiting all 64 corners.
        _, rows = DMA["sweep"](raw)
        equations = []
        for i, (w, *_) in enumerate(rows):
            u, v = [r[0] for j, r in enumerate(rows) if j != i]
            q = [F(1), 1/u**2 + 1/v**2, 1/(u*v)**2]
            equations.extend(([q[0], 0, q[1], 0, q[2], 0], [0, q[0]/w, 0, q[1]/w, 0, q[2]/w]))
        poly = [F(1), -F(6, 25), F(23, 1250), -F(3, 6250), F(1, 250000), F(0)]
        values = []
        for corner in product(*(band for w, a, b, c, d in rows for band in [(a, b), (c, d)])):
            m = iso["face_intersection"](zip(equations, corner, strict=True))
            values.append(sum(a*b for a, b in zip(poly, m, strict=True)))
        self.assertEqual(max(values), F(general["upper_Pa"]))

    def test_impossible_centre_must_not_reject_boxes(self):
        bad = MIXED.read_bytes().replace(b"4745000,4745000", b"4744999,4744999")
        _, rows = DMA["sweep"](bad)
        self.assertEqual(P["arbitrary_cap"](rows)["status"], "necessary_only")
        self.assertEqual(analyze(bad)["arbitrary_times"]["status"], "inconsistent")
        repaired = bad.replace(b"4744999,4744999", b"4744998,4745000")
        result = analyze(repaired, ["0.02", "0.1"])
        self.assertEqual(result["arbitrary_times"]["status"], "necessary_only")
        self.assertNotIn("attainable", result["arbitrary_times"])
        self.assertEqual(result["grid"]["status"], "feasible")
        # A formal mass at infinite rate changes only the last moment.
        # Nonnegative forms alone would miss this inconsistency.
        moment = [F(1), F(0), F(0), F(1)]
        null, _, _ = JOINT["orthogonal"](moment, 0)
        self.assertIsNotNone(JOINT["orthogonal"](moment, 1))
        self.assertTrue(any(JOINT["image"](moment, null[0], 1)))

    def test_full_length_checks_unselected_rows_against_the_forced_response(self):
        times = [F(1, 91), F(1, 2), F(1, 5)]
        weights = [F(12), F(7), F(23), F(41)]
        rows = []
        for w in map(F, range(1, 33)):
            s, l = direct(w, times, weights)
            rows.append((w, s, s, l, l))
        result = joint(rows)
        self.assertEqual(len(result["anchors_rad_s"]), JOINT["MAX_ANCHORS"])
        self.assertEqual(result["status"], "exact_projection")
        self.assertEqual(result["upper_Pa"], "12")
        polynomial = list(map(F, result["rate_polynomial"]))
        self.assertEqual(len(polynomial), 4)
        for t in times:
            self.assertEqual(sum(a/t**i for i, a in enumerate(polynomial)), 0)
        for w in (F(1, 83), F(17), F(6, 19), F(10**14)):
            self.assertEqual(JOINT["determined"](JOINT["anchors"](rows), polynomial, w),
                             direct(w, times, weights))
        # Every pair still allows this change, but the entire table cannot.
        w, a, b, c, d = rows[1]
        rows[1] = w, a, b, c+F(1, 10**9), d+F(1, 10**9)
        self.assertEqual(P["arbitrary_cap"](rows)["status"], "necessary_only")
        self.assertEqual(joint(rows)["status"], "inconsistent")

    def test_large_full_rank_table_cannot_be_certified_from_a_subset(self):
        rows = []
        for w in map(F, range(1, 33)):
            s, l = direct(w, [1/F(i) for i in range(1, 10)], [F(1)]*10)
            rows.append((w, s, s, l, l))
        result = joint(rows)
        self.assertEqual(result["status"], "necessary_only")
        self.assertNotIn("attainable", result)
        self.assertGreaterEqual(F(result["upper_Pa"]), 1)

    def test_cli_needs_no_time_grid_and_rechecks_polynomial(self):
        report = answer(self, MIXED)
        self.assertEqual(report["grid"], {"status": "not_requested"})
        self.assertEqual(report["tau_s"], [])
        self.assertEqual(report["arbitrary_times"]["lower_Pa"], "2000000")
        payload = json.dumps(report).encode()
        self.assertEqual(answer(self, MIXED, "--check", "-", raw=payload), report)
        answer(self, MIXED, "--check", "-", raw=payload.replace(b"1/500", b"1/501"),
               error="FCHEM-GYM-WITNESS-SCOPE")
        self.assertIn(b"strictly below", run("-", raw=b"".join(MIXED.read_bytes().splitlines(keepends=True)[:3])).stdout)


class DryVolume(unittest.TestCase):
    @staticmethod
    def inside(region, x):
        if region is None:
            return False
        left, right = F(region["low"]), F(region["high"])
        return (left < x or left == x and region["low_included"]) and x <= right

    def test_direct_interval_checks_cover_strict_ties_zero_and_clipping(self):
        # Visit exact half-unit volumes and compare directly in pressure space.
        for a, b in ((0, 0), (0, 6), (2, 6), (4, 4), (9, 12)):
            for lower, upper, closed in ((0, 0, True), (1, 1, True), (0, 2, False),
                                         (0, 2, True), (1, 2, False), (2, 3, True)):
                spring = dict(lower_Pa=str(lower), upper_Pa=str(upper), upper_included=closed)
                for cover in (False, True):
                    got = PU["inverse"]((F(1), F(5)), (F(a), F(b)), spring, cover)
                    for half in range(1, 12):
                        v = F(half, 2)
                        lo, hi = a/v, b/v
                        low_ok = (lo if cover else hi) >= lower
                        high = hi if cover else lo
                        ok = 1 <= v <= 5 and low_ok and (high < upper or high == upper and closed)
                        self.assertEqual(self.inside(got, 10**6*v), ok, (a, b, v, spring, cover, got))

    def test_outer_and_inner_sets_need_different_evidence(self):
        volume = (F(1), F(4))
        product = (F(4), F(6))
        limit = dict(status="necessary_only", upper_Pa="3")
        windows = PU["windows"]
        self.assertEqual(windows(volume, product, None, {"status": "inconsistent"}), {})
        result = windows(volume, product, None, limit)
        self.assertNotIn("grid", result)
        self.assertIsNone(result["arbitrary_times"]["covered"])
        self.assertEqual(result["arbitrary_times"]["not_excluded"]["low"], "4000000/3")
        # A constructive interval and a listed-time fit at a higher spring can mix.
        limit["attainable"] = dict(lower_Pa="1", upper_Pa="2", upper_included=False)
        regions = windows(volume, product, [(F(3),), (F(3),)], limit)
        self.assertIsNone(regions["grid"]["covered"])
        self.assertEqual(regions["arbitrary_times"]["covered"],
                         dict(low="2000000", high="4000000", low_included=True))
        interval = windows(volume, product, None, limit)["arbitrary_times"]["covered"]
        self.assertEqual(interval, dict(low="3000000", high="4000000", low_included=False))

    def test_options_bind_a_single_stdin_recipe_before_launch(self):
        options = NETWORK.read_bytes()
        parse = PU["arguments"]
        self.assertIn("illustrative uniform triol", parse(DMA, options))
        for other in (b"--recipe input", b"--recipe - --recipe -", b"--args extra",
                      b"'--out-'receipt elsewhere --recipe -", b"--format json --recipe -",
                      b"--recipe - --scission x", b"--recipe - --point-conversion 1",
                      b"--deformed-shear x --recipe -", b"--recipe - --entanglement-h 1",
                      b"--recipe - --", b"--recipe - # not a separate line", b"--recipe -\x00"):
            with self.assertRaises(Refused, msg=other):
                parse(DMA, options.replace(b"--recipe -", other))

    def test_invalid_options_do_not_consume_a_live_sweep(self):
        invalid = DMA["INVALID"]
        mismatch = P["MISMATCH"]
        for flags, code, flag in [
            (["--planes"], invalid, "--recipe-for"),
            (["--network-args", "options"], invalid, "--recipe-for"),
            (["--query", Q], invalid, "--ledger"),
            (["--same-dry-reference", FRESH], invalid, "--recipe-for"),
            (["--fchem", "fchem"], invalid, "--ledger"),
            (["--ledger", "book", "--network-args", "options"], invalid, "--network-args"),
            (["--ledger", "book", "--recipe-for", "film", "feed"], invalid, "--ledger"),
            (["--recipe-for", "film", "feed", "--query", Q], invalid, "--query"),
            (["--ledger", "book"], mismatch, "--query"),
            (["--ledger", "book", "--query", Q], mismatch, "--same-dry-reference"),
            (["--recipe-for", "film", "feed"], mismatch, "--network-args"),
            (["--tau", "1", "--peaks-hz", "1"], invalid, "--peaks-hz"),
        ]:
            with self.subTest(flags=flags):
                reply = answer(self, "absent.csv", *flags, error=code)
                self.assertIn(flag, reply["reason"])
        # Reading even one byte would block because the producer is still connected.
        with subprocess.Popen([sys.executable, "-IB", PROGRAM, "-", "--ledger", "book", "--json"],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
            self.assertEqual(proc.wait(timeout=10), 2)
            msg = json.loads(proc.stdout.read())
            self.assertEqual(msg["code"], mismatch)
            self.assertIn("--query", msg["reason"])

    def test_public_input_source_errors_need_no_binary(self):
        common = ("--recipe-for", "coating", RECIPE, "--same-dry-reference", FRESH)
        for args in (("--network-args", NETWORK), (*common, "--ledger", LEDGER),
                     (*common, "--query", "x"), (*common, "--network-args", "-", "--check", "-"),
                     (*common, "--network-args", NETWORK, "--network-args", NETWORK)):
            answer(self, COATING, *args, error=DMA["INVALID"])
        for args in (common, ("--recipe-for", "wrong", RECIPE, "--network-args", NETWORK,
                              "--same-dry-reference", FRESH), ("--recipe-for", "coating", RECIPE,
                                                                 "--network-args", NETWORK)):
            answer(self, COATING, *args, error=P["MISMATCH"])
        for raw in (b"", b"#"*32769, b"\xff", b"'unterminated"):
            answer(self, COATING, *common, "--network-args", "-", raw=raw, error=PU["BRIDGE"])


PLANE = runpy.run_path(str(HERE / "shear_planes.py"))
STRETCHED = HERE / "prestrained-network.args"
DIRECTIONS = HERE / "shear-planes.csv"
DEFORM = DIRECTIONS.read_bytes()


def shifted_planes(exact=False):
    change = DEFORM.replace(b"2246000,2246500", b"2249000,2250000").replace(
        b"3446000,3446500", b"3449000,3450000")
    if exact:
        for a, b in [(b"4220000", b"4214000"), (b"5420000", b"5414000"),
                     (b"2250000", b"2249000"), (b"3450000", b"3449000")]:
            change = change.replace(a, b)
    return change


class ShearPlanes(unittest.TestCase):
    def test_spatial_tangent_from_perturbed_cauchy_stress(self):
        rng = random.Random(35006)
        for _ in range(64):
            mat = [[F(rng.randrange(2, 17), 4) if i == j else
                    F(rng.randrange(-7, 8), 4) if j < i else F(0) for j in range(3)] for i in range(3)]
            volume = prod(mat[i][i] for i in range(3))
            for transformed in (mat, [mat[2], mat[0], mat[1]]):
                jacobian, factors = PLANE["geometry"](transformed)
                self.assertEqual(jacobian, volume)
                for i in range(3):
                    for j in range(3):
                        if i == j:
                            continue
                        def stress(step):
                            current = [x+step*y for x, y in zip(transformed[i], transformed[j], strict=True)]
                            return sum(x*y for x, y in zip(current, transformed[j], strict=True))/volume
                        delta = F(1, 100)
                        self.assertEqual((stress(delta)-stress(-delta))/(2*delta), factors[j])
        self.assertEqual(PLANE["geometry"]([[F(2*(i == j)) for j in range(3)] for i in range(3)]),
                         (8, [F(1, 2)]*3))

    def test_normalization_before_intersection(self):
        # Both observations refer to one nRT, even at one *exact* volume.
        def region(lo, hi, closed=True):
            return dict(lower_Pa=str(lo), upper_Pa=str(hi), upper_included=closed)
        def projection(lo, hi):
            band = region(lo, hi)
            return dict(grid=dict(necessary=band, attainable=band))
        channels = [projection(6, 7), projection(8, 9)]
        for selected in ([channels[0]], [channels[1]], channels):
            result = PLANE["joint"](selected, (F(1), F(1)), (F(6), F(9)))["grid"]
            self.assertEqual(result["dry_volume_cm3"]["not_excluded"] is None, len(selected) == 2)
        closed = region(10, 12)
        self.assertIsNone(PLANE["common"]([region(4, 10, False), closed]))
        self.assertEqual(PLANE["common"]([region(4, 10), closed]), region(10, 10))
        self.assertEqual(PLANE["common"]([region(4, 15, False), closed]), closed)
        self.assertIsNone(PLANE["common"]([closed, None]))
        self.assertEqual(PLANE["dry_band"](region(2, 8, False), F(1, 3)), region(6, 24, False))

    def test_paired_readings_reproduce_the_dry_reference(self):
        def resolve(raw):
            labels, settings, _, sweeps = PLANE["split"](DMA, raw)
            self.assertEqual(labels, ["held-3", "lab-XYZ"])
            self.assertEqual(settings[0][0], "coating")
            regions = []
            for key, chunk in sweeps.items():
                factor = {(1, 3): F(3), (3, 1): F(1, 3)}[key]
                grid = analyze(chunk, ["0.1"])
                for side in ["low", "high"]:
                    check_fit(self, grid["grid"][side], [F(1, 10)], chunk)
                regions.append(PLANE["bounds"](grid, factor))
            return PLANE["joint"](regions, (F("0.00027"), F("0.00028")), (F(204), F(204)))

        result = resolve(DEFORM)["grid"]
        self.assertEqual(result["necessary_dry_Pa"], result["attainable_dry_Pa"])
        self.assertEqual(result["necessary_dry_Pa"], dict(lower_Pa="738000", upper_Pa="739500", upper_included=True))
        self.assertEqual(resolve(shifted_planes())["grid"]["status"], "no_common_spring")
        exact = resolve(shifted_planes(True))
        self.assertEqual(exact["arbitrary_times"]["status"], "no_common_spring")

    def test_one_frame_checkpoint_and_isotherm(self):
        for old, new in [(b"lab-XYZ", b"other"), (b"held-3", b"held-2"), (b"1,3,", b"1,1,"),
                         (b"1,3,", b"0,1,"), (b"1,3,", b"4,1,"), (b"coating", b"fresh"),
                         (b"shear,", b"tension,"), (b"300,", b"301,"), (b"0.001", b"0.01"),
                         (b"frame,", b"frame2,")]:
            bad = DEFORM.replace(old, new, 1)
            self.assertNotEqual(bad, DEFORM)
            with self.assertRaises(Refused):
                PLANE["split"](DMA, bad)
        with self.assertRaises(Refused):
            analyze(DEFORM, ["0.1"], planes=True)
        with self.assertRaises(Refused):
            PLANE["split"](DMA, COATING.read_bytes())
        with self.assertRaises(Refused):
            PU["arguments"](DMA, STRETCHED.read_bytes())
        with self.assertRaises(Refused):
            PU["arguments"](DMA, NETWORK.read_bytes(), planes=True)
        for field in (b"--args", b"--out-receipt", b"-h", b"-", b"1e1", b"'0 1'"):
            with self.assertRaises(Refused):
                PU["arguments"](DMA, STRETCHED.read_bytes().replace(b"1 0 0", field+b" 0 0", 1), planes=True)


def native_cases(program):
    """The integration suite uses the actual binary and the unedited example as its starting point."""
    original = LEDGER.read_bytes()
    wide = original.replace(b" | 1 | 1 | 20", b" | 1 | 10 | 20")
    common = ("--ledger", "-", "--query", Q, "--fchem", program)
    args = (*common, "--same-dry-reference", PREMISE)
    fresh = ("--same-dry-reference", FRESH, "--fchem", program)
    by_recipe = ("--recipe-for", "coating", RECIPE, *fresh)
    sample = (*by_recipe, "--network-args", NETWORK)
    recipe_opts = NETWORK.read_bytes()
    declared = b"0.000270 0.000280"

    class Native(unittest.TestCase):
        @classmethod
        def setUpClass(cls):
            proc = subprocess.run([program, "migrate", "ledger", "--input", "-", "--format", "json"],
                                  input=wide, capture_output=True, check=True, timeout=60)
            cls.doc = json.loads(proc.stdout)
            cls.values = DRY["selection"](DMA, cls.doc, wide, Q)
            cls.settings, cls.rows = DMA["sweep"](RAW)
            native = subprocess.run([program, "network", "--args", NETWORK, "--format", "json"],
                                    input=RECIPE.read_bytes(), capture_output=True, check=True, timeout=60)
            cls.network = json.loads(native.stdout)
            cls.words = PU["arguments"](DMA, recipe_opts)
            cls.coating = DMA["sweep"](COATING.read_bytes())

        def test_recipe_mass_balance_topology_and_independent_volume_inversion(self):
            # Derive quantities independently from 300 g, 330 mg KOH/g and 21.8% NCO,
            # equal equivalents and p=3/4. q=1-p+p*q^2 gives q=1/3, so the
            # junction fraction is 8/27 and total precursor amount 2E/3.
            result = answer(self, COATING, "--tau", "0.1", *sample)
            ref = result["reference"]
            eq = 300 / (F(56105, 330) + F("4201.7")/F("21.8"))
            self.assertEqual(set(map(F, ref["binding"]["selected_equivalents"].values())), {eq})
            self.assertEqual(ref["recipe_sha256"], sha256(RECIPE.read_bytes()).hexdigest())
            self.assertEqual(ref["recipe_input"]["document_blake3"],
                             "b9fe3643719c0eb436d1f970ba0dcad7aea1d238ee8075601d673509cf180ef7")
            self.assertEqual(ref["inputs_blake3"], self.network["inputs_blake3"])
            self.assertIs(ref["recipe_input"]["source_documents_verified"], False)
            self.assertEqual(ref["same_dry_reference"], FRESH)
            self.assertEqual(ref["batch_mass_g"], "300")
            self.assertEqual(ref["gel_regime"], "gel-throughout")
            for member, n in (("affine", 8*eq/27), ("phantom", 8*eq/81)):
                expected = n * F("8.31446261815324") * 300
                lo, hi = map(F, ref["strand_RT_Pa_m3"][member])
                self.assertTrue(lo <= expected <= hi and hi-lo < F("1e-10"))
                row = result["members"][member]
                self.assertEqual(tuple(map(F, row["permanent_shear_Pa"])), (lo*10**6/280, hi*10**6/270))
                regions = row["dry_volume_cm3"]
                if member == "affine":
                    self.assertEqual((row["grid"], row["arbitrary_times"]), ("excluded", "excluded"))
                    self.assertTrue(all(region["not_excluded"] is None for region in regions.values()))
                    continue
                self.assertEqual((row["grid"], row["arbitrary_times"]), ("partial_overlap", "partial_overlap"))
                for fit in row["overlap"].values():
                    check_fit(self, fit, [F(1, 10)], COATING.read_bytes())
                outer, inner = regions["grid"]["not_excluded"], regions["grid"]["covered"]
                v1, v2 = expected*10**6/740000, expected*10**6/738000
                self.assertTrue(F("275.320") < F(outer["low"]) <= v1 <= F(inner["low"]) < F("275.321"))
                self.assertTrue(F("276.066") < F(inner["high"]) <= v2 <= F(outer["high"]) < F("276.067"))
                self.assertEqual(regions["arbitrary_times"]["not_excluded"]["high"], "280")
                self.assertEqual(regions["arbitrary_times"]["covered"]["high"], "280")

        def test_rerun_at_each_volume_and_at_gel_threshold(self):
            args = (COATING, "--tau", "0.1", *by_recipe, "--network-args", "-")
            for v, grid, free in ((275, "excluded", "excluded"), (276, "compatible", "compatible"),
                                  (277, "excluded", "compatible"), (280, "excluded", "compatible")):
                opts = recipe_opts.replace(declared, f"0.000{v} 0.000{v}".encode())
                report = answer(self, *args, raw=opts)
                row = report["members"]["phantom"]
                self.assertEqual((row["grid"], row["arbitrary_times"]), (grid, free))
                if free == "compatible":
                    for spring in map(F, row["permanent_shear_Pa"]):
                        off_grid_fit(self, spring, COATING.read_bytes())
                for name, status in (("grid", grid), ("arbitrary_times", free)):
                    inner = row["dry_volume_cm3"][name]["covered"]
                    self.assertEqual(DryVolume.inside(inner, v), status == "compatible")
            no_gel = answer(self, *args, raw=recipe_opts.replace(b"0.75 0.75", b"0.5 0.5"))
            self.assertEqual(no_gel["reference"]["gel_regime"], "no-gel")
            for row in no_gel["members"].values():
                self.assertEqual(row["permanent_shear_Pa"], ["0", "0"])
                self.assertEqual(row["arbitrary_times"], "compatible")
                self.assertIsNone(row["dry_volume_cm3"]["grid"]["not_excluded"])
            more = answer(self, *args, raw=recipe_opts.replace(b"0.75 0.75", b"0.8 0.8"))
            self.assertEqual(more["members"]["phantom"]["arbitrary_times"], "excluded")

        def test_network_physical_scope_and_native_refusals(self):
            args = (COATING, *by_recipe, "--network-args", "-")
            for old, new, code in ((declared, b"0.0027 0.0028", "FCHEM-RUNG-SLOT-SEMANTICS"),
                                   (b"250 260", b"250 280", "FCHEM-RUNG-PLATEAU-PREMISE"),
                                   (b"300 300", b"300 301", "FCHEM-RUNG-OFF-PLATEAU"),
                                   (b"cured-dry", b"a-wet-film", P["MISMATCH"]),
                                   (b"1 10", b"1 3", "FCHEM-PROT-OUT-OF-BAND"),
                                   (b"0 0 illustrative", b"1 2 illustrative", "FCHEM-RUNG-OUT-OF-DOMAIN")):
                doc = answer(self, *args, raw=recipe_opts.replace(old, new), error=code)
                if code.endswith("SEMANTICS"):
                    self.assertIn("whole dry batch", doc["next_actions"][0])

        def test_original_recipe_recheck_and_edited_identity(self):
            via_pipe = (COATING, "--recipe-for", "coating", "-", "--network-args", NETWORK, *fresh)
            first = answer(self, *via_pipe, raw=RECIPE.read_bytes())
            self.assertEqual(first["grid"]["status"], "not_requested")
            self.assertEqual(first["members"]["affine"]["arbitrary_times"], "excluded")
            self.assertEqual(first, answer(self, COATING, *sample, "--check", "-", raw=json.dumps(first).encode()))
            for change in (b"# Different source\n"+RECIPE.read_bytes(),
                           RECIPE.read_bytes().replace(b"nominal = 330", b"nominal = 335")):
                new = answer(self, *via_pipe, raw=change)
                self.assertNotEqual(new["reference"]["inputs_blake3"], first["reference"]["inputs_blake3"])
                answer(self, COATING, *sample, "--check", "-", raw=json.dumps(new).encode(),
                       error="FCHEM-GYM-WITNESS-SCOPE")
            self.assertNotEqual(new["reference"]["candidate"], first["reference"]["candidate"])
            self.assertNotEqual(new["members"], first["members"])
            shown = run(COATING, "--tau", "0.1", *sample)
            self.assertEqual(shown.returncode, 0)
            self.assertIn("275.321 to 276.066 cm³", shown.stdout.decode())

        def test_instrument_header_meets_native_hz_limits_without_an_angular_round_trip(self):
            def instrument(key, state, low, high):
                return iso["export_rows"](f"{low},2.738,2.740,2,2", f"{high},3.938,3.940,1.6,1.6",
                                          specimen=key, state=state, temperature="26.85")

            raw = instrument("coating", "cured-dry", 2, 4)
            report = answer(self, "-", "--peaks-hz", "2", *sample, raw=raw)
            old = answer(self, COATING, "--tau", "0.1", *sample)
            self.assertEqual(report["input_sha256"], sha256(raw).hexdigest())
            self.assertEqual(report["reference"], old["reference"])
            self.assertEqual(report["members"], old["members"])
            self.assertEqual(report["grid"], old["grid"])
            self.assertNotIn("tau_s", report)
            region = report["arbitrary_times"]
            self.assertEqual(region["attainable"]["zero_spring_move"]["frequency_Hz"], "2")
            self.assertEqual(region["anchors_Hz"], ["2", "4"])
            self.assertEqual(report["peak_Hz"], ["2"])
            self.assertIn(b"at 2 Hz", run("-", "--peaks-hz", "2", *sample, raw=raw).stdout)
            for lo, hi in (("1", "2"), ("5", "10")):
                raw = instrument("coating", "cured-dry", lo, hi)
                exact = answer(self, "-", "--peaks-hz", lo, *sample, raw=raw)
                self.assertEqual(exact["members"], old["members"])
            for lo, hi in (("0.999999999999", "2"), ("5", "10.000000000001")):
                raw = instrument("coating", "cured-dry", lo, hi)
                answer(self, "-", *sample, raw=raw, error="FCHEM-PROT-OUT-OF-BAND")

            # The history's original query is one Hz only. Use the same widened
            # query as the SI comparison, retaining the original state and step.
            readings = instrument("film", "dry-film-quarter-cleaved", 1, 2)
            settings, rows, _ = DMA["observations"](readings)
            ref = DRY["reference"](DMA, self.values, settings, rows, measured_hz=True)
            self.assertEqual(ref["after_steps"], 1)
            with self.assertRaises(Refused):
                DRY["reference"](DMA, self.values, settings, rows)
            # Same numerical angular rates, interpreted as rad/s, would be below the band.
            args_ledger = ("--ledger", LEDGER, "--query", Q, "--same-dry-reference", PREMISE, "--fchem", program)
            answer(self, "-", "--peaks-hz", "1", *args_ledger, raw=readings, error="FCHEM-PROT-OUT-OF-BAND")

        def test_native_shear_binds_the_exact_recipe_and_no_verified_sources(self):
            original = RECIPE.read_bytes()
            changed = original.replace(b"nominal = 330", b"nominal = 320")
            other = subprocess.run([program, "network", "--args", NETWORK, "--format", "json"],
                                   input=changed, capture_output=True, check=True, timeout=60)
            alternate = json.loads(other.stdout)
            self.assertEqual(self.network["replay_handle"]["argv"], alternate["replay_handle"]["argv"])
            select = PU["selection"]
            first = select(DMA, self.network, self.words, original)
            second = select(DMA, alternate, self.words, changed)
            self.assertNotEqual(first["plateau"]["affine_permanent_shear"], second["plateau"]["affine_permanent_shear"])
            for doc, raw in ((self.network, changed), (alternate, original), (self.network, original + b" ")):
                with self.assertRaises(Refused) as err:
                    select(DMA, doc, self.words, raw)
                self.assertEqual(err.exception.code, PU["BRIDGE"])
                self.assertIn("recipe", err.exception.action)
            for key, value in (("document_blake3", "0"*64), ("source_documents_verified", True),
                               ("source_documents_verified", 0), ("document_blake3", None),
                               ("source_documents_verified", None)):
                doc = deepcopy(self.network)
                source = doc["payload"]["bound_pu"]["design"]["recipe_document"]["input"]
                if value is None:
                    del source[key]
                else:
                    source[key] = value
                with self.assertRaises(Refused, msg=key):
                    select(DMA, doc, self.words, original)

        def test_recipe_replay_and_member_mutations(self):
            for name, value in (("replay_handle.argv", ["fchem", "network", "--illustrative"]),
                                ("payload.grants", ["injected"]), ("payload.bound_pu.design.input_mode", "declared"),
                                ("payload.bound_pu.design.candidate.route", "wrong"),
                                ("payload.bound_pu.batch_mass_g", "301"), ("payload.bound_pu.expected_formulation", "other"),
                                ("payload.bound_pu.design.recipe_document.admitted", True),
                                ("payload.plateau.reference_volume.quantity.lo", "1/1000"),
                                ("payload.plateau.measured_tg.temperature.origin", "predicted"),
                                ("payload.plateau.modulus", "young"), ("payload.plateau.frequency_band.unit", "rad/s"),
                                ("payload.plateau.temporary_entanglement.status", "estimated"),
                                ("payload.plateau.gas_constant_j_per_mol_k", "9"),
                                ("payload.plateau.affine_permanent_shear.hi", 2200000),
                                ("payload.network.phantom_effective_strand_mol.unit", "kg"),
                                ("payload.scission.status", "estimated")):
                doc = deepcopy(self.network)
                part = doc
                *path, field = name.split(".")
                for key in path:
                    part = part[key]
                part[field] = value
                with self.assertRaises(Refused, msg=name):
                    payload = PU["selection"](DMA, doc, self.words, RECIPE.read_bytes())
                    PU["reference"](DMA, payload, "coating", *self.coating)

        def test_actual_member_bounds_before_after_and_at_reverse_gel(self):
            # Ideal A3+B3 at point conversion 1, after 1/4 independent deletion
            # and at the reverse gel point. Strand amounts on the initial batch basis.
            rt_per_litre = F("8.31446261815324") * 300 * 1000
            for index, (query, key, affine, phantom) in enumerate([
                    ("before-cleavage", "original", 3, 1),
                    (Q, "quarter-cleaved", F(8, 9), F(8, 27)),
                    ("at-reverse-gel", "reverse-gel", 0, 0)]):
                data = DRY["selection"](DMA, self.doc, wide, query)
                state = "dry-film-" + key
                settings = DMA["sweep"](RAW.replace(b"dry-film-quarter-cleaved", state.encode()))[0]
                ref = DRY["reference"](DMA, data, settings, self.rows)
                self.assertEqual((ref["after_steps"], ref["state"]), (index, state))
                for name, amount in (("affine", affine), ("phantom", phantom)):
                    lo, hi = ref["members"][name]
                    self.assertTrue(lo <= rt_per_litre*amount <= hi, (query, name, lo, hi))
                    self.assertLess(hi-lo, F(1, 1000000))
            self.assertEqual(ref["gel_regime"], "no-gel")
            free = sweep(b"10,0,0,0,0", b"20,0,0,0,0")
            for bounds in ref["members"].values():
                self.assertEqual(bounds, (0, 0))
                zero = (F(0), F(0))
                limit = analyze(free, ["0.1"])["arbitrary_times"]
                self.assertEqual(compare((zero, zero), limit, bounds)["arbitrary_times"], "compatible")

        def test_public_ledger_identity_and_wrong_grid(self):
            for tau in ("0.1", "1"):
                result = answer(self, SAMPLE, "--tau", tau, *args, raw=wide)
                ref = result["reference"]
                self.assertEqual(ref["same_dry_reference"], PREMISE)
                self.assertEqual(ref["ledger_sha256"], sha256(wide).hexdigest())
                self.assertEqual(ref["inputs_blake3"], self.doc["inputs_blake3"])
                self.assertEqual((ref["action_index"], ref["after_steps"], ref["deleted_fraction"]), (3, 1, "1/4"))
                self.assertEqual(result["arbitrary_times"]["upper_Pa"], "740000")
                affine, phantom = (result["members"][key] for key in ("affine", "phantom"))
                self.assertLess(F(affine["permanent_shear_Pa"][1]), 2738000)
                self.assertEqual(affine["arbitrary_times"], "excluded")
                if tau == "1":
                    self.assertEqual((affine["grid"], phantom["grid"]), ("no_sweep_fit", "no_sweep_fit"))
                    # Translating both central storage readings supplies a fit
                    # independently of this deliberately inadequate time grid.
                    self.assertEqual(phantom["arbitrary_times"], "compatible")
                    continue
                self.assertEqual(affine["grid"], "excluded")
                self.assertEqual((phantom["grid"], phantom["arbitrary_times"]), ("compatible", "compatible"))
                for end in ("low", "high"):
                    check_fit(self, phantom["overlap"][end], [F(1, 10)])
            # Insert a read-only query. It changes action number, not the physical state.
            first = b"plateau | before-cleavage"
            extra = b"extent-limit | available | declared-urethane-cleavage\n"
            report = answer(self, SAMPLE, "--tau", "0.1", *args, raw=wide.replace(first, extra + first))
            self.assertEqual((report["reference"]["action_index"], report["reference"]["after_steps"]), (4, 1))
            self.assertNotEqual(report["reference"]["inputs_blake3"], result["reference"]["inputs_blake3"])

        def test_joint_permanent_spring_without_fitting_a_relaxation_grid(self):
            result = answer(self, MIXED, *args, raw=wide)
            self.assertEqual(result["arbitrary_times"]["lower_Pa"], "2000000")
            self.assertEqual(result["arbitrary_times"]["upper_Pa"], "2000000")
            for row in result["members"].values():
                self.assertEqual(row["grid"], "not_requested")
                self.assertEqual(row["arbitrary_times"], "excluded")
            # Replay the same comparison on the in-memory uncertainty control.
            settings, readings = DMA["sweep"](padded(1000))
            ref = DRY["reference"](DMA, self.values, settings, readings)
            bounds = joint(readings)
            for key, status in (("affine", "excluded"), ("phantom", "compatible")):
                member = compare(None, bounds, ref["members"][key], requested=False)
                self.assertEqual(member["arbitrary_times"], status)

        def test_ledger_refusals(self):
            base = (SAMPLE, "--tau", "0.1")
            answer(self, *base, *args, raw=original, error="FCHEM-PROT-OUT-OF-BAND")
            answer(self, *base, *args, raw=b"malformed", error="FCHEM-DUR-TRANSITION-UNDECLARED")
            answer(self, *base, *args, raw=b" " * 262145, error=DRY["BRIDGE"])
            answer(self, *base, *common, raw=wide, error=P["MISMATCH"])
            answer(self, *base, *args, "--query", Q, raw=wide, error=DMA["INVALID"])
            answer(self, *base, *args, raw=wide.replace(b" | 300 | 300 |", b" | 300 | 301 |"),
                   error="FCHEM-RUNG-OFF-PLATEAU")
            answer(self, *base, *args, raw=wide.replace(Q.encode(), b"other-query"), error=DRY["BRIDGE"])
            for query in ("before-cleavage", "at-reverse-gel"):
                answer(self, *base, *[query if x == Q else x for x in args], raw=wide, error=P["MISMATCH"])

        def test_history_authority_and_order_are_required(self):
            for i, key, value in [(0, "payload.document", "different"), (1, "payload.query", Q),
                                  (2, "run", "other"), (2, "payload.receipt.step", True),
                                  (3, "payload.applied", True), (3, "payload.after_steps", 0),
                                  (3, "payload.action_index", 1), (3, "inputs.run", "changed"),
                                  (3, "colour", "Verified"), (5, "grants", ["unauthorized"]),
                                  (-1, "payload.steps", 3), (-1, "payload.actions", 4),
                                  (-1, "payload.species_balance_closed", False),
                                  (-1, "payload.element_and_charge_closed", False)]:
                doc = deepcopy(self.doc)
                place = doc["payload"]["records"][i]
                *path, field = key.split(".")
                for name in path:
                    place = place[name]
                place[field] = value
                with self.assertRaises(Refused, msg=key):
                    DRY["selection"](DMA, doc, wide, Q)
            for key, value in [("admitted", True), ("inputs_blake3", "b3:" + "0"*64), ("writes_to_chemdb", True)]:
                with self.assertRaises(Refused, msg=key):
                    DRY["selection"](DMA, {**self.doc, key: value}, wide, Q)

        def test_no_transfer_between_materials_tests_or_domains(self):
            for i, value in [(0, "other"), (1, "wet"), (2, "tension"), (3, F(299))]:
                changed = list(self.settings)
                changed[i] = value
                with self.assertRaises(Refused):
                    DRY["reference"](DMA, self.values, changed, self.rows)
            for key, value in [("network_topology.network", "other"), ("reference.after_steps", 0),
                               ("reference.dry_volume_m3.unit", "L"), ("query.measured_tg.temperature_k.kind", "Fit"),
                               ("query.margin_k", "40"), ("query.measured_tg.scope", "other"),
                               ("query.frequency_hz.hi", "3"), ("reference.valid_frequency_hz.lo", "2"),
                               ("permanent_shear_pa.affine.lo", "-1")]:
                data = deepcopy(self.values)
                place = data["report"]
                *path, field = key.split(".")
                for name in path:
                    place = place[name]
                place[field] = value
                with self.assertRaises(Refused, msg=key):
                    DRY["reference"](DMA, data, self.settings, self.rows)
            for index, w in ((0, "6.283185307179"), (-1, "62.831853071796")):
                changes = list(self.rows)
                changes[index] = (F(w), *changes[index][1:])
                with self.assertRaises(Refused):
                    DRY["reference"](DMA, self.values, self.settings, changes)

        def test_two_planes_on_one_recipe_and_replay(self):
            base = ("--planes", "--tau", "0.1", *by_recipe, "--network-args", STRETCHED)
            result = answer(self, DIRECTIONS, *base)
            self.assertEqual(result, answer(self, "-", *base, raw=DEFORM))
            self.assertEqual(result["input_sha256"], sha256(DEFORM).hexdigest())
            self.assertEqual(result["member"], "phantom")
            self.assertEqual([v["tangent_over_dry"] for v in result["planes"]], ["3", "1/3"])
            self.assertEqual(result["reference"]["network_args_sha256"], sha256(STRETCHED.read_bytes()).hexdigest())
            expected = F(8, 81)*F(43164, 52193)*F("8.31446261815324")*300
            joint = result["joint"]["grid"]
            inner, outer = (joint["dry_volume_cm3"][key] for key in ("covered", "not_excluded"))
            for region in (inner, outer):
                self.assertLess(abs(F(region["low"])-expected*10**6/739500), F("1e-8"))
                self.assertLess(abs(F(region["high"])-expected*10**6/738000), F("1e-8"))
            self.assertEqual(result, answer(self, DIRECTIONS, *base, "--check", "-", raw=json.dumps(result).encode()))
            changed = deepcopy(result)
            changed["planes"][0]["gradient_axis"] = 2
            answer(self, DIRECTIONS, *base, "--check", "-", raw=json.dumps(changed).encode(),
                   error="FCHEM-GYM-WITNESS-SCOPE")
            conflict = answer(self, "-", *base, raw=shifted_planes())
            self.assertEqual(conflict["joint"]["grid"]["status"], "no_common_spring")
            for plane in conflict["planes"]:
                self.assertEqual(plane["alone"]["grid"]["status"], "covered_volume")
            printed = run("-", *base, raw=shifted_planes(True))
            self.assertEqual(printed.returncode, 0)
            self.assertEqual(printed.stdout.count(b"no common dry spring"), 2)
            self.assertIn(b"3 \xc3\x97 G0", printed.stdout)

        def test_all_six_directions_in_hz(self):
            rows = [b"checkpoint,frame,displacement_axis,gradient_axis," + iso["EXPORT_HEADER"]]
            # Each (i, j) is ordered. j fixes the factor in this diagonal deformation.
            for i in (1, 2, 3):
                for j in (1, 2, 3):
                    if i == j:
                        continue
                    series = (("2,4.214,4.220,2,2", "4,5.414,5.420,1.6,1.6") if j == 3 else
                              ("2,2.246,2.2465,2,2", "4,3.446,3.4465,1.6,1.6"))
                    pair = iso["export_rows"](*series, specimen="coating", state="film-PU", temperature="26.85")
                    label = f"held-3,lab-XYZ,{i},{j},".encode()
                    rows.extend(label+line for line in pair.splitlines()[1:])
            payload = b"\r\n".join(rows)
            common = ("--planes", *by_recipe, "--network-args", STRETCHED)
            result = answer(self, "-", "--peaks-hz", "2", *common, raw=payload)
            reference = answer(self, DIRECTIONS, "--tau", "0.1", *common)
            self.assertEqual(result["joint"], reference["joint"])
            self.assertEqual(result["temperature_K"], "300")
            self.assertEqual([p["tangent_over_dry"] for p in result["planes"]], ["1/3", "3"]*2 + ["1/3"]*2)
            for plane in result["planes"]:
                self.assertEqual(plane["sweep"]["peak_Hz"], ["2"])
                self.assertNotIn("tau_s", plane["sweep"])
            # Both readings of exactly one plane use a different thickness.
            changed = payload.replace(b",20,5,1", b",20,5,2", 2)
            answer(self, "-", *common, raw=changed, error="FCHEM-ID-POOLED-METHOD")

        def test_plane_orientation_and_unsupported_states(self):
            def with_gradient(raw, failure=None):
                return answer(self, DIRECTIONS, "--planes", *by_recipe, "--network-args", "-",
                              raw=raw, error=failure)
            options = STRETCHED.read_bytes()
            # Rotate the current axes by 90 degrees. Native F has a negative entry.
            rotated = with_gradient(options.replace(b"1 0 0 0 1 0 0 0 3", b"0 0 3 0 1 0 -1 0 0"))
            self.assertEqual([p["tangent_over_dry"] for p in rotated["planes"]], ["1/3", "3"])
            self.assertNotIn("grid", rotated["joint"])
            self.assertEqual(rotated["joint"]["arbitrary_times"]["status"], "outside_recipe")
            for old, new in [(b"held-3", b"held-4"), (b"lab-XYZ", b"lab-YZX")]:
                with_gradient(options.replace(old, new), "FCHEM-ID-POOLED-METHOD")
            with_gradient(options.replace(b"--frequency-hz 1 10", b"--frequency-hz 1 2"), "FCHEM-PROT-OUT-OF-BAND")
            answer(self, DIRECTIONS, "--planes", *sample, error=PU["BRIDGE"])
            singular = options.replace(b"1 0 0 0 1 0 0 0 3", b"1 0 0 0 1 0 0 0 0")
            failed = run(DIRECTIONS, "--planes", *by_recipe, "--network-args", "-", "--json", raw=singular)
            self.assertEqual(failed.returncode, 2, failed.stdout[:500])
            refusal = json.loads(failed.stdout)
            self.assertTrue(refusal["code"].startswith("FCHEM-") and refusal["next_actions"])
            self.assertNotIn("planes", refusal)

        def test_six_native_tangents_must_match_the_bound_input(self):
            labels, (conditions, _), readings, _ = PLANE["split"](DMA, DEFORM)
            ref = PU["read"](DMA, ("coating", RECIPE), STRETCHED, program, FRESH,
                             conditions, readings, planes=True)
            self.assertEqual(len(PLANE["directions"](DMA, ref, labels)[1]), 6)
            for field in ["J", "frame", "authority", "bad-axis", "tangent", "missing", "input"]:
                invalid = deepcopy(ref)
                geometry = invalid["conditions"]["deformed_shear"]
                untouched = geometry["planes"][2]
                if field == "bad-axis":
                    untouched["displacement_axis"] = True
                elif field == "tangent":
                    untouched["tangent"].update(lo=0, hi=0)
                elif field == "missing":
                    geometry["planes"].pop()
                elif field == "input":
                    invalid["deformation_args"][-1] = "4"
                else:
                    geometry[field] = "bad"
                with self.assertRaises(Refused):
                    PLANE["directions"](DMA, invalid, labels)

    return Native


if __name__ == "__main__":
    cli = argparse.ArgumentParser(add_help=False, allow_abbrev=False)
    cli.add_argument("--fchem", help="trusted local fchem executable for the native integration checks")
    options, remaining = cli.parse_known_args()
    if options.fchem is not None:
        Native = native_cases(options.fchem)
    unittest.main(argv=[__file__, *remaining])
