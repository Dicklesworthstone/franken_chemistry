"""Run the frozen equations on the six previously exposed articles. Development data only."""
from contextlib import chdir
import json
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Assertions must be enabled")

if __name__ == "__main__":
    score = runpy.run_path("score.py")
    score["verify"]()
    intake = runpy.run_path("intake.py")
    with chdir("isolated"):
        forecast = runpy.run_path("predict.py")["forecast"]
    previous = json.loads(Path("previous.json").read_bytes())["studies"]
    ids = intake["mask"]["PAPERS"]
    assert set(ids) == set(previous)
    errors, distinct = {}, {}
    for doi in ids:
        study = intake["extract"](doi, True)
        assert study["source_sha256"] == previous[doi]["source_sha256"]
        full = intake["mask"]["extract"](doi, strip=True)
        _, controls = intake["design"](full)
        old = [r["kohler"] for j, r in enumerate(previous[doi]["rows"]) if j not in controls]
        result = forecast(study)
        assert old == [r["pair"] for r in result["rows"]]
        errors[doi] = score["residuals"](intake, study, result)
        seen = set()
        distinct[doi] = []
        for row, error in zip(study["rows"], errors[doi], strict=True):
            key = row["model"], tuple(sorted(row["x"].items()))
            if key not in seen:
                distinct[doi].append(error)
                seen.add(key)
    report = score["summarize"](errors, dict(acoustic=ids[:2], optical=ids[2:]))
    report["groups"]["distinct_first"] = score["aggregate"](distinct)
    assert report["pooled"]["pair"]["count"] == 603
    score["save"]("retrospective.json", dict(report, previously_exposed=True))
