"""One section 56.0 record per case of a checker's own tests. The assertion stays in the test; this keeps what it found."""
from datetime import datetime, timezone
import json
import os
import time


class CaseLog:
    def __init__(self, variable, run, fw_bead, files):
        self.path = os.environ.get(variable)  # a file that does not exist yet
        self.run, self.fw_bead, self.files = run, fw_bead, files
        self.lines, self.clock = [], time.monotonic_ns()

    def note(self, case, expected, found, passed, **more):
        now = time.monotonic_ns()
        self.lines.append(dict(
            ts=datetime.now(timezone.utc).isoformat(timespec="microseconds"), outcome="PASS" if passed else "FAIL",
            elapsed_ms=(now - self.clock) // 1_000_000,
            detail=dict(fw_bead=self.fw_bead, case=case, expected=expected, found=found, load=os.getloadavg()[0], **more)))
        self.clock = now

    def write(self):
        if not self.path:
            return
        from fchem_e2e import file_digest, revision
        rev, inputs = revision(), {name: file_digest(path) for name, path in self.files.items()}
        with open(self.path, "x", encoding="utf-8") as stream:
            for line in self.lines:
                stream.write(json.dumps(dict(
                    line, run=f"{self.run}-{self.lines[0]['ts']}", bead="BD-107", journey=None, stage="oracle", crate="fchem-cli",
                    git_rev=rev, colour=None, grants=[], policy=None, inputs=inputs,
                    budget=dict(wall_s=3600, cores=8, rss_mib=16384), refusal=None), ensure_ascii=False) + "\n")
