#!/usr/bin/env python3
"""FW-74.01. Warn about changes to declared gate inputs without running or issuing a gate.

Run from the repository root with python3 -I. Stdout is a single JSON array.
Comparisons print only changes unless --all is set. Exit 0 for no change,
1 for a difference and 2 for an invalid or incomplete check.
"""
import argparse
from datetime import datetime, timezone
import io
import json
import os
from pathlib import Path, PureWindowsPath
import subprocess
import sys
import tarfile
import tempfile
import time

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "records"), str(HERE.parent)]
import fixture_schema
import verify_index as vi

RECEIPTS = "docs/delivery/BD-063/receipts"


def git(*args):
    return subprocess.check_output(["git", "--no-replace-objects", "--literal-pathspecs", *args], timeout=120)


def revision(value):
    if not isinstance(value, str) or not vi.HEX40_RE.fullmatch(value):
        raise ValueError(f"expected a 40-digit lowercase hex commit, got {value!r}")
    return value


def validate_path(name):
    parts = name.removesuffix("/").split("/")
    if (PureWindowsPath(name).drive or "\\" in name or any(c in name for c in "\0\r\n\t")
            or any(p in ("", ".", "..") or p.lower() == ".git" for p in parts)):
        raise ValueError(f"invalid relative path {name!r}")


def declarations(path):
    gates = vi.parse_gate_inputs(path)
    if not gates:
        raise ValueError("empty gate registry")
    for gate, decl in gates.items():
        if not isinstance(gate, str) or not gate.strip():
            raise ValueError("expected a gate id")
        for _, name in decl["inputs"]:
            validate_path(name)
    return gates


def paths(gates):
    return sorted({name for decl in gates.values() for _, name in decl["inputs"]})


def export(rev, scratch, *, receipts=False):
    """Only the revision's own declarations determine what to archive. Never check it out."""
    revision(rev)
    if git("cat-file", "-t", rev).strip() != b"commit":
        raise ValueError(f"{rev} does not identify a commit")
    tree = scratch / rev
    tree.mkdir()
    registry = tree / vi.GATE_INPUTS_PATH
    registry.parent.mkdir(parents=True)
    with registry.open("xb") as f:
        f.write(git("show", f"{rev}:{vi.GATE_INPUTS_PATH}"))
    wanted = {p.removesuffix("/") for p in paths(declarations(registry))}
    if receipts and git("ls-tree", rev, "--", RECEIPTS):
        wanted.add(RECEIPTS)
    # Read a literal set of paths. Extract regular files into this private
    # directory only, rejecting links, traversal, and repeated file names.
    raw = git("archive", "--format=tar", rev, "--", *sorted(wanted))
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r:") as archive:
        for member in archive:
            validate_path(member.name)
            dest = tree / member.name
            if member.isdir():
                dest.mkdir(parents=True, exist_ok=True)
            elif member.isreg():
                content = archive.extractfile(member).read()
                if dest == registry and content == registry.read_bytes():
                    continue
                dest.parent.mkdir(parents=True, exist_ok=True)
                with dest.open("xb") as f:
                    f.write(content)
            else:
                raise ValueError(f"expected a regular archive member: {member.name}")
    return tree


def stamp(root, names):
    """Refuse links and detect edits, additions and disappearances during a working-tree scan."""
    seen = {}
    for name in names:
        path = root / name
        if path in seen:
            continue
        if path.resolve() != path:
            raise ValueError(f"linked input: {name}")
        entries = (path, *path.rglob("*")) if path.is_dir() else (path,)
        for entry in entries:
            if entry.is_symlink():
                raise ValueError(f"linked input: {entry}")
            stat = entry.stat()
            seen[entry] = stat.st_ino, stat.st_size, stat.st_mtime_ns, stat.st_ctime_ns
    return seen


def read_receipts(root, gates):
    receipts = {}
    for path in sorted((root / RECEIPTS).glob("*.json")):
        if path.resolve() != path:
            raise ValueError(f"linked receipt: {path}")
        record = fixture_schema.load_json(path)
        if not isinstance(record, dict):
            raise ValueError(f"expected a receipt object in {path}")
        gate = record["gate"]
        if (gate not in gates or gate in receipts or path.stem != gate
                or record["schema"] != vi.RECEIPT_SCHEMA or record["digest_version"] != vi.DIGEST_VERSION):
            raise ValueError(f"unexpected gate or receipt schema in {path}")
        revision(record["revision"])
        digests = record["digests"]
        if (not isinstance(digests, dict) or digests.keys() != set(vi.GROUPS)
                or not all(isinstance(d, str) and vi.B3_RE.fullmatch(d) for d in digests.values())):
            raise ValueError(f"expected five {vi.DIGEST_VERSION} digests in {path}")
        receipts[gate] = record
    if not receipts:
        raise ValueError(f"no gate receipts in {RECEIPTS}")
    return receipts


