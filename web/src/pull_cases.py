"""Only the final detachment distance changes in this synthetic dry-film series."""
from fractions import Fraction
from hashlib import sha256
import json
from pathlib import Path
import runpy

FW = Path(__file__).resolve().parents[2] / "docs/delivery/FW-82"
FILES = {
    "dry-strip.tack": "f5867b67432a49cf5fe8fa21e7f128896f6d0650f9d162ea036f1b1acf8e1257",
    "glass-step.toml": "287c369ba5cf06339050b11ec416537d1868d9e19b64c19ba19c8c937885b1c4",
    "instrument-shear.csv": "c50dccc2509a672f9270809f3e89b47538a974a14af1515fa8811090e3e1d308",
}
evaluate = runpy.run_path(str(FW / "soft_feel.py"))["evaluate"]


def example(name):
    raw = (FW / name).read_bytes()
    if sha256(raw).hexdigest() != FILES[name]:
        raise ValueError(f"Review the synthetic pull-off example after a change to {name}")
    return raw


def millijoules(value):
    scaled = 1000 * Fraction(value)
    if scaled.denominator != 1:
        raise ValueError("Keep exact work per area through the browser comparison")
    return int(scaled)


def cases():
    trace, scan, strip = map(example, FILES)
    rows = []
    for end_um in range(1200, 2401, 50):
        end_m = f"0.{end_um:06d}".rstrip("0")
        raw = trace.replace(b"sample=0.002,0\n", f"sample={end_m},0\n".encode())
        report = evaluate(scan, strip, ["283", "287"], ["2.9", "3.1"], probe=raw, work_max="20")
        p = report["probe"]
        if (report["origin"] != "synthetic" or report["claim_class"] != "Estimated" or
                report["admitted"] is not False or report["grants"] != [] or
                report["product_verdict"] != "Indeterminate" or p["origin"] != "synthetic-control" or
                p["peak_Pa"] != "30000" or p["peak_range_Pa"] != ["27000", "33000"] or
                report["both_trials"] != "inside" or report["shear"]["storage_MPa"] != ["3", "3"] or
                report["dsc"]["midpoint_K"] != ["8519/30", "8581/30"]):
            raise ValueError("Recheck the measured quantities and scope of the pull-off example")
        rows.append(dict(end_um=end_um, work_mJ_m2=millijoules(p["work_J_m2"]),
                         range_mJ_m2=list(map(millijoules, p["work_range_J_m2"])),
                         at_20=p["trial"]["relation"]))
    return dict(schema="fchem.pull-off.example.v1", origin="synthetic", claim_class="Estimated",
                admitted=False, grants=[], sources=FILES, trace=trace.decode(), rows=rows)


if __name__ == "__main__":
    print(json.dumps(cases(), separators=(",", ":")))
