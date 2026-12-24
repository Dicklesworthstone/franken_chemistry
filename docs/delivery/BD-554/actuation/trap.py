"""Q16. Necessary energy to leave a finite-range interface once charge stays zero."""
from math import isclose, isfinite, sqrt
from pathlib import Path
import runpy


contact = runpy.run_path(str(Path(__file__).with_name("contact.py")))
KP, KL, MP, ML, GAP, surface = (contact[k] for k in ("KP", "KL", "MP", "ML", "GAP", "surface"))
K = KP*KL/(KP+KL)


def wells(work_uJ, width_um):
    """Stationary values of U minimized over all configurations at fixed x-y.

    In the attractive zone let s=(x-y-gap+width)/width. At a stationary point
    K*(gap-width+width*s) = 6*W*s*(1-s)/width.
    """
    if not (0 <= work_uJ <= 3. and 5 <= width_um < GAP*1.e6):
        raise ValueError("unsupported adhesion or range")
    w, a = width_um*1.e-6, work_uJ*1.e-6
    onset = K*w*(sqrt(GAP)+sqrt(GAP-w))**2/6.
    if isclose(a, onset, rel_tol=1.e-10):
        raise ValueError("undecided degenerate stationary point")

    def extremum(s):
        separation = GAP - w + s*w
        x, y = K*separation/KP, -K*separation/KL
        force, adhesion, _ = surface(x-y-GAP, 0., a, 0., w)
        residual = max(abs(KP*x + force), abs(KL*y - force))
        if not 0. < s < 1. or residual > 1.e-10:
            raise ValueError("unresolved static balance")
        return dict(s=s, x_um=x*1.e6, y_um=y*1.e6, force_error_N=residual,
                    potential_nJ=(.5*(KP*x*x+KL*y*y)+adhesion)*1.e9)

    info = dict(critical_uJ=onset*1.e6, adhesion_uJ=work_uJ, width_um=width_um, attached=a > onset)
    if a > onset:
        b = 1.-K*w*w/(6*a)
        c = K*w*(GAP-w)/(6*a)
        high = .5*(b+sqrt(b*b-4*c))
        saddle, well = extremum(c/high), extremum(high)
        if not (saddle["s"] < well["s"] and well["potential_nJ"] < saddle["potential_nJ"]):
            raise ValueError("stationary points out of order")
        info.update(saddle=saddle, well=well, depth_nJ=saddle["potential_nJ"]-well["potential_nJ"])
    return info


def classify(row):
    x, u, y, v = row["terminal"]
    a, loss, width = [row[k]*1.e-6 for k in ("adhesion_uJ", "loss_uJ", "width_um")]
    z = (x-y-GAP)/width+1.
    _, p, _ = surface(x-y-GAP, u-v, a, loss, width)
    energy = 1.e9*(.5*(MP*u**2+ML*v**2+KP*x**2+KL*y**2)+p)
    if not isfinite(energy) or abs(energy-row["remaining_nJ"]) > 1.e-5:
        raise ValueError("inconsistent final energy")
    model = wells(row["adhesion_uJ"], row["width_um"])
    distance = margin = None
    fate = "no_well"
    if model["attached"]:
        margin = model["saddle"]["potential_nJ"]-energy
        distance = width*(z-model["saddle"]["s"])*1.e6
        # Require separation from both boundaries. The thresholds here are numerical
        # guards, not rigorous discretization error bounds.
        if abs(distance) < .01 or margin < max(.1, 10.e9*abs(row["residual_J"])):
            fate = "unresolved"
        else:
            fate = "trapped" if distance > 0 else "excluded"
    return dict(adhesion_uJ=row["adhesion_uJ"], loss_uJ=row["loss_uJ"], damping_Ns_m=row["damping_Ns_m"],
                terminal_s=z, total_nJ=energy, saddle_margin_nJ=margin, inward_um=distance, outcome=fate)


def study(history):
    default = wells(.5, 20.)
    wide = wells(.5, 40.)
    results = {name: [classify(t) for t in history[name]] for name in ("control", "skin", "fine", "sensitivity")}
    def captured(i):
        return all(results[group][i]["outcome"] == "trapped" for group in ("skin", "fine"))

    score = dict(onset=.20 < default["critical_uJ"] < .40, fast=captured(0), damped=captured(1),
                 wider_no_well=not wide["attached"], history=default["attached"] and
                 results["sensitivity"][0]["outcome"] == "excluded")
    return dict(score=score, effective_N_m=K, nominal=default, wider=wide, histories=results)
