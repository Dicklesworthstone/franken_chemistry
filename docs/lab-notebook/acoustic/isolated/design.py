"""Freeze the secondary design choices using only the same masked inputs and forecasts."""
from pathlib import Path
import hashlib
import json
import runpy

if not __debug__:
    raise RuntimeError("Run with assertions enabled")
data = json.loads(Path("inputs/pure.json").read_bytes())
raw = Path("predictions.json").read_bytes()
f = json.loads(raw)
assert hashlib.sha256(Path("inputs/pure.json").read_bytes()).hexdigest() == f["inputs_sha256"]
rows = {d["doi"]: d["rows"] for d in data}
pool = runpy.run_path("predict.py")["search"](data, f["rows"])


def common(pair):
    a, b = ({c["identity"] for c in rows[d][i]["cards"]} for d, i in pair["fast_slow"][0])
    return bool(a & b)


if __name__ == "__main__":
    single = [v for v in pool if len(v["fast_slow"]) == 1]
    assert len(single) == 9975 and len(pool)-len(single) == 513
    subsets = {"margin": [v for v in single if v["worst_index"] <= .0001],
               "shared": [v for v in single if v["worst_index"] <= .001 and common(v)]}
    secondary = {k: dict(candidates=len(v), best=max(v, key=lambda p: (p["least_speed"], -p["worst_index"])))
                 for k, v in subsets.items()}
    print(secondary)
    with Path("secondary.json").open("x") as fp:
        json.dump(dict(colour="Estimated", admitted=False, grants=[], design=secondary,
                       forecast_sha256=hashlib.sha256(raw).hexdigest()), fp, sort_keys=True, allow_nan=False)
