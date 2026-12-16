"""Compare two interpretations of the archived temperatures without changing either label."""
import argparse
import json
from math import inf, nextafter
from pathlib import Path
from statistics import mean, median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import alcohol_score as score
from alcohol_score import trial
from thermal_estimates import bounded, report

DESIGN = "36e7998d783de9a3219e6289f5211d9c3a4a1be368df2de71247d06fc9d97f12"
FORECAST = "1669eb7a6837e1be3215bf7851c4e688a9d1510fbc79a6ee755365ecca29c377"
MODELS = ("ideal", "group", "invariant", "chord")


def article():
    return trial.document(trial.pinned(Path("quarantine", score.ARTICLE+".json"), score.SOURCE))


def project():
    jobs, predicted, _ = score.locked()
    base = trial.project()
    assert trial.fingerprint(base) == score.DESIGN
    xs = score.series(article(), triple=True, fractions_only=True)
    rows = {}
    for k, fractions in xs.items():
        j = str(int(k)+1)
        job = jobs[j]
        assert len(set(fractions)) == len(fractions) and (fractions[0],fractions[-1]) == (0,1)
        rows[k] = dict(pair=[job["smiles"],job["partner_smiles"]], x_first=fractions,
                       target=predicted[j]["target_card"], partner=job["partner"],
                       invariant_K=predicted[j]["temperatures_K"]["crystal"])
    return dict(jobs=rows, parameters=base["parameters"])


def compare(predictions, observations):
    """Preserve the association of every observation with its forecast and both controls."""
    expected = {str(k):n for k,n in score.TRIPLE_COUNTS.items()}
    assert set(predictions) == set(observations) == set(expected)
    for key,n in expected.items():
        row = predictions[key]
        xs = row["x_first"]
        assert len(xs) == n and xs == sorted(set(xs)) and (xs[0],xs[-1]) == (0,1)
        assert [x for x,_,_ in observations[key]] == xs
        for arm in MODELS:
            assert len(row[arm]) == n and all(bounded(t,150,500) for t in row[arm])

    def evaluate(arm, interior):
        pairs, pooled = {}, []
        for key in expected:
            points = observations[key]
            indices = [i for i,(x,_,_) in enumerate(points) if not interior or 0 < x < 1]
            # A hindsight constant is a diagnostic lower limit on constant MAE only.
            best = median(points[i][1] for i in indices)
            values = [best]*len(points) if arm == "hindsight" else predictions[key][arm]
            errors = [values[i]-points[i][1] for i in indices]
            pairs[key] = score.metrics(errors)
            pooled.extend(errors)
        return dict(pairs=pairs, pooled=score.metrics(pooled),
                    pair_mae_K=mean(p["mae_K"] for p in pairs.values()),
                    pairs_within_3K=sum(p["mae_K"] <= 3 for p in pairs.values()))

    results = {label:{arm:evaluate(arm, interior) for arm in (*MODELS,"hindsight")}
               for label,interior in (("all_rows",False), ("interior",True))}
    full = results["all_rows"]
    primary = full["ideal"]
    results["passed"] = (primary["pair_mae_K"] <= 3 and primary["pairs_within_3K"] >= 4
                         and all(primary["pair_mae_K"] < full[k]["pair_mae_K"] for k in ("invariant","chord")))
    return results


def diagnose(pair, rows, radius):
    observations = []
    for x,t,w in rows:
        width = w if radius is None else radius
        observations.append(dict(x_first=x, pressure_Pa=trial.P,
            temperature_K=[nextafter(t-width,-inf), nextafter(t+width,inf)]))
    out = trial.thermal.estimate(dict(operation="liquidus_shape",
        inputs=dict(pair=pair, pressure_Pa=trial.P, observations=observations)))
    assert not out["admitted"] and not out["grants"]
    return dict(n=out["readings"], invariant_misses=out["invariant"]["minimum_misses"],
                invariant_extra_K=out["invariant"]["minimum_additional_half_width_K"],
                curve_extra_K=out["minimum_additional_half_width_K"], curve_excluded=out["curve_excluded"])


def replay():
    design = project()
    assert trial.fingerprint(design) == DESIGN
    predicted = trial.curve_forecast(design)
    assert trial.fingerprint(predicted) == FORECAST
    # No collection of held property values before both forecast checks.
    doc = article()
    triples = score.series(doc, triple=True)
    eutectics = score.series(doc, triple=False)
    doc["PureOrMixtureData"].reverse()
    for g in doc["PureOrMixtureData"]:
        g["NumValues"].reverse()
    assert score.series(doc, triple=True) == triples and score.series(doc, triple=False) == eutectics
    shapes = {}
    for key,job in design["jobs"].items():
        shapes[key] = {kind:{label:diagnose(job["pair"], rows, width)
                            for label,width in (("reported",None),("stress",3))}
                       for kind,rows in (("triple",triples[key]), ("eutectic",eutectics[str(int(key)+1)]))}
    return report(independent_custody_verified=False, source_sha256=score.SOURCE,
                  design_sha256=DESIGN, forecast_sha256=FORECAST, shapes=shapes,
                  basis="Archived triple point label retained. Conditional last-solid comparison at stated "
                        "fractions and assumed common pressure. No event assignment or validation.",
                  **compare(predicted["jobs"], triples))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", action="store_true", help="write the composition-only job file")
    if parser.parse_args().project:
        trial.save(Path("curve-input.json"), project())
    else:
        print(json.dumps(replay(), allow_nan=False, sort_keys=True, indent=1))
