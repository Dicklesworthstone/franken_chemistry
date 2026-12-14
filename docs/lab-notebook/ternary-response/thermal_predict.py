"""Calculate speed from controlled reference mixtures and target pure liquids."""
from hashlib import sha256
import json
from math import isclose
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Enable assertions")
kernel = runpy.run_path("acoustic_transfer.py")


def forecast(system):
    a, b = system["ids"]
    ref = system["ref"]
    state = kernel["LiquidResponse"](ref, system["pressure"], system["cards"][str(ref)],
                                     [dict(ids=[a, b], samples=system["samples"])],
                                     system["frequency"], "reduced")
    out = []
    for row in system["rows"]:
        assert set(row) == {"x", "t", "loc"}
        t = row["t"]
        cards = system["cards"][str(t)]
        x = {a: row["x"], b: 1-row["x"]}
        old = state.at_temperature(t, cards).estimate(x)
        new = kernel["transfer"](state, x, t, cards)
        assert isclose(old["rho"], new["estimates"]["rho"], rel_tol=1e-12)
        original = state.estimate(x)["c"]
        scale = new["target_volume_speed_m_s"]
        speeds = dict(compression=old["c"], ratio=new["estimates"]["c"], volume=scale,
                      offset=scale+(original-new["reference_volume_speed_m_s"]))
        if t == ref:
            assert speeds["ratio"] == speeds["compression"]
        out.append(dict(rho=new["estimates"]["rho"], speeds=speeds))
    return out


def predict(study):
    return dict(source_sha256=study["source_sha256"], systems=[forecast(p) for p in study["systems"]])


if __name__ == "__main__":
    raw = Path("inputs.json").read_bytes()
    studies = {s["doi"]: predict(s) for s in json.loads(raw)}
    with Path("forecasts.json").open("x") as fp:
        json.dump(dict(colour="Estimated", admitted=False, grants=[], studies=studies,
                       inputs_sha256=sha256(raw).hexdigest()), fp, sort_keys=True,
                  separators=(",", ":"), allow_nan=False)
