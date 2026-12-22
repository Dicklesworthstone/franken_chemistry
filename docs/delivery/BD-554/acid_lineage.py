"""Replay the C22 source joins and retrospective controls using local, pinned archives only."""

import csv
import json
import re
import subprocess
import sys
from collections import Counter
from fractions import Fraction
from io import BytesIO, StringIO
from pathlib import Path
from statistics import median
from urllib.parse import urlsplit
from xml.etree import ElementTree
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "lab-notebook/thermal-memory/extension")]
from acid_equilibrium import ACIDS, required_activities
from crystal_score import TRANSFER_LOCK, document, fingerprint, pinned, transfer
from mask import STUDIES as REFERENCE_STUDIES
from thermal_estimates import DomainError, check, report

FIX = "Restore the specified unmodified archives under quarantine/ and replay with Python assertions enabled."
CAS, ID, SKU = "112-85-6", "7923", "A12850"
ALIASES = {ACIDS[22], "O=C(O)" + "C" * 21, "C" * 22 + "(O)=O"}
K0 = Fraction("273.15")
ALFA, AC = "AlfaAesar_AllSimpleMPSingleNumbers.xlsx", "AlfaAesarCurated.xlsx"
OX, OC = "OxfordMSDSOriginal.csv", "OxfordMSDSCurated.csv"
PROP, PC = "PhysPropMPOriginal.xlsx", "PhysPropMPCurated.xlsx"
BOOK = "BradleyMeltingPointDataset.xlsx"
PTCL = "f93dff13918c28b6d1aac890fb3e9394078801f97a61fb9f5c43805fb2574b3b"
PINS = {
    "download.php": "c8848c55eeee57dc496995d1bfab603a257016c6c4bfcf9b082fb2326963d845",
    "Oxford2008.html": PTCL,
    "Oxford2010.html": PTCL,
    ALFA: "82b4fa365dfcf91c935a57bffb635b06ee5c707d94922b3c7a9fa6108dcb50f6",
    AC: "2a4f84d0cb6f1ef5f140d52e78ff8e57f597809bde246b43091d30b40fbe471c",
    OX: "635b29b978d8cc127d6486362647632fd0524749a4b98b322a2efc450d0e025f",
    OC: "fbf36362537ff9d15b3625ff245a3e6670297e5d80f09d4a91c175547ea9c2ec",
    PROP: "9095627ae2116fcc3d0576797180c4385e029bbfb9824f5fac723c2cddf9f6ca",
    PC: "45c1b399d33eb90c5887d2a2c5e891540a6f2624f7dfacd396ec84689ffb4d05",
    BOOK: transfer.BRADLEY,
}
HEADERS = {
    ALFA: "DSSTK|DSDESC|DSPURE|DCMELT|mpC|DCCAS|Catalog Page",
    AC: "name|SMILES|mpC|CSID|link|source|Stock Number|CAS Number",
    OX: "Structure(SMILES)|CSID|.CSCALC.RecID|MP|English IUPAC Name",
    OC: "key|name|SMILES|mpC|CSID|link|source",
    PROP: "Structure(SMILES)|MP_Ref|NAME|InChIKey|MP|InChI|CAS|CSID",
    PC: "MP_Ref|Structure(SMILES)|NAME|InChIKey|MP|InChI|CAS|CSID|sort|sort",
    BOOK: "key|name|smiles|mpC|csid|link|source|donotuse|donotusebecause",
}


def require(ok):
    check(ok, "C22 archive, identity or transfer check failed", FIX)


def archive(name):
    path = Path("quarantine") / name
    require(path.is_file() and path.stat().st_size < 3_000_000)
    return pinned(path, PINS[name])


