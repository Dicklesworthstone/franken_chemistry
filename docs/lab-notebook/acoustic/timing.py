"""Post-reveal diagnostic on a different chemical family at the proposed device tolerances."""
from pathlib import Path
import json
import runpy
from statistics import fmean


def compare():
    runpy.run_path("ternary_score.py")["score"]()
    mask = runpy.run_path("ternary_mask.py")
    d = mask["prepare"]()
    source, _ = mask["m"]["source"](d["doi"])
    blocks = {r["nPureOrMixtureDataNumber"]: r for r in source["PureOrMixtureData"]}
    fc = json.loads(Path("isolated/ternary_predictions.json").read_bytes())["rows"]
    observed = []
    for row in d["rows"]:
        def get(k):
            block, j = row["locators"][k]
            return float(blocks[block]["NumValues"][j]["PropertyValue"][0]["nPropValue"])
        observed.append((get("c"), get("rho")*get("c")))

    def test(method, model):
        delays, spans = [], []
        for (c, z), pair in zip(observed, fc, strict=True):
            v = pair[method]["c"][model]
            pred_z = pair[method]["rho"]["additive"]*v
            delays.append(abs(1e4/v-1e4/c))
            spans.append(2*abs(pred_z-z)/(pred_z+z))
        return dict(count=len(delays), delay_mae_us=fmean(delays), Z_mae_relative=fmean(spans),
                    delay_within=sum(t <= .02 for t in delays), Z_within=sum(z <= .01 for z in spans),
                    both=sum(t <= .02 and z <= .01 for t, z in zip(delays, spans, strict=True)))

    return dict(colour="Estimated", admitted=False, grants=[], analysis="after reveal",
                scores={method: {k: test(method, k) for k in ("volume", "Nomoto", "Wood")}
                        for method in ("pure", "stock")})


if __name__ == "__main__":
    with Path("timing.json").open("x") as fp:
        json.dump(compare(), fp, sort_keys=True, allow_nan=False, indent=2)
        fp.write("\n")
