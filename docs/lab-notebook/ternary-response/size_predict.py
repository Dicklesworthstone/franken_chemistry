"""Change only the reduced interpolation coordinate for the two-model comparison."""
from hashlib import sha256
import json
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Enable assertions")

PAPERS = ["10.1021/je0342825", "10.1016/j.jct.2013.08.021"]
MODES = ("reduced", "volume_reduced")


def forecast(system):
    kernel = runpy.run_path("acoustic_transfer.py")
    a, b = system["ids"]
    ref = system["ref"]
    states = {mode: kernel["LiquidResponse"](ref, system["pressure"], system["cards"][str(ref)],
              [dict(ids=[a, b], samples=system["samples"])], system["frequency"], mode) for mode in MODES}
    out = []
    for row in system["rows"]:
        assert set(row) == {"x", "t", "loc"}
        t = row["t"]
        x = {a: row["x"], b: 1-row["x"]}
        predictions = {}
        for mode, model in states.items():
            y = kernel["transfer"](model, x, t, system["cards"][str(t)])["estimates"]
            predictions[mode] = {k: y[k] for k in ("rho", "c")}
        out.append(predictions)
    return out


def predict(study):
    return dict(source_sha256=study["source_sha256"], systems=[forecast(s) for s in study["systems"]])


if __name__ == "__main__":
    raw = Path("inputs.json").read_bytes()
    studies = {d["doi"]: predict(d) for d in json.loads(raw)}
    assert list(studies) == PAPERS
    with Path("forecasts.json").open("x") as fp:
        json.dump(dict(colour="Estimated", admitted=False, grants=[], studies=studies,
                       inputs_sha256=sha256(raw).hexdigest()), fp, sort_keys=True,
                  separators=(",", ":"), allow_nan=False)
