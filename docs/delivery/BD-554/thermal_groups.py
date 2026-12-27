"""Use the staged Rust molecular graph for liquid group assignments, on explicit request."""
from fractions import Fraction
from io import StringIO
from pathlib import Path
import runpy
import subprocess

from thermal_equilibrium import identifier, outward
from thermal_estimates import DomainError, check, mw


HERE = Path(__file__).resolve().parent
VALIDATE = runpy.run_path(str(HERE.parent / "FW-51" / "validate_envelope_v1.py"))
CODES = VALIDATE["load_registered_codes"]()
FIX = ("Give one SMILES per liquid species in structures, a matching parameter table and "
       "an explicit --fchem executable. Omit manual counts.")
REPLAY = "Rebuild the staged fchem and retry structure inspect on the same single molecule."
SCOPE = ("Use one neutral unlabelled molecule. Supported families include acyclic alkanes, "
         "cyclohexane, primary or secondary alkanols, methanol, acetone, methyl-substituted "
         "or unsubstituted six-membered arenes and original-model saturated monoacids. "
         "Otherwise supply independently checked counts to the manual calculation.")

# Each count is a number of distinct matching atom sets. Composite
# groups replace overlapping single-atom matches below.
PATTERNS = {
    "CH3": "[CX4H3;+0]",
    "CH2": "[CX4H2;+0]",
    "CH": "[CX4H1;+0]",
    "C": "[CX4H0;+0]",
    "ACH": "[cH1;+0]",
    "AC": "[cH0;+0]",
    "ACCH3": "[cH0;+0][CX4H3;+0]",
    "methanol": "[OX2H1;+0][CX4H3;+0]",
    "primary": "[OX2H1;+0][CX4H2;+0]",
    "secondary": "[OX2H1;+0][CX4H1;+0]",
    "tertiary": "[OX2H1;+0][CX4H0;+0]",
    "COOH": "[OX2H1;+0][CX3H0;+0]=[OX1;+0]",
    "HCOOH": "[OX2H1;+0][CX3H1;+0]=[OX1;+0]",
    "acetone": "[CX4H3;+0][CX3H0;+0](=[OX1;+0])[CX4H3;+0]",
}


def _checked(raw, code, argv):
    try:
        env = mw["document"](StringIO(raw.decode("utf8")))
        errors = VALIDATE["validate_envelope"](env, CODES)
    except (ValueError, LookupError, TypeError, AttributeError, ArithmeticError, RecursionError) as exc:
        raise DomainError("unreadable structure record", REPLAY) from exc
    check(not errors and env["command"] == ["structure", "inspect"] and env["provenance"] == "annex:fchem"
          and isinstance(env.get("replay_handle"), dict)
          and env["replay_handle"].get("argv") == ["fchem", *argv], "unmatched structure record", REPLAY)
    if code and env["claim_class"] == "Refused":
        why = env["refusal"]
        error = DomainError(why["what"], why["fix"])
        error.detail["refusal"] = why["code"]
        raise error
    record = env["payload"]
    check(code == 0 and env["claim_class"] == "NoClaim" and record["schema"] == "fchem.structure.v1",
          "unexpected structure claim", REPLAY)
    check(record["charge"] == 0 and record["separate_parts"] == 1
          and record["mass_basis"] == "standard atomic weights", "unsupported molecular state", SCOPE)
    rows = [r for r in record["groups"] if r["group"] == "--count"]
    check([r["pattern"] for r in rows] == list(PATTERNS.values()) and
          all(type(r["count"]) is int and 0 <= r["count"] <= record["heavy_atoms"] for r in rows),
          "missing or mismatched structure counts", REPLAY)
    return record, {k: r["count"] for k, r in zip(PATTERNS, rows, strict=True)}


def _inspect(binary, smiles):
    argv = ["structure", "inspect", smiles]
    for pattern in PATTERNS.values():
        argv.extend(["--count", pattern])
    argv.extend(["--format", "json"])
    try:
        run = subprocess.run([str(binary), *argv], stdin=subprocess.DEVNULL, capture_output=True,
                             timeout=65, check=False)
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise DomainError("could not finish structure inspect", REPLAY) from exc
    return _checked(run.stdout, run.returncode, argv)


def _formula(c, h, o):
    return "".join(atom+(str(n) if n > 1 else "") for atom, n in zip("CHO", (c, h, o)) if n)


