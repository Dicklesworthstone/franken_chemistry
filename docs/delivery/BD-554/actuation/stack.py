"""Q48. What the voltage rails see and what the two thermal paths require."""
from math import isfinite, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.linalg import solve_banded

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
micro = ev["model"]("microstack")
check, eps = micro["check"], micro["net"]["EPS"]
N, H, FOIL, A = 4000, 5.e-6, 100.e-9, 30.e-6
ACTIVE = N*H*A


def cooling(length, area, power, k=.27, cells=128):
    """Symmetric slab of full length along the chosen direction. Two faces of same area."""
    check(all(isfinite(x) and x > 0. for x in (length, area, power, k)) and 8 <= cells <= 512
          and cells % 2 == 0, "invalid steady thermal screen")
    delta = length*power/(8.*k*area)
    # Boundary nodes fixed at the sink. Interior control volumes each see P/cells.
    ab = np.zeros((3, cells-1))
    ab[0, 1:] = ab[2, :-1] = -1.
    ab[1] = 2.
    profile = solve_banded((1, 1), ab*(k*area*cells/length), np.full(cells-1, power/cells))
    check(abs(max(profile)-delta) < 1.e-9 and abs(profile[0]*k*area*cells/length+power/(2*cells)-power/2)
          < 1.e-10, "profile or boundary flux mismatch")
    return dict(length_mm=length*1.e3, area_each_mm2=area*1.e6, conductivity_W_mK=k,
                rise_K=delta, finite_K=max(profile), flux_W_m2=power/(2*area),
                boundary_for_10K_W_m2K=power/(2.*area*(10.-delta)) if delta < 10. else None)


def series(d_nm, kappa):
    check(0. < d_nm <= 100. and 1. <= kappa <= 100., "invalid passive capacitance")
    return 2*d_nm*1.e-9/(H*kappa)


def loss(field, volume, permittivity, source, conductivity=1.e-9):
    second = np.trapezoid(field**2)/(len(field)-1)
    amount = second*volume
    check(amount > 0. and source > 0. and conductivity > 0., "missing loss scale")
    sigma10 = .10*source/amount
    return dict(peak_MVm=max(abs(field))*1.e-6, rms_MVm=sqrt(second)*1.e-6, volume_mm3=volume*1.e9,
                test_S_m=conductivity, test_power_W=conductivity*amount,
                sigma10_S_m=sigma10, test_relaxation_ms=1000*permittivity/conductivity,
                sigma10_relaxation_ms=1000*permittivity/sigma10,
                fast_at_test=permittivity/conductivity <= .070, fast_at_10pct=permittivity/sigma10 <= .070)


def characterize(result, control, d_nm, kappa):
    """Use exact equivalence of ideal series pairs at fixed active and transverse area."""
    ratio = series(d_nm, kappa)
    check(abs(ratio-series(5., 3.)) < 1.e-15, "different ratio needs new mechanics")
    wave = result["wave"]
    q = np.array(wave["port_mC"])*.001
    displacement = q/(N*A)
    field = np.array(wave["field_MVm"])*1.e6
    applied = np.array(wave["applied_MVm"])*1.e6
    passive = displacement/(eps*kappa)
    total = H*field+2*d_nm*1.e-9*passive
    voltage_error = max(abs(H*applied-total))
    spent = (total[:-1]+total[1:])@np.diff(q)*.5
    firm, soft = result["cycles"][3:5]
    check(abs(spent-sum((c["gross_mJ"]-c["returned_mJ"])*.001 for c in (firm, soft))) < 2.e-6
          and voltage_error < 1.e-9, "inconsistent fields or terminal work")
    source = control["source95_W"]
    active = loss(field, ACTIVE, eps*3., source)
    layer = loss(passive, 2*N*A*d_nm*1.e-9, eps*kappa, source)
    pressure = max(displacement**2/(2.*eps*kappa))
    thickness = N*(H+2*d_nm*1.e-9)+(N+1)*FOIL
    total_mass = ACTIVE*1200.+(N+1)*FOIL*A*2700.+2*N*A*d_nm*1.e-9*2000.
    heat = control["angular_W"]
    return dict(n=len(q), passive_nm=d_nm, kappa=kappa, ratio=ratio, peak_pressure_kPa=pressure*.001,
                pressure_over_shear=pressure*.001/max(abs(result[k]) for k in ("min_shear_kPa", "max_shear_kPa")),
                max_passive_V=max(abs(passive))*d_nm*1.e-9, max_error_V=voltage_error,
                input_mJ=spent*1000, active=active, layer=layer, heating_W=heat,
                total_height_mm=thickness*1.e3, mass_g=total_mass*1.e3,
                side=cooling(sqrt(A), thickness*sqrt(A), heat), end=cooling(thickness, A, heat))


def study():
    mat = micro["net"]["source"]()[.32]
    control = ev["replay"]["envelope"]("cadence.json")["Q46"]["groups"][0][-1]
    check(control["law"] == "B" and control["fraction"] == .1, "wrong surface")
    rows = []
    for fine in (False, True):
        result = micro["run"](mat, "B", .1, duration=70., fine=fine, wave_cycle="pair", dense_wave=True)
        micro["skin"]["resolved"](micro["summary"](result, .32, "B", .1), control)
        rows.append([characterize(result, control, d, k) for d, k in ((5., 3.), (20., 12.), (50., 30.))])
    for a, b in zip(*rows, strict=True):
        check(abs(a["input_mJ"]-b["input_mJ"]) < .0002 and
              all(abs(a[part]["rms_MVm"]/b[part]["rms_MVm"]-1.) < 1.e-5 for part in ("active", "layer")),
              "charge or field not resolved")
    base, _, high = rows[1]
    score = dict(field=high["layer"]["peak_MVm"] < 25., pressure=base["pressure_over_shear"] > 3.,
                 perturbation=base["layer"]["test_power_W"] < .05*base["heating_W"],
                 active=base["active"]["sigma10_S_m"] > 1.e-10,
                 distance=base["end"]["rise_K"] > 40. and base["side"]["rise_K"] < 6.,
                 rejection=base["side"]["boundary_for_10K_W_m2K"] > 100.)
    return ev["report"]("stack", ["STACK_FORECAST.md", "cadence.json", "coupled.json", "microstack.json"],
                        Q48=dict(score=score, cases=rows[0], fine=rows[1]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "stack.json"))
