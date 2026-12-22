"""Check binary solid solutions against chemical potentials, including split wells."""
from decimal import Decimal, localcontext
from itertools import product
import json
from math import exp, inf, log, nextafter, sqrt
from pathlib import Path
from random import Random
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from test_thermal_phase_curve import DomainError, R, branch, pure, regular, request, thermal


def command(a, b, xs, lo, hi=None):
    cmd = request(a, b, xs)
    cmd["inputs"].update(solid_model="regular_lattices",
                         solid_interaction_J_mol={"alpha": [lo, lo if hi is None else hi]})
    return cmd


def contacts(point):
    record, = point["solid_compositions"]
    return record["x_first_intervals"]


class Lattices(unittest.TestCase):
    def test_dilute_support_below_pure_endpoints(self):
        # Minimize in composition, independently of the solver's log-odds equation.
        # For nonnegative bias the favored minimum is in [0, 1/2].
        for chi, bias in [(0, 40), (1, 40), (40, 0), (40, 3), (-10, 50), (3, 0), (0, 30)]:
            with self.subTest(chi=chi, bias=bias), localcontext() as ctx:
                ctx.prec = 80
                lo, hi = Decimal(0), Decimal(".5")
                for _ in range(220):
                    x = (lo+hi)/2
                    if (x/(1-x)).ln() + chi*(1-2*x) + bias < 0:
                        lo = x
                    else:
                        hi = x
                expected = x*x.ln() + (1-x)*(1-x).ln() + chi*x*(1-x) + bias*x
                self.assertLess(expected, 0)
                for a, b in [(bias, 0), (0, bias)]:
                    value = regular.Phase(1, chi, a, b).support(0)[0]
                    self.assertLess(value, 0)
                    self.assertAlmostEqual(value/float(expected), 1, places=12)

    def test_a_larger_solid_penalty_cannot_displace_the_lower_one(self):
        # Same pure functions for both lattices. At any interior crystal
        # composition y, raising omega raises G by delta_omega * y * (1-y).
        for h, omega, x in [(12000, 25000, .1), (50000, 10000, .001), (50000, 30000, .5)]:
            a = pure()
            a["liquid"] = branch(h/3, h)
            a["crystals"]["beta"] = branch(0, 0)
            for lower, higher in [("alpha", "beta"), ("beta", "alpha")]:
                with self.subTest(h=h, omega=omega, lower=lower):
                    cmd = command(a, a, [x, 1-x], omega)
                    cmd["inputs"]["solid_interaction_J_mol"] = {
                        lower: [omega]*2, higher: [omega*(1+1e-12)]*2}
                    for point in thermal.estimate(cmd)["points"]:
                        self.assertIn(lower, point["possible_lattices"])
                        self.assertIn(lower, [r["lattice"] for r in point["solid_compositions"]])

    def test_ideal_limit_and_dilution(self):
        xs = [0, 1e-40, .1, .5, .9, 1]
        cmd = request(pure(), pure(2000), xs)
        cmd["inputs"]["solid_model"] = "shared_lattices"
        shared = thermal.estimate(cmd)["points"]
        self.assertEqual(shared, thermal.estimate(command(pure(), pure(2000), xs, 0))["points"])
        for x, point in zip(xs, shared, strict=True):
            lo, hi = contacts(point)[0]
            # Identical latent heats make the segregation factor temperature independent.
            expected = x/(x+(1-x)*exp(-10/R))
            if x in (0, 1):
                self.assertEqual([lo, hi], [x, x])
            else:
                for y in [lo, hi]:
                    self.assertAlmostEqual(y/expected, 1, places=12)

    def test_independent_chemical_potentials_and_convex_envelope(self):
        xs = [.05, .3, .7, .95]
        solids = [thermal.model.Solid(100, t, 12000) for t in [300, 240]]
        for omega in [2000, 9000]:
            out = thermal.estimate(command(pure(), pure(2000), xs, omega))
            for x, pt in zip(xs, out["points"], strict=True):
                t = pt["liquidus_interval_K"][1]
                other = regular.Regular(omega, 0).bind(solids, [x, 1-x]).transitions(200, 400)
                self.assertAlmostEqual(t, other["liquidus_K"], places=9)
                interval, = contacts(pt)
                for y in interval:
                    for z, w, tm in [(x, y, 300), (1-x, 1-y, 240)]:
                        self.assertAlmostEqual(12000*(1-t/tm)+R*t*log(z/w), omega*(1-w)**2, places=6)

    def test_two_global_contacts_via_cli(self):
        cmd = command(pure(), pure(), [.5], 10000)
        proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                              input=json.dumps(cmd), text=True, capture_output=True, check=True, timeout=15)
        result = json.loads(proc.stdout)
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        point, = result["points"]
        t = point["liquidus_interval_K"][0]
        left, right = contacts(point)
        self.assertLess(left[1], .5)
        self.assertGreater(right[0], .5)
        self.assertAlmostEqual(left[0]+right[1], 1)

        def gap(y):
            entropy = sum(v*log(v) for v in (y, 1-y) if v)
            return R*t*(entropy+log(2)) + 10000*y*(1-y) - (12000-40*t)

        for y in left+right:
            self.assertAlmostEqual(gap(y), 0, places=8)
        self.assertGreater(gap(.5), 0)
        self.assertGreaterEqual(min(gap(i/1000) for i in range(1001)), -1e-8)

    def test_swap_and_interaction_limits(self):
        xs = [.125, .5, .875]
        low = thermal.estimate(request(pure(), pure(2000), xs))["points"]
        runs = [thermal.estimate(command(pure(), pure(2000), xs, w))["points"] for w in [0, 8000, 47000]]
        reverse = thermal.estimate(command(pure(2000), pure(), [1-x for x in xs], 8000))["points"]
        for i, rev in enumerate(reverse):
            temps = [p[i]["liquidus_interval_K"][0] for p in runs+[low]]
            self.assertGreater(temps[0], temps[1])
            self.assertGreater(temps[1], temps[2])
            self.assertAlmostEqual(temps[2], temps[3], places=5)
            self.assertAlmostEqual(rev["liquidus_interval_K"][0], temps[1], places=10)
            self.assertAlmostEqual(contacts(rev)[0][0]+contacts(runs[1][i])[0][1], 1, places=12)

    def test_simultaneous_uncertainty(self):
        a, b = pure(), pure()
        a["liquid"]["g_ref_J_mol"] = [3900, 4100]
        b["liquid"]["h_J_mol"] = [[11900, 12100]]*2
        for lower, expected in [(7000, 2), (0, 1)]:
            pt, = thermal.estimate(command(a, b, [.5], lower, 10000))["points"]
            self.assertEqual(len(contacts(pt)), expected)
            lo, hi = pt["liquidus_interval_K"]
            for g, h, w in product([3900, 4100], [11900, 12100], [lower, 10000]):
                data = pure()
                data["liquid"] = branch(4000, h)
                check, = thermal.estimate(command(pure(g), data, [.5], w))["points"]
                self.assertTrue(lo <= check["liquidus_interval_K"][0] <= check["liquidus_interval_K"][1] <= hi)
                for interval in contacts(check):
                    self.assertTrue(any(u <= interval[0]+1e-12 and v >= interval[1]-1e-12
                                        for u, v in contacts(pt)))

    def test_multiple_forms_and_critical_point(self):
        a = pure()
        a["crystals"]["beta"] = branch(100, 0)
        cmd = command(a, a, [.5, 1], 9000)
        cmd["inputs"]["solid_interaction_J_mol"]["beta"] = [0, 0]
        mixed, end = thermal.estimate(cmd)["points"]
        self.assertEqual([mixed["possible_lattices"], end["possible_lattices"]], [["beta"], ["alpha"]])
        self.assertEqual(thermal.equilibrium.contact_ranges(0, 0, 2, 2), [[.5, .5]])
        chi = nextafter(2., inf)
        left, right = thermal.equilibrium.contact_ranges(0, 0, chi, chi)
        # Near criticality atanh(m) = chi*m/2 with m = 2*x - 1.
        self.assertAlmostEqual((right[0]-left[1])/sqrt(1.5*(chi-2)), 1, places=4)

    def test_reject_unidentifiable_or_reentrant_inputs(self):
        cmd = command(pure(), pure(), [.5], 0)
        for bound in [None, {}, {"beta": [1, 2]}, {"alpha": [2, 3], "beta": [0, 0]}, [1, 2],
                      *({"alpha": v} for v in [[True, 1], [2], "12", [-2, 0], [10, 9], [0, 48000],
                                               [0, float("inf")], [0, float("nan")]])]:
            cmd["inputs"]["solid_interaction_J_mol"] = bound
            with self.subTest(bound=bound), self.assertRaises(DomainError):
                thermal.estimate(cmd)
        for mode in ("separate", "shared_lattices"):
            cmd = command(pure(), pure(), [.5], 0)
            cmd["inputs"]["solid_model"] = mode
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class LiquidMixing(unittest.TestCase):
    def test_nearly_identical_contact_roots_are_ordered(self):
        cmd = command(pure(2737), pure(4003), [.6381092273357615], 3500)
        cmd["inputs"]["liquid_interaction_J_mol"] = [1000, 1000]
        pt, = thermal.estimate(cmd)["points"]
        (a, b), = contacts(pt)
        self.assertLessEqual(a, b)
        self.assertAlmostEqual(b, .24236331483491, places=12)

    def test_equal_end_members_and_zero_limit(self):
        cmd = request(pure(), pure(), [0, .25, .5, 1])
        ideal = thermal.estimate(cmd)
        for w in [-3000, 0, 2500]:
            cmd["inputs"]["liquid_interaction_J_mol"] = [w, w]
            result = thermal.estimate(cmd)
            if not w:
                self.assertEqual(result, ideal)
            for pt in result["points"]:
                x = max(pt["x_first"], 1-pt["x_first"])
                expected = (12000+w*(1-x)**2)/(40-R*log(x))
                for t in pt["liquidus_interval_K"]:
                    self.assertAlmostEqual(t, expected, places=10)
            for t in result["eutectic"]["temperature_interval_K"]:
                self.assertAlmostEqual(t, (12000+w/4)/(40+R*log(2)), places=10)
            lo, hi = result["eutectic"]["x_first_interval"]
            self.assertTrue(lo <= .5 <= hi)
            self.assertLess(hi-lo, 1e-14)

    def test_eutectic_chemical_potentials_and_exchange(self):
        for w in [-900, 1900]:
            cmd = request(pure(), pure(2000), [.25, .5])
            cmd["inputs"]["liquid_interaction_J_mol"] = [w, w]
            result = thermal.estimate(cmd)["eutectic"]
            t = result["temperature_interval_K"][0]
            x = result["x_first_interval"][0]
            for tm, z in [(300, x), (240, 1-x)]:
                self.assertAlmostEqual(12000*(1-t/tm)+R*t*log(z)+w*(1-z)**2, 0, places=7)
            cmd["inputs"]["pair"].reverse()
            rev = thermal.estimate(cmd)["eutectic"]
            self.assertAlmostEqual(rev["x_first_interval"][1], 1-x, places=11)
            self.assertAlmostEqual(rev["temperature_interval_K"][0], t, places=10)

    def test_coupled_liquid_and_solid(self):
        solids = [thermal.model.Solid(100, t, 12000) for t in [300, 240]]
        for w in [-1000, 2500]:
            cmd = command(pure(), pure(2000), [.15, .5, .8], 4500)
            cmd["inputs"]["liquid_interaction_J_mol"] = [w, w]
            for pt in thermal.estimate(cmd)["points"]:
                x = pt["x_first"]
                ref = regular.Regular(4500, w).bind(solids, [x, 1-x]).transitions(200, 400)
                t = pt["liquidus_interval_K"][0]
                self.assertAlmostEqual(t, ref["liquidus_K"], places=9)
                y = contacts(pt)[0][0]
                for z, v, tm in [(x, y, 300), (1-x, 1-y, 240)]:
                    self.assertAlmostEqual(12000*(1-t/tm)+R*t*log(z/v)+w*(1-z)**2,
                                           4500*(1-v)**2, places=7)

    def test_liquid_uncertainty(self):
        a = pure()
        a["liquid"]["g_ref_J_mol"] = [3800, 4200]
        cmd = request(a, pure(3000), [.25])
        cmd["inputs"]["liquid_interaction_J_mol"] = [-1200, 1800]
        bounds = thermal.estimate(cmd)
        for w, g in product([-1200, 0, 1800], [3800, 4200]):
            cmd["inputs"].update(liquid_interaction_J_mol=[w, w], phases={"A": pure(g), "B": pure(3000)})
            pt = thermal.estimate(cmd)
            for k in ["temperature_interval_K", "x_first_interval"]:
                a, b = bounds["eutectic"][k]
                self.assertTrue(all(a-1e-12 <= v <= b+1e-12 for v in pt["eutectic"][k]))
            a, b = bounds["points"][0]["liquidus_interval_K"]
            self.assertTrue(all(a <= v <= b for v in pt["points"][0]["liquidus_interval_K"]))

    def test_refuse_liquid_demixing_reentry_and_persistent_crystals(self):
        for value in [[0, 3400], [0, float("nan")], [-12000, 0], [-10000, 0], [2, -2], [True, 2], 15]:
            cmd = command(pure(), pure(), [.5], 9000)
            cmd["inputs"]["liquid_interaction_J_mol"] = value
            with self.subTest(bounds=value), self.assertRaises(DomainError):
                thermal.estimate(cmd)
        cmd = command(pure(5900), pure(5900), [.5], 0)
        cmd["inputs"]["liquid_interaction_J_mol"] = [3000, 3000]
        with self.assertRaisesRegex(DomainError, "upper endpoint"):
            thermal.estimate(cmd)


