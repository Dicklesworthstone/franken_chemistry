"""Check statement drift against real claim rows, packs, declarations and test bodies."""
from copy import deepcopy
from functools import cache
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import tomllib
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_statements as check


@cache
def read(path):
    return (check.ROOT / path).read_bytes().decode("utf-8")


class Statements(unittest.TestCase):
    def setUp(self):
        self.data = tomllib.loads(check.REGISTRY.read_text())
        self.rows = self.data["statement"]

    def classes(self, data=None, source=read, trust=None):
        return check.evidence_classes(data or self.data, trust or tomllib.loads(check.TRUST.read_text()), source)

    def test_current_rows_and_rendering(self):
        counts = check.validate(self.data, read)
        self.assertEqual(counts, dict(rows=5, families=4, definitions=6, verdicts=2))
        classes = self.classes()
        self.assertEqual(check.render(self.data, classes).encode(), check.GUIDE.read_bytes())
        self.assertEqual(check.classes_json(classes).encode(), check.CLASSES.read_bytes())
        self.assertIn("0.061 g", self.rows["weighing-command-match"]["docs"])
        self.assertEqual(self.data["pack"]["ciaaw"]["k"], 5)
        self.assertEqual(self.data["pack"]["nuclides"]["k"], 6)

    def test_missing_counterexample_and_empty_test_list(self):
        row = self.rows["weighing-command-match"]
        for key in ("refused", "tests_refusing_weaker"):
            with self.subTest(key=key):
                data = deepcopy(self.data)
                del data["statement"]["weighing-command-match"][key]
                with self.assertRaisesRegex(ValueError, key):
                    check.validate(data, read)
        row["refused"] = "   "
        with self.assertRaisesRegex(ValueError, "missing refused"):
            check.validate(self.data, read)

    def test_missing_function_even_if_its_name_appears_in_prose(self):
        path = "crates/fchem-formulation/src/basis/weighed/command.rs"
        source = read(path).replace("pub fn match_command(", "pub fn changed_command(")
        source += '\n// pub fn match_command() {}\n/* pub fn match_command() {} */\n'
        source += 'const EXAMPLE: &str = r#"\npub fn match_command() {}\n"#;\n'
        with self.assertRaisesRegex(ValueError, "missing public Rust function .*match_command"):
            check.validate(self.data, lambda p: source if p == path else read(p))

    def test_a_lean_link_must_name_a_theorem_in_its_namespace(self):
        ref = self.rows["composition-closure"]["lean"][0]
        path, name = ref.split("::")
        short = name.rpartition(".")[2]
        renamed = read(path).replace(f"theorem {short} ", f"theorem {short}_old ")
        with self.assertRaisesRegex(ValueError, "missing Lean theorem"):
            check.validate(self.data, lambda p: renamed if p == path else read(p))
        for bad in (f"{path}::FChem.Elsewhere.{short}", f"crates/x/src/lib.rs::FChem.Simplex.{short}"):
            with self.subTest(bad=bad):
                data = deepcopy(self.data)
                data["statement"]["composition-closure"]["lean"] = [bad]
                with self.assertRaisesRegex(ValueError, "Lean"):
                    check.validate(data, read)

    def test_lean_evidence_is_listed_but_never_raises_a_rung(self):
        with_lean = self.classes()
        data = deepcopy(self.data)
        for row in data["statement"].values():
            row.pop("lean", None)
        without = self.classes(data)
        for key, row in self.rows.items():
            with self.subTest(key=key):
                self.assertEqual(with_lean[key]["rung"], without[key]["rung"])
                self.assertEqual(with_lean[key]["evidence"].get("lean"), sorted(row["lean"]) if "lean" in row else None)

    def test_the_audit_sentence_follows_the_review_record(self):
        refs = self.rows["composition-closure"]["lean"]
        self.assertIn("left no discrepancy open", check.lean_lines("composition-closure", refs)[0])
        mass = check.lean_lines("molar-mass-enclosure", self.rows["molar-mass-enclosure"]["lean"])[0]
        self.assertIn("molarMass_binary64", mass)
        self.assertIn("Later additions fall outside that review", mass)
        self.assertIn("still open", check.lean_lines("an-entry-the-review-never-saw", refs)[0])
        self.assertEqual(check.lean_lines("composition-closure", ()), [])

    def test_helper_and_ignored_test_cannot_protect_a_statement(self):
        ref = self.rows["kver-molar-mass"]["tests_refusing_weaker"][0]
        path, name = ref.split("::")
        token = "#[test]\nfn " + name
        self.assertIn(token, read(path))
        for attrs in ("", "#[ignore]\n#[test]\n", "#[test]\n#[ignore]\n"):
            with self.subTest(attrs=attrs):
                changed = read(path).replace(token, attrs + "fn " + name)
                with self.assertRaisesRegex(ValueError, "missing active"):
                    check.rust_reference(ref, lambda _: changed, test=True)

    def test_missing_family_and_reassigned_definition(self):
        row = self.rows.pop("kver-unit-conversion")
        with self.assertRaisesRegex(ValueError, "K-VER statements"):
            check.validate(self.data, read)
        self.rows["kver-unit-conversion"] = row
        row["definitions"], self.rows["kver-balance"]["definitions"] = (
            self.rows["kver-balance"]["definitions"], row["definitions"])
        with self.assertRaisesRegex(ValueError, "K-VER statements"):
            check.validate(self.data, read)

    def test_uncovered_row_and_unapproved_verdict(self):
        catalog = json.loads(read("fchem-claims.json"))
        extra = dict(next(r for r in catalog["rows"] if r["declared_color"] == "verified-enclosure"))
        catalog["rows"].append(extra)
        for qoi, problem in (("extra", "registry rows"), ("weighing-command-match", "owner default")):
            extra["qoi"] = qoi
            with self.subTest(qoi=qoi), self.assertRaisesRegex(ValueError, problem):
                check.validate(self.data, lambda p: json.dumps(catalog) if p == "fchem-claims.json" else read(p))

    def test_wrong_coverage_constant_and_changed_pack(self):
        for key, value, field in (("k", 1, "coverage"), ("value", "1", "M_u")):
            data = deepcopy(self.data)
            data["pack"]["ciaaw"][key] = value
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, field):
                check.validate(data, read)
        for pack in self.data["pack"].values():
            with self.subTest(pack=pack["path"]), self.assertRaisesRegex(ValueError, "BLAKE3 mismatch"):
                check.validate(self.data, lambda p: read(p) + ("\n" if p == pack["path"] else ""))

    def test_every_statement_has_a_computed_class(self):
        rungs = {key: c["rung"] for key, c in self.classes().items()}
        self.assertEqual(rungs.keys(), self.rows.keys())
        self.assertEqual(rungs["molar-mass-enclosure"], "independent")
        self.assertEqual(rungs["weighing-command-match"], "consistency")
        self.assertEqual({rungs[k] for k in self.rows if k.startswith("kver-")}, {"certified"})

    def test_removing_the_second_checker_tests_drops_the_class(self):
        # Two tests compare the engine with fchem-xcheck: the sampled differential (FW-58.03) and the
        # exhaustive sweep (FW-64.03). Either one keeps the class. Losing both drops it.
        paths = ("crates/fchem-formula/tests/xcheck_differential.rs",
                 "crates/fchem-formula/tests/xcheck_exhaustive.rs")
        for edit in (lambda p: read(p).replace("#[test]", ""),
                     lambda p: read(p).replace("fchem_xcheck::", "fchem_other::")):
            for path in paths:
                self.assertNotEqual(edit(path), read(path))
                classes = self.classes(source=lambda p, path=path: edit(p) if p == path else read(p))
                self.assertEqual(classes["molar-mass-enclosure"]["rung"], "independent")
                self.assertNotIn(path, " ".join(classes["molar-mass-enclosure"]["evidence"]["independent"]))
            classes = self.classes(source=lambda p: edit(p) if p in paths else read(p))
            self.assertEqual(classes["molar-mass-enclosure"]["rung"], "certified")
            self.assertNotIn("independent", classes["molar-mass-enclosure"]["evidence"])
            self.assertNotIn("independent", classes["standard-atomic-weight-interval"]["evidence"])

    def test_a_checker_that_shares_code_is_not_independent(self):
        manifest = "crates/fchem-xcheck/Cargo.toml"
        shared = read(manifest).replace("[dependencies]\n", '[dependencies]\nfchem-elements.workspace = true\n')
        self.assertNotEqual(shared, read(manifest))
        classes = self.classes(source=lambda p: shared if p == manifest else read(p))
        self.assertEqual(classes["molar-mass-enclosure"]["rung"], "certified")
        self.assertEqual(classes["standard-atomic-weight-interval"]["rung"], "consistency")

    def test_every_dependency_table_can_end_independence(self):
        for table in ("[dependencies]", "[build-dependencies]", '[target."cfg(unix)".dependencies]', '[target.x.build-dependencies]'):
            for line in ("shared.workspace = true", 'shared = "1"', 'alias = { package = "shared", path = "../shared" }'):
                with self.subTest(table=table, line=line):
                    self.assertEqual(check.shipped_dependencies(tomllib.loads(f"{table}\n{line}\n")), {"shared"})
        self.assertEqual(check.shipped_dependencies(tomllib.loads('[dev-dependencies]\nshared = "1"\n')), set())
        manifest = "crates/fchem-xcheck/Cargo.toml"
        extra = '\n[target."cfg(unix)".dependencies]\nfchem-elements = { path = "../fchem-elements" }\n'
        classes = self.classes(source=lambda p: read(p) + (extra if p == manifest else ""))
        self.assertEqual(classes["molar-mass-enclosure"]["rung"], "certified")

    def test_removing_an_outward_rounding_check_drops_certified(self):
        trust = tomllib.loads(check.TRUST.read_text())
        ref = trust["component"]["fs-ivl"]["checks"][0]
        path, name = ref.split("::")
        source = lambda p: read(p).replace("#[test]\nfn " + name, "fn " + name) if p == path else read(p)
        self.assertEqual(self.classes(source=source)["kver-balance"]["rung"], "consistency")
        trust["uses"]["kver-balance"].remove("fs-ivl")
        self.assertEqual(self.classes(trust=trust)["kver-balance"]["rung"], "consistency")

    def test_a_class_rises_only_with_a_new_test(self):
        paths = ("crates/fchem-formula/tests/xcheck_differential.rs", "crates/fchem-formula/tests/xcheck_exhaustive.rs")
        now, key = self.classes(), "molar-mass-enclosure"
        lower = deepcopy(now)
        lower[key]["rung"] = "certified"

        def refused(before, read_before, after=now, read_after=read):
            with self.assertRaisesRegex(ValueError, f"{key} rose from .* with no new test behind it"):
                check.rises_have_evidence(after, read_after, [("planted", before, read_before)])

        # The same tests stood behind the lower class: only the rule, the registry or a manifest changed.
        refused(lower, read)
        # Switching the only new test off removes the evidence again.
        without = lambda p: read(p).replace("#[test]", "") if p in paths else read(p)
        ignored = lambda p: read(p).replace("#[test]", "#[test]\n#[ignore]") if p in paths else read(p)
        refused(lower, without, read_after=ignored)
        # Honest: the second-checker tests arrive with the rise.
        moves = check.rises_have_evidence(now, read, [("planted", lower, without)])
        self.assertEqual(len(moves), 1)
        self.assertIn(f"{key}: certified -> independent since planted, new crates/fchem-formula/tests/xcheck_", moves[0])

        def absent(p):
            if p in paths:
                raise OSError(p)
            return read(p)
        self.assertEqual(moves, check.rises_have_evidence(now, read, [("planted", lower, absent)]))
        # An unsupported rise is refused against any earlier version, not only the last one.
        with self.assertRaisesRegex(ValueError, "since older"):
            check.rises_have_evidence(now, read, [("newer", now, read), ("older", lower, read)])

    def test_a_trust_record_edit_is_not_new_evidence(self):
        trust, key = tomllib.loads(check.TRUST.read_text()), "weighing-command-match"
        trust["uses"][key].append("fs-ivl")
        data = deepcopy(self.data)
        data["statement"][key]["rust_fns"] = data["statement"]["molar-mass-enclosure"]["rust_fns"]
        raised = self.classes(data=data, trust=trust)
        self.assertGreater(check.RUNGS.index(raised[key]["rung"]), 0)
        with self.assertRaisesRegex(ValueError, f"{key} rose"):
            check.rises_have_evidence(raised, read, [("planted", self.classes(), read)])

    def test_a_fall_is_reported_and_the_real_history_passes(self):
        now, key = self.classes(), "molar-mass-enclosure"
        higher, lower = deepcopy(now), deepcopy(now)
        lower[key]["rung"] = "consistency"
        self.assertEqual(check.rises_have_evidence(lower, read, [("planted", higher, read)]),
                         [f"{key}: independent -> consistency since planted"])
        earlier = list(check.earlier_classes())
        self.assertGreaterEqual(len(earlier), 4)
        check.rises_have_evidence(now, read, earlier)

    def test_an_export_still_has_its_history(self):
        # The merge lane runs in an export without `.git`, and the class check used to skip itself there.
        with TemporaryDirectory() as tmp, mock.patch.object(check, "ROOT", Path(tmp)), mock.patch.dict(os.environ):
            os.environ.pop("GIT_DIR", None)
            self.assertFalse(check.has_history())
            os.environ["GIT_DIR"] = "git-input"
            self.assertTrue(check.has_history())

    def test_a_hand_written_class_is_refused(self):
        for field in ("class", "evidence_class", "strength"):
            data = deepcopy(self.data)
            data["statement"]["weighing-command-match"][field] = "independent"
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "classes are computed"):
                check.validate(data, read)

    def test_composite_claim_takes_weakest_link_and_planted_weak_dep_lowers_class(self):
        classes = self.classes()
        claim_map = json.loads(check.CLAIM_STATEMENTS.read_text(encoding="utf-8"))
        composites = check.composite_classes(claim_map, classes)
        self.assertEqual(composites["wall"]["rung"], "independent")
        self.assertEqual(composites["wall"]["weakest"], ["molar-mass-enclosure", "standard-atomic-weight-interval"])
        self.assertEqual(composites["molecules"]["rung"], "certified")
        self.assertEqual(composites["molecules"]["weakest"], ["kver-unit-conversion"])
        self.assertEqual(composites["try"]["rung"], "certified")
        self.assertEqual(composites["try"]["weakest"], ["kver-balance", "kver-molar-mass"])
        self.assertEqual(composites["rigor"]["rung"], "consistency")
        self.assertEqual(composites["rigor"]["weakest"], ["weighing-command-match"])
        self.assertEqual(composites["compiler"]["rung"], "consistency")
        self.assertEqual(
            composites["compiler"]["weakest"],
            ["active-hydrogen-equivalents", "commanded-isocyanate-index", "composition-closure", "pcm-capsule-feed-mass-fraction"],
        )

        # Planted weak dependency: adding a `consistency` statement to an `independent` claim lowers it.
        planted = check.composite_class([*claim_map["wall"], "weighing-command-match"], classes)
        self.assertEqual(planted["rung"], "consistency")
        self.assertEqual(planted["weakest"], ["weighing-command-match"])

        # Planted weakening of an existing dependency lowers every composite that rests on it.
        lowered_classes = deepcopy(classes)
        lowered_classes["kver-balance"]["rung"] = "consistency"
        lowered = check.composite_classes(claim_map, lowered_classes)
        self.assertEqual(lowered["balance"]["rung"], "consistency")
        self.assertEqual(lowered["try"]["rung"], "consistency")
        self.assertEqual(lowered["try"]["weakest"], ["kver-balance"])

        # Empty, duplicate, or unknown statement lists fail closed.
        for bad in ([], ["unknown-statement"], ["kver-balance", "kver-balance"]):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                check.composite_class(bad, classes)


if __name__ == "__main__":
    unittest.main()
