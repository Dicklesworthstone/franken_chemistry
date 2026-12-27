"""Tests for the FW-76.07 driver. None of these records qualifies a build of fchem."""
from collections import Counter
from contextlib import redirect_stderr
from copy import deepcopy
from decimal import Decimal, localcontext
from hashlib import sha256
from importlib.util import find_spec
import io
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

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fchem_e2e as e2e
from fchem_e2e_cases import Case, SERVICE, decision, documented, root_commands


class Driver(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = e2e.VERBS.read_text(encoding="utf-8")
        cls.verbs, cls.later = e2e.verb_table(cls.source)
        cls.docs = e2e.guides()
        cls.cases = e2e.questions(cls.verbs, cls.later, cls.docs)

    def test_arguments_and_output_are_unambiguous(self):
        parser = e2e.parser()
        args = parser.parse_args(["--bin", "some dir/fchem", "--out", "new dir"])
        self.assertEqual((args.bin, args.out), (Path("some dir/fchem"), Path("new dir")))
        for bad in (["--out"], ["--bin"], ["--check", "--self-test"], ["--bin-x", "other"], ["--allow"]):
            with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                parser.parse_args(bad)
            self.assertNotEqual(error.exception.code, 0)
        with self.assertRaises(FileExistsError):
            e2e.output_directory(e2e.ROOT)
        with self.assertRaises(ValueError):
            e2e.executable(e2e.ROOT, deadline=time.monotonic() + 30)

    def test_cli_entry_point_lists_all_commands_outside_the_repository(self):
        script = e2e.ROOT / "annex/fchem-cli/scripts/e2e.sh"
        check = subprocess.run([str(script), "--check"], cwd=e2e.ROOT.parent, capture_output=True,
                               text=True, timeout=60)
        self.assertEqual(check.returncode, 0, check.stderr)
        self.assertEqual(check.stdout.splitlines()[0], "Coverage " + str(e2e.coverage(self.cases, self.verbs, self.docs)))
        for group in ("verb", "root", "annex", "args", "transcript", "catalog", *e2e.DECISIONS):
            examples = [line for line in check.stdout.splitlines() if line.startswith(group + " fchem ")]
            self.assertEqual(len(examples), sum(c.group == group for c in self.cases), group)
        self.assertTrue(check.stdout.endswith("No build or execution.\n"))
        # Read the actual printed invocations, independently of guides(), questions() and command().
        # The two guides share several examples, including the first session. Keep repetitions and order.
        examples = {}
        for path in (e2e.ROOT / "annex/fchem-cli/tests/golden").glob("*.example.json"):
            examples[path.name.split(".")[0]] = json.loads(path.read_text().splitlines()[0])["args"]
        examples["journey-run"] = ["journey", "run", "J0-touch", "--profile", "known-answer"]
        names = re.findall(r"^## `fchem ([a-z -]+)`$", e2e.ROBOT_DOCS.read_text(), re.MULTILINE)
        ordered = [name.replace(" ", "-") for name in names]
        self.assertCountEqual(ordered, examples.keys())
        reviewed = [examples[name] for name in ordered]
        steps = [json.loads(line)["args"] for line in (e2e.ROOT / e2e.session.TRANSCRIPT).read_text().splitlines()]
        examples.update({
            "warm": ["durability", "retention", "docs/delivery/FW-82/return-scan.toml", "--between-k", "301", "303"],
            "psmiles": ["polymer", "inspect", "psmiles", "*CCO*"],
            "standard-kda": ["polymer", "mwd", "annex/fchem-cli/examples/inputs/standard-kda.gpc",
                             "--below-g-mol", "1000"],
            "uptake-raw": ["polymer", "uptake", "annex/fchem-cli/examples/inputs/humidity-step.mass"],
            "h2-virial": ["screen", "virial", "[H][H]", "--kelvin", "30"],
            "phase-fractions": ["screen", "liquidus", "annex/fchem-cli/examples/inputs/partial-melt.json",
                                "--origin", "synthetic", "--source", "invented mixture", "--fractions"],
            "solidus": ["screen", "liquidus", "annex/fchem-cli/examples/inputs/partial-melt.json",
                        "--origin", "synthetic", "--source", "invented mixture", "--fractions", "--solidus"],
            "heating": ["screen", "liquidus", "annex/fchem-cli/examples/inputs/partial-melt.json",
                        "--origin", "synthetic", "--source", "invented mixture", "--fractions", "--heat-from", "210K"],
            "weighing": ["screen", "liquidus", "annex/fchem-cli/examples/inputs/partial-melt.json",
                         "--origin", "synthetic", "--source", "invented mixture", "--fractions", "--heat-from", "210K",
                         "--batch-g", "100"],
            "regular-liquid": ["screen", "liquidus", "annex/fchem-cli/examples/inputs/regular-liquid.json",
                               "--origin", "synthetic", "--source", "invented regular liquid", "--fractions"],
            "cell-fusion": ["screen", "fusion", "annex/fchem-cli/examples/inputs/levels.json",
                            "--origin", "synthetic", "--source", "invented cells"],
            "cell-liquidus": ["screen", "liquidus", "annex/fchem-cli/examples/inputs/level-mixture.json",
                              "--origin", "synthetic", "--source", "invented cells"],
            "longer-tail": ["polymer", "solution", "annex/fchem-cli/examples/inputs/longer-tail.gpc",
                            "--segment-g-mol", "100", "--solvent-segments", "1", "--polymer-volume", "0.01",
                            "--chi", "2.1", "--source", "invented solution"],
            "limit": ["polymer", "solution", "annex/fchem-cli/examples/inputs/longer-tail.gpc",
                      "--segment-g-mol", "100", "--solvent-segments", "1", "--polymer-volume", "0.01",
                      "--chi", "2..2.25", "--locate-limit", "0.001", "--source", "invented solution"],
            "glycerol": ["structure", "inspect", "OCC(O)CO"],
            "amine": ["structure", "inspect", "OCCNCCO"],
            "epoxy": ["structure", "inspect", "CC(C)(c1ccc(OCC2CO2)cc1)c1ccc(OCC2CO2)cc1", "--count", "C1OC1"],
            "slab-recipe": ["formulate", "recipe", "annex/fchem-cli/examples/inputs/slabstock/recipe.toml"],
            "batch-grams": ["formulate", "recipe", "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml",
                            "--batch-g", "500"],
            "slab-weighed": ["formulate", "weighed", "annex/fchem-cli/examples/inputs/slabstock/recipe.toml",
                             "annex/fchem-cli/examples/inputs/slabstock/weighed.toml", "--check-command"],
            "limits-lowest": ["formulate", "limits", "annex/fchem-cli/examples/inputs/foam-limits.toml",
                              "--lowest", "cost_per_g"],
            "summary": ["catalog", "query"],
            "lagged": ("meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 "
                       "--rate-k-min 10 --through-k 313.15 --lag-s 30 --gain 1").split(),
            "cooler": "decide touch contact 23.5 88 --errors 0.1 1".split(),
            "pair-contact": ["meso", "touch", "--thickness-mm", "1", "--conductivity", "0.04",
                             "--density", "100", "--heat-capacity", "1.5", "--pcm-share", "0.3",
                             "--ideal-pair", "0.8", "--first", "A", "150", "320", "200",
                             "--second", "B", "150", "295", "200", "--start", "20.85",
                             "--skin", "36.85", "--resistance", "0.03", "--seconds", "1", "5",
                             "30", "180", "--source", "invented pair"],
            **{f"mix-{cold}": ["meso", "melt-window", "--first", "A", "100", "300", "200",
                                  "--second", "B", "100", "320", "200", "--first-share", "0.1", "0.9",
                                  "--kelvin", cold, "310", "--source", "invented pair"] for cold in ("250", "295")},
            "blend": ["meso", "phase-stability", "--segments", "1000", "4", "--chi", "0.3", "--feed", "0.6", "0.4",
                      "--source", "made-up polymer and plasticizer"],
            "film": ["migrate", "film", "--ledger", "annex/fchem-durability/examples/inputs/hydrolysis.ledger",
                     "--transport", "annex/fchem-durability/examples/inputs/hydrolysis-film-history.transport"],
        })
        cases = {name: ["--args", f"annex/fchem-cli/examples/cases/{name}.args"]
                 for name in ("coating-in-use", "coating-sink", "foam-heat", "pad-overnight", "recharge-overnight")}
        examples.update(cases)
        root = "formula-balance formulate-recipe compare-index durability-screen pad-overnight coating-sink"
        annex = ("replay foam-heat structure-inspect glycerol amine epoxy slab-recipe batch-grams slab-weighed formulate-limits limits-lowest "
                 "psmiles polymer-inspect polymer-mwd standard-kda polymer-solution longer-tail limit "
                 "uptake-raw polymer-uptake "
                 "screen-melting screen-virial h2-virial screen-fusion screen-liquidus phase-fractions solidus heating weighing regular-liquid cell-fusion cell-liquidus "
                 "summary catalog-query "
                 "decide-touch-contact cooler decide-touch-recharge meso-touch pair-contact decide-touch-joint "
                 "lagged durability-retention warm meso-foam "
                 "meso-coupled-recharge meso-foam-coupled-recharge compare-index "
                 "durability-screen compare-sol network-formed network-gel-range tack-trace tack-panel durability-crossing mix-250 mix-295 meso-melt-recipes blend migrate-recipe migrate-recipe-history film score")
        actual = {}
        for line in check.stdout.splitlines()[1:-1]:
            group, exe, *args = shlex.split(line)
            self.assertEqual(exe, "fchem")
            if tuple(args[:2]) in {("catalog", "query"), ("journey", "run"), ("pack", "inspect"),
                                   ("pack", "verify"), ("pack", "rights")}:
                self.assertEqual(args[-2:], ["--root", str(e2e.ROOT)])
                args = args[:-2]
            actual.setdefault(group, []).append([arg.removeprefix(str(e2e.ROOT) + "/") for arg in args])
        self.assertEqual(actual["transcript"], steps)
        self.assertEqual(actual["root"], [examples[name] for name in root.split()])
        self.assertEqual(actual["annex"], steps + [examples[name] for name in annex.split()])
        self.assertEqual(actual["args"], list(cases.values()))
        self.assertEqual(actual["verb"], reviewed)
        shared = ["--shared", "hdi_trimer", "--shared", "polyester_diol", "--shared", "triol"]
        self.assertEqual(actual["shared-lots"], [examples[name] + shared for name in ("compare-index", "compare-sol")])

    def test_an_expired_session_never_starts_another_command(self):
        expired = time.monotonic() - 1
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            e2e.executable(e2e.ROOT, deadline=expired)
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            e2e.run(e2e.ROOT, Path(__file__), None, [], self.verbs, self.later, self.docs, expired)

    def test_a_git_free_worker_cannot_issue_a_log_without_a_revision(self):
        # Use a child process so this test also runs under a parent's pinned revision.
        program = """
import sys
sys.path.insert(0, sys.argv[1])
import fchem_e2e as runner
root = runner.ROOT / "data"
rev = runner.revision(sys.argv[2] == "allow", root)
print(rev, runner.log_path(root, rev).name)
"""
        def run(name, mode):
            env = dict(os.environ, FCHEM_GIT_REV=name)
            return subprocess.run([sys.executable, "-IB", "-c", program, str(e2e.HERE), mode], env=env,
                                  capture_output=True, text=True, timeout=20)

        missing = run("", "strict")
        self.assertNotEqual(missing.returncode, 0)
        self.assertIn("no source revision", missing.stderr)
        for name in ("bad", "a" * 40 + "-dirty-dirty", "A" * 40):
            self.assertNotEqual(run(name, "allow").returncode, 0)
        unpinned = run("", "allow")
        self.assertEqual(unpinned.returncode, 0, unpinned.stderr)
        self.assertEqual(unpinned.stdout.strip(), "None observations.jsonl")
        for mode in ("strict", "allow"):
            pinned = run("a" * 40 + "-dirty", mode)
            self.assertEqual(pinned.returncode, 0, pinned.stderr)
            self.assertEqual(pinned.stdout.strip(), "a" * 40 + " timing.jsonl")

    def test_each_omitted_or_reordered_command_is_caught(self):
        counts = e2e.coverage(self.cases, self.verbs, self.docs)
        for group, size in counts.items():
            locs = [i for i, c in enumerate(self.cases) if c.group == group]
            with self.subTest(group=group):
                self.assertEqual(len(locs), size)
            for i in locs:
                with self.subTest(omit=self.cases[i].args, group=group), self.assertRaisesRegex(ValueError, group):
                    e2e.coverage(self.cases[:i] + self.cases[i + 1:], self.verbs, self.docs)
                with self.subTest(duplicate=self.cases[i].args, group=group), self.assertRaisesRegex(ValueError, group):
                    e2e.coverage(self.cases[:i + 1] + self.cases[i:], self.verbs, self.docs)
            swapped = self.cases.copy()
            a, b = locs[:2]
            swapped[a], swapped[b] = swapped[b], swapped[a]
            with self.subTest(swap=group), self.assertRaisesRegex(ValueError, group):
                e2e.coverage(swapped, self.verbs, self.docs)
        self.assertEqual([counts[name] for name in ("root", "annex", "transcript", "args")], [6, 68, 6, 5])
        self.assertGreaterEqual(counts["verb"], 28)

    def test_thermometer_uses_an_interior_extreme_and_rejects_clipping(self):
        sweep, point, order, outside = [c for c in self.cases if c.group == "thermometer"]
        self.assertEqual(sweep.args[-3:], ("--offset-k", "-0.75", "1.25"))
        self.assertIn('"min_change_offset_K":"1/4"', sweep.prints)
        self.assertIn('"change_J_g_original":{"lo":"-1313/200","hi":"707/400"}', sweep.prints)
        self.assertEqual(point.args[-2:], ("-0.75", "-0.75"))
        self.assertIn('"change_J_g_original":{"lo":"693/400","hi":"707/400"}', point.prints)
        self.assertEqual([order.code, outside.code],
                         ["FCHEM-IO-SCHEMA-INVALID", "FCHEM-PROT-EXTRACT-UNDEFINED"])

    def test_the_heating_band_uses_its_own_original_reference(self):
        good, cold, order, bounds, flags = [c for c in self.cases if c.group == "heating-band"]
        self.assertEqual(good.args[-3:], ("--between-k", "301", "303"))
        self.assertEqual(cold.args[-3:], ("--between-k", "299", "301"))
        self.assertIn('"change_J_g_original":{"lo":"693/200","hi":"707/200"}', good.prints)
        self.assertIn('"retained_in_band":{"lo":"4/15","hi":"4/15"}', cold.prints)
        self.assertEqual([c.code for c in (order, bounds, flags)], [
            "FCHEM-PROT-EXTRACT-UNDEFINED", "FCHEM-PROT-EXTRACT-UNDEFINED", "FCHEM-IO-SCHEMA-INVALID"])

    def test_regular_liquid_cases_vary_one_coefficient_and_check_stability(self):
        positive, negative, both, split, reverse, short = [c for c in self.cases if c.group == "regular-liquid"]
        for case, w in [(positive, [2000, 2000]), (negative, [-2000, -2000]), (both, [-2000, 2000]),
                        (split, [0, 3400]), (reverse, [-12000, 0]), (short, [-5])]:
            expected = json.loads(positive.stdin)
            expected["inputs"]["liquid_interaction_J_mol"] = w
            self.assertEqual(json.loads(case.stdin), expected)
            self.assertEqual(case.args[-1], "--fractions")
        self.assertEqual([c.prints[1] for c in (positive, negative, both)],
                         ['"state":"partial"', '"state":"liquid"', '"state":"unresolved"'])
        self.assertEqual([c.code for c in (split, reverse, short)],
                         ["FCHEM-RUNG-OUT-OF-DOMAIN", "FCHEM-RUNG-OUT-OF-DOMAIN", e2e.USAGE])

    def test_solidus_distinguishes_first_liquid_from_inventory_and_last_melt(self):
        first, both, cell, regular, clipped, repeated = [c for c in self.cases if c.group == "solidus"]
        self.assertEqual(first.args[-1], "--solidus")
        self.assertEqual(both.args, first.args + ("--fractions",))
        self.assertEqual(first.stdin, both.stdin)
        self.assertIn('"state":"partial"', both.prints)
        self.assertIn(b'"molecules_per_cell": 2', cell.stdin)
        self.assertIn(b'"liquid_interaction_J_mol": [2000, 2000]', regular.stdin)
        self.assertEqual(clipped.stdin.count(b"[235, 350]"), 4)
        self.assertEqual(clipped.stdin.count(b"[2600, 2600]"), 4)
        self.assertEqual((clipped.exits, clipped.code), ((2,), "FCHEM-RUNG-OUT-OF-DOMAIN"))
        self.assertEqual(repeated.args, first.args + ("--solidus",))
        self.assertEqual((repeated.exits, repeated.code), ((1,), e2e.USAGE))

    def test_heating_keeps_the_same_charge_for_both_directions_of_the_contrast(self):
        early, late, regular, cells, empty, unit = [c for c in self.cases if c.group == "heating"]
        self.assertEqual(early.args[-4:], ("--fractions", "--solidus", "--heat-from", "210K"))
        self.assertEqual(late.stdin, early.stdin.replace(b"235", b"310"))
        self.assertIn('"comparison":"pooled-higher"', early.prints)
        self.assertIn('"comparison":"separate-higher"', late.prints)
        self.assertIn(b'"liquid_interaction_J_mol"', regular.stdin)
        self.assertIn(b'"molecules_per_cell"', cells.stdin)
        self.assertEqual((empty.stdin, empty.args), (early.stdin, late.args))
        self.assertEqual((empty.exits, empty.code), ((2,), "FCHEM-RUNG-OUT-OF-DOMAIN"))
        self.assertEqual((unit.args[-1], unit.exits, unit.code), ("210", (1,), e2e.USAGE))

    def test_weighing_changes_the_isotope_or_heating_window_one_at_a_time(self):
        base, labelled, cell, late, twice, empty = [c for c in self.cases if c.group == "weighing"]
        self.assertEqual(base.args, labelled.args)
        self.assertEqual(labelled.stdin, base.stdin.replace(b"CC(=O)O", b"[13CH3]C(=O)O", 1))
        self.assertIn("[13]Cx1", labelled.prints)
        self.assertEqual(late.stdin, base.stdin.replace(b"235", b"310"))
        self.assertEqual(late.args, cell.args + ("--heat-from", "235K"))
        self.assertIn(b'"molecules_per_cell"', cell.stdin)
        self.assertEqual(twice.args, cell.args + ("--batch-g", "50"))
        self.assertEqual(empty.args[-2:], ("--batch-g", "0"))
        for refusal in (twice, empty):
            self.assertEqual((refusal.exits, refusal.code), ((1,), e2e.USAGE))

    def test_phase_fractions_cover_three_states_uncertainty_and_duplicate_switches(self):
        partial, cold, hot, wide, invalid = [c for c in self.cases if c.group == "phase-fractions"]
        self.assertIn(b'"parts": [0, 10]', partial.stdin)
        self.assertIn(b'"target_K": 230', cold.stdin)
        self.assertIn(b'"target_K": 240', hot.stdin)
        self.assertEqual(wide.stdin.count(b"[3800, 4200]"), 4)
        self.assertEqual([c.prints[0] for c in (partial, cold, hot, wide)], [
            '"state":"partial"', '"state":"solid"', '"state":"liquid"', '"state":"unresolved"'])
        self.assertEqual(partial.args[-1], "--fractions")
        self.assertEqual(invalid.args, partial.args + ("--fractions",))
        self.assertEqual((invalid.exits, invalid.code), ((1,), e2e.USAGE))

    def test_cell_examples_cover_bad_levels_pressure_and_an_impossible_allocation(self):
        pure, bad, cut = [c for c in self.cases if c.group == "cell-fusion"]
        mix, cold, mismatch = [c for c in self.cases if c.group == "cell-liquidus"]
        self.assertIn(b'"degeneracy": 2', pure.stdin)
        self.assertIn(b'"degeneracy": 0', bad.stdin)
        self.assertIn(b"[100, 300]", cut.stdin)
        self.assertEqual([bad.code, cut.code, mismatch.code],
                         ["FCHEM-IO-SCHEMA-INVALID", "FCHEM-RUNG-OUT-OF-DOMAIN", "FCHEM-RUNG-OUT-OF-DOMAIN"])
        self.assertEqual(mismatch.stdin.count(b"100001"), 1)
        self.assertIn(b'"target_K": 199', mix.stdin)
        self.assertIn(b'"target_K": 197', cold.stdin)
        self.assertEqual([mix.prints[0], cold.prints[0]], ['"at_target":"supported"', '"at_target":"excluded"'])

    def test_liquidus_examples_distinguish_unsupported_and_uncertain_targets(self):
        ok, cold, wide, alias, fractional, bad = [c for c in self.cases if c.group == "liquidus"]
        self.assertIn(b'"target_K": 235', ok.stdin)
        self.assertIn(b'"target_K": 230', cold.stdin)
        self.assertEqual(wide.stdin.count(b"[3800, 4200]"), 4)
        self.assertEqual([c.prints[0] for c in (ok, cold, wide)], [
            '"at_target":"supported"', '"at_target":"excluded"', '"at_target":"unresolved"'])
        self.assertIn(b"OC(=O)C", alias.stdin)
        self.assertIn(b"[0, 1.5]", fractional.stdin)
        self.assertEqual([c.exits for c in (alias, fractional, bad)], [(2,), (1,), (1,)])

    def test_last_crystal_heat_keeps_ties_and_unresolved_states_separate(self):
        single, tied, unbracketed, duplicate, usage = [c for c in self.cases if c.group == "fusion"]
        self.assertEqual(single.args, tied.args)
        self.assertIn(b"[500, 500]", single.stdin)
        self.assertIn(b"[750, 750]", tied.stdin)
        self.assertIn('"fusion_J_mol":{"lo":"7500","hi":"12000"}', tied.prints)
        self.assertIn(b"[250, 275]", unbracketed.stdin)
        self.assertEqual(unbracketed.code, "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertEqual(duplicate.stdin.count(b'"alpha":'), 2)
        self.assertEqual([duplicate.exits, usage.exits], [(1,), (1,)])

    def test_virial_controls_cover_graph_computation_and_input_refusals(self):
        trials = [c for c in self.cases if c.group == "virial"]
        self.assertEqual([c.code for c in trials], ["", "", ""] + ["FCHEM-RUNG-OUT-OF-DOMAIN"] * 3
                         + ["FCHEM-IO-SCHEMA-INVALID"])
        self.assertEqual([c.args[2] for c in trials[:2]], ["[N]#[N]", "[H]-[H]"])
        self.assertIn('"sign":"unresolved at radial precision"', trials[2].prints)
        self.assertEqual(trials[3].args[2], "[2H][2H]")
        self.assertEqual(trials[5].args[-1], "19.999999999999999999")
        self.assertEqual(trials[-1].exits, (1,))

    def test_water_uptake_only_fits_one_model_to_the_entire_step(self):
        raw, fit, short, joint, missing, units = [c for c in self.cases if c.group == "uptake"]
        self.assertEqual((*raw.args, "--fit"), fit.args)
        self.assertEqual(raw.stdin, short.stdin)
        self.assertEqual(raw.prints, short.prints)
        self.assertIn('"apparent_mutual_m2_s"', fit.prints)
        self.assertNotEqual(joint.stdin, fit.stdin)
        self.assertIn('"meets_rate_limit":true', joint.prints)
        self.assertNotIn(b"equilibrium_mg", missing.stdin)
        self.assertIn(b"mass_lo_g", units.stdin)
        self.assertEqual([c.code for c in (short, joint, missing, units)], [
            "FCHEM-PROT-NOT-EQUILIBRATED", "FCHEM-RUNG-OUT-OF-DOMAIN",
            "FCHEM-ID-MISSING-AXIS", "FCHEM-IO-SCHEMA-INVALID"])

    def test_uptake_separates_unit_confirmation_and_terminal_space_from_gaps(self):
        padded, cold, slip, gap = [c for c in self.cases if c.group == "uptake-input"]
        self.assertEqual(padded.args, slip.args)
        self.assertEqual(cold.args, gap.args)
        self.assertEqual(padded.args, (*cold.args, "--fit"))
        self.assertTrue(padded.stdin.endswith(b"\r\n \t\n"))
        self.assertEqual(cold.stdin, slip.stdin.replace(b"temperature_k 25\n", b"temperature_k 25K\n"))
        self.assertIn("25 °C is 298.15 K.", slip.prints)
        self.assertEqual(gap.stdin.splitlines()[15], b"")
        self.assertEqual([c.code for c in (slip, gap)], ["FCHEM-IO-SCHEMA-INVALID"] * 2)

    def test_redistribution_matches_the_two_equal_moment_traces(self):
        stable, split, local, mixed, volume, trace, order = [c for c in self.cases if c.group == "solution"]
        self.assertEqual(stable.args, split.args)
        self.assertNotEqual(stable.stdin, split.stdin)
        self.assertEqual(stable.prints[2:], split.prints[2:])
        self.assertEqual(['"verdict":"stable"', '"verdict":"splits"'], [c.prints[0] for c in (stable, split)])
        self.assertEqual(mixed.stdin, split.stdin)
        self.assertIn('"mode_share":"40/41"', local.prints)
        self.assertEqual([case.code for case in (mixed, volume, trace, order)], [
            "FCHEM-CLM-BOUND-UNPROVEN", "FCHEM-RUNG-OUT-OF-DOMAIN", "FCHEM-IO-MWD-INVALID", "FCHEM-IO-SCHEMA-INVALID"])

    def test_phase_request_distinguishes_the_trial_and_final_compositions(self):
        stable, split, interval, repeated, limit = [c for c in self.cases if c.group == "solution-phases"]
        self.assertEqual(stable.args, split.args)
        self.assertEqual(split.args[-3:], ("--chi", "2.1", "--phases"))
        self.assertNotEqual(stable.stdin, split.stdin)
        self.assertIn('"trial":null', stable.prints)
        self.assertIn('"trial_volume"', split.prints)
        self.assertIn('"sent_to_rich"', split.prints)
        self.assertIn('"energy_decrease"', split.prints)
        for case in (interval, repeated, limit):
            self.assertEqual(case.code, "FCHEM-IO-SCHEMA-INVALID")

    def test_the_limit_proves_both_sides_and_retains_the_witness(self):
        a, b, low, high, bad = [c for c in self.cases if c.group == "solution-limit"]
        self.assertEqual(a.args, b.args)
        self.assertEqual(a.args[-4:], ("--chi", "2..2.25", "--locate-limit", "0.001"))
        self.assertNotEqual(a.stdin, b.stdin)
        self.assertIn('"stable_through_chi":"1125/512"', a.prints)
        self.assertIn('"splits_from_chi":"261/128"', b.prints)
        self.assertEqual(a.prints[3:], b.prints[3:])
        self.assertIn('"trial_volume"', b.prints)
        self.assertEqual([case.code for case in (low, high, bad)], [
            "FCHEM-CLM-BOUND-UNPROVEN", "FCHEM-CLM-BOUND-UNPROVEN", "FCHEM-IO-SCHEMA-INVALID"])

    def test_network_formation_keeps_both_conditions_and_never_defaults_the_limit(self):
        miss, mixed, met, no_gel, unset, water, point, limit = [c for c in self.cases if c.group == "formation"]
        self.assertEqual([c.args[-3:] for c in (miss, mixed, met)],
                         [(p, "--sol-max", "0.02") for p in ("0.84,0.84", "0.90,0.90", "0.95,1")])
        self.assertEqual(len({c.args[:-3] for c in (miss, mixed, met)}), 1)
        self.assertEqual([c.prints[-1] for c in (miss, mixed, met)],
                         ['"verdict":"none"', '"verdict":"mixed"', '"verdict":"all"'])
        self.assertIn('"within_limit":"all"', no_gel.prints)
        self.assertIn('"verdict":"none"', no_gel.prints)
        self.assertNotIn("--sol-max", unset.args)
        self.assertIn('"verdict":"bounds_only"', unset.prints)
        self.assertEqual(unset.stdin, (e2e.ROOT / met.args[2]).read_bytes())
        self.assertEqual([c.code for c in (water, point, limit)], [
            "FCHEM-ID-MISSING-AXIS", "FCHEM-CLM-UNSTATED-UNCERTAINTY", "FCHEM-IO-SCHEMA-INVALID"])

    def test_melt_kelvin_confirmations_are_per_value(self):
        ambiguous, cold, later = [c for c in self.cases if c.group == "melt-kelvin"]
        self.assertEqual(ambiguous.args[-2:], ("20", "35"))
        self.assertEqual(cold.args[-2:], ("20K", "35K"))
        self.assertEqual(cold.claim, "Estimated")
        self.assertIn('"comparison":"equal"', cold.prints)
        self.assertEqual(later.args.count("--window"), 3)
        self.assertEqual((ambiguous.code, later.code), (e2e.USAGE, e2e.USAGE))
        self.assertIn("--window #3", later.prints)
        for case in (ambiguous, later):
            self.assertIn("20 °C is 293.15 K", case.prints)
            self.assertIn("35 °C is 308.15 K", case.prints)

    def test_melt_scales_control_one_reversal_and_two_other_commands(self):
        reference, slipped, confirmed, target, contact = [c for c in self.cases if c.group == "melt-scales"]
        self.assertEqual([c.args[6] for c in (reference, slipped, confirmed)], ["200", "200000", "200000J/g"])
        for case in (slipped, confirmed):
            self.assertEqual(case.args[:6] + case.args[7:], reference.args[:6] + reference.args[7:])
        self.assertIn('"comparison":"separate-higher"', reference.prints)
        self.assertIn('"comparison":"pooled-higher"', confirmed.prints)
        self.assertEqual((confirmed.claim, reference.claim), ("Estimated", "Estimated"))
        self.assertEqual(target.args[-4:], ("--window", "310", "330", "65000"))
        self.assertEqual(contact.args[contact.args.index("--second") + 2], "0.15")
        for case in (slipped, target, contact):
            self.assertEqual((case.exits, case.code), ((1,), e2e.USAGE))
            self.assertTrue(any("kg" in part for part in case.prints))

    def test_weighing_controls_share_one_tolerance_across_every_window(self):
        a, b, interior, *bad = [case for case in self.cases if case.group == "melt-recipes"]
        self.assertEqual(a.args[:-9], b.args[:-9])
        self.assertEqual(a.args[-8:], b.args[-8:])
        self.assertEqual((a.args[-9], b.args[-9]), ("0.5", "2"))
        self.assertIn('"low":13,"high":14,', a.prints[0])
        self.assertIn('"low":57,"high":65,', b.prints[0])
        self.assertEqual(interior.args[-5:], ("10", "--window", "285", "301", "10"))
        self.assertIn('"low":48,"high":77,"pooled":"can-miss"', interior.prints[0])
        self.assertEqual([c.code for c in bad], ["FCHEM-RUNG-OUT-OF-DOMAIN"] * 2 + ["FCHEM-IO-SCHEMA-INVALID"] * 2)

    def test_melt_controls_pair_the_recipes_before_comparing(self):
        rows = [c for c in self.cases if c.group == "melt-window"]
        self.assertEqual([c.claim for c in rows[:4]], ["Estimated"] * 4)
        self.assertEqual([c.args[-2:] for c in rows[:4]], [
            ("250", "310"), ("295", "310"), ("250", "340"), ("290", "295")])
        self.assertEqual(len({c.args[:-2] for c in rows[:4]}), 1)
        self.assertEqual([c.prints[0] for c in rows[:4]], [
            f'"comparison":"{v}"' for v in ("pooled-higher", "both-signs", "equal", "pooled-or-equal")])
        self.assertEqual([c.code for c in rows[4:]], [
            "FCHEM-RUNG-OUT-OF-DOMAIN", "FCHEM-RUNG-OUT-OF-DOMAIN", "FCHEM-IO-SCHEMA-INVALID"])

    def test_repeat_graphs_cover_both_readers_and_preserve_refusal_codes(self):
        controls = [case for case in self.cases if case.group == "polymer-graph"]
        head, branched, *bad = controls
        self.assertEqual(head.args, ("polymer", "inspect", "psmiles", "[*]CCO[*]"))
        self.assertIn('"atom":4,"element":"O"', head.prints)
        self.assertEqual(branched.args[-1], "{[][$]CC[$],[$]CC([$])[$][]}")
        self.assertIn('"site_count":3', branched.prints)
        self.assertEqual((head.claim, branched.claim), ("NoClaim", "NoClaim"))
        self.assertEqual([c.exits for c in bad], [(2,)] * 4 + [(1,)])
        self.assertEqual([c.code for c in bad], ["FCHEM-IO-BIGSMILES-DESC"] * 2 + [
            "FCHEM-IO-SMILES-SYNTAX", "FCHEM-IO-GRAPH-SIZE-CAP", "FCHEM-IO-SCHEMA-INVALID"])

    def test_mwd_units_compare_the_same_curve_after_converting_each_input(self):
        one, two, unrecognized, low, huge = [case for case in self.cases if case.group == "mwd-units"]
        self.assertEqual(one.stdin, (e2e.ROOT / two.args[2]).read_bytes())
        self.assertEqual(one.stdin.splitlines()[0], b"weight kDa")
        self.assertEqual(two.stdin.splitlines()[0], b"weight g/mol")
        self.assertEqual(one.args[-2:], ("--below-g-mol", "1000"))
        self.assertEqual(two.args[-4:], ("--against", "-", "--below-g-mol", "20000"))
        self.assertIn('"number_fraction":"20/73","mass_fraction":"1/12"', two.prints)
        self.assertIn('"mass":{"order":"equal"}', two.prints)
        self.assertEqual([x.code for x in (unrecognized, low, huge)],
                         ["FCHEM-IO-MWD-INVALID"] * 2 + ["FCHEM-NUM-OVERFLOW"])

    def test_calibrated_trace_controls_include_both_measures_and_real_input_errors(self):
        controls = [case for case in self.cases if case.group == "mwd"]
        self.assertEqual(len(controls), 9)
        weight, compare, mismatch, *bad = controls
        self.assertEqual(compare.args[:-2], mismatch.args)
        self.assertEqual(compare.args[-4:], ("--against", "-", "--below-g-mol", "200"))
        self.assertEqual(compare.claim, "NoClaim")
        self.assertIn('"order":"crosses"', compare.prints)
        self.assertIn('"order":"first_never_lower"', compare.prints)
        self.assertEqual(mismatch.code, "FCHEM-IO-MWD-INVALID")
        self.assertEqual(weight.args, ("polymer", "mwd", "-", "--below-g-mol", "200"))
        self.assertEqual(weight.stdin.splitlines(), [b"weight", b"polystyrene", b"100 1", b"200 1"])
        self.assertEqual(weight.claim, "NoClaim")
        self.assertIn('"number_fraction":"2/3"', weight.prints)
        self.assertIn('"mass_fraction":"1/2"', weight.prints)
        self.assertEqual(len({case.stdin for case in bad}), 6)
        self.assertEqual([case.code for case in bad], ["FCHEM-IO-MWD-INVALID"] * 5 + ["FCHEM-NUM-OVERFLOW"])

    @staticmethod
    def answer(values):
        """An envelope with exactly these values."""
        envelope = {}
        for name, value in values.items():
            *parts, key = name.split(".")
            parent = envelope
            for part in parts:
                parent = parent.setdefault(part, {})
            parent[key] = value
        return envelope

    def test_a_recorded_decision_notices_every_change(self):
        for group, (path, codes) in e2e.DECISIONS.items():
            steps = self.docs[group]
            for i in range(len(steps)):
                left = "\n".join(json.dumps(step) for step in steps[:i] + steps[i + 1:])
                with self.subTest(group=group, left_out=i), self.assertRaisesRegex(ValueError, "the refusals must be"):
                    decision(group, left)
            for word, change in (
                ("an input file changed", lambda step: step["files"].update({next(iter(step["files"])): "0" * 64})),
                ("an input file changed", lambda step: step["files"].popitem()), ("incomplete", lambda step: step.update(expect={})),
                ("incomplete", lambda step: step.update(exit=1)), ("incomplete", lambda step: step.pop("prints")),
            ):
                changed = deepcopy(steps)
                change(changed[2])
                with self.subTest(group=group, word=word), self.assertRaisesRegex(ValueError, f"step 3: {word}"):
                    decision(group, "\n".join(map(json.dumps, changed)))
            # Each stated value is compared: an answer that has exactly these values passes, and one with another value does not.
            for step in steps:
                envelope = self.answer(step["expect"])
                shown = " ".join(step["prints"])
                e2e.session.verify_step(step, shown, envelope)
                for name in step["expect"]:
                    other = self.answer({**step["expect"], name: "another"})
                    with self.subTest(args=step["args"], name=name), self.assertRaisesRegex(ValueError, name):
                        e2e.session.verify_step(step, shown, other)
                for i in range(len(step["prints"])):
                    with self.assertRaisesRegex(ValueError, "missing output"):
                        e2e.session.verify_step(step, " ".join(step["prints"][:i]), envelope)

    def test_seeded_formula_refusals_match_the_reviewed_bridge(self):
        # All 1,000 draws checked with the raw fc_formula export of the
        # reviewed 08408c2e module. Preserve repeats and both Nh controls.
        cases = [case for case in self.cases if case.group == "formula-parity"]
        text = "".join(f"{case.args[-1]}\t{case.exits[0]}\t{case.code or 'ok'}\n" for case in cases)
        self.assertEqual(sha256(text.encode()).hexdigest(),
                         "82e7bbd1d5d669c9832556b96e753b6c11e21c8130125507dcd2638566aebe34")
        self.assertEqual(Counter(case.code for case in cases),
                         {"FCHEM-ID-UNKNOWN-ELEMENT": 124, "FCHEM-ID-FORMULA-SYNTAX": 76, "": 2})
        self.assertEqual(len({c.args for c in cases if c.code}), 189)
        self.assertEqual([c.args[-1] for c in cases if not c.code], ["SiNh4", "(Nh4)2"])

    def test_parity_controls_dont_pass_the_target_as_its_own_reference(self):
        for case in self.cases:
            if case.group not in ("touch-parity", "melting-parity"):
                continue
            self.assertEqual((case.exits, case.code), ((2,), "FCHEM-RUNG-OUT-OF-DOMAIN"))
            if case.group == "melting-parity":
                self.assertEqual(case.args[3], "--exploratory")
                self.assertEqual(len(case.args) % 2, 0)
                for flag, ref in zip(case.args[4::2], case.args[5::2]):
                    self.assertEqual(flag, "--reference")
                    self.assertNotEqual(case.args[2], ref.rsplit("=", 1)[0])
        own = [c for c in self.cases if c.group == "melting" and "its own reference" in c.prints]
        self.assertEqual(len(own), 1)
        self.assertEqual(own[0].args[-1], "C" * 14 + "(=O)O=327")

    def test_catalog_query_checks_the_actual_reported_measurements(self):
        path = ("catalog", "query")
        case = next(c for c in self.cases if c.group == "verb" and c.args[:2] == path)
        args = e2e.command(case)
        example = e2e.ROOT / "annex/fchem-cli/tests/golden/catalog-query.example.json"
        request, response = map(json.loads, example.read_bytes().splitlines())
        self.assertEqual(args, [*request["args"], "--root", str(e2e.ROOT)])
        # Use the ordinary envelope and the actual CLI example payload. The
        # envelope is synthetic. This exercises assess, not the native binary.
        golden = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())["golden"]
        sample = next(r for r in golden if r["name"] == "annex_screen_melting")
        del sample["name"]
        sample.update(provenance="annex:fchem", command=list(path), claim_class="NoClaim",
                      payload=response["payload"])
        sample["passport"]["authority"]["declared"] = None
        sample["replay_handle"]["argv"] = ["fchem", *args]
        common = e2e.CONTRACT["SCHEMA"]
        fragment = e2e.CONTRACT["verb_schemas"]()[path]
        schemas = {path: e2e.verb_schema({"$schema": common["$schema"], "title": "fchem catalog query",
                                          "allOf": [common, fragment]}, path)}

        def assess(record):
            result = subprocess.CompletedProcess(args, 0, e2e.encoded(record) + b"\n", b"")
            e2e.assess(case, result, args, self.verbs, self.later, schemas)

        assess(sample)
        self.assertEqual(sample["payload"]["measurements"][0]["value"], 0.035)
        self.assertEqual(sample["payload"]["values"], 15)
        observed = sample["payload"]["measurements"]
        for field, wrong in [
            ("measurements.0.value", 0.036), ("values", 14), ("property", "GEL_content"),
            ("pack", observed[0]["pack"]), ("measurements", observed[::-1]),
            ("measurements.0.sample", "PUF-PCM5.0"), ("measurements.0.plus_minus", None),
            ("measurements.0.unit", "mW/(m K)"), ("measurements.0.confidence", 0.95),
            ("measurements.0.pack", observed[-1]["pack"]), ("measurements.0.method", "unidentified"),
            ("measurements.0.place", "PMC6212961 Table 1"), ("properties.0.lowest", 0.034),
            ("properties.0.values", 10), ("properties.0.highest", 0.045), ("properties.0.unit", "K"),
            ("sources.0.licence", "CC0"), ("sources.0.citation", "no attribution"), ("limitations", []),
        ]:
            changed = deepcopy(sample)
            self.replace_field(changed["payload"], field, wrong)
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "catalog"):
                assess(changed)

        # A wrong decimal which would round back to the original binary64.
        raw = e2e.encoded(sample).replace(b'"value":0.035}', b'"value":0.035000000000000001}', 1)
        self.assertIn(b'0.035000000000000001', raw)
        self.assertEqual(json.loads(raw), sample)
        with self.assertRaisesRegex(ValueError, "catalog measurements"):
            e2e.assess(case, subprocess.CompletedProcess(args, 0, raw + b"\n", b""),
                       args, self.verbs, self.later, schemas)

    def test_documented_comparisons_need_the_actual_answers_and_witnesses(self):
        common = e2e.CONTRACT["SCHEMA"]
        golden = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())["golden"]
        for kind in ("index", "sol"):
            path = ("compare", kind)
            case = next(c for c in self.cases if c.group == "annex" and c.args[:2] == path)
            args = e2e.command(case)
            example = e2e.ROOT / f"annex/fchem-cli/tests/golden/compare-{kind}.example.json"
            request, expected = map(json.loads, example.read_bytes().splitlines())
            self.assertEqual(request["args"], list(case.args))
            # The real example in a synthetic envelope. Run the published schema and then the driver.
            sample = deepcopy(next(r for r in golden if r["name"] == "annex_screen_melting"))
            sample.pop("name")
            sample.update(command=list(path), claim_class=request["claim_class"], **expected)
            sample["passport"]["authority"]["declared"] = None if kind == "index" else "Estimated"
            sample["replay_handle"]["argv"] = ["fchem", *args]
            fragment = e2e.CONTRACT["verb_schemas"]()[path]
            schemas = {path: e2e.verb_schema({"$schema": common["$schema"], "title": "fchem " + " ".join(path),
                                             "allOf": [common, fragment]}, path)}

            def assess(data):
                result = subprocess.CompletedProcess(args, 0, e2e.encoded(data) + b"\n", b"")
                return e2e.assess(case, result, args, self.verbs, self.later, schemas)

            self.assertEqual(assess(sample), sample)
            wrong = [
                ("assays.0.assay", "A:triol OH number"), ("assays.0.hi", "115"),
                ("witnesses.0.at.0.value", "111"), ("witnesses.0.at.0.unit", "mol/s"),
                ("if_one_lot_each.options", "--shared triol"), ("if_one_lot_each.verdict", "A_higher"),
                ("shared_lots", [{"A": "hdi_trimer", "B": "hdi_trimer"}]),
                ("formulation_ids.B", sample["payload"]["formulation_ids"]["A"]),
            ]
            if kind == "index":
                advice = sample["payload"]["advice"]
                wrong += [("ratio.exact_hi", "1"), ("advice", advice.replace("41.5309", "41.9309")),
                          ("advice", advice.replace("A:triol OH number", "B:hdi_trimer NCO content"))]
            else:
                wrong += [("ranges.A.hi", "0.0001"), ("difference.bounds.lo", "0.0001"),
                          ("same_conversion", False), ("declared_functionality.A.triol", 2)]
            for field, value in wrong:
                with self.subTest(kind=kind, field=field, planted=value):
                    altered = deepcopy(sample)
                    self.replace_field(altered["payload"], field, value)
                    self.assertNotEqual(altered, sample)
                    schemas[path](altered, example=False)
                    with self.assertRaisesRegex(ValueError, re.escape("payload." + field)):
                        assess(altered)

    def test_catalog_all_rows_match_the_article_transcriptions(self):
        cases = [c for c in self.cases if c.group == "catalog"]
        self.assertEqual(len(cases), 5)
        summary, detail, filtered, reversed_options, empty = map(e2e.command, cases)
        self.assertEqual((cases[-1].exits, cases[-1].code), ((1,), e2e.USAGE))
        with self.assertRaisesRegex(ValueError, "empty selection"):
            e2e.catalog.expected(empty)
        all_rows = e2e.catalog.expected(detail)
        brief = e2e.catalog.expected(summary)
        self.assertIsNone(brief["measurements"])
        self.assertIsNone(brief["property"])
        self.assertEqual(all_rows["property"], "")
        self.assertEqual(brief["properties"], all_rows["properties"])
        self.assertEqual((brief["values"], len(brief["properties"]), len(brief["sources"])), (344, 57, 4))
        self.assertEqual(sum(group["values"] for group in brief["properties"]), 344)

        # The reviewed article transcription is separate from the Rust tables,
        # the FW-50 join and the CLI example. Retain repeated observations.
        articles = json.loads((e2e.ROOT / "docs/rigor/citations/numbers.json").read_bytes())["entries"]
        with localcontext() as context:
            context.prec = 12
            want = Counter((pack, specimen, prop, +Decimal(value), +Decimal(delta) if delta else None)
                           for pack in e2e.catalog.PACKS
                           for _, specimen, prop, value, delta, _ in articles[pack]["values"])
        rows = all_rows["measurements"]
        self.assertEqual(len(rows), 344)
        self.assertEqual(Counter((r["pack"], r["sample"], r["property"], r["value"], r["plus_minus"])
                                 for r in rows), want)
        self.assertEqual(sum(r["plus_minus"] is None for r in rows), 209)
        self.assertTrue(all((r["plus_minus"] is None) == (r["confidence"] is None) for r in rows))
        self.assertEqual(sum(r["model"] is not None for r in rows), 28)
        self.assertEqual(sum(group["model_values"] for group in brief["properties"]), 28)
        self.assertEqual(
            Counter(r["pack"] for r in rows if r["model"] is not None),
            Counter({
                "fchem-pcm-ma11101896": 5,
                "fchem-pu-polym13081255": 5,
                "fchem-pu-ijms23147904": 18,
            }),
        )
        subset = e2e.catalog.expected(filtered)
        self.assertEqual(e2e.catalog.expected(reversed_options), subset)
        self.assertEqual((subset["values"], len(subset["properties"]), len(subset["sources"])), (18, 2, 1))
        self.assertEqual({(r["value"], r["unit"], r["plus_minus"], r["model"]) for r in subset["measurements"]
                          if r["sample"] == "SUPUR-1"},
                         {(3900, "mol/m^3", None, "affine elasticity at 10 Hz"),
                          (2200, "mol/m^3", None, "Flory-Rehner in toluene at 295 K")})

        eq4_args = ["catalog", "query", "--property", "pcm_mass_fraction_dsc_eq4", "--root", str(e2e.ROOT)]
        eq4 = e2e.catalog.expected(eq4_args)
        self.assertEqual(len(eq4["measurements"]), 6)
        self.assertEqual([r["sample"] for r in eq4["measurements"] if r["model"] is None], ["PCM"])
        self.assertEqual({r["model"] for r in eq4["measurements"] if r["model"] is not None},
                         {"Eq. 4 DSC enthalpy ratio"})
        self.assertEqual(eq4["properties"][0]["model_values"], 5)
        self.assertEqual(eq4["properties"][0]["models"], ["Eq. 4 DSC enthalpy ratio"])

        pe_args = ["catalog", "query", "--pack", "fchem-pcm-polym13121987", "--property", "", "--root", str(e2e.ROOT)]
        pe = e2e.catalog.expected(pe_args)
        self.assertTrue(all("model" not in r for r in pe["measurements"]))
        self.assertTrue(all("model_values" not in g and "models" not in g for g in pe["properties"]))
        self.assertEqual(len(pe["limitations"]), 3)

        def check(args, payload):
            e2e.catalog.check(args, json.dumps({"payload": payload}, default=float))

        for args, payload in ((summary, brief), (detail, all_rows), (filtered, subset),
                              (eq4_args, eq4), (pe_args, pe)):
            check(args, payload)
        with self.assertRaisesRegex(ValueError, "catalog"):
            check(summary, all_rows)
        with self.assertRaisesRegex(ValueError, "catalog"):
            check(filtered, all_rows)

        # Planted defects: dropped spread, dropped model basis, falsely flagged PCM ref,
        # wrong summary model_values, and spurious model field on an ordinary unflagged query.
        bad_spread = deepcopy(subset)
        next(row for row in bad_spread["measurements"] if row["plus_minus"] is None)["plus_minus"] = 0
        with self.assertRaisesRegex(ValueError, "catalog measurements"):
            check(filtered, bad_spread)
        bad_model = deepcopy(subset)
        bad_model["measurements"][0]["model"] = None
        with self.assertRaisesRegex(ValueError, "catalog measurements"):
            check(filtered, bad_model)
        bad_pcm = deepcopy(eq4)
        next(row for row in bad_pcm["measurements"] if row["sample"] == "PCM")["model"] = "Eq. 4 DSC enthalpy ratio"
        with self.assertRaisesRegex(ValueError, "catalog measurements"):
            check(eq4_args, bad_pcm)
        bad_count = deepcopy(eq4)
        bad_count["properties"][0]["model_values"] = 6
        with self.assertRaisesRegex(ValueError, "catalog properties"):
            check(eq4_args, bad_count)
        spurious_model = deepcopy(pe)
        spurious_model["measurements"][0]["model"] = None
        with self.assertRaisesRegex(ValueError, "catalog measurements"):
            check(pe_args, spurious_model)

        # Verify modeled and unmodeled payloads fit the published catalog-query schema and bad model fields fail.
        common = e2e.CONTRACT["SCHEMA"]
        fragment = e2e.CONTRACT["verb_schemas"]()[("catalog", "query")]
        schema = e2e.verb_schema({"$schema": common["$schema"], "title": "fchem catalog query",
                                  "allOf": [common, fragment]}, ("catalog", "query"))
        golden = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())["golden"]
        template = next(r for r in golden if r["name"] == "annex_screen_melting")

        def envelope_for(cmd_args, payload):
            env = deepcopy(template)
            env.pop("name")
            env.update(provenance="annex:fchem", command=["catalog", "query"], claim_class="NoClaim",
                       payload=json.loads(json.dumps(payload, default=float)))
            env["passport"]["authority"]["declared"] = None
            env["replay_handle"]["argv"] = ["fchem", *cmd_args]
            return env

        for args, payload in ((summary, brief), (detail, all_rows), (filtered, subset),
                              (eq4_args, eq4), (pe_args, pe)):
            env = envelope_for(args, payload)
            schema(env, example=False)
            self.assertEqual(e2e.CONTRACT["validate_envelope"](env, e2e.CODES), [])
        for field, bad_value in (
            ("measurements.0.model", 123),
            ("properties.0.model_values", -1),
            ("properties.0.models", [123]),
        ):
            bad_env = envelope_for(eq4_args, eq4)
            self.replace_field(bad_env["payload"], field, bad_value)
            with self.subTest(schema_field=field):
                self.assertTrue(e2e.CONTRACT["validate_envelope"](bad_env, e2e.CODES))
                with self.assertRaisesRegex(ValueError, "schema"):
                    schema(bad_env, example=False)

    def test_catalog_rejects_changed_inputs_and_unbound_options(self):
        files = e2e.catalog.tables()
        for path in files:
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "catalog source"):
                e2e.catalog.tables(lambda name: files[name] + (b" " if name == path else b""))
        for suffix in [[], ["--root", "."], ["--root", str(e2e.ROOT), "--pack"],
                       ["--root", str(e2e.ROOT)] * 2, ["--root", str(e2e.ROOT), "--bogus", "1"]]:
            with self.subTest(suffix=suffix), self.assertRaisesRegex(ValueError, "catalog query arguments"):
                e2e.catalog.expected(["catalog", "query", *suffix])
        digests = e2e.source_digests({}, self.verbs)
        for name in ("catalog_reader", "catalog_checker", "catalog_example", "catalog_tables"):
            self.assertRegex(digests[name], r"^b3:[a-f0-9]{64}$")

    def test_guide_and_input_locations(self):
        build, _ = e2e.session.commands((e2e.ROOT / e2e.session.GUIDE).read_text(encoding="utf-8"))
        readme = (e2e.ROOT / "README.md").read_text(encoding="utf-8")
        for bad in (readme.replace("--locked", "--offline"), readme.replace("$fchem_bin", "$other"),
                    readme.replace("## Try it", "## Try it twice")):
            with self.assertRaises(ValueError):
                root_commands(bad, build)
        for args in (("made-up",), ("formula", "balance", "--out-receipt=x"),
                     ("formula", "parse", "--schema")):
            with self.assertRaises(ValueError):
                documented("root", args, self.verbs)
        for rel in ("data/../../", "crates/missing-example"):
            with self.assertRaises(ValueError):
                e2e.command(Case("root", ("formulate", "recipe", rel)))
        for case in self.cases:
            argv = e2e.command(case)
            if case.group == "verb" and case.args[:2] in e2e.ROOTED:
                self.assertEqual(argv[-2:], ["--root", str(e2e.ROOT)])
            if case.group == "verb-help":
                self.assertEqual(argv, list(case.args))
        self.assertEqual(e2e.command(Case("journey", ("journey", "run", "--root", "here"))).count("--root"), 1)

    def test_every_command_that_reads_the_repository_is_told_where_it_is(self):
        sources = "".join(path.read_text(encoding="utf-8") for path in e2e.VERBS.parent.glob("*.rs"))
        usages = re.findall(r'"fchem ([a-z-]+) ([a-z-]+)[^"\n]*\[--root DIR\]', sources)
        self.assertEqual(set(usages), e2e.ROOTED)

    def test_registry_must_match_the_binary(self):
        info = dict(schema="fchem.cli-help.v1", provenance="annex:fchem",
                    verbs=[dict(command=list(path), example=["fchem", *args], claim_class=claim,
                                usage="[--root DIR]" if path in e2e.ROOTED else "")
                           for path, (args, claim) in self.verbs.items()],
                    not_yet=[dict(command=[name], work_item=work) for name, work in self.later.items()])
        if "verb_schemas" in e2e.CONTRACT:
            for entry in info["verbs"]:
                fragment = e2e.CONTRACT["verb_schemas"]()[tuple(entry["command"])]
                codes = fragment["then"]["properties"]["refusal"]["properties"]["code"]["enum"]
                entry["refusal_codes"] = list(codes)
            bad = deepcopy(info)
            bad["verbs"][-1]["refusal_codes"].remove(e2e.USAGE)
            with self.assertRaisesRegex(ValueError, "refusal codes"):
                e2e.check_inventory(bad, self.verbs, self.later)
        e2e.check_inventory(info, self.verbs, self.later)
        for key in ("command", "example", "claim_class"):
            bad = deepcopy(info)
            bad["verbs"][0][key] = []
            with self.assertRaises(ValueError):
                e2e.check_inventory(bad, self.verbs, self.later)
        rooted = next(v for v in info["verbs"] if v["usage"])
        rooted["usage"] = ""
        with self.assertRaisesRegex(ValueError, "--root"):
            e2e.check_inventory(info, self.verbs, self.later)
        rooted["usage"] = "[--root DIR]"
        info["not_yet"].pop()
        with self.assertRaises(ValueError):
            e2e.check_inventory(info, self.verbs, self.later)
        for bad in ("", self.source.replace("path: &[", "path: opaque(", 1),
                    self.source.replace("class: ClaimClass::", "class: ClaimClass::Validated", 1)):
            with self.assertRaises(ValueError):
                e2e.verb_table(bad)

    def test_robot_sections_include_exactly_one_command(self):
        first = "## `fchem network`\n\nA.\n"
        second = "## `fchem network cure-tg`\n\nB.\n"
        page = "# Commands\n\n" + first + "\n" + second + "\n## Refusal codes\n"
        self.assertEqual(e2e.robot_section(page, ["network"]), first)
        self.assertEqual(e2e.robot_section(page, ["network", "cure-tg"]), second)
        for bad in ("", page.replace(first, ""), page.replace("A.", ""), page + "\n" + first):
            with self.assertRaisesRegex(ValueError, "populated section"):
                e2e.robot_section(bad, ["network"])

    def test_synthetic_scoring_weights_groups_and_keeps_the_two_rules_distinct(self):
        template = [
            dict(arm="NULL-0", rule="WeightedIntervalScore", mean=289/30, interval_90=dict(mean=60, inside=4)),
            dict(arm="NULL-1", rule="IntervalWinklerScore", mean=560/3, interval_90=dict(mean=560/3, inside=2)),
            dict(arm="model", rule="IntervalWinklerScore", mean=340/3, interval_90=dict(mean=340/3, inside=1)),
        ]
        e2e.scoring.check_means(template)
        # Counting the two readings from foam-1 as independent groups gives different means for all three arms.
        for i, wrong in enumerate((351/40, 315/2, 205/2)):
            altered = deepcopy(template)
            altered[i]["mean"] = wrong
            with self.subTest(row=i), self.assertRaisesRegex(ValueError, "group-weighted"):
                e2e.scoring.check_means(altered)
        for path, value in (("0.interval_90.mean", 289/30), ("0.rule", "CRPS"), ("1.arm", "model"),
                            ("2.interval_90.inside", True), ("1.interval_90.inside", 3)):
            altered = deepcopy(template)
            self.replace_field(altered, path, value)
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "group-weighted"):
                e2e.scoring.check_means(altered)
        with self.assertRaisesRegex(ValueError, "three synthetic"):
            e2e.scoring.check_means(template[1:])
        if ("score",) in self.verbs:
            source = e2e.scoring.SOURCE.read_text(encoding="utf-8")
            rows = e2e.scoring.defects(source)
            self.assertEqual(len(rows), 26)
            with self.assertRaises(ValueError):
                e2e.scoring.defects(source.replace("const DEFECTS:", "const RENAMED:"))
            example = e2e.scoring.CLI / "tests/golden/score.example.json"
            request, response = map(json.loads, example.read_text(encoding="utf-8").splitlines())
            e2e.scoring.check_score(request["args"], response["payload"])
            for path, wrong in (("exposure.class", "blind"), ("seal.witness_status", "witnessed"),
                                ("seal.root_blake3", "b3:" + "a"*64), ("observations.groups", 4),
                                ("scores.1.forecast_blake3", response["payload"]["scores"][0]["forecast_blake3"]),
                                ("lowest_interval_90", ["model"]), ("asked_arm", "NULL-0")):
                bad = deepcopy(response["payload"])
                self.replace_field(bad, path, wrong)
                with self.subTest(path=path), self.assertRaises(ValueError):
                    e2e.scoring.check_score(request["args"], bad)

    def test_schema_coverage_matches_the_published_contract(self):
        common = e2e.CONTRACT["SCHEMA"]
        digests = e2e.source_digests({"shared": e2e.SCHEMA}, self.verbs)
        schemas = {}
        for path in self.verbs:
            case = Case("verb-schema", ("--schema", *path))
            result = subprocess.CompletedProcess(case.args, 0, e2e.SCHEMA.read_bytes(), b"")

            def assess():
                e2e.assess(case, result, case.args, self.verbs, self.later, schemas)

            if "verb_schemas" not in e2e.CONTRACT:
                assess()
                self.assertFalse(schemas)
                self.assertNotIn("verb_schemas", digests)
                continue
            self.assertIn("verb_schemas", digests)
            with self.assertRaisesRegex(ValueError, "missing per-verb"):
                assess()
            fragment = e2e.CONTRACT["verb_schemas"]()[path]
            paper = {"$schema": common["$schema"], "title": "fchem " + " ".join(path), "allOf": [common, fragment]}
            for changed in (dict(paper, allOf=[common]), dict(paper, title="fchem another")):
                result.stdout = e2e.encoded(changed) + b"\n"
                with self.assertRaisesRegex(ValueError, "published contract"):
                    assess()
            result.stdout = e2e.encoded(paper) + b"\n"
            assess()
            self.assertIn(path, schemas)

    def test_exits_and_refusal_codes_are_both_binding(self):
        ok = Case("verb", ("formula", "parse", "H2O"), claim="NoClaim")
        refusal = Case("verb", ("durability", "screen"), (2,), SERVICE)
        e2e.expect_result(ok, 0, None)
        e2e.expect_result(refusal, 2, SERVICE)
        for case, status, code in (
            (ok, 1, None), (ok, 0, SERVICE), (ok, False, None), (refusal, 0, None),
            (refusal, 0, SERVICE), (refusal, 1, SERVICE), (refusal, 2, None),
            (refusal, 2, "FCHEM-ID-MISSING-AXIS"), (refusal, 2, "FCHEM-SUB-INTERNAL"),
        ):
            with self.subTest(case=case, exit=status, code=code), self.assertRaises(ValueError):
                e2e.expect_result(case, status, code)

    def test_unknown_flags_stray_words_and_wrong_ledger_each_have_one_expected_refusal(self):
        refusals = [case for case in self.cases if case.group in ("bad-flag", "stray", "ledger")]
        self.assertEqual(len(refusals), 2 * len(self.verbs) + 1)
        for case in refusals:
            with self.subTest(args=case.args):
                status, = case.exits
                self.assertIn(status, (1, 2))
                if status == 1:
                    self.assertEqual(case.code, e2e.USAGE)
                else:
                    self.assertIn(case.code, e2e.PRIMARY_CODES)
                if "verb_schemas" in e2e.CONTRACT:
                    path = e2e.match(case.args, self.verbs)
                    fragment = e2e.CONTRACT["verb_schemas"]()[path]
                    self.assertIn(case.code, fragment["then"]["properties"]["refusal"]["properties"]["code"]["enum"])
                e2e.expect_result(case, status, case.code)
                with self.assertRaises(ValueError):
                    e2e.expect_result(case, 3 - status, case.code)
                with self.assertRaises(ValueError):
                    e2e.expect_result(case, status, SERVICE)

    def test_per_verb_schema_checks_are_offline_and_specific_to_the_command(self):
        common = e2e.CONTRACT["SCHEMA"]
        draft = common["$schema"]
        for bad in ({}, True, False, {"$schema": "http://json-schema.org/draft-04/schema#"}):
            with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, "Draft 2020-12"):
                e2e.verb_schema(bad)

        # Exercise the real FW-51 contract by local reference. The staged binary may still offer only FW-51.
        command = ["durability", "screen"]
        schema = {"$schema": draft, "$ref": common["$id"], "properties": {"command": {"const": command}}}
        if not (find_spec("jsonschema") and find_spec("referencing")):
            with self.assertRaisesRegex(ValueError, "require jsonschema"):
                e2e.verb_schema(schema)
            return

        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        row = next(r for r in bundle["golden"] if r["name"] == "durability_refusal")
        del row["name"]
        row["command"] = command
        validator = e2e.verb_schema(schema)
        validator(row, example=True)
        for changed in (dict(row, command=["network"]), dict(row, grants="invalid")):
            with self.assertRaisesRegex(ValueError, "schema for"):
                validator(changed, example=True)
        with self.assertRaisesRegex(ValueError, "also accepts"):
            e2e.verb_schema({"$schema": draft, "$ref": common["$id"]})(row, example=True)
        for bad in ({"type": "object"}, {"type": "unknown"}, {"$ref": "#/$defs/missing"},
                    {"$ref": "urn:fchem:unavailable"}):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                e2e.verb_schema({"$schema": draft, **bad})
        deferred = e2e.verb_schema(dict(schema, properties={"command": {"$ref": "urn:fchem:unavailable"}}))
        with self.assertRaisesRegex(ValueError, "unresolved"):
            deferred(row, example=True)

    def test_a_real_refusal_shape_and_failure_evidence(self):
        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        row = next(r for r in bundle["golden"] if r["name"] == "durability_refusal")
        del row["name"]
        case = next(c for c in self.cases if c.group == "verb" and c.code == SERVICE)
        args = e2e.command(case)
        row.update(provenance="annex:fchem", command=["durability", "screen"])
        row["replay_handle"]["argv"] = ["fchem", *args]
        raw = e2e.encoded(row) + b"\n"

        def assess(data, exit_code=2, stderr=b""):
            result = subprocess.CompletedProcess(args, exit_code, data, stderr)
            return e2e.assess(case, result, args, self.verbs, self.later, {})

        self.assertEqual(assess(raw), row)
        changed = dict(row, refusal=dict(row["refusal"], proposed=True))
        with self.assertRaisesRegex(ValueError, "proposal flag"):
            assess(e2e.encoded(changed) + b"\n")
        for wrong in (["fchem"], ["formula", "parse"], ["durability"]):
            with self.assertRaisesRegex(ValueError, "wrong verb"):
                assess(e2e.encoded(dict(row, command=wrong)) + b"\n")
        for data in (raw[:-1], raw * 2, raw.replace(b'"admitted":', b'"admitted":false,"admitted":'),
                     raw.replace(b'"wall_ms":1', b'"wall_ms":1e999'), raw.replace(b'"fchem",', b'"another",'),
                     raw.replace(b'"admitted":false', b'"admitted":true'),
                     raw.replace(b'"writes_to_chemdb":false', b'"writes_to_chemdb":true')):
            with self.assertRaises(ValueError):
                assess(data)
        with self.assertRaises(ValueError):
            assess(raw, 0)
        with self.assertRaises(ValueError):
            assess(raw, stderr=b"error")
        self.assertEqual(e2e.observed_code(raw), SERVICE)
        self.assertIsNone(e2e.observed_code(raw + raw))

    def test_global_errors_name_the_driver_instead_of_the_kernel(self):
        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        row = next(r for r in bundle["golden"] if r["name"] == "durability_refusal")
        del row["name"]
        row["provenance"] = "annex:fchem"
        for case in self.cases:
            if case.group != "budget" and not (case.group == "usage" and "--format" in case.args):
                continue
            args = e2e.command(case)
            row["replay_handle"]["argv"] = ["fchem", *args]
            row["refusal"].update(code=case.code, proposed=case.code not in e2e.PRIMARY_CODES)
            result = subprocess.CompletedProcess(args, case.exits[0], b"", b"")
            row["refusal"]["what"] = " ".join(case.prints)
            row["command"] = ["fchem"]
            result.stdout = e2e.encoded(row) + b"\n"
            self.assertEqual(e2e.assess(case, result, args, self.verbs, self.later, {}), row)
            row["command"] = ["formula", "parse"]
            result.stdout = e2e.encoded(row) + b"\n"
            with self.assertRaisesRegex(ValueError, "wrong verb"):
                e2e.assess(case, result, args, self.verbs, self.later, {})

    def test_repeats_preserve_physics_precision_and_input_hashes(self):
        case = Case("verb", ("journey", "run", "J-B-01"))
        raw = (b'{"budget_used":{"peak_rss_mib":8,"wall_ms":10,"limit_wall_s":60},'
               b'"payload":{"ratio":1.00000000000000001,"wall_ms":23,'
               b'"receipt":{"budget_used":{"wall_ms":5},"stages":[{"charged_ms":3,"value":9}]},'
               b'"log":[{"elapsed_ms":18,"ts":"now","run":"pid","inputs":{"receipt":"a","spec":"b"}}]}}')
        digest = e2e.stable_output(case, raw)
        other = (raw.replace(b":8,", b":15,").replace(b":10,", b":19,").replace(b":5}", b":16}")
                 .replace(b":3,", b":16,").replace(b'"a"', b'"c"').replace(b'"pid"', b'"pid2"'))
        self.assertEqual(digest, e2e.stable_output(case, other))
        for before, after in ((b"001,", b"002,"), (b":23,", b":21,"), (b":60}", b":61}"),
                              (b":9}", b":8}"), (b'"b"', b'"x"')):
            self.assertNotEqual(digest, e2e.stable_output(case, raw.replace(before, after)))

    @staticmethod
    def charged_run(extra=0):
        # Synthetic two-stage run. Rounding to ticks creates overlaps at the
        # retry and stage boundaries. CPU is additive, elapsed wall is not.
        attempts = []
        for stage, kind, outcome, span, cpu in (
                ("check", "first", "failed", [1, 4], 1),
                ("check", "retry", "completed", [3, 6], 1),
                ("decide", "first", "refused", [5, 7 + extra], 2 + extra)):
            attempts.append(dict(id=2 * (len(attempts) + 1), stage=stage, kind=kind, outcome=outcome,
                                 interval=span, cpu_ticks=cpu, cpu_estimated=False, basis="Observed",
                                 overrun_ticks=None, cores=1, charged_memory=256 << 20, memory_estimated=True,
                                 rss_peak_diag=42 + extra, processes=1, mechanism="cooperative"))
        charges = {}
        for name, unit, value, cap in (
                ("elapsed_wall", "ticks", 6 + extra, 60000), ("cpu_seconds", "cpu_ticks", 4 + extra, None),
                ("cpu_entitlement", "cores", 1, 2), ("cpu_bandwidth", "cpu_ticks", 0, None),
                ("threads", "threads", 1, 2), ("logical_partitions", "partitions", 0, None),
                ("processes", "processes", 1, None), ("kernel_tasks", "tasks", 3, None),
                ("charged_memory", "bytes", 256 << 20, 512 << 20), ("storage_bytes", "bytes", 0, None),
                ("campaign_budget", "units", 3, None)):
            cooperative = name in ("cpu_entitlement", "campaign_budget", "threads", "elapsed_wall")
            charges[name] = dict(unit=unit, value=value, estimated=value if name == "charged_memory" else 0,
                                 breach=None, cap=cap, period_ticks=None, diagnostic=name == "cpu_seconds",
                                 source="linux-proc-self" if name == "cpu_seconds" else "declared",
                                 enforcement="cooperative" if cooperative else "not-enforced")
        spec = "d" * 64
        contract = dict(lineage="b3:" + spec, tick_nanos=1_000_000,
                        caps=dict(wall_ticks=60000, cores=2, mem_bytes=512 << 20))
        resources = dict(contract=contract, charges=charges, attempts=attempts,
                         unmetered=["cpu_bandwidth", "logical_partitions", "storage_bytes"])
        budget = dict(wall_ms=6 + extra, attempts=3, retries_charged=True, total_wall_s=60)
        shared = dict(owner_crate="fchem-vv", claim_colour=None, admission_policy=None,
                      verdict=dict(colour="green"), consumed=[dict(crate="fchem-runtime")])
        stages = [dict(**shared, name="check", attempts=2, charged_ms=5, outcome=dict(kind="Evaluated")),
                  dict(**shared, name="decide", attempts=1, charged_ms=1 + extra,
                       outcome=dict(kind="Refused", code="FCHEM-DUR-SERVICE-LIFE"))]
        receipt = dict(spec_hash=spec, stages=stages, budget_used=budget, resources=resources, git_rev="b" * 40,
                       journey="J0-touch", profile=None, verdict=dict(colour="green", reasons=[]),
                       contexts=[dict(stage="check", context=contract["lineage"])], crates_exercised=["fchem-runtime"])
        lineage = contract["lineage"]
        event = dict(ts="2026-01-01T00:00:01Z", run="r1", bead="BD-064.02", crate="fchem-vv", git_rev=receipt["git_rev"],
                     budget=dict(wall_s=60, rss_mib=512, cores=2), elapsed_ms=1, grants=[], colour=None, policy=None)
        ends = dict(**event, journey=receipt["journey"], profile=None, outcome="Evaluated", refusal=None)
        lines = [dict(**ends, stage="spec-hash", inputs=dict(spec_hash=lineage))]
        for stage in stages:
            digest = e2e.b3(e2e.encoded(stage))
            lines.append(dict(**event, journey=receipt["journey"], stage=stage["name"], verdict="green",
                              attempts=stage["attempts"], outcome=stage["outcome"]["kind"],
                              refusal=stage["outcome"].get("code"), inputs=dict(spec_hash=lineage, stage_record=digest)))
            control = dict(**event, journey=None, journey_id=receipt["journey"], inputs=dict(stage_record=digest),
                           outcome="PASS", refusal=None)
            lines.append(dict(**control, stage="reach/" + stage["name"], consumed=1, counted=1))
            lines.append(dict(**control, stage="no-stub/" + stage["name"]))
        lines.append(dict(**ends, stage="receipt", verdict="green",
                          inputs=dict(spec_hash=lineage, receipt=e2e.b3(e2e.encoded(receipt)))))
        # stage_json exposes the decision and passport. Timing belongs only to the receipt.
        passport = dict(schema="fchem.passport.v1", provenance=lineage, domain="not-applicable", form=None,
                        policy=None, grants=[], guarantee=None, promote=[], value=None,
                        authority=dict(declared=None, admitted=None), blockers=["NoAdmissionPath{annex:fchem}"],
                        properties=dict(numerical="ExactValue", replay="cross-isa"),
                        selection="exploratory: selection not covered")
        summaries = [dict(name=stage["name"], owner=stage["owner_crate"], verdict="green",
                          outcome=stage["outcome"]["kind"], refusal=stage["outcome"].get("code"),
                          passport=passport if stage["name"] == "check" else None) for stage in stages]
        words = ["check: Evaluated", "decide: Refused (FCHEM-DUR-SERVICE-LIFE)"]
        payload = dict(schema="fchem.journey-run.v1", journey="J0-touch", profile=None, verdict="green",
                       reasons=[], summary=words, stages=summaries, receipt=receipt, ratchet={}, log=lines,
                       rights_as_of="2026-01-01", limitations=[], value=12)
        return dict(budget_used={}, payload=payload)

    @staticmethod
    def replace_field(parent, path, value):
        *parts, key = path.split(".")
        for part in parts:
            parent = parent[int(part)] if part.isdigit() else parent[part]
        parent[int(key) if key.isdigit() else key] = value

    def test_repeat_distinguishes_host_counters_from_resource_policy(self):
        case = Case("verb", ("journey", "run", "J0-touch"))

        def compare(row):
            return e2e.stable_output(case, e2e.encoded(row))

        base = self.charged_run()
        first = compare(base)
        self.assertEqual(first, compare(self.charged_run(5)))
        for path, value in (("value", 13), ("receipt.resources.contract.caps.cores", 3),
                            ("receipt.resources.charges.charged_memory.value", 255),
                            ("receipt.resources.attempts.0.rss_peak_diag", None),
                            ("receipt.resources.attempts.1.kind", "first"),
                            ("receipt.resources.attempts.2.outcome", "completed"),
                            ("receipt.resources.attempts.2.cpu_estimated", True)):
            other = deepcopy(base)
            self.replace_field(other["payload"], path, value)
            self.assertNotEqual(first, compare(other), path)

    def test_attempts_reconcile_before_the_repeat_mask(self):
        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        case = next(c for c in self.cases if c.group == "verb" and c.args[:2] == ("journey", "run"))
        args = e2e.command(case)

        def assess(payload, red=False):
            name = "durability_refusal" if red else "annex_screen_melting"
            row = deepcopy(next(r for r in bundle["golden"] if r["name"] == name))
            del row["name"]
            row.update(provenance="annex:fchem", command=["journey", "run"], payload=payload)
            row["replay_handle"]["argv"] = ["fchem", *args]
            if red:
                payload["verdict"] = payload["log"][-1]["verdict"] = "red"
                payload["reasons"] = ["decide: unexpected refusal"]
                payload["receipt"]["verdict"] = dict(colour="red", reasons=payload["reasons"])
                payload["log"][-1]["inputs"]["receipt"] = e2e.b3(e2e.encoded(payload["receipt"]))
                question = Case("red-refusal", case.args, (2,), SERVICE)
            else:
                question = case
                row["claim_class"] = "NoClaim"
                row["passport"]["authority"]["declared"] = None
            result = subprocess.CompletedProcess(args, question.exits[0], e2e.encoded(row) + b"\n", b"")
            self.assertEqual(e2e.assess(question, result, args, self.verbs, self.later, {}), row)

        base = self.charged_run()["payload"]
        for red in (False, True):
            assess(self.charged_run(5)["payload"], red)
            broken = deepcopy(base)
            del broken["receipt"]["resources"]
            with self.assertRaisesRegex(KeyError, "resources"):
                assess(broken, red)
            broken = deepcopy(base)
            broken["receipt"]["resources"]["charges"]["elapsed_wall"]["value"] += 1
            with self.assertRaisesRegex(ValueError, "totals"):
                assess(broken, red)
        for path, value in (
                ("contract.lineage", "b3:" + "a" * 64), ("contract.tick_nanos", 1),
                ("contract.caps.cores", 12), ("unmetered", []), ("charges", {}),
                ("charges.cpu_seconds.value", 5), ("charges.cpu_seconds.estimated", 1),
                ("charges.cpu_seconds.diagnostic", False), ("charges.cpu_seconds.source", "linux-cgroup2"),
                ("charges.processes.value", 2), ("charges.kernel_tasks.period_ticks", 100),
                ("charges.charged_memory.enforcement", "host-boundary"), ("charges.charged_memory.estimated", 0),
                ("charges.threads.estimated", 1), ("charges.cpu_entitlement.diagnostic", 0),
                ("attempts.1.memory_estimated", False), ("attempts.1.mechanism", "host-boundary"),
                ("charges.elapsed_wall.unit", "seconds"), ("charges.elapsed_wall.breach", 3),
                ("charges.elapsed_wall.cap", 66000), ("charges.campaign_budget.value", 2),
                ("charges.storage_bytes.value", 1), ("attempts.0.interval", [7, 4]),
                ("attempts.0.outcome", "completed"), ("attempts.0.overrun_ticks", 2),
                ("attempts.1.kind", "first"), ("attempts.1.stage", "decide"), ("attempts.1.id", 2),
                ("attempts.0.id", 0), ("attempts.2.id", 3),
                ("attempts.1.cpu_ticks", True), ("attempts.1.rss_peak_diag", -1),
                ("attempts.2.interval", [6, 8]), ("attempts.2.cpu_ticks", 2**64)):
            broken = deepcopy(base)
            self.replace_field(broken["receipt"]["resources"], path, value)
            with self.subTest(path=path), self.assertRaises(ValueError):
                assess(broken)

    def test_worker_reservation_is_separate_from_attempt_entitlements(self):
        receipt = self.charged_run()["payload"]["receipt"]
        resources = receipt["resources"]
        for attempt in resources["attempts"]:
            attempt["cores"] = 2
        resources["charges"]["cpu_entitlement"]["value"] = 2
        e2e.check_resources(receipt)
        for currency, wrong in (("cpu_entitlement", 1), ("threads", 2), ("kernel_tasks", 0)):
            altered = deepcopy(receipt)
            altered["resources"]["charges"][currency]["value"] = wrong
            with self.subTest(currency=currency), self.assertRaises(ValueError):
                e2e.check_resources(altered)

    def test_profile_reservations_are_charged_even_with_no_stage_attempts(self):
        receipt = self.charged_run()["payload"]["receipt"]
        for stage in receipt["stages"]:
            stage.update(attempts=0, charged_ms=0)
        receipt["budget_used"].update(attempts=0, wall_ms=0)
        resources = receipt["resources"]
        resources["attempts"] = []
        charges = resources["charges"]
        for name in ("elapsed_wall", "cpu_entitlement", "processes", "campaign_budget"):
            charges[name]["value"] = 0
        charges["cpu_seconds"].update(value=0, source="declared", diagnostic=False)
        charges["charged_memory"].update(value=1_114_112, estimated=1_114_112)
        e2e.check_resources(receipt)
        charges["charged_memory"].update(value=0, estimated=0)
        with self.assertRaisesRegex(ValueError, "totals"):
            e2e.check_resources(receipt)

    def test_estimated_cpu_is_cores_times_duration_per_attempt(self):
        receipt = self.charged_run()["payload"]["receipt"]
        resources = receipt["resources"]
        resources["attempts"][0].update(cpu_estimated=True, cpu_ticks=3)
        resources["charges"]["cpu_seconds"].update(value=6, estimated=3)
        e2e.check_resources(receipt)
        resources["attempts"][0]["cpu_ticks"] = 1
        resources["charges"]["cpu_seconds"].update(value=4, estimated=1)
        with self.assertRaisesRegex(ValueError, "CPU estimate"):
            e2e.check_resources(receipt)

    def test_cpu_without_proc_counts_the_entire_reserved_interval(self):
        def estimated_run(extra):
            row = self.charged_run(extra)
            receipt = row["payload"]["receipt"]
            resources = receipt["resources"]
            for attempt in resources["attempts"]:
                start, end = attempt["interval"]
                attempt.update(cpu_estimated=True, cpu_ticks=end - start, rss_peak_diag=None)
            total = sum(a["cpu_ticks"] for a in resources["attempts"])
            resources["charges"]["cpu_seconds"].update(value=total, estimated=total, source="declared", diagnostic=False)
            e2e.check_resources(receipt)
            row["payload"]["log"][-1]["inputs"]["receipt"] = e2e.b3(e2e.encoded(receipt))
            e2e.check_journey_log(receipt, row["payload"]["log"])
            return e2e.stable_output(Case("verb", ("journey", "run", "J0-touch")), e2e.encoded(row))

        self.assertEqual(estimated_run(0), estimated_run(7))

    def test_unlisted_journey_can_be_planted_from_a_read_only_export(self):
        base = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
        work = Path(tempfile.mkdtemp(prefix="journey export ", dir=base))
        source = work / "source"
        for name in ("chemdb", "chemreg", "inferred", "journeys"):
            (source / "data" / name).mkdir(parents=True)
        (source / "fchem-claims.json").write_text("{}")
        journeys = Path("data/journeys")
        network = journeys / "j-b-01-network"
        for name in (network, journeys / "j-b-02-coating-refusal"):
            (source / name).mkdir()
            spec = name / "journey.toml"
            (source / spec).write_bytes((e2e.ROOT / spec).read_bytes())
        for path in [*source.rglob("*"), source]:
            path.chmod(0o555 if path.is_dir() else 0o444)
        cases = list(e2e.journey_cases(work, root=source))
        self.assertEqual([c.args[2] for c in cases if c.group == "unlisted"], ["J-Z-99", "j-z-99-unlisted"])
        scratch = work / "dangling-ledger"
        unlisted = journeys / "j-z-99-unlisted"
        original = (e2e.ROOT / network / "journey.toml").read_bytes()
        self.assertEqual((scratch / unlisted / "journey.toml").read_bytes(),
                         original.replace(b'"J-B-01"', b'"J-Z-99"'))
        self.assertEqual((scratch / network / "journey.toml").read_bytes(), original)
        self.assertEqual((source / network / "journey.toml").read_bytes(), original)
        self.assertFalse((source / unlisted).exists())
        self.assertFalse(any(p.stat().st_mode & 0o222 for p in source.rglob("*")))

    def test_journey_result_and_passport_match_the_logged_receipt(self):
        base = self.charged_run()["payload"]
        e2e.check_journey_payload(base)
        for path, value in (("profile", "real-anchor"), ("journey", "J-B-02"), ("verdict", "red"),
                            ("reasons", ["unexpected"]), ("summary.1", "decide: Evaluated"),
                            ("stages.0.owner", "fchem-cli"), ("stages.1.outcome", "Absent"),
                            ("stages.1.refusal", None), ("stages.0.verdict", "red"),
                            ("stages.0.passport.authority.declared", "Estimated"),
                            ("stages.0.passport.provenance", "b3:" + "0" * 64)):
            payload = deepcopy(base)
            self.replace_field(payload, path, value)
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "journey"):
                e2e.check_journey_payload(payload)

    def test_journey_log_binds_the_unmasked_receipt(self):
        base = self.charged_run()["payload"]
        e2e.check_journey_log(base["receipt"], base["log"])
        for path, replacement in (("log.0.inputs.spec_hash", "b3:" + "0" * 64),
                                  ("log.1.stage", "decide"),
                                  ("log.2.stage", "no-stub/check"),
                                  ("log.7.stage", "spec-hash"),
                                  ("log.1.run", "r2"), ("log.1.attempts", 1), ("log.2.counted", True),
                                  ("log.4.refusal", None), ("log.6.outcome", "Unavailable"),
                                  ("log.7.verdict", "red"), ("log.7.profile", "real-anchor"),
                                  ("log.3.inputs.stage_record", "b3:" + "3" * 64),
                                  ("log.7.inputs.receipt", "b3:" + "1" * 64),
                                  ("receipt.resources.attempts.0.rss_peak_diag", 16384),
                                  ("log", base["log"][:-1])):
            broken = deepcopy(base)
            self.replace_field(broken, path, replacement)
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "journey log"):
                e2e.check_journey_log(broken["receipt"], broken["log"])

    def test_journey_parity_checks_both_receipts_before_masking(self):
        parity = runpy.run_path(str(e2e.ROOT / "docs/delivery/FW-76/journey_parity.py"))

        def example(extra=0):
            receipt = self.charged_run(extra)["payload"]["receipt"]
            receipt.update(journey="J-A-01", profile="known-answer", git_rev="b" * 40, optional=None)
            return receipt

        compare = parity["differences"]
        first, later = example(), example(5)
        self.assertEqual(compare([first], [later]), [])
        self.assertEqual(parity["digest"](first), parity["digest"](later))
        self.assertIsNone(parity["planted"]([first]))
        self.assertEqual((first, later), (example(), example(5)))
        self.assertTrue(compare([first, first], [first]))
        missing = example()
        del missing["optional"]
        self.assertTrue(compare([first], [missing]))
        for path, value in (("resources.charges.cpu_seconds.value", 999),
                            ("resources.attempts.0.overrun_ticks", 1),
                            ("budget_used.retries_charged", 1), ("stages.0.charged_ms", 999)):
            wrong = example()
            self.replace_field(wrong, path, value)
            with self.subTest(path=path):
                self.assertTrue(compare([wrong], [wrong]))
                self.assertTrue(compare([first], [wrong]))
        with self.assertRaisesRegex(ValueError, "duplicate JSON key"):
            parity["parse_json"]('{"attempts":1,"attempts":2}', "control")

    def test_archived_journey_digests(self):
        # Historical baselines lack BD-075.07 counters. They still exercise the
        # canonical digest computation and ordering of the three stage lines.
        covered = set()
        for stream in sorted((e2e.ROOT / "ledger/journeys").glob("*/*.jsonl")):
            receipt = json.loads(stream.with_suffix(".json").read_bytes())
            lines = [json.loads(line) for line in stream.read_bytes().splitlines()]
            e2e.check_journey_log(receipt, lines)
            covered.add(receipt["journey"])
        self.assertLessEqual({"J-A-01", "J-B-01", "J-B-02"}, covered)

    def test_input_reuse_compares_all_bytes(self):
        first = e2e.SEAL.read_bytes()
        second = first[:-1] + bytes([first[-1] ^ 1])
        digest = e2e.input_digest(first)
        self.assertEqual(digest, e2e.file_digest(e2e.SEAL))
        self.assertNotEqual(digest, e2e.input_digest(second))
        self.assertEqual(e2e.input_digest(second), e2e.b3(second))
        self.assertEqual(digest, e2e.input_digest(bytes(bytearray(first))))

    def test_log_fields_identify_the_step_and_its_real_outcome(self):
        case = Case("verb", ("durability", "screen"), (2,), SERVICE)
        argv = ["fchem", *case.args]
        ctx = dict(run="self-test", rev="a" * 40, inputs={}, verb="durability screen")
        self.assertEqual(e2e.b3(b""), "b3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262")
        for status, code, error in ((2, SERVICE, None), (0, None, "unexpected success")):
            proc = subprocess.CompletedProcess(argv, status, b"output", b"")
            record = None if error else {"inputs_blake3": "b3:" + "3" * 64, "git_rev": ctx["rev"] + "-dirty"}
            row = e2e.event(case, 3, argv, proc, 7, code, error, ctx, None, record)
            self.assertEqual(json.loads(e2e.encoded(row))["outcome"], "FAIL" if error else "PASS")
            self.assertEqual((row["elapsed_ms"], row["refusal"]), (7, code))
            self.assertEqual(row["inputs"]["argv"], e2e.b3(e2e.encoded(argv)))
            detail = row["detail"]
            if record:
                self.assertEqual(row["inputs"]["invocation"], record["inputs_blake3"])
                self.assertEqual(detail["binary_rev"], record["git_rev"])
            else:
                self.assertNotIn("invocation", row["inputs"])
                self.assertIsNone(detail["binary_rev"])
            self.assertEqual((detail["step"], detail["exit"], detail["expected_refusal"]), (3, status, SERVICE))
            self.assertEqual((detail["stdout"], detail["stderr"]), (e2e.b3(b"output"), e2e.b3(b"")))

    def test_first_session_and_comparison_evidence_identify_the_reviewed_inputs(self):
        digests = e2e.source_digests({}, self.verbs)
        self.assertEqual(digests["compare_oracle"], e2e.file_digest(e2e.session.DELIVERY / "FW-51/compare_oracle.py"))
        ctx = dict(run="self-test", rev="a" * 40, inputs=digests, verb="")
        selected = [c for c in self.cases if c.group in ("transcript", "shared-lots")]
        self.assertEqual(len(selected), 8)
        for i, case in enumerate(selected):
            argv = ["fchem", *e2e.command(case)]
            proc = subprocess.CompletedProcess(argv, 0, b"output", b"")
            row = e2e.event(case, i, argv, proc, 14, None, None, ctx, None)
            self.assertEqual(row["stage"], "first-session" if i < 6 else "staged-cli")
            self.assertEqual((row["bead"], row["detail"]["fw_bead"]), ("BD-107", "FW-51.09"))
            if case.group == "shared-lots":
                for side, file in zip("AB", argv[3:5]):
                    self.assertEqual(row["inputs"][f"compare_{argv[2]}_{side}"], e2e.file_digest(Path(file)))


if __name__ == "__main__":
    unittest.main()
