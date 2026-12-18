"""Cooling-route decision audit. Synthetic calculation and exposed replays remain separate."""

import argparse
import json
import subprocess
import sys
from collections import Counter
from fractions import Fraction as F
from hashlib import sha256
from math import expm1, pi, sqrt
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "planning/tools"))
import check_research_suite as suite

sys.path.insert(0, str(HERE))
import clearing_trial as trial
import route_allocation as heat
import route_challenge as challenge
import route_handoff as handoff
import route_holdout as holdout
import route_limits as limits
import route_transport as transport
from route_custody import digest, matches
from thermal_estimates import DomainError, bounded, check, report

FIX = "Reproduce the unmodified controls, assignments, releases and uncertainty bounds before any interpretation."
ARCHIVE = "Supply the original pinned private studies in their separate archive directories."
MISSING = {
    "equilibrium_difference": "Assay wet and dry bed forms, match endpoint histories and measure three vertex heats before opening the issued split.",
    "absolute_heat": "Measure one independent absolute heat with the same work, temperature and state references.",
    "single_liquid": "Test both 281.15 K histories with blank and seed controls, diffraction, liquid composition and mass recovery.",
    "first_minute": "Fix the load and compare calibrated matched device and blank traces for all arms on disjoint lots.",
}


def dispositions():
    return {
        name: {
            "status": "unranked",
            "independent_units": 0,
            "stop": DomainError("no eligible independent experiment", action).detail,
        }
        for name, action in MISSING.items()
    }


def crossover(margin, *, wall=10.0, mass=130.0, plateau=120.0):
    """Conditional 60 s equal-response pitches and the wall-limited impossibility test."""
    check(
        bounded(margin, 0, 100)
        and bounded(wall, 1, 100)
        and bounded(mass, 100, 200)
        and bounded(plateau, 0, 1000),
        "unknown load or device assumptions",
        transport.FIX,
    )
    lag = 1 / (transport.C / wall + 6.25)
    time = 55.0
    target = mass * (margin + transport.analytic(transport.CONTROL, 1 / 19.25, time) / 130)
    ceiling = plateau * (-expm1(-lag * time))
    data = {
        "required_J": target,
        "ceiling_J": ceiling,
        "stack_g": mass,
        "stack_UA_W_K": wall,
        "stack_plateau_J": plateau,
        "required_gain_J_device_g": margin,
        "reference_g": 130,
    }
    if target >= ceiling:
        return dict(data, crossover_mm=None, stop=DomainError("wall or plateau ceiling", transport.FIX).detail)

    def excess(k):
        return plateau * transport.analytic(k, lag, time) / transport.Q - target

    lo, hi = 0.0, 1.0
    while excess(hi) <= 0 and hi < 2**30:
        hi *= 2
    check(excess(hi) > 0, "rate beyond numerical bracket", transport.FIX)
    for _ in range(72):
        mid = (lo + hi) / 2
        if excess(mid) > 0:
            hi = mid
        else:
            lo = mid
    check(lo > 0 and excess(lo) <= 0 < excess(hi), "lost rate bracket", transport.FIX)
    bounds = [2000 * pi * sqrt(transport.D * scale / k) for scale, k in ((0.9, hi), (1.1, lo))]
    return dict(data, crossover_mm=bounds, rate_per_s=[lo, hi], stop=None)


def null_and_reversal():
    packet = heat.support.illustration()
    row = next(r for r in packet["regions"] if r["bath_K"] == "281.15" and r["dx"] == "0.01")
    contrasts = {}
    for case, values in (("null", [2, 2, 2]), ("positive", [1, 1, 2]), ("negative", [3, 3, 2])):
        model = heat.compile_plane(packet, heat.panel_for(packet, row, values))
        start = model.interval(heat.issued(packet))
        separate = model.interval((F(0), F(0)))
        contrasts[case] = [str(x - y) for x, y in zip(separate, reversed(start), strict=True)]
    check(contrasts == {"null": ["0"] * 2, "positive": ["1"] * 2, "negative": ["-1"] * 2}, "false sign", FIX)
    return contrasts


