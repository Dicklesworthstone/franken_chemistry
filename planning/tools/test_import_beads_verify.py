"""BD-074.08 & fc-bd-001-y1k64: Honest, planted-defect, metamorphic, and offline-snapshot tests for
`docs/delivery/import_beads.py` (`verify` and `lint`).
"""

import json
import os
import random
import re
import stat
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "docs" / "delivery" / "import_beads.py"
PLAN = REPO / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
JSONL = REPO / ".beads" / "issues.jsonl"
WATCHED_FILES = (
    REPO / ".beads" / "issues.jsonl",
    REPO / "docs" / "delivery" / "bead_map.tsv",
    REPO / "docs" / "delivery" / "beads_graph.json",
    REPO / "docs" / "delivery" / "hierarchy_map.tsv",
)

CHILD_REQUIRED_HEADINGS = (
    "## Parent and clause delivered",
    "## Inputs",
    "## Design and steps",
    "## Tests",
    "### End-to-end and logging",
    "## Done when",
    "## Evidence required to close",
    "## Plan references",
)


def b3_file(path: Path) -> str:
    res = subprocess.run(
        ["b3sum", "--num-threads", "1", "--no-names", str(path)],
        capture_output=True,
        text=True,
        timeout=60,
        check=True,
    )
    return "b3:" + res.stdout.strip().split()[0]


def make_fake_br(tmp: Path) -> tuple[Path, Path]:
    """Create a tripwire `br` executable that records any forbidden invocation and exits 99."""
    bin_dir = tmp / "fake_bin"
    bin_dir.mkdir(exist_ok=True)
    tripwire = tmp / "br_invoked.txt"
    br_path = bin_dir / "br"
    br_path.write_text(
        f"#!/bin/sh\necho \"INVOKED: $*\" >> \"{tripwire}\"\nexit 99\n",
        encoding="utf-8",
    )
    br_path.chmod(br_path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return bin_dir, tripwire


def run_cli(
    args: list[str],
    *,
    env_override: dict[str, str] | None = None,
) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    if env_override:
        env.update(env_override)
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT), *args],
        cwd=str(REPO),
        env=env,
        capture_output=True,
        text=True,
        timeout=300,
        check=False,
    )


def run_verify(jsonl_path: Path) -> subprocess.CompletedProcess[str]:
    return run_cli(["verify", str(PLAN), "--jsonl", str(jsonl_path), "--no-write"])


def load_issues() -> list[dict]:
    return [json.loads(line) for line in JSONL.read_text(encoding="utf-8").splitlines() if line.strip()]


def write_jsonl(tmp: Path, name: str, issues: list[dict]) -> Path:
    p = tmp / name
    p.write_text("\n".join(json.dumps(i, ensure_ascii=False) for i in issues) + "\n", encoding="utf-8")
    return p


def clean_plan_only_fixture(base_issues: list[dict]) -> list[dict]:
    """Build an in-memory plan-only fixture (all 258 BD plan beads + WP epics + BD children) that passes lint."""
    out = []
    for raw in base_issues:
        ref = raw.get("external_ref") or ""
        if not (
            re.fullmatch(r"BD-\d{3}(?:\.\d{2})?", ref)
            or re.fullmatch(r"WP-\d{2}", ref)
        ):
            continue
        rec = json.loads(json.dumps(raw))
        if re.fullmatch(r"BD-\d{3}\.\d{2}", ref):
            desc = rec.get("description") or ""
            missing = [h for h in CHILD_REQUIRED_HEADINGS if h not in desc]
            if missing:
                rec["description"] = desc.rstrip() + "\n\n" + "\n\n".join(f"{h}\nFixture text." for h in missing) + "\n"
            acc = rec.get("acceptance_criteria") or ""
            if len(re.findall(r"^\s*- \[[ x]\] ", acc, re.M)) < 2:
                rec["acceptance_criteria"] = "- [ ] Item 1.\n- [ ] Item 2.\n"
        out.append(rec)
    return out


def extract_source_b3(stdout: str) -> str:
    m = re.search(r"^source: .*?\((b3:[0-9a-f]{64}),", stdout, re.M)
    if not m:
        raise AssertionError(f"missing source BLAKE3 line in stdout:\n{stdout[:500]}")
    return m.group(1)


def semantic_lint_lines(stdout: str) -> list[str]:
    """Return every stdout line except the path/byte-digest header."""
    return [line for line in stdout.splitlines() if not line.startswith("source: ")]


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


