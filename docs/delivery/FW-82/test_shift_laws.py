"""Analytic temperature-law controls and a separate polygon calculation."""
from decimal import Context, Decimal, localcontext
from fractions import Fraction as F
from itertools import combinations
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
laws = runpy.run_path(str(HERE / "shift_laws.py"))
rebase, wlf_log = laws["rebase"], laws["wlf_log"]
multi = runpy.run_path(str(HERE / "test_superpose.py"))
WLF = [285, 300, 320], ["10000", "1", "0.001"]
ARR = [270, 300, 360], ["100", "1", "0.001"]


def fit(example, tol=0, gap=5):
    ts, factors = example
    return laws["diagnose"](list(map(F, ts)), list(map(F, factors)), F(300), F(tol), F(gap))


class Laws(unittest.TestCase):
    def test_recover_a_unique_exact_law_at_the_pole_margin(self):
        answer = fit(WLF, gap=45)
        law = answer["wlf"]
        self.assertEqual(law["c2_inner_K"], ["60", "60"])
        self.assertEqual(law["c2_outer_K"], ["60", "60"])
        example = law["example"]
        self.assertEqual(example["pole_K"], "240")
        self.assertEqual(example["c1_inner_at_this_c2"], ["12", "12"])
        self.assertEqual(example["log10_factors"], ["4", "0", "-3"])
        self.assertEqual(answer["arrhenius"]["minimum_log10_error"], ["4/5"]*2)
        self.assertEqual(answer["arrhenius"]["curvature"], "detected")
        limited = fit(WLF, gap="45.000000000001")["wlf"]
        self.assertEqual(limited["code"], laws["POLE"])
        self.assertNotIn("example", limited)

    def test_arrhenius_is_also_wlf_with_pole_at_zero(self):
        answer = fit(ARR)
        self.assertEqual(answer["arrhenius"]["example_k_K"], "5400")
        self.assertEqual(answer["arrhenius"]["minimum_log10_error"], ["0", "0"])
        self.assertEqual(answer["wlf"]["example"]["pole_K"], "0")
        self.assertEqual(answer["wlf"]["example"]["c1"], "18")
        self.assertEqual(answer["constant"], "incompatible")
        for ref in ARR[0]:
            absolute = [F(5400, t) - F(5400, ref) for t in ARR[0]]
            shifts = [F(10)**int(log) for log in absolute]
            law = laws["diagnose"](list(map(F, ARR[0])), shifts, F(ref), F(0), F(5))
            self.assertEqual(law["arrhenius"]["example_k_K"], "5400")
            self.assertEqual(law["wlf"]["example"]["log10_factors"], list(map(str, absolute)))

    def test_reference_change_vft_and_independent_anchoring(self):
        ref = F(300)
        card = F("17.44"), F("51.6"), ref
        window, gap = (F(250), F(360)), F("1.6")
        new = rebase(card, F(330), window, gap)
        self.assertEqual(new[2]-new[1], F("248.4"))
        self.assertEqual(new[0]*new[1], card[0]*card[1])
        self.assertEqual(rebase(new, ref, window, gap), card)
        self.assertEqual(rebase(new, F(314), window, gap), rebase(card, F(314), window, gap))
        self.assertEqual(wlf_log(new, F(330), window, gap), 0)
        for t in map(F, (250, 260, 278, 300, 330, 360)):
            wanted = wlf_log(card, t, window, gap)-wlf_log(card, F(330), window, gap)
            self.assertEqual(wlf_log(new, t, window, gap), wanted)
            # VFT form, including temperatures below the incorrectly moved pole 278.4 K.
            self.assertEqual(wanted, card[0]*card[1]*(1/(t-F("248.4"))-1/(F(330)-F("248.4"))))
        faulty = card[0], new[1], new[2]
        self.assertGreater(abs(wlf_log(faulty, ref, window, gap)-wlf_log(new, ref, window, gap)), 3)
        for t in (F("248.4"), F("248.39"), F("249.99")):
            for law in (new, card):
                with self.assertRaisesRegex(ValueError, laws["POLE"]):
                    wlf_log(law, t, (t, window[1]), gap)
        for t in (F("249.9"), F("360.1")):
            with self.assertRaisesRegex(ValueError, laws["OUTSIDE"]):
                wlf_log(card, t, window, gap)

    def test_gf01_at_both_references(self):
        fixture = tomllib.loads(multi["oracle"]["ORACLE"].read_text())
        a = fixture["inputs"]
        exact = fixture["closed_form_reference"]
        card = tuple(F(a[key]) for key in ("wlf_c1", "wlf_c2_k", "wlf_t_ref_k"))
        query = F(a["wlf_t_eval_k"])
        window, gap = (card[2], query), F(5)
        shifted = rebase(card, F(a["wlf_t_reref_k"]), window, gap)
        for actual, field in [(shifted[0], "wlf_reref_c1"), (shifted[1], "wlf_reref_c2_k"),
                              (shifted[2]-shifted[1], "wlf_pole_k"),
                              (wlf_log(card, query, window, gap), "wlf_log10_at")]:
            self.assertLess(abs(actual-F(exact[field])), F(1, 10**13))

    def test_two_independent_rates_reject_a_single_arrhenius_slope(self):
        # Equal contributions at Tr to the inverse time of a relaxation.
        # Use base-ten slopes 5400 and 10800 K on 270, 300 and 360 K.
        factors = [2/(1/F(v) + 1/F(v)**2) for v in ARR[1]]
        a = fit((ARR[0], factors), tol="0.01")["arrhenius"]
        self.assertEqual(a["status"], "incompatible")
        self.assertEqual(a["curvature"], "detected")
        self.assertCountEqual(a["limiting_pair_K"], ["270", "360"])
        self.assertGreater(F(a["minimum_log10_error"][0]), F("0.01"))

    def test_stationary_and_wrong_direction_are_not_curvature(self):
        for factors, constant in [([1, 1, 1], "compatible"), (["0.01", 1, 1000], "incompatible")]:
            a = fit((ARR[0], factors))
            self.assertEqual(a["constant"], constant)
            self.assertEqual(a["arrhenius"]["curvature"], "within_tolerance")
            self.assertEqual(a["arrhenius"]["status"], "incompatible")
            self.assertEqual(a["wlf"]["status"], "incompatible")

    def test_precision_can_be_insufficient_for_an_exact_fit(self):
        for value in ("0.5", "1.001", "9.999999999999", "1234567890123.000000000001"):
            a, b = laws["log_bounds"](F(value))
            with localcontext(Context(prec=92)):
                ref = F(Decimal(value).log10())
            self.assertLess(a, ref)
            self.assertLess(ref, b)
        # Both ratios are powers of two. An exact law exists but zero
        # tolerance cannot be certified by independent rounded logarithms.
        result = fit((ARR[0], [4, 1, "0.125"]))
        self.assertEqual(result["arrhenius"]["status"], "unresolved")
        self.assertEqual(result["wlf"]["status"], "unresolved")
        self.assertNotIn("example", result["wlf"])

    def test_arrhenius_limit_is_inclusive(self):
        at = fit(WLF, tol="0.8")["arrhenius"]
        below = fit(WLF, tol="0.799999999999")["arrhenius"]
        self.assertEqual(at["status"], "compatible")
        self.assertEqual(at["k_outer_K"][0], at["k_outer_K"][1])
        self.assertEqual(below["status"], "incompatible")

    def test_invalid_coordinates_are_rejected(self):
        for ts, factors in [([280, 300], [1, 1]), ([280, 300, 320], [1, 2, 1]),
                            ([280, 300, 300], [1, 1, 1]), ([280, 300, 320], [1, 1, 0]),
                            ([280, 310, 320], [1, 1, 1]), ([280, 300, 320], [1, 1])]:
            with self.assertRaisesRegex(ValueError, laws["TTS"]):
                fit((ts, factors))


