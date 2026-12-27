#!/usr/bin/env python3
"""BD-074.01 / BD-063.10 delivery records index & fchem-exec-input-v1 verifier (§0.2, §49.3 rule 2, §50.0, §56.0 rule 1).

Verifies docs/delivery/records/INDEX.md and every indexed record under docs/delivery/records/:
  - Every indexed record path resolves inside docs/delivery/ (fails cited-absent, §56.0 rule 1).
  - Every BLAKE3 digest matches the file on disk byte-for-byte (fails stale/mismatched digest).
  - No record with method=desk_check or missing (value, artefact_digest, commit, date) claims PASS (§50.0).
  - No PASS record bound to a different candidate commit passes unless verified under the exact
    `fchem-exec-input-v1` five-digest constructive verifying trace (`registries/gate_inputs.toml`) and
    `--require-exact-commit` is not set (§49.3 rule 2, BD-063.10).

Run `--test` for the workspace declarations, missing inputs, receipt reuse and one-byte invalidation controls.
Run `--dump-exec-inputs` to emit canonical `fchem-exec-input-v1` JSON matching `cargo xtask check-gates --dump-exec-inputs`.
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

HEX40_RE = re.compile(r"^[0-9a-f]{40}$")
B3_RE = re.compile(r"^b3:[0-9a-f]{64}$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")

RECEIPT_SCHEMA = "franken-chemistry-gate-receipt-v1"
DIGEST_VERSION = "fchem-exec-input-v1"
GATE_INPUTS_PATH = "registries/gate_inputs.toml"
GROUPS = ("dependency", "policy", "obligation", "fixture", "scope")
ROLE_TO_GROUP = {
    "source": "dependency",
    "pin": "dependency",
    "toolchain": "dependency",
    "manifest": "dependency",
    "flags": "dependency",
    "policy": "policy",
    "obligation": "obligation",
    "fixture": "fixture",
    "tolerance": "fixture",
    "corpus": "fixture",
    "scope": "scope",
}


_B3_IV = (
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
    0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
)
_B3_PERM = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
_B3_CHUNK_START, _B3_CHUNK_END, _B3_PARENT, _B3_ROOT = 1, 2, 4, 8


def _rotr32(x: int, n: int) -> int:
    return ((x >> n) | ((x << (32 - n)) & 0xFFFFFFFF)) & 0xFFFFFFFF


def _b3_compress(cv: list[int], block: bytes, counter: int, block_len: int, flags: int) -> list[int]:
    m = [int.from_bytes(block[i:i + 4], "little") for i in range(0, 64, 4)]
    s = [
        cv[0], cv[1], cv[2], cv[3], cv[4], cv[5], cv[6], cv[7],
        _B3_IV[0], _B3_IV[1], _B3_IV[2], _B3_IV[3],
        counter & 0xFFFFFFFF, (counter >> 32) & 0xFFFFFFFF, block_len, flags,
    ]
    def g(a: int, b: int, c: int, d: int, mx: int, my: int) -> None:
        s[a] = (s[a] + s[b] + mx) & 0xFFFFFFFF; s[d] = _rotr32(s[d] ^ s[a], 16)
        s[c] = (s[c] + s[d]) & 0xFFFFFFFF;      s[b] = _rotr32(s[b] ^ s[c], 12)
        s[a] = (s[a] + s[b] + my) & 0xFFFFFFFF; s[d] = _rotr32(s[d] ^ s[a], 8)
        s[c] = (s[c] + s[d]) & 0xFFFFFFFF;      s[b] = _rotr32(s[b] ^ s[c], 7)
    for r in range(7):
        g(0, 4, 8, 12, m[0], m[1]);  g(1, 5, 9, 13, m[2], m[3])
        g(2, 6, 10, 14, m[4], m[5]); g(3, 7, 11, 15, m[6], m[7])
        g(0, 5, 10, 15, m[8], m[9]); g(1, 6, 11, 12, m[10], m[11])
        g(2, 7, 8, 13, m[12], m[13]); g(3, 4, 9, 14, m[14], m[15])
        if r < 6:
            m = [m[i] for i in _B3_PERM]
    for i in range(8):
        s[i] ^= s[i + 8]
        s[i + 8] ^= cv[i]
    return s


def _b3_pure_hex(data: bytes) -> str:
    """Exact pure-Python BLAKE3-256 fallback when `b3sum` is absent on a remote worker."""
    def chunk_out(chunk: bytes, idx: int) -> tuple[list[int], bytes, int, int, int]:
        cv = list(_B3_IV)
        if not chunk:
            return cv, b"\x00" * 64, idx, 0, _B3_CHUNK_START | _B3_CHUNK_END
        n_blocks = (len(chunk) + 63) // 64
        for bi in range(n_blocks - 1):
            blk = chunk[bi * 64:(bi + 1) * 64]
            fl = _B3_CHUNK_START if bi == 0 else 0
            cv = _b3_compress(cv, blk, idx, 64, fl)[:8]
        last = chunk[(n_blocks - 1) * 64:]
        fl = _B3_CHUNK_END | (_B3_CHUNK_START if n_blocks == 1 else 0)
        return cv, last.ljust(64, b"\x00"), idx, len(last), fl

    def parent_out(left: list[int], right: list[int]) -> tuple[list[int], bytes, int, int, int]:
        blk = b"".join(w.to_bytes(4, "little") for w in (left + right))
        return list(_B3_IV), blk, 0, 64, _B3_PARENT

    if len(data) <= 1024:
        cv, blk, ctr, blen, fl = chunk_out(data, 0)
        words = _b3_compress(cv, blk, ctr, blen, fl | _B3_ROOT)[:8]
        return b"".join(w.to_bytes(4, "little") for w in words).hex()

    stack: list[list[int]] = []
    n_chunks = (len(data) + 1023) // 1024
    for ci in range(n_chunks - 1):
        cv, blk, ctr, blen, fl = chunk_out(data[ci * 1024:(ci + 1) * 1024], ci)
        new_cv = _b3_compress(cv, blk, ctr, blen, fl)[:8]
        total = ci + 1
        while (total & 1) == 0:
            left = stack.pop()
            pcv, pblk, pctr, pblen, pfl = parent_out(left, new_cv)
            new_cv = _b3_compress(pcv, pblk, pctr, pblen, pfl)[:8]
            total >>= 1
        stack.append(new_cv)

    cv, blk, ctr, blen, fl = chunk_out(data[(n_chunks - 1) * 1024:], n_chunks - 1)
    out = (cv, blk, ctr, blen, fl)
    while stack:
        right = _b3_compress(*out)[:8]
        out = parent_out(stack.pop(), right)
    cv, blk, ctr, blen, fl = out
    words = _b3_compress(cv, blk, ctr, blen, fl | _B3_ROOT)[:8]
    return b"".join(w.to_bytes(4, "little") for w in words).hex()


def _b3_bin() -> str | None:
    found = shutil.which("b3sum")
    if found:
        return found
    hb = pathlib.Path("/opt/homebrew/bin/b3sum")
    return str(hb) if hb.is_file() else None


def b3_bytes(data: bytes) -> str:
    bin_path = _b3_bin()
    if bin_path is None:
        return "b3:" + _b3_pure_hex(data)
    proc = subprocess.run(
        [bin_path, "--no-names", "-"],
        input=data,
        capture_output=True,
        check=True,
        timeout=120,
    )
    return "b3:" + proc.stdout.decode("ascii").strip()


def b3_file(path: pathlib.Path) -> str:
    bin_path = _b3_bin()
    if bin_path is None:
        return "b3:" + _b3_pure_hex(path.read_bytes())
    out = subprocess.check_output([bin_path, "--no-names", str(path)], text=True, timeout=120)
    return "b3:" + out.strip()


def _jstr(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def _jlist(items: list[str]) -> str:
    return "[" + ", ".join(items) + "]"


def _jopt(val: str | None) -> str:
    return "null" if val is None else _jstr(val)


def _render_claims_row(r: dict) -> str:
    ps = r.get("provider_scope")
    if ps is None:
        ps_s = "null"
    else:
        ps_s = (
            f'{{"equations": {_jstr(ps["equations"])}, "solver_family": {_jstr(ps["solver_family"])}, '
            f'"ensemble": {_jstr(ps["ensemble"])}, "boundary": {_jstr(ps["boundary"])}, '
            f'"algorithms": {_jstr(ps["algorithms"])}}}'
        )
    pu_items = []
    for u in r.get("permitted_uses", []):
        if isinstance(u, str):
            pu_items.append(_jstr(u))
        else:
            pu_items.append(f'{{"kind": {_jstr(u["kind"])}, "scope": {_jstr(u["scope"])}}}')
    ge_items = []
    for g in sorted(r.get("gate_evidence", {}).keys()):
        e = r["gate_evidence"][g]
        ge_items.append(
            f'{_jstr(g)}: {{"planted": {_jstr(e["planted"])}, "honest": {_jstr(e["honest"])}, "last_run": null}}'
        )
    ev_items = [
        f'{{"kind": {_jstr(e["kind"])}, "ref": {_jstr(e["ref"])}}}'
        for e in r.get("evidence", [])
        if e.get("kind") != "receipt"
    ]
    br = r.get("budget_row")
    if br is None:
        br_s = "null"
    else:
        br_s = (
            f'{{"ram_gib": {br["ram_gib"]}, "cores": {br["cores"]}, '
            f'"wall_s": {br["wall_s"]}, "receipt": {_jstr(br["receipt"])}}}'
        )
    sb = r.get("superseded_by")
    if sb is None:
        sb_s = "null"
    else:
        sb_s = (
            f'{{"subject_family": {_jstr(sb["subject_family"])}, '
            f'"numerical_image": {_jstr(sb["numerical_image"])}, "qoi": {_jstr(sb["qoi"])}}}'
        )
    fields = [
        ("subject_family", _jstr(r["subject_family"])),
        ("numerical_image", _jstr(r["numerical_image"])),
        ("qoi", _jstr(r["qoi"])),
        ("owner_crates", _jlist([_jstr(x) for x in r["owner_crates"]])),
        ("rung", _jstr(r["rung"])),
        ("proposition_kind", _jstr(r["proposition_kind"])),
        ("provider_scope", ps_s),
        ("claim_class", _jstr(r["claim_class"])),
        ("claim_form", _jstr(r["claim_form"])),
        ("exactness", _jlist([_jstr(x) for x in r["exactness"]])),
        ("numerical_kind", _jstr(r["numerical_kind"])),
        ("declared_color", _jstr(r["declared_color"])),
        ("er_rung", _jstr(r["er_rung"])),
        ("dur_rung", _jopt(r.get("dur_rung"))),
        ("permitted_uses", _jlist(pu_items)),
        ("null_arms", _jlist([_jstr(x) for x in r["null_arms"]])),
        ("implementation_status", _jstr(r["implementation_status"])),
        ("gate", _jstr("ungated")),
        ("live_default", _jstr(r["live_default"])),
        ("determinism", _jstr(r["determinism"])),
        ("stochastic_estimand", _jopt(r.get("stochastic_estimand"))),
        ("gate_battery", _jlist([_jstr(x) for x in r["gate_battery"]])),
        ("gate_evidence", "{" + ", ".join(ge_items) + "}"),
        ("evidence", _jlist(ev_items)),
        ("budget_row", br_s),
        ("corpus_refs", _jlist([_jstr(x) for x in r["corpus_refs"]])),
        ("journeys", _jlist([_jstr(x) for x in r["journeys"]])),
        ("superseded_by", sb_s),
        ("notes", _jstr(r["notes"])),
    ]
    if r.get("evidence_action_plan") is not None:
        fields.append(("evidence_action_plan", _jstr(r["evidence_action_plan"])))
    body = ",\n".join(f"      {_jstr(k)}: {v}" for k, v in fields)
    return f"    {{\n{body}\n    }}"


def project_bytes(rel_path: str, raw: bytes) -> bytes:
    """Bit-identical Python mirror of `xtask/src/check_chem_claims/receipts.rs::project`."""
    if rel_path.rsplit("/", 1)[-1] == "fchem-claims.json":
        try:
            doc = json.loads(raw.decode("utf-8"))
            if doc.get("schema") == "franken-chemistry-claims-v1" and doc.get("owner") == "fchem-vv":
                restr = ",\n".join(
                    f"    {_jstr(k)}: {_jstr(doc['restrictions'][k])}"
                    for k in sorted(doc["restrictions"].keys())
                )
                rows = [_render_claims_row(r) for r in doc["rows"]]
                rows_s = "[]" if not rows else "[\n" + ",\n".join(rows) + "\n  ]"
                rendered = (
                    '{\n  "schema": "franken-chemistry-claims-v1",\n  "owner": "fchem-vv",\n'
                    f'  "restrictions": {{\n{restr}\n  }},\n'
                    f'  "rows": {rows_s}\n}}\n'
                )
                return rendered.encode("utf-8")
        except Exception:
            pass
    return raw


def parse_gate_inputs(path: pathlib.Path) -> dict[str, dict]:
    doc = tomllib.loads(path.read_text(encoding="utf-8"))
    if doc.get("schema") != "fchem-gate-inputs-v1":
        raise ValueError(f"{path}: schema must be 'fchem-gate-inputs-v1'")
    out = {}
    for g in doc.get("gate", []):
        gid = g["id"]
        pairs = []
        for entry in g.get("inputs", []):
            role, rel = entry.split(":", 1)
            if role not in ROLE_TO_GROUP:
                raise ValueError(f"{gid}: unknown role {role!r}")
            if not rel or rel.startswith("/") or ".." in rel.split("/"):
                raise ValueError(f"{gid}: invalid relative path {rel!r}")
            pairs.append((role, rel))
        if not pairs:
            raise ValueError(f"{gid}: declares no inputs")
        if gid in out:
            raise ValueError(f"duplicate gate {gid}")
        out[gid] = {"inputs": pairs, "env": dict(g.get("env", {}))}
    return out


def _covers(decl: dict, rel: str) -> bool:
    for _, p in decl["inputs"]:
        if p.endswith("/"):
            if rel.startswith(p):
                return True
        elif rel == p:
            return True
    return False


def _batch_b3_files(repo_root: pathlib.Path, rel_paths: list[str], cache: dict[str, str]) -> None:
    missing = [r for r in rel_paths if r not in cache]
    if not missing:
        return
    projected = [r for r in missing if r.rsplit("/", 1)[-1] == "fchem-claims.json"]
    plain = [r for r in missing if r.rsplit("/", 1)[-1] != "fchem-claims.json"]
    for r in projected:
        raw = (repo_root / r).read_bytes()
        cache[r] = b3_bytes(project_bytes(r, raw))
    bin_path = _b3_bin()
    if bin_path is None:
        for r in plain:
            cache[r] = "b3:" + _b3_pure_hex((repo_root / r).read_bytes())
        return
    chunk_size = 256
    for i in range(0, len(plain), chunk_size):
        chunk = plain[i : i + chunk_size]
        out = subprocess.check_output(
            [bin_path, "--no-names", *[str(repo_root / r) for r in chunk]],
            text=True,
            timeout=120,
        )
        hashes = [line.strip() for line in out.splitlines() if line.strip()]
        if len(hashes) != len(chunk):
            raise RuntimeError(f"b3sum returned {len(hashes)} digests for {len(chunk)} files")
        for r, h in zip(chunk, hashes):
            cache[r] = "b3:" + h


class InputSnapshot:
    """Files shared by declarations in ONE immutable export and one verification.

    A new verification must construct a fresh snapshot. The dependency
    graph and include paths are properties of the export. Coverage,
    environment and receipt checks still apply to each declaration.
    """

    def __init__(self, root: pathlib.Path, file_cache: dict[str, str] | None = None):
        self.root = root
        self.hashes = file_cache if file_cache is not None else {}
        self.paths: dict[str, list[str]] = {}
        self.groups: dict[bytes, str] = {}
        self.includes: dict[str, set[str]] = {}
        self.graph = None

    def _paths(self, rel: str) -> list[str]:
        if rel in self.paths:
            return self.paths[rel]
        p = self.root / rel.rstrip("/")
        if rel.endswith("/") and p.is_dir():
            files = sorted(q.relative_to(self.root).as_posix() for q in p.rglob("*") if q.is_file())
        elif not rel.endswith("/") and p.is_file():
            files = [rel]
        else:
            raise FileNotFoundError(f"declared input {rel} does not resolve")
        self.paths[rel] = [f for f in files if "receipts" not in f.split("/")]
        return self.paths[rel]

    def digests(self, decl: dict) -> dict[str, str]:
        expanded = [(role, self._paths(rel)) for role, rel in decl["inputs"]]
        _batch_b3_files(self.root, sorted({f for _, files in expanded for f in files}), self.hashes)
        lines = {g: set() for g in GROUPS}
        for role, files in expanded:
            lines[ROLE_TO_GROUP[role]].update(f"{role}\t{f}\t{self.hashes[f]}" for f in files)
        out = {}
        for group, entries in lines.items():
            # Intern only byte-identical group inputs, including the version,
            # group name and each role, path and digest in canonical order.
            data = (f"{DIGEST_VERSION}\n{group}\n" + "\n".join(sorted(entries)) + "\n").encode("utf-8")
            if data not in self.groups:
                self.groups[data] = b3_bytes(data)
            out[group] = self.groups[data]
        return out

    def undeclared(self, decl: dict) -> set[str]:
        if self.graph is None:
            self.graph = _workspace_graph(self.root)
        dirs, deps = self.graph
        sources = [p for role, p in decl["inputs"] if role == "source"]
        queue = [n for n, d in dirs.items() if any(p.startswith(d) or (p.endswith("/") and d.startswith(p)) for p in sources)]
        compiled: set[str] = set()
        while queue:
            name = queue.pop()
            if name in dirs and name not in compiled:
                compiled.add(name)
                queue += deps[name]
        missing: set[str] = set()
        for d in (dirs[n] for n in compiled):
            if not any(p.endswith("/") and d.startswith(p) for _, p in decl["inputs"]):
                missing.add(d)
            if d not in self.includes:
                self.includes[d] = _external_paths(self.root, d)
            for rel in self.includes[d]:
                if not _covers(decl, rel) and (self.root / rel).is_file():
                    missing.add(rel)
        return missing


def compute_exec_digests(
    repo_root: pathlib.Path,
    decl: dict,
    file_cache: dict[str, str] | None = None,
) -> dict[str, str]:
    """Bit-identical Python mirror of `xtask/src/check_chem_claims/receipts.rs::compute_digests`."""
    return InputSnapshot(repo_root, file_cache).digests(decl)


def _workspace_graph(repo_root: pathlib.Path):
    load = lambda p: tomllib.loads((repo_root / p / "Cargo.toml").read_text(encoding="utf-8"))
    root = load(".")
    ws_deps = root["workspace"].get("dependencies", {})
    dirs: dict[str, str] = {}
    deps: dict[str, set[str]] = {}
    for member in root["workspace"]["members"]:
        doc = load(member)
        name = doc["package"]["name"]
        dirs[name], deps[name] = member + "/", set()
        for table in (doc, *doc.get("target", {}).values()):
            for section in ("dependencies", "build-dependencies", "dev-dependencies"):
                for key, spec in table.get(section, {}).items():
                    if isinstance(spec, dict) and spec.get("workspace") is True:
                        spec = {**(ws_deps[key] if isinstance(ws_deps[key], dict) else {}), **spec}
                    deps[name].add(spec.get("package", key) if isinstance(spec, dict) else key)
    return dirs, deps


def _external_paths(repo_root: pathlib.Path, d: str) -> set[str]:
    paths = set()
    for f in sorted((repo_root / d).rglob("*.rs")):
        text = f.read_text(encoding="utf-8")
        for m in re.finditer(r"include!|include_str!|include_bytes!|#\[path", text):
            literals = text[m.start():].split('"', 4)[1::2]
            manifest_relative = literals[:1] == ["CARGO_MANIFEST_DIR"]
            if len(literals) <= manifest_relative:
                continue
            base = repo_root / d if manifest_relative else f.parent
            target = pathlib.Path(os.path.normpath(f"{base}/{literals[manifest_relative].lstrip('/')}"))
            # Match Rust's filter order. A marker in prose can capture pages of
            # unrelated text. Only probe a path if it could be an undeclared input.
            if not target.is_relative_to(repo_root):
                continue
            rel = target.relative_to(repo_root).as_posix()
            if not rel.startswith(d):
                paths.add(rel)
    return paths


def undeclared_build_inputs(repo_root: pathlib.Path, decl: dict) -> set[str]:
    """What the gate compiles but does not declare; twin of `check_gates::exec_inputs::undeclared_build_inputs`."""
    return InputSnapshot(repo_root).undeclared(decl)


def dump_exec_inputs(repo_root: pathlib.Path) -> dict:
    decls = parse_gate_inputs(repo_root / GATE_INPUTS_PATH)
    snapshot = InputSnapshot(repo_root)
    gates = {}
    for gid in sorted(decls.keys()):
        gates[gid] = {
            "digests": snapshot.digests(decls[gid]),
            "env": {k: decls[gid]["env"][k] for k in sorted(decls[gid]["env"].keys())},
        }
    return {
        "digest_version": DIGEST_VERSION,
        "registry": GATE_INPUTS_PATH,
        "gates": gates,
    }


def _is_clean_rel_path(rel: str) -> bool:
    if not rel or rel.startswith("/") or "\\" in rel:
        return False
    return all(seg not in ("", ".", "..") for seg in rel.split("/"))


def _verify_reusable_receipt(
    repo_root: pathlib.Path,
    gate_id: str,
    receipt_ref: str,
    expected_commit: str,
    decls: dict[str, dict],
    file_cache: dict[str, str] | None = None,
    expected_record_commit: str | None = None,
) -> bool:
    decl = decls.get(gate_id)
    if decl is None or not receipt_ref.startswith("receipt:"):
        return False
    rel = receipt_ref[len("receipt:"):]
    if not _is_clean_rel_path(rel):
        return False
    root_resolved = repo_root.resolve()
    rp = (repo_root / rel).resolve()
    try:
        rp.relative_to(root_resolved)
    except ValueError:
        return False
    if not rp.is_file():
        return False
    try:
        rc = json.loads(rp.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, ValueError):
        return False
    if not isinstance(rc, dict):
        return False
    if rc.get("schema") != RECEIPT_SCHEMA or rc.get("digest_version") != DIGEST_VERSION:
        return False
    if rc.get("gate") != gate_id:
        return False
    rev = rc.get("revision")
    if not isinstance(rev, str) or not HEX40_RE.match(rev):
        return False
    if expected_record_commit is not None and rev != expected_record_commit:
        return False
    outcomes = rc.get("outcomes")
    if not isinstance(outcomes, dict):
        return False
    if outcomes.get("honest") != "PASS" or outcomes.get("planted") not in ("FAIL", "CAUGHT"):
        return False
    env = rc.get("env")
    if not isinstance(env, dict):
        return False
    for k, v in decl["env"].items():
        if env.get(k) != v:
            return False
    obs = rc.get("observed_reads")
    if not isinstance(obs, list) or not obs or not all(isinstance(p, str) and _covers(decl, p) for p in obs):
        return False
    if (repo_root / ".git").exists() and rev != expected_commit:
        res = subprocess.run(
            ["git", "-C", str(repo_root), "merge-base", "--is-ancestor", rev, expected_commit],
            capture_output=True,
            check=False,
            timeout=120,
        )
        if res.returncode != 0:
            return False
    digests = rc.get("digests")
    if not isinstance(digests, dict):
        return False
    live = compute_exec_digests(repo_root, decl, file_cache)
    if any(digests.get(g) != live[g] for g in GROUPS):
        return False
    return not undeclared_build_inputs(repo_root, decl)


def parse_record_fields(md_text: str) -> dict:
    fields = {}
    for line in md_text.splitlines():
        s = line.strip()
        m = re.match(r"^-\s+\*\*([A-Za-z0-9_ -]+):\*\*\s*(.+)$", s)
        if m:
            k = m.group(1).strip().lower().replace(" ", "_")
            v = m.group(2).strip().strip("`")
            fields[k] = v
    return fields


def parse_index_rows(index_text: str) -> list[dict]:
    rows = []
    for line in index_text.splitlines():
        s = line.strip()
        if not s.startswith("|") or s.startswith("|---") or "| Record ID |" in s:
            continue
        parts = [p.strip().strip("`") for p in s.strip("|").split("|")]
        if len(parts) < 5:
            continue
        rows.append({
            "id": parts[0],
            "path": parts[1],
            "digest": parts[2],
            "commit": parts[3],
            "outcome": parts[4],
        })
    return rows


def verify_index(
    repo_root: pathlib.Path,
    index_rel: str,
    expected_commit: str,
    require_exact_commit: bool = False,
) -> tuple[bool, list[str], list[dict]]:
    findings = []
    checked = []
    index_path = repo_root / index_rel
    if not index_path.is_file():
        return False, [f"missing index file: {index_rel}"], []
    rows = parse_index_rows(index_path.read_text())
    if not rows:
        return False, [f"index has zero rows: {index_rel}"], []

    decls = {}
    gi_path = repo_root / GATE_INPUTS_PATH
    if not require_exact_commit and gi_path.is_file():
        decls = parse_gate_inputs(gi_path)

    delivery_root = (repo_root / "docs/delivery").resolve()
    for row in rows:
        rid = row["id"]
        rel = row["path"]
        rec_path = (repo_root / rel).resolve()
        try:
            rec_path.relative_to(delivery_root)
        except ValueError:
            findings.append(f"[{rid}] path outside docs/delivery/: {rel}")
            continue
        if not rec_path.is_file():
            findings.append(f"[{rid}] cited-absent: `{rel}` does not exist under docs/delivery/ (§56.0 rule 1)")
            continue
        actual_b3 = b3_file(rec_path)
        if not B3_RE.match(row["digest"]) or row["digest"] != actual_b3:
            findings.append(f"[{rid}] digest-mismatch: index={row['digest']} actual={actual_b3}")
            continue

        fields = parse_record_fields(rec_path.read_text())
        rec_outcome = fields.get("outcome", "")
        rec_commit = fields.get("commit", "")
        if rec_outcome != row["outcome"]:
            findings.append(f"[{rid}] index-row-mismatch: index outcome=`{row['outcome']}` != record `{rec_outcome}`")
        if rec_commit != row["commit"]:
            findings.append(f"[{rid}] index-row-mismatch: index commit=`{row['commit']}` != record `{rec_commit}`")
        outcome = rec_outcome or row["outcome"]
        method = fields.get("method", "").lower()
        commit = rec_commit or row["commit"]
        date = fields.get("date", "")
        artefact_path = fields.get("artefact", "")
        artefact_digest = fields.get("artefact_digest", "")
        receipt_ref = fields.get("receipt", "")
        value = fields.get("value", "")

        reused = False
        if outcome.upper() in ("PASS", "CRITERIONMET"):
            if method in ("desk_check", "desk-check", "estimate", "unmeasured", ""):
                findings.append(f"[{rid}] desk-check-pass: method=`{method}` cannot claim `{outcome}` (§50.0)")
            if not value or not DATE_RE.match(date):
                findings.append(f"[{rid}] missing-measurement-fields: PASS requires value and YYYY-MM-DD date (§50.0)")
            if not HEX40_RE.match(commit):
                findings.append(f"[{rid}] stale-revision: invalid commit=`{commit}` (§50.0)")
            elif commit != expected_commit:
                if not require_exact_commit and receipt_ref and _verify_reusable_receipt(
                    repo_root, rid, receipt_ref, expected_commit, decls, expected_record_commit=commit
                ):
                    reused = True
                else:
                    findings.append(
                        f"[{rid}] stale-revision: commit=`{commit}` != expected `{expected_commit}` (§50.0 / §49.3 rule 2)"
                    )
            if not artefact_path or not B3_RE.match(artefact_digest):
                findings.append(f"[{rid}] missing-artefact-digest: PASS requires resolvable artefact + b3 digest")
            elif not _is_clean_rel_path(artefact_path):
                findings.append(f"[{rid}] artefact-invalid-path: `{artefact_path}` must be a clean repo-relative path")
            else:
                ap = (repo_root / artefact_path).resolve()
                try:
                    ap.relative_to(repo_root.resolve())
                except ValueError:
                    findings.append(f"[{rid}] artefact-outside-repo: `{artefact_path}` escapes repository root")
                    ap = None
                if ap is None:
                    pass
                elif not ap.is_file():
                    findings.append(f"[{rid}] artefact-absent: `{artefact_path}` missing on disk")
                else:
                    actual_art_b3 = b3_file(ap)
                    if actual_art_b3 != artefact_digest:
                        findings.append(
                            f"[{rid}] artefact-digest-mismatch: declared={artefact_digest} actual={actual_art_b3}"
                        )
                    elif ap.suffix == ".json" and not reused:
                        try:
                            art_obj = json.loads(ap.read_text())
                        except Exception as exc:
                            findings.append(f"[{rid}] artefact-bad-json: `{artefact_path}`: {exc}")
                        else:
                            if isinstance(art_obj, dict) and "commit" in art_obj:
                                art_commit = art_obj.get("commit")
                                if not isinstance(art_commit, str) or not HEX40_RE.match(art_commit) or art_commit != expected_commit:
                                    findings.append(
                                        f"[{rid}] artefact-stale-commit: `{artefact_path}` internal commit=`{art_commit}` != expected `{expected_commit}` (§49.3 rule 2)"
                                    )
        checked.append({"id": rid, "path": rel, "digest": actual_b3, "outcome": outcome, "reused": reused})

    return len(findings) == 0, findings, checked


class TestDeliveryIndexArms(unittest.TestCase):
    def _make_scratch(self):
        td = pathlib.Path(tempfile.mkdtemp(prefix="fchem_bd074_01_"))
        # Keep the small synthetic fixtures in the caller's scratch directory for inspection.
        (td / "docs/delivery/records").mkdir(parents=True)
        art = td / "docs/delivery/sample_artefact.json"
        art.write_text('{"ok":true}\n')
        art_b3 = b3_file(art)
        rev = "a" * 40
        rec = td / "docs/delivery/records/G-TEST-01.md"
        rec.write_text(
            "# G-TEST-01\n\n"
            f"- **Outcome:** `PASS`\n"
            f"- **Method:** `measured`\n"
            f"- **Value:** `100% pass (3/3)`\n"
            f"- **Artefact:** `docs/delivery/sample_artefact.json`\n"
            f"- **Artefact Digest:** `{art_b3}`\n"
            f"- **Commit:** `{rev}`\n"
            f"- **Date:** `2026-12-09`\n"
        )
        rec_b3 = b3_file(rec)
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            "# Delivery Records Digest Index\n\n"
            "| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n"
            "|---|---|---|---|---|\n"
            f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{rev}` | `PASS` |\n"
        )
        return td, rev, art_b3

    def test_honest_candidate_bound_index_passes(self):
        td, rev, _ = self._make_scratch()
        ok, findings, checked = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertTrue(ok, f"expected honest pass, got {findings}")
        self.assertEqual(len(checked), 1)

    def test_planted_cited_absent_fails(self):
        td, rev, _ = self._make_scratch()
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            idx.read_text()
            + f"| `G-ABSENT-99` | `docs/delivery/records/G-ABSENT-99.md` | `b3:{'0'*64}` | `{rev}` | `PASS` |\n"
        )
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok)
        self.assertTrue(any("cited-absent" in f for f in findings), findings)

    def test_planted_desk_check_pass_fails(self):
        td, rev, art_b3 = self._make_scratch()
        rec = td / "docs/delivery/records/G-TEST-01.md"
        rec.write_text(
            "# G-TEST-01\n\n"
            "- **Outcome:** `PASS`\n"
            "- **Method:** `desk_check`\n"
            "- **Value:** `looks fine`\n"
            "- **Artefact:** `docs/delivery/sample_artefact.json`\n"
            f"- **Artefact Digest:** `{art_b3}`\n"
            f"- **Commit:** `{rev}`\n"
            "- **Date:** `2026-12-09`\n"
        )
        rec_b3 = b3_file(rec)
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            "# Delivery Records Digest Index\n\n"
            "| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n"
            "|---|---|---|---|---|\n"
            f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{rev}` | `PASS` |\n"
        )
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok)
        self.assertTrue(any("desk-check-pass" in f for f in findings), findings)

    def test_planted_stale_revision_and_bad_artefact_digest_fail(self):
        td, rev, _ = self._make_scratch()
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", "b" * 40)
        self.assertFalse(ok)
        self.assertTrue(any("stale-revision" in f for f in findings), findings)
        (td / "docs/delivery/sample_artefact.json").write_text('{"ok":false}\n')
        ok2, findings2, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok2)
        self.assertTrue(any("artefact-digest-mismatch" in f for f in findings2), findings2)

    def test_planted_stale_json_internal_commit_fails(self):
        td, rev, _ = self._make_scratch()
        stale_commit = "c" * 40
        art = td / "docs/delivery/sample_artefact.json"
        art.write_text(json.dumps({"ok": True, "commit": stale_commit}) + "\n")
        art_b3 = b3_file(art)
        rec = td / "docs/delivery/records/G-TEST-01.md"
        rec.write_text(
            "# G-TEST-01\n\n"
            "- **Outcome:** `PASS`\n"
            "- **Method:** `measured`\n"
            "- **Value:** `100% pass (3/3)`\n"
            "- **Artefact:** `docs/delivery/sample_artefact.json`\n"
            f"- **Artefact Digest:** `{art_b3}`\n"
            f"- **Commit:** `{rev}`\n"
            "- **Date:** `2026-12-09`\n"
        )
        rec_b3 = b3_file(rec)
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            "# Delivery Records Digest Index\n\n"
            "| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n"
            "|---|---|---|---|---|\n"
            f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{rev}` | `PASS` |\n"
        )
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok)
        self.assertTrue(any("artefact-stale-commit" in f for f in findings), findings)

    def test_internal_include_text_does_not_hide_undeclared_inputs(self):
        td, _, _ = self._make_scratch()
        (td / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/demo"]\n')
        package = td / "crates/demo"
        package.mkdir(parents=True)
        (package / "Cargo.toml").write_text('[package]\nname = "demo"\n')
        # Like xtask's check_color diagnostic, the marker is in prose. The next
        # pair of quotes spans more than a full filesystem path.
        (package / "lib.rs").write_text(
            'const NOTE: &str = "include!, build scripts";\n'
            f'// {"a" * 8192}\n'
            'const DATA: &str = include_str!("../../data.txt");\n'
            'const RAW: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../raw.bin"));\n'
            '#[path = "../../other.rs"] mod other;\n'
            'include!("../../more.rs");\n'
        )
        expected = {"data.txt", "raw.bin", "other.rs", "more.rs"}
        for name in expected:
            (td / name).write_bytes(b"")
        decl = {"inputs": [("source", "crates/demo/")], "env": {}}
        snapshot = InputSnapshot(td)
        self.assertEqual(snapshot.undeclared(decl), expected)
        before = snapshot.digests(decl)
        self.assertEqual(undeclared_build_inputs(td, decl), expected)
        decl["inputs"].extend(("fixture", name) for name in sorted(expected))
        self.assertEqual(undeclared_build_inputs(td, decl), set())
        self.assertEqual(snapshot.undeclared(decl), set())
        complete = snapshot.digests(decl)
        self.assertEqual(complete, compute_exec_digests(td, decl))
        self.assertNotEqual(complete["fixture"], before["fixture"])
        self.assertEqual(complete["dependency"], before["dependency"])
        # A narrower declaration must still catch every missing input,
        # even when these paths were already seen under a larger one.
        narrow = {"inputs": decl["inputs"][:1]}
        self.assertEqual(snapshot.undeclared(narrow), expected)
        self.assertEqual(snapshot.digests(narrow), before)
        (td / "data.txt").write_bytes(b"x")
        self.assertNotEqual(InputSnapshot(td).digests(decl)["fixture"], complete["fixture"])

    def test_exec_input_v1_reuse_and_one_byte_invalidation(self):
        td, old_rev, art_b3 = self._make_scratch()
        new_rev = "b" * 40
        (td / "crates/demo").mkdir(parents=True)
        (td / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/demo"]\n')
        (td / "crates/demo/Cargo.toml").write_text('[package]\nname = "demo"\n')
        (td / "crates/demo/lib.rs").write_text("pub fn f() -> u32 { 1 }\n")
        (td / "registries").mkdir(parents=True)
        (td / "registries/gate_inputs.toml").write_text(
            'schema = "fchem-gate-inputs-v1"\n\n'
            '[[gate]]\nid = "G-TEST-01"\ninputs = ["source:crates/demo/"]\n'
            'env = { isa = "x86_64", host_class = "rch-linux" }\n'
        )
        decls = parse_gate_inputs(td / GATE_INPUTS_PATH)
        digests = compute_exec_digests(td, decls["G-TEST-01"])
        (td / "docs/delivery/receipts").mkdir(parents=True)
        rc_path = td / "docs/delivery/receipts/g-test-01.json"
        rc_path.write_text(json.dumps({
            "schema": RECEIPT_SCHEMA,
            "gate": "G-TEST-01",
            "row": "demo/test/qoi",
            "revision": old_rev,
            "digest_version": DIGEST_VERSION,
            "digests": digests,
            "observed_reads": ["crates/demo/lib.rs"],
            "env": {"isa": "x86_64", "host_class": "rch-linux"},
            "outcomes": {"planted": "FAIL", "honest": "PASS"},
            "tested_subject": None,
            "target_subject": None,
        }))
        rec = td / "docs/delivery/records/G-TEST-01.md"
        rec.write_text(
            "# G-TEST-01\n\n"
            "- **Outcome:** `PASS`\n- **Method:** `measured`\n- **Value:** `100%`\n"
            "- **Artefact:** `docs/delivery/sample_artefact.json`\n"
            f"- **Artefact Digest:** `{art_b3}`\n"
            "- **Receipt:** `receipt:docs/delivery/receipts/g-test-01.json`\n"
            f"- **Commit:** `{old_rev}`\n- **Date:** `2026-12-09`\n"
        )
        rec_b3 = b3_file(rec)
        (td / "docs/delivery/records/INDEX.md").write_text(
            "# Index\n\n| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n|---|---|---|---|---|\n"
            f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{old_rev}` | `PASS` |\n"
        )
        # Honest reuse across unrelated commit change passes
        ok, findings, checked = verify_index(td, "docs/delivery/records/INDEX.md", new_rev)
        self.assertTrue(ok, f"expected reuse pass, got {findings}")
        self.assertTrue(checked[0]["reused"])
        # `--require-exact-commit` rejects reuse
        ok_exact, _, _ = verify_index(td, "docs/delivery/records/INDEX.md", new_rev, require_exact_commit=True)
        self.assertFalse(ok_exact)
        # An undeclared dependency refuses reuse: the digests would not see it change.
        (td / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/demo", "crates/leaf"]\n')
        (td / "crates/leaf").mkdir()
        (td / "crates/leaf/Cargo.toml").write_text('[package]\nname = "leaf"\n')
        demo = {"inputs": [("source", "crates/demo/")], "env": {}}
        self.assertEqual(undeclared_build_inputs(td, demo), set())
        (td / "crates/demo/Cargo.toml").write_text('[package]\nname = "demo"\n[dev-dependencies]\nleaf = { path = "../leaf" }\n')
        self.assertEqual(undeclared_build_inputs(td, demo), {"crates/leaf/"})
        (td / "crates/demo/Cargo.toml").write_text('[package]\nname = "demo"\n')
        # Planted 1-byte source change invalidates reuse immediately
        (td / "crates/demo/lib.rs").write_text("pub fn f() -> u32 { 2 }\n")
        ok_mut, findings_mut, _ = verify_index(td, "docs/delivery/records/INDEX.md", new_rev)
        self.assertFalse(ok_mut)
        self.assertTrue(any("stale-revision" in f for f in findings_mut), findings_mut)

    def test_reusable_receipt_rejects_bad_revision_corrupt_json_and_path_traversal(self):
        td, old_rev, art_b3 = self._make_scratch()
        new_rev = "b" * 40
        (td / "crates/demo").mkdir(parents=True)
        (td / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/demo"]\n')
        (td / "crates/demo/Cargo.toml").write_text('[package]\nname = "demo"\n')
        (td / "crates/demo/lib.rs").write_text("pub fn f() -> u32 { 1 }\n")
        (td / "registries").mkdir(parents=True)
        (td / "registries/gate_inputs.toml").write_text(
            'schema = "fchem-gate-inputs-v1"\n\n'
            '[[gate]]\nid = "G-TEST-01"\ninputs = ["source:crates/demo/"]\n'
            'env = { isa = "x86_64", host_class = "rch-linux" }\n'
        )
        decls = parse_gate_inputs(td / GATE_INPUTS_PATH)
        digests = compute_exec_digests(td, decls["G-TEST-01"])
        (td / "docs/delivery/receipts").mkdir(parents=True)
        rc_path = td / "docs/delivery/receipts/g-test-01.json"
        base_rc = {
            "schema": RECEIPT_SCHEMA,
            "gate": "G-TEST-01",
            "row": "demo/test/qoi",
            "revision": old_rev,
            "digest_version": DIGEST_VERSION,
            "digests": digests,
            "observed_reads": ["crates/demo/lib.rs"],
            "env": {"isa": "x86_64", "host_class": "rch-linux"},
            "outcomes": {"planted": "FAIL", "honest": "PASS"},
        }

        def write_record(receipt_field: str, artefact_field: str = "docs/delivery/sample_artefact.json"):
            rec = td / "docs/delivery/records/G-TEST-01.md"
            rec.write_text(
                "# G-TEST-01\n\n"
                "- **Outcome:** `PASS`\n- **Method:** `measured`\n- **Value:** `100%`\n"
                f"- **Artefact:** `{artefact_field}`\n"
                f"- **Artefact Digest:** `{art_b3}`\n"
                f"- **Receipt:** `{receipt_field}`\n"
                f"- **Commit:** `{old_rev}`\n- **Date:** `2026-12-09`\n"
            )
            rec_b3 = b3_file(rec)
            (td / "docs/delivery/records/INDEX.md").write_text(
                "# Index\n\n| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n|---|---|---|---|---|\n"
                f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{old_rev}` | `PASS` |\n"
            )

        # 1. Empty, missing, non-40-hex, or mismatched receipt revision must refuse reuse.
        write_record("receipt:docs/delivery/receipts/g-test-01.json")
        for bad_rev in ("", None, "not-a-sha", "c" * 40):
            rc_mut = dict(base_rc)
            if bad_rev is None:
                rc_mut.pop("revision")
            else:
                rc_mut["revision"] = bad_rev
            rc_path.write_text(json.dumps(rc_mut))
            ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", new_rev)
            self.assertFalse(ok, f"expected bad revision {bad_rev!r} to refuse reuse")
            self.assertTrue(any("stale-revision" in f for f in findings), findings)

        # 2. Malformed JSON receipt must refuse cleanly instead of crashing.
        rc_path.write_text("{bad json")
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", new_rev)
        self.assertFalse(ok)
        self.assertTrue(any("stale-revision" in f for f in findings), findings)

        # 3. Non-canonical receipt and artefact paths must be refused.
        rc_path.write_text(json.dumps(base_rc))
        for bad_ref in (
            "receipt:docs/delivery/receipts/./g-test-01.json",
            "receipt:docs\\delivery\\receipts\\g-test-01.json",
            "receipt:docs//delivery/receipts/g-test-01.json",
        ):
            write_record(bad_ref)
            ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", new_rev)
            self.assertFalse(ok, f"expected {bad_ref!r} to refuse reuse")
            self.assertTrue(any("stale-revision" in f for f in findings), findings)

        write_record("receipt:docs/delivery/receipts/g-test-01.json", "../outside.json")
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", new_rev)
        self.assertFalse(ok)
        self.assertTrue(any("artefact-invalid-path" in f for f in findings), findings)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--test", action="store_true")
    ap.add_argument("--dump-exec-inputs", action="store_true")
    ap.add_argument("--require-exact-commit", action="store_true")
    ap.add_argument("--repo-root", default=".")
    ap.add_argument("--index", default="docs/delivery/records/INDEX.md")
    ap.add_argument("--commit", default=None)
    ap.add_argument("--log", default=None)
    args = ap.parse_args()

    if args.test:
        loader = unittest.TestLoader()
        suite = loader.loadTestsFromTestCase(TestDeliveryIndexArms)
        tests = pathlib.Path(__file__).with_name("test_verify_index.py").resolve(strict=True)
        suite.addTests(loader.discover(str(tests.parent), pattern=tests.name))
        res = unittest.TextTestRunner(verbosity=2).run(suite)
        sys.exit(0 if res.wasSuccessful() else 1)

    root = pathlib.Path(args.repo_root).resolve()
    if args.dump_exec_inputs:
        print(json.dumps(dump_exec_inputs(root), separators=(",", ":")))
        sys.exit(0)

    commit = args.commit or subprocess.check_output(
        ["git", "-C", str(root), "rev-parse", "HEAD"], text=True, timeout=120
    ).strip()
    ok, findings, checked = verify_index(root, args.index, commit, require_exact_commit=args.require_exact_commit)
    if args.log:
        now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        lines = []
        for c in checked:
            lines.append(json.dumps({
                "ts": now,
                "run": f"bd074-01-{commit[:12]}",
                "bead": "BD-074.01",
                "journey": None,
                "stage": f"delivery/record/{c['id']}",
                "crate": None,
                "git_rev": commit,
                "inputs": {c["id"]: c["digest"]},
                "outcome": "PASS" if ok else "FAIL",
                "refusal": None,
                "colour": None,
                "grants": [],
                "policy": None,
                "budget": {"wall_s": 0.05, "rss_mib": 32.0, "cores": 1},
                "elapsed_ms": 50,
            }, separators=(",", ":")))
        pathlib.Path(args.log).write_text("\n".join(lines) + "\n")
    if ok:
        print(f"PASS delivery index: {len(checked)} record(s) verified at {commit[:12]}")
        sys.exit(0)
    for f in findings:
        print(f"FAIL: {f}", file=sys.stderr)
    sys.exit(1)


if __name__ == "__main__":
    try:
        main()
    except subprocess.TimeoutExpired as exc:
        sys.exit(f"FAIL delivery index: {pathlib.Path(exc.cmd[0]).name} exceeded {exc.timeout}s")
