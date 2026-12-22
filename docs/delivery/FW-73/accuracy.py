"""FW-73.01: how accurate must a melting point be before it changes a cooling-foam decision?

`python3 -IB docs/delivery/FW-73/accuracy.py --check` replays everything and compares it with result.json. Without
`--check` it writes result.json and accuracy.svg. `--log` also appends one line per sweep to log.jsonl. The heat flow comes
from the BD-554 slab solver, which melts and freezes a layer; the staged Rust commands do not melt a PCM during contact.
Every result is Estimated: a model with assumed conditions, not a measurement and not a grant.
"""
import argparse
import copy
import datetime
import json
import pathlib
import re
import runpy
import subprocess
import time
import tomllib
from concurrent.futures import ProcessPoolExecutor

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOLVER = ROOT / "docs/delivery/BD-554/slab.py"
INPUTS = [HERE / "scenario.toml", HERE / "accuracy.py", SOLVER, SOLVER.with_name("melt_window.py")]
C = 273.15
slab = runpy.run_path(str(SOLVER))


def flatten(raw: dict) -> dict:
    """`{"foam.thickness_m": 0.025, ...}`. Every value must name a source or be marked as an assumption."""
    flat = {}
    for part in ("foam", "reference_candidate", "contact", "recharge"):
        for key, row in raw[part].items():
            if bool(row.get("source")) == bool(row.get("assumption")):
                raise ValueError(f"{part}.{key} needs either a source or an assumption")
            flat[f"{part}.{key}"] = row["value"]
    return flat


def layer(s: dict, tm: float, fusion: float, start_C: float, supercooling: float, cells: int, full: bool = False) -> dict:
    """The foam with a PCM that melts linearly over a range centred on `tm` and freezes `supercooling` kelvin lower."""
    latent, half = s["foam.pcm_mass_fraction"] * fusion, s["foam.melting_width_K"] / 2
    spec = dict(name="foam", thickness_m=s["foam.thickness_m"], cells=cells, k_W_mK=s["foam.conductivity_W_mK"],
                rho_kg_m3=s["foam.density_kg_m3"], cp_J_kgK=s["foam.specific_heat_J_kgK"], initial_K=start_C + C)
    if fusion:
        melt = [[tm - half + C, 0.0], [tm + half + C, latent]]
        spec["melt"] = melt
        spec["initial_J_g"] = latent if full else float(np.interp(start_C + C, *zip(*melt)))
        if supercooling:
            spec["freeze"] = [[t - supercooling, q] for t, q in melt]
    return spec


