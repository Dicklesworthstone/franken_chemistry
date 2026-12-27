"""FW-51.09. Run the documented commands and retain the actual JSON lines in a fresh directory."""
import argparse
import ast
from collections import Counter
from fractions import Fraction
from functools import lru_cache
import hashlib
import os
from pathlib import Path
import re
import runpy
import shlex
import shutil
import subprocess
import sys
import tempfile
import time

GUIDE = Path("annex/README.md")
TRANSCRIPT = Path("annex/fchem-cli/tests/first_session.jsonl")
SEAL = Path("data/chemdb/SEAL")
DELIVERY = Path(__file__).resolve().parents[2] / "docs/delivery"
VERBS = Path(__file__).resolve().parents[2] / "annex/fchem-cli/src/verbs.rs"
VALIDATOR = DELIVERY / "FW-51/validate_envelope_v1.py"
parse_json = runpy.run_path(str(DELIVERY / "fixture_schema.py"))["parse_json"]
# Leave room within the one-hour run for process shutdown and the final seal check.
SESSION_SECONDS = 3550

# The guide prints outward-rounded ranges. Retain the exact margins as well, so a change
# smaller than one unit in the last printed place cannot silently move a boundary.
TOUCH = {
    "contact 26.19 113.4 --errors 0.20 2":
        ("Indeterminate", "rival", "2884767/6250000", "-427513/3125000", "265039/250000"),
    "contact 23.5 88 --errors 0.1 1":
        ("Satisfied", "rival", "7162587/12500000", "2816237/12500000", "11486237/12500000"),
    "recharge 27.10 100 --errors 0 0 --supercooling 4 --supercooling-error 0.10":
        ("Indeterminate", "meets", "1077/100000", "-3003/100000", "2579/50000"),
}


@lru_cache(maxsize=1)
def verb_table(source):
    """Read only string lists and named file constants. Cross-check against --help-json at run time."""
    constants = dict(re.findall(r'(?m)^const (\w+): &str =\s*"([^"\n]+)";', source))

    def strings(body):
        values = []
        for item in ast.parse("[" + body + "]", mode="eval").body.elts:
            if isinstance(item, ast.Constant) and isinstance(item.value, str):
                values.append(item.value)
            elif isinstance(item, ast.Name) and item.id in constants:
                values.append(constants[item.id])
            else:
                raise ValueError(f"unsupported example argument in {body!r}")
        return tuple(values)

    verbs = {}
    rows = re.split(r"(?m)^\s*Verb \{\s*$", source.partition("pub const VERBS:")[2])[1:]
    for row in rows:
        def field(name, pattern):
            found = re.findall(r"(?m)^\s*" + name + r":\s*" + pattern + r",\s*$", row)
            if len(found) != 1:
                raise ValueError(f"expected one {name} per verb")
            return found[0]
        path = strings(field("path", r"&\[([^\]]*)\]"))
        example = strings(field("example", r"&\[([^\]]*)\]"))
        claim = field("class", r"ClaimClass::(\w+)")
        if not path or path in verbs or claim not in ("NoClaim", "Estimated"):
            raise ValueError(f"invalid verb {path} or claim {claim}")
        verbs[path] = (path + example, claim)
    later = re.findall(r'later\(\s*"([^"]+)",\s*"([^"]+)"', source.partition("pub const NOT_STAGED:")[2])
    if not verbs or len(verbs) != len(re.findall(r"(?m)^\s*path: &\[", source)):
        raise ValueError("incomplete staged command table")
    if not later or len(later) != len(dict(later)) or any((name,) in verbs for name, _ in later):
        raise ValueError("missing, duplicate or contradictory unstaged command")
    return verbs, dict(later)


def expand(args):
    """The typed command. This reads the --args files itself, so that the program is not checked against its own reading."""
    words = list(args)
    if "--args" not in words[:-1]:
        return words
    at = words.index("--args")
    file = VERBS.parents[3] / words[at + 1]
    if not file.is_file():
        return words
    inside = shlex.split(file.read_text(encoding="utf-8"), comments=True)
    return expand([*words[:at], *inside, *words[at + 2:]])


def match(args, verbs):
    args = expand(args)
    return max((p for p in verbs if tuple(args[:len(p)]) == p), key=len, default=())


def commands(guide):
    """Tokenize only the build and invocations. Never run the README as a shell script."""
    sections = re.split(r"^##[ \t]+", guide, flags=re.MULTILINE)[1:]
    examples = [part for part in sections if part.partition("\n")[0].strip() == "Try it"]
    if len(examples) != 1:
        raise ValueError("expected one Try it section in annex/README.md")
    blocks = re.findall(r"^```bash[ \t]*\n(.*?)^```[ \t]*$", examples[0], re.MULTILINE | re.DOTALL)
    if len(blocks) != len(re.findall(r"^```bash\b", examples[0], re.MULTILINE)):
        raise ValueError("unfinished bash example")
    lines = [shlex.split(line, comments=True) for block in blocks for line in block.replace("\\\n", "").splitlines()]
    steps = [argv for argv in lines if argv]
    if not steps or steps[0] != [
        "cargo", "build", "--release", "--locked", "--manifest-path", "annex/Cargo.toml", "-p", "fchem-cli"
    ]:
        raise ValueError("expected a single locked release build of annex/fchem-cli")
    build, *calls = steps
    # We invoke the resolved executable directly. Recognize only the documented shell setup.
    if calls and calls[0] in (
        ["alias", "fchem=annex/target/release/fchem"],
        ["export", "PATH=${CARGO_TARGET_DIR:-$PWD/annex/target}/release:$PATH"],
    ):
        calls = calls[1:]
    if len(calls) < 2 or calls[0] != ["fchem", "--help"]:
        raise ValueError("expected fchem --help and at least one example")
    verbs, _ = verb_table(VERBS.read_text(encoding="utf-8"))
    for argv in calls[1:]:
        if (argv[0] != "fchem" or not match(argv[1:], verbs)
                or any(s.split("=")[0] in ("--out-receipt", "--format", "--help", "--schema", "--help-json")
                       for s in expand(argv[1:]))):
            raise ValueError(f"unexpected example in Try it: {shlex.join(argv)}")
    return build, calls


