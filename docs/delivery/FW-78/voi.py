#!/usr/bin/env python3
"""FW-78.06: Expected Value of Information (EVPI & EVSI) ranking of BD-561 leads within each decision.

Standard library only (`python3 -I`).
- Computes EVPI by Monte Carlo (10,000 draws, fixed seed) over the decision's utility function.
- Integrates Gaussian measurement probabilities over nested bins for every state of that same
  ensemble. The reported sample information is for a binned reading, a lower bound on the value
  of seeing the continuous reading under that empirical prior.
- Refuses any attempt to compare or rank leads across different decisions (`FCHEM-GYM-CROSS-DECISION`)
  and refuses any numerical defect with EVSI > EVPI (`FCHEM-GYM-EVSI-EXCEEDS-EVPI`).
- J-A utility reads the exact refined FW-77.02 bilinear grid (`docs/delivery/FW-77/touch_grid.json`
  and `docs/delivery/FW-73/scenario.toml`, matching `annex/fchem-rung-meso/src/decide_touch.rs` after aa6e80c1).
- Emits one §56.0 JSONL line per (lead, decision) to `docs/delivery/FW-78/voi_log.jsonl`.
"""

from __future__ import annotations

import argparse
import bisect
import datetime as dt
import hashlib
import json
import math
import operator
import random
import re
import statistics
import subprocess
import time
import tomllib
from dataclasses import dataclass, field
from itertools import chain
from pathlib import Path
from typing import Any, Callable

REPO_ROOT = Path(__file__).resolve().parents[3]
FW78_DIR = Path(__file__).resolve().parent
FW73_DIR = REPO_ROOT / "docs/delivery/FW-73"
FW77_DIR = REPO_ROOT / "docs/delivery/FW-77"
DEFAULT_VOI_MD = FW78_DIR / "VOI.md"
DEFAULT_VOI_LOG = FW78_DIR / "voi_log.jsonl"

CODE_CROSS_DECISION = "FCHEM-GYM-CROSS-DECISION"
CODE_EVSI_EXCEEDS_EVPI = "FCHEM-GYM-EVSI-EXCEEDS-EVPI"

DEFAULT_SEED = 20261222
DEFAULT_DRAWS = 10_000
DEFAULT_BINS = 64
DEFAULT_REPEATS = 5
SUPERCOOLING_K = 2.0
RECHARGE_TARGET = 0.90
RECHARGE_PENALTY = 5.0


class VoiError(ValueError):
    def __init__(self, code: str, message: str) -> None:
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


def b3_bytes(payload: bytes) -> str:
    proc = subprocess.run(["b3sum", "--no-names", "-"], input=payload, capture_output=True, check=True)
    return f"b3:{proc.stdout.decode().strip()}"


def b3_file(path: Path) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()
    return f"b3:{out}"


def git_rev() -> str:
    identity = subprocess.run(["git", "-C", str(REPO_ROOT), "rev-parse", "--show-toplevel", "HEAD"],
                              capture_output=True, text=True, timeout=15, check=False)
    lines = identity.stdout.splitlines()
    if identity.returncode or len(lines) != 2 or Path(lines[0]).resolve() != REPO_ROOT:
        raise ValueError("recording a new run requires the project checkout. Use --check for an export.")
    return lines[1]


# ---------------------------------------------------------------------------
# Bilinear grid matching docs/delivery/FW-73/decision.py & decide_touch.rs
# ---------------------------------------------------------------------------


class BilinearGrid:
    def __init__(self, xs: list[float], ys: list[float], table: list[list[float | None]], allowance=0.0) -> None:
        self.xs = xs
        self.ys = ys
        self.table = table
        self.allowance = allowance

    def at(self, x: float, y: float) -> float:
        if not (self.xs[0] <= x <= self.xs[-1] and self.ys[0] <= y <= self.ys[-1]):
            raise ValueError("outside the J-A grid, no utility assigned")
        xc, yc = x, y
        ix = max(1, min(len(self.xs) - 1, bisect.bisect_left(self.xs, xc)))
        iy = max(1, min(len(self.ys) - 1, bisect.bisect_left(self.ys, yc)))
        x0, x1 = self.xs[ix - 1], self.xs[ix]
        y0, y1 = self.ys[iy - 1], self.ys[iy]
        tx = (xc - x0) / (x1 - x0) if x1 != x0 else 0.0
        ty = (yc - y0) / (y1 - y0) if y1 != y0 else 0.0
        c00 = self.table[ix - 1][iy - 1]
        c01 = self.table[ix - 1][iy]
        c10 = self.table[ix][iy - 1]
        c11 = self.table[ix][iy]
        if None in (c00, c01, c10, c11):
            raise ValueError("bilinear interpolation touched a null grid cell")
        return (
            (1.0 - tx) * (1.0 - ty) * float(c00)
            + (1.0 - tx) * ty * float(c01)
            + tx * (1.0 - ty) * float(c10)
            + tx * ty * float(c11)
        )