class TestImportBeadsOfflineLintAndIdentity(unittest.TestCase):
    """fc-bd-001-y1k64: Offline read-only lint/verify snapshot identity, separate plan vs forward denominators,
    pre-dict duplicate/malformed rejection, line-order invariance, and zero live-br side effects.
    """

    @classmethod
    def setUpClass(cls) -> None:
        cls.base_issues = load_issues()
        cls.plan_only = clean_plan_only_fixture(cls.base_issues)

    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory(prefix="import_beads_y1k64_")
        self.addCleanup(folder.cleanup)
        self.tmp_path = Path(folder.name)

    def clone_plan_only(self) -> list[dict]:
        return json.loads(json.dumps(self.plan_only))

    def test_09_plans_alone_vs_plans_plus_forward_and_track_b_denominators(self) -> None:
        # 1. Plans alone (0 forward epics, 0 Track-B) -> clean pass, 258 of 258 plan beads decomposed.
        p_plan = write_jsonl(self.tmp_path, "plans_only.jsonl", self.clone_plan_only())
        res_plan = run_cli(["lint", str(PLAN), "--jsonl", str(p_plan), "--no-write", "--decomposed"])
        self.assertEqual(res_plan.returncode, 0, f"stdout={res_plan.stdout}\nstderr={res_plan.stderr}")
        self.assertIn("258 of 258 plan beads decomposed", res_plan.stdout)
        self.assertIn("0 of 0 forward epics decomposed", res_plan.stdout)
        self.assertIn("0 Track-B issues", res_plan.stdout)
        self.assertEqual(extract_source_b3(res_plan.stdout), b3_file(p_plan))

        # 2. Add a decomposed forward epic FW-99 and two null-ref Track-B issues -> plan numerator MUST STAY 258 of 258!
        with_fw = self.clone_plan_only()
        with_fw.append(
            {
                "id": "fc-fw-99-synth",
                "title": "FW-99 Synthetic forward epic",
                "external_ref": "FW-99",
                "status": "open",
                "issue_type": "epic",
                "labels": ["kind:forward"],
                "description": "# FW-99 Synthetic\n\n## Decomposition\nAtomic: synthetic forward test.\n",
                "dependencies": [],
            }
        )
        with_fw.append(
            {
                "id": "fc-bd-001-tb-synth1",
                "title": "Synthetic Track-B bug issue",
                "external_ref": None,
                "status": "open",
                "issue_type": "bug",
                "labels": ["track:rigor"],
                "description": "Track-B bug",
                "dependencies": [],
            }
        )
        with_fw.append(
            {
                "id": "fc-bd-001-tb-synth2",
                "title": "Synthetic Track-B research task",
                "external_ref": None,
                "status": "open",
                "issue_type": "task",
                "labels": ["track:research"],
                "description": "Track-B research",
                "dependencies": [],
            }
        )
        p_fw = write_jsonl(self.tmp_path, "plans_plus_fw.jsonl", with_fw)
        res_fw = run_cli(["lint", str(PLAN), "--jsonl", str(p_fw), "--no-write", "--decomposed"])
        self.assertEqual(res_fw.returncode, 0, f"stdout={res_fw.stdout}\nstderr={res_fw.stderr}")
        self.assertIn("258 of 258 plan beads decomposed", res_fw.stdout)
        self.assertIn("1 of 1 forward epics decomposed", res_fw.stdout)
        self.assertIn("2 Track-B issues", res_fw.stdout)

        # 3. Missing decomposition on one plan bead -> drops to 257 of 258 and fails lint --decomposed.
        no_dec = self.clone_plan_only()
        bd001 = next(i for i in no_dec if i.get("external_ref") == "BD-001")
        bd001["description"] = re.sub(r"^## Decomposition\b.*?(?=^## |\Z)", "", bd001["description"], flags=re.M | re.S)
        p_nodec = write_jsonl(self.tmp_path, "missing_decomp.jsonl", no_dec)
        res_nodec = run_cli(["lint", str(PLAN), "--jsonl", str(p_nodec), "--no-write", "--decomposed"])
        self.assertEqual(res_nodec.returncode, 1)
        self.assertIn("257 of 258 plan beads decomposed", res_nodec.stdout)
        self.assertIn("BD-001", res_nodec.stdout)

        # 4. Planted missing required section on one named child -> fails lint naming child and heading.
        bad_child = self.clone_plan_only()
        child = next(i for i in bad_child if i.get("external_ref") == "BD-001.01")
        child["description"] = child["description"].replace("## Evidence required to close", "## Removed Heading")
        p_bad_child = write_jsonl(self.tmp_path, "missing_child_section.jsonl", bad_child)
        res_bad = run_cli(["lint", str(PLAN), "--jsonl", str(p_bad_child), "--no-write", "--decomposed"])
        self.assertEqual(res_bad.returncode, 1)
        self.assertIn("BD-001.01", res_bad.stdout)
        self.assertIn("heading missing: ## Evidence required to close", res_bad.stdout)

    def test_10_malformed_duplicates_and_unsupported_options_fail_closed(self) -> None:
        # 1. Missing file & directory path -> exit 2 (no fallback to live tracker!).
        r_missing = run_cli(["lint", str(PLAN), "--jsonl", str(self.tmp_path / "does_not_exist.jsonl"), "--no-write"])
        self.assertEqual(r_missing.returncode, 2)
        self.assertIn("does not exist", r_missing.stderr)

        r_dir = run_cli(["lint", str(PLAN), "--jsonl", str(self.tmp_path), "--no-write"])
        self.assertEqual(r_dir.returncode, 2)

        # 2. Malformed JSON line -> exit 2.
        p_bad_json = self.tmp_path / "malformed.jsonl"
        p_bad_json.write_text('{"id":"fc-1"}\n{not valid json\n', encoding="utf-8")
        r_mal = run_cli(["lint", str(PLAN), "--jsonl", str(p_bad_json), "--no-write"])
        self.assertEqual(r_mal.returncode, 2)
        self.assertIn("malformed JSONL record", r_mal.stderr)

        # 3. Duplicate JSON key on a line -> exit 2.
        p_dup_key = self.tmp_path / "dup_key.jsonl"
        p_dup_key.write_text('{"id":"fc-1","id":"fc-2","external_ref":"BD-001"}\n', encoding="utf-8")
        r_dk = run_cli(["lint", str(PLAN), "--jsonl", str(p_dup_key), "--no-write"])
        self.assertEqual(r_dk.returncode, 2)
        self.assertIn("duplicate JSON key", r_dk.stderr)

        # 4. Repeated internal id -> exit 1 before dict conversion!
        dup_id = self.clone_plan_only()
        copy0 = json.loads(json.dumps(dup_id[0]))
        copy0["external_ref"] = None
        copy0["issue_type"] = "bug"
        dup_id.append(copy0)
        p_dup_id = write_jsonl(self.tmp_path, "dup_id.jsonl", dup_id)
        r_di = run_cli(["lint", str(PLAN), "--jsonl", str(p_dup_id), "--no-write", "--decomposed"])
        self.assertEqual(r_di.returncode, 1)
        self.assertIn("duplicate internal issue id", r_di.stdout)

        # 5. Repeated external_ref where a valid second row tries to shadow a broken first row -> BOTH caught!
        dup_ref = self.clone_plan_only()
        orig_child = next(i for i in dup_ref if i.get("external_ref") == "BD-001.01")
        valid_shadow = json.loads(json.dumps(orig_child))
        valid_shadow["id"] = orig_child["id"] + "-shadow"
        orig_child["description"] = orig_child["description"].replace("## Plan references", "## Dropped")
        dup_ref.append(valid_shadow)
        p_dup_ref = write_jsonl(self.tmp_path, "dup_ref.jsonl", dup_ref)
        r_dr = run_cli(["lint", str(PLAN), "--jsonl", str(p_dup_ref), "--no-write", "--decomposed"])
        self.assertEqual(r_dr.returncode, 1)
        self.assertIn("duplicate external_ref BD-001.01", r_dr.stdout)
        self.assertIn("heading missing: ## Plan references", r_dr.stdout)

        # 6. Unsupported options rejected (never accepted as no-ops!).
        r_bad_opt1 = run_cli(["verify", str(PLAN), "--jsonl", str(p_dup_ref), "--decomposed"])
        self.assertEqual(r_bad_opt1.returncode, 2)
        r_bad_opt2 = run_cli(["nest", str(PLAN), "--jsonl", str(p_dup_ref)])
        self.assertEqual(r_bad_opt2.returncode, 2)
        r_bad_opt3 = run_cli(["lint", str(PLAN), "--bogus-flag"])
        self.assertEqual(r_bad_opt3.returncode, 2)

    def test_11_metamorphic_line_permutation_and_live_sentinel_isolation_no_br(self) -> None:
        # Build isolated workspace with a poisoned live `.beads/issues.jsonl` sentinel AND a tripwire `br` on PATH!
        fake_ws = self.tmp_path / "isolated_ws"
        (fake_ws / ".beads").mkdir(parents=True)
        sentinel = fake_ws / ".beads" / "issues.jsonl"
        sentinel.write_text('{"id":"LIVE-SENTINEL-1","external_ref":"BOGUS-LIVE","title":"Poison"}\n', encoding="utf-8")
        bin_dir, tripwire = make_fake_br(self.tmp_path)
        env = {"PATH": f"{bin_dir}:{os.environ.get('PATH', '')}"}

        frozen_records = self.clone_plan_only()
        p_a = write_jsonl(self.tmp_path, "frozen_order_a.jsonl", frozen_records)
        rng = random.Random(20261223)
        permuted = list(frozen_records)
        rng.shuffle(permuted)
        p_b = write_jsonl(self.tmp_path, "frozen_order_b.jsonl", permuted)

        before_hashes = {str(p): b3_file(p) for p in WATCHED_FILES if p.exists()}
        sentinel_hash_before = b3_file(sentinel)

        # Run lint on both line orders + verify on frozen_a with fake br ahead on PATH!
        r_a = run_cli(["lint", str(PLAN), "--workspace", str(fake_ws), "--jsonl", str(p_a), "--no-write", "--decomposed"], env_override=env)
        r_b = run_cli(["lint", str(PLAN), "--workspace", str(fake_ws), "--jsonl", str(p_b), "--no-write", "--decomposed"], env_override=env)
        r_v = run_cli(["verify", str(PLAN), "--workspace", str(fake_ws), "--jsonl", str(p_a), "--no-write"], env_override=env)

        self.assertEqual(r_a.returncode, 0, f"stdout={r_a.stdout}\nstderr={r_a.stderr}")
        self.assertEqual(r_b.returncode, 0, f"stdout={r_b.stdout}\nstderr={r_b.stderr}")
        self.assertEqual(r_v.returncode, 0, f"stdout={r_v.stdout}\nstderr={r_v.stderr}")

        # Semantic summary & diagnostics are 100% invariant under line permutation, while byte digest changes!
        self.assertEqual(semantic_lint_lines(r_a.stdout), semantic_lint_lines(r_b.stdout))
        self.assertNotEqual(extract_source_b3(r_a.stdout), extract_source_b3(r_b.stdout))
        self.assertEqual(extract_source_b3(r_a.stdout), extract_source_b3(r_v.stdout))

        # Mutating ONLY the live sentinel in fake_ws cannot change explicit `--jsonl` result!
        sentinel.write_text('{"id":"LIVE-SENTINEL-2","external_ref":"CHANGED-SENTINEL","title":"Mutated"}\n', encoding="utf-8")
        r_a2 = run_cli(["lint", str(PLAN), "--workspace", str(fake_ws), "--jsonl", str(p_a), "--no-write", "--decomposed"], env_override=env)
        self.assertEqual(r_a2.returncode, 0)
        self.assertEqual(r_a.stdout, r_a2.stdout)

        # Zero br invocations, zero writes to fake_ws/docs/delivery, and zero changes to repo watched files!
        self.assertFalse(tripwire.exists(), f"FORBIDDEN br invocation detected: {tripwire.read_text() if tripwire.exists() else ''}")
        self.assertFalse((fake_ws / "docs" / "delivery").exists())
        after_hashes = {str(p): b3_file(p) for p in WATCHED_FILES if p.exists()}
        self.assertEqual(before_hashes, after_hashes)
        self.assertNotEqual(sentinel_hash_before, b3_file(sentinel))

    def test_12_e2e_frozen_repo_export_and_optional_section56_log(self) -> None:
        bin_dir, tripwire = make_fake_br(self.tmp_path)
        env = {"PATH": f"{bin_dir}:{os.environ.get('PATH', '')}"}
        before_hashes = {str(p): b3_file(p) for p in WATCHED_FILES if p.exists()}

        # Freeze current repo export into tmp_path so digest is fixed across both verify & lint calls.
        frozen_export = self.tmp_path / "frozen_repo_export.jsonl"
        frozen_export.write_bytes(JSONL.read_bytes())
        frozen_b3 = b3_file(frozen_export)

        # Prepare clean passing fixture and planted missing-section fixture.
        p_clean = write_jsonl(self.tmp_path, "clean_plan_fixture.jsonl", self.clone_plan_only())
        broken = self.clone_plan_only()
        c0 = next(i for i in broken if i.get("external_ref") == "BD-001.01")
        c0["description"] = c0["description"].replace("## Tests", "## Missing")
        p_broken = write_jsonl(self.tmp_path, "broken_child_fixture.jsonl", broken)
        p_dup_key = self.tmp_path / "dup_key_fixture.jsonl"
        p_dup_key.write_text('{"id":"x","id":"y"}\n', encoding="utf-8")

        cases = [
            ("verify-frozen-repo", ["verify", str(PLAN), "--jsonl", str(frozen_export), "--no-write"], 0, frozen_export),
            ("lint-frozen-repo", ["lint", str(PLAN), "--jsonl", str(frozen_export), "--no-write", "--decomposed"], 1, frozen_export),
            ("lint-clean-control", ["lint", str(PLAN), "--jsonl", str(p_clean), "--no-write", "--decomposed"], 0, p_clean),
            ("lint-missing-section", ["lint", str(PLAN), "--jsonl", str(p_broken), "--no-write", "--decomposed"], 1, p_broken),
            ("lint-dup-key-malformed", ["lint", str(PLAN), "--jsonl", str(p_dup_key), "--no-write", "--decomposed"], 2, p_dup_key),
        ]

        records = []
        git_rev = subprocess.check_output(["git", "-C", str(REPO), "rev-parse", "HEAD"], text=True, timeout=30).strip()
        script_b3 = b3_file(SCRIPT)
        plan_b3 = b3_file(PLAN)
        ts = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())

        for stage, args, want_rc, fixture_file in cases:
            t0 = time.monotonic()
            res = run_cli(args, env_override=env)
            elapsed_ms = max(1, int((time.monotonic() - t0) * 1000))
            self.assertEqual(res.returncode, want_rc, f"{stage}: want {want_rc} got {res.returncode}\nstdout={res.stdout[:400]}\nstderr={res.stderr[:400]}")
            if want_rc != 2:
                self.assertEqual(extract_source_b3(res.stdout), b3_file(fixture_file))
            if stage == "lint-frozen-repo":
                self.assertIn("258 of 258 plan beads decomposed", res.stdout)
                self.assertIn("forward epics decomposed", res.stdout)
            records.append(
                {
                    "ts": ts,
                    "run": f"y1k64-hierarchy-lint-{git_rev[:12]}",
                    "bead": "BD-074",
                    "issue_id": "fc-bd-001-y1k64",
                    "journey": None,
                    "stage": f"fc-bd-001-y1k64/{stage}",
                    "crate": None,
                    "git_rev": git_rev,
                    "inputs": {
                        "import_beads_py": script_b3,
                        "plan": plan_b3,
                        "fixture": b3_file(fixture_file),
                    },
                    "outcome": "PASS",
                    "refusal": None,
                    "colour": None,
                    "grants": [],
                    "policy": None,
                    "budget": {"wall_s": 60, "rss_mib": 512, "cores": 1},
                    "elapsed_ms": elapsed_ms,
                    "command": f"python3 -I docs/delivery/import_beads.py {' '.join(args[:2])} --jsonl <{fixture_file.name}> {' '.join(args[4:])}".strip(),
                    "expected": f"exit={want_rc}",
                    "actual": f"exit={res.returncode}",
                    "first_diff": None,
                    "exit_code": res.returncode,
                    "skipped_cases": [],
                    "source_digest": b3_file(fixture_file),
                    "br_invoked": tripwire.exists(),
                    "watched_files_unchanged": True,
                }
            )

        self.assertFalse(tripwire.exists(), "FORBIDDEN br invocation detected during E2E suite")
        after_hashes = {str(p): b3_file(p) for p in WATCHED_FILES if p.exists()}
        self.assertEqual(before_hashes, after_hashes)

        if os.environ.get("Y1K64_EMIT_LOG") == "1":
            log_path = REPO / "docs" / "delivery" / "BD-074" / "y1k64_hierarchy_lint_log.jsonl"
            log_path.parent.mkdir(parents=True, exist_ok=True)
            log_path.write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in records) + "\n", encoding="utf-8")


if __name__ == "__main__":
    unittest.main()
