"""Query the original off-graph fluid model by temperature or boiling pressure via fchem screen virial."""

import argparse
import hashlib
import json
import math
import re
import runpy
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import forecast
from study import DomainError, check, number, read_json, refusal, report

VALIDATE = runpy.run_path(str(HERE.parents[1] / "FW-51" / "validate_envelope_v1.py"))
REPLAY = "Rebuild the staged fchem and replay the original unmodified dimer grids and command."
# SHA-256 identifiers recorded at issue. No phase point or historical answer is an input.
SHA256 = {
    "N2": {
        "primary": "29625a2c87c69c6d6e43dece39974c1ebe824eb8d8cac8dac29c4945de7d69ae",
        "basis": "80f05632e104ae9ad64bab624066e1dc922ff299566d0bd02836210e7da73a15",
        "angular": "c9238c8390b010e32c66c51910b50ae7bda214021124fafb290fe5ef2aa1367f",
    },
    "H2": {
        "primary": "53efb2410ea11efcaa60e784754874e21776dfc629701e85996123a2adf9ac54",
        "basis": "8153b183bff663a7d2575904f46c3b312b5811f82ac77c30d84ad4ac7881c16c",
        "angular": "48573f7d27ec13a9ab624734e97866d14f350ef21ceebb009f00528a6b303546",
    },
}


def inputs(name, grid, blob):
    check(hashlib.sha256(blob).hexdigest() == SHA256[name][grid], "dimer grid changed", REPLAY)
    record = read_json(blob)
    check(record["grid"] == grid and record["molecule"]["graph"]["formula"] == name,
          "grid and graph disagree", REPLAY)
    return record


def surfaces(name):
    check(name in SHA256, "unsupported graph", REPLAY)
    root = HERE / "frozen" / name
    return {key: inputs(name, key, (root / f"{key}.cp.json").read_bytes()) for key in SHA256[name]}


def close(value, reference):
    return number(value) and abs(value - reference) <= 2e-10 * max(1, abs(reference))


def checked_state(pair, t, answer, search):
    """A small B2 error alone does not check the two terms used by the fluid model."""
    replay = pair.state(t)
    v = answer["repulsion_cm3_mol"] * fluid.MOLAR / 4
    state = fluid.State(t, v, answer["attraction_magnitude_cm3_mol"] * fluid.MOLAR / v)
    check(
        close(answer["repulsion_cm3_mol"], 4 * replay.volume / fluid.MOLAR)
        and close(answer["attraction_magnitude_cm3_mol"], replay.volume * replay.attraction / fluid.MOLAR)
        and close(answer["B2_cm3_mol"], replay.b2 / fluid.MOLAR)
        and close(answer["B2_cm3_mol"], state.b2 / fluid.MOLAR),
        "native pair integrals disagree with independent radial integration",
        REPLAY,
    )
    lo, hi = search
    root = None
    if pair.state(lo).b2 <= 0 <= pair.state(hi).b2:
        root = brentq(lambda temp: pair.state(temp).b2, lo, hi)
    check(answer["Boyle_K"] is None if root is None else close(answer["Boyle_K"], root),
          "inconsistent Boyle crossing", REPLAY)
    return state


@dataclass(frozen=True)
class AtTemperature:
    """Use the native virial split at the query and the same study's grid for derivatives."""

    model: fluid.PairFluid
    native: fluid.State

    def state(self, t):
        return self.native if t == self.native.t else self.model.state(t)


