#!/usr/bin/env python3
"""Measure the G-WEDGE-00 exit at one revision and write docs/delivery/G-WEDGE-00.md from what was measured.
BD-075.01 to .09; plan §37.5, §50.0, §53.0 rule 4, §54.0 rules 2 to 5 and 7, §54.2.

    exit_record.py draft REV [--evidence-rev COMMIT] [--require-exact-commit]  print the record for candidate REV
    exit_record.py check [--require-exact-commit]      compare the committed record with the evidence, at the commit that adds it
    exit_record.py tests REV LOG...       print tests.json: the outcomes of the named tests in `cargo test` logs of REV
    exit_record.py log                    one log line per blocker, row, kill criterion, gate, deferral and OPEN item
    exit_record.py --test                 the same rules on planted mistakes

At the candidate, file the merge lane's log as docs/delivery/BD-075/merge.jsonl and the output of `tests` beside it as
tests.json. The packages are fchem-admit, fchem-packs, fchem-registry, fchem-runtime, fchem-vv with `--features gauntlet` (without it
cargo skips the tests named here), and fchem-polymer with FCHEM_POLYMETRIX_15210035 set and `-- --nocapture`. File the
output of `xtask loc --no-git-churn --json` there too, as loc.json. The row 4, build-time and gate records keep their own paths. Then
run `draft REV > docs/delivery/G-WEDGE-00.md`.

The default evidence revision is REV. Use --evidence-rev to include later committed logs that name REV.
Use --candidate-index FILE for a FW-75 handoff, --branch single-isa|dual-isa to pin an ISA branch, and
--xtask-bin FILE or FCHEM_XTASK_BIN for the compiled xtask. An unavailable verifier blocks the exit.
Use draft --json for the same nine rows, gate dispositions, checked leaves, digests and blockers.
The same binary must support ci --list --json. A partial lane cannot satisfy a merge check.

`draft` and `check` exit 0 when the exit holds, 3 when it is recorded as blocked, and 1 when the committed text is not
what the evidence gives. No status is typed by hand: each one is worked out from a value read out of the candidate's
tree or out of an evidence file bound to the candidate. Evidence bound to another revision leaves its line Pending.
One exception, INV-WEDGE-04 and §49.3 rule 2: a gate receipt in the candidate's tree counts when its input digest,
recomputed over that tree, is the one it recorded. A commit cannot hold a receipt that names the commit itself.

What a pass does NOT prove: that the logs given to `tests` came from REV (the caller says so), or that a named test
tests what its name says.
"""
from __future__ import annotations

import argparse
import copy
import datetime
import functools
import importlib.util
import io
import json
import os
import pathlib
import re
import runpy
import subprocess
import sys
import tarfile
import time
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
journey_checks = runpy.run_path(str(ROOT / "planning/tools/journey_receipt.py"))
check_resources = journey_checks["check_resources"]
check_log_bindings = journey_checks["check_log_bindings"]
RECORD = "docs/delivery/G-WEDGE-00.md"
PLAN = "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
MET, MISS, PENDING, NA = "CriterionMet", "CriterionNotMet", "Pending", "NotApplicable"
UNMEASURED = {"Underpowered", "Unavailable", "AwaitingAcquisition", "OperationallyBlocked"}
START = datetime.date(2026, 11, 28)  # docs/delivery/BD-073.closeout.jsonl, detail.start

BLOCKERS = "039 056 063 068 069 070 071 072 073 074 011 012 192 601 603 450 551 552 553 561".split()
KILLS = "KILL-PORT-02 KILL-WEDGE-01 KILL-SUB-01 KILL-ID-01 KILL-CLM-01 KILL-WEDGE-04 KILL-WEDGE-05 KILL-DATA-05".split()
OUTSIDE = "G-CLM-70 G-ID-90 G-ID-92 G-DATA-93 G-DATA-94 G-DATA-95".split()
# §54.2's acceptance list, then the nine other gates §50 makes due at M0.
ACCEPTANCE = """G-SUB-01 G-SUB-02 G-SUB-03 G-SUB-04 G-SUB-05 G-SUB-06 G-SUB-07 G-SUB-10 G-SUB-11 G-WK-00 G-DATA-01
G-DATA-02 G-DATA-06 G-DATA-15 G-DATA-17 G-ID-01 G-ID-02 G-ID-05 G-ID-06 G-CLM-02 G-CLM-03 G-CLM-04 G-RUNG-01 G-RUNG-09
G-SUB-08 G-VV-100 G-PORT-102 G-SUB-100 G-SUB-101 G-SUB-102 G-SUB-103 G-SUB-105 G-SUB-106 G-VV-102 G-VV-103
G-GYM-09""".split()
CG = """CG0-01 CG0-03 CG0-04 CG0-09 CG0-12 CG1-02 CG3-01 CG3-02 CG3-04 CG3-07 CG3-11 CG4-01 CG4-05 CG5-01 CG5-02 CG5-03
CGX-04 CGR-01 CGR-02 CGR-03 CGR-04 CGR-05 CGR-06 CGR-07 CGR-08 CGO-01 CGO-02 CGO-03 CGO-04""".split()
# Composite G-RUNG-01 components (§13.5, §50.2; twin of xtask check_gates::G_RUNG_01_COMPONENTS).
G_RUNG_01_COMPONENTS = ("G-VV-CG0-01", "G-VV-CG0-04", "G-VV-CG0-12", "G-VV-CG3-01", "G-VV-CG3-02")
NAMED_PD = [9, 13, 14, 21, 34, 38, 41, 47, *range(52, 64)]
WEEK1 = {"G-SUB-01", "G-WK-00", "G-DATA-17"}  # measured once at their date, so not bound to the candidate
# Gates that are due on every CI run and whose record is the merge lane's own planted and honest tests.
LANE_GATES = {
    "G-SUB-02": ["check-substrate", "check-runtime-identity"],
    "G-SUB-03": ["check-stack-lock"],
    "G-SUB-04": ["check-substrate"],
    "G-SUB-05": ["check-schedule"],
    "G-SUB-07": ["loc", "check-scope"],
    "G-SUB-106": ["check-runtime-identity"],
    "G-DATA-94": ["bundle-check"],
}
QUALIFIER = {
    "G-SUB-07": "with PD-252, correctness-debt exception",
    "G-SUB-08": "in-process half; the process half is deferred",
    "G-SUB-100": "build arm",
    "G-SUB-102": "arm before the owner's ruling",
    "G-SUB-106": "static arm, per workspace",
    "G-DATA-06": "planted NC-ND, quarantine-tier and unlicensed packs rejected 100 %",
    "G-ID-01": "from commit 1",
    "G-CLM-03": "its NL-70 arm is deferred, owner BD-459",
    "G-CLM-04": "K-VER and refusal arms",
    "G-GYM-09": "refusal arm A-1",
}
A1 = "a1_late_ingest::a1_late_ingested_pre_seal_measurement_is_refused"
A2 = "a2_raw_color::a2_caller_minted_validated_is_rejected_at_every_boundary"
A9 = ["g_data_02::g_data_02_planted_chains_are_refused_on_every_path_into_chemdb",
      "g_data_02::g_data_02_honest_lab_root_with_run_or_fit_receipt_passes"]
MINT = ["kver::only_the_recomputed_interval_admits", "kver::caller_intervals_models_and_measurements_are_refused"]
ROUND_TRIP = ["matdb_pack_round_trip::matdb_pack_round_trip_honest_arm_replays_bit_identically",
              "matdb_pack_round_trip::matdb_pack_round_trip_planted_reordered_map_is_caught"]
PARSE = "polymetrix_full::polymetrix_full_set_two_runs"
PARSE_PIN = "crates/fchem-polymer/tests/fixtures/polymetrix_15210035.pin.toml"
PARSE_ROWS = 7_367  # BD-039, DOI 10.5281/zenodo.15210035
PARSE_FILE = "fe04efa1deaf6a71107c53072d2819506a70ae5b9c2b216aa2df7d4865e10940"
# G-SUB-08's in-process half (BD-030). Its battery runs in the nightly lane, so the merge lane's log never holds it.
ENVELOPE = [f"g_sub_08_in_process::g_sub_08_{t}" for t in (
    "planted_a_9_thread_pool_is_refused", "honest_an_8_thread_pool_runs",
    "planted_a_retry_storm_past_3600_s_is_stopped_and_charged", "honest_retries_inside_the_envelope_complete",
    "planted_a_resumed_chain_past_the_remaining_envelope_is_refused", "honest_a_resume_within_the_envelope_runs")]
TEST_GATES = {  # judged by named tests in the `cargo test` logs
    "G-GYM-09": ("a measurement added after sealing is refused", [A1]),
    "G-SUB-08": ("a 9-thread pool, a retry storm and an overlong resume are refused; the honest runs pass", ENVELOPE),
}
REKEY = {"not invertible": "g_id_02::kill_id_01_planted_non_invertible_rekey_fires_and_blocks",
         "anchor from a method-unstated row":
             "g_id_02::kill_id_01_planted_anchor_from_method_unstated_row_fires_and_creates_no_anchor"}
# BD-075.07: what each live check compares, what it found when it passes, and its honest and planted tests.
INTEROP = {
    1: ("BD-601's runner slots against the grants BD-602's allocator issues (§46.8, §54.16)",
        "equal in every scenario; no runner is qualified in the active one",
        ["bd_075_07_interop::declared_runner_slots_match_the_allocators_live_grants",
         "bd_075_07_interop::a_slot_without_a_grant_and_a_grant_beyond_the_declared_slots_fail"]),
    2: ("BD-450's GR-7 and IR-2 results against the same rules over K-VER handles `fchem-admit` issued",
        "the live handles give the fixture's results",
        ["gr7_ir2_live_kver::gr7_and_ir2_over_live_handles_give_the_fixture_results",
         "gr7_ir2_live_kver::a_wrong_interval_and_handles_not_in_force_fail_the_comparison"]),
    3: ("the J-B-01 receipt against its ResourceContract, currency charges (BD-602) and lineage charges (BD-030)",
        "the contract, all eleven currencies and every attempt are recorded",
        ["journey_pu_stoichiometry::the_transcript_matches_a_fresh_run",
         "journey::bd075_07_a_receipt_accounts_for_its_contract_every_currency_and_every_attempt"]),
}
CURRENCIES = """elapsed_wall cpu_seconds cpu_entitlement cpu_bandwidth threads logical_partitions processes kernel_tasks
charged_memory storage_bytes campaign_budget""".split()
NAMED_TESTS = [A1, A2, *A9, *MINT, *ROUND_TRIP, PARSE, *ENVELOPE, *REKEY.values(), *(t for x in INTEROP.values() for t in x[2])]

EXEMPT = {"fchem-vv"}  # from the journey rule (G-SUB-06), with xtask
PHASE_END = {"M0": 2, "M1": 6, "M2": 12, "M3": 18, "M4": 24, "M5": 30, "M6": 36}  # months (§54.1)
# The month-3 branch record (ADR-128) covers the crosslinked-PU network: these claim rows, and stages of this crate.
BRANCH_FAMILY, BRANCH_CRATE = "pu-network", "fchem-rung-network"
OPEN_HEAD = "Item | Owner | Deadline | What governs | Default"

# Per row: the registered empirical criterion, what a pass permits, what holds without one.
TOOLING = "tooling evidence only, no materials claim (CE-TOOLING-ONLY)"
ROW_CLAIMS = {
    1: ("KILL-SUB-01", TOOLING, "nothing builds on the pin"),
    2: ("KILL-WEDGE-04", TOOLING, "no pack is admitted"),
    3: ("OPEN", TOOLING, "no pack is replayed as evidence"),
    4: ("TARGET: 100 % parsed", "identity of the parsed structures only, no property", "an unparsed structure is refused"),
    5: ("KILL-WEDGE-01", TOOLING, "the KILL-WEDGE-01 fallback"),
    6: ("KILL-CLM-01, KILL-WEDGE-05", "Verified for enclosures K-VER recomputed", "no Verified value"),
    7: ("OPEN", "J-B-01's exact stoichiometry; J-B-02's typed refusal", "neither journey is cited"),
    8: ("KILL-PORT-02", "M1 crates may be created", "no M1 crate is created"),
    9: ("G-DATA-17", TOOLING, "the no-data branch's inputs are missing"),
}
ROW_BEADS = {1: "BD-075.02", 2: "BD-075.02", 3: "BD-075.02", 4: "BD-075.03", 5: "BD-075.03", 6: "BD-075.04", 7: "BD-075.04", 8: "BD-075.04", 9: "BD-075.04"}
KILL_GATES = {"KILL-SUB-01": ["G-SUB-01"], "KILL-CLM-01": ["G-CLM-04", *(f"G-VV-CGR-0{n}" for n in range(1, 9))],
              "KILL-WEDGE-05": ["G-CLM-02", "G-VV-CGR-03"]}
CEILING = ("L1–L2 capabilities. Claims are `Verified` exact arithmetic, `Estimated` Prior, or typed refusal. Evidence rungs "
           "ER-N and ER-E0 only, DUR0 only, no `Validated`.")


class Line:
    """One row, gate or kill: its value, its status and, when it stops the exit, why."""

    def __init__(self, key, value, disposition, why="", fallback="", form="", blocks=None, action=None):
        self.key, self.value, self.disposition, self.why, self.fallback, self.form = key, value, disposition, why, fallback, form
        self.blocks = disposition not in (MET, NA) and not fallback if blocks is None else blocks
        self.action = action or ("Stop" if disposition == MISS and self.blocks else "Continue")


# ---- what each line needs from the evidence ----------------------------------------------------------------------------

def stale(f: dict, *names: str) -> str:
    """Why one of these evidence files cannot count at the candidate, or nothing."""
    for n in names:
        if not f.get(n):
            return f"no {n} evidence at the candidate"
        if f[n]["commit"] != f["candidate"]:
            return f"{f[n]['path']} is bound to {f[n]['commit'][:12]}, not to the candidate"
    return ""


def lane(f: dict, *checks: str) -> tuple[list[str], list[str]]:
    """Only an explicit stage failure is a measured miss. Missing or unavailable work cannot pass."""
    stages, failed, absent = f["merge"]["stages"], [], []
    for c in checks:
        mine = {s: o for s, o in stages.items() if s == f"ci/{c}" or s.startswith(f"ci/{c}/")}
        failed += [s for s, o in mine.items() if o == "FAIL"]
        absent += [s for s, o in mine.items() if o not in ("PASS", "FAIL")]
        if f"ci/{c}" not in mine:
            absent.append(c)
    return failed, absent


def merge_problem(f: dict) -> str:
    """An entire lane is required. Never convert an unrelated failure into a local kill."""
    merge = f["merge"]
    result = merge.get("coverage") or {}
    if reason := result.get("error"):
        return reason
    if result.get("candidate") != f["candidate"] or result.get("log_b3") != merge["digest"]:
        return "no merge inventory bound to the candidate and log"
    for key in ("missing", "unexpected", "differences", "failed", "unavailable"):
        if entries := result.get(key):
            return f"merge {key}: {entries[0]}" + (f" (+{len(entries) - 1} more)" if len(entries) > 1 else "")
    if result.get("complete") is not True or result.get("filed") is not True or result.get("outcome") != "PASS":
        return "no complete passing merge lane with filed receipts"
    return ""


def by_lane(f: dict, key, value: str, *checks: str) -> Line:
    if why := stale(f, "merge"):
        return Line(key, "not measured", PENDING, why)
    failed, absent = lane(f, *checks)
    if failed:
        return Line(key, value, MISS, "failed: " + ", ".join(failed))
    if absent:
        return Line(key, "not measured", PENDING, "did not run: " + ", ".join(absent))
    if why := merge_problem(f):
        return Line(key, "not measured", PENDING, why)
    return Line(key, value, MET)


