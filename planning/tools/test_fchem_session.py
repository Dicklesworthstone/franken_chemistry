"""FW-51.09. Exercise session guards without building a binary or replacing any evidence."""
from fractions import Fraction
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import subprocess
import sys
import tempfile
import time
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SESSION = runpy.run_path(str(HERE / "fchem_session.py"))
GUIDE = (ROOT / "annex/README.md").read_text(encoding="utf-8")
# The verbs of the examples that follow the first session in the guide.
EXAMPLES = [
    "replay", "meso foam", *["structure inspect"] * 4, *["formulate recipe"] * 2, "formulate weighed", *["formulate limits"] * 2,
    *["polymer inspect"] * 2, *["polymer mwd"] * 2, *["polymer solution"] * 3, *["polymer uptake"] * 2,
    "screen melting", "screen virial", "screen virial", "screen fusion",
    *["screen liquidus"] * 6, "screen fusion", "screen liquidus",
    *["catalog query"] * 2, *["decide touch contact"] * 2,
    "decide touch recharge", "meso touch", "meso touch", "decide touch joint", "meso dsc",
    "durability retention", "durability retention", "meso foam",
    "meso coupled-recharge", "meso foam-coupled-recharge",
    "compare index", "durability screen", "compare sol", "network formed", "network gel-range", "tack trace", "tack panel", "durability crossing",
    "meso melt-window", "meso melt-window", "meso melt-recipes",
    "meso phase-stability", "migrate recipe", "migrate recipe-history", "migrate film", "score",
]


