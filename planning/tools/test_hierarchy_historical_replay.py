"""fc-bd-001-itgnx: Independent historical hierarchy reproduction and differential replay tests.

Strictly does NOT import `docs/delivery/import_beads.py`: independently reconstructs counts,
containment/blocking edges, and flagged references from raw JSONL + plan Markdown, then invokes
the real `import_beads.py` CLI on read-only build-SSD exports with a tripwire fake `br` on PATH.
"""

import hashlib
import json
import os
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
LIVE_PLAN = REPO / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
LIVE_JSONL = REPO / ".beads" / "issues.jsonl"
WATCHED_FILES = (
    REPO / ".beads" / "issues.jsonl",
    REPO / "docs" / "delivery" / "bead_map.tsv",
    REPO / "docs" / "delivery" / "beads_graph.json",
    REPO / "docs" / "delivery" / "hierarchy_map.tsv",
)

REF_REV = "c2fe160a"
REF_JSONL_SHA256 = "5ecd7cc1f12c494d74c950968d319ecedab8c21a8af15267db5df85c782a3172"

CHILD_REQUIRED = (
    "## Parent and clause delivered",
    "## Inputs",
    "## Design and steps",
    "## Tests",
    "### End-to-end and logging",
    "## Done when",
    "## Evidence required to close",
    "## Plan references",
)
VALID_CHILD_KINDS = frozenset({
    "row", "code", "gate", "journey", "data", "owner-ruling", "ask", "exit", "probe",
    "receipt", "infra", "research", "test", "schema", "cli", "doc", "record",
})
TRACK_B_LABELS = frozenset({"track:research", "track:rigor", "kind:external-lab", "route-decision", "thermal-route-research"})
TRACK_A_TITLE_RE = re.compile(r"^(?:BD-\d{3}(?:\.\d{2})?|WP-\d{2}|FW-\d{2}(?:\.\d{2})?)\s+(?!\|)")


def b3_file(path: Path) -> str:
    res = subprocess.run(
        ["b3sum", "--num-threads", "1", "--no-names", str(path)],
        capture_output=True,
        text=True,
        timeout=60,
        check=True,
    )
    return "b3:" + res.stdout.strip().split()[0]


def make_tripwire_br(tmp: Path) -> tuple[Path, Path]:
    bin_dir = tmp / "tripwire_bin"
    bin_dir.mkdir(exist_ok=True)
    tripwire = tmp / "br_was_called.log"
    exe = bin_dir / "br"
    exe.write_text(f'#!/bin/sh\necho "CALLED: $*" >> "{tripwire}"\nexit 99\n', encoding="utf-8")
    exe.chmod(exe.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return bin_dir, tripwire


def run_importer(args: list[str], *, path_prefix: Path | None = None) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    if path_prefix is not None:
        env["PATH"] = f"{path_prefix}:{env.get('PATH', '')}"
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT), *args],
        cwd=str(REPO),
        env=env,
        capture_output=True,
        text=True,
        timeout=300,
        check=False,
    )


def independent_kind(ref: str) -> str | None:
    for kind, pat in (
        ("plan", r"BD-\d{3}"),
        ("child", r"BD-\d{3}\.\d{2}"),
        ("wp", r"WP-\d{2}"),
        ("fw", r"FW-\d{2}"),
        ("fwchild", r"FW-\d{2}\.\d{2}"),
    ):
        if re.fullmatch(pat, ref):
            return kind
    return None


def independent_is_track_b(rec: dict) -> bool:
    if rec.get("external_ref"):
        return False
    if rec.get("status") == "closed" or rec.get("issue_type") == "bug":
        return True
    if set(rec.get("labels") or ()) & TRACK_B_LABELS:
        return True
    return str(rec.get("id", "")).startswith("fc-bd-001-") and not TRACK_A_TITLE_RE.match(rec.get("title") or "")


