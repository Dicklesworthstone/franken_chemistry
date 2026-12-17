#!/usr/bin/env python3
"""Pin or verify SHA-256 digests of the raw ThermoML downloads.

Usage: python3 -I verify_raw.py RAW_DIR PIN_FILE FILE...

If PIN_FILE does not exist, the digests of FILE... (names relative to RAW_DIR) are
recorded in it (first download). Otherwise every file must match its pinned digest;
any mismatch or missing file exits with status 1.
"""
import hashlib
import os
import sys


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main():
    raw_dir, pin_file, names = sys.argv[1], sys.argv[2], sys.argv[3:]
    if not os.path.exists(pin_file):
        with open(pin_file, "w", encoding="utf-8") as fh:
            for n in sorted(names):
                fh.write("%s  %s\n" % (sha256(os.path.join(raw_dir, n)), n))
        print("pinned %d raw digests in %s" % (len(names), pin_file))
        return 0
    pinned = {}
    with open(pin_file, "r", encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if line:
                d, n = line.split(None, 1)
                pinned[n.strip()] = d
    bad = 0
    for n in sorted(names):
        p = os.path.join(raw_dir, n)
        if n not in pinned:
            print("NOT PINNED: %s" % n)
            bad += 1
        elif not os.path.exists(p):
            print("MISSING: %s" % n)
            bad += 1
        elif sha256(p) != pinned[n]:
            print("DIGEST MISMATCH: %s" % n)
            bad += 1
    if bad:
        return 1
    print("verified %d raw digests against %s" % (len(names), pin_file))
    return 0


if __name__ == "__main__":
    sys.exit(main())
