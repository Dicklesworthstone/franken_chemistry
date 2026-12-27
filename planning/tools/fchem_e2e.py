"""Run the documented staged CLI in a clean HOME and cwd. See --help for the build and output options."""
import argparse
from collections import Counter
from datetime import datetime, timezone
from functools import cache, lru_cache
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fchem_catalog as catalog
import fchem_compare as comparison
import fchem_session as session
import fchem_joint_cases as joint
import fchem_tack_cases as tack
import fchem_score_cases as scoring
from fchem_session import VERBS, match, verb_table
from journey_receipt import check_log_bindings, check_resources, mask_observations
from fchem_e2e_cases import (DECISIONS, FORMULA_TEST, MELTING_TABLE, ROBOT_DOCS, ROOT, TOUCH_TABLE, Case, SERVICE, USAGE,
                             comparison_cases, coverage, guides, journey_cases, questions)

SEAL = ROOT / session.SEAL
CONTRACT = runpy.run_path(str(session.VALIDATOR))
CODES = CONTRACT["load_registered_codes"]()
# The envelope validator accepts legacy aliases. The staged command marks a
# refusal as proposed unless it has its own row in the catalogue.
PRIMARY_CODES = set(re.findall(r"^\| (FCHEM-[A-Z0-9]+-[A-Z0-9-]+) \|",
                              CONTRACT["CATALOGUE_PATH"].read_text(encoding="utf-8"), re.MULTILINE))
SCHEMA = CONTRACT["SCHEMA_PATH"]


def encoded(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, sort_keys=True, separators=(",", ":")).encode()


def raw_b3(data):
    # The verifier also supplies the portable fallback when b3sum is unavailable.
    if sys.version_info >= (3, 11):
        return hashes["b3_bytes"](data)
    return "b3:" + subprocess.check_output(["b3sum", "--no-names", "-"], input=data, timeout=30).decode().strip()


hashes = runpy.run_path(str(session.DELIVERY / "records/verify_index.py")) if sys.version_info >= (3, 11) else None


@cache
def empty_digest():
    return raw_b3(b"")


def b3(data):
    return raw_b3(data) if data else empty_digest()


# Workers without b3sum use the portable implementation. Hashing a large executable
# twice can dominate a run. Cache by exact contents, never by directory entry or mtime.
input_digest = lru_cache(maxsize=16)(b3)


def file_digest(path):
    if hashes and (hashes["_b3_bin"]() or path.stat().st_size > 64 * 1024**2):
        return hashes["b3_file"](path)
    return input_digest(path.read_bytes())


def revision(allow_unversioned=False, root=ROOT, *, deadline=None):
    value = session.source_revision(root, deadline=deadline)
    if not value and allow_unversioned:
        return None
    if not re.fullmatch("[0-9a-f]{40}", value):
        raise ValueError("no source revision. Run in the repository or set FCHEM_GIT_REV for a pinned export")
    return value


def log_path(out, rev):
    # The section 56 reader requires an actual commit. Cargo tests on a Git-free
    # worker still exercise every command but cannot issue a qualifying log.
    return out / ("timing.jsonl" if rev else "observations.jsonl")


def output_directory(dest):
    if dest is not None:
        dest = dest.resolve()
        dest.mkdir(mode=0o700, parents=True, exist_ok=False)
        return dest
    parent = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
    if not parent:
        raise ValueError("set BIG_SCRATCH or TMPDIR, or provide a new --out directory")
    return Path(tempfile.mkdtemp(prefix="fchem-e2e-", dir=parent)).resolve()


def executable(path, *, deadline):
    session.time_left(deadline)
    if path is None:
        build, _ = session.commands((ROOT / session.GUIDE).read_text(encoding="utf-8"))
        print("Building", shlex.join(build), flush=True)
        path = session.build_binary(build, ROOT, deadline=deadline)
    return session.executable(path)


# These read the repository. The driver runs elsewhere, so it has to tell them where that is.
ROOTED = {("pack", "inspect"), ("pack", "verify"), ("pack", "rights"), ("catalog", "query"), ("journey", "run")}


