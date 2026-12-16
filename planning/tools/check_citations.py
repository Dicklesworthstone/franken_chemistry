"""Citation audit (FW-67). `inventory` lists every DOI, URL and author-year reference with file and line.

Scanned: every top-level Markdown file (the plan and README included), docs/ (the notebook included), planning/, the
site's sources under web/src and web/static, data/, probes/, annex/, xtask/, scripts/, registries/ and the
crates' sources, data and notes. A DOI is `10.<4-9 digits>/<suffix>`; text introduced as a DOI (`doi:`, `DOI `,
`doi.org/`) that does not parse as one is reported as malformed. Author-year references are the forms
`Name et al. (YYYY)`, `Name et al., YYYY`, `Name and Name (YYYY)` and `Name & Name (YYYY)`; a single-author
`Name (YYYY)` is not collected, so the author-year list is a lower bound.

Usage: python3 -IB planning/tools/check_citations.py inventory [--log]
No-claim: an inventory lists citations; it checks none of them.
"""
import argparse
import json
import re
import sys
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
SKIP = ("/target/", "/node_modules/", "/.rch-tmp/", "/docs/delivery/", "/docs/rigor/citations/")
TRAIL = ".,;:)]}>'\"`*_"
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
            if p.is_file() and p.suffix in SUFFIXES and not any(s in "/" + rel for s in SKIP) and rel not in seen and rel != SELF:
                seen.add(rel)
                yield rel, p


def scan(named):
    """named: iterable of (path, text). Returns the inventory dict."""
    dois, urls, refs, malformed = defaultdict(list), defaultdict(list), defaultdict(list), []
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
                    doi = re.sub(r"\.(?:html?|pdf|xml)$", "", doi.rstrip(TRAIL))  # a page or file named by its DOI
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
                    distinct_urls=len(urls), distinct_author_year=len(refs), malformed=len(malformed)),
        files=dict(sorted(per_file.items())),
        dois=[dict(doi=k, sites=v) for k, v in sorted(dois.items())],
        urls=[dict(url=k, sites=v) for k, v in sorted(urls.items())],
        author_year=[dict(ref=k, sites=v) for k, v in sorted(refs.items())],
        malformed=sorted(malformed, key=lambda m: (m["path"], m["line"], m["text"])),
    )


def self_test():
    fixture = [("fixture.md", "Valid 10.1021/ja00123a001. Planted doi:10.12/abc and https://doi.org/10.1000/ here.\n"
                              "Smith et al. (2019) and Wu and Lee (2020) at https://example.org/a.\n")]
    inv = scan(fixture)
    want = dict(dois=["10.1021/ja00123a001"], malformed={"10.12/abc", "10.1000/"},
                refs=["Smith et al. 2019", "Wu and Lee 2020"], urls=["https://example.org/a"])
    got = dict(dois=[d["doi"] for d in inv["dois"]], malformed={m["text"] for m in inv["malformed"]},
               refs=[r["ref"] for r in inv["author_year"]], urls=[u["url"] for u in inv["urls"]])
    return {k: (got[k], v) for k, v in want.items() if got[k] != v}


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("command", choices=["inventory"])
    ap.add_argument("--log", action="store_true", help=f"append a run row to {LOG.relative_to(ROOT)}")
    args = ap.parse_args(argv)
    start = monotonic()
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
