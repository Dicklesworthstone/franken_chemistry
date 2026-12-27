"""FW-51.09. Exercise session guards without building a binary or replacing any evidence."""
from fractions import Fraction
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import subprocess
import sys
import tempfile
import time
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SESSION = runpy.run_path(str(HERE / "fchem_session.py"))
GUIDE = (ROOT / "annex/README.md").read_text(encoding="utf-8")
# The verbs of the examples that follow the first session in the guide.
EXAMPLES = [
    "replay", "meso foam", *["structure inspect"] * 4, *["formulate recipe"] * 2, "formulate weighed", *["formulate limits"] * 2,
    "polymer inspect", "polymer inspect", "polymer mwd", *["polymer solution"] * 3, *["polymer uptake"] * 2,
    "screen melting", *["catalog query"] * 2, *["decide touch contact"] * 2,
    "decide touch recharge", "meso touch", "meso touch", "decide touch joint", "meso dsc",
    "durability retention", "durability retention", "meso foam",
    "meso coupled-recharge", "meso foam-coupled-recharge",
    "compare index", "durability screen", "compare sol", "network formed", "network gel-range", "tack trace", "tack panel", "durability crossing",
    "meso melt-window", "meso melt-window",
    "meso phase-stability", "migrate recipe", "migrate recipe-history", "migrate film", "score",
]


