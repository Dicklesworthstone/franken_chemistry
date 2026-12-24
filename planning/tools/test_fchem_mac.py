"""FW-76.12. The Mac build's own steps: packing a link, linking it here, and comparing answers. No worker and no cargo."""
from contextlib import redirect_stdout
import io
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fchem_mac as mac  # noqa: E402

ENVELOPE = ('{"admitted":false,"claim_class":"%s","command":["x"],"payload":{"n":1.25,"log":{"ts":"%s","elapsed_ms":%d}},'
            '"provenance":"annex:fchem","refusal":null,"replay_handle":{"argv":[]},"schema":"fchem.cli-envelope.v1"}\n')
RECORDED = ('{"args":["x"],"claim_class":"NoClaim","blake3":"0"}\n'
            '{"payload":{"n":1.25,"log":{"ts":"2026-12-22T00:00:00Z","elapsed_ms":7}},"refusal":null}\n')


class Mac(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.dir = Path(folder.name).resolve()

    def file(self, name, text="x"):
        path = self.dir / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return str(path)

    def packed(self, args):
        """Pack `args`, unpack the result, and return the folder with the recorded arguments."""
        archive, here = self.dir / "pack.tgz", self.dir / "here"
        mac.pack(args, archive)
        with tarfile.open(archive) as tar:
            tar.extractall(here, filter="data")
        return here, json.loads((here / "args.json").read_text(encoding="utf-8"))

    def test_every_input_of_the_link_travels_in_order(self):
        first, again = self.file("a/lib.rlib", "first"), self.file("b/lib.rlib", "second")
        spaced = self.file("with space/c.o", "third")
        listed = self.file("args", f"{again}\n-Wl,-force_load,{first}\n{spaced.replace(' ', chr(92) + ' ')}\n")
        out = str(self.dir / "program")
        here, shown = self.packed([first, "-isysroot", str(self.dir), "-L/worker/libs", f"@{listed}", "-lobjc", "-L", "/worker/std", "-o", out])
        self.assertEqual(shown, ["{HERE}/0000-lib.rlib", "-isysroot", str(self.dir), "-L/worker/libs", "{HERE}/0001-lib.rlib",
                                 "-Wl,-force_load,{HERE}/0000-lib.rlib", "{HERE}/0002-c.o", "-lobjc", "-L", "/worker/std", "-o", "{OUT}"])
        self.assertEqual([(here / name).read_text(encoding="utf-8") for name in ("0000-lib.rlib", "0001-lib.rlib", "0002-c.o")],
                         ["first", "second", "third"])
        self.assertTrue(os.access(out, os.X_OK))
        self.assertEqual(mac.link_arguments(shown, "/h", "/o"),
                         ["/h/0000-lib.rlib", "/h/0001-lib.rlib", "-Wl,-force_load,/h/0000-lib.rlib", "/h/0002-c.o", "-lobjc", "-o", "/o"])

    def test_a_link_that_needs_the_worker_is_refused(self):
        with self.assertRaisesRegex(ValueError, "from the worker"):
            mac.link_arguments(["-L", "/worker/libs", "/worker/missing.rlib"], "/h", "/o")
        with self.assertRaisesRegex(ValueError, "without -o"):
            mac.pack([self.file("a.o")], self.dir / "pack.tgz")

    @unittest.skipUnless(platform.system() == "Darwin", "needs Apple's cc")
    def test_a_packed_link_gives_a_program_that_runs(self):
        source = self.file("hello.c", '#include <stdio.h>\nint main(void) { puts("linked here"); return 0; }\n')
        built = self.dir / "worker/hello.o"
        built.parent.mkdir()
        subprocess.run(["cc", "-c", source, "-o", str(built)], check=True)
        archive, out = self.dir / "pack.tgz", self.dir / "hello"
        # As cargo calls it: by its path, with the variable set.
        env = os.environ | {mac.LINKING: str(archive)}
        subprocess.run([sys.executable, "-I", mac.__file__, str(built), "-L/worker", "-o", str(self.dir / "worker/hello")],
                       env=env, check=True)
        built.rename(built.with_name("gone.o"))
        here = self.dir / "here"
        here.mkdir()
        mac.link(archive, here, out)
        self.assertEqual(subprocess.run([out], capture_output=True, text=True, check=True).stdout, "linked here\n")

    def test_it_waits_for_a_worker_but_never_repeats_a_build(self):
        def tries(first, then="exit 0", record=""):
            count, log = self.dir / "count", self.dir / "log"
            count.write_text("", encoding="utf-8")
            wanted = f"exec --job --require-remote --result-dir mac_out --result-dest {self.dir}/results -- " \
                     "python3 -I planning/tools/fchem_mac.py --compile mac_out abc"
            rch = Path(self.file("bin/rch", f'#!/bin/sh\nif [ "$*" = "--json jobs recover {job} --timeout-secs 60" ]; then echo \'{record}\'; exit 0; fi\n'
                                 f'[ "$*" = "{wanted}" ] || exit 9\necho >> "{count}"\n'
                                 f'if [ $(wc -l < "{count}") -eq 1 ]; then {first}; else {then}; fi\n'))
            rch.chmod(0o755)
            path = f"{rch.parent}{os.pathsep}{os.environ['PATH']}"
            try:
                with redirect_stdout(io.StringIO()), patch.dict(os.environ, {"PATH": path}):
                    mac.on_a_worker(self.dir, self.dir / "results", "abc", log, pause=0, tries=3)
                ended = "built"
            except ValueError as error:
                ended = str(error)
            return len(count.read_text(encoding="utf-8")), ended
        job = "rchw-aa66397c-41ca-4058-8438-9aa538ce14b0"
        busy = "echo all workers at capacity; exit 1"
        self.assertEqual(tries("exit 0"), (1, "built"))
        self.assertEqual(tries(busy), (2, "built"))
        self.assertEqual(tries(busy, busy)[0], 3)
        for first in ("echo error: no such crate; exit 101", "echo Selected worker; " + busy):
            count, ended = tries(first)
            self.assertEqual(count, 1, first)
            self.assertIn("the build failed", ended)
        # A worker took it and did not start it. Only rch's record of the job allows another try.
        refused = f"echo Selected worker: w, local_wrapper_id: {job}; echo '{{\"started\":false}}'; exit 120"
        for ended, started, runs in (("true", "false", 2), ("true", "true", 1), ("false", "false", 1), ("true", "null", 1)):
            record = f'{{"data":{{"terminal_acknowledged":{ended},"command_started":{started}}}}}'
            self.assertEqual(tries(refused, record=record)[0], runs, record)
        self.assertEqual(tries(refused, record="no answer")[0], 1)
        count, ended = tries("echo [RCH] cancelled before remote admission; exit 130")
        self.assertEqual(count, 1)
        self.assertIn("cancelled before a worker took it", ended)
        self.assertNotIn("the build failed", ended)
        slow = "echo Selected worker; echo remote execution completion is unconfirmed; "
        for first, words in ((slow, "A run may take one hour"), (slow + "echo error: no such crate; ", "the build failed")):
            count, ended = tries(first + "exit 1")
            self.assertEqual(count, 1, first)
            self.assertIn(words, ended)

    def test_only_times_and_revisions_may_differ(self):
        def why(claim="NoClaim", ts="2027-01-01T00:00:00Z", ms=12345, **swaps):
            line = ENVELOPE % (claim, ts, ms)
            for old, new in swaps.values():
                self.assertEqual(line.count(old), 1)
                line = line.replace(old, new)
            return mac.difference(RECORDED, line)
        self.assertIsNone(why())
        self.assertIn("1.26", why(digit=("1.25", "1.26")))
        self.assertIn("claim class Estimated", why(claim="Estimated"))
        self.assertIn('"code"', why(refusal=('"refusal":null', '"refusal":{"code":"X"}')))
        self.assertIn("extra", why(field=('"n":1.25,', '"n":1.25,"extra":1,')))
        for line in ("", "not json", "[]", '{"claim_class":"NoClaim"}'):
            self.assertIn("no envelope", mac.difference(RECORDED, line))

    def test_one_changed_answer_fails_the_check(self):
        golden = self.dir / "tree/annex/fchem-cli/tests/golden"
        golden.mkdir(parents=True)
        with self.assertRaisesRegex(ValueError, "no recorded answers"):
            mac.check("unused", self.dir / "tree")
        for name in ("a", "b"):
            (golden / f"{name}.json").write_text(RECORDED, encoding="utf-8")
        program = Path(self.file("program", f"#!{sys.executable} -I\nimport sys\nassert sys.argv[1:] == ['x', '--format', 'json']\n"
                                 f"sys.stdout.write({ENVELOPE % ('NoClaim', 'now', 1)!r})\n"))
        program.chmod(0o755)
        said = io.StringIO()
        with redirect_stdout(said):
            self.assertEqual(mac.check(program, self.dir / "tree"), 0)
            (golden / "b.json").write_text(RECORDED.replace("1.25", "1.35"), encoding="utf-8")
            self.assertEqual(mac.check(program, self.dir / "tree"), 1)
        self.assertIn("DIFFERS b.json", said.getvalue())


if __name__ == "__main__":
    unittest.main()