def _assign(record, matches, modified):
    """Require complete C, H, O and heavy-atom balances independently of the names."""
    g = matches
    chains = {k: g[k] for k in ("CH3", "CH2", "CH", "C") if g[k]}
    rings = record["ring_sizes"]
    aryl = g["ACH"]+g["AC"]
    acid = g["COOH"]+g["HCOOH"]
    alcohol = g["methanol"]+g["primary"]+g["secondary"]+g["tertiary"]
    ketone = g["acetone"]
    c = sum(chains.values())+aryl+acid+ketone
    h = 3*g["CH3"]+2*g["CH2"]+g["CH"]+g["ACH"]+acid+g["HCOOH"]+alcohol
    o = 2*acid+alcohol+ketone
    check(c > 0 and c+o == record["heavy_atoms"] and record["formula"] == _formula(c, h, o),
          "groups do not account for the molecular formula", SCOPE)
    check(acid+alcohol+ketone <= 1, "multiple oxygen functions", SCOPE)
    if aryl:
        methyl = g["ACCH3"]
        check(not o and rings and all(r == 6 for r in rings) and methyl == c-aryl == g["CH3"]
              and methyl <= g["AC"], "unsupported aromatic substitution", SCOPE)
        result = {"ACH": g["ACH"], "AC": g["AC"]-methyl, "ACCH3": methyl}
        return {k: n for k, n in result.items() if n}
    if rings:
        check(rings == [6] and not o and chains == {"CH2": 6}, "unsupported cyclic molecule", SCOPE)
        return {"CY-CH2" if modified else "CH2": 6}
    if acid:
        check(not modified, "no Dortmund acid assignment in this model", SCOPE)
        chains["HCOOH" if g["HCOOH"] else "COOH"] = 1
    elif ketone:
        check(chains == {"CH3": 2}, "expected acetone", SCOPE)
        return {"CH3CO": 1, "CH3": 1}
    elif g["methanol"]:
        check(chains == {"CH3": 1}, "expected methanol", SCOPE)
        return {"CH3OH": 1}
    elif alcohol:
        check(not g["tertiary"], "unsupported tertiary alcohol", SCOPE)
        hydroxyl = "OH (P)" if g["primary"] else "OH (S)"
        chains[hydroxyl if modified else "OH"] = 1
    return chains


def _species(op, args):
    if op in ("solute_order", "solute_bath", "solute_transfer"):
        if op == "solute_transfer":
            rows = args.get("solutions")
            check(isinstance(rows, dict) and 2 <= len(rows) <= 16, "expected named liquid samples", FIX)
            rows = list(rows.values())
        else:
            rows = args.get("observations")
            check(isinstance(rows, list) and 2 <= len(rows) <= 256, "expected solvent observations", FIX)
        names = [args.get("solute")]
    elif op == "liquid_layer_test":
        layers = args.get("layers")
        check(isinstance(layers, list) and len(layers) == 2
              and all(isinstance(layer, dict) and len(layer) == 2 for layer in layers)
              and layers[0].keys() == layers[1].keys(), "expected the same two ternary layer coordinates", FIX)
        names, rows = [*layers[0], args.get("balance_species")], []
    elif op == "liquid_flash":
        feed = args.get("mole_fractions")
        check(isinstance(feed, dict) and 2 <= len(feed) <= 3, "expected liquid mole fractions", FIX)
        names, rows = list(feed), []
    elif op == "liquid_tie_line":
        names, rows = args.get("components"), []
        check(isinstance(names, list) and len(names) == 3, "expected three liquid components", FIX)
    else:
        check(op in ("liquid_properties", "binary_vapor", "liquid_cloud", "group_phase_curve",
                     "phase_partition", "phase_inventory", "phase_heat", "phase_contact", "phase_contrast",
                     "phase_readout", "phase_assay", "liquid_stability",
                     "solute_solubility", "solute_saturation"), "unsupported structure calculation", FIX)
        names, rows = args.get("pair"), []
        check(isinstance(names, list) and len(names) == 2, "expected a binary liquid", FIX)
        if op == "solute_solubility":
            rows = [args[k] for k in ("cosolvent", "reference") if args.get(k) is not None]
    check(all(map(identifier, names)) and len(set(names)) == len(names)
          and all(isinstance(r, dict) and identifier(r.get("solvent")) for r in rows),
          "invalid liquid species labels", FIX)
    return set(names) | {r["solvent"] for r in rows}