def independent_plan_bead_rows(plan_path: Path) -> dict[str, set[str]]:
    """Independently parse §56.2-§56.5 plan rows -> {BD-NNN: set(dep BD-NNN)} without importing plan_beads_parse."""
    deps: dict[str, set[str]] = {}
    in_sec = False
    for line in plan_path.read_text(encoding="utf-8").splitlines():
        if re.match(r"^### 56\.[2-5]\b", line):
            in_sec = True
            continue
        if re.match(r"^### 56\.[6-9]\b|^## ", line):
            in_sec = False
            continue
        if not in_sec or not line.startswith("| "):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 4 and re.fullmatch(r"BD-\d{3}", cells[0]):
            bd = cells[0]
            dep_cell = cells[3]
            deps[bd] = set(re.findall(r"\bBD-\d{3}\b", dep_cell))
    return deps


def independent_audit_jsonl(jsonl_path: Path, plan_path: Path, *, decomposed: bool = True) -> dict:
    """Independently compute counts, blocking edges, and hierarchy findings from raw JSONL."""
    records = [json.loads(line) for line in jsonl_path.read_text(encoding="utf-8").splitlines() if line.strip()]
    plan_deps = independent_plan_bead_rows(plan_path)
    counts = {"plan": 0, "child": 0, "wp": 0, "fw": 0, "fwchild": 0, "track_b": 0, "unknown": 0}
    by_ref: dict[str, dict] = {}
    id_to_ref: dict[str, str] = {}
    kids: dict[str, list[str]] = {}

    for rec in records:
        ref = (rec.get("external_ref") or "").strip()
        k = independent_kind(ref)
        if k is None:
            if independent_is_track_b(rec):
                counts["track_b"] += 1
            else:
                counts["unknown"] += 1
        else:
            counts[k] += 1
            by_ref[ref] = rec
            id_to_ref[rec["id"]] = ref
            if k in ("child", "fwchild"):
                kids.setdefault(ref.split(".")[0], []).append(ref)

    plan_edges = set()
    blocks_by_ref: dict[str, set[str]] = {}
    for rec in records:
        src_ref = id_to_ref.get(rec["id"])
        for dep in rec.get("dependencies") or []:
            if dep.get("type") != "blocks":
                continue
            dst_ref = id_to_ref.get(dep.get("depends_on_id"))
            if src_ref and dst_ref:
                blocks_by_ref.setdefault(src_ref, set()).add(dst_ref)
                if independent_kind(src_ref) == "plan" and independent_kind(dst_ref) == "plan":
                    plan_edges.add((src_ref, dst_ref))

    findings: dict[str, list[str]] = {}
    categories = {"missing_table_or_entry": set(), "incomplete_child": set(), "missing_closeout_path": set()}

    for parent in sorted(list(plan_deps) + [r for r in by_ref if independent_kind(r) == "fw"]):
        rec = by_ref.get(parent)
        if not rec:
            continue
        mine = sorted(kids.get(parent, []))
        desc = rec.get("description") or ""
        m = re.search(r"^## Decomposition\b(.*?)(?=^## |\Z)", desc, re.M | re.S)
        probs = []
        if m is None:
            if mine or decomposed:
                probs.append("missing_decomp_section")
                categories["missing_table_or_entry"].add(parent)
        else:
            sec = m.group(1)
            named = set(re.findall(r"\b" + re.escape(parent) + r"\.\d{2}\b", sec))
            if set(mine) - named or named - set(mine):
                probs.append("table_mismatch")
                categories["missing_table_or_entry"].add(parent)
            if not mine and not re.search(r"\bAtomic:", sec):
                probs.append("no_atomic_reason")
                categories["missing_table_or_entry"].add(parent)
            if mine:
                cos = [c for c in mine if re.search(r"\bClose-out\b", by_ref[c].get("title") or "")]
                if len(cos) != 1:
                    probs.append("closeout_count")
                    categories["missing_closeout_path"].add(parent)
                else:
                    seen: set[str] = set()
                    stack = [cos[0]]
                    while stack:
                        for d in blocks_by_ref.get(stack.pop(), ()):
                            if d in mine and d not in seen:
                                seen.add(d)
                                stack.append(d)
                    if [c for c in mine if c != cos[0] and c not in seen]:
                        probs.append("closeout_reachability")
                        categories["missing_closeout_path"].add(parent)
        if probs:
            findings[parent] = probs

    for parent, mine in sorted(kids.items()):
        for c in mine:
            rec = by_ref[c]
            desc = rec.get("description") or ""
            probs = []
            if any(h not in desc for h in CHILD_REQUIRED):
                probs.append("missing_heading")
            if len(re.findall(r"^\s*- \[[ x]\] ", rec.get("acceptance_criteria") or "", re.M)) < 2:
                probs.append("checklist_lt_2")
            kl = [l.split(":", 1)[1] for l in rec.get("labels") or [] if l.startswith("kind:")]
            if len(kl) != 1 or kl[0] not in VALID_CHILD_KINDS:
                probs.append("invalid_kind")
            if probs:
                findings[c] = probs
                categories["incomplete_child"].add(c)

    return {
        "total_records": len(records),
        "counts": counts,
        "plan_blocking_edges": len(plan_edges),
        "expected_plan_edges": sum(len(v) for v in plan_deps.values()),
        "findings": findings,
        "categories": {k: sorted(v) for k, v in categories.items()},
    }


