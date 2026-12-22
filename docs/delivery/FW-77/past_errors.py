"""The recorded errors of the neighbour melting rule, one record per version of the rule (FW-77.01).

`fchem screen melting` prints past errors beside each estimate. The frozen rule file holds three scores, all for two
references. An estimate from one reference, or from two on the same side, has other errors, and a review found that the
command printed the wrong ones. The study scored those versions too. This script copies its scores and works out where the
references of each record lay. It computes no new score.

The script fails if the score files hold a table of melting-point errors of this rule that is neither listed nor left out:
- odd acids, which the rule refuses, and the development set, on which the versions for one and two references were chosen
- the five-paper panel, which counts eight structures sixteen times
- the C6 acid against five single measurements (the worst is 6.28 K off, from two references)
- the pooled scores of the alkanes and odd alcohols with two references, which are listed in two parts
- sets that add nothing: for the same version, family and parity, a listed set has a worst error at least as large, one a
  mean at least as large, one no better a share of hits, and the references of one lay the same way. The script checks that.

    python3 -IB docs/delivery/FW-77/past_errors.py --write   writes past_errors.toml
    python3 -IB docs/delivery/FW-77/past_errors.py           compares it
"""
import json
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
STUDY = "docs/lab-notebook/thermal-memory/extension/"
SOURCES = {
    STUDY + "crystal-scores.json": "3f1a32946bfb05cfdfd57b0056e62313692491e2edcac2e66072e2dcc12451c0",
    STUDY + "transfer-checks.json": "253e155d9140ccdf4e2936a6cb413adf5cfbab1d721eb0841b5a4bc7a0e9172d",
}
RULE = "docs/delivery/FW-73/neighbour_rule.toml"
EVEN = [(family, n) for family in ("acid", "alcohol") for n in range(6, 25, 2)]
# The chain lengths of the references: crystal_trial.py for the even chains, series_trial.py for the others.
POLAR = [10, 12, 14, 16, 18]
ALKANES = [8, 9, 12, 13, 16, 17, 20, 21]
ODD = [9, 13, 17]
SHORT = [("acid", 8), ("acid", 10), ("alcohol", 8), ("alcohol", 10)]
KETONES = "doi:10.1021/je100725a"
ACIDS = "doi:10.1016/j.jct.2014.06.011"
MIXTURES = "doi:10.1016/j.fluid.2017.03.012"


def digest(path):
    return subprocess.run(["b3sum", "--no-names", str(ROOT / path)], capture_output=True, text=True, check=True).stdout.strip()


def named(smiles):
    """("acid", 6) for CCCCCC(=O)O. The acid carbon counts."""
    carbon = smiles.count("C")
    family = "acid" if smiles.endswith("(=O)O") else "alcohol" if smiles.endswith("O") else "alkane"
    suffix = {"acid": "(=O)O", "alcohol": "O", "alkane": ""}[family]
    assert smiles == "C" * carbon + suffix, smiles
    return family, carbon


def nearest(library):
    """The study's choice: the two nearest references of the same parity without the target, ties to the shorter chain."""
    def choose(target):
        others = [i for i in library if i % 2 == target[1] % 2 and i != target[1]]
        return sorted(others, key=lambda i: (abs(i - target[1]), i))[:2]
    return choose


def used(version, choose, target):
    return choose(target)[:1] if version == "one" else choose(target)


def place(target, used):
    """Where the references lay: "shorter 2" for references of fewer carbons, the nearer one 2 away."""
    n = target[1]
    side = "shorter" if max(used) < n else "longer" if min(used) > n else "both"
    return f"{side} {min(abs(i - n) for i in used)}"


def documents():
    crystal, transfer = (json.loads((ROOT / path).read_text()) for path in SOURCES)
    return {"crystal": crystal, "transfer": transfer}


