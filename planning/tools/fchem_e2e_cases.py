"""FW-76.07. Read the staged examples and name the independent refusal controls."""
from dataclasses import dataclass
from functools import cache
from hashlib import sha256
from pathlib import Path
import re
import shlex
import shutil

import fchem_compare as comparison
import fchem_session as session
from fchem_session import expand, match

ROOT = Path(__file__).resolve().parents[2]
CLI = ROOT / "annex/fchem-cli"
ROBOT_DOCS = CLI / "ROBOT_DOCS.md"
FILES = CLI / "examples/cases"
MELTING_TABLE = ROOT / "annex/fchem-rung-meso/tests/data/melting_neighbour_parity.tsv"
TOUCH_TABLE = CLI / "tests/data/decide_touch_parity.tsv"
FORMULA_TEST = CLI / "tests/parity.rs"
USAGE = "FCHEM-IO-SCHEMA-INVALID"
OUTSIDE = "FCHEM-RUNG-OUT-OF-DOMAIN"
MISSING = "FCHEM-ID-MISSING-AXIS"
AMBIGUOUS = "FCHEM-ID-SOURCE-AMBIGUOUS"
UNSTATED = "FCHEM-CLM-UNSTATED-UNCERTAINTY"
SERVICE = "FCHEM-DUR-SERVICE-LIFE"
TRANSITION = "FCHEM-DUR-TRANSITION-UNDECLARED"

# An unknown option is a usage error for every verb. So is an extra word before a complete example, unless the verb reads that
# word as a formula or a structure. Bind both the code and exit so that substituting a different refusal cannot pass.
STRAY_REFUSALS = {
    "formula balance": "FCHEM-ID-FORMULA-SYNTAX",
    "formula reaction": "FCHEM-ID-FORMULA-SYNTAX",
    "screen melting": "FCHEM-IO-SMILES-SYNTAX",
}


# Two recorded decisions (FW-81.06, FW-82.04). Each one keeps the questions that are refused beside those that have an answer:
# without them, the answers would read as a verdict on a product.
DECISIONS = {
    "joint-transcript": ("docs/delivery/FW-81/transcript.jsonl", ["", "FCHEM-PROT-SUPERCOOL-UNMODELLED", "", OUTSIDE, "FCHEM-GYM-THRESHOLD-UNSET"]),
    "tack-transcript": ("docs/delivery/FW-82/transcript.jsonl", [SERVICE, "", "", "", "", "", "FCHEM-GYM-THRESHOLD-UNSET"]),
}


@dataclass(frozen=True)
class Case:
    group: str
    args: tuple
    exits: tuple = (0,)
    code: str = ""
    claim: str = ""
    prints: tuple = ()
    step: dict = None
    stdin: bytes = b""
    baseline: Path = None
    after: object = None  # called once this case has passed, before the next one runs


def root_commands(text, build):
    section = text.split("\n## Try it\n")
    if len(section) != 2:
        raise ValueError("expected one root Try it section")
    body = section[1].split("\n## ", 1)[0]
    fence = chr(96) * 3
    blocks = re.findall(r"^" + fence + r"bash\n(.*?)^" + fence + "$", body, re.MULTILINE | re.DOTALL)
    lines = [args for block in blocks for line in block.replace("\\\n", "").splitlines()
             if (args := shlex.split(line, comments=True))]
    if (len(blocks) != body.count(fence + "bash") or len(lines) < 3 or lines[0] != build
            or lines[1] != ["fchem_bin=${CARGO_TARGET_DIR:-annex/target}/release/fchem"]):
        raise ValueError("unexpected build or target in root Try it")
    calls = []
    for args in lines[2:]:
        if len(args) < 2 or args[0] != "$fchem_bin":
            raise ValueError(f"unexpected root example {args}")
        calls.append(tuple(args[1:]))
    return calls


