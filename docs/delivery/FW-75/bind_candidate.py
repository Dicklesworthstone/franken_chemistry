#!/usr/bin/env python3
r"""FW-75.11: Bind out-of-tree gate activations to one candidate across check-gates, check-chem-claims, and exit_record.

Produces an explicit read-only candidate view, content-addressed receipt body store, minimal read-only
Git ancestry pack, and `candidate_index.json` in a new SSD directory outside the inputs, then verifies
and replays the exact same selected bytes through all three canonical consumers:
  1. `xtask check-gates`
  2. `xtask check-chem-claims`
  3. `docs/delivery/BD-075/exit_record.py`

Never mutates tracked inputs, never creates a git checkout or worktree, never falls back silently to
older material or external stores, and never promotes a partial selection to strict M0.
"""

from __future__ import annotations

import argparse
import contextlib
import importlib.util
import io
import json
import os
import pathlib
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from collections.abc import Iterator
from typing import Any

REPO_ROOT = pathlib.Path(__file__).resolve().parents[3]
RECORDS_DIR = REPO_ROOT / "docs/delivery/records"
EXIT_RECORD_SCRIPT = REPO_ROOT / "docs/delivery/BD-075/exit_record.py"
DEFAULT_XTASK_BIN = pathlib.Path(
    os.environ.get("FCHEM_XTASK_BIN") or (REPO_ROOT / "target/local/debug/xtask")
).absolute()

INDEX_SCHEMA = "fchem-candidate-activation-index-v1"
HEX40_RE = re.compile(r"^[0-9a-f]{40}$")
HEX64_RE = re.compile(r"^[0-9a-f]{64}$")
B3_RE = re.compile(r"^b3:[0-9a-f]{64}$")
G_RUNG_01_COMPONENTS = (
    "G-VV-CG0-01",
    "G-VV-CG0-04",
    "G-VV-CG0-12",
    "G-VV-CG3-01",
    "G-VV-CG3-02",
)
STAGING_REL = "crates/fchem-vv/registers/g_vv_staging.toml"
CLAIMS_REL = "fchem-claims.json"
GATE_INPUTS_REL = "registries/gate_inputs.toml"


