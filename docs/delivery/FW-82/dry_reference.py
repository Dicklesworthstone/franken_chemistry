"""Read dry network histories and check native shear calculations against a sweep."""
from fractions import Fraction as F
from hashlib import sha256
from io import StringIO
from pathlib import Path
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
BRIDGE = "FCHEM-IO-BRIDGE"
CHECK = "Run fchem migrate ledger --input FILE --format json. Check the whole history, dry volume, Tg and query."
MATCH = "Use the same dry network and state, under the measured linear shear conditions on the reference card."


def named(x):
    return isinstance(x, str) and x.strip() == x and x.isprintable() and 0 < len(x) <= 1024


def endpoints(interval):
    lo, hi = interval["lo"], interval["hi"]
    if isinstance(lo, bool) or isinstance(hi, bool):
        raise ValueError("invalid native interval")
    lo, hi = F(lo), F(hi)
    if lo > hi:
        raise ValueError("reversed native interval")
    return lo, hi


def matches(value, expected):
    return isinstance(value, int) and not isinstance(value, bool) and value == expected


def envelope(dma, doc, command, check):
    """Require the original unadmitted calculation, including the native input binding."""
    require = dma["require"]
    validate = runpy.run_path(str(HERE.parent / "FW-51" / "validate_envelope_v1.py"))["validate_envelope"]
    require(doc["command"] == command and doc["provenance"] == "annex:fchem"
            and doc["claim_class"] == "Estimated" and doc["admitted"] is False
            and doc["grants"] == [] and doc["writes_to_chemdb"] is False
            and doc["refusal"] is None and doc["passport"]["provenance"] == doc["inputs_blake3"]
            and not validate(doc, set()), "Expected an unadmitted " + " ".join(command) + " calculation",
            BRIDGE, check)


def source(dma, path, name, check, limit=262144):
    require = dma["require"]
    if path == "-":
        raw = sys.stdin.buffer.read(limit+1)
    else:
        require(Path(path).is_file(), f"Supply the {name} as a regular file or -", BRIDGE, check)
        with Path(path).open("rb") as stream:
            raw = stream.read(limit+1)
    require(0 < len(raw) <= limit, f"Expected a {name} of at most {limit // 1024} KiB", BRIDGE, check)
    return raw


def native(dma, program, args, raw, check):
    dma["require"](named(program), "Specify a trusted fchem executable", BRIDGE, check)
    run = subprocess.run([program, *args], input=raw, capture_output=True, timeout=60)
    dma["require"](len(run.stdout) <= 64*1024*1024, "Native response exceeds 64 MiB", BRIDGE, check)
    doc = dma["LP"]["document"](StringIO(run.stdout.decode("utf8")))
    if run.returncode:
        refusal = doc["refusal"]
        raise dma["Refused"](refusal["what"], refusal["code"], refusal["fix"])
    return doc

def frequency(dma, rows, lower, upper, first, last, *, measured_hz=False):
    # For angular readings require the whole 2*pi enclosure to fit. A frequency
    # originally reported in cycles per second compares directly, even at a tie.
    lo = lower if measured_hz else lower*dma["RAD_HI"]
    hi = upper if measured_hz else upper*dma["RAD_LO"]
    dma["require"](0 < first <= lower <= upper <= last and lo <= rows[0][0] <= rows[-1][0] <= hi,
                   "The measured frequencies must lie inside the declared query in Hz" if measured_hz else
                   "The measured angular frequencies must lie inside the declared query in Hz", "FCHEM-PROT-OUT-OF-BAND",
                   "Check rad/s versus Hz. Use a reference and query covering all the measured frequencies.")