def decision(group, text=None):
    """The steps of one recorded decision. Every input file must still be the one that it was recorded with."""
    path, codes = DECISIONS[group]
    steps = [session.parse_json(line, path) for line in (text or (ROOT / path).read_text(encoding="utf-8")).splitlines()]
    if [step.get("code") for step in steps] != codes:
        raise ValueError(f"{path}: the refusals must be {codes}, in this order")
    for i, step in enumerate(steps, 1):
        if (set(step) != {"args", "exit", "code", "files", "expect", "prints"} or step["exit"] != (2 if step["code"] else 0)
                or len(step["expect"]) < 2):
            raise ValueError(f"{path}, step {i}: incomplete")
        now = {arg: sha256((ROOT / arg).read_bytes()).hexdigest() for arg in step["args"] if arg.startswith(("annex/", "docs/", "data/"))}
        if step["files"] != now:
            raise ValueError(f"{path}, step {i}: an input file changed")
    return steps


def guides():
    build, annex = session.commands((ROOT / session.GUIDE).read_text(encoding="utf-8"))
    transcript = session.transcript((ROOT / session.TRANSCRIPT).read_text(encoding="utf-8"))
    session.first_session(annex, transcript)
    return {
        "root": root_commands((ROOT / "README.md").read_text(encoding="utf-8"), build),
        "annex": [tuple(args[1:]) for args in annex],
        "transcript": transcript,
        "args": [("--args", str(path.relative_to(ROOT))) for path in sorted(FILES.glob("*.args"))],
        **{group: decision(group) for group in DECISIONS},
    }


def documented(group, args, verbs, step=None):
    if args == ("--help",):
        return Case(group, args, prints=("fchem VERB",), step=step)
    path = match(args, verbs)
    if not path or any(a.split("=")[0] in ("--out-receipt", "--format", "--schema", "--help-json") for a in expand(args)):
        raise ValueError(f"unrecognized {group} example {args!r}")
    if path == ("durability", "screen"):
        return Case(group, args, (2,), SERVICE, step=step)
    return Case(group, args, claim=verbs[path][1], step=step)


@cache
def formula_controls():
    """Reproduce the seeded draws in tests/parity.rs. Classify just this restricted grammar."""
    symbols = "H C N O Na Cl S Fe Cu P Si Sn Xx h".split()
    source = FORMULA_TEST.read_text(encoding="utf-8")
    if ("0x5109_2026_1221_u64" not in source or "for _ in 0..1000" not in source
            or ", ".join(f'"{s}"' for s in symbols) not in source):
        raise ValueError("review the seeded formula tests before reporting coverage")
    state = 0x5109_2026_1221

    def below(n):
        nonlocal state
        state ^= (state << 13) & 0xffff_ffff_ffff_ffff
        state ^= state >> 7
        state ^= (state << 17) & 0xffff_ffff_ffff_ffff
        return state % n

    controls = []
    for _ in range(1000):
        text = ""
        for _ in range(1 + below(4)):
            text += symbols[12 + below(2) if below(12) == 0 else below(12)]
            count = below(5)
            if count > 1:
                text += str(count)
        text = {0: f"({text})2", 1: text + "·H2O", 2: text + "+2", 3: text + "-"}.get(below(10), text)
        # A stray lower-case h can attach to the last symbol. Nh is a valid
        # element, while e.g. Ch is an unknown symbol. A bare h is bad syntax.
        args = ("formula", "parse", text)
        for token in re.findall("[A-Z][a-z]*|[a-z]+", text):
            if token not in symbols[:12] and token != "Nh":
                code = "FCHEM-ID-FORMULA-SYNTAX" if token[0].islower() else "FCHEM-ID-UNKNOWN-ELEMENT"
                controls.append(Case("formula-parity", args, (2,), code))
                break
        else:
            if "Nh" in text:
                controls.append(Case("formula-parity", args, claim="NoClaim"))
    return tuple(controls)