def command(case):
    """Only the data locations change when running away from the repository."""
    if "--args" in case.args:
        return list(case.args)  # The paths inside such a file start at the repository, so this case runs there.
    args = []
    for token in case.args:
        if token == "crates" or token.startswith(("annex/", "crates/", "docs/", "data/")):
            location = (ROOT / token).resolve()
            if not location.is_relative_to(ROOT) or not location.exists():
                raise ValueError(f"missing or nonlocal example input {token!r}")
            token = str(location)
        args.append(token)
    if tuple(args[:2]) in ROOTED and "--root" not in args and "--help" not in args:
        args += ["--root", str(ROOT)]
    return args


def check_inventory(info, verbs, later):
    if not isinstance(info, dict) or info.get("schema") != "fchem.cli-help.v1" or info.get("provenance") != "annex:fchem":
        raise ValueError("wrong help schema or provenance")
    offered = [(v["command"], v["example"], v["claim_class"]) for v in info["verbs"]]
    expected = [(list(path), ["fchem", *args], claim) for path, (args, claim) in verbs.items()]
    if offered != expected:
        raise ValueError("binary commands, examples or claim classes differ from src/verbs.rs")
    if {tuple(v["command"]) for v in info["verbs"] if "--root DIR" in v["usage"]} != ROOTED:
        raise ValueError("the commands that take --root differ from ROOTED")
    for verb in info["verbs"]:
        check_help_codes(verb)
    if [(v["command"], v["work_item"]) for v in info["not_yet"]] != [([k], v) for k, v in later.items()]:
        raise ValueError("unstaged list differs from src/verbs.rs")


def check_help_codes(entry):
    if "verb_schemas" in CONTRACT:
        path = tuple(entry["command"])
        fragment = CONTRACT["verb_schemas"]()[path]
        codes = fragment["then"]["properties"]["refusal"]["properties"]["code"]["enum"]
        if entry.get("refusal_codes") != codes or USAGE not in codes:
            raise ValueError(f"refusal codes for {path} differ from the published schema")


def robot_section(page, path):
    """Select one exact level-two section, including its final newline."""
    heading = "`fchem " + " ".join(path) + "`\n"
    sections = [s for s in page.split("\n\n## ")[1:] if s.startswith(heading)]
    if len(sections) != 1 or not sections[0][len(heading):].strip():
        raise ValueError(f"expected one populated section for {path} in ROBOT_DOCS.md")
    return "## " + sections[0] + "\n"


def source_digests(inputs, verbs):
    digests = {name: file_digest(path) for name, path in inputs.items()}
    if ("durability", "retention") in verbs:
        digests["pcm_cycling"] = file_digest(ROOT / "docs/examples/pcm-retention.toml")
    if comparison.EXAMPLES.keys() & verbs.keys():
        digests["compare_checker"] = file_digest(HERE / "fchem_compare.py")
        digests["compare_oracle"] = file_digest(comparison.ORACLE)
        for path, example in comparison.EXAMPLES.items():
            if path in verbs:
                digests["compare_" + path[1]] = file_digest(example)
                for side, name in zip("AB", verbs[path][0][2:4]):
                    digests[f"compare_{path[1]}_{side}"] = file_digest(ROOT / name)
    if ("catalog", "query") in verbs:
        digests["catalog_checker"] = file_digest(HERE / "fchem_catalog.py")
        digests["catalog_reader"] = file_digest(catalog.READER)
        digests["catalog_example"] = file_digest(catalog.EXAMPLE)
        digests["catalog_tables"] = b3(encoded({name: b3(data) for name, data in catalog.tables().items()}))
    if "verb_schemas" in CONTRACT:
        folder = CONTRACT["VERB_SCHEMAS"]
        files = {path.name: file_digest(path) for path in sorted(folder.glob("*.schema.json"))}
        if len(files) != len(verbs) or set(CONTRACT["verb_schemas"]()) != set(verbs):
            raise ValueError("expected one published schema per staged verb")
        digests["verb_schemas"] = b3(encoded(files))
    if ROBOT_DOCS.is_file():
        digests["robot_docs"] = file_digest(ROBOT_DOCS)
    if ("score",) in verbs:
        digests["score_cases"] = file_digest(HERE / "fchem_score_cases.py")
        digests["score_controls"] = file_digest(scoring.SOURCE)
        digests["score_example"] = b3(encoded({key: file_digest(scoring.SAMPLE / key) for key in scoring.FILES}))
    if joint.JOINT in verbs:
        digests["joint_cases"] = file_digest(HERE / "fchem_joint_cases.py")
        digests["joint_table"] = file_digest(joint.GRID)
        digests["joint_scenario"] = file_digest(joint.SCENARIO)
        digests["joint_example"] = file_digest(joint.EXAMPLE)
    if tack.PANEL in verbs:
        digests["tack_cases"] = file_digest(HERE / "fchem_tack_cases.py")
        digests["tack_examples"] = b3(encoded({path.name: file_digest(path) for path in (tack.SINGLE, tack.PLAN, *tack.TRACES, tack.LAW)}))
    return digests


