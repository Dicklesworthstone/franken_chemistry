"""Q63–64. Moving point supports, molecular compliance and proper current under two shear conventions."""
from itertools import combinations
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
p = ev["model"]("pinned")
load, check, FIELD = (p[k] for k in ("load", "check", "FIELD"))
SOURCES = ["SUPPORT_FORECAST.md", "pins.json", "junctions.json", "junction_identities.json"]
SCALES = (.1, 1., 10., 100.)
CHARGE = 96485.33212*1.e-10  # C m/mol for a change of one e Å per molecule


def system(row):
    u, d, target = (np.array(row[k]) for k in ("projected", "relaxed", "target"))
    check(row["asym"] < .001 and row["min_eig"] > 0. and row["residual_rigid"] < 1.e-5
          and d.shape == (15, 15) and u.shape == (15, 6) and target.shape == (9, 4)
          and np.linalg.eigvalsh(d)[0] > -1.e-8 and np.max(abs(d-d.T)) < 1.e-7,
          "invalid molecular response")
    ranks = []
    for n in range(1, 4):
        ranks.append([int(6-np.linalg.matrix_rank(np.vstack([u[3*i:3*i+3] for i in group]), tol=1.e-8))
                      for group in combinations(range(3), n)])
    check(ranks[2] == [0], "three centers do not restrain the molecule")
    return u, (d+d.T)*.5, target, ranks


def solve(u, d, target, spring):
    """Solve for nine spring forces and six rigid amplitudes. Relaxation D excludes the rigid subspace."""
    check(0 < spring <= 10., "outside support scale")
    a = u[:9]
    h = np.column_stack((target, np.zeros((9, 6))))
    drive = np.column_stack((np.zeros((6, 4)), np.eye(6)))
    block = np.block([[d[:9, :9]+np.eye(9)/spring, a], [a.T, np.zeros((6, 6))]])
    rhs = np.vstack((h-d[:9, 9:]@drive, -u[9:].T@drive))
    sol = np.linalg.solve(block, rhs)
    f = sol[:9]
    loadings = np.vstack((f, drive))
    y = u@sol[9:]+d@loadings
    work = target.T@f[:, :4]
    check(np.max(abs(u.T@loadings)) < 1.e-7 and np.max(abs(f-spring*(h-y[:9]))) < 1.e-7,
          "support balance failed")
    check(np.max(abs(work-work.T)) < 1.e-7 and np.linalg.eigvalsh(work)[0] > -1.e-7 and
          np.max(abs(-target.T@f[:, 4:]-y[9:, :4].T)) < 1.e-7 and
          np.max(abs(y[9:, 4:]-y[9:, 4:].T)) < 1.e-7 and np.linalg.eigvalsh(y[9:, 4:])[0] > -1.e-7,
          "nonreciprocal or unstable molecular response")
    return y, work


def mean(a):
    """An isotropic in-plane average of these quadratic forms is half their trace."""
    azimuth = np.arange(37)*(2*np.pi/37)
    directions = np.vstack((np.cos(azimuth), np.sin(azimuth)))
    direct = np.mean(np.sum(directions*(a@directions), axis=0))
    check(abs(direct-np.trace(a)*.5) < 1.e-9, "azimuth or matrix size mismatch")
    return .5*np.trace(a)


def measure(y, work, axial, density):
    # Transposed shear differs by an infinitesimal rigid rotation. Include the convected surface term.
    shift = np.vstack([factor*np.eye(2) for factor in [1., *axial]])
    check(np.max(abs(y[9:, 2:4]-y[9:, :2]-shift)) < 1.e-6
          and np.max(abs(work[:2]-work[2:])) < 1.e-6, "moving surface correction or mechanical frame failed")
    soft = 4.184/np.linalg.eigvalsh(y[9:11, 4:6])[-1]
    tilt = mean(y[9:11, :2])
    motion = dict(soft_kJ_mol=soft, rms_rad=(p["RT"]/soft)**.5, tilt_per_MV_m=FIELD*mean(y[9:11, 6:8]),
                  alternate=FIELD*mean(y[9:11, 8:10]))
    def direct(k):
        i = 11+k*2
        azimuth = y[i:i+2, :2]
        unit = density*CHARGE*1.e3
        value = mean(azimuth)*unit
        ideal = axial[k]*tilt*unit
        check(abs(ideal) > 1.e-8, "unresolved axial term")
        return dict(e_mC_m2=value, raw_transpose_mC_m2=mean(y[i:i+2, 2:4])*unit,
                    axial_only=ideal, relative_gap=abs(abs(value/ideal)-1.),
                    polarization_mC_m2=axial[k]*unit, range_mC_m2=(np.linalg.eigvalsh(.5*(azimuth+azimuth.T))*unit).tolist())
    shear = dict(M_MPa=mean(work[:2, :2])*density*4184.e-6, tilt=tilt, mmff=direct(0), alternate=direct(1))
    return motion, shear


