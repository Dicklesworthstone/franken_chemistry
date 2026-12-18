"""Run directly. Pass --work DIRECTORY for the six papers and the two locked challenges."""
import json
import sys
import unittest
from dataclasses import replace
from itertools import combinations
from math import exp, fsum, log, nextafter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import audit
import diagnose
import excess
import phase
import predict
import pure
import records
import study
from phase import Phase, R, Solid

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from thermal_estimates import DomainError

WORK = None
BASE = Solid(140., 370., 28000.)


class Equilibria(unittest.TestCase):
    def test_analytic_limits(self):
        a, b = Phase(BASE), Phase(replace(BASE, delta_cp_J_mol_K=BASE.fusion_J_mol/BASE.tm_K))
        for n in (2, 3, 4):
            t, xs = phase.eutectic([a]*n)
            self.assertAlmostEqual(t, 1/(1/370+R*log(n)/28000))
            self.assertAlmostEqual(fsum(xs), 1)
            t, xs = phase.eutectic([b]*n)
            self.assertAlmostEqual(t, 370*n**(-R*370/28000))
            self.assertEqual(phase.liquidus([b]*n, xs)[1], tuple(range(n)))
        self.assertEqual(phase.liquidus([a, b], [0., 1.]), (370., (1,)))

    def test_kirchhoff_and_crystal_step(self):
        p = Phase(replace(BASE, delta_cp_J_mol_K=36), ((350, 2000),))
        self.assertAlmostEqual(p.log_sat(350.), p.log_sat(nextafter(350., 0.)), places=12)
        for t in (333., 360.):
            d = (p.log_sat(t+.001)-p.log_sat(t-.001))/.002
            self.assertAlmostEqual(d*R*t*t, 28000+36*(t-370)+(2000 if t < 350 else 0), places=4)

    def test_transfer_recovery(self):
        p = Phase(BASE, ((340, 1000),))
        points = [(exp(70/R*log(t/370)-phase.solid_shift(p.steps, t)), t) for t in (310, 335, 365)]
        recovered = phase.calibrate(p, [(370, points)])
        self.assertAlmostEqual(recovered.pure.delta_cp_J_mol_K, 70)
        self.assertEqual(p.pure, BASE)
        with self.assertRaises(DomainError):
            phase.calibrate(p, [])

    def test_invalid(self):
        for x in ([.1, .1], [-1., 2.], [float("nan"), 1.], [1.]):
            with self.assertRaises(DomainError):
                phase.liquidus([Phase(BASE)]*2, x)
        for steps in (((390, 1000),), ((320, -1),), ((310, 2000), (330, 2000))):
            with self.assertRaises(DomainError):
                Phase(BASE, steps)

    def test_mixture(self):
        row = {"tm_K": 370., "g_mol": 140, "fusion_J_mol": 28000}
        args = {"components": [dict(row, id="a"), dict(row, id="b")], "x": [.75, .25]}
        result = predict.calculate(args)
        self.assertEqual(result["models"]["path"]["last_solid_indices"], (0,))
        self.assertFalse(result["admitted"] or result["grants"] or result["calibrated"])
        args["components"][1]["id"] = "a"
        with self.assertRaises(DomainError):
            predict.calculate(args)

    def test_partial_molar_and_curvature(self):
        x = [.24, .35, .41]
        terms = {(0, 1): (.1, -.2), (0, 2): (-.5, .4), (1, 2): (.2, .1)}
        g, lg, h = excess.potential(x, terms)
        self.assertAlmostEqual(g, fsum(v*m for v, m in zip(x, lg, strict=True)))
        def full(m):
            return sum(m)*excess.potential([v/sum(m) for v in m], terms)[0]
        for i in range(3):
            plus, minus = x.copy(), x.copy()
            plus[i] += 1e-5
            minus[i] -= 1e-5
            self.assertAlmostEqual(lg[i], (full(plus)-full(minus))/2e-5)
        v = [1., -1., 0.]
        f = [full([z+e*d for z, d in zip(x, v, strict=True)]) for e in (-.0001, 0., .0001)]
        self.assertAlmostEqual((f[0]+f[2]-2*f[1])/1e-8, h[0][0]+h[1][1]-2*h[0][1], places=6)

    def test_invariance_and_stability(self):
        p = [Phase(BASE), Phase(replace(BASE, tm_K=398))]
        a = excess.solve(p, {(0, 1): (.2, -.4)})
        b = excess.solve(p[::-1], {(0, 1): (.2, .4)})
        self.assertAlmostEqual(a["C"], b["C"])
        self.assertAlmostEqual(a["x"][0], b["x"][1])
        with self.assertRaises(DomainError):
            excess.solve(p, {(0, 1): (3., 0.)})
        with self.assertRaises(DomainError):
            excess.solve(p, {})

    def test_zero_interactions(self):
        p = [Phase(replace(BASE, tm_K=t)) for t in (330, 370, 390, 410)]
        e = excess.solve(p, {ij: (0., 0.) for ij in combinations(range(4), 2)})
        self.assertAlmostEqual(e["C"]+273.15, phase.eutectic(p)[0])


class Evidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if WORK is None:
            raise unittest.SkipTest("supply --work for quarantined evidence")
        cls.q = WORK/"quarantine"
        cls.papers = {k: records.read(cls.q, k) for k in records.PINS}
        cls.steps = records.transitions(cls.q)
        cls.result = study.run(cls.q)
        cls.target = records.TARGET

    def test_locked_baseline_and_deltas(self):
        table = self.result["summary"]
        self.assertAlmostEqual(table["same_66"]["ideal"]["mae_K"], 4.074, places=3)
        for key, n, hits, eut in (("same_66", 66, 61, 4), (self.target, 96, 84, 5), ("all", 513, 439, 19)):
            row = table[key]["transfer"]
            self.assertEqual((row["n"], row["hits"], row["eut_hits"]), (n, hits, eut))
        self.assertFalse(table[self.target]["transfer"]["screen"])
        self.assertFalse(self.result["admitted"] or self.result["grants"])

    def test_no_held_curve_in_fit(self):
        for name, paper in self.papers.items():
            models, audit_data = study.for_paper(self.papers, name, self.steps)
            for item in audit_data.values():
                for pair, (source, _) in item["train"].items():
                    self.assertNotEqual(source, name)
                    self.assertNotIn(pair, paper.diagrams)
            hidden = replace(paper, diagrams=dict.fromkeys(paper.diagrams))
            self.assertEqual(study.for_paper({**self.papers, name: hidden}, name, self.steps), (models, audit_data))

    def test_orientations_and_probe(self):
        diag = diagnose.summarize(self.q)
        self.assertEqual({k for k, r in diag["comparisons"].items() if not r["archive_in_gap"]}, {"LP", "AP"})
        self.assertTrue(all(r["abstract_in_gap"] for r in diag["comparisons"].values()))
        probe = diag["probe"]
        self.assertEqual(probe["pair"], "DG")
        r = predict.withheld(self.q, self.target, "DG", probe["x_first"])
        self.assertIn("refusal", r)
        self.assertEqual(r["models"]["path"]["last_solid_indices"], (0,))
        self.assertEqual(r["models"]["transfer"]["last_solid_indices"], (1,))

    def test_external_replay(self):
        r = audit.audit(self.q, WORK/"lock")
        self.assertEqual(sum(row["transfer"]["temperature_hit"] for row in r["first"].values()), 2)
        self.assertFalse(r["second"]["ALNT"]["path"]["temperature_hit"])
        self.assertEqual(r["unavailable"], ["ALN", "ALT"])
        post = r["post_reveal"]
        self.assertIn("refusal", post["common_sebacic"])
        self.assertTrue(post["multicomponent"]["ALNT"]["composition_hit"])
        self.assertFalse(post["multicomponent"]["ALNT"]["temperature_hit"])
        self.assertLess(max(s["max_residual"] for s in post["calculated"].values()), 1e-10)

    def test_formula_disagreement(self):
        doc = json.loads((self.q/(self.target+".json")).read_bytes())
        doc["Compound"][2]["sFormulaMolec"] = "C8H14O4"
        with self.assertRaises(DomainError):
            records.identify(doc)

    def test_independent_pure_calculation(self):
        for k, row in pure.forecast(self.q)["systems"].items():
            t = row["path"]["C"]+273.15
            pure_cards = {**self.papers[records.LINEAR].pure, **self.papers["je400686f"].pure}
            for i, x in zip(k, row["path"]["x"], strict=True):
                p = pure_cards[i]
                ideal = (t/p.tm_K)**(p.fusion_J_mol/(R*p.tm_K))
                shift = fsum(h*(1/t-1/u)/R for u, h in self.steps.get(i, ()) if u > t)
                self.assertAlmostEqual(x, ideal*exp(-shift), places=11)


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "--work":
        WORK = Path(sys.argv[2])
        sys.argv = sys.argv[:1]+sys.argv[3:]
    unittest.main()
