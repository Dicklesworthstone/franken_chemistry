"""Build a standalone read-only viewer from the scored model receipts. No network or browser state."""
import argparse
from fractions import Fraction
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
load = ev["replay"]["envelope"]


def points():
    """Attach integrated metrics and root events to the sampled plotting traces."""
    curves = ev["model"]("curves")
    stored = load("curves.json")
    if (stored["dt_ms"], stored["first_slot"], stored["last_slot"]) != (.5, 4, 5):
        raise ValueError("different wave timebase")
    all_groups = {}
    for duration, group in curves["groups"]():
        rows = {}
        for saved in group:
            key = curves["key"](duration, saved)
            waves = stored["waves"][key]
            if any(len(seq) != 401 for seq in waves.values()):
                raise ValueError("incomplete curve")
            for i, r in enumerate(saved["states"][-2:]):
                curve = waves["load_mm"][200*i:200*i+201]
                if abs(max(curve)-r["peak_mm"]) > .003 or abs(curve[-1]*1.e3-r["end_um"]) > .001:
                    raise ValueError("wave disagrees with scored peak or terminal state")
            short = key.split(".", 1)[1]
            row = {k: saved[k] for k in ("strict", "cleared", "angular_W", "source95_W", "load_W",
                                         "interlayer_MVm", "peak_A", "worst_um", "states")}
            slots = row["states"]
            row.update(wave=waves, gross=sum(s["gross_mJ"] for s in slots)*.0025,
                       returned=sum(s["returned_mJ"] for s in slots)*.0025)
            if abs(row["gross"]-.95*row["returned"]-row["source95_W"]) > 1.e-8:
                raise ValueError("electrical ledger does not match the scored test")
            rows[short] = row
        all_groups[str(duration)] = rows
    return all_groups


def transfer():
    """Use the same two-leg dynamics and preload record as the dry overlap reader."""
    taper = ev["model"]("taper")
    overlap = ev["model"]("overlap")
    time = np.arange(351)*.001
    step = load("handoff.json")["Q19"]["step"]
    stages = load("taper.json")["Q20"]

    def leg(angle, peak, at, cap, shares):
        # Use the resolved peak for the decision, not the nearest 1 ms plot sample.
        if abs(max(abs(angle))-abs(peak)) > .0001:
            raise ValueError("plotted and integrated peaks differ")
        return dict(deg=np.round(angle, 7).tolist(), peak=peak, at=at, shortfall=cap,
                    share=np.round(shares, 8).tolist())

    # Q19's instantaneous change is a reference only. The lap reader uses finite ramps.
    y = taper["arm"]["step"](time)*taper["SCALE"]
    moves = {"step": {key: leg(sign*y, sign*step["peak_deg"], step["peak_ms"], step["max_deficit_N"],
                                np.zeros(201)) for key, sign in (("out", 1), ("back", -1))}}
    record = overlap["example"]("long")
    early = overlap["example"]("creep")

    def analyze(doc):
        return overlap["analyze"](json.dumps(doc, allow_nan=False).encode())

    for name in ("complete", "staged", "paired"):
        reference = stages["staged" if name == "paired" else name]
        run = analyze(dict(record, preload=dict(record["preload"], schedule=name)))["transfer"]
        if (run["shortfall_mN"] != (10000, 10000)
                or abs(run["out"]["signed_peak_deg"][0]-reference["peak_deg"]) > 1.e-9
                or abs(run["out"]["remaining_at_50ms"]-reference["remaining_at_50ms"]) > 1.e-9):
            raise ValueError("dry overlap disagrees with scored outward transfer")
        moves[name] = {}
        for key in ("out", "back"):
            row = run[key]
            segments = row["segments_s"]
            angle = taper["response"](time, segments)*taper["SCALE"]
            shares = [overlap["remaining_share"](i/2000, segments, key == "back") for i in range(201)]
            if shares[100] != row["remaining_at_50ms"] or shares[-1] > 1.e-12 or row["finish_ms"] > 100:
                raise ValueError("incomplete exchange or different 50 ms load")
            moves[name][key] = leg(angle, row["signed_peak_deg"][0], row["peak_ms"],
                                   row["max_shortfall_mN"]*.001, shares)
    result = analyze(early)
    return dict(moves=moves, record=record, early=early["preload"],
                creep_N=result["transfer"]["creep_debit_mN"][0]*.001,
                slip_um=result["budget"]["creep_nm"][0]*.001,
                margin_um=result["budget"]["held"]["margin_nm"][0]*.001)