def scores_of_the_rule():
    """Every score of the two versions of the rule on pure melting points, by its path in the score files.

    The files call the versions `fixed` and `damped`. A score without a version is a `damped` one. The other
    names are rival rules, and the scores of mixtures are not melting points of one structure."""
    found = {}

    def walk(node, path):
        if not isinstance(node, dict):
            return
        if "worst_K" in node:
            found[".".join(path)] = node
        for key, value in node.items():
            walk(value, [*path, key])

    for name, document in documents().items():
        walk(document, [name])
    rivals = {"copy", "linear", "increment", "reciprocal", "HS", "alkane_no_anchor", "measured_T"}
    mixtures = {"liquidus", "te_K", "last_K", "alkane_pairs", "biphenyl_pairs", "all_pairs", "post_reveal_transitions"}
    return {path: score for path, score in found.items() if not (rivals | mixtures) & set(path.split("."))}


def records():
    """name, version, source of the measurements, set-up in words, targets, choice of references, score, misses.

    The score is a path in the score files. `None` for the misses means that the study counted them without naming the
    structures."""
    crystal, transfer = documents().values()
    held, away = crystal["transfer"], transfer["diagnostics"]
    missed = [named(s) for s in held["bradley_misses"]]
    among = lambda library: ", ".join(f"C{i}" for i in library)
    polar = nearest(POLAR)
    both = "acids and alcohols together"
    yield ("even_one_bradley", "one", "Bradley", f"{both}, one reference, the nearest of {among(POLAR)}",
           EVEN, polar, "crystal.transfer.bradley.scores.fixed", None)
    # crystal_trial.py lists the C24 alcohol by the CAS number that has no WebBook value.
    assert crystal["webbook"]["missing"] == ["506514"]
    yield ("even_one_webbook", "one", "WebBook", f"{both} without the C24 alcohol, one reference, the nearest of {among(POLAR)}",
           [t for t in EVEN if t != ("alcohol", 24)], polar, "crystal.webbook.available.fixed", None)
    # These two are parts of the sets above, and worse than the whole.
    ends = [t for t in EVEN if t[1] in (6, 20, 22, 24)]
    yield ("even_ends_one_bradley", "one", "Bradley",
           f"{both}, one reference, the part of even_one_bradley for C6, C20, C22 and C24", ends, polar,
           "crystal.transfer.outside.scores.fixed", None)
    yield ("even_ends_one_webbook", "one", "WebBook",
           f"{both} without the C24 alcohol, one reference, the part of even_one_webbook for C6, C20, C22 and C24",
           [t for t in ends if t != ("alcohol", 24)], polar, "crystal.webbook.outside.fixed", None)
    yield ("even_two", "two", "Bradley", f"{both}, two references, the nearest of {among(POLAR)}",
           EVEN, polar, "crystal.transfer.bradley.scores.damped", missed)
    yield ("even_ends", "beyond", "Bradley", f"{both}, two references, the part of even_two for C6, C20, C22 and C24",
           ends, polar, "crystal.transfer.outside.scores.damped", missed)
    for near in (2, 4):
        yield (f"even_{near}_away", "beyond", "WebBook", f"{both}, two references, {near} and {near + 2} carbons longer",
               [t for t in EVEN if t[1] <= 14], lambda target, near=near: [target[1] + near, target[1] + near + 2],
               f"transfer.diagnostics.by_nearest_distance.{near}", [named(s) for s in away["distance_misses"][str(near)]])
    for family, library, lengths in (("alkane", ALKANES, range(6, 25)), ("alcohol", ODD, range(7, 20, 4))):
        targets = [(family, n) for n in lengths if n not in library]
        inside = [t for t in targets if place(t, nearest(library)(t)).startswith("both")]
        outside = [t for t in targets if t not in inside]
        label = family if family == "alkane" else "odd_alcohol"
        for source, title in (("bradley", "Bradley"), ("webbook", "WebBook")):
            scores = f"transfer.series.{source}.{family}"
            assert transfer["series"][source][family]["misses"] == [], "a miss of the two-reference rule"
            yield (f"{label}_one_{source}", "one", title, f"one reference, the nearest of {among(library)} of the same parity",
                   targets, nearest(library), f"{scores}.scores.fixed", None)
            yield (f"{label}_between_{source}", "between", title, f"two references around the target, from {among(library)}",
                   inside, nearest(library), f"{scores}.inside", [])
            yield (f"{label}_beyond_{source}", "beyond", title, f"two references on one side, from {among(library)}",
                   outside, nearest(library), f"{scores}.outside", [])
    joint, far = "crystal.transfer.joint.scores", nearest([14, 16, 18])
    middle = [("alcohol", n) for n in (8, 10, 12)]
    yield ("alcohol_gap_one_bradley", "one", "Bradley", "one longer reference, C14", middle, far, f"{joint}.fixed", None)
    yield ("alcohol_gap_one_ketone", "one", KETONES, "one longer reference, C14", middle, far,
           "crystal.ketones.joint.pure.fixed", None)
    yield ("alcohol_gap_two", "beyond", "Bradley", "two longer references, C14 and C16, the case that the damping was designed for", middle, far,
           f"{joint}.damped", [])
    yield ("short_one", "one", ACIDS, f"{both}, one longer reference, C12", SHORT, nearest([12, 14, 16, 18]),
           "crystal.exposed.short.tm_K.fixed", None)
    chosen = {"alkane": [18, 16], "alcohol": [16, 14]}
    mixed = [("alkane", 20), ("alkane", 24), ("alcohol", 18), ("alcohol", 20)]
    yield ("mixture_one", "one", MIXTURES, "alkanes and alcohols together, one shorter reference, C18 or C16",
           mixed, lambda target: chosen[target[0]], "transfer.mixture.pure.fixed", None)
    yield ("mixture_two", "beyond", MIXTURES,
           "alkanes and alcohols together, two shorter references, C16 and C18 or C14 and C16",
           mixed, lambda target: chosen[target[0]], "transfer.mixture.pure.damped", None)


