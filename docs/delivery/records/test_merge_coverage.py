#!/usr/bin/env python3
"""Check the complete merge inventory against immutable filings and one-change challenges.

Run without arguments for unit checks. With --xtask-bin, supply fresh --case-log
and --summary paths. The integration check reads Git objects, never runs the lane.
"""
import argparse
from collections import Counter
from datetime import datetime, timezone
import json
from pathlib import Path
import subprocess
import sys
import time
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "BD-075"))
import exit_record as er

mc = er.index("merge_coverage")
vi = er.index()
REV = "30adb7000d441d10922b702347518be064d109d1"
FILING = "97847274bb3fb48516a159709c9351db3e550983"
FAILED = "cdd8f5de362200e835744c3691422a2c2ebb27e4"
POSITIVE = "docs/delivery/BD-075/merge.jsonl"
NEGATIVE = "docs/delivery/BD-027/bd_027_07_failing_lane.jsonl"
PARTIAL = "ledger/ci/merge.6faa81507f79.jsonl"
STALE = "ledger/ci/merge.unrecorded.jsonl"
OTHER = "b3:" + "f" * 64


def read_log(raw):
    return [er._strict_json_loads(line, "lane") for line in raw.decode().splitlines()]


def load(rev, path):
    return er.git("show", f"{rev}:{path}")


def schedule(rev):
    return mc.schedule(lambda path: tomllib.loads(load(rev, path).decode()))


def filings():
    """The output being tested cannot choose which evidence files count."""
    names = er.git("ls-tree", "-r", "--name-only", FILING, "ledger/journeys").decode().splitlines()
    index = tomllib.loads(load(REV, "data/journeys/INDEX.toml").decode())["journey"]
    bundles = {j["id"]: er._journey_specs(REV, j["dir"], vi) for j in index if j["cadence"] == "EveryMerge"}
    specs = {j["id"]: tomllib.loads(load(REV, f"data/journeys/{j['dir']}/journey.toml").decode())
             for j in index if j["cadence"] == "EveryMerge"}
    receipts = {}
    for name in names:
        if name.endswith(f".{REV[:12]}.json"):
            raw = load(FILING, name)
            address = vi.b3_bytes(raw)
            body = er._read_journey(REV, name, raw, load(FILING, name + "l"), address, specs[name.split("/")[2]])
            receipts[name] = er._journey_filing(body, address, bundles[body["journey"]])
    mc.require(len(receipts) == 4, "expected four filed journey receipts")
    return receipts


def changes(rows):
    """Vary every stage or control in place, leaving all unrelated fields untouched."""
    index = {r["stage"]: i for i, r in enumerate(rows)}

    def replace(i, **patch):
        return rows[:i] + [rows[i] | patch] + rows[i + 1:]

    for stage, i in index.items():
        r = rows[i]
        yield "absent", stage, rows[:i] + rows[i + 1:]
        yield "duplicate", stage, rows[:i] + [r] + rows[i:]
        yield "revision", stage, replace(i, git_rev=FAILED)
        yield "run", stage, replace(i, run="other-run")
        yield "unavailable", stage, replace(i, outcome="Unavailable")
        yield "failed", stage, replace(i, outcome="FAIL")
        if "wall_ms" in r:
            for defect, value in (("missing", None), ("bool", True), ("negative", -1),
                                  ("over", r["budget"]["wall_s"] * 1000 + 1)):
                yield "wall-" + defect, stage, replace(i, wall_ms=value)
        if "libtest" in r:
            prefix, _, direction = stage.rsplit("/", 2)
            yield "substitute", stage, replace(i, stage=f"{prefix}/other::unregistered/{direction}")
            yield "package", stage, replace(i, package="other")
            yield "test", stage, replace(i, libtest="ignored")
            for key in ("arm", "arm_run_output"):
                yield key, stage, replace(i, inputs=r["inputs"] | {key: OTHER})
        if "kind" in r:
            for key in ("lane", "owner", "ids", "kind", "invocation"):
                yield key, stage, replace(i, **{key: "other"})
            yield "entry", stage, replace(i, inputs=dict(entry=OTHER))
        if "arms" in r:
            for d in mc.DIRS:
                n = r["arms"][d][0]
                yield "subtotal", stage + "/" + d, replace(i, arms=r["arms"] | {d: [n + 1, n + 1]})
                yield "numeric_type", stage + "/" + d, replace(i, arms=r["arms"] | {d: [float(n), n]})
            yield "primary", stage, replace(i, check_run="exit 1")
            yield "command", stage, replace(i, inputs=r["inputs"] | {"invocation": OTHER})
        if stage.startswith("ci-journeys/"):
            yield "profile", stage, replace(i, profile="other")
            yield "receipt", stage, replace(i, inputs=r["inputs"] | {"receipt": OTHER})
            yield "path", stage, replace(i, receipt_path="/other")
            yield "reason", stage, replace(i, reasons=["tier mismatch"])
    i = index[mc.WEB]
    detail = rows[i]["detail"]
    for key, val in [("caught", 3), ("expected", True), ("exit_code", 1), ("command", "other"),
                     ("site_digest", "missing"), ("exit_codes", detail["exit_codes"] | {"claims": 0})]:
        yield "web", key, replace(i, detail=detail | {key: val})
    i = index[mc.TERMINAL]
    names = rows[i]["checks"]
    for key, val in [("checks", names[::-1]), ("inputs", {"checks": OTHER}), ("partial", True),
                     ("partial", 0), ("failed", [names[0]]), ("unavailable", [names[-1]]),
                     ("jobs", 9), ("grants", ["claim"]), ("budget", {}), ("refusal", "refused")]:
        yield "terminal", key + "-" + type(val).__name__, replace(i, **{key: val})
    yield "terminal", "misplaced", rows[-1:] + rows[:-1]


