"""Run with python3 -I -B docs/delivery/BD-554/test_melt.py."""
from copy import deepcopy
from fractions import Fraction as F
from io import StringIO
from itertools import product
from math import exp, fsum, log
from pathlib import Path
from random import Random
import runpy
import unittest

HERE = Path(__file__).parent
m = runpy.run_path(str(HERE / "melt_window.py"))
l = runpy.run_path(str(HERE / "liquidus.py"))
Solid, equilibrium, window = (m[k] for k in ("Solid", "equilibrium", "window"))
a = Solid(100, 330, 20000)
b = Solid(140, 345, 32000)


def direct(solids, masses, t):
    # Independent root by bisection on the mole balance, with ideal activity.
    n = [w / p.g_mol for p, w in zip(solids, masses)]
    s = [exp(p.fusion_J_mol / m["R"] * (1 / p.tm_K - 1 / t)) for p in solids]
    lo, hi = 0., sum(n)
    for _ in range(75):
        mid = (lo + hi) / 2
        if fsum(min(amount / mid, x) for amount, x in zip(n, s)) >= 1:
            lo = mid
        else:
            hi = mid
    liquid = [min(mol, fraction * lo) for mol, fraction in zip(n, s)]
    return sum(p.fusion_J_mol * v for p, v in zip(solids, liquid)), sum(
        p.g_mol * v for p, v in zip(solids, liquid))