def bills():
    pair = load("match.json")["Q59"]
    row = pair["rows"][2]
    cases = load("power_loss.json")["Q60"]["cases"]
    if [r["sigma"] for r in cases] != [0., 1.e-11, 1.e-10, 2.e-10, 1.e-9] or row["law"] != "B":
        raise ValueError("different control or conductivity grid")
    for case in cases:
        for key in ("polar", "normal", "high_k"):
            r = case[key]
            if not (r["gross_W"] > r["returned_W"] >= 0. and
                    abs(r["at95_W"]-r["gross_W"]+.95*r["returned_W"]) < 1.e-8):
                raise ValueError("electrical bills disagree")
    for key in ("polar", "ordinary"):
        waves = pair["waves"][key]
        if any(len(seq) != 401 for seq in waves.values()):
            raise ValueError("different comparison timebase")
        for i, peak in enumerate(row[key]["peaks"][-2:]):
            if abs(max(waves["load_mm"][200*i:200*i+201])-peak["mm"]) > .003:
                raise ValueError("different matched peak")
    return dict(cases=cases, waves=pair["waves"], reference=row,
                high=load("ordinary_pad.json")["Q58"]["groups"]["other"][2]["rated_rail_V"])


def domains():
    groups = load("domain_pad.json")["Q67"]["groups"]
    stat = load("domains.json")["Q66"]["cases"]["polar"]
    dyn = load("dispersion.json")["Q68"]["groups"]["polar"]
    results = []
    for i, (s, trace) in enumerate(zip(stat, dyn, strict=True)):
        if (s["N"] != trace["N"] or trace["N"] != 2**i or
                any(g["cases"][i]["N"] != s["N"] for g in groups.values())):
            raise ValueError("different region sizes")
        row = dict(N=s["N"], order=s["order"], static=s["e_mC_m2"])
        row.update({k: g["cases"][i]["mm"] for k, g in groups.items()})
        for key in ("primary", "slow"):
            row[key] = [dict(e=q["e_mC_m2"]["magnitude"], residual=q["remainder"], hz=q["hz"])
                        for q in trace[key]]
            if [q["hz"] for q in row[key]] != [1., 10., 100., 1000.]:
                raise ValueError("different frequency grid")
        results.append(row)
    if len(results) != 9:
        raise ValueError("missing region sizes")
    return results


def geometry():
    """Rotate the saved heavy-atom coordinates into their own molecular frame, preserving all distances."""
    p = ev["model"]("pinned")
    graphs = {g["name"]: g for filename in ("mesogen_identities.json", "junction_identities.json")
              for g in json.loads((D/filename).read_bytes())["molecules"]}
    source = p["inv"]["read"]() | p["junction"]["read"]()
    saved = load("pinned.json")
    raw = load("pins.json")
    a, b = p["analyze"](raw)
    ev["replay"]["compare"](ev["replay"]["canonical"]([a, b]), [saved["Q61"], saved["Q62"]])
    probes = {}
    for row, springs, fields in zip(raw["rows"], a["rows"], b["rows"], strict=True):
        name = row["name"]
        g, parent = graphs[name], source[name]
        elements = [item["el"] for item in g["atoms"]]
        if elements != parent["atoms"][:len(elements)] or set(elements)-{"C", "F", "N", "O"}:
            raise ValueError("different heavy atom order")
        edges = [[t["a"], t["b"], 1.5 if t["aromatic"] else t["o"]] for t in g["bonds"]]
        xyz = np.array(row["xyz_A"][:len(elements)])
        i, j = parent["ends"]
        e1 = xyz[j]-xyz[i]
        e1 /= np.linalg.norm(e1)
        e2 = xyz[j+1]-xyz[j]
        e2 -= e1*(e1@e2)
        e2 /= np.linalg.norm(e2)
        relative = (xyz-xyz[i])@np.column_stack((e1, e2, np.cross(e1, e2)))
        for left, right, _ in edges:
            start = np.linalg.norm(xyz[left]-xyz[right])
            if not 1. <= start <= 1.7 or abs(start-np.linalg.norm(relative[left]-relative[right])) > 1.e-10:
                raise ValueError("projection changed a bond length")
        modes = []
        for mech, electric in zip(springs["modes"], fields["modes"], strict=True):
            if mech["held"] != electric["held"]:
                raise ValueError("different restraint")
            modes.append(dict(held=mech["held"], soft=mech["soft"], hard=mech["hard"], rms=mech["rms_rad"],
                              slope=[electric[key]["mean"]*1000. for key in ("mmff", "alternate")]))
        probe = probes.setdefault(name, dict(elements=elements, bonds=edges, cases=[]))
        probe["cases"].append(dict(seed=row["seed"], xyz=relative.round(6).tolist(), modes=modes,
                                   dipoles=[x*p["DEBYE"] for x in row["axial_eA"]]))
    return probes