def vertices(points, tolerance, gap):
    """Intersect all pairs of lines in (C1,C2), including a distant plotting frame."""
    frame = F(10**7)
    lines = [(-1, 0, 0), (1, 0, frame*100), (0, 1, frame), (0, -1, min(t for t, _ in points)-300-gap)]
    for t, y in points:
        d = t-300
        lines.append((-d, -y-tolerance, (y+tolerance)*d))
        lines.append((d, y-tolerance, -(y-tolerance)*d))
    for (a, b, c), (d, e, f) in combinations(lines, 2):
        det = a*e-b*d
        if det:
            x, z = F(c*e-b*f, det), F(a*f-c*d, det)
            if x > 0 and all(p*x+q*z <= h for p, q, h in lines):
                yield x, z


def minimum_error(points):
    terms = [(1/t-F(1, 300), y) for t, y in points]
    candidates = {F(0)}
    for (u, a), (v, b) in combinations(terms, 2):
        for sign in (-1, 1):
            if u != sign*v:
                candidates.add((a-sign*b)/(u-sign*v))
    return min(max(abs(k*x-y) for x, y in terms) for k in candidates)


class Independent(unittest.TestCase):
    def test_temperature_box_vertices_and_chebyshev_residual(self):
        rng = Random(453)
        count = 0
        for _ in range(144):
            ds = sorted(rng.sample([-35, -21, -11, -7, 9, 15, 29, 57], rng.randint(2, 5)) + [0])
            points = [(F(300+d), F((-1 if d > 0 else 1)*rng.randint(0, 5) if d else 0)) for d in ds]
            tol, gap = F(rng.randint(0, 16), 4), F(rng.randint(1, 40))
            a = fit(([t for t, y in points], [F(10)**int(y) for t, y in points]), tol, gap)
            self.assertEqual(a["arrhenius"]["minimum_log10_error"], [str(minimum_error(points))]*2)
            boundary = [z for x, z in vertices(points, tol, gap)]
            w = a["wlf"]
            self.assertEqual(w["status"] == "compatible", bool(boundary))
            if boundary:
                count += 1
                self.assertEqual(w["c2_outer_K"], w["c2_inner_K"])
                low, high = w["c2_inner_K"]
                self.assertEqual(min(boundary), F(low))
                self.assertEqual(max(boundary), F(high) if high is not None else F(10**7))
                c1, c2 = (F(w["example"][k]) for k in ["c1", "c2_K"])
                for t, y in points:
                    self.assertLessEqual(abs(-c1*(t-300)/(c2+t-300)-y), tol)
        self.assertGreater(count, 20)
        self.assertLess(count, 125)


