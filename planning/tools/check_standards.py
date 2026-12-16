"""Check public chemistry format names against the scope and refusal inventory (FW-66.01)."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from time import monotonic

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

README = ROOT / "README.md"
GUIDE = ROOT / "docs/rigor/STANDARDS.md"
PACK = ROOT / "crates/fchem-elements/data/ciaaw-2024.tsv"
REFUSALS = [ROOT / "crates" / name / "src/refusal.rs" for name in
            ("fchem-elements", "fchem-molgraph", "fchem-polymer")]
LIVE = {"OpenSMILES", "SMARTS", "BigSMILES", "PSMILES", "Hill", "CIAAW", "CODATA"}
PLANNED = {"CTfile", "CIF", "XYZ", "OPTIMADE", "SMIRNOFF", "Cantera", "InChI", "SELFIES"}
ALIASES = {"SMILES": "OpenSMILES", "SDF": "CTfile", "V2000": "CTfile", "V3000": "CTfile",
           "extXYZ": "XYZ", "offxml": "SMIRNOFF"}
NAMES = {name.lower(): name for name in LIVE | PLANNED}
NAMES.update({alias.lower(): key for alias, key in ALIASES.items()})


def check(readme, guide):
    available, sep, planned = guide.partition("## Planned or external formats")
    if not sep:
        raise ValueError("missing separation of implemented and planned formats")
    codes = set(re.findall(r'"(FCHEM-[A-Z0-9-]+)"', "\n".join(p.read_text() for p in REFUSALS)))
    rows = {}
    for section, expected in [(available, LIVE), (planned, PLANNED)]:
        for line in section.splitlines():
            if not line.startswith("| ") or line.startswith("| Name |"):
                continue
            cells = [cell.strip() for cell in line.strip("|").split("|")]
            if len(cells) != 4 or not all(cells):
                raise ValueError(f"incomplete inventory row {line}")
            key, edition, scope, limits = cells
            if key in rows or key not in expected:
                raise ValueError(f"duplicate, unregistered or misplaced format {key}")
            if key in LIVE:
                refusals = set(re.findall(r"FCHEM-[A-Z0-9-]+", limits))
                if not refusals or refusals - codes:
                    raise ValueError(f"{key}: missing or unknown live refusal")
            rows[key] = edition
    names = set(re.findall(r"\b[A-Za-z][A-Za-z0-9]*\b", readme))
    public = {NAMES[n.lower()] for n in names if n.lower() in NAMES}
    # Also flag unfamiliar declarations, including standards not yet in the alias map.
    for term in re.findall(r"\b(?:ISO|ASTM) [A-Z]?\d+|\b(?:PDB|mmCIF|MOL2|JCAMP-DX|CML|InChIKey|ThermoML)\b|"
                           r"\b[A-Z][A-Za-z0-9-]*[A-Z][A-Za-z0-9-]*"
                           r"(?= (?:format|standard|parser|notation|schema|reader|writer)\b)", readme):
        public.add(NAMES.get(term.lower(), term))
    missing = (public | LIVE | PLANNED) - rows.keys()
    if missing:
        raise ValueError("missing inventory entry for " + ", ".join(sorted(missing)))
    pack = PACK.read_text()
    for name, source in [("CIAAW", "ciaaw-saw"), ("CODATA", "codata")]:
        years = re.findall(rf"\b{name} (\d{{4}})\b", readme)
        if not years or any(year not in rows[name] or f"source\t{source}-{year}\t" not in pack for year in years):
            raise ValueError(f"{name}: edition disagrees with inventory or pack")
    if "docs/rigor/STANDARDS.md" not in readme or "CTfile import is planned" not in readme:
        raise ValueError("missing inventory link or CTfile scope")
    return len(rows), len(public)


def hill_check(files):
    """Use the installed module for a reproducible, logged run. The installer tests candidates separately."""
    tests = ["web/src/hill-census.test.ts", "web/src/alkane-census.test.ts", "web/src/uses.test.ts"]
    files.extend(ROOT / name for name in tests + [
        "web/src/figures/shared.ts", "web/src/uses.ts", "web/src/census-engine.ts",
        "web/src/figures/engine.ts", "web/wasm/pkg/engine.wasm", "crates/fchem-elements/tests/data/edges.toml",
    ])
    if "FCHEM_CENSUS_WASM" in os.environ or "FCHEM_CENSUS_SHA256" in os.environ:
        raise ValueError("run --hill without a candidate override to check the installed module")
    # Bun omits "(pass)" lines when CLAUDECODE is set, which would fail the count below under an agent.
    env = {k: v for k, v in os.environ.items() if k != "CLAUDECODE"} | {"NO_COLOR": "1"}
    result = subprocess.run(["bun", "test", *tests], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, timeout=45, env=env)
    print(result.stdout, end="")
    census = re.findall(r"^FW-64\.01 census (.+)$", result.stdout, re.M)
    if result.returncode or len(census) != 1 or result.stdout.count("(pass) FW-66.03") != 3:
        raise ValueError("Hill comparison failed or incomplete")
    rows = json.loads(census[0])
    if [r["n"] for r in rows] != list(range(1, 13)) or sum(r["distinct_ids"] for r in rows) != 664:
        raise ValueError("incomplete alkane census")
    elements = len(re.findall(r"^(?:weight|absent)\t", PACK.read_text(), re.M))
    return dict(elements=elements, ordered_pairs=elements**2, skeletons=sum(r["distinct_ids"] for r in rows),
                spellings=sum(r["spellings"] for r in rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--no-log", action="store_true")
    parser.add_argument("--hill", action="store_true", help="also compare the web display with an independent writer")
    args = parser.parse_args()
    start = monotonic()
    rows = names = 0
    files = [README, GUIDE, PACK, *REFUSALS]
    counts = {}
    status = 1
    try:
        rows, names = check(README.read_text(), GUIDE.read_text())
        print(f"{names} public names covered by {rows} inventory entries")
        if args.hill:
            counts = hill_check(files)
            print(counts)
        status = 0
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(error, file=sys.stderr)
    if not args.no_log:
        record_check(__file__, "FW-66.03" if args.hill else "FW-66.01", "standards", start, status, files,
                     arguments=sys.argv[1:],
                     default_log=ROOT / "docs/delivery/FW-66/log.jsonl", plan_bead="BD-001",
                     inventory=rows, public=names, **counts)
    return status


if __name__ == "__main__":
    raise SystemExit(main())
