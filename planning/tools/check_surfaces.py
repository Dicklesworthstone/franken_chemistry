"""Inventory every shipped surface by what exercises it (FW-68.03).

Surfaces: the WASM exports of web/wasm, the workspace binaries, the rust_fns of every statement in
registries/claim_statements.toml, and the public functions of every workspace crate (the claim crates, those the
statements name, are marked). Each surface is
classified by the places that name it: test (a Rust test file or #[cfg(test)] module, a web *.test.ts or the
smoke), check (the claims gate's own checks), site (web pages and the console), cli (xtask, scripts, tools),
code (other shipped code only) or nothing. Comments do not count as references. Only the item a #[cfg(test)]
applies to is test code; the rest of its file is still shipped code.

No-claim: classification is by name, so a name shared with other code can hide an orphan. A function built by a
macro is not listed. Exercised means called by something, not correct, and "code" says nothing about whether the
caller is itself exercised.

Usage: python3 -IB planning/tools/check_surfaces.py [--write] [--log]
"""
import argparse
import re
import sys
import tomllib
from collections import Counter, defaultdict
from pathlib import Path
from time import monotonic

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check  # noqa: E402

DOC = ROOT / "docs/rigor/SURFACES.md"
LOG = ROOT / "docs/delivery/FW-68/log.jsonl"
ORDER = ("test", "check", "site", "cli", "code", "dormant", "nothing")
# FW-68.04: surfaces nothing calls, kept on purpose. Each names why and who would wire it. A surface listed here
# that gains a caller is reported, so the entry can go.
DORMANT = {
    "crates/fchem-packs/src/import/lock.rs::import_pinned": (
        "Imports parity-pinned packs through the pinned upstream compile binary (BD-181). No test or tool supplies "
        "that binary, and import_default refuses parity-pinned packs, so no shipped path imports one yet.",
        "fchem-packs (BD-181)"),
    "crates/fchem-packs/src/emit/material_tsv.rs::compiled_digest": (
        "Named helper for BLAKE3 of a pack's compiled bytes; the importers in import/lock.rs compute the same "
        "digest inline.", "fchem-packs"),
    "crates/fchem-molgraph/src/graph.rs::set_hydrogens": (
        "Graph editing setter; atoms take their hydrogen count when built (with_hydrogens) and nothing edits it "
        "afterwards.", "fchem-molgraph"),
    "crates/fchem-registry/src/equivalence_mapping.rs::old_ids": (
        "Accessor paired with new_ids, which has callers; nothing reads the old side yet.", "fchem-registry"),
    "crates/fchem-registry/src/equivalence.rs::is_retrieval": (
        "Predicate over EquivalencePurpose; the tests name the retrieval variants directly and no caller asks the "
        "predicate yet.", "fchem-registry"),
    "crates/fchem-claim/src/slot/conversion_table.rs::from_pattern": (
        "Accessor of a conversion-table row's source pattern; no caller reads it yet.", "fchem-claim"),
    "crates/fchem-claim/src/slot/conversion_table.rs::to_pattern": (
        "Accessor of a conversion-table row's target pattern; no caller reads it yet.", "fchem-claim"),
    "crates/fchem-claim/src/budget/compile.rs::kind_budget": (
        "Per-kind accessor of a compiled budget; callers and tests read the named fields such as "
        "standard_uncertainty.", "fchem-claim"),
    "crates/fchem-runtime/src/profile/reserve.rs::control_held": (
        "Introspection of the control pool's held captures and bytes; no report prints it yet.", "fchem-runtime"),
    "crates/fchem-runtime/src/currency/allocator.rs::of_envelope": (
        "Constructor of a Share from an Envelope; the one shipped Share is built directly in lineage.rs.",
        "fchem-runtime"),
    "crates/fchem-runtime/src/currency/allocator.rs::now_ticks": (
        "Reads a lineage's elapsed ticks; the allocator reads its clock directly when it charges time, and no "
        "caller asks for the reading yet.", "fchem-runtime"),
}
SKIP = ("/target/", "/.rch-tmp/", "/node_modules/", "/out/")
TS_TEST = re.compile(r"(\.test\.ts|/smoke\.ts|/browser[^/]*\.ts)$")
TS_CHECK = ("web/src/claim-checks.ts", "web/src/claims.ts", "web/src/check.ts")
# Rust comments and literals. Masking keeps every offset, so a match's line number is the source's own.
RUST_LEX = re.compile(r'(?P<comment>//[^\n]*|/\*.*?\*/)|b?r(?P<h>#*)".*?"(?P=h)|b?"(?:\\.|[^"\\])*"'
                      r"|b?'(?:\\[^']*|[^'\\])'", re.S)