def evaluate(pair, point, floor, *, normal=False):
    """Use the issued free energy, stability check and coexistence solver unchanged."""
    tc = fluid.critical(pair, low=floor)
    critical = None if tc is None else dict(
        T_K=tc.t, pressure_Pa=tc.pascals(fluid.ETA_C), mol_L=1000 * fluid.MOLAR * fluid.ETA_C / tc.volume,
    )
    gap = point.attraction / fluid.A_C - 1
    check(abs(gap) > 1e-9, "critical degeneracy",
          "Move away from the critical limit before trying to resolve two densities.")
    check((gap > 0) == (tc is not None and point.t < tc.t), "unresolved critical crossing", REPLAY)
    result = dict(critical=critical, state="single fluid", saturation=None)
    if normal:
        check(tc is not None, "missing primary critical point", REPLAY)
        result["normal"] = fluid.boiling(pair, tc.t)
        check(result["normal"] is not None, "unresolved primary boiling point", REPLAY)
    if gap > 0:
        # sat calls State.coexist(), which brackets both positive-stiffness branches.
        sat = fluid.sat(AtTemperature(pair, point), point.t)
        g = sat["vapor_mol_L"] * point.volume / (1000 * fluid.MOLAR)
        liquid = sat["liquid_packing"]
        sat["vapor_packing"] = g
        sat["pressure_residual_Pa"] = point.pascals(g) - point.pascals(liquid)
        sat["mu_residual_kT"] = point.mu(g) - point.mu(liquid)
        check(
            0 < g < fluid.ETA_C < liquid < 1 and point.stiffness(g) > 0 and point.stiffness(liquid) > 0
            and abs(sat["pressure_residual_Pa"]) < 1e-5 * sat["pressure_Pa"]
            and abs(sat["mu_residual_kT"]) < 1e-8 and sat["heat_J_mol"] > 0,
            "unresolved equal-pressure and chemical-potential test",
            "Resolve the densities, derivatives and dilute vapor pressure before using this point.",
        )
        result.update(state="liquid and vapor", saturation=sat)
    return result


def sample_request(pressure_pa=None, density_mol_l=None):
    """Use exactly one mechanical constraint, or leave the sample unspecified."""
    if pressure_pa is None and density_mol_l is None:
        return None
    check(pressure_pa is None or density_mol_l is None, "two mechanical constraints",
          "Give either absolute pressure in Pa or total moles divided by vessel volume in L.")
    key, x = ("pressure_Pa", pressure_pa) if pressure_pa is not None else ("mol_L", density_mol_l)
    check(number(x) and x > 0, f"invalid {key}", "Give one positive finite pressure in Pa or density in mol/L.")
    return {key: float(x)}


def sample(point, sat, request):
    """Global equilibrium of the same Helmholtz model at fixed T with P or N/V."""
    scale = float(1000 * fluid.MOLAR / point.volume)
    p = request.get("pressure_Pa")
    n = request.get("mol_L")
    phase = "single fluid"
    low, high = 0.0, math.nextafter(1.0, 0.0)
    fractions = None
    if sat is not None:
        pressure = sat["pressure_Pa"]
        gas, liquid = sat["vapor_mol_L"], sat["liquid_mol_L"]
        if p is not None:
            # The middle root is unstable. The outer root with higher density
            # has lower chemical potential above coexistence (d mu/dP = 1/rho).
            tol = max(1e-8 * pressure, 2 * abs(sat["pressure_residual_Pa"]))
            check(abs(p - pressure) > tol, "pressure unresolved at saturation",
                  "Temperature and saturation pressure cannot fix either amount. Supply total moles per liter.")
            vapor = p < pressure
        else:
            check(min(abs(n / gas - 1), abs(n / liquid - 1)) > 1e-8,
                  "density unresolved at a coexistence endpoint",
                  "Resolve the total density relative to both saturation densities before assigning a trace phase.")
            if gas < n < liquid:
                # N/V is affine in volume fraction. Convert to mole fraction
                # only after applying the volume constraint.
                volume = (liquid - n) / (liquid - gas)
                x = gas * volume / n
                check(0 < x < 1 and 0 < volume < 1
                      and abs(n * (x / gas + (1 - x) / liquid) - 1) < 1e-10
                      and abs((volume * gas + (1 - volume) * liquid) / n - 1) < 1e-10,
                      "unresolved lever rule", "Resolve both phase densities and total density.")
                return dict(phase="liquid and vapor", pressure_Pa=pressure, mol_L=n,
                            vapor_mole_fraction=x, vapor_volume_fraction=volume)
            vapor = n < gas
        if vapor:
            phase, fractions, high = "vapor", 1.0, sat["vapor_packing"]
        else:
            phase, fractions, low = "liquid", 0.0, sat["liquid_packing"]

    fix = "Check Pa versus mol/L. Resolve the stable pressure root below the packing singularity."
    if p is not None:
        check(point.pascals(low) < p < point.pascals(high), "pressure outside numerical range", fix)
        root = brentq(lambda e: point.pascals(e) - p, low, high, xtol=1e-100, maxiter=400)
        # A cold, dense liquid can lose most of the significant figures
        # in its pressure. Check the returned mol/L after the unit round trip.
        n = root * scale
        for direction in (0.0, math.inf):
            trial = root * scale
            for _ in range(4):
                trial = math.nextafter(trial, direction)
                if low < trial / scale < high and (
                    not low < n / scale < high
                    or abs(point.pascals(trial / scale) - p) < abs(point.pascals(n / scale) - p)
                ):
                    n = trial
        eta = n / scale
        check(low < eta < high and abs(point.pascals(eta) / p - 1) <= 2e-8, "pressure root unresolved", fix)
    else:
        eta = n / scale
        check(low < eta < high, "density outside the stable packing range", fix)
        p = point.pascals(eta)
    check(0 < eta < 1 and point.stiffness(eta) > 0 and 0 < p < math.inf and 0 < n < math.inf,
          "mechanically unstable fluid", fix)
    return dict(phase=phase, pressure_Pa=p, mol_L=n,
                vapor_mole_fraction=fractions, vapor_volume_fraction=fractions)


