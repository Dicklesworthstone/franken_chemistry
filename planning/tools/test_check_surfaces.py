"""Check that the surface inventory lists every shipped public function and invents no orphan (FW-68.03)."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_surfaces as check

LIB = "crates/fchem-demo/src/lib.rs"


class Surfaces(unittest.TestCase):
    def listed(self, source):
        """The public functions listed for one source, as (name, line)."""
        surfaces, _ = check.classify({LIB: source, "registries/claim_statements.toml": ""})
        return [(s["name"], int(s["where"].rsplit(":", 1)[1])) for s in surfaces if s["group"] == "pub fn"]

    def test_planted_cases(self):
        self.assertEqual(check.self_test(), {})

    def test_code_after_a_test_item_is_listed(self):
        for item in ("#[cfg(test)]\nmod tests;", "#[cfg(test)]\nuse a::{b, c};", "#[cfg(all(test, unix))]\nfn t() { if x { y(); } }",
                     '#[cfg(test)]\nconst S: &str = "}";', "#[cfg(test)]\nconst C: char = '{';"):
            with self.subTest(item=item):
                lines = item.count("\n") + 2
                self.assertEqual(self.listed(item + "\npub fn shipped() {}\n"), [("shipped", lines)])

    def test_a_test_field_does_not_hide_what_follows(self):
        source = "pub struct S {\n    #[cfg(test)]\n    seen: u8,\n}\npub fn shipped() {}\n"
        self.assertEqual(self.listed(source), [("shipped", 5)])

    def test_qualifiers_attributes_and_repeated_names(self):
        source = ("#[must_use] pub const fn new() {}\npub async fn new() {}\npub unsafe extern \"C\" fn raw() {}\n"
                  "pub(crate) fn inner() {}\n// pub fn commented() {}\nconst G: &str = \"pub fn generated() {}\";\n")
        self.assertEqual(self.listed(source), [("new", 1), ("new", 2), ("raw", 3)])

    def test_a_test_item_is_not_shipped(self):
        self.assertEqual(self.listed("#[cfg(test)]\nmod tests { pub fn helper() {} }\npub fn shipped() {}\n"), [("shipped", 3)])

    def test_the_staged_program_is_read(self):
        kinds = {path: kind for path, kind, _ in check.regions(check.load(check.ROOT)) if path.startswith("annex/")}
        self.assertEqual(kinds.get("annex/fchem-cli/src/main.rs"), "cli")
        self.assertEqual(kinds.get("annex/fchem-cli/tests/catalog.rs"), "test")


if __name__ == "__main__":
    unittest.main()