CFG_TEST = re.compile(r"#\[cfg\(\s*(?:test|all\(\s*test\b[^\]]*)\s*\)*\]")
WORD = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
PUB_FN = re.compile(r'\bpub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+([A-Za-z_]\w*)')
EXPORT = re.compile(r'pub extern "C" fn (fc_[a-z_]+)')
# An engine method wraps an export inline on its own line, through an arrow or one arm of a ternary
# (`formula: (args) => call(x.fc_formula, ...)`, `admit: mode === "installed" ? admission : text => call(x.fc_admit,
# text)`), or names a local function whose body calls it (`admit: admission`).
ENGINE_INLINE = re.compile(r"^[ \t]*(\w+):[^\n]*?\bx\.(fc_\w+)\b", re.M)
ENGINE_NAMED = re.compile(r"^\s*(\w+): (\w+),\s*$", re.M)
SELF = Path(__file__).resolve().relative_to(ROOT).as_posix()


def engine_methods(engine):
    """Export name -> the engine method that reaches it."""
    method = {fc: m for m, fc in ENGINE_INLINE.findall(engine)}
    for m, fname in ENGINE_NAMED.findall(engine):
        body = re.search(r"function " + re.escape(fname) + r"\((.*?)\n  \}", engine, re.S)
        for fc in re.findall(r"x\.(fc_\w+)", body.group(1) if body else ""):
            method.setdefault(fc, m)
    return method


def load(root):
    files = {}
    for pattern in ("crates/**/*.rs", "xtask/**/*.rs", "web/wasm/src/**/*.rs", "web/src/**/*.ts", "web/*.ts",
                    "scripts/**/*", "planning/tools/*.py", ".github/**/*.yml"):
        for p in root.glob(pattern):
            rel = p.relative_to(root).as_posix()
            if rel == SELF:
                continue  # its DORMANT table names the surfaces it reports
            if p.is_file() and not any(s in "/" + rel for s in SKIP) and p.suffix in (".rs", ".ts", ".py", ".sh", ".yml"):
                files[rel] = p.read_text(encoding="utf-8", errors="replace")
    for name in ("registries/claim_statements.toml", "Cargo.toml"):
        files[name] = (root / name).read_text(encoding="utf-8")
    files.update({p.relative_to(root).as_posix(): p.read_text(encoding="utf-8")
                  for p in root.glob("crates/*/Cargo.toml")})
    return files


def blank(text):
    return re.sub(r"[^\n]", " ", text)


def split_tests(text):
    """(shipped, test) halves of a Rust source, each as long as the source: comments are blanked in both, and every
    item under #[cfg(test)] is blanked in the first and kept in the second."""
    text = RUST_LEX.sub(lambda m: blank(m.group(0)) if m.group("comment") else m.group(0), text)
    bare = RUST_LEX.sub(lambda m: blank(m.group(0)), text)  # braces inside literals must not count
    shipped, test, at = [], [], 0
    while m := CFG_TEST.search(bare, at):
        end, depth = m.end(), 0
        while end < len(bare):
            c = bare[end]
            end += 1
            depth += (c in "([{") - (c in ")]}")
            if depth < 0 or depth == 0 and c in ";}":
                break  # the item's closing brace or semicolon, or the end of the block, field or argument list around it
        shipped += [text[at:m.start()], blank(text[m.start():end])]
        test += [blank(text[at:m.start()]), text[m.start():end]]
        at = end
    return "".join(shipped + [text[at:]]), "".join(test + [blank(text[at:])])


def regions(files):
    """(path, kind, text) for every scanned region, comments removed from Rust."""
    out = []
    for path, text in files.items():
        if path.endswith(".rs"):
            shipped, test = split_tests(text)
            if "/tests/" in path or "/benches/" in path:
                out.append((path, "test", shipped))
                out.append((path, "test", test))
                continue
            kind = "cli" if path.startswith("xtask/") or "/src/bin/" in path else "code"
            out.append((path, kind, shipped))
            if test.strip():
                out.append((path, "test", test))
        elif path.endswith(".ts"):
            kind = "test" if TS_TEST.search(path) else "check" if path in TS_CHECK else "site"
            out.append((path, kind, text))
        elif not path.endswith(".toml"):
            out.append((path, "cli", text))
    return out


