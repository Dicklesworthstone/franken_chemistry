"""Q110. Electronic equilibrium controls on the exact preselected Near geometries."""
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))


def study():
    out = ev["model"]("projection")["analyze"]((D/"selected_dipoles.jsonl").read_bytes(), selected=True)
    return ev["report"]("selected", ["EXCURSION_FORECAST.md", "isomer_identities.json", "isomer_scan.json",
                                    "cap_scan.json", "projection.json", "selected_dipoles.jsonl", "dipoles.json",
                                    "junction.json", "junctions.json", "junction_identities.json",
                                    "balance_roles.json", "coupled.json", "inventory.json"], Q110=out)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "selected.json"))
