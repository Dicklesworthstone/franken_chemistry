"""Build or verify the offline compression, release and repeated-contact explorer."""
import argparse
from collections import Counter
import json
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
model = runpy.run_path(str(D/"replay.py"))["model"]
m = model("compression")
require = m["require"]


def data():
    saved, _ = model("check")["inventory"]()
    survey = saved["compression_study"]["Q218"]
    rows = survey["rows"]
    require([row["layers"] for row in rows] == list(range(130, 361)), "missing layer geometry")
    census = Counter(m["verdict"](r, n) for r in rows for n in range(1, 21))
    require(census == survey["census"], "different static census")
    pulse = saved["pulse_study"]
    pairs = pulse["Q220"]["pairs"]
    frequencies = pulse["Q222"]["frequencies"]
    for pair, measurements in zip(pairs, frequencies, strict=True):
        require([r["spectrum"] for r in pair] == ["one", "two"], "changed spectrum order")
        require([t["hz"] for t in measurements["rows"]] == [1, 5, 10, 20, 100], "missing frequency")
        for r in pair:
            require(r["weight_Pa"] == measurements["weight_Pa"] and len(r["slots"]) == 2 and
                    r["layers"] == 221 and r["units"] == 11 and r["fixture"] == "nominal" and
                    len(r["samples_mm_um"]) == 401 and all(len(q) == 2 for q in r["samples_mm_um"]),
                    "missing trace or changed installation")
    train = saved["train_study"]
    gaps = [train["Q223"], *train["Q224"]["rows"]]
    decisions = train["Q225"]["combined"]
    require([d["gap_um"] for d in gaps] == [100, 120, 150, 200], "missing repeated comparison")
    for gap, decision in zip(gaps, decisions, strict=True):
        require(gap["gap_um"] == decision["gap_um"] and gap["passes"] == decision["train"] and
                [r["spectrum"] for r in gap["cases"]] == ["elastic", "one", "two"]
                and all(len(t["slots"]) == 12 for t in gap["cases"]), "changed train geometry or history")
    return dict(rows=rows, unit=m["UNIT"]*1.e6, pressure=m["S"], pitch=m["PITCH"],
                goals=[f for _, _, f in m["TASKS"]], pairs=pairs, frequencies=frequencies,
                gaps=gaps, decisions=decisions)


def content():
    base = (D/"compression.template").read_text(encoding="utf8")
    require(base.count("@@INPUTS@@") == 1, "missing data slot")
    payload = json.dumps(data(), allow_nan=False, separators=(",", ":"), sort_keys=True)
    return base.replace("@@INPUTS@@", payload.replace("<", "\\u003c"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    opts = parser.add_mutually_exclusive_group()
    opts.add_argument("--write", type=Path, help="create a new standalone HTML file")
    opts.add_argument("--check", action="store_true", help="compare the saved page byte for byte (default)")
    args = parser.parse_args()
    try:
        page = content()
        if args.write:
            with args.write.open("x", encoding="utf8") as f:
                f.write(page)
        else:
            require((D/"compression.html").read_bytes() == page.encode(), "page differs from current inputs")
        print("Compression and release explorer verified. Estimated only. No grants.")
    except (OSError, ValueError, ArithmeticError, KeyError, TypeError, IndexError, RuntimeError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(exc), grants=[],
                              admitted=False, next="Check the first changed receipt, trace or template.")),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