def word_index(regs):
    index = defaultdict(Counter)
    for path, kind, text in regs:
        for w in WORD.findall(text):
            index[w][(path, kind)] += 1
    return index


def kinds_of(name, index, def_path):
    hits = Counter(index.get(name, {}))
    for key in list(hits):
        if key[0] == def_path and key[1] in ("code", "cli"):
            hits[key] -= 1  # the definition itself
    return sorted({kind for (_, kind), n in hits.items() if n > 0}, key=ORDER.index)


def classify(files):
    regs = regions(files)
    index = word_index(regs)
    surfaces = []

    def add(group, name, where, kinds, key=None):
        dormant = DORMANT.get(key or f"{where}::{name}")
        if dormant and not kinds:
            kinds = ["dormant"]
        surfaces.append(dict(group=group, name=name, where=where, kinds=kinds or ["nothing"], key=key,
                             dormant=dormant))

    # WASM exports, reached through the engine.ts method that wraps each one.
    engine = files.get("web/src/figures/engine.ts", "")
    method = engine_methods(engine)
    for path, text in files.items():
        if not path.startswith("web/wasm/src/"):
            continue
        for m in EXPORT.finditer(text):
            fc, line = m.group(1), text[: m.start()].count("\n") + 1
            kinds = set()
            if fc in method:
                call = re.compile(r"\.\s*" + re.escape(method[fc]) + r"\(")
                kinds = {k for p, k, t in regs if p.startswith("web/src/") and p != "web/src/figures/engine.ts" and call.search(t)}
            elif re.search(r"x\." + fc + r"\(", engine):
                kinds = {"code"}  # buffer plumbing used by every call
            # An export can also be read off an instantiated module without the engine wrapper (`ex.fc_build_manifest`).
            named = re.compile(r"\.\s*" + fc + r"\b")
            kinds |= {k for p, k, t in regs if p.startswith("web/src/") and p != "web/src/figures/engine.ts" and named.search(t)}
            add("wasm export", fc, f"{path}:{line}", sorted(kinds, key=ORDER.index))

    # Binaries: run by a test through CARGO_BIN_EXE_<name>, or named by xtask, scripts or tools.
    for path, text in files.items():
        if not (path.startswith("crates/") and path.endswith("Cargo.toml")):
            continue
        for name in re.findall(r'\[\[bin\]\]\s*\nname = "([^"]+)"', text):
            kinds = set()
            for p, k, t in regs:
                if "CARGO_BIN_EXE_" + name in t:
                    kinds.add("test")
                elif k == "cli" and re.search(r"(?<![\w-])" + re.escape(name) + r"(?![\w-])", t) and "/src/bin/" not in p:
                    kinds.add("cli")
            add("binary", name, path, sorted(kinds, key=ORDER.index))

    # Statement rust_fns, then every public function of the crates they name.
    reg = tomllib.loads(files["registries/claim_statements.toml"])
    stmts = reg.get("statement", reg)
    entries = stmts.values() if isinstance(stmts, dict) else stmts
    crates = set()
    for s in entries:
        if not isinstance(s, dict):
            continue
        for ref in s.get("rust_fns", []):
            fpath, _, fn = ref.partition("::")
            crates.add(fpath.split("/")[1])
            add("statement fn", fn, ref, kinds_of(fn.split("::")[-1], index, fpath))
    for path, kind, text in regs:
        if kind != "code" or not path.startswith("crates/") or "/examples/" in path:
            continue  # an example calls the library; it is not part of it
        text = RUST_LEX.sub(lambda m: blank(m.group(0)), text)  # a generator's string literals define no function
        for m in PUB_FN.finditer(text):
            line = text.count("\n", 0, m.start()) + 1
            add("pub fn", m.group(1), f"{path}:{line}", kinds_of(m.group(1), index, path), key=f"{path}::{m.group(1)}")
    return surfaces, sorted(crates)


def stale_dormant(surfaces):
    """DORMANT entries that now have a caller, or that name no surface."""
    seen = {s["key"]: s for s in surfaces if s.get("key") in DORMANT}
    return sorted(k for k in DORMANT if k not in seen or seen[k]["kinds"] != ["dormant"])


