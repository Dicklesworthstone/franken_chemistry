"""FW-67.03: a shipped number that is not in the cited table is reported, whichever way it is wrong."""
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parent / "check_cited_numbers.py"
ARTICLE = """<article><body><p>Only the text gives 12 J.</p><table-wrap><label>Table 1</label><table><thead>
<tr><th rowspan="2">Sample</th><th colspan="2">Heating</th><th>Modulus</th></tr>
<tr><th>T (°C)</th><th>H (J·g<sup>−1</sup>)</th><th>(Pa)</th></tr></thead><tbody>
<tr><td>A 1</td><td>−27</td><td>22.4 (1.1)</td><td>9.3·10<sup>8</sup></td></tr>
<tr><td>B 2</td><td>21.5</td><td>7.4 ± 0.2</td><td>n.d.</td></tr></tbody></table></table-wrap></body></article>"""
RULES = """[[pack]]
id = "p"
doi = "10.1/x"
article = "cache/x.xml"
article_b3 = "HASH"
value = [
  { quantity = "t", table = "Table 1", column = "Heating / T (°C)", offset = "273.15" },
  { quantity = "h", table = "Table 1", column = "Heating / H (J·g^-1)", scale = "0.01" },
  { quantity = "e", table = "Table 1", column = "Modulus / (Pa)" },
]
[[code]]
id = "list"
file = "src/a.rs"
const = "FOAMS"
doi = "10.1/x"
article = "cache/x.xml"
article_b3 = "HASH"
names = { "A" = "A-1", "B" = "B-2" }
not_from_source = [ { specimen = "A", fields = ["rate"], why = "assumed" } ]
value = [
  { quantity = "t", table = "Table 1", column = "Heating / T (°C)" },
  { quantity = "h", table = "Table 1", column = "Heating / H (J·g^-1)" },
  { quantity = "h_sd", table = "Table 1", column = "Heating / H (J·g^-1)", part = "spread" },
]
[[code]]
id = "line"
file = "src/a.rs"
text = 'curve("B2", 21.5, 7.4)'
specimen = "B-2"
doi = "10.1/x"
article = "cache/x.xml"
article_b3 = "HASH"
value = [
  { quantity = "t", table = "Table 1", column = "Heating / T (°C)" },
  { quantity = "h", table = "Table 1", column = "Heating / H (J·g^-1)" },
]
"""
CODE = """const FOAMS: &[Foam] = &[
    Foam {
        id: "A",
        t: -27.0,
        h: 22.4, // printed
        h_sd: Some(1.1),
        rate: 0.025,
    },
    Foam {
        id: "B",
        t: 21.5,
        h: 7.4,
        h_sd: None,
    },
];
fn f() { curve("B2", 21.5, 7.4); }
"""
PACK = """observation\to1\tA-1\tdsc\tn
observation\to2\tB-2\tdsc\tn
scalar\tc1\to1\tt\t246.15\tK\ttabulated
uncertainty\tc1\tunstated\t-\t-\t-\t-
scalar\tc2\to1\th\t0.224\t1\ttabulated
uncertainty\tc2\tabsolute\t0.011\t1\t0.68\t1
scalar\tc3\to2\th\t0.07400000000000001\t1\ttabulated
uncertainty\tc3\tabsolute\t0.002\t1\t0.68\t1
scalar\tc4\to1\te\t930000000.0\tPa\ttabulated
uncertainty\tc4\tunstated\t-\t-\t-\t-
"""