def pair_model(record, tag):
    return forecast.model(record, method=int(tag != "hf"), order=32 if tag == "quadrature_32" else 16)


def query(virial, *, pressure_pa=None, density_mol_l=None):
    request = sample_request(pressure_pa, density_mol_l)
    errors = VALIDATE["verb_errors"]({
        "provenance": "annex:fchem", "command": ["screen", "virial"], "payload": virial,
    })
    check(not errors and virial.get("schema") == "fchem.screen-virial.v1", "invalid virial record", REPLAY)
    name, t = virial["target"]["formula"], virial["T_K"]
    raw = surfaces(name)
    floor = 30 if name == "N2" else 8  # Preserve the historical critical search interval.
    trials = {}
    for tag in ("primary", "quadrature_32", "basis", "angular", "hf"):
        grid = tag if tag in raw else "primary"
        record = raw[grid]
        graph = record["molecule"]["graph"]
        check(virial["target"]["molecule_id"] == graph["molecule_id"]
              and virial["target"]["smiles"] == graph["canonical"],
              "wrong graph for this dimer surface", REPLAY)
        pair = pair_model(record, tag)
        state = checked_state(pair, t, virial[tag], virial["range_K"])
        if tag == "primary":
            # Average over angles at the same interpolated radius. Interpolating
            # the mean would perform a different, nonlinear operation.
            weight = pair.volume.reshape(len(record["curves"]), -1)
            shell = weight.sum(axis=0)
            mean = (weight * pair.u.reshape(weight.shape)).sum(axis=0) / shell
            shortcut = (pair.core - shell @ np.expm1(-mean / t)) / fluid.MOLAR
            sensitivity = virial["sensitivity"]
            check(close(sensitivity["mean_energy_first_B2_cm3_mol"], shortcut)
                  and close(sensitivity["mean_energy_first_shift_cm3_mol"], shortcut - state.b2 / fluid.MOLAR),
                  "inconsistent angular average", REPLAY)
        trial = evaluate(pair, state, floor, normal=tag == "primary")
        if request is not None:
            trial["sample"] = sample(state, trial["saturation"], request)
        trials[tag] = trial

    primary = trials.pop("primary")
    answer = report(
        schema="fchem.fluid-query.v1",
        writes_to_chemdb=False,
        independent_custody=False,
        target=virial["target"],
        T_K=t,
        primary_pair=virial["primary"],
        primary=primary,
        controls=trials,
        MP2_controls_disagree=any(v["state"] != primary["state"] for k, v in trials.items() if k != "hf"),
        input_sha256=SHA256[name].copy(),
        original_fluid_screen=virial["original_fluid_screen"],
        limits=[
            "The issued pair split sets the hard-sphere volume and attraction of an approximate classical fluid.",
            "State describes the existence of a liquid-vapor boundary at T. Only sample applies a pressure or density.",
            "A single fluid above the loop has no liquid or vapor fraction. Neither fraction measures solid content.",
            "No solid, quantum nuclei or many-body forces. Controls show sensitivity and cannot replace the primary.",
            "No measured phase input or new score. Both original screens remain unsuccessful.",
        ],
    )
    if request is not None:
        answer.update(
            constraint=request,
            MP2_sample_disagreement=any(v["sample"]["phase"] != primary["sample"]["phase"]
                                        for k, v in trials.items() if k != "hf"),
        )
    return answer