def models(margin):
    cases = challenge.validate(challenge.replay())
    micro = challenge.validate(limits.suite())
    held = challenge.validate(holdout.rehearsal())
    authority = challenge.validate(handoff.blank())
    # Construct two different enthalpy slopes at the same chemical potentials.
    hidden = cases["derivatives"]["heat"]
    check(
        hidden["g_J_mol"] == 0 and not any(hidden["mu_J_mol"]) and hidden["h_J_mol"] > 0, "hidden enthalpy", FIX
    )
    check(
        all(row["stop"] for key, row in cases["histories"].items() if key != "clear"),
        "unresolved history promoted",
        FIX,
    )
    check(
        held["public"]["assigned"] == 18
        and held["public"]["physical_observations"] == 0
        and authority["authority"] == "none",
        "invalid holder",
        FIX,
    )
    return {
        "17": {
            "histories": cases["histories"],
            "same_isotherm_delta_h_J_mol": hidden["h_J_mol"],
            "global": {k: v["status"] for k, v in cases["stability"]["controls"].items()},
            "sha256": digest(cases),
        },
        "18": micro,
        "19": {
            "assigned": held["public"]["assigned"],
            "authority": authority["authority"],
            "cases": {
                k: {
                    "loss_checks": v["audit"],
                    "receipt": v["inputs"]["receipt"],
                    "forecast": v["inputs"]["forecast"]["commitment"],
                    "liquidus_delta_K": v["result"]["public"]["strata"]["full"]["liquidus_K"]["ideal"][
                        "family_delta"
                    ],
                }
                for k, v in held["private"]["cases"].items()
            },
            "sha256": digest(held),
            "test_cost": held["private"]["design"]["selection"]["minimum_separating_cost"],
        },
        "isolated_minus_issued_J_active_g": null_and_reversal(),
        "sensitivity": {
            "sign": crossover(0.0),
            "illustrative_margin": crossover(margin),
            "weak_contact": crossover(margin, wall=1.0),
            "limited_plateau": crossover(margin, plateau=60.0),
        },
    }


ORDER_SOURCES = (
    "clearing_score.py",
    "clearing_trial.py",
    "liquidus.py",
    "route_exchange.py",
    "route_order.py",
    "thermal_activity.py",
    "thermal_crystal.py",
    "thermal_equilibrium.py",
)


def read_object(raw):
    try:
        value = suite.read_report(raw)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid replay JSON", FIX) from exc
    check(isinstance(value, dict), "invalid replay object", FIX)
    return value


def verify_order(raw):
    # The full replay pin also binds individual exposures, inequalities and witnesses.
    check(suite.check_output("clearing-order", raw) is None, "changed clearing order replay", ARCHIVE)
    body = read_object(raw)
    expected = {name: sha256((HERE / name).read_bytes()).hexdigest() for name in ORDER_SOURCES}
    check(body.get("code_sha256") == expected, "changed order implementation", FIX)
    return body


ARCHIVE_REPORTS = {
    "route_offsets.py": "clearing-offsets",
    "route_reciprocity.py": "clearing-reciprocity",
    "route_liquid_split.py": "clearing-stability",
    "route_heat_panel.py": "clearing-heat-panel",
    "route_exchange.py": "clearing-exchange",
    "route_pressure.py": "density-pressure",
}


def subprocess_report(filename, args=(), cwd=None):
    run = subprocess.run(
        [sys.executable, "-IB", "-Werror", str(HERE / filename), *args],
        cwd=cwd,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        timeout=330,
        check=False,
    )
    check(run.returncode == 0, filename + " replay failed", ARCHIVE if cwd else FIX)
    if filename in ARCHIVE_REPORTS:
        name = ARCHIVE_REPORTS[filename]
        check(suite.check_output(name, run.stdout) is None, "changed " + name + " replay", ARCHIVE)
    body = challenge.validate(
        verify_order(run.stdout) if filename == "route_order.py" else read_object(run.stdout)
    )
    if filename == "check_route_physics.py":
        costs = read_object(run.stderr)
        check(
            type(costs.get("exit_status")) is int
            and costs["exit_status"] == 0
            and bounded(costs.get("elapsed_s"), 0, 3600)
            and type(costs.get("peak_process_bytes")) is int
            and 0 < costs["peak_process_bytes"] <= 16 * 1024**3,
            "physics process budget",
            FIX,
        )
    else:
        check(not run.stderr, "unexpected diagnostic", FIX)
    return body, sha256(run.stdout).hexdigest()


