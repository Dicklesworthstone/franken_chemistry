"""FW-77.02. Write or check the questions that `fchem decide touch` must answer as docs/delivery/FW-73/decision.py does.

Use the unrounded difference and both ends of the range from decision.compare_exact. The comparison applies its own
numerical allowances. Agreement checks whether two programs read one table the same way. It says nothing about the
model behind the table.

    python3 -IB docs/delivery/FW-77/decide_parity.py          # compare with the committed file
    python3 -IB docs/delivery/FW-77/decide_parity.py --write  # replace it
"""
import argparse
import sys
from fractions import Fraction as F
from pathlib import Path
from random import Random

ROOT = Path(__file__).resolve().parents[3]
FW73 = ROOT / "docs/delivery/FW-73"
GRID = ROOT / "docs/delivery/FW-77/touch_grid.json"
TABLE = ROOT / "annex/fchem-cli/tests/data/decide_touch_parity.tsv"
sys.path.insert(0, str(FW73))
import decision
from fw73_offline import b3

# Where decision.py keeps the error of each input: an argument, and a place in it if it holds two.
ERRORS = {"melting_K": ("errors", 0), "fusion_J_g": ("errors", 1), "supercooling_K": ("supercooling_error", None),
          "reference_melting_K": ("reference_errors", 0), "reference_fusion_J_g": ("reference_errors", 1)}

README = [
    "contact 26.19 113.4 --errors 0.20 2",
    "recharge 27.10 100 --errors 0 0 --supercooling 4 --supercooling-error 0.10",
]
EDGES = [
    # The reference foam against itself, a grid corner, and boxes that touch or pass the end of the grid.
    "contact 25.69 103.4",
    "contact 25.69 103.4 --errors 0.1 1 --reference-errors 0.1 1",
    "contact 18 50 --seconds 60",
    "contact 38 250 --errors 0 5",
    "contact 17.99 100",
    "contact 26 100 --errors 0.1 60",
    "recharge 28 250",
    "recharge 28.01 100",
    "recharge 32.6 100 --supercooling 8",
    "recharge 32.7 100 --supercooling 8",
    "recharge 27 100 --supercooling 8.1",
    "recharge 27 100 --supercooling 1 --supercooling-error 1.5",
    "contact 26 100 --errors -0.1 0",
    # On the FW-73.01 grid the first of these was settled the wrong way.
    "contact 23.5 88 --errors 0.1 1",
    "contact 23.315 90 --errors 0.05 1",
    # Errors that are not whole search steps.
    "contact 26.19 113.4 --errors 0.145 2",
    "contact 26.19 113.4 --errors 0.205 2.05 --reference-errors 0.033 0.55",
    "recharge 24.1 100 --errors 0.033 1.55 --supercooling 1 --supercooling-error 0.125",
    # An error that cannot change the range: overnight the melting point does not matter in the middle of the table.
    "contact 27 104 --errors 0.2 2 --seconds 28800",
    # The last melting point with a fully liquid start.
    "recharge 32.685 100 --supercooling 8",
    "recharge 32.686 100 --supercooling 8",
]


def stated(ask):
    """The question with a zero for each value that decision.py takes as zero. `fchem` asks for a value that is not there."""
    needed = {"--errors": "0 0"} | ({"--supercooling": "0", "--supercooling-error": "0"} if ask.startswith("recharge") else {})
    return " ".join([ask, *(f"{flag} {zeros}" for flag, zeros in needed.items() if flag not in ask.split())])