def withdrawal():
    """Run the same three-speed fit and independent fourth pull as the terminal control."""
    tack, inverse = ev["model"]("tack"), ev["model"]("withdrawal")
    cases = {}
    for name, values in tack["read"]().items():
        for pct in (0, 1, 2, 5):
            for speed in ("1/16", "1/8", "1/2", "8"):
                v = Fraction(speed)
                record = inverse["example"](values, name, Fraction(pct, 100), v, reveal=True)
                if not record["withheld"]["compatible"]:
                    raise ValueError("authored withdrawal missed its prediction")
                cases[f"{name}-{pct}-{speed}"] = record
    return dict(critical_uJ=tack["critical"], cases=cases)


def content():
    ev["model"]("check")["inventory"]()
    pad = points()
    arm = transfer()
    finish = load("restcurves.json")
    if (finish["dt_ms"], finish["first_slot"], finish["last_slot"]) != (.5, 6, 8):
        raise ValueError("different idle timebase")
    for pair in finish["waves"].values():
        for key in ("biased", "neutral"):
            row = pair[key]
            if (any(len(row[k]) != 601 for k in ("load_mm", "rail_V", "force_N", "gap_um"))
                    or abs(row["idle_N"]-row["force_N"][-1]) > .000001
                    or any(row["rail_V"][240:]) or bool(row["hits_ms"]) != (key == "biased")):
                raise ValueError("different idle plot or contact outcome")
    choice = load("cadence.json")["Q46"]["choice_ms"]
    chem = [{k: q[k] for k in ("f", "P_C_m2", "Y_MPa", "min_cm3", "fixed_peak_mm", "length_mm")}
            for q in load("coupled.json")["Q33"]["sweep"]]
    network = [{k: r[k] for k in ("r", "f", "free", "min_cm3", "fixed_peak_mm", "large")}
               for r in load("network_shear.json")["Q44"]["table"]]
    pulls = {}
    for item in load("shoulder.json")["Q29"]["cases"]:
        row = item["pulses"][1]
        pulls.setdefault(item["profile"], {})[item["law"]] = {k: row[k] for k in
            ("peak_mm", "hits_ms", "departures_ms", "exits_ms", "inside_at_end", "post_charge_contacts")}
    swivel = load("swivel.json")["Q40"]
    molecules = [swivel["cases"][i] for i in (1, 0, 4, 2, 5, 3, 7)]
    extra = ev["model"]("viewer_samples")
    solid = load("viewer_crystal.json")
    payload = dict(pad=pad, arm=arm, preferred=int(choice or 80), chem=chem, network=network,
                   pulls=pulls, withdrawal=withdrawal(), molecules=molecules, rest=finish["waves"],
                   bills=bills(), regions=domains(),
                   probes=geometry(), near=extra["near"](), packing=extra["packing"](),
                   counter=extra["counter"](), mixture=extra["mixture"](),
                   cages=solid["cages"], crystal=solid["crystal"], mounts=solid["mounts"])
    text = json.dumps(payload, ensure_ascii=False, allow_nan=False, separators=(",", ":")).replace("<", r"\u003c")
    base = (D/"workbench.template").read_text(encoding="utf8")
    if base.count("@@INPUTS@@") != 1:
        raise ValueError("missing data slot")
    return base.replace("@@INPUTS@@", text)


def main():
    opts = argparse.ArgumentParser(description=__doc__)
    action = opts.add_mutually_exclusive_group()
    action.add_argument("--check", action="store_true")
    action.add_argument("--write", type=Path)
    args = opts.parse_args()
    try:
        html = content()
        if args.write:
            with args.write.open("x", encoding="utf8") as out:
                out.write(html)
        elif (D/"workbench.html").read_bytes() != html.encode("utf8"):
            raise ValueError("saved viewer differs from its source or inputs")
        print("Standalone viewer verified. All outputs Estimated, no grants.")
    except (OSError, ValueError, ArithmeticError, KeyError, TypeError, IndexError, RuntimeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              grants=[], admitted=False, next="Check the first different input or replay.")),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
