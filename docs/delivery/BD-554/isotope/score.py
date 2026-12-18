"""Offline reveal for the locked NIST WebBook index-zero gas spectra. Use private scratch."""
from hashlib import sha256
import json
from math import isfinite
from pathlib import Path
import re
from statistics import mean

HERE = Path(__file__).resolve().parent
CAS = {"formaldehyde": "50000", "acetaldehyde": "75070", "acetone": "67641", "butanone": "78933",
       "methyl_formate": "107313", "ethyl_formate": "109944", "methyl_acetate": "79209",
       "ethyl_acetate": "141786", "methyl_propionate": "554121", "dimethyl_carbonate": "616386"}
METHODS = ("harmonic", "corrected", "constant")


def verified(data, expected):
    if sha256(data).hexdigest() != expected:
        raise ValueError("Digest mismatch")
    return data


def packets(panel_digest):
    locked = {}
    for name, digest in [("panel.sha256", panel_digest),
                         ("isotope.sha256", "b8a109c028ac385479c1cdcc5ea88d4ae71c3b6f7fbd1400206336a8d3d756d7")]:
        for line in verified((HERE/name).read_bytes(), digest).decode().splitlines():
            expected, key = line.split("  ", 1)
            root = HERE.parents[3] if key.startswith("docs/") else Path.cwd()
            locked[key] = verified((root/key).read_bytes(), expected)
    return locked


def peak(raw, cas):
    header, series = raw.decode("latin1").split("##XYDATA=")
    fields = dict(re.findall(r"^##([^=\r\n]+)=([^\r\n]+)", header, re.M))
    if fields["CAS REGISTRY NO"].replace("-", "") != cas or not fields["STATE"].upper().startswith("GAS"):
        raise ValueError("Wrong identity or phase")
    xunit, yunit = fields["XUNITS"], fields["YUNITS"]
    if xunit not in ("MICROMETERS", "1/CM") or yunit not in ("ABSORBANCE", "TRANSMITTANCE"):
        raise ValueError("Unsupported units")
    if not series.startswith("(X++(Y..Y))") or float(fields["YFACTOR"]) <= 0:
        raise ValueError("Unsupported JCAMP encoding")
    n = int(fields["NPOINTS"])
    x0 = float(fields["FIRSTX"])
    dx = (float(fields["LASTX"]) - x0) / (n - 1)
    vals = []
    for line in series.split("##")[0].splitlines()[1:]:
        if not line.strip():
            continue
        numbers = [float(v) for v in re.sub(r"([+-])", r" \1", line).split()]
        if len(numbers) < 2 or not all(map(isfinite, numbers)):
            raise ValueError("Bad block")
        if abs(numbers[0] * float(fields["XFACTOR"]) - (x0 + len(vals)*dx)) > abs(dx)*0.51:
            raise ValueError("Block position mismatch")
        vals.extend(numbers[1:])
    if len(vals) != n:
        raise ValueError("Point count mismatch")
    region = []
    for i, y in enumerate(vals):
        x = x0 + i*dx
        wn = 10000/x if xunit == "MICROMETERS" else x
        if 1650 <= wn <= 1900:
            region.append((wn, y if yunit == "ABSORBANCE" else -y))
    maximum = max(y for x, y in region)
    return mean(x for x, y in region if y == maximum)


def stats(rows, method):
    errors = [row[method] - row["observed"] for row in rows]
    # Concordance among experimentally non-tied pairs. Tied predictions get half credit.
    pairs = [a[method]-b[method] for a in rows for b in rows if a["observed"] > b["observed"]]
    return dict(mae=mean(map(abs, errors)), bias=mean(errors), within40=sum(abs(e) <= 40 for e in errors),
                worst=max(map(abs, errors)), concordant=sum(p > 0 for p in pairs),
                tied=sum(p == 0 for p in pairs), pairs=len(pairs))


def evaluate(data):
    predictions = json.loads(data["blind/forecast.json"])
    if predictions.keys() != CAS.keys():
        raise ValueError("Incomplete panel")
    rows = []
    for name, cas in CAS.items():
        peak_cm = peak(data[f"quarantine/{name}.0.jdx"], cas)
        rows.append(dict(name=name, observed=peak_cm, **predictions[name]))
    if json.loads(data["blind/ethyl_acetate.0.json"]).get("retry") != "MMFF metric":
        raise ValueError("Expected documented ethyl acetate recovery")
    original = [row for row in rows if row["name"] != "ethyl_acetate"]
    first = {m: stats(original, m) for m in METHODS}
    scores = {m: stats(rows, m) for m in METHODS}
    for m in METHODS[:2]:
        # A failed trajectory counts as a miss out of ten. No invented residual for its absent peak.
        first[m]["missed_run"] = "ethyl_acetate"
        first[m]["passes"] = False
        s = scores[m]
        s["would_pass_after_retry"] = (s["mae"] <= 30 and s["within40"] >= 8
                                        and s["mae"] < scores["constant"]["mae"])
    return dict(rows=rows, original_complete_cases=first, scores=scores,
                excluding_formaldehyde={m: stats(rows[1:], m) for m in METHODS})


if __name__ == "__main__":
    import sys
    result = evaluate(packets(sys.argv[1]))
    print(json.dumps(result, indent=2, allow_nan=False))