def expect_result(case, status, code):
    if type(status) is not int or status not in case.exits:
        raise ValueError(f"expected exit {case.exits}, got {status!r}")
    if status == 0:
        if code is not None or case.code:
            raise ValueError("a refusal cannot succeed")
    elif (not isinstance(code, str) or not re.fullmatch(r"FCHEM-[A-Z]+-[A-Z0-9-]+", code)
          or code == "FCHEM-SUB-INTERNAL" or (case.code and code != case.code)):
        raise ValueError(f"expected {case.code or 'a typed refusal'}, got {code!r}")


def observed_code(raw):
    """Keep the actual code in the log even when the exit or an assertion is wrong."""
    try:
        code = session.parse_json(raw.decode("utf-8"), "fchem output")["refusal"]["code"]
    except (KeyError, TypeError, ValueError, RecursionError):
        return None
    return code if isinstance(code, str) and re.fullmatch(r"FCHEM-[A-Z]+-[A-Z0-9-]+", code) else None


def verb_schema(schema, path=None):
    """Check a published FW-76.04 composite locally. Resolve other Draft 2020-12 schemas offline."""
    common = CONTRACT["SCHEMA"]
    if not isinstance(schema, dict) or schema.get("$schema") != common["$schema"]:
        raise ValueError("expected a Draft 2020-12 per-verb schema")
    published = None
    if path and "verb_schemas" in CONTRACT:
        published = CONTRACT["verb_schemas"]().get(path)
        expected = {"$schema": common["$schema"], "title": "fchem " + " ".join(path),
                    "allOf": [common, published]}
        if not published or encoded(schema) != encoded(expected):
            raise ValueError(f"binary schema for {path} differs from its published contract")
    try:
        from jsonschema import Draft202012Validator
        from jsonschema.exceptions import SchemaError
        from referencing import Registry
        from referencing.exceptions import Unresolvable
        from referencing.jsonschema import DRAFT202012
    except ImportError as error:
        if published is not None and "verb_errors" in CONTRACT:
            # The shipped validator checks both parts for every annex result.
            # Only the exact composition above can use its dependency-free path.
            def check_published(record, *, example):
                if record["command"] != list(path) or record["provenance"] != "annex:fchem":
                    raise ValueError(f"wrong command or provenance for schema {path}")
                errors = CONTRACT["validate_envelope"](record, CODES)
                if errors:
                    raise ValueError(f"schema for {path}: {errors[0]}")

            return check_published
        raise ValueError("per-verb schemas require jsonschema with referencing in the Python environment") from error
    registry = Registry().with_resource(common["$id"], DRAFT202012.create_resource(common))
    try:
        Draft202012Validator.check_schema(schema)
        validator = Draft202012Validator(schema, registry=registry)
        if validator.is_valid({}):
            raise ValueError("per-verb schema accepts an empty envelope")
    except (SchemaError, Unresolvable) as error:
        raise ValueError(f"invalid per-verb schema: {error}") from error

    def check(record, *, example):
        try:
            if error := next(validator.iter_errors(record), None):
                raise ValueError(f"schema for {record['command']}: {error.message}")
            if example:
                other = ["formula", "parse"] if record["command"] != ["formula", "parse"] else ["network"]
                if validator.is_valid(dict(record, command=other)):
                    raise ValueError(f"schema for {record['command']} also accepts {other}")
        except Unresolvable as error:
            raise ValueError(f"unresolved per-verb schema reference: {error}") from error

    return check


