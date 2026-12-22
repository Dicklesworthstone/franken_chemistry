"""Exposed neighbor-placement and reporting-range tests. Keep all original forecast locks intact."""

import sys
from collections import Counter, defaultdict
from decimal import Decimal, localcontext
from fractions import Fraction as F
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "lab-notebook/thermal-memory/extension")]
import acid_lineage as lineage
import crystal_score as original
import thermal
from acid_lineage import ACIDS, BOOK, K0, require
from thermal_comparison import melting_comparison
from thermal_estimates import DomainError, report

SCORES = "5d2987a0d556a208ab96c08123b3d2849be4ef15b126491df29abd2bfc862b26"
BOOK_SCORES = original.HERE / "crystal-scores.json"
QUARANTINE = Path("quarantine")
TOLERANCE = 3
trial = original.trial


def number(x):
    return F(str(x))


def decimal(x):
    with localcontext() as ctx:
        ctx.prec = 32
        text = format(Decimal(x.numerator) / Decimal(x.denominator), "f")
    require(F(text) == x)
    return text


def name(key):
    n, suffix = trial.chain(key)
    return ("acid" if suffix == "(=O)O" else "alcohol") + f"-C{n}"


def webbook(summary):
    """Lock the same parsed identities, aggregation modes, temperatures and missing entry as before."""
    evidence, temperatures = {}, {}
    for suffix, ids in trial.CAS.items():
        for n, cas in zip(range(6, 25, 2), ids, strict=True):
            key = "C" * n + suffix
            path = QUARANTINE / f"C{cas}.html"
            require(path.is_file() and path.stat().st_size < 2_000_000)
            evidence[cas] = original.webbook(path.read_text(encoding="utf8"), cas, key)
            _, t = evidence[cas]
            if t is not None:
                temperatures[key] = t
    require(original.fingerprint(evidence) == summary["observations_sha256"])
    require(len(temperatures) == 19 and summary["missing"] == ["506514"])
    return temperatures


def predict(key, anchors, supplement, withheld=(), *, greedy=False):
    """Keep the failed nearest-two experiment distinct from selecting a legal pair."""
    eligible = {k: v for k, v in (supplement | anchors).items() if k != key and k not in withheld}
    if greedy:
        refs = trial.neighbors(key, eligible)
        return number(thermal.melting(key, refs)["tm_K"]), tuple(refs)
    result = thermal.melting_neighbors(key, anchors, supplement_K=supplement, withheld=list(withheld))
    refs = {r["smiles"]: eligible[r["smiles"]] for r in result["selected"]}
    if not withheld:
        require(tuple(refs) == tuple(trial.neighbors(key, eligible)))
    require(result["tm_K"] == thermal.melting(key, refs)["tm_K"])
    return number(result["tm_K"]), tuple(refs)


def panel(labels, frozen, alternative, required):
    """Keep exact mean errors until every decision has been made, even for sub-ULP margins."""
    require(len(labels) == required and required > 0)
    by_structure = defaultdict(list)
    for key, t in labels:
        observed = number(t)
        by_structure[key].append((number(frozen[key]) - observed, number(alternative[key]) - observed))
    require(len(by_structure) >= 2)  # Omitting one structure must leave a nonempty comparison.
    pairs = [pair for values in by_structure.values() for pair in values]

    def stats(column):
        errors = [abs(pair[column]) for pair in pairs]
        return {
            "mae_K": sum(errors) / required,
            "within_3K": sum(e <= TOLERANCE for e in errors),
            "worst_K": float(max(errors)),
        }

    def change(rows):
        return sum(abs(a) - abs(b) for a, b in rows) / len(rows)

    shifts = {name(k): change(rows) for k, rows in by_structure.items()}
    require(len(shifts) == len(by_structure))
    omissions = [
        float(change([pair for k, v in by_structure.items() if k != omit for pair in v]))
        for omit in by_structure
    ]
    return {
        "rows": required,
        "structures": len(shifts),
        "frozen": stats(0),
        "supplemented": stats(1),
        "improved_rows": sum(abs(b) < abs(a) for a, b in pairs),
        "worse_rows": sum(abs(b) > abs(a) for a, b in pairs),
        "lost_hits": sum(abs(a) <= TOLERANCE < abs(b) for a, b in pairs),
        "gained_hits": sum(abs(b) <= TOLERANCE < abs(a) for a, b in pairs),
        "mae_reduction_by_structure_K": {k: float(v) for k, v in shifts.items() if v},
        "omit_one_structure_mae_reduction_K": [min(omissions), max(omissions)],
    }