def transcript(text):
    """Read the six FW-51.09 steps. A missing assertion must never silently skip a check."""
    prefixes = ("--help", "formula balance", "formulate recipe", "formulate weighed",
                "network --illustrative", "explain FCHEM-DUR-SERVICE-LIFE")
    counts = ((0, 0, 2), (5, 0, 0), (4, 0, 0), (1, 5, 0), (1, 0, 0), (1, 0, 1))
    lines = text.splitlines()
    if len(lines) != len(prefixes):
        raise ValueError("expected six first-session commands")
    steps = []
    for i, (line, prefix, minima) in enumerate(zip(lines, prefixes, counts), 1):
        step = parse_json(line, f"{TRANSCRIPT}:{i}")
        if not isinstance(step, dict) or set(step) - {"args", "exit", "expect", "rounds", "prints"}:
            raise ValueError(f"step {i}: unexpected transcript fields")
        args = step.get("args")
        first = prefix.split()
        if (not isinstance(args, list) or args[:len(first)] != first
                or not all(isinstance(s, str) and s and "\0" not in s for s in args)
                or any(s.split("=")[0] in ("--out-receipt", "--format", "--help-json", "--schema") for s in args)
                or type(step.get("exit")) is not int or step["exit"] != 0):
            raise ValueError(f"step {i}: expected {prefix} with exit 0")
        for key, count in zip(("expect", "rounds", "prints"), minima):
            values = step.get(key, [] if key == "prints" else {})
            if (not isinstance(values, list if key == "prints" else dict) or len(values) < count
                    or not all(isinstance(v, str) and v.strip() for v in values)):
                raise ValueError(f"step {i}: incomplete {key}")
            if key != "prints":
                for path, value in values.items():
                    if (not re.fullmatch(r"\w+(?:\.\w+)*", path) or not isinstance(value, str) or not value
                            or (key == "rounds" and not re.fullmatch(r"-?[0-9]+(?:\.[0-9]+)?", value))):
                        raise ValueError(f"step {i}: invalid {key} for {path}")
        if i == 1 and (args != first or step.get("expect") or step.get("rounds")):
            raise ValueError("help produces text")
        if i > 1 and "claim_class" not in step["expect"]:
            raise ValueError(f"step {i}: missing claim class")
        steps.append(step)
    return steps


def rounds_to(exact, shown):
    """Compare an exact integer or fraction to the printed number, including the half-place boundary."""
    if not isinstance(exact, str) or not re.fullmatch(r"-?[0-9]+(?:/[1-9][0-9]*)?", exact):
        return False
    places = len(shown.partition(".")[2])
    return abs(Fraction(exact) - Fraction(shown)) <= Fraction(1, 2 * 10**places)


def first_session(calls, steps):
    selected = [["fchem", *step["args"]] for step in steps]
    if calls[:len(selected)] != selected:
        raise ValueError("the first six commands in annex/README.md differ from the transcript")
    return selected


def verify_step(step, stdout, envelope):
    for message in step.get("prints", []):
        if message not in stdout:
            raise ValueError(f"missing output {message!r}")
    for key in ("expect", "rounds"):
        for path, want in step.get(key, {}).items():
            value = envelope
            for part in path.split("."):
                if isinstance(value, dict) and part in value:
                    value = value[part]
                elif isinstance(value, list) and part.isdecimal() and int(part) < len(value):
                    value = value[int(part)]
                else:
                    raise ValueError(f"missing {path}")
            matches = rounds_to(value, want) if key == "rounds" else (
                value == want and isinstance(value, bool) == isinstance(want, bool))
            if not matches:
                raise ValueError(f"{path}: expected {want!r}, got {value!r}")


def verify_cell_melting(envelope):
    verify_step({"expect": {
        "claim_class": "Estimated", "payload.schema": "fchem.screen-cell-fusion.v1",
        "payload.origin": "synthetic", "payload.pressure_Pa": "100000", "payload.molecules_per_cell": 1,
        "payload.tm_K.lo": "334.835614", "payload.tm_K.hi": "334.835615",
        "payload.possible_last.0.crystal": "alpha", "payload.earlier": [],
        "payload.possible_last.0.delta_V_cm3_mol": {"lo": "0", "hi": "0"},
        "payload.possible_last.0.dTm_dP_K_MPa": {"lo": "0", "hi": "0"},
    }}, "", envelope)
    result = envelope["payload"]
    forms = result["possible_last"]
    heat = result["fusion_J_mol"]
    # x + 2x² = 1 at melting. Each liquid level has probability 1/2, giving 0.03 eV.
    exact = Fraction("0.03") * Fraction("1.602176634e-19") * Fraction("6.02214076e23")
    lo, hi = Fraction(heat["lo"]), Fraction(heat["hi"])
    if (len(forms) != 1 or forms[0]["tm_K"] != result["tm_K"] or forms[0]["fusion_J_mol"] != heat
            or not lo <= exact <= hi or hi - lo > Fraction("0.0001")):
        raise ValueError("the liquid doublet must enclose the fusion heat of 0.03 eV per molecule")


