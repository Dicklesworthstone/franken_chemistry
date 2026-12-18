"""Run in the calculation folder. No access to reference spectra is required."""
import json
from math import isclose, sqrt
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import modes


def read(name):
    return json.loads(Path(name).read_bytes())


def calculate():
    forecasts = {}
    for name in modes.PANEL:
        record = read(name + ".0.json")
        corr = read(name + ".correction.json")
        if record["name"] != name or record["start_rank"] != 0 or record["gradient"] > 5e-5:
            raise ValueError(name)
        parent = modes.spectrum(record)
        (carbon, _), = parent["bonds"]
        raw, = parent["frequencies"]
        heavy, = modes.spectrum(record, label=carbon)["frequencies"]
        if abs(raw - corr["harmonic"]) > 1e-6 or abs(raw + corr["correction"] - corr["corrected"]) > 1e-6:
            raise ValueError("Mismatched correction " + name)
        reduced = lambda mass: mass * modes.MASS["O"] / (mass + modes.MASS["O"])
        null = raw * (1 - sqrt(reduced(12.0) / reduced(modes.C13)))
        forecasts[name] = dict(harmonic=raw, corrected=corr["corrected"], constant=1750.0,
                               minimum=parent["minimum"], shift=raw-heavy, diatomic=null,
                               curvature_ratio=corr.get("curvature_ratio"))
    early = read("shift.json")
    for k in ("shift", "diatomic"):
        if not isclose(early[k], forecasts["formaldehyde"][k], abs_tol=1e-7):
            raise ValueError("Earlier isotope lock disagrees")
    return forecasts


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    print(json.dumps(calculate(), sort_keys=True, allow_nan=False, indent=2))
