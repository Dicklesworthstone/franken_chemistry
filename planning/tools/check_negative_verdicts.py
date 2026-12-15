"""Check the FW-57.05 refusal inventory and its cited decision paths."""
import json
import os
from pathlib import Path
import re
import sys
from time import monotonic

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

PLAN = ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
GUIDE = ROOT / "docs/rigor/NEGATIVE_VERDICTS.md"
BEADS = ROOT / ".beads/issues.jsonl"
LOG = ROOT / "docs/delivery/FW-57/log.jsonl"
CODE = r"FCHEM-(?:[A-Z0-9]+-)+[A-Z0-9]+"
REFUSAL = re.compile(r"(?<![A-Z0-9-])" + CODE + r"(?![A-Z0-9-])")


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def insert(index, key, value):
    require(key not in index, f"duplicate entry {key}")
    index[key] = value


def catalogue(text):
    """Expand §29.6 without treating the repair prose or Appendix K as emitters."""
    start = "### 29.6 Refusal catalogue"
    end = "### 29.7 "
    require(text.count(start) == 1 and end in text.partition(start)[2], "missing §29.6 boundaries")
    codes, aliases = {}, {}
    for line in text.partition(start)[2].partition(end)[0].splitlines():
        if not line.startswith("|") or "FCHEM-" not in line:
            continue
        cells = [v.strip() for v in line.strip().strip("|").split("|")]
        if cells[0].startswith("FCHEM-REF-nnn "):
            continue
        if len(cells) == 3 and cells[1].startswith("FCHEM-"):
            require(re.fullmatch(CODE, cells[0]), f"invalid alias {cells[0]}")
            insert(aliases, cells[0], cells[1])
            continue
        require(len(cells) in (3, 4), f"bad catalogue row {line}")
        area = None
        for part in cells[0 if len(cells) == 3 else 3].split("·"):
            m = re.fullmatch(r"(FCHEM-[A-Z0-9]+)?(-[A-Z0-9-]+)(?: \[(\d{3})\])?", part.strip().split(" (", 1)[0])
            require(m and (m[1] or area), f"bad catalogue entry {part}")
            area = m[1] or area
            code = area + m[2]
            require(re.fullmatch(CODE, code), f"invalid code {code}")
            insert(codes, code, area)
            if m[3]:
                insert(aliases, "FCHEM-REF-" + m[3], code)
    require(codes and aliases and not codes.keys() & aliases.keys(), "empty register or alias collision")
    for name, target in aliases.items():
        require(target in codes, f"{name} has unknown target {target}")
    return set(codes), aliases


def rust_codes(text):
    # Include raw strings, codes embedded in messages, and documented spellings.
    # An occurrence is not evidence that the code is emitted at runtime.
    return set(REFUSAL.findall(text))


def sources(files):
    crates, probes = set(), set()
    for folder, result in (("crates", crates), ("probes", probes)):
        for current, dirs, names in os.walk(ROOT / folder):
            dirs[:] = [d for d in dirs if d not in ("target", ".git", ".deps", "node_modules")]
            directory = Path(current)
            if not {"src", "examples"}.intersection(directory.relative_to(ROOT).parts):
                continue
            for name in names:
                if not name.endswith(".rs"):
                    continue
                path = directory / name
                files.add(path)
                result.update(rust_codes(path.read_text()))
        require(result, f"no Rust refusal codes found under {folder}")
    return crates, probes


def same_keys(label, expected, actual):
    missing = sorted(set(expected) - set(actual))
    stale = sorted(set(actual) - set(expected))
    require(not missing and not stale, f"{label}: missing {missing}, stale {stale}")


def audit(plan, guide, crates, probes, issues, files):
    codes, aliases = catalogue(plan)
    unknown = crates - codes - aliases.keys()
    require(not unknown, f"unregistered crate refusal {sorted(unknown)}")
    tables = {title: {} for title in ("Catalogue", "Aliases", "Probe-only", "Decisions")}
    section = None
    for number, line in enumerate(guide.splitlines(), 1):
        if line.startswith("## "):
            section = line[3:]
        if section is None or not line.startswith("|") or line.startswith(("| Class |", "|---")):
            continue
        cells = [v.strip() for v in line.strip().strip("|").split("|")]
        require(section in tables and len(cells) == 3 and all(cells), f"malformed guide row {number}")
        kind, names, detail = cells
        if section == "Aliases":
            require(kind == "=", f"bad alias row {number}")
            insert(tables[section], names, detail)
            continue
        require(kind in ("a", "b", "c", "d"), f"invalid class at row {number}")
        if kind == "d":
            links = re.findall(r"\bfc-[a-z0-9.-]*[a-z0-9]\b", detail)
            require(links and set(links) <= issues, f"missing issue for unresolved search at row {number}")
        for name in names.split():
            if section == "Decisions":
                filename, _, symbol = name.partition("#")
                path = ROOT / filename
                require(filename.startswith(("crates/", "probes/", "docs/delivery/BD-554/"))
                        and path.resolve().is_relative_to(ROOT) and path.is_file()
                        and re.fullmatch(r"\w+", symbol), f"bad decision reference {name}")
                files.add(path)
                require(re.search(r"\b(?:fn|def) " + symbol + r"\b", path.read_text()), f"missing {name}")
            insert(tables[section], name, kind)
    same_keys("catalogue", codes, tables["Catalogue"])
    same_keys("aliases", aliases, tables["Aliases"])
    for name, target in aliases.items():
        require(tables["Aliases"][name] == target, f"wrong alias target for {name}")
    same_keys("probe-only", probes - codes - aliases.keys(), tables["Probe-only"])
    require(tables["Decisions"], "empty decision inventory")
    return tables


def main():
    start = monotonic()
    files = {PLAN, GUIDE, BEADS}
    counts = {}
    status = 1
    try:
        crates, probes = sources(files)
        counts.update(crate_codes=len(crates), probe_codes=len(probes))
        issues = {json.loads(line)["id"] for line in BEADS.read_text().splitlines() if line.strip()}
        tables = audit(PLAN.read_text(), GUIDE.read_text(), crates, probes, issues, files)
        for title, rows in tables.items():
            counts[title.lower().replace("-", "_")] = len(rows)
            for key, value in sorted(rows.items()):
                print(title, key, value)
        counts["search_gaps"] = list(tables["Decisions"].values()).count("d")
        print("FW-57.05", counts)
        status = 0
    except (OSError, ValueError, KeyError) as exc:
        print(f"FW-57.05: {exc}", file=sys.stderr)
    finally:
        record_check(__file__, "FW-57.05", "negative-verdicts", start, status, files,
                     default_log=LOG, plan_bead="BD-001", **counts)
    return status


if __name__ == "__main__":
    raise SystemExit(main())
