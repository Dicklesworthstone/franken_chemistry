"""Synthetic limits and end-to-end checks for the pure melting models. No source downloads."""
from itertools import product
import json
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
import thermal_crystal as crystal
import thermal_estimates as model


def acid(n):
    return "C"*n + "(=O)O"


def alcohol(n):
    return "C"*n + "O"


def finite(n, offset=5):
    return 414.3 - 1800/(n+offset)


def card(key):
    _, n, mass = model.structure(key)
    return vars(model.Solid(mass, finite(n), 3000*n+100))


def run(operation, **inputs):
    return thermal.estimate(dict(operation=operation, inputs=inputs))


class Crystal(unittest.TestCase):
    def test_closed_form_recovery(self):
        for make in (acid, alcohol):
            for n in range(6, 25, 2):
                i = n-2 if n > 6 else 8
                single = thermal.melting(make(n), {make(i): finite(i)})
                self.assertAlmostEqual(single["tm_K"], finite(n))
                self.assertEqual(single["reference_carbons"], [i])
                self.assertFalse(single["admitted"])
                self.assertEqual(single["grants"], [])
                self.assertEqual(single["colour"], "Estimated")
                for j in range(6, 25, 2):
                    if j in (n, i) or abs(i-j) > 4:
                        continue
                    refs = {make(k): finite(k, 7) for k in (i, j)}
                    raw = crystal.melting(make(n), refs)
                    self.assertAlmostEqual(raw["tm_K"], finite(n, 7))
                    if min(i, j) < n < max(i, j):
                        self.assertEqual(thermal.melting(make(n), refs), raw)

    def test_damping_and_direction(self):
        for n, i, j, weight in [(8, 14, 16, 1/7), (20, 18, 16, 1/3), (10, 12, 16, 1/2)]:
            refs = {acid(i): finite(i, 8), acid(j): finite(j, 8)}
            out = thermal.melting(acid(n), refs)
            self.assertEqual(out, thermal.melting(acid(n), dict(reversed(refs.items()))))
            self.assertEqual(out["local_weight"], weight)
            self.assertAlmostEqual(out["tm_K"], weight*out["local_K"] + (1-weight)*out["fixed_K"])
            self.assertEqual(out["tm_K"] < refs[acid(i)], n < i)

    def test_reference_stress_matches_all_corners(self):
        for n, counts in [(6, [10, 12]), (12, [10, 14]), (24, [16, 18]), (20, [18])]:
            key = alcohol(n)
            controls = {alcohol(i): finite(i, 7) for i in counts}
            bounds = thermal.melting(key, controls)["reference_stress_K"]
            corners = []
            for d in product((-.5, .5), repeat=len(counts)):
                changed = {k: v + delta for (k, v), delta in zip(controls.items(), d)}
                corners.append(thermal.melting(key, changed)["tm_K"])
            self.assertAlmostEqual(bounds[0], min(corners))
            self.assertAlmostEqual(bounds[1], max(corners))

    def test_refuses_unknown_forms_parity_invalid_or_remote_references(self):
        for bad in (None, 8, "OCCCCCCCC", "CC(C)CCCCCCO", "CCCCCCCO", acid(4), acid(26), alcohol(6)+" "):
            with self.assertRaises(model.DomainError):
                thermal.melting(bad, {alcohol(8): 280})
        for refs in (None, [], {}, {acid(10): 300}, {alcohol(8): 288}, {acid(8): False},
                     {acid(8): float("nan")}, {acid(8): float("inf")}, {acid(8): 410},
                     {acid(8): 300, acid(12): 301}, {acid(8): 299, acid(12): 288},
                     {acid(8): 290, acid(12): 305, acid(14): 319},
                     {acid(8): 290, acid(14): 340}, {acid(18): 330}, {acid(16): 330, acid(20): 350},
                     {acid(12): 280, acid(14): 390}, {acid(16): 160}):
            with self.assertRaises(model.DomainError) as exc:
                thermal.melting(acid(10), refs)
            self.assertTrue(exc.exception.detail["fix"])
            self.assertFalse(exc.exception.detail["admitted"])
        for key in (acid(6), alcohol(24)):
            with self.assertRaises(model.DomainError):
                model.fragments(key)

    def test_fragment_path_substitutes_only_temperatures(self):
        pair = [alcohol(8), acid(10)]
        anchors = [dict(smiles=s, card=card(s)) for s in [alcohol(12), acid(12)]]
        refs = [{f(i): finite(i, 7) for i in (12, 14)} for f in (alcohol, acid)]
        args = dict(pair=pair, anchors=anchors, target_x=[0, .3, 1])
        out = run("fragment_pair", references_K=refs, **args)
        temps = [x["tm_K"] for x in out["temperature_estimates"]]
        self.assertIsNone(out["supplied_melting_K"])
        self.assertEqual(out["liquidus_K"][::2], temps[::-1])
        self.assertEqual(out["fragments"], run("fragment_pair", **args)["fragments"])
        measured = run("fragment_pair", melting_K=temps, **args)
        for name in ("liquidus_K", "eutectic_K", "eutectic_x_first"):
            self.assertEqual(out[name], measured[name])
        reverse = run("fragment_pair", pair=pair[::-1], anchors=anchors[::-1],
                      references_K=refs[::-1], target_x=[1, .7, 0])
        self.assertAlmostEqual(reverse["eutectic_x_first"], 1-out["eutectic_x_first"])
        for v, w in zip(reverse["liquidus_K"], out["liquidus_K"]):
            self.assertAlmostEqual(v, w)
        for changes in (dict(melting_K=temps, references_K=refs), dict(references_K=refs[::-1]),
                        dict(references_K=refs[:1]), dict(references_K=[{pair[0]: 255}, refs[1]])):
            with self.assertRaises(model.DomainError):
                run("fragment_pair", **args, **changes)
        with self.assertRaises(model.DomainError):
            run("fragment_pair", pair=[acid(8), acid(10)], target_x=[0], references_K=[{acid(10): 300}, refs[1]])

    def test_library_uses_target_free_nearest_pair_and_retains_both_baselines(self):
        for n in (8, 14, 20):
            key = acid(n)
            library = {acid(i): card(acid(i)) for i in (10, 12, 16, 18)}
            args = dict(library=library, smiles=key)
            base = run("chain", **args)
            out = run("chain", include_crystal=True, **args)
            self.assertEqual({k: out[k] for k in base}, base)
            self.assertEqual(out["card"]["fusion_J_mol"], out["crystal"]["fusion_J_mol"])
            self.assertAlmostEqual(out["crystal"]["tm_K"], finite(n))
            partner = alcohol(12)
            mixture = dict(args, partner_smiles=partner, partner=card(partner), basis="mass",
                           target_fractions=[0, .25, 1])
            answer = run("mixture", include_crystal=True, **mixture)
            self.assertEqual(answer["pure"], out)
            for tag, curve in run("mixture", **mixture)["curves"].items():
                self.assertEqual(answer["curves"][tag], curve)
            pair = [model.Solid(**out["crystal"]), model.Solid(**card(partner))]
            c = answer["curves"]["crystal"]
            self.assertEqual(c["liquidus_K"], [model.binary(pair, x) for x in answer["target_x"]])
            self.assertAlmostEqual(c["eutectic_K"], model.binary(pair, c["eutectic_target_x"]))
            with self.assertRaises(model.DomainError):
                run("chain", include_crystal=True, library=library | {key: card(key)}, smiles=key)
            with self.assertRaises(model.DomainError):
                run("chain", include_crystal=1, **args)

    def test_cli_json_and_duplicate_rejection(self):
        request = json.dumps(dict(operation="melting", inputs=dict(smiles=acid(14), references_K={acid(12): 318})))
        for raw, code in ((request, 0), (request.replace("318", "true"), 2),
                          (request.replace("318", '318, "' + acid(12) + '": 315'), 2)):
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  text=True, input=raw, capture_output=True, timeout=10)
            self.assertEqual(proc.returncode, code, proc.stderr)
            report = json.loads(proc.stdout)
            self.assertEqual(report["colour"], "Estimated")
            if code:
                self.assertTrue(report["refusal"].startswith("FCHEM-"))
                self.assertTrue(report["fix"])
            else:
                self.assertAlmostEqual(report["tm_K"], 414.3 - (414.3-318)*17/19)


if __name__ == "__main__":
    unittest.main()