def by_tests(f: dict, key, value: str, names: list[str]) -> Line:
    if why := stale(f, "tests"):
        return Line(key, "not measured", PENDING, why)
    got = {n: f["tests"]["outcomes"].get(n) for n in names}
    if failed := [n for n, o in got.items() if o == "FAILED"]:
        return Line(key, value, MISS, "failed: " + ", ".join(failed))
    absent = [n for n, o in got.items() if o != "ok"]
    return Line(key, value, PENDING, "did not run: " + ", ".join(absent)) if absent else Line(key, value, MET)


def worst(*lines: Line) -> Line:
    """The first line that failed, else the first that is pending, else the first."""
    return next((x for d in (MISS, PENDING) for x in lines if x.disposition == d), lines[0])


# ---- the nine rows (§37.5) ---------------------------------------------------------------------------------------------

def rows(f: dict) -> list[Line]:
    return [row1(f), row2(f), by_tests(f, 3, "the replay is bit-identical; a reordered map is caught", ROUND_TRIP), row4(f),
            row5(f), row6(f), row7(f), row8(f), row9(f)]


def row1(f):
    pinned = re.search(r"nightly-\d{4}-\d\d-\d\d", f["criteria"][0])[0]
    value = f"{f['toolchain']}; asupersync ids per lane run: " + ", ".join(f"{r[:8]}: {n}" for r, n in f["locks"].items())
    if {f["toolchain"], f["week1"]["toolchain"]} != {pinned} or f["week1"]["outcome"] != "PASS":
        return Line(1, value, MISS, f"the week-1 compile receipt or the tree is not a pass on {pinned}")
    if wrong := [r[:8] for r, n in f["locks"].items() if n != 1]:
        return Line(1, value, MISS, "not exactly one asupersync id at " + ", ".join(wrong))
    return by_lane(f, 1, value, "check-substrate", "check-runtime-identity")


def row2(f):
    arm = "ci/check-corpus-licenses/g_data_06::planted_arms_are_rejected_100_percent/planted"
    out = by_lane(f, 2, "every planted pack rejected", "check-corpus-licenses")
    if out.disposition == MET and arm not in f["merge"]["stages"]:
        return Line(2, out.value, PENDING, f"did not run: {arm}")
    if out.disposition == MISS:
        out.why = "KILL-WEDGE-04; " + out.why
    return out


def _parse_problem(p: dict) -> str:
    """The denominator belongs to the pinned release, never to the surviving rows."""
    if (any(type(p[k]) is not int or p[k] < 0 for k in ("records", "parsed", "refused", "panicked", "untyped"))
            or p["records"] != PARSE_ROWS):
        return f"expected nonnegative integer counts for all {PARSE_ROWS:,} PolyMetriX records"
    if p["panicked"]:
        return "a panic"
    if (p["untyped"] or p["parsed"] + p["refused"] != p["records"]
            or any(not re.fullmatch(r"FCHEM-IO-[A-Z0-9]+(?:-[A-Z0-9]+)*", code) or type(n) is not int or n <= 0
                   for code, n in p["codes"].items())
            or sum(p["codes"].values()) != p["refused"]):
        return "a structure that did not parse has no typed refusal"
    digests = p["digests"]
    if len(digests) != 2 or not all(isinstance(x, str) and re.fullmatch("[0-9a-f]{64}", x) for x in digests):
        return "expected two complete parse run digests"
    if digests[0] != digests[1]:
        return "the two runs differ"
    return ""


def _parse_evidence(p: dict, pin: dict, pin_digest: str) -> dict:
    """Check the candidate's release pin and the two filed run logs without loading the dataset."""
    v, d, ref = p["value"], p["determinism"], p["input"]
    result = dict(codes={c: n["count"] for c, n in v["refused_by_code"].items()},
                  digests=[d["run_digest_run1"], d["run_digest_run2"]],
                  **{k: v[k] for k in ("records", "parsed", "refused", "panicked", "untyped")})
    if (p.get("gate") != "G-WEDGE-00" or type(p.get("row")) is not int or p["row"] != 4
            or p.get("bead") != "BD-039.05" or p.get("working_tree") != "clean"
            or pin.get("doi") != "10.5281/zenodo.15210035" or pin.get("blake3") != PARSE_FILE
            or type(pin.get("row_count")) is not int or pin["row_count"] != PARSE_ROWS
            or ref.get("pin_record") != PARSE_PIN or ref.get("pin_record_blake3") != pin_digest.removeprefix("b3:")
            or ref.get("pin_verdict") != "Evaluated"
            or any(ref.get(k) != pin[k] for k in ("doi", "md5", "size_bytes", "blake3"))):
        result["problem"] = "the parse evidence does not identify the clean candidate and its PolyMetriX pin"
    elif not _parse_problem(result):
        names = ["bd039_05_run1.jsonl", "bd039_05_run2.jsonl"]
        logs = [a for a in p.get("artefact", []) if a.get("log") in names]
        if (sorted(a["log"] for a in logs) != names
                or any(type(a.get("lines")) is not int or a["lines"] != PARSE_ROWS
                       or not re.fullmatch("[0-9a-f]{64}", str(a.get("blake3", ""))) for a in logs)
                or d.get("first_differing_index") != "none"
                or type(v.get("shortfall")) is not int or v["shortfall"] != v["refused"]
                or v.get("target_disposition") != ("missed" if v["refused"] else "met")
                or v.get("typed_count") != f"PASS: {v['parsed']} parsed + {v['refused']} refused = {PARSE_ROWS}"):
            result["problem"] = "the two parse logs or the recorded disposition contradict the row counts"
    return result


def row4(f):
    p = f.get("parse")
    if why := stale(f, "parse"):
        return Line(4, "not measured", PENDING, why)
    if p.get("problem"):
        return Line(4, "not measured", PENDING, p["problem"])
    if why := _parse_problem(p):
        return Line(4, "invalid parse evidence", MISS, why)
    value = f"{p['parsed']:,} of {p['records']:,} parsed, {p['refused']:,} typed refusals, {p['panicked']} panics"
    ran = by_tests(f, 4, value, [PARSE])
    if ran.disposition != MET or p["parsed"] == p["records"]:
        return ran
    rate = p["parsed"] / p["records"]
    # One refused row in this release still rounds to 100.0% at one decimal.
    shown = f"{rate:.2%}" if f"{rate:.1%}" == "100.0%" else f"{rate:.1%}"
    return Line(4, value, MISS, "", f"target miss recorded: {shown} parsed, not 100 %")


def week2(f) -> tuple[str, str]:
    """KILL-WEDGE-01's week-2 record in its own form, and what is wrong with it."""
    k = f["week2"]["kill"]
    said = lambda v: [v.get(x) for x in ("fired", "kill_kind", "test_disposition", "scientific_conclusion", "portfolio_action")]
    if any(said(v) != said(k) for v in f["week2"]["versions"]):
        return "", "the week-2 record's verdict was rewritten after it was first committed"
    form = k.get("kill_kind") or ("" if k["fired"] else "not fired")
    want = {"not fired": ({MET}, "Continue"), "MEASURED-MISS": ({MISS}, "Stop"), "UNMEASURED-KILLED": (UNMEASURED, "Stop")}
    if form not in want or k["fired"] != (form != "not fired"):
        return "", f"the week-2 record has no valid form: {form!r}"
    dispositions, action = want[form]
    if k["test_disposition"] not in dispositions or k["scientific_conclusion"] != "Inconclusive" or k["portfolio_action"] != action:
        return "", f"the week-2 record's three status fields do not fit {form}"
    return form, ""


# The literal recorded on a fired kill by xtask/src/ci/build_time.rs (ADR-012).
AMENDED_FALLBACK = "KILL-SUB-01's lift of fs-qty; L3 stays in the worker; never in-process consumption of Cx-bearing crates"


def build_disagreement(b: dict) -> str:
    """The full incremental workspace time, including xtask, decides the band (BD-069.06)."""
    ms = b["value_ms"]
    if type(ms) is not int or not 0 <= ms < 2**64:
        return "value_ms must be a nonnegative integer in milliseconds"
    if "xtask_drag" in b:
        drag = b["xtask_drag"]
        keys = ("full_workspace_ms", "exclude_xtask_ms", "xtask_delta_ms")
        if not isinstance(drag, dict) or any(type(drag.get(k)) is not int or not 0 <= drag[k] < 2**64 for k in keys):
            return "invalid xtask_drag timings"
        if ms != drag["full_workspace_ms"]:
            return "value_ms differs from xtask_drag.full_workspace_ms"
        if drag["xtask_delta_ms"] != max(0, ms - drag["exclude_xtask_ms"]):
            return "xtask_delta_ms disagrees with the two workspace timings"
    if "status" in b:
        return "the build record merges the three status fields"
    if "kill_wedge_01" in b:
        kill = b["kill_wedge_01"]
        band = "TARGET-MET" if ms <= 60_000 else "TARGET-MISS" if ms <= 90_000 else "MEASURED-MISS"
        if (not isinstance(kill, dict) or kill.get("kill_id") != "KILL-WEDGE-01" or "status" in kill
                or kill.get("test_disposition") != (MET if ms <= 60_000 else MISS)
                or kill.get("portfolio_action") != ("Stop" if ms > 90_000 else "Continue")
                or kill.get("scientific_conclusion") != "Inconclusive"
                or kill.get("fired", ms > 90_000) is not (ms > 90_000)
                or kill.get("band", band) != band):
            return "KILL-WEDGE-01 disagrees with the full workspace time"
        fallback = kill.get("fallback")
        if kill.get("fired") is True and (not isinstance(fallback, str) or AMENDED_FALLBACK not in fallback):
            return "KILL-WEDGE-01 fired without its amended fallback"
        if kill.get("fired") is False and fallback is not None:
            return "KILL-WEDGE-01 did not fire but records a fallback"
    if "outcome_log" in b and b["outcome_log"] != ("PASS" if ms <= 60_000 else "FAIL"):
        return "outcome_log disagrees with the full workspace time"
    return ""


def row5(f):
    form, wrong = week2(f)
    if wrong:
        return Line(5, "not recorded", MISS, wrong, blocks=True)
    b = f.get("build")
    if why := stale(f, "build"):
        return Line(5, "not measured", PENDING, why)
    if b["value_ms"] is None:
        return Line(5, "not measured", PENDING, "the build record holds no value")
    if wrong := build_disagreement(b):
        return Line(5, "inconsistent build record", PENDING, wrong)
    s = b["value_ms"] / 1000
    value = f"{s:.1f} s incremental test build; week 2: {form}"
    if form != "not fired" or s > 90:
        return Line(5, value, MISS, "", "KILL-WEDGE-01 fired: " + f["kills"]["KILL-WEDGE-01"]["fallback"], action="Stop")
    return Line(5, value, MET) if s <= 60 else Line(5, value, MISS, "", "TARGET missed (over 60 s, not over 90 s)")


def row6(f):
    out = worst(by_tests(f, 6, "A-1, A-2 and A-9 pass; K-VER admits only an interval it recomputed; CGR-03 live", [A1, A2, *A9, *MINT]),
                by_lane(f, 6, "", "check-color"))
    gate = gate_line(f, "G-VV-CGR-03")
    return Line(6, gate.value, gate.disposition, "G-VV-CGR-03: " + gate.why) if out.disposition == MET != gate.disposition else out


def row7(f):
    parts = []
    for j, stage in (("J-B-01", "stoichiometry"), ("J-B-02", None)):
        r = f["journeys"].get(j)
        if not r or r["commit"] != f["candidate"]:
            return Line(7, "not measured", PENDING, f"no {j} receipt at the candidate")
        if r["spec_hash"] not in r["spec_now"]:
            return Line(7, "not measured", PENDING, f"the {j} receipt has another spec_hash than the candidate's {j}")
        if r["verdict"] != "green" or (stage and r["stages"].get(stage) != "Evaluated"):
            return Line(7, f"{j}: {r['verdict']}", MISS, f"{j} did not pass" + (f", or its {stage} stage did not complete" if stage else ""))
        parts.append(f"{j} {r['verdict']}")
    return by_lane(f, 7, "; ".join(parts) + "; both in the merge lane", "journeys")


def row8(f):
    crates, scheduled = set(f["crates"]), set(f["scheduled"])
    value = f"{len(crates)} crates and xtask"
    if crates != scheduled or f["closed"] != "yes":
        return Line(8, value, MISS, "KILL-PORT-02: not the M0 row of registries/schedule.toml: " + ", ".join(sorted(crates ^ scheduled)))
    return by_lane(f, 8, value + ", as scheduled and dependency-closed", "check-schedule", "check-journey-coverage")


def row9(f):
    p, s = f["packet"], f["searches"]
    sent = datetime.date.fromisoformat(p["sent"])
    value = f"packet sent {sent}; " + "; ".join(f"{n}: {s[n]} hits" if s.get(n) else f"{n}: none found" for n in s)
    if p["digest"] != p["recorded"] or not 0 <= (sent - START).days < 7:
        return Line(9, value, MISS, "the packet differs from the one recorded" if p["digest"] != p["recorded"] else "sent after week 1")
    if missing := {"PU series", "PCM composites"} - set(s):
        return Line(9, value, MISS, "no search report: " + ", ".join(sorted(missing)))
    return Line(9, value, MET)


# ---- the live interop checks (BD-075.07) -------------------------------------------------------------------------------

def uncharged(receipt: dict) -> str:
    """Reconcile the actual candidate receipt. The named Rust tests run on their own receipts."""
    if not receipt.get("resources"):
        return "no ResourceContract"
    try:
        check_resources(receipt)
    except (KeyError, TypeError, ValueError, AttributeError, IndexError) as error:
        return f"invalid resource accounting: {error}"
    return ""


def interop(f: dict) -> list[Line]:
    out = [by_tests(f, n, value, tests) for n, (_, value, tests) in INTEROP.items()]
    if out[2].disposition == MET:
        r = f["journeys"].get("J-B-01")
        if not r or r["commit"] != f["candidate"]:
            out[2] = Line(3, "not measured", PENDING, "no J-B-01 receipt at the candidate")
        elif r["uncharged"]:
            out[2] = Line(3, r["uncharged"], MISS, "the J-B-01 receipt: " + r["uncharged"])
    return out


# ---- gates, kills, deferrals, blockers, claims -------------------------------------------------------------------------

def _receipt_gate_line(f: dict, gate: str) -> Line:
    if (check := f.get("verification")) and (gate == "G-RUNG-01" or gate.startswith("G-VV-CG")):
        key = "G-RUNG-01/round-trip" if gate == "G-RUNG-01" else gate
        if "error" in check:
            return Line(gate, "unverified", check["rung"], "see candidate verification")
        leaf = check["leaves"][key]
        basis = leaf["receipt"]
        g = f["gates"][gate]
        source = str(g["commit"])[:12]
        if leaf["disposition"] != MET:
            why = leaf["reason"] or "gate evidence did not qualify"
            return Line(gate, f"{basis} at {source}: {why}" if source else f"{basis}: {why}",
                        leaf["disposition"], why)
        rule = "exact revision" if basis == "exact" else f"reusable digest from {source}"
        return Line(gate, f"planted caught, honest passes ({g['date']}, {rule})", MET)
    g = f["gates"].get(gate)
    if not g:
        return Line(gate, "no record", PENDING, "no record of it in docs/delivery")
    if g["planted"] not in ("FAIL", "CAUGHT", "FAIL_AS_REQUIRED") or g["honest"] != "PASS":
        return Line(gate, f"planted {g['planted']}, honest {g['honest']}", MISS, "an arm gave the wrong result")
    if g["commit"] != f["candidate"] and gate not in WEEK1:
        if f.get("require_exact_commit") or not g.get("carried"):
            why = (f"exact-commit required; its record is bound to {g['commit'][:12]}"
                   if f.get("require_exact_commit") else f"its record is bound to {g['commit'][:12]}")
            return Line(gate, "stale", PENDING, why)
        return Line(gate, f"planted caught, honest passes ({g['date']}, reusable digest from {g['commit'][:12]})", MET)
    rule = f"week-1 record at {g['commit'][:12]}" if gate in WEEK1 and g["commit"] != f["candidate"] else "exact revision"
    return Line(gate, f"planted caught, honest passes ({g['date']}, {rule})", MET)


