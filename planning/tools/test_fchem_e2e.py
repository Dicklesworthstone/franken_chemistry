"""Tests for the FW-76.07 driver. None of these records qualifies a build of fchem."""
from collections import Counter
from contextlib import redirect_stderr
from copy import deepcopy
from hashlib import sha256
from importlib.util import find_spec
import io
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import time
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fchem_e2e as e2e
from fchem_e2e_cases import Case, SERVICE, decision, documented, root_commands


class Driver(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = e2e.VERBS.read_text(encoding="utf-8")
        cls.verbs, cls.later = e2e.verb_table(cls.source)
        cls.docs = e2e.guides()
        cls.cases = e2e.questions(cls.verbs, cls.later, cls.docs)

    def test_arguments_and_output_are_unambiguous(self):
        parser = e2e.parser()
        args = parser.parse_args(["--bin", "some dir/fchem", "--out", "new dir"])
        self.assertEqual((args.bin, args.out), (Path("some dir/fchem"), Path("new dir")))
        for bad in (["--out"], ["--bin"], ["--check", "--self-test"], ["--bin-x", "other"], ["--allow"]):
            with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                parser.parse_args(bad)
            self.assertNotEqual(error.exception.code, 0)
        with self.assertRaises(FileExistsError):
            e2e.output_directory(e2e.ROOT)
        with self.assertRaises(ValueError):
            e2e.executable(e2e.ROOT, deadline=time.monotonic() + 30)

    def test_cli_entry_point_lists_all_commands_outside_the_repository(self):
        script = e2e.ROOT / "annex/fchem-cli/scripts/e2e.sh"
        check = subprocess.run([str(script), "--check"], cwd=e2e.ROOT.parent, capture_output=True,
                               text=True, timeout=60)
        self.assertEqual(check.returncode, 0, check.stderr)
        self.assertEqual(check.stdout.splitlines()[0], "Coverage " + str(e2e.coverage(self.cases, self.verbs, self.docs)))
        for group in ("verb", "root", "annex", "transcript", *e2e.DECISIONS):
            examples = [line for line in check.stdout.splitlines() if line.startswith(group + " fchem ")]
            self.assertEqual(len(examples), sum(c.group == group for c in self.cases), group)
        self.assertTrue(check.stdout.endswith("No build or execution.\n"))

    def test_an_expired_session_never_starts_another_command(self):
        expired = time.monotonic() - 1
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            e2e.executable(e2e.ROOT, deadline=expired)
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            e2e.run(e2e.ROOT, Path(__file__), None, [], self.verbs, self.later, self.docs, expired)

    def test_a_git_free_worker_cannot_issue_a_log_without_a_revision(self):
        # Use a child process so this test also runs under a parent's pinned revision.
        program = """
import sys
sys.path.insert(0, sys.argv[1])
import fchem_e2e as runner
root = runner.ROOT / "data"
rev = runner.revision(sys.argv[2] == "allow", root)
print(rev, runner.log_path(root, rev).name)
"""
        def run(name, mode):
            env = dict(os.environ, FCHEM_GIT_REV=name)
            return subprocess.run([sys.executable, "-IB", "-c", program, str(e2e.HERE), mode], env=env,
                                  capture_output=True, text=True, timeout=20)

        missing = run("", "strict")
        self.assertNotEqual(missing.returncode, 0)
        self.assertIn("no source revision", missing.stderr)
        for name in ("bad", "a" * 40 + "-dirty-dirty", "A" * 40):
            self.assertNotEqual(run(name, "allow").returncode, 0)
        unpinned = run("", "allow")
        self.assertEqual(unpinned.returncode, 0, unpinned.stderr)
        self.assertEqual(unpinned.stdout.strip(), "None observations.jsonl")
        for mode in ("strict", "allow"):
            pinned = run("a" * 40 + "-dirty", mode)
            self.assertEqual(pinned.returncode, 0, pinned.stderr)
            self.assertEqual(pinned.stdout.strip(), "a" * 40 + " timing.jsonl")

    def test_each_omitted_or_reordered_command_is_caught(self):
        counts = e2e.coverage(self.cases, self.verbs, self.docs)
        self.assertEqual((counts["root"], counts["annex"], counts["transcript"]), (4, 24, 6))
        self.assertGreaterEqual(counts["verb"], 28)
        for group, size in counts.items():
            locs = [i for i, c in enumerate(self.cases) if c.group == group]
            self.assertEqual(len(locs), size)
            for i in locs:
                with self.subTest(group=group, i=i), self.assertRaisesRegex(ValueError, group):
                    e2e.coverage(self.cases[:i] + self.cases[i + 1:], self.verbs, self.docs)
            swapped = self.cases.copy()
            a, b = locs[:2]
            swapped[a], swapped[b] = swapped[b], swapped[a]
            with self.assertRaisesRegex(ValueError, group):
                e2e.coverage(swapped, self.verbs, self.docs)

    @staticmethod
    def answer(values):
        """An envelope with exactly these values."""
        envelope = {}
        for name, value in values.items():
            *parts, key = name.split(".")
            parent = envelope
            for part in parts:
                parent = parent.setdefault(part, {})
            parent[key] = value
        return envelope

    def test_a_recorded_decision_notices_every_change(self):
        for group, (path, codes) in e2e.DECISIONS.items():
            steps = self.docs[group]
            for i in range(len(steps)):
                left = "\n".join(json.dumps(step) for step in steps[:i] + steps[i + 1:])
                with self.subTest(group=group, left_out=i), self.assertRaisesRegex(ValueError, "the refusals must be"):
                    decision(group, left)
            for word, change in (
                ("an input file changed", lambda step: step["files"].update({next(iter(step["files"])): "0" * 64})),
                ("an input file changed", lambda step: step["files"].popitem()), ("incomplete", lambda step: step.update(expect={})),
                ("incomplete", lambda step: step.update(exit=1)), ("incomplete", lambda step: step.pop("prints")),
            ):
                changed = deepcopy(steps)
                change(changed[2])
                with self.subTest(group=group, word=word), self.assertRaisesRegex(ValueError, f"step 3: {word}"):
                    decision(group, "\n".join(map(json.dumps, changed)))
            # Each stated value is compared: an answer that has exactly these values passes, and one with another value does not.
            for step in steps:
                envelope = self.answer(step["expect"])
                shown = " ".join(step["prints"])
                e2e.session.verify_step(step, shown, envelope)
                for name in step["expect"]:
                    other = self.answer({**step["expect"], name: "another"})
                    with self.subTest(args=step["args"], name=name), self.assertRaisesRegex(ValueError, name):
                        e2e.session.verify_step(step, shown, other)
                for i in range(len(step["prints"])):
                    with self.assertRaisesRegex(ValueError, "missing output"):
                        e2e.session.verify_step(step, " ".join(step["prints"][:i]), envelope)

    def test_seeded_formula_refusals_match_the_reviewed_bridge(self):
        # All 1,000 draws checked with the raw fc_formula export of the
        # reviewed 08408c2e module. Preserve repeats and both Nh controls.
        cases = [case for case in self.cases if case.group == "formula-parity"]
        text = "".join(f"{case.args[-1]}\t{case.exits[0]}\t{case.code or 'ok'}\n" for case in cases)
        self.assertEqual(sha256(text.encode()).hexdigest(),
                         "82e7bbd1d5d669c9832556b96e753b6c11e21c8130125507dcd2638566aebe34")
        self.assertEqual(Counter(case.code for case in cases),
                         {"FCHEM-ID-UNKNOWN-ELEMENT": 124, "FCHEM-ID-FORMULA-SYNTAX": 76, "": 2})
        self.assertEqual(len({c.args for c in cases if c.code}), 189)
        self.assertEqual([c.args[-1] for c in cases if not c.code], ["SiNh4", "(Nh4)2"])

    def test_parity_controls_dont_pass_the_target_as_its_own_reference(self):
        for case in self.cases:
            if case.group not in ("touch-parity", "melting-parity"):
                continue
            self.assertEqual((case.exits, case.code), ((2,), "FCHEM-RUNG-OUT-OF-DOMAIN"))
            if case.group == "melting-parity":
                self.assertEqual(case.args[3], "--exploratory")
                self.assertEqual(len(case.args) % 2, 0)
                for flag, ref in zip(case.args[4::2], case.args[5::2]):
                    self.assertEqual(flag, "--reference")
                    self.assertNotEqual(case.args[2], ref.rsplit("=", 1)[0])
        own = [c for c in self.cases if c.group == "melting" and "its own reference" in c.prints]
        self.assertEqual(len(own), 1)
        self.assertEqual(own[0].args[-1], "C" * 14 + "(=O)O=327")

    def test_guide_and_input_locations(self):
        build, _ = e2e.session.commands((e2e.ROOT / e2e.session.GUIDE).read_text(encoding="utf-8"))
        readme = (e2e.ROOT / "README.md").read_text(encoding="utf-8")
        for bad in (readme.replace("--locked", "--offline"), readme.replace("$fchem_bin", "$other"),
                    readme.replace("## Try it", "## Try it twice")):
            with self.assertRaises(ValueError):
                root_commands(bad, build)
        for args in (("made-up",), ("formula", "balance", "--out-receipt=x"),
                     ("formula", "parse", "--schema")):
            with self.assertRaises(ValueError):
                documented("root", args, self.verbs)
        for rel in ("data/../../", "crates/missing-example"):
            with self.assertRaises(ValueError):
                e2e.command(Case("root", ("formulate", "recipe", rel)))
        for case in self.cases:
            argv = e2e.command(case)
            if case.group == "verb" and case.args[:2] in e2e.ROOTED:
                self.assertEqual(argv[-2:], ["--root", str(e2e.ROOT)])
            if case.group == "verb-help":
                self.assertEqual(argv, list(case.args))
        self.assertEqual(e2e.command(Case("journey", ("journey", "run", "--root", "here"))).count("--root"), 1)

    def test_every_command_that_reads_the_repository_is_told_where_it_is(self):
        sources = "".join(path.read_text(encoding="utf-8") for path in e2e.VERBS.parent.glob("*.rs"))
        usages = re.findall(r'"fchem ([a-z-]+) ([a-z-]+)[^"\n]*\[--root DIR\]', sources)
        self.assertEqual(set(usages), e2e.ROOTED)

    def test_registry_must_match_the_binary(self):
        info = dict(schema="fchem.cli-help.v1", provenance="annex:fchem",
                    verbs=[dict(command=list(path), example=["fchem", *args], claim_class=claim,
                                usage="[--root DIR]" if path in e2e.ROOTED else "")
                           for path, (args, claim) in self.verbs.items()],
                    not_yet=[dict(command=[name], work_item=work) for name, work in self.later.items()])
        if "verb_schemas" in e2e.CONTRACT:
            for entry in info["verbs"]:
                fragment = e2e.CONTRACT["verb_schemas"]()[tuple(entry["command"])]
                codes = fragment["then"]["properties"]["refusal"]["properties"]["code"]["enum"]
                entry["refusal_codes"] = list(codes)
            bad = deepcopy(info)
            bad["verbs"][-1]["refusal_codes"].remove(e2e.USAGE)
            with self.assertRaisesRegex(ValueError, "refusal codes"):
                e2e.check_inventory(bad, self.verbs, self.later)
        e2e.check_inventory(info, self.verbs, self.later)
        for key in ("command", "example", "claim_class"):
            bad = deepcopy(info)
            bad["verbs"][0][key] = []
            with self.assertRaises(ValueError):
                e2e.check_inventory(bad, self.verbs, self.later)
        rooted = next(v for v in info["verbs"] if v["usage"])
        rooted["usage"] = ""
        with self.assertRaisesRegex(ValueError, "--root"):
            e2e.check_inventory(info, self.verbs, self.later)
        rooted["usage"] = "[--root DIR]"
        info["not_yet"].pop()
        with self.assertRaises(ValueError):
            e2e.check_inventory(info, self.verbs, self.later)
        for bad in ("", self.source.replace("path: &[", "path: opaque(", 1),
                    self.source.replace("class: ClaimClass::", "class: ClaimClass::Validated", 1)):
            with self.assertRaises(ValueError):
                e2e.verb_table(bad)

    def test_robot_sections_include_exactly_one_command(self):
        first = "## `fchem network`\n\nA.\n"
        second = "## `fchem network cure-tg`\n\nB.\n"
        page = "# Commands\n\n" + first + "\n" + second + "\n## Refusal codes\n"
        self.assertEqual(e2e.robot_section(page, ["network"]), first)
        self.assertEqual(e2e.robot_section(page, ["network", "cure-tg"]), second)
        for bad in ("", page.replace(first, ""), page.replace("A.", ""), page + "\n" + first):
            with self.assertRaisesRegex(ValueError, "populated section"):
                e2e.robot_section(bad, ["network"])

    def test_synthetic_scoring_weights_groups_and_keeps_the_two_rules_distinct(self):
        template = [
            dict(arm="NULL-0", rule="WeightedIntervalScore", mean=289/30, interval_90=dict(mean=60, inside=4)),
            dict(arm="NULL-1", rule="IntervalWinklerScore", mean=560/3, interval_90=dict(mean=560/3, inside=2)),
            dict(arm="model", rule="IntervalWinklerScore", mean=340/3, interval_90=dict(mean=340/3, inside=1)),
        ]
        e2e.scoring.check_means(template)
        # Counting the two readings from foam-1 as independent groups gives different means for all three arms.
        for i, wrong in enumerate((351/40, 315/2, 205/2)):
            altered = deepcopy(template)
            altered[i]["mean"] = wrong
            with self.subTest(row=i), self.assertRaisesRegex(ValueError, "group-weighted"):
                e2e.scoring.check_means(altered)
        for path, value in (("0.interval_90.mean", 289/30), ("0.rule", "CRPS"), ("1.arm", "model"),
                            ("2.interval_90.inside", True), ("1.interval_90.inside", 3)):
            altered = deepcopy(template)
            self.replace_field(altered, path, value)
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "group-weighted"):
                e2e.scoring.check_means(altered)
        with self.assertRaisesRegex(ValueError, "three synthetic"):
            e2e.scoring.check_means(template[1:])
        if ("score",) in self.verbs:
            source = e2e.scoring.SOURCE.read_text(encoding="utf-8")
            rows = e2e.scoring.defects(source)
            self.assertEqual(len(rows), 26)
            with self.assertRaises(ValueError):
                e2e.scoring.defects(source.replace("const DEFECTS:", "const RENAMED:"))
            example = e2e.scoring.CLI / "tests/golden/score.example.json"
            request, response = map(json.loads, example.read_text(encoding="utf-8").splitlines())
            e2e.scoring.check_score(request["args"], response["payload"])
            for path, wrong in (("exposure.class", "blind"), ("seal.witness_status", "witnessed"),
                                ("seal.root_blake3", "b3:" + "a"*64), ("observations.groups", 4),
                                ("scores.1.forecast_blake3", response["payload"]["scores"][0]["forecast_blake3"]),
                                ("lowest_interval_90", ["model"]), ("asked_arm", "NULL-0")):
                bad = deepcopy(response["payload"])
                self.replace_field(bad, path, wrong)
                with self.subTest(path=path), self.assertRaises(ValueError):
                    e2e.scoring.check_score(request["args"], bad)

    def test_schema_coverage_matches_the_published_contract(self):
        common = e2e.CONTRACT["SCHEMA"]
        digests = e2e.source_digests({"shared": e2e.SCHEMA}, self.verbs)
        schemas = {}
        for path in self.verbs:
            case = Case("verb-schema", ("--schema", *path))
            result = subprocess.CompletedProcess(case.args, 0, e2e.SCHEMA.read_bytes(), b"")

            def assess():
                e2e.assess(case, result, case.args, self.verbs, self.later, schemas)

            if "verb_schemas" not in e2e.CONTRACT:
                assess()
                self.assertFalse(schemas)
                self.assertNotIn("verb_schemas", digests)
                continue
            self.assertIn("verb_schemas", digests)
            with self.assertRaisesRegex(ValueError, "missing per-verb"):
                assess()
            fragment = e2e.CONTRACT["verb_schemas"]()[path]
            paper = {"$schema": common["$schema"], "title": "fchem " + " ".join(path), "allOf": [common, fragment]}
            for changed in (dict(paper, allOf=[common]), dict(paper, title="fchem another")):
                result.stdout = e2e.encoded(changed) + b"\n"
                with self.assertRaisesRegex(ValueError, "published contract"):
                    assess()
            result.stdout = e2e.encoded(paper) + b"\n"
            assess()
            self.assertIn(path, schemas)

    def test_exits_and_refusal_codes_are_both_binding(self):
        ok = Case("verb", ("formula", "parse", "H2O"), claim="NoClaim")
        refusal = Case("verb", ("durability", "screen"), (2,), SERVICE)
        e2e.expect_result(ok, 0, None)
        e2e.expect_result(refusal, 2, SERVICE)
        for case, status, code in (
            (ok, 1, None), (ok, 0, SERVICE), (ok, False, None), (refusal, 0, None),
            (refusal, 0, SERVICE), (refusal, 1, SERVICE), (refusal, 2, None),
            (refusal, 2, "FCHEM-ID-MISSING-AXIS"), (refusal, 2, "FCHEM-SUB-INTERNAL"),
        ):
            with self.subTest(case=case, exit=status, code=code), self.assertRaises(ValueError):
                e2e.expect_result(case, status, code)

    def test_unknown_flags_stray_words_and_wrong_ledger_each_have_one_expected_refusal(self):
        refusals = [case for case in self.cases if case.group in ("bad-flag", "stray", "ledger")]
        self.assertEqual(len(refusals), 2 * len(self.verbs) + 1)
        for case in refusals:
            with self.subTest(args=case.args):
                status, = case.exits
                self.assertIn(status, (1, 2))
                if status == 1:
                    self.assertEqual(case.code, e2e.USAGE)
                else:
                    self.assertIn(case.code, e2e.PRIMARY_CODES)
                if "verb_schemas" in e2e.CONTRACT:
                    path = e2e.match(case.args, self.verbs)
                    fragment = e2e.CONTRACT["verb_schemas"]()[path]
                    self.assertIn(case.code, fragment["then"]["properties"]["refusal"]["properties"]["code"]["enum"])
                e2e.expect_result(case, status, case.code)
                with self.assertRaises(ValueError):
                    e2e.expect_result(case, 3 - status, case.code)
                with self.assertRaises(ValueError):
                    e2e.expect_result(case, status, SERVICE)

    def test_per_verb_schema_checks_are_offline_and_specific_to_the_command(self):
        common = e2e.CONTRACT["SCHEMA"]
        draft = common["$schema"]
        for bad in ({}, True, False, {"$schema": "http://json-schema.org/draft-04/schema#"}):
            with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, "Draft 2020-12"):
                e2e.verb_schema(bad)

        # Exercise the real FW-51 contract by local reference. The staged binary may still offer only FW-51.
        command = ["durability", "screen"]
        schema = {"$schema": draft, "$ref": common["$id"], "properties": {"command": {"const": command}}}
        if not (find_spec("jsonschema") and find_spec("referencing")):
            with self.assertRaisesRegex(ValueError, "require jsonschema"):
                e2e.verb_schema(schema)
            return

        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        row = next(r for r in bundle["golden"] if r["name"] == "durability_refusal")
        del row["name"]
        row["command"] = command
        validator = e2e.verb_schema(schema)
        validator(row, example=True)
        for changed in (dict(row, command=["network"]), dict(row, grants="invalid")):
            with self.assertRaisesRegex(ValueError, "schema for"):
                validator(changed, example=True)
        with self.assertRaisesRegex(ValueError, "also accepts"):
            e2e.verb_schema({"$schema": draft, "$ref": common["$id"]})(row, example=True)
        for bad in ({"type": "object"}, {"type": "unknown"}, {"$ref": "#/$defs/missing"},
                    {"$ref": "urn:fchem:unavailable"}):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                e2e.verb_schema({"$schema": draft, **bad})
        deferred = e2e.verb_schema(dict(schema, properties={"command": {"$ref": "urn:fchem:unavailable"}}))
        with self.assertRaisesRegex(ValueError, "unresolved"):
            deferred(row, example=True)

    def test_a_real_refusal_shape_and_failure_evidence(self):
        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        row = next(r for r in bundle["golden"] if r["name"] == "durability_refusal")
        del row["name"]
        case = next(c for c in self.cases if c.group == "verb" and c.code == SERVICE)
        args = e2e.command(case)
        row.update(provenance="annex:fchem", command=["durability", "screen"])
        row["replay_handle"]["argv"] = ["fchem", *args]
        raw = e2e.encoded(row) + b"\n"

        def assess(data, exit_code=2, stderr=b""):
            result = subprocess.CompletedProcess(args, exit_code, data, stderr)
            return e2e.assess(case, result, args, self.verbs, self.later, {})

        self.assertEqual(assess(raw), row)
        changed = dict(row, refusal=dict(row["refusal"], proposed=True))
        with self.assertRaisesRegex(ValueError, "proposal flag"):
            assess(e2e.encoded(changed) + b"\n")
        for wrong in (["fchem"], ["formula", "parse"], ["durability"]):
            with self.assertRaisesRegex(ValueError, "wrong verb"):
                assess(e2e.encoded(dict(row, command=wrong)) + b"\n")
        for data in (raw[:-1], raw * 2, raw.replace(b'"admitted":', b'"admitted":false,"admitted":'),
                     raw.replace(b'"wall_ms":1', b'"wall_ms":1e999'), raw.replace(b'"fchem",', b'"another",'),
                     raw.replace(b'"admitted":false', b'"admitted":true'),
                     raw.replace(b'"writes_to_chemdb":false', b'"writes_to_chemdb":true')):
            with self.assertRaises(ValueError):
                assess(data)
        with self.assertRaises(ValueError):
            assess(raw, 0)
        with self.assertRaises(ValueError):
            assess(raw, stderr=b"error")
        self.assertEqual(e2e.observed_code(raw), SERVICE)
        self.assertIsNone(e2e.observed_code(raw + raw))

    def test_global_errors_name_the_driver_instead_of_the_kernel(self):
        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        row = next(r for r in bundle["golden"] if r["name"] == "durability_refusal")
        del row["name"]
        row["provenance"] = "annex:fchem"
        for case in self.cases:
            if case.group != "budget" and not (case.group == "usage" and "--format" in case.args):
                continue
            args = e2e.command(case)
            row["replay_handle"]["argv"] = ["fchem", *args]
            row["refusal"].update(code=case.code, proposed=case.code not in e2e.PRIMARY_CODES)
            result = subprocess.CompletedProcess(args, case.exits[0], b"", b"")
            row["refusal"]["what"] = " ".join(case.prints)
            row["command"] = ["fchem"]
            result.stdout = e2e.encoded(row) + b"\n"
            self.assertEqual(e2e.assess(case, result, args, self.verbs, self.later, {}), row)
            row["command"] = ["formula", "parse"]
            result.stdout = e2e.encoded(row) + b"\n"
            with self.assertRaisesRegex(ValueError, "wrong verb"):
                e2e.assess(case, result, args, self.verbs, self.later, {})

    def test_repeats_preserve_physics_precision_and_input_hashes(self):
        case = Case("verb", ("journey", "run", "J-B-01"))
        raw = (b'{"budget_used":{"peak_rss_mib":8,"wall_ms":10,"limit_wall_s":60},'
               b'"payload":{"ratio":1.00000000000000001,"wall_ms":23,'
               b'"receipt":{"budget_used":{"wall_ms":5},"stages":[{"charged_ms":3,"value":9}]},'
               b'"log":[{"elapsed_ms":18,"ts":"now","run":"pid","inputs":{"receipt":"a","spec":"b"}}]}}')
        digest = e2e.stable_output(case, raw)
        other = (raw.replace(b":8,", b":15,").replace(b":10,", b":19,").replace(b":5}", b":16}")
                 .replace(b":3,", b":16,").replace(b'"a"', b'"c"').replace(b'"pid"', b'"pid2"'))
        self.assertEqual(digest, e2e.stable_output(case, other))
        for before, after in ((b"001,", b"002,"), (b":23,", b":21,"), (b":60}", b":61}"),
                              (b":9}", b":8}"), (b'"b"', b'"x"')):
            self.assertNotEqual(digest, e2e.stable_output(case, raw.replace(before, after)))

    @staticmethod
    def charged_run(extra=0):
        # Synthetic two-stage run. Rounding to ticks creates overlaps at the
        # retry and stage boundaries. CPU is additive, elapsed wall is not.
        attempts = []
        for stage, kind, outcome, span, cpu in (
                ("check", "first", "failed", [1, 4], 1),
                ("check", "retry", "completed", [3, 6], 1),
                ("decide", "first", "refused", [5, 7 + extra], 2 + extra)):
            attempts.append(dict(id=2 * (len(attempts) + 1), stage=stage, kind=kind, outcome=outcome,
                                 interval=span, cpu_ticks=cpu, cpu_estimated=False, basis="Observed",
                                 overrun_ticks=None, cores=1, charged_memory=256 << 20, memory_estimated=True,
                                 rss_peak_diag=42 + extra, processes=1, mechanism="cooperative"))
        charges = {}
        for name, unit, value, cap in (
                ("elapsed_wall", "ticks", 6 + extra, 60000), ("cpu_seconds", "cpu_ticks", 4 + extra, None),
                ("cpu_entitlement", "cores", 1, 2), ("cpu_bandwidth", "cpu_ticks", 0, None),
                ("threads", "threads", 1, 2), ("logical_partitions", "partitions", 0, None),
                ("processes", "processes", 1, None), ("kernel_tasks", "tasks", 3, None),
                ("charged_memory", "bytes", 256 << 20, 512 << 20), ("storage_bytes", "bytes", 0, None),
                ("campaign_budget", "units", 3, None)):
            cooperative = name in ("cpu_entitlement", "campaign_budget", "threads", "elapsed_wall")
            charges[name] = dict(unit=unit, value=value, estimated=value if name == "charged_memory" else 0,
                                 breach=None, cap=cap, period_ticks=None, diagnostic=name == "cpu_seconds",
                                 source="linux-proc-self" if name == "cpu_seconds" else "declared",
                                 enforcement="cooperative" if cooperative else "not-enforced")
        spec = "d" * 64
        contract = dict(lineage="b3:" + spec, tick_nanos=1_000_000,
                        caps=dict(wall_ticks=60000, cores=2, mem_bytes=512 << 20))
        resources = dict(contract=contract, charges=charges, attempts=attempts,
                         unmetered=["cpu_bandwidth", "logical_partitions", "storage_bytes"])
        budget = dict(wall_ms=6 + extra, attempts=3, retries_charged=True, total_wall_s=60)
        stages = [dict(name="check", attempts=2, charged_ms=5), dict(name="decide", attempts=1, charged_ms=1 + extra)]
        receipt = dict(spec_hash=spec, stages=stages, budget_used=budget, resources=resources)
        lineage = contract["lineage"]
        lines = [dict(stage="spec-hash", inputs=dict(spec_hash=lineage))]
        for stage in stages:
            digest = e2e.b3(e2e.encoded(stage))
            lines.append(dict(stage=stage["name"], inputs=dict(spec_hash=lineage, stage_record=digest)))
            lines.extend(dict(stage=prefix + stage["name"], inputs=dict(stage_record=digest))
                         for prefix in ("reach/", "no-stub/"))
        lines.append(dict(stage="receipt", inputs=dict(spec_hash=lineage, receipt=e2e.b3(e2e.encoded(receipt)))))
        # stage_json exposes the decision and passport. Timing belongs only to the receipt.
        summaries = [dict(name=stage["name"], outcome="Refused", passport=None) for stage in stages]
        payload = dict(schema="fchem.journey-run.v1", journey="J0-touch", profile=None, verdict="green",
                       reasons=[], summary=[], stages=summaries, receipt=receipt, ratchet={}, log=lines,
                       rights_as_of="2026-01-01", limitations=[], value=12)
        return dict(budget_used={}, payload=payload)

    @staticmethod
    def replace_field(parent, path, value):
        *parts, key = path.split(".")
        for part in parts:
            parent = parent[int(part)] if part.isdigit() else parent[part]
        parent[key] = value

    def test_repeat_distinguishes_host_counters_from_resource_policy(self):
        case = Case("verb", ("journey", "run", "J0-touch"))

        def compare(row):
            return e2e.stable_output(case, e2e.encoded(row))

        base = self.charged_run()
        first = compare(base)
        self.assertEqual(first, compare(self.charged_run(5)))
        for path, value in (("value", 13), ("receipt.resources.contract.caps.cores", 3),
                            ("receipt.resources.charges.charged_memory.value", 255),
                            ("receipt.resources.attempts.0.rss_peak_diag", None),
                            ("receipt.resources.attempts.1.kind", "first"),
                            ("receipt.resources.attempts.2.outcome", "completed"),
                            ("receipt.resources.attempts.2.cpu_estimated", True)):
            other = deepcopy(base)
            self.replace_field(other["payload"], path, value)
            self.assertNotEqual(first, compare(other), path)

    def test_attempts_reconcile_before_the_repeat_mask(self):
        bundle = json.loads(e2e.CONTRACT["GOLDEN_PATH"].read_bytes())
        case = next(c for c in self.cases if c.group == "verb" and c.args[:2] == ("journey", "run"))
        args = e2e.command(case)

        def assess(payload, red=False):
            name = "durability_refusal" if red else "annex_screen_melting"
            row = deepcopy(next(r for r in bundle["golden"] if r["name"] == name))
            del row["name"]
            row.update(provenance="annex:fchem", command=["journey", "run"], payload=payload)
            row["replay_handle"]["argv"] = ["fchem", *args]
            if red:
                payload["verdict"] = "red"
                question = Case("red-refusal", case.args, (2,), SERVICE)
            else:
                question = case
                row["claim_class"] = "NoClaim"
                row["passport"]["authority"]["declared"] = None
            result = subprocess.CompletedProcess(args, question.exits[0], e2e.encoded(row) + b"\n", b"")
            self.assertEqual(e2e.assess(question, result, args, self.verbs, self.later, {}), row)

        base = self.charged_run()["payload"]
        for red in (False, True):
            assess(self.charged_run(5)["payload"], red)
            broken = deepcopy(base)
            del broken["receipt"]["resources"]
            with self.assertRaisesRegex(KeyError, "resources"):
                assess(broken, red)
            broken = deepcopy(base)
            broken["receipt"]["resources"]["charges"]["elapsed_wall"]["value"] += 1
            with self.assertRaisesRegex(ValueError, "totals"):
                assess(broken, red)
        for path, value in (
                ("contract.lineage", "b3:" + "a" * 64), ("contract.tick_nanos", 1),
                ("contract.caps.cores", 12), ("unmetered", []), ("charges", {}),
                ("charges.cpu_seconds.value", 5), ("charges.cpu_seconds.estimated", 1),
                ("charges.cpu_seconds.diagnostic", False), ("charges.cpu_seconds.source", "linux-cgroup2"),
                ("charges.processes.value", 2), ("charges.kernel_tasks.period_ticks", 100),
                ("charges.charged_memory.enforcement", "host-boundary"), ("charges.charged_memory.estimated", 0),
                ("charges.threads.estimated", 1), ("charges.cpu_entitlement.diagnostic", 0),
                ("attempts.1.memory_estimated", False), ("attempts.1.mechanism", "host-boundary"),
                ("charges.elapsed_wall.unit", "seconds"), ("charges.elapsed_wall.breach", 3),
                ("charges.elapsed_wall.cap", 66000), ("charges.campaign_budget.value", 2),
                ("charges.storage_bytes.value", 1), ("attempts.0.interval", [7, 4]),
                ("attempts.0.outcome", "completed"), ("attempts.0.overrun_ticks", 2),
                ("attempts.1.kind", "first"), ("attempts.1.stage", "decide"), ("attempts.1.id", 2),
                ("attempts.0.id", 0), ("attempts.2.id", 3),
                ("attempts.1.cpu_ticks", True), ("attempts.1.rss_peak_diag", -1),
                ("attempts.2.interval", [6, 8]), ("attempts.2.cpu_ticks", 2**64)):
            broken = deepcopy(base)
            self.replace_field(broken["receipt"]["resources"], path, value)
            with self.subTest(path=path), self.assertRaises(ValueError):
                assess(broken)

    def test_worker_reservation_is_separate_from_attempt_entitlements(self):
        receipt = self.charged_run()["payload"]["receipt"]
        resources = receipt["resources"]
        for attempt in resources["attempts"]:
            attempt["cores"] = 2
        resources["charges"]["cpu_entitlement"]["value"] = 2
        e2e.check_resources(receipt)
        for currency, wrong in (("cpu_entitlement", 1), ("threads", 2), ("kernel_tasks", 0)):
            altered = deepcopy(receipt)
            altered["resources"]["charges"][currency]["value"] = wrong
            with self.subTest(currency=currency), self.assertRaises(ValueError):
                e2e.check_resources(altered)

    def test_profile_reservations_are_charged_even_with_no_stage_attempts(self):
        receipt = self.charged_run()["payload"]["receipt"]
        for stage in receipt["stages"]:
            stage.update(attempts=0, charged_ms=0)
        receipt["budget_used"].update(attempts=0, wall_ms=0)
        resources = receipt["resources"]
        resources["attempts"] = []
        charges = resources["charges"]
        for name in ("elapsed_wall", "cpu_entitlement", "processes", "campaign_budget"):
            charges[name]["value"] = 0
        charges["cpu_seconds"].update(value=0, source="declared", diagnostic=False)
        charges["charged_memory"].update(value=1_114_112, estimated=1_114_112)
        e2e.check_resources(receipt)
        charges["charged_memory"].update(value=0, estimated=0)
        with self.assertRaisesRegex(ValueError, "totals"):
            e2e.check_resources(receipt)

    def test_estimated_cpu_is_cores_times_duration_per_attempt(self):
        receipt = self.charged_run()["payload"]["receipt"]
        resources = receipt["resources"]
        resources["attempts"][0].update(cpu_estimated=True, cpu_ticks=3)
        resources["charges"]["cpu_seconds"].update(value=6, estimated=3)
        e2e.check_resources(receipt)
        resources["attempts"][0]["cpu_ticks"] = 1
        resources["charges"]["cpu_seconds"].update(value=4, estimated=1)
        with self.assertRaisesRegex(ValueError, "CPU estimate"):
            e2e.check_resources(receipt)

    def test_cpu_without_proc_counts_the_entire_reserved_interval(self):
        def estimated_run(extra):
            row = self.charged_run(extra)
            receipt = row["payload"]["receipt"]
            resources = receipt["resources"]
            for attempt in resources["attempts"]:
                start, end = attempt["interval"]
                attempt.update(cpu_estimated=True, cpu_ticks=end - start, rss_peak_diag=None)
            total = sum(a["cpu_ticks"] for a in resources["attempts"])
            resources["charges"]["cpu_seconds"].update(value=total, estimated=total, source="declared", diagnostic=False)
            e2e.check_resources(receipt)
            row["payload"]["log"][-1]["inputs"]["receipt"] = e2e.b3(e2e.encoded(receipt))
            e2e.check_journey_log(receipt, row["payload"]["log"])
            return e2e.stable_output(Case("verb", ("journey", "run", "J0-touch")), e2e.encoded(row))

        self.assertEqual(estimated_run(0), estimated_run(7))

    def test_journey_log_binds_the_unmasked_receipt(self):
        base = self.charged_run()["payload"]
        e2e.check_journey_log(base["receipt"], base["log"])
        for path, replacement in (("log.0.inputs.spec_hash", "b3:" + "0" * 64),
                                  ("log.1.stage", "decide"),
                                  ("log.2.stage", "no-stub/check"),
                                  ("log.7.stage", "spec-hash"),
                                  ("log.3.inputs.stage_record", "b3:" + "3" * 64),
                                  ("log.7.inputs.receipt", "b3:" + "1" * 64),
                                  ("receipt.resources.attempts.0.rss_peak_diag", 16384),
                                  ("log", base["log"][:-1])):
            broken = deepcopy(base)
            self.replace_field(broken, path, replacement)
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "journey log"):
                e2e.check_journey_log(broken["receipt"], broken["log"])

    def test_journey_parity_checks_both_receipts_before_masking(self):
        parity = runpy.run_path(str(e2e.ROOT / "docs/delivery/FW-76/journey_parity.py"))

        def example(extra=0):
            receipt = self.charged_run(extra)["payload"]["receipt"]
            receipt.update(journey="J-A-01", profile="known-answer", git_rev="b" * 40, optional=None)
            return receipt

        compare = parity["differences"]
        first, later = example(), example(5)
        self.assertEqual(compare([first], [later]), [])
        self.assertEqual(parity["digest"](first), parity["digest"](later))
        self.assertIsNone(parity["planted"]([first]))
        self.assertEqual((first, later), (example(), example(5)))
        self.assertTrue(compare([first, first], [first]))
        missing = example()
        del missing["optional"]
        self.assertTrue(compare([first], [missing]))
        for path, value in (("resources.charges.cpu_seconds.value", 999),
                            ("resources.attempts.0.overrun_ticks", 1),
                            ("budget_used.retries_charged", 1), ("stages.0.charged_ms", 999)):
            wrong = example()
            self.replace_field(wrong, path, value)
            with self.subTest(path=path):
                self.assertTrue(compare([wrong], [wrong]))
                self.assertTrue(compare([first], [wrong]))
        with self.assertRaisesRegex(ValueError, "duplicate JSON key"):
            parity["parse_json"]('{"attempts":1,"attempts":2}', "control")

    def test_archived_journey_digests(self):
        # Historical baselines lack BD-075.07 counters. They still exercise the
        # canonical digest computation and ordering of the three stage lines.
        covered = set()
        for stream in sorted((e2e.ROOT / "ledger/journeys").glob("*/*.jsonl")):
            receipt = json.loads(stream.with_suffix(".json").read_bytes())
            lines = [json.loads(line) for line in stream.read_bytes().splitlines()]
            e2e.check_journey_log(receipt, lines)
            covered.add(receipt["journey"])
        self.assertLessEqual({"J-A-01", "J-B-01", "J-B-02"}, covered)

    def test_input_reuse_compares_all_bytes(self):
        first = e2e.SEAL.read_bytes()
        second = first[:-1] + bytes([first[-1] ^ 1])
        digest = e2e.input_digest(first)
        self.assertEqual(digest, e2e.file_digest(e2e.SEAL))
        self.assertNotEqual(digest, e2e.input_digest(second))
        self.assertEqual(e2e.input_digest(second), e2e.b3(second))
        self.assertEqual(digest, e2e.input_digest(bytes(bytearray(first))))

    def test_log_fields_identify_the_step_and_its_real_outcome(self):
        case = Case("verb", ("durability", "screen"), (2,), SERVICE)
        argv = ["fchem", *case.args]
        ctx = dict(run="self-test", rev="a" * 40, inputs={}, verb="durability screen")
        self.assertEqual(e2e.b3(b""), "b3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262")
        for status, code, error in ((2, SERVICE, None), (0, None, "unexpected success")):
            proc = subprocess.CompletedProcess(argv, status, b"output", b"")
            record = None if error else {"inputs_blake3": "b3:" + "3" * 64, "git_rev": ctx["rev"] + "-dirty"}
            row = e2e.event(case, 3, argv, proc, 7, code, error, ctx, None, record)
            self.assertEqual(json.loads(e2e.encoded(row))["outcome"], "FAIL" if error else "PASS")
            self.assertEqual((row["elapsed_ms"], row["refusal"]), (7, code))
            self.assertEqual(row["inputs"]["argv"], e2e.b3(e2e.encoded(argv)))
            detail = row["detail"]
            if record:
                self.assertEqual(row["inputs"]["invocation"], record["inputs_blake3"])
                self.assertEqual(detail["binary_rev"], record["git_rev"])
            else:
                self.assertNotIn("invocation", row["inputs"])
                self.assertIsNone(detail["binary_rev"])
            self.assertEqual((detail["step"], detail["exit"], detail["expected_refusal"]), (3, status, SERVICE))
            self.assertEqual((detail["stdout"], detail["stderr"]), (e2e.b3(b"output"), e2e.b3(b"")))


if __name__ == "__main__":
    unittest.main()
