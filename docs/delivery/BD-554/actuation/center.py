"""Q176–179. Minimize the worst voltage with a shared spring offset, layer count and contact."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
en = ev["model"]("centering")
SLIP, K, check, V0, L0 = en["SLIP"], en["K"], en["check"], en["app"]["V"], en["L0"]
LENGTHS, BIAS = np.arange(16, 37)*.0025, np.arange(201)*.00025
RESIDUAL = np.arange(-20, 51)*.01
SIZES = (V0, 5.e-6)


def single(law, slip, x, volume=V0, length=L0, n=256):
    t = en["path"](law, slip, volume, length, x, n=n)
    return dict(code=law["code"], model=law["model"], bias_kPa=x*1000., slip=slip, mount=float(t["g"][0]),
                end=float(t["g"][-1]), voltage=t["voltage"], peak=t["peak"], minimum=t["stability"],
                surface=t["surface"], possible=t["structural"], allowed=t["allowed"])


def bounds(values, good):
    if not np.any(good):
        return dict(count=0)
    z = values[good]
    return dict(count=len(z), minimum=z.min(), maximum=z.max(),
                contiguous=bool(np.ptp(np.flatnonzero(good))+1 == len(z)))


def common(laws, slip, volume, length, biases, residue=0., n=64, axial=True, start=None):
    rows = [en["path"](law, slip, volume, length, biases, residue, n=n, axial=axial,
                       start=None if start is None else start[i]) for i, law in enumerate(laws)]
    def reduce(k, fn):
        return fn([t[k] for t in rows], axis=0)
    return dict(voltage=reduce("voltage", np.max), peak=reduce("peak", np.max), allowed=reduce("allowed", np.all),
                possible=reduce("structural", np.all))


def sweep(laws, slip, volume, start):
    table = []
    for length in LENGTHS:
        group = common(laws, slip, volume, length, BIAS, start=start)
        mask = group["possible"]
        check(np.any(mask), "no structural solution at this length")
        j = np.argmin(np.where(mask, group["voltage"], np.inf))
        layers = round(length/en["app"]["H"])
        check(abs(layers*en["app"]["H"]-length) < 1.e-10, "noninteger number of films")
        table.append(dict(length_mm=length*1000., layers=layers, area_mm2=1.e6*volume/length,
                          bias_kPa=BIAS[j]*1000., worst=group["voltage"][j], peak=group["peak"][j],
                          passes=bounds(BIAS*1000., group["allowed"])))
    best = min(table, key=lambda t: t["worst"])
    l, b = best["length_mm"]*.001, best["bias_kPa"]*.001
    selected = [single(law, slip, b, volume, l) for law in laws]
    check(abs(max(t["voltage"] for t in selected)-best["worst"]) < 1.e-6, "optimum changes on refinement")
    return dict(volume_cm3=volume*1.e6, slip=slip, table=table, best=best, cases=selected,
                count=sum(t["passes"]["count"] for t in table)), (volume, l, b)


def records(laws, slip, design):
    volume, length, bias = design
    rows = []
    for law in laws:
        a, b = (en["work"](law, slip, volume, length, bias, n) for n in (256, 1024))
        check(abs(a["electrical"]-b["electrical"]) < .01, "work refinement failed")
        rows.append(dict(code=law["code"], model=law["model"], coarse=a["residual"], **b))
    return dict(volume_cm3=volume*1.e6, slip=slip, length_mm=1000.*length, bias_kPa=1000.*bias,
                offset_mm=1.e9*bias*volume/length/K, rows=rows)


def compare(laws, slip, design):
    volume, length, bias = design
    group = common(laws, slip, *design, RESIDUAL, n=128)
    original = int(np.flatnonzero(RESIDUAL == 0.)[0])
    reduced = common(laws, slip, *design, n=128, axial=False)
    use = group["allowed"]
    valid = bounds(RESIDUAL, use)
    if valid["count"]:
        valid["width"] = valid["maximum"]-valid["minimum"]
    return dict(volume_cm3=volume*1.e6, slip=slip, variations=valid,
                fine=bool(use[original]), sensitivity=abs(group["voltage"][original]-reduced["voltage"]),
                worst_without_B=reduced["voltage"], peak_without_B=reduced["peak"],
                allowed=use.tolist(), voltages=group["voltage"].tolist(), peaks=group["peak"].tolist())


def study():
    laws, interpolation = en["materials"](), en["refined"]()
    check(max(t["error_kPa"] for t in interpolation) < .1, "interpolation too inaccurate for optimization")
    original, exact, systems, work, tests = [], [], [], [], []
    for slip in SLIP:
        starts = []
        for law in laws:
            starts.append(en["mount"](law, slip, BIAS))
            original.append(single(law, slip, 0.))
            x = en["mount_pressure"](law, slip, -.5*en["STEP"])
            t = single(law, slip, x)
            check(abs(t["mount"]+t["end"]) < 1.e-10 and 0. <= x <= .05, "invalid centered bias")
            exact.append(t)
        for volume in SIZES:
            cases, solution = sweep(laws, slip, volume, starts)
            systems.append(cases)
            work.append(records(laws, slip, solution))
            tests.append(compare(laws, slip, solution))
    a, b, c, d = systems
    original_length = next(t for t in a["table"] if t["length_mm"] == 45.)
    q176 = dict(unshifted=not any(t["allowed"] for t in original if t["slip"] == 0.),
                centered=all(r["voltage"] < t["voltage"] for r, t in zip(exact, original, strict=True)),
                half=sum(t["allowed"] for t in exact) < 4, common=original_length["passes"]["count"] == 0,
                checked=all(t["error_kPa"] < 2. for t in interpolation))
    admissible = [x["passes"]["minimum"] for v in (a, c) for x in v["table"] if x["passes"]["count"]]
    q177 = dict(free=a["count"] > 0, slip=c["count"] == 0, large=d["count"] > 0,
                optimum=50. <= a["best"]["length_mm"] <= 75., biased=bool(admissible) and min(admissible) > 15.)
    entries = [r for s in work for r in s["rows"]]
    q178 = dict(initial=any(t["spring_start"] > 5. for s in work[::2] for t in s["rows"]),
                spring=any(t["released"] > t["receiver"] for t in entries),
                input=all(t["electrical"] > t["receiver"] for t in entries),
                counter=any(t["counter_range"] > 5. for t in entries),
                closure=all(abs(t["residual"]) < .01 for t in entries))
    kept = [s["variations"] for s in tests if s["variations"]["count"]]
    q179 = dict(tenth=any(x["allowed"][30] for x in tests), high=not any(x["allowed"][-1] for x in tests),
                narrow=any(x["width"] < .30 for x in kept),
                precision=bool(kept) and 0. < max(t["maximum"] for t in kept) < 1.23,
                omit=all(t["sensitivity"] < 3. for t in tests))
    return ev["report"]("center", en["INPUTS"], Q176=dict(score=q176, checks=interpolation,
                                                          unshifted=original, centered=exact),
                        Q177=dict(score=q177, settings=systems), Q178=dict(score=q178, comparison=work),
                        Q179=dict(score=q179, residual_MPa=RESIDUAL.tolist(), tests=tests))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "center.json"))
