"""Independent offline limits and refusal witnesses for four synthetic models."""

import sys
from fractions import Fraction as F
from hashlib import sha256
from math import exp, fsum, log, pi
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_association as a
import route_covariance as v
import route_exchange as e
import route_transport as t
from route_custody import digest
from thermal_estimates import DomainError, check, report

FIX = "Reconcile the stated standard, normalization, nuisance controls and refinement against independent observations."
RT = 8.31446261815324 * 293.15


def harmonic():
    # Independent three-site harmonic oscillator z in {-1,0,1}, curvatures 2 and 4 in kT.
    model = e.control()
    model["states"][0]["energies"] = [1, 0, 1]
    model["states"][1]["energies"] = [2, 0, 2]
    x = {3: F("0.58"), 6: F("0.12")}
    step = e.exchange(model, x, e.BOX)
    expected = RT * (log((1 + 2 / exp(1)) / (1 + 2 / exp(2))) + log(1.2) - 0.23)

    # Continuous limit, with the same spectator correction and standard-state shift.
    def partition(k):
        return fsum(exp(-k * (i / 256) ** 2 / 2) for i in range(-2560, 2561)) / 256

    exact = RT * (log(2) / 2 + log(1.2) - 0.23)
    integral = RT * (log(partition(2) / partition(4)) + log(1.2) - 0.23)
    independent = max(
        abs(expected - step[key]) for key in ("partition_J_mol", "integration_J_mol", "excess_J_mol")
    )
    check(max(independent, abs(integral - exact)) <= 1e-7, "harmonic cycle mismatch", FIX)
    return {
        "grid_J_mol": expected,
        "continuous_J_mol": exact,
        "error_J_mol": independent,
        "continuous_error_J_mol": abs(integral - exact),
        "tolerance_J_mol": 1e-7,
        "inputs_sha256": digest([model, step["x"]]),
        "overlap": step["overlap"],
        "effective": step["effective_steps_lower"],
    }


def covariance():
    # A nonideal susceptibility. Generate the spectra by summing two independent mode variances.
    req = v.example()
    for row in req["rows"]:
        q, r = map(F, row["contrast"])
        y = (q + r) ** 2 / 10 + (q - r) ** 2 / 25
        row["values"] = [str(y), str(y)]
    calculated = v.recover(req)
    target = ["7/50", "3/50", "7/50"]
    check(calculated["covariance"] == [[x, x] for x in target], "rotated covariance mismatch", FIX)
    for bounds, scale in zip(calculated["hessian_J_mol"], (F(35, 4), F(-15, 4), F(35, 4)), strict=True):
        check(all(F(x) == scale * v.RT for x in bounds), "Hessian mismatch", FIX)
    return {
        "covariance": target,
        "tolerance": 0,
        "ensemble": req["ensemble"],
        "input_sha256": digest(req),
        "minimum_eigenvalue_lower": calculated["minimum_eigenvalue_lower"],
    }


def swap():
    from test_route_association import release

    f = a.freeze()
    panel = release()
    result = a.compare(f["commitment"], panel)
    errors = []
    for key, ratio in (("primary", F(3, 2)), ("transfer", F(5, 4))):
        # Partition ratio from occupied to empty site counts.
        errors.append(abs(float(f["predictions"][key]["cycle_J_mol"]) + RT * log(ratio)))
    check(
        max(errors) < 1e-7
        and result["transfer_and_energy_agree"]
        and result["surviving_control"] is None
        and result["stop"] is not None,
        "directional confounder accepted",
        FIX,
    )
    return {
        "error_J_mol": errors,
        "tolerance_J_mol": 1e-7,
        "input_sha256": digest([f, panel]),
        "refusal": result["stop"],
    }


def transients():
    # Direct convolution of a continuum source. No shared thermal helper or mesh coefficients.
    records = []
    for d in (5e-9, 2e-8):
        k = pi * pi * d / 0.002**2
        samples = 16384
        dt = 55 / samples
        stored = (
            120 * k * dt * fsum(exp(-k * s - (55 - s) / 19.25) for s in ((i + 0.5) * dt for i in range(samples)))
        )
        q = 120 * (1 - exp(-k * 55)) - stored
        errors = []
        for cells in (8, 16, 32):
            state = t.slab(4, d=d, cells=cells)
            w = state["windows"]["60"]
            errors.append(abs(w["Q_wall_J"] - q))
            check(
                abs(w["Q_analytic_J"] - q) < 1e-6
                and abs(120 * w["front_m"] / 0.002 - 130 * w["lag_K"] - w["Q_wall_J"]) < 1e-8,
                "front balance failure",
                FIX,
            )
        check(errors[0] > errors[1] > errors[2] and errors[2] < 0.05, "underresolved trace", FIX)
        records.append(
            {
                "mutual_m2_s": d,
                "reference_J": q,
                "errors_J": errors,
                "tolerance_J": 0.05,
                "analytic_tolerance_J": 1e-6,
                "input_sha256": digest([t.POLICY, d, 4, t.GRID]),
                "quadrature_panels": samples,
            }
        )
    return records


def adverse():
    disconnected = e.control()
    for row, levels in zip(disconnected["states"], ([0, 20, 20], [20, 0, 20]), strict=True):
        row["energies"] = levels
    singular = v.example()
    singular["rows"][0]["finite_size"] = "0.3"
    return {
        "mixing": ("poor effective overlap", lambda: e.exchange(disconnected, {3: F(".56"), 6: F(".1")}, e.BOX)),
        "singular": ("singular admissible covariance", lambda: v.recover(singular)),
        "basis": ("incompatible concentration ensemble", lambda: v.recover(dict(v.example(), basis="M,C"))),
        "entropy": ("negative or unbounded mobility", lambda: t.mobility(-1e-8)),
        "resolution": ("mesh or boundary out of range", lambda: t.slab(4, cells=4)),
        "budget": ("step budget exceeded", lambda: t.slab(4, step=0.0001)),
        "origin": (
            "unsupported reference, size or sampling",
            lambda: e.exchange(dict(e.control(), origin="observed"), {3: F(".56"), 6: F(".1")}, e.BOX),
        ),
    }


def rejection(expected, operation):
    try:
        operation()
    except DomainError as err:
        check(str(err) == expected, "incorrect refusal reason", FIX)
        return err.detail
    raise DomainError("negative control accepted", FIX)


def suite():
    return report(
        scope="analytic and synthetic controls only",
        exchange=harmonic(),
        contrasts=covariance(),
        substitution=swap(),
        transport=transients(),
        refusals={name: rejection(*entry) for name, entry in adverse().items()},
        work={
            "trajectory_blocks": 0,
            "seed": None,
            "ensemble": "exact finite canonical states",
            "physical_runs": 0,
            "transport": "seconds since trigger, opening at 5 s",
            "concentration": "mole fraction",
            "step_cap_per_trajectory": 150000,
            "processes": 1,
        },
        sources={Path(m.__file__).name: sha256(Path(m.__file__).read_bytes()).hexdigest() for m in (e, v, a, t)},
        physical=DomainError("qualified simulation and response contrasts absent", FIX).detail,
    )


def main():
    check(sys.argv[1:] == ["--example"], "qualified simulation and response contrasts absent", FIX)
    return suite()


if __name__ == "__main__":
    trial.run(main)