def left_out():
    """The sets that are not listed because they add nothing: score, version, targets, choice of references."""
    longer = [("alcohol", n) for n in (8, 10, 12)]
    following = lambda target: [target[1] + 2, target[1] + 4]
    yield "crystal.ketones.next.pure.fixed", "one", longer, following
    yield "crystal.posthoc.pure.fixed", "one", longer, following
    yield "crystal.posthoc.pure.damped", "beyond", longer, following
    yield "crystal.exposed.short.tm_K.damped", "beyond", SHORT, nearest([12, 14, 16, 18])
    yield "crystal.webbook.familiar.fixed", "one", [t for t in EVEN if 8 <= t[1] <= 18], nearest(POLAR)


# Left out for another reason, by the start of the path.
NOT_LISTED = {
    "crystal.exposed.development.": "the versions for one and two references were chosen on these; the damping came later",
    "crystal.transfer.papers.": "counts eight structures sixteen times",
    "transfer.diagnostics.original_acid_misses.6.individual": "five measurements of one structure",
    "transfer.series.bradley.acid.": "odd acids are refused",
    "transfer.series.webbook.acid.": "odd acids are refused",
    "transfer.series.bradley.alkane.scores.damped": "listed in two parts, between and beyond",
    "transfer.series.webbook.alkane.scores.damped": "listed in two parts, between and beyond",
    "transfer.series.bradley.alcohol.scores.damped": "listed in two parts, between and beyond",
    "transfer.series.webbook.alcohol.scores.damped": "listed in two parts, between and beyond",
}


def quoted(values):
    return "[" + ", ".join(json.dumps(v) for v in values) + "]"


def chains(targets):
    return quoted(f"{family}:{n}" for family, n in targets)


