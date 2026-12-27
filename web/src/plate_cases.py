"""Replay only the fixed synthetic foam pair under a changed wet reading and calibration."""
from hashlib import sha256
import json
from pathlib import Path
import runpy

FW = Path(__file__).resolve().parents[2] / "docs/delivery/FW-82"
SAMPLE = "fbe612ef649aca11d52493fe57dcfcd851bcb711029cbcec4ba178ccb34e2447"
read_pair = runpy.run_path(str(FW / "breathe.py"))["analyze"]


def cases(raw):
    if sha256(raw).hexdigest() != SAMPLE:
        raise ValueError("Recheck the synthetic foam pair before changing the plate example")
    doc = json.loads(raw)
    settings = []
    for blank, gain in ((["100", "100"], ["1", "1"]), (["50", "100"], ["0.8", "1.2"])):
        doc["plate"].update(wet_blank_W_m2=blank, wet_gain=gain)
        rows = []
        for indicated in range(20, 81):
            doc["candidate"]["wet_W_m2"] = [str(indicated)]*2
            result = read_pair(json.dumps(doc).encode())
            if (result["origin"] != "synthetic" or result["claim_class"] != "Estimated" or
                    result["admitted"] or result["grants"] or result["product_verdict"] != "Indeterminate"):
                raise ValueError("Recheck the scope of the plate comparison")
            a, b = (result["samples"][role]["readings"] for role in ("reference", "candidate"))
            change = result["candidate_minus_reference"]
            if any(change[k] != (v, v) for k, v in (("touch_K", -2), ("front_J_m2", 130))):
                raise ValueError("Recheck the two cooling results")
            rows.append(dict(indicated=indicated, reference=a["R_et_m2_Pa_W"], candidate=b["R_et_m2_Pa_W"],
                             change=change["R_et_m2_Pa_W"], evaporation=b["evaporation_W_m2"],
                             restricted=result["plate_support"]["wet_bounds_restricted"]))
        settings.append(dict(blank=blank, gain=gain, rows=rows))
    return dict(schema="fchem.foam-plate.example.v1", origin="synthetic", claim_class="Estimated",
                admitted=False, grants=[], source_sha256=SAMPLE, record=json.loads(raw), settings=settings)


if __name__ == "__main__":
    print(json.dumps(cases((FW / "foam-plate.json").read_bytes()), default=str, separators=(",", ":")))