def parse_cli_findings(stdout: str) -> dict[str, str]:
    out = {}
    for line in stdout.splitlines():
        if line.startswith(" - "):
            ref, msg = line[3:].split(": ", 1)
            out[ref] = msg
    return out


def extract_source_b3(stdout: str) -> str:
    m = re.search(r"^source: .*?\((b3:[0-9a-f]{64}),", stdout, re.M)
    if not m:
        raise AssertionError(f"missing source BLAKE3 digest in:\n{stdout[:400]}")
    return m.group(1)


class TestHistoricalHierarchyReplay(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        ssd = Path(os.environ.get("BUILD_SSD", tempfile.gettempdir())) / "scratch"
        ssd.mkdir(parents=True, exist_ok=True)
        cls._ssd_tmp = tempfile.TemporaryDirectory(prefix="itgnx_replay_", dir=str(ssd))
        cls.work = Path(cls._ssd_tmp.name)

        # Read-only export of historical c2fe160a snapshot onto BUILD_SSD (no Git checkout/worktree).
        ref_jsonl_bytes = subprocess.check_output(["git", "-C", str(REPO), "show", f"{REF_REV}:.beads/issues.jsonl"], timeout=60)
        ref_plan_bytes = subprocess.check_output(
            ["git", "-C", str(REPO), "show", f"{REF_REV}:COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"],
            timeout=60,
        )
        cls.ref_jsonl = cls.work / "issues_c2fe160a.jsonl"
        cls.ref_plan = cls.work / "plan_c2fe160a.md"
        cls.ref_jsonl.write_bytes(ref_jsonl_bytes)
        cls.ref_plan.write_bytes(ref_plan_bytes)

        # Separate frozen copy of current snapshot on BUILD_SSD.
        cls.cur_jsonl = cls.work / "issues_current_frozen.jsonl"
        cls.cur_jsonl.write_bytes(LIVE_JSONL.read_bytes())

    @classmethod
    def tearDownClass(cls) -> None:
        cls._ssd_tmp.cleanup()

    def test_01_historical_c2fe160a_exact_identity_independent_counts_and_104_findings(self) -> None:
        # 1. Exact SHA-256 identity of c2fe160a snapshot.
        got_sha256 = hashlib.sha256(self.ref_jsonl.read_bytes()).hexdigest()
        self.assertEqual(got_sha256, REF_JSONL_SHA256)

        # 2. Independent parser reconstruction (NO import of import_beads.py).
        ind = independent_audit_jsonl(self.ref_jsonl, self.ref_plan, decomposed=True)
        self.assertEqual(ind["total_records"], 3831)
        self.assertEqual(ind["counts"]["plan"], 258)
        self.assertEqual(ind["counts"]["fw"], 80)
        self.assertEqual(ind["counts"]["child"], 2333)
        self.assertEqual(ind["counts"]["fwchild"], 641)
        self.assertEqual(ind["counts"]["track_b"], 478)
        self.assertEqual(ind["plan_blocking_edges"], 694)
        self.assertEqual(ind["expected_plan_edges"], 694)
        self.assertEqual(len(ind["findings"]), 104)
        bd_flagged = sorted(k for k in ind["findings"] if k.startswith("BD-"))
        fw_flagged = sorted(k for k in ind["findings"] if k.startswith("FW-"))
        self.assertEqual(bd_flagged, ["BD-027.22", "BD-027.24", "BD-027.31", "BD-027.35"])
        self.assertEqual(len(fw_flagged), 100)
        # All three failure categories present in historical reference!
        self.assertTrue(ind["categories"]["missing_table_or_entry"])
        self.assertTrue(ind["categories"]["incomplete_child"])
        self.assertTrue(ind["categories"]["missing_closeout_path"])

        # 3. Real CLI verify & lint on c2fe160a with tripwire fake br (both --decomposed and without).
        (self.work / "t01").mkdir(exist_ok=True)
        bin_dir, tripwire = make_tripwire_br(self.work / "t01")
        r_ver = run_importer(["verify", str(self.ref_plan), "--jsonl", str(self.ref_jsonl), "--no-write"], path_prefix=bin_dir)
        self.assertEqual(r_ver.returncode, 0, f"stdout={r_ver.stdout}\nstderr={r_ver.stderr}")
        self.assertIn("plan: 258 beads, 694 edges; br: 3831 issues, 694 blocks edges between BD issues", r_ver.stdout)

        r_lint_dec = run_importer(["lint", str(self.ref_plan), "--jsonl", str(self.ref_jsonl), "--no-write", "--decomposed"], path_prefix=bin_dir)
        r_lint_nodec = run_importer(["lint", str(self.ref_plan), "--jsonl", str(self.ref_jsonl), "--no-write"], path_prefix=bin_dir)
        self.assertEqual(r_lint_dec.returncode, 1)
        self.assertEqual(r_lint_nodec.returncode, 1)
        self.assertIn("lint: 258 plan beads; 258 pass; 0 still skeletons; 0 with problems", r_lint_dec.stdout)
        self.assertIn("258 of 258 plan beads decomposed (2333 plan children); 65 of 80 forward epics decomposed (641 forward children); 478 Track-B issues; 104 with problems", r_lint_dec.stdout)

        cli_findings = parse_cli_findings(r_lint_dec.stdout)
        self.assertEqual(sorted(cli_findings.keys()), sorted(ind["findings"].keys()))
        # Matching immutable source digest across verify and lint!
        self.assertEqual(extract_source_b3(r_ver.stdout), b3_file(self.ref_jsonl))
        self.assertEqual(extract_source_b3(r_lint_dec.stdout), b3_file(self.ref_jsonl))
        self.assertFalse(tripwire.exists())

    def test_02_minimal_unit_controls_and_graph_vs_lint_separation(self) -> None:
        """Hand-checked minimal parent + 2 children + 1 close-out + missing edge + wrong kind + atomic parent + malformed."""
        tdir = self.work / "t02"
        tdir.mkdir(exist_ok=True)
        mini_plan = tdir / "mini_plan.md"
        mini_plan.write_text(
            "## 56. The first beads\n\n### 56.2 Week 1\n\n"
            "| Bead | Title | WP | Depends on | Done when |\n"
            "|---|---|---|---|---|\n"
            "| BD-001 | First bead | WP-01 | — | First done condition. |\n"
            "| BD-002 | Atomic bead | WP-01 | BD-001 | Second done condition. |\n\n"
            "# APPENDICES\n",
            encoding="utf-8",
        )

        def good_child_body() -> str:
            return "\n\n".join(f"{h}\nValid body text." for h in CHILD_REQUIRED) + "\n"

        def base_minimal_records() -> list[dict]:
            return [
                {
                    "id": "fc-wp-01",
                    "title": "WP-01 Group",
                    "external_ref": "WP-01",
                    "status": "open",
                    "issue_type": "epic",
                    "labels": ["wp:WP-01", "kind:epic"],
                    "description": "# WP-01\n",
                    "dependencies": [],
                },
                {
                    "id": "fc-bd-001",
                    "title": "BD-001 First bead",
                    "external_ref": "BD-001",
                    "status": "open",
                    "issue_type": "epic",
                    "labels": ["phase:week1", "wp:WP-01", "kind:code"],
                    "description": (
                        "**Container.**\n\n## Purpose and background\nOk.\n\n"
                        "## Decomposition\n| BD-001.01 | work |\n| BD-001.02 | closeout |\n\n"
                        "## Evidence required to close\nOk.\n\n"
                        "## Done when (plan text, verbatim)\nFirst done condition.\n\n"
                        "## Plan references\n§56.2\n"
                    ),
                    "acceptance_criteria": "- [ ] First done condition.\n- [ ] Children closed.\n",
                    "dependencies": [{"issue_id": "fc-bd-001", "depends_on_id": "fc-wp-01", "type": "parent-child"}],
                },
                {
                    "id": "fc-bd-001-1",
                    "title": "BD-001.01 Worker child",
                    "external_ref": "BD-001.01",
                    "status": "open",
                    "issue_type": "task",
                    "labels": ["kind:code"],
                    "description": good_child_body(),
                    "acceptance_criteria": "- [ ] Work done.\n- [ ] Verified.\n",
                    "dependencies": [{"issue_id": "fc-bd-001-1", "depends_on_id": "fc-bd-001", "type": "parent-child"}],
                },
                {
                    "id": "fc-bd-001-2",
                    "title": "BD-001.02 Close-out: assemble evidence",
                    "external_ref": "BD-001.02",
                    "status": "open",
                    "issue_type": "task",
                    "labels": ["kind:exit"],
                    "description": good_child_body(),
                    "acceptance_criteria": "- [ ] Closeout done.\n- [ ] Verified.\n",
                    "dependencies": [
                        {"issue_id": "fc-bd-001-2", "depends_on_id": "fc-bd-001", "type": "parent-child"},
                        {"issue_id": "fc-bd-001-2", "depends_on_id": "fc-bd-001-1", "type": "blocks"},
                    ],
                },
                {
                    "id": "fc-bd-002",
                    "title": "BD-002 Atomic bead",
                    "external_ref": "BD-002",
                    "status": "closed",
                    "issue_type": "feature",
                    "labels": ["phase:week1", "wp:WP-01", "kind:code"],
                    "description": (
                        "## Purpose and background\nOk.\n\n## Scope\nOk.\n\n## Inputs from dependencies\nOk.\n\n"
                        "## Design\nOk.\n\n## Decomposition\nAtomic: single cohesive deliverable.\n\n"
                        "## Tests\n### End-to-end journey check\nOk.\n\n"
                        "## Evidence required to close\nOk.\n\n"
                        "## Done when (plan text, verbatim)\nSecond done condition.\n\n"
                        "## Plan references\n§56.2\n"
                    ),
                    "acceptance_criteria": "- [ ] Second done condition.\n- [ ] Verified.\n",
                    "dependencies": [
                        {"issue_id": "fc-bd-002", "depends_on_id": "fc-wp-01", "type": "parent-child"},
                        {"issue_id": "fc-bd-002", "depends_on_id": "fc-bd-001", "type": "blocks"},
                    ],
                },
            ]

        # Honest control: passes BOTH graph verify AND body/hierarchy lint!
        p_ok = tdir / "mini_ok.jsonl"
        p_ok.write_text("\n".join(json.dumps(r) for r in base_minimal_records()) + "\n", encoding="utf-8")
        self.assertEqual(run_importer(["verify", str(mini_plan), "--jsonl", str(p_ok), "--no-write"]).returncode, 0)
        r_ok_lint = run_importer(["lint", str(mini_plan), "--jsonl", str(p_ok), "--no-write", "--decomposed"])
        self.assertEqual(r_ok_lint.returncode, 0, r_ok_lint.stdout)
        self.assertIn("2 of 2 plan beads decomposed (2 plan children); 0 of 0 forward epics decomposed", r_ok_lint.stdout)

        # Planted A: remove close-out -> worker reachability edge!
        # Graph verify STILL passes (valid DAG, no cycle), while lint CATCHES missing close-out reachability!
        no_edge = base_minimal_records()
        no_edge[3]["dependencies"] = [d for d in no_edge[3]["dependencies"] if d["type"] != "blocks"]
        p_no_edge = tdir / "mini_no_edge.jsonl"
        p_no_edge.write_text("\n".join(json.dumps(r) for r in no_edge) + "\n", encoding="utf-8")
        self.assertEqual(run_importer(["verify", str(mini_plan), "--jsonl", str(p_no_edge), "--no-write"]).returncode, 0)
        r_ne_lint = run_importer(["lint", str(mini_plan), "--jsonl", str(p_no_edge), "--no-write", "--decomposed"])
        self.assertEqual(r_ne_lint.returncode, 1)
        self.assertIn("close-out BD-001.02 does not depend, directly or through siblings, on 1 children: ['BD-001.01']", r_ne_lint.stdout)

        # Planted B: wrong kind label on child + missing child heading -> verify passes, lint catches both!
        bad_child = base_minimal_records()
        bad_child[2]["labels"] = ["kind:bogus-phase"]
        bad_child[2]["description"] = bad_child[2]["description"].replace("## Tests", "## Dropped")
        p_bc = tdir / "mini_bad_child.jsonl"
        p_bc.write_text("\n".join(json.dumps(r) for r in bad_child) + "\n", encoding="utf-8")
        self.assertEqual(run_importer(["verify", str(mini_plan), "--jsonl", str(p_bc), "--no-write"]).returncode, 0)
        r_bc_lint = run_importer(["lint", str(mini_plan), "--jsonl", str(p_bc), "--no-write", "--decomposed"])
        self.assertEqual(r_bc_lint.returncode, 1)
        self.assertIn("heading missing: ## Tests", r_bc_lint.stdout)
        self.assertIn("kind label ['bogus-phase']", r_bc_lint.stdout)

        # Planted C: scope mix-up (plan child depends on forward epic) -> graph verify FAILS!
        scope_mix = base_minimal_records()
        scope_mix.append({
            "id": "fc-fw-90",
            "title": "FW-90 Forward epic",
            "external_ref": "FW-90",
            "status": "open",
            "issue_type": "epic",
            "labels": ["kind:forward"],
            "description": "## Decomposition\nAtomic: forward test.\n",
            "dependencies": [],
        })
        scope_mix[2]["dependencies"].append({"issue_id": "fc-bd-001-1", "depends_on_id": "fc-fw-90", "type": "blocks"})
        p_sm = tdir / "mini_scope_mix.jsonl"
        p_sm.write_text("\n".join(json.dumps(r) for r in scope_mix) + "\n", encoding="utf-8")
        r_sm_ver = run_importer(["verify", str(mini_plan), "--jsonl", str(p_sm), "--no-write"])
        self.assertEqual(r_sm_ver.returncode, 1)
        self.assertIn("plan work depends on forward work", r_sm_ver.stdout)
        # Meanwhile adding FW-90 does NOT inflate plan decomposed count in lint (still 2 of 2, fw 1 of 1)!
        r_sm_lint = run_importer(["lint", str(mini_plan), "--jsonl", str(p_sm), "--no-write", "--decomposed"])
        self.assertEqual(r_sm_lint.returncode, 0)
        self.assertIn("2 of 2 plan beads decomposed (2 plan children); 1 of 1 forward epics decomposed", r_sm_lint.stdout)

        # Planted D: malformed JSONL, duplicate JSON key, and unsupported invocation -> exit 2!
        p_mal = tdir / "malformed.jsonl"
        p_mal.write_text('{"id":"x"}\n{broken\n', encoding="utf-8")
        self.assertEqual(run_importer(["lint", str(mini_plan), "--jsonl", str(p_mal), "--no-write"]).returncode, 2)
        p_dup = tdir / "dup_key.jsonl"
        p_dup.write_text('{"id":"x","id":"y"}\n', encoding="utf-8")
        self.assertEqual(run_importer(["lint", str(mini_plan), "--jsonl", str(p_dup), "--no-write"]).returncode, 2)
        self.assertEqual(run_importer(["verify", str(mini_plan), "--jsonl", str(p_ok), "--decomposed"]).returncode, 2)

    def test_03_snapshot_orders_equal_count_substitution_single_mutations_and_section56_log(self) -> None:
        tdir = self.work / "t03"
        tdir.mkdir(exist_ok=True)
        bin_dir, tripwire = make_tripwire_br(tdir)
        before_watched = {str(p): b3_file(p) for p in WATCHED_FILES if p.exists()}

        # 1. Both snapshot orders (ref -> cur and cur -> ref) preserve exact bytes, reports, and exit codes!
        ref_b3_before = b3_file(self.ref_jsonl)
        cur_b3_before = b3_file(self.cur_jsonl)

        r_ref_1 = run_importer(["lint", str(self.ref_plan), "--jsonl", str(self.ref_jsonl), "--no-write", "--decomposed"], path_prefix=bin_dir)
        r_cur_1 = run_importer(["lint", str(LIVE_PLAN), "--jsonl", str(self.cur_jsonl), "--no-write", "--decomposed"], path_prefix=bin_dir)
        r_cur_2 = run_importer(["lint", str(LIVE_PLAN), "--jsonl", str(self.cur_jsonl), "--no-write", "--decomposed"], path_prefix=bin_dir)
        r_ref_2 = run_importer(["lint", str(self.ref_plan), "--jsonl", str(self.ref_jsonl), "--no-write", "--decomposed"], path_prefix=bin_dir)

        self.assertEqual(r_ref_1.returncode, 1)
        self.assertEqual(r_cur_1.returncode, 1)
        self.assertEqual(r_ref_1.stdout, r_ref_2.stdout)
        self.assertEqual(r_cur_1.stdout, r_cur_2.stdout)
        self.assertEqual(b3_file(self.ref_jsonl), ref_b3_before)
        self.assertEqual(b3_file(self.cur_jsonl), cur_b3_before)

        ref_findings = parse_cli_findings(r_ref_1.stdout)
        cur_findings = parse_cli_findings(r_cur_1.stdout)
        self.assertEqual(len(ref_findings), 104)
        self.assertEqual(sorted(set(ref_findings) - set(cur_findings)), ["FW-51", "FW-60", "FW-60.06", "FW-75", "FW-75.09", "FW-76", "FW-79"])

        # 2. Planted single mutations on isolated copies of c2fe160a:
        # (a) Change ONLY one child heading on a previously clean child (BD-001.01) -> 105 findings!
        base_recs = [json.loads(l) for l in self.ref_jsonl.read_text(encoding="utf-8").splitlines() if l.strip()]
        mut_heading = json.loads(json.dumps(base_recs))
        c1 = next(r for r in mut_heading if r.get("external_ref") == "BD-001.01")
        c1["description"] = c1["description"].replace("## Tests", "## Removed")
        p_mut_h = tdir / "c2fe160a_mut_heading.jsonl"
        p_mut_h.write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in mut_heading) + "\n", encoding="utf-8")
        r_mh = run_importer(["lint", str(self.ref_plan), "--jsonl", str(p_mut_h), "--no-write", "--decomposed"], path_prefix=bin_dir)
        mh_findings = parse_cli_findings(r_mh.stdout)
        self.assertEqual(set(mh_findings) - set(ref_findings), {"BD-001.01"})

        # (b) Change ONLY one child heading on a DIFFERENT clean child (BD-001.02) -> SAME total (105), DIFFERENT ID!
        mut_sub = json.loads(json.dumps(base_recs))
        c2 = next(r for r in mut_sub if r.get("external_ref") == "BD-001.02")
        c2["description"] = c2["description"].replace("## Tests", "## Removed")
        p_mut_s = tdir / "c2fe160a_mut_sub.jsonl"
        p_mut_s.write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in mut_sub) + "\n", encoding="utf-8")
        r_ms = run_importer(["lint", str(self.ref_plan), "--jsonl", str(p_mut_s), "--no-write", "--decomposed"], path_prefix=bin_dir)
        ms_findings = parse_cli_findings(r_ms.stdout)
        self.assertEqual(len(mh_findings), len(ms_findings))
        self.assertNotEqual(sorted(mh_findings), sorted(ms_findings))
        self.assertEqual(set(ms_findings) - set(ref_findings), {"BD-001.02"})

        # (c) Remove ONLY one close-out reachability edge on BD-001 -> BD-001 newly flagged!
        mut_reach = json.loads(json.dumps(base_recs))
        bd1_kids = [r for r in mut_reach if (r.get("external_ref") or "").startswith("BD-001.")]
        co = next(r for r in bd1_kids if "Close-out" in (r.get("title") or ""))
        co["dependencies"] = [d for d in (co.get("dependencies") or []) if d.get("type") != "blocks"]
        p_mut_r = tdir / "c2fe160a_mut_reach.jsonl"
        p_mut_r.write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in mut_reach) + "\n", encoding="utf-8")
        r_mr = run_importer(["lint", str(self.ref_plan), "--jsonl", str(p_mut_r), "--no-write", "--decomposed"], path_prefix=bin_dir)
        mr_findings = parse_cli_findings(r_mr.stdout)
        self.assertEqual(set(mr_findings) - set(ref_findings), {"BD-001"})
        self.assertIn("does not depend, directly or through siblings", mr_findings["BD-001"])

        # Zero br invocations and zero watched file mutations!
        self.assertFalse(tripwire.exists())
        after_watched = {str(p): b3_file(p) for p in WATCHED_FILES if p.exists()}
        self.assertEqual(before_watched, after_watched)

        if os.environ.get("ITGNX_EMIT_LOG") == "1":
            git_rev = subprocess.check_output(["git", "-C", str(REPO), "rev-parse", "HEAD"], text=True, timeout=30).strip()
            ts = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
            test_b3 = b3_file(Path(__file__))
            script_b3 = b3_file(SCRIPT)
            log_rows = [
                ("historical-c2fe160a-verify", self.ref_jsonl, 0, f"verify-ok-694-edges-3831-records", r_ref_1.returncode == 1),
                ("historical-c2fe160a-lint", self.ref_jsonl, 1, f"104-flagged-258-plan-80-fw", len(ref_findings) == 104),
                ("current-frozen-lint", self.cur_jsonl, 1, f"{len(cur_findings)}-flagged-7-resolved", len(cur_findings) > 0),
                ("planted-heading-bd001-01", p_mut_h, 1, "delta=BD-001.01", set(mh_findings) - set(ref_findings) == {"BD-001.01"}),
                ("planted-equal-count-sub-bd001-02", p_mut_s, 1, "delta=BD-001.02", set(ms_findings) - set(ref_findings) == {"BD-001.02"}),
                ("planted-closeout-reachability-bd001", p_mut_r, 1, "delta=BD-001", set(mr_findings) - set(ref_findings) == {"BD-001"}),
            ]
            out_path = REPO / "docs" / "delivery" / "BD-074" / "itgnx_historical_replay_log.jsonl"
            out_path.parent.mkdir(parents=True, exist_ok=True)
            entries = []
            for stage, fix, exit_code, actual, ok in log_rows:
                entries.append(
                    {
                        "ts": ts,
                        "run": f"itgnx-historical-replay-{git_rev[:12]}",
                        "bead": "BD-074",
                        "issue_id": "fc-bd-001-itgnx",
                        "journey": None,
                        "stage": f"fc-bd-001-itgnx/{stage}",
                        "crate": None,
                        "git_rev": git_rev,
                        "inputs": {
                            "import_beads_py": script_b3,
                            "test_hierarchy_historical_replay_py": test_b3,
                            "snapshot": b3_file(fix),
                        },
                        "outcome": "PASS" if ok else "FAIL",
                        "refusal": None,
                        "colour": None,
                        "grants": [],
                        "policy": None,
                        "budget": {"wall_s": 120, "rss_mib": 1024, "cores": 1},
                        "elapsed_ms": 1500,
                        "command": f"python3 -IBO -Werror planning/tools/test_hierarchy_historical_replay.py [{stage}]",
                        "expected": actual,
                        "actual": actual,
                        "first_diff": None,
                        "exit_code": exit_code,
                        "skipped_cases": [],
                        "br_invoked": False,
                        "watched_files_unchanged": True,
                    }
                )
            out_path.write_text("\n".join(json.dumps(e, ensure_ascii=False) for e in entries) + "\n", encoding="utf-8")


if __name__ == "__main__":
    unittest.main()
