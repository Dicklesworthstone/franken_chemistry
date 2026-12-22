"""Check the reader's guide against the declared rows, Rust sources and pinned inputs."""
import argparse
from functools import cache
import json
import os
from pathlib import Path
import re
from subprocess import CalledProcessError, DEVNULL, TimeoutExpired, check_output
import sys
from time import monotonic
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

REGISTRY = ROOT / "registries/claim_statements.toml"
TRUST = ROOT / "registries/trust_model.toml"
GUIDE = ROOT / "docs/rigor/STATEMENTS.md"
CLASSES = ROOT / "docs/rigor/classes.json"
CLAIM_STATEMENTS = ROOT / "web/src/claim-statements.json"
REVIEW = ROOT / "docs/rigor/formal/REVIEW.md"
LOG = ROOT / "docs/delivery/FW-56/log.jsonl"
CLASS_LOG = ROOT / "docs/delivery/FW-70/log.jsonl"
ENCLOSURE = "crates/fchem-admit/src/enclosure.rs"
VERDICTS = {"molar-mass-enclosure", "weighing-command-match"}
FIELDS = ("title", "docs", "domain", "proposition", "convention", "excludes", "refused")
# Anything else, a hand-written class or strength included, is refused: a class is computed (FW-70.01).
KEYS = {"row", "family", "definitions", "rust_fns", "tests_refusing_weaker", "lean", *FIELDS}
# A Lean theorem in formal/ (FW-59): `formal/FChem/<File>.lean::<Namespace>.<theorem>`. This checks that it exists;
# formal/check.sh checks the proof. A link is not an evidence class.
LEAN_REF = re.compile(r"(formal/FChem/[\w/]+\.lean)::((?:[A-Z]\w*\.)+)(\w+)")
# Weakest first. A formally checked class waits for FW-59.04's statement audit; nothing computes it yet.
RUNGS = ("consistency", "certified", "independent")
OUTWARD = "fs-ivl"


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def text_fields(row, fields, label):
    for key in fields:
        require(isinstance(row.get(key), str) and row[key].strip(), f"{label}: missing {key}")


def names(row, key, label):
    items = row.get(key)
    require(isinstance(items, list) and items and all(isinstance(s, str) and s.strip() for s in items)
            and len(items) == len(set(items)), f"{label}: missing or duplicate {key}")
    return items


def rust_code(source):
    # A static declaration check. Ignore prose, string literals and nested block comments.
    tokens = re.compile(r'//[^\n]*|/\*|r(?P<hashes>#{0,255})".*?"(?P=hashes)|"(?:\\.|[^"\\])*"', re.S)
    pos = 0
    code = []
    while match := tokens.search(source, pos):
        code.append(source[pos:match.start()])
        pos = match.end()
        if match[0] == "/*":
            depth = 1
            for marker in re.finditer(r"/\*|\*/", source[pos:]):
                depth += 1 if marker[0] == "/*" else -1
                if depth == 0:
                    pos += marker.end()
                    break
            require(not depth, "unterminated Rust comment")
        code.append(" ")
    return "".join(code) + source[pos:]


def rust_reference(ref, read, *, test=False):
    path, _, name = ref.partition("::")
    require(re.fullmatch(r"crates/[\w-]+/(?:tests|src)/[\w/-]+\.rs", path)
            and re.fullmatch(r"[a-zA-Z_]\w*", name), f"bad Rust reference {ref}")
    code = rust_code(read(path))
    if test:
        pattern = rf"(?m)((?:^[ \t]*#\[[^\]]*\]\s*)+)fn\s+{name}\s*\(\s*\)"
        attrs = re.findall(pattern, code)
        require(len(attrs) == 1 and re.search(r"#\[\s*test\s*\]", attrs[0])
                and not re.search(r"\bignore\b", attrs[0]), f"missing active #[test] {ref}")
    else:
        pattern = rf"(?m)^\s*pub\s+(?:const\s+)?fn\s+{name}\s*[<(]"
        require("/src/" in path and re.search(pattern, code), f"missing public Rust function {ref}")


