"""Citation audit (FW-67). `inventory` lists every DOI, URL and author-year reference with file and line.

Scanned: every top-level Markdown file (the plan and README included), docs/ (the notebook and the delivery records
included; not docs/rigor/citations/ and docs/delivery/FW-67/, which this tool writes), planning/, the
site's sources under web/src and web/static, data/, probes/, annex/, xtask/, scripts/, registries/ and the
crates' sources, data and notes. A DOI is `10.<4-9 digits>/<suffix>`; text introduced as a DOI (`doi:`, `DOI `,
`doi.org/`) that does not parse as one is reported as malformed. Author-year references are the forms
`Name et al. (YYYY)`, `Name et al., YYYY`, `Name and Name (YYYY)` and `Name & Name (YYYY)`; a single-author
`Name (YYYY)` is not collected, so the author-year list is a lower bound.

`resolve` (FW-67.02) looks each DOI up in Crossref, then DataCite, under a generic client name with no personal
data, caches every answer (a not-found included) in docs/rigor/citations/metadata.json, and compares the first author,
years and title words with the in-text citation at each site: match, mismatch, unresolved, or nothing to compare. A
calibration plants a wrong year at every matched site that states one and requires every plant to be caught.

`pages DIR` (FW-67.04) reads every built page under DIR and fails on a DOI that is not in the resolution, or one
resolved as unresolved or mismatched with no dated entry in docs/rigor/citations/errata.toml; an erratum that no longer
covers a bad DOI fails too. The site build runs it on web/out.

Usage: python3 -IB planning/tools/check_citations.py inventory|resolve [--log] [--offline]
       python3 -IB planning/tools/check_citations.py pages DIR [--log]
No-claim: an inventory lists citations and checks none of them; a match shows a paper exists as cited, not that it
supports our use of it (FW-67.03).
"""
import argparse
import json
import re
import sys
import tomllib
from collections import defaultdict
from pathlib import Path
from time import monotonic

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check  # noqa: E402

OUT = ROOT / "docs/rigor/citations/inventory.json"
SELF = Path(__file__).resolve().relative_to(ROOT).as_posix()  # its fixtures are planted on purpose
LOG = ROOT / "docs/delivery/FW-67/log.jsonl"
SOURCES = ("*.md", "docs/**/*", "planning/**/*", "data/**/*", "probes/**/*", "web/src/**/*", "web/static/**/*",
           "crates/**/*", "annex/**/*", "xtask/**/*", "scripts/**/*", "registries/**/*")
SUFFIXES = {".md", ".py", ".ts", ".rs", ".toml", ".tsv", ".json", ".html", ".svg", ".txt", ".css", ".jsonl", ".csv"}
SKIP = ("/target/", "/node_modules/", "/.rch-tmp/", "/docs/delivery/FW-67/", "/docs/rigor/citations/")
ERRATA_REL = "docs/rigor/citations/errata.toml"
TRAIL = ".,;:)]}>'\"`*_\\"
DOI = re.compile(r"\b10\.\d{4,9}/[^\s\"'<>\]`|]+")
DOI_INTRO = re.compile(r"(?:\bdoi:\s*|\bDOI\s+|doi\.org/)(\S+)", re.I)
URL = re.compile(r"https?://[^\s\"'<>\]`|)]+")
NAME = r"[A-Z][a-zA-ZÀ-ſ'’-]+"
AUTHOR_YEAR = re.compile(rf"\b({NAME}) et al\.?,? \(?((?:19|20)\d\d[a-z]?)\)?|\b({NAME}) (?:and|&) ({NAME}),? \(((?:19|20)\d\d[a-z]?)\)")


def files(root):
    seen = set()
    for pattern in SOURCES:
        for p in sorted(root.glob(pattern)):
            rel = p.relative_to(root).as_posix()
            skipped = any(s in "/" + rel for s in SKIP) and rel != ERRATA_REL  # the errata cite corrections, so they count
            if p.is_file() and p.suffix in SUFFIXES and not skipped and rel not in seen and rel != SELF:
                seen.add(rel)
                yield rel, p


