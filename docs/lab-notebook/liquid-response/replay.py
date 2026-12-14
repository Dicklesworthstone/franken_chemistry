"""Rebuild locked estimates and scores, including the retrospective, in a fresh private SSD directory."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

BOOK = Path(__file__).resolve().parent
OLD = BOOK.parent/"acoustic"
REF = BOOK.parents[1]/"delivery"/"BD-554"


def put(dest, data):
    with dest.open("xb") as fp:
        fp.write(data)


def replay(raw):
    root = Path(tempfile.mkdtemp(dir=Path(os.environ["BUILD_SSD"])/"scratch", prefix="fchem-response."))
    print(root, flush=True)
    for directory in ("quarantine", "isolated", "sparse", "stress", "prior"):
        (root/directory).mkdir()

    def execute(*args, directory="."):
        subprocess.run([sys.executable, "-IB", *args], cwd=root/directory, check=True,
                       env=dict(os.environ, TMPDIR=str(root)), stdout=subprocess.DEVNULL)

    def compare(name, archived=None):
        if (root/name).read_bytes() != (BOOK/(archived or name)).read_bytes():
            raise ValueError(f"Drift in {name}")

    for src in BOOK.iterdir():
        if src.suffix in (".sha256", ".md", ".py") and src.is_file():
            put(root/src.name, src.read_bytes())
    for d in ("isolated", "sparse", "stress"):
        for src in ("mixing.py", "liquidus.py", "liquid_response.py"):
            original = REF
            if src == "liquid_response.py":
                original = BOOK/"original" if d == "isolated" else BOOK/"original/reduced"
            put(root/d/src, (original/src).read_bytes())
    put(root/"isolated/forecast.py", (BOOK/"forecast.py").read_bytes())
    put(root/"sparse/sparse_forecast.py", (BOOK/"sparse_forecast.py").read_bytes())
    for filename in ("metadata.py", "split.py", "transfer_mask.py"):
        put(root/filename, (OLD/filename).read_bytes())
    for filename in ("redesign.json", "audit.json", "frozen.sha256", "transfer.sha256"):
        put(root/"prior"/filename, (OLD/filename).read_bytes())

    sources = {}
    for name in ("forecast.json", "sparse_forecasts.json", "stress_forecasts.json"):
        studies = json.loads((BOOK/name).read_bytes())["studies"]
        sources.update({k: v["source_sha256"] for k, v in studies.items()})
    sources.update(json.loads((OLD/"isolated/predictions.json").read_bytes())["sources"])
    transfer = json.loads((OLD/"isolated/transfer_predictions.json").read_bytes())["studies"]
    sources.update({k: v["sha256"] for k, v in transfer.items()})
    if len(sources) != 23:
        raise ValueError("Unexpected source count")
    if raw is None:
        execute("metadata.py", *sources)
    for doi, h in sources.items():
        filename = doi.split("/")[-1]+".json"
        path = root/"quarantine"/filename
        if raw is not None:
            put(path, (raw/filename).read_bytes())
        if not path.is_file() or sha256(path.read_bytes()).hexdigest() != h:
            raise ValueError(f"Missing or changed source for {doi}")
    print("All 23 source hashes match", flush=True)
    execute("mask.py")
    execute("sparse_mask.py")
    execute("curvature.py", "mask")
    execute("forecast.py", directory="isolated")
    execute("sparse_forecast.py", directory="sparse")
    execute("../curvature.py", "forecast", directory="stress")
    for d, name in (("isolated", "forecast.json"), ("sparse", "sparse_forecasts.json"),
                    ("stress", "stress_forecasts.json")):
        compare(d+"/forecast.json", name)
    print("Three stripped-input checks and three byte-identical forecasts", flush=True)
    execute("score.py")
    execute("sparse_score.py")
    execute("sparse_score.py", "stress")
    for name in ("scores.json", "sparse_scores.json", "stress_scores.json"):
        compare(name)
    print("Three manifest and score checks passed", flush=True)

    # Verify the live default still reproduces the first experiment after adding sparse curves.
    current = root/"current"
    current.mkdir()
    for name in ("mixing.py", "liquidus.py", "liquid_response.py"):
        put(current/name, (REF/name).read_bytes())
    for name in ("forecast.py", "controls.json"):
        put(current/name, (root/"isolated"/name).read_bytes())
    execute("forecast.py", directory="current")
    compare("current/forecast.json", "forecast.json")
    print("Current model reproduces all original ternary predictions", flush=True)

    # The previous splitters write to isolated/inputs. Regenerate those two masked inputs here.
    (root/"isolated/inputs").mkdir()
    execute("split.py")
    execute("transfer_mask.py")
    for name in ("pure.json", "transfer.json"):
        put(root/"prior"/name, (root/"isolated/inputs"/name).read_bytes())
    execute("revisit.py")
    compare("revisit.json")
    print("Previous-system scores and inverse test reproduced")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, help="directory of private ThermoML JSONs, default fetch from NIST")
    replay(parser.parse_args().raw)
