"""Exercise the real §29.6 inventory with in-memory catalogue and emitter changes."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_negative_verdicts as check


class NegativeVerdicts(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = check.PLAN.read_text()
        cls.guide = check.GUIDE.read_text()
        cls.crates, cls.probes = check.sources(set())
        cls.issues = {json.loads(line)["id"] for line in check.BEADS.read_text().splitlines() if line.strip()}

    def audit(self, **changes):
        inputs = dict(plan=self.plan, guide=self.guide, crates=self.crates, probes=self.probes,
                      issues=self.issues, files=set())
        return check.audit(**(inputs | changes))

    def test_live_decisions_and_aliases(self):
        tables = self.audit()
        self.assertEqual(tables["Aliases"]["FCHEM-REF-402"], "FCHEM-DUR-SERVICE-LIFE")
        self.assertEqual(tables["Aliases"]["FCHEM-RUNG-STATE-REQUIRED"], "FCHEM-ID-STATE-REQUIRED")
        self.assertEqual(tables["Catalogue"]["FCHEM-GYM-TASK-UNSATISFIABLE"], "a")
        self.assertEqual(tables["Catalogue"]["FCHEM-GYM-FEASIBILITY-UNWITNESSED"], "c")
        paths = tables["Decisions"]
        self.assertEqual(paths["crates/fchem-formulation/src/basis/weighed/check.rs#check_command"], "a")
        self.assertEqual(paths["crates/fchem-polymer/src/ambiguity/linear.rs#vertices"], "b")
        melt = "docs/delivery/BD-554/melt_window.py#"
        self.assertEqual(paths[melt + "equilibrium"], "c")
        self.assertEqual(paths[melt + "optimize"], "b")
        self.assertEqual(paths[melt + "check_certificate"], "a")
        for decision in ("scan_mix", "solve_binary_lle", "compile_and_run_dft_pathway", "check_observability",
                         "match_smarts"):
            self.assertTrue(any(name.endswith("#" + decision) for name in paths), decision)

    def test_nested_experiment_selectors_are_scanned(self):
        files = set()
        check.sources(files)
        nested = "probes/r003-thermochem/crates/fchem-oed-probe/src/eig.rs"
        self.assertIn(check.ROOT / nested, files)
        paths = self.audit()["Decisions"]
        self.assertEqual(paths[nested + "#completion_cost"], "b")
        self.assertIn(nested + "#select_continuous_experiment_bo", paths)

    def test_unlisted_emitter_and_probe_cannot_escape_into_crate(self):
        path = check.ROOT / "crates/fchem-claim/src/refusal.rs"
        for code in ("FCHEM-CLM-NEW-REFUSAL", "FCHEM-GEOM-OPT"):
            text = path.read_text() + f'\npub const PLANTED: &str = "{code}";\n'
            with self.subTest(code=code), self.assertRaisesRegex(ValueError, code):
                self.audit(crates=self.crates | check.rust_codes(text))
        self.assertEqual(check.rust_codes('r#"failure FCHEM-NUM-OVERFLOW: aborted"#'),
                         {"FCHEM-NUM-OVERFLOW"})

    def test_new_grouped_entry_and_missing_existing_entry(self):
        plan = self.plan.replace("FCHEM-NUM-OVERFLOW · -NONFINITE",
                                 "FCHEM-NUM-OVERFLOW · -NONFINITE · -NEW-ERROR", 1)
        with self.assertRaisesRegex(ValueError, "FCHEM-NUM-NEW-ERROR"):
            self.audit(plan=plan)
        with self.assertRaisesRegex(ValueError, "FCHEM-NUM-OVERFLOW"):
            self.audit(guide=self.guide.replace("FCHEM-NUM-OVERFLOW ", "", 1))
        with self.assertRaisesRegex(ValueError, "FCHEM-PHASE-NEW-ERROR"):
            self.audit(probes=self.probes | {"FCHEM-PHASE-NEW-ERROR"})

    def test_cross_area_shorthand_and_alias_retargeting(self):
        sample = """### 29.6 Refusal catalogue
| FCHEM-ABC-ONE [123] · FCHEM-X-TWO · -THREE [456] | reason | repair |
### 29.7 Replay"""
        codes, aliases = check.catalogue(sample)
        self.assertEqual(codes, {"FCHEM-ABC-ONE", "FCHEM-X-TWO", "FCHEM-X-THREE"})
        self.assertEqual(aliases["FCHEM-REF-456"], "FCHEM-X-THREE")
        with self.assertRaisesRegex(ValueError, "duplicate"):
            check.catalogue(sample.replace("[456]", "[123]"))
        with self.assertRaisesRegex(ValueError, "wrong alias target"):
            self.audit(guide=self.guide.replace("FCHEM-REF-402 | FCHEM-DUR-SERVICE-LIFE",
                                                "FCHEM-REF-402 | FCHEM-DUR-MECHANISM-CHANGE"))

    def test_unresolved_search_needs_a_real_issue_and_a_live_function(self):
        # Exercise a missing issue even after every real gap has closed.
        guide = self.guide.replace("| c | docs/delivery/BD-554/melt_window.py#equilibrium |",
                                   "| d | docs/delivery/BD-554/melt_window.py#equilibrium | fc-missing-issue", 1)
        with self.assertRaisesRegex(ValueError, "missing issue"):
            self.audit(guide=guide)
        with self.assertRaisesRegex(ValueError, "missing .*#removed_method"):
            self.audit(guide=self.guide.replace("#vertices ", "#removed_method ", 1))


if __name__ == "__main__":
    unittest.main()
