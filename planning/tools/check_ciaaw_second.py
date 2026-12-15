#!/usr/bin/env python3
"""Compare the atomic-weight pack with the clean-room second transcription (FW-58.01).

The pack (crates/fchem-elements/data/ciaaw-2024.tsv) and the second transcription
(crates/fchem-xcheck/data/ciaaw-2024-second.tsv + codata-2022-mu.tsv) were typed by different agents from the
same primary sources; the second one never saw the first. This script compares them field by field, as printed
digits (exact string equality, not numeric closeness): the element set, Z, interval ends, value digits and the
digits in the parentheses, footnote letters, and M_u with its standard uncertainty.

Exit 0 when they agree, 1 on any difference, 2 when a file cannot be parsed. With --log PATH it appends one
JSON-lines row in the repository's run-log shape.
"""

from __future__ import annotations

import argparse
import datetime
import json
import re
import subprocess
import sys
import time
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACK = ROOT / "crates/fchem-elements/data/ciaaw-2024.tsv"
SECOND = ROOT / "crates/fchem-xcheck/data/ciaaw-2024-second.tsv"
MU = ROOT / "crates/fchem-xcheck/data/codata-2022-mu.tsv"

INTERVAL = re.compile(r"^\[(\d+\.\d+), (\d+\.\d+)\]$")
VALUE = re.compile(r"^(\d+\.\d+)\((\d+)\)$")


class ParseError(Exception):
    pass


def rows(path: Path):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.strip() and not line.startswith("#"):
            yield number, line.split("\t")


def notes(text: str) -> tuple[str, ...]:
    return tuple(sorted(t for t in text.split() if t != "-"))


def read_pack(path: Path):
    elements, mu = {}, None
    for number, cells in rows(path):
        if cells[0] == "weight":
            if len(cells) != 5:
                raise ParseError(f"{path.name}:{number}: weight row has {len(cells)} cells")
            _, z, symbol, printed, foot = cells
            if m := INTERVAL.match(printed):
                entry = ("interval", m.group(1), m.group(2))
            elif m := VALUE.match(printed):
                entry = ("value", m.group(1), m.group(2))
            else:
                raise ParseError(f"{path.name}:{number}: unreadable weight {printed!r}")
            elements[symbol] = (int(z), *entry, notes(foot))
        elif cells[0] == "constant" and cells[1] == "M_u":
            if cells[2] != "g/mol":
                raise ParseError(f"{path.name}:{number}: M_u unit {cells[2]!r}")
            mu = (Decimal(cells[3]), Decimal(cells[4]))
    if mu is None:
        raise ParseError(f"{path.name}: no M_u constant row")
    return elements, mu


def read_second(path: Path, mu_path: Path):
    elements = {}
    for number, cells in rows(path):
        if cells[0] == "symbol":
            continue  # the column header
        if len(cells) != 13:
            raise ParseError(f"{path.name}:{number}: {len(cells)} cells, expected 13")
        symbol, z, kind, low, high, value, paren = cells[:7]
        foot = cells[11]
        if kind == "interval":
            entry = ("interval", low, high)
        elif kind == "value":
            entry = ("value", value, paren)
        else:
            raise ParseError(f"{path.name}:{number}: kind {kind!r}")
        elements[symbol] = (int(z), *entry, notes(foot))
    header, *data = [cells for _, cells in rows(mu_path)]
    if len(data) != 1:
        raise ParseError(f"{mu_path.name}: expected one data row")
    record = dict(zip(header, data[0]))
    if record.get("unit") != "kg mol^-1":
        raise ParseError(f"{mu_path.name}: unit {record.get('unit')!r}")
    # kg/mol -> g/mol is an exact shift of three decimal places.
    mu = (Decimal(record["value"]).scaleb(3), Decimal(record["standard_uncertainty"]).scaleb(3))
    return elements, mu


FIELDS = ("Z", "kind", "first", "second", "footnotes")


def compare(pack, second) -> list[str]:
    (pe, pmu), (se, smu) = pack, second
    out = [f"only in pack: {s}" for s in sorted(pe.keys() - se.keys())]
    out += [f"only in second: {s}" for s in sorted(se.keys() - pe.keys())]
    for symbol in sorted(pe.keys() & se.keys(), key=lambda s: pe[s][0]):
        for name, a, b in zip(FIELDS, pe[symbol], se[symbol]):
            if a != b:
                out.append(f"{symbol}.{name}: pack={a!r} second={b!r}")
    for name, a, b in zip(("M_u", "u(M_u)"), pmu, smu):
        if a != b:
            out.append(f"{name}: pack={a} g/mol second={b} g/mol")
    return out


def b3(path: Path) -> str:
    digest = subprocess.run(["b3sum", "--no-names", str(path)], capture_output=True, text=True, check=True)
    return "b3:" + digest.stdout.strip()


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--pack", type=Path, default=PACK)
    parser.add_argument("--second", type=Path, default=SECOND)
    parser.add_argument("--mu", type=Path, default=MU)
    parser.add_argument("--log", type=Path, help="append a run-log row to this JSON-lines file")
    args = parser.parse_args(argv)
    start = time.monotonic()
    try:
        pack, second = read_pack(args.pack), read_second(args.second, args.mu)
    except (OSError, ParseError, ValueError, KeyError) as error:
        print(f"check_ciaaw_second: {error}", file=sys.stderr)
        return 2
    differences = compare(pack, second)
    kinds = [e[1] for e in pack[0].values()]
    print(
        f"pack {len(pack[0])} elements ({kinds.count('interval')} interval, {kinds.count('value')} value), "
        f"second {len(second[0])}; M_u {pack[1][0]:f} ± {pack[1][1]:f} g/mol; {len(differences)} difference(s)"
    )
    for line in differences:
        print("  " + line)
    code = 1 if differences else 0
    if args.log:
        now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        rev = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
        row = {
            "bead": "BD-032",
            "budget": {"cores": 1, "rss_mib": 256, "wall_s": 60},
            "colour": None,
            "crate": None,
            "detail": {
                "command": "python3 -I planning/tools/check_ciaaw_second.py " + " ".join(argv),
                "differences": differences,
                "elements_pack": len(pack[0]),
                "elements_second": len(second[0]),
                "exit_code": code,
                "fw_bead": "FW-58.01",
            },
            "elapsed_ms": round((time.monotonic() - start) * 1000),
            "git_rev": rev,
            "grants": [],
            "inputs": {str(p.resolve().relative_to(ROOT)) if p.resolve().is_relative_to(ROOT) else str(p): b3(p)
                       for p in (args.pack, args.second, args.mu)},
            "journey": None,
            "outcome": "FAIL" if code else "PASS",
            "policy": None,
            "refusal": None,
            "run": f"ciaaw-second-diff-{now}",
            "stage": "FW-58.01/ciaaw-second-diff",
            "ts": now,
        }
        args.log.parent.mkdir(parents=True, exist_ok=True)
        with args.log.open("a", encoding="utf-8") as sink:
            sink.write(json.dumps(row, sort_keys=True, ensure_ascii=False) + "\n")
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
