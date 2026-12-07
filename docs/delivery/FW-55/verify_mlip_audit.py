#!/usr/bin/env python3
"""Verify FW-55.01 MLIP licence audit, draft RightsRecord TOML, out-of-git safetensors header,
and planted licence/non-conservative negatives (fail-closed, zero weights in git).
"""
import hashlib
import json
import os
import struct
import subprocess
import sys
import tomllib

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
LIC_TOML = os.path.join(REPO, "registries", "licences.toml")
LIC_MAP = os.path.join(REPO, "data", "chemreg", "licence-map.toml")
DRAFT_TOML = os.path.join(REPO, "docs", "delivery", "FW-55", "staged-rights", "fchem-mlip-aimnet2-rxn.draft.toml")
WEIGHTS_PATH = os.path.join(REPO, "cache", "upstream", "mlip", "aimnet2-rxn", "ensemble_0.safetensors")

FORBIDDEN_TOKENS = ("NC", "ND", "GPL", "LGPL", "AGPL", "ASL", "PROPRIETARY", "ACADEMIC")


def evaluate_mlip_rights(record: dict, allowed_spdx: set[str], conservative: bool, requested_scope: str = "Commercial"):
    lic = record.get("basis_primary", "")
    if not isinstance(lic, str) or not lic.strip():
        return ("FCHEM-RUNG-LICENCE", "missing/null licence -> fail-closed T-QUARANTINE")
    upper = lic.upper()
    if any(tok in upper.replace("-", " ").split() for tok in FORBIDDEN_TOKENS) or "CC-BY-NC" in upper or "BY-NC" in upper:
        return ("FCHEM-RUNG-LICENCE", f"disallowed licence '{lic}' (NC/ND/copyleft/ASL/proprietary)")
    if lic not in allowed_spdx and lic not in {"CC-BY-4.0"}:
        return ("FCHEM-RUNG-LICENCE", f"licence '{lic}' is absent from registries/licences.toml allowed_spdx")
    if not conservative:
        return ("FCHEM-RUNG-CONSERVATIVE-REQUIRED", "direct non-conservative force head violates energy conservation")
    for g in record.get("grant", []):
        if g.get("purpose") == "Compute":
            if not g.get("allowed"):
                return ("FCHEM-DATA-RIGHTS-PURPOSE", "Compute grant denied")
            if requested_scope == "Commercial" and g.get("scope") == "NonCommercialOnly":
                return ("FCHEM-DATA-RIGHTS-PURPOSE", "Compute restricted to NonCommercialOnly")
            return None
    return ("FCHEM-DATA-RIGHTS-PURPOSE", "no Compute grant present")


def main():
    with open(LIC_TOML, "rb") as fh:
        lic_reg = tomllib.load(fh)
    allowed_spdx = set(lic_reg["allowed_spdx"])

    with open(LIC_MAP, "rb") as fh:
        lmap = tomllib.load(fh)
    assert lmap["default_tier"] == "T-QUARANTINE", "licence-map must default fail-closed to T-QUARANTINE"

    with open(DRAFT_TOML, "rb") as fh:
        draft = tomllib.load(fh)
    assert draft["schema"] == "fchem.rights-record.v1"
    assert draft["basis_primary"] == "MIT"
    assert "PENDING_SECOND_CURATOR" in draft["signed_by"][1]
    err = evaluate_mlip_rights(draft, allowed_spdx, conservative=True, requested_scope="Commercial")
    assert err is None, f"selected MIT conservative candidate rejected unexpectedly: {err}"

    # Verify out-of-git safetensors header & exact SHA-256 (if cached locally)
    assert os.path.isfile(WEIGHTS_PATH), f"expected out-of-git weights at {WEIGHTS_PATH}"
    size = os.path.getsize(WEIGHTS_PATH)
    assert size == draft["out_of_git_size_bytes"] == 8826784
    h = hashlib.sha256()
    with open(WEIGHTS_PATH, "rb") as fh:
        hdr_len = struct.unpack("<Q", fh.read(8))[0]
        hdr = json.loads(fh.read(hdr_len).decode("utf-8"))
        fh.seek(0)
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    assert h.hexdigest() == draft["out_of_git_sha256"], "SHA-256 mismatch on ensemble_0.safetensors"
    tensors = [k for k in hdr.keys() if k != "__metadata__"]
    print(f"SAFETENSORS OK: {size} B, {len(tensors)} tensors, sha256={h.hexdigest()[:16]}...")

    # Confirm zero weight files tracked by git
    tracked = subprocess.check_output(["git", "-C", REPO, "ls-files"], text=True).splitlines()
    bad_tracked = [p for p in tracked if p.endswith((".safetensors", ".pt", ".pth", ".ckpt", ".model", ".onnx"))]
    assert not bad_tracked, f"weight binaries tracked in git: {bad_tracked}"
    untracked_cache = subprocess.check_output(["git", "-C", REPO, "status", "-s", "cache/"], text=True).strip()
    assert not untracked_cache, f"cache/ not gitignored: {untracked_cache}"

    # Planted negatives (constructed in-memory so zero forbidden files exist in git)
    neg_nc = tomllib.loads(
        'basis_primary = "CC-BY-NC-4.0"\n'
        '[[grant]]\npurpose = "Compute"\nallowed = true\nscope = "NonCommercialOnly"\n'
    )
    e1 = evaluate_mlip_rights(neg_nc, allowed_spdx, conservative=True, requested_scope="Commercial")
    assert e1 is not None and e1[0] == "FCHEM-RUNG-LICENCE", f"neg_nc failed: {e1}"

    neg_scope = tomllib.loads(
        'basis_primary = "MIT"\n'
        '[[grant]]\npurpose = "Compute"\nallowed = true\nscope = "NonCommercialOnly"\n'
    )
    e2 = evaluate_mlip_rights(neg_scope, allowed_spdx, conservative=True, requested_scope="Commercial")
    assert e2 is not None and e2[0] == "FCHEM-DATA-RIGHTS-PURPOSE", f"neg_scope failed: {e2}"

    neg_asl = {"basis_primary": "ASL", "grant": [{"purpose": "Compute", "allowed": True, "scope": "AnyUse"}]}
    e3 = evaluate_mlip_rights(neg_asl, allowed_spdx, conservative=True)
    assert e3 is not None and e3[0] == "FCHEM-RUNG-LICENCE", f"neg_asl failed: {e3}"

    neg_null = {"basis_primary": "", "grant": [{"purpose": "Compute", "allowed": True, "scope": "AnyUse"}]}
    e4 = evaluate_mlip_rights(neg_null, allowed_spdx, conservative=True)
    assert e4 is not None and e4[0] == "FCHEM-RUNG-LICENCE", f"neg_null failed: {e4}"

    neg_lbnl = {"basis_primary": "BSD-3-Clause-LBNL", "grant": [{"purpose": "Compute", "allowed": True, "scope": "AnyUse"}]}
    e5 = evaluate_mlip_rights(neg_lbnl, allowed_spdx, conservative=True)
    assert e5 is not None and e5[0] == "FCHEM-RUNG-LICENCE", f"neg_lbnl failed: {e5}"

    e6 = evaluate_mlip_rights(draft, allowed_spdx, conservative=False)
    assert e6 is not None and e6[0] == "FCHEM-RUNG-CONSERVATIVE-REQUIRED", f"neg_direct failed: {e6}"

    print("PASS FW-55.01 audit: 1/1 MIT conservative safetensors pin verified, 0 weights in git, 6/6 planted negatives rejected")


if __name__ == "__main__":
    main()
