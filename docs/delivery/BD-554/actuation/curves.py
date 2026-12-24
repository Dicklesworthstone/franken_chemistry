"""Reintegrate slots 4 and 5 of the scored trace stacks for the offline workbench."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
micro = ev["model"]("microstack")


def groups():
    load = ev["replay"]["envelope"]
    cols = load("cadence.json")["Q46"]
    for option, group in zip(cols["options"], cols["groups"], strict=True):
        yield int(option["duration_ms"]), group
    yield 80, load("microstack.json")["Q45"]["cases"][:5]


def key(duration, row):
    return f'{duration}.{row["law"]}.{int(row["fraction"]*100)}'


def study():
    mat = micro["net"]["source"]()[.32]
    table = {}
    for duration, group in groups():
        for saved in group:
            law, fraction = saved["law"], saved["fraction"]
            data = micro["run"](mat, law, fraction, duration=duration, wave_cycle="pair")
            now = micro["summary"](data, .32, law, fraction)
            ev["replay"]["compare"](ev["replay"]["canonical"](now), saved, "unbroken slots")
            wave = data["wave"]
            cap_area = data["volume_cm3"]*1.e-6/5.e-6
            for q, d in zip(wave["port_mC"], wave["displacement_mC_m2"], strict=True):
                micro["check"](abs(q-cap_area*d) < 1.e-9, "charge must include the full active area")
            table[key(duration, saved)] = {k: [round(x, 6) for x in wave[k]]
                                           for k in ("load_mm", "gap_um", "applied_MVm",
                                                     "displacement_mC_m2", "force_N")}
    micro["check"](len(table) == 20 and all(len(x) == 401 for r in table.values() for x in r.values()),
                   "incomplete trajectory roster")
    return ev["report"]("curves", ["cadence.json", "microstack.json", "coupled.json"],
                        first_slot=4, last_slot=5, dt_ms=.5, waves=table)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "curves.json"))