def render():
    for path, b3 in SOURCES.items():
        assert digest(path) == b3, f"{path} has changed"
    out = [
        "# Written by past_errors.py from the score files of the study. Do not edit.",
        "# references: one, two (either side), between (the target lies between them) or beyond (both on one side).",
        "# placed: for each target, the side of its references and the distance of the nearer one in carbons.",
        "# No `misses` means that the study did not name the structures that missed by more than 3 K.",
        'schema = "fchem.neighbour-past-errors.v1"',
        'colour = "Estimated"',
        "admitted = false",
        "",
        "[sources]",
        *(f'{Path(path).stem.replace("-", "_")} = "{path} b3:{b3}"' for path, b3 in SOURCES.items()),
    ]
    recorded = scores_of_the_rule()
    for name, version, source, setup, targets, choose, score, misses in records():
        score = recorded[score]
        placed = [place(t, used(version, choose, t)) for t in targets]
        assert version != "between" or set(placed) == {"both 2"}, name
        assert version != "beyond" or not any(p.startswith("both") for p in placed), name
        assert score["n"] == len(targets), name
        assert misses is None or len(misses) == score["n"] - score["within_3K"] and set(misses) <= set(targets), name
        out += [
            "",
            f"[records.{name}]",
            f"targets = {chains(targets)}",
            f'references = "{version}"',
            f"placed = {quoted(placed)}",
            f'setup = "{setup}"',
            f'compared_with = "{source}"',
            f"mae_K = {score['mae_K']:.2f}",
            f"worst_K = {score['worst_K']:.2f}",
            f"within = {score['within_3K']}",
            f"count = {score['n']}",
            *([] if misses is None else [f"misses = {chains(misses)}"]),
        ]
    return "\n".join(out) + "\n"


def check(ours):
    """What is left out is not worse than what is listed, and the three scores of the frozen rule follow from the records."""
    recorded = scores_of_the_rule()
    named_here = [record[6] for record in records()] + [score for score, *_ in left_out()]
    assert len(named_here) == len(set(named_here))
    for path in recorded:
        reasons = [start for start in NOT_LISTED if path.startswith(start)]
        assert (path in named_here) + len(reasons) == 1, f"{path} is neither listed nor left out, or both"
    assert all(any(path.startswith(start) for path in recorded) for start in NOT_LISTED)
    for name, version, targets, choose in left_out():
        score = recorded[name]
        assert score["n"] == len(targets), name
        for target in targets:
            family = target[0]
            alike = {f"{family}:{n}" for n in range(target[1] % 2, 25, 2)}
            same = [(r, [p for t, p in zip(r["targets"], r["placed"]) if t in alike]) for r in ours.values()
                    if r["references"] in ((version, "two") if version == "beyond" else (version,))]
            same = [(r, placed) for r, placed in same if placed]
            assert score["worst_K"] <= max(r["worst_K"] for r, _ in same), (name, family)
            assert score["mae_K"] <= max(r["mae_K"] for r, _ in same), (name, family)
            assert score["within_3K"] / score["n"] >= min(r["within"] / r["count"] for r, _ in same), (name, family)
            assert place(target, used(version, choose, target)) in {p for _, placed in same for p in placed}, (name, target)
    rule = tomllib.loads((ROOT / RULE).read_text())
    assert rule["scoring"]["within_K"] == 3
    polar, two = rule["panels"]["even_bradley"], ours["even_two"]
    assert polar["references"] == POLAR and sorted(rule["panels"]["alkane_bradley"]["references"]) == ALKANES
    assert [two[k] for k in ("mae_K", "within", "count")] == [polar[k] for k in ("mae_K", "within", "count")]
    assert two["targets"] == [f"{family}:{n}" for family in polar["families"] for n in polar["targets"]]
    assert [m.replace(":", " C") for m in two["misses"]] == polar["misses"]
    for source in ("bradley", "webbook"):
        panel = rule["panels"][f"alkane_{source}"]
        parts = [ours[f"alkane_{version}_{source}"] for version in ("between", "beyond")]
        assert sum(p["count"] for p in parts) == panel["count"] and sum(p["within"] for p in parts) == panel["within"]
        mean = sum(p["mae_K"] * p["count"] for p in parts) / panel["count"]
        assert abs(mean - panel["mae_K"]) < 0.0101, (source, mean)
        scored = sorted(int(t.split(":")[1]) for p in parts for t in p["targets"])
        assert scored == rule["panels"]["alkane_bradley"]["targets"]


def main():
    text, path = render(), HERE / "past_errors.toml"
    ours = tomllib.loads(text)["records"]
    check(ours)
    if sys.argv[1:] == ["--write"]:
        path.write_text(text)
    elif sys.argv[1:]:
        sys.exit(__doc__)
    same = path.read_text() == text
    print("MATCH" if same else "DIFFERENT", len(ours), "records", len(text.encode()), "bytes")
    sys.exit(not same)


if __name__ == "__main__":
    main()
