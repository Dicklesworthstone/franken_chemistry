"""Q18. Separate charge and energy changes on identical two-terminal geometries."""
import json
from math import isclose, isfinite
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.interpolate import CubicSpline

HERE = Path(__file__).resolve().parent
evaluate = runpy.run_path(str(HERE/"evaluate.py"))
anchor = evaluate["model"]("anchor")
check = anchor["check"]


def read(raw, *, planar=False):
    info, *samples = [json.loads(line) for line in raw.splitlines()]
    ref = info["reference"]
    if planar:
        name, ends, token = "N2-35", [3, 18], "planar_identities.json"
        identity = evaluate["model"]("planar")["read"]()[name]["id"]
    else:
        name, ends, token = "N2-45", [4, 18], "anchor_identities.json"
        identity = anchor["load"]()[name]["id"]
    check(info["schema"] == "quiet.chord_scan.v1" and info["status"] == "Estimated" and
          info["admitted"] is False and info["grants"] == [] and
          info["inventory_sha256"] == evaluate["sha"](token) and
          ref["name"] == name and ref["id"] == identity and ref["ends"] == ends
          and ref["torsion"] == [6, 7, 8, 9] and len(samples) == 12, "incomplete or incorrect receipt")
    atoms = info["atoms"]
    check([atoms.count(x) for x in ("C", "N", "H")] == [16, 4, 6] and len(atoms) == 26, "formula changed")
    charges = np.array(info["charges_e"])
    check(charges.shape == (2, 26) and np.max(abs(charges.sum(axis=1))) < 1.e-7, "charge changed")
    check(isclose(info["hartree_kJ_mol"], 2625.49964, rel_tol=1.e-6), "energy units")
    for i, r in enumerate(samples):
        xyz = np.asarray(r["xyz_A"])
        check(r["deg"] == 7.5+15*i and 0 <= r["error_deg"] <= .15 and r["successes"] in (1, 2)
              and r["nao"] == 292 and r["core"] == 20 and 0 < r["cycles"] <= 80
              and -2000 < r["Eh"] < 0 and -30 < r["corr_Eh"] < 0 and r["energy_kJ_mol"] >= -.05
              and xyz.shape == (26, 3) and len(r["dipole_D"]) == 3 and all(map(isfinite, r["dipole_D"])),
              "unresolved two-terminal position")
        check(np.max(abs(xyz[ref["ends"]]-np.array(r["ends_A"]))) < 1.e-7 and
              np.max(abs(charges@xyz*4.803204713-np.array([r["mu_D"], r["alternate_D"]]))) < 1.e-7,
              "position or dipole receipt inconsistent")
        check(abs(np.rad2deg(np.arctan2(xyz[9, 2], xyz[9, 1]))-r["deg"]) <= .15 and
              max(abs(xyz[[6, 7, 8], 2])) < 1.e-7, "frame mismatch")
    return samples, info["hartree_kJ_mol"]


def refine(u, mu, ends, bins, *, parity=-1.):
    """Periodic cubic interpolation. Even energy, reflection-signed moment and terminal positions."""
    if parity not in (-1., 1.):
        raise ValueError("dipole component needs a definite parity")
    if bins not in (24, 48, 96, 192):
        raise ValueError("unsupported interpolation grid")
    if bins == 24:
        return u, mu, ends

    def interpolate(values, signs):
        y = np.concatenate((values[::-1]*signs, values))
        x = np.arange(len(y)+1)*15.-172.5
        spline = CubicSpline(x, np.concatenate((y, y[:1])), bc_type="periodic")
        return spline((np.arange(bins//2)+.5)*360./bins)
    return interpolate(u, 1.), interpolate(mu, parity), interpolate(ends, [1., 1., -1.])


def law(samples, u, charge, bins=24):
    normal = np.array([r[charge][2] for r in samples])
    endpoints = np.array([r["ends_A"] for r in samples])
    u, mu, ends = refine(u, normal, endpoints, bins)
    # Only normal moments enter the calculation.
    rows = [dict(energy_kJ_mol=e, ends_A=xy, mu_D=[None, None, m]) for e, xy, m in zip(u, ends, mu, strict=True)]
    return dict(name="N2-45", grids=[dict(bins=bins, samples=rows)])


def profiles(samples, conversion):
    force = np.array([r["energy_kJ_mol"] for r in samples])
    hf = np.array([r["Eh"] for r in samples])
    corr = np.array([r["corr_Eh"] for r in samples])
    mp2 = hf+corr
    return dict(MMFF=force-min(force), RHF=(hf-min(hf))*conversion, MP2=(mp2-min(mp2))*conversion)


def study():
    samples, factor = read((HERE/"chord_scan.jsonl").read_bytes())
    energies = profiles(samples, factor)
    raw = np.array([r["dipole_D"][2] for r in samples])
    rmse = {k: np.sqrt(np.mean((raw-np.array([r[k][2] for r in samples]))**2))
            for k in ("mu_D", "alternate_D")}

    def response(energy, moment, n=24, **options):
        r = anchor["case"](law(samples, energies[energy], moment, n), **options)
        return dict(energy=energy, moment=moment, **r)

    mm, hf, mp = [response(a, b, finite=a == "MP2") for a, b in (
        ("MMFF", "mu_D"), ("RHF", "dipole_D"), ("MP2", "dipole_D"))]
    controls = [response(a, b) for a, b in (("MMFF", "dipole_D"), ("MP2", "mu_D"), ("MMFF", "alternate_D"))]
    controls += [response("MP2", "dipole_D", n) for n in (48, 96, 192)]
    controls += [response("MP2", "dipole_D", **options) for options in
                 (dict(h=0.), dict(h=-3.), dict(span=mp["mean_A"]), dict(span=20., volume=2.),
                  dict(diffusion=100.), dict(diffusion=1.e3), dict(diffusion=1.e5),
                  dict(fixed_b=mm["B_Pa_s"]), dict(modulus=1.e6))]
    metrics = {k: dict(lowest_deg=samples[np.argmin(v)]["deg"], near_flat_kJ_mol=min(v[0], v[-1]),
                       near_normal_kJ_mol=min(v[5], v[6]), sampled_kJ_mol=v.tolist()) for k, v in energies.items()}
    score = dict(primary=rmse["mu_D"] < rmse["alternate_D"],
                 normal=metrics["MP2"]["near_normal_kJ_mol"]-metrics["MMFF"]["near_normal_kJ_mol"] > 2.,
                 flat=metrics["MP2"]["near_flat_kJ_mol"] < 10., signed=mp["zero_pm_V"] > 150.,
                 scale=.5 <= abs(mp["zero_pm_V"]/mm["zero_pm_V"]) <= 2.,
                 passive=mp["output_J_m3"] > 150. and mp["min_tension_kPa"] > 0.)
    result = dict(score=score, rms_D=rmse, profiles=metrics, cases=[mm, hf, mp], controls=controls)
    return evaluate["report"]("chord", ["CHORD_FORECAST.md", "anchor.json", "chord_scan.jsonl"], Q18=result)


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "chord.json"))
