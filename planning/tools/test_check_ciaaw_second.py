"""Planted-difference tests for check_ciaaw_second.py (FW-58.01): every kind of disagreement must fail."""

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_ciaaw_second as tool  # noqa: E402


class PlantedDifferences(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp(prefix="ciaaw-second-"))
        self.addCleanup(shutil.rmtree, self.dir)
        self.second = self.dir / "second.tsv"
        self.mu = self.dir / "mu.tsv"
        shutil.copyfile(tool.SECOND, self.second)
        shutil.copyfile(tool.MU, self.mu)

    def run_tool(self):
        return tool.main(["--second", str(self.second), "--mu", str(self.mu)])

    def edit(self, path, old, new):
        text = path.read_text(encoding="utf-8")
        self.assertEqual(text.count(old), 1, old)
        path.write_text(text.replace(old, new), encoding="utf-8")

    def test_the_committed_transcriptions_agree(self):
        self.assertEqual(self.run_tool(), 0)

    def test_one_value_digit(self):
        self.edit(self.second, "\t55.845\t2\t", "\t55.846\t2\t")
        self.assertEqual(self.run_tool(), 1)

    def test_one_uncertainty_digit(self):
        self.edit(self.second, "\t173.045\t10\t", "\t173.045\t11\t")
        self.assertEqual(self.run_tool(), 1)

    def test_one_interval_end(self):
        self.edit(self.second, "\t1.00784\t1.00811\t", "\t1.00784\t1.00812\t")
        self.assertEqual(self.run_tool(), 1)

    def test_a_footnote_letter(self):
        line = next(l for l in self.second.read_text(encoding="utf-8").splitlines() if l.startswith("Zr\t"))
        cells = line.split("\t")
        cells[11] = ""
        self.edit(self.second, line, "\t".join(cells))
        self.assertEqual(self.run_tool(), 1)

    def test_a_missing_element(self):
        line = next(l for l in self.second.read_text(encoding="utf-8").splitlines() if l.startswith("Lu\t"))
        self.edit(self.second, line + "\n", "")
        self.assertEqual(self.run_tool(), 1)

    def test_one_m_u_digit(self):
        self.edit(self.mu, "\t1.00000000105e-3\t", "\t1.00000000106e-3\t")
        self.assertEqual(self.run_tool(), 1)

    def test_unreadable_input_is_not_agreement(self):
        self.second.write_text("H\t1\tinterval\n", encoding="utf-8")
        self.assertEqual(self.run_tool(), 2)


if __name__ == "__main__":
    unittest.main()
