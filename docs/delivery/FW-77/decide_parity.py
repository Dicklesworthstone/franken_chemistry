"""FW-77.02. Write or check the questions that `fchem decide touch` must answer as docs/delivery/FW-73/decision.py does.

The answers come from the unmodified decision.py, which interpolates the published FW-73.01 grid in exact arithmetic.
The two ends of the difference are taken before it rounds them, so the Rust program must agree exactly. Agreement says
that two programs read one grid the same way. It says nothing about the model behind the grid.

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
TABLE = ROOT / "annex/fchem-cli/tests/data/decide_touch_parity.tsv"
sys.path.insert(0, str(FW73))
import decision
from fw73_offline import b3

README = [
    "contact 26.19 113.4 --errors 0.20 2",
    "recharge 27.10 100 --supercooling 4 --supercooling-error 0.10",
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
]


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
            ask += f" --errors {tick(0, 0.8, 2)} {tick(0, 4, 1)}"
        if i % 3 == 0:
            ask += f" --reference-errors {tick(0, 0.5, 2)} {tick(0, 3, 1)}"
        yield ask
    for i in range(100):
        cold = random.uniform(0.6, 7.4) if i % 2 else 0.0
        ask = f"recharge {random.uniform(23.0, 27.0) + cold:.2f} {tick(55, 245, 1)}"
        ask += f" --threshold {random.choice(('0.8', '0.9', '0.95'))}"
        if i % 4:
            ask += f" --errors {tick(0, 0.6, 2)} {tick(0, 4, 1)}"
        if cold:
            ask += f" --supercooling {cold:.2f}"
            if i % 3 == 0:
                ask += f" --supercooling-error {tick(0, 0.6, 2)}"
        yield ask


def shown(value):
    return "none" if value is None else format(F(str(value)).limit_denominator(1000), "")


def answer(ask):
    seen = []
    bounds = decision.Grid.bounds

    def recorded(self, *box):
        seen.append(bounds(self, *box))
        return seen[-1]

    decision.Grid.bounds = recorded
    try:
        args = decision.parse([*ask.split(), "--precision"])
        got = decision.compare(args)
    except ValueError:
        return ["refused", "", "", "", "", ""]
    finally:
        decision.Grid.bounds = bounds
    # The first assessment is the whole box. For contact it reads the reference foam first.
    if args.mode == "recharge":
        (low, high), target = seen[0], F(args.threshold)
        lo, hi = low - target, high - target
    else:
        (lower, upper), (low, high) = seen[:2]
        lo, hi = low - upper, high - lower
    assert got["box_difference"] == [(lo * 10**6 // 1) / 10**6, -(-hi * 10**6 // 1) / 10**6]
    limits = " ".join(f"{axis}:{side}={shown(end['distance'])}@{end['at']}"
                      for axis, sides in sorted(got["one_axis_limits"].items()) for side, end in sides.items())
    single = " ".join(f"{axis}:{row['at_zero']},{shown(row['last_resolving'])},{shown(row['first_unresolved'])}"
                      for axis, row in sorted(got["single_error_limits"].items()))
    return [got["nominal"], got["box"], str(lo), str(hi), limits, single]


def text():
    head = [
        "# Questions for docs/delivery/FW-73/decision.py. Written by docs/delivery/FW-77/decide_parity.py.",
        *(f"# {name} {b3((FW73 / name).read_bytes())}" for name in ("result.json", "scenario.toml", "decision.py")),
        "question\tnominal\tbox\tlow\thigh\tone_axis_limits\tsingle_error_limits",
    ]
    return "\n".join([*head, *("\t".join([ask, *answer(ask)]) for ask in questions())]) + "\n"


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
