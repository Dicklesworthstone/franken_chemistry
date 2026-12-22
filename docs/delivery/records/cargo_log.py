"""Which test binary printed what, in the log of one `cargo test -p <package>` run on a worker.

Cargo announces a binary on stderr and the binary reports on stdout. A worker's log joins the two streams, so an
announcement can come long before or after its report. Within each stream the order holds. So the n-th announcement
belongs to the n-th report, and a log in which the two do not pair up is refused: a binary that died without a report,
or a failed test that printed the report of a child, would shift every later one.
"""
from __future__ import annotations

import re

# target/debug/deps/<name>-<hash>, or <build dir>/debug/build/<package>/<hash>/out/<name>-<hash>
START = re.compile(r"^\s+(?:Running (?:unittests )?\S+ \((?:\S*/)?(\w+)-[0-9a-f]{16}\)|Doc-tests (\S+))\s*$", re.M)
RESULT = re.compile(r"^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)


def runs(log: str) -> list[tuple[str, str]]:
    """(test binary, its report) in the order they ran. Documentation tests come last and are left out."""
    log = re.sub(r"\x1b\[[0-9;]*m", "", log)
    starts = [m[1] for m in START.finditer(log)]  # None for documentation tests
    reports = re.split(r"^running \d+ tests?$", log, flags=re.M)[1:]
    names = [n for n in starts if n]
    docs = len(starts) - len(names)
    if None in starts[:len(names)]:
        raise ValueError("the log holds more than one `cargo test` run")
    # One package's documentation tests can print two reports: merged ones and standalone ones.
    if len(reports) != len(names) and not (docs and len(reports) > len(names)):
        raise ValueError(f"{len(names)} test binaries started, but there are {len(reports)} reports")
    out = list(zip(names, reports))
    if odd := [n for n, text in out if len(RESULT.findall(text)) != 1]:
        raise ValueError(f"no single result for {odd[0]}")
    return out


def counts(report: str) -> tuple[str, int, int, int]:
    """Result word, passed, failed, ignored."""
    m = RESULT.search(report)
    return m[1], int(m[2]), int(m[3]), int(m[4])
