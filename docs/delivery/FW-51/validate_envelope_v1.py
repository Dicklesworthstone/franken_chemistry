#!/usr/bin/env python3
"""Validate fchem.cli-envelope.v1 JSON envelopes & contract refusal codes (FW-51.01).

With `-`, validate the envelopes on standard input instead, one per line.
"""
import functools
import json
import re
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCHEMA_PATH = Path(__file__).resolve().parent / "fchem_envelope_v1.schema.json"
GOLDEN_PATH = Path(__file__).resolve().parent / "golden_envelopes.json"
CONTRACT_PATH = Path(__file__).resolve().parent / "FCHEM_CLI_V1_CONTRACT.md"
CATALOGUE_PATH = ROOT / "plan" / "rendered" / "sec29_6_refusal_catalogue.md"
PLAN_PATH = ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
VERB_SCHEMAS = ROOT / "annex" / "fchem-cli" / "schemas"

# The CLI remains runnable under python -I, without editing sys.path.
fields = runpy.run_path(str(SCHEMA_PATH.parents[1] / "fixture_schema.py"))
load_json = fields["load_json"]
SCHEMA = load_json(SCHEMA_PATH)
VALID_CLASSES = SCHEMA["properties"]["claim_class"]["enum"]


def load_registered_codes() -> set[str]:
    txt = CATALOGUE_PATH.read_text(encoding="utf-8")
    return set(re.findall(r"FCHEM-[A-Z0-9]+-[A-Z0-9-]+", txt))


@functools.cache
def plan_ids() -> frozenset[str]:
    """Every lab protocol and open owner question that the plan names."""
    return frozenset(re.findall(r"\b(?:PROT-[A-Z]+|OPEN-OWN)-[0-9]{2}\b", PLAN_PATH.read_text(encoding="utf-8")))


@functools.cache
def verb_schemas() -> dict[tuple[str, ...], dict]:
    """What each staged verb may put into its envelope, by command."""
    schemas = [load_json(path) for path in sorted(VERB_SCHEMAS.glob("*.schema.json"))]
    return {tuple(schema["properties"]["command"]["const"]): schema for schema in schemas}


def verb_errors(env: dict) -> list[str]:
    """The payload has the shape that the verb publishes, and a refusal has one of its codes."""
    command, payload, refusal = env.get("command"), env.get("payload"), env.get("refusal")
    if env.get("provenance") != "annex:fchem" or command == ["fchem"]:  # `fchem` alone: no verb ran.
        return []
    if not isinstance(command, list) or not all(isinstance(word, str) for word in command):
        return []  # The envelope schema reports this.
    schema = verb_schemas().get(tuple(command))
    if schema is None:
        return [f"VERB-SCHEMA: {' '.join(command)!r} has no schema in annex/fchem-cli/schemas"]
    if env.get("claim_class") == "Refused":
        rules = schema["then"]["properties"]
        code = refusal.get("code") if isinstance(refusal, dict) else None
        codes = rules["refusal"]["properties"]["code"]["enum"]
        errs = [] if code in codes else [f"REFUSAL-CODE: {' '.join(command)!r} does not publish {code!r}"]
        kinds = rules["payload"]["anyOf"]
    else:
        errs, kinds = [], schema["else"]["properties"]["payload"]["anyOf"]
    said = payload.get("schema") if isinstance(payload, dict) else None
    tried = []
    for kind in kinds:
        errors = list(fields["field_errors"](kind, payload, "payload"))
        own = said is not None and kind.get("properties", {}).get("schema", {}).get("const") == said
        tried.append((bool(errors) and not own, len(errors), errors))
    # One kind has to fit. If none does, the one that the payload names says what is wrong, or else the nearest one.
    return errs + [f"PAYLOAD-SHAPE: {error}" for error in min(tried, key=lambda row: row[:2])[2]]


def record_errors(passport: dict, admitted: object) -> list[str]:
    """Rules for any passport: it shows no admission that the envelope lacks, and only steps that the plan defines."""
    errs = []
    authority = passport.get("authority")
    authority = authority if isinstance(authority, dict) else {}
    if admitted is not True and (authority.get("admitted") is not None or passport.get("grants")):
        errs.append("PASSPORT-ADMITTED: the envelope is not admitted, so its passport cannot say so")
    promote = passport.get("promote")
    for entry in promote if isinstance(promote, list) else []:
        step = entry.get("step") if isinstance(entry, dict) else None
        cited = set(re.findall(r"(?:PROT-[A-Z]+|OPEN-OWN)-[0-9]+", step)) if isinstance(step, str) else set()
        if not cited <= plan_ids() or (not cited and step != "NoKnownIdentifyingAction"):
            errs.append(f"PASSPORT-STEP: the plan does not define {step!r}")
    return errs


