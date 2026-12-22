#!/usr/bin/env python3
"""Refresh M0 gate receipts as one rch job per gate, at most k at once, into an out-of-tree store (FW-75.05).

    refresh.py order   --rev SHA [--times FILE]... [--gate ID]...    print the launch order, longest expected first
    refresh.py run     --rev SHA --k K [--store DIR] [--gate ID]... [--times FILE]... [--export DIR]
    refresh.py import  --rev SHA --label NAME [--store DIR] [--timing FILE] ACTIVATION
    refresh.py publish --rev SHA [--store DIR]                      record the runs' receipts and write refresh.json
    refresh.py prove   --rev SHA [--store DIR] GATE                 print the inclusion proofs of a gate's receipts
    refresh.py verify  --rev SHA [--store DIR]                      recompute the root and check every receipt
    refresh.py --test                                               self-tests (also run by test_refresh.py)

`run` exports the revision with `git archive` into a folder on the build SSD and starts one
`activate_gates.py run --gate ID` per gate as an rch job (`rch exec --job --require-remote`), at most k at a time,
largest expected gate time first (the longest-processing-time rule). Expected times come from FW-75.01's timing lines,
else from TIMES.toml, else 1200 s. A job that leaves no activation record is retried once, after `rch jobs recover`
when rch named a wrapper; a second failure records the gate as `not-run` with the reason. An admission refusal,
where rch started nothing ("all workers at capacity ... retryable"), is not a failed job: the same attempt is
resubmitted every 180 s, at most 20 times, and only then counts as a failure. A job whose activation
record exists has run, live or not, and is not retried. No job starts while the Data volume has under 100 GiB free
(FW-79.10). A gate whose own run took over 3600 s is reported as a RULE 1.1 overrun, never split silently.

`publish` runs `activate_gates.py record --apply` against a fresh export of the revision, never this checkout, so
nothing is written to `main`. Every receipt it issues at the revision is copied into the store under its BLAKE3
address: the flat layout `xtask check-gates --receipt-store DIR` reads for `ledger:b3:<hex>` references.
`runs/<rev>/refresh.json` records each gate's outcome, the measured p, and an RFC 6962 Merkle root (SHA-256) over the
receipts in (gate, row) order, so the exit bundle (FW-74.04) can be checked against one digest; `claims_after.json` is
the export's claims file after recording, with in-tree refs rewritten to ledger refs, for the bundle to apply.

Grouped jobs must agree on revision, schema and execution environment. A failed recorder or an empty result
cannot publish a refresh. If some gates were held back, the other receipts remain available but publication
and verification report an incomplete refresh with a nonzero exit.

Layout of the store (default docs/delivery/FW-75/store/, which no gate declares and git ignores):
    <64-hex>                         a receipt, named by its BLAKE3 digest
    runs/<rev>/<gate>/attempt-N.log  rch output of each attempt
    runs/<rev>/<gate>/gate-out/<gate>/activation.json  what the worker returned
    runs/<rev>/jobs.jsonl            one plan section 56.0 line per attempt
    runs/<rev>/refresh.json          the refresh record

What a refresh does NOT prove: anything `activate_gates.py` does not (see its docstring); that a gate not run here is
fresh; that the receipts serve a claim row (that is `check-chem-claims`).
"""
from __future__ import annotations

import argparse
import concurrent.futures
import datetime
import hashlib
import io
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
import time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RECORDS = ROOT / "docs/delivery/records"
DEFAULT_STORE = HERE / "store"
EXPORT_BASE = pathlib.Path(os.environ.get("BUILD_SSD", "/Volumes/SANDISK_SSD")) / "fw75-refresh"
RECEIPTS = "docs/delivery/BD-063/receipts"
CLAIMS = "fchem-claims.json"
GATE_INPUTS = "registries/gate_inputs.toml"
SCHEMA = "fchem-refresh-v1"
DEFAULT_SECONDS = 1200.0
RULE_1_1_S = 3600.0
MIN_FREE_GIB = 100
ADMIT_TRIES = 20  # admission refusals cleared within 2 to 8 tries at 90 to 180 s apart in December 2026
ADMIT_WAIT_S = 180.0
HEX64 = re.compile(r"[0-9a-f]{64}")
WRAPPER = re.compile(r"\brchw-[0-9a-f-]{8,}\b")