def verify_cell_recipe(envelope):
    verify_step({"expect": {
        "claim_class": "Estimated", "payload.schema": "fchem.screen-cell-liquidus.v1",
        "payload.origin": "synthetic", "payload.pressure_Pa": "100000", "payload.total_parts": 100,
        "payload.target_K": "199", "payload.at_target": "supported",
        "payload.best_liquidus_K.lo": "198.167464", "payload.best_liquidus_K.hi": "198.167465",
    }}, "", envelope)
    result = envelope["payload"]
    cells = [(c["smiles"], c["molecules_per_cell"]) for c in result["cells"]]
    rows = [(r["smiles"], r["parts"], r["sufficient_cap"], r["necessary_cap"], r["possible_last"])
            for r in result["recipe"]]
    if (result["recipe_liquidus_K"] != result["best_liquidus_K"]
            or sorted(cells) != [("CCCO", 2), ("CCO", 1)]
            or sorted(rows) != [("CCCO", 62, 62, 62, ["alpha"]), ("CCO", 38, 38, 38, [])]):
        raise ValueError("the two cell sizes require a 38/62 mole split with only the second crystal last")


def verify_regular_liquid(envelope):
    verify_step({"expect": {
        "claim_class": "Estimated", "payload.schema": "fchem.screen-liquidus.v1",
        "payload.origin": "synthetic", "payload.pressure_Pa": "101325", "payload.total_parts": 100,
        "payload.target_K": "278", "payload.at_target": "excluded", "payload.fractions.state": "partial",
        "payload.best_liquidus_K.lo": "283.48286", "payload.best_liquidus_K.hi": "283.482861",
        "payload.liquid_interaction_J_mol": {"lo": "2000", "hi": "2000"},
    }}, "", envelope)
    result = envelope["payload"]
    if (result["recipe_liquidus_K"] != result["best_liquidus_K"]
            or any(row["sufficient_cap"] != 59 or row["necessary_cap"] != 59 or
                   row["possible_last"] != (["alpha"] if row["smiles"] == "CCC(=O)O" else [])
                   for row in result["recipe"])):
        raise ValueError("only the second ingredient saturates in the regular solution at 278 K")
    # At 278 K solve 12000 - 40T + RT ln s + 2000(1-s)^2 = 0. L = 30/(1-s).
    verify_balance(result, {"CC(=O)O": (30, 30), "CCC(=O)O": (70, "43.4368553758102065")},
                   "0.734368553758102065")


def verify_heating(envelope):
    """All pure feeds stay solid. Each mole transferred to liquid takes 12000 J."""
    verify_phase_amounts(envelope)
    p = envelope["payload"]
    h = p["heating"]
    zero = {"lo": "0", "hi": "0"}
    if (h["start_K"] != "210" or h["initial_liquid_mole_fraction"] != zero
            or h["final_liquid_mole_fraction"] != p["fractions"]["liquid_mole_fraction"]
            or h["separate_J_mol"] != zero or h["mixing_change_J_mol"] != zero
            or h["comparison"] != "pooled-higher"):
        raise ValueError("check the 210 to 235 K interval, its liquid fractions and pure solid control")
    expected = 12000 * Fraction("0.48285407289089721")
    for name in ("pooled_J_mol", "gain_J_mol"):
        lo, hi = (Fraction(h[name][k]) for k in ("lo", "hi"))
        if not lo <= expected <= hi or hi - lo > Fraction("0.00001"):
            raise ValueError(f"{name} must enclose 12000 times the fraction that melted")


def verify_weighing(envelope):
    """Four formula masses from the normal-material intervals at 10/30/30/30 mole portions."""
    verify_heating(envelope)
    batch = envelope["payload"]["batch"]
    expected = {
        "CC(=O)O": ("7.404610801", "7.406246995"),
        "CCC(=O)O": ("27.402915906", "27.407941951"),
        "CCCC(=O)O": ("32.591737525", "32.597404888"),
        "CC(C)C(=O)O": ("32.591737525", "32.597404888"),
    }

    def edges(bounds, reference):
        for side, value in zip(("lo", "hi"), reference):
            if abs(Fraction(bounds[side]) - Fraction(value)) > Fraction("0.0000001"):
                raise ValueError(f"check the {side} mass or heat bound near {value}")

    if batch["programmed_total_g"] != "100" or len(batch["ingredients"]) != len(expected):
        raise ValueError("weigh all four ingredients of the 100 g charge")
    edges(batch["mean_molar_mass_g_mol"], ("81.086539959", "81.096910211"))
    for row in batch["ingredients"]:
        if row["smiles"] not in expected or "NormalTerrestrial" not in row["conditions"]:
            raise ValueError("weigh each unlabelled ingredient once under the ordinary atomic weights")
        edges(row["grams"], expected.pop(row["smiles"]))
    heat = batch["heating"]
    for field in ("pooled_J_g", "gain_J_g"):
        edges(heat[field], ("71.448454197", "71.457591822"))
    for field in ("separate_J_g", "mixing_change_J_g"):
        if heat[field] != {"lo": "0", "hi": "0"}:
            raise ValueError("the separate solid feed and ideal mixing term both take zero heat")

