"""Replay pinned OpenSMILES examples without redistributing the external source (FW-66.02)."""
import argparse
import json
import re
import subprocess
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass, replace
from hashlib import sha256
from pathlib import Path
from time import monotonic

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

GUIDE = ROOT / "docs/rigor/STANDARDS.md"
DRIVER = ROOT / "web/src/opensmiles.ts"
MODULE = ROOT / "web/wasm/pkg/engine.wasm"
SPEC = "opensmiles.asciidoc"
AROM = "dy_arom_examples.smi"
# opensmiles/OpenSMILES 9240a2887158699503605bc838e1de9a9f7883f4
PIN = {SPEC: "00f0423da612de913770133aa13e456d0cebc562dd50166534a8a7f9a834bd21",
       AROM: "b2cc873266fe83eb4ca2db584ce3b54e88ce2329bc033e1fba1eb18f238a6434"}
SYNTAX = "FCHEM-IO-SMILES-SYNTAX"
VALENCE = "FCHEM-IO-SMILES-VALENCE"
STEREO = "FCHEM-IO-SMILES-STEREO-AMBIG"


@dataclass(frozen=True)
class Case:
    clause: str
    location: str
    text: str
    expected: str | None  # atomic-number formula, None for a site, or the one permitted refusal
    group: str = ""       # same group must share identity, distinct groups must not
    specified: int = 0
    unspecified: int | None = None


