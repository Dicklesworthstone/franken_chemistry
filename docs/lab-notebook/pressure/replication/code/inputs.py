#!/usr/bin/env python3
"""Write OUT_DIR/inputs.json: SHA-256 of every raw file and every file in code/, plus the Python version.

Usage: python3 -I inputs.py RAW_DIR CODE_DIR OUT_DIR
"""
import hashlib
import json
import os
import platform
import sys


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def listing(d):
    out = {}
    for root, dirs, files in os.walk(d):
        dirs[:] = sorted(x for x in dirs if x != "__pycache__")
        for f in sorted(files):
            p = os.path.join(root, f)
            out[os.path.relpath(p, d)] = sha256(p)
    return dict(sorted(out.items()))


def main():
    raw_dir, code_dir, out_dir = sys.argv[1:4]
    doc = {
        "python_version": sys.version,
        "python_implementation": platform.python_implementation(),
        "python_executable_flags": {"isolated": bool(sys.flags.isolated)},
        "platform": platform.platform(),
        "raw_sha256": listing(raw_dir),
        "code_sha256": listing(code_dir),
    }
    with open(os.path.join(out_dir, "inputs.json"), "w", encoding="utf-8") as fh:
        json.dump(doc, fh, indent=1)
        fh.write("\n")


if __name__ == "__main__":
    main()
