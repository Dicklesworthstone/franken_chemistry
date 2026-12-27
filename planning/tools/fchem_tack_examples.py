"""FW-82.03. Challenge the built `probe_tack` and `coating_crossing` examples against the exact tack oracle.

Build and check both examples in the same environment.
  cargo build -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-durability --example probe_tack --example coating_crossing
  python3 -IB planning/tools/fchem_tack_examples.py

Set FCHEM_TACK_EXAMPLES_DIR to select an examples directory. Otherwise the runner uses
`${CARGO_TARGET_DIR:-annex/target}/debug/examples`. Both programs must be present there.
The separate offline suite in test_fchem_tack_cases.py runs without either program.
"""
from fractions import Fraction as F
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fchem_tack_cases as tack
from fchem_case_log import CaseLog
from fchem_tack_cases import STRESS, WORK, happens, read_panel, read_trace, swap

REQUIRED_PROGRAMS = ("probe_tack", "coating_crossing")
BUILD_HINT = (
    "cargo build -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-durability "
    "--example probe_tack --example coating_crossing"
)
EVENTS = ("first", "terminal", "persistent")
LOG = CaseLog("FCHEM_TACK_LOG", "tack-examples", "FW-82.03", {
    "single": tack.SINGLE, "schedule": tack.PLAN, **{path.stem: path for path in tack.TRACES}, "law": tack.LAW,
    "checker": Path(tack.__file__), "tests": Path(__file__)})
note = LOG.note


def tearDownModule():
    if LOG.lines:
        LOG.write()


def text_of(values):
    return [str(value) for value in values]


def joint_law(first, second):
    """Everything that two visits with these chances of failure allow, as (lowest, highest) for each event."""
    both = max(F(0), first + second - 1), min(first, second)
    return (first + second - both[1], first + second - both[0]), (second, second), both


def require_programs(directory=None, env=None):
    """Bind both programs to the selected build before running them in a temporary working directory."""
    if directory is None:
        environ = os.environ if env is None else env
        override = environ.get("FCHEM_TACK_EXAMPLES_DIR", "").strip()
        target = environ.get("CARGO_TARGET_DIR", "").strip() or tack.ROOT / "annex/target"
        directory = override or Path(target) / "debug/examples"
    # A stale build in annex/target must never stand in for a missing custom build.
    folder = Path(directory).resolve()
    programs = {name: folder / name for name in REQUIRED_PROGRAMS}
    missing = [name for name, path in programs.items() if not path.is_file()]
    if missing:
        raise FileNotFoundError(
            f"missing built example binaries ({', '.join(missing)}) in {folder}. Build them first with {BUILD_HINT}"
        )
    return programs


