#!/usr/bin/env python3
"""Keep the green frontier: when each M0 gate's receipt is fresh along main (FW-75.04, shadow mode).

    keeper.py tick [--ref REF] [--last N] [--log PATH]   process new first-parent revisions of REF (default origin/main)
    keeper.py check [--sample N]                         compare the ledger with a from-scratch computation
    keeper.py scratch REV... [--ref REF]                 every gate's freshness at REV, computed from nothing
    keeper.py digests REV [--gate ID]...                 the five execution-input digests of each gate at REV
    keeper.py parity --into DIR REV...                   compare them with `verify_index` on a `git archive` export
    keeper.py --test                                     self-tests (test_keeper.py)

A receipt is fresh at a revision when its five `fchem-exec-input-v1` digests equal the digests of its gate's declared
inputs there (INV-WEDGE-04; plan section 49.3 rule 2) and the revision it ran at is an ancestor. A gate is green at a
revision when a fresh receipt of it records the honest arm passing and the planted arm failing. The green frontier is
the newest revision of main at which every gate the refresh runs is green: the `gate_evidence` keys of
`fchem-claims.json` at the newest revision and the gate battery of every implemented row (`refresh.py`'s set).

Digests come from git objects, not a checkout: `git ls-tree` lists the tracked files under each declared path (what a
`git archive` export holds, as the repository has no `.gitattributes`), and each blob's BLAKE3 is cached by blob id. The
assembly mirrors `verify_index.compute_exec_digests`; test_keeper.py checks the two agree.

Receipts known: every version of `docs/delivery/BD-063/receipts/<gate>.json` and of the row receipts
`receipts/<qoi>/<gate>.json` in the history of REF, and every receipt in FW-75.05's store; a row receipt carries its
gate's digests, so it certifies the gate. One filed under another gate's key, a store entry whose bytes do not hash to its name, and
one whose revision is not an ancestor of REF are refused and listed. A receipt counts from the revision it ran at, so a
refresh's receipts, which land a commit later, certify the revision they ran at.

`tick` extends each gate's digest history over the new revisions, recomputing only the gates whose declared paths a
commit touched (every gate when `registries/gate_inputs.toml` changed), then derives each receipt's validity intervals
and appends to `validity.jsonl` a row for each interval that opened or closed: gate, receipt, `valid_from` (the first
revision it is fresh at: its run revision, or the window start if it ran earlier), `valid_to` (the first later revision
at which it is not, or null), and `recorded_at` (the tick's head). A closed interval never changes; a tick that would
move one is refused. `frontier.json` holds the green frontier, each gate's state at the head with the input groups and
paths that changed since its newest receipt, and the share of the seven days before the head's commit during which every
gate was green.

Shadow mode: the keeper launches nothing, and `frontier.json` says why (a launch needs BD-063.11 passed under FW-79.13,
no refresh marked running in `WINDOW.toml`, and at least 100 GiB free).

What it does NOT prove: that a receipt's outcomes were honestly produced (the producer's job), that the declared inputs
are complete, or that the exit holds (that is `exit_record.py`, which counts receipts run at the candidate).
"""
from __future__ import annotations

import argparse
import bisect
import datetime
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import time
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "docs/delivery/records"))
import verify_index as vi  # noqa: E402

GATE_INPUTS = vi.GATE_INPUTS_PATH
RECEIPTS = "docs/delivery/BD-063/receipts/"
STORE = HERE / "store"
LEDGER = HERE / "validity.jsonl"
FRONTIER = HERE / "frontier.json"
STATE = STORE / "keeper"
WINDOW = HERE / "WINDOW.toml"
WEEK_S = 7 * 86400
GREEN = {"honest": "PASS", "planted": "FAIL"}
# The two receipt kinds use the vocabulary of the validator that reads them. A gate receipt (`row` is the gate) is read
# by check-gates (`xtask/src/check_gates/exec_inputs.rs`: honest PASS, planted FAIL or CAUGHT); a claim-row receipt
# (`row` names a claims-registry row) by check-chem-claims (`xtask/src/check_chem_claims/receipts.rs`: honest passed,
# planted failed). Each kind is green only in its own vocabulary.
GATE_PLANTED_CAUGHT = ("FAIL", "CAUGHT")
ROW_GREEN = {"honest": "passed", "planted": "failed"}


class Refused(Exception):
    """The keeper will not do what was asked."""


