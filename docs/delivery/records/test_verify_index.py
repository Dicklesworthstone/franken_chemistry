"""Exercise the same workspace inputs as xtask/tests/bd_063_exec_inputs.rs."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import verify_index as verifier

ROOT = Path(__file__).resolve().parents[3]


class CompiledInputs(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.declarations = verifier.parse_gate_inputs(ROOT / verifier.GATE_INPUTS_PATH)

    def test_every_declared_gate_covers_compiled_inputs(self):
        # xtask's check_color message mentions include! in prose. Treating the
        # following Rust code as a filename used to abort the entire replay.
        self.assertIn("G-VV-CGR-08", self.declarations)
        for gate, decl in self.declarations.items():
            with self.subTest(gate=gate):
                self.assertEqual(verifier.undeclared_build_inputs(ROOT, decl), set())

    def test_omitted_crates_and_embedded_files_block_reuse(self):
        for gate, dropped in (
            ("G-VV-CG0-04", "crates/fchem-molgraph/"),
            ("G-VV-CG0-01", "crates/fchem-xcheck/"),
            ("G-VV-CG1-02", "data/chemreg/phase_vocabulary.toml"),
            ("G-VV-CGR-08", "registries/schedule.toml"),
            ("G-VV-CGR-08", "xtask/"),
        ):
            with self.subTest(gate=gate, dropped=dropped):
                decl = self.declarations[gate]
                inputs = [(role, path) for role, path in decl["inputs"] if path != dropped]
                self.assertLess(len(inputs), len(decl["inputs"]))
                if dropped == "xtask/":
                    # Naming only the checker still omits the package that builds it.
                    inputs.append(("source", "xtask/src/ratchet/"))
                missing = verifier.undeclared_build_inputs(ROOT, {**decl, "inputs": inputs})
                self.assertIn(dropped, missing)


if __name__ == "__main__":
    unittest.main()
