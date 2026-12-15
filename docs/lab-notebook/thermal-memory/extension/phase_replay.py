"""Exposed mixture diagnostic using only measured pure inputs to construct the phase curves."""
from collections import defaultdict
from copy import deepcopy
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from transfer_score import (MIX_LOCK, RAW, document, fingerprint, metrics, mix, model, observed,
                            pinned, project, solid_transitions)
import thermal


def phase(g, h):
    return dict(g_ref_J_mol=[g, g], h_J_mol=[[h, h], [h, h]])


def data(card, transition, pressure_Pa=100000):
    # Measured pure fusion and solid transitions, constant branch H.
    # Assume negligible shift from the normal state to the study pressure.
    hf, tm = card["fusion_J_mol"], card["tm_K"]
    crystals = {"high": phase(0, 0)}
    if transition:
        ht, tt = transition["transition_J_mol"], transition["transition_K"]
        crystals["low"] = phase(-ht*(1-150/tt), -ht)
    return dict(grid_K=[150, 500], pressure_Pa=pressure_Pa, liquid=phase(hf*(1-150/tm), hf), crystals=crystals)


def requests(doc):
    design = project(doc)
    cards = {c["id"]: c for c in design["compounds"]}
    steps = solid_transitions(cards, doc["PureOrMixtureData"])
    pairs = defaultdict(list)
    for point in design["rows"]:
        pairs[tuple(point["ids"])].append(point)
    assert len(pairs) == 6
    for ids, points in pairs.items():
        names = [cards[i]["inchikey"] for i in ids]
        phases = {cards[i]["inchikey"]: data(cards[i], steps.get(i)) for i in ids}
        yield points, dict(operation="phase_curve", inputs=dict(pair=names, phases=phases,
                                                               target_x=[p["x"] for p in points]))


def run():
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    doc = document(pinned(RAW, mix.SOURCE))
    blank = deepcopy(doc)
    for g in blank["PureOrMixtureData"]:
        if len(g["Component"]) == 2:
            for pt in g["NumValues"]:
                pt["PropertyValue"] = None
    jobs = list(requests(blank))
    assert jobs == list(requests(doc))
    predictions = {}
    for points, job in jobs:
        two = thermal.estimate(job)
        one_form = deepcopy(job)
        for phases in one_form["inputs"]["phases"].values():
            phases["crystals"].pop("low", None)
        one = thermal.estimate(one_form)
        for p, a, b in zip(points, one["points"], two["points"], strict=True):
            assert p["x"] == a["x_first"] == b["x_first"]
            key = p["group"], p["row"]
            assert key not in predictions
            predictions[key] = a, b

    # Compare after all curves have run. The historical UNIFAC arm stays separate.
    frozen = mix.forecast(mix.inputs(project(blank)))
    assert fingerprint(frozen) == MIX_LOCK
    assert len(predictions) == len(frozen["rows"]) == 58
    errors = {"single": [], "competing": [], "unifac_single": []}
    shifts = 0
    max_delta = 0
    for row in frozen["rows"]:
        g, j = row["group"], row["row"]
        t = observed(doc["PureOrMixtureData"][g-1]["NumValues"][j])
        legacy = row["predictions"]["measured"]
        a, b = predictions.pop((g, j))
        # These cases have degenerate input intervals and constant enthalpy.
        # Score the upper endpoint only after checking numerical width.
        for tag, pt in (("single", a), ("competing", b)):
            lo, hi = pt["liquidus_interval_K"]
            assert 0 <= hi-lo < 1e-8
            errors[tag].append(hi-t)
        max_delta = max(max_delta, abs(errors["single"][-1]+t-legacy["ideal_K"]))
        errors["unifac_single"].append(legacy["unifac_K"]-t)
        change = errors["competing"][-1]-errors["single"][-1]
        assert change >= -1e-8
        shifts += change > 1e-8
    assert not predictions and max_delta < 1e-7
    return model.report(doi=mix.DOI, pairs=len(jobs), max_parity_error_K=max_delta,
                        shifted_rows=shifts, scores={k: metrics(v) for k, v in errors.items()},
                        basis="Exposed. Measured pure inputs, ideal liquid. UNIFAC is a historical comparator.")


if __name__ == "__main__":
    print(json.dumps(run(), allow_nan=False, indent=2))