class Snapshot:
    """Share the verifier's file cache between gates, never between different trees."""

    def __init__(self, root, mode):
        registry = root / vi.GATE_INPUTS_PATH
        self.root = root
        self.checked = stamp(root, [vi.GATE_INPUTS_PATH])
        self.gates = declarations(registry)
        self.registry = vi.b3_file(registry)
        self.files, self.digests, self.receipts = {}, {}, {}
        names = []
        if mode != "inputs":
            names = paths(self.gates)
            if mode == "receipts":
                names.append(RECEIPTS)
            # Preserve the registry stamp taken before parsing, even if a
            # declared directory includes the registry itself.
            self.checked = stamp(root, names) | self.checked
            if mode == "receipts":
                self.receipts = read_receipts(root, self.gates)
            for gate, decl in sorted(self.gates.items()):
                self.digests[gate] = vi.compute_exec_digests(root, decl, file_cache=self.files)
        self.names = [*names, vi.GATE_INPUTS_PATH]

    def ensure_unchanged(self):
        if self.checked != stamp(self.root, self.names):
            raise ValueError("declared inputs, registry or receipts changed during the check")


def receipt_changes(rev, head, current):
    """Git supplies names for the diagnostic only. Digests alone decide a match."""
    roots = sorted({p.removesuffix("/") for p in paths(current.gates)})
    tracked = git("diff", "--name-only", "--no-renames", "--no-ext-diff", "-z", rev, *([head] if head else []),
                  "--", *roots)
    # The verifier walks the entire declared directory, including untracked
    # files. Do not silently omit those names from a working-tree warning.
    other = b"" if head else git("ls-files", "--others", "-z", "--", *roots)
    names = set((tracked + other).decode().split("\0")) - {""}
    for name in list(names):
        if name.endswith("fchem-claims.json") and name in current.files and git("ls-tree", rev, "--", name):
            if vi.b3_bytes(vi.project_bytes(name, git("show", f"{rev}:{name}"))) == current.files[name]:
                names.remove(name)
    return names


def affected(decl, groups, names):
    return sorted(name for name in names if "receipts" not in name.split("/") and any(
        vi.ROLE_TO_GROUP[role] in groups and (name.startswith(path) if path.endswith("/") else name == path)
        for role, path in decl["inputs"]))


def compare(current, mode, head, baseline=None, since=None):
    candidates = set(current.gates)
    names_by_rev = {}
    if baseline:
        candidates.update(baseline.gates)
        names_by_rev[since] = {p for p in baseline.files.keys() | current.files.keys()
                               if baseline.files.get(p) != current.files.get(p)}
    for gate in sorted(candidates):
        ref, groups, changes = None, [], []
        new = current.gates.get(gate)
        decl = new or baseline.gates[gate]
        if mode == "inputs":
            state = "declared"
        elif mode == "receipts" and gate not in current.receipts:
            state = "no-receipt"
        else:
            if baseline:
                ref, expected = since, baseline.digests.get(gate, {})
            else:
                receipt = current.receipts[gate]
                ref, expected = receipt["revision"], receipt["digests"]
            actual = current.digests.get(gate, {})
            groups = [k for k in vi.GROUPS if expected.get(k) != actual.get(k)]
            state = "changed" if groups else "same"
            if groups:
                if ref not in names_by_rev:
                    names_by_rev[ref] = receipt_changes(ref, head, current)
                changes = affected(decl, groups, names_by_rev[ref])
                if baseline:
                    old = baseline.gates.get(gate)
                    if not new or not old or set(old["inputs"]) != set(new["inputs"]):
                        changes = sorted(set(changes) | {vi.GATE_INPUTS_PATH})
        yield {"gate": gate, "state": state, "revision": ref, "groups": groups, "changed_paths": changes}


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def validate_log(path, root, gates):
    # A new file inside a declared directory could invalidate this very run.
    location = path.resolve()
    if location.is_relative_to(root):
        name = location.relative_to(root).as_posix()
        validate_path(name)
        if name.startswith(RECEIPTS + "/") or any(vi._covers(g, name) for g in gates.values()):
            raise ValueError("put the log outside declared inputs and receipts")