class CitedNumbers(unittest.TestCase):
    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.root = Path(held.name)
        for name, body in [("cache/x.xml", ARTICLE), ("data/chemdb/p/properties.tsv", PACK), ("src/a.rs", CODE)]:
            (self.root / name).parent.mkdir(parents=True, exist_ok=True)
            (self.root / name).write_text(body)
        b3 = subprocess.run([shutil.which("b3sum"), "--no-names", self.root / "cache/x.xml"], capture_output=True, text=True, check=True)
        (self.root / "docs/rigor/citations").mkdir(parents=True)
        (self.root / "docs/rigor/citations/numbers.toml").write_text(RULES.replace("HASH", b3.stdout.strip()))
        code, out = self.run_tool("--write")
        self.assertEqual(code, 0, out)

    def run_tool(self, *args):
        done = subprocess.run([sys.executable, "-IB", TOOL, "--root", self.root, *args], capture_output=True, text=True, check=False)
        return done.returncode, done.stdout + done.stderr

    def plant(self, old, new, name="data/chemdb/p/properties.tsv"):
        path = self.root / name
        body = path.read_text()
        self.assertEqual(body.count(old), 1, old)
        path.write_text(body.replace(old, new))

    def test_every_value_is_located_through_merged_headers_and_exponents(self):
        code, out = self.run_tool()
        self.assertEqual(code, 0, out)
        self.assertIn("4 of 4 values located, 1 off in the last binary place, 1 table numbers not shipped", out)
        kept = json.loads((self.root / "docs/rigor/citations/numbers.json").read_text())["entries"]["p"]
        self.assertEqual(kept["values"][3][-1], "9.3·10^8")
        self.assertEqual(kept["last_binary_place_differs"], ["c3 B-2 h"])
        self.assertEqual(kept["in_the_source_but_not_shipped"], ["p B-2 t: 21.5"])

    def test_each_planted_error_is_reported_with_and_without_the_article(self):
        original = (self.root / "data/chemdb/p/properties.tsv").read_text()
        plants = [
            ("0.224", "0.242"),  # digits swapped
            ("\t0.224", "\t0.074"),  # another specimen's value
            ("0.011", "0.012"),  # wrong uncertainty
            ("absolute\t0.002", "unstated\t-"),  # dropped uncertainty
            ("0.07400000000000001", "0.0740000000000001"),  # more than the last binary place
            ("930000000.0", "9300000000.0"),  # wrong power of ten
            ("scalar\tc4\to1", "scalar\tc4\to2"),  # a value where the paper reports none
        ]
        for keep_article in (True, False):
            if not keep_article:
                (self.root / "cache/x.xml").rename(self.root / "cache/moved.xml")
            for old, new in plants:
                self.plant(old, new)
                code, out = self.run_tool()
                self.assertEqual(code, 1, (new, out))
                self.assertIn("FAIL p c", out)
                (self.root / "data/chemdb/p/properties.tsv").write_text(original)
            code, out = self.run_tool()
            self.assertEqual(code, 0, out)
        self.assertIn("articles not here, compared with the recorded cells: p, list, line", out)

    def test_a_typed_value_must_be_exact_or_declared_with_its_reason(self):
        self.assertIn("list: 5 of 5 values located", self.run_tool()[1])
        self.assertIn("line: 2 of 2 values located", self.run_tool()[1])
        original = (self.root / "src/a.rs").read_text()
        for old, new, said in [
            ("t: -27.0", "t: 27.0", "FAIL list typed A-1 t: holds 27.0"),
            ("h: 22.4,", "h: 22.400000000000002,", "FAIL list typed A-1 h: differs from the source in the last binary place"),
            ("Some(1.1)", "Some(1.0)", "FAIL list typed A-1 h_sd"),
            ("rate: 0.025,", "rate: 0.025,\n        depth: 3.0,", "FAIL list typed A-1 depth: 3.0 is not found in the source"),
            ("        rate: 0.025,\n", "", "FAIL list: declared as not from the source, but not in a.rs"),
            ('curve("B2", 21.5, 7.4)', 'curve("B2", 21.5, 7.5)', "FAIL line: a.rs holds 0 copies"),
        ]:
            self.plant(old, new, "src/a.rs")
            code, out = self.run_tool()
            self.assertEqual(code, 1, (new, out))
            self.assertIn(said, out)
            (self.root / "src/a.rs").write_text(original)
        self.assertEqual(self.run_tool()[0], 0)

    def test_a_changed_article_an_unlisted_pack_and_a_stale_record_are_refused(self):
        self.plant("22.4 (1.1)", "22.5 (1.1)", "cache/x.xml")
        self.assertIn("is not the article whose hash is recorded", self.run_tool()[1])
        self.plant("22.5 (1.1)", "22.4 (1.1)", "cache/x.xml")
        self.plant('"9.3·10^8"', '"9.4·10^8"', "docs/rigor/citations/numbers.json")
        self.assertIn("numbers.json is out of date", self.run_tool()[1])
        self.run_tool("--write")
        (self.root / "data/chemdb/q").mkdir()
        (self.root / "data/chemdb/q/properties.tsv").write_text(PACK)
        code, out = self.run_tool()
        self.assertEqual(code, 1)
        self.assertIn("q: a data pack that", out)


if __name__ == "__main__":
    unittest.main()