def parity_controls():
    """Include the actual refused questions from the synthetic FW-77 parity tables."""
    groups = {"formula-parity": formula_controls(), "touch-parity": [], "melting-parity": []}
    for line in TOUCH_TABLE.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        question, nominal, *_ = line.split("\t")
        if nominal != "refused":
            continue
        words = question.split()
        if (not words or words[0] not in ("contact", "recharge")
                or any(w not in ("--errors", "--supercooling", "--supercooling-error", "--seconds", "--threshold")
                       and not re.fullmatch(r"-?[0-9]+(?:\.[0-9]+)?", w) for w in words[1:])):
            raise ValueError("unexpected refused touch question")
        groups["touch-parity"].append(Case("touch-parity", ("decide", "touch", *words), (2,), OUTSIDE))
    for line in MELTING_TABLE.read_text(encoding="utf-8").splitlines():
        if not line.startswith("library-exploratory\tscatter\t"):
            continue
        _, _, target, references, used, _, _, _ = line.split("\t")
        if used != "refused":
            continue
        if not re.fullmatch(r"[CcO0-9()=\-]+", target):
            raise ValueError("unexpected melting target")
        suffix = target.lstrip("C")
        args = ["screen", "melting", target, "--exploratory"]
        for item in references.split(",") if references else ():
            if not re.fullmatch(r"[1-9][0-9]?=[0-9]+(?:\.[0-9]+)?", item):
                raise ValueError("unexpected melting reference")
            length, kelvin = item.split("=")
            smiles = "C" * int(length) + suffix
            if smiles != target:
                args.extend(("--reference", f"{smiles}={kelvin}"))
        groups["melting-parity"].append(Case("melting-parity", tuple(args), (2,), OUTSIDE))
    if tuple(map(len, groups.values())) != (202, 9, 13):
        raise ValueError("the parity corpus changed. Review the refused questions")
    return groups


# Exercise both summary and full detail. An empty substring selects every
# measurement, including properties such as ShoreA without an underscore.
CATALOG = [
    ("catalog", "query"),
    ("catalog", "query", "--property", ""),
    ("catalog", "query", "--pack", "fchem-pu-ijms23147904", "--property", "Crosslink_DENSITY"),
    ("catalog", "query", "--property", "Crosslink_DENSITY", "--pack", "fchem-pu-ijms23147904"),
    ("catalog", "query", "--property", "viscosity"),
]


def coverage(cases, verbs, docs):
    """Compare the actual planned invocations, including multiplicity and order, with each source."""
    required = {"verb": [args for args, _ in verbs.values()], **{name: docs[name] for name in ("root", "annex", "args")},
                **{group: [tuple(step["args"]) for step in docs[group]] for group in ("transcript", *DECISIONS)},
                "verb-help": [path + ("--help",) for path in verbs],
                "bad-flag": [path + ("--no-such-flag",) for path in verbs],
                "stray": [(*path, "stray", *args[len(path):]) for path, (args, _) in verbs.items()]}
    if ROBOT_DOCS.is_file():
        required["robot-docs"] = [("robot-docs",), *(("robot-docs", *path) for path in verbs)]
    if ("catalog", "query") in verbs:
        required["catalog"] = CATALOG
    required["shared-lots"] = [verbs[path][0] + comparison.SHARED for path in comparison.EXAMPLES if path in verbs]
    for group, corpus in parity_controls().items():
        required[group] = [case.args for case in corpus]
    for group, wanted in required.items():
        actual = [case.args for case in cases if case.group == group]
        if actual != wanted:
            i = next((i for i, pair in enumerate(zip(wanted, actual)) if pair[0] != pair[1]),
                     min(len(wanted), len(actual)))
            expected = shlex.join(wanted[i]) if i < len(wanted) else "(end)"
            got = shlex.join(actual[i]) if i < len(actual) else "(end)"
            raise ValueError(f"incomplete or reordered {group} coverage at {i + 1}: expected {expected}, got {got}")
    return {name: len(args) for name, args in required.items()}


