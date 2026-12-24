"""Bound the minimum signed gap after cutoff in one sampled command. Positive means separated.

Inputs use µs and nm. A speed in mm/s is numerically the same in nm/µs.
The two-sided envelope is sharp for the widened nominal sample intervals
and the stated speed restriction. It makes no assumption of linear motion.
"""
import argparse
from bisect import bisect_left
from fractions import Fraction
import hashlib
import json
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
cycle = runpy.run_path(str(D/"cycle.py"))
check, Refused, LIMIT = (cycle[k] for k in ("check", "Refused", "LIMIT"))
SCHEMA = "quiet.gap.v1"
COLUMNS = ["slot_time_us", "gap_nm"]
META = ("specimen", "state", "protocol", "speed_source", "uncertainty_source")
FIELDS = {"schema", "positive_gap", "columns", *META, "cutoff_us", "slot_us",
          "speed_mm_s", "gap_error_nm", "time_error_us", "samples"}


def example(kind):
    """Read sampled positions only. The event results are deliberately excluded."""
    saved = runpy.run_path(str(D/"replay.py"))["envelope"]("pulse_study.json")
    group = saved["Q220"]["pairs"][1]
    trace = group[("one", "two").index(kind)]
    check(trace["weight_Pa"] == 4500 and trace["spectrum"] == kind and len(trace["samples_mm_um"]) == 401,
          "changed example trace", "Check the Q220 input and time grid.")
    samples = [[i*500, round(pair[1]*1000.)] for i, pair in enumerate(trace["samples_mm_um"][200:])]
    return dict(schema=SCHEMA, specimen="synthetic Q220 "+kind+" mode", state="after the weak pulse",
                protocol="strong command at 221 layers, 11 units, 100 µm clearance",
                speed_source="assumed uniform bound for the example, including timestamp uncertainty",
                uncertainty_source="assumed example bounds including rounding and relative clock error",
                positive_gap="separated", columns=COLUMNS, cutoff_us=45000, slot_us=100000,
                speed_mm_s=200, gap_error_nm=500, time_error_us=5, samples=samples)


def tighten(t, lo, hi, speed):
    """Intersect the speed cones in place, including across command boundaries."""
    for step, indices in ((1, range(1, len(t))), (-1, range(len(t)-2, -1, -1))):
        for i in indices:
            j = i-step
            radius = speed*abs(t[i]-t[j])
            lo[i] = max(lo[i], lo[j]-radius)
            hi[i] = min(hi[i], hi[j]+radius)
            check(lo[i] <= hi[i], f"incompatible speed and gap intervals at {t[i]} µs",
                  "Check synchronization, sign, gap calibration and the independent speed bound.",
                  cycle["EXTRACT"])


def envelopes(rows, speed, error, cutoff):
    """Tighten all intervals with one forward and one backward pass."""
    t = [row[0] for row in rows]
    lo = [row[1]-error for row in rows]
    hi = [row[1]+error for row in rows]
    tighten(t, lo, hi, speed)
    pos = bisect_left(t, cutoff)
    if t[pos] != cutoff:
        left = speed*(cutoff-t[pos-1])
        right = speed*(t[pos]-cutoff)
        lo.insert(pos, max(lo[pos-1]-left, lo[pos]-right))
        hi.insert(pos, min(hi[pos-1]+left, hi[pos]+right))
        t.insert(pos, cutoff)
    return t, lo, hi, pos


def minimum(rows, speed, error, cutoff):
    t, lo, hi, start = envelopes(rows, speed, error, cutoff)
    return bounds(t, lo, hi, speed, start)