class FirstSession(unittest.TestCase):
    def test_build_commands_and_validation_share_one_deadline(self):
        remaining = SESSION["time_left"]
        self.assertLess(SESSION["SESSION_SECONDS"], 3600)
        self.assertEqual(remaining(time.monotonic() + 600, 65), 65)
        end = time.monotonic() + 30
        build = remaining(end, 3400)
        self.assertLessEqual(build, 30)
        self.assertGreater(build, 0)
        self.assertLessEqual(remaining(end, 65), build)
        expired = time.monotonic() - 1
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            SESSION["build_binary"]([], ROOT, deadline=expired)
        with self.assertRaisesRegex(ValueError, "wall-time budget"):
            SESSION["run_session"]([], [], ROOT, selected_binary=ROOT, deadline=expired)

    def test_root_examples_use_the_selected_target_and_the_annex_arguments(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        section = readme.split("## Try it\n", 1)[1].split("\n## ", 1)[0]
        blocks = re.findall(r"^```bash\n(.*?)^```$", section, re.MULTILINE | re.DOTALL)
        lines = [s.strip() for block in blocks for s in block.replace("\\\n", "").splitlines() if s.strip()]
        build, calls = SESSION["commands"](GUIDE)
        self.assertEqual(shlex.split(lines[0]), build)
        self.assertEqual(lines[1], 'fchem_bin="${CARGO_TARGET_DIR:-annex/target}/release/fchem"')
        cases = "--args annex/fchem-cli/examples/cases/"
        commands = ("formula balance ", "formulate recipe ", "compare index ", "durability screen ",
                    cases + "pad-overnight.args", cases + "coating-sink.args")
        self.assertEqual(len(lines[2:]), len(commands))
        for line, command in zip(lines[2:], commands):
            with self.subTest(command=command):
                # An alias is ignored in noninteractive Bash. An unquoted expansion splits custom target paths.
                self.assertTrue(line.startswith(f'"$fchem_bin" {command}'))
                self.assertIn(["fchem", *SESSION["expand"](shlex.split(line)[1:])], calls)

    def test_readme_and_read_only_entry_point(self):
        build, calls = SESSION["commands"](GUIDE)
        self.assertIn("annex/Cargo.toml", build)
        self.assertEqual(calls[0], ["fchem", "--help"])
        self.assertIn(["fchem", "formula", "balance", "C3H8", "O2", "--to", "CO2", "H2O"], calls)
        comparison = next(c for c in calls if c[1:3] == ["compare", "index"])
        self.assertEqual(len(comparison), 5)
        for recipe in comparison[3:]:
            self.assertTrue((ROOT / recipe).is_file())
        seal = ROOT / "data/chemdb/SEAL"
        before = SESSION["seal"](seal)
        result = subprocess.run(["bash", str(ROOT / ".fchem_session.sh"), "--check"], cwd=HERE,
                                check=True, capture_output=True, text=True, timeout=20)
        self.assertIn(before, result.stdout)
        self.assertIn(f"{len(calls)} commands inspected. No build or execution.", result.stdout)
        self.assertNotIn("SESSION-OK", result.stdout)
        self.assertEqual(SESSION["seal"](seal), before)

    def test_transcript_entry_point_checks_the_actual_six_steps(self):
        raw = (ROOT / SESSION["TRANSCRIPT"]).read_bytes()
        steps = SESSION["transcript"](raw.decode())
        self.assertEqual(len(steps), 6)
        result = subprocess.run(["bash", str(ROOT / ".fchem_session.sh"), "--check", "--transcript"], cwd=HERE,
                                check=True, capture_output=True, text=True, timeout=20)
        self.assertIn(hashlib.sha256(raw).hexdigest(), result.stdout)
        self.assertIn("6 commands inspected. No build or execution.", result.stdout)
        selected = [shlex.split(s) for s in result.stdout.splitlines() if s.startswith("fchem ")]
        self.assertEqual(selected, [["fchem", *s["args"]] for s in steps])
        original = SESSION["commands"](GUIDE)[1]
        self.assertEqual(original[:6], selected)
        # Every other example of the guide, in its order. A new one has to be named here.
        verbs = SESSION["verb_table"](SESSION["VERBS"].read_text(encoding="utf-8"))[0]
        self.assertEqual([" ".join(SESSION["match"](c[1:], verbs)) for c in original[6:]], EXAMPLES)
        self.assertIn(["screen", "melting", "acid:14"], [c[1:4] for c in original])  # `verify_example` knows its numbers
        self.assertIn("6/6 transcript commands", result.stdout)
        for changed in (original[:3] + original[4:], original[1:], original[::-1], original[:5]):
            with self.assertRaisesRegex(ValueError, "differ from the transcript"):
                SESSION["first_session"](changed, steps)
        self.assertEqual(selected[3][-2:], ["--article-reading", "163"])
        self.assertNotIn("SESSION-OK", result.stdout)

    def test_transcript_refuses_missing_assertions_and_ambiguous_commands(self):
        text = (ROOT / SESSION["TRANSCRIPT"]).read_text(encoding="utf-8")
        lines = text.splitlines()
        for changed in (
            "\n".join(lines[1:]), "\n".join(reversed(lines)), text + "\n",
            text.replace('"balance"', '"rebalance"'), text.replace('"exit":0', '"exit":false'),
            text.replace('"exit":0', '"exit":0,"exit":1'), text.replace('"expect"', '"expected"'),
            text.replace('"--illustrative"', '"--illustrative","--out-receipt","other"'),
            text.replace('"--illustrative"', '42'), text.replace('"rounds":', '"rounds":null,"expect":'),
            text.replace('"4.397"', '4.397'), text.replace('"4.397"', '"NaN"'),
            text.replace('"claim_class":"Estimated"', '"claimed":"Estimated"'),
            text.replace('"fchem VERB",', ''), text.replace('"prints":[', '"prints":false,"more":['),
        ):
            with self.subTest(text=changed[:80]), self.assertRaises(ValueError):
                SESSION["transcript"](changed)

    def test_transcript_reads_the_balance_and_exact_foam_fields(self):
        steps = SESSION["transcript"]((ROOT / SESSION["TRANSCRIPT"]).read_text(encoding="utf-8"))
        verify = SESSION["verify_step"]
        verify(steps[0], "fchem VERB\nformula balance", None)
        with self.assertRaisesRegex(ValueError, "formula balance"):
            verify(steps[0], "fchem VERB", None)
        balance = dict(claim_class="NoClaim", payload={
            "reactants": [{"coefficient": "1"}, {"coefficient": "5"}],
            "products": [{"coefficient": "3"}, {"coefficient": "4"}]})
        verify(steps[1], "", balance)
        for defect in ([], [{"coefficient": "1"}], [None, None], [{"coefficient": "1"}, {"coefficient": 5}]):
            balance["payload"]["reactants"] = defect
            with self.assertRaisesRegex(ValueError, "payload.reactants"):
                verify(steps[1], "", balance)
        # The 165 g illustrative feeds and 163 g article leave a 2 g loss.
        # Two limiting allocations give the exact masses before that loss.
        lo = Fraction(342675327851061, 101164583002000)
        hi = Fraction(132027, 30025)
        report = dict(generated_co2=dict(lo=str(lo), hi=str(hi)),
                      retained_fraction_if_only_co2=dict(lo=str(1 - 2/lo), hi=str(1 - 2/hi)),
                      minimum_retained_co2_g=str(lo-2))
        result = dict(claim_class="NoClaim", payload=dict(balance_point=dict(
            co2_check=dict(if_limiting_reagent_exhausted=report))))
        verify(steps[3], "", result)
        report["generated_co2"]["hi"] = "439750000000001/100000000000000"
        with self.assertRaisesRegex(ValueError, "generated_co2.hi"):
            verify(steps[3], "", result)
        rounds = SESSION["rounds_to"]
        self.assertTrue(rounds("1759/400", "4.397"))
        self.assertTrue(rounds("8793/2000", "4.397"))
        for value in ("439750000000001/100000000000000", "0/0", "1/0", "4.397", "NaN", None, []):
            self.assertFalse(rounds(value, "4.397"))

    def test_retention_uses_one_original_basis_and_a_shared_calibration(self):
        name = "docs/examples/pcm-retention.toml"
        fixture = ROOT / "annex/fchem-cli/tests/golden/durability-retention.example.json"
        meta, result = map(json.loads, fixture.read_text(encoding="utf-8").splitlines())
        result["claim_class"] = meta["claim_class"]
        p = result["payload"]
        verify = SESSION["verify_example"]
        for path in (name, str(ROOT / name)):
            argv = ["fchem", "durability", "retention", path]
            verify(argv, result)
            for obj, key, bad in (
                (p, "gain_mode", "per_scan"), (p, "mass_basis", "current"), (p, "admitted", True),
                (p, "product_verdict", "Satisfied"), (p, "cycles", p["cycles"] * 2),
                (p["cycles"][1], "total_mJ", p["cycles"][0]["total_mJ"]),
                (p["cycles"][1], "retention", {"lo": "1", "hi": "1"}),
                (p["cycles"][1], "retention_percent", {"lo": 80, "hi": 80}),
            ):
                previous = obj[key]
                obj[key] = bad
                with self.subTest(path=path, key=key), self.assertRaises(ValueError):
                    verify(argv, result)
                obj[key] = previous

    def test_scan_example_keeps_the_capture_tail_and_coupon_basis_distinct(self):
        argv = ("fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 "
                "--rate-k-min 10 --through-k 313.15 --lag-s 30 --gain 1").split()
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        heat = dict(core_mass_mg="3", sensible_J_g_coupon="33", window_J_g_core=["181", "181.5"],
                    omitted_J_g_core=["18.631305", "18.631306"], full_J_g_core=["199.5", "200.5"],
                    latent_J_g_coupon=["59.85", "60.15"], total_J_g_coupon=["92.85", "93.15"],
                    latent_J_m2=["5985", "6015"])
        reading = dict(omitted_J_g_core="18.63 to 18.64", peak_excess_mW="13.76 to 13.77")
        payload = dict(synthetic=True, admitted=False, grants=[], inputs=dict(lag_s="30"),
                       samples=[{}] * 48 + [dict(time_s="120")], reading=reading, reduction=heat)
        reply = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, reply)
        for obj, key, bad in (
            (payload, "synthetic", 1), (payload, "admitted", True), (payload, "samples", []),
            (heat, "window_J_g_core", ["200", "200"]), (heat, "omitted_J_g_core", ["0", "0"]),
            (heat, "full_J_g_core", ["0", "400"]), (heat, "latent_J_g_coupon", ["200", "200"]),
            (heat, "total_J_g_coupon", ["93.1", "92.9"]), (heat, "latent_J_m2", [6000, 6000]),
        ):
            old = obj[key]
            obj[key] = bad
            with self.subTest(key=key, bad=bad), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, reply)
            obj[key] = old

    def test_neighbour_example_separates_reference_stress_from_past_errors(self):
        argv = "fchem screen melting acid:14 --reference acid:12=317 --reference acid:16=336".split()
        self.assertIn(argv, SESSION["commands"](GUIDE)[1])
        # At the midpoint, the gap below the 414.3 K limit is the harmonic mean of the two gaps.
        limit = Fraction("414.3")

        def predict(a, b):
            x, y = limit - a, limit - b
            return limit - 2*x*y/(x+y)

        corners = [predict(317 + Fraction(i, 2), 336 + Fraction(j, 2)) for i in (-1, 1) for j in (-1, 1)]
        stress = dict(by_K=.5, exact_lo=str(min(corners)), exact_hi=str(max(corners)), lo_K=327.02, hi_K=328.03)
        past = dict(panel="even_two", worst_K=5.03, within_K=3, hits=18, of=20, scored_this_structure=True)
        payload = dict(target={"structure": "acid C14"}, tm_K_exact=str(predict(317, 336)), tm_K=327.53,
                       if_references_are_off=stress, past_errors=[past], worst_past_error_K=5.03,
                       exposure={"role": "CRYSTAL:even"})
        reply = dict(claim_class="Estimated", payload=payload)
        SESSION["verify_example"](argv, reply)
        for obj, key, bad in (
            (payload, "tm_K_exact", "32753/100"), (payload, "tm_K", 327.52), (stress, "exact_lo", "32702/100"),
            (stress, "hi_K", 328.04), (stress, "by_K", 5.03), (payload, "worst_past_error_K", .5),
            (past, "hits", 20), (past, "scored_this_structure", False), (past, "scored_this_structure", 1),
            (payload, "past_errors", []), (payload, "exposure", None),
        ):
            old = obj[key]
            obj[key] = bad
            with self.subTest(key=key, bad=bad), self.assertRaises(ValueError):
                SESSION["verify_example"](argv, reply)
            obj[key] = old

    def test_touch_examples_bind_the_verdict_and_both_rounded_and_exact_margins(self):
        guide = [" ".join(call[3:]) for call in SESSION["commands"](GUIDE)[1]
                 if call[:3] == ["fchem", "decide", "touch"] and call[3] != "joint"]  # fchem_joint_cases.py checks that one
        self.assertEqual(guide, list(SESSION["TOUCH"]))
        parity = ROOT / "annex/fchem-cli/tests/data/decide_touch_parity.tsv"
        rows = {line.split("\t")[0]: line.split("\t")[1:6] for line in parity.read_text().splitlines()
                if line and not line.startswith("#")}
        numbers = [
            (.461562, -.136805, 1.060156, .096),
            (.573006, .225298, .918899, .096),
            (.010770, -.030030, .051580, .003),
        ]
        self.assertEqual(len(guide), len(numbers))
        for question, (middle, low, high, allowance) in zip(guide, numbers):
            argv = ["fchem", "decide", "touch", *question.split()]
            nominal, whole, center, lo, hi = rows[question]
            gap = dict(exact_center=center, exact_lo=lo, exact_hi=hi, center=middle, lo=low, hi=high,
                       units="rival minus reference, kJ/m2" if argv[3] == "contact" else "recharged fraction minus target",
                       allowance=allowance)
            payload = dict(question=argv[3], verdict="Satisfied" if whole == "rival" else "Indeterminate",
                           at_center=nominal, difference=gap)

            def verify(**fields):
                SESSION["verify_touch"](argv, dict(claim_class="Estimated", payload={**payload, **fields}))

            verify()
            for key in gap:
                changed = {**gap, key: 0 if isinstance(gap[key], float) else "0"}
                with self.subTest(question=question, changed=key), self.assertRaises(ValueError):
                    verify(difference=changed)
            for field in ("question", "at_center", "verdict", "difference"):
                with self.subTest(question=question, changed=field), self.assertRaises(ValueError):
                    verify(**{field: None})

    def test_never_skip_a_broken_middle_example(self):
        marker = "fchem network --illustrative"
        self.assertIn(marker, GUIDE)
        for step in ("fchemm network --illustrative", "fchem", "fchem --help", "echo ok", "cargo build", "fchem '",
                     "fchem netwrok", "fchem network --schema", "fchem network --out-receipt file.json",
                     "fchem network --out-receipt=file.json", "fchem network --help"):
            with self.subTest(step=step), self.assertRaises(ValueError):
                SESSION["commands"](GUIDE.replace(marker, step))
        altered = GUIDE.replace(marker, '# next example\nfchem network \\\n  "--illustrative" # use the example')
        self.assertEqual(SESSION["commands"](altered), SESSION["commands"](GUIDE))
        with self.assertRaisesRegex(ValueError, "unfinished"):
            SESSION["commands"](GUIDE.replace("## Try it", "## Try it\n```bash"))

    def test_never_fall_back_to_a_stale_binary_or_an_empty_command(self):
        for doc in (
            GUIDE.replace("## Try it", "## Examples"),
            GUIDE.replace("cargo build", "cargo run"),
            GUIDE.replace("--locked", "--offline"),
            GUIDE.replace("fchem --help", "fchem help"),
            GUIDE + "\n## Try it\n",
            "## Try it\n```bash\ncargo build --release --locked --manifest-path annex/Cargo.toml -p fchem-cli\n```\n",
        ):
            with self.assertRaises(ValueError):
                SESSION["commands"](doc)
        with self.assertRaisesRegex(ValueError, "no executable"):
            SESSION["binary"](ROOT / "data/chemdb")

    def test_success_without_a_returned_artifact_cannot_select_yesterdays_binary(self):
        base = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
        target = Path(tempfile.mkdtemp(prefix="cached target ", dir=base))
        path = target / "release/fchem"
        path.parent.mkdir()
        empty = SESSION["file_identity"](path)
        self.assertIsNone(empty)
        # Check selection only. No build output is launched by this test.
        path.write_bytes(b"selection fixture")
        path.chmod(0o700)
        self.assertEqual(SESSION["binary"](target, empty), path.resolve())
        cached = SESSION["file_identity"](path)
        with self.assertRaisesRegex(ValueError, "unchanged.*--bin"):
            SESSION["binary"](target, cached)
        self.assertEqual(SESSION["executable"](path), path.resolve())
        linked = target / "other/release/fchem"
        linked.parent.mkdir(parents=True)
        linked.symlink_to(path)
        with self.assertRaisesRegex(ValueError, "symlink"):
            SESSION["binary"](target / "other")
        self.assertEqual(SESSION["executable"](linked), path.resolve())
        runner = SESSION["SessionBinary"](path)
        runner.check()
        path.chmod(0o600)
        with self.assertRaisesRegex(ValueError, "changed during"):
            runner.run(["--help"], timeout=1)
        conflict = subprocess.run(["bash", ROOT / ".fchem_session.sh", "--check", "--bin", sys.executable],
                                  cwd=ROOT, capture_output=True, text=True, timeout=20)
        self.assertEqual(conflict.returncode, 2)
        self.assertNotIn("SESSION-OK", conflict.stdout)

    def test_session_process_receives_only_the_requested_input(self):
        runner = SESSION["SessionBinary"](sys.executable)
        for data in (None, b"sample"):
            with self.subTest(data=data):
                result = runner.run(["-IB", "-c", "import sys; print(sys.stdin.read())"],
                                    data=data, timeout=15, capture_errors=True)
                self.assertEqual((result.returncode, result.stdout, result.stderr), (0, (data or b"") + b"\n", b""))

    def test_a_named_revision_must_match_the_source_that_supplied_the_examples(self):
        argv = ["fchem", "formula", "parse", "H2O"]
        def read(name):
            row = dict(provenance="annex:fchem", admitted=False, grants=[], git_rev=name,
                       command=argv[1:3], replay_handle={"argv": argv}, claim_class="NoClaim")
            return SESSION["check_reply"](json.dumps(row).encode() + b"\n", argv, 0, source="a" * 40)

        for good in ("a" * 40, "a" * 40 + "-dirty", "unrecorded"):
            self.assertEqual(read(good), good)
        for other in ("a" * 39, "a" * 41, "A" * 40, "b" * 40, "b" * 40 + "-dirty",
                      "a" * 40 + "-dirty-dirty", "a" * 40 + "\n", None):
            with self.subTest(revision=other), self.assertRaises(ValueError):
                read(other)

    def test_evidence_never_clobbers_another_run(self):
        base = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
        root = Path(tempfile.mkdtemp(prefix="fchem-session-proof-", dir=base))
        existing = root / "envelopes.jsonl"
        with existing.open("xb") as out:
            out.write(b"previous evidence\n")
        for _ in range(2):
            dest = SESSION["new_output"](root)
            self.assertEqual(dest.parent.parent, root)
            self.assertEqual(dest.parent.stat().st_mode & 0o077, 0)
            with dest.open("xb") as out:
                out.write(b"new evidence\n")
            with self.assertRaises(FileExistsError):
                dest.open("xb")
        self.assertEqual(existing.read_bytes(), b"previous evidence\n")
        with self.assertRaises(FileNotFoundError):
            SESSION["seal"](root / "missing")
        with self.assertRaisesRegex(ValueError, "seal header"):
            SESSION["seal"](existing)
        partial = root / "incomplete"
        with partial.open("xb") as out:
            out.write(b"fchem.corpus-seal.v1\npartition\tdata/chemdb\n")
        with self.assertRaisesRegex(ValueError, "final corpus seal"):
            SESSION["seal"](partial)

    def test_only_elapsed_time_and_memory_in_the_budget_are_masked(self):
        digest = SESSION["session_digest"]
        row = (b'{"admitted":false,"budget_used":{"limit_wall_s":60,"peak_rss_mib":4.1,"wall_ms":2},'
               b'"payload":{"peak_rss_mib":3.9,"wall_ms":17,"mass":1.00000000000000001}}\n')
        other = row.replace(b"4.1", b"120.3").replace(b'":2}', b'":82}')
        masked = row.replace(b"4.1", b"0").replace(b'":2}', b'":0}')
        self.assertEqual(digest(row + other), hashlib.sha256(masked * 2).hexdigest())
        for old, new in ((b"3.9", b"4.0"), (b"17", b"18"), (b"60", b"90"), (b"4.1", b"null"), (b"001}", b"002}")):
            with self.subTest(old=old):
                self.assertNotEqual(digest(row), digest(row.replace(old, new)))

    def test_staged_scope_and_line_binding(self):
        # Only the runner's additional checks. The full schema runs separately against each actual session.
        argv = ["fchem", "formula", "parse", "H2O"]
        row = dict(provenance="annex:fchem", admitted=False, grants=[], git_rev="unrecorded",
                   command=argv[1:3], replay_handle={"argv": argv}, claim_class="NoClaim")
        check = SESSION["check_reply"]

        def line(**change):
            return json.dumps({**row, **change}).encode() + b"\n"

        self.assertEqual(check(line(), argv, 0), "unrecorded")
        refusal = {"command": ["durability", "screen"], "claim_class": "Refused",
                   "refusal": {"code": "FCHEM-DUR-SERVICE-LIFE"}}
        question = next(c for c in SESSION["commands"](GUIDE)[1] if c[1:3] == ["durability", "screen"])
        self.assertEqual(check(line(**refusal, replay_handle={"argv": question}), question, 2), "unrecorded")
        with self.assertRaisesRegex(ValueError, "service-life"):
            check(line(command=question[1:3], claim_class="Refused", refusal={"code": "FCHEM-CLM-BOUND-UNPROVEN"},
                       replay_handle={"argv": question}), question, 2)
        for bad in (
            line(provenance="workspace:fchem"), line(admitted=True), line(grants=[{}]),
            line(command=["formula", "balance"]), line(command=[]), line(claim_class="Estimated"),
            line(claim_class="Validated"), line(claim_class="Refused"), line(git_rev=[]),
            line(replay_handle={"argv": argv[:-1]}), line() + line(), line()[:-1], b"\xff\n",
            line(payload={"mass": float("nan")}), line().replace(b'"grants":', b'"grants": [], "grants":'),
        ):
            with self.assertRaises(ValueError):
                check(bad, argv, 0)
        archive = ROOT / "docs/delivery/FW-52/r003_lab_e2e.jsonl"
        for record in archive.read_bytes().splitlines(keepends=True):
            with self.assertRaisesRegex(ValueError, "provenance"):
                check(record, argv, 0)


if __name__ == "__main__":
    unittest.main()
