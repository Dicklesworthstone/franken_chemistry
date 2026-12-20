"""Freeze the 21.5 Å unconfined exchange forecast from the old fixed-count windows."""

import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.special import logsumexp, softmax

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import grand_check as gc
import isobar
import populations
import score
import size_windows
import vapor_lock
import windows
from study import check, read_json, refusal, report

L, K = vapor_lock.L, vapor_lock.TOP
VAPOR, LIQUID, LAST = 10, 140, 199
STREAMS, PROPOSALS = 6, 144
STEPS, BLOCKS, WARMUP = 20000, 32, 20000


def fixed(means, z):
    """Predict log liquid/vapor odds without fitting an activity in any deletion."""
    logw = populations.weights(means)
    check(len(logw) == LAST + 1, "incomplete canonical support")
    logw += np.arange(len(logw)) * math.log(z / windows.PARAMS["activity"])
    return float(logsumexp(logw[K + 1 :]) - logsumexp(logw[: K + 1])), logw


def cost(prior):
    # Effective count diffusivity from observed trips, not a microscopic rate.
    gap = LIQUID - VAPOR
    old_time = prior["production_sweeps"] / prior["round_trips"]
    diffusivity = (88 - 8) ** 2 / old_time * PROPOSALS / 100
    trips = STREAMS * BLOCKS * STEPS * diffusivity / gap**2
    return {
        "small_sweeps_per_trip": old_time,
        "large_sweeps_per_trip": gap**2 / diffusivity,
        "trips": trips,
        "trips_half_mobility": trips / 2,
        "log_odds_se": prior["SE"] * math.sqrt(prior["round_trips"] / trips),
        "parallel_seconds": 264.4 * PROPOSALS / 100 * (L / prior["length_A"]) ** 3,
        "stream_timeout_s": 1200,
        "proposals": STREAMS * PROPOSALS * (WARMUP + BLOCKS * STEPS),
    }


def design():
    header, jobs, grid, _ = list(size_windows.cases())[-1]
    old = score.load_diagnostic("size.json")
    case = old["cases"][-1]
    large = case["large"]
    state = large["primary"]
    gas = score.load_diagnostic("vapor-lock.json")
    prior = score.load_diagnostic("crossing.json")
    t, z = gas["T_K"], gas["activity_A3_inv"]
    name = "N2.size.windows.json"
    blob = (HERE / "diagnostics" / name).read_bytes()
    check(
        hashlib.sha256(blob).hexdigest() == old["input_sha256"][name] == gas["source_sha256"]
        and case["resolved"] is prior["resolved"] is True
        and old["interaction"] == gas["interaction"] == header["interaction"] == prior["interaction"]
        and t == case["T_K"] == header["parameters"]["temperature"] == prior["T_K"]
        and gas["cutoff_A"] == grid["knots"][-1] == 9
        and gas["length_A"] == large["length_A"] == L == 21.5
        and gas["upper"] == state["split_after"] == K == 59
        and (state["low_peak"], state["high_peak"], jobs[-1]["n"]) == (VAPOR, LIQUID, LAST),
        "changed phase reference",
    )
    rows = gc.rows(read_json(blob)[-1], header)
    x = populations.validated_blocks(rows, (L,), jobs)[L]
    blocks = x.reshape(len(x), -1, x.shape[-1]).transpose(1, 0, 2)
    ratio, logw = fixed(blocks.mean(axis=0), z)
    se = float(gc.jackknife([fixed(b, z)[0] for b in gc.omissions(blocks)]))
    check(
        se > 0 and abs(fixed(blocks.mean(axis=0), state["activity_A3_inv"])[0]) < 1e-9,
        "inconsistent reference odds",
    )
    # Flatten through the liquid maximum, with a tilt toward slower dense
    # states. Leave the high-N tail alone. One identical bias for all runs.
    n = np.minimum(np.arange(LAST + 1), LIQUID)
    bias = logw[VAPOR] - logw[n] + 1.5 * n / LIQUID
    streams = [
        {
            "length": L,
            "temperature": t,
            "activity": z,
            "lower": 0,
            "upper": LAST,
            "initial": (VAPOR, LIQUID)[i % 2],
            "seed": (0x9E3779B1 * (12289 + i)) % 2**32,
            "warmup": WARMUP,
            "blocks": BLOCKS,
            "steps": STEPS,
            "proposals": PROPOSALS,
        }
        for i in range(STREAMS)
    ]
    budget = cost(prior)
    check(
        max(abs(bias)) < 20
        and budget["trips_half_mobility"] >= 100
        and budget["parallel_seconds"] < budget["stream_timeout_s"]
        and len({j["seed"] for j in streams}) == STREAMS,
        "unsupported bridge design",
    )
    return report(
        schema="fchem.n2.bridge-lock.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        references={
            k: score.DIAGNOSTICS[k] for k in ("size.json", "vapor-lock.json", "dilute.json", "crossing.json")
        },
        source_sha256=gas["source_sha256"],
        interaction=header["interaction"],
        cutoff_A=9,
        length_A=L,
        T_K=t,
        activity_A3_inv=z,
        split_after=K,
        reference_log_ratio=ratio,
        reference_se=se,
        reference_probability=softmax(logw).tolist(),
        edge_barrier_kT=state["edge_barrier_kT"],
        pressure_Pa=gas["pressure_Pa"],
        pressure_se_Pa=gas["SE_Pa"],
        equal_mass={key: state[key] for key in isobar.LIMITS},
        equal_mass_se={key: large["block_SE"][key] for key in isobar.LIMITS},
        cost=budget,
        limits={
            "trips": 100,
            "trips_per_stream": 5,
            "core_visits_per_stream": 100,
            "kish_per_phase": 1000,
            "balance_ESS": 100,
            "start_or_half_spread": 0.5,
            "absolute_log_odds": 0.5,
            "sigma": 3,
            "min_visits_each_0_to_3_per_stream": 100,
            "max_relative_pressure_se": 0.01,
            "relative_pressure": 0.02,
            "equal_mass_relative": isobar.LIMITS,
        },
        crossing={"bias": bias.tolist(), "vapor": VAPOR, "liquid": LIQUID},
        jobs=streams,
    ), grid


if __name__ == "__main__":
    try:
        print(json.dumps(design()[0], allow_nan=False, indent=2))
    except (ValueError, KeyError, TypeError, IndexError, OSError, ArithmeticError, RuntimeError) as exc:
        refusal(exc, "invalid exchange forecast", "Check the original windows and locked activity.")
