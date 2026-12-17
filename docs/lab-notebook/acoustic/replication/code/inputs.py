"""Write inputs.json: SHA-256 of every raw file and every file under code/, plus the Python version.

Usage: python3 -I inputs.py WORK_DIR OUT_FILE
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


def tree(root, base):
    out = {}
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d != "__pycache__")
        for f in sorted(filenames):
            p = os.path.join(dirpath, f)
            out[os.path.relpath(p, base)] = sha256(p)
    return out


def main():
    work, out_file = sys.argv[1], sys.argv[2]
    doc = {
        "python_version": sys.version,
        "python_implementation": platform.python_implementation(),
        "python_executable": sys.executable,
        "python_flags_isolated": bool(sys.flags.isolated),
        "platform": platform.platform(),
        "raw": tree(os.path.join(work, "raw"), work),
        "code": tree(os.path.join(work, "code"), work),
    }
    with open(out_file, "w", encoding="utf-8") as fh:
        json.dump(doc, fh, indent=1, sort_keys=True)
        fh.write("\n")


if __name__ == "__main__":
    main()
