"""Prediction-only synthetic panel with distinct minima and coordinate locks."""

import json
import sys
from copy import deepcopy
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_custody as c
import route_uncertainty as ledger
from thermal_estimates import DomainError, report

REFERENCE = {
    "phase": "majority",
    "liquidus_K": "linear",
    "minimum_K": "ideal",
    "q60_J_g": "sensible",
    "qeq_J_g": "sensible",
}
STRATA = ("full", "high_disagreement")


def pregrid(intake):
    c.require(
        isinstance(intake, dict)
        and set(intake) == {"origin", "pairs", "parameter_family"}
        and intake["origin"] == "synthetic",
        c.LEAK,
        "only synthetic pure cards before grid release",
    )
    pairs = intake["pairs"]
    c.require(isinstance(pairs, list) and 1 <= len(pairs) <= 32, c.CHANGE, "missing or oversized roster")
    plan = c.design()
    roster = {}
    for pair in pairs:
        c.require(
            isinstance(pair, dict) and set(pair) == {"label", "cards"} and ledger.identifier(pair["label"]),
            c.LEAK,
            "unapproved pre-grid field",
        )
        label = pair["label"]
        identity = c.group(label)
        unit = identity["unit"]
        c.require(
            unit not in roster and label not in ("pilot", "pitch-28", "pitch-36", intake["parameter_family"]),
            c.REUSE,
            "reused study, pilot or parameter family",
        )
        cards = pair["cards"]
        # Narrow synthetic domain keeps both crossings well inside the interval, with stable liquids.
        c.require(
            isinstance(cards, list)
            and len(cards) == 2
            and all(
                isinstance(card, list)
                and len(card) == 2
                and all(type(v) is int for v in card)
                and 270 <= card[0] <= 340
                and 10000 <= card[1] <= 30000
                for card in cards
            ),
            c.CHANGE,
            "expected two synthetic [Tm_K, fusion_J_mol] cards",
        )
        roster[unit] = {
            "identity": identity,
            "cards": deepcopy(cards),
            "minima": {name: c.minimum(cards, w) for name, w in plan["omega_J_mol"].items()},
        }
    c.require(intake["parameter_family"] == "fixed-regular-500", c.EXPOSED, "unknown or fitted challenger")
    protocol = {
        "roster": roster,
        "parameter_family": intake["parameter_family"],
        "pressure_kPa": plan["pressure_kPa"],
        "omega_J_mol": plan["omega_J_mol"],
        "heat_controls": plan["route_controls"],
        "spread_K": plan["spread_K"],
        "thresholds": plan["margin"],
        "reference": REFERENCE.copy(),
        "loss": "absolute K or J/g active, phase mismatch, paired observed rows only",
        "averaging": "equal families, within-family paired means, leave-one-family-out range",
        "code": {
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (__file__, c.__file__, Path(__file__).with_name("route_scoring.py"))
        },
        "method_sha256": plan["prediction_code_sha256"],
    }
    return report(scope="synthetic minima before grid", protocol=protocol, commitment=c.digest(protocol))


def denominators(events):
    counts = {s: {k: 0 for k in REFERENCE} for s in STRATA}
    for v in events.values():
        for s in STRATA:
            if s == "full" or v["high_disagreement"]:
                counts[s][v["endpoint"]] += 1
    return counts


def freeze(intake, pre, grid):
    first = pregrid(intake)
    c.require(c.matches(first["commitment"], pre), c.CHANGE, "missing or changed pre-grid lock")
    protocol = first["protocol"]
    roster = protocol["roster"]
    coordinates = {u: set() for u in sorted(roster)}
    c.require(isinstance(grid, list) and len(grid) <= 2048, c.CHANGE, "missing or oversized grid")
    for row in grid:
        c.require(
            isinstance(row, dict)
            and set(row) == {"unit", "x_A_mol_pct"}
            and isinstance(row["unit"], str)
            and row["unit"] in roster
            and type(row["x_A_mol_pct"]) is int
            and 0 < row["x_A_mol_pct"] < 100,
            c.LEAK,
            "only approved unit and interior integer mole percent",
        )
        unit, x = row["unit"], row["x_A_mol_pct"]
        c.require(x not in coordinates[unit], c.REUSE, "duplicate coordinate")
        coordinates[unit].add(x)
    c.require(all(coordinates.values()), c.CHANGE, "omitted family")
    units = list(coordinates)
    xs = [sorted(coordinates[u]) for u in units]
    # Only cards, minima, method constants and canonical coordinates reach the predictor.
    model = {k: protocol[k] for k in ("omega_J_mol", "spread_K")}
    model.update(cards=[roster[u]["cards"] for u in units], minima=[roster[u]["minima"] for u in units])
    events = {}
    for u, values, forecasts in zip(units, xs, c.forecast(model, xs), strict=True):
        for slot, targets in forecasts.items():
            x = values[int(slot[1:]) - 1] if slot.startswith("x") else None
            for endpoint, predictions in targets.items():
                if endpoint == "high_disagreement":
                    continue
                event = c.digest([pre, u, x, endpoint])
                events[event] = {
                    "unit": u,
                    "x_A_mol_pct": x,
                    "endpoint": endpoint,
                    "predictions": predictions,
                    "high_disagreement": targets["high_disagreement"],
                }
    body = {"protocol": protocol, "pre": pre, "events": events, "denominators": denominators(events)}
    return report(scope="synthetic predictions before outcomes", commitment=c.digest(body), **body)


def verify(request, forecast):
    c.require(
        isinstance(request, dict) and set(request) == {"intake", "pre", "grid"},
        c.LEAK,
        "changed prediction schema",
    )
    expected = freeze(**request)
    c.require(c.encode(expected) == c.encode(forecast), c.CHANGE, "forecast or mask differs from replay")
    return expected


def read():
    raw = sys.stdin.buffer.read(8388609)
    c.require(len(raw) <= 8388608 and len(sys.argv) == 1, c.CHANGE, "expected a panel up to 8 MiB")
    try:
        data = json.loads(raw, object_pairs_hook=ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid private JSON", c.ACTION) from exc
    c.require(isinstance(data, dict), c.LEAK, "missing request")
    return data


def main():
    data = read()
    if set(data) == {"intake"}:
        return pregrid(**data)
    c.require(set(data) == {"intake", "pre", "grid"}, c.LEAK, "unapproved predictor input")
    return freeze(**data)


if __name__ == "__main__":
    c.first.trial.run(main)