def examples(source, aromatic):
    """One-based source line and field. Never infer the intended answer from a reader result."""
    cases = []
    lines = source.splitlines()

    def add(clause, expected, locations, group="", specified=0, unspecified=None):
        for location in locations.split():
            line, _, field = location.partition(".")
            tokens = re.findall(r"\x60([^\x60]+)\x60", lines[int(line) - 1])
            if line == "663":
                tokens = re.findall(r"\+([^\s+]+)\+", lines[662])
            cases.append(Case(clause, location, tokens[int(field or 1) - 1], expected, group, specified, unspecified))

    # The MON row in fchem-molgraph permits neutral helium at valence zero only.
    add("atoms", VALENCE, "184 185 197.2 198 198.2 198.3")
    add("atoms", "He", "186", "helium", unspecified=0)
    add("atoms", None, "187", "site")
    add("atoms", "H4C", "208 317 679 680 681 704 705", "methane")
    add("atoms", "HCl", "209 210 319", "hydrogen-chloride")
    add("atoms", "H3N", "318", "ammonia")
    add("hydrogen", SYNTAX, "213")
    add("hydrogen", "H2", "215 693", "dihydrogen")
    add("hydrogen", "H+", "692", "proton")
    add("hydrogen", "H5[2]HC2", "706", "ethane-d1")
    add("charge", "Cl-", "237", "chloride")
    add("charge", "HO-", "238 239", "hydroxide")
    add("charge", "Cu+2", "240 241", "copper-ii")
    add("isotopes", "H4[13]C", "255", "carbon-13-methane")
    add("isotopes", "[2]H+", "256", "deuteron")
    add("isotopes", VALENCE, "257 260 261 261.2 264.2 267 695 695.2")
    add("isotopes", SYNTAX, "264")
    add("wildcard", None, "335", "phenol-site")
    add("atom-class", SYNTAX, "363 367 368")
    add("bonds", "H6C2", "381 405 405.2 758 758.2", "ethane")
    add("bonds", "H6C2O", "382 406 406.2", "ethanol")
    add("bonds", "H11C4N", "383 384", "butanamine")
    add("bonds", "H4C2", "392", "ethene")
    add("bonds", "HCN", "393", "hydrogen-cyanide")
    add("bonds", "H6C4", "394", "butyne")
    add("bonds", "H6C3O", "395", "propanal")
    add("bonds", VALENCE, "396")
    add("bonds", "H8C4", "407 407.2", "butene")
    add("branches", "H8C3", "421 759 759.2", "propane")
    add("branches", SYNTAX, "421.2")
    add("branches", "H14C6O", "426", "ethylbutanol")
    add("branches", "H14C7O", "434", "dimethylpentanone")
    add("branches", "H26C12O", "435", "branched-alcohol")
    add("branches", "H2O3S2", "436", "thiosulfuric-acid")
    add("branches", "H46C22", "445", "docosane")
    add("rings", "H12C6", "462 494 497.2 503 504 504.2", "cyclohexane")
    add("rings", "H17C9N", "463", "perhydroisoquinoline")
    add("rings", "H10C6", "473 474 475", "cyclohexene")
    add("rings", SYNTAX, "476 479 522 523 524")
    add("rings", "H22C12", "488 489", "bicyclohexyl")
    add("rings", "H20C11", "513", "spiro")
    add("aromatic", "H6C6", "562 563", "benzene")
    add("aromatic", "H10C9", "564 565", "indane")
    add("aromatic", "H4C4O", "566 567", "furan")
    add("aromatic", "H4C4", "568 569", "cyclobutadiene")
    add("aromatic", "H10C12", "663", "biphenyl")
    add("aromatic", VALENCE, "667")
    add("aromatic", "H10C6", "667.2", "hexadiene")
    add("components", "NaCl", "720", "salt")
    add("components", "H13C8NO2", "721 731 732", "phenol-ethanolamine")
    add("components", "H8N2O3S2", "722", "ammonium-thiosulfate")
    add("components", SYNTAX, "743")
    add("components", "H3C6Cl2Br", "760", "trihalobenzene")
    add("tetrahedral", "H6C2NOBr", "795 797 814 814.2 815 815.2 816 816.2 817 817.2 818 818.2", "tetra", 1)
    add("tetrahedral", "H9C6FClBr", "828 828.2", "ring-stereo", 1)
    add("tetrahedral", "H7C2NO", "839", "implicit-h", 1)
    add("alkene", "H2C2F2", "852 853 867 868", "trans", 1)
    add("alkene", "H2C2F2", "854 855 869 870", "cis", 1)
    add("alkene", "H2C2FBr", "859", "fluorobromo", 1)
    add("alkene", STEREO, "885")
    add("alkene", "H6C4F2", "895", "difluorobutene", 1)
    add("extended-stereo", STEREO, "904 905 918 961 1086 1086.2")
    add("extended-stereo", SYNTAX, "1000 1000.2 1001 1001.2 1002 1002.2 1087 1087.2 1088 1088.2 1089 1089.2")
    add("partial", "H9C6F", "1116", "two-specified", 2, 0)
    add("partial", "H9C6F", "1117", "one-specified", 1, 1)
    add("partial", "H8C5NCl3", "1118", "two-centers", 2, 1)

    # Stylistic comparisons are not automatically equivalences. In particular 1286
    # compares a fused system with a spiro system containing one more carbon.
    add("writing", "H6C2O", "1208 1209 1210 1211 1212 1336 1336.2 1337", "ethanol")
    add("writing", "H6C2", "1258 1258.2 1272 1272.2 1299 1299.2", "ethane")
    add("writing", "H3C-", "1259 1259.2 1261 1263 1263.2", "methyl-anion")
    add("writing", "H10C3[13]C", "1260 1260.2", "isobutane-13")
    add("writing", SYNTAX, "1261.2 1262.2")
    add("writing", "H4C2ClBr", "1262", "haloethane", 1)
    add("writing", "H6C6", "1273 1273.2 1310 1310.2", "benzene")
    add("writing", "H10C12", "1274 1274.2", "biphenyl")
    add("writing", "H14C11", "1283 1283.2 1284 1284.2", "cyclopentylbenzene")
    add("writing", "H12C7", "1285 1285.2", "methylcyclohexene")
    add("writing", "H18C10", "1286", "decalin")
    add("writing", "H20C11", "1286.2", "spiro")
    add("writing", "H12C6", "1287 1287.2", "cyclohexane")
    add("writing", "H8C7O", "1296 1296.2", "benzyl-alcohol")
    add("writing", "H20C9", "1297 1297.2", "methyloctane")
    add("writing", "H8C3O", "1298 1298.2", "propanol")
    add("writing", "H4C2Br2", "1319 1319.2", "dibromoethane")
    add("writing", "HC2F3", "1320 1320.2", "trifluoroethene")
    add("writing", "H6C6O", "1338 1338.2 1339 1340", "phenol")

    # Both columns of the optional error recovery table. We require strict parsing
    # of the left column, never the proposed repair of malformed input.
    add("extensions", SYNTAX, "1409 1409.3 1410 1411 1412 1413 1414 1415 1415.3 1418 1420 1421")
    add("extensions", "H6C2O", "1409.2 1410.2 1413.2 1414.2", "ethanol")
    add("extensions", "H11C5N", "1411.2", "piperidine")
    add("extensions", "NaCl", "1412.2", "salt")
    add("extensions", "H9C5ONa", "1412.3", "sodium-cyclopentoxide")
    add("extensions", "H10C4", "1415.2", "butane")
    add("extensions", "H12C6", "1415.4", "cyclohexane")
    add("extensions", "H6C3", "1416 1416.2 1423.2", "propene")
    add("extensions", "H8C4", "1417 1417.2 1418.2", "butene")
    add("extensions", STEREO, "1419")
    add("extensions", "H7C4F", "1419.2", "fluorobutene")
    add("extensions", "H3[2]HC", "1420.2", "methane-d1")
    add("extensions", "H3[3]HC", "1421.2", "methane-t1")
    add("extensions", VALENCE, "1422 1423")
    add("extensions", "H10C6", "1422.2", "hexadiene")

    # The supplementary file gives atom environments, not whole-molecule
    # aromaticity verdicts. Check composition, connections and canonical replay.
    formulas = [
        "H6B3N3", "B3N3", "H5C5-", "H5C5NO", "H7C7+", "H5C6-", "H6C6", "H12C12", "H5C6+",
        "H4C4N-", "H5C4N", "H5C5N", "H5C5NO", "H5C5NO", "H4C4P-", "H5C4P", "H5C5P",
        "H5C5OP", "H5C5OP", "H5C4As", VALENCE, "H5C5As", "H4C4O", "H5C5O+",
        "H4C4S", "H5C5S+", "H4C4OS", "H4C4OS", "H4C4Se", VALENCE, "H4C4OSe", VALENCE,
    ]
    rows = [(i, line.split()[0]) for i, line in enumerate(aromatic.splitlines(), 1) if line.strip()]
    for (i, text), expected in zip(rows, formulas, strict=True):
        cases.append(Case("supplement", f"arom:{i}", text, expected))
    if len(cases) != 273 or len({case.location for case in cases}) != len(cases):
        raise ValueError("missing or duplicate example")
    return cases