def display_stats(stats):
    """Use the historical JSON number format only when emitting the report."""
    return dict(stats, mae_K=float(stats["mae_K"]))


def ten_percent_better(stats):
    return 10 * number(stats["supplemented"]["mae_K"]) <= 9 * number(stats["frozen"]["mae_K"])


def paired_gaps(targets, anchors, web, *, greedy):
    """Hold out adjacent pairs across both sources. A refusal is a loss of coverage."""
    results, predictions = {}, []
    for label, extra in (("base", {}), ("supplemented", web)):
        values, refused = {}, {}
        for key in targets:
            n, suffix = trial.chain(key)
            first = n - (n - 6) % 4
            excluded = ["C" * i + suffix for i in (first, first + 2)]
            try:
                values[key], _ = predict(key, anchors, extra, excluded, greedy=greedy)
            except DomainError as exc:
                if exc.detail["cause"] not in ("references too remote", "no eligible pair after withholding"):
                    raise
                refused[name(key)] = exc.detail
        require(values and len(values) + len(refused) == len(targets))
        errors = [abs(t - targets[k]) for k, t in values.items()]
        results[label] = {
            "predicted": len(values),
            "refused": refused,
            "mae_on_covered_K": float(sum(errors) / len(errors)),
            "within_3K": sum(e <= TOLERANCE for e in errors),
        }
        predictions.append(values)
    a, b = predictions
    shared = [(k, t) for k, t in targets.items() if k in a and k in b]
    paired = panel(shared, a, b, len(shared))
    results["common"] = {
        "rows": len(shared),
        "base": display_stats(paired["frozen"]),
        "supplemented": display_stats(paired["supplemented"]),
        "lost_hits": paired["lost_hits"],
        "gained_hits": paired["gained_hits"],
    }
    results["full_screen_passed"] = (
        len(shared) == len(targets) and not paired["lost_hits"] and ten_percent_better(paired)
    )
    return results


def compare_reports(key, prediction, records, replacements):
    """Use the original record identifiers. A documented source interval replaces its midpoint once."""
    forecast = {"smiles": key, "span_K": [decimal(prediction)] * 2, "id": original.TRANSFER_LOCK}
    rows = []
    require(replacements.keys() <= records.keys())
    for record, value in records.items():
        limits = replacements.get(record, (value, value))
        require(sum(limits) / 2 == value)
        kind = "reported_range" if record in replacements else "reported_point"
        rows.append({"id": str(record), "smiles": key, "kind": kind, "span_K": list(map(decimal, limits))})
    return melting_comparison(
        basis="reported", forecast=forecast, observations=rows, tolerance_K=str(TOLERANCE)
    )


def from_bradley(frozen):
    """Replay the unmodified membership parser, joining to exact workbook decimals by release key."""
    tables = {k: lineage.read_table(k)[0] for k in lineage.HEADERS}
    c22, bounds = lineage.trace(tables, lineage.check_pages())
    raw, _ = lineage.unique(tables[BOOK], "key")
    original_rows = original.bradley_records(frozen)
    records = {}
    for key, group in original_rows.items():
        values = {}
        for row in group:
            i = row["record"]
            source = raw[str(i)]
            require(i not in values and not lineage.flagged(source))
            t = lineage.celsius(source["mpC"])
            require(float(t) + 273.15 == row["value_K"])
            values[i] = t + K0
        records[key] = values
    require(len(records) == 20 and sum(map(len, records.values())) == 66)
    require(len(set().union(*records.values())) == 66)
    require(records[ACIDS[22]] == {i: t + K0 for i, t in c22.items()})
    return records, {i: tuple(t + K0 for t in bounds) for i in (6406, 15763)}


def screen(panels):
    b, w, p = (panels[k] for k in ("bradley", "webbook", "papers"))
    return {
        "bradley_reduction_at_least_10pct": ten_percent_better(b),
        "webbook_improved": w["supplemented"]["mae_K"] < w["frozen"]["mae_K"],
        "papers_no_worse": p["supplemented"]["mae_K"] <= p["frozen"]["mae_K"],
        "hits_preserved_per_panel": all(
            s["supplemented"]["within_3K"] >= s["frozen"]["within_3K"] for s in (b, w, p)
        ),
    }


