#!/usr/bin/env python3
"""Validate R004 offline quantum oracle JSON fixtures and frozen packs (FW-54.01 / FW-54.11).

Enforces §18.1 / ADR-125 / G-VV-CGO-01 / check-corpus-licenses check 7:
  - Single-entry `fchem.r004.oracle_fixture.v1`: only `pyscf` (Apache-2.0) and `psi4` (BSD-3-Clause).
  - Multi-entry `fchem.r004.oracle_pack.v1`: `pyscf` (Apache-2.0), `psi4` (BSD-3-Clause), or
    `mpmath` (BSD-3-Clause, permitted strictly for analytic `boys_ref` packs).
  - `orca`, `xtb`, `dftb+`, `dftd3`, `gaussian`, `qchem`, `molpro`, `turbomole` are hard-rejected
    with `FCHEM-RUNG-LICENCE`.
  - Missing `convention_vector`, `cart_or_sph`, `tool_version`, or `input_blake3` are rejected
    with `FCHEM-RUNG-ORACLE-META`.
  - `--verify-all` validates all 5 packs under `tests/oracles/`, checks `MANIFEST.toml` BLAKE3
    digests & `<= 5 MB` cap, checks mathematical self-consistency (Boys identities, `S_uu == 1.0`,
    `||sum g_A|| < 1e-8`, CODATA atomic tables, Brauman SN2 wells, isolated atoms), and checks
    that `probes/r004-abinitio/src/` never imports `tests/oracles/`.
"""
from __future__ import annotations

import copy
import json
import math
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ALLOWED_TOOLS = {"pyscf": "Apache-2.0", "psi4": "BSD-3-Clause"}
ALLOWED_ANALYTIC_TOOLS = {"mpmath": "BSD-3-Clause"}
BANNED_TOOLS = {"orca", "xtb", "dftb+", "dftd3", "gaussian", "qchem", "molpro", "turbomole"}
B3_RE = re.compile(r"^b3:[0-9a-f]{64}$")
SYM_RE = re.compile(r"^[A-Z][a-z]?$")
ORACLE_DIR = Path(__file__).resolve().parent
PROBE_ROOT = ORACLE_DIR.parents[1]
SCHEMA_PATH = ORACLE_DIR / "oracle_fixture_v1.schema.json"
MAX_TOTAL_BYTES = 5 * 1024 * 1024
RUNTIME_IMPORT_RE = re.compile(r"tests[/\\]oracles|boys_ref\.json|integrals_ref\.json|scf_dft_ref\.json|grad_freq_ref\.json|ts_thermo_ref\.json")


def check_all_finite(val, path: str = "$"):
    if isinstance(val, bool) or val is None or isinstance(val, str):
        return None
    if isinstance(val, (int, float)):
        if not math.isfinite(val):
            return ("FCHEM-RUNG-ORACLE-META", f"non-finite number {val!r} at {path}")
        return None
    if isinstance(val, list):
        for i, item in enumerate(val):
            err = check_all_finite(item, f"{path}[{i}]")
            if err is not None:
                return err
        return None
    if isinstance(val, dict):
        for k, item in val.items():
            err = check_all_finite(item, f"{path}.{k}")
            if err is not None:
                return err
        return None
    return ("FCHEM-RUNG-ORACLE-META", f"unsupported JSON type at {path}")