sys.path.insert(0, str(RECORDS))
import verify_index as vi  # noqa: E402  (BLAKE3 as check-gates computes it)


class Refused(Exception):
    """The driver will not do what was asked."""


# ------------------------------------------------------------------------------------------------ hashing and Merkle

def b3(data: bytes) -> str:
    """BLAKE3 hex of `data`, the address `check-gates` checks a store entry against."""
    return vi.b3_bytes(data).removeprefix("b3:")


def leaf_hash(data: bytes) -> bytes:
    return hashlib.sha256(b"\x00" + data).digest()


def node_hash(left: bytes, right: bytes) -> bytes:
    return hashlib.sha256(b"\x01" + left + right).digest()


def split(n: int) -> int:
    """The largest power of two smaller than n (RFC 6962 section 2.1)."""
    k = 1
    while k * 2 < n:
        k *= 2
    return k


def mth(leaves: list[bytes]) -> bytes:
    """Merkle tree hash of RFC 6962 over leaf hashes."""
    if not leaves:
        return hashlib.sha256(b"").digest()
    if len(leaves) == 1:
        return leaves[0]
    k = split(len(leaves))
    return node_hash(mth(leaves[:k]), mth(leaves[k:]))


def audit_path(m: int, leaves: list[bytes]) -> list[bytes]:
    """PATH(m, D[n]) of RFC 6962 section 2.1.1."""
    if len(leaves) <= 1:
        return []
    k = split(len(leaves))
    if m < k:
        return audit_path(m, leaves[:k]) + [mth(leaves[k:])]
    return audit_path(m - k, leaves[k:]) + [mth(leaves[:k])]


def verify_inclusion(index: int, size: int, leaf: bytes, path: list[bytes], root: bytes) -> bool:
    """RFC 9162 section 2.1.3.2."""
    if index >= size:
        return False
    fn, sn, r = index, size - 1, leaf
    for p in path:
        if sn == 0:
            return False
        if fn & 1 or fn == sn:
            r = node_hash(p, r)
            if not fn & 1:
                while fn and not fn & 1:
                    fn, sn = fn >> 1, sn >> 1
        else:
            r = node_hash(r, p)
        fn, sn = fn >> 1, sn >> 1
    return sn == 0 and r == root


# ------------------------------------------------------------------------------------------------------- scheduling

def expected_seconds(gates: list[str], times: list[pathlib.Path]) -> dict[str, float]:
    """Each gate's expected time: summed FW-75.01 timing lines if any, else TIMES.toml's default, else 1200 s."""
    measured: dict[str, float] = {}
    default = DEFAULT_SECONDS
    for path in times:
        if path.suffix == ".toml":
            m = re.search(r"^default_seconds\s*=\s*([\d.]+)", path.read_text(encoding="utf-8"), re.M)
            default = float(m[1]) if m else default
            continue
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            d = json.loads(line)
            stage = d.get("stage", "")
            if stage.startswith("FW-75.01/timing/") and d.get("elapsed_ms") is not None:
                gate = stage.removeprefix("FW-75.01/timing/")
                measured[gate] = measured.get(gate, 0.0) + d["elapsed_ms"] / 1000
    return {g: measured.get(g, default) for g in gates}


def launch_order(expected: dict[str, float]) -> list[str]:
    """Longest expected first; ties by gate id, so the order does not depend on how the list was given."""
    return sorted(expected, key=lambda g: (-expected[g], g))


