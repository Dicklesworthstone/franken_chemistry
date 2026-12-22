"""Compare printed C22 onsets and peaks. Only the paper and the ThermoML record describe the same study."""

import csv
import re
import subprocess
import sys
from collections import Counter
from dataclasses import dataclass
from fractions import Fraction
from io import StringIO
from pathlib import Path
from unicodedata import normalize

sys.path.insert(0, str(Path(__file__).resolve().parent))
import acid_lineage as lineage
from crystal_score import document, pinned
from thermal_estimates import check, report

PINS = {
    "ghent-6935175.pdf": "d2f01c6c8b2642d0418e6522f5118e46b37ac10d162608af5f56edc2f686f086",
    "vervaeck-checked.tsv": "330ef4dd06a5888fea2688dd1a9d2d3655da3231748d8207a2504ed1aebd3d13",
    "wilson-2017.pdf": "493192f4122915ec9989694f518faa0cc18848f22b46c12deb436cd272f64394",
    "je300902c.json": "8225a4236ee6406207479c0e30143ae5d4c0e2229dfea8f23eb4453ceb5d2c7c",
}
CONTROLS = ((65, "C"), (96, "C"), (125, "BA"), (129, "C"), (153, "BA"), (167, "unprocessed"))
COOLED = tuple((167, name) for name in ("quench", "tower", "nozzle250", "nozzle400"))
FIX = "Check the two original PDFs, the ThermoML record, the ten figure labels and the pdftotext installation."


def require(ok):
    check(ok, "C22 endpoint source check failed", FIX)


def read(name):
    path = Path("quarantine") / name
    require(path.is_file() and path.stat().st_size < 7_000_000)
    return pinned(path, PINS[name])


def pages(pdf, last):
    raw = subprocess.run(
        ["pdftotext", "-layout", "-l", str(last), "-", "-"], input=pdf, capture_output=True, check=True, timeout=20
    ).stdout
    return {i: " ".join(normalize("NFKC", page).split()) for i, page in enumerate(raw.decode().split("\f"), 1)}


@dataclass(frozen=True)
class Reference:
    onset_K: Fraction
    mass_fraction: Fraction
    upper_J_g: Fraction


def wilson_reference():
    """Join the fusion column to ThermoML by property, chemical and units, never the low solid peak."""
    paper = pages(read("wilson-2017.pdf"), 4)
    text = paper[2]
    require(
        "10.1021/je300902c" in text
        and "Perkin-Elmer DSC-7" in text
        and "5 K·min−1 in hermetically sealed aluminum pans" in text
        and "overlapping transitions" in text
        and "a shoulder" in paper[4]
    )
    assay = re.search(r"112-85-6 docosanoic acid \(behenic acid, \(c\)\) Supelco (0\.\d+)", text)
    require(assay and "analyzed by gas chromatography" in text)
    table = text.split("Table 2. A Summary")[1]
    require("Reported as onset temperatures" in table and "standard deviations" in table)
    # Columns in Table 2 are solid T, solid heat, fusion T, fusion heat. SDs stay separate.
    averages = re.findall(r"(\d+\.\d+) ± \d+\.\d+", table.split("avg ")[1])
    require(len(averages) == 4)
    doc = document(read("je300902c.json"))
    require(doc["Citation"]["sDOI"] == "10.1021/je300902c")
    (species,) = [r for r in doc["Compound"] if r["sStandardInChIKey"] == "UKMSUNONTOPOIO-UHFFFAOYSA-N"]
    require(species["sFormulaMolec"] == "C22H44O2")
    # Same nominal atomic weights as thermal-memory/predict.py, in g/mol.
    mass = Fraction(22 * 12011 + 44 * 1008 + 2 * 15999, 1000)
    (sample,) = species["Sample"]
    (purity,) = sample["purity"]
    require(
        purity["eAnalMeth"] == ["Gas chromatography"]
        and Fraction(str(purity["nPurityMass"])) == 100 * Fraction(assay[1])
    )
    group_ids = (27, 30, 28, 29)
    heat = "Molar enthalpy of transition or fusion, kJ/mol"
    names = ("Triple point temperature, K", heat, "Normal melting temperature, K", heat)
    upper = Fraction(0)
    for index, name, reading in zip(group_ids, names, averages, strict=True):
        group = doc["PureOrMixtureData"][index - 1]
        (component,) = group["Component"]
        (prop,) = group["Property"]
        (row,) = group["NumValues"]
        (value,) = row["PropertyValue"]
        require(
            group["nPureOrMixtureDataNumber"] == index
            and component["RegNum"] == species["RegNum"]
            and prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"] == name
            and value["nPropNumber"] == prop["nPropNumber"]
            and Fraction(str(value["nPropValue"])) == Fraction(reading)
        )
        if name == heat:
            expanded = value["CombinedUncertainty"]
            assignment = prop["CombinedUncertainty"]
            width = Fraction(str(expanded["nCombExpandUncertValue"]))
            phases = {"Crystal", "Liquid"} if index == 29 else {"Crystal 1", "Crystal 2"}
            require(
                {v["ePhase"] for v in group["PhaseID"]} == phases | {"Air at 1 atmosphere"}
                and assignment["nCombUncertLevOfConfid"] == 95
                and expanded["nCombUncertAssessNum"] == assignment["nCombUncertAssessNum"]
                and 0 < width < Fraction(reading)
            )
            upper += Fraction(reading) + width
    return Reference(Fraction(averages[2]), Fraction(assay[1]), 1000 * upper / mass)


