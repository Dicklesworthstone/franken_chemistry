#!/usr/bin/env python3
"""FW-78.08: Append-only RFC 6962 SHA-256 Merkle Transparency Log over sealed forecast bodies.

Standard library only (`python3 -I`). Implements RFC 6962 §2.1:
- Empty tree root: SHA-256(b"")
- Leaf hash:       SHA-256(b"\\x00" || leaf_data)
- Interior hash:   SHA-256(b"\\x01" || left || right)
- Split point for n > 1: largest power of two strictly less than n (`k = 1 << ((n - 1).bit_length() - 1)`)

Subcommands:
- append FILE...         append canonical forecast bodies; updates log/leaves.tsv & log/heads.tsv
                         (`appended_at` is when this program added the head. A head cannot hold the time of the
                         commit that contains it: read that from git.)
- prove-inclusion I N    emit RFC 6962 audit/inclusion proof for leaf index I in tree of size N
- prove-consistency M N  emit RFC 6962 consistency proof from tree size M to tree size N
- verify                 recompute every head, verify every inclusion proof and every consecutive
                         consistency proof; fail loudly naming the tampered leaf index or head
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[3]
FW78_DIR = Path(__file__).resolve().parent
DEFAULT_LOG_DIR = FW78_DIR / "log"
DEFAULT_EVENT_LOG = FW78_DIR / "merkle_log.jsonl"

EMPTY_ROOT = hashlib.sha256(b"").digest()


def largest_pow2_less_than(n: int) -> int:
    if n < 2:
        raise ValueError(f"largest_pow2_less_than requires n >= 2, got {n}")
    return 1 << ((n - 1).bit_length() - 1)


def hash_leaf(data: bytes) -> bytes:
    """RFC 6962 §2.1: MTH({d(0)}) = SHA-256(0x00 || d(0))."""
    return hashlib.sha256(b"\x00" + data).digest()


def hash_children(left: bytes, right: bytes) -> bytes:
    """RFC 6962 §2.1: MTH(D[n]) = SHA-256(0x01 || MTH(D[0:k]) || MTH(D[k:n]))."""
    return hashlib.sha256(b"\x01" + left + right).digest()


def merkle_tree_hash_from_leaves(leaf_hashes: list[bytes]) -> bytes:
    """Compute RFC 6962 MTH over pre-hashed leaves (each already SHA-256(0x00 || data))."""
    n = len(leaf_hashes)
    if n == 0:
        return EMPTY_ROOT
    if n == 1:
        return leaf_hashes[0]
    k = largest_pow2_less_than(n)
    return hash_children(
        merkle_tree_hash_from_leaves(leaf_hashes[:k]),
        merkle_tree_hash_from_leaves(leaf_hashes[k:]),
    )


def merkle_tree_hash(raw_leaves: list[bytes]) -> bytes:
    return merkle_tree_hash_from_leaves([hash_leaf(d) for d in raw_leaves])


def inclusion_proof(leaf_hashes: list[bytes], index: int, tree_size: int) -> list[bytes]:
    """RFC 6962 §2.1.1 PATH(m, D[n]) for 0 <= index < tree_size <= len(leaf_hashes)."""
    if not (0 <= index < tree_size <= len(leaf_hashes)):
        raise ValueError(f"invalid inclusion proof args: index={index}, tree_size={tree_size}")
    return _audit_path(index, leaf_hashes[:tree_size])


def _audit_path(m: int, hashes: list[bytes]) -> list[bytes]:
    n = len(hashes)
    if n == 1:
        return []
    k = largest_pow2_less_than(n)
    if m < k:
        return _audit_path(m, hashes[:k]) + [merkle_tree_hash_from_leaves(hashes[k:])]
    return _audit_path(m - k, hashes[k:]) + [merkle_tree_hash_from_leaves(hashes[:k])]


def verify_inclusion(
    leaf_hash: bytes,
    index: int,
    tree_size: int,
    proof: list[bytes],
    expected_root: bytes,
) -> bool:
    """Verify RFC 6962 inclusion proof (RFC 9162 §2.1.3.2 bit-walk)."""
    if not (0 <= index < tree_size):
        return False
    fn = index
    sn = tree_size - 1
    r = leaf_hash
    for p in proof:
        if sn == 0:
            return False
        if (fn & 1) == 1 or fn == sn:
            r = hash_children(p, r)
            while (fn & 1) == 0 and fn != 0:
                fn >>= 1
                sn >>= 1
        else:
            r = hash_children(r, p)
        fn >>= 1
        sn >>= 1
    return sn == 0 and r == expected_root


def consistency_proof(leaf_hashes: list[bytes], m: int, n: int) -> list[bytes]:
    """RFC 6962 §2.1.2 PROOF(m, D[n]) for 1 <= m <= n <= len(leaf_hashes)."""
    if not (1 <= m <= n <= len(leaf_hashes)):
        raise ValueError(f"invalid consistency proof args: m={m}, n={n}")
    if m == n:
        return []
    return _subproof(m, leaf_hashes[:n], True)


def _subproof(m: int, hashes: list[bytes], b: bool) -> list[bytes]:
    n = len(hashes)
    if m == n:
        return [] if b else [merkle_tree_hash_from_leaves(hashes)]
    k = largest_pow2_less_than(n)
    if m <= k:
        return _subproof(m, hashes[:k], b) + [merkle_tree_hash_from_leaves(hashes[k:])]
    return _subproof(m - k, hashes[k:], False) + [merkle_tree_hash_from_leaves(hashes[:k])]


def verify_consistency(
    m: int,
    n: int,
    first_root: bytes,
    second_root: bytes,
    proof: list[bytes],
) -> bool:
    """Verify RFC 6962/9162 §2.1.4.2 consistency proof between tree sizes m and n (1 <= m <= n)."""
    if not (1 <= m <= n):
        return False
    if m == n:
        return len(proof) == 0 and first_root == second_root
    if not proof:
        return False

    path = list(proof)
    if (m & (m - 1)) == 0:
        # m is an exact power of 2: first_root is implicitly the starting node.
        path = [first_root] + path

    fn = m - 1
    sn = n - 1
    while (fn & 1) == 1:
        fn >>= 1
        sn >>= 1

    fr = path[0]
    sr = path[0]
    for c in path[1:]:
        if sn == 0:
            return False
        if (fn & 1) == 1 or fn == sn:
            fr = hash_children(c, fr)
            sr = hash_children(c, sr)
            while (fn & 1) == 0 and fn != 0:
                fn >>= 1
                sn >>= 1
        else:
            sr = hash_children(sr, c)
        fn >>= 1
        sn >>= 1

    return sn == 0 and fr == first_root and sr == second_root


def _b3_bytes(payload: bytes) -> str:
    proc = subprocess.run(["b3sum", "--no-names", "-"], input=payload, capture_output=True, check=True)
    return f"b3:{proc.stdout.decode().strip()}"


def _git_rev() -> str:
    return subprocess.check_output(["git", "-C", str(REPO_ROOT), "rev-parse", "HEAD"], text=True).strip()


def read_leaves_tsv(log_dir: Path) -> list[tuple[int, str, str]]:
    p = log_dir / "leaves.tsv"
    if not p.is_file():
        return []
    rows: list[tuple[int, str, str]] = []
    for line in p.read_text(encoding="utf-8").splitlines()[1:]:
        if not line.strip():
            continue
        idx_s, rel_path, h_hex = line.split("\t")
        rows.append((int(idx_s), rel_path, h_hex))
    return rows


def read_heads_tsv(log_dir: Path) -> list[dict[str, Any]]:
    p = log_dir / "heads.tsv"
    if not p.is_file():
        return []
    rows: list[dict[str, Any]] = []
    for line in p.read_text(encoding="utf-8").splitlines()[1:]:
        if not line.strip():
            continue
        size_s, root_hex, appended_at, witness = line.split("\t")
        rows.append(
            {
                "tree_size": int(size_s),
                "root": root_hex,
                "appended_at": appended_at,
                "witness_status": witness,
            }
        )
    return rows


def write_leaves_tsv(log_dir: Path, rows: list[tuple[int, str, str]]) -> None:
    log_dir.mkdir(parents=True, exist_ok=True)
    lines = ["index\tpath\tleaf_hash"] + [f"{i}\t{p}\t{h}" for i, p, h in rows]
    (log_dir / "leaves.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_heads_tsv(log_dir: Path, heads: list[dict[str, Any]]) -> None:
    log_dir.mkdir(parents=True, exist_ok=True)
    lines = ["tree_size\troot\tappended_at\twitness_status"] + [
        f"{h['tree_size']}\t{h['root']}\t{h['appended_at']}\t{h['witness_status']}"
        for h in heads
    ]
    (log_dir / "heads.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


def emit_event_line(
    event_log: Path,
    *,
    tree_size: int,
    root_hex: str,
    proof_kind: str,
    result: str,
    elapsed_ms: int,
) -> None:
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    payload = f"{tree_size}:{root_hex}:{proof_kind}:{result}".encode("utf-8")
    row = {
        "run": f"fw78-08-log-{ts}",
        "ts": ts,
        "git_rev": _git_rev(),
        "bead": "BD-561",
        "fw_bead": "FW-78.08",
        "stage": "FW-78.08/log",
        "crate": None,
        "journey": None,
        "colour": None,
        "policy": None,
        "grants": [],
        "refusal": None,
        "budget": {"cores": 1, "rss_mib": 256, "wall_s": 60},
        "elapsed_ms": max(1, elapsed_ms),
        "inputs": {"tree_head": _b3_bytes(payload)},
        "outcome": "PASS" if result == "PASS" else "FAIL",
        "size": tree_size,
        "root": root_hex,
        "proof_kind": proof_kind,
        "result": result,
        "witness_status": "none",
    }
    event_log.parent.mkdir(parents=True, exist_ok=True)
    with event_log.open("a", encoding="utf-8") as fh:
        fh.write(json.dumps(row, sort_keys=True) + "\n")


def resolve_leaf_path(rel_or_abs: str, base_dir: Path) -> Path:
    p = Path(rel_or_abs)
    return p if p.is_absolute() else (base_dir / p)


def append_files(
    log_dir: Path,
    files: list[Path],
    base_dir: Path = REPO_ROOT,
    event_log: Path | None = None,
    appended_at: str | None = None,
) -> dict[str, Any]:
    t0 = time.perf_counter_ns()
    if not files:
        raise ValueError("append requires at least one file")

    existing = read_leaves_tsv(log_dir)
    heads = read_heads_tsv(log_dir)

    # Guard append-only invariant: verify every existing leaf on disk matches its recorded hash!
    for idx, rel_p, recorded_hex in existing:
        fp = resolve_leaf_path(rel_p, base_dir)
        if not fp.is_file():
            raise ValueError(f"cannot append: existing leaf index {idx} missing on disk ({rel_p})")
        actual_hex = hash_leaf(fp.read_bytes()).hex()
        if actual_hex != recorded_hex:
            raise ValueError(
                f"cannot append: existing leaf index {idx} was modified on disk ({rel_p})"
            )

    existing_paths = {rel_p for _, rel_p, _ in existing}
    new_rows = list(existing)
    for f in files:
        fp = f.resolve()
        try:
            rel_str = str(fp.relative_to(base_dir.resolve()))
        except ValueError:
            rel_str = str(fp)
        if rel_str in existing_paths:
            raise ValueError(f"refusing duplicate/edit append for already-logged leaf: {rel_str}")
        lh = hash_leaf(fp.read_bytes()).hex()
        new_rows.append((len(new_rows), rel_str, lh))
        existing_paths.add(rel_str)

    all_hashes = [bytes.fromhex(h) for _, _, h in new_rows]
    root_hex = merkle_tree_hash_from_leaves(all_hashes).hex()
    ts = appended_at or dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    new_head = {
        "tree_size": len(new_rows),
        "root": root_hex,
        "appended_at": ts,
        "witness_status": "none",
    }
    heads.append(new_head)
    write_leaves_tsv(log_dir, new_rows)
    write_heads_tsv(log_dir, heads)

    if event_log is not None:
        emit_event_line(
            event_log,
            tree_size=new_head["tree_size"],
            root_hex=root_hex,
            proof_kind="append",
            result="PASS",
            elapsed_ms=(time.perf_counter_ns() - t0) // 1_000_000,
        )
    return new_head


def verify_log(
    log_dir: Path,
    base_dir: Path = REPO_ROOT,
    event_log: Path | None = None,
) -> list[str]:
    """Verify leaves on disk, every head root, every inclusion proof, and consecutive consistency proofs."""
    t0 = time.perf_counter_ns()
    errors: list[str] = []
    leaves = read_leaves_tsv(log_dir)
    heads = read_heads_tsv(log_dir)

    if not heads:
        return ["no heads recorded in heads.tsv"]

    # 1. Verify leaf index continuity and file bytes against leaves.tsv.
    disk_hashes: list[bytes] = []
    for expected_idx, (idx, rel_p, recorded_hex) in enumerate(leaves):
        if idx != expected_idx:
            errors.append(f"leaf index gap/corruption at position {expected_idx}: got index {idx}")
        fp = resolve_leaf_path(rel_p, base_dir)
        if not fp.is_file():
            errors.append(f"leaf index {idx} missing on disk: {rel_p}")
            disk_hashes.append(bytes.fromhex(recorded_hex))
            continue
        actual = hash_leaf(fp.read_bytes())
        if actual.hex() != recorded_hex:
            errors.append(
                f"leaf index {idx} ({rel_p}) modified on disk: recorded {recorded_hex}, actual {actual.hex()}"
            )
        disk_hashes.append(actual)

    # 2. Verify monotonic head sizes and recompute every head root from disk_hashes[:size].
    prev_head: dict[str, Any] | None = None
    for h_idx, head in enumerate(heads):
        sz = head["tree_size"]
        recorded_root = bytes.fromhex(head["root"])
        if sz < 0 or sz > len(disk_hashes):
            errors.append(
                f"head[{h_idx}] size {sz} exceeds available leaves ({len(disk_hashes)}); leaf removed or truncated"
            )
            continue
        recomputed = merkle_tree_hash_from_leaves(disk_hashes[:sz])
        if recomputed != recorded_root:
            # Identify the earliest leaf index under this head that diverged from leaves.tsv if any.
            bad_indices = [
                i
                for i, (_, rel_p, rec_h) in enumerate(leaves[:sz])
                if not resolve_leaf_path(rel_p, base_dir).is_file()
                or hash_leaf(resolve_leaf_path(rel_p, base_dir).read_bytes()).hex() != rec_h
            ]
            errors.append(
                f"head[{h_idx}] (size={sz}) root mismatch: recorded {head['root']}, recomputed {recomputed.hex()} (bad_leaf_indices={bad_indices})"
            )
        # Verify inclusion proof for every leaf in this head.
        for i in range(sz):
            pf = inclusion_proof(disk_hashes, i, sz)
            if not verify_inclusion(disk_hashes[i], i, sz, pf, recorded_root):
                errors.append(
                    f"head[{h_idx}] (size={sz}) inclusion proof failed for leaf index {i}"
                )
        # Verify consistency proof from previous head.
        if prev_head is not None:
            m = prev_head["tree_size"]
            prev_root = bytes.fromhex(prev_head["root"])
            if sz < m:
                errors.append(f"head[{h_idx}] shrinks tree from {m} to {sz}")
            elif m >= 1:
                cpf = consistency_proof(disk_hashes, m, sz)
                if not verify_consistency(m, sz, prev_root, recorded_root, cpf):
                    errors.append(
                        f"consistency proof failed between head[{h_idx - 1}] (size={m}) and head[{h_idx}] (size={sz})"
                    )
        prev_head = head

    if event_log is not None and heads:
        last = heads[-1]
        emit_event_line(
            event_log,
            tree_size=last["tree_size"],
            root_hex=last["root"],
            proof_kind="verify_all",
            result="PASS" if not errors else "FAIL",
            elapsed_ms=(time.perf_counter_ns() - t0) // 1_000_000,
        )
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--log-dir", type=Path, default=DEFAULT_LOG_DIR)
    parser.add_argument("--base-dir", type=Path, default=REPO_ROOT)
    parser.add_argument("--event-log", type=Path, default=DEFAULT_EVENT_LOG)
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_app = sub.add_parser("append")
    p_app.add_argument("files", nargs="+", type=Path)

    p_inc = sub.add_parser("prove-inclusion")
    p_inc.add_argument("index", type=int)
    p_inc.add_argument("size", type=int)

    p_con = sub.add_parser("prove-consistency")
    p_con.add_argument("m", type=int)
    p_con.add_argument("n", type=int)

    sub.add_parser("verify")

    args = parser.parse_args()
    if args.cmd == "append":
        head = append_files(args.log_dir, args.files, base_dir=args.base_dir, event_log=args.event_log)
        print(json.dumps(head, sort_keys=True))
        return 0
    if args.cmd == "prove-inclusion":
        leaves = read_leaves_tsv(args.log_dir)
        hashes = [bytes.fromhex(h) for _, _, h in leaves]
        pf = inclusion_proof(hashes, args.index, args.size)
        root = merkle_tree_hash_from_leaves(hashes[: args.size])
        ok = verify_inclusion(hashes[args.index], args.index, args.size, pf, root)
        print(
            json.dumps(
                {
                    "index": args.index,
                    "size": args.size,
                    "root": root.hex(),
                    "proof": [x.hex() for x in pf],
                    "verified": ok,
                },
                sort_keys=True,
            )
        )
        return 0 if ok else 1
    if args.cmd == "prove-consistency":
        leaves = read_leaves_tsv(args.log_dir)
        hashes = [bytes.fromhex(h) for _, _, h in leaves]
        pf = consistency_proof(hashes, args.m, args.n)
        r1 = merkle_tree_hash_from_leaves(hashes[: args.m])
        r2 = merkle_tree_hash_from_leaves(hashes[: args.n])
        ok = verify_consistency(args.m, args.n, r1, r2, pf)
        print(
            json.dumps(
                {
                    "m": args.m,
                    "n": args.n,
                    "first_root": r1.hex(),
                    "second_root": r2.hex(),
                    "proof": [x.hex() for x in pf],
                    "verified": ok,
                },
                sort_keys=True,
            )
        )
        return 0 if ok else 1
    if args.cmd == "verify":
        errs = verify_log(args.log_dir, base_dir=args.base_dir, event_log=args.event_log)
        if errs:
            for e in errs:
                print(f"FAIL: {e}")
            return 1
        heads = read_heads_tsv(args.log_dir)
        print(
            f"VERIFIED {len(heads)} head(s), latest size={heads[-1]['tree_size']} root={heads[-1]['root']} witness={heads[-1]['witness_status']}"
        )
        return 0
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
