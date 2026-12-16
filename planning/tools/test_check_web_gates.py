"""Negative controls for the website gate runner, independent of an installed browser."""
import os
from pathlib import Path
from subprocess import CompletedProcess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_web_gates as gates


class WebGates(unittest.TestCase):
    def test_each_planted_violation_is_required_and_changes_real_bytes(self):
        volume = os.getenv("BUILD_SSD")
        site = Path(tempfile.mkdtemp(dir=Path(volume) / "scratch" if volume else None))
        (site / "assets").mkdir()
        (site / "assets/engine-abc.wasm").write_bytes(b"\0asm")
        (site / "index.html").write_bytes(b'<meta name="fchem-engine" content="/assets/engine-abc.wasm">'
                                         b'Try the Rust calculators in your browser.')
        (site / "404.html").write_bytes(b"<main>Page missing</main>")
        cases = gates.variants(site)
        self.assertEqual(set(cases), {"claims", "language", "priority", "module"})
        gates.validate_cases(site, cases)
        for name, (target, _) in cases.items():
            with self.subTest(gate=name):
                incomplete = cases.copy()
                incomplete.pop(name)
                with self.assertRaisesRegex(ValueError, "incomplete"):
                    gates.validate_cases(site, incomplete)
                unchanged = cases | {name: (target, (site / target).read_bytes())}
                with self.assertRaisesRegex(ValueError, "no change"):
                    gates.validate_cases(site, unchanged)

    def test_success_crash_and_source_excerpt_are_not_gate_rejections(self):
        for name, message in gates.GATES.items():
            with self.subTest(gate=name):
                gates.require_rejection(name, CompletedProcess([], 1, "", message))
                for code, text in [(0, message), (-9, message), (1, "unrelated exception"), (1, "33 | " + message)]:
                    with self.assertRaises(ValueError):
                        gates.require_rejection(name, CompletedProcess([], code, "", text))

    def test_missing_or_ambiguous_plant_site_is_an_error(self):
        for text in (b"", b"aa"):
            with self.assertRaisesRegex(ValueError, "expected one"):
                gates.replace_once(text, b"a", b"b")


if __name__ == "__main__":
    unittest.main()