def clean_doi(doi):
    """A DOI as cited inside a URL or a file name, without what the URL or file added after it."""
    doi = doi.rstrip(TRAIL)
    # A publisher's page path or query after the DOI (`/full`, `/pdf?...`, MDPI's `/t5/unfilled`).
    doi = re.split(r"[?#]", doi)[0]
    doi = re.split(r"/(?:full|pdf|epdf|abstract|meta|supplementary-material|[tf]\d+)(?=/|$)", doi, flags=re.I)[0]
    return re.sub(r"\.(?:html?|pdf|xml|json)$", "", doi.rstrip(TRAIL))  # a page or file named by its DOI


def scan(named):
    """named: iterable of (path, text). Returns the inventory dict."""
    dois, urls, refs, malformed, not_doi = defaultdict(list), defaultdict(list), defaultdict(list), [], []
    per_file = {}
    for path, text in named:
        counts = dict(dois=0, urls=0, author_year=0)
        for n, line in enumerate(text.splitlines(), 1):
            found = set()
            for m in DOI.finditer(line):
                raw = m.group(0)
                # A shell brace list, `10.1016/{j.a.1,j.b.2}`, names one DOI per item.
                brace = re.fullmatch(r"([^{}]*)\{([^{}]*)\}(.*)", raw)
                for doi in ([brace.group(1) + item + brace.group(3) for item in brace.group(2).split(",")]
                            if brace else [raw]):
                    doi = clean_doi(doi)
                    if not re.search(r"\d", doi.split("/", 1)[1]):
                        # DOI-shaped but not a citation: a fraction (`10.5601/D`) or a fragment in code
                        # (`"10.1016/j." + suffix`). Listed apart so the DOI list holds only citations.
                        not_doi.append(dict(text=doi, path=path, line=n))
                        continue
                    found.add(doi.lower())
                    dois[doi.lower()].append([path, n])
                    counts["dois"] += 1
            for m in DOI_INTRO.finditer(line):
                token = re.split(r"[\"'<>\]`|]", m.group(1).lstrip("`\"'(<["))[0].rstrip(TRAIL)
                # Only an attempted DOI can be malformed; "DOI search" is prose.
                if token.startswith("10") and token.lower() not in found and not DOI.fullmatch(token):
                    malformed.append(dict(text=token, path=path, line=n))
            for m in URL.finditer(line):
                url = m.group(0).rstrip(TRAIL)
                if "doi.org/10." in url:
                    continue  # counted as its DOI
                urls[url].append([path, n])
                counts["urls"] += 1
            for m in AUTHOR_YEAR.finditer(line):
                key = f"{m.group(1)} et al. {m.group(2)}" if m.group(1) else f"{m.group(3)} and {m.group(4)} {m.group(5)}"
                refs[key].append([path, n])
                counts["author_year"] += 1
        if any(counts.values()):
            per_file[path] = counts
    return dict(
        counts=dict(files_scanned=None, files_with_citations=len(per_file), distinct_dois=len(dois),
                    distinct_urls=len(urls), distinct_author_year=len(refs), malformed=len(malformed),
                    not_doi=len(not_doi)),
        files=dict(sorted(per_file.items())),
        dois=[dict(doi=k, sites=v) for k, v in sorted(dois.items())],
        urls=[dict(url=k, sites=v) for k, v in sorted(urls.items())],
        author_year=[dict(ref=k, sites=v) for k, v in sorted(refs.items())],
        malformed=sorted(malformed, key=lambda m: (m["path"], m["line"], m["text"])),
        not_doi=sorted(not_doi, key=lambda m: (m["path"], m["line"], m["text"])),
    )