def _tables(op, args):
    check("counts" not in args, "choose structures or manual counts", FIX)
    if op == "solute_transfer":
        groups = args.get("group_models")
        check(isinstance(groups, list) and 1 <= len(groups) <= 2
              and all(isinstance(g, dict) and g.keys() == {"parameters"} for g in groups),
              "give parameters alone for each transfer model", FIX)
        groups = [dict(g) for g in groups]
        args["group_models"] = groups
    else:
        groups = [args]
    tables = {}
    for group in groups:
        parameters = group.get("parameters")
        check(isinstance(parameters, dict) and "subgroups" in parameters and "interaction_K" in parameters,
              "the graph supplies no interaction parameters", FIX)
        modified = parameters.get("model") == "dortmund"
        check(modified or "model" not in parameters, "unknown parameter family", FIX)
        name = "Dortmund_UNIFAC" if modified else "original_UNIFAC"
        check(name not in tables, "duplicate parameter family", FIX)
        group["counts"] = {}
        tables[name] = group["counts"]
    return tables


def _mass_range(record):
    # Native lo and hi are outward decimal strings. Converting each
    # independently to its nearest float could shrink that interval.
    mass = record.get("molar_mass")
    check(isinstance(mass, dict) and mass.keys() == {"lo", "hi", "unit"} and mass["unit"] == "g/mol"
          and record.get("mass_basis") == "standard atomic weights", "unrecognized molar mass basis", REPLAY)
    ends = [mass["lo"], mass["hi"]]
    check(all(isinstance(v, str) and 1 <= len(v) <= 32 and v.isascii() and v.count(".") <= 1
              and all(s.isdigit() for s in v.split(".")) for v in ends), "invalid structure molar mass", REPLAY)
    lo, hi = map(Fraction, ends)
    check(1e-6 <= lo <= hi <= 1e9, "invalid structure mass interval", REPLAY)
    return [outward(lo, True), outward(hi, False)]


def from_graphs(request, binary, solve):
    check(isinstance(request, dict) and request.keys() == {"operation", "inputs"}
          and isinstance(request["inputs"], dict) and binary is not None, "expected --fchem and a request", FIX)
    op, args = request["operation"], dict(request["inputs"])
    structures = args.pop("structures", None)
    check(isinstance(structures, dict) and 2 <= len(structures) <= 17 and structures.keys() == _species(op, args)
          and all(isinstance(s, str) and 1 <= len(s) <= 512 and s.isascii() and s.isprintable()
                  and " " not in s and not s.startswith(("-", "@")) for s in structures.values()),
          "supply exactly one SMILES for each species, including reference solvents", FIX)
    tables = _tables(op, args)
    try:
        program = Path(binary).resolve(strict=True)
    except (OSError, RuntimeError, ValueError) as exc:
        raise DomainError("could not locate fchem", REPLAY) from exc
    weighted = op in ("phase_partition", "phase_inventory", "phase_heat", "phase_contact",
                      "phase_contrast", "phase_readout", "phase_assay")
    weighted = weighted or (op == "liquid_layer_test" and "grams" in args)
    use_masses = weighted and "molar_mass_g_mol" not in args
    if use_masses:
        args["molar_mass_g_mol"] = {}
    records, seen = {}, set()
    for key, smiles in sorted(structures.items()):
        try:
            record, matches = _inspect(program, smiles)
            check(record["molecule"] not in seen, "same molecule under different species names", FIX)
            seen.add(record["molecule"])
            if use_masses:
                args["molar_mass_g_mol"][key] = _mass_range(record)
            for family, counts in tables.items():
                counts[key] = _assign(record, matches, family == "Dortmund_UNIFAC")
        except DomainError as error:
            error.detail["species"] = key
            raise
        records[key] = {k: record[k] for k in ("molecule", "canonical_smiles", "formula",
                                                "stereo_stated", "stereo_open")}
        records[key]["smiles"] = smiles
        if use_masses:
            records[key].update(molar_mass=record["molar_mass"], mass_basis=record["mass_basis"])
    result = solve(dict(operation=op, inputs=args))
    result["structure_basis"] = dict(
        molecules=records, counts=tables,
        method="fchem structure inspect with SMARTS. Group counts ignore stereochemistry and may "
               "coincide across isomers. Parameters and pure properties are separate inputs.")
    if weighted:
        result["structure_basis"]["mass_source"] = "structure_inspect" if use_masses else "explicit_input"
    return result