def questions():
    """The documented and edge cases, then 100 seeded questions of each kind near the values a study would report."""
    yield from README
    yield from EDGES
    random = Random(7702)

    def tick(low, high, places):
        return f"{random.uniform(low, high):.{places}f}"

    for i in range(100):
        ask = f"contact {tick(19, 37, 2)} {tick(55, 245, 1)} --seconds {random.choice(('60', '1800', '28800'))}"
        if i % 4:
            ask += f" --errors {tick(0, 0.8, 2 + i % 2)} {tick(0, 4, 1 + i % 2)}"
        if i % 3 == 0:
            ask += f" --reference-errors {tick(0, 0.5, 2)} {tick(0, 3, 1)}"
        yield ask
    for i in range(100):
        cold = random.uniform(0.6, 7.4) if i % 2 else 0.0
        # The recharged share passes the three targets between 0.8 and 1.5 K above the room.
        ask = f"recharge {random.uniform(22.5, 24.0) + cold:.2f} {tick(55, 245, 1)}"
        ask += f" --threshold {random.choice(('0.8', '0.9', '0.95'))}"
        if i % 4:
            ask += f" --errors {tick(0, 0.3, 2 + i % 2)} {tick(0, 4, 1 + i % 2)}"
        if cold:
            ask += f" --supercooling {cold:.2f}"
            if i % 3 == 0:
                ask += f" --supercooling-error {tick(0, 0.6, 2)}"
        yield ask

    # At a 0.01 K error the widened lower limit touches the target or clears it by
    # 0.00000000038. Check both cases again in the 0.02 K precision search.
    yield "recharge 23.07352 62 --errors 0.01 0"
    yield "recharge 23.28 156.828 --threshold 0.95 --errors 0.01 0"
    yield "recharge 23.073520001 62 --errors 0.02 0"
    yield "recharge 23.07352 62 --errors 0.02 0"


def shown(value):
    return "none" if value is None else format(F(str(value)).limit_denominator(1000), "")


def without(args, names):
    """The same question with some errors at zero."""
    changed = argparse.Namespace(**vars(args))
    for name, place in (ERRORS[n] for n in names):
        if place is None:
            setattr(changed, name, F(0))
        elif hasattr(changed, name):
            setattr(changed, name, [F(0) if i == place else v for i, v in enumerate(getattr(changed, name))])
    return changed


def answer(ask):
    try:
        args = decision.parse([*ask.split(), "--precision"])
        got, center, lo, hi = decision.compare_exact(args)
    except ValueError:
        return ["refused", "", "", "", "", "", ""]
    verdict = "Satisfied" if lo > 0 else "Violated" if hi < 0 else "Indeterminate"
    if got["verdict"] != verdict:
        raise ValueError(f"{ask}: verdict disagrees with the exact range")
    limits = " ".join(f"{axis}:{side}={shown(end['distance'])}@{end['at']}"
                      for axis, sides in sorted(got["one_axis_limits"].items()) for side, end in sides.items())
    single = " ".join(f"{axis}:{row['at_zero']},{shown(row['last_resolving'])},{shown(row['first_unresolved'])},"
                      f"{'matters' if decision.compare_exact(without(args, [axis]))[2:] != (lo, hi) else 'idle'}"
                      for axis, row in sorted(got["single_error_limits"].items()))
    return [got["nominal"], got["box"], str(center), str(lo), str(hi), limits, single]


def text():
    head = [
        "# Questions for docs/delivery/FW-73/decision.py. Written by docs/delivery/FW-77/decide_parity.py.",
        *(f"# {path.name} {b3(path.read_bytes())}" for path in (GRID, FW73 / "scenario.toml", FW73 / "decision.py")),
        "question\tnominal\tbox\tcenter\tlow\thigh\tone_axis_limits\tsingle_error_limits",
    ]
    return "\n".join([*head, *("\t".join([ask, *answer(ask)]) for ask in map(stated, questions()))]) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--write", action="store_true", help="replace the committed table")
    fresh = text()
    if parser.parse_args().write:
        TABLE.write_text(fresh, encoding="utf-8")
    same = TABLE.is_file() and TABLE.read_text(encoding="utf-8") == fresh
    rows = [line.split("\t") for line in fresh.splitlines() if line.startswith(("contact", "recharge"))]
    boxes = {box: sum(row[2] == box for row in rows if row[1] != "refused") for box in sorted({r[2] for r in rows if r[2]})}
    refused = sum(row[1] == "refused" for row in rows)
    print(f"{'MATCH' if same else 'DIFFERENT'}: {len(rows)} questions, {refused} refused, {boxes}, {len(fresh)} bytes")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