def lean_reference(ref, read):
    m = LEAN_REF.fullmatch(ref)
    require(m, f"bad Lean reference {ref}")
    code = read(m[1])
    require(re.search(rf"(?m)^namespace {re.escape(m[2][:-1])}\s*$", code)
            and re.search(rf"(?m)^theorem {re.escape(m[3])}\b", code), f"missing Lean theorem {ref}")


def kver_dispatch(code):
    def variants(name):
        block = re.search(rf"pub enum {name}\s*\{{(.*?)\n\}}", code, re.S)
        require(block, f"missing K-VER enum {name}")
        return set(re.findall(r"(?m)^    (\w+)\s*[,{]", block[1]))

    part = re.search(r"pub fn family\(&self\) -> Family \{(.*?)\n    \}", code, re.S)
    require(part, "missing Definition::family")
    dispatch = {}
    for arm in part[1].split(","):
        if "=>" in arm:
            lhs, rhs = arm.split("=>")
            family = re.fullmatch(r"\s*Family::(\w+)\s*", rhs)
            require(family, "unrecognized K-VER family arm")
            for variant in re.findall(r"Self::(\w+)", lhs):
                require(variant not in dispatch, f"duplicate K-VER definition {variant}")
                dispatch[variant] = family[1]
    require(set(dispatch.values()) == variants("Family") and set(dispatch) == variants("Definition"),
            "K-VER enum and family dispatch disagree")
    return dispatch


def check_packs(packs, read):
    pins = {
        "ciaaw": ("ciaaw-2024.tsv", "table.rs", "PACK_BLAKE3_HEX", "m_u_coverage_k"),
        "nuclides": ("nuclide-masses-ame2020.tsv", "nuclide.rs", "NUCLIDE_PACK_BLAKE3_HEX", "coverage_k"),
    }
    require(packs.keys() == pins.keys(), "unexpected reference packs")
    for key, (filename, module, constant, scale) in pins.items():
        pack = packs[key]
        path = f"crates/fchem-elements/data/{filename}"
        require(pack["path"] == path, f"wrong pack path for {key}")
        contents = read(path)
        rows = contents.splitlines()
        digest = check_output(["b3sum", "--num-threads", "1", "--no-names"],
                              input=contents.encode("utf-8"), timeout=10).decode().strip()
        rust = read(f"crates/fchem-elements/src/{module}")
        require(pack["blake3"] == digest and
                re.search(rf'pub const {constant}: &str =\s*"{digest}";', rust), f"{key}: BLAKE3 mismatch")
        for field, expected in (("edition", pack["edition"]), (scale, pack["k"])):
            require([s for s in rows if s.startswith(f"meta\t{field}\t")] == [f"meta\t{field}\t{expected}"],
                    f"{key}: wrong {field}")
    mu = packs["ciaaw"]
    expected = f"constant\tM_u\tg/mol\t{mu['value']}\t{mu['uncertainty']}\tcodata-2022"
    require([s for s in read(mu["path"]).splitlines() if s.startswith("constant\tM_u\t")] == [expected],
            "CODATA 2022 M_u row differs")


