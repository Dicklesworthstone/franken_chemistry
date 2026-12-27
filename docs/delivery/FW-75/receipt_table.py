#!/usr/bin/env python3
"""Replay FW-75.10 through the production handoff, Rust commands and exit draft.

Run test_receipt_table.py on the live log and compiled Rust test transcript
for the exhaustive tables. No measurement or qualification is produced.
"""
from __future__ import annotations

import argparse
from collections import Counter
from datetime import datetime, timezone
import itertools
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_composite_parity as parity
from test_exit_verification import (
    CG, FILING, NINE, REV, ROOT, RUNG, SIX, STALE, WEEK, bc, er, exact_fixture, gr,
)

ANCESTOR = "56775f296799b18a0e5f0e6e96650f664de8f018"
TRANSITIVE = "crates/fchem-elements/src/lib.rs"
G04 = "G-VV-CG0-04"
TRIP = "G-RUNG-01/round-trip"
POSITIONS = ("G-VV-CG0-01", G04, "G-VV-CG0-12", "G-VV-CG3-01", "G-VV-CG3-02", TRIP)
MET, PENDING, MISS, NA = "CriterionMet", "Pending", "CriterionNotMet", "NotApplicable"
CODES = {MET: "M", PENDING: "P", MISS: "F"}
POLICIES = ("reuse", "exact")
PRECHECK = {
    "wrong-trip": "binding mismatch", "no-history": "incomplete handoff",
    "wrong-branch": "branch disagrees", "changed-source": "candidate bytes disagree",
    "unavailable": "xtask unavailable",
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def trials():
    yield "control", {}
    for state in ("stale", "failed", "absent", "carried"):
        for pos in POSITIONS:
            yield state + "-" + pos.split("/")[-1], {pos: state}
    yield "mixed", {G04: "stale", TRIP: "failed"}
    for name in ("bad-tag", "wrong-sha", "wrong-store", "missing-control", "unknown", "failed-record",
                 "duplicate", "omitted", "failed-parent", "extra", "claim-scope", "gate-scope", *PRECHECK):
        yield name, {}


def encoded(value):
    return (json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n").encode()


def fresh(path, raw):
    with path.open("xb") as out:
        out.write(raw)
    path.chmod(0o444)


def link_export(source, dest, omit):
    """Hard-link only immutable inputs. Write changed files on new inodes."""
    dest.mkdir()
    for src in source.rglob("*"):
        name = src.relative_to(source)
        if name.as_posix() in omit or name.parts[0] in omit:
            continue
        require(not src.is_symlink() and not src.stat().st_mode & 0o222, f"unsafe export input {name}")
        if src.is_dir():
            (dest / name).mkdir()
        else:
            require(src.is_file(), f"non-regular input {name}")
            os.link(src, dest / name)


def challenge(source, dest, name, changes, original_rows, vi):
    """Vary the selected content-addressed records, never the tracked evidence."""
    index = bc.loads_strict((source / "candidate_index.json").read_text(), "index")
    require(index["candidate_rev"] == REV and index["strict_m0_eligible"] is True
            and index["policy"] == "exact", "need the complete synthetic exact fixture")
    # Generate a separate reuse-policy diagnostic from the same fresh records.
    # Exact trials additionally request --require-exact-commit from both consumers.
    index["policy"] = "reuse"
    selected = index["bindings"]
    gates = selected["gates"]
    claims_path = Path("view") / bc.CLAIMS_REL
    claims = bc.loads_strict((source / claims_path).read_text(), "claims")
    evidence = claims["gate_evidence"]
    parent = evidence[RUNG]
    old_parent = encoded(parent)
    omit = {"candidate_index.json", claims_path.as_posix()}
    if name == "changed-source":
        omit.add("view/" + TRANSITIVE)
    if name == "no-history":
        omit.add("history")
    if name == "wrong-store":
        omit.add("bodies/" + gates[G04]["b3"][3:])
    link_export(source, dest, omit)

    def replace(gate, kind):
        cell = evidence[gate]
        entry = gates[gate]
        if kind == "absent":
            # Hold the record and all of its metadata fixed except the citation.
            # A partial handoff returns dependent claims to their own tracked bodies.
            del cell["last_run"], gates[gate]
            if gate == RUNG:
                del cell["round_trip"]["last_run"]
                selected["round_trip"] = None
            for row in claims["rows"]:
                key = row["qoi"] + "/" + gate
                if key in selected["claim_rows"]:
                    row["gate_evidence"][gate] = original_rows[row["qoi"]]["gate_evidence"][gate]
                    del selected["claim_rows"][key]
            selected["missing_required"].append(gate)
            index.update(strict_m0_eligible=False, selection_mode="diagnostic_partial")
            return
        body = bc.loads_strict((source / "bodies" / entry["b3"][3:]).read_text(), "receipt")
        if kind in ("carried", "stale"):
            body["revision"] = ANCESTOR
        if kind in ("stale", "bad-tag"):
            body["digests"]["dependency"] = "b3:" + "e" * 64
        if kind == "failed":
            body["outcomes"]["honest"] = "FAIL"
        if kind == "missing-control":
            del body["outcomes"]["planted"]
        raw = encoded(body)
        digest = vi.b3_bytes(raw)
        fresh(dest / "bodies" / digest[3:], raw)
        for obj, binding in [(cell, entry)] + ([(cell["round_trip"], selected["round_trip"])] if gate == RUNG else []):
            binding.update(b3=digest, ref="ledger:" + digest)
            obj.update(artefact_digest=digest, last_run=binding["ref"], commit=body["revision"])

    for key, kind in changes.items():
        replace(RUNG if key == TRIP else key, kind)
    if changes and TRIP not in changes:
        require(encoded(parent) == old_parent, "component test changed the parent")
    if name in ("bad-tag", "missing-control"):
        replace(G04, name)
    elif name == "wrong-sha":
        evidence[G04]["commit"] = ANCESTOR
    elif name == "wrong-store":
        fresh(dest / "bodies" / gates[G04]["b3"][3:], b"wrong store\n")
    elif name == "unknown":
        evidence[G04]["outcome"] = "PROBABLY"
    elif name == "failed-record":
        evidence[G04]["outcome"] = "FAIL"
    elif name == "wrong-trip":
        parent["round_trip"] = evidence[G04].copy()
    elif name == "duplicate":
        parent["components"].append(G04)
    elif name == "omitted":
        parent["components"].remove(G04)
    elif name == "failed-parent":
        parent["outcome"] = "FAIL"
    elif name == "extra":
        raw = b"not selected\n"
        fresh(dest / "bodies" / vi.b3_bytes(raw)[3:], raw)
    elif name in ("claim-scope", "gate-scope"):
        cell = next(r for r in claims["rows"] if r["qoi"] == "composition-closure")["gate_evidence"][G04]
        bound = selected["claim_rows"]["composition-closure/" + G04]
        if name == "claim-scope":
            bound.update(ref=gates[G04]["ref"], b3=gates[G04]["b3"])
            cell["last_run"] = bound["ref"]
        else:
            gates[G04].update(ref=bound["ref"], b3=bound["b3"])
            evidence[G04].update(last_run=bound["ref"], artefact_digest=bound["b3"])
    elif name == "changed-source":
        path = Path("view") / TRANSITIVE
        fresh(dest / path, (source / path).read_bytes() + b"\n// changed transitive input\n")
    raw = encoded(claims)
    index["digests"]["view_claims_b3"] = vi.b3_bytes(raw)
    fresh(dest / claims_path, raw)
    out = dest / "candidate_index.json"
    fresh(out, encoded(index))
    for directory in dest.rglob("*"):
        if directory.is_dir():
            directory.chmod(0o555)
    dest.chmod(0o555)
    return out


def forecast(name, changes, exact):
    """Expectations use just the planted inputs, never a result from a consumer."""
    if name in PRECHECK:
        return {"error": PRECHECK[name], "rung": PENDING if name == "unavailable" else MISS, "exit": 3}
    leaf = {k: (MET, "exact") for k in CG | {TRIP}}
    if name == "historical":
        carried = set() if exact else NINE | {TRIP}
        leaf = {k: (MET, "carried") if k in carried else (PENDING, "stale") for k in leaf}
    for key, state in changes.items():
        leaf[key] = {
            "carried": (PENDING, "stale") if exact else (MET, "carried"),
            "stale": (PENDING, "stale"), "failed": (MISS, "invalid"), "absent": (PENDING, "missing"),
        }[state]
    if name in ("failed-record", "unknown"):
        leaf[G04] = MISS, "exact"
    if name in ("bad-tag", "missing-control", "wrong-sha", "wrong-store", "gate-scope"):
        leaf[G04] = MISS, "invalid"
    rung = parity.independent_oracle(tuple(leaf[k][0] for k in POSITIONS))
    if name in ("duplicate", "omitted", "failed-parent"):
        rung = MISS
    raw = Counter(v[1] for v in leaf.values())
    states = Counter(leaf[k][0] for k in CG)
    historical = name == "historical"
    return {
        "leaves": {k: list(leaf[k]) for k in POSITIONS},
        "rung": rung, "counts": [states[k] for k in (MET, PENDING, MISS)],
        "raw": [raw["exact"], raw["carried"]], "rust_exit": int(rung != MET), "exit": 3,
        "green": (3 if historical else 39) + states[MET] + int(rung == MET),
        "rows": "PPPPPPPPM" if historical else "MMMFMMMMM",
        "claims": 0 if historical else 5 if name == "claim-scope" else 6,
        "claims_exit": int(historical or name == "claim-scope"),
    }


def refusal(name, view, binary, exact, record):
    """A rejected input must stay rejected even when a bare command can read it."""
    root = view.parent
    env = parity._env_without_git() if name == "no-history" else bc.clean_git_env(root / "history", view)
    cmd = [str(binary), "check-gates", "--workspace-root", str(view), "--json", "--target-rev", REV,
           "--branch", "dual-isa" if name == "wrong-branch" else "single-isa", "--strict-m0",
           "--receipt-store", str(root / "bodies")]
    if exact:
        cmd.append("--require-exact-commit")
    record["direct_command"] = cmd
    try:
        ran = subprocess.run(cmd, cwd=view, env=env, capture_output=True, timeout=120, check=False)
    except PermissionError:
        require(name == "unavailable", "unexpected unavailable executable")
        record["direct"] = "permission denied"
        return
    if name == "no-history" and not exact:
        require(ran.returncode == 2 and b"history" in ran.stderr, "carry permitted without ancestry")
        record["direct"] = {"exit": 2, "reason": "missing history"}
        return
    doc = bc.loads_strict(ran.stdout.decode(), "direct check-gates")
    record["direct"] = {"exit": ran.returncode, "rung": doc["g_rung_01"],
                        "rules": sorted({f["rule"] for f in doc["findings"]})}
    # Exact check-gates alone has no need for history. A candidate index always does.
    require(ran.returncode == (0 if name == "no-history" else 1), "unexpected direct verdict")
    if name in ("wrong-trip", "changed-source"):
        require(doc["g_rung_01"] == MISS, "invalid nested or transitive input passed directly")


def compare(read, binary, index, vi, name, changes, policy, record):
    exact = policy == "exact"
    expected = record["expected"] = forecast(name, changes, exact)
    branch = "dual-isa" if name == "wrong-branch" else "single-isa"
    if name == "unavailable":
        binary = index  # a regular, non-executable file
    rev, filing = (STALE, STALE) if name == "historical" else (REV, FILING)
    record.update(candidate=rev, evidence_rev=filing, receipt_policy=policy)
    if index:
        record["inputs"]["candidate_index"] = vi.b3_file(index)
    record["command"] = ["exit_record.py", "draft", rev, "--evidence-rev", filing, "--branch", branch,
                         "--xtask-bin", str(binary), "--json"]
    if index:
        record["command"] += ["--candidate-index", str(index)]
    if exact:
        record["command"].append("--require-exact-commit")
    facts = read(xtask=binary, candidate_index=index, branch=branch, require_exact_commit=exact)
    draft, text = er.draft_json(facts), er.render(facts)
    check, gates = draft["verification"], draft["gates"]
    verdict = record["exit_code"] = er.verdict(facts, text)
    record["actual"] = actual = {"rung": gates[RUNG]["disposition"], "exit": verdict}
    require(verdict == 3 and draft["blockers"], "unexpected exit verdict")
    require((draft["candidate"], draft["evidence_rev"]) == (rev, filing), "wrong revisions")
    green = set(draft["green"])
    require(green == set(re.findall(r"^\| (G-\S+) .*?\| CriterionMet \|", text, re.M)), "Markdown gate mismatch")
    require(len(gates) == 71 and len(draft["rows"]) == 9, "omitted gate or row")
    require(check["rung"] == actual["rung"], "Rust and Python composites disagree")
    if name in PRECHECK:
        message = check.get("error", "")
        require(PRECHECK[name] in message and not check["leaves"] and not green.intersection(CG | {RUNG}),
                "unverified input accepted or wrong refusal: " + message)
        require(message in text, "missing diagnostic in Markdown")
        actual["error"] = PRECHECK[name]
        record["diagnostic"] = message
        refusal(name, index.parent / "view", binary, exact, record)
    else:
        require("error" not in check, check.get("error", "no check"))
        cli, leaves, batteries = check["check_gates"], check["leaves"], check["batteries"]
        store = str(index.parent / "bodies") if index else None
        require(check["exact"] is exact and check["branch"] == branch and cli["receipt_store"] == store,
                "changed store, branch or policy")
        require(check["verifier"] == record["inputs"]["verifier"]
                and check["index"] == record["inputs"].get("candidate_index"), "wrong binary or handoff")
        record["inputs"].update(check["inputs"], comparison_base=check["base"])
        record["store"] = store
        record["reasons"] = {k: leaves[k]["reason"] for k in POSITIONS if leaves[k]["disposition"] != MET}
        record["first_component"] = next(iter(record["reasons"]), None)
        record["rules"] = sorted({x["rule"] for x in check["findings"]})
        actual.update(
            leaves={k: [leaves[k]["disposition"], leaves[k]["receipt"]] for k in POSITIONS},
            counts=[cli["m0_met"], cli["m0_pending"], cli["m0_not_met"]], rust_exit=cli["exit"],
            raw=[sum(v["receipt"] == basis for v in leaves.values()) for basis in ("exact", "carried")],
            green=len(green), rows="".join(CODES[draft["rows"][i]["disposition"]] for i in range(1, 10)),
            claims=len(batteries["green"]), claims_exit=batteries["exit"],
        )
        require(set(leaves) == CG | {TRIP} and batteries["rows"] == 18, "wrong population")
        for key in CG:
            require(leaves[key]["disposition"] == gates[key]["disposition"], "gate mismatch " + key)
        if name == "claim-scope":
            require(not any(row.endswith("/composition-closure") for row in batteries["green"]),
                    "standalone gate substituted for a quantity")
        if name == "historical":
            require(green == (WEEK if exact else WEEK | NINE), "wrong historical green gates")
        if name.startswith("stale-") or name == "mixed":
            require(("exact commit" if exact else "dependency") in next(iter(record["reasons"].values()), ""),
                    "wrong stale explanation")
        if name == "historical" and not exact:
            require("dependency" in leaves[G04]["reason"] and G04 in gates[RUNG]["why"], "missed historic defect")
        for phrase in (f"Of 30 receipt checks, {actual['raw'][0]} are exact and {actual['raw'][1]} carried.",
                       f"{cli['m0_met']} of 29 verification gates qualify.",
                       f"The BD-036 round trip is {leaves[TRIP]['disposition']}",
                       f"green batteries for {actual['claims']} of 18 claim rows.",
                       check["index"] or "tracked receipts", check["verifier"]):
            require(phrase in text, "Markdown omitted " + phrase)
    for field, want in expected.items():
        require(actual[field] == want, f"{field}: expected {want}, got {actual[field]}")


def event(stage, rev, inputs):
    return {
        "ts": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "run": "fw75-10-" + rev[:12], "bead": "BD-063", "fw_bead": "FW-75.10",
        "journey": None, "stage": "FW-75.10/" + stage, "crate": "xtask", "git_rev": rev,
        "inputs": dict(inputs), "first_diff": None, "refusal": None, "colour": None,
        "grants": [], "policy": None, "skipped": [], "budget": {"wall_s": 3000, "rss_mib": 2048, "cores": 1},
    }


def live(args, binary, vi, rev, inputs):
    source = args.fixture.resolve()
    require(source.parent == (ROOT.parent / ".release-staging").resolve(), "fixture must be in .release-staging")
    exact_fixture(source, vi)
    dest = source.parent / args.cases
    require(re.fullmatch(r"[a-zA-Z0-9_-]+", args.cases), "use a fresh staging directory name")
    dest.mkdir()
    rows = bc.loads_strict(er.git("show", REV + ":" + bc.CLAIMS_REL).decode(), "original")["rows"]
    original = {r["qoi"]: r for r in rows}
    read = er.candidate_reader(REV, evidence_rev=FILING)
    failed = 0
    with args.log.open("x", encoding="utf-8") as out:
        for name, changes in [*trials(), ("historical", {})]:
            if name == "historical":
                read = er.candidate_reader(STALE)
            index = None
            for policy in POLICIES:
                start = time.monotonic()
                record = event(policy + "/" + name, rev, inputs)
                try:
                    if policy == "reuse":
                        index = None if name == "historical" else challenge(source, dest / name, name, changes, original, vi)
                    require(index is not None or name == "historical", "no synthetic handoff")
                    compare(read, binary, index, vi, name, changes, policy, record)
                    record["outcome"] = "PASS"
                except gr.ERRORS as error:
                    record.update(outcome="FAIL", first_diff=gr._brief(error))
                    failed += 1
                record["elapsed_ms"] = round(1000 * (time.monotonic() - start))
                print(record["stage"], record["outcome"], record["elapsed_ms"], record["first_diff"], flush=True)
                print(json.dumps(record, sort_keys=True), file=out, flush=True)
    return failed


def design(vi, binary):
    paths = [Path(module.__file__) for module in (bc, er, gr, vi, parity, sys.modules["test_exit_verification"])]
    paths.extend(bc.RECORDS_DIR / name for name in ("activate_gates.py", "merge_coverage.py"))
    return {p.stem: vi.b3_file(p) for p in [*paths, Path(__file__)]} | {"verifier": vi.b3_file(binary)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--xtask-bin", type=Path, required=True)
    parser.add_argument("--fixture", type=Path, required=True, help="complete synthetic exact FW-75.09 handoff")
    parser.add_argument("--cases", required=True, help="new folder name in .release-staging")
    parser.add_argument("--log", type=Path, required=True)
    args = parser.parse_args()
    binary = args.xtask_bin.resolve(strict=True)
    vi = bc.load_verify_index()
    require(POSITIONS == tuple(SIX) and len(CG) == 29, "changed six inputs or M0 inventory")
    inputs = design(vi, binary)
    failed = live(args, binary, vi, er.revision("HEAD"), inputs)
    require(inputs == design(vi, binary), "driver or verifier changed during replay")
    subprocess.run([str(binary), "check-log", str(args.log)], check=True, timeout=60)
    print(vi.b3_file(args.log))
    return int(bool(failed))


if __name__ == "__main__":
    raise SystemExit(main())