def knots(dwells: list[int], refine: int = 1) -> list[float]:
    """One-second steps in the first minute, then ten seconds, then two minutes, with a knot at every dwell."""
    end = max(dwells)
    grid = {float(t) for t in dwells}
    for start, stop, step in ((0, 60, 1), (60, 1800, 10), (1800, end, 120)):
        grid |= {start + i * step / refine for i in range(refine * (stop - start) // step + 1)}
    return sorted(t for t in grid if t <= end)


def contact(s: dict, tm: float, fusion: float, cells: int, dwells=None, refine: int = 1) -> list[dict]:
    """Heat into the foam per area. It starts at room temperature, with whatever has melted there on warming."""
    dwells = dwells or s["contact.dwells_s"]
    spec = layer(s, tm, fusion, s["recharge.room_C"], 0.0, cells)
    spec["resistance_before"] = s["contact.resistance_m2K_W"]
    hot = s["contact.temperature_C"] + C
    run = slab["simulate"]([spec], [[t, hot, hot] for t in knots(dwells, refine)], 120.0)
    at = {h["time_s"]: h for h in run["history"]}
    return [{"heat_kJ_m2": at[d]["front_J_m2"] / 1e3, "melting_kJ_m2": at[d]["transition_J_m2"] / 1e3} for d in dwells]


def recharge(s: dict, tm: float, fusion: float, supercooling: float, cells: int) -> float:
    """Fraction of the fusion heat given back by the end of the rest, from a fully melted layer at skin temperature."""
    start = max(s["contact.temperature_C"], tm + s["foam.melting_width_K"] / 2)
    spec = layer(s, tm, fusion, start, supercooling, cells, full=True)
    spec["resistance_before"] = s["recharge.surface_resistance_m2K_W"]
    room, end = s["recharge.room_C"] + C, s["recharge.duration_s"]
    foam = slab["simulate"]([spec], [[0.0, room, room], [end, room, room]], 60.0)["history"][-1]["layers"]["foam"]
    return 1.0 - foam["inventory_J_m2"] / foam["full_transition_J_m2"]


def attempt(job):
    """A point the solver refuses stays in the table, and in the count, as a refusal."""
    kind, args = job
    try:
        return {"contact": contact, "recharge": recharge}[kind](*args)
    except (ValueError, ArithmeticError, RuntimeError) as e:
        return {"refused": str(e)}


def crossing(x, y, target: float, *, rising: bool) -> float | None:
    """Where a monotone curve passes `target`. None when it does not do so inside the grid."""
    x, y = np.asarray(x, float), np.asarray(y, float)
    if not rising:
        x, y = x[::-1], y[::-1]
    return float(np.interp(target, y, x)) if y[0] <= target <= y[-1] else None


def ranking(tms, fusions, heat, reference) -> dict:
    """The fusion heat a rival needs at each melting point to absorb as much heat as the reference candidate."""
    tm0, fusion0 = reference
    at = lambda f: [np.interp(tm0, tms, heat[:, j]) for j in range(len(fusions))][f]
    target = float(np.interp(fusion0, fusions, [at(j) for j in range(len(fusions))]))
    need = lambda tm: crossing(fusions, [np.interp(tm, tms, heat[:, j]) for j in range(len(fusions))], target, rising=True)
    fine = np.linspace(tm0, tm0 + 8.0, 801)
    needed = [need(t) for t in fine]
    top = [(n, t) for n, t in zip(needed, fine) if n is not None]
    same = {h: next((float(t - tm0) for n, t in top if n >= fusion0 + h), None) for h in (10.0, 25.0, 50.0, 100.0)}
    return {"heat_kJ_m2": target, "needed_J_g": {d: need(tm0 + d) for d in (-1.0, 0.0, 1.0, 2.0, 3.0, 5.0)},
            "melting_point_K_worth_J_g": same}


def span(row: dict) -> list[float]:
    return [row["start"] + i * row["step"] for i in range(round((row["stop"] - row["start"]) / row["step"]) + 1)]


def rounded(o):
    if isinstance(o, dict):
        return {str(k): rounded(v) for k, v in o.items()}
    if isinstance(o, (list, tuple, np.ndarray)):
        return [rounded(v) for v in o]
    return round(float(o), 3) if isinstance(o, (float, np.floating)) else o


def figure(doc: dict, room: float) -> str:
    """Heat over 30 minutes against melting point, with the limit below which the foam does not recharge."""
    c, tms = doc["contact"]["1800"], doc["grid"]["melting_point_C"]
    x = lambda t: 70 + (t - 20) / 16 * 560
    y = lambda q: 350 - (q - 40) / 40 * 270
    limits = {float(k): room + v["0.9"] for k, v in doc["recharge"]["by_supercooling_K"].items()}
    ink, grey = 'fill="#191919"', 'fill="#666666"'
    out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 700 440" font-family="Helvetica, Arial, sans-serif" font-size="12" role="img" '
           'aria-label="Heat absorbed in 30 minutes against PCM melting point, for three fusion heats">',
           '<rect width="700" height="440" fill="#ffffff"/>',
           f'<text x="70" y="26" font-size="15" font-weight="600" {ink}>The best melting point sits just above the recharge limit</text>',
           f'<text x="70" y="45" {grey}>Heat into the foam during 30 minutes of contact, kJ/m². Model result, room {room:g} °C.</text>',
           f'<rect x="{x(20)}" y="80" width="{x(limits[0.0]) - x(20):.1f}" height="270" fill="#efefef"/>']
    for q in range(40, 81, 10):
        out.append(f'<path d="M70 {y(q):.1f}H630" stroke="{"#c2c2c2" if q == 40 else "#e7e7e7"}"/><text x="62" y="{y(q) + 4:.1f}" text-anchor="end" {grey}>{q}</text>')
    for t in range(20, 37, 2):
        out.append(f'<text x="{x(t):.1f}" y="368" text-anchor="middle" {grey}>{t}</text>')
    out.append(f'<text x="350" y="388" text-anchor="middle" {grey}>PCM melting point, °C</text>')
    for sc, label in ((0.0, "recharge limit"), (4.0, "with 4 K supercooling"), (8.0, "with 8 K supercooling")):
        at = x(limits[sc])
        out.append(f'<path d="M{at:.1f} 80V350" stroke="#666666" stroke-width="1.5" stroke-dasharray="6 4"/>'
                   f'<text x="{at + (-6 if sc == 0 else 0):.1f}" y="73" text-anchor="{"end" if sc == 0 else "middle"}" {grey}>{label}</text>')
    out.append("".join(f'<text x="{x(20) + 8}" y="{100 + 15 * i}" {grey}>{line}</text>' for i, line in enumerate(("too low", "to recharge", "overnight"))))
    plain = c["heat_without_PCM_kJ_m2"]
    out.append(f'<path d="M70 {y(plain):.1f}H630" stroke="#666666" stroke-width="1.5" stroke-dasharray="6 4"/>'
               f'<text x="626" y="{y(plain) + 16:.1f}" text-anchor="end" {grey}>same foam without PCM</text>')
    shades = {50.0: "#84b9f3", 100.0: "#257de0", 200.0: "#0f4a96"}
    for i, (fusion, shade) in enumerate(shades.items()):
        j = doc["grid"]["fusion_heat_J_g"].index(fusion)
        points = [(t, row[j]) for t, row in zip(tms, c["heat_kJ_m2_by_melting_point_and_fusion_heat"]) if 20 <= t <= 36]
        out.append(f'<path d="M{"L".join(f"{x(t):.1f} {y(q):.1f}" for t, q in points)}" fill="none" stroke="{shade}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>')
        out.append(f'<path d="M{70 + 150 * i} 416h22" stroke="{shade}" stroke-width="2" stroke-linecap="round"/><text x="{98 + 150 * i}" y="420" {ink}>{fusion:g} J/g fusion heat</text>')
    return "\n".join([*out, "</svg>"]) + "\n"


def differences(a, b, path="") -> list[str]:
    """Where two results differ by more than 0.002, the last printed place."""
    if isinstance(a, dict) and isinstance(b, dict):
        return [d for k in sorted({*a, *b}) for d in differences(a.get(k), b.get(k), f"{path}/{k}")]
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        return [d for i, (x, y) in enumerate(zip(a, b)) for d in differences(x, y, f"{path}[{i}]")]
    numbers = all(isinstance(v, (int, float)) for v in (a, b))
    return [] if a == b or (numbers and abs(a - b) <= 0.002) else [f"{path}: {a} != {b}"]


def b3(paths: list[pathlib.Path]) -> dict[str, str]:
    out = subprocess.run(["b3sum", "--no-names", *map(str, paths)], capture_output=True, text=True, check=True).stdout.split()
    return {str(p.relative_to(ROOT)): f"b3:{h}" for p, h in zip(paths, out)}


def analyse(raw: dict, workers: int) -> tuple[dict, list[dict]]:
    base, grid, sweeps = flatten(raw), raw["grid"], []
    cells, fusions = grid["cells"], grid["fusion_heat_J_g"]
    tms, rests = span(grid["melting_point_C"]), span(grid["recharge_melting_point_C"])
    reference = (base["reference_candidate.melting_point_C"], base["reference_candidate.fusion_heat_J_g"])

    with ProcessPoolExecutor(workers) as pool:
        def sweep(name: str, jobs: list) -> list:
            began = time.monotonic()
            got = list(pool.map(attempt, jobs, chunksize=4))
            refused = [{"point": [j[1][1], j[1][2]], "reason": g["refused"]} for j, g in zip(jobs, got) if isinstance(g, dict)]
            sweeps.append({"sweep": name, "points": len(jobs), "refused": refused, "elapsed_ms": round(1e3 * (time.monotonic() - began))})
            return got

        got = sweep("contact", [("contact", (base, t, f, cells)) for t in tms for f in fusions])
        nan = [{"heat_kJ_m2": np.nan, "melting_kJ_m2": np.nan}] * 3
        rows = [g if isinstance(g, list) else nan for g in got]
        heat, melting = (np.array([[r[k] for r in row] for row in rows]).reshape(len(tms), len(fusions), 3)
                         for k in ("heat_kJ_m2", "melting_kJ_m2"))
        plain = contact(base, reference[0], 0.0, cells)
        contacts = {}
        for i, d in enumerate(base["contact.dwells_s"]):
            contacts[d] = {"heat_without_PCM_kJ_m2": plain[i]["heat_kJ_m2"], **ranking(tms, fusions, heat[:, :, i], reference),
                           "heat_kJ_m2_by_melting_point_and_fusion_heat": heat[:, :, i], "melting_kJ_m2": melting[:, :, i]}

        points = [(t, f) for t in rests for f in fusions]
        got = sweep("recharge", [("recharge", (base, t, f, 0.0, cells // 2)) for t, f in points])
        back = np.array([np.nan if isinstance(g, dict) else g for g in got]).reshape(len(rests), len(fusions))
        room = base["recharge.room_C"]
        margins = {p: [None if (x := crossing(rests, back[:, j], p, rising=True)) is None else x - room for j in range(len(fusions))]
                   for p in base["recharge.thresholds"]}

        cold = grid["supercooling_K"]
        got = sweep("supercooling", [("recharge", (base, t + sc, reference[1], sc, cells // 2)) for sc in cold for t in rests])
        chilled = np.array([np.nan if isinstance(g, dict) else g for g in got]).reshape(len(cold), len(rests))
        by_cold = {sc: {p: None if (x := crossing(np.array(rests) + sc, row, p, rising=True)) is None else x - room
                        for p in base["recharge.thresholds"]} for sc, row in zip(cold, chilled)}

        jobs, near = [], [reference[0], reference[0] + 3.0]
        for change in raw["sensitivity"].values():
            s = {**base, **change}
            jobs += [("contact", (s, t, f, cells // 2, [1800])) for t in near for f in fusions]
            jobs += [("recharge", (s, s["recharge.room_C"] + d, reference[1], 0.0, cells // 2)) for d in np.arange(-1.0, 8.01, 0.5)]
        got, sensitivity = sweep("sensitivity", jobs), {}
        n = len(near) * len(fusions)
        for i, name in enumerate(["as fixed", *raw["sensitivity"]]):
            if i == 0:
                j = base["contact.dwells_s"].index(1800)
                need, margin = contacts[1800]["needed_J_g"][3.0], float(np.interp(reference[1], fusions, margins[0.90]))
            else:
                part = got[(i - 1) * (n + 19): i * (n + 19)]
                h = np.array([p[0]["heat_kJ_m2"] if isinstance(p, list) else np.nan for p in part[:n]]).reshape(len(near), -1)
                target = float(np.interp(reference[1], fusions, h[0]))
                need = crossing(fusions, h[1], target, rising=True)
                margin = crossing(np.arange(-1.0, 8.01, 0.5), [np.nan if isinstance(p, dict) else p for p in part[n:]], 0.90, rising=True)
            sensitivity[name] = {"J_g_per_K": None if need is None else (need - reference[1]) / 3.0, "recharge_margin_K": margin}

    return {"grid": {"melting_point_C": tms, "fusion_heat_J_g": fusions, "recharge_melting_point_C": rests}, "contact": contacts,
            "recharge": {"fraction": back, "melting_point_minus_room_K_needed": margins,
                         "by_supercooling_K": by_cold}, "sensitivity": sensitivity}, sweeps


def main() -> None:
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--workers", type=int, default=4, choices=range(1, 9))
    cli.add_argument("--out", type=pathlib.Path, default=HERE / "result.json")
    cli.add_argument("--log", action="store_true", help="append one line per sweep to log.jsonl")
    cli.add_argument("--check", action="store_true", help="compare with the committed result.json and write nothing")
    args = cli.parse_args()
    raw = tomllib.loads((HERE / "scenario.toml").read_text(encoding="utf-8"))
    inputs = b3(INPUTS)
    result, sweeps = analyse(copy.deepcopy(raw), args.workers)
    counts = [{k: s[k] for k in ("sweep", "points", "refused")} for s in sweeps]
    doc = {"bead": "FW-73.01", "colour": "Estimated", "grants": [], "inputs": inputs, "sweeps": counts, **rounded(result)}
    for s in sweeps:
        print(f"{s['sweep']}: {s['points']} points, {len(s['refused'])} refused, {s['elapsed_ms'] / 1e3:.1f} s")
    if args.check:
        wrong = differences(json.loads(args.out.read_text(encoding="utf-8")), doc)
        print("\n".join(wrong[:20]) or f"reproduces {args.out.name}")
        raise SystemExit(1 if wrong else 0)
    text = re.sub(r"\[[^][{}]*\]", lambda m: " ".join(m[0].split()), json.dumps(doc, indent=1))  # number rows on one line
    args.out.write_text(text + "\n", encoding="utf-8")
    args.out.with_name("accuracy.svg").write_text(figure(json.loads(text), raw["recharge"]["room_C"]["value"]), encoding="utf-8")
    if args.log:
        rev = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
        with open(HERE / "log.jsonl", "a", encoding="utf-8") as f:
            for s in sweeps:
                f.write(json.dumps({"bead": "FW-73.01", "stage": "accuracy-requirement", "ts": datetime.datetime.now(datetime.UTC).isoformat(timespec="seconds"),
                                    "git_rev": rev, "colour": "Estimated", "grants": [], "inputs": inputs, "outputs": b3([args.out.resolve()]),
                                    "sweep": s["sweep"], "points": s["points"], "evaluated": s["points"] - len(s["refused"]),
                                    "refused": len(s["refused"]), "elapsed_ms": s["elapsed_ms"], "seed": None, "refusal": None}, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