def early(data):
    decision = challenge.validate(data["decision_receipt"])
    encoded = json.dumps(decision, sort_keys=True, separators=(",", ":")).encode() + b"\n"
    check(matches(sha256(encoded).hexdigest(), data["decision_sha256"]), "changed checkpoint", FIX)
    counts = Counter(r["decision"] for r in decision["cases"].values())
    check(
        counts == {"research-candidate": 3, "no-build": 4, "unresolved": 3, "refused": 4}
        and decision["disabled_veto_detected"] is True
        and data["decision_cases"] == decision["passed"] == 14,
        "checkpoint accounting",
        FIX,
    )
    check(
        data["cases"]["edge_commands"] == 38841
        and data["cases"]["interior_points"] == 6
        and len(data["diagnostics"]["rejections"]) == 8
        and data["measured_heat"]["refusal"],
        "incomplete thermal comparison",
        FIX,
    )
    return {
        "counts": dict(counts),
        "distinct_candidate_outputs": len(
            {r["sha256"] for r in decision["cases"].values() if r["decision"] == "research-candidate"}
        ),
        "sha256": data["decision_sha256"],
        "receipt": decision,
    }


def sources():
    return {p.name: sha256(p.read_bytes()).hexdigest() for p in sorted(HERE.glob("*route_*.py"))}


def order_summary(data, forecast):
    check(
        matches(data["forecast_sha256"], forecast)
        and (data["full"], data["floor_only"], data["original_pass"]) == (158, 32, False)
        and set(data["by_dx"]) == {"0.001", "0.01"},
        "changed order archive",
        ARCHIVE,
    )
    summary = {}
    for stress, panels in data["by_dx"].items():
        check(
            [(p["crystal"], p["rows"]) for p in panels] == [(1, 74), (2, 81), (3, 20), (4, 15)],
            "incomplete crystal panels",
            ARCHIVE,
        )
        misses = {
            model: sum(p[model]["minimum_misses"] for p in panels) for model in ("ideal", "groups", "without_5")
        }
        check(
            misses
            == {
                "0.001": {"ideal": 65, "groups": 36, "without_5": 28},
                "0.01": {"ideal": 49, "groups": 6, "without_5": 4},
            }[stress],
            "order bound changed",
            ARCHIVE,
        )
        summary[stress] = {
            "minimum_misses": misses,
            "groups_rows": sum(p["groups"]["rows"] for p in panels),
            "without_5_rows": sum(p["without_5"]["rows"] for p in panels),
            "log_activity_cycles": {str(p["crystal"]): p["groups"]["constant_bias_conflict"] for p in panels},
            "energy_conflicts": {str(p["crystal"]): p["fixed_energy_conflicts"] for p in panels},
            "sweep": {str(p["crystal"]): p["sweep"] for p in panels},
        }
    return summary


def verify_split_inputs(coupled, stability):
    """A phase test must extend exactly the same clearing inequalities."""
    check(
        coupled["by_dx"].keys() == stability["by_dx"].keys() == {"0.001", "0.01"}, "wrong split stresses", ARCHIVE
    )
    for stress, panels in coupled["by_dx"].items():
        for name in ("core", "without_5", "complete"):
            original, extended = panels[name], stability["by_dx"][stress][name]
            check(
                matches(original["sha256"], extended["sha256"])
                and original["inequalities"] == extended["inequalities"],
                "changed liquid comparison set",
                ARCHIVE,
            )