class ActivityOrder(unittest.TestCase):
    @staticmethod
    def row(t, u, low, high):
        return dict(pure_crystal="A", pressure_Pa=100000, T_K=t, uncertainty_K=u, x_interval=[low, high])

    def evaluate(self, rows):
        return thermal.estimate(dict(operation="liquidus_constraint",
                                     inputs=dict(smiles="A", pressure_Pa=100000, observations=rows)))

    def test_overlap_equality_and_trace(self):
        cold = self.row(200, 2, .5, .8)
        warm = self.row(205, 3, .1, .5)
        self.assertIsNone(self.evaluate([cold, warm])["ideality_conflict"])
        warm["T_K"] = 206
        out = self.evaluate([warm, cold])
        self.assertEqual(out["conditional_floor_K"], 203)
        self.assertEqual(out["ideality_conflict"], dict(colder_index=1, warmer_index=0,
                         temperature_gap_K=1, ln_gamma_warm_over_cold_lower=0))
        warm["x_interval"] = [0, .51]
        self.assertIsNone(self.evaluate([cold, warm])["ideality_conflict"])
        warm["x_interval"] = [0, 5e-324]
        self.assertAlmostEqual(self.evaluate([warm, cold])["ideality_conflict"]["ln_gamma_warm_over_cold_lower"],
                               log(.5)-log(5e-324))

    def test_sweep_matches_every_ordered_pair(self):
        rng = Random(313)
        for count in (1, 2, 10, 100, 300):
            rows = [self.row(rng.randrange(250, 295), rng.randrange(8), *sorted([rng.random(), rng.random()]))
                    for _ in range(count)]
            ratios = {(i, j): a["x_interval"][0]/b["x_interval"][1]
                      for i, a in enumerate(rows) for j, b in enumerate(rows)
                      if a["T_K"]+a["uncertainty_K"] < b["T_K"]-b["uncertainty_K"]
                      and a["x_interval"][0] >= b["x_interval"][1]}
            conflict = self.evaluate(rows)["ideality_conflict"]
            if ratios:
                best = max(ratios.values())
                self.assertEqual(ratios[conflict["colder_index"], conflict["warmer_index"]], best)
                self.assertAlmostEqual(conflict["ln_gamma_warm_over_cold_lower"], log(best), places=12)
            else:
                self.assertIsNone(conflict)

    def test_missing_or_invalid_bounds(self):
        a = self.row(250, 3, .2, .4)
        b = dict(a)
        del b["x_interval"]
        self.assertNotIn("ideality_conflict", self.evaluate([b]))
        for row in [b, dict(a, pressure_Pa=1), dict(a, pure_crystal="B"),
                    *(dict(a, x_interval=x) for x in [[0, 0], [-1, .2], [True, 1], [1.2, .7],
                                                       [.9, .6], [.5], None, [.3, float("nan")]])]:
            with self.assertRaises(DomainError):
                self.evaluate([a, row])


if __name__ == "__main__":
    unittest.main()
