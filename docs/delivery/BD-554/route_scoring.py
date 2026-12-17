"""Compare paired losses within a synthetic family before giving each family one vote."""

import sys
from collections import Counter, defaultdict
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_baseline as b
import route_custody as c
from thermal_estimates import report

UNAVAILABLE = ("missing", "refused", "failed", "censored", "unresolved")


def manifest(forecast, rows):
    """Cooperative holder-side digest only. This has no authority to authenticate real observations."""
    c.require(
        isinstance(rows, list) and len(rows) == len(forecast["events"]), c.CHANGE, "incomplete outcome ledger"
    )
    seen = {}
    for row in rows:
        c.require(
            isinstance(row, dict)
            and set(row) == {"event", "identity", "answer"}
            and isinstance(row["event"], str),
            c.LEAK,
            "invalid measurement fields",
        )
        event = row["event"]
        c.require(event in forecast["events"] and event not in seen, c.REUSE, "unknown or repeated event")
        expected = forecast["events"][event]
        identity = forecast["protocol"]["roster"][expected["unit"]]["identity"]
        c.require(row["identity"] == identity, c.REUSE, "family, lot, preparation or publication mismatch")
        answer = row["answer"]
        endpoint = expected["endpoint"]
        if answer not in UNAVAILABLE:
            if endpoint == "phase":
                c.require(answer in ("A", "B"), c.CHANGE, "unresolved phase must be marked unresolved")
            else:
                q = b.ledger.number(answer)
                c.require(not endpoint.endswith("_K") or q > 0, c.CHANGE, "nonpositive absolute temperature")
        seen[event] = row
    return {
        "kind": "synthetic-replay",
        "authority": "none",
        "forecast": forecast["commitment"],
        "outcomes": c.digest(seen),
        "events": len(seen),
    }


def summarize(rows, ref, method):
    unavailable = Counter()
    losses = defaultdict(list)
    pairs = defaultdict(list)
    missed = 0
    for family, values, reason, threshold in rows:
        if reason or values[method] is None:
            unavailable[reason or "abstained"] += 1
            continue
        loss = values[method]
        losses[family].append(loss)
        missed += int(loss > threshold)
        if values[ref] is not None:
            pairs[family].append(loss - values[ref])

    def mean(seq):
        return sum(seq, F()) / len(seq)

    def grouped(groups):
        return [mean(x) for x in groups.values()]

    deltas = grouped(pairs)
    n = len(deltas)
    jack = [(sum(deltas) - v) / (n - 1) for v in deltas] if n >= 2 else []
    pooled = [v for group in losses.values() for v in group]
    return {
        "attempted": len(rows),
        "scored": len(pooled),
        "unavailable": dict(unavailable),
        "misses": missed,
        "families": len(losses),
        "pooled_loss": str(mean(pooled)) if pooled else None,
        "family_loss": str(mean(grouped(losses))) if losses else None,
        "reference": ref,
        "paired_events": sum(map(len, pairs.values())),
        "paired_families": n,
        "family_delta": str(mean(deltas)) if n else None,
        "leave_one_family_out": [str(min(jack)), str(max(jack))] if jack else None,
    }


def score(request, forecast, receipt, outcomes):
    frozen = b.verify(request, forecast)
    if receipt is None:
        c.require(outcomes is None, c.ORDER, "outcomes without release")
        return report(scope="no score", refusal=c.NO_HOLDER, fix=c.ACTION, real_scoring="pending")
    c.require(
        isinstance(receipt, dict)
        and receipt.get("kind") == "synthetic-replay"
        and receipt.get("authority") == "none",
        c.NO_HOLDER,
        "synthetic study presented as a new release",
    )
    expected = manifest(frozen, outcomes)
    c.require(c.encode(receipt) == c.encode(expected), c.CHANGE, "release commitment mismatch")
    private = {}
    methods = defaultdict(set)
    panels = {s: defaultdict(list) for s in b.STRATA}
    for row in outcomes:
        event = row["event"]
        meta = frozen["events"][event]
        family = row["identity"]["family"]
        field = meta["endpoint"]
        methods[field].update(meta["predictions"])
        response = row["answer"]
        reason = response if response in UNAVAILABLE else None
        losses = {}
        for name, predicted in meta["predictions"].items():
            if reason or predicted is None:
                losses[name] = None
            elif field == "phase":
                losses[name] = F(int(response != predicted))
            else:
                losses[name] = abs(F(response) - F(str(predicted)))
        private[event] = {
            "family": family,
            "endpoint": field,
            "unavailable": reason,
            "loss": {k: str(v) if v is not None else None for k, v in losses.items()},
        }
        for s in b.STRATA:
            if s == "full" or meta["high_disagreement"]:
                panels[s][field].append((family, losses, reason, frozen["protocol"]["thresholds"][field]))
    summary = {}
    for s, fields in panels.items():
        summary[s] = {}
        for field, ref in frozen["protocol"]["reference"].items():
            entries = fields[field]
            c.require(len(entries) == frozen["denominators"][s][field], c.CHANGE, "stratum count changed")
            summary[s][field] = {k: summarize(entries, ref, k) for k in sorted(methods[field])}
    public = report(
        scope="descriptive synthetic family losses only",
        real_scoring="pending",
        strata=summary,
        limitation="Selected disagreement cases do not estimate population performance. Missingness can change the observed subset.",
    )
    return report(scope="idempotent synthetic replay", receipt=expected, private=private, public=public)


def main():
    data = b.read()
    c.require(
        set(data) == {"request", "forecast", "receipt", "outcomes", "view"}
        and data["view"] in ("public", "private"),
        c.CHANGE,
        "expected a frozen request, matching release and view",
    )
    view = data.pop("view")
    result = score(**data)
    return result.get("public", result) if view == "public" else result


if __name__ == "__main__":
    c.first.trial.run(main)