def validate_fixture(obj):
    if not isinstance(obj, dict):
        return ("FCHEM-RUNG-ORACLE-META", "fixture root must be a JSON object")
    if obj.get("schema") != "fchem.r004.oracle_fixture.v1":
        return ("FCHEM-RUNG-ORACLE-META", "invalid or missing schema const")
    if obj.get("epistemic_role") != "offline_dev_oracle_only":
        return ("FCHEM-RUNG-ORACLE-META", "epistemic_role must be offline_dev_oracle_only")
    tool = obj.get("tool")
    if not isinstance(tool, str) or tool.lower() not in ALLOWED_TOOLS or tool != tool.lower():
        return ("FCHEM-RUNG-LICENCE", f"forbidden or invalid oracle tool: {tool!r}")
    if obj.get("tool_license") != ALLOWED_TOOLS[tool]:
        return ("FCHEM-RUNG-LICENCE", f"tool {tool} requires SPDX {ALLOWED_TOOLS[tool]}")
    for req_str in ("tool_version", "basis", "method"):
        v = obj.get(req_str)
        if not isinstance(v, str) or not v.strip():
            return ("FCHEM-RUNG-ORACLE-META", f"missing non-empty {req_str}")
    if not isinstance(obj.get("charge"), int) or isinstance(obj.get("charge"), bool):
        return ("FCHEM-RUNG-ORACLE-META", "charge must be an integer")
    spin = obj.get("spin_2s")
    if not isinstance(spin, int) or isinstance(spin, bool) or spin < 0:
        return ("FCHEM-RUNG-ORACLE-META", "spin_2s must be an integer >= 0")
    geom = obj.get("geometry_bohr")
    if not isinstance(geom, list) or not geom:
        return ("FCHEM-RUNG-ORACLE-META", "geometry_bohr must be a non-empty list")
    for atom in geom:
        if not isinstance(atom, dict) or not SYM_RE.match(str(atom.get("symbol", ""))):
            return ("FCHEM-RUNG-ORACLE-META", f"invalid atom symbol in {atom!r}")
        xyz = atom.get("xyz_bohr")
        if (
            not isinstance(xyz, list)
            or len(xyz) != 3
            or not all(isinstance(c, (int, float)) and not isinstance(c, bool) and math.isfinite(c) for c in xyz)
        ):
            return ("FCHEM-RUNG-ORACLE-META", f"invalid xyz_bohr in {atom!r}")
    conv = obj.get("convention_vector")
    if not isinstance(conv, dict):
        return ("FCHEM-RUNG-ORACLE-META", "missing mandatory convention_vector")
    if conv.get("cart_or_sph") not in ("cart", "sph"):
        return ("FCHEM-RUNG-ORACLE-META", "convention_vector.cart_or_sph must be 'cart' or 'sph'")
    if "grid_level" not in conv or (conv["grid_level"] is not None and not isinstance(conv["grid_level"], str)):
        return ("FCHEM-RUNG-ORACLE-META", "convention_vector.grid_level must be string or null")
    tol = conv.get("scf_conv_tol_eh")
    if not isinstance(tol, (int, float)) or isinstance(tol, bool) or not math.isfinite(tol) or tol <= 0 or tol > 1e-4:
        return ("FCHEM-RUNG-ORACLE-META", "invalid convention_vector.scf_conv_tol_eh")
    if not isinstance(conv.get("integral_order"), str) or not conv["integral_order"].strip():
        return ("FCHEM-RUNG-ORACLE-META", "missing convention_vector.integral_order")
    if not isinstance(obj.get("input_blake3"), str) or not B3_RE.match(obj["input_blake3"]):
        return ("FCHEM-RUNG-ORACLE-META", "input_blake3 must match ^b3:[0-9a-f]{64}$")
    refs = obj.get("reference_values")
    if not isinstance(refs, dict) or not refs:
        return ("FCHEM-RUNG-ORACLE-META", "reference_values must be a non-empty object")
    return check_all_finite(refs, "$.reference_values")


