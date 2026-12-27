"""FW-75.09. Ask the two canonical xtask consumers about one immutable candidate.

check-gates owns the six-input decision and the execution-input digests.
check-chem-claims owns the separate quantity-row batteries. Neither consumer
runs in the caller's checkout. No interpreter of receipt fields grants a pass.
"""
from __future__ import annotations

import importlib.util
import io
import os
from pathlib import Path
import re
import subprocess
import tarfile


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TRIP = "G-RUNG-01/round-trip"
MET, MISS, PENDING = "CriterionMet", "CriterionNotMet", "Pending"
INPUTS = {
    "fchem_claims": "fchem-claims.json",
    "cargo_lock": "Cargo.lock",
    "gate_inputs": "registries/gate_inputs.toml",
    "g_vv_staging": "crates/fchem-vv/registers/g_vv_staging.toml",
    "gates_txt": "crates/fchem-vv/registers/gates.txt",
    "plan_spec_gates": "plan/spec/gates.toml",
}


def _bindings():
    spec = importlib.util.spec_from_file_location("bind_candidate", HERE.parent / "FW-75/bind_candidate.py")
    bc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bc)
    return bc


def _require(test, message):
    if not test:
        raise ValueError(message)


def _brief(error):
    return " ".join(str(error).split())[:300]


class CommitInputs:
    """The unmodified source files for one resolved revision, local to one exit reader."""

    def __init__(self, vi, git, rev):
        _require(re.fullmatch(r"[0-9a-f]{40}", rev), "resolve the commit before loading inputs")
        self.vi, self.git, self.rev = vi, git, rev
        self._files = None
        self._digests = {}

    def view(self, bc, vi, git, rev):
        _require(self.rev == rev and self.git is git and self.vi is vi, "wrong commit input snapshot")
        if self._files is None:
            paths = bc._needed_export_paths(ROOT, rev, bc.load_activate_gates(), vi)
            archive = git("archive", rev, "--", *paths)
            files = {}
            with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
                for entry in tar:
                    if entry.isfile():
                        _require(entry.name not in files, f"duplicate candidate input {entry.name}")
                        files[entry.name] = tar.extractfile(entry).read()
                    else:
                        _require(entry.isdir(), f"non-regular candidate input {entry.name}")
            self._files = files
        # Values are immutable bytes. An activated claims file belongs to this review only.
        return self._files.copy()

    def digest(self, path, data):
        if data != self._files[path]:
            return self.vi.b3_bytes(data)
        if path not in self._digests:
            self._digests[path] = self.vi.b3_bytes(data)
        return self._digests[path]