def pinned_text(name, data):
    if sha256(data).hexdigest() != PIN[name]:
        raise ValueError(f"wrong source edition or bytes for {name}")
    return data.decode()


def digest(data):
    return "b3:" + subprocess.check_output(
        ["b3sum", "--num-threads", "1", "--no-names"], input=data, timeout=5).decode().strip()


def load_examples(directory, external):
    sources = {}
    for name in PIN:
        data = (directory / name).read_bytes()
        external[name] = digest(data)
        sources[name] = pinned_text(name, data)
    return examples(sources[SPEC], sources[AROM])


def select_module(candidate, expected):
    if (candidate is None) != (expected is None):
        raise ValueError("--candidate and --sha256 must be supplied together")
    path = MODULE if candidate is None else candidate.resolve()
    data = path.read_bytes()
    actual = sha256(data).hexdigest()
    if expected is not None and expected != actual:
        raise ValueError("candidate SHA-256 mismatch")
    return path, actual, data


def read(cases, path, expected):
    # Bun validates the bytes again before instantiation in case a build reused the path.
    result = subprocess.run(["bun", str(DRIVER), str(path), expected],
                            input=json.dumps([c.text for c in cases]), text=True,
                            stdout=subprocess.PIPE, cwd=ROOT, check=True, timeout=40)
    answers = json.loads(result.stdout)
    if answers.pop("sha256") != expected or set(answers) != {"browser", "raw"}:
        raise ValueError("unexpected module or missing output")
    return answers


