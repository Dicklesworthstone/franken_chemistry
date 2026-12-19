"""Recheck the historical locks before any extension. Output contains derived results only."""

import argparse
import json
import re
import sys
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import audit
import excess
import phase
import pure
import records
from phase import check

import branches
import closure
import stress


def recover(folder):
    raw = audit.verify(folder / "aln.html", "52e2a19c5a0f77a5edda0ae779b8b57169d1895606a5611562ae21f89761eb21")
    text = re.sub("<[^>]+>", " ", raw.decode())
    check("10.1134/S0036024417110097" in text, "wrong ALN study")
    values = re.findall(r"(\d+\.\d+)(?: wt )?% (\w+) acid", text)
    check([k for _, k in values] == ["pentanedioic", "hexanedioic", "nonanedioic"], "unresolved ALN composition")
    l, a, n = [float(v) for v, _ in values]
    (temp,) = re.findall(r"melting temperature of the alloy is ([\d.]+)°C", text)
    # The third percentage inherits the mass basis of the preceding two. Check the sum.
    return audit.reference("ALN", float(temp), [a, l, n])


def summarize(predictions, observations):
    scores = {
        k: {a: audit.compare(p, observations[k]) for a, p in arms.items()}
        for k, arms in predictions.items()
        if k in observations
    }
    primary = [r["path"] for r in scores.values()]
    return {
        "available": len(primary),
        "unscored": sorted(predictions.keys() - scores.keys()),
        "temperature_hits": sum(p["temperature_hit"] for p in primary),
        "composition_hits": sum(p["composition_hit"] for p in primary),
        "joint_hits": sum(p["temperature_hit"] and p["composition_hit"] for p in primary),
        "scores": scores,
    }


def source_grid(q, phases, pairs, alternate, observations):
    """Three AN, two AT and two NT readings. These share studies, so do not count them as replicates."""
    name = records.LINEAR
    paper = records.read(q, name)
    coords = branches.abstracts(branches.pinned_json(q / (name + ".json"), records.PINS[name]), paper.diagrams)
    choices = {}
    for key in ("AN", "AT", "NT"):
        t, x = coords[key]
        choices[key] = {"2020": pairs[key], "JCED": {"C": t - 273.15, "x": [x, 1 - x]}}
    choices["AN"]["2015"] = alternate
    result = {}
    for labels in product(*choices.values()):
        b = {**pairs, **{k: choices[k][s] for k, s in zip(choices, labels, strict=True)}}
        row = {}
        # A separating value selected after examining the nominal slopes. No parameter is fitted to it.
        for k in ("ANT", "LNT"):
            try:
                row[k] = stress.screen(phases, b, k, observations[k], -14000.0, k == "LNT")
            except audit.DomainError as e:
                row[k] = e.detail
        try:
            row["inverse"] = closure.consistency(phases, b, observations)
        except audit.DomainError as e:
            row["inverse"] = e.detail
        result["/".join(labels)] = row
    return result


def run(work, supplement):
    q = work / "quarantine"
    _, second = audit.locks(q, work / "lock")
    audit.verify(q / "binary.html", "885ed7260d923b8682b78d502573bccd5fe92148381037914b2d6434127753f5")
    audit.verify(q / "paper4.html", "9311807a6fb6ae1c176f99d615650e716c77a1404ba422718494c34f99e5d2bd")
    pairs = audit.binary(q)
    four, ant, alternate = audit.other(q)
    lnt = audit.saratov(q)
    check(all(lnt[k] == pairs[k] for k in ("LN", "LT", "NT")), "conflicting binary")
    observations = dict(pairs, LNT=lnt["LNT"], ALNT=four, ANT=ant, ALN=recover(supplement))
    scores = summarize(second, observations)
    phases = excess.path({**pure.project(q, records.LINEAR), **pure.project(q, "je400686f")}, records.transitions(q))
    grid = source_grid(q, phases, pairs, alternate, observations)
    tests = {}
    for source, inputs in (("2020", pairs), ("2015_AN", dict(pairs, AN=alternate))):
        tests[source] = grid[source[:4] + "/2020/2020"]["inverse"].copy()
        tests[source]["order"] = closure.order({**observations, **inputs})
        tests[source]["binary_only_ALN"] = audit.compare(
            excess.extrapolate(phases, inputs, "ALN"), observations["ALN"]
        )
    return phase.report(
        exposed=True,
        independent_custody=False,
        locked_extension=scores,
        diagnostic_only=tests,
        source_grid=grid,
        binary=branches.evaluate(q),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("work", type=Path)
    cli.add_argument("supplement", type=Path)
    cli.add_argument("result", type=Path)
    args = cli.parse_args()
    try:
        data = run(args.work, args.supplement)
    except audit.DomainError as error:
        print(json.dumps(error.detail), file=sys.stderr)
        sys.exit(2)
    except (OSError, ValueError, KeyError, IndexError) as error:
        print(
            json.dumps(
                phase.report(
                    refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                    cause=str(error),
                    fix="Check the pinned study files, thermodynamic inputs and Poppler.",
                )
            ),
            file=sys.stderr,
        )
        sys.exit(2)
    with args.result.open("x") as stream:
        json.dump(data, stream, allow_nan=False, sort_keys=True, indent=2)
        stream.write("\n")