def stage_errors(env: dict) -> list[str]:
    """Each evaluated stage of a journey run has a passport, and no other stage has one."""
    payload = env.get("payload")
    if not isinstance(payload, dict) or payload.get("schema") != "fchem.journey-run.v1":
        return []
    stages, errs = payload.get("stages"), []
    if not isinstance(stages, list) or not all(isinstance(stage, dict) for stage in stages):
        return ["PASSPORT-STAGE: payload.stages must be a list of objects"]
    for at, stage in enumerate(stages):
        passport, where = stage.get("passport"), f"payload.stages[{at}].passport"
        if isinstance(passport, dict) != (stage.get("outcome") == "Evaluated"):
            errs.append(f"PASSPORT-STAGE: {where} does not fit the outcome {stage.get('outcome')!r}")
        if isinstance(passport, dict):
            errs.extend(fields["field_errors"](SCHEMA["properties"]["passport"], passport, where))
            errs.extend(record_errors(passport, env.get("admitted")))
    return errs


def passport_errors(env: dict) -> list[str]:
    """Rules of plan §29.4 that tie the passport to the rest of the envelope and to the plan."""
    passport, claim_class, payload = env.get("passport"), env.get("claim_class"), env.get("payload")
    if claim_class == "Refused":
        return [] if passport is None else ["PASSPORT-REFUSED: a refusal returns no value to vouch for"]
    if not isinstance(passport, dict):
        helps = isinstance(payload, dict) and payload.get("schema") == "fchem.cli-verb-help.v1"
        if env.get("provenance") == "annex:fchem" and not helps:
            return ["PASSPORT-MISSING: every result of annex:fchem needs one"]
        return []
    errs = record_errors(passport, env.get("admitted"))
    authority = passport.get("authority")
    declared = authority.get("declared") if isinstance(authority, dict) else None
    if declared != (None if claim_class == "NoClaim" else claim_class):
        errs.append(f"PASSPORT-DECLARED: {declared!r} does not match claim_class={claim_class!r}")
    return errs


def validate_envelope(env: dict, registered_codes: set[str]) -> list[str]:
    errs: list[str] = []
    if not isinstance(env, dict):
        return ["envelope must be a JSON object"]
    errs.extend(fields["field_errors"](SCHEMA, env, "envelope"))
    prov = env.get("provenance")
    rh = env.get("replay_handle")
    if isinstance(rh, dict) and rh.get("inputs_blake3") != env.get("inputs_blake3"):
        errs.append("replay_handle.inputs_blake3 must match top-level inputs_blake3")

    cc = env.get("claim_class")
    admitted = env.get("admitted")
    grants = env.get("grants")
    writes = env.get("writes_to_chemdb")

    if cc == "Validated":
        if admitted is not True or not isinstance(grants, list) or len(grants) == 0:
            errs.append("FCHEM-CLM-RAW-COLOR: claim_class='Validated' requires admitted=true and >=1 grant")
        if prov != "workspace:fchem":
            errs.append("FCHEM-CLM-RAW-COLOR: off-graph probes cannot emit claim_class='Validated'")
    elif cc in VALID_CLASSES:
        if admitted is not False or (isinstance(grants, list) and len(grants) != 0):
            errs.append(f"FCHEM-CLM-RAW-COLOR: claim_class={cc!r} requires admitted=false and grants=[]")

    if isinstance(prov, str) and prov.startswith(("annex:", "off-graph-probe:")):
        if writes is not False:
            errs.append("NL-01-PROBE-CHEMDB: off-graph probes and the annex cannot set writes_to_chemdb=true")

    budget = env.get("budget_used")
    if prov == "workspace:fchem":
        if env.get("git_rev") == "unrecorded":
            errs.append("WORKSPACE-UNRECORDED: workspace:fchem must name its revision")
        if isinstance(budget, dict) and budget.get("peak_rss_mib") is None:
            errs.append("WORKSPACE-UNRECORDED: workspace:fchem must measure its memory")

    fe = env.get("five_explicits")
    explicit_keys = SCHEMA["properties"]["five_explicits"]["required"]
    if (not isinstance(fe, dict) or set(fe) != set(explicit_keys)
            or not all(isinstance(v, str) and v.strip() for v in fe.values())):
        errs.append("FCHEM-GYM-EXPLICIT-MISSING: supply all five non-blank values")

    # A refusal may report a budget overrun. Successful results must fit
    # their own declared limits as well as the global maxima in the schema.
    if cc != "Refused" and isinstance(budget, dict):
        for used, limit, scale in (("wall_ms", "limit_wall_s", 1000),
                                   ("peak_rss_mib", "limit_rss_mib", 1),
                                   ("cores", "limit_cores", 1)):
            if (fields["number"](budget.get(used)) and fields["number"](budget.get(limit))
                    and budget[used] > scale * budget[limit]):
                errs.append(f"RULE 1.1: {used} exceeds {limit}")

    refusal = env.get("refusal")
    payload = env.get("payload")
    if cc == "Refused":
        if not isinstance(refusal, dict):
            errs.append("claim_class='Refused' requires non-null refusal object")
        else:
            code = refusal.get("code")
            if isinstance(code, str) and refusal.get("proposed") is not True and code not in registered_codes:
                errs.append(f"unregistered refusal.code {code!r} (not in sec29_6_refusal_catalogue.md)")
            if not isinstance(refusal.get("what"), str) or not refusal["what"].strip():
                errs.append("refusal.what must be a non-empty string")
            if not isinstance(refusal.get("fix"), str) or not refusal["fix"].strip():
                errs.append("REFUSAL-FIX-MISSING: refusal.fix must be a non-empty string")
            if "deciding_experiment" not in refusal:
                errs.append("refusal missing deciding_experiment")
        if writes is not False:
            errs.append("Refused envelope cannot set writes_to_chemdb=true")
    elif cc in VALID_CLASSES:
        if refusal is not None:
            errs.append(f"claim_class={cc!r} requires refusal=null")
        if not isinstance(payload, dict):
            errs.append(f"claim_class={cc!r} requires non-null payload object")

    return errs + passport_errors(env) + stage_errors(env) + verb_errors(env)


