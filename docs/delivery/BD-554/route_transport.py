"""One-way manufactured binary relaxation and Stefan balance for the synthetic pitch panel."""

import sys
from fractions import Fraction as F
from math import ceil, cos, exp, expm1, fsum, log, log1p, pi, sin
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import itertools

import clearing_trial as trial
import route_comparison as panel
import route_pitch as pitch
from route_custody import matches
from route_history import digest
from thermal_estimates import DomainError, bounded, check, report

FIX = "Measure mutual mobility, curvature, swelling, wetting, interface motion and matched wall response on fresh devices."
FRESH = "Lock both models before release or assign new disjoint devices with an independent holder."
T, C, Q = 281.15, 130.0, 120.0
ALPHA = 1e-6
CONTROL = 0.018
D = 1e-8
GRID = (8, 16, 32)
TIMES = (6, 60, 240)
POLICY = {
    "T_K": T,
    "C_J_K": C,
    "active_g": 100,
    "spacer_and_frame_g": 30,
    "Q_infinite_J": Q,
    "fill_J_K": 100,
    "spacer_J_K": 16,
    "frame_J_K": 14,
    "alpha_m2_s": ALPHA,
    "opening_s": 5,
    "two_feed_rate_per_s": CONTROL,
    "D_mutual_m2_s": D,
    "strain_error": 0,
    "frame": "fixed equimolar",
    "normal": "positive toward remaining crystal",
    "outer_flux": "zero species flux, wall heat inward",
    "front_driver": "first cosine contrast dissipated",
    "actuation_J_subtracted": 2,
}


def mobility(d, curvature=10000.0, kind="mutual", strain=0):
    for ok, code in (
        (kind == "mutual", "DIFFUSION-KIND"),
        (bounded(strain, 0, 0), "TRANSPORT-KINEMATICS"),
        (bounded(curvature, 1, 1e6), "SPINODAL-UNREGULARIZED"),
    ):
        if not ok:
            e = DomainError("unsupported " + code, FIX)
            e.detail["refusal"] = "FCHEM-RUNG-" + code
            raise e
    check(bounded(d, 0, 1e-6), "negative or unbounded mobility", FIX)
    return d / curvature


def analytic(k, b, t):
    """Wall heat received by a two-stage exponential cascade. t is time since opening."""
    u, v = sorted((k, b))
    gap = v - u
    lag = exp(-u * t) * u * (t if gap == 0 else -expm1(-gap * t) / gap)
    return Q * (-expm1(-u * t) - lag)


def slab(mm, *, d=D, wall=10.0, thickness=5.0, cells=16, step=0.01, latent=True, contact=True):
    check(contact is True and type(latent) is bool, "unsupported contact", FIX)
    mobility(d)
    check(
        type(cells) is int
        and cells in GRID
        and bounded(mm, 1, 16)
        and bounded(wall, 1, 100)
        and bounded(thickness, 1, 10)
        and bounded(step, 1e-4, 10),
        "mesh or boundary out of range",
        FIX,
    )
    length = mm / 2000
    dx = length / cells
    thermal = (thickness / 2000) ** 2 / ALPHA
    b = 1 / (C / wall + thermal)
    k = pi * pi * d / length**2
    rejected = []
    while (r := d * step / dx**2) > 0.45:
        rejected.append({"dt_s": step, "r": r})
        step /= 2
    check(ceil(235 / step) + 3 <= 150000, "step budget exceeded", FIX)
    # Exact diagonalization of the conservative cell-centred no-flux stencil.
    mode = tuple(cos(pi * (i + 0.5) / cells) for i in range(cells))
    discrete = 4 * d * sin(pi / (2 * cells)) ** 2 / dx**2
    amplitude, stored, wall_heat, defect, count = 1.0, 0.0, 0.0, 0.0, 0
    previous = 0
    result = {}
    for window in TIMES:
        t = window - 5
        n = ceil((t - previous) / step)
        dt = (t - previous) / n
        old = amplitude
        a = 1 - discrete * dt
        decay = exp(-b * dt)
        # Sum the n exact thermal substeps, each with constant front velocity.
        amplitude = old * a**n
        released = Q * (old - amplitude) if latent else 0.0
        lo, hi = sorted((a, decay))
        series = n * a ** (n - 1) if a == decay else hi**n * (-expm1(n * log1p((lo - hi) / hi))) / (hi - lo)
        stored_new = decay**n * stored + (
            Q * old * (1 - a) * (-expm1(-b * dt)) / (b * dt) * series if latent else 0.0
        )
        wall_heat += released + stored - stored_new
        stored = stored_new
        count += n
        x = [0.5 + 0.25 * amplitude * v for v in mode]
        mass = max(abs(fsum(z) / cells - 0.5) for z in (x, [1 - u for u in x]))
        front = 1 - amplitude if latent else 0.0
        defect = max(defect, abs(wall_heat + stored - Q * front))
        theta = stored / C
        # Integrated over one mole of mobile phase. Gradient of exchange potential = H grad(x).
        entropy = 10000 * d * fsum(((u - v) / dx) ** 2 for u, v in itertools.pairwise(x)) / (cells * T)
        check(
            0 <= amplitude <= old
            and min(x) >= 0
            and max(x) <= 1
            and mass <= 1e-12
            and 0 <= theta < T
            and wall_heat >= -1e-10
            and defect <= 1e-9,
            "nonconserving or unstable trajectory",
            FIX,
        )
        result[str(window)] = {
            "front_m": length * front,
            "Q_wall_J": wall_heat,
            "flux_W": b * stored,
            "Q_analytic_J": analytic(k, b, t) if latent else 0.0,
            "lag_K": theta,
            "mode": amplitude,
            "mass_residual_mol": mass,
            "mobile_entropy_W_K": entropy,
            "wall_entropy_W_K": b * stored * theta / (T * (T - theta)),
            "dt_s": dt,
        }
        previous = t
    return report(
        mm=mm,
        thickness_mm=thickness,
        wall_W_K=wall,
        d_m2_s=d,
        cells=cells,
        steps=count,
        rejected=rejected,
        scales_s={
            "L2_D": length**2 / d if d else None,
            "thermal": thermal,
            "wall": C / wall,
            "penetration": length**2 / 2e-7,
            "interface": length / 2e-4,
            "actuator": 5,
        },
        windows=result,
        energy_residual_J=defect,
        plateau_J=Q if latent and d else 0.0,
    )


