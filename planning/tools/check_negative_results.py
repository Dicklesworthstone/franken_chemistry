"""Check the notebook's negative results against the actual files and Beads export."""
from hashlib import sha256
import json
from pathlib import Path
import sys
from time import monotonic
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

BOOK = ROOT/"docs/lab-notebook"
SOURCE = BOOK/"NEGATIVE_RESULTS.toml"
PAGE = SOURCE.with_suffix(".md")
BEADS = ROOT/".beads/issues.jsonl"


def render(routes):
    lines = ["# Failed predictions and when to revisit them", "",
             "These results are **Estimated**. Some failures occurred in simulations and others in comparisons",
             "with published measurements. The last column links to the work that recorded or could resolve",
             "each issue. A closed calculation does not settle an experimental question.", "",
             "[Notebook](README.md) · [Evidence paths and SHA-256 digests](NEGATIVE_RESULTS.toml)", ""]
    for group in dict.fromkeys(r["group"] for r in routes):
        lines.extend(["## "+group, "", "| Route | What went wrong | Evidence needed to retry | Bead |",
                      "|---|---|---|---|"])
        for r in routes:
            if r["group"] != group:
                continue
            refs = [f'[{item["path"].split("/")[-1]}]({item["path"]})' for item in r["evidence"]]
            lines.append(f'| **{r["title"]}** · {" · ".join(refs)} | {r["failure"]} | {r["retry"]} | `{r["bead"]}` |')
        lines.append("")
    return "\n".join(lines)


def validate(routes, page, ids, book=BOOK):
    if not isinstance(routes, list) or not routes:
        raise ValueError("empty route list")
    seen, hashes = set(), {}
    fields = {"group", "title", "bead", "failure", "retry"}
    for row in routes:
        if (not isinstance(row, dict) or row.keys() != fields | {"evidence"}
                or any(not isinstance(row[k], str) or not row[k].strip()
                       or "|" in row[k] or "\n" in row[k] for k in fields)):
            raise ValueError("incomplete or malformed route")
        if row["title"] in seen or row["bead"] not in ids:
            raise ValueError("duplicate title or missing Bead for "+row["title"])
        seen.add(row["title"])
        if not isinstance(row["evidence"], list) or not row["evidence"]:
            raise ValueError("missing evidence for "+row["title"])
        for item in row["evidence"]:
            if not isinstance(item, dict) or item.keys() != {"path","sha256"} or not isinstance(item["path"], str):
                raise ValueError("invalid evidence reference")
            path = book/item["path"]
            if (not path.resolve().is_relative_to(book.resolve()) or not path.is_file()
                    or path.resolve().relative_to(book.resolve()).as_posix() != item["path"]):
                raise ValueError("missing or noncanonical evidence path "+str(path))
            if path not in hashes:
                hashes[path] = sha256(path.read_bytes()).hexdigest()
            if hashes[path] != item["sha256"]:
                raise ValueError("changed evidence in "+row["title"]+" at "+str(path))
    if page != render(routes):
        raise ValueError("page differs from NEGATIVE_RESULTS.toml")
    return set(hashes)


def main():
    start = monotonic()
    routes = tomllib.loads(SOURCE.read_text())["route"]
    if sys.argv[1:] == ["--render"]:
        sys.stdout.write(render(routes))
        return 0
    if sys.argv[1:]:
        raise SystemExit("usage: check_negative_results.py [--render]")
    with BEADS.open() as lines:
        ids = {r["id"] for r in map(json.loads, lines) if r.get("status") != "tombstone"}
    files = {BEADS, SOURCE, PAGE, Path(__file__).resolve()}
    try:
        checked = validate(routes, PAGE.read_text(), ids)
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        status, checked = 1, set()
    else:
        status = 0
        print(f"{len(routes)} routes, {len(checked)} distinct evidence files, {len({r['bead'] for r in routes})} Beads")
    record_check(__file__, "FW-61.04", "negative-results", start, status, files | checked,
                 routes=len(routes), evidence_files=len(checked))
    return status


if __name__ == "__main__":
    sys.exit(main())