def bounds(t, lo, hi, speed, start):
    """Use the whole tightened record to evaluate a tail starting at a node."""
    # The lower envelope is the larger of two inward descending lines on each
    # interval. Their intersection attains its minimum. Work in half-nanometers.
    twice, index = min((lo[i]+lo[i+1]-speed*(t[i+1]-t[i]), i) for i in range(start, len(t)-1))
    time = Fraction(t[index])
    if speed:
        time += Fraction(2*lo[index]-twice, 2*speed)
    # The upper envelope is concave between successive nodes.
    high = min(hi[start:])
    check(twice <= 2*high and t[index] <= time <= t[index+1],
          "unresolved envelope", "Recheck the sample time and gap units.", cycle["EXTRACT"])
    state = "clear" if twice > 0 else ("nonpositive" if high <= 0 else "unresolved")
    # Count unavoidable negative components over the full slot. A forced
    # nonnegative node separates them. A count of one cannot rule out more.
    active = False
    count = 0
    for left, right in zip(lo, hi, strict=True):
        if left >= 0:
            active = False
        elif right < 0 and not active:
            count += 1
            active = True
    return dict(rest=state, rest_minimum_nm=[twice/2, high], worst_time_us=str(time),
                worst_interval_us=t[index:index+2], contacts_at_least=count)


def analyze(raw):
    check(0 < len(raw) <= LIMIT, "record size", "Supply one sampled slot up to 4 MiB.", cycle["BUDGET"])
    try:
        record = json.loads(raw.decode("utf8"), object_pairs_hook=cycle["unique"])
    except Refused:
        raise
    except (ValueError, RecursionError) as exc:
        raise Refused(cycle["CONVENTION"], "invalid JSON", "Supply one UTF-8 gap record.") from exc
    check(type(record) is dict and record.keys() == FIELDS and record["schema"] == SCHEMA
          and record["columns"] == COLUMNS and record["positive_gap"] == "separated",
          "wrong fields, units or gap polarity", "Use the exact --show-input format and a positive open gap.")
    check(all(type(record[k]) is str and 0 < len(record[k].strip()) <= 200 for k in META),
          "unidentified measurement or bound", "Identify the specimen, state, protocol, speed and error sources.",
          cycle["UNCERTAIN"])
    end, cutoff, speed, dx, dt = (record[k] for k in
                                 ("slot_us", "cutoff_us", "speed_mm_s", "gap_error_nm", "time_error_us"))
    check(all(type(v) is int for v in (end, cutoff, speed, dx, dt))
          and 0 < cutoff < end <= 10**6 and 0 <= speed <= 10**6 and 0 <= dx <= 10**9 and 0 <= dt <= end,
          "invalid clock, speed or errors", "Give integer µs, nm and mm/s within the analysis domain.", cycle["BOX"])
    rows = record["samples"]
    check(type(rows) is list and 2 <= len(rows) <= 100001, "sample count",
          "Supply 2–100001 samples for one complete slot.", cycle["BUDGET"])
    previous = -1
    for row in rows:
        check(type(row) is list and len(row) == 2 and all(type(v) is int for v in row)
              and previous < row[0] <= end and abs(row[1]) <= 10**9,
              "invalid time or gap", "Supply strictly increasing integer µs with signed integer nm.")
        previous = row[0]
    check(rows[0][0] == 0 and previous == end, "incomplete slot", "Record both slot endpoints.", cycle["EXTRACT"])
    error = dx+speed*dt
    result = minimum(rows, speed, error, cutoff)
    guide = {"clear": "Check first approach, force, other commands and attraction separately.",
             "nonpositive": "Inspect residual contact and verify the cutoff clock on the same mounting.",
             "unresolved": "Resolve the indicated time interval, gap zero, timing error and speed bound."}
    return dict(schema="quiet.release.v1", status="Estimated", admitted=False, grants=[],
                research="fc-bd-001-w55pw", input_sha256=hashlib.sha256(raw).hexdigest(),
                scope="bounded-speed gap with independently widened nominal intervals",
                nominal_error_nm=error, **result, next=guide[result["rest"]])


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


def main(argv=None):
    return run_cli(argv, __doc__, ("one", "two"), "synthetic Q220 strong slot", example, analyze)


if __name__ == "__main__":
    sys.exit(main())