def from_cli(binary, smiles, kelvin, *, pressure_pa=None, density_mol_l=None):
    sample_request(pressure_pa, density_mol_l)
    check(
        isinstance(smiles, str) and 1 <= len(smiles) <= 512
        and not smiles.startswith(("-", "@")) and not any(c.isspace() for c in smiles)
        and isinstance(kelvin, str) and len(kelvin) <= 256 and re.fullmatch(r"[+]?[0-9]+(?:[.][0-9]+)?", kelvin),
        "expected a SMILES and a decimal temperature", "Use N#N or [H][H] and give a positive temperature in K.",
    )
    argv = ["screen", "virial", smiles, "--kelvin", kelvin, "--format", "json"]
    run = subprocess.run([str(binary.resolve(strict=True)), *argv], stdin=subprocess.DEVNULL,
                         capture_output=True, timeout=65, check=False)
    return checked_response(run.stdout, run.returncode, argv, pressure_pa=pressure_pa,
                            density_mol_l=density_mol_l)


def checked_response(raw, code, argv, *, pressure_pa=None, density_mol_l=None):
    """Check the native record and bind the mechanical constraint separately."""
    env = read_json(raw)
    check(not VALIDATE["validate_envelope"](env, VALIDATE["load_registered_codes"]())
          and env.get("command") == argv[:2] == ["screen", "virial"] and env["provenance"] == "annex:fchem"
          and isinstance(env.get("replay_handle"), dict)
          and env["replay_handle"].get("argv") == ["fchem", *argv], "invalid native virial response", REPLAY)
    if code and env["claim_class"] == "Refused":
        why = env["refusal"]
        error = DomainError(why["what"], why["fix"])
        error.detail["refusal"] = why["code"]
        raise error
    check(code == 0 and env["claim_class"] == "Estimated" and len(argv) == 7
          and argv[3] == "--kelvin" and argv[5:] == ["--format", "json"]
          and env["payload"]["T_K"] == float(argv[4]), "unexpected native claim or temperature", REPLAY)
    answer = query(env["payload"], pressure_pa=pressure_pa, density_mol_l=density_mol_l)
    binding = [answer["schema"], env["inputs_blake3"], answer["input_sha256"], answer.get("constraint")]
    answer.update(inputs_blake3=env["inputs_blake3"], git_rev=env["git_rev"], request_sha256=request_hash(binding))
    return answer


def request_hash(binding):
    encoded = json.dumps(binding, sort_keys=True, allow_nan=False, separators=(",", ":")).encode()
    return hashlib.sha256(encoded).hexdigest()


def pressure_crossing(pair, critical, pressure):
    """The issued pressure solver supplies a candidate, subsequently checked at native T."""
    if critical is None:
        return "no critical point in search", None
    if pressure >= critical["pressure_Pa"]:
        return "at or above critical pressure", None
    candidate = fluid.boiling(pair, critical["T_K"], pressure)
    check(candidate is not None, "unresolved subcritical pressure", REPLAY)
    return "liquid and vapor", candidate["T_K"]


def boiling_result(trial, pressure):
    """Confirm the actual native split and differentiate the coexistence curve in log P."""
    sat = trial["saturation"]
    check(sat is not None and abs(sat["pressure_Pa"] / pressure - 1) < 1e-8,
          "native temperature misses saturation pressure",
          "Resolve the pressure bracket and the difference between the two pair integrations.")
    dv = 0.001 * (1 / sat["vapor_mol_L"] - 1 / sat["liquid_mol_L"])  # m³/mol
    slope = pressure * sat["T_K"] * dv / sat["heat_J_mol"]
    check(0 < slope < math.inf, "unresolved saturation slope", REPLAY)
    return dict(sat, target_residual_Pa=sat["pressure_Pa"] - pressure, dT_dlnP_K=slope)


