"""Negative controls for the website gate runner, independent of an installed browser."""
import os
import sys
import tempfile
import unittest
from pathlib import Path
from subprocess import CompletedProcess, TimeoutExpired
from unittest.mock import patch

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
                for code, text in [(0, message), (-9, message), (1, "unrelated exception"),
                                   (1, message[:-1]), (1, "33 | " + message)]:
                    with self.assertRaises(ValueError):
                        gates.require_rejection(name, CompletedProcess([], code, "", text))

    def test_full_diagnostic_is_retained_separately_and_never_reused(self):
        volume = os.getenv("BUILD_SSD")
        work = Path(tempfile.mkdtemp(dir=Path(volume) / "scratch" if volume else None))
        diagnostic = work / "language.stderr"
        message = "x" * 512 + "\n" + gates.GATES["language"] + " Inspect the preview.\n"
        code = "import sys; print('context'); sys.stderr.write(sys.argv[1]); sys.exit(1)"
        command = [sys.executable, "-IB", "-c", code, message]
        result = gates.run_check(command, os.environ, diagnostic)
        gates.require_rejection("language", result)
        self.assertEqual(result.stdout, "context\n")
        self.assertEqual(result.stderr, message)
        self.assertEqual(diagnostic.read_text(), message)
        with self.assertRaises(FileExistsError):
            gates.run_check(command, os.environ, diagnostic)

    def test_a_timeout_names_the_unfinished_site_and_cannot_count_as_a_rejection(self):
        volume = os.getenv("BUILD_SSD")
        work = Path(tempfile.mkdtemp(dir=Path(volume) / "scratch" if volume else None))
        command = ["bun", "src/check.ts"]
        for name in ["baseline", *gates.GATES]:
            log = work / f"{name}.stderr"
            with self.subTest(site=name), patch.object(gates.subprocess, "run", side_effect=TimeoutExpired(command, 30)):
                with self.assertRaisesRegex(ValueError, f"{name} site check exceeded 30 s") as failed:
                    gates.run_check(command, os.environ, log)
                self.assertIn(str(log), str(failed.exception))

    def test_missing_or_ambiguous_plant_site_is_an_error(self):
        for text in (b"", b"aa"):
            with self.assertRaisesRegex(ValueError, "expected one"):
                gates.replace_once(text, b"a", b"b")


if __name__ == "__main__":
    unittest.main()
