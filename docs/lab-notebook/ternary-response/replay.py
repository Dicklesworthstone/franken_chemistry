"""Reconstruct three forecasts and compare all predictions and scores byte for byte."""
from argparse import ArgumentParser
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BOOK = Path(__file__).resolve().parent
OLD = BOOK.parent/"liquid-response"
REF = BOOK.parents[1]/"delivery"/"BD-554"


def replay(raw=None):
    root = Path(tempfile.mkdtemp(dir=Path(os.environ["BUILD_SSD"])/"scratch", prefix="fchem-mixtures."))
    print(root, flush=True)
    for directory in ("quarantine", "isolated", "thermal", "size", "live_ternary", "live_thermal"):
        (root/directory).mkdir()

    def put(path, source):
        with (root/path).open("xb") as fp:
            fp.write(source.read_bytes())

    def run(*args, cwd="."):
        subprocess.run([sys.executable, "-IB", *args], cwd=root/cwd, check=True,
                       env=dict(os.environ, TMPDIR=str(root)), stdout=subprocess.DEVNULL)

    def compare(result, archive):
        if (root/result).read_bytes() != (BOOK/archive).read_bytes():
            raise ValueError(f"Drift in {result}")

    for source in BOOK.iterdir():
        if source.is_file() and source.suffix in (".py", ".md", ".sha256"):
            put(source.name, source)
    put("mask.py", OLD/"mask.py")
    put("metadata.py", BOOK.parent/"acoustic"/"metadata.py")
    put("previous.json", OLD/"forecast.json")
    for directory in (".", "isolated", "thermal", "size", "live_ternary", "live_thermal"):
        for name in ("mixing.py", "liquidus.py", "liquid_response.py"):
            location = REF
            if name == "liquid_response.py" and directory in (".", "isolated", "thermal"):
                location = OLD/"original/reduced"
            put(Path(directory)/name, location/name)
    for directory in ("isolated", "live_ternary"):
        put(directory+"/ternary_response.py", REF/"ternary_response.py")
        put(directory+"/predict.py", BOOK/"predict.py")
    for directory in ("thermal", "live_thermal", "size"):
        put(directory+"/acoustic_transfer.py", REF/"acoustic_transfer.py")
        script = "size_predict.py" if directory == "size" else "thermal_predict.py"
        put(directory+"/"+script, BOOK/script)

    sources = {}
    for source in [OLD/"forecast.json", BOOK/"forecasts.json", BOOK/"thermal_forecasts.json",
                   BOOK/"size_forecasts.json"]:
        for doi, result in json.loads(source.read_bytes())["studies"].items():
            sources[doi] = result["source_sha256"]
    exposed = json.loads((BOOK/"thermal_scores.json").read_bytes())["previously_exposed"]
    sources["10.1016/j.jct.2018.08.029"] = exposed["source_sha256"]
    if len(sources) != 19:
        raise ValueError("Unexpected source count")
    if raw is None:
        run("metadata.py", *sources)
    for doi, digest in sources.items():
        filename = doi.split("/")[-1]+".json"
        path = root/"quarantine"/filename
        if raw is not None:
            put(path, raw/filename)
        if not path.is_file() or sha256(path.read_bytes()).hexdigest() != digest:
            raise ValueError(f"Missing or changed source for {doi}")
    print("All 19 source hashes match", flush=True)

    for directory, prefix in (("isolated", ""), ("thermal", "thermal_"), ("size", "size_")):
        run(prefix+"intake.py")
        run(prefix+"predict.py", cwd=directory)
        compare(directory+"/forecasts.json", prefix+"forecasts.json")
        run(prefix+"score.py")
        compare(prefix+"scores.json", prefix+"scores.json")
        print(directory, "stripped inputs, manifest, forecasts and scores match", flush=True)
    run("retrospective.py")
    compare("retrospective.json", "retrospective.json")
    for old, live, prefix in (("isolated", "live_ternary", ""), ("thermal", "live_thermal", "thermal_")):
        put(live+"/inputs.json", root/old/"inputs.json")
        run(prefix+"predict.py", cwd=live)
        compare(live+"/forecasts.json", prefix+"forecasts.json")
    print("Earlier failures reproduced. Live code reproduces both pre-extension forecasts.")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, help="existing directory of ThermoML JSONs, default fetch from NIST")
    replay(parser.parse_args().raw)
