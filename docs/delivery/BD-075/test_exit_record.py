#!/usr/bin/env python3
"""FW-75.09. Pure integrity checks on the boundary between the Rust report and BD-075."""
from __future__ import annotations

import copy
import itertools
import json
from pathlib import Path
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exit_record as er
import gate_report as gr


KEYS = {"G-VV-" + c for c in er.CG}
SIX = (*er.G_RUNG_01_COMPONENTS, gr.TRIP)
REV = "c" * 40
OLD = "a" * 40
DIGEST = "b3:" + "f" * 64
LEAF = "G-VV-CG0-04"


def facts():
    f = er.honest()
    f["evidence_rev"] = OLD
    f["verification"] = {
        "verifier": DIGEST, "index": None, "base": DIGEST, "branch": "single-isa", "exact": False,
        "inputs": {key: DIGEST for key in gr.INPUTS},
        "leaves": {key: {"disposition": er.MET, "receipt": "exact", "reason": ""} for key in KEYS | {gr.TRIP}},
        "rung": er.MET, "problems": [], "findings": [], "batteries": {"ok": True, "rows": 2, "green": ["one"]},
    }
    return f


def verdict(f, *, rc=0):
    check = f["verification"]
    states = [check["leaves"][key]["disposition"] for key in KEYS]
    return dict(check, bead="BD-063", target_rev=REV, strict_m0=True, require_exact_commit=check["exact"],
                receipt_store=None, input_digests=check["inputs"], verdict="FAIL" if rc else "PASS",
                m0_met=states.count(er.MET), m0_pending=states.count(er.PENDING), m0_not_met=states.count(er.MISS),
                g_rung_01=check["rung"], findings=[{"area": "bundle"}] if rc else [])


def validate(doc, rc=0, exact=False):
    gr._check_report(doc, rc, {key: DIGEST for key in gr.INPUTS}, REV, "single-isa",
                     exact, None, KEYS, er.G_RUNG_01_COMPONENTS)


def change(f, name, state, receipt, reason):
    f["verification"]["leaves"][name].update(disposition=state, receipt=receipt, reason=reason)
    f["verification"]["rung"] = state