def _g_rung_01_line(f: dict) -> Line:
    """Composite G-RUNG-01 evaluator (§13.5, §50.2; twin of xtask check_gates::evaluate_g_rung_01).
    CriterionMet iff all 5 component gates AND the BD-036 round-trip receipt are CriterionMet;
    a fresh top-level round-trip receipt never overrides a stale or failing component."""
    if (check := f.get("verification")) and "error" in check:
        return Line("G-RUNG-01", "unverified", check["rung"], "see candidate verification")
    rt = _receipt_gate_line(f, "G-RUNG-01")
    comps = [(cid, gate_line(f, cid)) for cid in G_RUNG_01_COMPONENTS]
    inputs = [*comps, ("G-RUNG-01/round-trip", rt)]
    if bad := [(name, x) for name, x in inputs if x.disposition in (MISS, NA)]:
        if len(bad) == 1 and bad[0][0] == "G-RUNG-01/round-trip":
            return rt
        names = ", ".join(name for name, _ in bad)
        details = "; ".join(f"{name}: {x.why or x.value}" for name, x in bad)
        return Line("G-RUNG-01", f"failed via {names}", MISS, f"§13.5 composite failed ({details})")
    if check and check["rung"] == MISS:
        why = next((x["detail"] for x in check["findings"] if x["area"] == "bundle"
                    and x["rule"] not in ("g-rung-01-not-met", "g-rung-01-false-pass")), "explicit bundle failure")
        return Line("G-RUNG-01", "rejected", MISS, str(why)[:300])
    if wait := [(name, x) for name, x in inputs if x.disposition != MET]:
        if len(wait) == 1 and wait[0][0] == "G-RUNG-01/round-trip":
            return rt
        names = ", ".join(name for name, _ in wait)
        details = "; ".join(f"{name}: {x.why or x.value}" for name, x in wait)
        note = "; top-level round-trip receipt alone cannot pass §13.5" if rt.disposition == MET else ""
        return Line("G-RUNG-01", f"blocked by {names}", PENDING, f"§13.5 composite incomplete ({details}{note})")
    reused = any(
        (g := f["gates"].get(cid)) is not None and g["commit"] != f["candidate"]
        for cid in (*G_RUNG_01_COMPONENTS, "G-RUNG-01")
    )
    rule = "reusable digest" if reused else "exact revision"
    return Line("G-RUNG-01", f"composite met (5 components + round-trip; {rule}; {f['gates']['G-RUNG-01']['date']})", MET)


def gate_line(f: dict, gate: str) -> Line:
    if gate in LANE_GATES:
        x = by_lane(f, gate, "planted caught, honest passes (merge lane)", *LANE_GATES[gate])
        stages = f["merge"]["stages"] if f.get("merge") else {}
        for arm in ("planted", "honest"):
            if x.disposition == MET and not any(s.startswith(f"ci/{c}/") and s.endswith(f"/{arm}") for c in LANE_GATES[gate] for s in stages):
                return Line(gate, "one-sided", PENDING, f"no {arm} test ran")
        return x
    if gate in TEST_GATES:
        return by_tests(f, gate, *TEST_GATES[gate])
    if gate == "G-SUB-100" and f["build_arm"] == "Unavailable":  # OPEN-SUB-100: due by M1; ADR-120 until then
        return Line(gate, "no host class is qualified; deferred below", "Unavailable", blocks=False)
    if gate == "G-RUNG-01":
        return _g_rung_01_line(f)
    return _receipt_gate_line(f, gate)


def kill_line(f: dict, kill: str) -> Line:
    k = f["kills"][kill]

    def line(source: Line, value: str) -> Line:
        if source.disposition == PENDING:
            return Line(kill, value, PENDING, source.why, form="not measured")
        if source.disposition == MISS:
            return Line(kill, value, MISS, source.why, k["fallback"], "MEASURED-MISS", True, k["fallback_action"])
        return Line(kill, value, MET, form="not fired")

    gates = lambda *ids: worst(*(gate_line(f, g) for g in ids))
    if kill == "KILL-PORT-02":
        return line(row8(f), row8(f).value)
    if kill == "KILL-WEDGE-01":
        form, wrong = week2(f)
        r = row5(f)
        if wrong or r.disposition == PENDING:
            return Line(kill, r.value, r.disposition, r.why, form="not measured", blocks=True)
        if form == "not fired" and r.action != "Stop":
            return Line(kill, r.value, MET, form="not fired")
        w = f["week2"]["kill"]
        late = form == "not fired"  # fired by the M0 measurement, not in week 2
        return Line(kill, r.value, MISS if late else w["test_disposition"], "", k["fallback"], "MEASURED-MISS" if late else form,
                    False, k["fallback_action"])
    if kill == "KILL-SUB-01":
        value = "G-SUB-01 passed in week 1; the FrankenSim pin has not moved since"
        moved = f["pins"]["week1"] != f["pins"]["now"]
        return line(Line(kill, "", PENDING, "the pin moved, so G-SUB-01 is due again") if moved else gates(*KILL_GATES[kill]), value)
    if kill == "KILL-ID-01":
        return line(by_tests(f, kill, "", list(REKEY.values())), "both arms caught: " + "; ".join(REKEY))
    if kill == "KILL-CLM-01":
        return line(gates(*KILL_GATES[kill]), "G-CLM-04 and G-VV-CGR-01 to -08")
    if kill == "KILL-WEDGE-05":
        src = worst(gates(*KILL_GATES[kill]), by_lane(f, kill, "", "check-chem-claims"))
        return line(src, f"G-CLM-02, CGR-03 and rule 14; the G-DUR-80 (e) arm is {NA} at M0, live at M2")
    return line(by_lane(f, kill, "", "check-corpus-licenses"), "G-DATA-06 in the merge lane")


def blocker_faults(f: dict, b: str) -> list[str]:
    """What is wrong with one blocker: open, closed without evidence, or closed on a file that does not exist (§56.0 rule 1)."""
    got = f["blockers"].get(b)
    reason = (got or {}).get("reason") or ""
    cited = [p.rstrip(".,;:)") for p in re.findall(r"docs/delivery/[\w./-]+", reason)]
    if not got or got["status"] != "closed":
        return [f"BD-{b} is open"]
    if not (cited or re.search(r"\bb3:[0-9a-f]{8}|\bADR-\d{3}\b|\b[0-9a-f]{7,64}\b|\w+\.rs\b", reason)):
        return [f"BD-{b} was closed without naming its evidence"]
    return [f"BD-{b} was closed on {p}, which does not exist" for p in cited if p not in f["files"]]


def blockers(f: dict) -> list[str]:
    return [why for b in BLOCKERS for why in blocker_faults(f, b)]


def claims_over(f: dict) -> list[str]:
    """Implemented claim rows above the M0 ceiling, or `cross-isa` on the single-ISA branch."""
    bad = []
    for r in f["claims"]:
        name = f"{r['subject_family']}/{r['qoi']}"
        if r["implementation_status"] != "implemented" and r["gate"] != "green":
            continue
        if r["determinism"] == "cross-isa" and f.get("verification", {}).get("branch", "single-isa") == "single-isa":
            bad.append(f"{name} claims cross-isa on the single-ISA branch")
        if "validated" in str(r["declared_color"]).lower():
            bad.append(f"{name} claims Validated")
        if r["er_rung"] not in ("ER-N", "ER-E0", None) or r["dur_rung"] not in ("DUR0", None):
            bad.append(f"{name} claims {r['er_rung']}, {r['dur_rung']}")
    return bad


def deferral_faults(f: dict, d: dict) -> list[str]:
    bad = [f"deferral {d.get('arm')}: no {k}" for k in ("arm", "owner", "date", "acquisition") if not d.get(k)]
    return bad + [f"deferral {d.get('arm')}: its owner {b} is closed"
                  for b in re.findall(r"BD-\d{3}", d.get("owner") or "") if f["owners"].get(b) == "closed"]


def deferred_wrong(f: dict) -> list[str]:
    return [why for d in f["deferrals"] for why in deferral_faults(f, d)]


def dead_arms(f: dict) -> list[str]:
    """Named planted defects (§54.2) that none of the 29 gates is registered to catch. A gate that misses its own is a gate line."""
    caught = {pd for pds in f["pd"].values() for pd in pds}
    return [f"PD-{n:02d} is not among the planted defects of the 29 gates" for n in NAMED_PD if n not in caught]


def due_but_unlisted(f: dict) -> list[str]:
    listed = {*ACCEPTANCE, *OUTSIDE, *(f"G-VV-{g}" for g in CG), "G-WEDGE-00"}
    return [f"{g} is due at M0 and is not in this record" for g in f["due"] if g not in listed]


# ---- the phase review (§54.0 rule 5) -----------------------------------------------------------------------------------

def due(deadline: str) -> datetime.date | None:
    """The day an OPEN item is due: its latest date where the register names one, else the first week, month or phase in
    it. None when the register names only a section, a gate or an event."""
    text = deadline.split("closed_by")[0]
    m = (re.search(r"(?:latest|answer by) (month) (\d+)", text)
         or re.search(r"\b(week|months?) (\d+)|\b(M[0-6])\b|\bMVC-0 freeze", text, re.I))
    if not m:
        return None
    unit = (m[1] or "").lower()
    if unit == "week":
        return START + datetime.timedelta(weeks=int(m[2]))
    months = int(m[2]) if unit else PHASE_END[m[3].upper()] if m[3] else 1  # MVC-0 freezes in month 1
    year, month = divmod(START.month - 1 + months, 12)
    return datetime.date(START.year + year, month + 1, START.day)


def governs(f: dict, item: dict) -> str:
    """What governs an OPEN item: its default, unless an ADR decides it. An ADR that adopts the defaults decides nothing."""
    adr = re.search(r"closed_by: (ADR-\d+)", item["deadline"])
    if not adr:
        return "a default, not a decision"
    return f"a default, not a decision ({adr[1]} records it)" if "fail-closed default" in f["adrs"][adr[1]] else f"a decision: {adr[1]}"


def dated(text: str) -> str:
    """The text; a phase with no month or week beside it gets its months, because M0–M6 are phases and no dates (ADR-017)."""
    if re.search(r"\b(?:month|week)s?\b", text, re.I):
        return text
    return re.sub(r"\bM([0-6])\b", lambda m: f"{m[0]} (months {PHASE_END.get(f'M{int(m[1]) - 1}', 0)}–{PHASE_END[m[0]]})", text)


def open_rows(f: dict) -> list[list[str]]:
    return [[x["id"], x["owner"], dated(x["deadline"]), governs(f, x), x["fail_closed_default"]] for x in f["open"]]


def past_due(f: dict) -> list[dict]:
    today = datetime.date.fromisoformat(f["date"])
    return [x for x in f["open"] if governs(f, x).startswith("a default") and (d := due(x["deadline"])) and d < today]


def governed(f: dict) -> list[tuple[str, str | None]]:
    """The candidate's outputs that the month-3 branch record governs, each with the colour it states."""
    if not f["branch"]:
        return []
    out = [(f"claim row {r['subject_family']}/{r['qoi']}", r["declared_color"]) for r in f["claims"]
           if r["subject_family"] == BRANCH_FAMILY and r["implementation_status"] == "implemented"]
    return out + [(f"{j}, stage {s}", colour) for j, r in f["receipts"].items() for s, crate, kind, colour in r["outputs"]
                  if crate == BRANCH_CRATE and kind == "Evaluated"]


def review_gaps(f: dict) -> list[str]:
    """What keeps the phase review from being complete."""
    out = [f"{what} is governed by the no-data branch and does not state the Estimated ceiling" for what, colour in governed(f)
           if not str(colour).lower().startswith(("estimated", "verified"))]
    if why := stale(f, "loc"):
        out.append(f"phase review: {why}")
    if not f["receipts"]:
        out.append("phase review: no journey receipt at the candidate")
    return out


def review(f: dict) -> list[str]:
    lines = {g: gate_line(f, g) for g in [*ACCEPTANCE, *OUTSIDE, *(f"G-VV-{c}" for c in CG)]}
    named = lambda xs: ", ".join(xs) or "none"
    having = lambda title, *d: f"{title} ({sum(x.disposition in d for x in lines.values())}): " + named(g for g, x in lines.items() if x.disposition in d)
    fired = [f"{x.key}, {x.form}, fallback: {x.fallback.rstrip('.')}" for x in (kill_line(f, k) for k in KILLS) if x.fallback]
    used = {c for r in f["receipts"].values() for c in r["crates"]}
    on, off = [named(sorted(c for c in f["crates"] if (c in used) == want and c not in EXEMPT)) for want in (True, False)]
    late = lambda owner: (", ".join(x["id"] for x in past_due(f) if (x["owner"] == "owner") == owner) + ". A default, not a decision, governs each."
                          ).removeprefix(". A default, not a decision, governs each.") or "None."
    outputs = "; ".join(f"{what}, {colour}" for what, colour in governed(f))
    if not f["branch"]:
        branch = "There is no branch record, so it governs no output."
    elif outputs:
        branch = f"In force ({f['branch']}). It governs: {outputs}."
    else:
        branch = (f"In force ({f['branch']}). It governs no output of this candidate: no `{BRANCH_FAMILY}` claim row is implemented, "
                  f"and no receipt has a value from `{BRANCH_CRATE}`.")
    causes = ("`fchem-gym` is in the workspace, so the defects it and the coupons found have to be listed here." if "fchem-gym" in f["crates"] else
              "None. The first arm counts defects that coupons or the gym found, over two phases in a row. This is the first phase, "
              "and it has no coupon data and no `fchem-gym`.")
    out = ["## Phase review (plan §54.0 rule 5)", "",
           "- **Gates.** " + ". ".join([having("Green", MET), having("Red", MISS), having("Pending", PENDING), having("Unavailable", *UNMEASURED),
                                        having("Not applicable", NA)]) + ".",
           "- **Kills fired.** " + ("; ".join(fired) or "None") + ".",
           f"- **Owner items past their deadline on {f['date']}.** {late(True)}",
           f"- **Other items past their deadline.** {late(False)}",
           f"- **Crates on this candidate's journey receipts (G-SUB-06).** On: {on}. Off: {off}. Exempt: {named(sorted(EXEMPT))}, xtask.",
           f"- **Root causes that KILL-VV-06 counts.** {causes} The second arm is the CGR-01 audit: `{lines['G-VV-CGR-01'].disposition}`.",
           f"- **No-data branch (D-003).** {branch}", "",
           "### Code size against its budget (G-SUB-07)", ""]
    sizes = [c for c in f["loc"]["crates"] if c["name"] in {*f["crates"], "xtask"}] if f.get("loc") else []
    out += table("Crate | Lines | Target | Ceiling | Band",
                 [[c["name"], c["loc"], f"{c['target_low']}–{c['target_high']}", c["ceiling"], c["band"]] for c in sizes]) if sizes else ["Not measured.", ""]
    out += [f"### The {len(f['open'])} OPEN items", "", "From `plan/spec/open_items.toml`. Nothing here is decided by silence (plan §53.0 rule 4).", ""]
    return out + table(OPEN_HEAD, open_rows(f))


