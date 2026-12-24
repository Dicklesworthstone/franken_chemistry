"""Q5. Read conditional torsion curves and evaluate a specified ideal mechanical pickup."""
import numpy as np
from scipy.optimize import minimize_scalar
from scipy.special import softmax

KT = 1.380649e-23 * 298.15
NA = 6.02214076e23
D = 3.33564e-30
CELL = 1.e-27       # m³
LENGTH_A = 10.


def potential(row):
    raw = np.asarray(row["U_kJ_mol"], dtype=float)
    if raw.shape != (120,) or not np.isfinite(raw).all():
        raise ValueError("one complete 3 degree scan required")
    reflected = (raw + raw[::-1]) / 2
    averaged = (reflected + np.roll(reflected, 60)) / 2
    phi = 2*np.pi*(np.arange(len(raw))+.5)/len(raw)
    return phi, raw, averaged - averaged.min()


def project(row, *, angle=45., restricted=False, alternate=False, raw_curve=False, on_axis=False):
    phi, raw, avg = potential(row)
    mask = np.cos(phi) > 0 if restricted else np.ones(len(phi), dtype=bool)
    energy = (raw if raw_curve else avg)[mask]*1000./NA
    theta = phi[mask] + np.deg2rad(angle)
    radial = row["alternate_radial_D" if alternate else "radial_D"]
    normal = row["alternate_normal_D" if alternate else "normal_D"] if raw_curve else 0.
    mu = (radial*np.sin(theta) + normal*np.cos(theta))*D
    strain = (0. if on_axis else row["radius_A"] / LENGTH_A) * np.cos(theta)
    if not np.isfinite(np.concatenate((energy, mu, strain))).all():
        raise ValueError("nonfinite geometry, potential or charge")

    def state(field, stress):
        p = softmax((-energy + field*mu - stress*CELL*strain) / KT)
        return float(p @ strain), float(p @ mu)

    start, p0 = state(-10e6, 0.)
    stop, p1 = state(20e6, 0.)

    def optimum(compliance):
        def score(stress):
            return stress * (state(20e6, stress)[0] - start - compliance*stress)
        # Shortening decreases with load (derivative = -v Var(e)/kBT).
        if stop <= start or stop-start < 1.e-12:
            return dict(stress_kPa=0., work_J_m3=0., stroke=0.)
        # Include both boundary values, and check against a grid.
        grid = np.linspace(0., 500000., 101)
        i = max(range(len(grid)), key=lambda k: score(grid[k]))
        result = minimize_scalar(lambda s: -score(s), method="bounded",
                                 bounds=(grid[max(0, i-1)], grid[min(len(grid)-1, i+1)]))
        if not result.success:
            raise ValueError("load bracket did not converge")
        best = max([float(grid[i]), float(result.x)], key=score)
        return dict(stress_kPa=best/1000, work_J_m3=score(best), stroke=score(best)/best if best else 0.)

    return dict(free=stop-start, delta_P_mC_m2=(p1-p0)/CELL*1000,
                rigid=optimum(0.), series=optimum(1/15e6))


def summarize(row):
    phi, raw, avg = potential(row)
    i = int(np.argmin(avg[:30]))
    radial = row["radial_D"]
    dz = 2*radial*np.cos(np.pi/4)*np.sin(phi[i])
    return dict(name=row["name"], sampled_min_deg=float(np.rad2deg(phi[i])),
                radial_D=radial, alternate_D=row["alternate_radial_D"],
                mirror_delta_D=float(dz), mirror_field_range_kBT=float(30e6*D*abs(dz)/KT),
                mirror_marker_swing=float(2*row["radius_A"]/LENGTH_A*np.sin(np.pi/4)*np.sin(phi[i])),
                raw_asymmetry_kJ_mol=float(np.max(abs(raw-raw[::-1]))),
                full=project(row), half=project(row, restricted=True),
                alternate=project(row, alternate=True), raw=project(row, raw_curve=True),
                reverse=project(row, angle=-45.), untilted=project(row, angle=0.),
                axle=project(row, on_axis=True))


def study(data):
    if (data.get("schema") != "quiet.rotors.v1" or data.get("status") != "Estimated"
            or data.get("admitted") is not False or data.get("grants") != []
            or [item["name"] for item in data["records"]] !=
            ["biphenyl", "2-CN", "3-CN", "4-CN", "2,3-CN", "2,6-CN"]):
        raise ValueError("need the complete unadmitted rotor inventory")
    rows = [summarize(r) for r in data["records"]]
    by_name = {r["name"]: r for r in rows}
    m = by_name["3-CN"]
    a, b = abs(m["full"]["free"]), abs(m["half"]["free"])
    scores = dict(asymmetric=sum(abs(by_name[k]["mirror_delta_D"]) > 1.2
                                 for k in ("2-CN", "3-CN", "2,3-CN")) >= 2,
                  symmetric=all(abs(by_name[k]["mirror_delta_D"]) < .3
                                for k in ("biphenyl", "4-CN", "2,6-CN")),
                  small=all(abs(r["full"]["free"]) < .02 for r in rows),
                  doubles=b > a and b >= 2*a)
    return dict(cell_nm3=1., span_nm=1., angle_deg=45., low_MVm=-10., high_MVm=20.,
                score=scores, rows=rows)


def profile(row):
    """Reduce the two-start profile with the frozen geometry and convergence tests."""
    if [p["target_deg"] for p in row["points"]] != list(range(0, 181, 15)):
        raise ValueError("missing relaxed angle")
    selected, gaps, errors = [], [], []
    for point in row["points"]:
        trials = point["trials"]
        if len(trials) != 2 or trials[0]["start"] == trials[1]["start"]:
            raise ValueError("two different starts required")
        valid = [x["dU_kJ_mol"] for x in trials if x["converged"] and 0 <= x["error_deg"] <= .15]
        if not valid or min(valid) < -.05 or not all(np.isfinite(valid)):
            raise ValueError("unresolved dihedral or reference state")
        selected.append(min(valid))
        gaps.append(max(valid) - min(valid))
        errors.extend(x["error_deg"] for x in trials)
    twist = abs((row["start_deg"]+90) % 180 - 90)
    projection = np.sqrt(2)*np.sin(np.deg2rad(twist))
    return dict(name=row["name"], planar_kJ_mol=min(selected[0], selected[-1]),
                mirror_D=abs(row["radial_D"]*projection), alternate_D=abs(row["alternate_D"]*projection),
                twist_deg=twist, max_error_deg=max(errors), largest_start_gap_kJ_mol=max(gaps),
                relaxed_kJ_mol=selected)


def relaxation(data):
    rows = [profile(row) for row in data["records"]]
    if [r["name"] for r in rows] != ["biphenyl", "2-CN", "3-CN", "4-CN", "2,3-CN", "2,6-CN",
                                    "N2-2,3-CN", "N2-3-CN", "3-CN-5-NH2"]:
        raise ValueError("incorrect or incomplete relaxed roster")
    m, d, n, a = [rows[i] for i in (2, 4, 6, 8)]
    cost = "planar_kJ_mol"
    scores = dict(relaxation=d[cost] < 89.48, crowded=d[cost] > m[cost] + 10.,
                  stator_cost=n[cost] <= d[cost] - 10., stator_moment=bool(n["mirror_D"] > 1.2),
                  donor_cost=abs(a[cost] - m[cost]) <= 5.,
                  donor_moment=bool(a["mirror_D"] >= 1.1*m["mirror_D"]))
    return dict(rows=rows, score=scores)