def check_contract_codes(registered_codes: set[str]) -> list[str]:
    txt = CONTRACT_PATH.read_text(encoding="utf-8")
    errs = []
    for m in re.finditer(r"FCHEM-[A-Z0-9]+-[A-Z0-9-]+", txt):
        code = m.group(0).rstrip("-")
        if code in {"FCHEM-AREA-CODE", "FCHEM-CODE"}:
            continue
        ctx = txt[max(0, m.start() - 35): m.end() + 10]
        if code not in registered_codes and "PROPOSED" not in ctx:
            errs.append(f"contract cites unregistered code {code!r}")
    return errs


def check_lines(lines) -> int:
    registered = load_registered_codes()
    count = 0
    for count, line in enumerate(lines, 1):
        try:
            text = line.decode("utf-8") if isinstance(line, bytes) else line
            envelope = fields["parse_json"](text, "input")
        except (ValueError, RecursionError) as error:
            # JSONDecodeError's own line count starts over for each record.
            reason = error.msg if isinstance(error, json.JSONDecodeError) else str(error)
            print(f"FAIL line {count}: {reason}", file=sys.stderr)
            return 1
        errs = validate_envelope(envelope, registered)
        if errs:
            print(f"FAIL line {count}: {errs}")
            return 1
    if not count:
        print("FAIL expected at least one envelope", file=sys.stderr)
        return 1
    print(f"PASS {count} envelopes")
    return 0


def main() -> int:
    # Verify JSON Schema itself parses cleanly as valid JSON.
    schema = SCHEMA
    if schema.get("$schema") != "https://json-schema.org/draft/2020-12/schema":
        raise ValueError("expected a draft 2020-12 schema")
    registered = load_registered_codes()

    # Optional jsonschema library cross-check if present in Python env.
    js_validator = None
    try:
        import jsonschema  # type: ignore
    except ModuleNotFoundError as error:
        if error.name != "jsonschema":
            raise
    else:
        jsonschema.Draft202012Validator.check_schema(schema)
        js_validator = jsonschema.Draft202012Validator(schema)
        for verb_schema in verb_schemas().values():
            jsonschema.Draft202012Validator.check_schema(verb_schema)

    bundle = load_json(GOLDEN_PATH)
    goldens = bundle["golden"]
    negatives = bundle["planted_negatives"]
    if not goldens or not negatives:
        raise ValueError("expected both golden envelopes and planted negatives")

    for g in goldens:
        name = g["name"]
        env = {k: v for k, v in g.items() if k != "name"}
        errs = validate_envelope(env, registered)
        if js_validator is not None:
            errs.extend(f"jsonschema: {e.message}" for e in js_validator.iter_errors(env))
        if errs:
            print(f"FAIL golden {name}: {errs}")
            return 1
        print(f"PASS golden {name} (provenance={env['provenance']}, claim_class={env['claim_class']})")

    for neg in negatives:
        name = neg["name"]
        tag = neg["expected_reason_tag"]
        env = neg["envelope"]
        errs = validate_envelope(env, registered)
        js_errs = [e.message for e in js_validator.iter_errors(env)] if js_validator else []
        if not errs or not any(tag in e for e in errs):
            print(f"FAIL planted negative {name}: expected tag {tag!r}, got {errs}")
            return 1
        # A schema cannot look into the plan.
        if js_validator is not None and not js_errs and tag != "PASSPORT-STEP":
            print(f"FAIL planted negative {name}: jsonschema Draft202012 failed to reject!")
            return 1
        print(f"PASS planted negative {name} rejected ({next(e for e in errs if tag in e)})")

    contract_errs = check_contract_codes(registered)
    if contract_errs:
        print(f"FAIL contract refusal codes: {contract_errs}")
        return 1
    print(f"PASS contract refusal codes verified against {len(registered)} catalogue entries (jsonschema_pkg={js_validator is not None})")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(check_lines(sys.stdin.buffer) if sys.argv[1:] == ["-"] else main())
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"FAIL {error}")
