"""Post-reveal checks of the two event series. The masked comparison is in alcohol_events."""
import argparse
from fractions import Fraction
import json
from math import inf, nextafter
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import alcohol_events as events
from alcohol_events import score, trial


def interval(value, width):
    return [nextafter(value-width,-inf), nextafter(value+width,inf)]


def measurements(rows, radius, dx):
    """Temperature widths replace, rather than augment, the reported widths."""
    result = []
    for x,t,w in rows:
        lo,hi = interval(x,dx)
        result.append(dict(x_first=[max(0,lo),min(1,hi)] if dx else x, pressure_Pa=trial.P,
                           temperature_K=interval(t,w if radius is None else radius)))
    return result


def contrasts(job, rows, radius):
    pair = job["pair"]
    temperature = measurements(rows,radius,0)
    results = {}
    for mode in ("frozen","broad"):
        cards = {}
        for key,card in zip(pair,[job["target"],job["partner"]],strict=True):
            cards[key] = (dict(tm_K=[150,500],fusion_J_mol=[1000,500000]) if mode == "broad" else
                          dict(tm_K=[card["tm_K"]]*2, fusion_J_mol=[card["fusion_J_mol"]]*2))
        out = trial.thermal.estimate(dict(operation="liquidus_branches",
            inputs=dict(pair=pair, pure=cards, observations=temperature, pressure_Pa=trial.P)))
        assert not out["admitted"] and not out["grants"]
        results[mode] = {k:out[k] for k in ("pure_endpoint_conflicts","ideal_excluded",
                                            "regular_excluded","surviving_splits")}
    heats = {}
    for dx in (0,.001,.01):
        out = trial.thermal.estimate(dict(operation="liquidus_heat_contrast", inputs=dict(
            pair=pair, observations=measurements(rows,radius,dx), pressure_Pa=trial.P)))
        assert not out["admitted"] and not out["grants"]
        if out["constant_heat_excluded"]:
            assert results["broad"]["ideal_excluded"]
        heats[str(dx)] = out["witnesses"]
    return dict(results, heat_witnesses=heats)


def paired(triples, eutectics):
    """Compare nominally matching compositions without assuming common specimens."""
    upper = {x:(t,w) for x,t,w in triples}
    assert len(upper) == len(triples) and len({x for x,_,_ in eutectics}) == len(eutectics)
    assert all(x in upper for x,_,_ in eutectics)
    gaps = [Fraction(upper[x][0])-Fraction(t) for x,t,_ in eutectics]
    return dict(matches=len(gaps), higher=sum(g > 0 for g in gaps),
                separated=sum(g > Fraction(w)+Fraction(upper[x][1])
                              for g,(x,_,w) in zip(gaps,eutectics,strict=True)),
                separated_3K=sum(g > 6 for g in gaps))


def transfer(design, triples):
    """Compare associations across solvents. Keep original group and sorted row numbers."""
    def screen(entries):
        labels, readings = zip(*entries, strict=True)
        counts = {k:trial.thermal.crystal.groups(k) for r in readings for k in r["pair"]}
        result = trial.thermal.estimate(dict(operation="liquidus_transfer", inputs=dict(
            pressure_Pa=trial.P, observations=list(readings), counts=counts, parameters=design["parameters"])))
        assert not result["admitted"] and not result["grants"] and result["readings"] == len(entries)
        summary = {}
        for name in ("ideal","unifac"):
            hits = result[name]["conflicts"]
            assert bool(hits) == result[name]["excluded"]
            for hit in hits:
                hit["warmer"] = labels[hit.pop("warmer_index")]
                for blocker in hit["blockers"].values():
                    blocker["colder"] = labels[blocker.pop("colder_index")]
            summary[name] = hits
        return summary

    results = []
    for radius in (None,3):
        for dx in (0,.0005,.001,.01):
            rows, interior, individual = [], [], {}
            for key,job in design["jobs"].items():
                series = measurements(triples[key],radius,dx)
                entries = [([int(key),i], dict(r, pair=job["pair"])) for i,r in enumerate(series)]
                rows.extend(entries)
                interior.extend(entries[1:-1])
                individual[key] = screen(entries)
            results.append(dict(temperature_half_width_K="reported" if radius is None else radius,
                                fraction_half_width=dx, combined=screen(rows),
                                interior=screen(interior), individual=individual))
    return trial.model.report(independent_custody_verified=False, post_reveal=True,
        forecast_sha256=events.FORECAST, source_sha256=score.SOURCE, scenarios=results,
        readings=len(rows), interior_readings=len(interior),
        basis="Last-solid hypothesis at 101325 Pa. Labels give group then zero-based row sorted by "
              "increasing first fraction. Separate pure phases, positive fusion heat. Original UNIFAC. "
              "Widths replace reported values and include endpoints. Empty lists are inconclusive.")


def replay(*, across_solvents=False):
    design = events.project()
    assert trial.fingerprint(design) == events.DESIGN
    assert trial.fingerprint(trial.curve_forecast(design)) == events.FORECAST
    doc = events.article()
    if across_solvents:
        return transfer(design, score.series(doc,triple=True))
    triples, eutectics = score.series(doc,triple=True), score.series(doc,triple=False)
    results = {}
    for key,job in design["jobs"].items():
        rows = triples[key]
        results[key] = dict(n=len(rows), paired=paired(rows,eutectics[str(int(key)+1)]),
                            reported=contrasts(job,rows,None), stress=contrasts(job,rows,3))
    return trial.model.report(independent_custody_verified=False, post_reveal=True, pairs=results,
        forecast_sha256=events.FORECAST, source_sha256=score.SOURCE,
        basis="Conditional on archived fractions and ordinary last-solid melting at 101325 Pa. "
              "No phase assignment or new measurements. Only the heat contrast varies the fractions.")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--transfer", action="store_true", help="compare last-solid readings across solvents")
    print(json.dumps(replay(across_solvents=parser.parse_args().transfer), allow_nan=False, sort_keys=True, indent=1))