class ExitVerification(unittest.TestCase):
    def test_polymetrix_full_runs_and_the_candidate_pin(self):
        pin_bytes = (er.ROOT / er.PARSE_PIN).read_bytes()
        pin = er.tomllib.loads(pin_bytes.decode())
        digest = er.index().b3_bytes(pin_bytes)
        record = er.tomllib.loads((HERE.parent / "G-WEDGE-00-row4.parse.toml").read_text(encoding="utf8"))

        def outcome(doc):
            f = er.honest()
            f["parse"].update(er._parse_evidence(doc, pin, digest))
            return er.row4(f)

        line = outcome(record)
        self.assertFalse(line.blocks, line.why)
        self.assertEqual(bool(line.fallback), bool(record["value"]["refused"]))
        for section, key, value in (
            ("input", "pin_record_blake3", "0"*64), ("input", "pin_verdict", "Unavailable"),
            ("input", "doi", "different"), ("input", "blake3", "1"*64),
            ("value", "parsed", True), ("value", "untyped", False), ("value", "shortfall", -1),
            ("determinism", "first_differing_index", 0),
        ):
            with self.subTest(field=key):
                altered = copy.deepcopy(record)
                altered[section][key] = value
                self.assertTrue(outcome(altered).blocks)
        for i in (0, 1):
            altered = copy.deepcopy(record)
            altered["artefact"][i]["lines"] -= 1
            self.assertTrue(outcome(altered).blocks)

    def test_exact_control_and_full_green_list(self):
        f = facts()
        validate(verdict(f))
        self.assertFalse(er.reasons(f))
        self.assertEqual([line.disposition for line in er.rows(f)], [er.MET] * 9)
        text = er.render(f)
        self.assertEqual(er.verdict(f, text), 0)
        self.assertIn("29 of 29", text)
        self.assertIn("green batteries for 1 of 2 claim rows", text)
        report = er.draft_json(f)
        self.assertEqual(len(report["rows"]), 9)
        self.assertIn(LEAF, report["green"])
        self.assertIn("G-RUNG-01", report["green"])
        self.assertEqual(report["blockers"], [])
        self.assertEqual(report["gates"]["G-RUNG-01"]["b3"], f["gates"]["G-RUNG-01"]["digest"])
        self.assertIn("G-RUNG-01", next(line for line in text.splitlines() if line.startswith("- **Gates.**")).split("Red")[0])

    def test_no_ambient_pass(self):
        f = facts()
        f["verification"] = {"error": "verifier not found", "rung": er.PENDING, "problems": ["verifier not found"]}
        self.assertEqual(er.render(f).count("verifier not found"), 1)
        self.assertTrue(er.reasons(f))
        for name in [*KEYS, "G-RUNG-01"]:
            self.assertEqual(er.gate_line(f, name).disposition, er.PENDING)
        for name in er.WEEK1:
            self.assertEqual(er.gate_line(f, name).disposition, er.MET)

    def test_bound_report_and_aggregate_tampering(self):
        for key, value in [
            ("target_rev", OLD), ("receipt_store", "unbound"), ("branch", "dual-isa"), ("strict_m0", False),
            ("require_exact_commit", True), ("verdict", "FAIL"), ("m0_met", 28), ("m0_pending", 1),
            ("m0_not_met", 1), ("g_rung_01", er.PENDING), ("input_digests", {}), ("leaves", {}),
        ]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate(verdict(facts()) | {key: value})
        for key in ["gate_inputs", "cargo_lock", "fchem_claims"]:
            doc = verdict(facts())
            doc["input_digests"][key] = "b3:" + "b" * 64
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate(doc)

    def test_stale_component_holds_back_green_summary_with_fresh_round_trip(self):
        f = facts()
        change(f, LEAF, er.PENDING, "stale", "mismatched dependency digest")
        validate(verdict(f, rc=1), 1)
        self.assertEqual(er._receipt_gate_line(f, "G-RUNG-01").disposition, er.MET)
        self.assertIn(LEAF, er.gate_line(f, "G-RUNG-01").why)
        self.assertTrue(any(LEAF in s and "dependency" in s for s in er.reasons(f)))
        text = er.render(f)
        self.assertIn("28 of 29", text)
        green = next(line for line in text.splitlines() if line.startswith("- **Gates.**")).split("Red")[0]
        self.assertNotIn(LEAF, green)
        self.assertNotIn("G-RUNG-01", green)
        report = er.draft_json(f)
        self.assertNotIn("G-RUNG-01", report["green"])
        self.assertNotIn(LEAF, report["green"])
        self.assertTrue(any(LEAF in reason for reason in report["blockers"]))
        self.assertEqual(er.verdict(f, text), 3)

    def test_each_pending_leaf_and_dominant_miss_in_every_position(self):
        for a, b in itertools.permutations(SIX, 2):
            with self.subTest(pending=a, failure=b):
                f = facts()
                change(f, a, er.PENDING, "missing", "no matching record")
                validate(verdict(f, rc=1), 1)
                self.assertEqual(er.gate_line(f, "G-RUNG-01").disposition, er.PENDING)
                change(f, b, er.MISS, "exact", "explicit FAIL")
                validate(verdict(f, rc=1), 1)
                self.assertEqual(er.gate_line(f, "G-RUNG-01").disposition, er.MISS)
                with self.assertRaises(ValueError):
                    validate(verdict(f, rc=1) | {"g_rung_01": er.MET}, 1)

    def test_matching_body_cannot_override_outer_failure(self):
        f = facts()
        f["verification"]["rung"] = er.MISS
        validate(verdict(f, rc=1), 1)
        self.assertEqual(er.gate_line(f, "G-RUNG-01").disposition, er.MISS)
        self.assertIn("explicit bundle failure", er.gate_line(f, "G-RUNG-01").why)

    def test_carry_is_not_exact(self):
        f = facts()
        f["gates"][LEAF]["commit"] = OLD
        f["verification"]["leaves"][LEAF]["receipt"] = "carried"
        validate(verdict(f))
        self.assertIn("reusable digest", er.gate_line(f, "G-RUNG-01").value)
        f["verification"]["exact"] = True
        with self.assertRaisesRegex(ValueError, "exact mode"):
            validate(verdict(f), exact=True)

    def test_never_substitute_outer_record_for_nested_proof(self):
        f = facts()
        leaves = {gr.TRIP: f["verification"]["leaves"][gr.TRIP]}
        entry = dict(last_run="receipt:outer", commit=REV, artefact_digest=DIGEST)
        evidence = {"gate_evidence": {"G-RUNG-01": entry}}
        with self.assertRaisesRegex(ValueError, "revision"):
            gr._records(evidence, leaves, REV, {})
        entry["round_trip"] = dict(entry, last_run="receipt:nested")
        record = gr._records(evidence, leaves, REV, {})
        self.assertEqual(record["G-RUNG-01"]["path"], "nested")
        binding = {"bindings": {"gates": {"G-RUNG-01": {"ref": "receipt:outer", "b3": DIGEST}}}}
        with self.assertRaisesRegex(ValueError, "indexed"):
            gr._records(evidence, leaves, REV, binding)

    def test_no_claim_is_inferred_from_a_matching_gate(self):
        row = dict(subject_family="s", numerical_image="n", qoi="q", gate="green")
        doc = dict(registry=DIGEST, base_checked=True, ok=False, findings=[{"row": "s/n/q", "rule": "rule-7"}],
                   tallies=[dict(key="s/n/q", stored="green", derived="green")])
        self.assertEqual(gr._claim_counts(doc, 1, DIGEST, {"rows": [row]})["green"], [])
        for bad in [[], [row, copy.copy(row)]]:
            with self.assertRaisesRegex(ValueError, "full registry"):
                gr._claim_counts(doc, 1, DIGEST, {"rows": bad})

    def test_commit_inputs_are_bound_to_a_resolved_candidate_and_reader(self):
        vi = er.index()
        for alias in ("HEAD", REV[:12], REV + "^", ""):
            with self.subTest(rev=alias), self.assertRaisesRegex(ValueError, "resolve the commit"):
                gr.CommitInputs(vi, er.git, alias)
        source = gr.CommitInputs(vi, er.git, REV)
        for index, git, rev in ((vi, er.git, OLD), (er.index(), er.git, REV), (vi, None, REV)):
            with self.assertRaisesRegex(ValueError, "wrong commit input snapshot"):
                source.view(None, index, git, rev)

    def test_batched_records_keep_exact_bytes_and_reject_truncation(self):
        names = [REV + ":one", OLD + ":two"]
        raw = b"line\nsecond line\x00\n"
        first = b"0"*40 + b" blob %d\n" % len(raw) + raw + b"\n"
        second = b"1"*40 + b" blob 0\n\n"
        self.assertEqual(er._split_blobs(names, first + second), dict(zip(names, [raw, b""], strict=True)))
        for malformed in (first[:-1], first + second[:-1], first + second + second,
                          first + b"unknown missing\n", first.replace(b"blob", b"tree") + second):
            with self.assertRaises(ValueError):
                er._split_blobs(names, malformed)

    def test_no_ambiguous_or_nonfinite_measurement(self):
        with self.assertRaisesRegex(ValueError, "duplicate JSON key"):
            er.cargo_outcomes('{"stage":"g-wedge-00-row4-compare","outcome":"FAIL","outcome":"PASS"}')
        for token in ("NaN", "Infinity", "-Infinity"):
            with self.subTest(token=token), self.assertRaisesRegex(ValueError, "invalid JSON number"):
                er._strict_json_loads('{"value":' + token + '}')

    def test_merge_proof_must_be_bound_complete_and_filed(self):
        for mutation in [dict(candidate=OLD), dict(log_b3=DIGEST), dict(outcome="Unavailable"),
                         dict(complete=False), dict(filed=False), dict(missing=["ci/control"]),
                         dict(unexpected=["ci/surprise"]), dict(differences=["ci/lane/merge: partial"])]:
            with self.subTest(mutation=mutation):
                f = facts()
                f["merge"]["coverage"].update(mutation)
                draft = er.draft_json(f)
                self.assertEqual(draft["merge"], f["merge"]["coverage"])
                self.assertEqual(draft["rows"][1]["disposition"], er.PENDING)
                self.assertEqual(draft["gates"]["G-SUB-02"]["disposition"], er.PENDING)
                self.assertEqual(draft["gates"]["G-RUNG-01"]["disposition"], er.MET)
                self.assertIn(er.merge_problem(f), er.render(f))
        f = facts()
        f["merge"].pop("coverage")
        self.assertEqual(er.row1(f).disposition, er.PENDING)
        self.assertIn("no merge inventory", er.merge_problem(f))

    def test_missing_runner_is_not_a_measured_kill(self):
        for outcome, expected in [("Unavailable", er.PENDING), ("FAIL", er.MISS)]:
            f = facts()
            stage = "ci/check-corpus-licenses"
            f["merge"]["stages"][stage] = outcome
            f["merge"]["coverage"].update(outcome=outcome)
            self.assertEqual(er.row2(f).disposition, expected)
            self.assertEqual(er.kill_line(f, "KILL-WEDGE-04").disposition, expected)
            self.assertEqual(er.row1(f).disposition, er.PENDING)
            self.assertEqual(er.gate_line(f, "G-RUNG-01").disposition, er.MET)

    def test_duplicates_or_mixed_logs_cannot_supply_a_pass(self):
        line = {"stage": "lane", "git_rev": REV, "outcome": "PASS"}
        for bad in [[], [line, line], [line, line | {"stage": "control", "git_rev": OLD}]]:
            with self.assertRaises(ValueError):
                er._merge_stages("merge.jsonl", bad)

    def test_journey_pair_requires_the_actual_receipt_and_scheduled_stages(self):
        stream, = (er.ROOT / "ledger/journeys/J-B-01").glob("*.30adb7000d44.jsonl")
        name = stream.with_suffix(".json").relative_to(er.ROOT).as_posix()
        raw, log = stream.with_suffix(".json").read_bytes(), stream.read_bytes()
        body = json.loads(raw)
        rev = body["git_rev"]
        spec = tomllib.loads((er.ROOT / "data/journeys/j-b-01-network/journey.toml").read_text())
        b3 = er.index().b3_bytes
        address = b3(raw)

        def read(events, *, blob=raw, digest=address, path=name, candidate=spec):
            return er._read_journey(rev, path, blob, events, digest, candidate)

        self.assertEqual(read(log), body)
        lines = log.splitlines(keepends=True)
        for bad in (b"", lines[0], b"\n" + log, log + b"\n", b"null\n" + b"".join(lines[1:]),
                    log + b"\xff", b'{"stage":"foo","stage":"bar"}\n' + b"".join(lines[1:])):
            with self.assertRaisesRegex(ValueError, "invalid journey filing"):
                read(bad)
        with self.assertRaisesRegex(ValueError, "receipt differs at inputs"):
            read(log, blob=raw + b"\n", digest=b3(raw + b"\n"))
        with self.assertRaisesRegex(ValueError, "wrong journey"):
            read(log, path=name.replace("J-B-01", "J-B-02"))
        with self.assertRaisesRegex(ValueError, "path disagrees"):
            read(log, path=name.replace(".json", ".wrong.json"))
        with self.assertRaisesRegex(ValueError, "stages or owners"):
            read(log, candidate=spec | {"stages": spec["stages"][::-1]})
        # Even a newly hashed pair with exactly matching rows cannot drop a scheduled stage.
        short = json.dumps(body | {"stages": body["stages"][1:]}).encode()
        replacement = b3(short)
        paired = (lines[0] + b"".join(lines[4:])).replace(address.encode(), replacement.encode())
        with self.assertRaisesRegex(ValueError, "stages or owners"):
            read(paired, blob=short, digest=replacement)

    def test_log_outcomes_keep_absent_distinct_from_failed_checks(self):
        stream, = (er.ROOT / "ledger/journeys/J-A-01").glob("*.real-anchor.30adb7000d44.jsonl")
        raw = stream.with_suffix(".json").read_bytes()
        body, rows = json.loads(raw), [json.loads(line) for line in stream.read_bytes().splitlines()]
        b3 = er.index().b3_bytes
        digest = b3(raw)
        er.check_log_bindings(body, rows, digest)
        self.assertEqual(rows[1]["refusal"], "FCHEM-DATA-RIGHTS-PURPOSE")
        self.assertEqual((rows[10]["outcome"], rows[12]["outcome"]), ("Absent", "Unavailable"))
        for i, key, value in (
                (0, "profile", "known-answer"), (0, "journey", None), (0, "grants", ["invented"]),
                (1, "refusal", None), (1, "refusal", "FCHEM-DUR-SERVICE-LIFE"), (1, "outcome", "Evaluated"),
                (1, "attempts", True), (1, "verdict", "red"), (1, "colour", "Estimated"),
                (1, "policy", DIGEST), (1, "crate", "fchem-vv"), (1, "elapsed_ms", -1), (1, "run", "r2"),
                (2, "counted", 0.0), (2, "consumed", 999), (2, "outcome", "FAIL"), (2, "journey", "J-A-01"),
                (2, "journey_id", "J-B-02"), (2, "inputs", {"stage_record": DIGEST}),
                (3, "outcome", "FAIL"), (3, "outcome", "Unavailable"), (3, "profile", "real-anchor"),
                (3, "bead", "bad"), (3, "ts", "yesterday"), (3, "budget", dict(wall_s=1, rss_mib=8, cores=9)),
                (12, "outcome", "PASS"), (-1, "git_rev", OLD), (-1, "profile", None),
                (-1, "verdict", "neither"), (-1, "outcome", "Failed")):
            broken = rows.copy()
            broken[i] = rows[i] | {key: value}
            with self.subTest(row=i, field=key, value=value), self.assertRaisesRegex(ValueError, "journey log"):
                er.check_log_bindings(body, broken, digest)


if __name__ == "__main__":
    unittest.main(verbosity=2)