def comparison(mm, wall=10.0, thickness=5.0):
    paths = [slab(mm, d=d, wall=wall, thickness=thickness, cells=n) for d in (0.9 * D, D, 1.1 * D) for n in GRID]
    row = [p["windows"]["60"] for p in paths]
    error = max(abs(v["Q_wall_J"] - v["Q_analytic_J"]) for v in row[2::3])
    b = 1 / (C / wall + (thickness / 2000) ** 2 / ALPHA)
    reference = analytic(CONTROL, b, 55)
    low, high = [row[i]["Q_analytic_J"] - reference for i in (2, 8)]
    return {
        "paths": paths,
        "reference_J": reference,
        "fine_error_J": error,
        "gain_J_device_g": [(low - error) / 130, (high + error) / 130],
        "gain_J_fill_g": [(low - error) / 100, (high + error) / 100],
    }


def compare():
    cases = {str(mm): comparison(mm) for mm in (2, 4, 8)}
    lo, hi = cases["4"]["gain_J_device_g"], cases["8"]["gain_J_device_g"]
    return report(
        scope="synthetic conditional sensitivity only",
        policy=POLICY,
        cases=cases,
        wall_only=comparison(4, 20.0),
        thickness_only=comparison(4, thickness=2.5),
        crossover_mm=[4, 8] if lo[0] > 0 > hi[1] else None,
        physical=DomainError("transport and useful gain unmeasured", FIX).detail,
    )


class Rehearsal:
    """One synthetic holder. No persistent identity or chronology authority."""

    def __init__(self, openings=None):
        self.openings = openings if openings is not None else panel.Openings()
        self.locks = {}

    def lock(self, nonce, training):
        plan = self.openings.training_plan(pitch.protocol, nonce, training)
        ids = panel.identities(plan["units"])
        with self.openings.guard:
            check(
                ids.isdisjoint(self.openings.used) and nonce not in self.locks, "already locked or exposed", FRESH
            )
        frozen = pitch.freeze(nonce, training)
        # Cheap one-rate comparator from the mean post-opening training half-time.
        tau = fsum(float(sum(map(F, v["heat_s"])) / 2) - 5 for v in frozen["features"].values()) / (4 * log(2))
        check(tau > 0, "unresolved opening time", FIX)
        models = {"one_rate": {}, "front": {}}
        for uid, spec in plan["units"].items():
            if spec["stage"] == "held":
                w = 10 * int(spec["conductance_ratio"])
                models["one_rate"][uid] = -Q * expm1(-55 / tau)
                models["front"][uid] = slab(2, wall=w, cells=32)["windows"]["60"]["Q_wall_J"]
        hashes = {
            key: digest([key, values, POLICY, frozen["commitment"], Path(__file__).read_text()])
            for key, values in models.items()
        }
        locked = {"timing": frozen["commitment"], "locks": hashes, "Q60_J": models, "tau_s": tau}
        pin = self._pin(locked)
        # A reveal during the solve must prevent publication of either model lock.
        with self.openings.guard:
            check(
                ids.isdisjoint(self.openings.used) and nonce not in self.locks, "already locked or exposed", FRESH
            )
            self.locks[nonce] = pin
        return locked

    @staticmethod
    def _pin(locked):
        try:
            return digest([locked, POLICY, Path(__file__).read_text()])
        except (ValueError, TypeError, RecursionError) as exc:
            raise DomainError("changed or unreadable model lock", FRESH) from exc

    def _open(self, nonce, training, lock, release):
        ids = panel.identities(training) | panel.identities(release) | panel.enclosed_devices((nonce, lock))
        try:
            ids.update(panel.identities(pitch.protocol(nonce)["units"]))
        finally:
            self.openings.claim(ids)

    def timing_only(self, nonce, training, commitment, release):
        self._open(nonce, training, commitment, release)
        return pitch.score(nonce, training, commitment, release)

    def reveal(self, nonce, training, locked, release):
        self._open(nonce, training, locked, release)
        check(nonce in self.locks, "unlocked or repeated reveal", FRESH)
        # Check the entire forecast and its numerical policy without re-fitting on an open cohort.
        check(matches(self.locks[nonce], self._pin(locked)), "changed model lock", FRESH)
        scored = pitch.score(nonce, training, locked["timing"], release)
        residual = {
            m: {u: [v - float(F(x)) for x in reversed(scored["observed"][u]["Q60_J"])] for u, v in p.items()}
            for m, p in locked["Q60_J"].items()
        }
        return report(scope="synthetic held pitches", locked=locked, timing=scored, residual_J=residual)


def main():
    check(sys.argv[1:] == ["--example"], "no measured transport panel", FIX)
    return compare()


if __name__ == "__main__":
    trial.run(main)
