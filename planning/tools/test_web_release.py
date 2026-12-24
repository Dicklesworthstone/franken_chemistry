"""Remove one gate at a time. No test starts Wrangler or requires credentials."""
from copy import deepcopy
import json
from pathlib import Path
from subprocess import CompletedProcess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from web_release import WEB, check_engine_fresh, merge_site, required_checks, upload_command

REV = "a" * 40
SITE = "b3:" + "b" * 64


def fixture():
    names = sorted(required_checks())
    rows = {}

    def add(stage, **fields):
        rows[stage] = dict(stage=stage, git_rev=REV, outcome="PASS", run="one", **fields)

    add("ci/merge/registry")
    add("ci/merge/config")
    add("ci/merge/arms/xtask")
    for name in names:
        add(f"ci/registry/{name}", lane="merge")
        add(f"ci/{name}", arms={"planted": [1, 1], "honest": [1, 1]})
        for direction in ("planted", "honest"):
            add(f"ci/{name}/fixture::test/{direction}", libtest="ok")
    add("FW-68.01/web-gates", detail=dict(
        caught=4, expected=4, exit_code=0, site_digest=SITE,
        exit_codes=dict(baseline=0, claims=1, language=1, priority=1, module=1)))
    add("ci/lane/merge", partial=False, failed=[], unavailable=[], checks=names)
    return rows


def verify(rows):
    return merge_site(map(json.dumps, rows.values()), REV)


class Release(unittest.TestCase):
    def test_every_missing_or_failed_stage_stops_release(self):
        rows = fixture()
        self.assertEqual(verify(rows), SITE)
        for stage in list(rows):
            with self.subTest(stage=stage):
                missing = rows.copy()
                missing.pop(stage)
                with self.assertRaises((KeyError, ValueError)):
                    verify(missing)
                with self.assertRaises(ValueError):
                    verify(rows | {stage: rows[stage] | {"outcome": "FAIL"}})
        for name in required_checks():
            with self.subTest(removed=name):
                reduced = deepcopy(rows)
                reduced["ci/lane/merge"]["checks"].remove(name)
                with self.assertRaises(ValueError):
                    verify(reduced)

    def test_missing_mutation_or_wrong_exit_cannot_pass(self):
        for name in ("baseline", "claims", "language", "priority", "module"):
            rows = fixture()
            codes = rows["FW-68.01/web-gates"]["detail"]["exit_codes"]
            codes.pop(name)
            with self.assertRaises(ValueError):
                verify(rows)
            codes[name] = 1 if name == "baseline" else 0
            with self.assertRaises(ValueError):
                verify(rows)

    def test_mixed_partial_stale_and_duplicate_evidence_stops_release(self):
        rows = fixture()
        for key, value in (("partial", True), ("failed", ["loc"]), ("unavailable", ["loc"]),
                           ("run", "other"), ("git_rev", "c" * 40)):
            with self.assertRaises(ValueError):
                verify(rows | {"ci/lane/merge": rows["ci/lane/merge"] | {key: value}})
        with self.assertRaises(ValueError):
            verify(rows | {"extra": rows["ci/web-gates"]})
        with self.assertRaises(ValueError):
            merge_site(['{"stage":"old","stage":"new"}'], REV)

    def test_only_a_complete_matching_publication_can_produce_the_upload_command(self):
        scripts = json.loads((WEB / "package.json").read_text())["scripts"]
        self.assertEqual(scripts["deploy"], "python3 -IB ../planning/tools/web_release.py --deploy")
        self.assertIn("FCHEM_PUBLICATION=1 bun run build && bun run test:gates", scripts["build:release"])
        lines = ["FW-68.02 publication build complete",
                 "Checked 1 internal references and the exact Markdown download.",
                 f"FW-68.01 checked site {SITE}"]

        def command(parts, status=0, site=SITE):
            result = CompletedProcess([], status, "\n".join(parts))
            return upload_command(verify(fixture()), result, site)

        self.assertEqual(command(lines), ["wrangler", "deploy"])
        for line in lines:
            with self.assertRaises(ValueError):
                command([item for item in lines if item != line])
            with self.assertRaises(ValueError):
                command(lines + [line])
        with self.assertRaises(ValueError):
            command(lines, status=1)
        with self.assertRaises(ValueError):
            command(lines, site="b3:" + "d" * 64)

    def test_stale_pinned_engine_stops_deploy_and_fresh_engine_passes(self):
        root = WEB.parent / "release inputs"
        commands = []

        def run(args, **options):
            self.assertEqual(options["cwd"], WEB)
            commands.append(args)
            return CompletedProcess(args, 0, "", "")

        check_engine_fresh(root, runner=run)
        self.assertEqual(commands, [["bun", "src/engine-pin.ts", "--require-fresh-source", "--root", str(root)]])

        for reason in ("engine lags the Rust sources", "engine is missing", "conflicting pins"):
            with self.subTest(reason=reason):
                def refused(args, **options):
                    return CompletedProcess(args, 1, "", reason)

                with self.assertRaisesRegex(ValueError, reason):
                    check_engine_fresh(root, runner=refused)


if __name__ == "__main__":
    unittest.main()
