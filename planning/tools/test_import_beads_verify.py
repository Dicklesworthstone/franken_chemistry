"""BD-074.08: Honest and planted-defect tests for Two-Track `docs/delivery/import_beads.py verify`."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "docs" / "delivery" / "import_beads.py"
PLAN = REPO / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
JSONL = REPO / ".beads" / "issues.jsonl"


def run_verify(jsonl_path: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            sys.executable,
            "-I",
            str(SCRIPT),
            "verify",
            str(PLAN),
            "--jsonl",
            str(jsonl_path),
            "--no-write",
        ],
        cwd=str(REPO),
        capture_output=True,
        text=True,
        timeout=300,
        check=False,
    )


def load_issues() -> list[dict]:
    return [json.loads(line) for line in JSONL.read_text(encoding="utf-8").splitlines() if line.strip()]


def write_jsonl(tmp: Path, name: str, issues: list[dict]) -> Path:
    p = tmp / name
    p.write_text("\n".join(json.dumps(i, ensure_ascii=False) for i in issues) + "\n", encoding="utf-8")
    return p


class TestImportBeadsTwoTrackVerify(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.base_issues = load_issues()

    def setUp(self) -> None:
        # Every planted defect writes a full ledger. Only the input snapshot needs to span tests.
        folder = tempfile.TemporaryDirectory(prefix="import_beads_test_")
        self.addCleanup(folder.cleanup)
        self.tmp_path = Path(folder.name)

    def clone(self) -> list[dict]:
        return json.loads(json.dumps(self.base_issues))

    def test_01_honest_live_repo_passes(self) -> None:
        res = run_verify(JSONL)
        self.assertEqual(res.returncode, 0, f"stdout={res.stdout}\nstderr={res.stderr}")
        self.assertIn("plan: 258 beads, 694 edges", res.stdout)
        self.assertIn("VERIFY OK", res.stdout)

    def test_02_planted_missing_plan_bead_fails(self) -> None:
        issues = [i for i in self.clone() if i.get("external_ref") != "BD-027"]
        p = write_jsonl(self.tmp_path, "missing_plan.jsonl", issues)
        res = run_verify(p)
        self.assertEqual(res.returncode, 1)
        self.assertIn("plan beads missing from br", res.stdout)

    def test_03_planted_dropped_plan_edge_fails(self) -> None:
        issues = self.clone()
        dropped = False
        bd_ids = {
            i["id"]
            for i in issues
            if (i.get("external_ref") or "").startswith("BD-") and "." not in (i.get("external_ref") or "")
        }
        for i in issues:
            if i["id"] in bd_ids:
                deps = i.get("dependencies") or []
                for idx, d in enumerate(deps):
                    if d.get("type") == "blocks" and d.get("depends_on_id") in bd_ids:
                        deps.pop(idx)
                        dropped = True
                        break
            if dropped:
                break
        self.assertTrue(dropped)
        p = write_jsonl(self.tmp_path, "dropped_edge.jsonl", issues)
        res = run_verify(p)
        self.assertEqual(res.returncode, 1)
        self.assertIn("edges in the plan but not br", res.stdout)

    def test_04_planted_bd_to_fw_edge_fails(self) -> None:
        issues = self.clone()
        fw71 = next(i["id"] for i in issues if i.get("external_ref") == "FW-71")
        bd_child = next(i for i in issues if i.get("external_ref") == "BD-027.22")
        bd_child.setdefault("dependencies", []).append(
            {"issue_id": bd_child["id"], "depends_on_id": fw71, "type": "blocks"}
        )
        p = write_jsonl(self.tmp_path, "bd_to_fw.jsonl", issues)
        res = run_verify(p)
        self.assertEqual(res.returncode, 1)
        self.assertIn("plan work depends on forward work", res.stdout)

    def test_05_planted_bd_to_track_b_edge_fails(self) -> None:
        issues = self.clone()
        track_b = next(i["id"] for i in issues if not i.get("external_ref") and i.get("status") != "closed")
        bd_child = next(i for i in issues if i.get("external_ref") == "BD-027.22")
        bd_child.setdefault("dependencies", []).append(
            {"issue_id": bd_child["id"], "depends_on_id": track_b, "type": "blocks"}
        )
        p = write_jsonl(self.tmp_path, "bd_to_track_b.jsonl", issues)
        res = run_verify(p)
        self.assertEqual(res.returncode, 1)
        self.assertIn("illegal BD -> Track-B blocks edge", res.stdout)

    def test_06_planted_dangling_dependency_fails(self) -> None:
        issues = self.clone()
        bd_child = next(i for i in issues if i.get("external_ref") == "BD-027.22")
        bd_child.setdefault("dependencies", []).append(
            {"issue_id": bd_child["id"], "depends_on_id": "fc-nonexistent-999", "type": "blocks"}
        )
        p = write_jsonl(self.tmp_path, "dangling_dep.jsonl", issues)
        res = run_verify(p)
        self.assertEqual(res.returncode, 1)
        self.assertIn("dangling blocks dependency target fc-nonexistent-999", res.stdout)

    def test_07_planted_cycle_fails(self) -> None:
        issues = self.clone()
        a = next(i for i in issues if i.get("external_ref") == "BD-027.33")
        b = next(i for i in issues if i.get("external_ref") == "BD-027.34")
        a.setdefault("dependencies", []).append(
            {"issue_id": a["id"], "depends_on_id": b["id"], "type": "blocks"}
        )
        p = write_jsonl(self.tmp_path, "cycle.jsonl", issues)
        res = run_verify(p)
        self.assertEqual(res.returncode, 1)
        self.assertIn("dependency cycle detected", res.stdout)

    def test_08_planted_orphan_invalid_ref_fails(self) -> None:
        issues = self.clone()
        issues.append(
            {
                "id": "orphan-bad-1",
                "title": "BOGUS-1 Stray orphan",
                "external_ref": "BOGUS-1",
                "status": "open",
                "issue_type": "task",
                "dependencies": [],
            }
        )
        p = write_jsonl(self.tmp_path, "orphan.jsonl", issues)
        res = run_verify(p)
        self.assertEqual(res.returncode, 1)
        self.assertIn("has no valid BD, WP, FW or Track-B id", res.stdout)


if __name__ == "__main__":
    unittest.main()
