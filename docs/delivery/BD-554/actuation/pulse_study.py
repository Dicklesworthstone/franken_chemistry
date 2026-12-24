"""Q219–222. Paired mechanical and load-history tests under identical charge pulses."""
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
p = ev["model"]("compression_pulse")
m, require, modes = (p[k] for k in ("m", "require", "modes"))
INPUTS = ["PULSE_FORECAST.md", "compression_study.json"]
WEIGHTS = (1500, 4500, 12000, 30000)
FREQUENCIES = (1, 5, 10, 20, 100)


def response(weight):
    spectra = [modes(kind, weight) for kind in ("one", "two")]
    rows = []
    for hz in FREQUENCIES:
        a, b = [p["moduli"](spec, hz) for spec in spectra]
        distance = max(abs(x-y) for x, y in zip(a, b, strict=True))
        if hz == 10:
            require(a == b == [15000+weight/2, weight/2], "complex moduli do not agree")
        rows.append(dict(hz=hz, one_Pa=list(map(float, a)), two_Pa=list(map(float, b)),
                         difference_Pa=float(distance), disjoint=distance > 200))
    return dict(weight_Pa=weight, rows=rows, best=max(rows, key=lambda r: r["difference_Pa"])["hz"])


def strong(row):
    return row["slots"][1]["peak_mm"]


def study():
    laws = p["cases"]()
    def test(key, layers=221, units=11, kind="elastic", weight=0, fixture="nominal", trace=False):
        law = None if key == "control" else laws[key]
        fraction, damping = {"nominal": (1./3., 3.), "heavy": (1., 3.), "light_drag": (1./3., 1.)}[fixture]
        params = law, layers, units, modes(kind, weight), fraction, damping
        try:
            a = p["run"](*params)
            b = p["run"](*params, fine=True, samples=trace)
            change = p["compare"](a, b)
        except ValueError as exc:
            raise ValueError(f"{key}, {layers} × {units}, {kind} {weight} Pa, {fixture}: {exc}") from exc
        return dict(law=key, layers=layers, units=units, spectrum=kind, weight_Pa=weight,
                    fixture=fixture, change_mm=change, **b)

    control = test("control", 141, 8)
    original, longer = [[test(name, layers=n, trace=True) for name in ("constant", "low", "high")]
                        for n in (200, 221)]
    for r in original+longer:
        force = m["equilibrium"](laws[r["law"]], r["layers"], r["units"], m["SOFT"])
        r["static_mm"] = force*1000./m["SOFT"]
    score = dict(control=all(abs(x["peak_mm"]-y) < .002 for x, y in zip(control["slots"], (1.060, 1.656), strict=True)),
                 low=original[1]["meets"], high=not original[2]["meets"], longer=all(t["meets"] for t in longer),
                 inertia=any(abs(strong(t)-t["static_mm"]) > .1 for t in original))
    a = dict(score=score, control=control, original=original, longer=longer)
    pairs = [[test("constant", kind=k, weight=w, trace=True) for k in ("one", "two")] for w in WEIGHTS]
    for u, v in pairs:
        require(min(u["internal_mJ"], v["internal_mJ"]) > 0., "missing mechanical loss")
    score = dict(peak=any(abs(strong(u)-strong(v)) > .1 for u, v in pairs),
                 choice=any(u["meets"] != v["meets"] for u, v in pairs),
                 smaller=sum(strong(v) < strong(u) for u, v in pairs) >= 3,
                 high=not any(r["meets"] for r in pairs[-1]),
                 heat=any(max(u["internal_mJ"], v["internal_mJ"]) >
                          2.*min(u["internal_mJ"], v["internal_mJ"]) for u, v in pairs))
    b = dict(score=score, pairs=pairs)
    reference = [longer[0], *pairs[1]]
    heavy, light = [[test("constant", kind=base["spectrum"], weight=base["weight_Pa"], fixture=f)
                     for base in reference] for f in ("heavy", "light_drag")]
    def twice(group):
        return any(s["contacts"] > 1 for r in group for s in r["slots"])
    score = dict(heavy=twice(heavy), low=twice(light),
                 after=any(s["clearance_um"] < 0. for r in heavy+light for s in r["slots"]),
                 overshoot=any(strong(u) > 1.05*strong(v) for u, v in zip(light, reference, strict=True)),
                 rescue=any(not group[0]["meets"] and any(t["meets"] for t in group[1:]) for group in (heavy, light)))
    c = dict(score=score, heavy=heavy, light_drag=light)
    frequencies = [response(w) for w in WEIGHTS]
    score = dict(best=all(t["best"] == 100 for t in frequencies),
                 twice=all(t["rows"][3]["disjoint"] for t in frequencies), slow=frequencies[0]["rows"][0]["disjoint"],
                 cost=any(abs(v["source95_mJ"]/u["source95_mJ"]-1.) > .1 for u, v in pairs),
                 heat=any(r["internal_mJ"] > r["pad_mJ"] for group in pairs for r in group))
    d = dict(score=score, frequencies=frequencies)
    return ev["report"]("pulse", INPUTS, Q219=a, Q220=b, Q221=c, Q222=d)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "pulse_study.json"))
