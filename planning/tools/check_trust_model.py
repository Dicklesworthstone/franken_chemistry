"""Trace statement dependencies to declared checks, shared inputs and assumptions."""
import argparse
from functools import cache
from pathlib import Path
import re
from subprocess import CalledProcessError, TimeoutExpired
import sys
from time import monotonic
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_statements as statements
from check_statements import ROOT, LOG, links, names, require, rust_reference, text_fields
from notebook_log import record_check

REGISTRY = ROOT / "registries/trust_model.toml"
GUIDE = ROOT / "docs/rigor/TRUST_MODEL.md"
GATES = "crates/fchem-vv/registers/gates.txt"
BRIDGE = "web/wasm/Cargo.toml"


def check_pins(model, read):
    pin = tomllib.loads(read("rust-toolchain.toml"))["toolchain"]["channel"]
    require(model["toolchain"] == pin, "wrong toolchain")
    rev = model["frankensim"]
    require(re.fullmatch("[0-9a-f]{40}", rev), "expected full FrankenSim revision")
    url = "https://github.com/Dicklesworthstone/frankensim"
    source = f"git+{url}?rev={rev}#{rev}"
    bridge = tomllib.loads(read(BRIDGE))
    deps = bridge["dependencies"]
    require("wasm-bindgen" not in deps, "review changed browser ABI")
    for name in ("fs-evidence", "fs-blake3"):
        require(deps[name]["git"] == url and deps[name]["rev"] == rev, f"bridge pin for {name}")
    for lock in ("Cargo.lock", "web/wasm/Cargo.lock"):
        packages = tomllib.loads(read(lock))["package"]
        for name in ("fs-ivl", "fs-blake3", "fs-evidence", "fs-qty"):
            require([p.get("source") for p in packages if p["name"] == name] == [source],
                    f"{lock}: unexpected or ambiguous {name} pin")
        if lock == "web/wasm/Cargo.lock":
            local = [p for p in packages if p["name"] == bridge["package"]["name"]]
            require(len(local) == 1 and "source" not in local[0]
                    and local[0]["version"] == bridge["package"]["version"]
                    and sorted(local[0].get("dependencies", [])) == sorted(deps),
                    f"{lock}: missing or stale bridge package")


def validate(model, data, read):
    check_pins(model, read)
    uses = model["uses"]
    components = model["component"]
    require(uses.keys() == data["statement"].keys(), "statement ids differ from trust rows")
    common = set(names(model, "common", "model"))
    site = set(names(model, "site", "model"))
    require(common.isdisjoint(site), "site dependency also marked universal")
    used = common | site
    for key, statement in data["statement"].items():
        specific = set(names(uses, key, "uses"))
        require(specific.isdisjoint(common | site), f"{key}: repeated common or site dependency")
        if "family" in statement:
            require("admission" in specific, f"{key}: missing admission dependency")
        used |= specific
    require(used == components.keys(), f"unknown or unused components {sorted(used ^ components.keys())}")
    require({k: row["pack"] for k, row in components.items() if "pack" in row}
            == {"ciaaw": "ciaaw", "nuclides": "nuclides"}, "missing or misassigned pack")
    gates = {line.split()[0] for line in read(GATES).splitlines() if line.startswith("G-")}
    checks = set()
    for key, item in components.items():
        text_fields(item, ("title", "shared", "residual"), key)
        require(("checks" in item) != ("trusted" in item), f"{key}: specify checks or trusted reason")
        if "trusted" in item:
            text_fields(item, ["trusted"], key)
            continue
        for ref in names(item, "checks", key):
            if ref.startswith("G-"):
                require(ref in gates, f"{key}: unknown gate {ref}")
            else:
                rust_reference(ref, read, test=True)
            checks.add(ref)
    return dict(statements=len(uses), components=len(components), check_ids=len(checks),
                assumed=sum("trusted" in item for item in components.values()))