def check_journey_log(receipt, lines):
    """The CLI embeds the receipt as JSON. Restore its canonical bytes before any masking."""
    check_log_bindings(receipt, lines, b3(encoded(receipt)))


def check_journey_payload(payload):
    """Match what the user sees to the same receipt as the machine-readable log."""
    receipt = payload["receipt"]
    check_resources(receipt)
    check_journey_log(receipt, payload["log"])
    if (payload["journey"] != receipt["journey"] or payload["profile"] != receipt["profile"]
            or payload["verdict"] != receipt["verdict"]["colour"] or payload["reasons"] != receipt["verdict"]["reasons"]
            or len(payload["stages"]) != len(receipt["stages"])):
        raise ValueError("journey summary differs from receipt")
    contexts = {c["stage"]: c["context"] for c in receipt["contexts"]}
    if len(contexts) != len(receipt["contexts"]):
        raise ValueError("ambiguous journey contexts")
    summary = []
    for result, stage in zip(payload["stages"], receipt["stages"]):
        outcome, name = stage["outcome"], stage["name"]
        kind = outcome["kind"]
        if (result["name"] != name or result["owner"] != stage["owner_crate"] or result["outcome"] != kind
                or result["refusal"] != outcome.get("code") or result["verdict"] != stage["verdict"]["colour"]):
            raise ValueError(f"journey result differs at {name}")
        passport = result["passport"]
        if kind == "Evaluated" and (passport["authority"]["declared"] != stage["claim_colour"]
                                    or passport["provenance"] != contexts[name]):
            raise ValueError(f"journey passport differs at {name}")
        # journey.rs::in_words renders the same refusal or missing dependency for people.
        detail = ""
        if kind == "Refused":
            detail = f" ({outcome['code']})"
        elif kind == "Absent":
            detail = f" ({outcome['crate_name']} is not built yet)"
        elif kind == "Failed":
            detail = f" ({outcome['error']})"
        summary.append(f"{name}: {kind}{detail}")
    if summary != payload["summary"]:
        raise ValueError("journey summary text differs from receipt")