def load_ja_grids() -> tuple[BilinearGrid, BilinearGrid, float, str, str]:
    res_path = FW77_DIR / "touch_grid.json"
    scen_path = FW73_DIR / "scenario.toml"
    raw, config = res_path.read_bytes(), scen_path.read_bytes()
    if (hashlib.sha256(raw).hexdigest() != "2c35cc5d9e62a0f7f32b4d3b05b98ad94dee7f999a618d1cfc87e64af0a40d82"
            or hashlib.sha256(config).hexdigest() != "9fb6c9dcd7bb0b6fb85e4ce5240dc553e94295210b94e028ad512ac1394a7c1d"):
        raise ValueError("J-A inputs changed. Review the supported range and the prior before reranking.")
    doc = json.loads(raw)
    scen = tomllib.loads(config.decode("utf-8"))
    axes = doc["grid"]
    # 30-minute contact (1800 s) is the tightest flipping dwell in FW-73/CHARTER.md (already in kJ/m^2).
    q1800_grid = BilinearGrid(
        [float(v) for v in axes["melting_point_C"]],
        [float(v) for v in axes["fusion_heat_J_g"]],
        doc["contact"]["1800"]["heat_kJ_m2_by_melting_point_and_fusion_heat"],
        doc["contact"]["1800"]["allowance"],
    )
    recharge_grid = BilinearGrid(
        [float(v) for v in axes["recharge_melting_point_C"]],
        [float(v) for v in axes["fusion_heat_J_g"]],
        doc["recharge"]["fraction"],
        doc["recharge"]["allowance"],
    )
    ref_t = float(scen["reference_candidate"]["melting_point_C"]["value"])
    ref_h = float(scen["reference_candidate"]["fusion_heat_J_g"]["value"])
    ref_q1800 = q1800_grid.at(ref_t, ref_h)
    warm = scen["contact"]["temperature_C"]["value"] - scen["foam"]["melting_width_K"]["value"] / 2
    if recharge_grid.xs[-1] + SUPERCOOLING_K > warm or SUPERCOOLING_K not in scen["grid"]["supercooling_K"]:
        raise ValueError("the recharge prior needs a fully liquid start and supported supercooling")
    return q1800_grid, recharge_grid, ref_q1800, b3_bytes(raw), b3_bytes(config)


# ---------------------------------------------------------------------------
# Generic EVPI / EVSI engine (discrete Bayes on prior ensemble)
# ---------------------------------------------------------------------------


def assert_evsi_le_evpi(evsi: float, evpi: float, tol: float = 1e-12) -> None:
    if not all(math.isfinite(x) and x >= 0 for x in (evsi, evpi, tol)):
        raise ValueError("information values and tolerance must be finite and nonnegative")
    if evsi > evpi + tol:
        raise VoiError(
            CODE_EVSI_EXCEEDS_EVPI,
            f"computed EVSI ({evsi:.8f}) exceeds EVPI ({evpi:.8f}) beyond tolerance {tol}",
        )


def compute_evpi_mc(
    prior_thetas: list[Any],
    utility_fn: Callable[[Any], tuple[float, ...]],
) -> tuple[float, float, float]:
    """Return (evpi, prior_value, pi_value) over the given Monte Carlo prior sample list."""
    n = len(prior_thetas)
    if n == 0:
        raise ValueError("prior_thetas must be non-empty")
    u_rows = [utility_fn(th) for th in prior_thetas]
    n_actions = len(u_rows[0])
    if not n_actions or any(len(row) != n_actions or not all(map(math.isfinite, row)) for row in u_rows):
        raise ValueError("every state needs the same nonempty set of finite action utilities")
    prior_means = [math.fsum(row[a] for row in u_rows) / n for a in range(n_actions)]
    v_prior = max(prior_means)
    v_pi = math.fsum(max(row) for row in u_rows) / n
    evpi = max(0.0, v_pi - v_prior)
    return evpi, v_prior, v_pi