def verify_solidus(envelope):
    """The first drop in the four-component example is equimolar."""
    verify_phase_amounts(envelope)
    result = envelope["payload"]
    if result["recipe_liquidus_K"] != result["best_liquidus_K"]:
        raise ValueError("the selected example must attain the stated liquidus")
    report = result["solidus"]
    # First = 12000/(40 + R ln 4). Last = 12000/(40 - R ln 0.3).
    if (report["temperature_K"] != {"lo": "232.890809", "hi": "232.89081"}
            or report["melting_span_K"] != {"lo": "7.059343", "hi": "7.059345"}):
        raise ValueError("check first melt and the difference to the last melt")
    rows = report["first_liquid"]
    if [r["smiles"] for r in rows] != [r["smiles"] for r in result["recipe"]]:
        raise ValueError("the first liquid must include each ingredient in recipe order")
    # Each saturation is 1/4. Ten portions of the first compound run out
    # at 10/(100 * 1/4) = 2/5 of the charge.
    for b, x in [(r["mole_fraction"], Fraction(1, 4)) for r in rows] + [
            (report["max_liquid_mole_fraction"], Fraction(2, 5))]:
        lo, hi = Fraction(b["lo"]), Fraction(b["hi"])
        if not lo <= x <= hi or hi - lo > Fraction("0.0000001"):
            raise ValueError(f"expected tight first melt bounds around {x}")


def verify_phase_amounts(envelope):
    verify_step({"expect": {
        "claim_class": "Estimated", "payload.schema": "fchem.screen-liquidus.v1",
        "payload.origin": "synthetic", "payload.pressure_Pa": "101325", "payload.total_parts": 100,
        "payload.target_K": "235", "payload.at_target": "excluded", "payload.fractions.state": "partial",
        "payload.best_liquidus_K.lo": "239.950153", "payload.best_liquidus_K.hi": "239.950154",
    }}, "", envelope)
    # At 235 K, L = 10/(1 - 3s) where s = exp((40 - 12000/235)/R).
    expected = {s: (30, "12.76180242969657382") for s in ("CCC(=O)O", "CCCC(=O)O", "CC(C)C(=O)O")}
    expected["CC(=O)O"] = (10, 10)
    verify_balance(envelope["payload"], expected, "0.48285407289089721")


def verify_balance(result, expected, fraction):
    split = result["fractions"]
    rows = result["recipe"]
    amounts = split["amounts"]
    if (len(rows) != len(expected) or len(amounts) != len(expected)
            or {r["smiles"] for r in rows} != set(expected)):
        raise ValueError("the partial melt requires every distinct ingredient")

    def bounds(span, exact):
        lo, hi = Fraction(span["lo"]), Fraction(span["hi"])
        if lo < 0 or not lo <= exact <= hi or hi - lo > Fraction("0.00000001"):
            raise ValueError(f"expected tight bounds around {exact} in the phase balance")
        return lo, hi

    bounds(split["liquid_mole_fraction"], Fraction(fraction))
    for row, amount in zip(rows, amounts):
        feed, dissolved = expected[row["smiles"]]
        if row["smiles"] != amount["smiles"] or row["parts"] != feed:
            raise ValueError("the amounts must follow the chosen recipe")
        liquid = Fraction(dissolved)
        low, high = bounds(amount["liquid_parts"], liquid)
        minimum, maximum = bounds(amount["solid_parts"], feed - liquid)
        if low + maximum != feed or high + minimum != feed:
            raise ValueError("liquid and solid amounts must account for each ingredient exactly")


