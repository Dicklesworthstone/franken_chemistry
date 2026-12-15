"""Check the reader's guide against the declared rows, Rust sources and pinned inputs."""
import argparse
from functools import cache
import json
from pathlib import Path
import re
from subprocess import CalledProcessError, TimeoutExpired, check_output
import sys
from time import monotonic
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

REGISTRY = ROOT / "registries/claim_statements.toml"
GUIDE = ROOT / "docs/rigor/STATEMENTS.md"
LOG = ROOT / "docs/delivery/FW-56/log.jsonl"
ENCLOSURE = "crates/fchem-admit/src/enclosure.rs"
VERDICTS = {"molar-mass-enclosure", "weighing-command-match"}
FIELDS = ("title", "docs", "domain", "proposition", "convention", "excludes", "refused")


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
        text_fields(item, FIELDS, key)
        for field in ("rust_fns", "tests_refusing_weaker"):
            for ref in names(item, field, key):
                rust_reference(ref, read, test=field == "tests_refusing_weaker")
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


def links(refs):
    return ", ".join(f"[`{name}`](../../{file})" for file, name in (ref.split("::") for ref in refs))


def render(data):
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
                  "Checks include " + links(row["tests_refusing_weaker"]) + ".", ""]
    lines += ["The [statement source](../../registries/claim_statements.toml) names the Rust definitions and tests. "
              "Run `python3 -I planning/tools/check_statements.py` to check the references and this rendering. "
              "Source checks do not execute Rust tests.", ""]
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--render", action="store_true", help="write the checked guide to stdout for review")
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
        guide = render(data)
        if not args.render:
            require(read(GUIDE.relative_to(ROOT).as_posix()) == guide, "stale STATEMENTS.md, review --render")
        status = 0
    except (ValueError, OSError, KeyError, TypeError, AttributeError, CalledProcessError, TimeoutExpired) as error:
        print(error, file=sys.stderr)
        status = 1
    record_check(__file__, "FW-56.01", "claim-statements", start, status, files, arguments=sys.argv[1:],
                 default_log=LOG, plan_bead="BD-050", rendered=args.render, **stats)
    if not status:
        print(guide if args.render else stats, end="" if args.render else "\n")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