def condition(row, axial, density):
    u, d, target, ranks = system(row)
    modes, estimates = [], []
    for scale, ref in zip(SCALES, row["reference"], strict=True):
        spring = 3.*p["RT"]*scale/100./4.184
        y, work = solve(u, d, target, spring)
        check(ref["ratio"] == scale and ref["min_eig"] > 0. and ref["imbalance"] < 1.e-7
              and np.allclose(y, ref["response"], rtol=1.e-6, atol=1.e-6)
              and np.allclose(work, ref["energy_curvature"], rtol=1.e-6, atol=1.e-7),
              "independent Cartesian solve or energy disagrees")
        m, s = measure(y, work, axial, density)
        rigid, other = measure(*solve(u, np.zeros_like(d), target, spring), axial, density)
        modes.append(dict(scale=scale, **m, rigid=rigid))
        estimates.append(dict(scale=scale, **s, rigid=other))
    return ranks, modes, estimates


def analyze(raw):
    check(raw["schema"] == "quiet.support-scan.v1" and raw["inputs"] == {f: ev["sha"](f) for f in SOURCES}
          and raw["admitted"] is False and raw["grants"] == [] and raw["status"] == "Estimated",
          "different geometry or authority")
    pins = [r for r in load("pins.json")["rows"] if r["name"] == "J3"]
    old = [r for r in load("pinned.json")["Q62"]["rows"] if r["name"] == "J3"]
    density = load("junction_budget.json")["Q56"]["sets"]["hi"]["ideal"]["rows"]["J3"]["junction_mol_m3"]
    motion, shear = [], []
    for seed, row, geom, prior in zip(p["SEEDS"], raw["rows"], pins, old, strict=True):
        check(seed == row["seed"] == geom["seed"] == prior["seed"] and row["grad"] < 1.e-7 and
              [g["spacing"] for g in row["grid"]] == [2.e-4, 1.e-4], "different minimum or spacing")
        (first, a, b), (ranks, m, s) = (condition(g, geom["axial_eA"], density) for g in row["grid"])
        tilt_error = max(abs(x["tilt_per_MV_m"]/y["tilt_per_MV_m"]-1.) for x, y in zip(a, m, strict=True))
        charge_error = max(abs(x["mmff"]["e_mC_m2"]-y["mmff"]["e_mC_m2"]) for x, y in zip(b, s, strict=True))
        check(first == ranks and tilt_error < .01 and charge_error < .02, "spacing or rank unresolved")
        motion.append(dict(seed=seed, free=ranks, held=prior["modes"][0]["mmff"]["mean"], error=tilt_error, cases=m))
        shear.append(dict(seed=seed, error_mC_m2=charge_error, cases=s))
    score63 = dict(ranks=all(v["free"] == [[3]*3, [1]*3, [0]] for v in motion),
                   loose=all(v["cases"][1]["tilt_per_MV_m"] > 10.*v["held"] for v in motion),
                   thermal=all(v["cases"][1]["rms_rad"] > .5 for v in motion),
                   fall=all(v["cases"][1]["tilt_per_MV_m"] > 5.*v["cases"][3]["tilt_per_MV_m"] for v in motion),
                   flexible=all(abs(z["tilt_per_MV_m"]) > 1.5*abs(z["rigid"]["tilt_per_MV_m"])
                                for v in motion for z in v["cases"][3:]),
                   incompatible=all(z["rms_rad"] > .30 or abs(z["tilt_per_MV_m"]) < .005
                                    for v in motion for z in v["cases"]))
    def e(v, i):
        return v["cases"][i]["mmff"]["e_mC_m2"]
    score64 = dict(sign=all(e(v, i) < 0. for v in shear for i in (1, 2)),
                   surface=all(v["cases"][1]["mmff"]["raw_transpose_mC_m2"]*e(v, 1) < 0. for v in shear),
                   scale=all(abs(e(v, 1)) > 3. for v in shear),
                   axial=any(v["cases"][i]["mmff"]["relative_gap"] > .2 for v in shear for i in (1, 2)),
                   soft=all(v["cases"][1]["M_MPa"] < 1. for v in shear),
                   retain=all(abs(e(v, 3)) >= .5*abs(e(v, 1)) for v in shear))
    return dict(score=score63, rows=motion), dict(score=score64, junction_mol_m3=density, rows=shear)


def study():
    a, b = analyze(load("support_scan.json"))
    return ev["report"]("support", SOURCES+["support_scan.json", "pinned.json", "junction_budget.json"],
                        Q63=a, Q64=b)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "support.json"))