def _candidate(bc, vi, git, rev: str, index: Path | None, branch: str | None, exact: bool, *, source=None):
    """Verify every source byte, even when taking activated evidence from a handoff."""
    idx = {}
    if index is not None:
        _require(index.is_file() and not index.is_symlink(), "missing or symlinked candidate index")
        idx = bc.loads_strict(index.read_text(encoding="utf-8"), "candidate index")
        _require(idx["schema"] == bc.INDEX_SCHEMA and idx["candidate_rev"] == rev, "wrong candidate index")
        _require(idx["policy"] in ("exact", "reuse"), "unknown gate reuse policy")
        _require(branch is None or branch == idx["branch"], "branch disagrees with candidate index")
        branch = idx["branch"]
        exact = exact or idx["policy"] == "exact"

        def path(key):
            return bc.safe_rel_path(idx["layout"][key], index.parent, label=key)

        view, store, history = map(path, ("view_rel", "bodies_rel", "history_rel"))
        base = path("base_claims_rel")
        _require(store.is_dir() and history.is_dir() and view.is_dir(), "incomplete handoff")
        _require(bc.HEX40_RE.fullmatch(idx["base_rev"]), "invalid base revision")
        git("merge-base", "--is-ancestor", idx["base_rev"], rev)
        base_raw = git("show", f"{idx['base_rev']}:{bc.CLAIMS_REL}")
        _require(base.read_bytes() == base_raw and vi.b3_bytes(base_raw) == idx["digests"]["base_claims_b3"],
                 "wrong base claims")
    else:
        branch = branch or "single-isa"
        # A reusable, read-only source export. The separate history pack holds
        # commit objects only. No index, worktree, source clone or checkout.
        staging = ROOT.parent / ".release-staging"
        staging.mkdir(exist_ok=True)
        cache = staging / f"franken_chemistry_exit_{rev}"
        view, history, base = cache / "view", cache / "history", cache / "base-claims.json"
        store = None
        base_raw = git("show", f"{rev}^:{bc.CLAIMS_REL}")
        _require(not cache.is_symlink(), "symlinked exit export")
        if not cache.exists():
            cache.mkdir()
            bc._export_candidate_tree(ROOT, rev, view)
            bc.export_readonly_history(ROOT, rev, history)
            with base.open("xb") as out:
                out.write(base_raw)
            bc._chmod_readonly_tree(cache)
        _require(not base.is_symlink() and base.read_bytes() == base_raw, "wrong base claims")
    _require(branch in ("single-isa", "dual-isa"), "invalid ISA branch")
    _require(not view.is_symlink() and not history.is_symlink() and not (view / ".git").exists(),
             "expected an export with separate history")
    env = bc.clean_git_env(history, view)
    found = bc.git_run(view, ["rev-parse", "--verify", rev + "^{commit}"], env=env).decode().strip()
    _require(found == rev, "candidate absent from the supplied history")
    source = source or CommitInputs(vi, git, rev)
    expected = source.view(bc, vi, git, rev)
    if index is not None:
        original = expected[bc.CLAIMS_REL]
        overlay = bc.safe_rel_path(bc.CLAIMS_REL, view, label="claims").read_bytes()
        digests = idx["digests"]
        _require(source.digest(bc.CLAIMS_REL, original) == digests["candidate_claims_raw_b3"], "wrong original claims")
        projection = vi.project_bytes(bc.CLAIMS_REL, original)
        _require(vi.project_bytes(bc.CLAIMS_REL, overlay) == projection and
                 vi.b3_bytes(projection) == digests["claims_projection_b3"], "changed claims projection")
        _require(vi.b3_bytes(overlay) == digests["view_claims_b3"], "changed activated claims")
        _require(source.digest(bc.GATE_INPUTS_REL, expected[bc.GATE_INPUTS_REL]) == digests["gate_inputs_b3"] and
                 source.digest(bc.STAGING_REL, expected[bc.STAGING_REL]) == digests["staging_b3"], "wrong gate declarations")
        expected[bc.CLAIMS_REL] = overlay
    return view, store, base, env, expected, branch, exact, idx


def _check_export(view: Path, expected: dict):
    seen = set()
    for path in view.rglob("*"):
        name = str(path.relative_to(view))
        _require(not path.is_symlink(), f"symlink in candidate view at {name}")
        if path.is_dir():
            continue
        _require(name in expected and path.is_file() and path.read_bytes() == expected[name],
                 f"candidate bytes disagree at {name}")
        seen.add(name)
    if missing := expected.keys() - seen:
        raise ValueError("missing candidate input " + min(missing))


def _run(bc, binary, view, env, command, *args):
    ran = subprocess.run(
        [str(binary), command, "--workspace-root", str(view), "--json", *args],
        cwd=view, env=env, capture_output=True, timeout=300, check=False,
    )
    _require(ran.returncode in (0, 1) and 0 < len(ran.stdout) <= 2_000_000,
             f"{command} unavailable (exit {ran.returncode}) {_brief(ran.stderr[:240].decode(errors='replace'))}")
    doc = bc.loads_strict(ran.stdout.decode(), command)
    _require(isinstance(doc, dict) and isinstance(doc.get("findings"), list), f"malformed {command} report")
    return ran.returncode, doc


