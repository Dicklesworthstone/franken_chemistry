"""Planted dependency mistakes against the real claims, checked-in locks and test tree."""
from copy import deepcopy
from functools import cache
from pathlib import Path
import sys
import tomllib
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_trust_model as trust


@cache
def read(name):
    return (trust.ROOT / name).read_bytes().decode("utf-8")


class TrustModel(unittest.TestCase):
    def setUp(self):
        self.model = tomllib.loads(trust.REGISTRY.read_text())
        self.data = tomllib.loads(trust.statements.REGISTRY.read_text())

    def test_all_dependencies_are_visible_in_the_checked_guide(self):
        stats = trust.validate(self.model, self.data, read)
        self.assertEqual(stats["statements"], len(self.data["statement"]))
        guide = trust.render(self.model, self.data)
        self.assertEqual(guide.encode(), trust.GUIDE.read_bytes())
        for item in self.model["component"].values():
            self.assertIn(item["shared"], guide)
            self.assertIn(item["residual"], guide)
        self.assertIn("same molar mass code", guide)
        self.assertIn(self.data["pack"]["ciaaw"]["blake3"], guide)
        self.assertIn(self.data["pack"]["ciaaw"]["uncertainty"], guide)

    def test_missing_or_extra_statement_is_rejected(self):
        item = self.model["uses"].pop("kver-molar-mass")
        with self.assertRaisesRegex(ValueError, "statement ids"):
            trust.validate(self.model, self.data, read)
        self.model["uses"]["renamed"] = item
        with self.assertRaisesRegex(ValueError, "statement ids"):
            trust.validate(self.model, self.data, read)

    def test_unknown_gate_or_nonexistent_rust_test_is_rejected(self):
        item = self.model["component"]["mass"]
        for missing, reason in (("G-ID-999999", "unknown gate"),
                                ("crates/fchem-admit/tests/kver.rs::absent_test", "missing active")):
            item["checks"] = [missing]
            with self.subTest(ref=missing), self.assertRaisesRegex(ValueError, reason):
                trust.validate(self.model, self.data, read)

    def test_gate_reference_disappearing_from_register_is_rejected(self):
        original = read(trust.GATES)
        commented = original.replace("G-ID-92 ", "# G-ID-92 ")
        with self.assertRaisesRegex(ValueError, "unknown gate G-ID-92"):
            trust.validate(self.model, self.data, lambda p: commented if p == trust.GATES else read(p))

    def test_each_dependency_needs_real_checks_or_a_reason(self):
        for replacement in ({}, {"trusted": "  "}, {"checks": []}, {"checks": ["G-ID-92"] * 2},
                            {"checks": ["G-ID-92"], "trusted": "assumed"}):
            model = deepcopy(self.model)
            item = model["component"]["compiler"]
            del item["trusted"]
            item.update(replacement)
            with self.subTest(item=replacement), self.assertRaisesRegex(ValueError, "compiler"):
                trust.validate(model, self.data, read)

    def test_undefined_component_and_missing_admission_are_rejected(self):
        deps = self.model["uses"]["kver-molar-mass"]
        deps.append("untraceable")
        with self.assertRaisesRegex(ValueError, "unknown or unused"):
            trust.validate(self.model, self.data, read)
        deps.remove("admission")
        with self.assertRaisesRegex(ValueError, "missing admission"):
            trust.validate(self.model, self.data, read)

    def test_lock_copied_from_the_root_is_rejected_even_when_pins_match(self):
        with self.assertRaisesRegex(ValueError, "missing or stale bridge package"):
            trust.check_pins(self.model, lambda p: read("Cargo.lock" if p == "web/wasm/Cargo.lock" else p))

    def test_toolchain_and_both_dependency_locks_are_checked(self):
        for path, field in (("rust-toolchain.toml", "toolchain"), ("Cargo.lock", "frankensim"),
                            ("web/wasm/Cargo.lock", "frankensim"), (trust.BRIDGE, "frankensim")):
            altered = read(path).replace(self.model[field], "0" * 40)
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "toolchain|pin"):
                trust.check_pins(self.model, lambda p: altered if p == path else read(p))


if __name__ == "__main__":
    unittest.main()
