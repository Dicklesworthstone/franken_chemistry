"""Check statement drift against real claim rows, packs, declarations and test bodies."""
from copy import deepcopy
from functools import cache
import json
from pathlib import Path
import sys
import tomllib
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_statements as check


@cache
def read(path):
    return (check.ROOT / path).read_bytes().decode("utf-8")


class Statements(unittest.TestCase):
    def setUp(self):
        self.data = tomllib.loads(check.REGISTRY.read_text())
        self.rows = self.data["statement"]

    def test_current_rows_and_rendering(self):
        counts = check.validate(self.data, read)
        self.assertEqual(counts, dict(rows=5, families=4, definitions=6, verdicts=2))
        self.assertEqual(check.render(self.data).encode(), check.GUIDE.read_bytes())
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


if __name__ == "__main__":
    unittest.main()