def render(model, data):
    def dependencies(keys):
        return ", ".join(f"[`{k}`](#{k})" for k in keys)

    components = model["component"]
    mu = data["pack"]["ciaaw"]
    lines = [
        "# What each calculation depends on", "",
        "Use this with the [exact statements](STATEMENTS.md). The [tool boundary](../../registries/trusted-boundary.toml) "
        "governs which tools may run. Here a check means a declared gate or a named test in source. "
        "This list gives no execution, independence or admission credit.", "",
        "## Which checks share a calculation?", "",
        "For a molar mass, K-VER repeats the calculator’s formula parsing, table lookup, rational arithmetic, "
        "outward rounding and scaling. Count that path once. The second checker, `fchem-xcheck`, reads the submitted "
        "formula and separate transcriptions of both tables. `effective_passes` counts agreement on both exact "
        "endpoints across disjoint implementations and transcriptions. A disagreement or unsupported formula adds "
        "no pass. Both paths share the defining publications and compiler. Only K-VER checks admission. The browser "
        "test uses the calculator’s table and adds no independent pass.", "",
        "Each component below names its shared inputs or implementation. The union covers branches, including "
        "labelled atoms when present, PU-CONV-1 for the PU branch and file readers on file input. "
        "A gate and the test implementing it count once. Repeated references across rows give no extra evidence.", "",
        f"All rows use {dependencies(model['common'])}. Web figures additionally depend on {dependencies(model['site'])}.", "",
        "| Statement | Additional dependencies |", "| --- | --- |",
    ]
    for key in data["statement"]:
        lines.append(f"| `{key}` | {dependencies(model['uses'][key])} |")
    lines += [
        "", "## Build assumptions", "",
        f"[Rust](../../rust-toolchain.toml) is pinned to `{model['toolchain']}`. The "
        f"[root](../../Cargo.lock) and [web](../../web/wasm/Cargo.lock) locks list fs-ivl, fs-qty, fs-blake3 "
        f"and fs-evidence at `{model['frankensim']}`.", "",
        "The web lock includes the local bridge package. To check resolution without compiling, run "
        "`cargo metadata --locked --offline --format-version 1 --manifest-path web/wasm/Cargo.toml "
        "--filter-platform wasm32-unknown-unknown` with the dependencies cached.", "",
        "The [bridge](../../web/wasm/src/lib.rs) exposes raw functions to the [adapter](../../web/src/figures/engine.ts). "
        "The bridge uses no wasm-bindgen glue. "
        "The [build script](../../web/src/wasm.ts) skips wasm-opt when unavailable or disabled.", "",
        "## Component checks and remaining assumptions", "",
    ]
    for key, item in components.items():
        lines += [f"### {key}", "", f"**{item['title']}**", ""]
        if "pack" in item:
            pack = data["pack"][item["pack"]]
            lines += [f"[`{Path(pack['path']).name}`](../../{pack['path']}) has BLAKE3 `{pack['blake3']}` "
                      f"({pack['edition']}).", ""]
        if key == "mu":
            lines += [f"The [CIAAW pack](#ciaaw) carries the row `M_u` in g/mol. The assumed interval is "
                      f"({mu['value']} ± {mu['k']} × {mu['uncertainty']}) g/mol.", ""]
        if "trusted" in item:
            lines += ["**Assumed.** " + item["trusted"], ""]
        else:
            refs = [f"[`{ref}`](../../{GATES})" if ref.startswith("G-") else links([ref]) for ref in item["checks"]]
            lines += ["Checks include " + ", ".join(refs) + ".", ""]
        lines += [item["shared"] + " " + item["residual"], ""]
    lines += ["Run `python3 -I planning/tools/check_trust_model.py` to check the "
              "[source](../../registries/trust_model.toml), dependency pins and both guides.", ""]
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--render", action="store_true", help="print the checked guide for review")
    args = parser.parse_args()
    start = monotonic()
    files = {Path(statements.__file__).resolve()}
    stats = {}

    @cache
    def read(name):
        path = ROOT / name
        files.add(path)
        return path.read_bytes().decode("utf-8")

    try:
        data = tomllib.loads(read(statements.REGISTRY.relative_to(ROOT).as_posix()))
        statements.validate(data, read)
        model = tomllib.loads(read(REGISTRY.relative_to(ROOT).as_posix()))
        classes = statements.evidence_classes(data, model, read)
        require(read(statements.GUIDE.relative_to(ROOT).as_posix()) == statements.render(data, classes),
                "stale STATEMENTS.md")
        stats = validate(model, data, read)
        guide = render(model, data)
        if not args.render:
            require(read(GUIDE.relative_to(ROOT).as_posix()) == guide, "stale TRUST_MODEL.md, review --render")
        status = 0
    except (ValueError, OSError, KeyError, TypeError, AttributeError, CalledProcessError, TimeoutExpired) as error:
        print(error, file=sys.stderr)
        status = 1
    record_check(__file__, "FW-56.02", "trust-model", start, status, files, arguments=sys.argv[1:],
                 default_log=LOG, plan_bead="BD-050", rendered=args.render, **stats)
    if not status:
        print(guide if args.render else stats, end="" if args.render else "\n")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
