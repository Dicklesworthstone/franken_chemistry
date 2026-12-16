"""Verify the FW-65.01 input bytes offline without invoking any identity code."""

import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
REV = "79b3e959a4e5b25add579ebd8185100a1704b545"
GRAPH = "crates/fchem-molgraph"
FIELDS = ["CID", "SMILES", "InChIKey"]
SIZE = 4096


def require(ok, message):
    if not ok:
        raise ValueError(message)


def digest(data):
    return subprocess.check_output(["b3sum", "--no-names"], input=data, timeout=15).decode().strip()


def sealed(name):
    lines = (HERE / "SEAL.md").read_text(encoding="utf-8").splitlines()
    hashes = [line.split()[0] for line in lines if re.fullmatch(r"[0-9a-f]{64}  " + re.escape(name), line)]
    require(len(hashes) == 1, f"missing or ambiguous seal for {name}")
    return hashes[0]


def verify(data, expected):
    require(digest(data) == expected, "corpus BLAKE3 mismatch")


def candidate(index):
    value = hashlib.sha256(f"fchem-fw65-v1/{index}".encode("ascii")).digest()
    return str(1 + int.from_bytes(value[:8], "big") % 50_000_000)


def check_table(data):
    header, *lines = data.decode("ascii").splitlines()
    require(header == "\t".join(FIELDS) and len(lines) == SIZE, "unexpected header or size")
    rows = [line.split("\t") for line in lines]
    # The archived run exhausted no candidates and skipped none. Check every position.
    require([row[0] for row in rows] == [candidate(i) for i in range(SIZE)], "CID order mismatch")
    for i, (cid, smiles, key) in enumerate(rows):
        require(smiles and not re.search(r"\s", smiles), f"bad SMILES field at index {i}")
        require(re.fullmatch(r"[A-Z]{14}-[A-Z]{10}-[A-Z]", key), f"bad key at index {i}")
    for field, values in zip(FIELDS, zip(*rows, strict=True), strict=True):
        require(len(set(values)) == SIZE, f"duplicate {field}")
    return rows


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, timeout=30)


def source_table(data, cids):
    fields, *rows = csv.reader(io.StringIO(data.decode("ascii")), strict=True)
    require(fields == FIELDS, "unexpected source schema")
    by_id = {cid: (smiles, key) for cid, smiles, key in rows}
    require(len(rows) == len(by_id) == len(cids) and set(by_id) == set(cids), "source CID mismatch")
    return [[cid, *by_id[cid]] for cid in cids]


def compare_source(directory, rows):
    offsets = range(0, SIZE, 128)
    discovery = (directory / "discovery.csv").read_bytes()
    blocks = [(directory / f"{i}.csv").read_bytes() for i in offsets]
    require(digest(discovery + b"".join(blocks)) == sealed("source-csv-concatenation"), "source BLAKE3 mismatch")

    fixture = git("show", f"{REV}:{GRAPH}/tests/fixtures/pubchem_nih_smoke.tsv")
    smoke = [line.split("\t") for line in fixture.decode("ascii").splitlines()[1:]]
    known = source_table(discovery, [cid for cid, _ in smoke])
    require(len(known) == 20 and [r[:2] for r in known] == smoke, "discovery fixture changed")
    for field, old, new in zip(FIELDS, zip(*known), zip(*rows), strict=True):
        require(set(old).isdisjoint(new), f"discovery {field} overlap")

    for start, block in zip(offsets, blocks, strict=True):
        cids = [candidate(i) for i in range(start, start + 128)]
        require(source_table(block, cids) == rows[start:start + 128], f"source mismatch at block {start}")
    paths = git("ls-tree", "-r", "--name-only", REV, "--", GRAPH).decode().splitlines()
    require(paths, "missing exclusion tree")
    blobs = b"\0".join(git("show", f"{REV}:{path}") for path in paths)
    require(all(s.encode("ascii") not in blobs for _, s, _ in rows), "prior spelling in graph sources")
    return {"source_rows": len(rows), "discovery_rows": len(known), "excluded_blobs": len(paths)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, help="original directory of PubChem CSV blocks for source replay")
    args = parser.parse_args()
    data = (HERE / "pubchem.tsv").read_bytes()
    expected = sealed("pubchem.tsv")
    verify(data, expected)
    rows = check_table(data)

    # Alter only a letter of the last key. Its shape and the file length survive.
    changed = data[:-2] + (b"A" if data[-2:-1] != b"A" else b"B") + data[-1:]
    try:
        verify(changed, expected)
    except ValueError as error:
        if str(error) != "corpus BLAKE3 mismatch":
            raise
    else:
        raise ValueError("changed bytes accepted")
    extra = compare_source(args.raw, rows) if args.raw else {}
    print(json.dumps({"rows": len(rows), "blake3": expected, "tamper_refused": True, **extra}))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError, csv.Error) as exc:
        sys.exit(f"FW-65.01 seal check failed: {exc}")