def self_test():
    """The planted orphans must come back as nothing, and a tested function as test."""
    files = {
        "crates/fchem-demo/src/lib.rs": "pub fn planted_orphan() {}\npub fn used_by_test() {}\n// planted_orphan()\n"
                                        "#[cfg(test)]\nmod tests { const S: &str = \"}\"; fn t() { super::before(); } }\n"
                                        "#[must_use] pub const fn after_tests() -> u8 { 0 }\npub fn before() {}\n"
                                        "const GENERATED: &str = \"pub fn in_a_string() {}\";\n",
        "crates/fchem-demo/tests/t.rs": "fn t() { fchem_demo::used_by_test(); }\n",
        "crates/fchem-demo/Cargo.toml": '[[bin]]\nname = "fchem-planted"\npath = "src/bin/x.rs"\n',
        "web/wasm/src/lib.rs": 'pub extern "C" fn fc_planted() -> i32 { 0 }\npub extern "C" fn fc_used() -> i32 { 0 }\n'
                               'pub extern "C" fn fc_named() -> i32 { 0 }\npub extern "C" fn fc_ternary() -> i32 { 0 }\n'
                               'pub extern "C" fn fc_direct() -> i32 { 0 }\n',
        "web/src/check-demo.ts": "const status = (ex.fc_direct as () => number)();\n",
        "web/src/figures/engine.ts": "    used: (t) => guard(x.fc_used, t),\n    named: viaName,\n"
                                     '    ternary: mode === "a" ? other : (t) => call(x.fc_ternary, t),\n'
                                     "  function viaName(t) {\n    return call(x.fc_named, t);\n  }\n",
        "web/src/home.ts": "e.used(text);\ne.ternary(text);\n",
        "web/src/x.test.ts": "e.named(text);\n",
        "registries/claim_statements.toml": '[statement.a]\nrust_fns = ["crates/fchem-demo/src/lib.rs::used_by_test"]\n',
        "Cargo.toml": "",
    }
    got = {(s["group"], s["name"]): s["kinds"] for s in classify(files)[0]}
    want = {("pub fn", "planted_orphan"): ["nothing"], ("pub fn", "used_by_test"): ["test"],
            ("statement fn", "used_by_test"): ["test"], ("wasm export", "fc_planted"): ["nothing"],
            ("wasm export", "fc_used"): ["site"], ("wasm export", "fc_named"): ["test"],
            ("wasm export", "fc_ternary"): ["site"], ("wasm export", "fc_direct"): ["site"],
            ("binary", "fchem-planted"): ["nothing"],
            # Shipped code after a test module, behind an attribute on its own line: still a surface.
            ("pub fn", "after_tests"): ["nothing"], ("pub fn", "before"): ["test"], ("pub fn", "in_a_string"): None}
    bad = {k: (got.get(k), v) for k, v in want.items() if got.get(k) != v}
    lines = {s["name"]: s["where"].rsplit(":", 1)[1] for s in classify(files)[0] if s["group"] == "pub fn"}
    if (lines.get("after_tests"), lines.get("before")) != ("6", "7"):
        bad["lines"] = (lines, "after_tests at 6, before at 7")
    # A dormant entry hides its surface from the nothing list only while nothing calls it.
    DORMANT["crates/fchem-demo/src/lib.rs::planted_orphan"] = ("planted", "self-test")
    try:
        surfaces = classify(files)[0]
        demo = [s for s in surfaces if s.get("key") == "crates/fchem-demo/src/lib.rs::planted_orphan"]
        if [s["kinds"] for s in demo] != [["dormant"]]:
            bad["dormant"] = ([s["kinds"] for s in demo], [["dormant"]])
        files["crates/fchem-demo/tests/t.rs"] += "fn u() { fchem_demo::planted_orphan(); }\n"
        called = classify(files)[0]
        if "crates/fchem-demo/src/lib.rs::planted_orphan" not in stale_dormant(called):
            bad["stale dormant"] = ("not reported", "reported")
    finally:
        del DORMANT["crates/fchem-demo/src/lib.rs::planted_orphan"]
    return bad


