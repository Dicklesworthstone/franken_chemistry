"""Q42. Alternating soft and firm excursions with one true trajectory and electrical accounting."""
from math import cos, pi, sin
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
clearance = ev["model"]("clearance")
pad, laws, check, amp = (clearance[k] for k in ("pad", "LAWS", "check", "AMP"))
MATERIALS = {"nominal": {}, "weak": dict(length_mm=40., tau_ms=7.5, d_nm=5., order=.9), "layer": dict(d_nm=5.)}


def pulse(duration, soft=.5625, firm=1.):
    check(40. <= duration <= 100. and 0. < soft <= firm <= 1., "invalid pulse")
    freq = 2000.*pi/duration

    def command(t):
        slot, remainder = divmod(t, .1)
        if remainder >= duration*.001:
            return -amp, 0.
        phase = freq*remainder
        a = soft if int(slot) % 2 == 0 else firm
        return -amp+a*amp*(1.-cos(phase)), a*amp*freq*sin(phase)
    command.knots = (duration/100.,)
    return command


def fixture(mat, law, command, electromechanical, *, gap=250., b=2., width=20., impact=80., fine=False,
            wave_cycle=None, volume=5., contact_fraction=1., chain=None, pad_mass=pad["MP"], dense_wave=False,
            conductors=None, span=6, rest=-amp):
    settings = dict(length_mm=35., order=1.) | electromechanical
    polar = mat["P_C_m2"]*settings.pop("order")
    check(law in laws and 0. <= contact_fraction <= 1., "unknown surface or invalid fraction")
    interface = tuple(q*contact_fraction for q in laws[law])
    return pad["simulate"](modulus=mat["Y_MPa"]*1.e6/3., shear=True, track=True, impact=impact, span=span,
                           polar=polar, surface=interface, width_um=width, damping=b, gap_um=gap, fine=fine,
                           **settings, command=command, wave=wave_cycle is not None, wave_cycle=wave_cycle,
                           volume_cm3=volume, chain=chain, pad_mass=pad_mass, dense_wave=dense_wave,
                           conductors=conductors, rest=rest)


def summarize(result):
    records = result["cycles"]
    check(len(records) == 6, "six unbroken slots required")
    states = clearance["events"](records)
    slots = []
    for i, (s, r) in enumerate(zip(states, records[1:-1], strict=True), 1):
        one = all(len(s[k]) == 1 for k in ("starts_ms", "entries_ms", "departures_ms", "ends_ms", "clear_ms"))
        sequence = (one and s["starts_ms"][0] <= s["entries_ms"][0] < s["departures_ms"][0]
                    <= s["ends_ms"][0] <= 95. and s["clear_ms"][0] >= 5.)
        stroke = r["peak_mm"] >= 1.5 if i % 2 else .7 <= r["peak_mm"] <= 1.15
        repeat = i < 2 or abs(r["peak_mm"]-records[i-2]["peak_mm"]) <= .02
        reset = abs(r["end_um"]) <= 10.
        s.pop("clean")  # Q38's one-amplitude score does not apply to an alternating request.
        slots.append(dict(**s, level="firm" if i % 2 else "soft", sequence=sequence, stroke=stroke,
                          repeat=repeat, reset=reset, clean=bool(sequence and stroke and repeat and reset),
                          end_um=r["end_um"], peak_N=r["peak_compression_N"], gross_mJ=r["gross_mJ"],
                          returned_mJ=r["returned_mJ"], heat_mJ=r["angular_mJ"], peak_A=r["peak_A"],
                          variation_mC=r["variation_mC"], span_mC=r["span_mC"], load_mJ=r["to_load_mJ"],
                          balance_J=r["balance_J"], compression_uJ=r.get("compression_uJ", 0.),
                          viscous_mJ=r["viscous_mJ"], opening_mJ=r["opening_mJ"], stored_mJ=r["stored_mJ"]))
    def watts(key):
        return sum(c[key] for c in slots)*.01/len(slots)
    initial = {k: v for k, v in records[0].items() if k not in ("end_m_s", "end_gap_um")}
    return dict(states=slots, cleared=all(s["clean"] for s in slots), startup=initial,
                peak_mm=slots[2]["peak_mm"], max_field_MVm=result["peak_abs_field_MVm"],
                interlayer_MVm=result.get("interlayer_MVm"), angular_W=watts("heat_mJ"), load_W=watts("load_mJ"),
                source95_W=watts("gross_mJ")-.95*watts("returned_mJ"), peak_A=max(s["peak_A"] for s in slots))


def case(mat, material, law, duration, *, fine=False):
    return dict(material=material, law=law, duration_ms=duration, fine=fine,
                **summarize(fixture(mat, law, pulse(duration), MATERIALS[material], fine=fine)))


def refine(a, b):
    clearance["resolved"](a, b)
    for x, y in zip(a["states"], b["states"], strict=True):
        check(abs(x["peak_mm"]-y["peak_mm"]) < .0001 and abs(x["peak_A"]-y["peak_A"]) < .001
              and abs(x["end_um"]-y["end_um"]) < .1 and abs(x["heat_mJ"]-y["heat_mJ"]) < .002,
              "unresolved alternating contact")


def study():
    mat = ev["replay"]["envelope"]("coupled.json")["Q33"]["best"]
    groups, fine, common = {}, [], {}
    for name in MATERIALS:
        for duration in (100., 80.):
            key = f"{name}{int(duration)}"
            rows = groups[key] = [case(mat, name, law, duration) for law in laws]
            common[key] = all(r["cleared"] for r in rows)
            if common[key] or key == "nominal80":
                for r in rows:
                    precise = case(mat, name, r["law"], duration, fine=True)
                    refine(r, precise)
                    fine.append(precise)
    score = dict(soft=all(s["stroke"] for r in groups["nominal100"] for s in r["states"] if s["level"] == "soft"),
                 initial=not common["nominal100"], nominal=common["nominal80"], weak=not common["weak80"],
                 heat=groups["nominal80"][0]["angular_W"] > 1.1*groups["nominal100"][0]["angular_W"],
                 layer=any(not s["stroke"] for r in groups["layer80"] for s in r["states"] if s["level"] == "firm"))
    return ev["report"]("graded", ["GRADED_FORECAST.md", "coupled.json", "tolerance.json"],
                        Q42=dict(score=score, common=common, groups=groups, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "graded.json"))
