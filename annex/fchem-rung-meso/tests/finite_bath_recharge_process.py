#!/usr/bin/env python3
"""Replay the finite receiver example as a real process and parse its JSON.

Usage: python3 finite_bath_recharge_process.py /path/to/finite_bath_recharge
Synthetic controls only: this does not admit a material card or model.
"""
import json
import math
import subprocess
import sys


def command():
    args = []
    def quantity(flag, value, source):
        args.extend([flag, value, value, "illustrative", source])
    quantity("--bath-capacity-j-k", "3", 'SYNTHETIC receiver "quoted" \\ capacity μ')
    quantity("--bath-initial-temperature-k", "290", "SYNTHETIC receiver initial T")
    args.extend([
        "--bath-temperature-domain", "280", "320",
        "--bath-assumption", "SYNTHETIC isolated mixed receiver",
        "--contact-stage", "contact", "10", "10", "illustrative", "SYNTHETIC duration",
        "0.5", "0.5", "illustrative", "SYNTHETIC conductance",
        "--population", "--initial-state", "fully-remelted", "--growth", "instantaneous",
    ])
    quantity("--heat-capacity-j-k", "2", "SYNTHETIC specimen sensible capacity")
    quantity("--initial-temperature-k", "300", "SYNTHETIC specimen initial T")
    quantity("--melting-onset-k", "330", "SYNTHETIC melting onset")
    quantity("--relaxation-ratio", "0.001", "SYNTHETIC internal relaxation")
    quantity("--crystallization-energy-j", "5", "SYNTHETIC separate crystallization exotherm")
    args.extend([
        "--temperature-domain", "280", "320", "--relaxation-limit", "0.01",
        "--thermal-assumption", "SYNTHETIC constant sensible capacity",
        "--energy-allocation", "SYNTHETIC one conserved class",
        "--controls", "1", "0.0000001", "0.00000001", "0.00000001", "0.0000001", "1000000",
        "--class", "one", "1", "0.000005", "0.000005", "illustrative",
        "SYNTHETIC radius", "SYNTHETIC intact capsule",
        "--hazard", "one", "0.000005", "300", "300", "illustrative",
        "SYNTHETIC reference T", "10", "10", "illustrative", "SYNTHETIC theta",
        "280", "320", "0.0000001", "0.00001", "SYNTHETIC hazard law",
    ])
    for flag in ["--volume-rate", "--surface-rate", "--nucleant-rate"]:
        args.extend([flag, "one", "0", "0", "illustrative", "SYNTHETIC inactive control"])
    return args


def invoke(binary, args, expected=0):
    completed = subprocess.run([binary, *args], text=True, capture_output=True, timeout=60)
    assert completed.returncode == expected, (completed.returncode, completed.stdout, completed.stderr)
    lines = completed.stdout.splitlines()
    assert len(lines) == 1, completed.stdout
    def reject_constant(value):
        raise AssertionError("non-finite JSON constant: " + value)
    report = json.loads(lines[0], parse_constant=reject_constant)
    if expected == 0 and args != ["--help"]:
        assert report["schema"] == "fchem.finite-bath-recharge.v1"
        assert report["model_status"] == "Estimated" and report["admitted"] is False
        assert report["grants"] == []
    elif expected != 0:
        assert report.get("schema") != "fchem.finite-bath-recharge.v1", report
    return report


def main():
    assert len(sys.argv) == 2, "supply the compiled finite_bath_recharge example path"
    binary = sys.argv[1]
    args = command()
    report = invoke(binary, args)
    assert report["bath"]["heat_capacity"]["source"] == args[4]
    stage = report["coupled"]["stages"][-1]
    body = stage["specimen"]
    delta = 10.0 * math.exp(-0.5 * (1.0 / 2.0 + 1.0 / 3.0) * 10.0)
    assert abs(body["temperature_k"] - (294.0 + 0.6 * delta)) < 1e-9
    assert abs(stage["bath_temperature_k"] - (294.0 - 0.4 * delta)) < 1e-9
    assert abs(stage["joint_energy_residual_j"]) < 1e-7
    assert abs(stage["bath_energy_residual_j"]) < 1e-7
    assert body["released_crystallization_energy_j"] == 0
    assert body["remaining_crystallization_energy_j"] == 5
    active = args.copy()
    index = active.index("--volume-rate")
    active[index + 2:index + 4] = ["1/60", "1/60"]
    active_report = invoke(binary, active)
    active_stage = active_report["coupled"]["stages"][-1]
    active_body = active_stage["specimen"]
    released = active_body["released_crystallization_energy_j"]
    assert 0 < released < 5
    assert abs(released + active_body["remaining_crystallization_energy_j"] - 5) < 1e-10
    assert abs(active_body["sensible_energy_change_j"] +
               active_stage["bath_sensible_energy_change_j"] - released) < 1e-7
    refused = args.copy()
    index = refused.index("--controls")
    refused[index + 6] = "0"
    invoke(binary, refused, 2)
    help_report = invoke(binary, ["--help"])
    assert help_report["kind"] == "help"
    assert any("--contact-stage" in flag for flag in help_report["required"])
    print("PASS finite-bath process: strict JSON, sourced inputs, analytic exchange, latent closure, refusal, help")


if __name__ == "__main__":
    main()
