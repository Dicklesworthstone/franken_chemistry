"""Flag new or changed priority language in the notebook and a rendered website."""
import argparse
from collections import Counter
from hashlib import sha256
from html.parser import HTMLParser
import json
from pathlib import Path
import re
from subprocess import check_output
import sys
from time import monotonic
import unicodedata

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

BOOK = ROOT / "docs/lab-notebook"
LOG = BOOK / "NOVELTY_LOG.md"
WORDS = re.compile(r"\b(?:new|novel(?:ty)?|first|unprecedented|breakthrough|pioneer(?:ing|ed)?|"
                   r"never before|to our knowledge|previously unknown|patentable|claim priority)\b", re.I)
SCOPES = ("notebook", "readme", "website", "studies", "plan")
PARAGRAPH = re.compile(r"\n[ \t]*\n")
INVISIBLE = re.compile(r"[\u200b\u2060\u00ad\ufeff]")


def normalize(text):
    return " ".join(unicodedata.normalize("NFKC", text).split())


def priority_words(text):
    # Keep the signed-off passage intact, including word joiners in numeric ranges.
    return WORDS.findall(INVISIBLE.sub("", text))


class Page(HTMLParser):
    """Keep visible words together through inline markup. Include titles, captions and image descriptions."""
    blocks = {"title", "p", "div", "li", "td", "th", "tr", "section", "aside", "header", "footer",
              "h1", "h2", "h3", "h4", "h5", "h6", "figure", "figcaption", "summary", "br", "pre"}

    def __init__(self):
        super().__init__()
        self.parts = []
        self.fragments = [""]
        self.skip = False

    def flush(self):
        # Preserve reviewed passages around labels. Also check the visible text
        # for additional priority phrases that span one or more labels.
        self.parts.append(self.fragments[-1])
        if len(self.fragments) > 1 or PARAGRAPH.search(self.fragments[-1]):
            visible = normalize("".join(self.fragments))
            separate = Counter(word for fragment in self.fragments for part in PARAGRAPH.split(fragment)
                               for word in priority_words(normalize(part)))
            if Counter(priority_words(visible)) - separate:
                self.parts.append(visible)
        self.fragments = [""]

    def handle_starttag(self, tag, attrs):
        if tag in ("script", "style"):
            self.skip = True
        elif tag in self.blocks:
            self.flush()
        # An inline label is a separate passage. It must not split a visible word.
        for key, value in attrs:
            if value and (key in ("aria-label", "aria-description", "alt", "title")
                          or (tag == "meta" and key == "content")):
                self.parts.extend([self.fragments[-1], value])
                self.fragments.append("")

    def handle_endtag(self, tag):
        if tag in ("script", "style"):
            self.skip = False
        if tag in self.blocks:
            self.flush()

    def handle_data(self, data):
        if not self.skip:
            self.fragments[-1] += data


def passages(name, source):
    if name.endswith(".html"):
        page = Page()
        page.feed(source)
        page.close()
        page.flush()
        source = "\n\n".join(page.parts)
    for paragraph in PARAGRAPH.split(source):
        if not paragraph:
            continue
        value = normalize(paragraph)
        # Keep the original passage for review. Only joiners can change the second search.
        if WORDS.search(value) or (INVISIBLE.search(value) and priority_words(value)):
            yield value


def fingerprint(matches):
    # Preserve duplicates, page identity and order. Repeating an approved word in a different
    # passage must not inherit the review of the first occurrence.
    return sha256(json.dumps(matches, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()


def approvals(log):
    approved = {}
    for scope, count, digest in re.findall(r"^\| (\w+) \| (\d+) \| ([a-f0-9]{64}) \|$", log, re.M):
        if scope in approved:
            raise ValueError(f"duplicate wording review for {scope}")
        approved[scope] = (int(count), digest)
    if set(approved) != set(SCOPES):
        raise ValueError("missing or unknown wording review scope")
    return approved


def check(scope, matches, approved):
    if approved.get(scope) != (len(matches), fingerprint(matches)):
        raise ValueError(f"{scope}: unreviewed priority wording or missing passages. Inspect --review.")


def inventory(site, files, rendered):
    groups = {scope: [] for scope in SCOPES if site or scope in ("notebook", "readme")}

    def scan(scope, path, name):
        groups[scope].extend((name, value) for value in passages(name, path.read_text(encoding="utf-8")))

    for path in sorted(BOOK.rglob("*")):
        if path.suffix in (".md", ".html") and path != LOG and path.is_file():
            files.add(path)
            scan("notebook", path, path.relative_to(BOOK).as_posix())
    files.add(ROOT / "README.md")
    scan("readme", ROOT / "README.md", "README.md")
    if site:
        for rel in ("index.html", "notebook/index.html", "plan/index.html"):
            if not (site / rel).is_file():
                raise ValueError(f"missing rendered {rel}, build the website before the site check")
        for path in sorted(site.rglob("*.html")):
            name = path.relative_to(site).as_posix()
            scope = "studies" if name.startswith("notebook/") else "plan" if name.startswith("plan/") else "website"
            rendered.append(path)
            scan(scope, path, name)
    return groups


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--review", action="store_true", help="print matching passages, without accepting changes")
    parser.add_argument("--site", type=Path, help="also check all HTML under this built site")
    parser.add_argument("--no-log", action="store_true", help="check without appending a notebook run")
    parser.add_argument("--emit-log", action="store_true",
                        help="print the single §56.0 JSONL record to stdout instead of appending to the source tree")
    args = parser.parse_args()
    if args.no_log and args.emit_log:
        parser.error("--emit-log and --no-log are mutually exclusive")
    files = {LOG}
    rendered = []
    start = monotonic()
    counts = {}
    status = 0
    try:
        groups = inventory(args.site, files, rendered)
        for scope, matches in groups.items():
            counts[scope] = len(matches)
            if args.review:
                for name, value in matches:
                    print(f"{scope}/{name}\t{value}")
                print(f"| {scope} | {len(matches)} | {fingerprint(matches)} |")
        approved = approvals(LOG.read_text())
        for scope, matches in groups.items():
            check(scope, matches, approved)
    except (ValueError, OSError) as error:
        print(error, file=sys.stderr)
        status = 1
    digests = {}
    if rendered and not args.no_log:
        raw = check_output(["b3sum", "--num-threads", "1", "--no-names", *rendered], text=True, timeout=15)
        digests = {p.relative_to(args.site).as_posix(): "b3:" + d
                   for p, d in zip(rendered, raw.splitlines(), strict=True)}
    if not args.no_log:
        record_check(__file__, "FW-61.06", "novelty", start, status, files, arguments=sys.argv[1:],
                     emit_log=args.emit_log, passages=counts, site_inputs=digests, pages=len(rendered))
    if not status:
        summary = (f"{sum(counts.values())} passages match the wording log across {len(files) - 1} source files "
                   f"and {len(rendered)} rendered pages. No finding of priority.")
        print(summary, file=sys.stderr if args.emit_log else sys.stdout)
    return status


if __name__ == "__main__":
    raise SystemExit(main())
