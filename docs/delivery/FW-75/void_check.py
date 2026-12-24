#!/usr/bin/env python3
"""FW-75.03. Pre-push check listing M0 gate receipts that a change will void.

Usage (from repository root):
    python3 -I docs/delivery/FW-75/void_check.py [--against REV] [--target REV] [--window PATH] [--json] [--log PATH]
    python3 -I docs/delivery/FW-75/void_check.py --last N [--ref REF] [--verify-keeper] [--log PATH]

Compares `fchem-exec-input-v1` execution-input digests between `--against` (default `origin/main`) and
`--target` (default `HEAD`) directly from Git objects via `keeper.py` + `verify_index.py`, listing every
voided gate and its changed declared paths (including renames into or out of declared directories).

Exit codes:
    0 — check succeeded and no announced window/freeze in `docs/delivery/FW-75/WINDOW.toml` is violated
        (empty list for unrelated / documentation-only changes)
    2 — invalid arguments, Git error, or malformed WINDOW.toml / gate registry
    3 — an active refresh window or freeze in `WINDOW.toml` covers at least one voided gate

This script never runs or issues a gate and grants no claim or exit criterion.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import pathlib
import subprocess
import sys
import time
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "docs/delivery/records")]
import keeper as K  # noqa: E402
import verify_index as vi  # noqa: E402

WINDOW = HERE / "WINDOW.toml"
STATE = HERE / "store/keeper"


def resolve_rev(repo: K.Repo, spec: str) -> str:
    try:
        sha = repo.text("rev-parse", "--verify", f"{spec}^{{commit}}").strip()
    except subprocess.CalledProcessError as exc:
        raise ValueError(f"cannot resolve commit {spec!r}: {exc.stderr.decode(errors='replace').strip()}") from exc
    if not vi.HEX40_RE.fullmatch(sha):
        raise ValueError(f"unexpected commit sha for {spec!r}: {sha!r}")
    return sha


def diff_paths(repo: K.Repo, base_rev: str, target_rev: str) -> list[str]:
    """Changed paths between `base_rev` and `target_rev` with rename detection disabled so renames list both paths."""
    if base_rev == target_rev:
        return []
    raw = repo.git("diff", "--name-only", "--no-renames", "--no-ext-diff", "-z", base_rev, target_rev)
    names = sorted({p.decode("utf-8") for p in raw.split(b"\0") if p})
    # Ignore evidence-only edits to fchem-claims.json whose projected bytes are unchanged.
    filtered: list[str] = []
    for name in names:
        if name.rsplit("/", 1)[-1] == "fchem-claims.json":
            b_old = repo.show(base_rev, name)
            b_new = repo.show(target_rev, name)
            if b_old is not None and b_new is not None:
                if vi.b3_bytes(vi.project_bytes(name, b_old)) == vi.b3_bytes(vi.project_bytes(name, b_new)):
                    continue
        filtered.append(name)
    return filtered


def read_window(window_path: pathlib.Path) -> dict:
    """Parse `WINDOW.toml` when present. Active if `running`, `freeze`, or `active` is true."""
    if not window_path.exists():
        return {"active": False, "gates": None, "rev": None, "owner": None, "path": str(window_path)}
    try:
        doc = tomllib.loads(window_path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as exc:
        raise ValueError(f"invalid window file {window_path}: {exc}") from exc
    active = bool(doc.get("running") or doc.get("freeze") or doc.get("active"))
    raw_gates = doc.get("gates")
    gates: list[str] | None = None
    if raw_gates is not None:
        if not isinstance(raw_gates, list) or not all(isinstance(g, str) and g.strip() for g in raw_gates):
            raise ValueError(f"{window_path}: `gates` must be a list of non-empty gate IDs")
        gates = sorted(set(raw_gates)) or None
    return {
        "active": active,
        "gates": gates,
        "rev": doc.get("rev"),
        "owner": doc.get("owner"),
        "path": str(window_path),
    }


def _covered_paths(decl: dict | None, changed: list[str]) -> set[str]:
    if not decl:
        return set()
    return {p for p in changed if "receipts" not in p.split("/") and vi._covers(decl, p)}


def compute_voids(
    repo: K.Repo,
    base_rev: str,
    target_rev: str,
    *,
    decls_cache: dict[str, dict] | None = None,
    digests_cache: dict[str, dict] | None = None,
) -> dict:
    """Return every gate whose `fchem-exec-input-v1` digests change between `base_rev` and `target_rev`."""
    dc = decls_cache if decls_cache is not None else {}
    gc = digests_cache if digests_cache is not None else {}
    base_decls = dc.setdefault(base_rev, K.declarations(repo, base_rev))
    changed = diff_paths(repo, base_rev, target_rev)
    registry_changed = vi.GATE_INPUTS_PATH in changed
    target_decls = dc.setdefault(target_rev, K.declarations(repo, target_rev) if registry_changed else base_decls)

    all_gates = sorted(set(base_decls) | set(target_decls))
    candidate_gates = (
        all_gates
        if registry_changed
        else sorted(
            g
            for g in all_gates
            if _covered_paths(base_decls.get(g), changed) or _covered_paths(target_decls.get(g), changed)
        )
    )
    if not candidate_gates:
        if base_rev in gc and target_rev not in gc:
            gc[target_rev] = gc[base_rev]
        return {
            "schema": "fchem-void-check-v1",
            "against": base_rev,
            "target": target_rev,
            "gates_checked": len(all_gates),
            "voided": [],
        }

    base_digests = gc.get(base_rev)
    if base_digests is None:
        base_digests = K.all_digests(repo, base_rev, candidate_gates)
    target_digests = gc.get(target_rev)
    if target_digests is None:
        target_digests = K.all_digests(repo, target_rev, candidate_gates)

    voided: list[dict] = []
    for gate in candidate_gates:
        old_d = base_digests.get(gate)
        new_d = target_digests.get(gate)
        if old_d == new_d:
            continue
        if isinstance(old_d, dict) and isinstance(new_d, dict):
            groups = [k for k in vi.GROUPS if old_d.get(k) != new_d.get(k)]
        else:
            groups = list(vi.GROUPS)
        paths = _covered_paths(base_decls.get(gate), changed) | _covered_paths(target_decls.get(gate), changed)
        if base_decls.get(gate) != target_decls.get(gate):
            paths.add(vi.GATE_INPUTS_PATH)
        voided.append({
            "gate": gate,
            "groups": groups,
            "changed_paths": sorted(paths),
        })
    return {
        "schema": "fchem-void-check-v1",
        "against": base_rev,
        "target": target_rev,
        "gates_checked": len(all_gates),
        "voided": voided,
    }


def window_violations(result: dict, window: dict) -> list[str]:
    if not window["active"]:
        return []
    voided_ids = [row["gate"] for row in result["voided"]]
    if window["gates"] is None:
        return voided_ids
    scope = set(window["gates"])
    return [g for g in voided_ids if g in scope]


def _encode(value: object) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def log_record(result: dict, blocked: list[str], started: float, keeper_match: bool | None = None) -> dict:
    """Build one §56.0 JSONL record conforming to `docs/delivery/LOG_SCHEMA.md`."""
    ts = datetime.now(timezone.utc).isoformat(timespec="microseconds").replace("+00:00", "Z")
    inputs = {
        "checker": vi.b3_file(pathlib.Path(__file__).resolve()),
        "keeper": vi.b3_file(pathlib.Path(K.__file__).resolve()),
        "verifier": vi.b3_file(pathlib.Path(vi.__file__).resolve()),
        "voided": vi.b3_bytes(_encode(result["voided"]).encode("utf-8")),
    }
    outcome = "FAIL" if blocked or keeper_match is False else "PASS"
    detail = {
        "bead": "FW-75.03",
        "against": result["against"],
        "target": result["target"],
        "gates_checked": result["gates_checked"],
        "voided_count": len(result["voided"]),
        "voided_gates": [r["gate"] for r in result["voided"]],
        "window_blocked": blocked,
    }
    if keeper_match is not None:
        detail["keeper_match"] = keeper_match
    return {
        "ts": ts,
        "run": f"void-check-{result['target'][:12]}-{ts}",
        "bead": "BD-063.11",
        "journey": None,
        "stage": "void-check",
        "crate": None,
        "git_rev": result["target"],
        "inputs": inputs,
        "outcome": outcome,
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"cores": 1, "rss_mib": 256, "wall_s": 60},
        "elapsed_ms": max(0, int(1000 * (time.monotonic() - started))),
        "detail": detail,
    }


def verify_against_keeper(repo: K.Repo, base_rev: str, target_rev: str, result: dict) -> tuple[bool, list[str]]:
    """Verify voided gate set agrees exactly with `keeper.extend_history` over `[base_rev, target_rev]`."""
    decls = K.declarations(repo, target_rev)
    gates = sorted(set(K.declarations(repo, base_rev)) | set(decls))
    chain = [[base_rev, 0], [target_rev, 1]]
    hist = K.extend_history(repo, chain, gates, {}, 0)
    keeper_voided = sorted(g for g in gates if K.digest_at(hist[g], 0) != K.digest_at(hist[g], 1))
    mine = sorted(r["gate"] for r in result["voided"])
    if mine == keeper_voided:
        return True, []
    return False, [
        f"{target_rev[:12]}: void_check={mine} != keeper={keeper_voided}",
    ]


def _format_human(result: dict, window: dict, blocked: list[str]) -> str:
    lines = [
        f"void-check {result['against'][:12]}..{result['target'][:12]}: "
        f"{len(result['voided'])} of {result['gates_checked']} gates voided"
    ]
    for row in result["voided"]:
        paths = ", ".join(row["changed_paths"][:8])
        if len(row["changed_paths"]) > 8:
            paths += f", ... (+{len(row['changed_paths']) - 8} more)"
        lines.append(f"  {row['gate']} [{','.join(row['groups'])}]: {paths}")
    if blocked:
        rev = window.get("rev") or "?"
        lines.append(
            f"BLOCKED (exit 3): active refresh window in {window['path']} (rev={rev}) "
            f"covers {len(blocked)} voided gate(s): {', '.join(blocked)}"
        )
    return "\n".join(lines)


def run_last(repo: K.Repo, ref: str, n: int, window: dict, verify_keeper: bool,
             log_path: pathlib.Path | None, as_json: bool) -> int:
    head = resolve_rev(repo, ref)
    chain = repo.first_parent(head, last=n + 1)
    if len(chain) < 2:
        raise ValueError(f"need at least 2 first-parent commits at {ref!r}")
    decls_cache: dict[str, dict] = {}
    keeper_hist: dict | None = None
    keeper_gates: list[str] = []
    if verify_keeper:
        all_g: set[str] = set()
        for rev, _ in chain:
            all_g.update(decls_cache.setdefault(rev, K.declarations(repo, rev)))
        keeper_gates = sorted(all_g)
        keeper_hist = K.extend_history(repo, chain, keeper_gates, {}, 0)

    records: list[dict] = []
    reports: list[dict] = []
    mismatches: list[str] = []
    for i in range(1, len(chain)):
        started = time.monotonic()
        base_rev, target_rev = chain[i - 1][0], chain[i][0]
        res = compute_voids(repo, base_rev, target_rev, decls_cache=decls_cache)
        blocked = window_violations(res, window)
        km: bool | None = None
        if keeper_hist is not None:
            keeper_voided = sorted(
                g for g in keeper_gates if K.digest_at(keeper_hist[g], i - 1) != K.digest_at(keeper_hist[g], i)
            )
            mine = sorted(r["gate"] for r in res["voided"])
            km = mine == keeper_voided
            if not km:
                mismatches.append(f"{target_rev[:12]}: void_check={mine} != keeper={keeper_voided}")
        res["window_blocked"] = blocked
        if km is not None:
            res["keeper_match"] = km
        reports.append(res)
        records.append(log_record(res, blocked, started, keeper_match=km))
    if log_path is not None:
        log_path.parent.mkdir(parents=True, exist_ok=True)
        with log_path.open("w", encoding="utf-8") as fh:
            for rec in records:
                fh.write(_encode(rec) + "\n")
    if as_json:
        print(_encode(reports))
    else:
        for res in reports:
            print(f"{res['target'][:12]} (vs {res['against'][:12]}): {len(res['voided'])} voided"
                  + (f" keeper_match={res['keeper_match']}" if "keeper_match" in res else ""))
        if mismatches:
            print("MISMATCHES:\n" + "\n".join(mismatches), file=sys.stderr)
    return 1 if mismatches else 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--against", default="origin/main", help="baseline commit/ref (default: origin/main)")
    ap.add_argument("--target", default="HEAD", help="target commit/ref to check (default: HEAD)")
    ap.add_argument("--window", type=pathlib.Path, default=WINDOW, help="path to WINDOW.toml")
    ap.add_argument("--repo", type=pathlib.Path, default=ROOT, help="git repository root")
    ap.add_argument("--json", action="store_true", help="emit JSON instead of human summary")
    ap.add_argument("--log", type=pathlib.Path, help="write §56.0 JSONL log to PATH")
    ap.add_argument("--last", type=int, help="check each of the last N first-parent commits against its parent")
    ap.add_argument("--verify-keeper", action="store_true", help="cross-check voided gates against keeper.py")
    args = ap.parse_args(argv)

    cache_file = (STATE / "blob_b3.json") if args.repo.resolve() == ROOT.resolve() else None
    repo = K.Repo(args.repo.resolve(), cache_file)
    try:
        window = read_window(args.window)
        if args.last is not None:
            if args.last < 1:
                raise ValueError("--last must be >= 1")
            return run_last(repo, args.target, args.last, window, args.verify_keeper, args.log, args.json)
        started = time.monotonic()
        base_rev = resolve_rev(repo, args.against)
        target_rev = resolve_rev(repo, args.target)
        res = compute_voids(repo, base_rev, target_rev)
        blocked = window_violations(res, window)
        km: bool | None = None
        if args.verify_keeper:
            km, bad = verify_against_keeper(repo, base_rev, target_rev, res)
            if bad:
                print("\n".join(bad), file=sys.stderr)
        res["window_blocked"] = blocked
        if km is not None:
            res["keeper_match"] = km
        if args.log is not None:
            args.log.parent.mkdir(parents=True, exist_ok=True)
            with args.log.open("w", encoding="utf-8") as fh:
                fh.write(_encode(log_record(res, blocked, started, keeper_match=km)) + "\n")
        if args.json:
            print(_encode(res))
        else:
            print(_format_human(res, window, blocked))
        if km is False:
            return 1
        return 3 if blocked else 0
    finally:
        repo.save()
        repo.close()


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, KeyError, OSError, subprocess.SubprocessError, K.Refused) as exc:
        print(f"void-check: {exc}", file=sys.stderr)
        sys.exit(2)
