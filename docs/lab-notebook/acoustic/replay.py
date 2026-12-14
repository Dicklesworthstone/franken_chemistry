"""Replay the three completed trials in fresh SSD scratch. No credentials or private legacy inputs."""
import argparse
import ast
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BOOK = Path(__file__).resolve().parent
REF = BOOK.parents[1]/"delivery"/"BD-554"


def put(path, data):
    with path.open("xb") as f:
        f.write(data)


def run(raw):
    base = Path(os.environ["BUILD_SSD"])/"scratch"
    root = Path(tempfile.mkdtemp(dir=base, prefix="fchem-acoustic."))
    print(root, flush=True)
    isolated = root/"isolated"
    (isolated/"src").mkdir(parents=True)
    (isolated/"inputs").mkdir()
    (root/"quarantine").mkdir()

    def execute(program, *args):
        path = root/program
        subprocess.run([sys.executable, "-IB", path.name, *args], cwd=path.parent, check=True,
                       env=dict(os.environ, TMPDIR=str(root)), stdout=subprocess.DEVNULL)

    for suffix in ("*.sha256", "*.py", "isolated/*.py", "*.md"):
        for src in BOOK.glob(suffix):
            put(root/src.relative_to(BOOK), src.read_bytes())
    hashes = {}
    for file in ("frozen.sha256", "transfer.sha256", "ternary.sha256"):
        for line in (root/file).read_text().splitlines():
            h, name = line.split()
            hashes[name] = h

    def checked(name, source):
        data = source.read_bytes()
        if hashlib.sha256(data).hexdigest() != hashes[name]:
            raise ValueError(f"Frozen dependency changed: {name}")
        return data

    for file in ("liquidus.py", "mixing.py"):
        name = "isolated/src/"+file
        put(root/name, checked(name, REF/file))
    # Use the exact reviewed optics function. The rest of transfer.py imports unrelated private VLE files.
    code = checked("isolated/transfer.py", BOOK.parent/"surface"/"transfer.py").decode()
    func, = [n for n in ast.parse(code).body if isinstance(n, ast.FunctionDef) and n.name == "optics"]
    put(isolated/"transfer.py", ("from math import sqrt, fsum\n"+ast.get_source_segment(code, func)+"\n").encode())
    initial = json.loads((BOOK/"isolated/predictions.json").read_bytes())["sources"]
    second = json.loads((BOOK/"isolated/transfer_predictions.json").read_bytes())["studies"]
    third = json.loads((BOOK/"isolated/ternary_predictions.json").read_bytes())
    sources = initial | {k: v["sha256"] for k, v in second.items()} | {third["doi"]: third["source_sha256"]}
    if raw is None:
        execute("metadata.py", *sources)
    for doi, digest in sources.items():
        filename = doi.split("/")[-1]+".json"
        local = root/"quarantine"/filename
        if raw is not None:
            put(local, (raw/filename).read_bytes())
        if not local.is_file() or hashlib.sha256(local.read_bytes()).hexdigest() != digest:
            raise ValueError(f"Missing or changed source for {doi}")
    print(f"{len(sources)} source hashes match", flush=True)
    for script in ("split", "transfer_mask", "ternary_mask"):
        execute(script+".py")
    for name in ("pure", "transfer", "ternary"):
        path = f"isolated/inputs/{name}.json"
        checked(path, root/path)
    for name in ("predict", "design", "transfer_predict", "bridge", "ternary"):
        execute("isolated/"+name+".py")
    for name in ("predictions", "secondary", "transfer_predictions", "bridge", "ternary_predictions"):
        path = f"isolated/{name}.json"
        checked(path, root/path)
        checked(path, BOOK/path)
    print("3 masked inputs and 5 frozen forecast files match", flush=True)
    execute("mask_test.py")
    print("All masked inputs unchanged with withheld property fields removed. Wrong digest rejected.")
    for name in ("score", "audit", "transfer_score", "ternary_score", "redesign", "timing"):
        execute(name+".py")
    for name in ("scores", "audit", "transfer_scores", "ternary_scores", "redesign", "timing"):
        if (BOOK/(name+".json")).read_bytes() != (root/(name+".json")).read_bytes():
            raise ValueError(f"Result changed: {name}")
    print("6 result files match byte for byte")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, help="private directory of original ThermoML JSONs (default fetch from NIST)")
    run(parser.parse_args().raw)
