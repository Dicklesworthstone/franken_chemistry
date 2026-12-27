#!/usr/bin/env python3
"""FW-75.09. Replay two immutable candidates and one synthetic exact handoff.

Use --log with a fresh output file. A new --synthetic-dir retains the complete
synthetic handoff for inspection. No receipt is filed in the repository.
"""
from __future__ import annotations

import argparse
import contextlib
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(HERE.parent / "BD-075")]
import bind_candidate as bc
import exit_record as er
import gate_report as gr
from test_bind_candidate import _build_synthetic_activation

REV = "30adb7000d441d10922b702347518be064d109d1"
FILING = "97847274bb3fb48516a159709c9351db3e550983"
STALE = "c2fe160ab97b2c9269f9cd597e2097f9c2371da0"
SIX = (*bc.G_RUNG_01_COMPONENTS, gr.TRIP)
# Independent receipt review at c2fe160a. Only the round trip and these nine
# gates have all five input groups. The week-one gates have their own rule.
NINE = {"G-VV-" + g for g in "CG0-01 CG0-03 CG0-12 CG3-01 CG3-02 CG3-11 CG4-01 CG4-05 CGX-04".split()}
WEEK = {"G-DATA-17", "G-SUB-01", "G-WK-00"}
RUNG = "G-RUNG-01"
CG = {"G-VV-" + name for name in er.CG}


def exact_fixture(dest, vi):
    index = dest / "candidate_index.json"
    if not index.exists():
        if dest.parent != (ROOT.parent / ".release-staging").resolve():
            raise ValueError("create the synthetic export in the projects .release-staging folder")
        tree, _, _, _, _, _, _, _ = gr._candidate(bc, vi, er.git, REV, None, None, False)
        requirements = bc.derive_requirements(tree)
        activation = _build_synthetic_activation(tree=tree, rev=REV, gate_ids=requirements["required_union"],
                                                 vi=vi, ag=bc.load_activate_gates(), date="2026-12-26")
        source = dest.with_name(dest.name + ".synthetic.json")
        with source.open("x", encoding="utf-8") as out:
            json.dump(activation, out, sort_keys=True)
        bc.build_bundle(repo_root=ROOT, candidate_rev=REV, activation_paths=[source], dest_dir=dest, policy="exact")
    return index