def assess(case, result, args, verbs, later, schemas):
    if result.stderr:
        raise ValueError("unexpected stderr")
    stdout = result.stdout.decode("utf-8")
    for text in case.prints:
        if text not in stdout:
            raise ValueError(f"missing output {text!r}")
    if case.group == "robot-docs":
        expect_result(case, result.returncode, None)
        page = ROBOT_DOCS.read_bytes().decode("utf-8")
        if stdout != (robot_section(page, args[1:]) if len(args) > 1 else page):
            raise ValueError("binary documentation differs from ROBOT_DOCS.md")
        return None
    if case.args == ("--help",):
        expect_result(case, result.returncode, None)
        if case.step:
            session.verify_step(case.step, stdout, None)
        return None
    record = session.parse_json(stdout, "fchem output")
    if case.group in ("inventory", "schema", "verb-schema"):
        expect_result(case, result.returncode, None)
        if case.group == "inventory":
            check_inventory(record, verbs, later)
        elif case.group == "schema":
            if result.stdout != SCHEMA.read_bytes():
                raise ValueError("binary schema differs from the FW-51 contract")
        else:
            if record == CONTRACT["SCHEMA"]:
                if "verb_schemas" in CONTRACT or ROBOT_DOCS.is_file() or result.stdout != SCHEMA.read_bytes():
                    raise ValueError("missing per-verb schema")
                return None
            path = tuple(args[1:])
            schemas[path] = verb_schema(record, path)
        return None
    if not stdout.endswith("\n") or stdout.count("\n") != 1 or not isinstance(record, dict):
        raise ValueError("expected a single JSON envelope")
    path = match(args, verbs)
    # Bind the invocation before the reply's command can select a schema.
    # Argument parsing and saving a receipt can fail outside the requested verb.
    global_error = case.group in ("budget", "existing") or (
        case.group == "usage" and ("--format" in args or "--seed" in args))
    expected_command = ["fchem"] if global_error or not path else list(path)
    if record.get("command") != expected_command:
        raise ValueError("reply belongs to the wrong verb")
    errors = CONTRACT["validate_envelope"](record, CODES)
    if errors:
        raise ValueError(", ".join(errors[:3]))
    if (record["provenance"] != "annex:fchem" or record["admitted"] is not False
            or record["grants"] != [] or record["writes_to_chemdb"] is not False):
        raise ValueError("expected a read-only, unadmitted annex result")
    if record["replay_handle"]["argv"] != ["fchem", *session.expand(args)]:
        raise ValueError("replay handle does not name the invocation")
    code = record["refusal"]["code"] if record["refusal"] else None
    expect_result(case, result.returncode, code)
    if code and record["refusal"]["proposed"] is not (code not in PRIMARY_CODES):
        raise ValueError("refusal proposal flag disagrees with the catalogue")
    expected = "Refused" if result.returncode else case.claim
    if record["claim_class"] != expected:
        raise ValueError(f"expected {expected!r}, got {record['claim_class']!r}")
    if path != ("explain",) and "Validated" in stdout:
        raise ValueError("staged output claimed validation")
    if case.step:
        session.verify_step(case.step, stdout, record)
    if case.group == "verb-help":
        payload = record["payload"]
        if (payload["schema"] != "fchem.cli-verb-help.v1" or payload["command"] != list(path)
                or payload["example"] != ["fchem", *verbs[path][0]] or payload["claim_class"] != verbs[path][1]):
            raise ValueError("per-command help differs from the registry")
        check_help_codes(payload)
    if path in schemas and list(path) == record["command"]:
        schemas[path](record, example=case.group == "verb")
    session.verify_example(["fchem", *args], record)
    if path == ("durability", "retention") and not code and case.group != "verb-help":
        if record["payload"].get("input_blake3") != file_digest(Path(args[2])):
            raise ValueError("the melting series digest differs from the supplied file")
    if path == ("catalog", "query") and not code and case.group != "verb-help":
        catalog.check(args, stdout)
    if path in comparison.EXAMPLES and not code and case.group in ("verb", "annex", "root", "shared-lots"):
        comparison.check(args, record, shared=case.group == "shared-lots", digest=b3)
    if path == ("score",) and not code and case.group != "verb-help":
        scoring.check_score(args, record["payload"])
    if path == joint.JOINT and not code and case.group != "verb-help":
        # Its own calculation from the record and the published table. The command's numbers are never an input.
        joint.check_joint(joint.question(args), record["payload"],
                          program=dict(grid=file_digest(joint.GRID), scenario=file_digest(joint.SCENARIO)))
    if path in (tack.TRACE, tack.PANEL) and not code and case.group != "verb-help":
        tack.check_tack(args, record["payload"], lambda text: b3(text.encode("utf-8")))
    if case.group in ("red-plan", "red-refusal") and record["payload"]["verdict"] != "red":
        raise ValueError("a red journey lost its receipt")
    if path == ("journey", "run") and case.group != "verb-help":
        payload = record["payload"]
        if (not code or case.group in ("red-plan", "red-refusal")
                or isinstance(payload, dict) and "receipt" in payload):
            check_journey_payload(payload)
    if case.group == "with-baseline":
        payload = record["payload"]
        if payload["ratchet"]["baseline"]["spec_hash"] != payload["receipt"]["spec_hash"]:
            raise ValueError("the journey did not use its own baseline")
    return record