class Repo:
    """Read-only access to one git repository's objects, with a persistent blob-hash cache."""

    def __init__(self, root: pathlib.Path, cache_file: pathlib.Path | None = None):
        self.root, self.cache_file = root, cache_file
        self.cache: dict[str, str] = {}
        if cache_file and cache_file.exists():
            self.cache = json.loads(cache_file.read_text())
        self._batch: subprocess.Popen | None = None

    def git(self, *args: str) -> bytes:
        return subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True).stdout

    def text(self, *args: str) -> str:
        return self.git(*args).decode()

    def _object(self, name: str) -> bytes | None:
        if self._batch is None:
            self._batch = subprocess.Popen(["git", "cat-file", "--batch"], cwd=self.root,
                                           stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self._batch.stdin.write(name.encode() + b"\n")
        self._batch.stdin.flush()
        header = self._batch.stdout.readline().decode().split()
        if len(header) != 3:
            return None  # "<name> missing" or "ambiguous"
        data = self._batch.stdout.read(int(header[2]))
        self._batch.stdout.read(1)
        return data

    def blob(self, sha: str) -> bytes:
        data = self._object(sha)
        if data is None:
            raise Refused(f"blob {sha} is missing")
        return data

    def show(self, rev: str, path: str) -> bytes | None:
        return self._object(f"{rev}:{path}")

    def close(self) -> None:
        if self._batch is not None:
            # Close both pipes and drain any outstanding response before reaping Git.
            self._batch.communicate()
            self._batch = None

    def ls_tree(self, rev: str, paths: list[str]) -> dict[str, str]:
        """path -> blob id of every tracked file under `paths` at `rev`."""
        if not paths:
            return {}
        out = self.git("ls-tree", "-r", "-z", "--full-tree", rev, "--", *paths)
        found = {}
        for entry in out.split(b"\0"):
            if not entry:
                continue
            meta, path = entry.split(b"\t", 1)
            mode, kind, sha = meta.decode().split()
            if kind != "blob" or mode == "120000":
                raise Refused(f"{path.decode()} at {rev} is a {mode} {kind}; the digest mirror handles regular files only")
            found[path.decode()] = sha
        return found

    def file_hash(self, path: str, sha: str) -> str:
        """`b3:<hex>` of a file as `verify_index` hashes it: projected for a claims file, raw otherwise."""
        projected = path.rsplit("/", 1)[-1] == "fchem-claims.json"
        key = f"{sha}:p" if projected else sha
        if key not in self.cache:
            raw = self.blob(sha)
            self.cache[key] = vi.b3_bytes(vi.project_bytes(path, raw) if projected else raw)
        return self.cache[key]

    def save(self) -> None:
        if self.cache_file:
            self.cache_file.parent.mkdir(parents=True, exist_ok=True)
            tmp = self.cache_file.with_suffix(".tmp")
            tmp.write_text(json.dumps(self.cache, sort_keys=True))
            tmp.rename(self.cache_file)

    def is_ancestor(self, a: str, b: str) -> bool:
        return subprocess.run(["git", "merge-base", "--is-ancestor", a, b], cwd=self.root,
                              capture_output=True).returncode == 0

    def first_parent(self, head: str, since: str | None = None, last: int | None = None) -> list[list]:
        """[[rev, commit time], ...] oldest first: the first-parent revisions after `since`, or the newest `last`."""
        spec = [f"{since}..{head}"] if since else [f"-n{last}", head]
        out = self.text("log", "--first-parent", "--format=%H %ct", *spec)
        return [[r, int(t)] for r, t in (line.split() for line in reversed(out.splitlines()))]


# ------------------------------------------------------------------------------------------------------ digests

class _Text:
    """Lets `verify_index.parse_gate_inputs` read a declaration text instead of a file."""

    def __init__(self, text: str):
        self._t = text

    def read_text(self, encoding: str = "utf-8") -> str:
        return self._t

    def __str__(self) -> str:
        return GATE_INPUTS


def declarations(repo: Repo, rev: str) -> dict[str, dict]:
    raw = repo.show(rev, GATE_INPUTS)
    return {} if raw is None else vi.parse_gate_inputs(_Text(raw.decode()))


def gate_digests(repo: Repo, decl: dict, index: dict[str, str]) -> dict[str, str]:
    """Mirror of `verify_index.compute_exec_digests` over the files in `index` (path -> blob)."""
    lines: dict[str, list[str]] = {g: [] for g in vi.GROUPS}
    for role, rel in decl["inputs"]:
        group = vi.ROLE_TO_GROUP[role]
        if rel.endswith("/"):
            files = sorted(p for p in index if p.startswith(rel))
            if not files:
                raise FileNotFoundError(f"declared input {rel} does not resolve")
        elif rel in index:
            files = [rel]
        else:
            raise FileNotFoundError(f"declared input {rel} does not resolve")
        for f in files:
            if "receipts" not in f.split("/"):
                lines[group].append(f"{role}\t{f}\t{repo.file_hash(f, index[f])}")
    out = {}
    for g in vi.GROUPS:
        payload = f"{vi.DIGEST_VERSION}\n{g}\n" + "\n".join(sorted(set(lines[g]))) + "\n"
        out[g] = vi.b3_bytes(payload.encode("utf-8"))
    return out


def all_digests(repo: Repo, rev: str, gates: list[str] | None = None) -> dict[str, dict | str]:
    """Each gate's digests at rev, or why they cannot be computed."""
    decls = declarations(repo, rev)
    wanted = sorted(decls) if gates is None else gates
    paths = sorted({rel for g in wanted if g in decls for _, rel in decls[g]["inputs"]})
    index = repo.ls_tree(rev, paths)
    out: dict[str, dict | str] = {}
    for g in wanted:
        if g not in decls:
            out[g] = f"{g} is not declared in {GATE_INPUTS}"
            continue
        try:
            out[g] = gate_digests(repo, decls[g], index)
        except FileNotFoundError as e:
            out[g] = str(e)
    return out


def parity(repo: Repo, rev: str, into: pathlib.Path) -> tuple[int, list[str]]:
    """Compare every gate's digests from git objects with `verify_index.compute_exec_digests` over a `git archive` export
    of the declared paths at rev, written to a new directory under `into` (kept). Returns (gates, mismatches)."""
    decls = declarations(repo, rev)
    paths = sorted({rel.rstrip("/") for d in decls.values() for _, rel in d["inputs"]} | {GATE_INPUTS})
    present = [q for q in paths if repo.show(rev, q) is not None]
    into.mkdir(parents=True, exist_ok=True)
    dest = pathlib.Path(tempfile.mkdtemp(prefix=f"parity-{rev[:12]}-", dir=into))
    data = repo.git("archive", "--format=tar", rev, "--", *present)
    subprocess.run(["tar", "-x", "-C", str(dest)], input=data, check=True)
    mine, cache, bad = all_digests(repo, rev), {}, []
    for g, decl in sorted(decls.items()):
        try:
            ref = vi.compute_exec_digests(dest, decl, cache)
        except FileNotFoundError as e:
            ref = str(e)
        if ref != mine[g]:
            bad.append(f"{rev[:12]} {g}: git objects {mine[g]} != export {ref}")
    return len(decls), bad


def rust_parity(repo: Repo, rev: str, dump: dict) -> tuple[int, list[str]]:
    """Compare `cargo xtask check-gates --dump-exec-inputs` output (`dump`, run on a tree of rev) with the digests this
    script computes from rev's git objects: the same digest version, the same gates, and per gate the same five
    groups. Returns (gates compared, mismatches)."""
    bad = []
    if dump.get("digest_version") != vi.DIGEST_VERSION:
        bad.append(f"digest_version {dump.get('digest_version')!r} != {vi.DIGEST_VERSION!r}")
    theirs = dump.get("gates")
    if not isinstance(theirs, dict):
        return 0, bad + ["the dump has no `gates` object"]
    mine = all_digests(repo, rev)
    for g in sorted(set(mine) - set(theirs)):
        bad.append(f"{rev[:12]} {g}: declared at {rev[:12]} but not in the dump")
    for g in sorted(set(theirs) - set(mine)):
        bad.append(f"{rev[:12]} {g}: in the dump but not declared at {rev[:12]}")
    for g in sorted(set(mine) & set(theirs)):
        if isinstance(mine[g], str):
            bad.append(f"{rev[:12]} {g}: git objects give no digests ({mine[g]}); the dump gives {theirs[g]}")
            continue
        got = (theirs[g] or {}).get("digests") or {}
        for k in vi.GROUPS:
            if got.get(k) != mine[g].get(k):
                bad.append(f"{rev[:12]} {g} {k}: git objects {mine[g].get(k)} != dump {got.get(k)}")
    return len(set(mine) & set(theirs)), bad


def touched(repo: Repo, rev: str) -> list[str]:
    parents = repo.text("rev-list", "--parents", "-n", "1", rev).split()[1:]
    if not parents:
        return ["*"]
    return [p for p in repo.text("diff", "--name-only", "--no-renames", parents[0], rev).splitlines() if p]


def affected(decls: dict, changed: list[str], gates: list[str]) -> list[str]:
    """The gates whose digests a change to `changed` can alter."""
    if "*" in changed or GATE_INPUTS in changed:
        return list(gates)
    return [g for g in gates if g in decls and any(vi._covers(decls[g], p) for p in changed)]


def extend_history(repo: Repo, chain: list[list], gates: list[str], hist: dict, start: int,
                   timing: dict | None = None) -> dict:
    """Per gate, change points [[chain index, digests or reason]] over chain[start:], extending `hist`."""
    hist = {g: [list(cp) for cp in hist.get(g, [])] for g in gates}
    for i in range(start, len(chain)):
        w0 = time.time()
        rev = chain[i][0]
        todo = gates if i == 0 else affected(declarations(repo, rev), touched(repo, rev), gates)
        if todo:
            for g, d in all_digests(repo, rev, todo).items():
                if not hist[g] or hist[g][-1][1] != d:
                    hist[g].append([i, d])
        if timing is not None:
            timing[rev] = (w0, time.time() - w0, len(todo))
    return hist


def digest_at(points: list[list], i: int):
    k = bisect.bisect_right([p[0] for p in points], i) - 1
    return points[k][1] if k >= 0 else None


# ----------------------------------------------------------------------------------------------------- receipts

def is_green(doc: dict) -> bool:
    """Honest arm passed and planted arm caught, in the vocabulary of the receipt's own kind."""
    if not all(isinstance(doc.get(key), str) and doc[key].strip() for key in ("row", "gate")):
        return False
    o = doc.get("outcomes")
    if not isinstance(o, dict) or set(o) != {"honest", "planted"}:
        return False
    if doc.get("row") == doc.get("gate"):
        return o["honest"] == "PASS" and o["planted"] in GATE_PLANTED_CAUGHT
    return o == ROW_GREEN


def _record(doc: dict, source: str) -> dict:
    return {"id": source, "gate": doc.get("gate"), "revision": doc.get("revision") or "",
            "digest_version": doc.get("digest_version"), "digests": doc.get("digests"),
            "green": is_green(doc)}


def known_receipts(repo: Repo, head: str, store: pathlib.Path) -> tuple[list[dict], list[str]]:
    """Every gate receipt in head's history and in the store, and the refusals."""
    found, refused, seen = [], [], set()
    raw = repo.text("log", "--format=", "--raw", "--no-abbrev", "--no-renames", head, "--", RECEIPTS)
    for line in raw.splitlines():
        if not line.startswith(":"):
            continue
        meta, path = line.split("\t", 1)
        sha, status = meta.split()[3], meta.split()[4]
        rest = path[len(RECEIPTS):]
        if status == "D" or rest.count("/") > 1 or not rest.endswith(".json") or (path, sha) in seen:
            continue
        seen.add((path, sha))
        doc = json.loads(repo.blob(sha))
        key = rest.rsplit("/", 1)[-1][:-5]
        if doc.get("gate") != key:
            refused.append(f"{path} (blob {sha[:12]}): filed under {key} but is a receipt of {doc.get('gate')}")
            continue
        found.append(_record(doc, f"git:{sha}"))
    if store.is_dir():
        for f in sorted(store.iterdir()):
            if not (f.is_file() and re.fullmatch(r"[0-9a-f]{64}", f.name)):
                continue
            data = f.read_bytes()
            if vi.b3_bytes(data) != f"b3:{f.name}":
                refused.append(f"store/{f.name}: its bytes do not hash to its name")
                continue
            doc = json.loads(data)
            found.append(_record(doc, f"store:{f.name}"))
    kept = []
    for r in found:
        if not re.fullmatch(r"[0-9a-f]{40}", r["revision"]) or not repo.is_ancestor(r["revision"], head):
            refused.append(f"{r['id']}: revision {r['revision'][:12] or 'none'} is not an ancestor of {head[:12]}")
        else:
            kept.append(r)
    return sorted(kept, key=lambda r: (r["gate"], r["revision"], r["id"])), sorted(refused)


def start_index(repo: Repo, chain: list[list], pos: dict[str, int], rev0: str) -> int:
    """The first chain index that rev0 is an ancestor of (rev0 is an ancestor of the chain's last revision)."""
    if rev0 in pos:
        return pos[rev0]
    lo, hi = 0, len(chain) - 1
    while lo < hi:  # first-parent descendants of an ancestor stay descendants, so the predicate is monotone
        mid = (lo + hi) // 2
        if repo.is_ancestor(rev0, chain[mid][0]):
            hi = mid
        else:
            lo = mid + 1
    return lo


def intervals(chain: list[list], hist: dict, receipts: list[dict], starts: dict[str, int]) -> list[dict]:
    """Each receipt's maximal runs of chain revisions at which it is fresh."""
    n, rows = len(chain), []
    for r in receipts:
        points = hist.get(r["gate"])
        if not points or r["digest_version"] != vi.DIGEST_VERSION:
            continue
        s = starts[r["revision"]]
        open_from = None
        for k, (i, d) in enumerate(points):
            seg_to = points[k + 1][0] if k + 1 < len(points) else n
            if seg_to <= s:
                continue
            seg_from = max(i, s)
            if d == r["digests"] and open_from is None:
                open_from = seg_from
            elif d != r["digests"] and open_from is not None:
                rows.append((open_from, seg_from, r))
                open_from = None
        if open_from is not None:
            rows.append((open_from, None, r))
    out = []
    for a, b, r in sorted(rows, key=lambda x: (x[0], x[2]["gate"], x[2]["id"])):
        out.append({"gate": r["gate"], "receipt": r["id"], "receipt_revision": r["revision"], "green": r["green"],
                    "valid_from": chain[a][0], "valid_to": chain[b][0] if b is not None else None,
                    "ran_before_window": a == 0 and r["revision"] != chain[0][0]})
    return out


def latest_rows(ledger: pathlib.Path) -> dict[tuple[str, str], dict]:
    rows = {}
    if ledger.exists():
        for line in ledger.read_text().splitlines():
            if line.strip():
                row = json.loads(line)
                rows[(row["receipt"], row["valid_from"])] = row
    return rows


def record(ledger: pathlib.Path, rows: list[dict], head: str) -> list[dict]:
    """Append the rows that opened or closed an interval; refuse to move a recorded valid_to."""
    have = latest_rows(ledger)
    new = []
    for r in rows:
        old = have.get((r["receipt"], r["valid_from"]))
        if old is None or (old["valid_to"] is None and r["valid_to"] is not None):
            new.append({**r, "recorded_at": head})
        elif old["valid_to"] != r["valid_to"]:
            raise Refused(f"{r['gate']} receipt {r['receipt'][:16]} from {r['valid_from'][:12]}: valid_to would move "
                          f"from {(old['valid_to'] or 'open')[:12]} to {(r['valid_to'] or 'open')[:12]}")
    with open(ledger, "a", encoding="utf-8") as f:
        for r in new:
            f.write(json.dumps(r, sort_keys=True) + "\n")
    return new


def coverage(chain: list[list], rows, gates: list[str]) -> tuple[list[dict], list[dict]]:
    """Per chain index, gate -> fresh and gate -> green, from interval rows."""
    pos = {r: i for i, (r, _) in enumerate(chain)}
    n = len(chain)
    fresh = [dict.fromkeys(gates, False) for _ in range(n)]
    green = [dict.fromkeys(gates, False) for _ in range(n)]
    for row in rows:
        if row["gate"] not in fresh[0] or row["valid_from"] not in pos:
            continue
        a = pos[row["valid_from"]]
        b = pos.get(row["valid_to"], n) if row["valid_to"] else n
        for i in range(a, b):
            fresh[i][row["gate"]] = True
            green[i][row["gate"]] = green[i][row["gate"]] or row["green"]
    return fresh, green


def week_share(chain: list[list], flags: list[bool]) -> tuple[float | None, float]:
    """(share of the covered part of the seven days before the last commit during which the flag held, coverage).
    A revision's state holds from its commit time to the next revision's."""
    if not chain:
        return None, 0.0
    end = chain[-1][1]
    lo = end - WEEK_S
    covered = yes = 0
    for i, (_, t) in enumerate(chain[:-1]):
        a, b = max(t, lo), min(chain[i + 1][1], end)
        if b > a:
            covered += b - a
            yes += (b - a) if flags[i] else 0
    return (round(yes / covered, 4) if covered else None), round(covered / WEEK_S, 4)


def may_launch(window: pathlib.Path = WINDOW, bd_063_11_passed: bool = False, free_gib: float | None = None) -> str | None:
    """Why a launch is refused, or None. Shadow mode until BD-063.11 passes (FW-79.13)."""
    if window.exists():
        doc = tomllib.loads(window.read_text())
        if doc.get("running"):
            return f"{window.name} marks a refresh running ({doc.get('rev', '?')}); its loop owns launches"
    if not bd_063_11_passed:
        return "shadow mode: FW-79.13 allows counting digest matches only after BD-063.11 passes"
    if free_gib is not None and free_gib < 100:
        return f"the Data volume has {free_gib:.0f} GiB free, under 100 (FW-79.10)"
    return None


def head_states(repo: Repo, chain: list[list], hist: dict, rows: list[dict], receipts: list[dict],
                gates: list[str]) -> dict[str, dict]:
    n, head = len(chain), chain[-1][0]
    decls = declarations(repo, head)
    out = {}
    for g in gates:
        live = [r for r in rows if r["gate"] == g and r["valid_to"] is None]
        mine = [r for r in receipts if r["gate"] == g]
        d = digest_at(hist[g], n - 1)
        st = {"fresh": bool(live), "green": any(r["green"] for r in live),
              "receipt": max(live, key=lambda r: r["valid_from"])["receipt"] if live else None}
        if not live:
            if isinstance(d, str):
                st["why"] = d
            elif not mine:
                st["why"] = "no receipt"
            else:
                newest = mine[-1]
                for r in mine:
                    if repo.is_ancestor(newest["revision"], r["revision"]):
                        newest = r
                st["why"] = f"inputs changed since {newest['revision'][:12]}"
                st["changed_groups"] = sorted(k for k in vi.GROUPS if (newest["digests"] or {}).get(k) != d.get(k))
                paths = [rel for _, rel in decls[g]["inputs"]] if g in decls else []
                changed = repo.text("diff", "--name-only", "--no-renames", newest["revision"], head, "--", *paths).split()
                st["changed_paths"] = [p for p in changed if "receipts" not in p.split("/")][:20]
                st["changed_paths_total"] = sum("receipts" not in p.split("/") for p in changed)
        out[g] = st
    return out


def frontier(repo: Repo, chain: list[list], hist: dict, rows: list[dict], receipts: list[dict], gates: list[str],
             refused: list[str], window: pathlib.Path) -> dict:
    fresh, green = coverage(chain, rows, gates)
    all_fresh = [all(f.values()) for f in fresh]
    all_green = [all(g.values()) for g in green]
    share, cov = week_share(chain, all_green)
    fshare, _ = week_share(chain, all_fresh)
    newest = lambda flags: next((chain[i][0] for i in range(len(chain) - 1, -1, -1) if flags[i]), None)  # noqa: E731
    states = head_states(repo, chain, hist, rows, receipts, gates)
    return {"schema": "fchem-green-frontier-v1", "head": chain[-1][0], "head_time": chain[-1][1],
            "history_from": chain[0][0], "revisions": len(chain), "gates_total": len(gates),
            "green_frontier": newest(all_green), "fresh_frontier": newest(all_fresh),
            "green_at_head": sum(s["green"] for s in states.values()),
            "fresh_at_head": sum(s["fresh"] for s in states.values()),
            "all_green_share_7d": share, "all_fresh_share_7d": fshare, "week_coverage": cov,
            "gates": states, "receipts_known": len(receipts), "refusals": refused,
            "launch": {"allowed": False, "why": may_launch(window)}}


# ---------------------------------------------------------------------------------------------------- tick, check

def load_state(state_dir: pathlib.Path) -> dict:
    p = state_dir / "state.json"
    return json.loads(p.read_text()) if p.exists() else {}


def save_state(state_dir: pathlib.Path, st: dict) -> None:
    state_dir.mkdir(parents=True, exist_ok=True)
    tmp = state_dir / "state.json.tmp"
    tmp.write_text(json.dumps(st, sort_keys=True))
    tmp.rename(state_dir / "state.json")


def m0_gates(repo: Repo, rev: str) -> list[str]:
    """The gates the refresh runs (as `refresh.m0_gates`): the M0 table and every implemented row's battery."""
    raw = repo.show(rev, "fchem-claims.json")
    if raw is None:
        return []
    claims = json.loads(raw)
    gates = set(claims["gate_evidence"])
    for r in claims.get("rows", []):
        if r.get("implementation_status") == "implemented":
            gates |= set(r.get("gate_battery", []))
    return sorted(gates)


def log_line(rev: str, w0: float, secs: float, outcome: str, detail: dict) -> str:
    return json.dumps({
        "ts": datetime.datetime.fromtimestamp(w0, datetime.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z"),
        "run": f"fw75-keeper-{rev[:12]}", "bead": "BD-063.11", "journey": None, "stage": "FW-75.04/frontier",
        "crate": None, "git_rev": rev, "inputs": [], "outcome": outcome, "refusal": None, "colour": None,
        "grants": [], "policy": None, "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 1},
        "elapsed_ms": round(secs * 1000), "detail": {"fw_bead": "FW-75.04", **detail},
    }, sort_keys=True) + "\n"


def tick(repo: Repo, ref: str = "origin/main", last: int = 50, store: pathlib.Path = STORE,
         ledger: pathlib.Path = LEDGER, out: pathlib.Path = FRONTIER, log: pathlib.Path | None = None,
         state_dir: pathlib.Path = STATE, window: pathlib.Path = WINDOW) -> dict:
    """Process the first-parent revisions of ref after the last tick (the newest `last` on the first tick)."""
    st = load_state(state_dir)
    head = repo.text("rev-parse", ref).strip()
    gates = m0_gates(repo, head)
    old = st.get("chain") or []
    if old and repo.is_ancestor(old[-1][0], head):
        chain = old + repo.first_parent(head, since=old[-1][0])
        start, hist = (len(old), st["hist"]) if st.get("gates") == gates else (0, {})
    else:
        chain, start, hist = repo.first_parent(head, last=last), 0, {}
    timing: dict = {}
    hist = extend_history(repo, chain, gates, hist, start, timing)
    receipts, refused = known_receipts(repo, head, store)
    pos = {r: i for i, (r, _) in enumerate(chain)}
    starts = {r["revision"]: start_index(repo, chain, pos, r["revision"]) for r in receipts}
    rows = intervals(chain, hist, receipts, starts)
    appended = record(ledger, rows, head)
    doc = frontier(repo, chain, hist, rows, receipts, gates, refused, window)
    doc["rows_appended"] = len(appended)
    out.write_text(json.dumps(doc, indent=1, sort_keys=True) + "\n")
    save_state(state_dir, {"chain": chain, "hist": hist, "gates": gates})
    repo.save()
    if log:
        fresh, green = coverage(chain, rows, gates)
        with open(log, "a", encoding="utf-8") as f:
            for i in range(start, len(chain)):
                rev = chain[i][0]
                w0, secs, n = timing[rev]
                ok = all(green[i].values())
                f.write(log_line(rev, w0, secs, "PASS" if ok else "FAIL",
                                 {"all_green": ok, "green": sum(green[i].values()), "fresh": sum(fresh[i].values()),
                                  "gates": len(gates), "gates_recomputed": n}))
    return doc


def scratch(repo: Repo, rev: str, gates: list[str], receipts: list[dict]) -> dict[str, tuple[bool, bool]]:
    """(fresh, green) of each gate at rev, computed directly: no history, no intervals, no chain positions."""
    d = all_digests(repo, rev, gates)
    out = {}
    for g in gates:
        hits = [r for r in receipts if r["gate"] == g and r["digest_version"] == vi.DIGEST_VERSION
                and r["digests"] == d[g] and repo.is_ancestor(r["revision"], rev)]
        out[g] = (bool(hits), any(r["green"] for r in hits))
    return out


def check(repo: Repo, ledger: pathlib.Path, chain: list[list], gates: list[str], store: pathlib.Path,
          head: str, sample: list[int] | None = None) -> list[str]:
    """Compare the ledger's (fresh, green) at each sampled chain revision with a from-scratch computation, and the
    green frontier the ledger gives with the one the samples give."""
    receipts, _ = known_receipts(repo, head, store)
    fresh, green = coverage(chain, list(latest_rows(ledger).values()), gates)
    idx = range(len(chain)) if sample is None else sample
    bad, scratch_green = [], {}
    for i in idx:
        rev = chain[i][0]
        sc = scratch(repo, rev, gates, receipts)
        scratch_green[i] = all(v[1] for v in sc.values())
        for g in gates:
            if (fresh[i][g], green[i][g]) != sc[g]:
                bad.append(f"{rev[:12]} {g}: ledger says {'fresh' if fresh[i][g] else 'void'}"
                           f"{' green' if green[i][g] else ''}, from scratch {'fresh' if sc[g][0] else 'void'}"
                           f"{' green' if sc[g][1] else ''}")
    led = [i for i in idx if all(green[i].values())]
    scr = [i for i in idx if scratch_green[i]]
    if (led[-1] if led else None) != (scr[-1] if scr else None):
        bad.append(f"green frontier over the sample: ledger {led[-1] if led else None}, from scratch {scr[-1] if scr else None}")
    return bad


def main() -> int:
    if sys.argv[1:] == ["--test"]:
        sys.path.insert(0, str(HERE))
        import unittest
        import test_keeper
        r = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromModule(test_keeper))
        return 0 if r.wasSuccessful() else 1
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    t = sub.add_parser("tick")
    t.add_argument("--ref", default="origin/main")
    t.add_argument("--last", type=int, default=50)
    t.add_argument("--log", type=pathlib.Path)
    c = sub.add_parser("check")
    c.add_argument("--sample", type=int, help="check N evenly spaced revisions and the head instead of every one")
    s = sub.add_parser("scratch")
    s.add_argument("rev", nargs="+")
    s.add_argument("--ref", default="origin/main")
    d = sub.add_parser("digests")
    d.add_argument("rev")
    d.add_argument("--gate", action="append")
    q = sub.add_parser("parity")
    q.add_argument("--into", type=pathlib.Path, required=True, help="a directory for the exports (they are kept)")
    q.add_argument("rev", nargs="+")
    rp = sub.add_parser("rust-parity", help="compare `cargo xtask check-gates --dump-exec-inputs` output with rev")
    rp.add_argument("dump", type=pathlib.Path)
    rp.add_argument("rev")
    a = ap.parse_args()
    repo = Repo(ROOT, STATE / "blob_b3.json")
    try:
        if a.cmd == "tick":
            doc = tick(repo, a.ref, a.last, log=a.log)
            print(f"head {doc['head'][:12]} over {doc['revisions']} revisions: {doc['green_at_head']} of "
                  f"{doc['gates_total']} gates green, {doc['fresh_at_head']} fresh; green frontier "
                  f"{(doc['green_frontier'] or 'none')[:12]}; 7-day all-green share {doc['all_green_share_7d']} "
                  f"(week coverage {doc['week_coverage']}); {doc['rows_appended']} rows appended; "
                  f"{len(doc['refusals'])} refusals")
            return 0
        if a.cmd == "check":
            st = load_state(STATE)
            chain, gates = st.get("chain") or [], st.get("gates") or []
            if not chain:
                print("no ticks yet")
                return 1
            sample = None
            if a.sample:
                n = len(chain)
                sample = sorted({round(k * (n - 1) / max(a.sample - 1, 1)) for k in range(a.sample)} | {n - 1})
            bad = check(repo, LEDGER, chain, gates, STORE, chain[-1][0], sample)
            print("\n".join(bad) or f"OK: ledger equals the from-scratch computation at "
                                    f"{len(sample) if sample else len(chain)} of {len(chain)} revisions")
            return 1 if bad else 0
        if a.cmd == "scratch":
            head = repo.text("rev-parse", a.ref).strip()
            receipts, refused = known_receipts(repo, head, STORE)
            for rev in a.rev:
                full = repo.text("rev-parse", rev).strip()
                gates = m0_gates(repo, head)
                sc = scratch(repo, full, gates, receipts)
                print(json.dumps({"revision": full, "fresh": sum(v[0] for v in sc.values()),
                                  "green": sum(v[1] for v in sc.values()), "gates": len(gates),
                                  "void": sorted(g for g, v in sc.items() if not v[0]), "refusals": refused},
                                 indent=1, sort_keys=True))
            return 0
        if a.cmd == "parity":
            a.into.mkdir(parents=True, exist_ok=True)
            failed = 0
            for rev in a.rev:
                full = repo.text("rev-parse", rev).strip()
                t0 = time.time()
                n, bad = parity(repo, full, a.into)
                failed += len(bad)
                print("\n".join(bad) or f"{full}: {n} gates, every digest equal ({time.time() - t0:.0f} s)")
            return 1 if failed else 0
        if a.cmd == "rust-parity":
            full = repo.text("rev-parse", a.rev).strip()
            n, bad = rust_parity(repo, full, json.loads(a.dump.read_text(encoding="utf-8")))
            print("\n".join(bad) or f"{full}: {n} gates, every digest equal to the Rust dump")
            return 1 if bad or n == 0 else 0
        full = repo.text("rev-parse", a.rev).strip()
        print(json.dumps(all_digests(repo, full, a.gate), indent=1, sort_keys=True))
        return 0
    finally:
        repo.save()
        repo.close()


if __name__ == "__main__":
    sys.exit(main())