def verify_figures():
    """Verify the publication context. The graph labels require a separate manual transcription."""
    text = pages(read("ghent-6935175.pdf"), 167)
    for page in (53, 83, 111, 141):
        require("Radiacid 0560" in text[page] and "Oleon" in text[page] and "C22 purity of 89%" in text[page])
    for page in (56, 87, 114, 144):
        require("heating rate of 2°C/min" in text[page].replace("2 °C", "2°C"))
    for page, endpoint in ((56, "onset"), (88, "onset"), (114, "peak")):
        require(f"reported as {endpoint} temperatures" in text[page])
    for page, number in ((65, 4), (96, 7), (125, 6), (129, 11), (153, 9), (167, 22)):
        require(re.search(rf"Figure {number}\. M?DSC thermograms of ", text[page]))
    require("quench cooled in liquid nitrogen" in text[141] and "unprocessed behenic acid" in text[166])


@dataclass(frozen=True)
class Labels:
    onset: Fraction
    peak: Fraction
    heat: Fraction


def annotations(raw):
    reader = csv.reader(StringIO(raw.decode("ascii")), delimiter="\t", strict=True)
    require(next(reader) == ["page", "trace", "onset_C", "peak_C", "heat_J_g"])
    records = {}
    for key, row in zip(CONTROLS + COOLED, reader, strict=True):
        require(row[:2] == [str(key[0]), key[1]] and len(row) == 5)
        require(
            all(re.fullmatch(r"[0-9]+\.[0-9]{2}", v) for v in row[2:4]) and re.fullmatch(r"[0-9]+\.[0-9]", row[4])
        )
        record = Labels(*map(Fraction, row[2:]))
        require(0 < record.onset < record.peak < 100 and record.heat > 0)
        records[key] = record
    return records


def span(values):
    return max(values) - min(values)