def stable_output(case, raw):
    """Mask checked host observations, run identifiers and hashes over them, retaining other number tokens exactly."""
    if case.group != "verb":
        return raw

    def number(token):
        return ("number", token)  # tuples cannot be confused with a JSON string, array or object

    def mask(obj, *keys):
        for key in keys:
            if key in obj:
                obj[key] = ("observation",)

    # Called only after assess has checked the envelope, duplicate keys and finite numbers.
    record = json.loads(raw, parse_float=number, parse_int=number)
    mask(record["budget_used"], "wall_ms", "peak_rss_mib")
    payload = record["payload"]
    if case.args[0] == "migrate":
        for line in payload.get("records", [payload]):
            if line.get("schema") == "fchem.migrant-ledger.result.v1":
                mask(line, "ts", "elapsed_ms")
    if case.args[:2] == ("journey", "run"):
        mask_observations(payload["receipt"], ("observation",))
        for line in payload["log"]:
            mask(line, "ts", "elapsed_ms", "run")
            mask(line["inputs"], "stage_record", "receipt")
    return repr(record).encode("utf-8")


# The groups "joint", "joint-control" and so on. All others belong to the driver itself.
BEADS = {"joint": "FW-81.05", "joint-transcript": "FW-81.06", "tack": "FW-82.03", "tack-transcript": "FW-82.04",
         "transcript": "FW-51.09", "shared-lots": "FW-51.09"}


def event(case, idx, argv, result, ms, code, problem, context, stable, record=None):
    inputs = dict(context["inputs"], argv=b3(encoded(argv)), stdin=b3(case.stdin))
    if record is not None:
        # The binary binds the actual file contents it consumed, in addition to their argv paths.
        inputs["invocation"] = record["inputs_blake3"]
    found = {}
    if case.args[:2] in comparison.EXAMPLES and case.group in ("verb", "annex", "root", "shared-lots"):
        payload = record["payload"] if record is not None else {}
        found = dict(verdict=payload.get("verdict"), shared=case.group == "shared-lots")
    if case.group.startswith(("joint", "tack")):
        # `error` says so if the exact calculation gives another verdict.
        payload = record["payload"] if record is not None else None
        found = dict(files=[Path(arg).name for arg in case.args if arg.startswith("/")], verdict=(payload or {}).get("verdict"))
    return dict(
        ts=datetime.now(timezone.utc).isoformat(timespec="microseconds"), run=context["run"],
        bead="BD-107", journey=None, stage="first-session" if case.group == "transcript" else "staged-cli",
        crate="fchem-cli", git_rev=context["rev"], colour=None, grants=[], policy=None,
        inputs=inputs,
        budget=dict(wall_s=3600, cores=8, rss_mib=16384), elapsed_ms=ms,
        outcome="FAIL" if problem else "PASS", refusal=code,
        detail=dict(fw_bead=BEADS.get(case.group) or BEADS.get(case.group.split("-")[0], "FW-76.07"), step=idx, group=case.group, verb=context["verb"],
                    expected_exit=case.exits, expected_refusal=case.code or None, exit=result.returncode,
                    expected_claim=case.claim or ("Refused" if 0 not in case.exits else None),
                    binary_rev=record["git_rev"] if record is not None else None,
                    stdout=b3(result.stdout), stderr=b3(result.stderr), stable_stdout=stable, error=problem, **found))


def write_new(path, data):
    with path.open("xb") as f:
        f.write(data)


