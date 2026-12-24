"""Finite-amplitude periodic audit of Q10 using harmonic balance with explicit nonlinear rates.

Use the constant generator as a preconditioner, not as the time-dependent physics.
All phase samples retain their coupled probabilities. No fitted scalar lag.
"""
from math import pi
from pathlib import Path
import runpy

import numpy as np
from scipy.sparse import coo_matrix, eye
from scipy.sparse.linalg import splu
from scipy.special import exprel

cluster = runpy.run_path(str(Path(__file__).with_name("cluster.py")))
check = cluster["check"]
drive = cluster["drive"]


def nonlinear(record, pair, linear, harmonics=6, samples=33):
    check(2 <= harmonics <= 12 and 2*harmonics < samples <= 97, "invalid harmonic budget")
    n = linear["n"]
    volume = n*cluster["CELL"]
    omega = 2*pi*linear["hz"]
    b, modulus = linear["B_Pa_s"], linear["Y_MPa"]*1.e6
    tension = linear["tension_kPa"]*1000
    p0, q, strain, mu, i, j, du, rate = cluster["generator"](
        record, pair, n, linear["mode"], linear["diffusion"], linear["medium"], linear["angle"], tension)
    nk = len(p0)
    m = len(i)
    inc = coo_matrix((np.r_[-np.ones(m), np.ones(m)], (np.r_[i, j], np.tile(np.arange(m), 2))),
                     shape=(nk, m)).tocsr()
    # For k=0 pin one entry of the correction, then remove its stationary component.
    pivot = int(np.argmax(p0))
    pin = coo_matrix(([rate], ([pivot], [pivot])), shape=q.shape).tocsc()
    factors = [splu((-q.T+pin).tocsc())]
    factors += [splu((1j*omega*k*eye(nk, format="csc")-q.T).tocsc()) for k in range(1, harmonics+1)]
    modes = np.arange(harmonics+1)
    phase = np.exp(2j*pi*np.outer(np.arange(samples)/samples, modes))
    synth = phase.copy()
    synth[:, 1:] *= 2
    force = 1j*omega*b*modes / (1+1j*omega*b*modes/modulus)
    delta_field = drive["AMP"]*phase[:, 1].real
    de = (strain[j]-strain[i])*volume/cluster["KT"]
    dp = (mu[j]-mu[i])/cluster["KT"]

    def correction(coef):
        p = p0 + (synth @ coef).real
        dynamic = (synth @ (force*(coef @ strain))).real
        jump = du + dynamic[:, None]*de - delta_field[:, None]*dp
        left = 1/exprel(jump) - 1/exprel(du)
        right = 1/exprel(-jump) - 1/exprel(-du)
        flux = rate*(p[:, i]*left - p[:, j]*right)
        rhs = phase.conj().T @ (inc @ flux.T).T / samples
        change = np.empty_like(coef)
        change[0] = factors[0].solve(rhs[0].real)
        for k in range(1, harmonics+1):
            change[k] = factors[k].solve(rhs[k])
        return change - change.sum(axis=1)[:, None]*p0

    coef = np.zeros((harmonics+1, nk), complex)
    for iteration in range(1, 41):
        updated = correction(coef)
        difference = float(np.max(abs(updated-coef)))
        coef = updated
        if difference < 2.e-13:
            break
    check(difference < 2.e-13, "periodic iteration not converged")
    p = p0 + (synth @ coef).real
    check(p.min() >= -1.e-10 and np.max(abs(p.sum(axis=1)-1)) < 1.e-10, "nonphysical periodic probabilities")
    count = 8192
    t = np.exp(2j*pi*np.outer(np.arange(count)/count, modes))
    t[:, 1:] *= 2
    field = drive["BIAS"]+.5*drive["AMP"]*t[:, 1].real
    total_motion = (coef @ strain)/(1+1j*omega*b*modes/modulus)
    stress = (t @ (force*(coef @ strain))).real
    dot_strain = (t @ (1j*omega*modes*total_motion)).real
    electric = coef @ mu/volume
    electric[1] += .5*drive["AMP"]*drive["PERM"]
    power = (t @ (1j*omega*modes*electric)).real * field
    net = float(power.mean()/linear["hz"])
    output = float((stress**2).mean()/b/linear["hz"])
    gross = float(np.maximum(power, 0.).mean()/linear["hz"])
    returned = gross-net
    check(net >= output > 0 and abs(output - np.mean((tension+stress)*dot_strain)/linear["hz"]) < 1.e-8,
          "nonpassive or inconsistent periodic work")
    return dict(harmonics=harmonics, samples=samples, iterations=iteration, correction=difference,
                min_probability=float(p.min()), min_tension_kPa=float(tension + stress.min())/1000,
                B_Pa_s=b, travel_pp=float(np.ptp((t @ total_motion).real)), output_J_m3=output,
                net_J_m3=net, gross_J_m3=gross, returned_J_m3=returned, eta_95=output/(net+.05*returned),
                relative_to_linear=output/linear["output_J_m3"])
