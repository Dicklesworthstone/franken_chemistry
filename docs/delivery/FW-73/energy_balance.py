"""Independent check of FW-73.01 in temperatures and stored energy. No imports from either solver.

This is a numerical comparison of one assumed homogeneous layer with one insulated face.
Temperatures are Celsius, differences kelvin, masses kg per square metre, energies J per
square metre. Only monotone heating or monotone cooling from a fully liquid start is used.
"""
import hashlib
import json
import pathlib
import tomllib
from functools import lru_cache
from math import isfinite

import numpy as np
from scipy.linalg import solveh_banded

HERE = pathlib.Path(__file__).resolve().parent
SCENARIO = (HERE / "scenario.toml").read_bytes()
if hashlib.sha256(SCENARIO).hexdigest() != "9fb6c9dcd7bb0b6fb85e4ce5240dc553e94295210b94e028ad512ac1394a7c1d":
    raise ValueError("Expected the frozen FW-73.01 layer and contacts")
RAW = tomllib.loads(SCENARIO.decode())
FOAM, CONTACT, RECHARGE, REF = [
    {k: row["value"] for k, row in RAW[section].items()}
    for section in ("foam", "contact", "recharge", "reference_candidate")
]
BASE = REF["melting_point_C"], REF["fusion_heat_J_g"]
ROOM, SKIN = RECHARGE["room_C"], CONTACT["temperature_C"]
CLOSE = RAW["grid"]["stated_resolution"]
HEATS = RAW["grid"]["fusion_heat_J_g"]


@lru_cache(maxsize=600)
def direct(tm, fusion, seconds, cooling=False):
    if not all(isfinite(x) for x in (tm, fusion, seconds)) or seconds <= 0 or fusion < 0:
        raise ValueError("Expected finite inputs, a positive dwell and a nonnegative fusion heat")
    n = RAW["grid"]["cells"] // (2 if cooling else 1)
    first, bath = (SKIN, ROOM) if cooling else (ROOM, SKIN)
    film = RECHARGE["surface_resistance_m2K_W"] if cooling else CONTACT["resistance_m2K_W"]
    width = FOAM["melting_width_K"]
    dx = FOAM["thickness_m"] / n
    mass = FOAM["density_kg_m3"] * dx
    cp = mass * FOAM["specific_heat_J_kgK"]
    latent = mass * 1000 * fusion * FOAM["pcm_mass_fraction"]
    across = FOAM["conductivity_W_mK"] / dx
    surface = 1 / (film + .5 / across)

    def liquid(t):
        return np.clip((t - tm) / width + 0.5, 0, 1)

    def contents(t):
        return cp * (t - first) + latent * (liquid(t) - liquid(first))

    if cooling and liquid(first) != 1:
        raise ValueError("not fully liquid at the specified start")
    # Solve for T at the end of a step. The slope of stored energy is the
    # sensible capacity plus a latent term inside the melting interval.
    t = np.full(n, float(first))
    e = contents(t)
    total = 0.0
    elapsed = 0
    while elapsed < seconds:
        base = 60 if cooling else 1 if elapsed < 60 else 10 if elapsed < 1800 else 120
        dt = min(seconds - elapsed, base)
        conduction = across * dt
        outside = surface * dt

        def loss(u, e=e, conduction=conduction, outside=outside):
            r = contents(u) - e
            transfer = conduction * (u[1:] - u[:-1])
            r[1:] += transfer
            r[:-1] -= transfer
            r[0] += outside * (u[0] - bath)
            return r

        tri = np.empty((2, n))
        tri[1] = -conduction
        u = t
        for _ in range(32):
            r = loss(u)
            norm = np.max(abs(r))
            # Tiny residuals of the same sign can accumulate in a long dwell.
            # Check the whole layer as well as each cell at every time step.
            if norm < 1e-8 and abs(r.sum()) < 1e-7:
                break
            slope = (abs(u - tm) < width / 2) * (latent / width)
            tri[0] = cp + 2 * conduction + slope
            tri[0, 0] += outside - conduction
            tri[0, -1] -= conduction
            move = solveh_banded(tri, r, lower=True, check_finite=True)
            candidate = u - move
            for _ in range(17):
                if np.max(abs(loss(candidate))) < norm:
                    break
                candidate = (candidate + u) / 2
            else:
                raise ArithmeticError(("no descent", tm, fusion, elapsed, norm))
            u = candidate
        else:
            raise ArithmeticError(("did not converge", tm, fusion, elapsed))
        if np.min((t - u) if cooling else (u - t)) < -1e-8:
            raise ArithmeticError("temperature reversal")
        t, e = u, contents(u)
        total += outside * (bath - u[0])
        elapsed += dt
    residual = float(abs(e.sum() - total))
    if residual > .001:
        raise ArithmeticError(("failed energy balance", residual))
    value = 1 - liquid(t).mean() if cooling else e.sum() / 1000
    return float(value), residual