def run(exe, out, rev, cases, verbs, later, docs, deadline):
    session.time_left(deadline)
    runner = session.SessionBinary(exe)
    seal = session.seal(SEAL)
    work, home = out / "work", out / "home"
    work.mkdir(mode=0o700)
    home.mkdir(mode=0o700)
    env = dict(HOME=str(home), PATH=os.defpath, LC_ALL="C", TMPDIR=str(out))
    receipt = out / "refusal.json"
    write_receipt = (*verbs[("durability", "screen")][0], "--out-receipt", str(receipt))
    cases += [
        Case("receipt", write_receipt, (2,), SERVICE),
        Case("existing", write_receipt, (1,), USAGE),
        Case("saved", ("explain", str(receipt)), claim="NoClaim", prints=(SERVICE,)),
    ]
    # Old binaries return the common envelope schema for every verb. Never miss an
    # available per-verb schema just because the generated guide has not landed yet.
    cases[2:2] = [Case("verb-schema", ("--schema", *path)) for path in verbs]
    inputs = {"binary": exe, "verbs": VERBS, "runner": Path(__file__), "examples": HERE / "fchem_e2e_cases.py",
              "resources": HERE / "journey_receipt.py", "formula_cases": FORMULA_TEST,
              "melting_cases": MELTING_TABLE, "touch_cases": TOUCH_TABLE,
              "session": HERE / "fchem_session.py", "transcript": ROOT / session.TRANSCRIPT,
              "readme": ROOT / "README.md", "guide": ROOT / session.GUIDE, "corpus": SEAL,
              "schema": SCHEMA, "validator": session.VALIDATOR,
              "fields": session.DELIVERY / "fixture_schema.py", "codes": CONTRACT["CATALOGUE_PATH"]}
    ctx = dict(run="e2e-" + str(time.time_ns()), rev=rev, inputs=source_digests(inputs, verbs))
    passed, total, schemas = Counter(), Counter(), {}
    attempted = []
    first_receipt = None
    revisions = set()
    steps = [(case, repeat) for case in cases for repeat in range(2 if case.group == "verb" else 1)]
    log_file = log_path(out, rev)
    with log_file.open("xb") as log:
        for idx, (case, repeat) in enumerate(steps, 1):
            session.time_left(deadline)
            args = command(case)
            argv = ["fchem", *args]
            ctx["verb"] = " ".join(match(args, verbs)) or " ".join(case.args[:1]) or "(empty)"
            label = "repeat" if repeat else case.group
            total[label] += 1
            if not repeat:
                attempted.append(case)
            code, problem = None, None
            start = time.monotonic_ns()
            try:
                result = runner.run(args, data=case.stdin, cwd=ROOT if "--args" in args else work, env=env, capture_errors=True,
                                    timeout=session.time_left(deadline, 65))
            except (OSError, subprocess.TimeoutExpired) as exc:
                result = subprocess.CompletedProcess(argv, None, getattr(exc, "stdout", None) or b"",
                                                     getattr(exc, "stderr", None) or b"")
                problem = str(exc)
            elapsed = (time.monotonic_ns() - start) // 1_000_000
            write_new(out / f"{idx:03}.stdout", result.stdout)
            write_new(out / f"{idx:03}.stderr", result.stderr)
            digest = record = None
            try:
                if problem:
                    raise ValueError(problem)
                record = assess(case, result, args, verbs, later, schemas)
                digest = b3(stable_output(case, result.stdout))
                if record is not None:
                    session.check_revision(record["git_rev"], rev)
                    revisions.add(record["git_rev"])
                    if len(revisions) != 1:
                        raise ValueError("inconsistent binary revisions")
                    if record["refusal"]:
                        code = record["refusal"]["code"]
                    if case.baseline is not None:
                        case.baseline.parent.mkdir(parents=True)
                        write_new(case.baseline, encoded(record["payload"]["receipt"]) + b"\n")
                if case.after is not None:
                    case.after()
                if repeat and digest != previous:
                    raise ValueError("repeat differs after masking host observations")
                if case.group == "receipt":
                    first_receipt = result.stdout
                if case.group in ("receipt", "existing", "saved") and receipt.read_bytes() != first_receipt:
                    raise ValueError("receipt absent or changed")
                if any(work.iterdir()) or any(home.iterdir()):
                    raise ValueError("working directory or HOME changed")
                if session.seal(SEAL) != seal:
                    raise ValueError("corpus seal changed")
                passed[label] += 1
            except (KeyError, IndexError, AttributeError, TypeError, ValueError, OSError, ImportError, RecursionError) as exc:
                code = observed_code(result.stdout)
                problem = str(exc) or type(exc).__name__
                print(f"FAIL {idx:03} {shlex.join(argv)} (exit {result.returncode}) {problem}", file=sys.stderr)
                print("stdout", repr(result.stdout[:512]), "stderr", repr(result.stderr[:512]), file=sys.stderr)
            previous = digest
            row = event(case, idx, argv, result, elapsed, code, problem, ctx, digest, record)
            row["detail"]["repeat"] = bool(repeat)
            log.write(encoded(row) + b"\n")
            log.flush()
    print(f"{'Group':<18} {'Pass':>5} {'Total':>6}")
    for group, count in total.items():
        print(f"{group:<18} {passed[group]:>5} {count:>6}")
    print(f"{'All':<18} {sum(passed.values()):>5} {sum(total.values()):>6}")
    print("Coverage", coverage(attempted, verbs, docs))
    print(f"Per-verb schemas {len(schemas)}/{len(verbs)}. All envelopes require FW-51 validation.")
    print("Binary revision", ", ".join(sorted(revisions)) or "unavailable")
    print("Log" if rev else "Unversioned observations", log_file, file_digest(log_file))
    after = source_digests(inputs, verbs)
    for name in set(ctx["inputs"]) | set(after):
        if after.get(name) != ctx["inputs"].get(name):
            raise ValueError(f"{name} changed during the run")
    if schemas and set(schemas) != set(verbs):
        raise ValueError("incomplete per-verb schemas")
    session.time_left(deadline)
    return 0 if passed == total else 1


