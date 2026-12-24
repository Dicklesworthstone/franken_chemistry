"""Q24–26. Replay three distinct material alternatives to the torsional design."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
model = ev["model"]


def study():
    return ev["report"]("alternatives", ["ALTERNATIVES_FORECAST.md", "results.json"],
                        Q24=model("director")["study"](), Q25=model("clutch")["study"](),
                        Q26=model("slab")["study"](model("portfolio")["study"]()))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "alternatives.json"))