def verify_example(argv, envelope):
    """Check the worked examples in both the walkthrough and the full CLI run."""
    standard = "annex/fchem-cli/examples/inputs/standard-kda.gpc"
    if (argv[:3] == ["fchem", "polymer", "mwd"] and argv[4:] == ["--below-g-mol", "1000"]
            and argv[3] in (standard, str(VERBS.parents[3] / standard))):
        verify_step({"expect": {
            "claim_class": "NoClaim", "payload.basis": "weight", "payload.unit": "g/mol",
            "payload.calibration": "PS", "payload.slices": 5,
            "payload.mn": {"lo": "2400000/73", "hi": "2400000/73"},
            "payload.mw": {"lo": "192500/3", "hi": "192500/3"},
            "payload.dispersity": {"lo": "5621/2880", "hi": "5621/2880"},
            "payload.below": {"cutoff_g_mol": "1000", "number_fraction": "0", "mass_fraction": "0"},
        }}, "", envelope)
    if argv[:3] == ["fchem", "meso", "melt-recipes"] and argv[3:] == [
        "--first", "A", "100", "300", "200", "--second", "B", "100", "320", "200",
        "--batch-g", "100", "--step-g", "1", "--error-g", "0.5", "--window", "250", "310", "110",
        "--window", "310", "330", "65", "--source", "invented pair",
    ]:
        # The two narrow intervals are for different physical constructions.
        verify_step({"expect": {"claim_class": "Estimated", "payload.batch_steps": 100,
                                "payload.bands.1.example.first_g": "13", "payload.bands.1.example.second_g": "87"}},
                    "", envelope)
        labels = [(row.get("low"), row.get("high"), row.get("pooled"), row.get("separate"))
                  for row in envelope["payload"]["bands"] if isinstance(row, dict)]
        miss = "can-miss"
        if len(envelope["payload"]["bands"]) != 5 or labels != [
            (1, 12, miss, miss), (13, 14, "covers", miss), (15, 55, miss, miss),
            (56, 67, miss, "covers"), (68, 99, miss, miss),
        ]:
            raise ValueError("melting heat bands changed for the 100 g batch")
    if argv == [
        "fchem", "screen", "fusion", "annex/fchem-cli/examples/inputs/two-solids.json",
        "--origin", "synthetic", "--source", "invented phases",
    ]:
        verify_step({"expect": {
            "claim_class": "Estimated", "payload.origin": "synthetic", "payload.pressure_Pa": "101325",
            "payload.tm_K.lo": "312.5", "payload.tm_K.hi": "312.5",
            "payload.fusion_J_mol.lo": "7500", "payload.fusion_J_mol.hi": "7500",
            "payload.possible_last.0.crystal": "beta", "payload.earlier.0": "alpha",
        }}, "", envelope)
        if len(envelope["payload"]["possible_last"]) != 1:
            raise ValueError("only beta can melt last in the two-crystal example")
    if argv == [
        "fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/four-solids.json",
        "--origin", "synthetic", "--source", "invented mixture",
    ]:
        verify_step({"expect": {
            "claim_class": "Estimated", "payload.origin": "synthetic", "payload.pressure_Pa": "101325",
            "payload.total_parts": 100, "payload.target_K": "235", "payload.at_target": "supported",
            "payload.best_liquidus_K.lo": "232.890809", "payload.best_liquidus_K.hi": "232.89081",
        }}, "", envelope)
        result = envelope["payload"]
        recipe = result["recipe"]
        if (result["recipe_liquidus_K"] != result["best_liquidus_K"] or len(recipe) != 4
                or {c["smiles"] for c in recipe} != {"CC(=O)O", "CCC(=O)O", "CCCC(=O)O", "CC(C)C(=O)O"}
                or any((c["parts"], c["sufficient_cap"], c["necessary_cap"], c["possible_last"])
                       != (25, 26, 26, ["alpha"]) for c in recipe)):
            raise ValueError("the four-component recipe needs four equal shares and four possible last crystals")

    if argv == [
        "fchem", "screen", "fusion", "annex/fchem-cli/examples/inputs/levels.json",
        "--origin", "synthetic", "--source", "invented cells",
    ]:
        verify_cell_melting(envelope)
    if argv == [
        "fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/level-mixture.json",
        "--origin", "synthetic", "--source", "invented cells",
    ]:
        verify_cell_recipe(envelope)
    partial = [
        "fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/partial-melt.json",
        "--origin", "synthetic", "--source", "invented mixture", "--fractions",
    ]
    if argv == partial:
        verify_phase_amounts(envelope)
    if argv == partial + ["--heat-from", "210K"]:
        verify_heating(envelope)
    if argv == partial + ["--heat-from", "210K", "--batch-g", "100"]:
        verify_weighing(envelope)
    if argv == partial + ["--solidus"]:
        verify_solidus(envelope)
    if argv == [
        "fchem", "screen", "liquidus", "annex/fchem-cli/examples/inputs/regular-liquid.json",
        "--origin", "synthetic", "--source", "invented regular liquid", "--fractions",
    ]:
        verify_regular_liquid(envelope)
    if argv[:3] == ["fchem", "screen", "virial"]:
        # Values in cm³/mol and K from the independent integration of the issued grids.
        examples = {
            ("N#N", "--kelvin", "400"): ("N2", -2.29535603, 418.71334864, 3.93884479, 7.01299744,
                                        "sensitive to basis or orientation rule"),
            ("[H][H]", "--kelvin", "30"): ("H2", -55.22061814, 72.18700356, -32.63046334, -51.09989210,
                                           "negative across MP2 controls"),
        }
        if tuple(argv[3:]) in examples:
            name, b2, boyle, basis, mean, sign = examples[tuple(argv[3:])]
            verify_step({"expect": {
                "claim_class": "Estimated", "payload.target.formula": name, "payload.T_K": int(argv[-1]),
                "payload.sensitivity.sign": sign, "payload.hf.Boyle_K": None,
            }}, "", envelope)
            for panel, key, expected in (
                ("primary", "B2_cm3_mol", b2), ("primary", "Boyle_K", boyle),
                ("basis", "B2_cm3_mol", basis), ("sensitivity", "mean_energy_first_B2_cm3_mol", mean),
            ):
                row = envelope["payload"].get(panel)
                value = row.get(key) if isinstance(row, dict) else None
                if not (type(value) in (float, int) and abs(value - expected) <= 5e-9):
                    raise ValueError(f"{name} {panel}.{key} missed the dimer reference")
    if argv == ["fchem", "screen", "melting", "acid:14", "--reference", "acid:12=317", "--reference", "acid:16=336"]:
        # The stress range only moves the inputs. The model errors belong to an earlier panel.
        verify_step({"expect": {
            "claim_class": "Estimated", "payload.target.structure": "acid C14",
            "payload.tm_K_exact": "575139/1756", "payload.tm_K": 327.53,
            "payload.if_references_are_off.by_K": 0.5,
            "payload.if_references_are_off.exact_lo": "577521/1766", "payload.if_references_are_off.lo_K": 327.02,
            "payload.if_references_are_off.exact_hi": "572747/1746", "payload.if_references_are_off.hi_K": 328.03,
            "payload.worst_past_error_K": 5.03,
            "payload.past_errors.0.panel": "even_two", "payload.past_errors.0.worst_K": 5.03,
            "payload.past_errors.0.within_K": 3, "payload.past_errors.0.hits": 18, "payload.past_errors.0.of": 20,
            "payload.past_errors.0.scored_this_structure": True, "payload.exposure.role": "CRYSTAL:even",
        }}, "", envelope)
    # Each trace is triangular. Half of 40 s times the excess at 20 s gives 100 and
    # 80 mJ. A per-surviving-gram ratio would be 1. The imposed joint gain cancels.
    cycling = "docs/examples/pcm-retention.toml"
    if (len(argv) == 4 and argv[:3] == ["fchem", "durability", "retention"]
            and argv[3] in (cycling, str(VERBS.parents[3] / cycling))):
        verify_step({"expect": {
            "claim_class": "Estimated", "payload.property": "pcm_latent_retention",
            "payload.admitted": False, "payload.grants": [], "payload.source_documents_verified": False,
            "payload.origin": "synthetic", "payload.product_verdict": "Indeterminate",
            "payload.mass_basis": "original", "payload.original_mass_mg": {"lo": "10", "hi": "10"},
            "payload.gain_mode": "shared", "payload.cycles.0.cycle_index": 0, "payload.cycles.1.cycle_index": 50,
            "payload.cycles.0.trapezoid_mJ": "100", "payload.cycles.1.trapezoid_mJ": "80",
            "payload.cycles.0.total_mJ": {"lo": "99", "hi": "101"},
            "payload.cycles.1.total_mJ": {"lo": "396/5", "hi": "404/5"},
            "payload.cycles.1.remaining_mass_mg": {"lo": "8", "hi": "8"},
            "payload.cycles.1.J_g_original": {"lo": "198/25", "hi": "202/25"},
            "payload.cycles.1.retention": {"lo": "4/5", "hi": "4/5"},
            "payload.cycles.1.retention_percent": {"lo": "80", "hi": "80"},
        }}, "", envelope)
        if len(envelope["payload"]["cycles"]) != 2:
            raise ValueError("the example has only two acquisitions")
    if argv == ("fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 "
                "--rate-k-min 10 --through-k 313.15 --lag-s 30 --gain 1").split():
        # A 24 s rectangular pulse followed by a 60 s return. Independently, the omitted heat is
        # 250 (1 - exp(-0.8)) exp(-2) J/g of core. Keep the terminal power and the two mass bases distinct.
        verify_step({"expect": {
            "claim_class": "Estimated", "payload.synthetic": True, "payload.admitted": False, "payload.grants": [],
            "payload.inputs.lag_s": "30", "payload.samples.48.time_s": "120",
            "payload.reading.omitted_J_g_core": "18.63 to 18.64", "payload.reading.peak_excess_mW": "13.76 to 13.77",
            "payload.reduction.core_mass_mg": "3", "payload.reduction.sensible_J_g_coupon": "33",
        }}, "", envelope)
        reduction = envelope["payload"]["reduction"]
        for key, target, cap in (("window_J_g_core", "181.368695", 1), ("omitted_J_g_core", "18.631305", "0.00001"),
                                 ("full_J_g_core", 200, 1), ("latent_J_g_coupon", 60, "0.3"),
                                 ("total_J_g_coupon", 93, "0.3"), ("latent_J_m2", 6000, 30)):
            pair = reduction.get(key)
            if not isinstance(pair, list) or len(pair) != 2 or not all(isinstance(s, str) for s in pair):
                raise ValueError(f"missing DSC interval for {key}")
            lo, hi = map(Fraction, pair)
            # The independent terminal formula above is printed here to the nearest millionth.
            epsilon = Fraction(1, 2_000_000) if isinstance(target, str) else 0
            if lo > hi or lo - epsilon > Fraction(target) or hi + epsilon < Fraction(target) or hi - lo > Fraction(cap):
                raise ValueError(f"DSC {key} missed the analytic heat or exceeded its sampling error")
    verify_touch(argv, envelope)


