"""Post-reveal checks of the two event series. The masked comparison is in alcohol_events."""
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


def replay():
    design = events.project()
    assert trial.fingerprint(design) == events.DESIGN
    assert trial.fingerprint(trial.curve_forecast(design)) == events.FORECAST
    doc = events.article()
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
    print(json.dumps(replay(), allow_nan=False, sort_keys=True, indent=1))