class PhaseTests(unittest.TestCase):
    def test_slot_and_route_swap_cannot_override_recorded_premixes(self):
        folder = HERE / "counted"
        cards = m["read"](folder / "synthetic-cards.json")
        for prefix in ("", "pooled-"):
            recipe = m["read"](folder / (prefix + "recipe.json"))
            row = m["read"](folder / (prefix + "observations.json"))["sample"]["reports"][0]
            baseline = m["simulate"](recipe, cards, 295, 307, row)
            recipe["basis_steps"].reverse()
            for step in recipe["basis_steps"]:
                step["members"].reverse()
            self.assertEqual(baseline, m["simulate"](recipe, cards, 295, 307, row))
            # The route still agrees with the slots and the whole feed is unchanged.
            # Package A now receives B's hexadecanoic acid instead of A's dodecanoic acid.
            a, b = recipe["route"]["operations"][:2]
            a["inputs"][1], b["inputs"][1] = b["inputs"][1], a["inputs"][1]
            first, second = recipe["slots"][1::2]
            first["package"], second["package"] = second["package"], first["package"]
            for selection in (None, row):
                with self.subTest(prefix=prefix, selected=selection is not None), self.assertRaisesRegex(
                    ValueError, "package-A"
                ):
                    m["simulate"](recipe, cards, 295, 307, selection)

    def test_commanded_bases_must_close_exactly_before_rounding(self):
        original = m["read"](HERE / "counted/recipe.json")
        # Keep the shares summing to one and both binary64 values unchanged.
        def drift(report):
            shares = report["bases"]["package-A"]["fractions"]
            for name, sign in zip(shares, (1, -1), strict=True):
                exact = F(shares[name])
                wrong = exact + F(sign, 10**24)
                self.assertEqual(float(wrong), float(exact))
                shares[name] = str(wrong)

        for change in (drift, lambda r: r["entry_basis"].update(amount_unit="kg"),
                       lambda r: r["bases"]["package-A"].update(total="50.145000000000000001"),
                       lambda r: r["bases"]["package-B"].update(amount_unit="mg"),
                       lambda r: r["bases"].pop("package-B"), lambda r: r.pop("basis_steps"),
                       lambda r: r["basis_steps"].append(r["basis_steps"][0]),
                       lambda r: r["basis_steps"][1]["members"].append("A_decanoic"),
                       lambda r: r["basis_steps"][1].update(total="50"),
                       lambda r: r["basis_steps"][2].update(members=["B_decanoic", "A_decanoic"])):
            report = deepcopy(original)
            change(report)
            with self.subTest(change=change), self.assertRaises(ValueError):
                m["mass_feed"](report)

    def test_support_alone_cannot_bypass_missing_normalization(self):
        recipe = m["read"](HERE / "counted/recipe.json")
        support = m["read"](HERE / "counted/observations.json")["sample"]["reports"][0]
        support.pop("balance_point")
        amounts = m["mass_feed"](recipe)[0]
        m["bind"](recipe, support, amounts)
        support.pop("normalization")
        with self.assertRaisesRegex(ValueError, "normalization"):
            m["bind"](recipe, support, amounts)

    def test_explicit_input_cannot_be_an_absent_document(self):
        self.assertIsNone(m["read_optional"](None))
        self.assertEqual(m["document"](StringIO('{"contact":null}')), {"contact": None})
        for raw in ("null", "[]", "false", '{"a":1,"a":2}', '{"a":NaN}', '{"a":1e400}'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                m["document"](StringIO(raw))
        with self.assertRaises(OSError):
            m["read_optional"]("")

    def test_generated_balance_against_bisection(self):
        rng = Random(55401)
        for i in range(1000):
            pure = [Solid(rng.uniform(50, 400), rng.uniform(270, 360), rng.uniform(12000, 55000))
                    for _ in range(1 + i % 8)]
            mass = [rng.uniform(.01, 40) for _ in pure]
            t = rng.uniform(255, 385)
            energy, melted = equilibrium(pure, mass, t)
            heat, grams = direct(pure, mass, t)
            self.assertAlmostEqual(energy, heat, places=7, msg=i)
            self.assertAlmostEqual(melted, grams, places=9, msg=i)

    def test_delta_cp_and_ambiguity(self):
        pure = Solid(100, 330, 20000, 30)
        self.assertEqual(equilibrium([pure], [100], 320), (0, 0))
        self.assertEqual(equilibrium([pure], [100], 350), (20600, 100))
        h = .001
        derivative = (log(pure.at(310 + h)[0]) - log(pure.at(310 - h)[0])) / (2 * h)
        self.assertAlmostEqual(derivative * m["R"] * 310**2, 19400, places=4)
        for t in (330, 1 / (1 / 330 + m["R"] * log(2) / 20000)):
            with self.assertRaisesRegex(ValueError, "coexistence"):
                equilibrium([a] if t == 330 else [a, a], [1] if t == 330 else [1, 1], t)

    def test_phase_boundary_beats_every_corner(self):
        cells = [[(a, [0]), (a, [1])]]
        support = ([(F(1), F(6)), (F(3), F(3))], (F(1), F(1)), (F(0), F(0)))
        answer = m["optimize"](cells, ["A", "B"], support, 280, 305)
        corners = [window(cells, [g, 3], 280, 305)["window_J_g"] for g in (1, 6)]
        self.assertAlmostEqual(answer["min"]["window_J_g"], min(corners))
        self.assertAlmostEqual(answer["max"]["window_J_g"], 200)
        self.assertLess(max(corners), 160)
        self.assertTrue(1 < F(answer["max"]["indicated_g"]["A"]) < 6)

    def test_distinguish_boundary_contact_from_strictly_empty_region(self):
        # At this mass ratio A just saturates the liquid. No float conversion
        # of the indication can distinguish these three supports.
        sat = F(a.at(305)[0])
        edge = 3 * sat / (1 - sat)
        eps = F(1, 10**30)
        self.assertEqual(float(edge - eps), float(edge + eps))
        for lo, count in ((edge - eps, 2), (edge, 2), (edge + eps, 1)):
            support = ([(lo, edge + 2 * eps), (3, 3)], (1, 1), (0, 0))
            with self.subTest(lo=lo):
                result = m["optimize"]([[(a, [0]), (a, [1])]], ["A", "B"], support, 280, 305)
                self.assertEqual((result["feasible"], result["excluded"]), (count, 3 - count))
                for label in ("min", "max"):
                    self.assertTrue(lo <= F(result[label]["indicated_g"]["A"]) <= edge + 2 * eps)

    def test_tiny_contradiction_and_bad_certificates(self):
        # Neither inequality alone excludes the nonnegative quadrant.
        A = [(1, 1), (-1, -1)]
        costs = [2, 1]
        limit = F(1, 2)
        eps = F(1, 10**30)
        solve = m["region_extrema"]
        lower, upper = solve(A, [limit, -limit], costs, iter(range(20)))
        self.assertEqual((lower, upper), ([0, limit], [limit, 0]))
        self.assertIsNone(solve(A, [limit, -limit - eps], costs, iter(range(20))))
        check = m["check_certificate"]
        with self.assertRaisesRegex(ValueError, "exclusion"):
            check(A, [limit, -limit], [1, 1])
        with self.assertRaisesRegex(ValueError, "exclusion"):
            check(A, [limit, -limit - eps], [0, 1])
        with self.assertRaisesRegex(ValueError, "multipliers"):
            check(A, [limit, -limit], [-1, 0])
        with self.assertRaisesRegex(ValueError, "optimum"):
            check(A, [limit, -limit], [2, 0], costs, lower)
        with self.assertRaisesRegex(ValueError, "optimum"):
            check(A, [limit, -limit], [1, 0], costs, lower)

    def test_unsolved_later_region_withholds_earlier_extrema(self):
        support = ([(1, 6), (3, 3)], (1, 1), (0, 0))
        cells = [[(a, [0]), (a, [1])]]
        self.assertEqual(m["optimize"](cells, ["A", "B"], support, 280, 305)["feasible"], 3)
        with self.assertRaisesRegex(ValueError, "unresolved phase region .* after 1 feasible .*pivot limit"):
            m["optimize"](cells, ["A", "B"], support, 280, 305, pivot_limit=8)

    def test_sub_nanogram_interior_maximum_replays(self):
        unit = F(1, 10**12)
        support = ([(unit, 6 * unit), (3 * unit, 3 * unit)], (1, 1), (0, 0))
        cells = [[(a, [0]), (a, [1])]]
        peak = m["optimize"](cells, ["A", "B"], support, 280, 305)["max"]
        self.assertEqual(peak["window_J_g"], 200)
        self.assertTrue(unit < F(peak["indicated_g"]["A"]) < 6 * unit)
        self.assertAlmostEqual(peak["replay_J_g"], 200)
        with self.assertRaisesRegex(ValueError, "unresolved component mole"):
            equilibrium([a], [5e-324], 280)

    def test_full_counted_boxes_cover_the_selected_feed_and_replay(self):
        folder = HERE / "counted"
        cards = m["read"](folder / "synthetic-cards.json")
        for prefix in ("", "pooled-"):
            recipe = m["read"](folder / (prefix + "recipe.json"))
            row = m["read"](folder / (prefix + "observations.json"))["sample"]["reports"][0]
            selected = m["simulate"](recipe, cards, 295, 307, row)["selected"]["window_J_g"]
            row.pop("balance_point")
            report = m["simulate"](recipe, cards, 295, 307, row)
            self.assertEqual((report["colour"], report["admitted"], report["grants"]), ("Estimated", False, []))
            box = report["weighed"]
            self.assertLessEqual(box["min"]["window_J_g"], selected)
            self.assertGreaterEqual(box["max"]["window_J_g"], selected)
            amounts, _, cells, _ = m["prepare"](recipe, cards)
            readings, scales, offsets = m["bind"](recipe, row, amounts)
            for label in ("min", "max"):
                item = box[label]
                args = item["recipe_args"]
                scale, offset = map(F, args[1:3])
                self.assertTrue(scales[0] <= scale <= scales[1] and offsets[0] <= offset <= offsets[1])
                raw = dict(zip(args[5::3], map(F, args[6::3]), strict=True))
                masses = []
                for name, (lo, hi) in zip(amounts, readings, strict=True):
                    self.assertTrue(lo <= raw[name] <= hi)
                    masses.append(float(raw[name] * scale + offset))
                self.assertAlmostEqual(window(cells, masses, 295, 307)["window_J_g"], item["window_J_g"])

    def test_finished_checkpoints_have_replayable_readings_without_changing_feed_heat(self):
        folder = HERE / "counted"
        recipe = m["read"](folder / "recipe.json")
        cards = m["read"](folder / "synthetic-cards.json")
        row = m["read"](folder / "finished-observations.json")["sample"]["reports"][0]
        row.pop("balance_point")
        feed = dict(row)
        article = feed.pop("article")
        baseline = m["simulate"](recipe, cards, 295, 307, feed)["weighed"]
        result = m["simulate"](recipe, cards, 295, 307, row)
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        for label in ("min", "max"):
            item = result["weighed"][label]
            args = item["recipe_args"]
            self.assertEqual(item["window_J_g"], baseline[label]["window_J_g"])
            self.assertEqual(args[:-2], baseline[label]["recipe_args"])
            self.assertNotIn("--article-reading", args[:-2])
            self.assertEqual(args[-2], "--article-reading")
            raw = F(args[-1])
            scale, offset = map(F, args[1:3])
            final = raw * scale + offset
            masses = {name: F(g) * scale + offset for name, g in zip(args[5:-2:3], args[6:-2:3], strict=True)}
            def contains(box, value):
                self.assertTrue(F(box["lo"]) <= value <= F(box["hi"]), (label, box, value))
            contains(article["indicated"], raw)
            contains(article["corrected_mass"], final)
            contains(article["unassigned_net_loss"], sum(masses.values()) - final)
            remainder = F(1)
            for part in article["retained"]:
                fraction = masses[part["slot"]] / final
                contains(part["fraction_projection"], fraction)
                remainder -= fraction
            contains(article["remainder_fraction_projection"], remainder)

        article["retained"][0]["retained_input_fraction"] = "1/2"
        with self.assertRaisesRegex(ValueError, "partial retention"):
            m["simulate"](recipe, cards, 295, 307, row)

    def test_replay_joint_extrema_and_scale_invariance(self):
        names = list("abcd")
        cells = [[(a, [0, 2]), (b, [1]), (Solid(90, 310, 22000), [3])]]
        limits = [(F(v), F(v + 1)) for v in (1, 3, 1, 2)]
        scale, offset = (F(1), F(2)), (F(-1, 2), F(1, 4))
        result = m["optimize"](cells, names, (limits, scale, offset), 295, 318)
        scaled = m["optimize"](cells, names, ([(x*7, y*7) for x, y in limits], scale,
                                              tuple(v*7 for v in offset)), 295, 318)
        for key in ("min", "max"):
            item = result[key]
            self.assertAlmostEqual(item["window_J_g"], scaled[key]["window_J_g"], places=6)
            masses = [float(F(item["indicated_g"][k]) * F(item["scale"]) + F(item["offset_g"]))
                      for k in names]
            self.assertAlmostEqual(window(cells, masses, 295, 318)["window_J_g"], item["window_J_g"])
        grids = [[x, (x+y)/2, y] for x, y in [scale, offset, *limits]]
        for s, d, *r in product(*grids):
            heat = window(cells, [float(x*s+d) for x in r], 295, 318)["window_J_g"]
            self.assertLessEqual(heat, result["max"]["window_J_g"] + 1e-6)
            self.assertGreaterEqual(heat, result["min"]["window_J_g"] - 1e-6)

    def test_reject_wrong_routes_and_inconsistent_experiment(self):
        slots = {s: dict(package=s[0]) for s in ("a1", "a2", "b1", "b2")}
        ops = [dict(kind="mix", label="premix", inputs=[k+"1", k+"2"]) for k in "ab"]
        route = dict(input_binding=None, final_streams=None, operations=ops, operation_count=2)
        self.assertEqual(m["compartments"](slots, route), [["a1", "a2"], ["b1", "b2"]])
        ops.append(dict(kind="mix", label="mix", inputs=["a", "b"]))
        route["operation_count"] += 1
        self.assertEqual(m["compartments"](slots, route), [list(slots)])
        for inputs in [["a", "missing"], ["a", "a"], ["a"]]:
            ops[-1]["inputs"] = inputs
            with self.assertRaises(ValueError):
                m["compartments"](slots, route)
        with self.assertRaises(ValueError):
            m["unique"]([("a", 1), ("a", 1)])
        point = dict(scale="1", offset_g="0", corrected_total_g="10",
                     slots=[dict(slot="a", indicated_g="10", corrected_g="10", fraction="1")])
        support = ([(9, 11)], (1, 2), (0, 1))
        self.assertEqual(m["selected_masses"](point, ["a"], support), [10.])
        point["scale"] = "2"
        with self.assertRaises(ValueError):
            m["selected_masses"](point, ["a"], support)

    def test_liquidus_pure_and_ideal_limit(self):
        self.assertAlmostEqual(l["liquidus"]([1.], [312.], [24500.], [200., 400.]), 312.)
        t = l["liquidus"]([.2, .8], [330., 345.], [20000., 32000.], [200., 400.])
        self.assertAlmostEqual(t, 1 / (1 / 345 - m["R"] * log(.8) / 32000))
        with self.assertRaises(ValueError):
            l["liquidus"]([.2, .7], [330., 345.], [20000., 32000.], [200., 400.])

    def test_original_unifac_reciprocity(self):
        subgroups = {"u": ["a", 1.1, .8], "v": ["b", .4, .3], "w": ["a", .3, .1]}
        counts = [{"u": 2, "w": 1}, {"u": 1, "v": 2}]
        with self.assertRaises(KeyError):
            l["Groups"](counts, subgroups, {"a": {"b": 99}})
        model = l["Groups"](counts, subgroups, {"a": {"b": 99}, "b": {"a": -25}})
        for t in (275, 332):
            self.assertAlmostEqual(model.log_gamma([1., 0.], t)[0], 0.)
            self.assertAlmostEqual(model.log_gamma([0., 1.], t)[1], 0.)
            for x in (.05, .45, .78):
                h = 1e-5
                lo, hi = [model.log_gamma([v, 1-v], t) for v in (x-h, x+h)]
                self.assertGreater(abs(hi[0]), 1e-5)
                self.assertAlmostEqual(l["dot"]([x, 1-x], [(u-v)/(2*h) for u, v in zip(hi, lo)]),
                                       0., places=7)


if __name__ == "__main__":
    unittest.main(verbosity=2)