def compute_evsi_gaussian_obs(
    prior_thetas: list[tuple[float, ...]],
    utility_fn: Callable[[tuple[float, ...]], tuple[float, ...]],
    obs_sigmas: tuple[float | None, ...],
    *,
    seed: int,
    n_outer: int = DEFAULT_DRAWS,
    n_grid: int = 250,
) -> tuple[float, float]:
    """Small Monte Carlo diagnostic. Both numbers refer only to the subsample of n_grid states.

    Sampling noise in the outer integral can violate the theoretical bound. The published lead
    estimates use binned_information instead, which integrates each state's observation likelihood.

    `obs_sigmas[d]` is the total observation + transfer SD for dimension `d`, or `None` if unobserved
    (independent of theta_d).
    """
    if not prior_thetas or n_grid <= 0 or n_outer <= 0:
        raise ValueError("the prior, grid and observation count must be nonempty")
    rng = random.Random(seed)
    n_all = len(prior_thetas)
    stride = max(1, n_all // n_grid)
    grid = [prior_thetas[(i * stride) % n_all] for i in range(min(n_grid, n_all))]
    k_len = len(grid)
    u_grid = [utility_fn(th) for th in grid]
    n_actions = len(u_grid[0])

    prior_means = [sum(row[a] for row in u_grid) / k_len for a in range(n_actions)]
    v_prior = max(prior_means)
    v_pi = sum(max(row) for row in u_grid) / k_len
    evpi_grid = max(0.0, v_pi - v_prior)

    active_dims = [(d, s) for d, s in enumerate(obs_sigmas) if s is not None]
    if not active_dims:
        # Data completely independent of theta -> posterior == prior identically -> EVSI == 0.0.
        return 0.0, evpi_grid
    for d, s in active_dims:
        if not (math.isfinite(s) and s > 0.0):
            raise ValueError(f"obs_sigmas[{d}] must be strictly positive, got {s}")

    inv_two_var = [(d, 0.5 / (s * s), s) for d, s in active_dims]
    total_post_max = 0.0
    for j in range(n_outer):
        # Stratified draw of true index from grid so marginal over y matches grid prior exactly.
        true_th = grid[j % k_len]
        y = [true_th[d] + rng.gauss(0.0, s) for d, _, s in inv_two_var]
        log_w: list[float] = []
        max_lw = -math.inf
        for th in grid:
            lw = 0.0
            for idx_dim, (d, iv2, _) in enumerate(inv_two_var):
                diff = y[idx_dim] - th[d]
                lw -= diff * diff * iv2
            log_w.append(lw)
            if lw > max_lw:
                max_lw = lw
        ws = [math.exp(lw - max_lw) for lw in log_w]
        z = sum(ws)
        inv_z = 1.0 / z
        best_action_val = -math.inf
        for a in range(n_actions):
            val = 0.0
            for k_idx in range(k_len):
                val += ws[k_idx] * u_grid[k_idx][a]
            val *= inv_z
            if val > best_action_val:
                best_action_val = val
        total_post_max += best_action_val

    v_si = total_post_max / n_outer
    evsi = max(0.0, v_si - v_prior)
    assert_evsi_le_evpi(evsi, evpi_grid, tol=1e-9)
    return evsi, evpi_grid


def observation_masses(values: list[float], sd: float, bins: int) -> list[tuple[float, ...]]:
    """One column per reading bin, one entry per prior state, including both infinite tails."""
    if not (math.isfinite(sd) and sd > 0) or not all(map(math.isfinite, values)):
        raise ValueError("each measured coordinate needs finite values and a positive noise SD")
    # Quantiles of a moment-matched normal only choose the cuts. Integrate each state's own
    # likelihood across those cuts, including when the prior has atoms at its physical limits.
    scale = math.hypot(statistics.pstdev(values), sd)
    marginal = statistics.NormalDist(statistics.fmean(values), scale)
    edges = [marginal.inv_cdf(i / bins) for i in range(1, bins)]
    denom = sd * math.sqrt(2.0)

    def masses(x):
        last = 0.0
        for edge in edges:
            p = 0.5 * math.erfc((x - edge) / denom)
            yield p - last
            last = p
        yield 1.0 - last

    return list(zip(*(masses(x) for x in values), strict=True))


def split_vector(values):
    """Split binary64 inputs once per column for Python versions without math.sumprod."""
    values = tuple(values)
    high = []
    for x in values:
        # Retain 26 leading bits. The remainder has at most 27, so the leading
        # product and both cross products need at most 53 bits apiece.
        m, e = math.frexp(x)
        high.append(math.ldexp(int(m * (1 << 26)), e - 26))
    return high, tuple(map(operator.sub, values, high))


def split_dot(left, right):
    # Rounding each whole product first changes some final values by one ulp.
    return math.fsum(chain.from_iterable(map(operator.mul, x, y) for x in left for y in right))


def binned_information(
    prior: list[tuple[float, ...]], margins: list[float], noise: tuple[float | None, ...],
    bins: int = DEFAULT_BINS,
) -> tuple[float, float]:
    """Return the value of the reading at two nested resolutions, coarse then fine.

    For two actions subtract the utility of holding in every state. In bin b the conditional
    advantage of advancing, multiplied by P(b), is sum_i margin[i] P(b | i) / N. Thus positives
    and negatives can be summed before dividing, even for vanishingly rare observations.
    Seeing a bin can never beat seeing the whole state. Merging adjacent bins cannot improve it.
    """
    n = len(prior)
    if not n or len(margins) != n or not all(map(math.isfinite, margins)):
        raise ValueError("need one finite advantage per state")
    if type(bins) is not int or not 2 <= bins <= 256 or bins % 2 or any(len(row) != len(noise) for row in prior):
        raise ValueError("need an even bin count from 2 to 256 and one noise entry per coordinate")
    active = [(k, s) for k, s in enumerate(noise) if s is not None]
    if not active:
        return 0.0, 0.0
    if len(active) > 2:
        raise ValueError("this integration covers at most two observed coordinates")

    def columns(index: int):
        k, sd = active[index]
        return observation_masses([row[k] for row in prior], sd, bins)

    # Both leads on the foam use the very same margins. The only difference is the likelihood.
    if len(active) == 1:
        fine = [[math.fsum(map(operator.mul, margins, col))] for col in columns(0)]
    else:
        if hasattr(math, "sumprod"):
            prepare, dot = tuple, math.sumprod
        else:
            prepare, dot = split_vector, split_dot
        cols = [prepare(col) for col in columns(1)]
        fine = []
        for col in columns(0):
            weighted = prepare(map(operator.mul, margins, col))
            fine.append([dot(weighted, other) for other in cols])
    coarse = [[math.fsum(a[j:j+2] + b[j:j+2]) for j in range(0, len(a), 2)]
              for a, b in zip(fine[::2], fine[1::2], strict=True)]

    def value(sums):
        # If advancing is optimal without data, information helps by avoiding its losses.
        # Otherwise it helps by capturing its gains. Each term is nonnegative.
        sign = -1 if math.fsum(margins) > 0 else 1
        return math.fsum(max(0.0, sign * x) for row in sums for x in row) / n

    low, high, perfect = value(coarse), value(fine), value([margins])
    assert_evsi_le_evpi(low, high)
    assert_evsi_le_evpi(high, perfect)
    return low, high


def jb_exact_evpi() -> float:
    """For these independent priors, holding has value 0 and advancing has negative expectation.

    Clipping the soluble fraction at 0 and 0.6 preserves membership below 0.10.
    """
    return (0.5 * math.erfc((295 - 290) / (22 * math.sqrt(2)))
            * 0.5 * math.erfc((0.11 - 0.10) / (0.07 * math.sqrt(2))))


# ---------------------------------------------------------------------------
# Closed-form two-action toy problem (honest control)
# ---------------------------------------------------------------------------


def toy_closed_form(sigma_0: float = 1.0, sigma_eps: float | None = None) -> tuple[float, float]:
    """Two-action toy problem: theta ~ N(0, sigma_0^2), u(a0)=0, u(a1)=theta.
    Exact EVPI = sigma_0 / sqrt(2*pi); exact EVSI(sigma_eps) = sigma_0^2 / sqrt(2*pi*(sigma_0^2 + sigma_eps^2)).
    """
    evpi = sigma_0 / math.sqrt(2.0 * math.pi)
    if sigma_eps is None:
        return evpi, 0.0
    evsi = (sigma_0 * sigma_0) / math.sqrt(2.0 * math.pi * (sigma_0 * sigma_0 + sigma_eps * sigma_eps))
    assert_evsi_le_evpi(evsi, evpi)
    return evpi, evsi


# ---------------------------------------------------------------------------
# Decision-scoped lead rankings (J-A and J-B; cross-decision comparison refused)
# ---------------------------------------------------------------------------


@dataclass(frozen=True)
class LeadVoiResult:
    decision_id: str
    lead_id: str
    unit: str
    stake: float
    evpi: float
    evsi: float | None
    evpi_pct_of_stake: float
    evsi_pct_of_stake: float | None
    seed: int
    draws: int
    assumptions: str
    rejected: int = 0
    coarse_evsi: float | None = None
    bins: int = DEFAULT_BINS
    near_contact: int = 0
    near_recharge: int = 0
    elapsed_ms: int = field(default=0, compare=False)


def rank_within_decision(results: list[LeadVoiResult]) -> list[LeadVoiResult]:
    """Rank leads strictly within ONE decision. Refuses comparing leads across distinct decisions."""
    if not results:
        return []
    decisions = {r.decision_id for r in results}
    if len(decisions) > 1:
        raise VoiError(
            CODE_CROSS_DECISION,
            f"refusing to compare or rank leads across distinct decisions {sorted(decisions)}; rank within each decision separately",
        )
    for r in results:
        if r.evsi is not None:
            assert_evsi_le_evpi(r.evsi, r.evpi)
    return sorted(
        results,
        key=lambda r: (r.evsi if r.evsi is not None else -1.0, r.evpi, r.lead_id),
        reverse=True,
    )


def foam_prior(draws, seed, contact, recharge):
    """Condition the study prior on the shared model domain. Never guess a missing tail."""
    low = max(contact.xs[0], recharge.xs[0] + SUPERCOOLING_K)
    high = min(contact.xs[-1], recharge.xs[-1] + SUPERCOOLING_K)
    if low >= high or contact.ys != recharge.ys:
        raise ValueError("the contact and recharge tables need a common support")
    rng = random.Random(seed)
    prior = []
    outside = 0
    for _ in range(10 * draws):
        tm = rng.gauss(26.19, 2.0)
        heat = min(max(rng.gauss(113.4, 25.0), contact.ys[0]), contact.ys[-1])
        if not low <= tm <= high:
            outside += 1
            continue
        prior.append((tm, heat))
        if len(prior) == draws:
            return prior, outside
    raise ValueError("too little prior mass on the shared support of the two tables")


def evaluate_all_leads(
    *, seed: int = DEFAULT_SEED, draws: int = DEFAULT_DRAWS, bins: int = DEFAULT_BINS,
) -> tuple[dict[str, list[LeadVoiResult]], dict[str, str]]:
    """One empirical prior per decision. All leads for that decision use exactly the same states."""
    if type(draws) is not int or not 1 <= draws <= 100_000:
        raise ValueError("draws must be an integer in 1..100000")
    contact, recharge, reference, res_b3, scen_b3 = load_ja_grids()
    inventory = (FW78_DIR / "inventory.toml").read_bytes()
    leads = tomllib.loads(inventory.decode("utf-8"))["leads"]
    digests = {"fw77_touch_grid_json": res_b3, "fw73_scenario_toml": scen_b3,
               "inventory": b3_bytes(inventory), "estimator": b3_file(Path(__file__))}

    def decision(decision_id, unit, prior, margins, stake, prior_seed, rejected, start, signals,
                 near_contact=0, near_recharge=0):
        if not math.isfinite(stake) or stake <= 0:
            raise ValueError("decision stake must be positive")
        evpi, _, _ = compute_evpi_mc(margins, lambda margin: (0.0, margin))
        prior_ns = time.perf_counter_ns() - start
        results = []
        for lead, noise, assumption in signals:
            if leads[lead]["flagship"] != decision_id[:3]:
                raise ValueError(f"inconsistent decision for {lead}")
            started = time.perf_counter_ns()
            coarse = evsi = None
            if evpi > 0.01 * stake:
                coarse, evsi = binned_information(prior, margins, noise, bins)
                assert_evsi_le_evpi(evsi, evpi)
            duration = prior_ns + time.perf_counter_ns() - started
            results.append(LeadVoiResult(
                decision_id=decision_id, lead_id=lead, unit=unit, stake=stake, evpi=evpi, evsi=evsi,
                evpi_pct_of_stake=100 * evpi / stake,
                evsi_pct_of_stake=100 * evsi / stake if evsi is not None else None,
                seed=prior_seed, draws=len(prior), rejected=rejected, bins=bins,
                near_contact=near_contact, near_recharge=near_recharge,
                coarse_evsi=coarse, assumptions=assumption, elapsed_ms=duration // 1_000_000,
            ))
        return rank_within_decision(results)

    start = time.perf_counter_ns()
    ja, rejected = foam_prior(draws, seed + 101, contact, recharge)
    heat_margins = []
    near_contact = near_recharge = 0
    for tm, heat in ja:
        gap = contact.at(tm, heat) - reference
        fraction = recharge.at(tm - SUPERCOOLING_K, heat)
        # Empirical numerical allowances on this pinned grid. A contrast pays twice.
        near_contact += abs(gap) <= 2 * contact.allowance
        near_recharge += abs(fraction - RECHARGE_TARGET) <= recharge.allowance
        heat_margins.append(gap - (RECHARGE_PENALTY if fraction < RECHARGE_TARGET else 0.0))
    foam = decision(
        "J-A-cooling-foam", "kJ/m²", ja, heat_margins, max(map(abs, heat_margins)),
        seed + 101, rejected, start, [
            ("serrano-2021", (1.1, 13.0), "Rigid foam at ambient temperature. SD 1.1 K and 13 J/g."),
            ("vevere-2025", (15.0, 60.0), "Cryogenic insulation, outside the intended use. SD 15 K and 60 J/g."),
        ], near_contact, near_recharge,
    )

    start = time.perf_counter_ns()
    rng = random.Random(seed + 201)
    jb = [(rng.gauss(290.0, 22.0), min(max(rng.gauss(0.11, 0.07), 0.0), 0.6)) for _ in range(draws)]
    outcomes = [1.0 if tg >= 295.0 and sol <= 0.10 else -1.0 for tg, sol in jb]
    coating = decision(
        "J-B-network-gate", "decision points", jb, outcomes, 1.0, seed + 201, 0, start, [
            ("palle-2023", (14.0, 0.05), "Wood-based film to 2K coating (GAP-PALLE-04). SD 14 K and 0.05 soluble fraction."),
        ],
    )
    return {foam[0].decision_id: foam, coating[0].decision_id: coating}, digests


def repeats_for(result, extra):
    """Match by lead within a decision even if ranks change with the prior sample."""
    rows = [result]
    for run in extra:
        matches = [r for r in run[result.decision_id] if r.lead_id == result.lead_id]
        if len(matches) != 1 or (matches[0].draws, matches[0].bins) != (result.draws, result.bins):
            raise ValueError("repeat is missing a lead or has a different resolution")
        rows.extend(matches)
    if len({r.seed for r in rows}) != len(rows):
        raise ValueError("repeated prior seed")
    return rows


def result_rows(ranked_by_decision, digests, extra=()):
    """Recompute the estimates without requiring the original Git checkout."""
    for decision_id, items in sorted(ranked_by_decision.items()):
        for rank, r in enumerate(items, 1):
            rows = repeats_for(r, extra)
            results = [dict(seed=x.seed, draws=x.draws, rejected=x.rejected, evpi=x.evpi, evsi=x.evsi,
                            coarse_evsi=x.coarse_evsi, stake=x.stake, near_contact=x.near_contact,
                            near_recharge=x.near_recharge) for x in rows]
            record = dict(decision=decision_id, lead=r.lead_id, rank=rank, bins=r.bins, estimates=results)
            content = json.dumps(record, sort_keys=True, allow_nan=False).encode()
            yield {
                "bead": "BD-561",
                "fw_bead": "FW-78.06", "stage": "FW-78.06/voi", "crate": None, "journey": None,
                "colour": "Estimated", "policy": None, "admitted": False, "grants": [], "refusal": None,
                "budget": {"cores": 1, "rss_mib": 16384, "wall_s": 3600},
                # Each lead includes the time to draw its decision's prior and evaluate the utilities.
                "elapsed_ms": sum(x.elapsed_ms for x in rows),
                "inputs": {**digests, "voi_record": b3_bytes(content)}, "outcome": "PASS",
                "decision_id": decision_id, "lead_id": r.lead_id, "rank_within_decision": rank,
                "unit": r.unit, "evpi": r.evpi, "evsi": r.evsi, "seed": r.seed, "draws": r.draws,
                "detail": record,
            }


def log_rows(ranked_by_decision, digests, extra=()):
    rev = git_rev()
    ts = dt.datetime.now(dt.timezone.utc).isoformat(timespec="microseconds")
    for result in result_rows(ranked_by_decision, digests, extra):
        yield dict(result, run=f"fw78-06-voi-{ts}", ts=ts, git_rev=rev)


def write_log(rows, out_path: Path) -> int:
    rows = list(rows)
    comparable_run(rows)
    text = "".join(json.dumps(row, sort_keys=True, allow_nan=False) + "\n" for row in rows)
    out_path.write_text(text, encoding="utf-8")
    return len(rows)


def show_value(estimate, percent):
    return "below cutoff" if estimate is None else f"{estimate:.2g} ({percent:.2g}%)"


def render_voi_md(ranked_by_decision: dict[str, list[LeadVoiResult]], digests: dict[str, str], extra=()) -> str:
    def span(values):
        if any(v is None for v in values):
            return "cutoff reached"
        return f"{min(values):.3g} to {max(values):.3g}"

    foam = ranked_by_decision["J-A-cooling-foam"]
    primary = foam[0]
    draws, bins = primary.draws, primary.bins
    stable = all([r.lead_id for r in run[primary.decision_id]] == [r.lead_id for r in foam] for run in extra)
    order = ("The order holds across the sampled seeds." if stable and extra else
             "The order changes across seeds." if extra else "Only one seed was evaluated.")
    lines = [
        "# FW-78.06 · Which measurements would change the decision?",
        "",
        "These are **Estimated** values under assumed priors and measurement errors. No evidence is admitted and",
        "no grant is issued. Compare leads only within a decision. A coating decision point has no conversion to",
        "heat absorbed by a foam.",
        "",
        "The expected value of perfect information (EVPI) is the gain from knowing the inputs exactly. The expected",
        "value of sample information (EVSI) is the gain from a noisy measurement. Both use the best action before",
        "measuring as the baseline and exclude measurement costs.",
        "",
    ]
    for decision_id, items in sorted(ranked_by_decision.items()):
        lines.extend([f"## {decision_id} ({items[0].unit})", ""])
        if decision_id == "J-A-cooling-foam":
            if all(x.evsi is not None for x in items) and items[0].evsi > items[1].evsi:
                lines.append(f"Start with {items[0].lead_id} for the cooling foam. {order}")
            else:
                lines.append("The primary sample does not separate the leads by the value of a measurement.")
            lines.extend([
                "Keep the reference foam or choose a rival. Value the rival by its extra heat absorption after",
                "30 minutes relative to the 25.69 °C, 103.4 J/g reference, minus 5 kJ/m² if overnight recharge",
                "at 2 K supercooling falls below 90%.",
                "The stake is the largest absolute margin in the primary sample. Vevere is a cryogenic stress test",
                "and cannot validate cooling performance.",
                "",
                "The melting point has a normal prior with mean 26.19 °C and SD 2 K. Keep only the common model",
                "range of 22 to 30 °C, where freezing is between 20 and 28 °C. Independently draw fusion heat from",
                "a normal distribution with mean 113.4 J/g and SD 25 J/g, then clip to 50 to 250 J/g.",
                f"To obtain {draws:,} supported states, the primary run rejected {primary.rejected:,} other draws.",
                f"The nominal heat margin was within the empirical numerical allowance for {primary.near_contact:,}",
                f"states and the recharge fraction was within its allowance of the threshold for {primary.near_recharge:,}.",
                "Utilities use the nominal surfaces. These counts mark sensitivity to numerical error.",
            ])
        else:
            lines.extend([
                "Palle is the sole coating lead. Hold for an assay (0), or advance (+1 if DMA Tg ≥ 295 K and soluble",
                "fraction ≤ 0.10, −1 otherwise). This proxy cannot establish tack or service life. Independent",
                "normal priors give Tg a mean of 290 K and SD 22 K, and soluble fraction a mean of 0.11 and SD 0.07",
                "with draws clipped to 0 to 0.6. The stake is one decision point.",
                f"The analytic probability of meeting both thresholds is {jb_exact_evpi():.5f}. That is also the",
                "perfect-information value because the best action before measuring is to hold.",
            ])
        lines.extend(["", f"Primary prior seed {items[0].seed}. Subsequent seeds increment by one.", "",
                      "| Rank | Lead | Stake | EVPI (% stake) | EVSI (% stake) | Assumed measurement and transfer error |",
                      "|---:|---|---:|---:|---:|---|"])
        for idx, r in enumerate(items, 1):
            lines.append(f"| {idx} | {r.lead_id} | {r.stake:.3g} | {show_value(r.evpi, r.evpi_pct_of_stake)} "
                         f"| {show_value(r.evsi, r.evsi_pct_of_stake)} | {r.assumptions} |")
        lines.append("")
    lines.extend([
        "## Sensitivity to sampling and reading resolution",
        "",
        f"Both calculations use the same {draws:,} prior states per decision in each run. "
        f"We sampled {len(extra) + 1} independent prior {'sets' if extra else 'set'}.",
        "The ranges below are the minimum and maximum over seeds. They describe simulation variability only.",
        f"The last column gives the largest EVSI gain from refining {bins // 2} to {bins} bins per measurement.",
        "",
        "| Decision | Lead | EVPI range | EVSI range | Largest gain |",
        "|---|---|---:|---:|---:|",
    ])
    for decision_id, items in sorted(ranked_by_decision.items()):
        for r in items:
            rows = repeats_for(r, extra)
            increases = [x.evsi - x.coarse_evsi for x in rows if x.evsi is not None]
            delta = f"{max(increases):.2g}" if increases else "below cutoff"
            lines.append(f"| {decision_id} | {r.lead_id} | {span([x.evpi for x in rows])} "
                         f"| {span([x.evsi for x in rows])} | {delta} |")
    lines.extend([
        "",
        "EVSI is evaluated when EVPI exceeds 1% of the sampled stake. Each reading has independent Gaussian",
        "error conditional on the state. The standard deviations above are planning assumptions. They include",
        "uncertainty in transferring a laboratory result to this decision. For each state, integrate the",
        "likelihood over every bin including the tails, then choose the best action within each bin. The cuts are",
        "quantiles of a normal distribution with the predicted reading's mean and variance. Binning gives",
        "a lower bound on the value of an unrounded observation for that empirical prior. The spread over seeds",
        "does not cover misspecified priors, transfer errors or model defects.",
        "",
        "## Inputs and replay",
        "",
        "Run `python3 -IB docs/delivery/FW-78/voi.py --check` from the repository root to repeat the calculation.",
        "The [run log](voi_log.jsonl) records the accepted and rejected counts and both resolutions for each seed.",
        "Replay checks every lead against one run and revision. It works from a source export with `b3sum`.",
        "Use Python 3.12 or later for faster replay. Python 3.11 splits the products to retain precision.",
        "The input digests identify the files used. The revision records the base checkout at generation time.",
        "",
        f"- [Refined slab grid](../FW-77/touch_grid.json) {digests['fw77_touch_grid_json']}",
        f"- [Foam scenario](../FW-73/scenario.toml) {digests['fw73_scenario_toml']}",
        f"- [Lead inventory](inventory.toml) {digests['inventory']}",
        f"- [Estimator](voi.py) {digests['estimator']}",
        "",
    ])
    return "\n".join(lines)


def fixed_result(result):
    elapsed = result["elapsed_ms"]
    if type(elapsed) is not int or not 0 <= elapsed <= 3_600_000:
        raise ValueError("invalid run duration")
    return json.dumps({k: v for k, v in result.items() if k != "elapsed_ms"}, allow_nan=False, sort_keys=True)


def comparable(row):
    """Check metadata before comparing every deterministic field, including its JSON type."""
    if (not isinstance(row, dict) or not isinstance(row.get("git_rev"), str)
            or not re.fullmatch(r"[0-9a-f]{40}", row["git_rev"]) or not isinstance(row.get("ts"), str)
            or row.get("run") != f"fw78-06-voi-{row['ts']}"
            or dt.datetime.fromisoformat(row["ts"]).tzinfo is None):
        raise ValueError("invalid run metadata")
    return fixed_result({k: v for k, v in row.items() if k not in ("run", "ts", "git_rev")})


def comparable_run(rows):
    rows = list(rows)
    results = [comparable(row) for row in rows]
    if len({(row["run"], row["git_rev"]) for row in rows}) != 1:
        raise ValueError("expected one run and revision for all leads")
    return results


def read_log(path):
    records = []
    for line in path.read_text(encoding="utf-8").splitlines():
        record = json.loads(line)
        if line != json.dumps(record, sort_keys=True, allow_nan=False):
            raise ValueError("noncanonical or duplicate fields in the recorded run")
        records.append(record)
    return records


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=DEFAULT_SEED)
    parser.add_argument("--draws", type=int, default=DEFAULT_DRAWS)
    parser.add_argument("--repeats", type=int, choices=range(1, 11), default=DEFAULT_REPEATS)
    parser.add_argument("--out-md", type=Path, default=DEFAULT_VOI_MD)
    parser.add_argument("--out-log", type=Path, default=DEFAULT_VOI_LOG)
    parser.add_argument("--check", action="store_true", help="compare all results without writing files")
    args = parser.parse_args()

    ranked, digests = evaluate_all_leads(seed=args.seed, draws=args.draws)
    extra = []
    for i in range(1, args.repeats):
        run, used = evaluate_all_leads(seed=args.seed + i, draws=args.draws)
        if used != digests:
            raise ValueError("inputs changed between repeats")
        extra.append(run)
    report = render_voi_md(ranked, digests, extra)
    if args.check:
        actual = comparable_run(read_log(args.out_log))
        expected = [fixed_result(row) for row in result_rows(ranked, digests, extra)]
        if args.out_md.read_text(encoding="utf-8") != report or actual != expected:
            raise SystemExit("information values or inputs differ from the recorded run")
        print(f"Matched both decisions, {len(expected)} leads and {args.repeats} prior samples per decision.")
        return 0
    n = write_log(log_rows(ranked, digests, extra), args.out_log)
    args.out_md.write_text(report, encoding="utf-8")
    for dec, items in sorted(ranked.items()):
        print(f"Decision {dec}")
        for idx, r in enumerate(items, 1):
            print(f"  #{idx} {r.lead_id} EVPI={r.evpi:.2g} EVSI={show_value(r.evsi, r.evsi_pct_of_stake)} "
                  f"{r.unit} (seed={r.seed})")
    print(f"Wrote {args.out_md} and {n} §56.0 log rows to {args.out_log}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