def xlsx(raw, width):
    """Read cached cells in these digest-checked first sheets. Never evaluate formulas."""
    with ZipFile(BytesIO(raw)) as book:
        strings = ["".join(s.itertext()) for s in ElementTree.fromstring(book.read("xl/sharedStrings.xml"))]
        xml = book.read("xl/worksheets/sheet1.xml")
    for row in ElementTree.fromstring(xml).iterfind(".//{*}row"):
        fields = [""] * width
        seen = set()
        for cell in row.findall("{*}c"):
            ref = cell.get("r")
            require(ref and ref[1:] == row.get("r") and ref[0] in "ABCDEFGHIJ"[:width] and ref not in seen)
            seen.add(ref)
            value = cell.findtext("{*}v", "")
            kind = cell.get("t", "n")
            require(kind in ("s", "n", "str"))
            if kind == "s":
                require(value.isdecimal() and int(value) < len(strings))
                value = strings[int(value)]
            fields[ord(ref[0]) - ord("A")] = value
        yield fields


def read_table(name):
    raw = archive(name)
    labels = HEADERS[name].split("|")
    rows = (
        csv.reader(StringIO(raw.decode("utf-8-sig"), newline=""), strict=True)
        if name.endswith(".csv")
        else xlsx(raw, len(labels))
    )
    require(next(rows) == labels)
    data, short = [], Counter()
    for row in rows:
        if name == OX and len(row) in (3, 4):
            # Missing leading fields can put a record number in the CSID column. Never pad.
            short[len(row)] += 1
            continue
        require(len(row) == len(labels))
        # Ignore the two duplicate sort columns in the curated PHYSPROP sheet.
        if name == PC:
            row = row[:-2]
        data.append(dict(zip(labels[: len(row)], row, strict=True)))
    return data, dict(short)