def verify_touch(argv, envelope):
    if argv[:3] != ["fchem", "decide", "touch"]:
        return
    expected = TOUCH.get(" ".join(argv[3:]))
    if expected is None:
        return
    payload = envelope.get("payload")
    if not isinstance(payload, dict) or not isinstance(payload.get("difference"), dict):
        raise ValueError("missing touch decision")
    gap = payload["difference"]
    exact = (gap.get("exact_center"), gap.get("exact_lo"), gap.get("exact_hi"))
    if (envelope.get("claim_class") != "Estimated" or payload.get("question") != argv[3]
            or (payload.get("verdict"), payload.get("at_center"), *exact) != expected):
        raise ValueError("wrong touch decision or exact range")
    recharge = argv[3] == "recharge"
    units = "recharged fraction minus target" if recharge else "rival minus reference, kJ/m2"
    center, low, high = map(Fraction, exact)
    rounded = (center * 10**6 // 1, low * 10**6 // 1, -(-high * 10**6 // 1))
    if (gap.get("units") != units or gap.get("allowance") != (.003 if recharge else .096)
            or any(gap.get(key) != n / 10**6 for key, n in zip(("center", "lo", "hi"), rounded))):
        raise ValueError("wrong touch units, allowance or displayed range")


def seal(path):
    contents = path.read_bytes()
    if not contents.startswith(b"fchem.corpus-seal.v1\n"):
        raise ValueError(f"missing corpus seal header in {path}")
    if not re.search(rb"\nseal\tb3:[0-9a-f]{64}\n?\Z", contents):
        raise ValueError(f"missing final corpus seal in {path}")
    return hashlib.sha256(contents).hexdigest()


def new_output(parent):
    # mkdtemp creates a private directory atomically. Keep failed runs as well as successful ones.
    return Path(tempfile.mkdtemp(prefix="fchem-session-", dir=parent)) / "envelopes.jsonl"


def executable(path):
    path = Path(path).resolve()
    if not path.is_file() or not os.access(path, os.X_OK):
        raise ValueError(f"no executable at {path}")
    return path


def file_identity(path):
    try:
        info = path.stat()
    except FileNotFoundError:
        return None
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def binary(target, previous=None):
    # An automatic build may select only a fresh regular file in this target.
    # Explicit --bin is the separate opt-in for a link or a cached executable.
    release = Path(target).resolve() / "release"
    path = release / "fchem"
    if release.is_symlink() or path.is_symlink():
        raise ValueError("refusing a symlink in the build output. Use --bin PATH for a trusted executable")
    path = executable(path)
    if previous is not None and previous == file_identity(path):
        raise ValueError(f"build left {path} unchanged. Use --bin PATH to test a cached executable explicitly")
    return path


class SessionBinary:
    """Use the same resolved executable for the whole transcript, including repeated questions."""

    def __init__(self, path):
        self.path = executable(path)
        self.identity = file_identity(self.path)
        if self.identity is None:
            raise ValueError("executable disappeared before the session")

    def check(self):
        if self.path.is_symlink() or file_identity(self.path) != self.identity:
            raise ValueError("executable changed during the session")

    def run(self, args, *, timeout, data=None, cwd=None, env=None, capture_errors=False):
        self.check()
        result = subprocess.run([self.path, *args], input=data, cwd=cwd, env=env, timeout=timeout,
                                stdin=subprocess.DEVNULL if data is None else None, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE if capture_errors else None)
        self.check()
        return result


def time_left(deadline, cap=SESSION_SECONDS):
    """Each subprocess draws on the same wall clock as the build."""
    remaining = deadline - time.monotonic()
    if remaining <= 0:
        raise ValueError("session wall-time budget exhausted")
    return min(cap, remaining)


def source_revision(root, *, deadline=None):
    """The checkout takes precedence over any revision inherited from a different build."""
    if (root / ".git").exists():
        return subprocess.check_output(["git", "rev-parse", "--verify", "HEAD"], cwd=root, text=True,
                                       timeout=30 if deadline is None else time_left(deadline, 30)).strip()
    value = os.environ.get("FCHEM_GIT_REV", "")
    if value and not re.fullmatch("[0-9a-f]{40}(-dirty)?", value):
        raise ValueError("FCHEM_GIT_REV must name the full revision of the export")
    return value.removesuffix("-dirty")


def check_revision(value, source):
    if value == "unrecorded":
        return
    if not isinstance(value, str) or not re.fullmatch("[0-9a-f]{40}(-dirty)?", value):
        raise ValueError("expected a revision or unrecorded")
    if source and value.removesuffix("-dirty") != source:
        raise ValueError(f"binary revision {value} differs from source {source}")


def build_binary(build, root, *, deadline):
    """A remote build may succeed without returning any executable to this host."""
    time_left(deadline)
    env = {**os.environ, "RCH_REQUIRE_REMOTE": "1"}
    if shutil.which("sbh"):
        subprocess.run(["sbh", "check", "--need", "20G"], cwd=root, check=True, timeout=time_left(deadline, 45))
    if env.get("BUILD_SSD"):
        ssd = Path(env["BUILD_SSD"]).resolve()
        if shutil.disk_usage(ssd).free < 20 * 1024**3:
            raise ValueError("fewer than 20 GiB free on BUILD_SSD")
        env.setdefault("CARGO_TARGET_DIR", str(ssd / "build/rch-target/fchem-session"))
        if not (root / env["CARGO_TARGET_DIR"]).resolve().is_relative_to(ssd):
            raise ValueError("put CARGO_TARGET_DIR on BUILD_SSD")
    env.update(RCH_BUILD_SLOTS="1", CARGO_BUILD_JOBS="1", RCH_MAX_REMOTE_ATTEMPTS="1")
    env.setdefault("RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS", "1800")
    if (root / ".git").exists():
        dirty = subprocess.check_output(["git", "--no-optional-locks", "status", "--porcelain"], cwd=root,
                                        timeout=time_left(deadline, 30))
        env["FCHEM_GIT_REV"] = source_revision(root, deadline=deadline) + ("-dirty" if dirty else "")
    if env.get("FCHEM_GIT_REV"):
        allow = env.get("RCH_ENV_ALLOWLIST", "").split(",")
        if "FCHEM_GIT_REV" not in allow:
            env["RCH_ENV_ALLOWLIST"] = ",".join(filter(None, [*allow, "FCHEM_GIT_REV"]))
    target = (root / (env.get("CARGO_TARGET_DIR") or "annex/target")).resolve()
    previous = file_identity(target / "release/fchem")
    subprocess.run(build, cwd=root, env=env, check=True, timeout=time_left(deadline, 3400))
    return binary(target, previous)


def check_reply(raw, argv, expected, step=None, source=None):
    if raw.count(b"\n") != 1 or not raw.endswith(b"\n"):
        raise ValueError("expected one JSON line")
    reply = parse_json(raw.decode("utf-8"), "fchem output")
    if not isinstance(reply, dict) or reply.get("provenance") != "annex:fchem":
        raise ValueError("expected annex:fchem provenance")
    if reply.get("admitted") is not False or reply.get("grants") != []:
        raise ValueError("the staged command cannot admit or grant")
    verbs, _ = verb_table(VERBS.read_text(encoding="utf-8"))
    path = match(argv[1:], verbs)
    if not path or reply.get("command") != list(path):
        raise ValueError("reply belongs to the wrong verb")
    if reply.get("claim_class") != ("Refused" if expected == 2 else verbs[path][1]):
        raise ValueError("claim class disagrees with the expected exit")
    if expected == 2:
        refusal = reply.get("refusal")
        if not isinstance(refusal, dict) or refusal.get("code") != "FCHEM-DUR-SERVICE-LIFE":
            raise ValueError("expected the service-life refusal for the coating question")
    handle = reply.get("replay_handle")
    if not isinstance(handle, dict) or handle.get("argv") != argv:
        raise ValueError("replay arguments do not match the command")
    revision = reply.get("git_rev")
    check_revision(revision, source)
    if step is not None:
        verify_step(step, raw.decode("utf-8"), reply)
    verify_example(argv, reply)
    return revision


def session_digest(raw):
    """Ignore only numeric host observations in the compact envelope's first object.

    Keep all payload bytes, including exact decimal tokens and any similarly named fields.
    An unfamiliar layout retains the raw observations.
    """
    def mask(match):
        return re.sub(rb'("(?:wall_ms|peak_rss_mib)":)[0-9.]+(?=[,}])', rb'\g<1>0', match.group())

    stable = re.sub(rb'^\{"admitted":false,"budget_used":\{[^{}\n]*\}', mask, raw, flags=re.MULTILINE)
    return hashlib.sha256(stable).hexdigest()


def run_session(build, calls, output, steps=None, *, selected_binary=None, source=None, deadline):
    time_left(deadline)
    if selected_binary is None:
        print("build:", shlex.join(build), flush=True)
        exe = build_binary(build, Path.cwd(), deadline=deadline)
    else:
        exe = executable(selected_binary)
    runner = SessionBinary(exe)
    print(f"binary: {exe} SHA-256 {hashlib.sha256(exe.read_bytes()).hexdigest()}")
    ok = True
    revisions = Counter()
    with output.open("xb") as records:
        for index, argv in enumerate(calls):
            step = steps[index] if steps and index < len(steps) else None
            start = time.monotonic_ns()
            result = runner.run(argv[1:], timeout=time_left(deadline, 65))
            elapsed = (time.monotonic_ns() - start) // 1_000_000
            expected = 2 if argv[1:3] == ["durability", "screen"] else 0
            print(f"exit {result.returncode} (expected {expected}) {elapsed} ms: {shlex.join(argv)}", flush=True)
            if elapsed > 2000:
                print("SLOW: over the 2 s target")
            ok &= result.returncode == expected
            try:
                if argv == ["fchem", "--help"]:
                    verify_step(step or {"prints": ["fchem VERB"]}, result.stdout.decode("utf-8"), None)
                    continue
                records.write(result.stdout)
                revisions[check_reply(result.stdout, argv, expected, step, source)] += 1
            except (ValueError, RecursionError) as error:
                print(f"{shlex.join(argv)}: {error}", file=sys.stderr)
                ok = False
    runner.check()
    with output.open("rb") as records:
        verdict = subprocess.run([sys.executable, "-IB", VALIDATOR, "-"], stdin=records,
                                 timeout=time_left(deadline, 65))
    raw = output.read_bytes()
    print("revisions named:", ", ".join(f"{count} {rev}" for rev, count in sorted(revisions.items())))
    print("session digest:", session_digest(raw))
    print("raw digest:", hashlib.sha256(raw).hexdigest())
    time_left(deadline)
    return ok and verdict.returncode == 0 and len(revisions) == 1


def main():
    deadline = time.monotonic() + SESSION_SECONDS
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="list commands and check the seal without building or running")
    mode.add_argument("--bin", type=Path, help="test this existing executable without a build")
    parser.add_argument("--transcript", action="store_true", help="run the six first-session steps and check the numbers")
    args = parser.parse_args()
    build, calls = commands(GUIDE.read_text(encoding="utf-8"))
    raw = TRANSCRIPT.read_bytes()
    steps = transcript(raw.decode("utf-8"))
    selected = first_session(calls, steps)
    if args.transcript:
        print(f"transcript SHA-256 {hashlib.sha256(raw).hexdigest()}")
        print(f"{sum(argv in calls for argv in selected)}/{len(selected)} transcript commands in {GUIDE}")
        calls = selected
    before = seal(SEAL)
    rev = source_revision(Path.cwd(), deadline=deadline)
    print(f"checkout: {rev or 'unrecorded'} SEAL {before}")
    if args.check:
        for argv in [build, *calls]:
            print(shlex.join(argv))
        print(f"{len(calls)} commands inspected. No build or execution.")
        return 0
    output = new_output(os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR"))
    print("records:", output, flush=True)
    try:
        ok = run_session(build, calls, output, steps, selected_binary=args.bin, source=rev, deadline=deadline)
    finally:
        if seal(SEAL) != before:
            raise ValueError("SEAL CHANGED")
        print("SEAL unchanged")
    print("SESSION-OK" if ok else "SESSION-FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f"SESSION-FAILED: {error}")
