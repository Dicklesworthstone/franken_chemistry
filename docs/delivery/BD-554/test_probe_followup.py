"""Exercise the conditional two-grid thermometer planner and check its witnesses."""
from fractions import Fraction as F
from itertools import product
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
follow = runpy.run_path(str(HERE/"probe_followup.py"))
Segments = runpy.run_path(str(HERE/"probe_segments.py"))["Segments"]
replay = runpy.run_path(str(HERE/"probe_replay.py"))
plan = follow["plan"]

FIRST = (1, "probe_center", 60)
REST = (1, "rest_face", 300)
A, B, C = [(2, "probe_center", time) for time in (10, 60, 300)]
TRIPLE = ["1:probe_center:60", "1:rest_face:300", "2:probe_center:300"]


def reading(key):
    return dict(use=key[0], channel=key[1], time_s=key[2], candidate_K=300, uniform_K=300)


def example(columns, gains, *, fine=None, other=None, error=1):
    """Each two adjacent entries make one complete resistance series."""
    run = {"study": {"face_grid_m2K_W": [.03, .04], "error_K": error},
           "cases": [dict(face_resistance_m2K_W=r, uniform_index=i, interface_m2K_W=0)
                     for i in range(len(gains)//2) for r in (.03, .04)],
           "uniform": [dict(mixing=i, freeze_s=60) for i in range(len(gains)//2)]}

    def pairs(signals):
        return {k: [(v, 300) for v in vals] for k, vals in signals.items()}

    return Segments(run, [(gains, pairs(columns)), (other or gains, pairs(fine or columns))])


def keys(rows):
    return [(r["use"], r["channel"], r["time_s"]) for r in rows]


def verify(test, model, seen, offset, proof, *, ambiguous=True):
    """Rebuild predictions and every error from the two original rows on each grid."""
    noise = F(str(model.error)) - F(str(offset))
    test.assertEqual([h["fit_grid"] for h in proof["histories"]], [0, 1])
    signs = set()
    for hist in proof["histories"]:
        fit, t = hist["fit_grid"], F(hist["fraction"])
        i, j = hist["cases"]
        test.assertIn((i, j), model.pairs)
        test.assertTrue(0 <= t <= 1)

        def interpolate(p, q):
            return F(str(p))*(1-t) + F(str(q))*t

        test.assertEqual(F(hist["face_resistance_m2K_W"]), interpolate(model.faces[i], model.faces[j]))
        for row in seen + proof["additional_pairs"]:
            k = row["use"], row["channel"], row["time_s"]
            test.assertIn(k[0], [1, 2])
            values = model.grids[fit][1][k]
            for side, name in enumerate(["candidate", "uniform"]):
                bias = F(hist["offset_K"][k[1]+"."+name])
                test.assertLessEqual(abs(bias), F(str(offset)))
                prediction = interpolate(values[i][side], values[j][side])
                test.assertLessEqual(abs(F(str(row[name+"_K"])) - prediction - bias), noise)
        for g, grid in enumerate(model.grids):
            heat = interpolate(grid[0][i], grid[0][j])
            test.assertEqual(heat, F(hist["gain_J_m2_by_grid"][g]))
            signs.add(heat > 0)
    if ambiguous is not None:
        test.assertEqual(len(signs) == 2, ambiguous)


class ScheduleTests(unittest.TestCase):
    def test_no_individual_extra_pair_works_but_the_first_two_together_do(self):
        # Each gap of 1.5 K is possible with bias .75 K. The offset difference
        # cannot reverse by 3 K, even allowing both residuals at both times.
        model = example({REST: [300]*4, A: [301.5]*2+[300]*2,
                         B: [300]*2+[301.5]*2, C: [300]*2+[301.5]*2}, [1, 1, 0, 0])
        obs = [reading(REST)]
        stable = plan(model, obs, .75, "future")
        self.assertEqual(stable["status"], "separating")
        self.assertEqual(keys(stable["samples"]), [A, B])
        verify(self, model, obs, .75, stable["example"], ambiguous=False)
        free = plan(model, obs, 0, "future")
        self.assertEqual(free["status"], "ambiguous")
        verify(self, model, obs, 0, free["witness"])

    def test_new_pair_must_use_the_old_offset_and_support_includes_equality(self):
        def question(jump):
            return example({FIRST: [300]*4, A: [300+jump]*2+[300]*2}, [2, 2, -1, -1])

        obs = [reading(FIRST)]
        tie = plan(question(1), obs, .75, "future")
        self.assertEqual(tie["status"], "ambiguous")
        verify(self, question(1), obs, .75, tie["witness"])
        more = plan(question(1.0000001), obs, .75, "future")
        self.assertEqual(keys(more["samples"]), [A])

    def test_equality_cannot_supply_a_strictly_positive_gain(self):
        # The only common completions have x == y. Crossing zero at x=1/2
        # cannot give two signs unless the two heat grids actually disagree.
        signals = {FIRST: [300, 300], A: [300, 302]}
        obs = [reading(FIRST)]
        model = example(signals, [-1, 1], error=0)
        out = plan(model, obs, 0, "future")
        self.assertEqual(keys(out["samples"]), [A])
        verify(self, model, obs, 0, out["example"], ambiguous=False)
        same = plan(model, obs, 0, "future", face=(F(".035"),)*2)
        self.assertEqual((same["status"], same["last_use"]), ("resolved", "nonpositive"))
        # Ends agree in sign. Interior between the two heat zeros differs.
        changed = example(signals, [-1, 2], other=[-2, 1], error=0)
        found = plan(changed, obs, 0, "future")
        verify(self, changed, obs, 0, found["witness"])
        t, u = [F(row["fraction"]) for row in found["witness"]["histories"]]
        self.assertTrue(F(1, 3) < t == u <= F(2, 3))

    def test_impossible_completion_is_not_a_separating_experiment(self):
        obs = [reading(FIRST)]
        low = {FIRST: [300, 300], A: [300, 300]}
        high = {FIRST: [300, 300], A: [303, 303]}
        refused = plan(example(low, [-1, 1], fine=high), obs, 0, "future")
        self.assertEqual(refused["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        # Discard the incompatible reading, then try the next singleton.
        low[B] = high[B] = [300, 302]
        choice = plan(example(low, [-1, 1], error=0, fine=high), obs, 0, "future")
        self.assertEqual(keys(choice["samples"]), [B])

    def test_earlier_pairs_are_only_available_in_the_log(self):
        signals = {FIRST: [300, 302], REST: [300, 300], A: [300, 300]}
        m = example(signals, [-1, 1], error=0)
        seen = [reading(A), reading(REST)]
        late = plan(m, seen, 0, "future")
        self.assertEqual(late["eligible"], [])
        verify(self, m, seen, 0, late["witness"])
        log = plan(m, seen, 0, "archive")
        self.assertEqual(keys(log["samples"]), [FIRST])
        self.assertEqual(log, plan(m, list(reversed(seen)), 0, "archive"))

    def test_same_grid_ceiling_can_exceed_the_two_grid_lower_example(self):
        m = example({FIRST: [300, 300], A: [300, 302]}, [-1, 1],
                    fine={FIRST: [300, 300], A: [301, 301]}, error=.1)
        obs = [reading(FIRST)]
        answer = plan(m, obs, 0, "future")
        span = answer["heat_span"]
        self.assertEqual(span["exact_J_m2"], {"current": "2", "ceiling": "2", "attained": "6/5"})
        verify(self, m, obs, 0, span["example"], ambiguous=None)

    def test_optimize_the_span_without_promising_a_sign(self):
        # Each new reading separately allows |x-y| <= 2/4. Opposite slopes
        # on the same sensor together give 8 |x-y| <= 4 * residual = 1.
        obs = [reading(REST)]
        for offset, bound, expected in ((.75, "3/4", [A, B]), (0, "3", [A])):
            m = example({REST: [300]*2, A: [300, 304], B: [304, 300], C: [304, 300]}, [-3, 3])
            out = plan(m, obs, offset, "future")
            self.assertEqual(out["status"], "ambiguous")
            span = out["heat_span"]
            self.assertEqual(span["exact_J_m2"], {"current": "6", "ceiling": bound, "attained": bound})
            self.assertEqual(keys(span["samples"]), expected)
            verify(self, m, obs, offset, out["witness"])
            verify(self, m, obs, offset, span["example"], ambiguous=None)

    def test_compare_every_subset_at_the_ends_and_the_middle_of_the_error_box(self):
        # Point signals. Enumerate quarter-kelvin offsets independently. Each
        # observation interval has a common point iff their centres are close
        # enough. The offset bounds and all differences are on this lattice.
        for jump, offset in product((.25, .5, 1, 2), (0, .5, .75, 1)):
            shifts = [(0, 0, 0), (jump, -jump, 0), (1, 0, -2), (0, 0, 1)]
            gains = [-2, 0, 1, 3]
            columns = {REST: [300]*8}
            for k, trace in zip((A, B, C), zip(*shifts), strict=True):
                columns[k] = [300+x for x in trace for _ in range(2)]
            m = example(columns, [g for g in gains for _ in range(2)])
            out = plan(m, [reading(REST)], offset, "future")
            allowed = [x/4 for x in range(-4, 5) if abs(x/4) <= offset]
            values, mixed = [], []
            for mask in range(8):
                possible = []
                for i, j in product(range(4), repeat=2):
                    if any(all(abs(shifts[i][t]+a-shifts[j][t]-b) <= 2*(1-offset)
                               for t in range(3) if mask & (1 << t)) for a, b in product(allowed, repeat=2)):
                        possible.append((gains[i], gains[j]))
                values.append(max(x-y for x, y in possible))
                mixed.append(any(x > 0 >= y for x, y in possible))
            if mixed[-1]:
                target = [mask for mask, width in enumerate(values) if width == values[-1]]
                self.assertEqual(out["heat_span"]["ceiling_J_m2"], values[-1])
                result = out["heat_span"]["samples"]
            else:
                target = [mask for mask, flag in enumerate(mixed) if not flag]
                result = out["samples"]
            best = min(target, key=int.bit_count)
            self.assertEqual(keys(result), [k for i, k in enumerate((A, B, C)) if best & (1 << i)])


class ArchiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.model = replay["segment_model"](*replay["archived"]())

    def invoke(self, *args, readings=None, status=0):
        cmd = [sys.executable, "-IB", "-Werror", str(HERE/"probe_replay.py"), *args]
        proc = subprocess.run(cmd, input=json.dumps(readings), text=True, capture_output=True,
                              timeout=90, check=False)
        self.assertEqual(proc.returncode, status, proc.stderr or proc.stdout[:300])
        self.assertEqual(proc.stderr, "")
        out = json.loads(proc.stdout)
        self.assertFalse(out["admitted"] or out["grants"])
        if status:
            self.assertEqual(out["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        return out

    def test_case_39_both_joins_fit_even_with_all_eight_pairs_and_known_face(self):
        args = "--offset-K", ".008", "--both", "--case", "39", "--take", *TRIPLE
        result = self.invoke(*args, "--layered-face-m2K-W", ".0335", ".0335", "--plan-between", "archive")
        seen = result["readings"]["samples"]
        self.assertNotIn("follow_up", result["between"])
        for suffix, offset in (("", .008), ("_free_error", 0)):
            choice = result["conditioned"+suffix]["follow_up"]
            self.assertEqual(choice["status"], "ambiguous")
            self.assertEqual(len(choice["eligible"]), 5)
            self.assertEqual(keys(choice["witness"]["additional_pairs"]), keys(choice["eligible"]))
            verify(self, self.model, seen, offset, choice["witness"])
            fits = choice["witness"]["histories"]
            self.assertEqual({row["interface_m2K_W"] for row in fits}, {0, .01})
            self.assertEqual({F(row["face_resistance_m2K_W"]) for row in fits}, {F(".0335")})
            span = choice["heat_span"]
            self.assertEqual(span["samples"], [])
            self.assertEqual(len(set(span["exact_J_m2"].values())), 1)
            verify(self, self.model, seen, offset, span["example"], ambiguous=None)
        again = self.invoke("--offset-K", ".008", "--both", "--readings", "-", "--plan-between", "archive",
                            readings=result["readings"])
        self.assertEqual(again["conditioned"], result["conditioned"])
        self.assertEqual(again["conditioned_free_error"], result["conditioned_free_error"])

    def test_case_24_first_temperature_narrows_the_six_remaining_pairs_to_three(self):
        out = self.invoke("--case", "24", "--offset-K", ".008", "--take", TRIPLE[0], "--plan-between", "future")
        action = out["between"].pop("follow_up")
        old = replay["replay"](.008, case=24, take=TRIPLE[:1], between=True)
        self.assertEqual(out, json.loads(json.dumps(old)))
        self.assertEqual(len(action["eligible"]), 6)
        self.assertEqual(action["status"], "ambiguous")
        verify(self, self.model, out["readings"]["samples"], .008, action["witness"])
        span = action["heat_span"]
        self.assertEqual(keys(span["samples"]), [(1, "probe_center", 300), REST, A])
        self.assertAlmostEqual(span["current_J_m2"], 76.518013, places=5)
        self.assertAlmostEqual(span["ceiling_J_m2"], 43.902931, places=5)
        self.assertEqual(span["exact_J_m2"]["ceiling"], span["exact_J_m2"]["attained"])
        verify(self, self.model, out["readings"]["samples"], .008, span["example"], ambiguous=None)

    def test_never_plan_from_a_failed_fit_or_another_question(self):
        for args in [[], ["--score"], ["--case", "1", "--check-opposite"],
                     ["--case", "1", "--check-resistance", ".0335"], ["--case", "0", "--take", "3:probe_center:60"]]:
            self.invoke("--plan-between", "future", *args, status=2)
        self.invoke("--case", "1", "--plan-between", "never", status=2)
        self.invoke("--case", "1", "--plan-between", "archive", "--plan-between", "future", status=2)
        doc = replay["replay"](0, case=10, take=TRIPLE)["readings"]
        doc["samples"][0]["candidate_K"] = 100
        out = self.invoke("--readings", "-", "--both", "--plan-between", "archive", readings=doc, status=2)
        self.assertNotIn("follow_up", out["between"])
        self.assertNotIn("follow_up", out["between_free_error"])


if __name__ == "__main__":
    unittest.main()