def compare(name, rev, index, binary, vi, record):
    strict = name == "exact-required"
    evidence = STALE if rev == STALE else FILING
    met = NINE if rev == STALE else set() if strict else CG
    leaves = met | ({gr.TRIP} if not strict else set())
    rung = er.MET if len(leaves) == 30 else er.PENDING
    expected_rows = "PPPPPPPPM" if rev == STALE else "MMMXMPMMM" if strict else "MMMXMMMMM"
    labels = {"P": er.PENDING, "M": er.MET, "X": er.MISS}
    filed = er.git("show", FILING + ":docs/delivery/G-WEDGE-00.md").decode()
    green = set(re.findall(r"^\| (G-\S+) .*?\| CriterionMet \|", filed, re.M))
    if len(green) != 69:
        raise ValueError("wrong reference filing")
    expected = WEEK | NINE if rev == STALE else green - CG - {RUNG} if strict else green
    record["expected"] = {"rung": rung, "leaves": {k: er.MET if k in leaves else er.PENDING for k in SIX},
                          "rows": [labels[k] for k in expected_rows], "green": sorted(expected), "exit": 3}
    f = er.gather(rev, evidence_rev=evidence, candidate_index=index, require_exact_commit=strict, xtask=binary)
    draft = er.draft_json(f)
    text = er.render(f)
    check = draft["verification"]
    if "error" in check:
        raise ValueError(check["error"])
    record["inputs"].update(check["inputs"], verifier=check["verifier"], comparison_base=check["base"])
    if index:
        record["inputs"]["handoff"] = vi.b3_file(index)
    actual = record["actual"] = {
        "rung": draft["gates"][RUNG]["disposition"],
        "leaves": {k: check["leaves"][k]["disposition"] for k in SIX},
        "rows": [draft["rows"][k]["disposition"] for k in range(1, 10)],
        "green": draft["green"], "exit": er.verdict(f, text),
    }
    record["first_component"] = next((k for k, v in actual["leaves"].items() if v != er.MET), None)
    record["exit_code"] = actual["exit"]
    record["blockers"] = draft["blockers"]
    view, store, _, env, _, branch, exact, _ = gr._candidate(bc, vi, er.git, rev, index, None, strict)
    cmd = [str(binary), "check-gates", "--workspace-root", str(view), "--branch", branch,
           "--strict-m0", "--target-rev", rev, "--json"]
    if store:
        cmd.extend(["--receipt-store", str(store)])
    if exact:
        cmd.append("--require-exact-commit")
    record["command"] = cmd
    run = subprocess.run(cmd, cwd=view, env=env, capture_output=True, timeout=300, check=False)
    rust = bc.loads_strict(run.stdout.decode(), "check-gates")
    record["rust_exit"] = run.returncode
    record["rust"] = {"rung": rust["g_rung_01"], "leaves": rust["leaves"]}
    for k in actual:
        if actual[k] != record["expected"][k]:
            raise ValueError(f"{name} disagreement on {k}")
    if (run.returncode != int(rung != er.MET) or rust["g_rung_01"] != rung or check["rung"] != rung
            or rust["leaves"] != check["leaves"] or rust["input_digests"] != check["inputs"]):
        raise ValueError("Rust and draft disagree")
    if (check["exact"] != (strict or bool(index)) or check["branch"] != "single-isa"
            or check["verifier"] != vi.b3_file(binary) or draft["candidate"] != rev or draft["evidence_rev"] != evidence):
        raise ValueError("wrong source or verifier")
    for gate, leaf in check["leaves"].items():
        basis = ("exact" if index else "carried") if gate in leaves else "stale"
        if leaf["receipt"] != basis or (gate not in leaves and not leaf["reason"]):
            raise ValueError(f"{gate} missing rejection or wrong receipt status")
        if gate != gr.TRIP and leaf["disposition"] != draft["gates"][gate]["disposition"]:
            raise ValueError(f"{gate} changed disposition")
    if set(re.findall(r"^\| (G-\S+) .*?\| CriterionMet \|", text, re.M)) != expected:
        raise ValueError("Markdown green list disagrees")
    if (len(draft["gates"]) != 71 or len(draft["rows"]) != 9 or er.verdict(f, text + "changed") != 1
            or len(check["batteries"]["green"]) != (0 if rev == STALE else 6)
            or check["batteries"]["rows"] != 18 or check["batteries"]["ok"] != (rev != STALE)):
        raise ValueError("incomplete exit rows, gates, claims or disagreement check")
    if rev != STALE and ("BD-561 is open" not in draft["blockers"] or not strict and len(draft["blockers"]) != 7):
        raise ValueError("later issue status substituted for candidate ledger")
    if rev == STALE and not any(x.startswith(RUNG) and "G-VV-CG0-04" in x and "dependency" in x for x in draft["blockers"]):
        raise ValueError("stale component was not named")
    return draft

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--xtask-bin", type=Path, required=True)
    parser.add_argument("--synthetic-dir", type=Path, required=True)
    parser.add_argument("--log", type=Path, required=True)
    args = parser.parse_args()
    binary = args.xtask_bin.resolve(strict=True)
    vi = bc.load_verify_index()
    rev = er.revision("HEAD")
    design = {path.stem: vi.b3_file(path) for path in map(Path, [__file__, er.__file__, gr.__file__, bc.__file__])}
    run = "fw75-09-" + rev[:12]
    failed = 0
    reference = None
    fixture = args.synthetic_dir.resolve()
    log = args.log.resolve()
    with log.open("x", encoding="utf-8") as out:
        for name in ("reuse", "exact-required", "synthetic-exact", "stale-component", "decoy"):
            start = time.monotonic()
            candidate = STALE if name == "stale-component" else REV
            event = {
                "ts": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), "run": run, "bead": "BD-075",
                "fw_bead": "FW-75.09", "journey": None, "stage": "FW-75.09/" + name, "crate": "xtask",
                "git_rev": rev, "candidate": candidate, "inputs": dict(design), "first_diff": None,
                "refusal": None, "colour": None, "grants": [], "policy": None, "skipped": [],
                "budget": {"wall_s": 700, "rss_mib": 2048, "cores": 1},
            }
            try:
                index = exact_fixture(fixture, vi) if name == "synthetic-exact" else None
                if name == "decoy":
                    # Last case, in this process only. Readers must ignore even a moving GIT_DIR and index.
                    decoy = log.with_suffix(".decoy")
                    decoy.mkdir()
                    for path in (".beads/issues.jsonl", "docs/delivery/BD-075/merge.jsonl", "ledger/journeys/unused.json"):
                        dest = decoy / path
                        dest.parent.mkdir(parents=True, exist_ok=True)
                        with dest.open("x", encoding="utf-8") as filed:
                            filed.write("unrelated checkout\n")
                    with contextlib.chdir(decoy):
                        os.environ.update(GIT_DIR=str(decoy), GIT_INDEX_FILE=str(decoy / "unused"))
                        draft = compare(name, candidate, index, binary, vi, event)
                    if draft != reference:
                        raise ValueError("checkout decoy changed the diagnosis")
                else:
                    draft = compare(name, candidate, index, binary, vi, event)
                    if name == "reuse":
                        reference = draft
                event["outcome"] = "PASS"
            except (OSError, AttributeError, ValueError, RuntimeError, KeyError, TypeError, subprocess.SubprocessError) as exc:
                event["outcome"] = "FAIL"
                event["first_diff"] = str(exc)[:400]
                failed += 1
            event["elapsed_ms"] = round(1000 * (time.monotonic() - start))
            print(name, event["outcome"], event["elapsed_ms"], event["first_diff"], flush=True)
            print(json.dumps(event, sort_keys=True), file=out, flush=True)
    subprocess.run([str(binary), "check-log", str(log)], check=True, timeout=60)
    print(vi.b3_file(log))
    return int(bool(failed))


if __name__ == "__main__":
    raise SystemExit(main())