def validate_pack(obj):
    if not isinstance(obj, dict):
        return ("FCHEM-RUNG-ORACLE-META", "pack root must be a JSON object")
    if obj.get("schema") != "fchem.r004.oracle_pack.v1":
        return ("FCHEM-RUNG-ORACLE-META", "invalid or missing pack schema const")
    if obj.get("epistemic_role") != "offline_dev_oracle_only":
        return ("FCHEM-RUNG-ORACLE-META", "epistemic_role must be offline_dev_oracle_only")
    kind = obj.get("pack_kind")
    tool = obj.get("tool")
    allowed = dict(ALLOWED_TOOLS)
    if kind == "boys_ref":
        allowed.update(ALLOWED_ANALYTIC_TOOLS)
    if not isinstance(tool, str) or tool.lower() in BANNED_TOOLS or tool not in allowed:
        return ("FCHEM-RUNG-LICENCE", f"forbidden or invalid pack oracle tool: {tool!r}")
    if obj.get("tool_license") != allowed[tool]:
        return ("FCHEM-RUNG-LICENCE", f"tool {tool} requires SPDX {allowed[tool]}")
    for req_str in ("tool_version", "basis", "cart_or_sph", "grid_spec", "pbe_mu_convention", "generator_script"):
        v = obj.get(req_str)
        if not isinstance(v, str) or not v.strip():
            return ("FCHEM-RUNG-ORACLE-META", f"missing non-empty {req_str}")
    for hkey in ("input_blake3", "generator_blake3"):
        hv = obj.get(hkey)
        if not isinstance(hv, str) or not B3_RE.match(hv):
            return ("FCHEM-RUNG-ORACLE-META", f"{hkey} must match ^b3:[0-9a-f]{{64}}$")
    conv = obj.get("convention_vector")
    if not isinstance(conv, dict) or not conv or "cart_or_sph" not in conv:
        return ("FCHEM-RUNG-ORACLE-META", "missing convention_vector or cart_or_sph")
    err = check_all_finite(obj)
    if err is not None:
        return err

    if kind == "boys_ref":
        ts = obj.get("t_points")
        vals = obj.get("values")
        if not isinstance(ts, list) or len(ts) != 500 or not isinstance(vals, list) or len(vals) != 500:
            return ("FCHEM-RUNG-ORACLE-META", "boys_ref must contain 500 points")
        if obj.get("m_max") != 20:
            return ("FCHEM-RUNG-ORACLE-META", "boys_ref must have m_max == 20")
        for i, (t, row) in enumerate(zip(ts, vals)):
            if len(row) != 21:
                return ("FCHEM-RUNG-ORACLE-META", f"boys_ref row {i} must have 21 values")
            if t == 0.0:
                for m, v in enumerate(row):
                    if abs(v - 1.0 / (2 * m + 1)) > 1e-15:
                        return ("FCHEM-RUNG-ORACLE-META", f"F_{m}(0) != 1/(2m+1)")
            for m in range(21):
                if row[m] <= 0.0:
                    return ("FCHEM-RUNG-ORACLE-META", f"F_{m}({t}) <= 0")
                if m > 0 and not (row[m] < row[m - 1]):
                    return ("FCHEM-RUNG-ORACLE-META", f"non-monotonic Boys at t={t}, m={m}")
    elif kind == "integrals_ref":
        entries = obj.get("entries")
        if not isinstance(entries, list) or len(entries) < 6:
            return ("FCHEM-RUNG-ORACLE-META", "integrals_ref needs >= 6 system entries")
        for e in entries:
            e_err = validate_fixture(e)
            if e_err is not None:
                return e_err
            s_diag = e["reference_values"].get("s_diag", [])
            if not s_diag or any(abs(x - 1.0) > 1e-13 for x in s_diag):
                return ("FCHEM-RUNG-ORACLE-META", f"{e.get('id')}: diagonal S_uu != 1.0")
    elif kind == "scf_dft_ref":
        entries = obj.get("entries")
        if not isinstance(entries, list) or not entries:
            return ("FCHEM-RUNG-ORACLE-META", "scf_dft_ref missing entries")
        species_seen = set()
        for e in entries:
            e_err = validate_fixture(e)
            if e_err is not None:
                return e_err
            rv = e["reference_values"]
            if rv.get("converged") is not True or rv.get("partition_residual_eh", 1.0) > 1e-8:
                return ("FCHEM-RUNG-ORACLE-META", f"{e.get('id')}: unconverged or partition residual > 1e-8")
            species_seen.add(e.get("species"))
        for req_atom in ("H(2S)", "C(3P)", "N(4S)", "O(3P)", "F(2P)", "Cl(2P)"):
            if req_atom not in species_seen:
                return ("FCHEM-RUNG-ORACLE-META", f"scf_dft_ref missing isolated atom {req_atom}")
    elif kind == "grad_freq_ref":
        entries = obj.get("entries")
        if not isinstance(entries, list) or len(entries) < 10:
            return ("FCHEM-RUNG-ORACLE-META", "grad_freq_ref missing entries")
        for e in entries:
            e_err = validate_fixture(e)
            if e_err is not None:
                return e_err
            g = e["reference_values"]["gradient_eh_per_bohr"]
            sx = sum(r[0] for r in g)
            sy = sum(r[1] for r in g)
            sz = sum(r[2] for r in g)
            tnorm = math.sqrt(sx * sx + sy * sy + sz * sz)
            if tnorm >= 1e-8:
                return ("FCHEM-RUNG-ORACLE-META", f"{e.get('id')}: ||sum g_A|| = {tnorm:.3e} >= 1e-8")
        d3 = obj.get("d3bj_water_dimer", {}).get("reference_values", {})
        if not d3 or d3.get("analytic_vs_fd_max_abs_err_eh_per_bohr", 1.0) >= 1e-8:
            return ("FCHEM-RUNG-ORACLE-META", "grad_freq_ref missing valid D3(BJ) water dimer reference")
        if d3.get("translational_sum_norm_eh_per_bohr", 1.0) >= 1e-12:
            return ("FCHEM-RUNG-ORACLE-META", "D3(BJ) water dimer gradient violates translational invariance")
    elif kind == "ts_thermo_ref":
        codata = obj.get("codata_atomic_references", {})
        dhf = codata.get("atomic_dhf_0k_kj_mol", {})
        hth = codata.get("elemental_thermal_h298_minus_h0_kj_mol", {})
        for el in ("H", "C", "N", "O", "F", "P", "S", "Cl"):
            if el not in dhf or el not in hth:
                return ("FCHEM-RUNG-ORACLE-META", f"ts_thermo_ref missing CODATA entry for {el}")
        rxns = {r["id"]: r for r in obj.get("reactions", [])}
        for rid in ("h2_plus_f", "sn2_f_ch3cl", "hcn_isom", "hcooh_dehydration", "hcooh_dehydrogenation", "rwgs"):
            if rid not in rxns:
                return ("FCHEM-RUNG-ORACLE-META", f"ts_thermo_ref missing reaction {rid}")
        bw = rxns["sn2_f_ch3cl"].get("brauman_double_well")
        if not isinstance(bw, dict):
            return ("FCHEM-RUNG-ORACLE-META", "sn2_f_ch3cl missing Brauman ion-dipole complexes")
        if not (bw.get("rc_r_fc_bohr", 0) > bw.get("ts_r_fc_bohr", 0) > bw.get("pc_r_fc_bohr", 0)):
            return ("FCHEM-RUNG-ORACLE-META", f"Brauman R(F-C) ordering violated: {bw}")
        if not (bw.get("rc_r_ccl_bohr", 0) < bw.get("ts_r_ccl_bohr", 0) < bw.get("pc_r_ccl_bohr", 0)):
            return ("FCHEM-RUNG-ORACLE-META", f"Brauman R(C-Cl) ordering violated: {bw}")
        if not (bw.get("central_barrier_ts_minus_rc_pbe0_kj_mol", -1) > 0.0):
            return ("FCHEM-RUNG-ORACLE-META", "Brauman PBE0 central barrier must be strictly positive")
    else:
        return ("FCHEM-RUNG-ORACLE-META", f"unknown pack_kind {kind!r}")

    if obj.get("tool") == "pyscf":
        mu = obj.get("pbe_mu_value")
        if not isinstance(mu, (int, float)) or not (0.219 < mu < 0.220):
            return ("FCHEM-RUNG-ORACLE-META", f"missing or out-of-range pbe_mu_value: {mu!r}")
    return None


