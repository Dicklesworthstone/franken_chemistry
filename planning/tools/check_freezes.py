"""Check forecast scope, file identity and Git order. No assertion about human access."""
import argparse
import ast
from collections import Counter, defaultdict
import csv
from functools import cache
from hashlib import sha1, sha256
import json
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
        self.revision = self.git("rev-parse", "HEAD").decode().strip()
        self.complete = self.git("rev-parse", "--is-shallow-repository").strip() == b"false"
        revisions = self.git("rev-list", "--full-history", "--reverse", "--topo-order",
                             self.revision, "--", directory).decode().splitlines()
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
        self._bit = {}
        self._ancestors = {}
        if self.complete:
            graph_lines = self.git(
                "rev-list", "--parents", "--reverse", "--topo-order", self.revision
            ).decode().splitlines()
            for idx, line in enumerate(graph_lines):
                parts = line.split()
                rev = parts[0]
                bit = 1 << idx
                mask = bit
                missing_parent = False
                for parent in parts[1:]:
                    parent_mask = self._ancestors.get(parent)
                    if parent_mask is None:
                        missing_parent = True
                        break
                    mask |= parent_mask
                if missing_parent:
                    self._bit.clear()
                    self._ancestors.clear()
                    break
                self._bit[rev] = bit
                self._ancestors[rev] = mask

    def git(self, *args, data=None):
        return subprocess.check_output(["git", "--no-replace-objects", *args], cwd=self.repo, input=data, timeout=10)

    def _blob_oid(self, contents):
        if len(self.revision) == 40:
            return sha1(f"blob {len(contents)}\0".encode() + contents).hexdigest().encode()
        return self.git("hash-object", "--stdin", data=contents).strip()

    @cache
    def precedes(self, a, b):
        if a == b:
            return False
        bit_a = self._bit.get(a)
        anc_b = self._ancestors.get(b)
        if bit_a is not None and anc_b is not None:
            return bool(anc_b & bit_a)
        try:
            self.git("merge-base", "--is-ancestor", a, b)
        except subprocess.CalledProcessError as e:
            if e.returncode != 1:
                raise
            return False
        return True

    def order(self, prediction, contents, score, score_contents, *, scope=None):
        if not self.complete:
            return "shallow"
        pred = self._blob_oid(contents)
        actual = self._blob_oid(score_contents)
        first = next((rev for rev, tree in self.snapshots.items() if tree.get(prediction) == pred), None)
        if first is None:
            return "prediction absent"
        if scope is not None:
            protocol, text = scope
            scope_oid = self._blob_oid(text)
            if self.snapshots[first].get(protocol) != scope_oid:
                return "scope absent at prediction"
        # Topological order is not enough. Check ancestry against every
        # appearance of the outcome, even on a side branch or under an alias.
        present = False
        for rev, tree in self.snapshots.items():
            if self.precedes(first, rev):
                if tree.get(prediction) != pred:
                    return "prediction changed"
                if scope is not None and tree.get(protocol) != scope_oid:
                    return "scope changed"
            if score in tree or actual in tree.values():
                if not self.precedes(first, rev):
                    return "no strict precedence"
                present |= tree.get(score) == actual
        return "ordered" if present else "score absent"


def verify_lock(item, data):
    """A shared lock can include many digests. Match the declared output or constant."""
    name, digest, lock = item["path"], item["sha256"], item["lock"]
    if lock.endswith(".sha256"):
        # These lists were created from the study root, before archival under original/.
        relative = Path(name).relative_to(Path(lock).parts[0]).as_posix()
        matches = [line.split("  ", 1)[0] for line in data.decode().splitlines()
                   if line.partition("  ")[2] == relative]
    elif lock.endswith(".py"):
        # Read literal assignments without executing the archived scoring program.
        symbol = item["symbol"]
        matches = [stmt.value.value for stmt in ast.parse(data, filename=lock).body
                   if isinstance(stmt, ast.Assign) and isinstance(stmt.value, ast.Constant)
                   and any(isinstance(t, ast.Name) and t.id == symbol for t in stmt.targets)]
    else:
        raise ValueError("unsupported forecast lock "+lock)
    if matches != [digest]:
        raise ValueError(f"forecast digest for {name} does not match its entry in {lock}")