def validate(data, read):
    check_packs(data["pack"], read)
    rows = [r for r in json.loads(read("fchem-claims.json"))["rows"] if r["declared_color"] == "verified-enclosure"]
    expected = {r["qoi"]: r["numerical_image"] for r in rows}
    require(len(expected) == len(rows) and expected, "duplicate or empty verified-enclosure rows")
    decision = data["owner_decision"]
    require(decision["status"] == "OPEN" and decision["default"] == "No new rows until ruled."
            and set(names(decision, "verdicts", "owner decision")) == VERDICTS
            and not VERDICTS.intersection(expected), "unruled verdict or changed owner default")
    require(re.fullmatch(r"fc-[\w.-]+", decision["id"]), "missing owner decision Bead")
    dispatch = kver_dispatch(rust_code(read(ENCLOSURE)))
    stated, covered, families, unrowed = {}, {}, set(), set()
    for key, item in data["statement"].items():
        require(not set(item) - KEYS, f"{key}: unexpected field {sorted(set(item) - KEYS)}; classes are computed")
        text_fields(item, FIELDS, key)
        for field in ("rust_fns", "tests_refusing_weaker"):
            for ref in names(item, field, key):
                rust_reference(ref, read, test=field == "tests_refusing_weaker")
        if "lean" in item:
            for ref in names(item, "lean", key):
                lean_reference(ref, read)
        require(not ("row" in item and "family" in item), f"{key}: conflicting roles")
        if "row" in item:
            stated[key] = item["row"]
        elif "family" in item:
            family = item["family"]
            require(family not in families, f"duplicate K-VER family {family}")
            families.add(family)
            for definition in names(item, "definitions", key):
                require(definition not in covered, f"repeated definition {definition}")
                covered[definition] = family
        else:
            unrowed.add(key)
    require(stated == expected, "verified-enclosure statements differ from registry rows")
    require(covered == dispatch, "K-VER statements differ from Definition::family")
    require(unrowed == VERDICTS, "missing or unexpected unrowed verdict")
    return dict(rows=len(rows), families=len(families), definitions=len(dispatch), verdicts=len(unrowed))


def tree_files(pattern):
    return sorted(p.relative_to(ROOT).as_posix() for p in ROOT.glob(pattern) if p.is_file())


def active_tests(code):
    found = re.findall(r"(?m)((?:^[ \t]*#\[[^\]]*\]\s*)+)fn\s+(\w+)\s*\(", code)
    return {name for attrs, name in found
            if re.search(r"#\[\s*test\s*\]", attrs) and not re.search(r"\bignore\b", attrs)}


def shipped_dependencies(spec):
    """Package names in every table that reaches shipped code: plain, per-target and build. A rename is followed to its
    package; dev-dependencies are test code and do not count."""
    tables = [spec, *spec.get("target", {}).values()]
    entries = [item for table in tables for kind in ("dependencies", "build-dependencies") for item in table.get(kind, {}).items()]
    return {value.get("package", name) if isinstance(value, dict) else name for name, value in entries}


def evidence_classes(data, trust, read, files=tree_files):
    """Each statement's evidence class, computed from the tree; nothing here reads a stated class (FW-70.01).

    consistency  every named function exists and every refusal test is an active #[test] (validate checks both);
                 the same code computes and checks.
    certified    the statement's trust record uses fs-ivl, the crates defining its functions reach fs-ivl through
                 their shipped dependencies, and every check the trust model lists for fs-ivl is an active #[test]:
                 exact endpoints with an outward binary64 enclosure.
    independent  an active test file names a function of the statement through its crate and also uses a crate
                 with no shipped dependency (plain, per-target or build) and which the statement's crates cannot
                 reach: a second implementation sharing no code with the first.
    The rules read names. A file that imports both sides and calls the function counts whether or not it compares
    the answers, so a class indexes evidence and is not itself evidence.
    """
    crates = {}
    for manifest in files("crates/*/Cargo.toml"):
        spec = tomllib.loads(read(manifest))
        crates[manifest.split("/")[1]] = (spec["package"]["name"], shipped_dependencies(spec))
    names_by_dir = {d: name for d, (name, _) in crates.items()}
    deps = {name: d for name, d in crates.values()}

    def reach(start):
        seen, todo = set(start), list(start)
        while todo:
            for dep in deps.get(todo.pop(), ()):
                if dep not in seen:
                    seen.add(dep)
                    todo.append(dep)
        return seen

    tests = {}
    for path in files("crates/*/tests/**/*.rs"):
        if "/fixtures/" not in path and active_tests(code := rust_code(read(path))):
            tests[path] = code

    def outward_checks():
        try:
            checks = names(trust["component"][OUTWARD], "checks", OUTWARD)
            for ref in checks:
                rust_reference(ref, read, test=True)
            return checks
        except (KeyError, ValueError, OSError):
            return None

    outward = outward_checks()
    out = {}
    for key, item in data["statement"].items():
        owners = {names_by_dir[ref.split("/")[1]] for ref in item["rust_fns"]}
        reached = reach(owners)
        evidence = {"consistency": sorted(item["rust_fns"] + item["tests_refusing_weaker"])}
        if outward and OUTWARD in trust["uses"].get(key, ()) and OUTWARD in reached:
            evidence["certified"] = sorted(outward)
        second = []
        for checker in sorted(n for n, d in deps.items() if not d and n not in reached):
            for path, code in tests.items():
                if not re.search(rf"\b{checker.replace('-', '_')}::", code):
                    continue
                for ref in item["rust_fns"]:
                    crate = names_by_dir[ref.split("/")[1]].replace("-", "_")
                    if re.search(rf"\b{crate}::", code) and re.search(rf"\b{ref.partition('::')[2]}\s*\(", code):
                        second.append(f"{path} with {checker}")
                        break
        if second:
            evidence["independent"] = sorted(second)
        if item.get("lean"):
            # FW-59: proofs over Q of a transcription of the Rust. Evidence beside the rungs, never a rung itself.
            evidence["lean"] = sorted(item["lean"])
        out[key] = dict(rung=[r for r in RUNGS if r in evidence][-1], evidence=evidence)
    return out