def celsius(text):
    require(re.fullmatch(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[Ee][+-]?[0-9]+)?", text))
    return Fraction(text)


def limits(text, *, oxford=False):
    suffix = "C" if oxford else "°?"
    match = re.fullmatch(r" *([0-9]+) *- *([0-9]+) *" + suffix + " *", text)
    if match:
        lo, hi = map(int, match.groups())
        if lo < hi:
            return lo, hi
    return None


def midpoint(bounds):
    return Fraction(sum(bounds), 2)


def csid(token):
    return re.fullmatch(r"[1-9][0-9]*", token) is not None


def unique(rows, field, accept=csid):
    """Count duplicate rows before testing agreement. Never choose the closest value."""
    counts = Counter(r[field] for r in rows if accept(r[field]))
    index = {r[field]: r for r in rows if counts[r[field]] == 1}
    return index, {
        "total": len(rows),
        "invalid": len(rows) - counts.total(),
        "duplicate_rows": counts.total() - len(index),
        "unique": len(index),
    }


def source(row):
    if urlsplit(row["link"]).hostname == "msds.chem.ox.ac.uk":
        return "Oxford"
    return {"Alfa Aesar": "Alfa", "PHYSPROP": "PHYSPROP"}.get(row["source"])


def flagged(row):
    return bool(row["donotuse"] or row["donotusebecause"])


def target(row):
    return row["csid"] == ID or row["smiles"] in ALIASES


def compare(rows, field):
    counts, groups = {}, []
    for label in ("Alfa", "Oxford", "PHYSPROP"):
        records = [r for r in rows if source(r) == label]
        usable = [r for r in records if not flagged(r) and not target(r)]
        index, summary = unique(usable, field, csid if field == "csid" else str.strip)
        counts[label] = dict(
            summary,
            source_rows=len(records),
            flagged=sum(map(flagged, records)),
            target=sum(target(r) and not flagged(r) for r in records),
        )
        groups.append(index)
    alfa, ox, prop = groups
    pairs, triples = {}, {}
    for k in alfa.keys() & ox.keys():
        ids = (alfa[k]["key"], ox[k]["key"])
        value = celsius(ox[k]["mpC"])
        same = celsius(alfa[k]["mpC"]) == value
        pairs[ids] = same
        if k in prop:
            also = celsius(prop[k]["mpC"]) == value
            ties = {
                (False, False): "neither",
                (True, False): "alfa_only",
                (False, True): "prop_only",
                (True, True): "both",
            }
            triples[ids + (prop[k]["key"],)] = ties[same, also]
    return counts, pairs, triples


def summarize(pairs, triples):
    return {
        "pairs": len(pairs),
        "equal": sum(pairs.values()),
        "triples": len(triples),
        "oxford_ties": dict(sorted(Counter(triples.values()).items())),
    }


def controls(rows):
    require(len({r["key"] for r in rows}) == len(rows))
    la, lp, lt = compare(rows, "smiles")
    ca, cp, ct = compare(rows, "csid")

    def select(first, second, common):
        return {k: v for k, v in first.items() if (k in second) == common}

    return {
        "literal": dict(summarize(lp, lt), populations=la),
        "csid": dict(summarize(cp, ct), populations=ca),
        "same_rows": summarize(select(lp, cp, True), select(lt, ct, True)),
        "literal_only": summarize(select(lp, cp, False), select(lt, ct, False)),
        "csid_only": summarize(select(cp, lp, False), select(ct, lt, False)),
    }


def range_controls(tables):
    """Use original ranges, even where the curated point estimates later changed."""
    raw = [r for r in tables[ALFA] if r["DSSTK"] != SKU]
    eligible = [(r, bounds) for r in raw if (bounds := limits(r["DCMELT"]))]
    donor = {
        "eligible": len(eligible),
        "excluded": len(raw) - len(eligible),
        "exact": sum(midpoint(b) == celsius(r["mpC"]) for r, b in eligible),
    }
    stock, donor["stock"] = unique(raw, "DSSTK", str.strip)
    curated_stock, _ = unique(tables[AC], "Stock Number", str.strip)
    original, ox_counts = unique(tables[OX], "CSID")
    a, a_counts = unique(tables[AC], "CSID")
    o, o_counts = unique(tables[OC], "CSID")
    alfa, ox, deviations = {}, {}, Counter()
    for k, row in a.items():
        if k == ID:
            continue
        item = stock.get(row["Stock Number"])
        if item is None or row["Stock Number"] not in curated_stock:
            a_counts["unmatched_stock"] = a_counts.get("unmatched_stock", 0) + 1
        elif not (
            row["CAS Number"]
            and row["CAS Number"] == item["DCCAS"]
            and row["link"]
            and row["link"] == item["Catalog Page"]
        ):
            a_counts["identity_mismatch"] = a_counts.get("identity_mismatch", 0) + 1
        elif bounds := limits(item["DCMELT"]):
            alfa[k] = bounds
            value = celsius(row["mpC"])
            delta = abs(midpoint(bounds) - value)
            if delta:
                deviations["changed"] += 1
                deviations["at_most_half_K"] += delta <= Fraction(1, 2)
                deviations["outside_range"] += not bounds[0] <= value <= bounds[1]
        else:
            a_counts["excluded_range"] = a_counts.get("excluded_range", 0) + 1
    for k in o:
        if k == ID:
            continue
        if k not in original:
            o_counts["unmatched_csid"] = o_counts.get("unmatched_csid", 0) + 1
        elif bounds := limits(original[k]["MP"], oxford=True):
            ox[k] = bounds
        else:
            o_counts["excluded_range"] = o_counts.get("excluded_range", 0) + 1
    common = alfa.keys() & ox.keys()
    return {
        "processed_alfa": donor,
        "oxford_original": ox_counts,
        "alfa": dict(a_counts, eligible=len(alfa), deviations=dict(deviations)),
        "oxford": dict(
            o_counts, eligible=len(ox), exact=sum(midpoint(b) == celsius(o[k]["mpC"]) for k, b in ox.items())
        ),
        "paired": len(common),
        "identical": sum(alfa[k] == ox[k] for k in common),
        "same_center": sum(midpoint(alfa[k]) == midpoint(ox[k]) for k in common),
    }


def check_pages():
    index = archive("download.php").decode("latin1")
    for first, second in ((ALFA, AC), (OX, OC), (PROP, PC)):
        require(sum(f"href='{first}'" in row and f"href='{second}'" in row for row in index.split("</tr>")) == 1)
    page = archive("Oxford2008.html")
    require(page == archive("Oxford2010.html"))
    text = " ".join(page.decode("latin1").split())
    require(
        "Synonyms: docosanoic acid" in text
        and f"CAS No: {CAS}" in text
        and "August 3, 2006" in text
        and "We have not verified this information" in text
    )
    return limits(text.split("Melting point: ")[1].split("<")[0], oxford=True)


def trace(tables, page_range):
    """Check each handoff by identifier, structure, source and value. Keys are release-specific."""

    def one(name, column="CSID", value=ID):
        matches = [r for r in tables[name] if r[column] == value]
        require(len(matches) == 1)
        return matches[0]

    usable = [r for r in tables[BOOK] if not flagged(r) and target(r)]
    by_source = {source(r): r for r in usable}
    require(len(usable) == 3 and set(by_source) == {"Alfa", "Oxford", "PHYSPROP"})
    a, o, p = (by_source[s] for s in ("Alfa", "Oxford", "PHYSPROP"))
    require([r["key"] for r in (a, o, p)] == ["6406", "15763", "20339"])
    require(all(r["csid"] == ID and r["smiles"] in ALIASES for r in usable))
    item, ac, ox, oc = one(ALFA, "DSSTK", SKU), one(AC), one(OX), one(OC)
    require(ac == one(AC, "Stock Number", SKU))
    require(
        item["DCCAS"] == ac["CAS Number"] == CAS
        and ac["Stock Number"] == SKU
        and item["DSPURE"] == "tech. 85%"
        and item["Catalog Page"] == ac["link"]
        and urlsplit(ac["link"]).query == "DSSTK=" + SKU
    )
    require(
        ox[".CSCALC.RecID"] == "318"
        and ox["Structure(SMILES)"] == oc["SMILES"]
        and oc["key"] == "15766"
        and oc["source"] == "academic website"
    )
    for curated, record in ((ac, a), (oc, o)):
        require(
            all(curated[k] == record[k] for k in ("name", "source", "link"))
            and curated["SMILES"] == record["smiles"]
            and celsius(curated["mpC"]) == celsius(record["mpC"])
        )
    bounds = limits(item["DCMELT"])
    require(bounds is not None and bounds == page_range == limits(ox["MP"], oxford=True))
    require(midpoint(bounds) == celsius(item["mpC"]) == celsius(a["mpC"]) == celsius(o["mpC"]))
    original = one(PROP)
    require(
        original == one(PC)
        and original["CAS"] == CAS
        and original["MP_Ref"] == ""
        and original["Structure(SMILES)"] == p["smiles"]
        and original["InChIKey"] == "UKMSUNONTOPOIO-UHFFFAOYAN"
        and p["link"] == "http://www.srcinc.com/what-we-do/product.aspx?id=133"
        and original["NAME"].lower() == p["name"]
        and celsius(original["MP"]) == celsius(p["mpC"])
    )
    return {int(r["key"]): celsius(r["mpC"]) for r in usable}, bounds


def partitions(ids):
    if not ids:
        yield ()
        return
    first, *rest = ids
    for blocks in partitions(rest):
        yield ((first,), *blocks)
        for i, block in enumerate(blocks):
            yield (*blocks[:i], (first, *block), *blocks[i + 1 :])


def sensitivity(values, bounds, forecast_K):
    """Exactly equal reported temperatures within a block are an assumption, never a provenance test."""
    require(len(values) == 3 and bounds[0] < bounds[1])
    prediction = Fraction(str(forecast_K)) - K0
    results, total = [], 0
    for blocks in partitions(sorted(values)):
        total += 1
        if all(len({values[k] for k in block}) == 1 for block in blocks):
            err = prediction - median([values[b[0]] for b in blocks])
            results.append({"blocks": blocks, "signed_error_K": float(err), "within_3K": abs(err) <= 3})
    lo, hi = bounds
    return {
        "partitions": total,
        "compatible": results,
        "signed_error_at_lower_and_upper_K": [float(prediction - t) for t in bounds],
        "any_within_3K": lo - 3 <= prediction <= hi + 3,
        "all_within_3K": hi - 3 <= prediction <= lo + 3,
    }


def activity(values, bounds):
    """The original solver checks the stable solid and compares to a closed form at all 16 corners."""
    points = {"lower": bounds[0], "midpoint": midpoint(bounds), "upper": bounds[1], "PHYSPROP": values[20339]}
    results = required_activities([{"record": k, "value_K": float(K0 + v)} for k, v in points.items()])
    for row in results["records"]:
        row["required_activity"] = round(row["required_activity"], 10)
        row["input_stress"] = [round(x, 10) for x in row["input_stress"]]
    return results


def reference_digests(raw):
    locks = document(raw).get("sources")
    require(isinstance(locks, dict))
    references = {}
    for year in ("2019", "2014"):
        digest = locks.get(year)
        require(isinstance(digest, str) and re.fullmatch(r"[a-f0-9]{64}", digest))
        references[REFERENCE_STUDIES[year] + ".json"] = digest
    return references


def locked_temperature():
    require(__debug__)
    # The original library verifies each digest after extracting the fields.
    # Check the same locks before parsing too, so a malformed replacement gets a typed refusal.
    lockfile = HERE.parents[1] / "lab-notebook/thermal-memory/lock.json"
    for name, digest in reference_digests(lockfile.read_bytes()).items():
        path = Path("quarantine", name)
        require(path.is_file() and path.stat().st_size < 3_000_000)
        pinned(path, digest)
    frozen = transfer.forecast()
    require(fingerprint(frozen) == TRANSFER_LOCK)
    return Fraction(str(frozen["panel"][ACIDS[22]]["damped"]))


def run():
    prediction = locked_temperature()
    tables, excluded = {}, {}
    for name in HEADERS:
        tables[name], short = read_table(name)
        if short:
            excluded[name] = short
    values, bounds = trace(tables, check_pages())
    return report(
        transfer_sha256=TRANSFER_LOCK,
        archive_sha256=PINS,
        complete_rows={k: len(v) for k, v in tables.items()},
        excluded_by_width=excluded,
        evidence={
            "legacy_rows": sorted(values),
            "historical_sku": SKU,
            "technical_grade": True,
            "oxford_curated_key": 15766,
            "matching_ranges": True,
            "physprop_reference_present": False,
            "independently_identified_lots": 0,
            "historical_protocol_known": False,
        },
        bradley=controls(tables[BOOK]),
        ons=range_controls(tables),
        sensitivity=sensitivity(values, bounds, prediction),
        equilibrium=activity(values, bounds),
        limits="Exposed source audit only. No independent specimen, endpoint, phase or score change inferred.",
    )


def main(replay, *, variants=None):
    try:
        if sys.argv[1:]:
            require(variants and len(sys.argv) == 2 and sys.argv[1] in variants)
            replay = variants[sys.argv[1]]
        result = replay()
    except DomainError as exc:
        result = exc.detail
    except (
        OSError,
        ValueError,
        AssertionError,
        csv.Error,
        KeyError,
        IndexError,
        StopIteration,
        subprocess.SubprocessError,
    ):
        result = DomainError("Missing or inconsistent C22 replay inputs", FIX).detail
    print(json.dumps(result, sort_keys=True, allow_nan=False, indent=2))
    return 2 if "refusal" in result else 0


if __name__ == "__main__":
    sys.exit(main(run))