def self_test():
    fixture = [("fixture.md", "Valid 10.1021/ja00123a001. Planted doi:10.12/abc and https://doi.org/10.1000/ here.\n"
                              "Smith et al. (2019) and Wu and Lee (2020) at https://example.org/a. The time is 10.5601/D.\n")]
    inv = scan(fixture)
    want = dict(dois=["10.1021/ja00123a001"], malformed={"10.12/abc", "10.1000/"},
                refs=["Smith et al. 2019", "Wu and Lee 2020"], urls=["https://example.org/a"],
                not_doi=["10.5601/D"])
    got = dict(dois=[d["doi"] for d in inv["dois"]], malformed={m["text"] for m in inv["malformed"]},
               refs=[r["ref"] for r in inv["author_year"]], urls=[u["url"] for u in inv["urls"]],
               not_doi=[m["text"] for m in inv["not_doi"]])
    return {k: (got[k], v) for k, v in want.items() if got[k] != v}


# ---- FW-67.02: resolve every DOI and compare its metadata with the citing text --------------------------------

CACHE = ROOT / "docs/rigor/citations/metadata.json"
RESOLUTION = ROOT / "docs/rigor/citations/resolution.json"
REPORT = ROOT / "docs/delivery/FW-67/doi-resolution.md"
AGENT = "franken-chemistry-citation-check/1.0"  # generic: no contact details, no personal data
STOP = {"the", "and", "for", "with", "from", "into", "onto", "over", "under", "between", "their", "using", "based",
        "study", "studies", "analysis", "effect", "effects", "properties", "novel", "towards", "toward", "via"}


def fold(text):
    import unicodedata
    text = text.translate(str.maketrans({"ı": "i", "ł": "l", "Ł": "L", "ø": "o", "Ø": "O", "đ": "d", "ß": "ss"}))
    return "".join(c for c in unicodedata.normalize("NFKD", text) if not unicodedata.combining(c)).lower()


def fetch(doi):
    """(record, None) from Crossref, else DataCite; (None, reason) when neither knows the DOI."""
    import hashlib
    import urllib.error
    import urllib.parse
    import urllib.request
    from datetime import datetime, timezone
    quoted = urllib.parse.quote(doi, safe="/")
    reasons = []
    for source, url in (("crossref", f"https://api.crossref.org/works/{quoted}"),
                        ("datacite", f"https://api.datacite.org/dois/{quoted}")):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": AGENT, "Accept": "application/json"})
            with urllib.request.urlopen(req, timeout=30) as resp:
                raw = resp.read()
        except urllib.error.HTTPError as e:
            # HTTPError owns the response body even when only its status is useful.
            e.close()
            if e.code not in (404, 410):
                return None, f"{source} network error: HTTP {e.code}"  # an outage says nothing about the DOI
            reasons.append(f"{source} HTTP {e.code}")
            continue
        except (urllib.error.URLError, TimeoutError) as e:
            return None, f"{source} network error: {e}"  # not a verdict on the DOI: the run must be retried
        body = json.loads(raw)
        if source == "crossref":
            m = body["message"]
            dates = [m.get(k, {}).get("date-parts", [[None]])[0][0] for k in ("issued", "published-print", "published-online")]
            rec = dict(title=" ".join(m.get("title") or []), authors=[a.get("family") or a.get("name") or "" for a in m.get("author", [])],
                       years=sorted({y for y in dates if y}), container=" ".join(m.get("container-title") or []), type=m.get("type"))
        else:
            a = body["data"]["attributes"]
            rec = dict(title=" ".join(t.get("title", "") for t in a.get("titles", [])[:1]),
                       authors=[c.get("familyName") or c.get("name") or "" for c in a.get("creators", [])],
                       years=[a["publicationYear"]] if a.get("publicationYear") else [], container=a.get("publisher") or "",
                       type=(a.get("types") or {}).get("resourceTypeGeneral"))
        rec.update(doi=doi, source=source, raw_sha256=hashlib.sha256(raw).hexdigest(),
                   retrieved=datetime.now(timezone.utc).isoformat(timespec="seconds").replace("+00:00", "Z"))
        return rec, None
    return None, "; ".join(reasons)