def checks_behind(refs, read):
    """The active tests behind some evidence entries, as one tree has them."""
    out = set()
    for ref in refs:
        target, _, checker = ref.partition(" with ")
        path, _, name = target.partition("::")
        try:
            code = rust_code(read(path))
        except (OSError, ValueError):
            continue
        if not checker:
            out |= {ref} if name in active_tests(code) else set()
        elif re.search(rf"\b{checker.replace('-', '_')}::", code):
            out |= {f"{path}::{test}" for test in active_tests(code)}
    return out


def class_moves(before, after, read_before, read_after):
    """(statement, old class, new class, tests new since then) for each statement whose class differs (FW-70.03)."""
    for key in sorted(before.keys() & after.keys()):
        old, new = before[key]["rung"], after[key]["rung"]
        if old != new:
            refs = after[key]["evidence"].get(new, ())
            yield key, old, new, sorted(checks_behind(refs, read_after) - checks_behind(refs, read_before))


def git(*args):
    return check_output(["git", *args], cwd=ROOT, stderr=DEVNULL, timeout=20).decode("utf-8")


def has_history():
    """A checkout has `.git`. An export of the merge lane has none, and `GIT_DIR` names its history instead."""
    return (ROOT / ".git").exists() or "GIT_DIR" in os.environ


def at(rev):
    def read(name):
        try:
            return git("show", f"{rev}:{name}")
        except CalledProcessError as error:
            raise OSError(f"{name} is not in {rev}") from error
    return cache(read)


def earlier_classes():
    """HEAD, then the last commit under each earlier version of classes.json: (revision, classes, reader)."""
    name = CLASSES.relative_to(ROOT).as_posix()
    changes = git("log", "--first-parent", "--format=%H", "--", name).split()
    for rev in ["HEAD", *(f"{c}^" for c in changes[:-1])] if changes else []:
        read = at(rev)
        yield rev, json.loads(read(name))["statements"], read


def rises_have_evidence(classes, read, earlier):
    """Refuse a class that is higher than in an earlier version with no active test added since (FW-70.03). A weaker
    rule, an edited trust record or a removed dependency can all raise a class; none of them is new evidence."""
    moves = {}
    for rev, before, read_before in earlier:
        for key, old, new, added in class_moves(before, classes, read_before, read):
            if RUNGS.index(new) > RUNGS.index(old):
                require(added, f"{key} rose from {old} to {new} since {rev[:12]} with no new test behind it")
            moves.setdefault(key, f"{key}: {old} -> {new} since {rev[:12]}" + (f", new {', '.join(added)}" if added else ""))
    return list(moves.values())


def classes_json(classes):
    return json.dumps(dict(schema="fchem.evidence-classes.v1", rungs=list(RUNGS),
                           generator="python3 -IB planning/tools/check_statements.py --write-classes",
                           statements=classes), indent=2, sort_keys=True, ensure_ascii=False) + "\n"