def reasons(f: dict) -> list[str]:
    """Everything that stops the exit."""
    out = list(f.get("inventory_problems", []))
    out += [f"row {x.key}: {x.why}" for x in rows(f) if x.blocks]
    out += [f"{x.key}: {x.why or x.form}" for x in (kill_line(f, k) for k in KILLS) if x.blocks]
    if "error" in f.get("verification", {}):
        out.append("G-RUNG-01 and all 29 verification gates: see candidate verification")
    else:
        out.extend(f.get("verification", {}).get("problems", []))
    out += [f"{x.key}: {x.why}" for x in (gate_line(f, g) for g in [*ACCEPTANCE, *OUTSIDE, *(f"G-VV-{c}" for c in CG)])
            if x.blocks and x.why != "see candidate verification"]
    out += [f"interop check {x.key}: {x.why}" for x in interop(f) if x.blocks]
    plan = by_lane(f, "xtask plan check", "", "plan-check")
    out += [f"{plan.key}: {plan.why}"] if plan.blocks else []
    return out + blockers(f) + claims_over(f) + deferred_wrong(f) + dead_arms(f) + due_but_unlisted(f) + review_gaps(f)


# ---- the record --------------------------------------------------------------------------------------------------------

def table(head: str, body: list[list]) -> list[str]:
    cells = lambda r: "| " + " | ".join(str(c).replace("|", "\\|").replace("\n", " ") for c in r) + " |"
    names = head.split(" | ")
    return [cells(names), "|" + "---|" * len(names), *map(cells, body), ""]


def gate_basis(f: dict) -> list[str]:
    """Provenance and the sixth input, kept apart from the qualified gate list."""
    check = f.get("verification")
    if not check:
        return []
    out = ["## Candidate verification", "", f"Evidence revision `{f['evidence_rev']}`.", ""]
    if merge := f.get("merge"):
        result = merge.get("coverage") or {}
        if "directions" in result:
            planted, honest = (result["directions"][d] for d in ("planted", "honest"))
            out += [
                f"Merge lane `{result['outcome']}` across {result['checks']} registered checks. "
                f"Observed {result['observed']} of {result['expected']} stages. "
                f"Passing controls included {planted[0]} of {planted[1]} planted and {honest[0]} of {honest[1]} honest.",
                f"CI registry `{result['registry_b3']}`, lane log `{result['log_b3']}`.", "",
            ]
            for stage, receipt in result["receipts"].items():
                for code in sorted(set(receipt["refusals"].values())):
                    refused = ", ".join(k for k, v in receipt["refusals"].items() if v == code)
                    out += [f"`{stage}` recorded `{code}` for {refused}. These stages refused the operation.", ""]
        if why := merge_problem(f):
            out += [why, ""]
    if "error" in check:
        return out + [check["error"], ""]
    trip = _receipt_gate_line(f, "G-RUNG-01")
    counts = {k: sum(x["receipt"] == k for x in check["leaves"].values()) for k in ("exact", "carried")}
    qualified = sum(gate_line(f, "G-VV-" + c).disposition == MET for c in CG)
    battery = check.get("batteries")
    mode = "exact commit required" if check["exact"] else "digest reuse permitted"
    store = f"handoff index `{check['index']}`" if check["index"] else "tracked receipts"
    out += [
        f"Verifier `{check['verifier']}`, branch `{check['branch']}`, strict M0, {mode}, {store}.",
        f"Registry `{check['inputs']['fchem_claims']}`, comparison base `{check['base']}`.",
        f"Lock `{check['inputs']['cargo_lock']}`, declarations `{check['inputs']['gate_inputs']}`.",
        "",
        f"Of 30 receipt checks, {counts['exact']} are exact and {counts['carried']} carried. "
        f"{qualified} of {len(CG)} verification gates qualify.",
        f"The BD-036 round trip is {trip.disposition} ({trip.value}).",
        (f"check-chem-claims found green batteries for {len(battery['green'])} of {battery['rows']} claim rows."
         if battery else "Claim batteries could not be checked."),
        "",
    ]
    return out


def _gate_record(f: dict, gate: str) -> dict | None:
    if gate in LANE_GATES:
        return f.get("merge")
    if gate in TEST_GATES:
        return f.get("tests")
    return f["gates"].get(gate)


def _basis(f: dict, gate: str, row: Line) -> str:
    if row.disposition != MET:
        return "deferred" if not row.blocks else "rejected"
    if gate in WEEK1:
        return "week one"
    if gate in LANE_GATES:
        return "exact (merge)"
    if gate in TEST_GATES:
        return "exact (tests)"
    names = [gate, *G_RUNG_01_COMPONENTS] if gate == "G-RUNG-01" else [gate]
    return "carried" if any(f["gates"].get(name, {}).get("carried") for name in names) else "exact"


def draft_json(f: dict) -> dict:
    """The same decisions that produce the human record. A cited digest is not a pass."""
    check = f["verification"]

    def decision(line: Line) -> dict:
        return {"disposition": line.disposition, "why": line.why, "blocks": line.blocks,
                "scientific_conclusion": "Inconclusive", "portfolio_action": line.action}

    gates = {}
    for gate in [*ACCEPTANCE, *OUTSIDE, *(f"G-VV-{c}" for c in CG)]:
        record = _gate_record(f, gate) or {}
        line = gate_line(f, gate)
        gates[gate] = decision(line) | {"basis": _basis(f, gate, line), "b3": record.get("digest"), "path": record.get("path")}
    return {
        "schema": "fchem.m0-draft.v1", "candidate": f["candidate"], "evidence_rev": f["evidence_rev"],
        "verification": {k: value for k, value in check.items() if k not in ("registry", "gates")},
        "merge": (f.get("merge") or {}).get("coverage"),
        "rows": {line.key: decision(line) for line in rows(f)}, "gates": gates,
        "green": sorted(g for g, d in gates.items() if d["disposition"] == MET), "blockers": reasons(f),
    }


def render(f: dict) -> str:
    stops, status = reasons(f), lambda x: [x.disposition, "Inconclusive", x.action]
    out = [
        "# G-WEDGE-00: the M0 exit record", "",
        f"**{'The exit holds.' if not stops else f'The exit is blocked. The last section gives {len(stops)} reason(s).'}** "
        f"Candidate `{f['candidate']}`.", "",
        "Written by `docs/delivery/BD-075/exit_record.py`; do not edit it. A line without evidence bound to the candidate is",
        "`Pending`. Each status has three separate fields (plan §54.0 rule 7). A row that exits on its fallback is",
        "`CriterionNotMet`, and never a pass.", "",
        "## The nine rows (plan §37.5)", "",
    ]
    r = rows(f)
    out += table("Row | Criterion | Value | Test disposition | Scientific conclusion | Portfolio action | Fallback in force",
                 [[x.key, c, x.value, *status(x), x.fallback or "—"] for x, c in zip(r, f["criteria"])])
    done = lambda x: "complete" if x.disposition == MET else "complete, on its fallback" if x.fallback else "not shown"
    out += table("Row | Engineering | Empirical test | A pass permits | Without it",
                 [[x.key, done(x), *ROW_CLAIMS[x.key]] for x in r])
    out += [f"Ceiling: {CEILING}", "", "## Kill criteria (plan §51.1, §54.2)", ""]
    out += table("Kill | Trigger | Form | Measured on | Test disposition | Scientific conclusion | Portfolio action | Fallback",
                 [[k, f["kills"][k]["trigger"], x.form, x.value, *status(x), x.fallback or "not in force"] for k in KILLS for x in [kill_line(f, k)]])
    out += ["## Live checks between M0 branches (BD-075.07)", ""]
    out += table("Check | Compares | Test disposition | Scientific conclusion | Portfolio action | Value",
                 [[x.key, INTEROP[x.key][0], *status(x), x.value] for x in interop(f)])
    cite = lambda e: f"`{e['path']}` `{e['digest']}`" if e else "—"
    def gate(g):
        line = gate_line(f, g)
        label = g + (f" ({QUALIFIER[g]})" if g in QUALIFIER else "")
        return [label, *status(line), _basis(f, g, line), line.value, cite(_gate_record(f, g))]

    head = "Gate | Test disposition | Scientific conclusion | Portfolio action | Basis | Value | Record"
    out += ["## Gates outside the wedge rows", ""] + table(head, [gate(g) for g in OUTSIDE])
    out += ["## Other gates due at M0 (plan §50, §54.2)", ""] + table(head, [gate(g) for g in ACCEPTANCE])
    out += ["## The 29 verification gates (plan §48.14)", ""] + table(head, [gate(f"G-VV-{g}") for g in CG])
    out += ["## Deferred, not live", ""] + table("Arm | Owner | Date | What would make it live", [[d.get("arm", ""), d.get("owner", ""), dated(d.get("date", "")), d.get("acquisition", "")] for d in f["deferrals"]])
    out += gate_basis(f)
    files = {n: f[n] for n in ("week1", "merge", "tests", "parse", "build", "week2", "search_record", "loc") if f.get(n)} | f["journeys"]
    out += ["## Evidence for the rows", ""] + table("File | BLAKE3 | Commit | Date", [[f"`{e['path']}`", f"`{e['digest']}`", f"`{e['commit']}`", e["date"]] for e in files.values()])
    out += review(f) + ["## What stops the exit", "", *(f"- {s}" for s in stops), *([] if stops else ["Nothing."]), ""]
    return "\n".join(out)


def words(text: str) -> list[str]:
    """Maturity words this project does not use (§37.5; DR-X2-10), and a phase written as a month."""
    return re.findall(r"L3-RANK|L4-COUPON|[Mm]onth M\d", text)


# ---- reading the evidence ----------------------------------------------------------------------------------------------

def _parse_run_passed(report: str) -> bool:
    """A comparison from a neighbouring test binary cannot qualify a skipped full parse."""
    lines = [_strict_json_loads(x, "row 4 parse") for x in report.partition("\ntest result:")[0].splitlines()
             if x.startswith("{") and ("g-wedge-00-row4-compare" in x or "g-wedge-00-row4-summary" in x)]
    summaries = [r for r in lines if r.get("stage") == "g-wedge-00-row4-summary"]
    comparisons = [r for r in lines if r.get("stage") == "g-wedge-00-row4-compare"]
    if len(summaries) != 2 or len(comparisons) != 1:
        return False
    check = comparisons[0]
    if any(r.get("outcome") != "PASS" or r.get("bead") != "BD-039.05" or r.get("crate") != "fchem-polymer"
           or not isinstance(r.get("inputs"), dict) or r["inputs"].get("file") != "b3:" + PARSE_FILE for r in [*summaries, check]):
        return False
    if "first_differing_index" not in check or check["first_differing_index"] is not None:
        return False
    if check.get("run1") == check.get("run2") or check.get("run1_log_blake3") == check.get("run2_log_blake3"):
        return False
    inputs = check["inputs"]
    digests = [inputs.get(key) for key in ("run1", "run2")]
    if any(not isinstance(d, str) or not re.fullmatch("b3:[0-9a-f]{64}", d) for d in digests):
        return False
    fields = ("records", "parsed", "refused", "panicked", "untyped", "refused_by_code")
    for key, summary in zip(("run1", "run2"), summaries, strict=True):
        if (not isinstance(summary.get("run"), str) or not summary["run"] or summary["run"] != check.get(key)
                or summary.get("run_digest") != inputs[key] or summary.get("parse_floor_met") is not True
                or not isinstance(summary.get("log_blake3"), str)
                or not re.fullmatch("b3:[0-9a-f]{64}", summary["log_blake3"])
                or summary["log_blake3"] != check.get(key + "_log_blake3")
                or not isinstance(summary.get("refused_by_code"), dict)
                or any(summary.get(k) != summaries[0].get(k) for k in fields)):
            return False
        counts = {k: summary.get(k) for k in fields}
        if _parse_problem(dict(counts, digests=[d[3:] for d in digests], codes=summary["refused_by_code"])):
            return False
        parsed, refused = counts["parsed"], counts["refused"]
        if (summary.get("typed_count") != f"PASS: {parsed} parsed + {refused} refused = {PARSE_ROWS}"
                or summary.get("target") != ("missed" if refused else "met")
                or type(summary.get("shortfall")) is not int or summary["shortfall"] != refused):
            return False
    return True