def boil_from_cli(binary, smiles, pressure):
    """Each control solves its own isobar. No control supplies the primary temperature."""
    pressure = sample_request(pressure_pa=pressure)["pressure_Pa"]
    # Shared in-domain temperature for graph resolution and critical points only.
    anchor = from_cli(binary, smiles, "300")
    raw = surfaces(anchor["target"]["formula"])
    trials = {}
    for tag, initial in [("primary", anchor["primary"]), *anchor["controls"].items()]:
        pair = pair_model(raw.get(tag, raw["primary"]), tag)
        critical = initial["critical"]
        status, t = pressure_crossing(pair, critical, pressure)
        check(t is not None or tag != "primary", "no distinct primary liquid and vapor at this pressure",
              "Give a subcritical pressure, or use --kelvin with --pressure-pa for a single fluid.")
        trial = dict(state=status, critical=critical, saturation=None, inputs_blake3=None)
        if t is not None:
            at_root = from_cli(binary, smiles, repr(float(t)))
            check(all(at_root[key] == anchor[key] for key in ("target", "git_rev", "input_sha256"))
                  and at_root["T_K"] == t, "native inputs changed during pressure search", REPLAY)
            resolved = at_root["primary"] if tag == "primary" else at_root["controls"][tag]
            trial.update(saturation=boiling_result(resolved, pressure), inputs_blake3=at_root["inputs_blake3"])
        trials[tag] = trial

    schema = "fchem.fluid-boiling.v1"
    binding = [schema, anchor["request_sha256"], pressure, {k: v["inputs_blake3"] for k, v in trials.items()}]
    primary = trials.pop("primary")
    return report(
        schema=schema, writes_to_chemdb=False, independent_custody=False,
        target=anchor["target"], pressure_Pa=pressure, git_rev=anchor["git_rev"],
        input_sha256=anchor["input_sha256"], reference_300K_inputs_blake3=anchor["inputs_blake3"],
        request_sha256=request_hash(binding), primary=primary, controls=trials,
        original_fluid_screen=anchor["original_fluid_screen"],
        limits=[
            "Each saturation point uses the same absolute pressure at its own temperature.",
            "The local slope is in kelvin per unit of natural log pressure. Amounts require a volume constraint.",
            "Classical pair model only. No solid, quantum nuclei, many-body forces or physical error bound.",
            "Controls cannot replace the primary. No measured input or new score. Both original screens failed.",
        ],
    )


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise DomainError(message, "Supply a graph and either --boil-pa alone or --kelvin with at most one "
                          "of --pressure-pa or --density-mol-l.")


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        if getattr(namespace, self.dest) is not None:
            parser.error(f"{option_string} was supplied twice")
        setattr(namespace, self.dest, values)


def run(argv=None):
    cli = Parser(description=__doc__, allow_abbrev=False)
    cli.add_argument("--fchem", required=True, type=Path, action=Once, help="path to the trusted staged binary")
    cli.add_argument("smiles")
    target = cli.add_mutually_exclusive_group(required=True)
    target.add_argument("--kelvin", action=Once, help="absolute temperature as a plain decimal")
    target.add_argument("--boil-pa", type=float, action=Once, help="find boiling temperature at absolute pressure in Pa")
    group = cli.add_mutually_exclusive_group()
    group.add_argument("--pressure-pa", type=float, action=Once, help="fixed absolute pressure in Pa")
    group.add_argument("--density-mol-l", type=float, action=Once, help="total amount per vessel volume in mol/L")
    args = cli.parse_args(argv)
    if args.boil_pa is not None:
        if args.pressure_pa is not None or args.density_mol_l is not None:
            cli.error("a boiling calculation takes only --boil-pa")
        return boil_from_cli(args.fchem, args.smiles, args.boil_pa)
    return from_cli(args.fchem, args.smiles, args.kelvin, pressure_pa=args.pressure_pa,
                    density_mol_l=args.density_mol_l)


if __name__ == "__main__":
    try:
        response = run()
        print(json.dumps(response, allow_nan=False, indent=2, sort_keys=True))
    except (ValueError, TypeError, KeyError, OSError, RuntimeError, ArithmeticError, subprocess.SubprocessError) as exc:
        refusal(exc, "unable to resolve the native pair and fluid calculation", REPLAY)