class Examples(unittest.TestCase):
    """`probe_tack` and `coating_crossing` read the same documents through the library, without fchem."""

    @classmethod
    def setUpClass(cls):
        cls.programs = require_programs()
        LOG.files.update(cls.programs)

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.dir = Path(folder.name)

    def ask(self, program, *args):
        ran = subprocess.run([self.programs[program], *args], cwd=self.dir, env={"HOME": str(self.dir)},
                             capture_output=True, timeout=60)
        return ran.returncode, json.loads(ran.stdout)

    def test_every_trace(self):
        questions = list(tack.trace_questions())
        self.assertLessEqual(tack.ONLY_FCHEM, {name for name, *_ in questions})
        for name, text, code_exit, code, _ in questions:
            if name in tack.ONLY_FCHEM:
                code_exit, code = 0, ""
            status, record = self.ask("probe_tack", tack.save(self.dir / f"{name}.tack", text))
            self.assertEqual((status != 0, record.get("refusal", "")), (code_exit != 0, code), name)
            if code:
                continue
            trace = read_trace(text)
            work, exact = record["probe_tack_work_j_m2"], trace.at()
            self.assertEqual(F(record["probe_tack_max_stress_pa"]), exact[STRESS], name)
            self.assertEqual(isinstance(work, list), tack.too_long(trace.samples), name)
            low, high = map(F, work if isinstance(work, list) else (work, work))
            self.assertTrue(low <= exact[WORK] <= high and high - low < F(1, 10**6), name)
            self.assertEqual("rounded outwards" in record.get("work_rounding", ""), trace.rounded_work(), name)
            bounds = record["calibration_support"]
            self.assertEqual(bounds is None, trace.box is None, name)
            if bounds:
                self.assertEqual(tuple(map(F, bounds["max_stress_pa"])), trace.range(STRESS), name)
                limits, rounded = trace.calibrated_work()
                self.assertEqual(tuple(map(F, bounds["work_j_m2"])), limits, name)
                self.assertIs(bounds.get("work_rounded", False), rounded, name)
            note(f"probe_tack {name}", "the exact values", "the exact values", True)

    def test_every_panel(self):
        for name, plan, traces, code_exit, code, _ in tack.panel_questions():
            status, record = self.ask("coating_crossing", "tack-panel", *tack.panel_files(self.dir / name, plan, traces))
            self.assertEqual((status != 0, record.get("refusal", "")), (code_exit != 0, code), name)
            if code:
                continue
            panel = read_panel(plan, traces)
            rounded = panel.rounded_work()
            self.assertIs(record.get("work_rounded", False), rounded, name)
            self.assertEqual("rounded outwards" in record.get("work_rounding", ""), rounded, name)
            answers = {unit: panel.outcomes(unit) for unit in panel.specimens}
            self.assertEqual([(row["specimen"], row["certain"], row["possible"]) for row in record["specimens"]],
                             [(unit, min(found), max(found)) for unit, found in answers.items()], name)
            found = record["certain_count"], record["possible_count"], record["specimen_count"]
            self.assertEqual(found, (sum(map(min, answers.values())), sum(map(max, answers.values())), len(answers)), name)
            for row in record["specimens"]:
                for visit in row["inspections"]:
                    bounds = visit["support"] and (F(visit["support"]["lo"]), F(visit["support"]["hi"]))
                    self.assertEqual(bounds, panel.range(row["specimen"], visit["checkpoint"]), name)
            note(f"coating_crossing {name}", list(found), list(found), True)

    def test_the_weighted_law_is_another_question(self):
        """Its limit is 40 J/m2 and its answers are chances: 0.19, 0.10 and 0.01. None of them belongs to the inspected panel."""
        law = tack.LAW.read_text(encoding="utf-8")
        paths = {bits: F(weight) for weight, bits in re.findall(r"^path=(.*),(.*)$", law, re.MULTILINE)}
        chances = [sum(weight for bits, weight in paths.items() if happens(name, [bit == "1" for bit in bits], [10, 20], 10)) for name in EVENTS]
        self.assertEqual(chances, [F(19, 100), F(1, 10), F(1, 100)])
        alone = re.sub(r"^path=.*\n", "", swap(law, ("law=weighted-inspections", "law=marginals\nprobabilities=0.1,0.1")), flags=re.MULTILINE)
        allowed = joint_law(F(1, 10), F(1, 10))
        self.assertEqual(allowed, ((F(1, 10), F(1, 5)), (F(1, 10), F(1, 10)), (F(0), F(1, 10))))
        for name, chance, support in zip(EVENTS, chances, allowed):
            for kind, text, expected in (("weighted", law, (chance, chance)), ("alone", alone, support)):
                status, record = self.ask("coating_crossing", tack.save(self.dir / f"{name}-{kind}.exposure", tack.event(text, name)))
                self.assertEqual(status, 0, record)
                found = tuple(F(record["failure_probability"][end]) for end in ("lo", "hi"))
                self.assertEqual(found, expected, (name, kind))
                note(f"coating_crossing {kind} {name}", text_of(expected), text_of(found), True)


if __name__ == "__main__":
    unittest.main()