def _check_report(doc, rc, inputs, rev, branch, exact, store, keys, components):
    """Require the invocation we made, complete results and coherent totals, even on exit 1."""
    wanted = {
        "bead": "BD-063", "target_rev": rev, "branch": branch, "strict_m0": True,
        "require_exact_commit": exact, "receipt_store": str(store) if store else None,
        "verdict": "PASS" if rc == 0 else "FAIL",
    }
    for name, value in wanted.items():
        _require(name in doc and doc[name] == value and isinstance(doc[name], type(value)), f"check-gates disagrees on {name}")
    _require(doc["input_digests"] == inputs, "check-gates checked different candidate inputs")
    leaves = doc["leaves"]
    _require(set(leaves) == {*keys, TRIP}, "check-gates returned an incomplete leaf inventory")
    for name, leaf in leaves.items():
        _require(leaf["disposition"] in (MET, MISS, PENDING, "NotApplicable"), f"unknown disposition for {name}")
        _require(leaf["receipt"] in ("exact", "carried", "missing", "stale", "invalid"), f"unverified basis for {name}")
        _require(isinstance(leaf["reason"], str) and (leaf["disposition"] == MET or leaf["reason"].strip()),
                 f"missing reason for {name}")
        if leaf["disposition"] == MET:
            _require(leaf["receipt"] in ("exact", "carried"), f"no valid receipt for {name}")
        _require(not exact or leaf["receipt"] != "carried", "exact mode cannot carry a receipt")
    states = [leaves[key]["disposition"] for key in keys]
    _require((doc["m0_met"], doc["m0_pending"], doc["m0_not_met"]) ==
             (states.count(MET), states.count(PENDING), states.count(MISS) + states.count("NotApplicable")),
             "check-gates counts disagree with leaves")
    six = [leaves[key]["disposition"] for key in (*components, TRIP)]
    # Cross-check the Rust result. Only the verifier can grant a pass. It can
    # reject an otherwise complete set for a malformed or explicitly failed parent.
    reduced = MISS if {MISS, "NotApplicable"}.intersection(six) else PENDING if PENDING in six else MET
    _require(doc["g_rung_01"] in (MISS, reduced), "check-gates composite disagrees with its six inputs")
    _require((rc == 0) == (not doc["findings"]) and
             (rc or (doc["m0_met"] == len(keys) and doc["g_rung_01"] == MET)), "contradictory strict verdict")


def _records(registry, leaves, rev, idx):
    records = {}
    evidence = registry["gate_evidence"]
    selected = idx.get("bindings", {}).get("gates", {})
    for key, leaf in leaves.items():
        gate = "G-RUNG-01" if key == TRIP else key
        entry = evidence.get(gate, {})
        if key == TRIP and isinstance(entry, dict):
            entry = entry.get("round_trip")
        row = entry if isinstance(entry, dict) else {}
        ref = row.get("last_run") or ""
        source = row.get("commit") or ""
        digest = row.get("artefact_digest") or ""
        if leaf["receipt"] in ("exact", "carried"):
            _require(bool(ref) and (source == rev) == (leaf["receipt"] == "exact"), f"wrong revision for {key}")
            if gate in selected:
                binding = selected[gate]
                _require(ref == binding["ref"] and digest == binding["b3"], f"wrong indexed receipt for {key}")
        records[gate] = {
            "path": str(ref).removeprefix("receipt:") or "no receipt", "digest": digest,
            "commit": source, "date": row.get("date", ""), "planted": row.get("planted_outcome"),
            "honest": row.get("honest_outcome"), "carried": leaf["receipt"] == "carried",
        }
    return records


def _claim_counts(doc, rc, digest, registry):
    _require(doc["registry"] == digest and doc["base_checked"] is True, "check-chem-claims used another registry or no base")
    _require(doc["ok"] is (not rc) and bool(doc["findings"]) == bool(rc), "contradictory claims verdict")
    rows = registry["rows"]
    keys = {"/".join((r["subject_family"], r["numerical_image"], r["qoi"])): r["gate"] for r in rows}
    tallies = doc["tallies"]
    _require(len(keys) == len(rows) == len(tallies) and {r["key"]: r["stored"] for r in tallies} == keys,
             "check-chem-claims did not account for the full registry")
    failed = {f["row"] for f in doc["findings"]}
    green = [r["key"] for r in tallies
             if r["derived"] == r["stored"] == "green" and r["key"] not in failed]
    return {"rows": len(rows), "green": green, "ok": doc["ok"]}