class FirstSession(unittest.TestCase):
    def test_build_commands_and_validation_share_one_deadline(self):
        remaining = SESSION["time_left"]
        self.assertLess(SESSION["SESSION_SECONDS"], 3600)
        self.assertEqual(remaining(time.monotonic() + 600, 65), 65)
        end = time.monotonic() + 30
        build = remaining(end, 3400)
        self.assertLessEqual(build, 30)
        self.assertGreater(build, 0)
        self.assertLessEqual(remaining(end, 65), build)
        expired = time.monotonic() - 1
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            SESSION["build_binary"]([], ROOT, deadline=expired)
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            SESSION["run_session"]([], [], ROOT, selected_binary=ROOT, deadline=expired)

    def test_root_examples_use_the_selected_target_and_the_annex_arguments(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        section = readme.split("## Try it\n", 1)[1].split("\n## ", 1)[0]
        blocks = re.findall(r"^```bash\n(.*?)^```$", section, re.MULTILINE | re.DOTALL)
        lines = [s.strip() for block in blocks for s in block.replace("\\\n", "").splitlines() if s.strip()]
        build, calls = SESSION["commands"](GUIDE)
        self.assertEqual(shlex.split(lines[0]), build)
        self.assertEqual(lines[1], 'fchem_bin="${CARGO_TARGET_DIR:-annex/target}/release/fchem"')
        cases = "--args annex/fchem-cli/examples/cases/"
        commands = ("formula balance ", "formulate recipe ", "compare index ", "durability screen ",
                    cases + "pad-overnight.args", cases + "coating-sink.args")
        self.assertEqual(len(lines[2:]), len(commands))
        for line, command in zip(lines[2:], commands):
            with self.subTest(command=command):
                # An alias is ignored in noninteractive Bash. An unquoted expansion splits custom target paths.
                self.assertTrue(line.startswith(f'"$fchem_bin" {command}'))
                self.assertIn(["fchem", *SESSION["expand"](shlex.split(line)[1:])], calls)

    def test_readme_and_read_only_entry_point(self):
        build, calls = SESSION["commands"](GUIDE)
        self.assertIn("annex/Cargo.toml", build)
        self.assertEqual(calls[0], ["fchem", "--help"])
        self.assertIn(["fchem", "formula", "balance", "C3H8", "O2", "--to", "CO2", "H2O"], calls)
        comparison = next(c for c in calls if c[1:3] == ["compare", "index"])
        self.assertEqual(len(comparison), 5)
        for recipe in comparison[3:]:
            self.assertTrue((ROOT / recipe).is_file())
        seal = ROOT / "data/chemdb/SEAL"
        before = SESSION["seal"](seal)
        result = subprocess.run(["bash", str(ROOT / ".fchem_session.sh"), "--check"], cwd=HERE,
                                check=True, capture_output=True, text=True, timeout=20)
        self.assertIn(before, result.stdout)
        self.assertIn(f"{len(calls)} commands inspected. No build or execution.", result.stdout)
        self.assertNotIn("SESSION-OK", result.stdout)
        self.assertEqual(SESSION["seal"](seal), before)

    def test_transcript_entry_point_checks_the_actual_six_steps(self):
        raw = (ROOT / SESSION["TRANSCRIPT"]).read_bytes()
        steps = SESSION["transcript"](raw.decode())
        self.assertEqual(len(steps), 6)
        result = subprocess.run(["bash", str(ROOT / ".fchem_session.sh"), "--check", "--transcript"], cwd=HERE,
                                check=True, capture_output=True, text=True, timeout=20)
        self.assertIn(hashlib.sha256(raw).hexdigest(), result.stdout)
        self.assertIn("6 commands inspected. No build or execution.", result.stdout)
        selected = [shlex.split(s) for s in result.stdout.splitlines() if s.startswith("fchem ")]
        self.assertEqual(selected, [["fchem", *s["args"]] for s in steps])
        original = SESSION["commands"](GUIDE)[1]
        self.assertEqual(original[:6], selected)
        # Every other example of the guide, in its order. A new one has to be named here.
        verbs = SESSION["verb_table"](SESSION["VERBS"].read_text(encoding="utf-8"))[0]
        self.assertEqual([" ".join(SESSION["match"](c[1:], verbs)) for c in original[6:]], EXAMPLES)
        self.assertIn(["screen", "melting", "acid:14"], [c[1:4] for c in original])  # `verify_example` knows its numbers
        self.assertIn("6/6 transcript commands", result.stdout)
        for changed in (original[:3] + original[4:], original[1:], original[::-1], original[:5]):
            with self.assertRaisesRegex(ValueError, "differ from the transcript"):
                SESSION["first_session"](changed, steps)
        self.assertEqual(selected[3][-2:], ["--article-reading", "163"])
        self.assertNotIn("SESSION-OK", result.stdout)

    def test_transcript_refuses_missing_assertions_and_ambiguous_commands(self):
        text = (ROOT / SESSION["TRANSCRIPT"]).read_text(encoding="utf-8")
        lines = text.splitlines()
        for changed in (
            "\n".join(lines[1:]), "\n".join(reversed(lines)), text + "\n",
            text.replace('"balance"', '"rebalance"'), text.replace('"exit":0', '"exit":false'),
            text.replace('"exit":0', '"exit":0,"exit":1'), text.replace('"expect"', '"expected"'),
            text.replace('"--illustrative"', '"--illustrative","--out-receipt","other"'),
            text.replace('"--illustrative"', '42'), text.replace('"rounds":', '"rounds":null,"expect":'),
            text.replace('"4.397"', '4.397'), text.replace('"4.397"', '"NaN"'),
            text.replace('"claim_class":"Estimated"', '"claimed":"Estimated"'),
            text.replace('"fchem VERB",', ''), text.replace('"prints":[', '"prints":false,"more":['),
        ):
            with self.subTest(text=changed[:80]), self.assertRaises(ValueError):
                SESSION["transcript"](changed)

    def test_transcript_reads_the_balance_and_exact_foam_fields(self):
        steps = SESSION["transcript"]((ROOT / SESSION["TRANSCRIPT"]).read_text(encoding="utf-8"))
        verify = SESSION["verify_step"]
        verify(steps[0], "fchem VERB\nformula balance", None)
        with self.assertRaisesRegex(ValueError, "formula balance"):
            verify(steps[0], "fchem VERB", None)
        balance = dict(claim_class="NoClaim", payload={
            "reactants": [{"coefficient": "1"}, {"coefficient": "5"}],
            "products": [{"coefficient": "3"}, {"coefficient": "4"}]})
        verify(steps[1], "", balance)
        for defect in ([], [{"coefficient": "1"}], [None, None], [{"coefficient": "1"}, {"coefficient": 5}]):
            balance["payload"]["reactants"] = defect
            with self.assertRaisesRegex(ValueError, "payload.reactants"):
                verify(steps[1], "", balance)
        # The 165 g illustrative feeds and 163 g article leave a 2 g loss.
        # Two limiting allocations give the exact masses before that loss.
        lo = Fraction(342675327851061, 101164583002000)
        hi = Fraction(132027, 30025)
        report = dict(generated_co2=dict(lo=str(lo), hi=str(hi)),
                      retained_fraction_if_only_co2=dict(lo=str(1 - 2/lo), hi=str(1 - 2/hi)),
                      minimum_retained_co2_g=str(lo-2))
        result = dict(claim_class="NoClaim", payload=dict(balance_point=dict(
            co2_check=dict(if_limiting_reagent_exhausted=report))))
        verify(steps[3], "", result)
        report["generated_co2"]["hi"] = "439750000000001/100000000000000"
        with self.assertRaisesRegex(ValueError, "generated_co2.hi"):
            verify(steps[3], "", result)
        rounds = SESSION["rounds_to"]
        self.assertTrue(rounds("1759/400", "4.397"))
        self.assertTrue(rounds("8793/2000", "4.397"))
        for value in ("439750000000001/100000000000000", "0/0", "1/0", "4.397", "NaN", None, []):
            self.assertFalse(rounds(value, "4.397"))

    def test_trace_example_catches_a_lost_or_doubled_unit_even_at_the_same_dispersity(self):
        path = "annex/fchem-cli/examples/inputs/standard-kda.gpc"
        below = dict(cutoff_g_mol="1000", number_fraction="0", mass_fraction="0")
        p = dict(basis="weight", unit="g/mol", calibration="PS", slices=5, below=below,
                 mn=dict(lo="2400000/73", hi="2400000/73"), mw=dict(lo="192500/3", hi="192500/3"),
                 dispersity=dict(lo="5621/2880", hi="5621/2880"))
        for name in (path, str(ROOT / path)):
            argv = ["fchem", "polymer", "mwd", name, "--below-g-mol", "1000"]
            verify = SESSION["verify_example"]
            verify(argv, dict(claim_class="NoClaim", payload=p))
            for key, bad in (("mn", dict(lo="2400/73", hi="2400/73")),
                             ("mw", dict(lo="192500000/3", hi="192500000/3")),
                             ("below", dict(below, mass_fraction="1")), ("unit", "kDa")):
                with self.assertRaisesRegex(ValueError, key):
                    verify(argv, dict(claim_class="NoClaim", payload={**p, key: bad}))

    def test_retention_uses_one_original_basis_and_a_shared_calibration(self):
        name = "docs/examples/pcm-retention.toml"
        fixture = ROOT / "annex/fchem-cli/tests/golden/durability-retention.example.json"
        meta, result = map(json.loads, fixture.read_text(encoding="utf-8").splitlines())
        result["claim_class"] = meta["claim_class"]
        p = result["payload"]
        verify = SESSION["verify_example"]
        for path in (name, str(ROOT / name)):
            argv = ["fchem", "durability", "retention", path]
            verify(argv, result)
            for obj, key, bad in (
                (p, "gain_mode", "per_scan"), (p, "mass_basis", "current"), (p, "admitted", True),
                (p, "product_verdict", "Satisfied"), (p, "cycles", p["cycles"] * 2),
                (p["cycles"][1], "total_mJ", p["cycles"][0]["total_mJ"]),
                (p["cycles"][1], "retention", {"lo": "1", "hi": "1"}),
                (p["cycles"][1], "retention_percent", {"lo": 80, "hi": 80}),
            ):
                previous = obj[key]
                obj[key] = bad
                with self.subTest(path=path, key=key), self.assertRaises(ValueError):
                    verify(argv, result)
                obj[key] = previous

    def test_scan_example_keeps_the_capture_tail_and_coupon_basis_distinct(self):
        argv = ("fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 "
                "--rate-k-min 10 --through-k 313.15 --lag-s 30 --gain 1").split()
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        heat = dict(core_mass_mg="3", sensible_J_g_coupon="33", window_J_g_core=["181", "181.5"],
                    omitted_J_g_core=["18.631305", "18.631306"], full_J_g_core=["199.5", "200.5"],
                    latent_J_g_coupon=["59.85", "60.15"], total_J_g_coupon=["92.85", "93.15"],
                    latent_J_m2=["5985", "6015"])
        reading = dict(omitted_J_g_core="18.63 to 18.64", peak_excess_mW="13.76 to 13.77")
        payload = dict(synthetic=True, admitted=False, grants=[], inputs=dict(lag_s="30"),
                       samples=[{}] * 48 + [dict(time_s="120")], reading=reading, reduction=heat)
        reply = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, reply)
        for obj, key, bad in (
            (payload, "synthetic", 1), (payload, "admitted", True), (payload, "samples", []),
            (heat, "window_J_g_core", ["200", "200"]), (heat, "omitted_J_g_core", ["0", "0"]),
            (heat, "full_J_g_core", ["0", "400"]), (heat, "latent_J_g_coupon", ["200", "200"]),
            (heat, "total_J_g_coupon", ["93.1", "92.9"]), (heat, "latent_J_m2", [6000, 6000]),
        ):
            old = obj[key]
            obj[key] = bad
            with self.subTest(key=key, bad=bad), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, reply)
            obj[key] = old

    def test_scale_example_cannot_extend_either_qualifying_range(self):
        calls = SESSION["commands"](GUIDE)[1]
        argv, = [a for a in calls if a[:3] == ["fchem", "meso", "melt-recipes"]]
        miss = "can-miss"
        bands = [dict(low=lo, high=hi, pooled=p, separate=s) for lo, hi, p, s in (
            (1, 12, miss, miss), (13, 14, "covers", miss), (15, 55, miss, miss),
            (56, 67, miss, "covers"), (68, 99, miss, miss))]
        bands[1]["example"] = dict(first_g="13", second_g="87")
        answer = dict(claim_class="Estimated", payload=dict(batch_steps=100, bands=bands))
        SESSION["verify_example"](argv, answer)
        for row, key, val in [(1, "low", 12), (1, "high", 15), (3, "high", 68), (3, "pooled", "covers")]:
            original = bands[row][key]
            bands[row][key] = val
            with self.assertRaisesRegex(ValueError, "bands changed"):
                SESSION["verify_example"](argv, answer)
            bands[row][key] = original

    def test_regular_liquid_example_checks_the_interaction_and_the_saturating_species(self):
        argv = ["fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/regular-liquid.json",
                "--origin", "synthetic", "--source", "invented regular liquid", "--fractions"]
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        a, b = "CC(=O)O", "CCC(=O)O"
        recipe = [dict(smiles=s, parts=k, possible_last=last, sufficient_cap=59, necessary_cap=59)
                  for s, k, last in [(b, 70, ["alpha"]), (a, 30, [])]]
        amounts = [dict(smiles=b, liquid_parts=dict(lo="43.436855375", hi="43.436855376"),
                        solid_parts=dict(lo="26.563144624", hi="26.563144625")),
                   dict(smiles=a, liquid_parts=dict(lo="30", hi="30"), solid_parts=dict(lo="0", hi="0"))]
        fraction = dict(lo="0.734368553", hi="0.734368554")
        report = dict(state="partial", amounts=amounts, liquid_mole_fraction=fraction)
        window = dict(lo="283.48286", hi="283.482861")
        w = dict(lo="2000", hi="2000")
        payload = dict(schema="fchem.screen-liquidus.v1", origin="synthetic", pressure_Pa="101325", total_parts=100,
                       target_K="278", at_target="excluded", best_liquidus_K=window, recipe_liquidus_K=window.copy(),
                       liquid_interaction_J_mol=w, recipe=recipe, fractions=report)
        answer = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, answer)
        for row, key, wrong in (
            (payload, "at_target", "supported"), (report, "state", "liquid"), (w, "lo", "0"), (w, "hi", "2500"),
            (recipe[0], "possible_last", []), (recipe[1], "sufficient_cap", 60), (recipe[0], "necessary_cap", 61),
            (payload["recipe_liquidus_K"], "hi", "300"), (recipe[1], "parts", 29), (fraction, "hi", "0.734368553"),
            (amounts[0]["solid_parts"], "lo", "26.563144623"), (amounts[1], "smiles", b),
        ):
            old = row[key]
            row[key] = wrong
            with self.subTest(key=key), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, answer)
            row[key] = old

    def test_phase_fractions_require_matching_ingredients_and_balanced_endpoints(self):
        argv = ["fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/partial-melt.json",
                "--origin", "synthetic", "--source", "invented mixture", "--fractions"]
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        names = ["CC(=O)O", "CCC(=O)O", "CCCC(=O)O", "CC(C)C(=O)O"]
        recipe = [dict(smiles=s, parts=30 if i else 10) for i, s in enumerate(names)]
        amounts = [dict(smiles=names[0], liquid_parts=dict(lo="10", hi="10"), solid_parts=dict(lo="0", hi="0"))]
        for s in names[1:]:
            amounts.append(dict(smiles=s, liquid_parts=dict(lo="12.761802429", hi="12.761802430"),
                                solid_parts=dict(lo="17.238197570", hi="17.238197571")))
        fraction = dict(lo="0.482854072", hi="0.482854073")
        report = dict(state="partial", amounts=amounts, liquid_mole_fraction=fraction)
        payload = dict(schema="fchem.screen-liquidus.v1", origin="synthetic", pressure_Pa="101325", total_parts=100,
                       target_K="235", at_target="excluded", best_liquidus_K=dict(lo="239.950153", hi="239.950154"),
                       recipe=recipe, fractions=report)
        answer = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, answer)
        for row, key, wrong in (
            (payload, "at_target", "supported"), (report, "state", "liquid"), (report, "amounts", amounts[:-1]),
            (amounts[2], "smiles", names[1]), (recipe[0], "parts", 15), (fraction, "lo", "0.482854073"),
            (fraction, "hi", "0.5"), (amounts[1]["solid_parts"], "lo", "17.238197569"),
            (amounts[3]["liquid_parts"], "lo", "12.761802428"), (amounts[0]["solid_parts"], "lo", "-0.000000001"),
        ):
            old = row[key]
            row[key] = wrong
            with self.subTest(key=key), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, answer)
            row[key] = old

        heated = argv + ["--heat-from", "210K"]
        self.assertIn(heated, SESSION["commands"](GUIDE)[1])
        heat = dict(start_K="210", initial_liquid_mole_fraction=dict(lo="0", hi="0"),
                    final_liquid_mole_fraction=fraction.copy(), comparison="pooled-higher",
                    pooled_J_mol=dict(lo="5794.248874", hi="5794.248875"), separate_J_mol=dict(lo="0", hi="0"),
                    gain_J_mol=dict(lo="5794.248874", hi="5794.248875"), mixing_change_J_mol=dict(lo="0", hi="0"))
        heated_answer = dict(answer, payload=dict(payload, heating=heat))
        SESSION["verify_example"](heated, heated_answer)
        for row, key, wrong in (
            (heat, "comparison", "unresolved"), (heat, "start_K", "211"),
            (heat["initial_liquid_mole_fraction"], "hi", "0.01"),
            (heat["final_liquid_mole_fraction"], "hi", "0.5"),
            (heat["gain_J_mol"], "hi", "5794.248874"), (heat["pooled_J_mol"], "lo", "5794.24"),
            (heat["separate_J_mol"], "lo", "1"), (heat["mixing_change_J_mol"], "hi", "1"),
        ):
            old = row[key]
            row[key] = wrong
            with self.subTest(heating=key), self.assertRaises(ValueError):
                SESSION["verify_example"](heated, heated_answer)
            row[key] = old

        weighed = heated + ["--batch-g", "100"]
        self.assertIn(weighed, SESSION["commands"](GUIDE)[1])
        weights = [("7.40461080", "7.40624700"), ("27.4029159", "27.40794196")] + [("32.59173752", "32.59740489")] * 2
        feeds = [dict(smiles=s, grams=dict(lo=lo, hi=hi), conditions="NormalTerrestrial")
                 for s, (lo, hi) in zip(names, weights)]
        per_gram = {k: dict(lo="71.44845419", hi="71.45759183") for k in ("gain_J_g", "pooled_J_g")}
        per_gram.update({k: dict(lo="0", hi="0") for k in ("separate_J_g", "mixing_change_J_g")})
        batch = dict(programmed_total_g="100", mean_molar_mass_g_mol=dict(lo="81.08653995", hi="81.09691022"),
                     ingredients=feeds, heating=per_gram)
        weighed_answer = dict(answer, payload=dict(payload, heating=heat, batch=batch))
        SESSION["verify_example"](weighed, weighed_answer)
        for row, key, wrong in (
            (batch, "programmed_total_g", "99"), (batch, "ingredients", feeds[:-1]),
            (feeds[1], "smiles", names[0]), (feeds[0]["grams"], "hi", "10"), (feeds[2], "conditions", "enriched"),
            (batch["mean_molar_mass_g_mol"], "lo", "81"), (per_gram["gain_J_g"], "hi", "5794"),
            (per_gram["pooled_J_g"], "lo", "71.4"), (per_gram["separate_J_g"], "hi", "1"),
        ):
            old = row[key]
            row[key] = wrong
            with self.subTest(weighing=key), self.assertRaises(ValueError):
                SESSION["verify_example"](weighed, weighed_answer)
            row[key] = old

        combined = argv + ["--solidus"]
        self.assertIn(combined, SESSION["commands"](GUIDE)[1])
        rows = [dict(smiles=s, mole_fraction=dict(lo="0.24999999", hi="0.25000001")) for s in names]
        solidus = dict(temperature_K=dict(lo="232.890809", hi="232.89081"),
                       melting_span_K=dict(lo="7.059343", hi="7.059345"),
                       first_liquid=rows, max_liquid_mole_fraction=dict(lo="0.39999999", hi="0.40000001"))
        payload.update(solidus=solidus, recipe_liquidus_K=payload["best_liquidus_K"].copy())
        SESSION["verify_example"](combined, answer)
        for row, key, wrong in (
            (solidus["temperature_K"], "hi", "239"), (solidus["melting_span_K"], "lo", "0"),
            (payload["recipe_liquidus_K"], "lo", "232.890809"), (solidus, "first_liquid", rows[:-1]),
            (solidus, "first_liquid", rows[::-1]), (rows[1]["mole_fraction"], "lo", "0.26"),
            (rows[0]["mole_fraction"], "hi", "0.4"), (solidus["max_liquid_mole_fraction"], "hi", "0.3"),
            (solidus["max_liquid_mole_fraction"], "lo", "0"), (fraction, "lo", "0.5"),
        ):
            old = row[key]
            row[key] = wrong
            with self.subTest(solidus=key), self.assertRaises(ValueError):
                SESSION["verify_example"](combined, answer)
            row[key] = old

    def test_cell_examples_bind_heat_volume_cell_sizes_and_mole_portions(self):
        args = ["--origin", "synthetic", "--source", "invented cells"]
        pure = ["fchem", "screen", "fusion", "annex/fchem-cli/examples/inputs/levels.json", *args]
        mixed = ["fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/level-mixture.json", *args]
        for argv in (pure, mixed):
            self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        zero = dict(lo="0", hi="0")
        heat = dict(lo="2894.55996", hi="2894.55997")
        tm = dict(lo="334.835614", hi="334.835615")
        form = dict(crystal="alpha", tm_K=tm, fusion_J_mol=heat, delta_V_cm3_mol=zero, dTm_dP_K_MPa=zero.copy())
        solid = dict(schema="fchem.screen-cell-fusion.v1", origin="synthetic", pressure_Pa="100000",
                     molecules_per_cell=1, tm_K=tm, fusion_J_mol=heat, earlier=[], possible_last=[form])
        window = dict(lo="198.167464", hi="198.167465")
        cells = [dict(smiles="CCO", molecules_per_cell=1), dict(smiles="CCCO", molecules_per_cell=2)]
        recipe = [dict(smiles="CCO", parts=38, sufficient_cap=38, necessary_cap=38, possible_last=[]),
                  dict(smiles="CCCO", parts=62, sufficient_cap=62, necessary_cap=62, possible_last=["alpha"])]
        blend = dict(schema="fchem.screen-cell-liquidus.v1", origin="synthetic", pressure_Pa="100000",
                     target_K="199", at_target="supported", total_parts=100, cells=cells, recipe=recipe,
                     best_liquidus_K=window, recipe_liquidus_K=window.copy())
        for argv, data, changes in (
            (pure, solid, [(heat, "hi", "2894.559963"), (heat, "lo", "2800"), (solid, "molecules_per_cell", 2),
                           (zero, "lo", "-1"), (form["dTm_dP_K_MPa"], "hi", "4"), (form, "crystal", "beta")]),
            (mixed, blend, [(cells[1], "molecules_per_cell", 1), (recipe[0], "parts", 50),
                            (recipe[0], "possible_last", ["alpha"]), (recipe[1], "sufficient_cap", 61),
                            (blend, "target_K", "197"), (blend["recipe_liquidus_K"], "hi", "199")]),
        ):
            answer = dict(claim_class="Estimated", payload=data)
            SESSION["verify_example"](argv, answer)
            for record, key, bad in changes:
                old = record[key]
                record[key] = bad
                with self.subTest(key=key), self.assertRaises(ValueError):
                    SESSION["verify_example"](argv, answer)
                record[key] = old

    def test_liquidus_recipe_needs_every_distinct_ingredient_and_the_target_caps(self):
        argv = ["fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/four-solids.json",
                "--origin", "synthetic", "--source", "invented mixture"]
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        window = dict(lo="232.890809", hi="232.89081")
        recipe = [dict(smiles=s, parts=25, sufficient_cap=26, necessary_cap=26, possible_last=["alpha"])
                  for s in ("CC(=O)O", "CCC(=O)O", "CCCC(=O)O", "CC(C)C(=O)O")]
        payload = dict(origin="synthetic", pressure_Pa="101325", total_parts=100, target_K="235",
                       at_target="supported", best_liquidus_K=window, recipe_liquidus_K=window.copy(), recipe=recipe)
        answer = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, answer)
        for record, field, wrong in (
            (payload, "at_target", "excluded"), (payload, "target_K", "230"), (payload, "recipe", recipe[:-1]),
            (recipe[1], "smiles", recipe[0]["smiles"]), (recipe[2], "parts", 24), (recipe[0], "necessary_cap", 29),
            (recipe[3], "possible_last", []), (payload["recipe_liquidus_K"], "hi", "300"),
        ):
            old = record[field]
            record[field] = wrong
            with self.subTest(field=field), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, answer)
            record[field] = old

    def test_last_crystal_is_not_the_first_crossing(self):
        argv = ["fchem", "screen", "fusion", "annex/fchem-cli/examples/inputs/two-solids.json",
                "--origin", "synthetic", "--source", "invented phases"]
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        payload = dict(origin="synthetic", pressure_Pa="101325", tm_K=dict(lo="312.5", hi="312.5"),
                       fusion_J_mol=dict(lo="7500", hi="7500"), earlier=["alpha"],
                       possible_last=[dict(crystal="beta")])
        answer = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, answer)
        for record, field, wrong in (
            (payload, "origin", "measured"), (payload["tm_K"], "hi", "300"),
            (payload["fusion_J_mol"], "lo", "12000"), (payload["possible_last"][0], "crystal", "alpha"),
            (payload, "possible_last", [dict(crystal="beta"), dict(crystal="alpha")]),
        ):
            old = record[field]
            record[field] = wrong
            with self.subTest(field=field), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, answer)
            record[field] = old

    def test_virial_example_keeps_the_sign_change_and_the_two_temperatures_distinct(self):
        argv = ["fchem", "screen", "virial", "N#N", "--kelvin", "400"]
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        primary = dict(B2_cm3_mol=-2.2953560296, Boyle_K=418.7133486401)
        basis = dict(B2_cm3_mol=3.9388447919)
        sensitivity = dict(sign="sensitive to basis or orientation rule", mean_energy_first_B2_cm3_mol=7.01299744487)
        payload = dict(target=dict(formula="N2"), T_K=400, primary=primary, basis=basis,
                       sensitivity=sensitivity, hf=dict(Boyle_K=None))
        response = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, response)
        for record, field, wrong in (
            (primary, "Boyle_K", 400), (primary, "B2_cm3_mol", 2.295356), (basis, "B2_cm3_mol", -2.295356),
            (sensitivity, "sign", "negative across MP2 controls"), (sensitivity, "mean_energy_first_B2_cm3_mol", True),
            (payload, "primary", None), (payload["hf"], "Boyle_K", 418.71),
        ):
            old = record[field]
            record[field] = wrong
            with self.subTest(field=field), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, response)
            record[field] = old

    def test_neighbour_example_separates_reference_stress_from_past_errors(self):
        argv = "fchem screen melting acid:14 --reference acid:12=317 --reference acid:16=336".split()
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        # At the midpoint, the gap below the 414.3 K limit is the harmonic mean of the two gaps.
        limit = Fraction("414.3")

        def predict(a, b):
            x, y = limit - a, limit - b
            return limit - 2*x*y/(x+y)

        corners = [predict(317 + Fraction(i, 2), 336 + Fraction(j, 2)) for i in (-1, 1) for j in (-1, 1)]
        stress = dict(by_K=.5, exact_lo=str(min(corners)), exact_hi=str(max(corners)), lo_K=327.02, hi_K=328.03)
        past = dict(panel="even_two", worst_K=5.03, within_K=3, hits=18, of=20, scored_this_structure=True)
        payload = dict(target={"structure": "acid C14"}, tm_K_exact=str(predict(317, 336)), tm_K=327.53,
                       if_references_are_off=stress, past_errors=[past], worst_past_error_K=5.03,
                       exposure={"role": "CRYSTAL:even"})
        reply = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, reply)
        for obj, key, bad in (
            (payload, "tm_K_exact", "32753/100"), (payload, "tm_K", 327.52), (stress, "exact_lo", "32702/100"),
            (stress, "hi_K", 328.04), (stress, "by_K", 5.03), (payload, "worst_past_error_K", .5),
            (past, "hits", 20), (past, "scored_this_structure", False), (past, "scored_this_structure", 1),
            (payload, "past_errors", []), (payload, "exposure", None),
        ):
            old = obj[key]
            obj[key] = bad
            with self.subTest(key=key, bad=bad), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, reply)
            obj[key] = old

    def test_touch_examples_bind_the_verdict_and_both_rounded_and_exact_margins(self):
        guide = [" ".join(call[3:]) for call in SESSION["commands"](GUIDE)[1]
                 if call[:3] == ["fchem", "decide", "touch"] and call[3] != "joint"]  # fchem_joint_cases.py checks that one
        self.assertEqual(guide, list(SESSION["TOUCH"]))
        parity = ROOT / "annex/fchem-cli/tests/data/decide_touch_parity.tsv"
        rows = {line.split("\t")[0]: line.split("\t")[1:6] for line in parity.read_text().splitlines()
                if line and not line.startswith("#")}
        numbers = [
            (.461562, -.136805, 1.060156, .096),
            (.573006, .225298, .918899, .096),
            (.010770, -.030030, .051580, .003),
        ]
        self.assertEqual(len(guide), len(numbers))
        for question, (middle, low, high, allowance) in zip(guide, numbers):
            argv = ["fchem", "decide", "touch", *question.split()]
            nominal, whole, center, lo, hi = rows[question]
            gap = dict(exact_center=center, exact_lo=lo, exact_hi=hi, center=middle, lo=low, hi=high,
                       units="rival minus reference, kJ/m2" if argv[3] == "contact" else "recharged fraction minus target",
                       allowance=allowance)
            payload = dict(question=argv[3], verdict="Satisfied" if whole == "rival" else "Indeterminate",
                           at_center=nominal, difference=gap)

            def verify(**fields):
                SESSION["verify_touch"](argv, dict(claim_class="Estimated", payload={**payload, **fields}))

            verify()
            for key in gap:
                changed = {**gap, key: 0 if isinstance(gap[key], float) else "0"}
                with self.subTest(question=question, changed=key), self.assertRaises(ValueError):
                    verify(difference=changed)
            for field in ("question", "at_center", "verdict", "difference"):
                with self.subTest(question=question, changed=field), self.assertRaises(ValueError):
                    verify(**{field: None})

    def test_never_skip_a_broken_middle_example(self):
        marker = "fchem network --illustrative"
        self.assertIn(marker, GUIDE)
        for step in ("fchemm network --illustrative", "fchem", "fchem --help", "echo ok", "cargo build", "fchem '",
                     "fchem netwrok", "fchem network --schema", "fchem network --out-receipt file.json",
                     "fchem network --out-receipt=file.json", "fchem network --help"):
            with self.subTest(step=step), self.assertRaises(ValueError):
                SESSION["commands"](GUIDE.replace(marker, step))
        altered = GUIDE.replace(marker, '# next example\nfchem network \\\n  "--illustrative" # use the example')
        self.assertEqual(SESSION["commands"](altered), SESSION["commands"](GUIDE))
        with self.assertRaisesRegex(ValueError, "unfinished"):
            SESSION["commands"](GUIDE.replace("## Try it", "## Try it\n```bash"))

    def test_never_fall_back_to_a_stale_binary_or_an_empty_command(self):
        for doc in (
            GUIDE.replace("## Try it", "## Examples"),
            GUIDE.replace("cargo build", "cargo run"),
            GUIDE.replace("--locked", "--offline"),
            GUIDE.replace("fchem --help", "fchem help"),
            GUIDE + "\n## Try it\n",
            "## Try it\n```bash\ncargo build --release --locked --manifest-path annex/Cargo.toml -p fchem-cli\n```\n",
        ):
            with self.assertRaises(ValueError):
                SESSION["commands"](doc)
        with self.assertRaisesRegex(ValueError, "no executable"):
            SESSION["binary"](ROOT / "data/chemdb")

    def test_success_without_a_returned_artifact_cannot_select_yesterdays_binary(self):
        base = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
        target = Path(tempfile.mkdtemp(prefix="cached target ", dir=base))
        path = target / "release/fchem"
        path.parent.mkdir()
        empty = SESSION["file_identity"](path)
        self.assertIsNone(empty)
        # Check selection only. No build output is launched by this test.
        path.write_bytes(b"selection fixture")
        path.chmod(0o700)
        self.assertEqual(SESSION["binary"](target, empty), path.resolve())
        cached = SESSION["file_identity"](path)
        with self.assertRaisesRegex(ValueError, "unchanged.*--bin"):
            SESSION["binary"](target, cached)
        self.assertEqual(SESSION["executable"](path), path.resolve())
        linked = target / "other/release/fchem"
        linked.parent.mkdir(parents=True)
        linked.symlink_to(path)
        with self.assertRaisesRegex(ValueError, "symlink"):
            SESSION["binary"](target / "other")
        self.assertEqual(SESSION["executable"](linked), path.resolve())
        runner = SESSION["SessionBinary"](path)
        runner.check()
        path.chmod(0o600)
        with self.assertRaisesRegex(ValueError, "changed during"):
            runner.run(["--help"], timeout=1)
        conflict = subprocess.run(["bash", ROOT / ".fchem_session.sh", "--check", "--bin", sys.executable],
                                  cwd=ROOT, capture_output=True, text=True, timeout=20)
        self.assertEqual(conflict.returncode, 2)
        self.assertNotIn("SESSION-OK", conflict.stdout)

    def test_session_process_receives_only_the_requested_input(self):
        runner = SESSION["SessionBinary"](sys.executable)
        for data in (None, b"sample"):
            with self.subTest(data=data):
                result = runner.run(["-IB", "-c", "import sys; print(sys.stdin.read())"],
                                    data=data, timeout=15, capture_errors=True)
                self.assertEqual((result.returncode, result.stdout, result.stderr), (0, (data or b"") + b"\n", b""))

    def test_a_named_revision_must_match_the_source_that_supplied_the_examples(self):
        argv = ["fchem", "formula", "parse", "H2O"]
        def read(name):
            row = dict(provenance="annex:fchem", admitted=False, grants=[], git_rev=name,
                       command=argv[1:3], replay_handle={"argv": argv}, claim_class="NoClaim")
            return SESSION["check_reply"](json.dumps(row).encode() + b"\n", argv, 0, source="a" * 40)

        for good in ("a" * 40, "a" * 40 + "-dirty", "unrecorded"):
            self.assertEqual(read(good), good)
        for other in ("a" * 39, "a" * 41, "A" * 40, "b" * 40, "b" * 40 + "-dirty",
                      "a" * 40 + "-dirty-dirty", "a" * 40 + "\n", None):
            with self.subTest(revision=other), self.assertRaises(ValueError):
                read(other)

    def test_evidence_never_clobbers_another_run(self):
        base = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
        root = Path(tempfile.mkdtemp(prefix="fchem-session-proof-", dir=base))
        existing = root / "envelopes.jsonl"
        with existing.open("xb") as out:
            out.write(b"previous evidence\n")
        for _ in range(2):
            dest = SESSION["new_output"](root)
            self.assertEqual(dest.parent.parent, root)
            self.assertEqual(dest.parent.stat().st_mode & 0o077, 0)
            with dest.open("xb") as out:
                out.write(b"new evidence\n")
            with self.assertRaises(FileExistsError):
                dest.open("xb")
        self.assertEqual(existing.read_bytes(), b"previous evidence\n")
        with self.assertRaises(FileNotFoundError):
            SESSION["seal"](root / "missing")
        with self.assertRaisesRegex(ValueError, "seal header"):
            SESSION["seal"](existing)
        partial = root / "incomplete"
        with partial.open("xb") as out:
            out.write(b"fchem.corpus-seal.v1\npartition\tdata/chemdb\n")
        with self.assertRaisesRegex(ValueError, "final corpus seal"):
            SESSION["seal"](partial)

    def test_only_elapsed_time_and_memory_in_the_budget_are_masked(self):
        digest = SESSION["session_digest"]
        row = (b'{"admitted":false,"budget_used":{"limit_wall_s":60,"peak_rss_mib":4.1,"wall_ms":2},'
               b'"payload":{"peak_rss_mib":3.9,"wall_ms":17,"mass":1.00000000000000001}}\n')
        other = row.replace(b"4.1", b"120.3").replace(b'":2}', b'":82}')
        masked = row.replace(b"4.1", b"0").replace(b'":2}', b'":0}')
        self.assertEqual(digest(row + other), hashlib.sha256(masked * 2).hexdigest())
        for old, new in ((b"3.9", b"4.0"), (b"17", b"18"), (b"60", b"90"), (b"4.1", b"null"), (b"001}", b"002}")):
            with self.subTest(old=old):
                self.assertNotEqual(digest(row), digest(row.replace(old, new)))

    def test_staged_scope_and_line_binding(self):
        # Only the runner's additional checks. The full schema runs separately against each actual session.
        argv = ["fchem", "formula", "parse", "H2O"]
        row = dict(provenance="annex:fchem", admitted=False, grants=[], git_rev="unrecorded",
                   command=argv[1:3], replay_handle={"argv": argv}, claim_class="NoClaim")
        check = SESSION["check_reply"]

        def line(**change):
            return json.dumps({**row, **change}).encode() + b"\n"

        self.assertEqual(check(line(), argv, 0), "unrecorded")
        refusal = {"command": ["durability", "screen"], "claim_class": "Refused",
                   "refusal": {"code": "FCHEM-DUR-SERVICE-LIFE"}}
        question = next(c for c in SESSION["commands"](GUIDE)[1] if c[1:3] == ["durability", "screen"])
        self.assertEqual(check(line(**refusal, replay_handle={"argv": question}), question, 2), "unrecorded")
        with self.assertRaisesRegex(ValueError, "service-life"):
            check(line(command=question[1:3], claim_class="Refused", refusal={"code": "FCHEM-CLM-BOUND-UNPROVEN"},
                       replay_handle={"argv": question}), question, 2)
        for bad in (
            line(provenance="workspace:fchem"), line(admitted=True), line(grants=[{}]),
            line(command=["formula", "balance"]), line(command=[]), line(claim_class="Estimated"),
            line(claim_class="Validated"), line(claim_class="Refused"), line(git_rev=[]),
            line(replay_handle={"argv": argv[:-1]}), line() + line(), line()[:-1], b"\xff\n",
            line(payload={"mass": float("nan")}), line().replace(b'"grants":', b'"grants": [], "grants":'),
        ):
            with self.assertRaises(ValueError):
                check(bad, argv, 0)
        archive = ROOT / "docs/delivery/FW-52/r003_lab_e2e.jsonl"
        for record in archive.read_bytes().splitlines(keepends=True):
            with self.assertRaisesRegex(ValueError, "provenance"):
                check(record, argv, 0)


if __name__ == "__main__":
    unittest.main()