def interpolate(x, axis, values):
    if not axis[0] <= x <= axis[-1]:
        raise ValueError("outside grid")
    for left, right, low, high in zip(axis, axis[1:], values, values[1:]):
        if left <= x <= right and right > left:
            return low + (x - left) / (right - left) * (high - low)
    raise ValueError("no bracket")


def published():
    raw = (HERE / "result.json").read_bytes()
    if hashlib.sha256(raw).hexdigest() != "aa95a41435d674a4cbbe511e6db6ec5a6e6552d75c96e49a2fc9b37166765bf5":
        raise ValueError("Expected the original published sweep")
    return json.loads(raw)


def audit(doc):
    """Independently reconstruct the interpolation, then bracket each choice with two direct runs."""
    records = []
    errors = []

    def run(*args):
        x, residual = direct(*args)
        errors.append(residual)
        return x

    def record(name, fixed, published, recomputed, tolerance, evaluate):
        a, b = (evaluate(published + k * tolerance) for k in (-1, 1))
        records.append({
            "decision": name, "fixed": fixed, "expected": published, "recomputed": recomputed,
            "difference": recomputed - published, "resolution": tolerance,
            "lower": a, "upper": b, "reproduced": abs(recomputed - published) <= .002,
            "bracketed": a <= 0 <= b,
        })

    for dwell in CONTACT["dwells_s"]:
        def row(temp, dwell=dwell):
            a = int(temp)
            return [interpolate(temp, [a, a + 1], [run(k, h, dwell) for k in (a, a + 1)]) for h in HEATS]

        goal = interpolate(BASE[1], HEATS, row(BASE[0]))
        for offset in (-1, 0, 1, 2, 3):
            t = BASE[0] + offset
            needed = interpolate(goal, row(t), HEATS)
            reported = doc["contact"][str(dwell)]["needed_J_g"][str(float(offset))]

            def deficit(fusion, t=t, dwell=dwell):
                return run(t, fusion, dwell) - run(*BASE, dwell)

            record(f"heat {dwell} s", offset, reported, needed, CLOSE["fusion_heat_J_g"], deficit)
    for f_index, h in enumerate(HEATS):
        dt = RAW["grid"]["recharge_melting_point_C"]["step"]
        span = [k * dt for k in range(9)]
        duration = RECHARGE["duration_s"]
        samples = [run(ROOM + x, h, duration, True) for x in span]
        for target in RECHARGE["thresholds"]:
            needed = interpolate(target, samples, span)
            reported = doc["recharge"]["melting_point_minus_room_K_needed"][str(target)][f_index]

            def deficit(margin, h=h, duration=duration, target=target):
                return run(ROOM + margin, h, duration, True) - target

            record(f"recharge {target}", h, reported, needed, CLOSE["melting_point_K"], deficit)
    return records, max(errors)