def questions(verbs, later, docs):
    cases = [Case("inventory", ("--help-json",)), Case("schema", ("--schema",))]
    if ROBOT_DOCS.is_file():
        cases.append(Case("robot-docs", ("robot-docs",)))
        cases.extend(Case("robot-docs", ("robot-docs", *path)) for path in verbs)
        for words in ("robot-docs sim", "robot-docs formula", "robot-docs network extra", "--schema nonsense"):
            cases.append(Case("robot-usage", tuple(words.split()), (1,), USAGE))
    cases.extend(documented("transcript", tuple(step["args"]), verbs, step) for step in docs["transcript"])
    for group in DECISIONS:
        cases.extend(Case(group, tuple(step["args"]), (step["exit"],), step["code"], step=step,
                          claim="" if step["code"] else verbs[match(tuple(step["args"]), verbs)][1]) for step in docs[group])
    for name in ("root", "annex", "args"):
        cases.extend(documented(name, args, verbs) for args in docs[name])
    for args, _ in verbs.values():
        cases.append(documented("verb", args, verbs))
    for path in comparison.EXAMPLES:
        if path in verbs:
            cases.append(documented("shared-lots", verbs[path][0] + comparison.SHARED, verbs))
    for path in verbs:
        cases.append(Case("verb-help", path + ("--help",), claim="NoClaim"))
        example = verbs[path][0][len(path):]
        for group, extra, table in (("bad-flag", ("--no-such-flag",), {}),
                                    ("stray", ("stray", *example), STRAY_REFUSALS)):
            code = table.get(" ".join(path), USAGE)
            cases.append(Case(group, path + extra, (1 if code == USAGE else 2,), code))
    for name, bead in later.items():
        cases.append(Case("unstaged", (name,), (1,), USAGE, prints=(bead,)))
    for words, says in (
        ("", "no verb given"), ("forumla", "Did you mean"), ("formula", "formula balance"),
        ("formula blance", "is not a verb"), ("formulate recipe no/such/file.toml", "cannot read"),
        ("formulate recipe crates", "not a regular file"), ("compare index - -", "does not read standard input"),
        ("formula parse H2O --format xml", "not json or table"), ("formula parse H2O --seed -1", "whole number"),
        ("formula parse H2O --format", "needs a value"), ("explain FCHEM-DUR-SERVICE-LIVE", SERVICE),
        ("--args", "--args needs a value"), ("--args no/such/file.args", "cannot read"), ("--args crates", "not a regular file"),
    ):
        cases.append(Case("usage", tuple(words.split()), (1,), USAGE, prints=(says,)))
    cases.extend([
        Case("reaction", ("formula", "reaction", "-1", "H2", "-1", "O2", "1", "H2O"), (2,),
             "FCHEM-ID-COMPOSITION-UNCLOSED"),
        Case("water", tuple("formulate pu --polyol diol 70 108 116 --nco 21.5 22.1 --index 105".split()),
             (2,), MISSING, prints=("water",)),
        Case("budget", ("formula", "parse", "H2O", "--budget-wall-s", "4000"), (3,),
             "FCHEM-GYM-EXCEEDS-MACHINE-LAW", prints=("4000 s",)),
        Case("encoding", ("formulate", "recipe", "-"), (1,), USAGE, stdin=b"\xff\xfe"),
        Case("size", ("formulate", "recipe", "-"), (3,), "FCHEM-WK-BUDGET", stdin=b"#" * ((16 << 20) + 1)),
    ])
    transport = verbs[("migrate", "film")][0][-1]
    cases.append(Case("ledger", ("migrate", "film", "--ledger", transport, "--transport", transport), (2,), TRANSITION))
    for corpus in parity_controls().values():
        cases.extend(corpus)
    if ("catalog", "query") in verbs:
        cases.extend(documented("catalog", args, verbs) for args in CATALOG[:-1])
        cases.append(Case("catalog", CATALOG[-1], (1,), USAGE, prints=("no property name",)))
    if ("screen", "melting") in verbs:
        # tests/passport.rs compares two saved refusals. tests/screen.rs
        # plants the target itself after five otherwise valid references.
        cases.append(Case("melting", ("screen", "melting", "acid:17", "--reference", "acid:13=315"), (2,), OUTSIDE))
        own = ("acid:8=290", "acid:10=305", "acid:12=317", "acid:16=336", "acid:18=343", "CCCCCCCCCCCCCC(=O)O=327")
        args = ("screen", "melting", "acid:14", *(word for ref in own for word in ("--reference", ref)))
        cases.append(Case("melting", args, (2,), OUTSIDE, prints=("its own reference",)))
        for args, code in (
            ("acid:15 --reference acid:13=315", OUTSIDE), ("acid:14 --reference acid:14=327", OUTSIDE),
            ("acid:14 --reference acid:12=44", OUTSIDE), ("acid:14", OUTSIDE),
            ("alkane:14 --reference alkane:12=263", OUTSIDE), ("CC(=O)CCCCC", OUTSIDE), ("acid:999", OUTSIDE),
            ("tetradecanoic", "FCHEM-IO-SMILES-SYNTAX"), ("C(C)(C)(C)(C)C", "FCHEM-IO-SMILES-VALENCE"),
            ("", USAGE), ("acid:14 --reference", USAGE), ("acid:14 --reference acid:12", USAGE),
            ("acid:14 --reference acid:12=44C", USAGE), ("acid:14 acid:16 --reference acid:12=317", USAGE),
            ("acid:14 --celsius --reference acid:12=317", USAGE),
        ):
            cases.append(Case("melting", ("screen", "melting", *args.split()), (1 if code == USAGE else 2,), code))
    if any(path[:2] == ("decide", "touch") for path in verbs):
        exact = "--errors 0 0 --supercooling"
        for args in ("contact 40 100 --errors 0 0", "contact 26 100 --errors 0 0 --seconds 90",
                     f"recharge 27 100 {exact} 4 --supercooling-error 0 --threshold 0.85",
                     f"recharge 33 100 {exact} 8 --supercooling-error 0", "contact 26 100 --errors -0.1 0"):
            cases.append(Case("touch", ("decide", "touch", *args.split()), (2,), OUTSIDE))
        for args, code in (("contact 26 100", UNSTATED), ("recharge 27 100 --errors 0.1 1", "FCHEM-PROT-SUPERCOOL-UNMODELLED"),
                           ("recharge 27 100 --errors 0.1 1 --supercooling 4", UNSTATED)):
            cases.append(Case("touch", ("decide", "touch", *args.split()), (2,), code))
        for args in ("contact 26", "contact 26 100 5", "contact 26C 100", "contact 26 100 --errors 0.1",
                     "contact 26 100 --errors 0.1 1 --errors 0.1 1", "contact 26 100 --supercooling 1",
                     "recharge 27 100 --seconds 60"):
            cases.append(Case("touch", ("decide", "touch", *args.split()), (1,), USAGE))
        cases.append(Case("peak", tuple("decide touch contact 23.5 88 --errors 0.1 1".split()),
                          claim="Estimated"))
    if ("decide", "touch", "joint") in verbs:
        record = "annex/fchem-cli/examples/inputs/duty/assumed-lots.toml"
        joint = ("decide", "touch", "joint")
        cases.append(Case("joint", (*joint, record), claim="Estimated", prints=("OPEN-OWN-11", "Indeterminate")))
        cases.append(Case("joint", (*joint, record, "--product"), (2,), "FCHEM-GYM-THRESHOLD-UNSET"))
        for args in ((), ("--product",), ("--screen",), (record, record), (record, "--screen", record), ("absent.toml",)):
            cases.append(Case("joint", (*joint, *args), (1,), USAGE))
    if ("tack", "panel") in verbs:
        inputs = "annex/fchem-durability/examples/inputs/"
        single, law = inputs + "withdrawal.tack", inputs + "tack-crossing.exposure"
        plan, *traces = (f"{inputs}tack-panel/{name}" for name in ("panel.exposure", "a-wet.tack", "a-dry.tack", "b-wet.tack"))
        trace, panel = ("tack", "trace"), ("tack", "panel")
        cases.append(Case("tack", (*trace, single), claim="NoClaim", prints=("30.000000", "20000.000000", "Indeterminate")))
        cases.append(Case("tack", (*panel, plan, *reversed(traces)), claim="NoClaim", prints=('"above":{"lo":1,"hi":2}',)))
        for args in ((*trace, single, "--product"), (*panel, plan, *traces, "--product")):
            cases.append(Case("tack", args, (2,), "FCHEM-GYM-THRESHOLD-UNSET", prints=("OPEN-OWN-11",)))
        for args in ((law, *traces), (plan, *traces[:2]), (plan, *traces, traces[0]), (plan, single)):
            cases.append(Case("tack", (*panel, *args), (2,), "FCHEM-DUR-PATH-LAW-UNDECLARED"))
        for args in (trace, (*trace, plan), (*trace, *traces), panel, (*panel, plan), (*panel, *traces, plan)):
            cases.append(Case("tack", args, (1,), USAGE))
    if ("journey", "run") in verbs:
        for words, messages in (
            ("", ("name a journey",)),
            ("J-Z-99", ("J-A-01", "J0-touch", "J-B-01", "J0-network", "J-B-02")),
            ("j-b-01-network", ("lists no journey",)),
            ("J0-touch", ("--profile known-answer", "--profile real-anchor")),
            ("J-A-01 --profile other", ("--profile known-answer", "--profile real-anchor")),
            ("J-B-01 --profile x", ("Leave out --profile",)),
            ("J-B-01 --root nonexistent", ("--root DIR",)),
        ):
            cases.append(Case("journey-usage", ("journey", "run", *words.split()), (1,), USAGE, prints=messages))
    return cases