def validate(rows, book, history, files, *, records=None):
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
            verify_lock(item, read(item["lock"]))
            return None
        if kind == "scorer" and (name, digest) in original and not (book/name).exists():
            return None
        data = read(name)
        if sha256(data).hexdigest() != digest:
            raise ValueError("changed "+kind+" "+name)
        return data

    @cache
    def checksums(folder):
        name = folder + "SHA256SUMS"
        data = published(name) if folder else read(name)
        entries = {}
        for line in data.decode().splitlines():
            digest, sep, path = line.partition("  ")
            if not sep or not re.fullmatch("[a-f0-9]{64}", digest) or not path or path in entries:
                raise ValueError("invalid or duplicate checksum in "+name)
            entries[path] = digest
        return entries

    @cache
    def published(path):
        folder, name = "", path
        while name not in checksums(folder):
            child, sep, name = name.partition("/")
            if not sep or child+"/SHA256SUMS" not in checksums(folder):
                raise ValueError("missing public checksum for "+path)
            folder += child+"/"
        return verify(dict(path=path, sha256=checksums(folder)[name]), "scope evidence")

    # The summaries are retrospective. Pin the notebook's current public inventory,
    # including the underlying reports, without treating it as an earlier forecast.
    published("FREEZES.toml")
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
        scope = r.get("scope")
        if (not isinstance(scope, dict) or set(scope) != {"population", "conditions", "source"}
                or not all(isinstance(v, str) and v.strip() for v in scope.values())
                or Path(scope["source"]).parent != Path(r["page"]).parent
                or Path(key).parent != Path(r["page"]).parent):
            raise ValueError("missing or mismatched forecast scope for "+key)
        protocol = published(scope["source"])
        published(r["page"])
        bound = None
        if r["freeze"] == "git" and r["score_kind"] == "outcomes":
            # For future Git-backed trials, the protocol must actually declare this
            # trial's scope at forecast time. A later description cannot supply it.
            block = f'{key}\n{scope["population"]}\n{scope["conditions"]}'
            if "\n"+block+"\n" not in "\n"+protocol.decode()+"\n":
                raise ValueError("protocol missing the declared trial scope for "+key)
            bound = (scope["source"], protocol)
        order = "digest only" if pred is None else history.order(
            r["prediction"]["path"], pred, r["score"]["path"], scores, scope=bound)
        if r["freeze"] == "git":
            if order != "ordered" or r["score_kind"] != "outcomes":
                raise ValueError(f"{key} has no Git proof against scoring inputs ({order})")
        elif r["freeze"] == "asserted":
            declared[r["page"]].append(key.split("/")[-1])
        else:
            raise ValueError("unknown freeze status "+key)
        counts[order] += 1
        if records is not None:
            records.append(dict(id=key, page=r["page"], freeze=r["freeze"], history=order,
                                scope=scope, scope_origin="protocol at prediction" if bound else "reconstructed after scoring",
                                prediction=r["prediction"], score=r["score"], score_kind=r["score_kind"],
                                outcomes_ordered=order == "ordered" and r["score_kind"] == "outcomes"))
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
    asserted = sum(map(len, declared.values()))
    return dict(trials=len(seen), reconstructed_scopes=asserted, asserted=asserted,
                pages=len({r["page"] for r in rows}), history=dict(counts))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="include each trial and the limits of its Git evidence")
    parser.add_argument("--trial", help="show one trial as JSON after checking the entire notebook")
    parser.add_argument("--log", type=Path, help="write the receipt to a new file instead of the local FW-61 log")
    args = parser.parse_args()
    start = monotonic()
    source = BOOK/"FREEZES.toml"
    files = {source}
    stats = {}
    records = []
    history = None
    try:
        rows = tomllib.loads(source.read_text())["trial"]
        history = History(ROOT, "docs/lab-notebook")
        stats = validate(rows, BOOK, history, files, records=records)
        if args.trial is not None:
            records = [r for r in records if r["id"] == args.trial]
            if not records:
                raise ValueError(f"unknown trial {args.trial!r}")
    except (KeyError, TypeError, ValueError, SyntaxError, OSError, subprocess.SubprocessError) as error:
        print(error, file=sys.stderr)
        status = 1
    else:
        status = 0
    try:
        record_check(__file__, "FW-61.01", "forecast-history", start, status, files, **stats,
                     log=args.log, arguments=sys.argv[1:], revision=history.revision if history else None)
    except (OSError, subprocess.SubprocessError) as error:
        print(f"cannot record forecast check: {error}", file=sys.stderr)
        return 1
    if not status:
        if args.json or args.trial is not None:
            print(json.dumps(dict(revision=history.revision, notebook=stats, records=records,
                                  limitation="File order cannot establish when the analyst first saw the outcomes.")))
        else:
            print(stats)
    return status


if __name__ == "__main__":
    sys.exit(main())
