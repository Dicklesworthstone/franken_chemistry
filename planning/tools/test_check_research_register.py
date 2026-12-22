"""Register checks using public inputs. Supply --bundle DIR to exercise a real private export too."""

import sys
import unittest
from copy import deepcopy
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_research_register as check

BOOK = "docs/lab-notebook/FREEZES.toml"
ROOT = Path(__file__).resolve().parents[2]


def sample(key="register"):
    return {
        "key": key,
        "id": "mem_" + ("1" if key == "register" else "2") * 26,
        "level": "semantic",
        "kind": "fact",
        "title": "File history",
        "summary": "The order is unresolved.",
        "citation": {"path": BOOK, "lo": 1, "hi": 2},
        "anchors": [BOOK],
        "files": [BOOK],
        "cass": [],
        "trials": [],
        "negative_routes": [],
        "beads": [],
        "parents": [] if key == "register" else ["register"],
        "earlier": [],
        "tags": ["fchem", "fw-61", "research-register", "notebook", "example"],
        "topic": "notebook",
        "category": "example",
    }


class Integrity(unittest.TestCase):
    def test_strict_json(self):
        for text in ('{"row":1,"row":2}', '{"x":{"a":1,"a":1}}', "[NaN]", "Infinity", "-1e999"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                check.decode(text)
        self.assertFalse(check.same([0], [False]))
        self.assertFalse(check.same(1.0, 1))
        self.assertTrue(check.same({"z": None, "a": []}, {"a": [], "z": None}))
        with self.assertRaisesRegex(ValueError, "invalid JSON at line 1, column"):
            check.decode('{"row":}')

    def test_manifest_requires_independent_digest_and_safe_members(self):
        names = ["index.html", "REGISTER.json", "SUPPORT.json"]
        content = "".join("1" * 64 + "  " + name + "\n" for name in names).encode()
        seal = sha256(content).hexdigest()
        self.assertEqual(set(check.sealed_entries(content, seal)), set(names))
        with self.assertRaisesRegex(ValueError, "checksum manifest"):
            check.sealed_entries(content.replace(b"1", b"2"), seal)
        for raw in (
            content + content,
            content.replace(b"index.html", b"other.html"),
            content + b"1" * 64 + b"  ../file.txt\n",
            content + b"garbage\n",
        ):
            with self.assertRaises(ValueError):
                check.sealed_entries(raw, sha256(raw).hexdigest())

    def test_canonical_paths(self):
        for name in (
            "../README.md",
            "/etc/passwd",
            ".ee/ee.db",
            "docs/../AGENTS.md",
            "docs//README.md",
            "docs/./README.md",
            "docs/.git/config",
            "web/cache/raw/file",
            "quarantine/file",
            "docs/evidence/row",
            "docs/..\\file",
        ):
            with self.subTest(name=name), self.assertRaises(ValueError):
                check.in_repo(ROOT, name)
        self.assertEqual(check.in_repo(ROOT, BOOK), ROOT / BOOK)

    def test_shared_digest_locks(self):
        item = {"path": "study/private/a.json", "lock": "study/lock.sha256", "sha256": "1" * 64}
        row = item["sha256"] + "  private/a.json\n"
        check.check_lock(item, row)
        for text in (row + row, row.replace("a.json", "b.json"), row.replace("1", "2")):
            with self.assertRaises(ValueError):
                check.check_lock(item, text)
        item.update(lock="study/score.py", symbol="PREDICTION")
        code = 'PREDICTION = "' + item["sha256"] + '"\n'
        check.check_lock(item, code + "raise RuntimeError()\n")
        for text in (code + code, code.replace("PREDICTION", "OTHER"), code.replace("1", "2")):
            with self.assertRaises(ValueError):
                check.check_lock(item, text)

    def test_files_distinguish_absence_from_drift(self):
        missing = "docs/lab-notebook/unlisted-register-test-case.txt"
        hashes = {
            BOOK: sha256((ROOT / BOOK).read_bytes()).hexdigest(),
            missing: "1" * 64,
            "AGENTS.md": "0" * 64,
        }
        self.assertEqual(
            check.check_files(ROOT, hashes), {"checked": 1, "changed": ["AGENTS.md"], "absent": [missing]}
        )

    def test_excerpt_and_conclusion(self):
        excerpt = "\n".join((ROOT / BOOK).read_text().splitlines()[:2])
        for span in ("L1-2", "L1-L2"):
            body = "File history. The order is unresolved. FW-61.\n\nFREEZES.toml " + span + "\n" + excerpt
            row = sample()
            row["content_sha256"] = sha256(body.encode()).hexdigest()
            self.assertEqual(check.reconstruct(ROOT, row, {}, {}), body)
            changed = {**row, "summary": "The trial was ordered."}
            with self.assertRaisesRegex(ValueError, "displayed account"):
                check.reconstruct(ROOT, changed, {}, {})
            for lo, hi in ((2, 2), (1, 3), (2, 1), (0, 2), (True, 2), (1, 10**9)):
                row["citation"].update(lo=lo, hi=hi)
                with self.subTest(span=(lo, hi)), self.assertRaises(ValueError):
                    check.reconstruct(ROOT, row, {}, {})

    def test_graph_and_duplicate_references(self):
        root, child = sample(), sample("trial")
        self.assertEqual(set(check.check_graph([root, child])), {"register", "trial"})
        for field, value in (
            ("parents", []),
            ("parents", ["trial"]),
            ("parents", ["missing"]),
            ("anchors", [BOOK, BOOK]),
            ("files", ["docs/other.md"]),
            ("key", "register"),
            ("id", root["id"]),
            ("earlier", [root["id"]]),
        ):
            with self.subTest(field=field), self.assertRaises(ValueError):
                check.check_graph([root, {**child, field: value}])
        third = {**child, "id": "mem_" + "3" * 26, "key": "third", "parents": ["trial"]}
        with self.assertRaisesRegex(ValueError, "cycle"):
            check.check_graph([root, {**child, "parents": ["register", "third"]}, third])

    def test_html_checks_parsed_data(self):
        base = check.EMBED + '{"value":false}</script>'
        check.check_html(base, {"value": False})
        for other in (base + base, base.replace("false", "0"), base.replace("false", "true"), base[:-2]):
            with self.assertRaises(ValueError):
                check.check_html(other, {"value": False})

    def test_message_coordinates(self):
        locator = {
            "agent": "codex",
            "line": 42,
            "session": "abcdef01",
            "at": "2026-12-01T10:00:00Z",
            "sha256": "1" * 64,
        }
        audit = [{**locator, "refs": ["register"]}]
        self.assertEqual(check.check_messages([{**sample(), "cass": [locator]}], audit)["cass_cited"], 1)
        for change in ({"at": "yesterday"}, {"agent": "unknown"}, {"sha256": ""}, {"line": False}):
            with self.assertRaises(ValueError):
                check.check_messages([sample()], [{**locator, **change, "refs": []}])
        for changes in (
            [],
            [locator, locator],
            [{**locator, "line": 43}],
            [{**locator, "sha256": "2" * 64}],
        ):
            with self.assertRaises(ValueError):
                check.check_messages([{**sample(), "cass": changes}], audit)

    def test_bead_changes_are_distinct(self):
        old = {"title": "An earlier trial", "status": "open"}
        current = {**old, "status": "closed"}
        report = check.inspect_beads(
            {"beads": {"a": old, "b": old, "c": old}},
            {
                "a": current,
                "b": {**old, "status": "tombstone"},
                "c": {**old, "title": "Renamed"},
                "d": {**old, "title": "J-A | New study"},
            },
        )
        self.assertEqual(
            report,
            {
                "absent": ["b"],
                "status_changes": {"a": ["open", "closed"]},
                "title_changes": ["c"],
                "uncatalogued_titles": ["d"],
            },
        )

    def test_list_and_detail_metadata_are_different(self):
        row = sample()
        item = {
            **row,
            "tags": list(reversed(row["tags"])),
            "validity_status": "current",
            "provenance_uri": (ROOT / BOOK).as_uri() + "#L1-2",
        }
        self.assertTrue(check.metadata_ok(ROOT, row, item, listed=False))
        self.assertFalse(check.metadata_ok(ROOT, row, item))
        item["is_tombstoned"] = False
        self.assertTrue(check.metadata_ok(ROOT, row, item))
        for field, value in (
            ("is_tombstoned", True),
            ("is_tombstoned", 0),
            ("validity_status", "expired"),
            ("tags", row["tags"] + ["extra"]),
            ("provenance_uri", (ROOT / BOOK).as_uri() + "#L1"),
        ):
            with self.subTest(field=field):
                self.assertFalse(check.metadata_ok(ROOT, row, {**item, field: value}))


def bundle_cases(bundle, workspace):
    """Exercise actual joins without relying on the outer file checksum to detect mutations."""

    class PublishedRegister(unittest.TestCase):
        @classmethod
        def setUpClass(cls):
            cls.snapshot = check.decode((bundle / "REGISTER.json").read_bytes())
            cls.support = check.decode((bundle / "SUPPORT.json").read_bytes())
            cls.indices = {r["key"]: i for i, r in enumerate(cls.snapshot["records"])}

        def test_real_bundle(self):
            result = check.audit(workspace, bundle)
            self.assertTrue(result["matches"])
            self.assertEqual(result["reconstructed"]["memories"], 123)
            self.assertEqual(result["reconstructed"]["trials"], 54)
            self.assertEqual(result["reconstructed"]["negative_routes"], 23)
            self.assertEqual(result["reconstructed"]["families"], 17)
            self.assertEqual(result["reconstructed"]["trials_with_digest_only_scorer"], 29)
            self.assertEqual(result["reconstructed"]["distinct_digest_only_scorers"], 24)

        def test_freeze_report_disagreement(self):
            for revision, records, error in (
                ("stale", [], "wrong freeze report revision"),
                (self.support["revision"], [], "incomplete freeze report"),
            ):
                with self.assertRaisesRegex(ValueError, error):
                    check.inspect_snapshot(
                        workspace, self.snapshot, self.support, {"revision": revision, "records": records}
                    )

        def mutate(self, key, path, value, message):
            data = deepcopy(self.snapshot)
            target = data["records"][self.indices[key]]
            for step in path[:-1]:
                target = target[step]
            target[path[-1]] = value
            with self.subTest(key=key, path=path), self.assertRaisesRegex(ValueError, message):
                check.inspect_snapshot(workspace, data, self.support)

        def test_changed_result(self):
            self.mutate("h2-exterior", ["summary"], "All five groups passed.", "displayed account")
            self.mutate("phase-misses", ["citation", "lo"], 1, "displayed account")
            self.mutate("record", ["title"], "Validated result", "displayed account")

        def test_missing_and_misreported_trials(self):
            family = "trial-thermal-memory-extension"
            self.mutate(family, ["trials"], [], "trial family")
            trials = self.snapshot["records"][self.indices[family]]["trials"]
            self.mutate(family, ["trials"], trials[:-1], "omitted")
            self.mutate(family, ["trials"], trials + [trials[0]], "repeated")
            for key, val in (
                ("history", "no strict precedence"),
                ("score_kind", "outcomes"),
                ("outcomes_ordered", True),
                ("outcomes_ordered", 0),
                ("scope_origin", "prospective"),
            ):
                self.mutate(family, ["trials", 0, key], val, "trial differs")
            self.mutate(family, ["trials", 0, "scope", "population"], "selected hits only", "trial differs")
            self.mutate(family, ["trials", 0, "score", "path"], BOOK, "trial differs")

        def test_erased_negative_result(self):
            self.mutate("negative-acoustic", ["negative_routes"], [], "omitted")
            for key, val in (("failure", "Success"), ("retry", ""), ("files", []), ("bead", "fc-unknown")):
                self.mutate("negative-acoustic", ["negative_routes", 0, key], val, "route differs")

        def test_message_fingerprint(self):
            self.mutate("h2-exterior", ["cass", 0, "sha256"], "0" * 64, "handoff mismatch")

        def test_wrong_counts(self):
            for field in (
                "trials",
                "anchors",
                "related",
                "pages",
                "cass_references",
                "ordered_against_outcomes",
            ):
                data = deepcopy(self.snapshot)
                data["stats"][field] += 1
                with self.subTest(field=field), self.assertRaisesRegex(ValueError, "wrong count"):
                    check.inspect_snapshot(workspace, data, self.support)

    return PublishedRegister


if __name__ == "__main__":
    if sys.argv[1:2] == ["--bundle"]:
        Published = bundle_cases(Path(sys.argv[2]).resolve(), Path.cwd().resolve())
        sys.argv = [sys.argv[0], *sys.argv[3:]]
        ROOT = Path.cwd().resolve()
    unittest.main()