def verify(vi, git, rev, index, branch, exact, keys, components, xtask=None, *, source=None):
    """Return decisions bound to one source export. Invalid inputs never fall back to the checkout."""
    bc = _bindings()
    binary = Path(xtask or bc.DEFAULT_XTASK_BIN).resolve()
    if not binary.is_file() or not os.access(binary, os.X_OK):
        raise RuntimeError("xtask unavailable. Set FCHEM_XTASK_BIN to the checked verifier")
    identity = vi.b3_file(binary)
    index_digest = vi.b3_file(index) if index and not index.is_symlink() else None
    source = source or CommitInputs(vi, git, rev)
    view, store, base, env, expected, branch, exact, idx = _candidate(
        bc, vi, git, rev, index, branch, exact, source=source)
    _check_export(view, expected)
    registry = bc.loads_strict(expected[bc.CLAIMS_REL].decode(), bc.CLAIMS_REL)
    base_digest = vi.b3_file(base)
    if index:
        bc.check_bindings(idx, registry, bc.derive_requirements(view))
    inputs = {key: source.digest(path, expected[path]) for key, path in INPUTS.items()}
    for name, path in (("single_isa", "docs/delivery/SINGLE_ISA_BRANCH.md"),
                       ("wedge_1_manifest", "docs/delivery/wedge-1-manifest.json")):
        if path in expected:
            inputs[name] = source.digest(path, expected[path])
    common = ["--receipt-store", str(store)] if store else []
    opts = ["--target-rev", rev, "--branch", branch, "--strict-m0", *common]
    if exact:
        opts.append("--require-exact-commit")
    rc, doc = _run(bc, binary, view, env, "check-gates", *opts)
    _check_report(doc, rc, inputs, rev, branch, exact, store, keys, components)
    records = _records(registry, doc["leaves"], rev, idx)
    result = {
        "branch": branch, "exact": exact, "verifier": identity, "inputs": inputs,
        "index": index_digest, "base": base_digest,
        "gates": records, "registry": registry, "leaves": doc["leaves"], "rung": doc["g_rung_01"],
        "findings": doc["findings"], "problems": [],
        "check_gates": {"exit": rc, "receipt_store": doc["receipt_store"], "m0_met": doc["m0_met"],
                        "m0_pending": doc["m0_pending"], "m0_not_met": doc["m0_not_met"]},
    }
    if index and not idx["strict_m0_eligible"]:
        result["problems"].append("diagnostic partial handoff cannot satisfy strict M0")
    if rc and all(row["disposition"] == MET for row in doc["leaves"].values()) and result["rung"] == MET:
        result["problems"].append("check-gates rejected the staging registry: " + _brief(doc["findings"][0]["detail"]))
    # The two commands have distinct failure domains. A failed or unavailable
    # claim check blocks the exit and cannot erase the measured gate results.
    try:
        rc, claims = _run(bc, binary, view, env, "check-chem-claims", "--claims", str(view / bc.CLAIMS_REL),
                          "--candidate-rev", rev, "--base-file", str(base), *common)
        result["batteries"] = _claim_counts(claims, rc, inputs["fchem_claims"], registry) | {"exit": rc}
        if rc:
            first = claims["findings"][0]
            result["problems"].append(f"check-chem-claims {first['rule']} {first['row']}: " + _brief(first["detail"]))
    except ERRORS as e:
        result["problems"].append("check-chem-claims unavailable: " + _brief(e))
    _check_export(view, expected)
    _require(vi.b3_file(binary) == identity and vi.b3_file(base) == base_digest, "verifier or base changed during review")
    if index:
        _require(not index.is_symlink() and vi.b3_file(index) == index_digest, "index changed during review")
    return result


ERRORS = (OSError, ValueError, TypeError, AttributeError, KeyError, IndexError, RuntimeError,
          subprocess.SubprocessError, tarfile.TarError)
