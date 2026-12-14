"""Re-use the locked thermal study selection and stripping logic."""
import json
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Enable assertions")
if __name__ == "__main__":
    prep = runpy.run_path("thermal_intake.py")["prepare"]
    ids = runpy.run_path("size/size_predict.py")["PAPERS"]
    studies = [prep(doi) for doi in ids]
    assert studies == [prep(doi, True) for doi in ids]
    assert [sum(len(p["rows"]) for p in s["systems"]) for s in studies] == [149, 87]
    with Path("size/inputs.json").open("x") as fp:
        json.dump(studies, fp, sort_keys=True, allow_nan=False)