def schedule(order: list[str], k: int, attempt_fn, may_start=lambda: None) -> dict[str, dict]:
    """Run `attempt_fn(gate, n)` for each gate, at most k at once, in `order`. It returns a dict with `ran` (bool)
    and `reason`; a gate that did not run is tried once more. `may_start()` returns a reason not to start, or None."""
    if k < 1:
        raise Refused("k must be at least 1")
    results: dict[str, dict] = {}

    def one(gate: str) -> dict:
        tries = []
        for n in (1, 2):
            if why := may_start():
                tries.append({"attempt": n, "ran": False, "reason": why})
                break
            r = attempt_fn(gate, n)
            tries.append({"attempt": n, **r})
            if r["ran"]:
                break
        last = tries[-1]
        return {"outcome": "ran" if last["ran"] else "not-run", "reason": None if last["ran"] else last["reason"],
                "attempts": tries}

    with concurrent.futures.ThreadPoolExecutor(max_workers=k) as pool:
        futures = {g: pool.submit(one, g) for g in order}  # the pool starts them in submission order
        for g, f in futures.items():
            results[g] = f.result()
    return results


def free_gib(path: str = "/System/Volumes/Data") -> float:
    p = path if os.path.exists(path) else "/"
    return shutil.disk_usage(p).free / 2**30


def disk_gate() -> str | None:
    gib = free_gib()
    return None if gib >= MIN_FREE_GIB else f"the Data volume has {gib:.0f} GiB free, under {MIN_FREE_GIB} (FW-79.10)"


# ------------------------------------------------------------------------------------------------------ the tree

def git(*args: str, **kw) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, **kw)


def resolve_rev(rev: str) -> str:
    full = git("rev-parse", "--verify", f"{rev}^{{commit}}", text=True).stdout.strip()
    if not re.fullmatch(r"[0-9a-f]{40}", full):
        raise Refused(f"{rev} is not a commit")
    return full


def export(rev: str, dest: pathlib.Path, paths: tuple[str, ...] = ()) -> pathlib.Path:
    """Unpack `git archive rev [paths]` into dest, which must be new or hold exactly this revision's export."""
    return checked_export(rev, dest, git("archive", rev, "--", *paths).stdout)


def checked_export(rev: str, dest: pathlib.Path, archive: bytes) -> pathlib.Path:
    """Check the extracted bytes, including when another run already created the directory."""
    mark = dest / ".fw75-export-rev"
    reuse = dest.exists()
    if dest.is_symlink() or (reuse and (mark.is_symlink() or not mark.is_file() or mark.read_text().strip() != rev)):
        raise Refused(f"{dest} exists and is not an export of {rev}")
    # A matching marker alone cannot distinguish an edited tree, a partial export,
    # or a local build that left outputs under a declared input directory.
    if not reuse:
        dest.mkdir(parents=True)
        subprocess.run(["tar", "-x", "-C", str(dest)], input=archive, check=True)
    expected = {mark} if reuse else set()
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:") as tar:
        for entry in tar:
            path = dest / entry.name
            if path.is_symlink() or not path.is_relative_to(dest) or ".." in path.parts or path == mark:
                raise Refused(f"invalid export path {entry.name}")
            expected.add(path)
            if entry.isdir() and path.is_dir():
                continue
            if (not entry.isfile() or not path.is_file() or (path.stat().st_mode ^ entry.mode) & 0o100
                    or path.read_bytes() != tar.extractfile(entry).read()):
                raise Refused(f"export differs from {rev} at {entry.name}. Use a fresh --export directory")
    extra = next((p for p in dest.rglob("*") if p not in expected), None)
    if extra is not None:
        raise Refused(f"unexpected file in export: {extra.relative_to(dest)}. Use a fresh --export directory")
    if not reuse:
        with mark.open("x", encoding="ascii") as f:
            f.write(rev + "\n")
    return dest


def declared_inputs(tree: pathlib.Path) -> list[str]:
    return sorted({path for gate in vi.parse_gate_inputs(tree / GATE_INPUTS).values() for _, path in gate["inputs"]})


