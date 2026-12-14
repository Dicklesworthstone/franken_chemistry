"""Run one BD-554 phase-change calculation on a JSON request (file or -). Never issues grants."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import thermal_estimates as model
import thermal_history as history


def scan_cycle(heating_C, cooling_C, cold_C, hot_C, guard_K, source):
    """Compare a temperature excursion with observed DSC spans. No conversion of peak to induction."""
    model.check(isinstance(source, str) and source.strip() and len(heating_C) == len(cooling_C) == 3
                and all(model.bounded(t, -120, 200) for t in (*heating_C, *cooling_C, cold_C, hot_C))
                and model.bounded(guard_K, 0, 50) and cold_C < hot_C, "invalid DSC temperatures or guard")
    model.check(heating_C[0] <= heating_C[1] <= heating_C[2]
                and cooling_C[0] >= cooling_C[1] >= cooling_C[2], "invalid DSC scan order",
                "Enter onset, peak and end in acquisition order on each branch.")
    low, high = cooling_C[2] - cold_C, hot_C - heating_C[2]
    return model.report(peak_gap_K=heating_C[1]-cooling_C[1], cooling_margin_K=low,
                        heating_margin_K=high, covers_both_ends=min(low, high) >= guard_K,
                        source=source, basis="scan-specific end temperatures, no hold-time inference")


def estimate(request):
    model.check(isinstance(request, dict) and request.keys() == {"operation", "inputs"}
                and isinstance(request["inputs"], dict), "expected operation and inputs")
    op, args = request["operation"], dict(request["inputs"])
    if op in ("chain", "heat", "pressure", "history"):
        library = args.pop("library")
        model.check(isinstance(library, dict) and 1 <= len(library) <= 32, "bounded library required")
        cards = {k: model.Solid(**v) for k, v in library.items()}
        if op == "chain":
            return model.chain_card(library=cards, **args)
        if op == "heat":
            target = model.Scan(**args.pop("target"))
            references = [model.Scan(**r) for r in args.pop("references", [])]
            model.check(not args, "unexpected calorimetry option")
            return model.calorimetry(target, cards, references)
        pair = args.pop("pair")
        model.check(isinstance(pair, list) and len(pair) == 2 and pair[0] != pair[1], "expected two species")
        props = [cards[k] for k in pair]
        if op == "pressure":
            model.check(set(cards) == set(args["anchors"]), "pressure anchors and library must match")
            return model.pressure(props, pair, family_cards=cards, **args)
        return history.history(props, **args)
    supported = {"scan": scan_cycle, "transport": history.diffusion, "lamella": history.lamella,
                 "induction": history.induction, "photos": history.read_photos, "exchange": history.exchange}
    model.check(op in supported, "unsupported thermal operation")
    return supported[op](**args)


def unique(items):
    data = dict(items)
    model.check(len(data) == len(items), "duplicate input field")
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("request")
    name = parser.parse_args().request
    try:
        if name == "-":
            raw = sys.stdin.buffer.read(1_048_577)
        else:
            with Path(name).open("rb") as f:
                raw = f.read(1_048_577)
        model.check(len(raw) <= 1_048_576, "request exceeds 1 MiB")
        result = estimate(json.loads(raw, object_pairs_hook=unique))
        print(json.dumps(result, sort_keys=True, allow_nan=False))
        return 0
    except model.DomainError as exc:
        detail = exc.detail
    except (OSError, ValueError, TypeError, KeyError, ArithmeticError, AttributeError, RecursionError) as exc:
        detail = model.report(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE",
                              cause=str(exc)[:256], fix="Check the JSON fields, units and phase boundaries.")
    print(json.dumps(detail, sort_keys=True, allow_nan=False))
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