def context(path, line, own=False, cache={}):
    if path not in cache:
        try:
            cache[path] = (ROOT / path).read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            cache[path] = []
    lines = cache[path]
    return lines[line - 1] if own and 0 < line <= len(lines) else " ".join(lines[max(0, line - 2): line + 1])


# A name has a lower-case letter: "AB and AL" labels two diagrams, not two authors.
SURNAME = r"[A-Z](?=[a-zA-ZÀ-ſ'’-]*[a-zß-ÿ])[a-zA-ZÀ-ſ'’-]+"
NAMED = re.compile(rf"\b({SURNAME})(?: et al\b| (?:and|&) {SURNAME})")
MD_LINK = re.compile(r"\[([^\]]*)\]\(([^)\s]*)\)")
HTML_LINK = re.compile(r"<a\b[^>]*href=\"([^\"]*)\"[^>]*>(.*?)</a>", re.S)
REF = re.compile(r"https?://\S+|\b10\.\d{4,9}/\S+")
YEAR = re.compile(r"\b((?:19|20)\d\d)\b")


def citation_text(line, doi):
    """The in-text citation that belongs to `doi` on `line`: a Markdown or HTML link's text (with a few characters
    after it, for a trailing year), else the text between the previous DOI or URL on the line and this one."""
    for m in MD_LINK.finditer(line):
        if doi in m.group(2).lower():
            return m.group(1) + " " + line[m.end(): m.end() + 12]
    for m in HTML_LINK.finditer(line):
        if doi in m.group(1).lower():
            return re.sub(r"<[^>]+>", " ", m.group(2) + " " + line[m.end(): m.end() + 12])
    at = line.lower().find(doi)
    if at < 0:
        return ""
    before = line[:at]
    return before[max([m.end() for m in REF.finditer(before)], default=0):]


def classify_site(rec, window, own, doi):
    """match, mismatch or bare for one citing site.

    The in-text citation for this DOI (`citation_text`) decides: its first-author surname and year against the
    record's. A year next to the right author that is none of the record's years is a mismatch; so is an
    `X et al.` or `X and Y` citation whose X is not the first author. Title words may come from the three-line
    window, since a reference can wrap. Digits inside URLs and DOIs are never read as years. bare: nothing to
    compare."""
    raw = REF.sub(" ", citation_text(own, doi.lower()))
    cite = fold(raw)
    first = fold(rec["authors"][0]) if rec["authors"] else ""
    first_ok = bool(first) and re.search(r"\b" + re.escape(first) + r"\b", cite) is not None
    years = {str(y) for y in rec["years"]}
    cite_years = set(YEAR.findall(cite))
    year_bad = bool(cite_years) and not cite_years & years
    words = {w for w in re.findall(r"[a-z]{5,}", fold(rec["title"])) if w not in STOP}
    t = fold(REF.sub(" ", window))
    title_ok = len(words) >= 3 and sum(w in t for w in words) >= 0.6 * len(words)
    # The lead name of an `X et al.` or `X and Y` citation. Inner pairs of an author list ("Le Gac and Fayolle")
    # follow the first author and are not leads; title and journal words ("Mechanics and Physics") are not names.
    own_words = set(re.findall(r"[a-z]+", fold(rec["title"] + " " + rec.get("container", ""))))
    leads = [m for m in NAMED.finditer(raw) if fold(m.group(1)) not in own_words]
    lead = leads[0] if leads else None
    if lead and first and fold(lead.group(1)) != first \
            and not re.search(r"\b" + re.escape(first) + r"\b", fold(raw[:lead.start()])):
        return "mismatch"  # the citation leads with someone other than the first author
    if (first_ok or title_ok) and year_bad:
        return "mismatch"  # the right author or title with a year the work does not have
    if first_ok or (title_ok and not year_bad):
        return "match"
    return "bare"


