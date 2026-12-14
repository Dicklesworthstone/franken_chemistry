"""Post-reveal diagnostics. No modifications to either set of forecasts or decisions."""
from collections import defaultdict
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import transfer_score
from predict import save
from transfer import FIRST

SECOND = "523d824d70aa3684701cc17d4b1b28443e6aeb705bbf0fd007872ebea0e3ce6c"


def uncertainty(documents):
    result = {}
    for name, doc in documents.items():
        for r in doc["PureOrMixtureData"]:
            if len(r["Component"]) != 2:
                continue
            prop, = r["Property"]
            assert prop["CombinedUncertainty"]["nCombUncertLevOfConfid"] == 95
            for i, v in enumerate(r["NumValues"]):
                value, = v["PropertyValue"]
                u = value["CombinedUncertainty"]["nCombExpandUncertValue"]
                result[name, r["nPureOrMixtureDataNumber"], i] = u
    return result


def summary(rows):
    # Collapse exact repeated conditions AND measured T, not independent methods at distinct pressures.
    unique = dict(rows)
    return dict(n=len(rows), within_source_U=sum(abs(e) <= u for _, (e, u) in rows),
                mae=mean(abs(e) for _, (e, _) in rows), within3=sum(abs(e) <= 3 for _, (e, _) in rows),
                worst=max(abs(e) for _, (e, _) in rows),
                unique_n=len(unique), unique_mae=mean(abs(e) for e, _ in unique.values()),
                unique_within3=sum(abs(e) <= 3 for e, _ in unique.values()))


def audit():
    a, pred = score.verified(FIRST)
    b, second = transfer_score.verified_transfer(SECOND)
    obs = score.observations(a) | transfer_score.unmask(b)
    u = uncertainty({k: score.read(k)[0] for k in a} | {k: transfer_score.source(k)[0] for k in b})
    errors = defaultdict(list)
    for group, rows in [("primary", pred["independent_inputs"]), ("survey", pred["survey"]),
                        ("transfer", second["forecasts"])]:
        for row in rows:
            name = row.get("year", row.get("study"))
            key = name, row["group"], row["row"]
            pt = obs[key]
            if len(pt["ids"]) != 2:
                continue
            el = "eutectic" if pt["x"] is None else "liquidus"
            model = "ideal"
            if name == "pressure" and pt["p"] >= 20000:
                el = "high" if pt["p"] > 20000 else "20MPa"
                model = "clapeyron"
            err = row["K"][model] - pt["t"]
            condition = name, tuple(pt["ids"]), pt.get("p"), pt["x"], pt["t"]
            for label in (group + "/" + el, group + "/" + name + "/" + el):
                errors[label].append((condition, (err, u[key])))
    return dict(colour="Estimated", admitted=False, grants=[], counts={k: summary(v) for k, v in errors.items()})


if __name__ == "__main__":
    report = audit()
    save(Path("audit.json"), report)
    for k, v in report["counts"].items():
        if k.count("/") == 1:
            print(k, v)