def cargo_outcomes(log: str) -> dict[str, str]:
    """`target::test` to its outcome, from the log of one `cargo test` run. The worse outcome wins when a name occurs twice."""
    out, rank = {}, {"ok": 0, "ignored": 1, "FAILED": 2}
    parse_reports = []
    for target, report in index("cargo_log").runs(log):
        if target == PARSE.split("::")[0]:
            parse_reports.append(report)
        for m in re.finditer(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", report, re.M):
            key = f"{target}::{m[1]}"
            out[key] = max(out.get(key, "ok"), m[2], key=rank.get)
    if out.get(PARSE) == "ok":
        if len(parse_reports) != 1 or not _parse_run_passed(parse_reports[0]):
            out[PARSE] = "missing or inconsistent pinned parse summaries and comparison"
    elif not parse_reports:
        # Reject ambiguous JSON even when the supplied fragment has no test header.
        for x in log.splitlines():
            if x.startswith("{") and "g-wedge-00-row4-compare" in x:
                _strict_json_loads(x, "row 4 parse comparison")
    return out


def spec_hashes(files: dict[str, bytes], b3) -> list[str]:
    """The hashes a run of these journey files can carry. The transcript is a run's own output: the run that writes it
    starts from an empty one, and later runs hash the committed one. Every other byte counts."""
    return [spec_hash(files, b3), spec_hash(files | {"transcript.jsonl": b""}, b3)]


def spec_hash(files: dict[str, bytes], b3) -> str:
    """The journey bundle hash of crates/fchem-vv/src/journey/bundle.rs."""
    frame = lambda x: len(x).to_bytes(8, "little") + x
    keep = sorted((p.encode(), b) for p, b in files.items() if not any(c.startswith(".") for c in p.split("/")))
    body = frame(b"fchem-vv/journey-spec/fchem.journey.v1") + len(keep).to_bytes(8, "little")
    return b3(body + b"".join(frame(p) + frame(b) for p, b in keep)).removeprefix("b3:")


def index(name: str = "verify_index"):
    spec = importlib.util.spec_from_file_location(name, HERE.parent / f"records/{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def _clean_git_env() -> dict[str, str]:
    return {k: v for k, v in os.environ.items() if not k.startswith("GIT_")} | {"GIT_OPTIONAL_LOCKS": "0"}


def git(*args: str, input_bytes: bytes | None = None) -> bytes:
    return subprocess.run(
        ["git", "-C", str(ROOT), *args],
        env=_clean_git_env(),
        input=input_bytes,
        capture_output=True,
        check=True,
        timeout=120,
    ).stdout


def _batch_blobs(names: list[str]) -> dict[str, bytes]:
    """Read immutable revision:path blobs in order. Keep newlines in paths out of the batch protocol."""
    safe = [name for name in names if "\n" not in name and "\r" not in name]
    if not safe:
        return {}
    data = git("cat-file", "--batch", input_bytes="".join(name+"\n" for name in safe).encode())
    return _split_blobs(safe, data)


def _split_blobs(names: list[str], data: bytes) -> dict[str, bytes]:
    src = io.BytesIO(data)
    found = {}
    for name in names:
        header = re.fullmatch(rb"[0-9a-f]{40} blob ([0-9]+)\n", src.readline())
        if not header:
            raise ValueError(f"missing or invalid Git blob for {name}")
        size = int(header[1])
        raw = src.read(size)
        if len(raw) != size or src.read(1) != b"\n":
            raise ValueError(f"truncated Git blob for {name}")
        found[name] = raw
    if src.read(1):
        raise ValueError("unexpected trailing Git object")
    return found


def _strict_json_loads(text: str, label: str = "json"):
    def no_dups(pairs):
        out = {}
        for k, v in pairs:
            if k in out:
                raise ValueError(f"{label}: duplicate JSON key {k!r}")
            out[k] = v
        return out
    def bad_number(token):
        raise ValueError(f"{label}: invalid JSON number {token}")

    return json.loads(text, object_pairs_hook=no_dups, parse_constant=bad_number)


def delivery_files(review: str) -> set[str]:
    """Files and directories a blocker can cite in the committed review tree."""
    listed = git("ls-tree", "-rz", "--name-only", review, "--", "docs/delivery")
    files = {p.decode() for p in listed.split(b"\0") if p}
    folders = {str(pathlib.PurePosixPath(p).parent) for p in files}
    return files | folders | {p + "/" for p in folders}


def revision(ref: str) -> str:
    return git("rev-parse", "--verify", "--end-of-options", ref + "^{commit}").decode().strip()


def _inventory(rev: str) -> set[str]:
    return {p.decode() for p in git("ls-tree", "-rz", "--name-only", rev).split(b"\0") if p}


def _merge_stages(log: str, lines: list[dict]) -> tuple[str, dict]:
    revisions = {x["git_rev"] for x in lines}
    stages = {x["stage"]: x["outcome"] for x in lines}
    if len(revisions) != 1 or len(stages) != len(lines):
        raise ValueError(f"{log} has mixed revisions, duplicate stages or no records")
    return lines[0]["git_rev"], stages


def _journey_specs(rev: str, folder: str, vi) -> list[str]:
    prefix = f"data/journeys/{folder}"
    with tarfile.open(fileobj=io.BytesIO(git("archive", rev, prefix))) as tar:
        files = {m.name.removeprefix(prefix + "/"): tar.extractfile(m).read() for m in tar if m.isfile()}
    return spec_hashes(files, vi.b3_bytes)


def _journey_filing(receipt, address, hashes):
    return {"digest": address, "journey": receipt["journey"], "profile": receipt.get("profile", "missing"),
            "revision": receipt["git_rev"], "phase": receipt.get("phase"), "verdict": receipt["verdict"]["colour"],
            "spec": receipt["spec_hash"], "current": receipt["spec_hash"] in hashes,
            "accounted": not uncharged(receipt),
            "refusals": {s["name"]: s["outcome"].get("code") for s in receipt["stages"]
                         if s["outcome"]["kind"] == "Refused"}}


def _read_journey(rev: str, name: str, raw: bytes, log: bytes, address: str, spec: dict) -> dict:
    """Read one immutable pair. The receipt and its log cannot supply their own stage schedule."""
    try:
        receipt = _strict_json_loads(raw.decode(), name)
        if receipt["git_rev"] != rev or receipt["journey"] != name.split("/")[2]:
            raise ValueError("wrong journey or revision")
        if (receipt["schema"] != "fchem.journey-receipt.v1" or receipt["journey"] != spec["id"]
                or receipt["profile"] not in (spec.get("profiles") or [None])):
            raise ValueError("wrong receipt schema, specification or profile")
        suffix = "." + receipt["profile"] if receipt["profile"] else ""
        if name.split("/")[-1] != f"{receipt['spec_hash']}{suffix}.{rev[:12]}.json":
            raise ValueError("path disagrees with the specification, profile or revision")

        def stages(doc):
            return [(s["name"], s["owner_crate"]) for s in doc["stages"]]

        if stages(receipt) != stages(spec):
            raise ValueError("receipt stages or owners differ from the candidate")
        # Split on LF only. Reject blank records and preserve U+2028 inside JSON strings.
        events = log.removesuffix(b"\n").split(b"\n") if log else []
        lines = [_strict_json_loads(line.decode(), f"{name}l:{i}") for i, line in enumerate(events, 1)]
        check_log_bindings(receipt, lines, address)
        return receipt
    except (KeyError, TypeError, ValueError, IndexError, RecursionError) as error:
        raise ValueError(f"invalid journey filing {name}: {error}") from error


def gather(rev: str, *, require_exact_commit: bool = False, candidate_index: pathlib.Path | None = None,
           evidence_rev: str | None = None, branch: str | None = None, xtask: pathlib.Path | None = None) -> dict:
    return candidate_reader(rev, evidence_rev=evidence_rev)(
        require_exact_commit=require_exact_commit, candidate_index=candidate_index, branch=branch, xtask=xtask)


def candidate_reader(rev: str, *, evidence_rev: str | None = None):
    """Read immutable Git evidence once for a group of drafts of the same candidate.

    Only the resolved commits are shared. Reopen and check the entire handoff,
    verifier, receipt store and both CLI reports on every call.
    """
    vi = index()
    rev = revision(rev)
    evidence = revision(evidence_rev) if evidence_rev else rev
    if evidence != rev:
        git("merge-base", "--is-ancestor", rev, evidence)
    tracked = _inventory(rev)
    filed = _inventory(evidence) if evidence != rev else tracked

    # Only explicitly named measurement records can be filed later. A later
    # checkout never changes the candidate's inputs, issue ledger or policy.
    def filing(path: str) -> str:
        if (path.startswith(("docs/delivery/BD-075/", "ledger/journeys/"))
                or path in {"docs/delivery/G-WEDGE-00-row4.parse.toml", "docs/delivery/BD-069/build_time_record.json"}
                or (path.endswith("/gate_evidence.json") and not path.startswith("docs/delivery/BD-016/"))):
            return evidence
        return rev

    gate_paths = sorted(p for p in filed if re.fullmatch(r"docs/delivery/BD-[^/]+/gate_evidence\.json", p))
    blobs = _batch_blobs([f"{filing(path)}:{path}" for path in gate_paths])

    def at(path: str, r: str = rev) -> bytes:
        key = f"{r}:{path}"
        if key not in blobs:
            blobs[key] = git("show", key)
        return blobs[key]

    def record(path: str) -> bytes:
        return at(path, filing(path))

    @functools.cache
    def digest(path: str) -> str:
        return vi.b3_bytes(record(path))

    def source(path: str, commit: str, date: str, **more) -> dict:
        return {"path": path, "digest": digest(path), "commit": commit, "date": date[:10], **more}

    def log_lines(path):
        return [_strict_json_loads(line, path) for line in record(path).decode().splitlines() if line.strip()]

    toml = lambda path, r=rev: tomllib.loads(at(path, r).decode())
    load = lambda path: _strict_json_loads(record(path).decode(), path)
    exists = lambda path: path in filed
    asupersync = lambda r: sum(p["name"] == "asupersync" for p in toml("Cargo.lock", r)["package"])
    spec = {r["id"]: r for r in toml("plan/spec/phase_tables.toml")["phase_table"]}["M0"]
    criteria = next(o["rows"] for o in spec["summary_obligations"] if o["gate_id"] == "G-WEDGE-00")[:9]
    f: dict = {"candidate": rev, "evidence_rev": evidence, "inventory_problems": [],
               "criteria": [re.sub(r"^Row \d: ", "", c) for c in criteria]}
    f["toolchain"] = toml("rust-toolchain.toml")["toolchain"]["channel"]

    path = "docs/delivery/BD-016/gate_evidence.json"
    week1 = load(path)["gate_evidence"]
    g = week1["G-SUB-01"]
    f["week1"] = source(path, g["commit"], g["date"], outcome=g["value"], toolchain=g["last_run"]["run_env"]["toolchain"])
    pins = lambda r: sorted({(p["name"], p["rev"]) for v in toml("franken-stack.lock", r).values() if isinstance(v, list)
                             for p in v if isinstance(p, dict) and p.get("name") == "frankensim" and "rev" in p})
    f["pins"] = {"week1": pins(g["commit"]), "now": pins(rev)}

    # A run of the whole lane registers every check; `--only` runs are partial and are never a verdict.
    f["locks"] = {rev: asupersync(rev)}
    own = "docs/delivery/BD-075/merge.jsonl"
    merge_lines = None
    for log in [*sorted(p for p in tracked if re.fullmatch(r"ledger/ci/merge\.[^/]+\.jsonl", p)), *([own] if exists(own) else [])]:
        try:
            lines = log_lines(log)
            ran, stages = _merge_stages(log, lines)
        except (KeyError, TypeError, ValueError) as error:
            f["inventory_problems"].append(f"invalid merge log {log}: {error}")
            continue
        if not isinstance(ran, str) or not re.fullmatch("[0-9a-f]{40}", ran):
            continue
        if "ci/registry/check-substrate" in stages:
            f["locks"][ran] = asupersync(ran)
        if ran == rev and log == own:
            f["merge"] = source(log, ran, lines[0]["ts"], stages=stages)
            merge_lines = lines

    path = "docs/delivery/BD-075/tests.json"
    if exists(path):
        t = load(path)
        f["tests"] = source(path, t["commit"], t["date"], outcomes=t["outcomes"])
    path = "docs/delivery/G-WEDGE-00-row4.parse.toml"
    p = tomllib.loads(record(path).decode())
    f["parse"] = source(path, p["commit"], p["date"],
                        **_parse_evidence(p, toml(PARSE_PIN), digest(PARSE_PIN)))
    path = "docs/delivery/BD-069/build_time_record.json"
    b = load(path)
    f["build"] = source(path, b["commit"], b["date"], value_ms=b.get("value_ms"), kill_wedge_01=b.get("kill_wedge_01"),
                        **{key: b[key] for key in ("xtask_drag", "outcome_log", "status") if key in b})
    path = "docs/delivery/BD-192/week2_record.json"
    w = load(path)
    versions = git("log", "--format=%H", rev, "--", path).decode().split()
    f["week2"] = source(path, w["commit"], w["date"], kill=w["kill_wedge_01"], versions=[_strict_json_loads(at(path, r), path)["kill_wedge_01"] for r in versions])

    path = "docs/delivery/BD-075/loc.json"
    if exists(path):
        size = load(path)
        f["loc"] = source(path, size["git_rev"], size["eval_date_utc"], crates=size["crates"])
    f["date"] = git("show", "-s", "--format=%cs", rev).decode().strip()
    f["open"] = toml("plan/spec/open_items.toml")["open_item"]
    f["adrs"] = {r["id"]: r["title"] for v in toml("plan/spec/adrs.toml").values() if isinstance(v, list) for r in v}
    f["receipts"], f["journeys"], folders = {}, {}, {}
    filed_journeys = {}

    @functools.cache
    def current_specs(journey):
        return _journey_specs(rev, folders[journey], vi)

    for x in next(v for v in toml("data/journeys/INDEX.toml").values() if isinstance(v, list)):
        folders[x["id"]] = x["dir"]
    for path in sorted(p for p in filed if re.fullmatch(r"ledger/journeys/[^/]+/[^/]+\." + rev[:12] + r"\.json", p)):
        j = path.split("/")[2]
        if j not in folders:
            f["inventory_problems"].append(f"unknown journey {j}")
            continue
        try:
            journey_spec = toml(f"data/journeys/{folders[j]}/journey.toml")
            got = _read_journey(rev, path, record(path), record(path + "l") if exists(path + "l") else b"",
                                digest(path), journey_spec)
        except ValueError as error:
            f["inventory_problems"].append(str(error))
            continue
        if merge_lines is not None:
            filed_journeys[path] = _journey_filing(got, digest(path), current_specs(j))
        f["receipts"][path.removeprefix("ledger/journeys/")] = {
            "crates": got["crates_exercised"], "outputs": [[s["name"], s["owner_crate"], s["outcome"]["kind"], s["claim_colour"]] for s in got["stages"]]}
        if j not in ("J-B-01", "J-B-02"):
            continue
        if j in f["journeys"]:
            f["inventory_problems"].append(f"ambiguous {j} receipts")
            continue
        f["journeys"][j] = source(path, got["git_rev"], f["date"],
                                  spec_hash=got["spec_hash"], spec_now=current_specs(j), verdict=got["verdict"]["colour"],
                                  uncharged=uncharged(got), stages={s["name"]: s["outcome"]["kind"] for s in got["stages"]})

    f["crates"] = [m.split("/")[1] for m in toml("Cargo.toml")["workspace"]["members"] if m.startswith("crates/")]
    m0 = next(r for r in toml("registries/schedule.toml")["row"] if r["id"] == "M0")
    f["scheduled"], f["closed"] = [c["name"] for c in m0["crates"]], m0["closed"]
    recorded = re.search(r"OWNER_RULING_PACKET\.md`\s*\(BLAKE3\s*`([0-9a-f]{64})`,\s*sent\s*(\d{4}-\d\d-\d\d)", at(PLAN).decode())
    f["packet"] = {"digest": vi.b3_bytes(at("docs/delivery/OWNER_RULING_PACKET.md")).removeprefix("b3:"), "recorded": recorded[1], "sent": recorded[2]}
    path = "docs/delivery/G-DATA-17.toml"
    s = toml(path)
    f["searches"] = {n: s["value"][k]["hits"] for k, n in (("a", "PU series"), ("b", "PCM composites")) if k in s["value"]}
    f["search_record"] = source(path, s["commit"], s["date"])

    f["gates"] = {k: source(week1_path, v["commit"], v["date"], planted=v["planted"]["outcome"], honest=v["honest"]["outcome"])
                  for week1_path in ["docs/delivery/BD-016/gate_evidence.json"] for k, v in week1.items()}
    controls = at("docs/delivery/BD-073.closeout.jsonl").decode()
    caught, planned = re.search(r"check controls: (\d+)/(\d+) caught", controls).groups()
    f["gates"]["G-DATA-17"] = f["search_record"] | {"planted": "CAUGHT" if caught == planned else "PASS",
                                                    "honest": "PASS" if "check honest record: pass" in controls else "FAIL"}
    for e in gate_paths:
        doc = load(e)
        for g in doc.get("gates") or [] if doc.get("schema") == "fchem.gate-arm-record.v1" else []:
            new = source(e, doc["commit"], doc["date"], planted=g["planted_outcome"], honest=g["honest_outcome"])
            if g["gate_id"] not in f["gates"] or new["commit"] == rev:
                f["gates"][g["gate_id"]] = new
    keys = {f"G-VV-{c}" for c in CG}
    # Never let a raw arm record stand in for one of the 30 verified inputs.
    for name in keys | {"G-RUNG-01"}:
        f["gates"].pop(name, None)
    spec_gates = toml("plan/spec/gates.toml")["gate"]
    f["due"] = [g["id"] for g in spec_gates if re.match(r"M0\b|Commit 1\b|Week 1\b", g["phase"]) or re.search(r"from M0\b", g["phase"])]
    staging = toml("crates/fchem-vv/registers/g_vv_staging.toml")
    entries = [x for v in staging.values() if isinstance(v, list) for x in v if isinstance(x, dict)]
    f["pd"] = {}
    for x in entries:
        gate = next((str(x[k]) for k in ("gate", "id", "gate_id") if k in x), "")
        if gate.removeprefix("G-VV-") in CG:
            f["pd"].setdefault("G-VV-" + gate.removeprefix("G-VV-"), []).extend(int(n) for n in re.findall(r"PD-(\d+)", json.dumps(x)))
    f["kills"] = {k["id"]: k for k in toml("plan/spec/kills.toml")["kill"] if k["id"] in KILLS}

    beads = log_lines(".beads/issues.jsonl")
    epics = {m[1]: r for r in beads if r["issue_type"] == "epic" and (m := re.match(r"BD-(\d{3})\b(?!\.)", r["title"]))}
    f["blockers"] = {b: {"status": epics[b]["status"], "reason": epics[b].get("close_reason")} for b in BLOCKERS if b in epics}
    # BD-123 records the month-3 branch; its ADR names the state.
    state = re.search(r"§34\.2 state \d", at("docs/adr/ADR-128-pu-series-scope.md").decode())[0]
    f["branch"] = f"ADR-128, {state}" if epics["123"]["status"] == "closed" else ""
    f["owners"] = {f"BD-{b}": r["status"] for b, r in epics.items()}
    # A later filing can support an already recorded closure, never close an
    # issue on the candidate's behalf. Ignore the working index entirely.
    f["files"] = delivery_files(evidence)
    isa = dict(re.findall(r"^\| (arm|owner|date|acquisition) \| (.+?) \|$", at("docs/delivery/SINGLE_ISA_BRANCH.md").decode(), re.M))
    build = toml("docs/delivery/BD-003.07/g_sub_100_build_arm.toml")
    f["build_arm"] = build["status"]
    f["deferrals"] = [
        {"arm": "G-SUB-100, build arm", "owner": "operator (OPEN-SUB-100), BD-606", "date": "M1", "acquisition": build["acquisition"]},
        isa | {"arm": "G-VV-CG5-02, cross-ISA arm"},
        {"arm": "G-CLM-03, NL-70 arm", "owner": "BD-459", "date": "M2", "acquisition": "the endpoint-validation fixture of BD-459"},
        {"arm": "G-SUB-08, process half; G-SUB-09", "owner": "BD-183, BD-606, BD-607", "date": "M1",
         "acquisition": "a child-process watchdog and a qualified host class (§42.6, §46.3)"},
    ]
    base = f
    report = runpy.run_path(str(HERE / "gate_report.py"))
    commit_inputs = report["CommitInputs"](vi, git, rev)
    mc = index("merge_coverage")

    @functools.cache
    def merge_inputs():
        return digest(mc.REGISTRY), mc.schedule(toml)

    def read(*, require_exact_commit: bool = False, candidate_index: pathlib.Path | None = None,
             branch: str | None = None, xtask: pathlib.Path | None = None) -> dict:
        f = copy.deepcopy(base)
        f["require_exact_commit"] = require_exact_commit
        try:
            checked = report["verify"](vi, git, rev, candidate_index, branch, require_exact_commit,
                                       keys, G_RUNG_01_COMPONENTS, xtask, source=commit_inputs)
        except report["ERRORS"] as error:
            # No fallback to last_run, date, an outer PASS, or a second digest implementation.
            why = "M0 verification unavailable: " + report["_brief"](error)
            disposition = MISS if isinstance(error, ValueError) else PENDING
            checked = {"error": why, "rung": disposition, "leaves": {}, "problems": [why]}
            f["claims"] = load("fchem-claims.json")["rows"]
        else:
            f["claims"] = checked["registry"]["rows"]
            f["gates"].update(checked["gates"])
            f["require_exact_commit"] = checked["exact"]
        f["verification"] = checked
        if merge_lines is not None:
            # A broken receipt handoff cannot hide a lane failure. Conversely,
            # an unavailable inventory cannot erase independent gate results.
            try:
                registry_b3, planned = merge_inputs()
                binary = xtask or report["_bindings"]().DEFAULT_XTASK_BIN
                inv = mc.inventory(binary, registry_b3, vi, _strict_json_loads, _clean_git_env(), checked.get("verifier"))
                coverage = mc.reconcile(inv, rev, merge_lines, planned, receipts=filed_journeys)
            except report["ERRORS"] as error:
                coverage = {"error": "merge inventory unavailable: " + report["_brief"](error),
                            "candidate": rev, "outcome": "Unavailable", "complete": False}
            f["merge"]["coverage"] = coverage | {"log_b3": f["merge"]["digest"]}
        return f

    return read


# ---- planted mistakes --------------------------------------------------------------------------------------------------

def honest() -> dict:
    rev, src = "c" * 40, lambda n, **m: {"path": f"docs/delivery/{n}", "digest": "b3:" + "0" * 64, "commit": "c" * 40, "date": "2026-12-23", **m}
    checks = "check-substrate check-runtime-identity check-corpus-licenses check-color journeys check-schedule check-journey-coverage check-chem-claims plan-check".split()
    stages = {f"ci/{c}{arm}": "PASS" for c in {*checks, *sum(LANE_GATES.values(), [])} for arm in ("", "/t/planted", "/t/honest")} | {"ci/check-corpus-licenses/g_data_06::planted_arms_are_rejected_100_percent/planted": "PASS"}
    week = {"fired": False, "test_disposition": MET, "scientific_conclusion": "Inconclusive", "portfolio_action": "Continue"}
    receipt = lambda n: src(n, spec_hash="s", spec_now=["s"], verdict="green", uncharged="", stages={"stoichiometry": "Evaluated"})
    gates = [*ACCEPTANCE, *OUTSIDE, *(f"G-VV-{g}" for g in CG)]
    return {
        "candidate": rev, "criteria": ["on nightly-2026-08-31", *(f"criterion {n}" for n in range(2, 10))],
        "toolchain": "nightly-2026-08-31", "week1": src("w1", outcome="PASS", toolchain="nightly-2026-08-31"),
        "pins": {"week1": [1], "now": [1]}, "locks": {rev: 1},
        "merge": src("m", stages=stages, coverage=dict(candidate=rev, log_b3="b3:" + "0" * 64,
                                                       outcome="PASS", complete=True, filed=True)),
        "tests": src("t", outcomes={n: "ok" for n in NAMED_TESTS}),
        "parse": src("p", codes={}, digests=["d"*64]*2, records=PARSE_ROWS, parsed=PARSE_ROWS,
                     refused=0, panicked=0, untyped=0),
        "build": src("b", value_ms=60_000), "week2": src("w2", kill=week, versions=[copy.deepcopy(week)]), "build_arm": "Unavailable",
        "journeys": {"J-B-01": receipt("j1"), "J-B-02": receipt("j2")},
        "crates": ["a", "b"], "scheduled": ["a", "b"], "closed": "yes",
        "packet": {"digest": "x", "recorded": "x", "sent": "2026-11-30"}, "searches": {"PU series": 0, "PCM composites": 3}, "search_record": src("s"),
        "gates": {g: src(g, planted="FAIL", honest="PASS") for g in gates}, "claims": [], "due": gates,
        "pd": {"G-VV-CG0-01": list(NAMED_PD)},
        "kills": {k: {"trigger": "t", "fallback": "the fallback text", "fallback_action": "Stop"} for k in KILLS},
        "blockers": {b: {"status": "closed", "reason": "docs/delivery/ok.json, test g_x.rs"} for b in BLOCKERS},
        "loc": src("l", crates=[{"name": "a", "loc": 1, "target_low": 1, "target_high": 2, "ceiling": 2, "band": "normal"}]),
        "date": "2027-01-20", "adrs": {"ADR-120": "OPEN-OWN-01 is answered Yes", "ADR-124": "M0 OPEN-OWN fail-closed defaults"},
        "open": [{"id": i, "owner": o, "deadline": d, "fail_closed_default": f"the default of {i}"} for i, o, d in (
            ("OPEN-OWN-01", "owner", "Week 1; closed_by: ADR-120"), ("OPEN-OWN-13", "owner", "(c) month 1 (closed_by: ADR-124); (a) remains open"),
            ("OPEN-OWN-02", "owner", "Week 1; at the latest month 2; closed_by: ADR-124"), ("OPEN-DATA-05", "data lead", "MVC-0 freeze"),
            ("OPEN-SUB-102", "operator", "M0 (BD-063)"), ("OPEN-SUB-06", "operator", "§45.2"))],
        "branch": "ADR-128, §34.2 state 3", "receipts": {"J-B-01/s.json": {"crates": ["a"], "outputs": [["network", BRANCH_CRATE, "Absent", None]]}},
        "owners": {"BD-459": "open"}, "files": {"docs/delivery/ok.json"},
        "deferrals": [{"arm": "a", "owner": "BD-459", "date": "M2", "acquisition": "it"}],
    }


def self_test() -> int:
    failures, count = [], 0

    def case(name: str, edit, stops: str | None = None, line=None, want=None):
        """`stops`: text one reason must hold, or None when the exit must hold. `line`, `want`: one line's exact status."""
        nonlocal count
        count += 1
        f = honest()
        edit(f)
        got = reasons(f)
        if (stops is None) != (not got) or (stops and not any(stops in g for g in got)):
            failures.append(f"{name}: expected {stops or 'the exit to hold'}, got {got}")
        if line:
            x = line(f)
            if want != (x.disposition, x.action, bool(x.fallback)):
                failures.append(f"{name}: {(x.disposition, x.action, bool(x.fallback))} is not {want}")

    def put(path: str, value):
        def edit(f):
            *way, last = path.split("/")
            for k in way:
                f = f[k]
            f.__setitem__(last, value) if value is not ... else f.__delitem__(last)
        return edit

    both = lambda *edits: lambda f: [e(f) for e in edits]
    lane_fails = lambda check: lambda f: f["merge"]["stages"].__setitem__(f"ci/{check}", "FAIL")
    old = "0" * 40
    case("the honest record", lambda f: None)
    # row 1
    case("two asupersync ids", lambda f: f["locks"].update({"d" * 40: 2}), "row 1: not exactly one")
    case("no asupersync id", lambda f: f["locks"].update({"d" * 40: 0}), "row 1: not exactly one")
    case("another toolchain", put("toolchain", "nightly-2026-07-01"), "row 1")
    case("a compile receipt on another toolchain", put("week1/toolchain", "nightly-2026-07-01"), "row 1")
    # row 2, and the kills it feeds
    case("a planted pack accepted", lane_fails("check-corpus-licenses"), "row 2: KILL-WEDGE-04")
    case("the planted packs were not run", lambda f: f["merge"]["stages"].pop(next(s for s in f["merge"]["stages"] if "g_data_06" in s)), "row 2: did not run")
    # row 3
    case("a replay that differs", lambda f: f["tests"]["outcomes"].update({ROUND_TRIP[0]: "FAILED"}), "row 3: failed")
    case("a replay that was skipped", lambda f: f["tests"]["outcomes"].update({ROUND_TRIP[0]: "ignored"}), "row 3: did not run")
    # row 4
    row = lambda n: lambda f: rows(f)[n - 1]
    miss = lambda codes, **m: lambda f: f["parse"].update({"parsed": PARSE_ROWS - 1, "refused": 1, "codes": codes} | m)
    case("one typed refusal in the full file", miss({"FCHEM-IO-X": 1}), None, row(4), (MISS, "Continue", True))
    for total in (0, 7239, PARSE_ROWS + 1):
        case(f"wrong denominator {total}", both(put("parse/records", total), put("parse/parsed", total)),
             "row 4: expected nonnegative")
    case("negative number refused", miss({"FCHEM-IO-X": -1}, refused=-1, parsed=PARSE_ROWS + 1),
         "row 4: expected nonnegative")
    case("blank comparison", put("parse/digests", ["", ""]), "row 4: expected two complete")
    case("a refusal with no type", miss({}, untyped=1), "row 4: a structure")
    case("a refusal with another type", miss({"FCHEM-ID-X": 1}), "row 4: a structure")
    case("two parse runs that differ", put("parse/digests", ["d"*64, "e"*64]), "row 4: the two runs differ")
    case("a panic", put("parse/panicked", 1), "row 4: a panic")
    # row 5 and KILL-WEDGE-01
    kill = lambda k: lambda f: kill_line(f, k)
    case("60 s", put("build/value_ms", 60_000), None, row(5), (MET, "Continue", False))
    case("61 s", put("build/value_ms", 61_000), None, row(5), (MISS, "Continue", True))
    case("90 s", put("build/value_ms", 90_000), None, kill("KILL-WEDGE-01"), (MET, "Continue", False))
    case("91 s", put("build/value_ms", 91_000), None, row(5), (MISS, "Stop", True))
    case("91 s fires the kill", put("build/value_ms", 91_000), None, kill("KILL-WEDGE-01"), (MISS, "Stop", True))
    case("no build time", put("build/value_ms", None), "row 5: the build record holds no value")
    for invalid in (True, -1, 1.5, 2**64):
        case(f"invalid build milliseconds {invalid}", put("build/value_ms", invalid), "row 5: value_ms")
    drag = dict(full_workspace_ms=95_000, exclude_xtask_ms=35_000, xtask_delta_ms=60_000)
    timing = put("build/xtask_drag", drag)
    case("exclude xtask reported as full", both(timing, put("build/value_ms", 35_000)), "row 5: value_ms differs",
         kill("KILL-WEDGE-01"), (PENDING, "Continue", False))
    full = both(timing, put("build/value_ms", 95_000))
    case("full timing fires the kill", full, None, kill("KILL-WEDGE-01"), (MISS, "Stop", True))
    case("wrong drag", both(full, put("build/xtask_drag", drag | {"xtask_delta_ms": 0})), "row 5: xtask_delta_ms")
    case("no full timing", both(full, put("build/xtask_drag", {})), "row 5: invalid xtask_drag")
    case("wrong build outcome", both(full, put("build/outcome_log", "PASS")), "row 5: outcome_log")
    outcome = dict(kill_id="KILL-WEDGE-01", band="MEASURED-MISS", fired=True, test_disposition=MISS,
                   scientific_conclusion="Inconclusive", portfolio_action="Stop", fallback=AMENDED_FALLBACK)
    case("honest build outcome", both(full, put("build/kill_wedge_01", outcome)), None, row(5), (MISS, "Stop", True))
    case("kill suppressed", both(full, put("build/kill_wedge_01", outcome | {"fired": False})), "row 5: KILL-WEDGE-01")
    case("missing fallback", both(full, put("build/kill_wedge_01", outcome | {"fallback": None})), "without its amended fallback")
    met = outcome | dict(band="TARGET-MET", test_disposition=MET, fired=False, portfolio_action="Continue")
    case("unfired build with fallback", put("build/kill_wedge_01", met), "did not fire but records a fallback")
    case("merged build status", put("build/status", "PASS"), "merges the three status fields")
    fired = lambda **m: {"fired": True, "scientific_conclusion": "Inconclusive", "portfolio_action": "Stop"} | m
    week = lambda k: both(put("week2/kill", k), put("week2/versions", [copy.deepcopy(k)]))
    unmeasured = fired(kill_kind="UNMEASURED-KILLED", test_disposition="Unavailable")
    case("a measured miss in week 2", week(fired(kill_kind="MEASURED-MISS", test_disposition=MISS)), None, row(5), (MISS, "Stop", True))
    case("not measured in week 2", week(unmeasured), None, kill("KILL-WEDGE-01"), ("Unavailable", "Stop", True))
    case("not measured, and Pending", week(unmeasured | {"test_disposition": PENDING}), "row 5: the week-2 record's three")
    case("not measured, and Continue", week(unmeasured | {"portfolio_action": "Continue"}), "row 5: the week-2 record's three")
    case("fired, with no form", week(fired(test_disposition=MISS)), "row 5: the week-2 record has no valid form")
    case("a week-2 verdict rewritten later", lambda f: f["week2"]["versions"].append(unmeasured), "row 5: the week-2 record's verdict was rewritten")
    case("new wording around the same verdict", lambda f: f["week2"]["versions"].append(f["week2"]["kill"] | {"reason": "other words"}))
    # row 6
    for n, t in (("A-1", A1), ("A-2", A2), ("A-9", A9[0]), ("a caller's own interval admitted", MINT[1])):
        case(f"{n} fails", lambda f, t=t: f["tests"]["outcomes"].update({t: "FAILED"}), "row 6: failed")
    case("CGR-03 not live", put("gates/G-VV-CGR-03", ...), "row 6: G-VV-CGR-03: no record")
    # row 7
    case("an old J-B-02 receipt", put("journeys/J-B-02/commit", old), "row 7: no J-B-02 receipt at the candidate")
    case("a receipt for another specification", put("journeys/J-B-02/spec_hash", "t"), "row 7: the J-B-02 receipt has another spec_hash")
    case("the stoichiometry stage did not run", put("journeys/J-B-01/stages", {}), "row 7: J-B-01 did not pass")
    case("a merge without the journeys", lambda f: f["merge"]["stages"].pop("ci/journeys"), "row 7: did not run: journeys")
    # the live interop checks
    for n, (_, _, tests) in INTEROP.items():
        for t in tests:
            case(f"interop {n}: {t} fails", lambda f, t=t: f["tests"]["outcomes"].update({t: "FAILED"}), f"interop check {n}: failed")
            case(f"interop {n}: {t} not run", lambda f, t=t: f["tests"]["outcomes"].pop(t), f"interop check {n}: did not run")
    case("a J-B-01 receipt without its charges", put("journeys/J-B-01/uncharged", "no charge for threads"), "interop check 3: the J-B-01 receipt: no charge for threads")
    case("no J-B-01 receipt to read", put("journeys/J-B-01", ...), "interop check 3: no J-B-01 receipt")
    # row 8 and KILL-PORT-02
    case("a crate ahead of its row", put("crates", ["a", "b", "early"]), "row 8: KILL-PORT-02")
    case("a crate missing", put("crates", ["a"]), "KILL-PORT-02: KILL-PORT-02")
    case("a crate unused for 14 days", lane_fails("check-journey-coverage"), "row 8: failed")
    # row 9
    case("the packet sent in week 2", put("packet/sent", "2026-12-05"), "row 9: sent after week 1")
    case("another packet than the recorded one", put("packet/digest", "y"), "row 9: the packet differs")
    case("a missing search report", put("searches/PU series", ...), "row 9: no search report: PU series")
    # freshness, gates, completeness
    for n in ("merge", "tests", "parse", "build"):
        case(f"old {n} evidence", put(f"{n}/commit", old), "is bound to 000000000000")
        case(f"no {n} evidence", put(n, None), f"no {n} evidence")
    case("a gate record from another revision", put("gates/G-CLM-70/commit", old), "G-CLM-70: its record is bound to")
    case("a receipt from before the candidate, on the same inputs", both(put("gates/G-CLM-70/commit", old), put("gates/G-CLM-70/carried", True)),
         line=lambda f: gate_line(f, "G-CLM-70"), want=(MET, "Continue", False))
    case("a receipt from before the candidate, on other inputs", both(put("gates/G-CLM-70/commit", old), put("gates/G-CLM-70/carried", False)),
         "G-CLM-70: its record is bound to")
    case("a reused receipt with a failed arm", both(put("gates/G-CLM-70/commit", old), put("gates/G-CLM-70/carried", True), put("gates/G-CLM-70/honest", "FAIL")),
         "G-CLM-70: an arm gave")
    case("exact-commit rejects a reusable receipt", both(put("require_exact_commit", True), put("gates/G-CLM-70/commit", old), put("gates/G-CLM-70/carried", True)),
         "G-CLM-70: exact-commit required", line=lambda f: gate_line(f, "G-CLM-70"), want=(PENDING, "Continue", False))
    # G-RUNG-01 composite (§13.5): top-level round-trip receipt never overrides a stale or failing component
    for cid in G_RUNG_01_COMPONENTS:
        case(f"G-RUNG-01 stale component {cid} under fresh parent", put(f"gates/{cid}/commit", old),
             f"G-RUNG-01: §13.5 composite incomplete ({cid}:", line=lambda f: gate_line(f, "G-RUNG-01"), want=(PENDING, "Continue", False))
    case("G-RUNG-01 failing component under fresh parent", put("gates/G-VV-CG3-01/planted", "PASS"),
         "G-RUNG-01: §13.5 composite failed (G-VV-CG3-01:", line=lambda f: gate_line(f, "G-RUNG-01"), want=(MISS, "Stop", False))
    case("G-RUNG-01 failing component overrides another stale component",
         both(put("gates/G-VV-CG0-04/commit", old), put("gates/G-VV-CG3-01/honest", "FAIL")),
         "G-RUNG-01: §13.5 composite failed (G-VV-CG3-01:", line=lambda f: gate_line(f, "G-RUNG-01"), want=(MISS, "Stop", False))
    case("G-RUNG-01 stale round-trip with all 5 components met", put("gates/G-RUNG-01/commit", old),
         "G-RUNG-01: its record is bound to", line=lambda f: gate_line(f, "G-RUNG-01"), want=(PENDING, "Continue", False))
    case("G-RUNG-01 composite met via reusable digest", both(put("gates/G-VV-CG0-04/commit", old), put("gates/G-VV-CG0-04/carried", True)),
         None, line=lambda f: gate_line(f, "G-RUNG-01"), want=(MET, "Continue", False))
    case("G-RUNG-01 exact-commit rejects reusable component",
         both(put("require_exact_commit", True), put("gates/G-VV-CG0-04/commit", old), put("gates/G-VV-CG0-04/carried", True)),
         "G-RUNG-01: §13.5 composite incomplete (G-VV-CG0-04: exact-commit required",
         line=lambda f: gate_line(f, "G-RUNG-01"), want=(PENDING, "Continue", False))
    case("a gate without a record", put("gates/G-SUB-103", ...), "G-SUB-103: no record")
    case("an envelope test that did not run", put("tests/outcomes/" + ENVELOPE[2], ...), "G-SUB-08: did not run")
    case("an envelope test that failed", put("tests/outcomes/" + ENVELOPE[1], "FAILED"), "G-SUB-08: failed")
    case("a lane gate whose planted test did not run", lambda f: f["merge"]["stages"].pop("ci/bundle-check/t/planted"), "G-DATA-94: no planted test ran")
    case("a lane gate that fails", lane_fails("bundle-check"), "G-DATA-94: failed")
    line_of = lambda g: lambda f: gate_line(f, g)
    case("no qualified host", lambda f: None, None, line_of("G-SUB-100"), ("Unavailable", "Continue", False))
    case("a build arm with another status", both(put("build_arm", "Pending"), put("gates/G-SUB-100", ...)), "G-SUB-100: no record")
    case("a planted defect that passed", put("gates/G-DATA-95/planted", "PASS"), "G-DATA-95: an arm gave")
    case("a gate due at M0 but not listed", lambda f: f["due"].append("G-NEW-01"), "G-NEW-01 is due at M0")
    case("a named defect no gate catches", lambda f: f["pd"]["G-VV-CG0-01"].remove(47), "PD-47 is not among")
    case("plan check fails", lane_fails("plan-check"), "xtask plan check: failed")
    # the other kills
    case("one re-key arm not run", lambda f: f["tests"]["outcomes"].pop(REKEY["anchor from a method-unstated row"]), "KILL-ID-01: did not run")
    case("a re-key that is not invertible", lambda f: f["tests"]["outcomes"].update({REKEY["not invertible"]: "FAILED"}), "KILL-ID-01: failed", kill("KILL-ID-01"), (MISS, "Stop", True))
    case("the FrankenSim pin moved", put("pins/now", [2]), "KILL-SUB-01: the pin moved")
    # blockers
    case("an open blocker", put("blockers/192/status", "open"), "BD-192 is open")
    case("a blocker closed without evidence", put("blockers/561/reason", "Done, all good."), "BD-561 was closed without naming")
    case("a blocker with no reason", put("blockers/561/reason", None), "BD-561 was closed without naming")
    case("a blocker closed on an absent record", put("blockers/561/reason", "see docs/delivery/gone.json."), "docs/delivery/gone.json, which does not exist")
    # claims and deferrals
    claim = {"subject_family": "s", "qoi": "q", "implementation_status": "implemented", "gate": "green", "determinism": "same-isa",
             "declared_color": "verified-enclosure", "er_rung": "ER-E0", "dur_rung": None}
    case("a claim within the ceiling", put("claims", [claim]))
    case("a cross-isa claim", put("claims", [claim | {"determinism": "cross-isa"}]), "claims cross-isa")
    case("a cross-isa plan that is not implemented", put("claims", [claim | {"determinism": "cross-isa", "implementation_status": "unimplemented", "gate": "ungated"}]))
    case("a Validated claim", put("claims", [claim | {"declared_color": "Validated"}]), "claims Validated")
    case("an ER-E1 claim", put("claims", [claim | {"er_rung": "ER-E1"}]), "claims ER-E1")
    case("a deferral without a date", lambda f: f["deferrals"][0].pop("date"), "no date")
    case("a deferral whose owner is closed", put("owners/BD-459", "closed"), "its owner BD-459 is closed")

    def same(name, got, want):
        nonlocal count
        count += 1
        if got != want:
            failures.append(f"{name}: {got!r} is not {want!r}")

    # the phase review
    days = {"Week 1; at the latest month 2": "2027-01-28", "Requested week 1; latest month 6; closed_by: ADR-126": "2027-05-28",
            "Filed week 1; answer by month 6, before the M2 work": "2027-05-28", "Week 1–month 2": "2026-12-05",
            "Months 2–6 (G-RUNG-07)": "2027-01-28", "M1, before BD-081's first worker spawn": "2027-05-28", "MVC-0 freeze": "2026-12-28",
            "Month 1 (MVC-0 freeze)": "2026-12-28", "Before W3 (≥ M3)": "2028-05-28", "(c) month 1 (closed_by: ADR-124); (a) month 12": "2026-12-28"}
    for text, day in days.items():
        same(f"due: {text}", str(due(text)), day)
    same("no date to read", [due(x) for x in ("§45.2", "G-CLM-05", "Before distribution")], [None] * 3)
    f = honest()
    text = render(f)
    same("the review as written", verdict(f, text), 0)
    late = re.findall(r"^- \*\*O.*past their deadline.*", text, re.M)
    same("owner items past their deadline", [x in late[0] for x in ("OPEN-OWN-13", "OPEN-OWN-02", "OPEN-OWN-01")], [True, False, False])
    same("they are governed by a default", ["A default, not a decision, governs each." in x for x in late], [True, True])
    row_of = lambda item: re.findall(rf"^\| {item} .*\n", text, re.M)[0]
    same("an answered item is a decision", "a decision: ADR-120" in row_of("OPEN-OWN-01"), True)
    adopted = "a default, not a decision (ADR-124 records it)"
    same("a default passed off as a decision", verdict(f, text.replace(row_of("OPEN-OWN-02"), row_of("OPEN-OWN-02").replace(adopted, "a decision: ADR-124"))), 1)
    same("a missing item", verdict(f, text.replace(row_of("OPEN-DATA-05"), "")), 1)
    same("a default in other words", verdict(f, text.replace("the default of OPEN-DATA-05", "another default")), 1)
    for start in ("- **Gates.**", "- **Kills fired.**", "- **Owner items", "- **Crates on", "- **Root causes", "- **No-data branch", "| a | 1 |"):
        same(f"without {start}", verdict(f, "\n".join(x for x in text.split("\n") if not x.startswith(start))), 1)
    logged = lambda t: {x["stage"]: x["outcome"] for x in exit_log(f, t) if x["outcome"] != "PASS"}
    lines = list(exit_log(f, text))
    every = [*BLOCKERS, *rows(f), *KILLS, *ACCEPTANCE, *OUTSIDE, *CG, *f["deferrals"], "plan-check", *f["open"]]
    same("the log has one line for each", (len(lines), len({x["stage"] for x in lines})), (len(every), len(every)))
    same("each judged line cites a file besides the record", [x["stage"] for x in lines if len(x["inputs"]) < 2], [])
    deferred = {"g-wedge-00/gate/G-SUB-100": "Unavailable"}
    same("the log of a whole record", logged(text), deferred)
    same("the log names a missing item", logged(text.replace(row_of("OPEN-DATA-05"), "")), deferred | {"phase-review/OPEN-DATA-05": "FAIL"})
    whole, f = f, honest()
    put("blockers/192/status", "open")(f)
    lane_fails("check-schedule")(f)
    f["gates"].pop("G-ID-90")
    f["deferrals"][0].pop("date")
    miss({"FCHEM-IO-X": 1})(f)
    stopped = {"g-wedge-00/BD-192": "FAIL", "g-wedge-00/row-4": "FAIL", "g-wedge-00/row-8": "FAIL", "g-wedge-00/kill/KILL-PORT-02": "FAIL",
               "g-wedge-00/gate/G-SUB-05": "FAIL", "g-wedge-00/gate/G-ID-90": "PENDING", "g-wedge-00/deferral/a": "FAIL"}
    same("the log of a stopped exit", logged(render(f)), deferred | stopped)
    said = {x["stage"].removeprefix("g-wedge-00/"): x for x in exit_log(f, render(f))}
    same("a row on its fallback says so", "target miss recorded" in said["row-4"]["fallback"], True)
    same("a fired kill says its form", said["kill/KILL-PORT-02"]["form"], "MEASURED-MISS")
    f = whole
    put("build/value_ms", 91_000)(f)
    text = render(f)
    fallback = "KILL-WEDGE-01, MEASURED-MISS, fallback: the fallback text"
    same("a fired kill with its form and fallback", fallback in re.findall(r"^- \*\*Kills fired.*", text, re.M)[0], True)
    same("a fired kill without its fallback", verdict(f, text.replace(fallback, "KILL-WEDGE-01")), 1)
    network = lambda colour: lambda f: f["receipts"]["J-B-01/s.json"].update(outputs=[["network", BRANCH_CRATE, "Evaluated", colour]])
    case("a branch output without its ceiling", network(None), "J-B-01/s.json, stage network is governed by the no-data branch")
    case("the same output with it", network("Estimated"))
    case("exact arithmetic in the branch", network("Verified"))
    case("the same output with no branch record", both(network(None), put("branch", "")))
    gel = {"subject_family": BRANCH_FAMILY, "qoi": "gel-point", "implementation_status": "implemented", "gate": "ungated", "determinism": "same-isa",
           "declared_color": "uncoloured", "er_rung": "ER-E0", "dur_rung": None}
    case("a claim row without its ceiling", put("claims", [gel]), "claim row pu-network/gel-point is governed")
    case("a claim row with it", put("claims", [gel | {"declared_color": "estimated"}]))
    case("no receipt to read", put("receipts", {}), "phase review: no journey receipt")
    case("no code sizes", put("loc", None), "phase review: no loc evidence")
    case("old code sizes", put("loc/commit", old), "phase review: docs/delivery/l is bound to")

    # Use the accounting from a recorded run as a control, never as candidate evidence.
    fixture = ROOT / "ledger/journeys/J-A-01" / (
        "0574049214ba0aa44f2fbd0db90e9b1b02d991e42829a4777dc00dfe9a515a93.known-answer.e9bd4caca70f.json")
    charged = json.loads(fixture.read_text(encoding="utf-8"))
    same("a complete record", uncharged(charged), "")
    same("no record", uncharged({"spec_hash": "s", "stages": []}), "no ResourceContract")
    for path, value in [
        ("resources/contract/lineage", "b3:" + "0" * 64),
        ("resources/attempts", charged["resources"]["attempts"][:-1]),
        ("budget_used/wall_ms", charged["budget_used"]["wall_ms"] + 1),
        ("budget_used/retries_charged", False),
        *((f"resources/charges/{currency}", ...) for currency in CURRENCIES),
    ]:
        changed = copy.deepcopy(charged)
        put(path, value)(changed)
        problem = uncharged(changed)
        if path.startswith("resources/charges/") or path == "budget_used/wall_ms":
            same(f"diagnoses {path}", path.rsplit("/", 1)[1] in problem, True)
        case(f"incorrect {path}", put("journeys/J-B-01/uncharged", problem),
             "interop check 3: the J-B-01 receipt: invalid resource accounting")

    # the text: only what the evidence gives is accepted
    f = honest()
    miss({"FCHEM-IO-X": 1})(f)
    text = render(f)
    same("a fallback is not written as a pass", re.findall(r"^\| 4 .*", text, re.M)[0].count(MET), 0)
    same("it says which fallback", "target miss recorded: 99.99% parsed" in text, True)
    same("three status fields on every row", all(r.count("Inconclusive") == 1 for r in re.findall(r"^\| \d \| (?!complete|not).*", text, re.M)), True)
    same("the committed text", verdict(f, text), 0)
    same("a miss retyped as a pass", verdict(f, text.replace(MISS, MET)), 1)
    same("a dropped field", verdict(f, text.replace(" | Inconclusive", "", 1)), 1)
    same("a gate moved into the rows", verdict(f, text.replace("| G-CLM-70 ", "| 10 ")), 1)
    f["blockers"]["561"]["status"] = "open"
    same("a blocked exit", verdict(f, render(f)), 3)
    same("a blocked exit says so", "The exit is blocked. The last section gives 1 reason(s)." in render(f), True)
    lane_row = re.findall(r"^\| G-SUB-05 .*", render(f), re.M)[0]
    same("a lane gate cites the lane's log", f"`{f['merge']['path']}` `{f['merge']['digest']}`" in lane_row, True)
    cited = [g for g in TEST_GATES if f"`{f['tests']['path']}` `{f['tests']['digest']}`" in re.findall(rf"^\| {g} .*", render(f), re.M)[0]]
    same("a gate judged by tests cites their outcomes", cited, list(TEST_GATES))
    same("words", (words(text), words("L3-RANK at month M1, not month 2, L1–L2")), ([], ["L3-RANK", "month M1"]))
    # the journey hash, against a receipt of the merge lane (J-B-02 at 873b852a hashed an empty transcript)
    files = {"a": b"1", ".hidden/x": b"2", "transcript.jsonl": b"out"}
    b3 = index().b3_bytes
    same("a run that writes the transcript", spec_hash({"a": b"1", "transcript.jsonl": b""}, b3) in spec_hashes(files, b3), True)
    same("a run after it", spec_hash({"a": b"1", "transcript.jsonl": b"out"}, b3) in spec_hashes(files, b3), True)
    same("one other byte", spec_hash({"a": b"2", "transcript.jsonl": b""}, b3) in spec_hashes(files, b3), False)
    same("another transcript", spec_hash({"a": b"1", "transcript.jsonl": b"other"}, b3) in spec_hashes(files, b3), False)
    # reading a log
    end = lambda word, n: f"test result: {word}. {n} passed; 0 failed; 0 ignored\n"
    # The two streams of a worker's log interleave: the second binary is announced before the first one reports.
    second = "   Running unittests src/lib.rs (/w/debug/build/fchem-x/0123456789abcdef/out/fchem_x-0123456789abcdef)\n"
    log = ("     Running tests/kver.rs (/w/target/debug/deps/kver-0123456789abcdef)\nrunning 2 tests\n" + second +
           "test a ... ok\ntest m::b ... FAILED\n" + end("FAILED", 1) + "running 2 tests\ntest a ... ignored, slow\ntest kver ... ok\n" + end("ok", 1))
    same("cargo output", cargo_outcomes(log), {"kver::a": "ok", "kver::m::b": "FAILED", "fchem_x::a": "ignored", "fchem_x::kver": "ok"})
    docs = "   Doc-tests fchem_x\nrunning 1 test\ntest src/lib.rs - f (line 1) ... ok\n" + end("ok", 1)
    same("documentation tests are left out", cargo_outcomes(log + docs), cargo_outcomes(log))

    def refused(text: str) -> bool:
        try:
            return not cargo_outcomes(text)
        except ValueError:
            return True

    same("a binary that never reported", refused(log.replace("running 2 tests\ntest a ... ignored", "test a ... ignored")), True)
    same("a report cut short", refused(log.removesuffix(end("ok", 1))), True)
    same("two runs in one log", refused(log + docs + log), True)
    parse = "     Running tests/polymetrix_full.rs (target/debug/deps/polymetrix_full-0123456789abcdef)\nrunning 1 test\n"
    scope = dict(bead="BD-039.05", crate="fchem-polymer", outcome="PASS")
    file_b3, run_b3 = "b3:" + PARSE_FILE, "b3:" + "a"*64
    summary = dict(scope, stage="g-wedge-00-row4-summary", inputs={"file": file_b3},
                   target="met", shortfall=0, typed_count=f"PASS: {PARSE_ROWS} parsed + 0 refused = {PARSE_ROWS}",
                   records=PARSE_ROWS, parsed=PARSE_ROWS, refused=0, panicked=0, untyped=0,
                   refused_by_code={}, run_digest=run_b3, parse_floor_met=True)
    a = dict(summary, run="one", log_blake3="b3:" + "1"*64)
    b = dict(summary, run="two", log_blake3="b3:" + "2"*64)
    compare = dict(scope, stage="g-wedge-00-row4-compare", run1=a["run"], run2=b["run"],
                   inputs=dict(file=file_b3, run1=run_b3, run2=run_b3), first_differing_index=None,
                   run1_log_blake3=a["log_blake3"], run2_log_blake3=b["log_blake3"])
    done = "test polymetrix_full_set_two_runs ... ok\n" + end("ok", 1)
    def qualified(*lines):
        body = "".join(json.dumps(r) + "\n" for r in lines)
        return cargo_outcomes(parse + body + done)[PARSE] == "ok"

    same("the parse test with its data", qualified(a, b, compare), True)
    same("the parse test without its data", qualified(), False)
    same("two parse runs that differ", qualified(a, b, dict(compare, inputs=dict(compare["inputs"], run2="b3:"+"3"*64))), False)
    same("missing first run", qualified(b, compare), False)
    same("wrong input", qualified(a, dict(b, inputs={"file": run_b3}), compare), False)
    same("shortened second run", qualified(a, dict(b, records=1, parsed=1), compare), False)
    same("two comparison lines", qualified(a, b, compare, compare), False)
    same("inconsistent typed count", qualified(a, dict(b, typed_count="FAIL"), compare), False)
    other = parse.replace("polymetrix_full", "different_binary")
    foreign = other + "".join(json.dumps(r) + "\n" for r in (a, b, compare)) + done
    same("comparison from another binary", cargo_outcomes(foreign + parse + done)[PARSE] == "ok", False)
    same("reused log", qualified(a, b, dict(compare, run2_log_blake3=a["log_blake3"])), False)
    same("a deadline that names a phase", dated("M1; closed_by: ADR-001"), "M1 (months 2–6); closed_by: ADR-001")
    same("a deadline that names the first phase", dated("M0"), "M0 (months 0–2)")
    same("a deadline that states its month", dated("Month 12 (M2 exit)"), "Month 12 (M2 exit)")
    same("a deadline without a phase", dated("§46.3 (KILL-SUB-03)"), "§46.3 (KILL-SUB-03)")
    same("a name that passes once and fails once", cargo_outcomes(log + log.replace("a ... ok", "a ... FAILED"))["kver::a"], "FAILED")
    print("\n".join(failures) or f"exit_record: all {count} self-tests pass")
    return 1 if failures else 0


def _row_files(f: dict, n: int) -> list[dict | None]:
    """The files that `rows` reads row `n` from."""
    names = {1: ("week1", "merge"), 3: ("tests",), 4: ("parse", "tests"), 5: ("build", "week2"), 6: ("tests", "merge"), 9: ("search_record",)}
    out = [f.get(x) for x in names.get(n, ("merge",))]
    if n == 6:
        out.append(f["gates"].get("G-VV-CGR-03"))
    if n == 7:
        out += [f["journeys"].get(j) for j in ("J-B-01", "J-B-02")]
    if n == 9:
        out.append({"path": "docs/delivery/OWNER_RULING_PACKET.md", "digest": "b3:" + f["packet"]["digest"]})
    return out


def _kill_files(f: dict, kill: str) -> list[dict | None]:
    """The files that `kill_line` reads this kill criterion from."""
    if kill in ("KILL-PORT-02", "KILL-WEDGE-01"):
        return _row_files(f, 8 if kill == "KILL-PORT-02" else 5)
    if kill == "KILL-ID-01":
        return [f.get("tests")]
    lane_too = [] if kill in ("KILL-SUB-01", "KILL-CLM-01") else [f.get("merge")]
    return [_gate_record(f, g) for g in KILL_GATES.get(kill, [])] + lane_too


def exit_log(f: dict, text: str):
    """One §56.0 log line per blocker, row, kill criterion, gate, deferral and OPEN item (BD-075.01 to .06, .08 and .09).

    The Rust tests of the live checks (BD-075.07) print their own lines. LOG_SCHEMA.md section 3 has no word for a row on its
    fallback or for a form of a kill, so such a line is FAIL or Unavailable and `fallback` and `form` say which. A deferral's
    PASS says that its owner, date and acquisition are recorded, and never that the arm is live.
    """
    started, now = time.monotonic(), datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    held, b3 = set(text.splitlines()), index().b3_bytes
    record = b3(text.encode())

    def line(bead: str, stage: str, outcome: str, inputs: dict, **more) -> dict:
        return {"ts": now, "run": "m0-exit-record", "bead": bead, "journey": None, "stage": stage, "crate": None,
                "git_rev": f["candidate"], "inputs": {"record": record} | inputs, "outcome": outcome, "refusal": None, "colour": None,
                "grants": [], "policy": None, "budget": {"wall_s": 60, "rss_mib": 512, "cores": 1},
                "elapsed_ms": round(1000 * (time.monotonic() - started)), **{k: v for k, v in more.items() if v}}

    def judged(bead: str, stage: str, x: Line, files: list, **more) -> dict:
        word = {MET: "PASS", MISS: "FAIL", PENDING: "PENDING"}.get(x.disposition, "Unavailable")
        return line(bead, stage, word, {e["path"]: e["digest"] for e in files if e}, value=x.value, why=x.why, fallback=x.fallback, form=x.form,
                    test_disposition=x.disposition, scientific_conclusion="Inconclusive", portfolio_action=x.action, **more)

    def checked(bead: str, stage: str, wrong: list[str], inputs: dict, **more) -> dict:
        return line(bead, stage, "FAIL" if wrong else "PASS", inputs, why="; ".join(wrong), **more)

    item = lambda x: {"item": b3(json.dumps(x, sort_keys=True).encode())}
    for b in BLOCKERS:
        yield checked("BD-075.01", f"g-wedge-00/BD-{b}", blocker_faults(f, b), item(f["blockers"].get(b)))
    for x, criterion in zip(rows(f), f["criteria"], strict=True):
        yield judged(ROW_BEADS[x.key], f"g-wedge-00/row-{x.key}", x, _row_files(f, x.key), criterion=criterion)
    for k in KILLS:
        yield judged("BD-075.05", f"g-wedge-00/kill/{k}", kill_line(f, k), _kill_files(f, k))
    for g in [*ACCEPTANCE, *OUTSIDE, *(f"G-VV-{c}" for c in CG)]:
        yield judged("BD-075.06", f"g-wedge-00/gate/{g}", gate_line(f, g), [_gate_record(f, g)])
    for d in f["deferrals"]:
        name = re.sub(r"[^\w-]+", "-", d.get("arm") or "unnamed")
        yield checked("BD-075.08", f"g-wedge-00/deferral/{name}", deferral_faults(f, d), item(d), arm_state="not live")
    yield judged("BD-075.08", "g-wedge-00/plan-check", by_lane(f, "plan-check", "", "plan-check"), [f.get("merge")])
    for x, row in zip(f["open"], open_rows(f), strict=True):
        wrong = [] if table(OPEN_HEAD, [row])[2] in held else ["the record does not hold its register row word for word"]
        yield checked("BD-075.09", f"phase-review/{x['id']}", wrong, item(x), default=x["fail_closed_default"] if wrong else "")


def verdict(f: dict, text: str) -> int:
    if text != render(f) or words(text):
        return 1
    return 3 if reasons(f) else 0


def _review_command(action, rest):
    parser = argparse.ArgumentParser(prog=f"exit_record.py {action}")
    if action == "draft":
        parser.add_argument("rev")
        parser.add_argument("--json", action="store_true")
    parser.add_argument("--candidate-index", type=pathlib.Path)
    parser.add_argument("--evidence-rev")
    parser.add_argument("--branch", choices=("single-isa", "dual-isa"))
    parser.add_argument("--xtask-bin", type=pathlib.Path)
    parser.add_argument("--require-exact-commit", action="store_true")
    args = parser.parse_args(rest)
    evidence = args.evidence_rev
    if action == "draft":
        rev = args.rev
    else:
        text = (ROOT / RECORD).read_text(encoding="utf-8")
        candidate = re.search(r"Candidate `([0-9a-f]{40})`", text)
        if not candidate:
            raise ValueError("missing candidate revision in exit record")
        rev = candidate[1]
        if not evidence:
            bound = re.search(r"Evidence revision `([0-9a-f]{40})`", text)
            evidence = bound[1] if bound else git("log", "-1", "--format=%H", "--", RECORD).decode().strip()
    f = gather(rev, require_exact_commit=args.require_exact_commit, candidate_index=args.candidate_index,
               evidence_rev=evidence, branch=args.branch, xtask=args.xtask_bin)
    if action == "draft":
        print(json.dumps(draft_json(f), sort_keys=True) if args.json else render(f))
        return 3 if reasons(f) else 0
    if action == "log":
        print("\n".join(json.dumps(x, ensure_ascii=False) for x in exit_log(f, text)))
        return verdict(f, text.removesuffix("\n"))
    got = verdict(f, text.removesuffix("\n"))
    print({0: "the exit holds", 1: f"{RECORD} is not what the evidence gives", 3: "the exit is blocked:"}[got])
    if got == 3:
        print("\n".join(f"  {r}" for r in reasons(f)))
    if got == 1 and "error" in f["verification"]:
        print(f["verification"]["error"], file=sys.stderr)
    return got


def main() -> int:
    match sys.argv[1:]:
        case ["--test"]:
            return self_test()
        case ["draft" | "check" | "log" as action, *rest]:
            try:
                return _review_command(action, rest)
            except (OSError, KeyError, IndexError, ValueError, TypeError, RuntimeError, subprocess.SubprocessError) as error:
                print("exit_record: " + " ".join(str(error).split())[:350], file=sys.stderr)
                return 1
        case ["tests", rev, *logs] if logs:
            vi, seen, taken = index(), {}, []
            for p in map(pathlib.Path, logs):
                try:
                    got = cargo_outcomes(p.read_text(encoding="utf-8", errors="replace"))
                except ValueError as e:
                    print(f"{p.name}: {e}", file=sys.stderr)
                    return 1
                taken.append({"log": p.name, "blake3": vi.b3_file(p), "tests": len(got), "failed": sorted(k for k, o in got.items() if o == "FAILED")})
                seen |= {k: o for k, o in got.items() if k in NAMED_TESTS and seen.get(k) != "FAILED"}
            rev = git("rev-parse", "--verify", rev + "^{commit}").decode().strip()
            print(json.dumps({"schema": "fchem.exit-tests.v1", "commit": rev, "date": datetime.datetime.now(datetime.UTC).date().isoformat(),
                              "logs": taken, "outcomes": dict(sorted(seen.items()))}, indent=1))
            return 0 if len(seen) == len(NAMED_TESTS) and "FAILED" not in seen.values() else 1
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
