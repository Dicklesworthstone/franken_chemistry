"""Q29. Separate drive shaping from surface chemistry on the same two-pulse reference."""
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
contact, pull, trap = (ev["model"](m) for m in ("contact", "pull", "trap"))
LAWS = dict(blank=(0., 0.), **{k: tuple(map(float, v)) for k, v in pull["FAMILIES"].items()})
COMMANDS = ("hold", "shoulder", "scaled")


def case(profile, law, *, b=1., gap=100., w=20., fine=False):
    if law not in LAWS:
        raise ValueError("unknown surface")
    row = contact["pulses"](b, *LAWS[law], w, fine, profile=profile, gap_um=gap, details=True)
    result = dict(law=law, **row)
    if gap == 100.:
        result["passive"] = trap["classify"](row)
    return result


def compare(x, y):
    for a, b in zip(x["pulses"], y["pulses"], strict=True):
        if abs(a["peak_mm"]-b["peak_mm"]) > .0002 or abs(a["post_charge_peak_N"]-b["post_charge_peak_N"]) > .0002:
            raise ValueError("unresolved peak")
        if (a["inside_at_end"] != b["inside_at_end"] or a["post_charge_contacts"] != b["post_charge_contacts"]):
            raise ValueError("uncertain late contact or access")
        for key in ("hits_ms", "departures_ms", "exits_ms"):
            if len(a[key]) != len(b[key]) or not np.allclose(a[key], b[key], rtol=0., atol=.005):
                raise ValueError("unresolved contact events")


def study():
    rows = {(law, cmd): case(cmd, law, fine=True) for law in LAWS for cmd in COMMANDS}
    coarse = [case(cmd, law) for law, cmd in rows]
    for a, b in zip(rows.values(), coarse, strict=True):
        compare(a, b)
    extra = [case("shoulder", law, fine=True, **params) for law in LAWS
             for params in (dict(b=.9, gap=90.), dict(b=2.), dict(w=10.))]
    for cmd, expected, late in zip(COMMANDS, (1.847, 1.758, 1.785), (.0536, 0., .0501), strict=True):
        pulse = rows["blank", cmd]["pulses"][1]
        if abs(pulse["peak_mm"]-expected) > .001 or abs(pulse["post_charge_peak_N"]-late) > .0003:
            raise ValueError("nonadhesive reference disagrees")
    if abs(extra[0]["pulses"][1]["post_charge_peak_N"]-.00625) > .0003:
        raise ValueError("clearance counterexample disagrees")
    a, b = [rows[k, "shoulder"]["pulses"][1] for k in ("A", "B")]
    changed = any(rows[k, "shoulder"]["pulses"][1]["post_charge_contacts"] !=
                  rows[k, "scaled"]["pulses"][1]["post_charge_contacts"] for k in ("A", "B"))
    score = dict(peak=a["peak_mm"] >= 1.5, no_late=a["post_charge_peak_N"] == 0.,
                 inside=a["inside_at_end"], out=not b["inside_at_end"] and bool(b["exits_ms"])
                 and b["exits_ms"][-1] < 100., change=changed)
    return ev["report"]("shoulder", ["SHOULDER_FORECAST.md", "dwell.json", "challenge.json"],
                        Q29=dict(score=score, cases=list(rows.values()), sensitivity=extra, coarse=coarse))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "shoulder.json"))