def verify_heat_inputs(coupled, stability, heat):
    check(
        heat["by_dx"].keys() == heat["complete_with_grid"].keys() == coupled["by_dx"].keys() == {"0.001", "0.01"},
        "wrong heat stresses",
        ARCHIVE,
    )
    for dx, test in heat["by_dx"].items():
        core = coupled["by_dx"][dx]["core"]
        check(
            matches(core["sha256"], test["sha256"])
            and core["inequalities"] == test["inequalities"]
            and len(test["panels"]) == 15,
            "changed heat comparisons",
            ARCHIVE,
        )
        check(
            F(heat["complete_with_grid"][dx]["radius_J_mol"])
            >= F(stability["by_dx"][dx]["complete"]["simultaneous"]["radius_J_mol"]),
            "split search dropped earlier constraint",
            ARCHIVE,
        )


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--study-dir", type=Path)
    parser.add_argument("--density-dir", type=Path)
    parser.add_argument("--ledger", type=Path)
    args = parser.parse_args()
    before = sources()
    cmd = []
    if args.study_dir:
        cmd.extend(["--study-dir", str(args.study_dir)])
    if args.ledger:
        cmd.extend(["--ledger", str(args.ledger)])
    data, pin = subprocess_report("check_route_physics.py", cmd)
    checkpoint = early(data)
    tracks = models(float(F(checkpoint["receipt"]["thresholds"]["margin_J_g"])))
    tracks["16"] = {
        "sha256": pin,
        "cases": data["cases"],
        "mutations": data["diagnostics"]["rejections"],
        "clearing": data["exposed_reports"],
    }
    pressure = DomainError("density studies unavailable", ARCHIVE).detail
    exchange = DomainError("clearing study unavailable", ARCHIVE).detail
    if args.density_dir:
        pressure, stamp = subprocess_report("route_pressure.py", cwd=args.density_dir)
        check(
            pressure["separated"] == {"shared": 744, "rounding": 0, "finer": 4, "extra_digit": 104},
            "pressure control changed",
            ARCHIVE,
        )
        pressure["replay_sha256"] = stamp
    if args.study_dir:
        exposed, stamp = subprocess_report("route_exchange.py", ["--exposed"], args.study_dir)
        archive = exposed["archive"]
        panel = archive["joint"]
        check(
            len(panel) == 12
            and len({(r["solute"], r["bath_K"], r["dx"]) for r in panel}) == 12
            and sum(len(r["solvents"]) for r in panel) == 32
            and sum(len(r["unavailable"]) for r in panel) == 4
            and sum(r["group_common_J_mol"] is None for r in panel) == 5,
            "cross-solvent coverage or decision changed",
            ARCHIVE,
        )
        order, order_stamp = subprocess_report("route_order.py", ["--exposed"], args.study_dir)
        offsets, offset_stamp = subprocess_report("route_offsets.py", ["--exposed"], args.study_dir)
        coupled, coupled_stamp = subprocess_report("route_reciprocity.py", ["--exposed"], args.study_dir)
        stability, stability_stamp = subprocess_report("route_liquid_split.py", ["--exposed"], args.study_dir)
        heat_panel, heat_stamp = subprocess_report("route_heat_panel.py", ["--exposed"], args.study_dir)
        check(
            all(
                matches(p[k], order[k])
                for p in (offsets, coupled, stability, heat_panel)
                for k in ("input_sha256", "source_sha256")
            ),
            "inconsistent solvent studies",
            ARCHIVE,
        )
        verify_split_inputs(coupled, stability)
        verify_heat_inputs(coupled, stability, heat_panel)
        exchange = {
            "heat_panel_replay_sha256": heat_stamp,
            "heat_panel": heat_panel,
            "stability_replay_sha256": stability_stamp,
            "stability": stability,
            "reciprocity_replay_sha256": coupled_stamp,
            "reciprocity": coupled,
            "offsets_replay_sha256": offset_stamp,
            "offsets": offsets,
            "order_replay_sha256": order_stamp,
            "order": order_summary(order, archive["forecast_sha256"]),
            "replay_sha256": stamp,
            "forecast_sha256": archive["forecast_sha256"],
            "crosscheck": archive["crosscheck"],
            "joint": [
                {
                    k: r[k]
                    for k in (
                        "solute",
                        "bath_K",
                        "dx",
                        "domain",
                        "unavailable",
                        "required_change_J_mol",
                        "separation",
                        "first_overlap_dx_within_0_02",
                    )
                }
                for r in archive["joint"]
            ],
            "synthetic_magnitude_compatible": exposed["magnitude_compatible"],
        }
    check(sources() == before, "route sources changed during replay", FIX)
    return report(
        scope="synthetic workflow and separately identified post-reveal checks",
        recommendation="withhold device ranking",
        physical=dispositions(),
        owner=handoff.OWNER,
        tracks=tracks,
        checkpoint=checkpoint,
        pressure=pressure,
        exchange=exchange,
        sources=before,
        cap={"cores": 8, "GiB": 16, "seconds": 3600},
        spend=0,
    )


if __name__ == "__main__":
    trial.run(run)
