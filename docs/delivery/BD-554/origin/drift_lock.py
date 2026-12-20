"""Plan a fresh time contrast from exposed nitrogen streams. No new simulation access."""

import json
import math
import statistics
import sys
from pathlib import Path

import numpy as np
from scipy.integrate import quad
from scipy.special import ndtr
from scipy.stats import chi2, nct, t

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bridge
import score
from study import check, refusal, report

STREAMS, WORKERS, WARMUP, BLOCKS = 12, 6, 100000, 28
DELTA, ALPHA, PRECISION = 0.30, 0.05, 0.10


def chain(phi, marginal_sd, delta=DELTA):
    """Reversible Gaussian AR(1) control for log odds averaged within a half.

    Each step is a 20k-sweep block. A shifted initial normal of unchanged
    variance evolves with the same transition kernel as the stationary null.
    """
    check(0 <= phi < 1 and marginal_sd > 0 and delta > 0, "invalid relaxation control")
    i = np.arange(BLOCKS)
    a = np.where(i < BLOCKS // 2, -1, 1) * (2 / BLOCKS)
    cov = phi ** np.abs(i[:, None] - i)
    sd = marginal_sd * math.sqrt(float(a @ cov @ a))
    se = sd / math.sqrt(STREAMS)
    # At the first retained block, mean = -offset. At block j it is -offset * phi**j.
    offset = delta / float(-a @ (phi**i))
    df = STREAMS - 1
    critical = float(t.ppf(1 - ALPHA / 2, df))

    def reject(effect):
        noncentral = effect / se
        return float(nct.cdf(-critical, df, noncentral) + nct.sf(critical, df, noncentral))

    def flagged(effect):
        # Under Gaussian contrasts, the sample mean and variance are independent.
        # Integrate the *operational* rule, including the precision veto.
        def integrand(x):
            h = critical * math.sqrt(x / df)
            tails = ndtr(-h - effect / se) + ndtr(-h + effect / se)
            return float(chi2.pdf(x, df) * tails)

        return quad(integrand, 0, df * (PRECISION / se) ** 2, epsabs=1e-12)[0]

    return {
        "phi": phi,
        "marginal_sd": marginal_sd,
        "start_offset": offset,
        "contrast_sd": sd,
        "se": se,
        "false_alarm": reject(0),
        "power": reject(delta),
        "flag_null": flagged(0),
        "flag_margin": flagged(delta),
        "chance_se_at_goal": float(chi2.cdf(df * (PRECISION / se) ** 2, df)),
    }


def design():
    header, grid, prior = bridge.protocol()
    base = header["jobs"][0]
    old = score.load_diagnostic("blocking.json")["cases"][1]
    check(old["source_sha256"] == score.DIAGNOSTICS["bridge-score.json"], "changed pilot")
    differences = old["late_minus_early"]["by_pair"]
    check(len(differences) == 6 and base["steps"] == 20000, "incompatible pilot")
    sd = statistics.stdev(differences) * math.sqrt(base["blocks"] / BLOCKS)
    # Set the iid block scale from the old between-stream spread. Keep that
    # same marginal spread when deliberately inserting a slow mode.
    scale = sd * math.sqrt(BLOCKS) / 2
    controls = [chain(phi, scale) for phi in (0.0, math.exp(-1 / 14))]
    check(
        all(abs(c["false_alarm"] - ALPHA) < 1e-10 for c in controls)
        and controls[0]["power"] >= 0.80
        and controls[0]["se"] <= PRECISION,
        "insufficient power even under the pilot scaling",
    )
    jobs = [
        dict(
            base,
            seed=(0x9E3779B1 * (16385 + i)) % 2**32,
            initial=(10, 140)[i % 2],
            blocks=BLOCKS,
            warmup=WARMUP,
        )
        for i in range(STREAMS)
    ]
    seeds = {j["seed"] for j in jobs}
    check(
        len(seeds) == STREAMS and seeds.isdisjoint(j["seed"] for j in header["jobs"]),
        "repeated drift stream",
    )
    sweeps = WARMUP + BLOCKS * base["steps"]
    waves = math.ceil(STREAMS / WORKERS)
    timeout = 800
    check(
        sweeps == base["warmup"] + base["blocks"] * base["steps"] == 660000 and 2 * waves * timeout < 3600,
        "unbudgeted run",
    )
    return report(
        schema="fchem.n2.drift-lock.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        references={key: score.DIAGNOSTICS[key] for key in ("bridge-lock.json", "blocking.json")},
        interaction=prior["interaction"],
        cutoff_A=prior["cutoff_A"],
        split_after=prior["split_after"],
        crossing=header["crossing"],
        jobs=jobs,
        goal={
            "forecast_late_minus_early": 0,
            "forecast_liquid_minus_vapor_start": 0,
            "primary": "mean of per-stream late minus early log odds, equal halves",
            "secondary": "mean of paired full-stream log odds, liquid start minus vapor start",
            "margin": DELTA,
            "se_goal": PRECISION,
            "two_sided_alpha": ALPHA,
            "rule": [
                "Require both phases in every half, at least five trips per stream and 100 visits per core count.",
                "Use Student intervals across independent contrasts. Report all sign flips as sensitivity.",
                "Classify each contrast inconclusive if SE is zero or above goal.",
                "Otherwise flag a shift if the interval excludes zero.",
                "Bound the shift only if the interval includes zero and lies strictly inside both margins.",
                "Other cases stay inconclusive. The secondary contrast cannot clear an uncertain primary.",
            ],
            "minimum_trips": 5,
            "minimum_visits": 100,
        },
        controls=controls,
        budget={
            "workers": WORKERS,
            "proposals": sweeps * STREAMS * base["proposals"],
            "production": STREAMS * BLOCKS * base["steps"],
            "seconds_from_pilot": 386.8 * waves,
            "stream_timeout": timeout,
            "timeout_seconds_including_replay": 2 * waves * timeout,
        },
    ), grid


if __name__ == "__main__":
    try:
        print(json.dumps(design()[0], allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "unsupported relaxation design", "Check prior exposure, power and cost before sampling.")
