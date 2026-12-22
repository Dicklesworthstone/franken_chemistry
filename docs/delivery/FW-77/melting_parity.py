"""FW-77.01. Write or check the cases that the Rust melting screen must reproduce.

The answers come from the unmodified FW-73.02 comparator, docs/delivery/FW-73/neighbour.py. Every temperature here is
synthetic, because the measured references have no recorded permission for this use. Agreement says that two programs
apply the same rule. It says nothing about the accuracy of the rule.

    python3 -IB docs/delivery/FW-77/melting_parity.py          # compare with the committed file
    python3 -IB docs/delivery/FW-77/melting_parity.py --write  # replace it
"""
import argparse
import sys
from itertools import combinations
from pathlib import Path
from random import Random

ROOT = Path(__file__).resolve().parents[3]
FW73 = ROOT / "docs/delivery/FW-73"
TABLE = ROOT / "annex/fchem-rung-meso/tests/data/melting_neighbour_parity.tsv"
sys.path.insert(0, str(FW73))
import neighbour as study
from fw73_offline import b3
from thermal_estimates import DomainError

CARBONS = range(6, 25)


def answer(call):
    try:
        got = call()
    except DomainError:
        return "refused", "", "", ""
    low, high = got["reference_stress_K"]
    used = ",".join(str(n) for n in got["reference_carbons"])
    return used, repr(got["tm_K"]), repr(low), repr(high)


def temperatures(kind):
    """Three synthetic series: straight, saturating, and saturating with scatter."""
    random = Random(7701)
    table = {}
    for family in study.SUFFIXES:
        for n in CARBONS:
            if kind == "line":
                table[family, n] = 245.0 + 3 * n
            else:
                smooth = 414.3 - 1700 / (n + 5) - {"acid": 0, "alcohol": 12, "alkane": 25}[family]
                table[family, n] = round(smooth + (random.uniform(-2, 2) if kind == "scatter" else 0), 2)
    return table


def rows():
    rule, exposed = study.records()
    # Every one- and two-reference question about every chain. Only the accepted ones are written. The Rust test asks
    # all of them and expects a refusal wherever this file has no row.
    line = temperatures("line")
    for family, suffix in study.SUFFIXES.items():
        for n in CARBONS:
            for size in (1, 2):
                for picked in combinations(CARBONS, size):
                    given = {"C" * i + suffix: line[family, i] for i in picked}
                    got = answer(lambda: study.predict("C" * n + suffix, given, exploratory=True))
                    if got[0] != "refused":
                        yield "explicit", "line", "C" * n + suffix, ",".join(map(str, picked)), *got
    # Every recorded structure, with the reference carbons of the frozen panels as the library.
    polar, alkane = (rule["panels"][name]["references"] for name in ("even_bradley", "alkane_bradley"))
    for kind in ("line", "curve", "scatter"):
        table = temperatures(kind)
        for smiles in sorted(exposed, key=lambda s: (len(s), s)):
            family = next((f for f, suffix in study.SUFFIXES.items()
                           if smiles == "C" * smiles.removesuffix(suffix).count("C") + suffix), None)
            carbons = sorted({*polar, *alkane}) if family != "alkane" else alkane
            library = {"C" * i + study.SUFFIXES[family]: table[family, i] for i in carbons} if family else {}
            listed = ",".join(f"{i}={table[family, i]}" for i in carbons) if family else ""
            for exploratory in (False, True):
                got = answer(lambda: study.compare(smiles, library, exploratory=exploratory))
                yield f"library-{'exploratory' if exploratory else 'default'}", kind, smiles, listed, *got


def text():
    head = [
        "# Synthetic cases for the FW-73.02 melting comparator. Written by docs/delivery/FW-77/melting_parity.py.",
        *(f"# {name} {b3((FW73 / name).read_bytes())}" for name in ("neighbour_rule.toml", "exposed_structures.tsv")),
        "mode\ttemperatures\ttarget\treferences\tused\ttm_K\tlow_K\thigh_K",
    ]
    return "\n".join([*head, *("\t".join(row) for row in rows())]) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--write", action="store_true", help="replace the committed table")
    fresh = text()
    if parser.parse_args().write:
        TABLE.write_text(fresh, encoding="utf-8")
    same = TABLE.is_file() and TABLE.read_text(encoding="utf-8") == fresh
    accepted = sum(line.startswith("explicit") for line in fresh.splitlines())
    recorded = sum(line.startswith("library") for line in fresh.splitlines())
    print(f"{'MATCH' if same else 'DIFFERENT'}: {accepted} explicit answers, {recorded} library questions, {len(fresh)} bytes")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
