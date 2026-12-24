"""Shared input, interval arithmetic and command line for the quiet-muscles measurement readers."""
import argparse
import json
from pathlib import Path
import runpy
import sys

cycle = runpy.run_path(str(Path(__file__).resolve().with_name("cycle.py")))
check, Refused, LIMIT = (cycle[k] for k in ("check", "Refused", "LIMIT"))
ONE = 1_000_000


def decode(raw):
    check(0 < len(raw) <= LIMIT, "record size", "Supply one record up to 4 MiB.", cycle["BUDGET"])
    try:
        return json.loads(raw.decode("utf8"), object_pairs_hook=cycle["unique"])
    except Refused:
        raise
    except (ValueError, RecursionError) as exc:
        raise Refused(cycle["CONVENTION"], "invalid JSON", "Supply one UTF-8 JSON object.") from exc


def interval(value, low=0, high=ONE, *, external=False):
    return (type(value) is list and len(value) == 2 and all(type(x) is int for x in value)
            and low <= value[0] <= value[1] <= high and (not external or value[0] != value[1]))


def intersect(a, b, why):
    lo, hi = max(a[0], b[0]), min(a[1], b[1])
    check(lo <= hi, why, "Check populations, polarity, normalization and simultaneous bounds.", cycle["EXTRACT"])
    return lo, hi


def add(*values):
    return tuple(sum(x[i] for x in values) for i in (0, 1))


def mul(a, b):
    corners = [x*y for x in a for y in b]
    return min(corners), max(corners)


def minus(x, y):
    return x[0]-y[1], x[1]-y[0]


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(cycle["CONVENTION"], message, "Use one file, - for stdin, or an example listed in --help.")


def run_cli(argv, description, choices, example_help, make_example, calculate):
    parser = Arguments(description=description, allow_abbrev=False)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("input", nargs="?", help="one JSON record, or - for stdin")
    group.add_argument("--example", choices=choices, help=example_help)
    parser.add_argument("--show-input", action="store_true", help="print the synthetic example instead of analyzing")
    try:
        args = parser.parse_args(argv)
        if args.example:
            raw = json.dumps(make_example(args.example), ensure_ascii=False, indent=2,
                             allow_nan=False).encode("utf8")+b"\n"
            if args.show_input:
                sys.stdout.buffer.write(raw)
                return 0
        else:
            check(not args.show_input, "only examples can be exported", "Use --example with --show-input.")
            if args.input == "-":
                raw = sys.stdin.buffer.read(LIMIT+1)
            else:
                with Path(args.input).open("rb") as f:
                    raw = f.read(LIMIT+1)
        print(json.dumps(calculate(raw), allow_nan=False, indent=2))
    except Refused as exc:
        print(json.dumps(exc.result), file=sys.stderr)
        return 2
    except (ValueError, TypeError, OSError, KeyError, IndexError, ArithmeticError, ImportError) as exc:
        print(json.dumps(Refused(cycle["CONVENTION"], str(exc), "Check the example or input record.").result),
              file=sys.stderr)
        return 2
    return 0