def refuse_declared_store(store: pathlib.Path, tree: pathlib.Path, repo: pathlib.Path = ROOT) -> None:
    """A store inside a declared input would change the gates' own digests: refuse it."""
    try:
        rel = store.resolve().relative_to(repo.resolve())
    except ValueError:
        return  # outside the repository
    for p in declared_inputs(tree):
        if rel.is_relative_to(p) or pathlib.Path(p).is_relative_to(rel):
            raise Refused(f"store {rel} overlaps the declared input {p}: a receipt there would stale the gates")


def m0_gates(claims_text: str) -> list[str]:
    """The gates `activate_gates.py run` takes by default: the M0 table and every implemented row's battery."""
    claims = json.loads(claims_text)
    gates = set(claims["gate_evidence"])
    for r in claims["rows"]:
        if r["implementation_status"] == "implemented":
            gates |= set(r["gate_battery"])
    return sorted(gates)


# --------------------------------------------------------------------------------------------------- one rch job

def utc_now() -> str:
    return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def job_argv(gate: str, dest: pathlib.Path) -> list[str]:
    return ["rch", "exec", "--job", "--require-remote", "--result-dir", f"gate-out/{gate}",
            "--result-dest", str(dest.resolve()),
            "--", "python3", "-I", "docs/delivery/records/activate_gates.py", "run", "--out", f"gate-out/{gate}",
            "--gate", gate]


def activation_of(run_dir: pathlib.Path, gate: str) -> pathlib.Path:
    return run_dir / gate / "gate-out" / gate / "activation.json"


def admission_refused(code: int, out: str) -> bool:
    """rch refused before starting anything: no wrapper was created and it says the refusal is retryable."""
    return code != 0 and not WRAPPER.search(out) and bool(re.search(r"retryable", out)) and bool(
        re.search(r"refus|at capacity|no admissible|busy", out, re.I))