def selection(dma, doc, raw, query):
    """The issued envelope binds the input text. Only transitions advance the physical step."""
    require = dma["require"]
    envelope(dma, doc, ["migrate", "ledger"], CHECK)
    records = doc["payload"]["records"]
    initial, final = records[0], records[-1]
    require(initial["stage"] == "input" and initial["payload"]["document"].encode() == raw and named(initial["run"])
            and final["stage"] == "complete" and matches(final["payload"]["actions"], len(records)-2)
            and final["payload"]["species_balance_closed"] is True
            and final["payload"]["element_and_charge_closed"] is True,
            "Incomplete ledger or different source document", BRIDGE, CHECK)
    steps, found = 0, []
    for index, record in enumerate(records):
        require(record["run"] == initial["run"] and record["schema"] == "fchem.migrant-ledger.result.v1"
                and record["inputs"] == dict(run=initial["run"], record_stage="input", document_field="payload.document")
                and record["outcome"] == "accepted" and record["colour"] == "Estimated"
                and record["authority"] == "unadmitted" and record["grants"] == [] and record["refusal"] is None,
                "Inconsistent ledger record", BRIDGE, CHECK)
        if index in (0, len(records)-1):
            continue
        data = record["payload"]
        if record["stage"] == "transition":
            steps += 1
            require(matches(data["receipt"]["step"], steps), "Out-of-order ledger transition", BRIDGE, CHECK)
        else:
            require(record["stage"] in ("plateau", "extent-limit") and matches(data["action_index"], index)
                    and matches(data["after_steps"], steps) and data["applied"] is False,
                    "Query does not describe the current history step", BRIDGE, CHECK)
            if record["stage"] == "plateau" and data["query"] == query:
                found.append(data)
    require(matches(final["payload"]["steps"], steps) and len(found) == 1,
            "Select exactly one named plateau query in a complete history", BRIDGE, CHECK)
    return found[0]


def reference(dma, data, settings, rows, *, measured_hz=False):
    specimen, state, mode, temperature, _, _ = settings
    report = data["report"]
    ref, use, topology = report["reference"], report["query"], report["network_topology"]
    tg = use["measured_tg"]
    require = dma["require"]
    require(specimen == ref["network"] == topology["network"] and mode == "shear"
            and matches(ref["after_steps"], data["after_steps"]) and state == ref["state_scope"] == use["scope"] == tg["scope"],
            "Network, history, state or shear mode differs from the sweep", "FCHEM-ID-POOLED-METHOD", MATCH)
    t_lo, t_hi = endpoints(ref["valid_temperature_k"])
    t_use = use["temperature_k"]
    t_glass = tg["temperature_k"]
    margin = F(use["margin_k"])
    require(t_use["unit"] == t_glass["unit"] == "K" and t_glass["kind"] == "Measurement"
            and named(tg["method"]) and named(t_glass["source"]) and margin >= 0
            and endpoints(t_use["bounds"]) == (temperature, temperature) and t_lo <= temperature <= t_hi
            and temperature > endpoints(t_glass["bounds"])[1] + margin,
            "Need a point temperature matching the sweep, above the measured Tg band plus margin",
            "FCHEM-RUNG-OFF-PLATEAU", MATCH)
    frequency(dma, rows, *endpoints(use["frequency_hz"]), *endpoints(ref["valid_frequency_hz"]),
              measured_hz=measured_hz)
    members = {name: endpoints(report["permanent_shear_pa"][name]) for name in ("affine", "phantom")}
    require(all(0 <= lo <= hi for lo, hi in members.values()) and ref["dry_volume_m3"]["unit"] == "m3"
            and endpoints(ref["dry_volume_m3"]["bounds"])[0] > 0,
            "Need a positive dry reference volume and two nonnegative shear enclosures", BRIDGE, CHECK)
    return dict(query=data["query"], card=data["card"], action_index=data["action_index"],
                topology_model=topology["model"], topology_premise=topology["topology_premise"],
                after_steps=data["after_steps"], network=specimen, state=state, gel_regime=topology["gel_regime"],
                deleted_fraction=topology["lost_fraction"], dry_state=ref, conditions=use, members=members)


def read(dma, path, program, query, premise, settings, rows, *, measured_hz=False):
    """Never execute a handle from a report or accept a user-edited output as a calculation."""
    require, Refused = dma["require"], dma["Refused"]
    require(named(query) and named(premise), "Specify --query and --same-dry-reference with the ledger",
            "FCHEM-ID-POOLED-METHOD", MATCH)
    raw = source(dma, path, "ledger", CHECK)
    try:
        doc = native(dma, program, ["migrate", "ledger", "--input", "-", "--format", "json"], raw, CHECK)
        data = selection(dma, doc, raw, query)
        result = reference(dma, data, settings, rows, measured_hz=measured_hz)
        return dict(**result, same_dry_reference=premise, ledger_sha256=sha256(raw).hexdigest(),
                    inputs_blake3=doc["inputs_blake3"], run=doc["payload"]["records"][0]["run"])
    except Refused:
        raise
    except (OSError, subprocess.TimeoutExpired, ValueError, KeyError, IndexError, TypeError, AttributeError,
            ArithmeticError, RecursionError) as exc:
        raise Refused("Cannot read the native ledger result", BRIDGE, CHECK) from exc