def endpoints(labels, forecast, reference):
    """Temperatures here are all in K. Use exact comparisons even for decimal ties."""

    def compare(t):
        error = forecast - t
        return {
            "signed_error_K": float(error),
            "within_3K": abs(error) <= 3,
            "decision_sensitive_to_0.1K": abs(error) - Fraction("0.1") <= 3 < abs(error) + Fraction("0.1"),
        }

    start = labels.onset + lineage.K0
    first = compare(start)
    peak = compare(labels.peak + lineage.K0)
    return {
        "onset": first,
        "peak": peak,
        "decision_differs": first["within_3K"] != peak["within_3K"],
        "peak_minus_onset_K": float(labels.peak - labels.onset),
        "other_study_onset_minus_onset_K": float(reference - start),
    }


def analyze(records, forecast, reference):
    require(set(records) == set(CONTROLS + COOLED))
    counts = Counter(records[key] for key in CONTROLS)
    details = {f"{p}/{name}": endpoints(row, forecast, reference) for (p, name), row in records.items()}
    controls = [endpoints(item, forecast, reference) for item in counts]
    cooled = [records[key] for key in COOLED]
    return {
        "comparison_by_figure": details,
        "printed_controls": len(CONTROLS),
        "distinct_control_label_triples": len(counts),
        "control_multiplicities": sorted(counts.values()),
        "switches_by_figure": sum(r["decision_differs"] for r in details.values()),
        "switches_by_distinct_control_labels": sum(r["decision_differs"] for r in controls),
        "cooling_histories": len(cooled),
        "cooled_onset_span_K": float(span([r.onset for r in cooled])),
        "cooled_peak_span_K": float(span([r.peak for r in cooled])),
        "cooled_peaks_within_3K": sum(abs(forecast - lineage.K0 - r.peak) <= 3 for r in cooled),
        "minimum_peak_minus_onset_K": float(min(r.peak - r.onset for r in records.values())),
        "signed_error_vs_high_grade_onset_K": float(forecast - reference),
    }


def dilution(records, reference):
    """Test even 100% active mass. No conversion from apparent area to a specimen assay."""
    require(
        set(records) == set(CONTROLS + COOLED) and 0 < reference.mass_fraction <= 1 and reference.upper_J_g > 0
    )
    half_unit = Fraction("0.05")
    stressed = Fraction("0.95")
    controls = [r.heat - half_unit for r in {records[k] for k in CONTROLS}]
    processed = [records[k].heat - half_unit for k in COOLED]
    require(min(controls + processed) > 0)

    def compare(limit):
        nearest = min(processed)
        return {
            "upper_J_g": float(limit),
            "distinct_controls_above": sum(x > limit for x in controls),
            "cooled_above": sum(x > limit for x in processed),
            "cooled_above_after_5pct_reduction": sum(x * stressed > limit for x in processed),
            "minimum_cooled_excess_after_5pct_J_g": float(nearest * stressed - limit),
            "minimum_cooled_reduction_fraction_to_reach_cap": float(max(0, 1 - limit / nearest)),
        }

    return {
        "distinct_controls": len(controls),
        "cooled": len(processed),
        "reported_basis": compare(reference.upper_J_g),
        "hypothetical_inert_reference_remainder": compare(reference.upper_J_g / reference.mass_fraction),
    }


def run(*, heat=False):
    lineage.require(__debug__)
    reference = wilson_reference()
    verify_figures()
    records = annotations(read("vervaeck-checked.tsv"))
    if heat:
        return report(
            archive_sha256=PINS,
            comparison=dilution(records, reference),
            limits="Inert remainder with transferable transition heats and no excess or heat capacity terms. "
            "No matching of pressure, calibration, baselines or phase history. No composition inferred.",
        )
    return report(
        archive_sha256=PINS,
        transfer_sha256=lineage.TRANSFER_LOCK,
        comparison=analyze(records, lineage.locked_temperature(), reference.onset_K),
        pressure_matched=False,
        clear_melt_recorded=False,
        historical_lot_linked=False,
        limits="Printed annotations and an illustrative sensitivity only. Neither independent lots nor a purity effect.",
    )


if __name__ == "__main__":
    sys.exit(lineage.main(run, variants={"--heat": lambda: run(heat=True)}))