def trials(inv, logs, receipts, planned, failed_plan):
    """Return the actual details as well as the expected outcome for each case."""
    def review(rows, docs=receipts):
        return mc.reconcile(inv, REV, rows, planned, receipts=docs)

    good = logs[POSITIVE]
    yield "filed", "positive", "PASS", review(good)
    yield "filed", "order", "PASS", review(good[-2::-1] + good[-1:])
    yield "filed", "wrong-tier", "FAIL", mc.reconcile(inv, FAILED, logs[NEGATIVE], failed_plan, receipts=None)
    yield "filed", "partial", "Unavailable", review(logs[PARTIAL])
    yield "filed", "unrecorded", "FAIL", review(logs[STALE])
    yield "filed", "no-filing", "Unavailable", review(good, None)
    for name, received in receipts.items():
        for key, value in [("digest", OTHER), ("current", False), ("accounted", False), ("phase", "M1"),
                           ("profile", "unknown"), ("verdict", "red"), ("revision", FAILED)]:
            yield "filed-" + key, name, "Unavailable", review(good, receipts | {name: received | {key: value}})
    for kind, label, mutant in changes(good):
        yield kind, label, "FAIL" if kind == "failed" else "Unavailable", review(mutant)


def compare(label, expected, result):
    if result["outcome"] != expected:
        return f"{label}: expected {expected}, got {result['outcome']}"
    if expected == "PASS" or label == "wrong-tier":
        sides = {"honest": [95, 95], "planted": [99, 99]}
        failed = 0
        if label == "wrong-tier":
            sides, failed = {"honest": [12, 95], "planted": [7, 99]}, 216
        if (not result["complete"] or result["directions"] != sides or len(result["failed"]) != failed
                or result["checks"] != 42 or result["observed"] != 287 or result["expected"] != 287):
            return f"{label}: inconsistent denominator or count"
    if label == "wrong-tier" and "ci-journeys/J-A-01/known-answer" not in result["failed"]:
        return "lost the wrong-tier failure"
    return None


def run_cases(inv, logs, receipts, planned, failed_plan):
    """Time evaluation, including the mutation, rather than timing the writer."""
    before = time.monotonic()
    for kind, label, expected, result in trials(inv, logs, receipts, planned, failed_plan):
        problem = compare(label, expected, result)
        record = {"expected": expected, "actual": result["outcome"], "first_diff": problem,
                  "case": label, "outcome": "FAIL" if problem else "PASS", "exit_code": int(bool(problem)),
                  "elapsed_ms": round((time.monotonic() - before) * 1000), "directions": result["directions"],
                  "failed_stages": len(result["failed"]), "stages": result["observed"], "complete": result["complete"]}
        yield kind, record
        before = time.monotonic()


def live_draft(binary, inv):
    """Cross the actual draft boundary, including the text operators see."""
    f = er.gather(REV, evidence_rev=FILING, xtask=binary)
    doc, text = er.draft_json(f), er.render(f)
    result = doc["merge"]
    mc.require(result and result["verifier"] == inv.verifier and not compare("positive", "PASS", result),
               "the intact filing lost coverage in the draft")
    mc.require(all(doc["rows"][n]["disposition"] == er.MET for n in (1, 2, 6, 7, 8, 9))
               and doc["gates"]["G-SUB-02"]["disposition"] == er.MET, "missing merge credit")
    mc.require(doc["blockers"] and "99 of 99 planted and 95 of 95 honest" in text, "inconsistent merge summary")
    anchor = result["receipts"]["ci-journeys/J-A-01/real-anchor"]
    code = "FCHEM-DATA-RIGHTS-PURPOSE"
    mc.require(anchor["refusals"] == dict.fromkeys(("identity", "recipe", "latent_budget"), code)
               and code in text and "FCHEM-DUR-SERVICE-LIFE" in text, "lost typed refusal")
    return result