def topology(text, answer):
    """Recover only the worked examples' literal connections, without a valence or aromaticity model.

    The bridge lists atoms in input order after plain H folding. Compare every endpoint
    and the specified bond orders outside delocalized systems. Never accept a token gap.
    """
    tokens = re.findall(r"\[[^]]+\]|Br|Cl|%[0-9]{2}|\S", text)
    if "".join(tokens) != text:
        raise ValueError("unread example bytes")
    atoms, stack, closures, edges = [], [], {}, []
    aromatic, counted = set(), {}
    at = bond = None
    for token in tokens:
        if token == "(":
            stack.append(at)
        elif token == ")":
            at = stack.pop()
        elif token == ".":
            at = None
        elif token in ("=", "#", "-", "/", "\\", ":"):
            bond = {"=": 2, "#": 3, ":": None}.get(token, 1)
        elif token[0] in "%0123456789":
            label = int(token.lstrip("%"))
            if label in closures:
                start, order = closures.pop(label)
                edges.append((start, at, bond or order))
            else:
                closures[label] = at, bond
            bond = None
        else:
            atom = re.fullmatch(r"(\d*)([A-Z][a-z]?|[bcnops]|\*)(?:@@?)?(H\d?)?([+-]\d*|\+\+|--)?",
                                token.strip("[]"))
            if not atom:
                raise ValueError("unhandled example atom")
            isotope, symbol, h_count, sign = atom.groups()
            if symbol.islower():
                aromatic.add(len(atoms))
            if token.startswith("["):
                counted[len(atoms)] = int(h_count[1:] or "1") if h_count else 0
            charge = 0 if not sign else (1 if sign[0] == "+" else -1) * (
                int(sign[1:]) if sign[1:].isdigit() else len(sign))
            if at is not None:
                edges.append((at, len(atoms), bond))
            at, bond = len(atoms), None
            atoms.append((symbol.capitalize(), int(isotope) if isotope else None, charge))
    if closures or stack or bond is not None:
        raise ValueError("incomplete example structure")
    folded = {i for a, b, _ in edges for i, j in [(a, b), (b, a)]
              if atoms[i] == ("H", None, 0) and atoms[j][0] != "H"}
    index = {old: new for new, old in enumerate(i for i in range(len(atoms)) if i not in folded)}
    if [atoms[i] for i in index] != [(a["el"], a["iso"], a["q"]) for a in answer["atoms"]]:
        return "element, isotope or formal charge differs"
    extra = Counter(j for a, b, _ in edges for i, j in [(a, b), (b, a)] if i in folded)
    if any(answer["atoms"][index[i]]["h"] != counted[i] + extra[i] for i in counted if i in index):
        return "bracket hydrogen count differs"
    wanted = {tuple(sorted((index[a], index[b]))): order or (None if {a, b} <= aromatic else 1)
              for a, b, order in edges
              if a in index and b in index}
    actual = answer["bonds"]
    if len(wanted) != len(actual) or set(wanted) != {tuple(sorted((b["a"], b["b"]))) for b in actual}:
        return "connectivity differs"
    for edge in actual:
        order = wanted[tuple(sorted((edge["a"], edge["b"])))]
        if order is not None and edge["o"] != order and not (edge["aromatic"] and {order, edge["o"]} == {1, 2}):
            return "bond order differs"
    return None