def _load_module(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load module {name} from {path}")
    mod = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(mod)
    return mod


def load_verify_index():
    return _load_module("fw75_verify_index", RECORDS_DIR / "verify_index.py")


def load_activate_gates():
    return _load_module("fw75_activate_gates", RECORDS_DIR / "activate_gates.py")


def loads_strict(text: str, label: str = "json") -> Any:
    """Parse JSON while failing closed on any duplicate object key at any depth."""

    def no_dups(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
        out: dict[str, Any] = {}
        for k, v in pairs:
            if k in out:
                raise ValueError(f"{label}: duplicate JSON key {k!r}")
            out[k] = v
        return out

    def bad_number(token):
        raise ValueError(f"{label}: invalid JSON number {token}")

    try:
        return json.loads(text, object_pairs_hook=no_dups, parse_constant=bad_number)
    except json.JSONDecodeError as exc:
        raise ValueError(f"{label}: invalid JSON: {exc}") from exc


def safe_rel_path(rel: str, root: pathlib.Path, *, label: str = "path") -> pathlib.Path:
    """Resolve a strictly relative, non-escaping, non-symlink path under `root`."""
    if not rel or "\x00" in rel or rel.startswith("/") or "\\" in rel:
        raise ValueError(f"{label}: unsafe path {rel!r}")
    parts = pathlib.PurePosixPath(rel).parts
    if any(p in ("", ".", "..") for p in parts):
        raise ValueError(f"{label}: path escape rejected {rel!r}")
    root_res = root.resolve()
    cur = root_res
    for part in parts:
        cur = cur / part
        if cur.is_symlink():
            raise ValueError(f"{label}: symlink rejected at {rel!r}")
    resolved = cur.resolve()
    try:
        resolved.relative_to(root_res)
    except ValueError as exc:
        raise ValueError(f"{label}: resolved path escapes root: {rel!r}") from exc
    return resolved


def git_run(repo: pathlib.Path, args: list[str], *, env: dict[str, str] | None = None, input_bytes: bytes | None = None) -> bytes:
    proc = subprocess.run(
        ["git", "-C", str(repo), *args],
        input=input_bytes,
        capture_output=True,
        # Callers that inspect an export pass its history explicitly. Otherwise
        # consult the named repository even under an enclosing lane's GIT_DIR.
        env=env if env is not None else {k: v for k, v in os.environ.items() if not k.startswith("GIT_")},
        check=False,
        timeout=120,
    )
    if proc.returncode != 0:
        err = proc.stderr.decode("utf-8", errors="replace").strip()
        raise RuntimeError(f"git {' '.join(args)} failed (exit {proc.returncode}): {err}")
    return proc.stdout


def clean_git_env(git_dir: pathlib.Path, work_tree: pathlib.Path) -> dict[str, str]:
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    env["GIT_DIR"] = str(git_dir.resolve())
    env["GIT_WORK_TREE"] = str(work_tree.resolve())
    env["GIT_OPTIONAL_LOCKS"] = "0"
    env["GIT_CONFIG_NOSYSTEM"] = "1"
    return env


def export_readonly_history(repo: pathlib.Path, rev: str, dest_history: pathlib.Path, extra_revs: list[str] | None = None) -> None:
    """Export a read-only commit-graph pack for ancestry checks without creating a clone or worktree."""
    for sub in ("objects/pack", "info", "refs"):
        (dest_history / sub).mkdir(parents=True, exist_ok=True)
    revs = [rev] + [r for r in (extra_revs or []) if r and r != rev]
    commit_ids = git_run(repo, ["rev-list", *revs])
    pack_path = dest_history / "objects/pack/history.pack"
    pack_bytes = git_run(repo, ["pack-objects", "-q", "--threads=1", "--stdout"], input_bytes=commit_ids)
    pack_path.write_bytes(pack_bytes)
    git_run(dest_history, ["index-pack", "--threads=1", str(pack_path.resolve())])
    (dest_history / "HEAD").write_text(f"{rev}\n", encoding="utf-8")
    (dest_history / "config").write_text("[core]\n\trepositoryformatversion = 0\n\tbare = false\n", encoding="utf-8")
    (dest_history / "info/exclude").write_text("*\n", encoding="utf-8")
    _chmod_readonly_tree(dest_history)


def staging_dir(prefix: str) -> pathlib.Path:
    """An isolated, non-checkout source export retained for inspection."""
    stage = REPO_ROOT.parent / ".release-staging"
    stage.mkdir(exist_ok=True)
    return pathlib.Path(tempfile.mkdtemp(prefix=prefix, dir=stage))


@contextlib.contextmanager
def staged_fixture(prefix: str):
    root = staging_dir(prefix)
    try:
        yield root
    finally:
        _chmod_readonly_tree(root)


def _chmod_readonly_tree(root: pathlib.Path) -> None:
    for folder, _, files in os.walk(root, topdown=False):
        for name in files:
            path = os.path.join(folder, name)
            if not os.path.islink(path):
                os.chmod(path, 0o444)
        os.chmod(folder, 0o555)


def chmod_writable_tree(root: pathlib.Path) -> None:
    """Helper for test cleanup of read-only temporary directories."""
    if not root.exists():
        return
    for folder, _, files in os.walk(root, topdown=True):
        os.chmod(folder, stat.S_IRWXU)
        for name in files:
            p = os.path.join(folder, name)
            if not os.path.islink(p):
                os.chmod(p, stat.S_IRUSR | stat.S_IWUSR)


def derive_requirements(tree: pathlib.Path) -> dict[str, Any]:
    """Derive gate declarations, M0 table, claim-row batteries, ungated rows, and unused declarations dynamically."""
    gi_path = tree / GATE_INPUTS_REL
    claims_path = tree / CLAIMS_REL
    staging_path = tree / STAGING_REL
    for req_path, label in ((gi_path, GATE_INPUTS_REL), (claims_path, CLAIMS_REL), (staging_path, STAGING_REL)):
        if not req_path.is_file() or req_path.is_symlink():
            raise ValueError(f"missing required candidate graph/declaration file: {label}")

    gi_doc = tomllib.loads(gi_path.read_text(encoding="utf-8"))
    declared_gates = sorted({str(g["id"]) for g in gi_doc.get("gate", []) if isinstance(g, dict) and "id" in g})
    declared_set = set(declared_gates)

    staging_doc = tomllib.loads(staging_path.read_text(encoding="utf-8"))
    m0_staging = sorted(
        str(g["id"])
        for g in staging_doc.get("gate", [])
        if isinstance(g, dict) and g.get("live_phase") == "M0"
    )

    claims_doc = loads_strict(claims_path.read_text(encoding="utf-8"), CLAIMS_REL)
    ge_map = claims_doc.get("gate_evidence")
    if not isinstance(ge_map, dict):
        raise ValueError(f"{CLAIMS_REL}: missing top-level gate_evidence object")
    # G-WEDGE-00 is the exit: its entry holds measured rows and no gate receipt.
    m0_table_entries = sorted(ge_map.keys() - {"G-WEDGE-00"})
    m0_table_set = set(m0_table_entries)

    impl_rows = []
    ungated_rows = []
    row_bindings = []
    row_gate_ids: set[str] = set()
    for row in claims_doc.get("rows", []):
        qoi = str(row["qoi"])
        key = "/".join(str(row[k]) for k in ("subject_family", "numerical_image", "qoi"))
        if row.get("implementation_status") == "implemented":
            battery = sorted(str(g) for g in row.get("gate_battery", []))
            impl_rows.append({
                "qoi": qoi,
                "row_key": key,
                "subject_family": str(row["subject_family"]),
                "gate_battery": battery,
            })
            for gid in battery:
                row_gate_ids.add(gid)
                ev = row.get("gate_evidence", {}).get(gid, {})
                row_bindings.append({
                    "qoi": qoi,
                    "row_key": key,
                    "subject_family": str(row["subject_family"]),
                    "gate": gid,
                    "planted": ev.get("planted"),
                    "honest": ev.get("honest"),
                })
        else:
            ungated_rows.append({
                "qoi": qoi,
                "row_key": key,
                "implementation_status": str(row.get("implementation_status")),
                "gate": str(row.get("gate")),
            })

    claim_only_gates = sorted(row_gate_ids - m0_table_set)
    required_union = sorted(m0_table_set | row_gate_ids)
    unused_declarations = sorted(declared_set - set(required_union))
    undeclared_required = sorted(set(required_union) - declared_set)

    return {
        "declared_gates": declared_gates,
        "declared_count": len(declared_gates),
        "m0_staging_gates": m0_staging,
        "m0_staging_count": len(m0_staging),
        "m0_table_entries": m0_table_entries,
        "m0_table_count": len(m0_table_entries),
        "claim_only_gates": claim_only_gates,
        "required_union": required_union,
        "required_union_count": len(required_union),
        "unused_declarations": unused_declarations,
        "undeclared_required": undeclared_required,
        "implemented_rows": impl_rows,
        "implemented_row_count": len(impl_rows),
        "ungated_rows": ungated_rows,
        "ungated_row_count": len(ungated_rows),
        "row_gate_ids": sorted(row_gate_ids),
        "row_gate_count": len(row_gate_ids),
        "row_bindings": row_bindings,
        "row_binding_count": len(row_bindings),
    }


def join_activations(docs: list[dict[str, Any]], ag) -> dict[str, Any]:
    """Join compatible activation documents in order-independent form; refuse duplicates or mismatches."""
    if not docs:
        raise ValueError("at least one activation document is required")
    first = docs[0]
    schema = first.get("schema")
    if schema not in ag.READABLE:
        raise ValueError(f"unsupported activation schema: {schema!r}")
    rev = first.get("revision")
    if not isinstance(rev, str) or not HEX40_RE.match(rev):
        raise ValueError(f"invalid activation revision: {rev!r}")
    env = first.get("env")
    if not isinstance(env, dict):
        raise ValueError("activation env must be an object")

    merged_gates: dict[str, Any] = {}
    for idx, d in enumerate(docs):
        if d.get("schema") != schema:
            raise ValueError(f"activation[{idx}] schema mismatch: {d.get('schema')!r} != {schema!r}")
        if d.get("revision") != rev:
            raise ValueError(f"activation[{idx}] revision mismatch: {d.get('revision')!r} != {rev!r}")
        if d.get("env") != env:
            raise ValueError(f"activation[{idx}] env mismatch: {d.get('env')!r} != {env!r}")
        gates = d.get("gates")
        if not isinstance(gates, dict):
            raise ValueError(f"activation[{idx}] missing gates map")
        for gid, gval in sorted(gates.items()):
            if gid in merged_gates:
                raise ValueError(f"duplicate gate {gid!r} across activations")
            if not isinstance(gval, dict):
                raise ValueError(f"gate {gid!r} payload must be an object")
            merged_gates[gid] = {**gval, "date": d.get("date"), "files": d.get("files", {})}
    return {
        "schema": schema,
        "revision": rev,
        "date": first.get("date"),
        "env": env,
        "gates": dict(sorted(merged_gates.items())),
    }


def _texts(value: Any) -> Iterator[str]:
    """Every key and every text in a JSON value."""
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        yield from value
        value = list(value.values())
    if isinstance(value, list):
        for item in value:
            yield from _texts(item)


def _needed_export_paths(repo: pathlib.Path, rev: str, ag, vi) -> list[str]:
    """Compute the exact minimal set of tracked paths required by all 3 consumers (avoids 150+ MB plan snapshots)."""
    cargo_text = git_run(repo, ["show", f"{rev}:Cargo.toml"]).decode("utf-8")
    members = tomllib.loads(cargo_text)["workspace"]["members"]
    gi_text = git_run(repo, ["show", f"{rev}:{GATE_INPUTS_REL}"]).decode("utf-8")
    declared_paths = ag.declared(gi_text)
    base_paths = {
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "franken-stack.lock",
        ".cargo/config.toml",
        CLAIMS_REL,
        GATE_INPUTS_REL,
        STAGING_REL,
        "registries",
        "plan/spec",
        "data/journeys",
        "data/vv-corpus/chem",
        "docs/delivery/SINGLE_ISA_BRANCH.md",
        "docs/delivery/wedge-1-manifest.json",
        "docs/delivery/BD-063/receipts",
        "docs/adr/ADR-128-pu-series-scope.md",
        *members,
        *declared_paths,
    }
    # Filter to paths that actually exist in `rev` (future candidates may omit optional files).
    ls_out = git_run(repo, ["ls-tree", "--name-only", "-r", rev]).decode("utf-8").splitlines()
    tracked_set = set(ls_out)
    # check-gates opens what a gate entry cites, such as the build-time log of G-WEDGE-00.
    if CLAIMS_REL in tracked_set:
        claims = loads_strict(git_run(repo, ["show", f"{rev}:{CLAIMS_REL}"]).decode("utf-8"), CLAIMS_REL)
        base_paths |= tracked_set.intersection(_texts(claims.get("gate_evidence", {})))
    selected: list[str] = []
    for p in sorted(base_paths):
        clean = p.rstrip("/")
        if clean in tracked_set or any(t.startswith(clean + "/") for t in ls_out):
            selected.append(clean)
    return selected


def _export_candidate_tree(repo: pathlib.Path, rev: str, view_dir: pathlib.Path) -> None:
    """Export the candidate's declared inputs & verifier files into `view_dir` without a checkout or worktree."""
    vi = load_verify_index()
    ag = load_activate_gates()
    paths = _needed_export_paths(repo, rev, ag, vi)
    view_dir.mkdir(parents=True, exist_ok=True)
    archive = git_run(repo, ["archive", rev, "--", *paths])
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        tar.extractall(view_dir, filter="data")


def build_bundle(
    *,
    repo_root: pathlib.Path,
    candidate_rev: str,
    activation_paths: list[pathlib.Path],
    dest_dir: pathlib.Path,
    base_rev: str | None = None,
    branch: str = "single-isa",
    policy: str = "reuse",
    override_claims_text: str | None = None,
    export_full_tree: bool = True,
) -> dict[str, Any]:
    """Create an explicit, relocatable, read-only candidate bundle outside `repo_root`."""
    if branch not in ("single-isa", "dual-isa"):
        raise ValueError(f"invalid branch {branch!r}")
    if policy not in ("reuse", "exact"):
        raise ValueError(f"invalid policy {policy!r}")

    repo_res = repo_root.resolve()
    dest_res = dest_dir.resolve()
    try:
        dest_res.relative_to(repo_res)
        raise ValueError(f"destination {dest_dir} must be outside repository root {repo_root}")
    except ValueError as exc:
        if "must be outside" in str(exc):
            raise
    if dest_dir.exists() and any(dest_dir.iterdir()):
        raise ValueError(f"destination {dest_dir} must be empty or non-existent")

    vi = load_verify_index()
    ag = load_activate_gates()

    rev = git_run(repo_root, ["rev-parse", "--verify", f"{candidate_rev}^{{commit}}"]).decode().strip()
    eff_base = (
        git_run(repo_root, ["rev-parse", "--verify", f"{base_rev}^{{commit}}"]).decode().strip()
        if base_rev
        else rev
    )

    # Check activation inputs and compute deterministic input digests before reading/joining.
    act_digests: dict[str, str] = {}
    act_docs: list[dict[str, Any]] = []
    seen_act_paths: set[pathlib.Path] = set()
    for p in activation_paths:
        rp = p.resolve()
        if rp in seen_act_paths:
            raise ValueError(f"duplicate activation source path: {p}")
        seen_act_paths.add(rp)
        raw = p.read_bytes()
        act_digests[p.name if p.name not in act_digests else str(rp)] = vi.b3_bytes(raw)
        act_docs.append(loads_strict(raw.decode("utf-8"), str(p)))

    joined = join_activations(act_docs, ag)
    act_rev = joined["revision"]

    # Validate ancestry between activation revision and candidate revision.
    if act_rev != rev:
        if policy == "exact":
            raise ValueError(
                f"exact policy forbids carry: activation revision {act_rev} != candidate {rev}"
            )
        anc = subprocess.run(
            ["git", "-C", str(repo_root), "merge-base", "--is-ancestor", act_rev, rev],
            capture_output=True,
            check=False,
            timeout=60,
        )
        if anc.returncode != 0:
            raise ValueError(f"activation revision {act_rev} is not an ancestor of candidate {rev}")

    dest_dir.mkdir(parents=True, exist_ok=True)
    view_dir = dest_dir / "view"
    bodies_dir = dest_dir / "bodies"
    history_dir = dest_dir / "history"
    base_dir = dest_dir / "base"
    bodies_dir.mkdir(parents=True, exist_ok=True)
    base_dir.mkdir(parents=True, exist_ok=True)

    # Export candidate tree and minimal read-only Git ancestry pack.
    _export_candidate_tree(repo_root, rev, view_dir)
    export_readonly_history(repo_root, rev, history_dir, extra_revs=[eff_base, act_rev])

    # Export base claims snapshot for comparison-base integrity.
    base_claims_bytes = git_run(repo_root, ["show", f"{eff_base}:{CLAIMS_REL}"])
    base_claims_path = base_dir / "fchem-claims.json"
    base_claims_path.write_bytes(base_claims_bytes)
    os.chmod(base_claims_path, 0o444)

    # Prepare candidate receipts against the activation revision's tree (for accurate declared_files check
    # when activation is from an ancestor revision, or directly against view_dir when exact).
    orig_claims_bytes = (view_dir / CLAIMS_REL).read_bytes()
    orig_claims_text = override_claims_text if override_claims_text is not None else orig_claims_bytes.decode("utf-8")
    if override_claims_text is not None:
        if vi.project_bytes(CLAIMS_REL, override_claims_text.encode("utf-8")) != vi.project_bytes(CLAIMS_REL, orig_claims_bytes):
            raise ValueError("override claims alters non-evidence projected fields")

    if act_rev == rev:
        prep_tree = view_dir
        prep = ag.prepare_record(prep_tree, orig_claims_text, joined, act_rev, vi, ref_mode="ledger")
    else:
        # Prepare receipts against act_rev's exported tree, then bind them onto candidate claims.
        with staged_fixture("fchem-fw75-activation-") as act_tmp:
            _export_candidate_tree(repo_root, act_rev, act_tmp)
            act_claims_bytes = (act_tmp / CLAIMS_REL).read_bytes()
            if vi.project_bytes(CLAIMS_REL, orig_claims_text.encode("utf-8")) != vi.project_bytes(CLAIMS_REL, act_claims_bytes):
                raise ValueError(f"projected claims changed between {act_rev} and {rev}")
            prep = ag.prepare_record(act_tmp, orig_claims_text, joined, act_rev, vi, ref_mode="ledger")

    # Write content-addressed body store (`bodies/<hex64>`).
    for hex64, body_text in sorted(prep["bodies_by_hex"].items()):
        if not HEX64_RE.match(hex64):
            raise ValueError(f"invalid body hash {hex64!r}")
        bp = safe_rel_path(hex64, bodies_dir, label="body")
        body_bytes = body_text.encode("utf-8")
        if vi.b3_bytes(body_bytes) != f"b3:{hex64}":
            raise ValueError(f"internal digest mismatch for body {hex64}")
        bp.write_bytes(body_bytes)
        os.chmod(bp, 0o444)

    # Write updated claims into view (evidence-only diff verified by prepare_record).
    view_claims_bytes = prep["claims_text"].encode("utf-8")
    (view_dir / CLAIMS_REL).write_bytes(view_claims_bytes)

    # Compute requirements and selection completeness on the candidate view.
    reqs = derive_requirements(view_dir)
    selected_gate_ids = set(prep["selected_gates"].keys())
    missing_required = sorted(set(reqs["required_union"]) - selected_gate_ids)
    complete_strict = (len(missing_required) == 0) and (len(prep["held"]) == 0) and (len(prep["lacking"]) == 0)
    selection_mode = "complete_strict_attempt" if complete_strict else "diagnostic_partial"

    # Compute per-gate trace digests from the joined activation.
    trace_digests = {
        gid: vi.b3_bytes(json.dumps(gval, sort_keys=True).encode("utf-8"))
        for gid, gval in sorted(joined["gates"].items())
    }

    # Build explicit round-trip entry if G-RUNG-01 was selected.
    g_rung_entry = prep["selected_gates"].get("G-RUNG-01")
    round_trip_binding = (
        {
            "gate": "G-RUNG-01",
            "row": "G-RUNG-01",
            "scope": "m0_round_trip",
            "ref": g_rung_entry["ref"],
            "b3": g_rung_entry["b3"],
            "components": list(G_RUNG_01_COMPONENTS),
        }
        if g_rung_entry
        else None
    )

    index_doc = {
        "schema": INDEX_SCHEMA,
        "candidate_rev": rev,
        "activation_rev": act_rev,
        "base_rev": eff_base,
        "branch": branch,
        "policy": policy,
        "selection_mode": selection_mode,
        "strict_m0_eligible": complete_strict,
        "layout": {
            "view_rel": "view",
            "bodies_rel": "bodies",
            "history_rel": "history",
            "base_claims_rel": "base/fchem-claims.json",
        },
        "digests": {
            "candidate_claims_raw_b3": vi.b3_bytes(orig_claims_bytes),
            "claims_projection_b3": vi.b3_bytes(vi.project_bytes(CLAIMS_REL, orig_claims_bytes)),
            "view_claims_b3": vi.b3_bytes(view_claims_bytes),
            "base_claims_b3": vi.b3_bytes(base_claims_bytes),
            "gate_inputs_b3": vi.b3_file(view_dir / GATE_INPUTS_REL),
            "staging_b3": vi.b3_file(view_dir / STAGING_REL),
            "activation_files": dict(sorted(act_digests.items())),
            "trace_digests": trace_digests,
        },
        "requirements": {
            "declared_count": reqs["declared_count"],
            "m0_staging_count": reqs["m0_staging_count"],
            "m0_table_count": reqs["m0_table_count"],
            "claim_only_gates": reqs["claim_only_gates"],
            "required_union_count": reqs["required_union_count"],
            "unused_declarations": reqs["unused_declarations"],
            "undeclared_required": reqs["undeclared_required"],
            "implemented_row_count": reqs["implemented_row_count"],
            "ungated_row_count": reqs["ungated_row_count"],
            "row_gate_count": reqs["row_gate_count"],
            "row_binding_count": reqs["row_binding_count"],
        },
        "bindings": {
            "gates": prep["selected_gates"],
            "round_trip": round_trip_binding,
            "claim_rows": prep["selected_rows"],
            "missing_required": missing_required,
        },
        "held": prep["held"],
        "lacking": prep["lacking"],
        "env": joined["env"],
        "tool_identities": {
            "bind_candidate_b3": vi.b3_file(pathlib.Path(__file__).resolve()),
            "activate_gates_b3": vi.b3_file(RECORDS_DIR / "activate_gates.py"),
            "verify_index_b3": vi.b3_file(RECORDS_DIR / "verify_index.py"),
            "exit_record_b3": vi.b3_file(EXIT_RECORD_SCRIPT),
        },
    }

    # Protect view source files against accidental writes (read-only view).
    _chmod_readonly_tree(view_dir)
    os.chmod(bodies_dir, 0o555)
    os.chmod(base_dir, 0o555)

    index_path = dest_dir / "candidate_index.json"
    index_bytes = (json.dumps(index_doc, indent=2, sort_keys=True) + "\n").encode("utf-8")
    index_path.write_bytes(index_bytes)
    os.chmod(index_path, 0o444)
    return index_doc


def merge_bundles(bundle_a: pathlib.Path, bundle_b: pathlib.Path, dest_dir: pathlib.Path) -> dict[str, Any]:
    """Merge two candidate bundles ONLY when candidate/base/projection/env match and every binding is unambiguous."""
    idx_a = loads_strict((bundle_a / "candidate_index.json").read_text(encoding="utf-8"), "bundle_a")
    idx_b = loads_strict((bundle_b / "candidate_index.json").read_text(encoding="utf-8"), "bundle_b")
    for key in ("candidate_rev", "base_rev", "branch", "env"):
        if idx_a.get(key) != idx_b.get(key):
            raise ValueError(f"cannot merge bundles with differing {key}: {idx_a.get(key)!r} != {idx_b.get(key)!r}")
    if idx_a["digests"]["claims_projection_b3"] != idx_b["digests"]["claims_projection_b3"]:
        raise ValueError("cannot merge bundles with differing claims projection")
    if idx_a["digests"]["base_claims_b3"] != idx_b["digests"]["base_claims_b3"]:
        raise ValueError("cannot merge bundles with differing base claims digest")

    # Refuse any overlapping gate or row binding that maps to a different body digest.
    for bucket in ("gates", "claim_rows"):
        ma = idx_a["bindings"][bucket]
        mb = idx_b["bindings"][bucket]
        for k in sorted(set(ma) & set(mb)):
            if ma[k]["b3"] != mb[k]["b3"] or ma[k]["ref"] != mb[k]["ref"]:
                raise ValueError(f"ambiguous binding conflict on {bucket}[{k!r}]: {ma[k]['b3']} != {mb[k]['b3']}")

    if dest_dir.exists() and any(dest_dir.iterdir()):
        raise ValueError(f"merge destination {dest_dir} must be empty or non-existent")

    # Copy read-only view/history/base from bundle_a and union bodies + bindings.
    dest_dir.mkdir(parents=True, exist_ok=True)
    shutil.copytree(bundle_a / "view", dest_dir / "view")
    chmod_writable_tree(dest_dir / "view")
    shutil.copytree(bundle_a / "history", dest_dir / "history")
    shutil.copytree(bundle_a / "base", dest_dir / "base")
    bodies_dest = dest_dir / "bodies"
    bodies_dest.mkdir(parents=True, exist_ok=True)
    for src_b in (bundle_a / "bodies", bundle_b / "bodies"):
        for f in sorted(src_b.iterdir()):
            if f.is_file():
                dst = bodies_dest / f.name
                if dst.exists():
                    if dst.read_bytes() != f.read_bytes():
                        raise ValueError(f"conflicting body bytes for {f.name}")
                else:
                    shutil.copyfile(f, dst)
                    os.chmod(dst, 0o444)

    # Merge claims evidence for the union of unambiguous bindings.
    vi = load_verify_index()
    claims_a = loads_strict((bundle_a / "view" / CLAIMS_REL).read_text(encoding="utf-8"), "claims_a")
    claims_b = loads_strict((bundle_b / "view" / CLAIMS_REL).read_text(encoding="utf-8"), "claims_b")
    for gid, entry in idx_b["bindings"]["gates"].items():
        if gid in claims_b["gate_evidence"] and gid not in idx_a["bindings"]["gates"]:
            claims_a["gate_evidence"][gid] = claims_b["gate_evidence"][gid]
    rows_b_by_qoi = {r["qoi"]: r for r in claims_b["rows"]}
    for idx_r, row in enumerate(claims_a["rows"]):
        qoi = row["qoi"]
        rb = rows_b_by_qoi[qoi]
        if rb.get("gate") == "green" and row.get("gate") != "green":
            claims_a["rows"][idx_r] = rb
    merged_claims_text = json.dumps(claims_a, indent=2, ensure_ascii=False) + "\n"
    if vi.project_bytes(CLAIMS_REL, merged_claims_text.encode("utf-8")) != vi.project_bytes(
        CLAIMS_REL, (bundle_a / "view" / CLAIMS_REL).read_bytes()
    ):
        raise ValueError("merged claims altered projected non-evidence fields")
    (dest_dir / "view" / CLAIMS_REL).write_text(merged_claims_text, encoding="utf-8")

    merged_gates = {**idx_a["bindings"]["gates"], **idx_b["bindings"]["gates"]}
    merged_rows = {**idx_a["bindings"]["claim_rows"], **idx_b["bindings"]["claim_rows"]}
    reqs = derive_requirements(dest_dir / "view")
    missing_req = sorted(set(reqs["required_union"]) - set(merged_gates))
    merged_idx = {
        **idx_a,
        "selection_mode": "complete_strict_attempt" if not missing_req else "diagnostic_partial",
        "strict_m0_eligible": not missing_req,
        "digests": {
            **idx_a["digests"],
            "view_claims_b3": vi.b3_bytes(merged_claims_text.encode("utf-8")),
        },
        "bindings": {
            "gates": dict(sorted(merged_gates.items())),
            "round_trip": idx_a["bindings"]["round_trip"] or idx_b["bindings"]["round_trip"],
            "claim_rows": dict(sorted(merged_rows.items())),
            "missing_required": missing_req,
        },
    }
    _chmod_readonly_tree(dest_dir / "view")
    os.chmod(bodies_dest, 0o555)
    ip = dest_dir / "candidate_index.json"
    ip.write_text(json.dumps(merged_idx, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    os.chmod(ip, 0o444)
    return merged_idx


def _resolve_receipt_body(
    ref: str,
    view_dir: pathlib.Path,
    bodies_dir: pathlib.Path,
    vi,
) -> tuple[bytes, str, str]:
    """Resolve `ledger:b3:<hex>` or `receipt:<rel>` strictly inside this bundle (no external fallback)."""
    if ref.startswith("ledger:b3:"):
        hex64 = ref.removeprefix("ledger:b3:")
        if not HEX64_RE.match(hex64):
            raise ValueError(f"malformed ledger ref {ref!r}")
        bp = safe_rel_path(hex64, bodies_dir, label=ref)
        if not bp.is_file():
            raise ValueError(f"missing body in bundle store: {ref}")
        raw = bp.read_bytes()
        actual = vi.b3_bytes(raw)
        if actual != f"b3:{hex64}":
            raise ValueError(f"body digest mismatch for {ref}: actual {actual}")
        return raw, actual, f"bodies/{hex64}"
    if ref.startswith("receipt:"):
        rel = ref.removeprefix("receipt:")
        rp = safe_rel_path(rel, view_dir, label=ref)
        if not rp.is_file():
            raise ValueError(f"missing in-view receipt: {ref}")
        raw = rp.read_bytes()
        return raw, vi.b3_bytes(raw), f"view/{rel}"
    raise ValueError(f"unsupported receipt ref {ref!r}")


def _verify_single_receipt(
    *,
    raw: bytes,
    actual_b3: str,
    expected_gate: str,
    expected_row: str,
    expected_artefact_digest: str | None,
    candidate_rev: str,
    policy: str,
    is_claim_row: bool,
    view_dir: pathlib.Path,
    history_env: dict[str, str],
    decls: dict[str, dict],
    inputs,
    vi,
) -> tuple[str, dict[str, Any]]:
    """Verify receipt body, scope, outcomes, env, observed_reads, ancestry, and all 5 digest groups."""
    if expected_artefact_digest and expected_artefact_digest != actual_b3:
        raise ValueError(
            f"{expected_gate}/{expected_row}: artefact_digest {expected_artefact_digest} != body {actual_b3}"
        )
    rc = loads_strict(raw.decode("utf-8"), f"receipt:{expected_gate}")
    if not isinstance(rc, dict):
        raise ValueError(f"{expected_gate}: receipt must be JSON object")
    if rc.get("schema") != vi.RECEIPT_SCHEMA or rc.get("digest_version") != vi.DIGEST_VERSION:
        raise ValueError(f"{expected_gate}: invalid schema/digest_version")
    if rc.get("gate") != expected_gate:
        raise ValueError(f"{expected_gate}: receipt gate={rc.get('gate')!r} != {expected_gate!r}")
    if rc.get("row") != expected_row:
        raise ValueError(
            f"{expected_gate}: receipt row scope={rc.get('row')!r} != {expected_row!r} (swapped gate/quantity receipt)"
        )

    outcomes = rc.get("outcomes") or {}
    if is_claim_row:
        if outcomes.get("planted") != "failed" or outcomes.get("honest") != "passed":
            raise ValueError(f"{expected_gate}/{expected_row}: claim-row outcomes invalid: {outcomes!r}")
    else:
        if outcomes.get("planted") not in ("FAIL", "CAUGHT") or outcomes.get("honest") != "PASS":
            raise ValueError(f"{expected_gate}: gate outcomes invalid: {outcomes!r}")

    decl = decls.get(expected_gate)
    if decl is None:
        raise ValueError(f"{expected_gate}: no declaration in {GATE_INPUTS_REL}")
    env = rc.get("env") or {}
    for k, want in decl["env"].items():
        if env.get(k) != want:
            raise ValueError(f"{expected_gate}: env {k}={env.get(k)!r} != declared {want!r}")
    obs = rc.get("observed_reads") or []
    if not obs:
        raise ValueError(f"{expected_gate}: empty observed_reads")
    outside = [p for p in obs if not vi._covers(decl, p)]
    if outside:
        raise ValueError(f"{expected_gate}: observed_reads outside declared inputs: {outside[:3]}")
    if inputs.root != view_dir:
        raise ValueError("execution inputs belong to a different export")
    missing_build = inputs.undeclared(decl)
    if missing_build:
        raise ValueError(f"{expected_gate}: undeclared build inputs: {sorted(missing_build)[:3]}")

    rc_rev = rc.get("revision")
    if not isinstance(rc_rev, str) or not HEX40_RE.match(rc_rev):
        raise ValueError(f"{expected_gate}: invalid receipt revision {rc_rev!r}")
    if rc_rev == candidate_rev:
        freshness = "exact_revision"
    else:
        if policy == "exact":
            raise ValueError(f"{expected_gate}: exact policy forbids carry from {rc_rev} to {candidate_rev}")
        # Reuse requires valid Git ancestry in the exported read-only history.
        proc = subprocess.run(
            ["git", "-C", str(view_dir), "merge-base", "--is-ancestor", rc_rev, candidate_rev],
            env=history_env,
            capture_output=True,
            check=False,
            timeout=60,
        )
        if proc.returncode != 0:
            raise ValueError(f"{expected_gate}: revision {rc_rev} is not a verified ancestor of {candidate_rev}")
        freshness = "digest_reuse"

    # Always verify all 5 execution-input digest groups EVEN when rc_rev == candidate_rev!
    live = inputs.digests(decl)
    rc_digests = rc.get("digests") or {}
    for g in vi.GROUPS:
        if rc_digests.get(g) != live[g]:
            raise ValueError(
                f"{expected_gate}: digest group {g!r} mismatch (receipt={rc_digests.get(g)} vs live={live[g]})"
            )
    return freshness, rc


def check_bindings(idx: dict, registry: dict, reqs: dict) -> None:
    """Bind a handoff to its cited subjects. Only the consumers can qualify a receipt."""
    def match(test, key):
        if not test:
            raise ValueError(f"candidate index binding mismatch for {key}")

    def binding(key, entry, gate, row, scope, cell=None):
        digest = entry["b3"]
        match((entry["gate"], entry["row"], entry["scope"]) == (gate, row, scope), key)
        match(B3_RE.fullmatch(digest) and entry["ref"] == f"ledger:{digest}", key)
        if cell is not None:
            match(cell.get("last_run") == entry["ref"], key)
            if scope != "claim_row":
                match(cell.get("artefact_digest") == digest, key)

    selected = idx["bindings"]
    gates = selected["gates"]
    evidence = registry["gate_evidence"]
    bundle = "G-RUNG-01"
    for gate, entry in gates.items():
        match(gate in reqs["declared_gates"], gate)
        scope = ("m0_bundle" if gate == bundle else "m0_gate") if gate in evidence else "claim_only"
        binding(gate, entry, gate, gate, scope, evidence.get(gate))
    for gate, cell in evidence.items():
        if str(cell.get("last_run")).startswith("ledger:"):
            match(gate in gates, gate)
    trip = selected["round_trip"]
    if bundle in gates:
        key = bundle + "/round_trip"
        match(isinstance(trip, dict), key)
        binding(key, trip, bundle, bundle, "m0_round_trip", evidence[bundle]["round_trip"])
        match(trip["ref"] == gates[bundle]["ref"] and
              sorted(trip["components"]) == sorted(G_RUNG_01_COMPONENTS), key)
    else:
        match(trip is None, bundle)

    cells = selected["claim_rows"]
    expected = set()
    for row in registry["rows"]:
        if row["implementation_status"] != "implemented":
            continue
        row_key = "/".join(row[k] for k in ("subject_family", "numerical_image", "qoi"))
        for gate in row["gate_battery"]:
            key = row["qoi"] + "/" + gate
            cell = row["gate_evidence"][gate]
            if idx["strict_m0_eligible"] or str(cell.get("last_run")).startswith("ledger:"):
                match(key in cells and gate in gates, key)
                binding(key, cells[key], gate, row_key, "claim_row", cell)
                expected.add(key)
    match(set(cells) == expected, "claim_rows")
    missing = sorted(set(reqs["required_union"]) - set(gates))
    match(selected["missing_required"] == missing, "missing_required")
    eligible = not missing and len(cells) == reqs["row_binding_count"]
    match(idx["strict_m0_eligible"] is eligible, "strict_m0_eligible")
    match(idx["selection_mode"] == ("complete_strict_attempt" if eligible else "diagnostic_partial"), "selection_mode")


def verify_bundle(
    bundle_dir: pathlib.Path,
    *,
    policy_override: str | None = None,
    branch_override: str | None = None,
    expected_base_claims_b3: str | None = None,
    strict_m0: bool = False,
    run_consumers: bool = True,
    xtask_bin: pathlib.Path = DEFAULT_XTASK_BIN,
) -> dict[str, Any]:
    """Independently verify a candidate bundle (relocatable, zero active-checkout dependence) and run all 3 consumers."""
    vi = load_verify_index()
    findings: list[dict[str, str]] = []

    def fail(consumer: str, key: str, reason: str) -> None:
        findings.append({"consumer": consumer, "key": key, "reason": reason})

    index_path = bundle_dir / "candidate_index.json"
    if not index_path.is_file() or index_path.is_symlink():
        fail("index", "candidate_index.json", "missing or symlinked candidate_index.json")
        return {"ok": False, "findings": findings, "first_failure": findings[0]}

    try:
        idx = loads_strict(index_path.read_text(encoding="utf-8"), "candidate_index.json")
    except ValueError as exc:
        fail("index", "candidate_index.json", str(exc))
        return {"ok": False, "findings": findings, "first_failure": findings[0]}

    if idx.get("schema") != INDEX_SCHEMA:
        fail("index", "schema", f"expected {INDEX_SCHEMA!r}, got {idx.get('schema')!r}")

    candidate_rev = str(idx.get("candidate_rev") or "")
    if not HEX40_RE.match(candidate_rev):
        fail("index", "candidate_rev", f"invalid candidate_rev {candidate_rev!r}")
    policy = policy_override or idx.get("policy")
    branch = branch_override or idx.get("branch")
    if (idx.get("policy") not in ("reuse", "exact") or policy not in ("reuse", "exact")
            or (idx["policy"] == "exact" and policy == "reuse")):
        fail("index", "policy", "unknown or weakened verification policy")
    if branch not in ("single-isa", "dual-isa") or branch != idx.get("branch"):
        fail("index", "branch", "unknown or mismatched verification branch")

    layout = idx.get("layout") or {}
    try:
        view_dir = safe_rel_path(str(layout.get("view_rel", "view")), bundle_dir, label="view_rel")
        bodies_dir = safe_rel_path(str(layout.get("bodies_rel", "bodies")), bundle_dir, label="bodies_rel")
        history_dir = safe_rel_path(str(layout.get("history_rel", "history")), bundle_dir, label="history_rel")
        base_claims_path = safe_rel_path(
            str(layout.get("base_claims_rel", "base/fchem-claims.json")), bundle_dir, label="base_claims_rel"
        )
    except ValueError as exc:
        fail("index", "layout", str(exc))
        return {"ok": False, "findings": findings, "first_failure": findings[0]}

    if not view_dir.is_dir() or not bodies_dir.is_dir() or not base_claims_path.is_file():
        fail("index", "layout", "view, bodies, or base claims missing from bundle")
        return {"ok": False, "findings": findings, "first_failure": findings[0]}

    # Verify history view is valid (when reuse or strict history required).
    history_env = clean_git_env(history_dir, view_dir)
    hist_ok = False
    if history_dir.is_dir():
        p_hist = subprocess.run(
            ["git", "-C", str(view_dir), "rev-parse", "--verify", f"{candidate_rev}^{{commit}}"],
            env=history_env,
            capture_output=True,
            check=False,
            timeout=60,
        )
        hist_ok = p_hist.returncode == 0
    if not hist_ok:
        fail("history", candidate_rev, f"invalid or missing exported history view for {candidate_rev}")

    # Verify base claims digest (catches changed named base with same commit string!).
    actual_base_b3 = vi.b3_file(base_claims_path)
    recorded_base_b3 = idx.get("digests", {}).get("base_claims_b3")
    if actual_base_b3 != recorded_base_b3:
        fail("base", "base/fchem-claims.json", f"base claims digest mismatch: actual={actual_base_b3} recorded={recorded_base_b3}")
    if expected_base_claims_b3 and actual_base_b3 != expected_base_claims_b3:
        fail("base", "base/fchem-claims.json", f"base claims differs from expected {expected_base_claims_b3} (actual {actual_base_b3})")

    # Verify graph/declaration files & requirements dynamically.
    try:
        reqs = derive_requirements(view_dir)
        decls = vi.parse_gate_inputs(view_dir / GATE_INPUTS_REL)
    except (ValueError, OSError, KeyError) as exc:
        fail("requirements", GATE_INPUTS_REL, str(exc))
        return {"ok": False, "findings": findings, "first_failure": findings[0]}

    # Verify claims projection unchanged vs index's recorded projection.
    view_claims_bytes = (view_dir / CLAIMS_REL).read_bytes()
    actual_proj_b3 = vi.b3_bytes(vi.project_bytes(CLAIMS_REL, view_claims_bytes))
    if actual_proj_b3 != idx.get("digests", {}).get("claims_projection_b3"):
        fail(
            "claims",
            CLAIMS_REL,
            f"claims projection changed: actual={actual_proj_b3} != recorded={idx.get('digests', {}).get('claims_projection_b3')}",
        )

    try:
        view_claims = loads_strict(view_claims_bytes.decode("utf-8"), CLAIMS_REL)
    except ValueError as exc:
        fail("claims", CLAIMS_REL, str(exc))
        return {"ok": False, "findings": findings, "first_failure": findings[0]}

    if vi.b3_bytes(view_claims_bytes) != idx.get("digests", {}).get("view_claims_b3"):
        fail("index", CLAIMS_REL, "activated claims differ from the indexed registry")
    try:
        check_bindings(idx, view_claims, reqs)
    except ValueError as exc:
        fail("index", "bindings", str(exc))
    except (AttributeError, KeyError, TypeError) as exc:
        fail("index", "bindings", f"malformed handoff: {exc}")
        return {"ok": False, "findings": findings, "first_failure": findings[0]}

    # Verify all 12 ungated (unimplemented) rows stayed untouched (never promoted to green).
    for row in view_claims.get("rows", []):
        if row.get("implementation_status") != "implemented" and row.get("gate") == "green":
            fail("claims", str(row.get("qoi")), "unimplemented quantity falsely marked green")

    # Verify every selected standalone gate, nested round_trip, and claim-row receipt body + scope + 5 digests.
    inputs = vi.InputSnapshot(view_dir)
    resolved_bytes_map: dict[str, dict[str, str]] = {}
    gate_statuses: dict[str, str] = {}

    ge_map = view_claims.get("gate_evidence", {})
    selected_gates = idx.get("bindings", {}).get("gates", {})
    for gid, entry in sorted(selected_gates.items()):
        ref = str(entry.get("ref") or "")
        expected_b3 = str(entry.get("b3") or "")
        try:
            raw, actual_b3, where = _resolve_receipt_body(ref, view_dir, bodies_dir, vi)
            if expected_b3 and actual_b3 != expected_b3:
                raise ValueError(f"index b3 {expected_b3} != actual {actual_b3}")
            ev_row = ge_map.get(gid) if isinstance(ge_map, dict) else None
            art_dig = ev_row.get("artefact_digest") if isinstance(ev_row, dict) else None
            if isinstance(ev_row, dict) and ev_row.get("last_run") and ev_row.get("last_run") != ref:
                raise ValueError(f"claims gate_evidence[{gid}].last_run={ev_row.get('last_run')!r} != index ref {ref!r}")
            freshness, rc = _verify_single_receipt(
                raw=raw,
                actual_b3=actual_b3,
                expected_gate=gid,
                expected_row=gid,
                expected_artefact_digest=art_dig,
                candidate_rev=candidate_rev,
                policy=policy,
                is_claim_row=False,
                view_dir=view_dir,
                history_env=history_env,
                decls=decls,
                inputs=inputs,
                vi=vi,
            )
            # Check G-VV-CG5-02 dual-isa branch rule.
            if gid == "G-VV-CG5-02" and branch == "dual-isa":
                arm = ev_row.get("cross_isa_arm") if isinstance(ev_row, dict) else None
                if arm != "PASS":
                    raise ValueError(f"G-VV-CG5-02 dual-isa requires cross_isa_arm=PASS, got {arm!r}")
            resolved_bytes_map[f"gate:{gid}"] = {"ref": ref, "b3": actual_b3, "source": where, "freshness": freshness}
            gate_statuses[gid] = "met"
        except ValueError as exc:
            gate_statuses[gid] = "failed"
            fail("body-verifier", f"gate:{gid}", str(exc))

    # Nested G-RUNG-01 check: round_trip AND all 5 components must hold; an explicit failure or malformed
    # bundle can NEVER be masked by an outer PASS (even in non-strict diagnostic mode).
    g_rung_ev = ge_map.get("G-RUNG-01") if isinstance(ge_map, dict) else None
    if isinstance(g_rung_ev, dict):
        rt_ev = g_rung_ev.get("round_trip")
        rt_binding = idx.get("bindings", {}).get("round_trip")
        comps_listed = g_rung_ev.get("components")
        if not isinstance(comps_listed, list) or sorted(comps_listed) != sorted(G_RUNG_01_COMPONENTS):
            fail("bundle", "G-RUNG-01", f"malformed G-RUNG-01 components list: {comps_listed!r}")
        if isinstance(rt_ev, dict):
            if rt_ev.get("outcome") in ("FAIL", "CriterionNotMet") or rt_ev.get("honest_outcome") == "FAIL":
                fail("bundle", "G-RUNG-01/round_trip", f"explicit round_trip failure cannot be masked: {rt_ev.get('outcome')!r}")
            rt_ref = str(rt_ev.get("last_run") or "")
            if rt_ref and (rt_binding is not None or rt_ref.startswith("ledger:b3:")):
                try:
                    raw, actual_b3, where = _resolve_receipt_body(rt_ref, view_dir, bodies_dir, vi)
                    freshness, _ = _verify_single_receipt(
                        raw=raw,
                        actual_b3=actual_b3,
                        expected_gate="G-RUNG-01",
                        expected_row="G-RUNG-01",
                        expected_artefact_digest=rt_ev.get("artefact_digest"),
                        candidate_rev=candidate_rev,
                        policy=policy,
                        is_claim_row=False,
                        view_dir=view_dir,
                        history_env=history_env,
                        decls=decls,
                        inputs=inputs,
                        vi=vi,
                    )
                    resolved_bytes_map["bundle:G-RUNG-01/round_trip"] = {
                        "ref": rt_ref,
                        "b3": actual_b3,
                        "source": where,
                        "freshness": freshness,
                    }
                except ValueError as exc:
                    fail("body-verifier", "bundle:G-RUNG-01/round_trip", str(exc))
        # Explicit component failure NEVER masked by outer PASS (even when strict_m0=False).
        if g_rung_ev.get("outcome") in ("PASS", "CriterionMet"):
            failed_comps = [
                c
                for c in G_RUNG_01_COMPONENTS
                if gate_statuses.get(c) == "failed"
                or (
                    isinstance(ge_map.get(c), dict)
                    and (
                        ge_map[c].get("outcome") in ("FAIL", "CriterionNotMet")
                        or ge_map[c].get("honest_outcome") == "FAIL"
                    )
                )
            ]
            if failed_comps:
                fail("bundle", "G-RUNG-01", f"outer PASS cannot mask failed components: {failed_comps}")
            if "G-RUNG-01" in selected_gates and strict_m0:
                missing_comps = [c for c in G_RUNG_01_COMPONENTS if gate_statuses.get(c) != "met"]
                if missing_comps:
                    fail("bundle", "G-RUNG-01", f"outer PASS cannot mask non-met components under strict-m0: {missing_comps}")

    # Verify every selected claim-row receipt and subject binding.
    ag = load_activate_gates()
    rows_by_qoi = {str(r["qoi"]): r for r in view_claims.get("rows", [])}
    selected_rows = idx.get("bindings", {}).get("claim_rows", {})
    for qoi_gate, entry in sorted(selected_rows.items()):
        ref = str(entry.get("ref") or "")
        gid = str(entry.get("gate") or "")
        row_key = str(entry.get("row") or "")
        qoi = qoi_gate.split("/", 1)[0]
        row_obj = rows_by_qoi.get(qoi)
        try:
            if row_obj is None:
                raise ValueError(f"unknown claim row qoi={qoi!r}")
            family = str(row_obj["subject_family"])
            ev_cell = row_obj.get("gate_evidence", {}).get(gid, {})
            cited = [ev_cell.get("planted"), ev_cell.get("honest")]
            if not all(isinstance(t, str) and t for t in cited):
                raise ValueError(f"missing planted/honest test citation on {qoi}/{gid}")
            if {ag.tested_subject(t) for t in cited} != {family}:
                raise ValueError(f"wrong test subject on {qoi}/{gid}: cited={cited!r} family={family!r}")
            raw, actual_b3, where = _resolve_receipt_body(ref, view_dir, bodies_dir, vi)
            if entry.get("b3") and actual_b3 != entry["b3"]:
                raise ValueError(f"index b3 {entry['b3']} != actual {actual_b3}")
            freshness, rc = _verify_single_receipt(
                raw=raw,
                actual_b3=actual_b3,
                expected_gate=gid,
                expected_row=row_key,
                expected_artefact_digest=None,
                candidate_rev=candidate_rev,
                policy=policy,
                is_claim_row=True,
                view_dir=view_dir,
                history_env=history_env,
                decls=decls,
                inputs=inputs,
                vi=vi,
            )
            if rc.get("tested_subject") != family or rc.get("target_subject") != family:
                raise ValueError(f"subject mismatch in receipt {qoi}/{gid}: {rc.get('tested_subject')!r}/{rc.get('target_subject')!r} != {family!r}")
            resolved_bytes_map[f"row:{qoi_gate}"] = {"ref": ref, "b3": actual_b3, "source": where, "freshness": freshness}
        except ValueError as exc:
            fail("body-verifier", f"row:{qoi_gate}", str(exc))

    # Strict M0 rejects partial selections cleanly.
    missing_req = sorted(set(reqs["required_union"]) - set(selected_gates))
    if strict_m0 and not idx.get("strict_m0_eligible"):
        fail("strict-m0", "eligibility", "diagnostic partial selection cannot satisfy strict M0")
    if strict_m0 and missing_req:
        fail("strict-m0", "selection_scope", f"partial selection cannot satisfy strict M0; missing {len(missing_req)} required gates: {missing_req[:5]}")

    # Run all three canonical consumers against the EXACT SAME view, bodies, and history!
    consumers: dict[str, Any] = {}
    if run_consumers:
        # 1. xtask check-gates
        if xtask_bin.is_file():
            cg_cmd = [
                str(xtask_bin),
                "check-gates",
                "--workspace-root",
                str(view_dir),
                "--receipt-store",
                str(bodies_dir),
                "--target-rev",
                candidate_rev,
                "--branch",
                branch,
                "--json",
            ]
            if policy == "exact":
                cg_cmd.append("--require-exact-commit")
            if strict_m0:
                cg_cmd.append("--strict-m0")
            p_cg = subprocess.run(cg_cmd, env=history_env, capture_output=True, text=True, check=False, timeout=180)
            cg_json = None
            try:
                cg_json = json.loads(p_cg.stdout) if p_cg.stdout.strip() else None
            except json.JSONDecodeError:
                cg_json = None
            cg_findings = cg_json.get("findings", []) if isinstance(cg_json, dict) else []
            cg_selected_findings = [
                f for f in cg_findings
                if isinstance(f, dict)
                and (
                    f.get("gate_id") in selected_gates
                    or f.get("area") in ("staging", "parity")
                )
            ]
            cg_unselected_findings = [f for f in cg_findings if f not in cg_selected_findings]
            consumers["check_gates"] = {
                "command": cg_cmd,
                "exit_code": p_cg.returncode,
                "report": cg_json,
                "selected_findings": cg_selected_findings,
                "unselected_findings": cg_unselected_findings,
                "stderr": p_cg.stderr.strip(),
            }
            if strict_m0:
                if p_cg.returncode != 0 or not isinstance(cg_json, dict) or cg_json.get("verdict") != "PASS":
                    fail("check-gates", "strict-m0", f"xtask check-gates exited {p_cg.returncode}")
            else:
                if p_cg.returncode not in (0, 1) or not isinstance(cg_json, dict):
                    fail("check-gates", "exec", f"xtask check-gates error exit {p_cg.returncode}: {p_cg.stderr.strip()}")
                for f in cg_selected_findings:
                    fail(
                        "check-gates",
                        str(f.get("gate_id") or f.get("area")),
                        f"{f.get('rule')}: {f.get('detail')}",
                    )

            # 2. xtask check-chem-claims
            cc_cmd = [
                str(xtask_bin),
                "check-chem-claims",
                "--workspace-root",
                str(view_dir),
                "--claims",
                str(view_dir / CLAIMS_REL),
                "--receipt-store",
                str(bodies_dir),
                "--candidate-rev",
                candidate_rev,
                "--base-file",
                str(base_claims_path),
                "--json",
            ]
            p_cc = subprocess.run(cc_cmd, env=history_env, capture_output=True, text=True, check=False, timeout=180)
            cc_json = None
            try:
                cc_json = json.loads(p_cc.stdout) if p_cc.stdout.strip() else None
            except json.JSONDecodeError:
                cc_json = None
            selected_row_keys = sorted({str(e["row"]) for e in selected_rows.values()})
            cc_findings = cc_json.get("findings", []) if isinstance(cc_json, dict) else []
            cc_tallies = {
                t["key"]: t
                for t in (cc_json.get("tallies", []) if isinstance(cc_json, dict) else [])
                if isinstance(t, dict) and "key" in t
            }
            cc_unselected_stale = [
                f for f in cc_findings
                if isinstance(f, dict)
                and f.get("rule") == "rule-2"
                and f.get("row") not in selected_row_keys
            ]
            cc_selected_or_global = [f for f in cc_findings if f not in cc_unselected_stale]
            consumers["check_chem_claims"] = {
                "command": cc_cmd,
                "exit_code": p_cc.returncode,
                "report": cc_json,
                "selected_row_keys": selected_row_keys,
                "selected_tallies": {k: cc_tallies.get(k) for k in selected_row_keys},
                "selected_findings": cc_selected_or_global,
                "unselected_stale_findings": cc_unselected_stale,
                "stderr": p_cc.stderr.strip(),
            }
            if strict_m0:
                if p_cc.returncode != 0 or not isinstance(cc_json, dict) or not cc_json.get("ok"):
                    fail("check-chem-claims", "claims", f"xtask check-chem-claims exited {p_cc.returncode}")
            else:
                if p_cc.returncode not in (0, 1) or not isinstance(cc_json, dict):
                    fail("check-chem-claims", "exec", f"xtask check-chem-claims error exit {p_cc.returncode}: {p_cc.stderr.strip()}")
                for rk in selected_row_keys:
                    t = cc_tallies.get(rk)
                    if not t or t.get("derived") != "green" or t.get("stored") != "green":
                        fail("check-chem-claims", rk, f"selected claim row tally not green: {t!r}")
                for f in cc_selected_or_global:
                    fail("check-chem-claims", str(f.get("row")), f"{f.get('rule')}: {f.get('detail')}")
        else:
            consumers["check_gates"] = {"unavailable": f"xtask binary not found at {xtask_bin}"}
            consumers["check_chem_claims"] = {"unavailable": f"xtask binary not found at {xtask_bin}"}
            fail("xtask", "binary", f"xtask binary unavailable at {xtask_bin}")

        # 3. BD-075/exit_record.py
        er_cmd = [
            sys.executable,
            "-I",
            str(EXIT_RECORD_SCRIPT),
            "draft",
            candidate_rev,
            "--candidate-index",
            str(index_path),
            "--json",
            "--xtask-bin",
            str(xtask_bin.resolve()),
            "--branch",
            branch,
        ]
        if policy == "exact":
            er_cmd.append("--require-exact-commit")
        # The script resolves its source revision in the repository. It gives
        # xtask the handoff's own history only for checks over the export.
        er_env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        p_er = subprocess.run(er_cmd, env=er_env, capture_output=True, text=True, check=False, timeout=600)
        cited_digests = {}
        try:
            draft = loads_strict(p_er.stdout, "exit-record")
            stamp = draft["verification"]
            if (draft["schema"] != "fchem.m0-draft.v1" or draft["candidate"] != candidate_rev
                    or stamp.get("verifier") != vi.b3_file(xtask_bin)
                    or stamp.get("index") != vi.b3_file(index_path) or stamp.get("branch") != branch
                    or stamp.get("exact") is not (policy == "exact")):
                fail("exit-record", "identity", stamp.get("error", "verifier or candidate binding mismatch"))
            else:
                cited_digests = {gate: d for gate, d in draft["gates"].items() if d.get("b3")}
        except (KeyError, OSError, ValueError, TypeError, AttributeError) as exc:
            fail("exit-record", "report", f"invalid exit report: {str(exc)[:200]}")
        consumers["exit_record"] = {
            "command": er_cmd,
            "exit_code": p_er.returncode,
            "cited_gate_digests": cited_digests,
            "stderr": p_er.stderr.strip(),
        }
        if p_er.returncode not in (0, 3):
            fail("exit-record", "exec", f"exit_record.py failed with exit {p_er.returncode}: {p_er.stderr.strip()}")
        # Verify exit_record resolved the EXACT same body digests for every selected M0 gate!
        for gid, binfo in sorted(resolved_bytes_map.items()):
            if not gid.startswith("gate:"):
                continue
            gate_name = gid.removeprefix("gate:")
            if gate_name not in ge_map:  # claim-only gates are checked by check-chem-claims
                continue
            cited = cited_digests.get(gate_name)
            if cited is None or cited["b3"] != binfo["b3"]:
                fail("exit-record", gate_name, f"missing or wrong bound receipt (expected {binfo['b3']})")
                continue
            cg_report = consumers["check_gates"].get("report") or {}
            disposition = (cg_report.get("g_rung_01") if gate_name == "G-RUNG-01" else
                           cg_report.get("leaves", {}).get(gate_name, {}).get("disposition"))
            if cited["disposition"] != disposition:
                fail("exit-record", gate_name, f"reported {cited['disposition']}, check-gates gave {disposition}")

    return {
        "schema": "fchem-candidate-verification-v1",
        "ok": len(findings) == 0,
        "candidate_rev": candidate_rev,
        "policy": policy,
        "branch": branch,
        "selection_mode": idx.get("selection_mode"),
        "strict_m0": strict_m0,
        "history_valid": hist_ok,
        "requirements": reqs["required_union_count"],
        "resolved_count": len(resolved_bytes_map),
        "resolved_bytes": resolved_bytes_map,
        "consumers": consumers,
        "findings": findings,
        "first_failure": findings[0] if findings else None,
    }


def run_subset_census(claims_text: str) -> dict[str, Any]:
    """Exhaust all 2^N subsets of the candidate's row gate IDs independently AND via real `activate_gates.row_receipts`."""
    ag = load_activate_gates()
    claims = loads_strict(claims_text, CLAIMS_REL)
    impl_rows = [r for r in claims["rows"] if r["implementation_status"] == "implemented"]
    row_gates = sorted({g for r in impl_rows for g in r["gate_battery"]})
    n_gates = len(row_gates)
    total_subsets = 1 << n_gates

    # Build minimal honest synthetic bodies & test-run sets for all N row gates (pure in-memory fixture).
    synth_bodies: dict[str, str] = {}
    synth_ran: dict[str, set[str]] = {}
    for r in impl_rows:
        for gid in r["gate_battery"]:
            ev = r["gate_evidence"][gid]
            synth_ran.setdefault(gid, set()).update([ev["planted"], ev["honest"]])
            if gid not in synth_bodies:
                synth_bodies[gid] = json.dumps({
                    "schema": "franken-chemistry-gate-receipt-v1",
                    "gate": gid,
                    "row": gid,
                    "revision": "0" * 40,
                    "digest_version": "fchem-exec-input-v1",
                    "digests": {g: "b3:" + "0" * 64 for g in ("dependency", "policy", "obligation", "fixture", "scope")},
                    "observed_reads": ["Cargo.toml"],
                    "env": {"isa": "x86_64", "host_class": "rch-linux"},
                    "outcomes": {"planted": "FAIL", "honest": "PASS"},
                    "tested_subject": None,
                    "target_subject": None,
                    "oc_envelope": None,
                }, indent=1) + "\n"

    batteries = [(r["qoi"], set(r["gate_battery"])) for r in impl_rows]
    maxima_by_k = [0] * (n_gates + 1)
    zero_complete_subsets = 0
    mismatches = 0
    first_mismatch = None

    for mask in range(total_subsets):
        chosen = {row_gates[i] for i in range(n_gates) if (mask >> i) & 1}
        # Independent expectation from binding sets alone (no production row_receipts).
        expected_complete = sorted(qoi for qoi, bat in batteries if bat <= chosen)
        # Real production row_receipts in memory.
        sub_bodies = {g: synth_bodies[g] for g in chosen}
        sub_ran = {g: synth_ran[g] for g in chosen}
        _, _, lacking = ag.row_receipts(claims_text, sub_bodies, sub_ran)
        actual_complete = sorted(qoi for qoi, _ in batteries if qoi not in lacking)

        if actual_complete != expected_complete:
            mismatches += 1
            if first_mismatch is None:
                first_mismatch = {
                    "mask": mask,
                    "chosen": sorted(chosen),
                    "expected": expected_complete,
                    "actual": actual_complete,
                }
        k = len(chosen)
        c = len(expected_complete)
        if c > maxima_by_k[k]:
            maxima_by_k[k] = c
        if c == 0:
            zero_complete_subsets += 1

    return {
        "row_gates": row_gates,
        "subset_count": total_subsets,
        "maxima_by_cardinality": maxima_by_k,
        "zero_complete_subsets": zero_complete_subsets,
        "mismatches": mismatches,
        "first_mismatch": first_mismatch,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="FW-75.11 out-of-tree candidate activation binder and verifier.")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_b = sub.add_parser("build", help="Build a read-only candidate bundle from activation JSONs")
    p_b.add_argument("--rev", required=True, help="Candidate 40-hex commit")
    p_b.add_argument("--base-rev", help="Comparison base commit (default: candidate)")
    p_b.add_argument("--branch", default="single-isa", choices=("single-isa", "dual-isa"))
    p_b.add_argument("--policy", default="reuse", choices=("reuse", "exact"))
    p_b.add_argument("--out", type=pathlib.Path, required=True, help="Empty destination directory on BUILD_SSD")
    p_b.add_argument("activations", nargs="+", type=pathlib.Path)

    p_v = sub.add_parser("verify", help="Verify an existing candidate bundle and run all 3 consumers")
    p_v.add_argument("bundle", type=pathlib.Path)
    p_v.add_argument("--policy", choices=("reuse", "exact"))
    p_v.add_argument("--branch", choices=("single-isa", "dual-isa"))
    p_v.add_argument("--strict-m0", action="store_true")
    p_v.add_argument("--no-consumers", action="store_true")
    p_v.add_argument("--xtask-bin", type=pathlib.Path, default=DEFAULT_XTASK_BIN)

    p_c = sub.add_parser("census", help="Run exhaustive 1,024-subset row-battery census at a revision")
    p_c.add_argument("--rev", default="HEAD")

    args = parser.parse_args(argv)
    if args.cmd == "build":
        doc = build_bundle(
            repo_root=REPO_ROOT,
            candidate_rev=args.rev,
            activation_paths=args.activations,
            dest_dir=args.out,
            base_rev=args.base_rev,
            branch=args.branch,
            policy=args.policy,
        )
        print(json.dumps(doc, indent=2, sort_keys=True))
        return 0
    if args.cmd == "verify":
        rep = verify_bundle(
            args.bundle,
            policy_override=args.policy,
            branch_override=args.branch,
            strict_m0=args.strict_m0,
            run_consumers=not args.no_consumers,
            xtask_bin=args.xtask_bin,
        )
        print(json.dumps(rep, indent=2, sort_keys=True))
        return 0 if rep["ok"] else 1
    if args.cmd == "census":
        rev = git_run(REPO_ROOT, ["rev-parse", "--verify", f"{args.rev}^{{commit}}"]).decode().strip()
        claims_text = git_run(REPO_ROOT, ["show", f"{rev}:{CLAIMS_REL}"]).decode("utf-8")
        rep = run_subset_census(claims_text)
        print(json.dumps(rep, indent=2, sort_keys=True))
        return 0 if rep["mismatches"] == 0 else 1
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