def census():
    """Require every intended challenge even if generation stops early."""
    return dict(filed=6, web=6, terminal=11) | dict.fromkeys(
        ("absent", "duplicate", "revision", "run", "unavailable", "failed"), 287
    ) | dict.fromkeys(("substitute", "package", "test", "arm", "arm_run_output"), 194) | dict.fromkeys(
        ("lane", "owner", "ids", "kind", "invocation", "entry", "primary", "command"), 42
    ) | dict.fromkeys(("wall-missing", "wall-bool", "wall-negative", "wall-over"), 44
    ) | dict(subtotal=84, numeric_type=84) | dict.fromkeys(
        ("profile", "receipt", "path", "reason", "filed-digest", "filed-current", "filed-accounted",
         "filed-phase", "filed-profile", "filed-verdict", "filed-revision"), 4)


def native(args):
    started = time.monotonic()
    binary = args.xtask_bin.resolve(strict=True)
    source = vi.b3_bytes(load(REV, mc.REGISTRY))
    mc.require(vi.b3_bytes(load(FAILED, mc.REGISTRY)) == source, "failing lane used another registry")
    inv = mc.inventory(binary, source, vi, er._strict_json_loads, er._clean_git_env())
    rev = er.revision("HEAD")
    raw = {path: load(FILING, path) for path in (POSITIVE, NEGATIVE, PARTIAL, STALE)}
    logs = {path: read_log(data) for path, data in raw.items()}
    mc.require("T-FACTS" in str(next(r["reasons"] for r in logs[NEGATIVE]
                                    if r["stage"] == "ci-journeys/J-A-01/known-answer")), "lost wrong-tier plant")
    mc.require(logs[PARTIAL][-1]["partial"] and logs[PARTIAL][-1]["outcome"] == "PASS", "lost partial PASS")
    inputs = {name: vi.b3_bytes(data) for name, data in raw.items()}
    inputs.update(registry=source, verifier=inv.verifier, reader=vi.b3_file(Path(mc.__file__)),
                  tests=vi.b3_file(Path(__file__)), draft=vi.b3_file(Path(er.__file__)),
                  journey_reader=vi.b3_file(er.ROOT / "planning/tools/journey_receipt.py"))
    base = dict(ts=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), run="mei71-" + rev[:12],
                bead="BD-075", issue="fc-bd-001-mei71", journey=None, crate="xtask", git_rev=rev,
                candidate=REV, filing=FILING, inputs=inputs, refusal=None, grants=[], colour=None, policy=None,
                budget=dict(wall_s=600, cores=1, rss_mib=2048), skipped=[], command=sys.argv)
    totals = Counter()
    seen = set()
    failures = []
    retained = []
    with args.case_log.open("x", encoding="utf-8") as out:
        for i, (kind, record) in enumerate(run_cases(inv, logs, filings(), schedule(REV), schedule(FAILED))):
            key = (kind, record["case"])
            mc.require(key not in seen, f"duplicate challenge {key}")
            seen.add(key)
            totals[kind] += 1
            if record["first_diff"]:
                failures.append(record["first_diff"])
            event = base | record | {"stage": f"merge-coverage/{kind}/{i}"}
            print(json.dumps(event, sort_keys=True), file=out)
            if kind == "filed":
                retained.append(event)
    mc.require(totals == census(), "missing coverage challenges")
    result = live_draft(binary, inv)
    mc.require(vi.b3_file(binary) == inv.verifier, "verifier changed during review")
    aggregate = base | dict(stage="merge-coverage/all", cases=dict(totals), compared=len(seen),
                            expected=0, actual=len(failures), outcome="FAIL" if failures else "PASS",
                            first_diff=failures[0] if failures else None, exit_code=int(bool(failures)),
                            inputs=inputs | {"cases": vi.b3_file(args.case_log)}, merge=result,
                            elapsed_ms=round((time.monotonic() - started) * 1000))
    with args.summary.open("x", encoding="utf-8") as out:
        for event in [*retained, aggregate]:
            print(json.dumps(event, sort_keys=True), file=out)
    for path in (args.case_log, args.summary):
        subprocess.run([str(binary), "check-log", str(path)], check=True, timeout=120)
        print(path, vi.b3_file(path))
    print(len(seen), "cases, discrepancies", len(failures), failures[:2])
    return int(bool(failures))