def run():
    t22 = lineage.locked_temperature()
    old = original.document(original.pinned(BOOK_SCORES, SCORES))
    transfer = original.transfer.forecast()
    require(original.fingerprint(transfer) == original.TRANSFER_LOCK == old["transfer"]["forecast_sha256"])
    frozen = {k: number(r["damped"]) for k, r in transfer["panel"].items()}
    require(len(frozen) == 20 and frozen[ACIDS[22]] == t22)
    cards, _ = original.library()
    anchors = {k: c.tm_K for k, c in cards.items()}
    web = webbook(old["webbook"])
    alternative, additions = {}, {}
    for key, t in frozen.items():
        base, pair = predict(key, anchors, {})
        require(base == t)
        alternative[key], refs = predict(key, anchors, web)
        if pair != refs:
            additions[name(key)] = [name(r) for r in refs if r not in anchors]
    records, ranges = from_bradley(frozen)
    targets = {k: median(list(group.values())) for k, group in records.items()}
    # Check each paper digest before extraction as well as on the bytes the original parser consumed.
    for doi, digest in old["transfer"]["paper_sha256"].items():
        original.pinned(QUARANTINE / (doi.split("/")[-1] + ".json"), digest)
    hashes, papers = original.paper_values(frozen)
    require(hashes == old["transfer"]["paper_sha256"] and len({k for k, _ in papers}) == 8)
    panels = {
        "bradley": panel(list(targets.items()), frozen, alternative, 20),
        "webbook": panel([(k, number(v)) for k, v in web.items()], frozen, alternative, 19),
        "papers": panel([(k, number(v)) for k, v in papers], frozen, alternative, 16),
    }
    for label in ("bradley", "papers"):
        previous = old["transfer"][label]["scores"]["damped"]
        require(panels[label]["frozen"]["within_3K"] == previous["within_3K"])
        require(abs(panels[label]["frozen"]["mae_K"] - previous["mae_K"]) < 1e-10)
    misses = {k for k, t in targets.items() if abs(t - frozen[k]) > TOLERANCE}
    require(misses == set(old["transfer"]["bradley_misses"]) == set(ACIDS.values()))
    points = {k: compare_reports(k, frozen[k], r, {}) for k, r in records.items()}
    restored = compare_reports(ACIDS[22], t22, records[ACIDS[22]], ranges)
    criteria = screen(panels)
    for summary in panels.values():
        for method in ("frozen", "supplemented"):
            summary[method] = display_stats(summary[method])
    return report(
        original_forecast_sha256=original.TRANSFER_LOCK,
        original_scores_sha256=SCORES,
        webbook_observations_sha256=old["webbook"]["observations_sha256"],
        target_count=len(frozen),
        source_rows=sum(map(len, records.values())),
        additional_anchors=additions,
        additional_structures=len(set().union(*additions.values())),
        panels=panels,
        criteria=criteria,
        screen_passed=all(criteria.values()),
        paired_gaps=paired_gaps(targets, anchors, web, greedy=True),
        eligible_pairs=paired_gaps(targets, anchors, web, greedy=False),
        original_misses={
            name(k): {
                "frozen_K": float(frozen[k]),
                "supplemented_K": float(alternative[k]),
                "frozen_minus_bradley_K": float(frozen[k] - targets[k]),
                "supplemented_minus_bradley_K": float(alternative[k] - targets[k]),
                "frozen_minus_webbook_K": float(frozen[k] - number(web[k])),
                "supplemented_minus_webbook_K": float(alternative[k] - number(web[k])),
            }
            for k in misses
        },
        individual_points={
            "verdicts": dict(Counter(s["verdict"] for s in points.values())),
            "row_verdicts": dict(Counter(r["verdict"] for s in points.values() for r in s["observations"])),
            "impossible": sorted(name(k) for k, s in points.items() if s["point_cover_K"] is None),
            "mixed": sorted(name(k) for k, s in points.items() if s["verdict"] == "unresolved"),
        },
        c22={
            "point_cover_K": points[ACIDS[22]]["point_cover_K"],
            "with_ranges_cover_K": restored["point_cover_K"],
            "with_ranges_minimum_worst_error_K": restored["minimum_worst_error_K"],
            "records": {
                r["id"]: {k: r[k] for k in ("kind", "signed_error_K", "verdict")}
                for r in restored["observations"]
            },
        },
        limits="Exposed comparisons across overlapping sources. No matched lot or endpoint, no historical rescore.",
    )


if __name__ == "__main__":
    sys.exit(lineage.main(run))
