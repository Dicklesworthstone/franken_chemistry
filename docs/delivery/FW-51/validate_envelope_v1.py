#!/usr/bin/env python3
"""Validate fchem.cli-envelope.v1 JSON envelopes & contract refusal codes (FW-51.01)."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCHEMA_PATH = Path(__file__).resolve().parent / "fchem_envelope_v1.schema.json"
GOLDEN_PATH = Path(__file__).resolve().parent / "golden_envelopes.json"
CONTRACT_PATH = Path(__file__).resolve().parent / "FCHEM_CLI_V1_CONTRACT.md"
CATALOGUE_PATH = ROOT / "plan" / "rendered" / "sec29_6_refusal_catalogue.md"

REQUIRED_KEYS = {
    "schema",
    "provenance",
    "fchem_version",
    "git_rev",
    "command",
    "run_id",
    "inputs_blake3",
    "replay_handle",
    "claim_class",
    "admitted",
    "grants",
    "writes_to_chemdb",
    "five_explicits",
    "conservation_residuals",
    "budget_used",
    "payload",
    "refusal",
}
EXPLICIT_KEYS = {"population", "protocol", "regime", "uncertainty", "stopping_policy"}
BUDGET_KEYS = {"wall_ms", "peak_rss_mib", "cores", "limit_wall_s", "limit_rss_mib", "limit_cores"}
PROV_RE = re.compile(r"^(workspace:fchem|off-graph-probe:[a-z0-9][a-z0-9-]*)$")
B3_RE = re.compile(r"^b3:[0-9a-f]{64}$")
REV_RE = re.compile(r"^[0-9a-f]{40}(-dirty)?$")
SEMVER_RE = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+([+-][0-9A-Za-z.-]+)?$")
CODE_RE = re.compile(r"^FCHEM-[A-Z0-9]+-[A-Z0-9-]+$")
VALID_CLASSES = {"Verified", "Estimated", "Validated", "NoClaim", "Refused"}


def load_registered_codes() -> set[str]:
    txt = CATALOGUE_PATH.read_text(encoding="utf-8")
    return set(re.findall(r"FCHEM-[A-Z0-9]+-[A-Z0-9-]+", txt))


def validate_envelope(env: dict, registered_codes: set[str]) -> list[str]:
    errs: list[str] = []
    if not isinstance(env, dict):
        return ["envelope must be a JSON object"]
    missing = sorted(REQUIRED_KEYS - set(env.keys()))
    extra = sorted(set(env.keys()) - REQUIRED_KEYS)
    if missing:
        for k in missing:
            if k == "five_explicits":
                errs.append("FCHEM-GYM-EXPLICIT-MISSING: missing required key 'five_explicits'")
            else:
                errs.append(f"missing required key '{k}'")
    if extra:
        errs.append(f"unexpected top-level keys: {extra}")

    if env.get("schema") != "fchem.cli-envelope.v1":
        errs.append(f"schema must be 'fchem.cli-envelope.v1', got {env.get('schema')!r}")
    prov = env.get("provenance")
    if not isinstance(prov, str) or not PROV_RE.match(prov):
        errs.append(f"invalid provenance tag: {prov!r}")
    if not isinstance(env.get("fchem_version"), str) or not SEMVER_RE.match(env["fchem_version"]):
        errs.append(f"invalid fchem_version: {env.get('fchem_version')!r}")
    if not isinstance(env.get("git_rev"), str) or not REV_RE.match(env["git_rev"]):
        errs.append(f"invalid git_rev: {env.get('git_rev')!r}")
    cmd = env.get("command")
    if not isinstance(cmd, list) or not cmd or not all(isinstance(x, str) and x for x in cmd):
        errs.append("command must be a non-empty array of non-empty strings")
    if not isinstance(env.get("run_id"), str) or not env["run_id"]:
        errs.append("run_id must be a non-empty string")
    if not isinstance(env.get("inputs_blake3"), str) or not B3_RE.match(env["inputs_blake3"]):
        errs.append(f"invalid inputs_blake3: {env.get('inputs_blake3')!r}")

    rh = env.get("replay_handle")
    if not isinstance(rh, dict):
        errs.append("replay_handle must be an object")
    else:
        for rk in ("argv", "seed", "inputs_blake3", "toolchain"):
            if rk not in rh:
                errs.append(f"replay_handle missing '{rk}'")
        if "inputs_blake3" in rh and rh["inputs_blake3"] != env.get("inputs_blake3"):
            errs.append("replay_handle.inputs_blake3 must match top-level inputs_blake3")

    cc = env.get("claim_class")
    admitted = env.get("admitted")
    grants = env.get("grants")
    writes = env.get("writes_to_chemdb")
    if cc not in VALID_CLASSES:
        errs.append(f"invalid claim_class: {cc!r}")
    if not isinstance(admitted, bool):
        errs.append("admitted must be boolean")
    if not isinstance(grants, list):
        errs.append("grants must be an array")
    if not isinstance(writes, bool):
        errs.append("writes_to_chemdb must be boolean")

    if cc == "Validated":
        if admitted is not True or not isinstance(grants, list) or len(grants) == 0:
            errs.append("FCHEM-CLM-RAW-COLOR: claim_class='Validated' requires admitted=true and >=1 grant")
        if prov != "workspace:fchem":
            errs.append("FCHEM-CLM-RAW-COLOR: off-graph probes cannot emit claim_class='Validated'")
    elif cc in VALID_CLASSES:
        if admitted is not False or (isinstance(grants, list) and len(grants) != 0):
            errs.append(f"FCHEM-CLM-RAW-COLOR: claim_class={cc!r} requires admitted=false and grants=[]")

    if isinstance(prov, str) and prov.startswith("off-graph-probe:"):
        if writes is not False:
            errs.append("NL-01-PROBE-CHEMDB: off-graph probe cannot set writes_to_chemdb=true")

    fe = env.get("five_explicits")
    if "five_explicits" in env:
        if not isinstance(fe, dict) or set(fe.keys()) != EXPLICIT_KEYS:
            errs.append("FCHEM-GYM-EXPLICIT-MISSING: five_explicits must have exact 5 keys")
        elif any(not isinstance(fe[k], str) or not fe[k].strip() for k in EXPLICIT_KEYS):
            errs.append("FCHEM-GYM-EXPLICIT-MISSING: every five_explicits entry must be a non-empty string")

    bu = env.get("budget_used")
    if not isinstance(bu, dict) or set(bu.keys()) != BUDGET_KEYS:
        errs.append("budget_used must have exact 6 budget keys")
    else:
        if bu["cores"] < 1 or bu["cores"] > 8 or bu["limit_cores"] > 8:
            errs.append("RULE 1.1: cores exceeds 8")
        if bu["limit_rss_mib"] > 16384:
            errs.append("RULE 1.1: limit_rss_mib exceeds 16384")
        if bu["limit_wall_s"] > 3600:
            errs.append("RULE 1.1: limit_wall_s exceeds 3600")

    refusal = env.get("refusal")
    payload = env.get("payload")
    if cc == "Refused":
        if not isinstance(refusal, dict):
            errs.append("claim_class='Refused' requires non-null refusal object")
        else:
            code = refusal.get("code")
            proposed = bool(refusal.get("proposed", False))
            if not isinstance(code, str) or not CODE_RE.match(code):
                errs.append(f"invalid refusal.code: {code!r}")
            elif not proposed and code not in registered_codes:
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

    return errs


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


def main() -> int:
    # Verify JSON Schema itself parses cleanly as valid JSON.
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    assert schema["$schema"] == "https://json-schema.org/draft/2020-12/schema"
    registered = load_registered_codes()

    # Optional jsonschema library cross-check if present in Python env.
    js_validator = None
    try:
        import jsonschema  # type: ignore
        js_validator = jsonschema.Draft202012Validator(schema)
    except Exception:
        js_validator = None

    bundle = json.loads(GOLDEN_PATH.read_text(encoding="utf-8"))
    goldens = bundle["golden"]
    negatives = bundle["planted_negatives"]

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
        if js_validator is not None and not js_errs:
            print(f"FAIL planted negative {name}: jsonschema Draft202012 failed to reject!")
            return 1
        print(f"PASS planted negative {name} rejected ({tag}: {errs[0]})")

    contract_errs = check_contract_codes(registered)
    if contract_errs:
        print(f"FAIL contract refusal codes: {contract_errs}")
        return 1
    print(f"PASS contract refusal codes verified against {len(registered)} catalogue entries (jsonschema_pkg={js_validator is not None})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