def check_no_runtime_oracle_imports(src_dir: Path, extra_snippet: str | None = None):
    if extra_snippet is not None:
        if RUNTIME_IMPORT_RE.search(extra_snippet):
            return ("cgo-01/oracle-on-its-runtime-path", "planted runtime import of tests/oracles/ detected")
        return None
    for rs in sorted(src_dir.rglob("*.rs")):
        txt = rs.read_text(encoding="utf-8")
        if RUNTIME_IMPORT_RE.search(txt):
            return ("cgo-01/oracle-on-its-runtime-path", f"{rs} references offline oracle fixture path")
    return None


def blake3_file(path: Path) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", str(path)])
    return f"b3:{out.decode('ascii').strip()}"


def verify_all() -> int:
    manifest_path = ORACLE_DIR / "MANIFEST.toml"
    manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
    assert manifest["schema"] == "fchem.r004.oracle_manifest.v1"
    assert manifest["epistemic_role"] == "offline_dev_oracle_only"
    gen_path = PROBE_ROOT.parents[1] / manifest["generator_script"]
    actual_gen_b3 = blake3_file(gen_path)
    assert actual_gen_b3 == manifest["generator_blake3"], (
        f"generator BLAKE3 mismatch: {actual_gen_b3} vs {manifest['generator_blake3']}"
    )

    expected_files = {"boys_ref.json", "integrals_ref.json", "scf_dft_ref.json", "grad_freq_ref.json", "ts_thermo_ref.json"}
    seen_files = set()
    total_bytes = 0
    for row in manifest["fixture"]:
        fname = row["file"]
        seen_files.add(fname)
        fpath = ORACLE_DIR / fname
        size = fpath.stat().st_size
        total_bytes += size
        assert size == row["bytes"], f"{fname}: size {size} != {row['bytes']}"
        actual_b3 = blake3_file(fpath)
        assert actual_b3 == row["blake3"], f"{fname}: {actual_b3} != {row['blake3']}"
        data = json.loads(fpath.read_text(encoding="utf-8"))
        err = validate_pack(data)
        assert err is None, f"{fname} failed validation: {err}"
        assert data["generator_blake3"] == manifest["generator_blake3"], f"{fname}: stale generator_blake3"
        print(f"PASS {fname:22s} {size:8d} B  tool={data['tool']}:{data['tool_version']} ({data['tool_license']})  {actual_b3}")

    assert seen_files == expected_files, f"fixture set mismatch: {seen_files} != {expected_files}"
    assert total_bytes == manifest["total_fixture_bytes"]
    assert total_bytes <= MAX_TOTAL_BYTES, f"total {total_bytes} > {MAX_TOTAL_BYTES}"

    rt_err = check_no_runtime_oracle_imports(PROBE_ROOT / "src")
    assert rt_err is None, f"runtime import violation: {rt_err}"
    print(f"PASS runtime-isolation: probes/r004-abinitio/src/ has 0 oracle imports")
    print(f"PASS MANIFEST.toml ({blake3_file(manifest_path)}): 5/5 packs verified, total={total_bytes} B ({total_bytes/1024:.1f} KiB <= 5120 KiB)")
    return 0


