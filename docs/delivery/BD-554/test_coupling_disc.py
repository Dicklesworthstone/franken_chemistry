"""A common coupling must meet every original complex disc with one signed strength."""
from fractions import Fraction as F
from itertools import combinations
import json
from math import cos, sin, tau
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

TOOL = Path(__file__).resolve().parent/"actuation/film_sweep.py"
sweep = runpy.run_path(str(TOOL))
disc = sweep["coupling"]
Reading = disc["Reading"]


def solve(rows, sign=1, squared=(F(1, 10000), F(10000))):
    return disc["solve"](rows, sign, squared, sweep["corner_roots"](*squared), sweep["clip"])


def inverse_circle(f, u, v, size):
    """Produce an original disc from a prescribed reciprocal geometry."""
    f, u, v, size = map(F, (f, u, v, size))
    d = u*u+f*f*v*v-size*size
    return Reading(f, "direct", u/d, -f*v/d, size/d)


def evaluate(doc):
    return sweep["analyze"](json.dumps(doc, allow_nan=False).encode())


class ComplexCoupling(unittest.TestCase):
    def verify(self, fit, rows):
        self.assertEqual(fit["result"], "witness", fit)
        r = F(fit["witness"]["corner_Hz_exact"])
        k = F(fit["witness"]["strength_Hz_C_m2_exact"])
        self.assertGreater(r, 0)
        for row in rows:
            # In the measurement plane, multiply the disc by (r+i f) before testing membership.
            x = r*row.real-row.hz*row.imag-k
            y = r*row.imag+row.hz*row.real
            self.assertLessEqual(x*x+y*y, row.radius**2*(r*r+row.hz**2))
        return r, k

    def test_earlier_projection_passes_despite_incompatible_inverse_strengths(self):
        def sample(f, h):
            g = f/(4+f*f)
            e = [2*g/f+h, -g+h]
            values = dict(G_Pa=[10, g], direct_C_m2=e, converse_Pa_m_V=e)
            errors = {key: [abs(h)]*2 for key in values}
            x, y = f*g, 2*f*g+F(1, 8)
            row = dict(frequency_Hz=f, coefficients=dict(values=values, absolute_bounds=errors))
            return row, sweep["LossBand"]((y, y), (x, x))

        records = [sample(F(1), F(1, 100)), sample(F(101, 100), -F(1, 100))]
        marginal = sweep["one_pole"](records, [3])
        self.assertEqual(marginal["corner_squared"], (4, 4))
        full, extended = sweep["pole_tests"](records, [3])
        for answer in (full, extended):
            self.assertEqual(answer["result"], "excluded")
            self.assertEqual(answer["predictions"], [])
        fit = full["coupling"]
        self.assertIn("1 / |strength|", fit["reason"])
        self.assertGreater(F(fit["lower_exact"]), F(fit["upper_exact"]))

    def test_corner_and_strength_projections_are_insufficient(self):
        # Two disjoint inverse ellipses have BOTH coordinate projections in common and admit r=1 separately.
        pair = [inverse_circle(1, 4, 4, 1), inverse_circle("1.1", "5.5", "5.5", 1)]
        for row in pair:
            self.verify(solve([row], squared=(F(1), F(1))), [row])
        fit = solve(pair, squared=(F(1), F(1)))
        self.assertEqual(fit["result"], "excluded")
        self.assertGreater(fit["cuts"], 0)
        # Each pair intersects but the three cannot. The third ellipse is slightly shorter vertically.
        rows = [pair[0], inverse_circle("1.001", "5.9", 4, 1), inverse_circle("1.002", "4.95", "5.65", 1)]
        for part in combinations(rows, 2):
            self.verify(solve(part), part)
        self.assertEqual(solve(rows)["result"], "excluded")

    def test_tangent_singleton_and_orientation(self):
        rows = [inverse_circle(1, 4, 4, 1), inverse_circle(2, 6, 4, 1)]
        self.assertEqual(self.verify(solve(rows), rows), (F(5, 4), F(1, 4)))
        exact = [Reading(F(f), "either", -F(2, 4+f*f), F(f, 4+f*f), F(0)) for f in (1, 3, 8)]
        self.assertEqual(self.verify(solve(exact, -1), exact), (2, -1))
        self.assertEqual(solve(exact, -1, (F(5), F(9)))["result"], "excluded")
        self.assertEqual(solve([Reading(F(1), "either", F(1), F(0), F(1))])["result"], "unresolved")


    def test_planted_feasible_and_incompatible_sweeps(self):
        rng = Random(55454)
        for case in range(256):
            sign = 1-2*(case % 2)
            r = F(rng.randint(3, 300), 10)
            k = sign*F(rng.randint(1, 1000), rng.randint(2, 101))
            rows = []
            for f in map(F, (1, 3, 11, 59)):
                x, y = k*r/(r*r+f*f), -k*f/(r*r+f*f)
                for channel in ("direct", "converse"):
                    rad = min(abs(x), abs(y))/rng.randint(12, 80)
                    # Independent signed offsets on a circle entirely inside the calibration radius.
                    a = F(rng.choice([-3, 3]), 5)*rad*F(9, 10)
                    b = F(rng.choice([-4, 4]), 5)*rad*F(9, 10)
                    rows.append(Reading(f, channel, x+a, y+b, rad))
            fit = solve(rows, sign)
            corner, strength = self.verify(fit, rows)
            self.assertGreater(sign*strength, 0)
            self.assertTrue(F(1, 100) <= corner <= 100)
            self.assertEqual(fit, solve(list(reversed(rows)), sign))
            # Double BOTH directions at the last frequency. A separate pole remains feasible there.
            changed = [Reading(q.hz, q.channel, 2*q.real, 2*q.imag, 2*q.radius) for q in rows[-2:]]
            self.verify(solve(changed, sign), changed)
            self.assertEqual(solve(rows[:-2]+changed, sign)["result"], "excluded")

    def test_unresolved_tangent_is_never_an_exclusion(self):
        # Unequal radii touching at one non-axial point. A large denominator prevents an
        # early small-rational witness. Independent exact substitution proves existence.
        x = F(314159265359, 10**11)
        rows = [inverse_circle(1, x, 4, 1), inverse_circle(1, x+F(9, 10), F(26, 5), F(1, 2))]
        u, v = x+F(3, 5), F(24, 5)
        self.verify({"result": "witness", "witness": dict(corner_Hz_exact=str(u/v),
                                                           strength_Hz_C_m2_exact=str(1/v))}, rows)
        fit = solve(rows)
        self.assertEqual(fit["result"], "unresolved", fit)
        self.assertLessEqual(fit["cuts"], disc["MAX_CUTS"])

    def test_full_size_panel(self):
        rows = [inverse_circle(f, 12, 1, F(1, 10000)) for f in range(1, 33) for _ in range(2)]
        self.assertEqual(self.verify(solve(rows), rows), (12, 1))


    def test_raw_command_forecast_is_independent_and_joint_score_finds_the_plant(self):
        def cli(*args, payload=None):
            run = subprocess.run([sys.executable, "-IB", "-Werror", str(TOOL), *args],
                                 input=payload, capture_output=True, check=True, timeout=60)
            self.assertEqual(run.stderr, b"")
            return run.stdout

        raw = cli("--example", "shifted", "--show-input")
        report = json.loads(cli("-", payload=raw))
        doc = json.loads(raw)
        records = [sweep["reduce_frequency"](doc, row) for row in doc["frequencies"]]
        self.assertEqual(sweep["one_pole"](records, [])["result"], "not_excluded")
        self.assertTrue(report["controls_consistent"])
        self.assertEqual((report["status"], report["admitted"], report["grants"]), ("Estimated", False, []))
        pole = report["single_pole"]
        self.verify(pole["coupling"], disc["measured"](records[:2]))
        self.assertEqual(pole["checks"], [dict(frequency_Hz=10.01, disjoint=[])])
        self.assertEqual(pole["storage"]["checks"], pole["checks"])
        for answer in (pole, pole["storage"]):
            self.assertEqual(answer["combined"]["result"], "excluded")
        proof = pole["combined"]["coupling"]
        self.assertIn("10.01 Hz direct", proof["reason"])
        self.assertIn("shared phase reference", report["next"])
        self.assertIn("10.0 Hz direct", proof["reason"])
        self.assertGreater(F(proof["lower_exact"]), F(proof["upper_exact"]))
        doc["frequencies"][-1] = dict(frequency_Hz=10.01, role="forecast")
        prior = json.loads(cli("-", payload=json.dumps(doc).encode()))
        self.assertNotEqual(prior["input_sha256"], report["input_sha256"])
        early = prior["single_pole"]
        self.assertNotIn("combined", early)
        self.assertNotIn("combined", early["storage"])
        self.assertEqual(early["checks"], [])
        for key in ("forecast_input_sha256", "coupling", "predictions", "corner_Hz"):
            self.assertEqual(early[key], pole[key])
        self.assertEqual(early["storage"]["predictions"], pole["storage"]["predictions"])

    def test_existing_examples_keep_their_witness_with_either_sign(self):
        for name in ("aligned", "reversed", "shunt", "mixed", "forecast", "stiffer"):
            doc = sweep["example"](name)
            for flip in (False, True):
                if flip:
                    for row in doc["frequencies"]:
                        for loops in row.get("loops", {}).values():
                            for samples in loops:
                                for sample in samples:
                                    sample[0], sample[2] = -sample[0], -sample[2]
                report = evaluate(doc)
                self.assertTrue(report["controls_consistent"])
                rows = [(row, None) for row in report["results"]]
                pole = report["single_pole"]
                _, k = self.verify(pole["coupling"], disc["measured"](rows[:2]))
                self.assertEqual(k < 0, flip)
                if name != "forecast":
                    _, k = self.verify(pole["combined"]["coupling"], disc["measured"](rows))
                    self.assertEqual(k < 0, flip)
                    self.assertEqual(pole["storage"]["combined"]["result"] == "excluded", name == "stiffer")

    def test_nonreciprocal_odd_signal_beats_component_boxes(self):
        doc = sweep["example"]("mixed")
        row = doc["frequencies"][1]
        amp = 1j*tau*10*.001*7.e-9*(1+1j)
        for sign, samples in zip((1, -1), row["loops"]["short"], strict=True):
            for j, sample in enumerate(samples):
                phase = tau*j/len(samples)
                sample[3] += sign*(amp*complex(cos(phase), sin(phase))).real
        report = evaluate(doc)
        check = report["results"][1]["tests"]["reciprocity_C_m2"]
        a, b = check["observed"], check["predicted"]
        for x, y in zip(a["peak"], b["peak"], strict=True):
            self.assertLess(abs(x-y), a["radius"]+b["radius"])
        self.assertFalse(check["overlaps"])
        self.assertFalse(report["controls_consistent"])
        self.assertIsNone(report["hypotheses"])
        self.assertIsNone(report["single_pole"])

    def test_decimal_disc_tangency(self):
        circle = sweep["Disc"]
        origin = circle(0j, .1)
        self.assertTrue(origin.intersects(circle(.18+.24j, .2)))
        self.assertFalse(origin.intersects(circle(.18000000000000002+.24j, .2)))


if __name__ == "__main__":
    unittest.main(verbosity=2)
