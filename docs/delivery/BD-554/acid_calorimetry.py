"""Check two previously unscored DSC sources against both locked, measurement-assisted forecasts."""

import json
import re
import sys
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import acid_comparison as study
import acid_endpoints as endpoints
import acid_lineage as lineage
from thermal_estimates import check, report

KNOTHE = "Knothe-Dunn-2009.pdf"
ROBSON = "UCL-10105047.pdf"
PDFS = {
    KNOTHE: "f56d7f3a76e002239eedd37721b3d070d726cd519883724e592e49e3bb3cbcb9",
    ROBSON: "747a1c89592b1afaedeabe2fdef0b77bdb0b47197fead0f1382cc7c1344fb929",
}
FORECASTS = "28e9cde1b8a49573b4e709f554a66225b23c047c9bf05fc8354a5fb10be33ed3"
FIX = "Check the original PDF editions and tables, Poppler pdftotext, and the locked forecast inputs."
CHAINS = (12, 14, 16, 18, 20, 22)


def require(ok):
    check(ok, "DSC archive, endpoint or forecast changed", FIX)


def acid(n):
    return "C" * n + "(=O)O"


def predictions():
    lineage.locked_temperature()
    original = study.original
    panel = original.transfer.forecast()["panel"]
    scores = original.document(original.pinned(study.BOOK_SCORES, study.SCORES))
    web = study.webbook(scores["webbook"])
    anchors = {k: c.tm_K for k, c in original.library()[0].items()}
    rows = {}
    for key, estimate in panel.items():
        t, refs = study.predict(key, anchors, web)
        rows[study.name(key)] = {
            "frozen": str(estimate["damped"]),
            "supplemented": study.decimal(t),
            "references": [study.name(x) for x in refs],
        }
    archive = (json.dumps(rows, sort_keys=True, indent=2) + "\n").encode()
    require(sha256(archive).hexdigest() == FORECASTS)
    return [{key: F(rows[study.name(key)][method]) for key in panel} for method in ("frozen", "supplemented")]


def pages(filename, last):
    path = study.QUARANTINE / filename
    require(path.is_file() and path.stat().st_size < 20_000_000)
    return endpoints.pages(study.original.pinned(path, PDFS[filename]), last)


def knothe(p):
    """Table 4 (not the literature compilation). First column, principal acid peaks only."""
    require("10.1007/s11746-009-1423-2" in p[1] and "98–99%" in p[2] and "Q2000" in p[2])
    require("holding for 30 min" in p[4] and "heating at 5 °C/min" in p[4])
    require("peak melting temperature is given" in p[6] and "as MP in Tables 4" in p[6])
    table = p[8]
    require("Table 4 Melting points (°C)" in table and "Chain Acid Methyl ester" in table)
    require("Secondary peaks" in table and "italicized" in table)
    # The pinned page was checked visually. Second acid peaks are italicized for C12 and C14.
    entries = re.findall(r"(?<!\S)([0-9]+):0 ([0-9]+\.[0-9]{2}) \([0-9.]+\)(,?)", table)
    require([int(n) for n, _, _ in entries] == list(range(8, 25)))
    require([int(n) for n, _, comma in entries if comma and int(n) % 2 == 0] == [12, 14])
    return {acid(int(n)): F(t) + lineage.K0 for n, t, _ in entries if int(n) % 2 == 0}


def robson(p):
    """The second C18 column is an expressly identified blend. Preserve it as a separate control."""
    require("Hazel Jane Robson" in p[1] and "1998" in p[1])
    require("Pristerene 9558" in p[75] and "45.0 45.0" in p[75] and "Prifrac 2980" in p[75])
    require("2989 (behenic acid 85-90%)" in p[75] and "Unichema" in p[75] and "Perkin-Elmer DSC7" in p[150])
    table = p[157]
    require("10°C min" in table and "Table 5.4." in table and "eutectic mix" in table)
    require(re.search(r"Lauric Myristic Palmitic Stearic\S* Stearic\S* Arachidic Behenic", table))
    traces, blend = {}, {}
    for event in ("Onset", "Peak"):
        matches = re.findall(event + r" *°C((?: [0-9]{2}\.[0-9]{2})+) ±", table)
        require(len(matches) == 1)
        values = [F(t) + lineage.K0 for t in matches[0].split()]
        require(len(values) == 7)
        blend[event] = values[4]
        traces[event] = {acid(i): t for i, t in zip(CHAINS, values[:4] + values[5:], strict=True)}
    require(
        all(traces["Onset"][k] <= t for k, t in traces["Peak"].items()) and blend["Onset"] <= blend["Peak"]
    )
    return traces, blend


def compare(labels, baseline, supplement):
    n = len(labels)
    c22 = acid(22)
    require(n >= 4 and c22 in labels and labels.keys() <= baseline.keys() & supplement.keys())
    summary = study.panel(list(labels.items()), baseline, supplement, n)
    old, new = baseline[c22] - labels[c22], supplement[c22] - labels[c22]
    original, added = summary["frozen"], summary["supplemented"]
    metrics = {
        "mae_at_most_2K": added["mae_K"] <= 2,
        "at_least_three_quarters_within_3K": 4 * added["within_3K"] >= 3 * n,
        "mae_no_worse": added["mae_K"] <= original["mae_K"],
    }
    return {
        "n": n,
        "frozen": study.display_stats(original),
        "supplemented": study.display_stats(added),
        "frozen_minus_C22_K": float(old),
        "supplemented_minus_C22_K": float(new),
        "criteria": metrics,
        "screen_passed": all(metrics.values()),
    }


def run():
    baseline, supplement = predictions()
    primary = knothe(pages(KNOTHE, 8))
    traces, blend = robson(pages(ROBSON, 157))
    c22 = acid(22)
    require(set(primary) == {acid(i) for i in range(8, 25, 2)})
    controls = {}
    for event, labels in traces.items():
        controls[event] = {
            "C18_grade_difference_K": float(labels[acid(18)] - blend[event]),
            "supplemented_minus_C18_blend_K": float(supplement[acid(18)] - blend[event]),
        }
    return report(
        archive_sha256=PDFS,
        predictions_sha256=FORECASTS,
        knothe_peak=compare(primary, baseline, supplement),
        robson={event: compare(labels, baseline, supplement) for event, labels in traces.items()},
        C18_blend_control=controls,
        C22_peak_difference_between_sources_K=float(primary[c22] - traces["Peak"][c22]),
        C22_peak_minus_onset_same_grade_K=float(traces["Peak"][c22] - traces["Onset"][c22]),
        C22_confirmed_at_least_99pct=0,
        matched_C22_lot_pairs=0,
        limits="Source transfer only. No C22-specific >=99% assay in these two sources. No historical lot, "
        "matched pressure, phase history, or clear-melt measurement identified.",
    )


if __name__ == "__main__":
    sys.exit(lineage.main(run))
