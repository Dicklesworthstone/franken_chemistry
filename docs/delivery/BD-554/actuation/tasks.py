"""Relate the row to a rising finger load and dry network mass balance, without a material fit."""
from math import isfinite, pi
from pathlib import Path
import runpy

import numpy as np
from scipy.optimize import brentq, minimize_scalar
from scipy.special import softmax

HERE = Path(__file__).resolve().parent
rows = runpy.run_path(str(HERE / "rows.py"))
strip = runpy.run_path(str(HERE / "strip.py"))
network = runpy.run_path(str(HERE.parent / "reversible.py"))
periodic = runpy.run_path(str(HERE / "periodic.py"))
cluster = periodic["cluster"]
CELL, KT, NA = (rows[k] for k in ("CELL", "KT", "NA"))
T = 298.15
R = KT*NA/T
PRELOAD = 50000.
RETURN = 250000.
ROTOR_MASS = (12*12.011 + 6*1.008 + 4*14.007)/1000   # kg/mol, C12H6N4


def budget(partner=.400, density=1000., conversion=1., loading=1., rotor_mass=ROTOR_MASS):
    """One rotor per 1/loading nm³. A and B each carry four complementary sites."""
    if not (all(isfinite(v) and v > 0 for v in (partner, density, conversion, loading, rotor_mass))
            and conversion <= 1):
        raise ValueError("invalid mass balance")
    demand = loading/(CELL*NA*density)
    mass_share = rotor_mass*demand
    if mass_share >= 1.:
        raise ValueError("no host mass available")
    sites = .5*(1.-mass_share)*4/partner
    gel, junctions, strands, phantom = network["backbone"](conversion*sites, sites, sites, 4, 4, .5)
    return dict(density_kg_m3=density, partner_g_mol=partner*1000, conversion=conversion, loading_nm3=loading,
                rotor_g_mol=rotor_mass*1000, rotor_mol_kg=demand, rotor_mass_share=mass_share,
                sites_each_mol_kg=sites, gel_of_host=gel, junctions_mol_kg=junctions, strands_mol_kg=strands,
                phantom_mol_kg=phantom, phantom_scale_MPa=3*phantom*density*R*T/1.e6,
                required_phantom_mol_kg=15.e6/(3*density*R*T))


def law(record, pair, n, modulus=15.e6, transmission=1., mode="atomic"):
    """Series response at a common stress. A marker transmission factor scales both conjugate terms."""
    if not (isinstance(n, int) and 1 <= n <= 64 and 0 < transmission <= 1 and 0 < modulus <= 1.e10):
        raise ValueError("invalid row length, modulus or displacement transmission")
    moments = np.array(record["moments_D"])
    marker = np.array(record["marker_A"])
    strain = transmission*(marker[:, 1]-marker[:, 2]) / (10*np.sqrt(2.))
    moment = rows["D"]*(moments[:, 1]+moments[:, 2])/np.sqrt(2.)
    onsite = np.array(record["U_kJ_mol"])*1000/(NA*KT)
    interaction = rows["coupling"](moments, pair, mode, 3.)
    # Stable positive transfer recursion for this small energy range. Differentiate
    # the partition sum by carrying the conditional mean of total strain.
    matrix = np.exp(-interaction + interaction.min())

    def mean(field, stress):
        site = softmax(-onsite + (moment*field-strain*stress*CELL)/KT)
        prob = site
        total = site * strain
        for _ in range(n-1):
            prob = (prob @ matrix) * site
            total = (total @ matrix)*site + prob*strain
            mass = prob.sum()
            if mass < 1.e-100:
                raise ValueError("ill-conditioned open row")
            prob = prob / mass
            total /= mass
        return float(total.sum()/n)

    start = mean(-1.e7, PRELOAD)

    def stroke(increment):
        return mean(2.e7, PRELOAD+increment) - start - increment/modulus

    return stroke


def size(record, pair, n, *, modulus=15.e6, transmission=1., mode="atomic"):
    stroke = law(record, pair, n, modulus=modulus, transmission=transmission, mode=mode)
    return dict(name=record["name"], axis=pair["axis"], gap_A=pair["spacing_A"], n=n, mode=mode,
                Y_MPa=modulus/1e6, transmission=transmission, **sizing(stroke, modulus))


def sizing(stroke, modulus):
    """Rate a decreasing quasi-static stroke law including series and return motion."""
    free = stroke(0.)
    if free <= 0:
        raise ValueError("selected orientation does not contract")
    block = brentq(stroke, 0., modulus*free*1.01)

    def rating(q):
        e = stroke(q)
        return (q-RETURN*e)*e

    optimum = minimize_scalar(lambda q: -rating(q), bounds=(0., block), method="bounded")
    if not optimum.success or -optimum.fun < max(rating(q) for q in np.linspace(0., block, 51)):
        raise ValueError("unresolved useful stress maximum")
    e = stroke(optimum.x)
    ftip = strip["LOADED"]*strip["TARGET"]

    def fixture(gear, eta=strip["ETA"], length=.05, volume=5.e-6):
        force = ftip*gear
        travel = strip["TARGET"]/gear + force/strip["SERIES"]
        need = force*travel/eta
        area = volume/length

        def difference(tip):
            pull = tip*strip["LOADED"]*gear
            ask = (tip/gear + pull/strip["SERIES"]) / length
            return ask - stroke(RETURN*ask + pull/(area*eta))
        root = brentq(difference, 0., .02)
        return dict(gear=gear, eta=eta, force_N=force, travel_mm=travel*1000,
                    demand_J_m3_at_5cm3=need/volume, best_length_mm=travel/e*1000,
                    best_section_mm2=force/(eta*(optimum.x-RETURN*e))*1.e6,
                    min_cm3=need/(-optimum.fun)*1.e6, fixed_length_mm=length*1000,
                    fixed_peak_mm=root*1000)

    return dict(free=free, block_kPa=block/1e3,
                rated_kPa=optimum.x/1e3, rated_strain=e, capacity_J_m3=-optimum.fun,
                pad=fixture(1.), knuckle=fixture(strip["G"]), pad70=fixture(1., eta=.7),
                elbow_static_L=1000*7.0632*pi/2/(-optimum.fun))


def study(data):
    main = data["records"][0]
    pair = next(p for p in main["pairs"] if p["axis"] == "v" and p["spacing_A"] == 10.)
    nonlinear = periodic["nonlinear"](main, pair, cluster["response"](main, pair))
    three, eight = size(main, pair, 3), size(main, pair, 8)
    nominal = budget()
    comparisons = [size(main, pair, 3, **settings) for settings in
                   (dict(mode="none"), dict(mode="point"), dict(transmission=.5),
                    dict(modulus=1.e6), dict(modulus=nominal["phantom_scale_MPa"]*1.e6))]
    comparisons += [size(main, p, 3) for p in main["pairs"] if p["axis"] == "u" or p["spacing_A"] != 10.]
    scores = dict(linear_within5=abs(nonlinear["relative_to_linear"]-1.) < .05,
                  no_slack=nonlinear["min_tension_kPa"] > 0, trimer_pad=bool(three["pad"]["min_cm3"] > 5),
                  trimer_knuckle=bool(three["knuckle"]["min_cm3"] > 5),
                  eight_pad=bool(eight["pad"]["min_cm3"] > 5), network_below=bool(nominal["phantom_scale_MPa"] < 15))
    return dict(score=scores, finite_trimer=nonlinear, trimer=three, eight=eight, variants=comparisons,
                mass=nominal, host_cases=[budget(partner=m, conversion=c) for m in (.25, .4, .6)
                                           for c in (1., .95, .85, .6, .3)])