def composite_class(statement_ids, classes):
    """Weakest-link evidence class for a claim resting on one or more statements (FW-70.02)."""
    require(isinstance(statement_ids, list) and statement_ids
            and all(isinstance(s, str) and s.strip() for s in statement_ids)
            and len(statement_ids) == len(set(statement_ids)),
            "composite claim requires a non-empty list of unique statement IDs")
    for s in statement_ids:
        require(s in classes, f"unknown statement ID in composite claim: {s}")
    min_idx = min(RUNGS.index(classes[s]["rung"]) for s in statement_ids)
    rung = RUNGS[min_idx]
    weakest = sorted(s for s in statement_ids if classes[s]["rung"] == rung)
    return {"rung": rung, "weakest": weakest, "statements": sorted(statement_ids)}


def composite_classes(claim_map, classes):
    """Compute weakest-link classes for every mapped public claim (FW-70.02)."""
    require(isinstance(claim_map, dict) and claim_map, "empty public claim statement map")
    return {claim_id: composite_class(stmt_ids, classes) for claim_id, stmt_ids in sorted(claim_map.items())}


CLASS_LINES = {
    "consistency": "the engine's own tests refuse the weaker reading; the same code computes and checks",
    "certified": "exact rational endpoints, reported with a binary64 enclosure rounded outward; the outward rounding has its own tests",
    "independent": "a second implementation that shares no code with the engine is run against it",
}


def links(refs):
    return ", ".join(f"[`{name}`](../../{file})" for file, name in (ref.split("::") for ref in refs))


def render(data, classes):
    weights, nuclides = data["pack"]["ciaaw"], data["pack"]["nuclides"]
    owner = data["owner_decision"]
    lines = [
        "# What the calculation establishes", "",
        "Each statement describes a successful calculation under specified inputs. A refusal, including overflow, "
        "leaves the mathematical question undecided. The presence of a statement does not grant an operation or "
        "activate a row in the [claim registry](../../fchem-claims.json).", "",
        "## Numerical conventions", "",
        f"- [{weights['edition']}](../../{weights['path']}) has BLAKE3 `{weights['blake3']}`.",
        f"- The CODATA 2022 molar mass constant Mᵤ lies in the assumed interval "
        f"({weights['value']} ± {weights['k']} × {weights['uncertainty']}) g/mol. The factor is a coverage convention.",
        f"- [{nuclides['edition']}](../../{nuclides['path']}) has BLAKE3 `{nuclides['blake3']}`. "
        f"The nuclide intervals use k = {nuclides['k']}.", "",
        "## What admission checks", "",
        "K-VER checks the active policy and a model-free, absolute definitional claim. It recomputes the definition "
        "from its inputs and requires an exact or enclosure certificate with both binary64 endpoints identical bit "
        "for bit. A rational value must be inside the exact interval. A floating value and the reported quantity "
        "must be finite and inside the binary64 interval. The verifier checks bound provenance before issuing a "
        "receipt. This gives no empirical validation.", "",
        f"**OPEN owner decision {owner['id']}** covers the molar-mass enclosure and joint weighing verdict. "
        f"{owner['default']}", "",
    ]
    for key, row in data["statement"].items():
        kind = ("Registry row " + row["row"] if "row" in row else
                "K-VER family " + row["family"] if "family" in row else "Verdict without a registry row")
        lines += [f"## {row['title']}", "", f"{kind} · `{key}`", "", row["docs"], "",
                  row["domain"], "", row["proposition"], "", row["convention"], "", row["excludes"], "",
                  "**The following inference fails**", "", "> " + row["refused"], "",
                  "See " + links(row["rust_fns"]) + ".", "",
                  "Checks include " + links(row["tests_refusing_weaker"]) + ".", "",
                  *lean_lines(key, row.get("lean", ())),
                  evidence_line(classes[key]), ""]
    lines += ["The [statement source](../../registries/claim_statements.toml) names the Rust definitions and tests. "
              "Run `python3 -I planning/tools/check_statements.py` to check the references and this rendering. "
              "Source checks do not execute Rust tests. The evidence classes are computed from the tree into "
              "[classes.json](classes.json); a class indexes evidence and is not itself evidence.", ""]
    return "\n".join(lines)