def parser():
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument("--bin", type=Path, help="path to the staged fchem executable (default: run the guide's release build)")
    p.add_argument("--out", type=Path, help="new directory for logs, raw outputs and the isolated session")
    p.add_argument("--allow-unversioned", action="store_true",
                   help="on a worker without a source revision, run all checks but issue no section 56 log")
    mode = p.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="show coverage without building or executing fchem")
    mode.add_argument("--self-test", action="store_true", help="test the driver without building or executing fchem")
    return p


def main():
    deadline = time.monotonic() + session.SESSION_SECONDS
    args = parser().parse_args()
    if args.self_test:
        return subprocess.call([sys.executable, "-IB", HERE / "test_fchem_e2e.py", "-v"],
                               timeout=session.time_left(deadline))
    verbs, later = verb_table(VERBS.read_text(encoding="utf-8"))
    docs = guides()
    cases = questions(verbs, later, docs)
    print("Coverage", coverage(cases, verbs, docs))
    if args.check:
        for case in cases:
            if case.group in ("root", "annex", "args", "transcript", "verb", "catalog", "shared-lots", *DECISIONS):
                print(case.group, shlex.join(["fchem", *command(case)]))
        print("No build or execution.")
        return 0
    rev = revision(args.allow_unversioned, deadline=deadline)
    if not rev:
        print("No source revision. These observations cannot qualify a build.", file=sys.stderr)
    output = output_directory(args.out)
    print("Results", output, flush=True)
    exe = executable(args.bin, deadline=deadline)
    fixtures = output / "fixtures"
    fixtures.mkdir(mode=0o700)
    cases.extend(comparison_cases(fixtures, verbs))
    if ("score",) in verbs:
        cases.extend(scoring.score_cases(fixtures, b3))
    if joint.JOINT in verbs:
        cases.extend(joint.joint_cases(fixtures))
    if tack.PANEL in verbs:
        cases.extend(tack.tack_cases(fixtures))
    if ("journey", "run") in verbs:
        cases.extend(journey_cases(fixtures))
    return run(exe, output, rev, cases, verbs, later, docs, deadline)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, KeyError, ValueError, SyntaxError, subprocess.SubprocessError) as error:
        sys.exit(f"fchem end-to-end check failed: {error}")