def classify(entries, records):
    out = []
    for e in entries:
        rec = records.get(e["doi"])
        if rec is None:
            out.append(dict(doi=e["doi"], verdict="unresolved", sites=e["sites"]))
            continue
        sites = [dict(path=p, line=n, verdict=classify_site(rec, context(p, n), context(p, n, own=True), e["doi"])
                      if not rest else classify_site(rec, rest[0], rest[0], e["doi"]))
                 for p, n, *rest in e["sites"]]
        kinds = {s["verdict"] for s in sites}
        verdict = "mismatch" if "mismatch" in kinds else "match" if "match" in kinds else "nothing to compare"
        out.append(dict(doi=e["doi"], verdict=verdict, first_author=(rec["authors"] or [""])[0], years=rec["years"],
                        title=rec["title"], sites=[s for s in sites if s["verdict"] != "bare"] or sites[:1]))
    return out


def resolve_self_test():
    rec = dict(doi="10.1021/ja00123a001", title="Thermal conductivity of paraffin composites with graphite",
               authors=["Sarı", "Karaipekli"], years=[2004], container="", type="journal-article")
    d = rec["doi"]
    cases = [(f"Sarı et al. (2004) measured paraffin and graphite, doi:{d}", "match"),
             (f"[Sari et al.](https://doi.org/{d}) measured the conductivity", "match"),
             (f"Sari et al. 2009, doi:{d}", "mismatch"),
             (f"“Thermal conductivity of paraffin composites with graphite” (2009), doi:{d}", "mismatch"),
             (f"[Smith et al.](https://doi.org/{d}) found otherwise", "mismatch"),
             (f"[Smith et al. 2019](https://doi.org/10.1/x1), then [Sarı](https://doi.org/{d})", "match"),
             (f'<a href="https://doi.org/{d}">Karaipekli and Sarı</a>', "mismatch"),
             (f"[Sarı, Karaipekli and Smith](https://doi.org/{d})", "match"),
             (f"Thermal Conductivity and Paraffin Composites, doi:{d}", "match"),  # title words, not a lead name
             (f"[Adipic in AB and AL](https://doi.org/{d})", "nothing to compare"),
             (f"see {d}", "nothing to compare")]
    got = classify([dict(doi=d, sites=[["fixture.md", 1, text]]) for text, _ in cases], {d: rec})
    bad = {text: (g["verdict"], want) for (text, want), g in zip(cases, got) if g["verdict"] != want}
    # Digits inside a DOI are not a cited year: this DOI contains 2003, the work is 2004.
    rec2 = dict(rec, doi="10.1016/j.x.2003.01.001")
    got2 = classify([dict(doi=rec2["doi"], sites=[["f.md", 1, f"Sarı et al. {rec2['doi']}"]])], {rec2["doi"]: rec2})
    if got2[0]["verdict"] != "match":
        bad["doi digits"] = (got2[0]["verdict"], "match")
    invented = classify([dict(doi="10.9999/not-a-real-work", sites=[["fixture.md", 1, "x"]])], {})
    if invented[0]["verdict"] != "unresolved":
        bad["invented"] = (invented[0]["verdict"], "unresolved")
    return bad