def render(surfaces, crates):
    count = Counter((s["group"], s["kinds"][0] if s["kinds"] in (["nothing"], ["dormant"]) else "exercised") for s in surfaces)
    lines = ["# Shipped surfaces and what exercises them", "",
             "Generated by `python3 -IB planning/tools/check_surfaces.py --write` (FW-68.03). Do not edit by hand.", "",
             "A surface is exercised when a test, the claims gate's checks, the site, or a CLI tool names it. "
             "Classification is by name with comments removed, so a shared name can hide an orphan; the scan never "
             "invents one. Exercised means called, not correct.", "",
             f"Claim crates (named by a statement's rust_fns): {', '.join(crates)}.", "",
             "| Surface | Exercised or reached from code | Dormant on purpose | Nothing calls it |", "|---|---:|---:|---:|"]
    for g in ("wasm export", "binary", "statement fn", "pub fn"):
        lines.append(f"| {g} | {count[(g, 'exercised')]} | {count[(g, 'dormant')]} | {count[(g, 'nothing')]} |")
    lines += ["", "## Nothing calls these", ""]
    lines += [f"- {s['group']} `{s['name']}` at `{s['where']}`" for s in surfaces if s["kinds"] == ["nothing"]] or ["None."]
    lines += ["", "## Dormant on purpose", "", "Nothing calls these; each records why and who would connect it.", ""]
    lines += [f"- {s['group']} `{s['name']}` at `{s['where']}`: {s['dormant'][0]} Owner: {s['dormant'][1]}."
              for s in surfaces if s["kinds"] == ["dormant"]] or ["None."]
    lines += ["", "## Reached only from other shipped code", ""]
    lines += [f"- {s['group']} `{s['name']}` at `{s['where']}`" for s in surfaces if s["kinds"] == ["code"]] or ["None."]
    lines += ["", "## Exercised", "", "| Surface | Name | By | Where |", "|---|---|---|---|"]
    for s in surfaces:
        if s["group"] != "pub fn" and s["kinds"] not in (["nothing"], ["code"], ["dormant"]):
            lines.append(f"| {s['group']} | `{s['name']}` | {', '.join(k for k in s['kinds'] if k != 'code')} | `{s['where']}` |")
    lines += ["", "### Public functions by file", "",
              "Each line lists a file's exercised public functions under the first kind of caller that reaches them.", ""]
    per_file = defaultdict(lambda: defaultdict(list))
    for s in surfaces:
        if s["group"] == "pub fn" and s["kinds"] not in (["nothing"], ["code"], ["dormant"]):
            per_file[s["where"].rsplit(":", 1)[0]][s["kinds"][0]].append(s["name"])
    for path in sorted(per_file):
        mark = " (claim crate)" if path.split("/")[1] in crates else ""
        groups = sorted(per_file[path].items(), key=lambda kv: ORDER.index(kv[0]))
        lines.append(f"- `{path}`{mark}: " + "; ".join(f"{k}: {', '.join(sorted(set(v)))}" for k, v in groups))
    return "\n".join(lines) + "\n"


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--write", action="store_true", help=f"write {DOC.relative_to(ROOT)}")
    ap.add_argument("--log", action="store_true", help=f"append a run row to {LOG.relative_to(ROOT)}")
    args = ap.parse_args(argv)
    start = monotonic()
    bad = self_test()
    if bad:
        print("self-test FAILED: planted surfaces misclassified:", bad, file=sys.stderr)
    surfaces, crates = classify(load(ROOT))
    nothing = [s for s in surfaces if s["kinds"] == ["nothing"]]
    by_group = Counter(s["group"] for s in surfaces)
    print(f"{len(surfaces)} surfaces ({dict(by_group)}); nothing calls {len(nothing)}:")
    for s in nothing:
        print(f"  {s['group']:12} {s['name']:32} {s['where']}")
    stale = stale_dormant(surfaces)
    for key in stale:
        print(f"  DORMANT entry {key} now has a caller or names no surface; remove it")
    dormant = sum(s["kinds"] == ["dormant"] for s in surfaces)
    if args.write:
        DOC.parent.mkdir(exist_ok=True)
        DOC.write_text(render(surfaces, crates), encoding="utf-8")
    # FW-68.04 done-when: no surface nothing calls without a recorded reason, and no stale reason.
    status = 1 if bad or nothing or stale else 0
    if args.log:
        record_check(__file__, "FW-68.04" if not nothing else "FW-68.03", "surface-inventory", start, status,
                     [ROOT / "registries/claim_statements.toml", ROOT / "web/src/figures/engine.ts", DOC],
                     default_log=LOG, plan_bead="BD-001", arguments=argv, surfaces=len(surfaces),
                     unexercised=len(nothing), dormant=dormant, stale_dormant=len(stale), planted_caught=not bad,
                     **{g.replace(" ", "_") + "s": n for g, n in by_group.items()})
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
