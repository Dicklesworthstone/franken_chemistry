"""Numerical control on Q161–163 after restoring the exact integer ratio of molecular pitches."""
import json
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
el = ev["model"]("elastic")
check = el["check"]


def study():
    data = (D/"elastic_exact.jsonl").read_bytes()
    head = json.loads(data.splitlines()[0])
    check(head["exact"] is True, "missing integer-ratio control")
    earlier = el["scan"]["load"]("elastic.json")
    result = el["analyze"](data)
    errors = {key: 0. for key in ("peak", "max_strain", "delta", "work", "release")}
    for ra, rb in zip(earlier["Q161"]["rows"], result["Q161"]["rows"], strict=True):
        check((ra["label"], ra["law"], ra["depth"]) == (rb["label"], rb["law"], rb["depth"]),
              "different chain")
        for key in ("primary", "fine"):
            for field in errors:
                errors[field] = max(errors[field], abs(ra[key][field]-rb[key][field]))
    same = {key: earlier[key]["score"] == result[key]["score"] for key in ("Q161", "Q162", "Q163")}
    return ev["report"]("elastic-repeat", [*el["scan"]["INPUTS"], "elastic.json", "elastic_exact.jsonl"],
                        score_unchanged=same, maximum_absolute_changes=errors, rows=result["Q161"]["rows"])


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "elastic_repeat.json"))
