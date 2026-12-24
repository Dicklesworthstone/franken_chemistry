"""Q23. What survives averaging of the offset chromophores and a finite host budget?"""
from fractions import Fraction
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import softmax

evaluate = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
anchor, tasks, host = [evaluate["model"](m) for m in ("anchor", "tasks", "host")]
drive = anchor["drive"]
KT, CELL, check = [anchor[k] for k in ("KT", "CELL", "check")]


def material():
    rows = evaluate["replay"]["envelope"]("host.json")["rows"]
    for r, (key, args) in zip(rows, host["settings"](), strict=True):
        check(r["key"] == key and r["args"] == args and r["refusal"] is None and
              r["claim_class"] == ("NoClaim" if key == "fragment" else "Estimated"), "host receipt changed")
    structure = rows[0]["values"]
    check(structure["formula"] == "C16H6N4" and structure["molecule"] == anchor["load"]()["N2-45"]["id"]
          and structure["charge"] == 0 and structure["molar_mass"]["unit"] == "g/mol", "fragment changed")
    mass = float(structure["molar_mass"]["hi"])*1.e-3
    network = tasks["budget"](rotor_mass=mass)
    tg = []
    for r in rows[1:-1]:
        args, values = r["args"], r["values"]
        tc = int(args[args.index("--fully-cured-tg-k")+1])
        p = Fraction(args[args.index("--conversion")+1])
        shift = p/(2-p)
        temperature = 220+(tc-220)*shift
        bounds = values["predicted_tg"]["quantity"]
        check(Fraction(bounds["lo"]) == temperature == Fraction(bounds["hi"]) and
              bounds["unit"] == "K", "cure law mismatch")
        tg.append(dict(final_K=tc, p=float(p), predicted_K=float(temperature),
                       phantom_MPa=tasks["budget"](rotor_mass=mass, conversion=float(p))["phantom_scale_MPa"]))
    k = rows[-1]["values"]["conductivity"]["hashin_shtrikman_enclosure"]
    limits = [float(Fraction(k[s])) for s in ("lo", "hi")]
    check(1/(.7/.2+.3/.5) <= limits[0] <= limits[1] <= .7*.2+.3*.5, "thermal ordering")
    return dict(network=network, illustrative_cure=tg, separate_thermal_W_mK=limits)


def mean_span(g, h=3.):
    _, u, e, _ = anchor["coordinates"](g, h)
    return float(-10*softmax(-u)@e)


def populations(g, fraction, reverse, span, alternate=False, h=3.):
    if not (0 <= fraction <= 1 and type(reverse) is bool):
        raise ValueError("invalid population or wiring")
    for weight, offset, sign in ((fraction, h, 1), (1.-fraction, -h, -1 if reverse else 1)):
        if weight:
            angle, u, strain, moment = anchor["coordinates"](g, offset, alternate=alternate, span=span)
            # Using signed moment reverses both DC and AC, and exactly transforms
            # the measured displacement charge to the upstream port convention.
            yield weight, (angle, u, strain, moment*sign)


def mixture(g, modulus, span, fraction, reverse=False, *, alternate=False, volume=1., h=3., diffusion=1.e4):
    pairs = list(populations(g, fraction, reverse, span, alternate, h))
    coeffs = sum(w*np.array(drive["susceptibility"](*f, False, diffusion, 10., modulus, 5.e4, CELL*volume))
                 for w, f in pairs)
    ports = drive["ports"](*coeffs, 10., 5.e4)
    return dict(fraction=fraction, separate_polarity=reverse, h_A=h, Y_MPa=modulus/1.e6, span_A=span,
                volume_nm3=volume, alternate=alternate, diffusion=diffusion, hz=10., **ports)


def endpoints(g, modulus, span, fraction=1., reverse=False, *, alternate=False, volume=1., h=3.):
    parts = list(populations(g, fraction, reverse, span, alternate, h))

    def mean(field, stress):
        return sum(w*float(softmax(-u+(field*mu-stress*CELL*volume*e)/KT)@e)
                   for w, (_, u, e, mu) in parts)
    base = mean(-1.e7, tasks["PRELOAD"])

    def stroke(stress):
        return mean(2.e7, tasks["PRELOAD"]+stress)-base-stress/modulus
    details = tasks["sizing"](stroke, modulus) if stroke(0.) > 1.e-9 else None
    return dict(span_A=span, Y_MPa=modulus/1.e6, volume_nm3=volume, h_A=h, fraction=fraction, reverse=reverse,
                alternate=alternate, signed_free=stroke(0.), rating=details)


def heat(response, conductivity, thickness_mm, leakage):
    # Uniform source, isothermal faces. Exclude the external driver and receiving damper.
    loss = (response["net_J_m3"]-response["output_J_m3"])*response["hz"]
    leak = leakage*(drive["BIAS"]**2+.5*drive["AMP"]**2)
    temperature = [(loss+leak)*(thickness_mm*.001)**2/(8*k) for k in conductivity[::-1]]
    source = response["net_J_m3"]+.05*response["returned_J_m3"]+leak/response["hz"]
    return dict(leak_S_m=leakage, thickness_mm=thickness_mm, internal_W_m3=loss, leakage_W_m3=leak,
                midplane_rise_K=temperature, source_with_separate_leak_J_m3=source,
                efficiency=response["output_J_m3"]/source)


def study():
    g = anchor["load"]()["N2-45"]["grids"][0]
    mat = material()
    y = mat["network"]["phantom_scale_MPa"]*1.e6
    span = mean_span(g)
    samples = [mixture(g, y, span, f, reverse) for reverse in (False, True) for f in (1., .9, .75, .5, .0)]
    aligned, mixed, _, half, _, _, _, _, separate, _ = samples
    key = "output_J_m3"
    sizing = [endpoints(g, y, span), endpoints(g, y, span, .9), endpoints(g, y, span, .5, reverse=True),
              endpoints(g, 15.e6, 10.), endpoints(g, 15.e6, span), endpoints(g, y, span, alternate=True),
              endpoints(g, y, span*2., volume=2.), endpoints(g, y, span, h=1.), endpoints(g, y, span, h=4.)]
    base = sizing[0]["rating"]
    score = dict(stiffness=y < 11.e6, cancels=half[key] < aligned[key]*.01,
                 dilution=.55 < mixed[key]/aligned[key] < .75,
                 opposite=abs(separate[key]/aligned[key]-1.) < .01, pad=base["pad"]["min_cm3"] > 10.,
                 knuckle=base["knuckle"]["fixed_peak_mm"] < 1.)
    thermal = [heat(aligned, mat["separate_thermal_W_mK"], h, s) for h in (.1, 10.)
               for s in (0., 1.e-10, 1.e-8)]
    result = dict(score=score, host=mat, cases=samples, endpoint=sizing, thermal=thermal)
    return evaluate["report"]("film", ["FILM_FORECAST.md", "host.json", "anchor.json"], Q23=result)


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "film.json"))