def journey_cases(folder, *, root=ROOT):
    """Replay the journey.rs red controls and ledger errors in fresh data-only roots."""
    coating = Path("data/journeys/j-b-02-coating-refusal/journey.toml")
    original = (root / coating).read_text(encoding="utf-8")
    baseline = Path("ledger/journeys")

    def fixture(name, change=None):
        dest = folder / name
        dest.mkdir()

        def copy(src, dst):
            src = Path(src)
            with Path(dst).open("xb") as out:
                if src == root / coating and change is not None:
                    out.write(change.encode("utf-8"))
                elif src.name != "transcript.jsonl":
                    out.write(src.read_bytes())

        for part in ("data/chemdb", "data/chemreg", "data/inferred", "data/journeys"):
            shutil.copytree(root / part, dest / part, ignore=shutil.ignore_patterns(".*"), copy_function=copy)
        copy(root / "fchem-claims.json", dest / "fchem-claims.json")
        return dest

    def ask(dest, name, *args):
        return ("journey", "run", name, "--root", str(dest), *args)

    red = original.replace('allowed = { M0 = ["Refused(FCHEM-DUR-SERVICE-LIFE)"]', 'allowed = { M0 = ["Evaluated"]')
    head, marker, plan = original.partition('name = "measurement_plan"')
    other = head + marker + plan.replace('M0 = ["Evaluated"]', 'M0 = ["Indeterminate"]', 1)
    if red == original or not marker or other == original:
        raise ValueError("the coating journey changed, review the two red controls")
    first, second = fixture("red-refusal", red), fixture("red-plan", other)
    yield Case("red-refusal", ask(first, "J-B-02"), (2,), SERVICE,
               baseline=first / baseline / "J-B-02/baseline.json")
    yield Case("red-plan", ask(second, "J-B-02"), (2,), "FCHEM-GYM-JOURNEY-RED", prints=("measurement_plan",))
    yield Case("ledger-error", ask(first, "J-B-02"), (1,), USAGE, prints=("baseline.json", "clean run"))

    clean = fixture("clean-ledger")
    yield Case("journey", ask(clean, "J-A-01", "--profile", "real-anchor"), claim="NoClaim")
    yield Case("journey", ask(clean, "J-B-02"), claim="NoClaim")
    yield Case("journey", ask(clean, "J-B-01"), claim="NoClaim",
               baseline=clean / baseline / "J-B-01/baseline.json")
    yield Case("with-baseline", ask(clean, "J-B-01"), claim="NoClaim")
    wrong = fixture("wrong-ledger")
    yield Case("journey", ask(wrong, "J-B-01"), claim="NoClaim",
               baseline=wrong / baseline / "J-B-02/baseline.json")
    yield Case("ledger-error", ask(wrong, "J-B-02"), (1,), USAGE, prints=("baseline.json", "another journey"))
    dangling = fixture("dangling-ledger")
    unreadable = dangling / baseline / "J-B-01/baseline.json"
    unreadable.parent.mkdir(parents=True)
    unreadable.symlink_to("nowhere")
    yield Case("ledger-error", ask(dangling, "J-B-01"), (1,), USAGE, prints=("baseline.json", "cannot read"))
    network = dangling / "data/journeys/j-b-01-network"
    unlisted = network.with_name("j-z-99-unlisted")
    # copytree preserves directory modes, including 0555 on a read-only export.
    # Only these two freshly copied scratch directories need to accept new entries.
    network.parent.chmod(0o700)
    shutil.copytree(network, unlisted, ignore=shutil.ignore_patterns("journey.toml"))
    unlisted.chmod(0o700)
    spec = (network / "journey.toml").read_text(encoding="utf-8")
    if spec.count('"J-B-01"') != 1:
        raise ValueError("expected one J-B-01 id in the network spec")
    with (unlisted / "journey.toml").open("x", encoding="utf-8") as out:
        out.write(spec.replace('"J-B-01"', '"J-Z-99"'))
    for name in ("J-Z-99", "j-z-99-unlisted"):
        yield Case("unlisted", ask(dangling, name), (1,), USAGE, prints=("lists no journey", "J-B-01"))


