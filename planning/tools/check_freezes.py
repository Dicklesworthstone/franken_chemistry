"""Check declared forecast bytes and their order in Git. No assertion about human access."""
from collections import Counter, defaultdict
import csv
from functools import cache
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys
from time import monotonic
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

BOOK = ROOT/"docs/lab-notebook"


class History:
    """Examine every commit changing a declared directory, including merged histories."""

    def __init__(self, repo, directory):
        self.repo = repo
        self.complete = self.git("rev-parse", "--is-shallow-repository").strip() == b"false"
        revisions = self.git("rev-list", "--full-history", "--reverse", "--topo-order",
                             "HEAD", "--", directory).decode().splitlines()
        self.snapshots = {}
        for rev in revisions:
            entries = self.git("ls-tree", "-r", "-z", rev, "--", directory)
            snapshot = {}
            for line in entries.split(b"\0"):
                if line:
                    meta, path = line.split(b"\t", 1)
                    mode, _, oid = meta.split()
                    if mode in (b"100644", b"100755"):
                        snapshot[path.decode().removeprefix(directory+"/")] = oid
            self.snapshots[rev] = snapshot

    def git(self, *args, data=None):
        return subprocess.check_output(["git", "--no-replace-objects", *args], cwd=self.repo, input=data, timeout=10)

    @cache
    def precedes(self, a, b):
        if a == b:
            return False
        try:
            self.git("merge-base", "--is-ancestor", a, b)
        except subprocess.CalledProcessError as e:
            if e.returncode != 1:
                raise
            return False
        return True

    def order(self, prediction, contents, score, score_contents):
        if not self.complete:
            return "shallow"
        pred = self.git("hash-object", "--stdin", data=contents).strip()
        actual = self.git("hash-object", "--stdin", data=score_contents).strip()
        first = next((rev for rev, tree in self.snapshots.items() if tree.get(prediction) == pred), None)
        if first is None:
            return "prediction absent"
        # Topological order is not enough. Check ancestry against every
        # appearance of the outcome, even on a side branch or under an alias.
        present = False
        for rev, tree in self.snapshots.items():
            if self.precedes(first, rev) and tree.get(prediction) != pred:
                return "prediction changed"
            if score in tree or actual in tree.values():
                if not self.precedes(first, rev):
                    return "no strict precedence"
                present |= tree.get(score) == actual
        return "ordered" if present else "score absent"


def validate(rows, book, history, files):
    if not isinstance(rows, list) or not rows:
        raise ValueError("missing trials")
    sources = book/"sources.tsv"
    files.add(sources)
    with sources.open() as f:
        original = {(r["study"]+"/"+r["original_path"], r["original_sha256"])
                    for r in csv.DictReader(f, delimiter="\t") if r["status"] == "digest-only"}

    @cache
    def read(name):
        path = book/name
        if not path.is_file() or path.resolve().relative_to(book).as_posix() != name:
            raise ValueError("missing or noncanonical file "+name)
        files.add(path)
        return path.read_bytes()

    def verify(item, kind):
        name, digest = item["path"], item["sha256"]
        if not re.fullmatch("[a-f0-9]{64}", digest):
            raise ValueError("invalid SHA-256 for "+name)
        if kind == "prediction" and "lock" in item:
            if digest.encode() not in read(item["lock"]):
                raise ValueError("missing forecast digest in "+item["lock"])
            return None
        if kind == "scorer" and (name, digest) in original and not (book/name).exists():
            return None
        data = read(name)
        if sha256(data).hexdigest() != digest:
            raise ValueError("changed "+kind+" "+name)
        return data

    counts = Counter()
    declared = defaultdict(list)
    seen = set()
    for r in rows:
        key = r["id"]
        if (key in seen or not re.fullmatch(r"[\w/-]+", key)
                or r["score_kind"] not in {"outcomes","report","summary"}):
            raise ValueError("duplicate trial or invalid score kind "+key)
        seen.add(key)
        pred = verify(r["prediction"], "prediction")
        scores = verify(r["score"], "score")
        verify(r["scorer"], "scorer")
        read(r["page"])
        order = "digest only" if pred is None else history.order(
            r["prediction"]["path"], pred, r["score"]["path"], scores)
        if r["freeze"] == "git":
            if order != "ordered" or r["score_kind"] != "outcomes":
                raise ValueError(f"{key} has no Git proof against scoring inputs ({order})")
        elif r["freeze"] == "asserted":
            declared[r["page"]].append(key.split("/")[-1])
        else:
            raise ValueError("unknown freeze status "+key)
        counts[order] += 1
    # Also check from the index towards the manifest. Otherwise removing
    # every trial for a page silently takes that page out of the check.
    index = read("README.md").decode()
    linked = set(re.findall(r"\]\(([\w./-]+\.(?:html|md))(?:#[^)]*)?\)", index))
    if any(r["page"] not in linked for r in rows):
        raise ValueError("trial page missing from notebook index")
    for page in sorted(linked):
        if page.startswith("../"):
            continue
        matches = re.findall(r"Forecast order is asserted for ([^\.\n]+)\.", read(page).decode())
        expected = [", ".join(declared[page])] if page in declared else []
        if matches != expected:
            raise ValueError("missing asserted trial disclosure in "+page)
    return dict(trials=len(seen), asserted=sum(map(len, declared.values())),
                pages=len({r["page"] for r in rows}), history=dict(counts))


def main():
    start = monotonic()
    source = BOOK/"FREEZES.toml"
    files = {source}
    stats = {}
    try:
        rows = tomllib.loads(source.read_text())["trial"]
        stats = validate(rows, BOOK, History(ROOT, "docs/lab-notebook"), files)
    except (KeyError, TypeError, ValueError, OSError, subprocess.SubprocessError) as error:
        print(error, file=sys.stderr)
        status = 1
    else:
        print(stats)
        status = 0
    record_check(__file__, "FW-61.01", "forecast-history", start, status, files, **stats)
    return status


if __name__ == "__main__":
    sys.exit(main())