class Pipeline(unittest.TestCase):
    def test_spectra_through_to_wlf_including_refusal_without_losing_the_fit(self):
        sweeps = [multi["sweep"](t, [(w[0], 2800000, 3600000), (w[1], 5500000, 4500000),
                                      (w[2], 8200000, 3600000)])
                  for t, w in zip(WLF[0], [("0.00005", "0.0001", "0.0002"), ("0.5", "1", "2"),
                                            ("500", "1000", "2000")], strict=True)]
        kwargs = dict(reference="300", vertical="none", factors=WLF[1], tau=["1"])
        for gap, expected in [("45", "compatible"), ("46", "incompatible")]:
            result = multi["check"](sweeps, laws=["0", gap], **kwargs)
            alt, = result["alternatives"]
            self.assertEqual(alt["laws"]["wlf"]["status"], expected)
            self.assertEqual(alt["target"]["satisfying_spectra"], "all")
            self.assertEqual(result["storage_Pa"], ["5500000"]*2)
            self.assertFalse(result["admitted"])
            self.assertEqual(result["grants"], [])

    def test_tolerance_does_not_filter_any_solution_or_modify_a_target(self):
        plain = multi["check"](multi["WIDE"], **multi["TIED"])
        annotated = multi["check"](multi["WIDE"], **multi["TIED"], laws=["0.01", "5"])
        self.assertEqual(F(annotated.pop("law_check")["max_error_log10"]), F("0.01"))
        classifications = {alt.pop("laws")["wlf"]["status"] for alt in annotated["alternatives"]}
        self.assertEqual(classifications, {"compatible", "incompatible"})
        self.assertEqual(annotated, plain)

    def test_unbounded_range_and_law_ambiguity(self):
        for tol, expected in [("0.001", "incompatible"), ("0.02", "compatible")]:
            a = multi["check"](laws=[tol, "5"])["alternatives"][0]["laws"]
            law = a["wlf"]
            self.assertEqual(law["status"], "compatible")
            self.assertIsNone(law["c2_inner_K"][1])
            self.assertEqual(a["arrhenius"]["status"], expected)
            if tol == "0.001":
                self.assertTrue(4487 < F(law["c2_inner_K"][0]) < 4488)
            self.assertLessEqual(F(law["example"]["error_upper_log10"]), F(tol))

    def test_real_command_arguments_and_refusals(self):
        def invoke(*opts, status=0):
            cmd = [sys.executable, "-IB", "-Werror", HERE/"superpose.py", *multi["FILES"],
                   "--reference", "298.15", "--glass-events", "1", "--first-order", "none",
                   "--vertical", "t", "--factors", "0.5", "1", "2", "--tau", "0.1", "1", "10",
                   "--omega", "1", "--target", "5500000", "4500000", "--laws", *opts]
            p = subprocess.run(cmd, capture_output=True, timeout=60)
            self.assertEqual(p.returncode, status, p.stderr)
            self.assertEqual(p.stderr, b"")
            return p.stdout
        self.assertIn(b"no finite upper bound", invoke("0.001", "5"))
        self.assertEqual(json.loads(invoke("0.001", "5", "--json")), multi["check"](laws=["0.001", "5"]))
        for args in [("0",), ("0", "0"), ("-1", "5"), ("1", "5", "--laws", "1", "5")]:
            refused = json.loads(invoke(*args, "--json", status=2))
            self.assertEqual(refused["claim_class"], "Refused")
            self.assertNotIn("alternatives", refused)


if __name__ == "__main__":
    unittest.main()