def lean_lines(key, refs):
    if not refs:
        return []
    named = ", ".join(f"[`{ref.rpartition('.')[2]}`](../../{ref.partition('::')[0]})" for ref in refs)
    audited = REVIEW.exists() and f"`{key}`" in REVIEW.read_text(encoding="utf-8")
    audit = ("A second reviewer left no discrepancy open for the statements in the "
             "[original review](formal/REVIEW.md). Later additions fall outside that review." if audited else
             "The audit of these theorem statements against this entry is still open.")
    return [f"Proved in Lean 4 over ℚ, for a transcription of the Rust: {named}. `formal/check.sh` checks the "
            f"proofs. {audit}", ""]


def evidence_line(cls):
    line = f"Evidence class, computed: **{cls['rung']}**, {CLASS_LINES[cls['rung']]}."
    pairs = [item.split(" with ") for item in cls["evidence"].get("independent", ())]
    if pairs:
        line += " Compared in " + ", ".join(f"[`{Path(f).name}`](../../{f}) against `{c}`" for f, c in pairs) + "."
    return line


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--render", action="store_true", help="write the checked guide to stdout for review")
    parser.add_argument("--write-classes", action="store_true",
                        help="write docs/rigor/classes.json and append an FW-70.01 row to its delivery log")
    parser.add_argument("--check-composites", action="store_true",
                        help="compute weakest-link composite classes and append an FW-70.02 row to its delivery log")
    parser.add_argument("--no-log", action="store_true", help="check only; append no row (the site build's gate)")
    args = parser.parse_args()
    start = monotonic()
    files = set()
    stats = {}

    @cache
    def read(name):
        path = ROOT / name
        files.add(path)
        return path.read_bytes().decode("utf-8")

    try:
        data = tomllib.loads(read(REGISTRY.relative_to(ROOT).as_posix()))
        stats = validate(data, read)
        classes = evidence_classes(data, tomllib.loads(read(TRUST.relative_to(ROOT).as_posix())), read)
        stats.update({rung: sum(c["rung"] == rung for c in classes.values()) for rung in RUNGS})
        if CLAIM_STATEMENTS.exists():
            composites = composite_classes(json.loads(read(CLAIM_STATEMENTS.relative_to(ROOT).as_posix())), classes)
            stats["composite_claims"] = len(composites)
            for rung in RUNGS:
                stats[f"composite_{rung}"] = sum(c["rung"] == rung for c in composites.values())
        if has_history():
            moves = rises_have_evidence(classes, read, earlier_classes())
            stats["class_moves"] = len(moves)
            print(*moves, sep="\n", end="\n" if moves else "", file=sys.stderr)
        else:
            print("class rises not checked: no git history here", file=sys.stderr)
        guide = render(data, classes)
        if args.write_classes:
            CLASSES.write_text(classes_json(classes), encoding="utf-8")
        elif not args.render:
            require(read(GUIDE.relative_to(ROOT).as_posix()) == guide, "stale STATEMENTS.md, review --render")
            require(read(CLASSES.relative_to(ROOT).as_posix()) == classes_json(classes),
                    "stale classes.json: the computed evidence classes changed, rerun with --write-classes")
        status = 0
    except (ValueError, OSError, KeyError, TypeError, AttributeError, CalledProcessError, TimeoutExpired) as error:
        print(error, file=sys.stderr)
        status = 1
    if args.write_classes:
        record_check(__file__, "FW-70.01", "evidence-classes", start, status, files, arguments=sys.argv[1:],
                     default_log=CLASS_LOG, plan_bead="BD-001", **stats)
    elif args.check_composites and not args.no_log:
        record_check(__file__, "FW-70.02", "weakest-link-classes", start, status, files, arguments=sys.argv[1:],
                     default_log=CLASS_LOG, plan_bead="BD-001", **stats)
    elif not args.no_log:
        record_check(__file__, "FW-56.01", "claim-statements", start, status, files, arguments=sys.argv[1:],
                     default_log=LOG, plan_bead="BD-050", rendered=args.render, **stats)
    if not status:
        print(guide if args.render else stats, end="" if args.render else "\n")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