def score(cases, readings):
    if not cases:
        raise ValueError("no examples")
    counts = defaultdict(Counter)
    groups, identities, failures = {}, {}, {}
    for case, answer in zip(cases, readings, strict=True):
        result = counts[case.clause]
        error = None
        if case.expected in (SYNTAX, STEREO, VALENCE):
            if answer.get("code") == case.expected and "id" not in answer:
                result["refused"] += 1
                continue
            error = f"expected {case.expected}, got {answer.get('code', 'an identity')}"
        elif "code" in answer:
            error = f"unexpected refusal {answer['code']}"
        elif not answer.get("stable") or not answer.get("id"):
            error = "canonical replay or identity failed"
        elif "formula" not in answer or answer["formula"] != case.expected:
            error = f"expected {case.expected}, got {answer.get('formula')}"
        elif answer.get("specified") != case.specified:
            error = f"expected {case.specified} specified stereo assignments, got {answer.get('specified')}"
        elif case.unspecified is not None and answer.get("unspecified") != case.unspecified:
            error = "unstated stereo assignment count differs"
        else:
            error = topology(case.text, answer)
        if error is None and case.group:
            identity = answer["id"]
            if groups.setdefault(case.group, identity) != identity:
                error = f"different identities for {case.group}"
            elif identities.setdefault(identity, case.group) != case.group:
                error = f"identity shared between {case.group} and {identities[identity]}"
        if error:
            result["failed"] += 1
            failures[case.location] = error
        else:
            result["passed"] += 1
    return dict(counts), failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True, help="directory holding both pinned files")
    parser.add_argument("--candidate", type=Path, help="check this module instead of the installed one")
    parser.add_argument("--sha256", help="required SHA-256 for --candidate")
    parser.add_argument("--no-log", action="store_true")
    args = parser.parse_args()
    start, status = monotonic(), 1
    external, reports = {}, {}
    files = [GUIDE, DRIVER, ROOT / "web/src/figures/engine.ts"]
    actual = None
    try:
        path, actual, data = select_module(args.candidate, args.sha256)
        if args.candidate is None:
            files.append(MODULE)
        else:
            external["candidate"] = digest(data)
        print("Checking", "installed" if args.candidate is None else "candidate", actual)
        row = next(line for line in GUIDE.read_text().splitlines() if line.startswith("| OpenSMILES |"))
        if any(code not in row for code in (SYNTAX, STEREO, VALENCE)):
            raise ValueError("undeclared refusal in the OpenSMILES comparison")
        cases = load_examples(args.source, external)
        control = next(i for i, case in enumerate(cases) if case.location == "317")
        for mode, readings in read(cases, path, actual).items():
            counts, failures = score(cases, readings)
            planted = replace(cases[control], expected="H3C")
            _, caught = score([planted], [readings[control]])
            if caught.get("317") != "expected H3C, got H4C":
                raise ValueError(f"{mode} failed the planted missing-hydrogen control")
            total = sum(counts.values(), Counter())
            reports[mode] = {"total": total, "by_clause": counts, "failures": failures,
                             "caught_missing_hydrogen": True}
            print(mode, "passed / refused as declared / failed")
            for name, count in [*counts.items(), ("TOTAL", total)]:
                print(f"{name:20} {count['passed']:3} {count['refused']:3} {count['failed']:3}")
            for location, reason in failures.items():
                print(f"FAIL {mode} {location} {reason}")
        status = int(any(report["failures"] for report in reports.values()))
    except (IndexError, KeyError, OSError, StopIteration, ValueError, subprocess.SubprocessError) as error:
        print(f"OpenSMILES comparison incomplete: {error}", file=sys.stderr)
    if not args.no_log:
        record_check(__file__, "FW-66.02", "opensmiles" if args.candidate is None else "opensmiles-candidate",
                     start, status, files, arguments=sys.argv[1:], module_sha256=actual,
                     external_inputs=external, reports=reports,
                     default_log=ROOT / "docs/delivery/FW-66/log.jsonl", plan_bead="BD-001")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