def run_cmd(argv: list[str], cwd: pathlib.Path, env: dict) -> tuple[int, str]:
    p = subprocess.run(argv, cwd=cwd, env=env, capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr


def rch_attempt(rev: str, tree: pathlib.Path, run_dir: pathlib.Path, log, gate: str, n: int, run=run_cmd,
                sleep=time.sleep, admit_tries: int = ADMIT_TRIES, admit_wait: float = ADMIT_WAIT_S) -> dict:
    """One rch job for one gate. `ran` is whether an activation record came back.

    An admission refusal (nothing started) is waited out and resubmitted, at most `admit_tries` submissions
    `admit_wait` seconds apart; it is not a failed job, so it does not use up the gate's one retry."""
    dest = run_dir / gate
    dest.mkdir(parents=True, exist_ok=True)
    act = activation_of(run_dir, gate)
    if act.exists():
        act.rename(act.with_name(f"activation.attempt-before-{n}.json"))  # a stale record must not count
    for t in range(1, admit_tries + 1):
        submitted = utc_now()
        env = {**os.environ, "FCHEM_GIT_REV": rev, "FCHEM_SUBMITTED_AT": submitted,
               "RCH_ENV_ALLOWLIST": "FCHEM_GIT_REV,FCHEM_SUBMITTED_AT", "RCH_SYNC_TIMEOUT_MS": "400000",
               "RCH_DISABLE_TARGET_REUSE": "1", "RCH_REQUIRE_REMOTE": "1", "RCH_BUILD_SLOTS": "1",
               "RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS": "1800"}
        t0 = time.monotonic()
        code, out = run(job_argv(gate, dest), tree, env)
        wall = time.monotonic() - t0
        with open(dest / f"attempt-{n}.log", "a", encoding="utf-8") as f:
            f.write(f"submission {t} at {submitted} exit {code} wall_s {wall:.1f}\n{out}\n")
        if not act.exists() and admission_refused(code, out) and t < admit_tries:
            log(gate, n, submitted, wall, "FAIL", f"admission refused, submission {t} of {admit_tries}; nothing started")
            sleep(admit_wait)
            continue
        break
    ran = act.exists()
    reason = None if ran else f"rch exited {code} and returned no activation record"
    if not ran and admission_refused(code, out):
        reason += f" (admission refused {admit_tries} times)"
    if not ran and (ids := WRAPPER.findall(out)):
        rc, rec = run(["rch", "jobs", "recover", ids[-1]], tree, dict(os.environ))
        (dest / f"attempt-{n}.recover.log").write_text(rec)
        ran = act.exists()  # recovery may deliver the results
        reason = None if ran else reason + f"; recover {ids[-1]} exited {rc}"
    log(gate, n, submitted, wall, "PASS" if ran else "FAIL", reason)
    return {"ran": ran, "reason": reason, "exit": code, "wall_s": round(wall, 3), "submissions": t}


def log_line(rev: str, run_id: str, gate: str, n: int, ts: str, wall: float, outcome: str, reason: str | None) -> str:
    return json.dumps({
        "ts": ts, "run": run_id, "bead": "BD-063.11", "journey": None, "stage": f"FW-75.05/refresh/{gate}",
        "crate": None, "git_rev": rev, "inputs": [], "outcome": outcome, "refusal": None, "colour": None, "grants": [],
        "policy": None, "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 2}, "elapsed_ms": round(wall * 1000),
        "detail": {"fw_bead": "FW-75.05", "attempt": n, "reason": reason},
    }, sort_keys=True) + "\n"


# --------------------------------------------------------------------------------------------------- publishing

def record_in(tree: pathlib.Path, activations: list[pathlib.Path]) -> subprocess.CompletedProcess:
    """`activate_gates.py record --apply` with the export as its root and this repository's history for git."""
    env = {**os.environ, "GIT_DIR": str(ROOT / ".git")}
    # The child starts in the export. Relative store paths refer to the caller's directory.
    return subprocess.run([sys.executable, "-I", str(tree.resolve() / "docs/delivery/records/activate_gates.py"), "record",
                           *(str(a.resolve()) for a in activations), "--apply"], cwd=tree, env=env,
                          capture_output=True, text=True)


def receipts_at(tree: pathlib.Path, rev: str) -> list[tuple[str, str, str, bytes]]:
    """(gate, row, path, bytes) of every receipt in the tree that names `rev`, in (gate, row, path) order."""
    out = []
    for f in sorted((tree / RECEIPTS).rglob("*.json")):
        raw = f.read_bytes()
        d = json.loads(raw)
        if d.get("revision") == rev:
            out.append((d["gate"], d.get("row") or d["gate"], f.relative_to(tree).as_posix(), raw))
    return sorted(out, key=lambda t: (t[0], t[1], t[2]))


def put(store: pathlib.Path, raw: bytes) -> str:
    h = b3(raw)
    path = store / h
    if path.exists():
        if path.read_bytes() != raw:
            raise Refused(f"store entry {h} holds other bytes")
    else:
        tmp = path.with_name(f".{h}.tmp")
        tmp.write_bytes(raw)
        tmp.rename(path)
    return h


def ledger_claims(text: str, published: dict[str, str]) -> str:
    """The claims text with each refreshed in-tree receipt ref replaced by its ledger ref."""
    for rel, h in published.items():
        text = text.replace(f'"receipt:{rel}"', f'"ledger:b3:{h}"')
    return text


def publish(rev: str, store: pathlib.Path, tree: pathlib.Path, gates: dict[str, dict] | None = None,
            meta: dict | None = None, record=record_in) -> dict:
    refuse_declared_store(store, ROOT)
    run_dir = store / "runs" / rev
    acts = sorted(run_dir.glob("*/gate-out/*/activation.json"))
    if not acts:
        raise Refused(f"no activation records under {run_dir}")
    p = record(tree, acts)
    with (run_dir / "record.log").open("a", encoding="utf-8") as log:
        log.write(p.stdout + p.stderr)
    found = receipts_at(tree, rev)
    # record returns 1 both for held gates and for aborts such as a failed merge.
    # Only a completed partial run can supply receipts. Never replace the previous
    # claims or refresh with the contents of a failed recording directory.
    held = re.search(rf"^{len(found)} receipts, [1-9][0-9]* held back, at {rev}$", p.stdout, re.MULTILINE)
    if not found or (p.returncode and not (p.returncode == 1 and held)):
        raise Refused(f"no usable refresh (record exit {p.returncode}, {len(found)} receipts). See {run_dir}/record.log")
    published = {path: put(store, raw) for _, _, path, raw in found}
    leaves = [leaf_hash(raw) for *_, raw in found]
    claims = ledger_claims((tree / CLAIMS).read_text(encoding="utf-8"), published)
    (run_dir / "claims_after.json").write_text(claims, encoding="utf-8")
    per_gate = gates if gates is not None else {}
    for a in acts:
        doc = json.loads(a.read_text(encoding="utf-8"))
        for g, body in doc["gates"].items():
            entry = per_gate.setdefault(g, {"outcome": "ran", "reason": None, "attempts": []})
            entry["state"] = body.get("state", "not-live")
            entry["gate_wall_s"] = body.get("gate_wall_s")
            entry["overrun"] = bool(body.get("gate_wall_s") and body["gate_wall_s"] > RULE_1_1_S)
            entry["problems"] = body.get("problems", [])
            entry["activation_b3"] = b3(a.read_bytes())
    doc = {
        "schema": SCHEMA, "revision": rev, **(meta or {}),
        "gates": per_gate,
        "overruns": sorted(g for g, e in per_gate.items() if e.get("overrun")),
        "record_exit": p.returncode,
        "receipts": [{"gate": g, "row": r, "path": path, "b3": published[path]} for g, r, path, _ in found],
        "merkle": {"alg": "rfc6962-sha256", "size": len(leaves), "root": mth(leaves).hex()},
        "claims_after_b3": b3(claims.encode()),
    }
    (run_dir / "refresh.json").write_text(json.dumps(doc, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    return doc


ACTIVATION_SCHEMAS = {"fchem-gate-activation-v1", "fchem-gate-activation-v2"}


def activation_part(data: bytes, name: str, rev: str) -> dict:
    """Check the fields the recorder needs to combine groups before filing one."""
    doc = json.loads(data)
    if (not isinstance(doc, dict) or not isinstance(doc.get("schema"), str)
            or doc["schema"] not in ACTIVATION_SCHEMAS):
        raise Refused(f"{name} is not an activation")
    if doc.get("revision") != rev:
        raise Refused(f"{name} ran at {doc.get('revision')}, not {rev}")
    env = doc.get("env")
    if not isinstance(env, dict) or not all(isinstance(env.get(k), str) and env[k] for k in ("isa", "host_class")):
        raise Refused(f"{name} lacks an execution environment")
    if not isinstance(doc.get("gates"), dict) or not doc["gates"]:
        raise Refused(f"{name} contains no gates")
    return doc


def import_activation(store: pathlib.Path, rev: str, label: str, activation: pathlib.Path,
                      timing: pathlib.Path | None = None) -> pathlib.Path:
    """File an activation produced outside `run` (one job holding several gates) where `publish` reads it.

    Refuses one of another revision or schema, a gate already filed under another label for this revision, and a
    label that already holds other bytes; filing the same bytes again changes nothing."""
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", label):
        raise Refused(f"label {label!r} must be letters, digits, dot, dash or underscore")
    refuse_declared_store(store, ROOT)
    data = activation.read_bytes()
    doc = activation_part(data, activation.name, rev)
    run_dir = store / "runs" / rev
    dest = activation_of(run_dir, label)
    filed = {}
    for a in run_dir.glob("*/gate-out/*/activation.json"):
        if a == dest:
            continue
        part = activation_part(a.read_bytes(), a.parent.name, rev)
        if part["schema"] != doc["schema"] or part["env"] != doc["env"]:
            raise Refused(f"{label} and {a.parent.name} differ in activation schema or environment")
        filed.update(dict.fromkeys(part["gates"], a.parent.name))
    twice = sorted(g for g in doc["gates"] if g in filed)
    if twice:
        raise Refused(f"already filed for {rev[:12]} under another label: " +
                      ", ".join(f"{g} ({filed[g]})" for g in twice))
    # Read each input once. Check both destinations before filing either, then
    # file the activation last since it makes the group visible to publish.
    files = {dest.with_name("timing.jsonl"): timing.read_bytes()} if timing is not None else {}
    files[dest] = data
    for target, raw in files.items():
        if target.exists() and target.read_bytes() != raw:
            raise Refused(f"{target.relative_to(store)} already holds other bytes")
    dest.parent.mkdir(parents=True, exist_ok=True)
    for target, raw in files.items():
        if target.exists():
            continue
        tmp = target.with_name(f".{target.name}.{os.getpid()}.tmp")
        with tmp.open("xb") as f:
            f.write(raw)
        tmp.rename(target)
    return dest


def record_tree(rev: str) -> pathlib.Path:
    """A new, minimal export of `rev` for `record` to write into; never reused, so runs cannot mix."""
    EXPORT_BASE.mkdir(parents=True, exist_ok=True)
    dest = pathlib.Path(tempfile.mkdtemp(prefix=f"record-{rev[:12]}-", dir=EXPORT_BASE)) / "t"
    return export(rev, dest, (CLAIMS, "docs/delivery/records", RECEIPTS))


def load_refresh(store: pathlib.Path, rev: str) -> dict:
    return json.loads((store / "runs" / rev / "refresh.json").read_text(encoding="utf-8"))


def prove(store: pathlib.Path, rev: str, gate: str) -> list[dict]:
    doc = load_refresh(store, rev)
    leaves = [leaf_hash((store / r["b3"]).read_bytes()) for r in doc["receipts"]]
    out = []
    for i, r in enumerate(doc["receipts"]):
        if r["gate"] == gate:
            out.append({"gate": gate, "row": r["row"], "b3": r["b3"], "index": i, "size": len(leaves),
                        "path": [h.hex() for h in audit_path(i, leaves)], "root": doc["merkle"]["root"]})
    if not out:
        raise Refused(f"no receipt of {gate} in the refresh of {rev}")
    return out


def verify(store: pathlib.Path, rev: str) -> list[str]:
    """Problems with the stored refresh: a receipt whose bytes do not match its name, its revision, or the root."""
    doc, bad = load_refresh(store, rev), []
    if doc.get("schema") != SCHEMA or doc.get("revision") != rev:
        bad.append("refresh has another schema or revision")
    if doc.get("record_exit") != 0:
        bad.append(f"incomplete refresh: record exit {doc.get('record_exit')}")
    claims = store / "runs" / rev / "claims_after.json"
    if not claims.is_file() or b3(claims.read_bytes()) != doc.get("claims_after_b3"):
        bad.append("claims_after.json is missing or differs from the refresh")
    root = bytes.fromhex(doc["merkle"]["root"])
    rows = doc["receipts"]
    if not rows:
        bad.append("refresh contains no receipts")
    leaves = []
    for r in rows:
        raw = (store / r["b3"]).read_bytes()
        if b3(raw) != r["b3"]:
            bad.append(f"{r['b3']}: its bytes do not hash to its name")
        if json.loads(raw).get("revision") != rev:
            bad.append(f"{r['b3']}: names another revision")
        leaves.append(leaf_hash(raw))
    for i, r in enumerate(rows):
        if not verify_inclusion(i, len(leaves), leaves[i], audit_path(i, leaves), root):
            bad.append(f"{r['gate']}/{r['row']}: inclusion proof fails against the recorded root")
    if len(rows) != doc["merkle"]["size"]:
        bad.append("the receipt count differs from the tree size")
    return bad


# ------------------------------------------------------------------------------------------------------------ run

def run(rev: str, k: int, store: pathlib.Path, gates: list[str], times: list[pathlib.Path],
        export_dir: pathlib.Path | None) -> int:
    tree = export(rev, export_dir or EXPORT_BASE / rev[:12] / "tree")
    refuse_declared_store(store, tree)
    if store.resolve().is_relative_to(tree.resolve()):
        raise Refused("put the receipt store outside the exported source tree")
    store.mkdir(parents=True, exist_ok=True)
    run_dir = store / "runs" / rev
    run_dir.mkdir(parents=True, exist_ok=True)
    gates = gates or m0_gates((tree / CLAIMS).read_text(encoding="utf-8"))
    order = launch_order(expected_seconds(gates, times))
    run_id = f"fw75-refresh-{rev[:12]}-{utc_now()}"
    lock = threading.Lock()

    def log(gate, n, ts, wall, outcome, reason):
        with lock, open(run_dir / "jobs.jsonl", "a", encoding="utf-8") as f:
            f.write(log_line(rev, run_id, gate, n, ts, wall, outcome, reason))
        print(f"{gate} attempt {n}: {outcome}{'' if reason is None else ' (' + reason + ')'} {wall:.0f} s", flush=True)

    started, t0 = utc_now(), time.monotonic()
    results = schedule(order, k, lambda g, n: rch_attempt(rev, tree, run_dir, log, g, n), disk_gate)
    meta = {"k": k, "order": order, "started": started, "ended": utc_now(), "p_s": round(time.monotonic() - t0, 3)}
    doc = publish(rev, store, record_tree(rev), results, meta)
    print(f"refresh of {rev}: {sum(g['outcome'] == 'ran' for g in results.values())} of {len(order)} gates ran, "
          f"{len(doc['receipts'])} receipts, root {doc['merkle']['root']}, p {meta['p_s']:.0f} s, "
          f"overruns {doc['overruns'] or 'none'}")
    return 0 if doc["record_exit"] == 0 and all(g["outcome"] == "ran" for g in results.values()) else 1


def main() -> int:
    if sys.argv[1:] == ["--test"]:
        sys.path.insert(0, str(HERE))
        import unittest
        import test_refresh
        r = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromModule(test_refresh))
        return 0 if r.wasSuccessful() else 1
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("order", "run", "import", "publish", "prove", "verify"):
        s = sub.add_parser(name)
        s.add_argument("--rev", required=True)
        s.add_argument("--store", type=pathlib.Path, default=DEFAULT_STORE)
        if name in ("order", "run"):
            s.add_argument("--gate", action="append", default=[])
            s.add_argument("--times", type=pathlib.Path, action="append", default=[])
        if name == "run":
            s.add_argument("--export", type=pathlib.Path)
        if name == "run":
            s.add_argument("--k", type=int, default=4)
        if name == "prove":
            s.add_argument("gate")
        if name == "import":
            s.add_argument("--label", required=True, help="a name for the job, such as chem-1")
            s.add_argument("--timing", type=pathlib.Path)
            s.add_argument("activation", type=pathlib.Path)
    a = ap.parse_args()
    try:
        rev = resolve_rev(a.rev)
        if a.cmd == "order":
            gates = a.gate or m0_gates(git("show", f"{rev}:{CLAIMS}", text=True).stdout)
            exp = expected_seconds(gates, a.times)
            for g in launch_order(exp):
                print(f"{exp[g]:10.1f}  {g}")
            return 0
        if a.cmd == "run":
            return run(rev, a.k, a.store, a.gate, a.times, a.export)
        if a.cmd == "import":
            dest = import_activation(a.store, rev, a.label, a.activation, a.timing)
            print(f"filed {len(json.loads(dest.read_text())['gates'])} gates as {dest.relative_to(a.store)}")
            return 0
        if a.cmd == "publish":
            doc = publish(rev, a.store, record_tree(rev))
            print(json.dumps({k: doc[k] for k in ("merkle", "overruns", "record_exit")}))
            return doc["record_exit"]
        if a.cmd == "prove":
            print(json.dumps(prove(a.store, rev, a.gate), indent=1))
            return 0
        bad = verify(a.store, rev)
        print("\n".join(bad) or f"OK: every receipt of the refresh of {rev} matches its name, revision and root")
        return 1 if bad else 0
    except (Refused, OSError, ValueError, subprocess.CalledProcessError) as e:
        print(f"refused: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