def self_test():
    with open(SCHEMA_PATH, "r", encoding="utf-8") as fh:
        schema = json.load(fh)
    assert schema["$schema"].endswith("2020-12/schema")

    golden_pyscf = {
        "schema": "fchem.r004.oracle_fixture.v1",
        "epistemic_role": "offline_dev_oracle_only",
        "tool": "pyscf",
        "tool_version": "2.15.0",
        "tool_license": "Apache-2.0",
        "basis": "sto-3g",
        "method": "rhf",
        "charge": 0,
        "spin_2s": 0,
        "geometry_bohr": [
            {"symbol": "H", "xyz_bohr": [0.0, 0.0, 0.0]},
            {"symbol": "H", "xyz_bohr": [0.0, 0.0, 1.4]},
        ],
        "convention_vector": {
            "cart_or_sph": "cart",
            "grid_level": None,
            "scf_conv_tol_eh": 1e-12,
            "integral_order": "chemist_mulliken_ij_kl",
        },
        "input_blake3": "b3:" + "0" * 64,
        "reference_values": {"nuclear_repulsion_eh": 1.0 / 1.4},
    }
    golden_psi4 = copy.deepcopy(golden_pyscf)
    golden_psi4["tool"] = "psi4"
    golden_psi4["tool_version"] = "1.9.1"
    golden_psi4["tool_license"] = "BSD-3-Clause"
    golden_psi4["convention_vector"]["cart_or_sph"] = "sph"

    for name, g in (("pyscf", golden_pyscf), ("psi4", golden_psi4)):
        err = validate_fixture(g)
        assert err is None, f"golden {name} failed: {err}"

    negatives = []
    n_orca = copy.deepcopy(golden_pyscf)
    n_orca["tool"] = "orca"
    negatives.append(("orca", n_orca, "FCHEM-RUNG-LICENCE"))

    n_xtb = copy.deepcopy(golden_pyscf)
    n_xtb["tool"] = "xtb"
    negatives.append(("xtb", n_xtb, "FCHEM-RUNG-LICENCE"))

    n_lic = copy.deepcopy(golden_pyscf)
    n_lic["tool_license"] = "BSD-3-Clause"
    negatives.append(("wrong_license", n_lic, "FCHEM-RUNG-LICENCE"))

    n_ver = copy.deepcopy(golden_pyscf)
    n_ver["tool_version"] = ""
    negatives.append(("missing_tool_version", n_ver, "FCHEM-RUNG-ORACLE-META"))

    n_conv = copy.deepcopy(golden_pyscf)
    del n_conv["convention_vector"]
    negatives.append(("missing_convention_vector", n_conv, "FCHEM-RUNG-ORACLE-META"))

    n_cart = copy.deepcopy(golden_pyscf)
    n_cart["convention_vector"]["cart_or_sph"] = "ambiguous"
    negatives.append(("bad_cart_or_sph", n_cart, "FCHEM-RUNG-ORACLE-META"))

    n_hash = copy.deepcopy(golden_pyscf)
    n_hash["input_blake3"] = "sha256:abcd"
    negatives.append(("bad_blake3", n_hash, "FCHEM-RUNG-ORACLE-META"))

    for label, payload, want_code in negatives:
        err = validate_fixture(payload)
        assert err is not None and err[0] == want_code, f"negative {label}: got {err}, want {want_code}"

    # Planted negative: runtime import of tests/oracles/ from src/.
    rt_neg = check_no_runtime_oracle_imports(
        PROBE_ROOT / "src",
        extra_snippet='const BAD: &str = include_str!("../tests/oracles/scf_dft_ref.json");',
    )
    assert rt_neg is not None and rt_neg[0] == "cgo-01/oracle-on-its-runtime-path"

    # Planted negative: non-finite float in pack.
    n_nan = copy.deepcopy(golden_pyscf)
    n_nan["reference_values"]["total_energy_eh"] = float("nan")
    assert validate_fixture(n_nan)[0] == "FCHEM-RUNG-ORACLE-META"

    print(
        f"PASS oracle fixture validator: 2/2 golden accepted, {len(negatives) + 2}/{len(negatives) + 2} planted negatives rejected"
    )


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        self_test()
    elif len(sys.argv) == 2 and sys.argv[1] == "--verify-all":
        self_test()
        sys.exit(verify_all())
    elif len(sys.argv) >= 2:
        failed = 0
        for p in sys.argv[1:]:
            with open(p, "r", encoding="utf-8") as fh:
                data = json.load(fh)
            err = validate_pack(data) if data.get("schema") == "fchem.r004.oracle_pack.v1" else validate_fixture(data)
            if err is not None:
                print(f"FAIL {p}: {err[0]}: {err[1]}", file=sys.stderr)
                failed += 1
            else:
                print(f"PASS {p}")
        sys.exit(1 if failed else 0)
    else:
        print("usage: validate_oracle_fixture.py --self-test | --verify-all | <fixture.json>...", file=sys.stderr)
        sys.exit(2)