def resolve(offline):
    import time
    inv = json.loads(OUT.read_text(encoding="utf-8"))
    from datetime import datetime, timezone
    # The cache holds every answer, a "not found" included, so an --offline run reproduces the classification.
    cached = {r["doi"]: r for r in json.loads(CACHE.read_text(encoding="utf-8"))} if CACHE.exists() else {}
    records, unresolved, failures = {}, {}, {}
    changed = False

    def lookup(doi):
        nonlocal changed
        if doi in records or doi in unresolved or doi in failures:
            return
        hit = cached.get(doi)
        if hit and "not_found" not in hit:
            records[doi] = hit
        elif hit:
            unresolved[doi] = hit["not_found"]
        elif not offline:
            rec, why = fetch(doi)
            if rec:
                cached[doi] = records[doi] = rec
                changed = True
            elif "network error" in why:
                failures[doi] = why
            else:
                unresolved[doi] = why
                cached[doi] = dict(doi=doi, not_found=why, retrieved=datetime.now(timezone.utc)
                                   .isoformat(timespec="seconds").replace("+00:00", "Z"))
                changed = True
            time.sleep(0.25)

    for e in inv["dois"]:
        lookup(e["doi"])
    # Resolve a parent article only for context. Its success cannot resolve the supplement.
    for doi in list(unresolved):
        if re.search(r"\.s\d{3}$", doi):
            lookup(doi[:-5])
    errors = [f"{doi}: {why}" for doi, why in failures.items()]
    if changed:
        store = sorted(cached.values(), key=lambda r: r["doi"])
        CACHE.write_text(json.dumps(store, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    result = classify(inv["dois"], records)
    for r in result:
        if r["verdict"] == "unresolved":
            r["reason"] = unresolved.get(r["doi"], failures.get(r["doi"], "not fetched (offline)"))
    RESOLUTION.write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    counts = {k: sum(r["verdict"] == k for r in result) for k in ("match", "mismatch", "unresolved", "nothing to compare")}
    planted, caught = calibrate(result, records)
    lines = ["# DOI resolution (FW-67.02)", "",
             "Generated by `python3 -IB planning/tools/check_citations.py resolve`. Each DOI in "
             "`docs/rigor/citations/inventory.json` was resolved through Crossref, then DataCite, and its first author, "
             "years and title words compared with the text around each place it is cited.", "",
             f"Counts: {counts['match']} match, {counts['mismatch']} mismatch, {counts['unresolved']} unresolved, "
             f"{counts['nothing to compare']} cited with nothing to compare (a bare DOI or link with no author, year or "
             "title nearby).", "",
             f"Detection check: in each of the {planted} matched citations that state a year, the year was shifted by "
             f"three and the site classified again; {caught} of {planted} came back as mismatches.", "",
             "No-claim: matching metadata shows the paper exists as cited, not that it supports our use of it (FW-67.03).",
             "", "## Unresolved", ""]
    def parent(doi):  # a supporting-information file (`.s001`) whose article resolves
        base = re.sub(r"\.s\d{3}$", "", doi)
        return f" (a supporting-information file of `{base}`, which resolves)" if base != doi and base in records else ""
    lines += [f"- `{r['doi']}`: {r['reason']}{parent(r['doi'])}; cited at "
              + ", ".join(f"`{p}:{n}`" for p, n, *_ in r["sites"][:3])
              for r in result if r["verdict"] == "unresolved"] or ["None."]
    lines += ["", "## Mismatch", ""]
    for r in result:
        if r["verdict"] == "mismatch":
            for s in r["sites"]:
                if s["verdict"] != "mismatch":
                    continue
                said = " ".join(REF.sub(" ", citation_text(context(s["path"], s["line"], own=True), r["doi"])).split())
                lines.append(f"- `{r['doi']}` is {r['first_author'] or '(no author)'} {'/'.join(map(str, r['years']))}, "
                             f"\"{r['title'][:120]}\". `{s['path']}:{s['line']}` cites it as \"{said[-100:]}\".")
    if not counts["mismatch"]:
        lines.append("None.")
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    REPORT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return dict(counts, planted_year_shifts=planted, planted_caught=caught), errors


def shift_year(text, year, by=3):
    """`text` with every standalone `year` outside URLs and DOIs moved by `by` (URLs and DOIs must still name it)."""
    return re.sub(REF.pattern + r"|\b" + year + r"\b", lambda m: str(int(year) + by) if m.group(0) == year else m.group(0),
                  text)


def calibrate(result, records):
    """Plant a wrong year (+3) at every matched site whose citation states a year the work has; count mismatches."""
    planted = caught = 0
    for r in result:
        if r["verdict"] != "match":
            continue
        rec = records[r["doi"]]
        for s in r["sites"]:
            own = context(s["path"], s["line"], own=True)
            ys = [y for y in YEAR.findall(REF.sub(" ", citation_text(own, r["doi"]))) if int(y) in rec["years"]]
            if s["verdict"] != "match" or not ys:
                continue
            line = shift_year(own, ys[0])
            window = context(s["path"], s["line"]).replace(own, line, 1)
            planted += 1
            caught += classify_site(rec, window, line, r["doi"]) == "mismatch"
    return planted, caught


ERRATA = ROOT / ERRATA_REL
OK_VERDICTS = ("match", "nothing to compare")
DATE = re.compile(r"^20\d\d-[01]\d-[0-3]\d$")


def load_errata(text):
    """The errata, keyed by lower-cased DOI, and what is wrong with the file."""
    entries, problems = {}, []
    for n, e in enumerate(tomllib.loads(text).get("erratum", [])):
        missing = [k for k in ("doi", "date", "sites", "finding", "correction") if not e.get(k)]
        if missing:
            problems.append(f"erratum {n} lacks {', '.join(missing)}")
            continue
        if not DATE.match(str(e["date"])):
            problems.append(f"erratum {e['doi']}: date {e['date']!r} is not YYYY-MM-DD")
        entries[e["doi"].lower()] = e
    return entries, problems


def check_pages(pages, verdicts, errata):
    """pages: (name, html) pairs; verdicts: lower-cased DOI -> verdict. Returns problems and counts."""
    seen = defaultdict(set)
    for name, html in pages:
        for raw in DOI.findall(html):
            doi = clean_doi(raw)
            # As the inventory does: a suffix with no digit is a fraction (`10.5601/D`), not a DOI.
            if re.search(r"\d", doi.split("/", 1)[1]):
                seen[doi.lower()].add(name)
    problems = []
    for doi, where in sorted(seen.items()):
        first = sorted(where)[0] + (f" and {len(where) - 1} more" if len(where) > 1 else "")
        verdict = verdicts.get(doi)
        if verdict is None:
            problems.append(f"{doi} on {first}: not in the resolved cache; run check_citations.py inventory and resolve")
        elif verdict not in OK_VERDICTS and doi not in errata:
            problems.append(f"{doi} on {first}: {verdict}, and no erratum in {ERRATA.relative_to(ROOT)}")
    for doi in sorted(errata):
        if verdicts.get(doi, "match") in OK_VERDICTS:
            problems.append(f"erratum for {doi} covers nothing: it resolves and matches, or is no longer cited; remove it")
    counts = dict(pages=len(pages), dois=len(seen), errata=len(errata),
                  bad=sum(verdicts.get(d) not in OK_VERDICTS for d in seen))
    return problems, counts


def pages_self_test():
    """Each planted page fails for its reason, and an honest one passes."""
    verdicts = {"10.1234/ok1": "match", "10.1234/bare2": "nothing to compare", "10.1234/gone3": "unresolved", "10.1234/wrong4": "mismatch"}
    fixed = {"10.1234/gone3": {}, "10.1234/wrong4": {}}
    honest = [("a.html", '<a href="https://doi.org/10.1234/ok1">x</a> 10.1234/bare2. 10.1234/gone3 10.1234/wrong4.html; MFPT 10.5601/D')]
    cases = {
        "honest": (honest, fixed, 0),
        "unknown DOI": ([("b.html", "doi:10.1234/new5")], {}, 1),
        "unresolved without erratum": ([("c.html", "10.1234/gone3")], {}, 1),
        "mismatch without erratum": ([("d.html", "(10.1234/wrong4)")], {}, 1),
        "stale erratum": ([("e.html", "10.1234/ok1")], {"10.1234/ok1": {}}, 1),
    }
    bad = {name: len(check_pages(pages, verdicts, errata)[0]) for name, (pages, errata, want) in cases.items()
           if len(check_pages(pages, verdicts, errata)[0]) != want}
    _, problems = load_errata('[[erratum]]\ndoi = "10.1234/x"\ndate = "16 Dec"\nsites = ["a:1"]\nfinding = "f"\ncorrection = "c"\n')
    if not problems:
        bad["undated erratum accepted"] = 0
    return bad


def pages(argv, out_dir, log, start):
    bad = pages_self_test()
    if bad:
        print("self-test FAILED:", bad, file=sys.stderr)
    out = Path(out_dir)
    built = [(p.relative_to(out).as_posix(), p.read_text(encoding="utf-8", errors="replace")) for p in sorted(out.rglob("*.html"))]
    if not built:
        print(f"no built pages under {out}", file=sys.stderr)
        return 2
    verdicts = {r["doi"].lower(): r["verdict"] for r in json.loads(RESOLUTION.read_text(encoding="utf-8"))}
    errata, problems = load_errata(ERRATA.read_text(encoding="utf-8"))
    found, counts = check_pages(built, verdicts, errata)
    problems += found
    for line in problems:
        print("  " + line, file=sys.stderr)
    status = 1 if bad or problems else 0
    print(("FAIL" if status else "PASS") + " page DOIs (FW-67.04): " + json.dumps(counts))
    if log:
        record_check(__file__, "FW-67.04", "page-dois", start, status, [RESOLUTION, ERRATA], default_log=LOG,
                     plan_bead="BD-001", arguments=argv, planted_caught=not bad, problems=len(problems), **counts)
    return status


def main(argv):
    if argv[:1] == ["pages"]:
        rest = [a for a in argv[1:] if a != "--log"]
        if len(rest) != 1:
            print("usage: check_citations.py pages DIR [--log]", file=sys.stderr)
            return 2
        return pages(argv, rest[0], "--log" in argv, monotonic())
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("command", choices=["inventory", "resolve"])
    ap.add_argument("--log", action="store_true", help=f"append a run row to {LOG.relative_to(ROOT)}")
    ap.add_argument("--offline", action="store_true", help="resolve from the cache only")
    args = ap.parse_args(argv)
    start = monotonic()
    if args.command == "resolve":
        bad = resolve_self_test()
        if bad:
            print("self-test FAILED:", bad, file=sys.stderr)
        counts, errors = resolve(args.offline)
        print(json.dumps(counts))
        if counts["planted_caught"] < counts["planted_year_shifts"]:
            bad = dict(bad, calibration=(counts["planted_caught"], counts["planted_year_shifts"]))
        for e in errors:
            print("  retry:", e)
        status = 1 if bad or errors else 0
        if args.log:
            record_check(__file__, "FW-67.02", "doi-resolution", start, status, [OUT, CACHE, RESOLUTION, REPORT],
                         default_log=LOG, plan_bead="BD-001", arguments=argv, planted_caught=not bad,
                         network_errors=len(errors), year_shifts_caught=counts["planted_caught"],
                         **{k.replace(" ", "_"): v for k, v in counts.items() if k != "planted_caught"})
        return status
    bad = self_test()
    if bad:
        print("self-test FAILED:", bad, file=sys.stderr)
    scanned = list(files(ROOT))
    inv = scan((rel, p.read_text(encoding="utf-8", errors="replace")) for rel, p in scanned)
    inv["counts"]["files_scanned"] = len(scanned)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(inv, indent=1, ensure_ascii=False, sort_keys=False) + "\n", encoding="utf-8")
    print(json.dumps(inv["counts"]))
    for m in inv["malformed"][:20]:
        print(f"  malformed {m['text']!r} at {m['path']}:{m['line']}")
    status = 1 if bad else 0
    if args.log:
        record_check(__file__, "FW-67.01", "citation-inventory", start, status, [OUT], default_log=LOG,
                     plan_bead="BD-001", arguments=argv, planted_caught=not bad, **inv["counts"])
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