def comparison_cases(folder, verbs=()):
    """Small illustrative inputs from the comparison tests. Keep them outside both the corpus and the empty cwd."""
    def grade(name):
        digest = (name.encode() * 32)[:32].hex()
        return f'grade = "TEST-{name}", spec = "blake3:{digest}", spec_revision = "test-r1", tier = "T-OPEN"'

    def recipe(name, iso="42", *, basis='"mass_g"', acid="", nco="21.5,22.1", water="0",
               index="100", blend=None, unlabelled=False, hydroxyls=None):
        if iso == "from_index":
            nco = "21.8,21.8"
        slots = []
        for part, grams in (blend or {"polyol": "100"}).items():
            bounds = hydroxyls[part] if hydroxyls else "112,112"
            slots.append(f'  {{ name = "{part}", role = "polyol", {grade(part)}, oh_number = [{bounds}], '
                         f'nominal = {bounds.split(",")[0]}, amount = "{grams}" }},')
        if unlabelled:
            acid += ", count_amines = true"
            slots.append(f'  {{ name = "extender", role = "extender", {grade("extender")}, '
                         'eq_weight = [44,46], amount = "4.5" },')
        slots += [f'  {{ name = "water", role = "water", amount = "{water}" }},',
                  f'  {{ name = "iso", role = "isocyanate", {grade("iso")}, nco_pct = [{nco}], '
                  f'nominal = {nco.split(",")[0]}, amount = "{iso}" }},']
        path = folder / (name + ".toml")
        with path.open("x", encoding="utf-8") as f:
            print('schema = "fchem.recipe.v1"', 'values = "illustrative"', f'entry_basis = {basis}',
                  'conversions = "PU-CONV-1"', f'target_index = {{ value = "{index}", count_water = true{acid} }}',
                  "slot = [", *slots, "]", sep="\n", file=f)
        return str(path)

    a = recipe("a")
    parts = recipe("parts", basis='{ pphp = ["polyol"] }')
    acids = recipe("acids", acid=", count_acids = true")
    other = recipe("other", "41", nco="23,24")
    wet = recipe("wet", "41", water="0.5")
    ew = recipe("unlabelled", "59", unlabelled=True)
    pad = "data/journeys/j-a-01-touch/recipes/known-answer.toml"
    mismatch = "FCHEM-ID-ESTIMAND-MISMATCH"
    rows = [
        ("index", a, parts, "", mismatch), ("index", a, acids, "", mismatch),
        ("index", a, a, "--shared iso=polyol", AMBIGUOUS), ("index", a, other, "--shared iso", AMBIGUOUS),
        ("index", a, a, "--shared water", USAGE), ("index", a, None, "", USAGE),
        ("index", a, a, "--functionality iso=3", USAGE), ("index", ew, ew, "", UNSTATED),
        ("gel", a, a, "--functionality iso=3", MISSING), ("gel", a, a, "--functionality iso=0", USAGE),
        ("gel", a, wet, "--functionality polyol=2 --functionality iso=3", MISSING),
        ("gel", a, a, "--functionality polyol=1 --functionality iso=3", OUTSIDE),
        ("latent", pad, pad, "--capsule-heat pcm=200", UNSTATED), ("latent", pad, pad, "", MISSING),
        ("latent", pad, pad, "--capsule-heat matrix=1,2", MISSING),
        ("latent", pad, pad, "--core-heat A:pcm=240,250 --capsule-heat B:pcm=190,210 --shared pcm", AMBIGUOUS),
    ]
    stop = dict(diol="94", monol="4", triol="2")
    even = recipe("even", "from_index", blend=dict(monol="50", triol="50"))
    half = recipe("half", "from_index", index="50")
    left, right = recipe("left", "39.0"), recipe("right", "38.8")
    rows += [
        ("gel", recipe("normal", "from_index"), recipe("never", "from_index", index="250"),
         "--functionality polyol=2 --functionality iso=3", OUTSIDE),
        ("gel", left, right, "--functionality polyol=2 --functionality iso=2 --shared iso", OUTSIDE),
        ("gel", recipe("stop-a", "38.2", blend=stop), recipe("stop-b", "38.0", blend=stop),
         "--functionality diol=2 --functionality monol=1 --functionality triol=3 --functionality iso=2 --shared iso",
         OUTSIDE),
        ("gel", even, even, "--functionality monol=1 --functionality triol=3 --functionality iso=2", OUTSIDE),
        ("gel", recipe("plenty", "38.4", blend=dict(triol="100")), recipe("scarce", "18.6", blend=dict(triol="100")),
         "--functionality triol=3 --functionality iso=2", OUTSIDE),
        ("gel", half, half, "--functionality polyol=3 --functionality iso=2", OUTSIDE),
        ("gel", left, right,
         "--functionality A:polyol=2 --functionality B:polyol=3 --functionality iso=3 --shared polyol", AMBIGUOUS),
    ]
    for kind, x, y, options, code in rows:
        args = ("compare", kind, x, *((y,) if y else ()), *options.split())
        yield Case("comparison", args, (1 if code == USAGE else 2,), code)
    if ("compare", "sol") in verbs:
        # tests/compare.rs, two_indices. Keep the water and groups explicit.
        coatings = [recipe("coating-" + grams, grams, water="0.1", blend={"diol": "72", "triol": "10"},
                           hydroxyls={"diol": "110.0,113.0", "triol": "325.0,335.0"}) for grams in ("40.0", "43.0")]
        base = ("compare", "sol", *coatings)
        flags = tuple(("--functionality diol=2 --functionality triol=3 --functionality iso=3 "
                       "--water-network bifunctional-linker").split())
        for options, more, code, prints in (
            (flags, "", MISSING, ("no conversion",)),
            (flags, "--conversion A:0.9,1", MISSING, ("no conversion",)),
            (flags, "--conversion 0.95", UNSTATED, ("without a range",)),
            (flags, "--conversion 0.95,1.01", OUTSIDE, ("above 0 and not above 1",)),
            (flags, "--conversion 0,0.5", OUTSIDE, ("above 0 and not above 1",)),
            (flags, "--conversion 0.9,1 --conversion B:0.8,1", USAGE, ("a second range",)),
            (flags, "--conversion A:0.9,1 --conversion B:0.8,1 --same-conversion", USAGE, ("one range for both",)),
            (flags[:6], "--conversion 0.9,1", MISSING, ("water takes part",)),
            (flags[2:], "--conversion 0.9,1", MISSING, ("how many groups",)),
        ):
            yield Case("sol-refusal", (*base, *options, *more.split()), (1 if code == USAGE else 2,), code,
                       prints=prints)
        # Before gelation every molecule remains in the sol.
        early = (*base, *flags, "--conversion", "0.2,0.4", "--same-conversion",
                 "--shared", "diol", "--shared", "triol", "--shared", "iso")
        expected = {f"payload.ranges.{side}.{end}": "1.0000" for side in "AB" for end in ("lo", "hi")}
        yield Case("sol-control", early, claim="Estimated", step={"expect": {"payload.verdict": "equal", **expected}})