def write_log(path, mode, head, tree, baseline, rows, started, at_head):
    # LOG_SCHEMA.md reserves bead for a plan id. Record the FW task in detail
    # under the gate refresh it serves, as in planning/tools/notebook_log.py.
    files = {"registry": tree.registry, "checker": vi.b3_file(Path(__file__).resolve()),
             "verifier": vi.b3_file(Path(vi.__file__).resolve()),
             "reader": vi.b3_file(Path(fixture_schema.__file__).resolve()),
             "union": vi.b3_bytes(encode(paths(tree.gates)).encode())}
    if baseline:
        files["reference_registry"] = baseline.registry
    ts = datetime.now(timezone.utc).isoformat(timespec="microseconds")
    with path.open("x", encoding="utf-8") as out:
        for row in rows:
            gate = row["gate"]
            decl = tree.gates.get(gate) or baseline.gates[gate]
            inputs = dict(files, **tree.digests.get(gate, {}))
            inputs["paths"] = vi.b3_bytes(encode(paths({gate: decl})).encode())
            inputs["changed_paths"] = vi.b3_bytes(encode(row["changed_paths"]).encode())
            if gate in tree.receipts:
                inputs["receipt"] = vi.b3_bytes(encode(tree.receipts[gate]).encode())
            outcome = {"changed": "FAIL", "no-receipt": "PENDING"}.get(row["state"], "PASS")
            print(encode(dict(
                ts=ts, run=f"freeze-{mode}-{ts}", bead="BD-063.11", journey=None, stage="freeze-check",
                crate=None, git_rev=head, inputs=inputs, outcome=outcome, refusal=None, colour=None, grants=[],
                policy=None, budget=dict(cores=8, rss_mib=16384, wall_s=3600),
                elapsed_ms=int(1000 * (time.monotonic()-started)),
                detail=dict(bead="FW-74.01", mode=mode, target="HEAD" if at_head else "working", **row),
            )), file=out)


def main():
    started = time.monotonic()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("inputs", "since", "receipts"))
    parser.add_argument("revision", nargs="?", help="full lowercase commit id for since")
    parser.add_argument("--head", action="store_true", help="inspect committed HEAD instead of working files")
    parser.add_argument("--all", action="store_true", help="include unchanged gates and gates without a receipt")
    parser.add_argument("--log", type=Path, help="new JSONL file (default in BIG_SCRATCH)")
    args = parser.parse_args()
    if (args.mode == "since") != (args.revision is not None):
        parser.error("only since takes a revision, and it is required")
    if args.revision is not None:
        revision(args.revision)
    root = Path.cwd()
    if git("rev-parse", "--show-prefix").strip():
        raise ValueError("run from the repository root")
    head = revision(git("rev-parse", "--verify", "HEAD").decode().strip())
    parent = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
    if not parent or Path(parent).resolve().is_relative_to(root):
        raise ValueError("set BIG_SCRATCH to a session scratch directory outside the repository")
    scratch = Path(tempfile.mkdtemp(prefix="fchem-freeze-", dir=parent)).resolve()
    log = args.log or scratch / "check.jsonl"
    target = export(head, scratch, receipts=args.mode == "receipts") if args.head else root
    tree = Snapshot(target, args.mode)
    validate_log(log, root, tree.gates)
    baseline = None
    if args.revision:
        baseline = tree if args.head and args.revision == head else Snapshot(export(args.revision, scratch), "since")
    rows = list(compare(tree, args.mode, head if args.head else None, baseline, args.revision))
    tree.ensure_unchanged()
    if git("rev-parse", "--verify", "HEAD").decode().strip() != head:
        raise ValueError("HEAD changed during the check")
    write_log(log, args.mode, head, tree, baseline, rows, started, args.head)
    print(f"{len(rows)} gates, log {log}", file=sys.stderr)
    changes = [row for row in rows if row["state"] == "changed"]
    print(encode(paths(tree.gates) if args.mode == "inputs" else rows if args.all else changes))
    return int(bool(changes))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (KeyError, TypeError, ValueError, OSError, RuntimeError, subprocess.SubprocessError, tarfile.TarError) as e:
        print(f"freeze-check: {e}", file=sys.stderr)
        sys.exit(2)