class TestMergeCoverage(unittest.TestCase):
    def test_source_schedule(self):
        root = HERE.parents[2]
        planned = mc.schedule(lambda p: tomllib.loads((root / p).read_text()))
        self.assertEqual(set(planned.values()), {("J-A-01", "known-answer"), ("J-A-01", "real-anchor"),
                                                  ("J-B-01", None), ("J-B-02", None)})

    def test_malformed_digest_pairs_never_match(self):
        self.assertTrue(mc.matches_digest(OTHER, OTHER))
        for bad in (None, False, "", "b3:" + "ä" * 64, OTHER.upper(), OTHER[3:], OTHER + "\n"):
            self.assertFalse(mc.matches_digest(bad, bad))
            self.assertFalse(mc.matches_digest(OTHER, bad))

    def test_counts_are_exact_integers(self):
        self.assertTrue(mc.counts_match([1, 1], [1, 1]))
        for value in (None, 1, [1], [1, True], [1.0, 1], [1, 2], [0, 1]):
            self.assertFalse(mc.counts_match(value, [1, 1]))

    def test_bad_inventory_is_rejected_before_observations(self):
        listing = dict(schema="fchem.ci-inventory.v1", registry_b3=OTHER, lane="merge", checks=[])
        for key, value in [("lane", "weekly"), ("schema", "unsupported"), ("registry_b3", "b3:" + "0" * 64)]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                mc.Inventory(listing | {key: value}, OTHER, vi, None)

    def test_wall_time_is_local_and_a_failed_timeout_is_still_a_failure(self):
        row = dict(budget={"wall_s": 1}, elapsed_ms=13000, wall_ms=1000, outcome="PASS")
        self.assertTrue(mc.timed(row))
        self.assertFalse(mc.timed(row | {"wall_ms": 1001}))
        self.assertTrue(mc.timed(row | {"wall_ms": 1001, "outcome": "FAIL"}))
        self.assertFalse(mc.timed(row | {"wall_ms": 3_600_001, "outcome": "FAIL"}))
        self.assertFalse(mc.timed({k: v for k, v in row.items() if k != "wall_ms"}))

    def test_whole_filed_stage_set_and_mutation_coverage(self):
        logs = read_log((HERE.parents[2] / POSITIVE).read_bytes())
        self.assertEqual(len({row["stage"] for row in logs}), 287)
        count = Counter(kind for kind, _, _ in changes(logs))
        self.assertEqual(count, {k: v for k, v in census().items() if not k.startswith("filed")})

    def test_each_filed_run_requires_every_line_in_order(self):
        paths = sorted((HERE.parents[2] / "ledger/journeys").glob(f"*/*.{REV[:12]}.jsonl"))
        self.assertEqual(len(paths), 4)
        seen = 0
        for path in paths:
            data = path.with_suffix(".json").read_bytes()
            address, body, rows = vi.b3_bytes(data), json.loads(data), read_log(path.read_bytes())
            er.check_log_bindings(body, rows, address)
            seen += len(rows)
            for i in range(len(rows)):
                with self.subTest(path=path.name, index=i):
                    for bad in (rows[:i] + rows[i + 1:], rows[:i + 1] + rows[i:]):
                        with self.assertRaises(ValueError):
                            er.check_log_bindings(body, bad, address)
                    if i:
                        bad = rows.copy()
                        bad[i - 1], bad[i] = bad[i], bad[i - 1]
                        with self.assertRaises(ValueError):
                            er.check_log_bindings(body, bad, address)
        self.assertEqual(seen, 101)

    def test_both_profiles_require_their_own_spec_event(self):
        folder = HERE.parents[2] / "ledger/journeys/J-A-01"
        left, right = sorted(folder.glob(f"*.{REV[:12]}.jsonl"))
        for stream, other in ((left, right), (right, left)):
            raw = stream.with_suffix(".json").read_bytes()
            receipt, rows = json.loads(raw), read_log(stream.read_bytes())
            address = vi.b3_bytes(raw)
            er.check_log_bindings(receipt, rows, address)
            mixed = read_log(other.read_bytes())
            for i in (0, 1, 2, 3, -1):
                bad = rows.copy()
                bad[i] = mixed[i]
                with self.subTest(profile=receipt["profile"], index=i), self.assertRaises(ValueError):
                    er.check_log_bindings(receipt, bad, address)


if __name__ == "__main__":
    if "--xtask-bin" in sys.argv or "--help" in sys.argv:
        parser = argparse.ArgumentParser(description=__doc__)
        for flag in ("xtask-bin", "case-log", "summary"):
            parser.add_argument("--" + flag, type=Path, required=True)
        raise SystemExit(native(parser.parse_args()))
    unittest.main()
