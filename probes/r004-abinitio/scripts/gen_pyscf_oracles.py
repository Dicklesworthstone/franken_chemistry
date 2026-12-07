#!/usr/bin/env python3
"""Offline dev-only quantum chemistry oracle fixture generator for r004-abinitio (FW-54.11).

LICENCE & RUNTIME BOUNDARY (§4.2 NONGOAL-04, §18.1, ADR-125, G-VV-CGO-01):
  - Strictly OFFLINE dev/test-only generator. NEVER invoked by Rust at runtime or during `cargo test`.
  - Uses ONLY licence-clean open-source tools:
      * PySCF (Apache-2.0) — electronic-structure reference values.
      * mpmath (BSD-3-Clause) — 50-digit arbitrary-precision Boys function F_m(T).
  - ORCA, Gaussian, Q-Chem, Molpro, Turbomole, xtb, DFTB+, and LGPL dftd3 are STRICTLY FORBIDDEN.
  - Feeds PySCF our exact pinned BSD-3 MolSSI Basis Set Exchange (BSE) JSON files from
    `probes/r004-abinitio/data/basis/` so zero basis-table drift can occur.
  - All generated JSON fixtures carry `epistemic_role = "offline_dev_oracle_only"` and MUST NEVER
    enter `data/chemdb/` (NL-01, NL-05).

Invocation (isolated ephemeral wheel environment, zero files written to repo root):
  uv run --no-project --python 3.12 --no-build --with mpmath --with pyscf \\
      python3 probes/r004-abinitio/scripts/gen_pyscf_oracles.py
"""
from __future__ import annotations

import json
import math
import os
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

import mpmath
import numpy as np
import pyscf
import scipy
from pyscf import dft, gto, hessian, scf
from scipy.optimize import minimize

ROOT = Path(__file__).resolve().parents[1]
BASIS_DIR = ROOT / "data" / "basis"
ORACLE_DIR = ROOT / "tests" / "oracles"
SCRIPT_PATH = Path(__file__).resolve()

# Exact 2019 SI + CODATA 2022 constants (matching probes/r004-abinitio/src/units.rs).
NA = 6.02214076e23
KB = 1.380649e-23
H_PLANCK = 6.62607015e-34
C_LIGHT = 299792458.0
R_GAS = KB * NA
BOHR_TO_M = 5.29177210544e-11
BOHR_TO_ANG = 0.529177210544
ANG_TO_BOHR = 1.0 / BOHR_TO_ANG
HARTREE_TO_J = 4.3597447222060e-18
AMU_TO_KG = 1.66053906892e-27
HARTREE_TO_KJ_MOL = HARTREE_TO_J * NA / 1000.0
HARTREE_TO_CM_INV = HARTREE_TO_J / (100.0 * H_PLANCK * C_LIGHT)
AU_TO_DEBYE = 2.541746473194085  # e * a0 / (1e-21 / c) CODATA 2022

# Exact IUPAC / AME2020 most-abundant isotopic masses [Da = u] for harmonic frequency tests.
ISO_MASS_DA = {
    "H": 1.00782503223,
    "D": 2.01410177811,
    "He": 4.00260325413,
    "C": 12.0,
    "N": 14.00307400443,
    "O": 15.99491461957,
    "F": 18.99840316273,
    "Cl": 34.968852682,
}

BASIS_FILES = {
    "sto-3g": "sto-3g.json",
    "3-21g": "3-21g.json",
    "6-31g*": "6-31gs.json",
    "6-31+g*": "6-31pgs.json",
    "def2-svp": "def2-svp.json",
}

BASIS_CACHE: dict[str, tuple[dict[str, Any], str]] = {}


def blake3_bytes(data: bytes) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", "-"], input=data)
    digest = out.decode("ascii").strip()
    assert len(digest) == 64 and all(c in "0123456789abcdef" for c in digest)
    return f"b3:{digest}"


def blake3_file(path: Path) -> str:
    return blake3_bytes(path.read_bytes())


def canonical_json_bytes(obj: Any) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("utf-8")


def write_fixture(path: Path, obj: dict[str, Any]) -> tuple[int, str]:
    raw = (json.dumps(obj, indent=2, allow_nan=False) + "\n").encode("utf-8")
    path.write_bytes(raw)
    return len(raw), blake3_bytes(raw)


def load_bse_for_pyscf(basis_id: str, symbols: list[str]) -> tuple[dict[str, list[Any]], str]:
    if basis_id not in BASIS_CACHE:
        p = BASIS_DIR / BASIS_FILES[basis_id]
        raw = p.read_bytes()
        BASIS_CACHE[basis_id] = (json.loads(raw.decode("utf-8")), blake3_bytes(raw))
    doc, digest = BASIS_CACHE[basis_id]
    z_map = {"H": "1", "D": "1", "He": "2", "Li": "3", "Be": "4", "B": "5", "C": "6", "N": "7",
             "O": "8", "F": "9", "Ne": "10", "Na": "11", "Mg": "12", "Al": "13", "Si": "14",
             "P": "15", "S": "16", "Cl": "17", "Ar": "18"}
    out: dict[str, list[Any]] = {}
    for sym in sorted(set(symbols)):
        ev = doc["elements"][z_map[sym]]
        shells = []
        for sh in ev["electron_shells"]:
            exps = [float(x) for x in sh["exponents"]]
            ams = sh["angular_momentum"]
            coeffs = sh["coefficients"]
            for i, row in enumerate(coeffs):
                l_val = ams[i] if len(ams) > 1 else ams[0]
                shells.append([l_val] + [[exps[k], float(row[k])] for k in range(len(exps))])
        out[sym] = shells
    return out, digest


def make_mol(
    geom: list[tuple[str, list[float]]],
    basis_id: str,
    cart: bool,
    charge: int = 0,
    spin: int = 0,
) -> tuple[gto.Mole, str]:
    # Map 'D' to 'H' for electronic structure (same nuclear charge Z=1).
    elems = [("H" if s == "D" else s) for s, _ in geom]
    basis_dict, basis_b3 = load_bse_for_pyscf(basis_id, elems)
    atom_spec = [(elems[i], tuple(float(c) for c in geom[i][1])) for i in range(len(geom))]
    mol = gto.M(
        atom=atom_spec,
        unit="Bohr",
        basis=basis_dict,
        cart=cart,
        charge=charge,
        spin=spin,
        verbose=0,
    )
    return mol, basis_b3


def geom_json(geom: list[tuple[str, list[float]]]) -> list[dict[str, Any]]:
    return [{"symbol": s, "xyz_bohr": [float(c) for c in xyz]} for s, xyz in geom]


def measure_libxc_pbe_mu() -> tuple[float, str]:
    """Measure PySCF libxc's exact GGA_X_PBE mu constant to 16 significant digits."""
    rho = 1.0
    kf = (3.0 * math.pi**2 * rho) ** (1.0 / 3.0)
    kappa = 0.804
    # Use s = 0.5 so Fx - 1 ~ 0.051 (zero cancellation in IEEE-754 f64).
    s = 0.5
    grad = 2.0 * kf * rho * s
    exc_pbe = float(dft.libxc.eval_xc("GGA_X_PBE,", np.array([[rho], [grad], [0.0], [0.0]]))[0][0])
    exc_lda = float(dft.libxc.eval_xc("LDA_X,", np.array([rho]))[0][0])
    fx = exc_pbe / exc_lda
    mu = kappa * (kappa / (1.0 + kappa - fx) - 1.0) / (s**2)
    libxc_ver = getattr(dft.libxc, "__version__", "bundled")
    return float(mu), str(libxc_ver)


def build_boys_ref(gen_b3: str) -> dict[str, Any]:
    """500-point mpmath 50-digit Boys function F_m(T) for m = 0..=20, T in [0, 1e5]."""
    t0 = time.perf_counter()
    mpmath.mp.dps = 50
    m_max = 20
    seam = [
        0.0,
        1e-12, 1e-9, 1e-6, 1e-3, 0.5, 1.0, 10.0, 25.0,
        29.999, 30.0 - 1e-12, 30.0, 30.0 + 1e-12, 30.001,
        34.9, 34.999, 35.0 - 1e-12, 35.0, 35.0 + 1e-12, 35.001, 35.1,
        39.999, 40.0, 40.001,
        38.0, 61.0, 84.0,
        744.0, 746.0, 1e5,
    ]
    n_log = 500 - len(seam)
    log_pts = [10.0 ** (-12.0 + 17.0 * i / (n_log - 1)) for i in range(n_log)]
    ts = sorted(seam + log_pts)
    assert len(ts) == 500

    values: list[list[float]] = []
    for t_val in ts:
        if t_val == 0.0:
            row = [float(mpmath.mpf(1) / mpmath.mpf(2 * m + 1)) for m in range(m_max + 1)]
        else:
            tm = mpmath.mpf(repr(t_val))
            # Exact F_m(T) = 0.5 * T^(-m - 0.5) * gamma(m + 0.5, 0, T) in 50-digit arithmetic.
            row = []
            for m in range(m_max + 1):
                a = mpmath.mpf(m) + mpmath.mpf("0.5")
                if tm > 200:
                    val = mpmath.mpf("0.5") * mpmath.power(tm, -a) * (mpmath.gamma(a) - mpmath.gammainc(a, tm))
                else:
                    val = mpmath.mpf("0.5") * mpmath.power(tm, -a) * mpmath.gammainc(a, 0, tm)
                fval = float(val)
                assert math.isfinite(fval) and fval > 0.0
                row.append(fval)
        # Verify strict monotonicity in m.
        for m in range(1, m_max + 1):
            assert row[m] < row[m - 1], f"monotonicity failed at t={t_val}, m={m}"
        values.append(row)

    payload_in = {"m_max": m_max, "mp_dps": 50, "t_points": ts}
    dt = time.perf_counter() - t0
    print(f"[gen] boys_ref.json: {len(ts)} x {m_max+1} computed in {dt:.2f}s")
    return {
        "schema": "fchem.r004.oracle_pack.v1",
        "pack_kind": "boys_ref",
        "epistemic_role": "offline_dev_oracle_only",
        "tool": "mpmath",
        "tool_version": mpmath.__version__,
        "tool_license": "BSD-3-Clause",
        "basis": "analytic_basis_independent",
        "cart_or_sph": "n/a",
        "grid_spec": "500-point log-spaced [0, 1e-12..1e5] + seam cluster [30, 35, 40, 84, 745]",
        "pbe_mu_convention": "n/a",
        "pbe_mu_value": None,
        "convention_vector": {
            "cart_or_sph": "n/a",
            "mp_decimal_digits": 50,
            "formula": "F_m(T) = 0.5 * T^(-(m+1/2)) * gammainc(m+1/2, 0, T)",
            "m_range": [0, m_max],
            "n_points": len(ts),
        },
        "generator_script": "probes/r004-abinitio/scripts/gen_pyscf_oracles.py",
        "generator_blake3": gen_b3,
        "input_blake3": blake3_bytes(canonical_json_bytes(payload_in)),
        "m_max": m_max,
        "t_points": ts,
        "values": values,
    }


def unit_norm_scale(mol: gto.Mole) -> np.ndarray:
    """Return diagonal scale vector d so that diag(D S D) == 1.0 identically.

    For `cart=False` (sph) or s/p shells, d == 1.0. For PySCF `cart=True` with d shells,
    libcint scales d_xy, d_xz, d_yz by 1/sqrt(3) relative to d_xx; `d = 1 / sqrt(diag(S))`
    restores unit-normalized Cartesian basis functions `<chi_mu | chi_mu> == 1.0` matching
    `probes/r004-abinitio/src/basis.rs`.
    """
    s_raw = mol.intor("int1e_ovlp")
    diag = np.diag(s_raw)
    assert np.all(diag > 0.0)
    return 1.0 / np.sqrt(diag)


def sample_unique_eris(eri_4d: np.ndarray, max_entries: int | None) -> tuple[list[list[Any]], dict[str, Any]]:
    """Extract canonical chemist's notation (i j | k l) with i>=j, k>=l, pair(i,j)>=pair(k,l)."""
    n = eri_4d.shape[0]
    entries = []
    frob_sq = 0.0
    max_abs = 0.0
    n_unique = 0
    for i in range(n):
        for j in range(i + 1):
            ij = i * (i + 1) // 2 + j
            for k in range(i + 1):
                l_end = (j + 1) if k == i else (k + 1)
                for l_idx in range(l_end):
                    val = float(eri_4d[i, j, k, l_idx])
                    n_unique += 1
                    frob_sq += val * val
                    av = abs(val)
                    if av > max_abs:
                        max_abs = av
                    if max_entries is None:
                        if av > 1e-16:
                            entries.append([i, j, k, l_idx, val])
    if max_entries is not None:
        # Deterministic union: top half by |val| + evenly strided indices across unique quadruples.
        flat_idx = []
        stride = max(1, n_unique // (max_entries // 2))
        counter = 0
        cands = []
        for i in range(n):
            for j in range(i + 1):
                for k in range(i + 1):
                    l_end = (j + 1) if k == i else (k + 1)
                    for l_idx in range(l_end):
                        val = float(eri_4d[i, j, k, l_idx])
                        if counter % stride == 0:
                            flat_idx.append((i, j, k, l_idx, val))
                        if abs(val) > 1e-8:
                            cands.append((abs(val), i, j, k, l_idx, val))
                        counter += 1
        cands.sort(key=lambda x: (-x[0], x[1], x[2], x[3], x[4]))
        seen: set[tuple[int, int, int, int]] = set()
        for _, i, j, k, l_idx, val in cands[: max_entries // 2]:
            key = (i, j, k, l_idx)
            if key not in seen:
                seen.add(key)
                entries.append([i, j, k, l_idx, val])
        for i, j, k, l_idx, val in flat_idx:
            if len(entries) >= max_entries:
                break
            key = (i, j, k, l_idx)
            if key not in seen:
                seen.add(key)
                entries.append([i, j, k, l_idx, val])
        entries.sort(key=lambda r: (r[0], r[1], r[2], r[3]))

    # Canonical rounded-bit checksum over the full 4D tensor (quantized at 1e-12 for stability).
    q = np.round(eri_4d, 12).astype("<f8")
    q[q == 0.0] = 0.0
    summary = {
        "n_ao": n,
        "n_unique_8fold": n_unique,
        "n_stored": len(entries),
        "is_full": max_entries is None,
        "unique_frobenius_norm": float(math.sqrt(frob_sq)),
        "full_frobenius_norm": float(np.linalg.norm(eri_4d)),
        "max_abs": float(max_abs),
        "trace_coulomb_ii_jj": float(np.sum(np.diagonal(np.diagonal(eri_4d, axis1=0, axis2=1), axis1=0, axis2=1))),
        "quantized_1e12_blake3": blake3_bytes(q.tobytes()),
    }
    return entries, summary


def build_integrals_ref(gen_b3: str, pbe_mu: float, libxc_ver: str) -> dict[str, Any]:
    t0 = time.perf_counter()
    h2o_geom = [
        ("O", [0.0, 0.0, 0.0]),
        ("H", [0.0, 1.43042809, 1.10715266]),
        ("H", [0.0, -1.43042809, 1.10715266]),
    ]
    cases_spec = [
        ("h2_sto3g_cart", "H2", [("H", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.4])], "sto-3g", True, 0, 0, True, None),
        ("heh_plus_sto3g_cart", "HeH+", [("He", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.4632])], "sto-3g", True, 1, 0, True, None),
        ("h2o_sto3g_cart", "H2O", h2o_geom, "sto-3g", True, 0, 0, True, None),
        ("h2o_631gs_cart", "H2O", h2o_geom, "6-31g*", True, 0, 0, True, 200),
        ("h2o_def2svp_sph", "H2O", h2o_geom, "def2-svp", False, 0, 0, True, 200),
        ("f_minus_631pgs_cart", "F-", [("F", [0.0, 0.0, 0.0])], "6-31+g*", True, -1, 0, True, 160),
        (
            "ch3cl_def2svp_sph",
            "CH3Cl",
            [
                ("C", [0.0, 0.0, -2.14]),
                ("Cl", [0.0, 0.0, 1.23]),
                ("H", [1.94, 0.0, -2.79]),
                ("H", [-0.97, 1.68008928, -2.79]),
                ("H", [-0.97, -1.68008928, -2.79]),
            ],
            "def2-svp",
            False,
            0,
            0,
            False,
            128,
        ),
    ]

    entries = []
    for cid, label, geom, basis_id, cart, charge, spin, store_full_1e, max_eri in cases_spec:
        mol, basis_b3 = make_mol(geom, basis_id, cart=cart, charge=charge, spin=spin)
        d = unit_norm_scale(mol)
        dm = np.outer(d, d)
        s = mol.intor("int1e_ovlp") * dm
        t_mat = mol.intor("int1e_kin") * dm
        v_mat = mol.intor("int1e_nuc") * dm
        with mol.with_common_orig((0.0, 0.0, 0.0)):
            r_mat = mol.intor("int1e_r") * dm[None, :, :]
        # Enforce & verify diagonal S_uu == 1.0 to < 1e-14.
        max_diag_err = float(np.max(np.abs(np.diag(s) - 1.0)))
        assert max_diag_err < 1e-14, f"{cid}: diag(S) err {max_diag_err}"
        eri_raw = mol.intor("int2e", aosym="s1")
        eri = np.einsum("ijkl,i,j,k,l->ijkl", eri_raw, d, d, d, d, optimize=True)
        eri_list, eri_summary = sample_unique_eris(eri, max_eri)

        one_e: dict[str, Any] = {
            "n_ao": int(mol.nao),
            "ao_labels": list(mol.ao_labels()),
            "nuclear_repulsion_eh": float(mol.energy_nuc()),
            "cart_norm_scale_vs_libcint": [float(x) for x in d],
            "s_diag": [float(x) for x in np.diag(s)],
            "s_frobenius_norm": float(np.linalg.norm(s)),
            "t_frobenius_norm": float(np.linalg.norm(t_mat)),
            "v_frobenius_norm": float(np.linalg.norm(v_mat)),
            "t_trace": float(np.trace(t_mat)),
            "v_trace": float(np.trace(v_mat)),
            "dipole_origin_bohr": [0.0, 0.0, 0.0],
        }
        if store_full_1e:
            one_e["overlap_s"] = s.tolist()
            one_e["kinetic_t"] = t_mat.tolist()
            one_e["nuclear_v"] = v_mat.tolist()
            one_e["core_h"] = (t_mat + v_mat).tolist()
            one_e["dipole_r_x"] = r_mat[0].tolist()
            one_e["dipole_r_y"] = r_mat[1].tolist()
            one_e["dipole_r_z"] = r_mat[2].tolist()
        else:
            # Compact deterministic sample for 47-AO CH3Cl.
            n = mol.nao
            pairs = []
            for i in range(0, n, 3):
                for j in range(0, i + 1, 3):
                    pairs.append([i, j, float(s[i, j]), float(t_mat[i, j]), float(v_mat[i, j]),
                                  float(r_mat[0, i, j]), float(r_mat[1, i, j]), float(r_mat[2, i, j])])
            one_e["sampled_1e_ij_s_t_v_rx_ry_rz"] = pairs

        in_obj = {"id": cid, "geom": geom, "basis": basis_id, "basis_blake3": basis_b3, "cart": cart, "charge": charge, "spin": spin}
        entries.append({
            "id": cid,
            "species": label,
            "schema": "fchem.r004.oracle_fixture.v1",
            "epistemic_role": "offline_dev_oracle_only",
            "tool": "pyscf",
            "tool_version": pyscf.__version__,
            "tool_license": "Apache-2.0",
            "basis": basis_id,
            "basis_blake3": basis_b3,
            "method": "ao_integrals_1e_2e",
            "charge": charge,
            "spin_2s": spin,
            "geometry_bohr": geom_json(geom),
            "convention_vector": {
                "cart_or_sph": "cart" if cart else "sph",
                "grid_level": None,
                "scf_conv_tol_eh": 1e-12,
                "integral_order": "chemist_mulliken_ij_kl",
                "ao_normalization": "unit_self_overlap_diag_S_eq_1",
                "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
                "pbe_mu_value": pbe_mu,
            },
            "input_blake3": blake3_bytes(canonical_json_bytes(in_obj)),
            "reference_values": one_e,
            "eri_summary": eri_summary,
            "eri_chemist_ijkl": eri_list,
        })

    dt = time.perf_counter() - t0
    print(f"[gen] integrals_ref.json: {len(entries)} systems computed in {dt:.2f}s")
    return {
        "schema": "fchem.r004.oracle_pack.v1",
        "pack_kind": "integrals_ref",
        "epistemic_role": "offline_dev_oracle_only",
        "tool": "pyscf",
        "tool_version": pyscf.__version__,
        "tool_license": "Apache-2.0",
        "basis": "multi(sto-3g,6-31g*,6-31+g*,def2-svp)",
        "cart_or_sph": "per_entry_explicit",
        "grid_spec": "none (analytic Gaussian integrals)",
        "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
        "pbe_mu_value": pbe_mu,
        "convention_vector": {
            "cart_or_sph": "per_entry_explicit",
            "integral_order": "chemist_mulliken_ij_kl",
            "ao_normalization": "unit_self_overlap_diag_S_eq_1",
            "basis_source": "pinned_bse_v1_bsd3_json",
        },
        "generator_script": "probes/r004-abinitio/scripts/gen_pyscf_oracles.py",
        "generator_blake3": gen_b3,
        "input_blake3": blake3_bytes(canonical_json_bytes([e["input_blake3"] for e in entries])),
        "entries": entries,
    }


def run_scf_entry(
    mol: gto.Mole,
    method: str,
    restricted: bool,
    grid_level: int = 4,
    conv_tol: float = 1e-11,
) -> dict[str, Any]:
    if method == "hf":
        mf = scf.RHF(mol) if restricted else scf.UHF(mol)
    else:
        xc_map = {
            "svwn5": "LDA_X,LDA_C_VWN",
            "pbe": "PBE,PBE",
            "pbe0": "PBE0",
        }
        mf = dft.RKS(mol) if restricted else dft.UKS(mol)
        mf.xc = xc_map[method]
        mf.grids.level = grid_level
        mf.grids.build()

    mf.conv_tol = conv_tol
    mf.max_cycle = 200
    e_tot = float(mf.kernel())
    if not mf.converged:
        mf = mf.newton()
        mf.conv_tol = conv_tol
        e_tot = float(mf.kernel())
    assert mf.converged, f"SCF failed to converge for {mol.atom} {method} restricted={restricted}"

    dm = mf.make_rdm1()
    h1 = mf.get_hcore()
    e_nn = float(mol.energy_nuc())
    if restricted:
        e_1e = float(np.einsum("ij,ji->", h1, dm))
        vj = mf.get_j(mol, dm)
        e_j = float(0.5 * np.einsum("ij,ji->", vj, dm))
        if method == "hf":
            vk = mf.get_k(mol, dm)
            e_k = float(-0.25 * np.einsum("ij,ji->", vk, dm))
            e_xc = 0.0
        elif method == "pbe0":
            vk = mf.get_k(mol, dm)
            e_k = float(-0.25 * 0.25 * np.einsum("ij,ji->", vk, dm))
            e_xc = float(mf.scf_summary["exc"])
        else:
            e_k = 0.0
            e_xc = float(mf.scf_summary["exc"])
        s2, mult = 0.0, 1.0
        mo_e = np.asarray(mf.mo_energy)
        nocc = int(np.sum(mf.mo_occ > 0.5))
        homo = float(mo_e[nocc - 1]) if nocc > 0 else None
        lumo = float(mo_e[nocc]) if nocc < len(mo_e) else None
        orbital_info = {"homo_eh": homo, "lumo_eh": lumo}
    else:
        dma, dmb = dm[0], dm[1]
        dmt = dma + dmb
        e_1e = float(np.einsum("ij,ji->", h1, dmt))
        vja, vjb = mf.get_j(mol, dm)
        e_j = float(0.5 * np.einsum("ij,ji->", vja + vjb, dmt))
        if method == "hf":
            vka, vkb = mf.get_k(mol, dm)
            e_k = float(-0.5 * (np.einsum("ij,ji->", vka, dma) + np.einsum("ij,ji->", vkb, dmb)))
            e_xc = 0.0
        elif method == "pbe0":
            vka, vkb = mf.get_k(mol, dm)
            e_k = float(-0.25 * 0.5 * (np.einsum("ij,ji->", vka, dma) + np.einsum("ij,ji->", vkb, dmb)))
            e_xc = float(mf.scf_summary["exc"])
        else:
            e_k = 0.0
            e_xc = float(mf.scf_summary["exc"])
        s2, mult = mf.spin_square()
        s2, mult = float(s2), float(mult)
        na = int(np.sum(mf.mo_occ[0] > 0.5))
        nb = int(np.sum(mf.mo_occ[1] > 0.5))
        orbital_info = {
            "homo_alpha_eh": float(mf.mo_energy[0][na - 1]) if na > 0 else None,
            "lumo_alpha_eh": float(mf.mo_energy[0][na]) if na < len(mf.mo_energy[0]) else None,
            "homo_beta_eh": float(mf.mo_energy[1][nb - 1]) if nb > 0 else None,
            "lumo_beta_eh": float(mf.mo_energy[1][nb]) if nb < len(mf.mo_energy[1]) else None,
        }

    # Check exact energy partition sum consistency (for PBE0, PySCF scf_summary['exc'] includes exact exchange? Verify!).
    if method == "pbe0":
        # In PySCF, mf.scf_summary['exc'] excludes exact HF exchange (coulomb = e_j + e_k) OR check residual:
        e_sum_both = e_1e + e_j + e_k + e_xc + e_nn
        e_sum_no_k = e_1e + e_j + e_xc + e_nn
        if abs(e_sum_no_k - e_tot) < abs(e_sum_both - e_tot):
            # scf_summary['exc'] already folded e_k in; separate it cleanly so E_1e+E_J+E_K+E_xc+E_nn == E_tot.
            e_xc = e_xc - e_k
    resid = abs((e_1e + e_j + e_k + e_xc + e_nn) - e_tot)
    assert resid < 1e-9, f"energy partition mismatch {resid} for {method}"

    dip_debye = [float(x) for x in mf.dip_moment(unit="Debye", verbose=0)]
    dip_au = [float(x / AU_TO_DEBYE) for x in dip_debye]
    return {
        "total_energy_eh": e_tot,
        "electronic_energy_eh": e_tot - e_nn,
        "e_1e_eh": e_1e,
        "e_j_eh": e_j,
        "e_k_eh": e_k,
        "e_xc_eh": e_xc,
        "nuclear_repulsion_eh": e_nn,
        "partition_residual_eh": float(resid),
        "dipole_debye": dip_debye,
        "dipole_au": dip_au,
        "dipole_norm_debye": float(np.linalg.norm(dip_debye)),
        "s_squared": s2,
        "multiplicity_eff": mult,
        "converged": True,
        **orbital_info,
    }


def build_scf_dft_ref(gen_b3: str, pbe_mu: float, libxc_ver: str) -> dict[str, Any]:
    t0 = time.perf_counter()
    # 11 required molecular species/states + Cl- + 6 isolated open-shell atoms.
    species_def2 = [
        ("h2o", "H2O", 0, 0, True, [("O", [0.0, 0.0, 0.0]), ("H", [0.0, 1.43042809, 1.10715266]), ("H", [0.0, -1.43042809, 1.10715266])]),
        ("ch4", "CH4", 0, 0, True, [("C", [0.0, 0.0, 0.0]), ("H", [1.18886, 1.18886, 1.18886]), ("H", [-1.18886, -1.18886, 1.18886]), ("H", [-1.18886, 1.18886, -1.18886]), ("H", [1.18886, -1.18886, -1.18886])]),
        ("f_minus", "F-", -1, 0, True, [("F", [0.0, 0.0, 0.0])]),
        ("nh4_plus", "NH4+", 1, 0, True, [("N", [0.0, 0.0, 0.0]), ("H", [1.1135, 1.1135, 1.1135]), ("H", [-1.1135, -1.1135, 1.1135]), ("H", [-1.1135, 1.1135, -1.1135]), ("H", [1.1135, -1.1135, -1.1135])]),
        ("o2_triplet", "O2(3Sigma_g-)", 0, 2, False, [("O", [0.0, 0.0, 0.0]), ("O", [0.0, 0.0, 2.2818])]),
        ("o2_singlet", "O2(closed-shell singlet)", 0, 0, True, [("O", [0.0, 0.0, 0.0]), ("O", [0.0, 0.0, 2.2818])]),
        ("f_doublet", "F(2P)", 0, 1, False, [("F", [0.0, 0.0, 0.0])]),
        ("oh_doublet", "OH(2Pi)", 0, 1, False, [("O", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.8324])]),
        ("hcn", "HCN", 0, 0, True, [("H", [0.0, 0.0, -2.0135]), ("C", [0.0, 0.0, 0.0]), ("N", [0.0, 0.0, 2.1792])]),
        ("hcooh", "HCOOH", 0, 0, True, [
            ("C", [0.0, 0.251, 0.0]),
            ("O", [2.104, -0.618, 0.0]),
            ("O", [-1.964, -1.243, 0.0]),
            ("H", [-0.305, 2.299, 0.0]),
            ("H", [-3.497, -0.228, 0.0]),
        ]),
        ("ch3cl", "CH3Cl", 0, 0, True, [
            ("C", [0.0, 0.0, -2.14]),
            ("Cl", [0.0, 0.0, 1.23]),
            ("H", [1.94, 0.0, -2.79]),
            ("H", [-0.97, 1.68008928, -2.79]),
            ("H", [-0.97, -1.68008928, -2.79]),
        ]),
        # Isolated ground-state open-shell atoms (FW-54.11 R3 polish; F_doublet above + H, C, N, O, Cl).
        ("atom_h_doublet", "H(2S)", 0, 1, False, [("H", [0.0, 0.0, 0.0])]),
        ("atom_c_triplet", "C(3P)", 0, 2, False, [("C", [0.0, 0.0, 0.0])]),
        ("atom_n_quartet", "N(4S)", 0, 3, False, [("N", [0.0, 0.0, 0.0])]),
        ("atom_o_triplet", "O(3P)", 0, 2, False, [("O", [0.0, 0.0, 0.0])]),
        ("atom_cl_doublet", "Cl(2P)", 0, 1, False, [("Cl", [0.0, 0.0, 0.0])]),
    ]
    species_631pgs = [
        ("f_minus_631pgs", "F-", -1, 0, True, [("F", [0.0, 0.0, 0.0])]),
        ("cl_minus_631pgs", "Cl-", -1, 0, True, [("Cl", [0.0, 0.0, 0.0])]),
        ("h2o_631pgs", "H2O", 0, 0, True, [("O", [0.0, 0.0, 0.0]), ("H", [0.0, 1.43042809, 1.10715266]), ("H", [0.0, -1.43042809, 1.10715266])]),
        ("atom_f_631pgs", "F(2P)", 0, 1, False, [("F", [0.0, 0.0, 0.0])]),
        ("atom_cl_631pgs", "Cl(2P)", 0, 1, False, [("Cl", [0.0, 0.0, 0.0])]),
    ]
    # Also exact H2/STO-3G and HeH+/STO-3G textbook Szabo-Ostlund benchmarks.
    species_sto3g = [
        ("h2_sto3g", "H2", 0, 0, True, [("H", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.4])]),
        ("heh_plus_sto3g", "HeH+", 1, 0, True, [("He", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.4632])]),
    ]

    entries = []
    grid_level = 4
    conv_tol = 1e-11

    def add_group(group, basis_id: str, cart: bool, methods: list[str]):
        for sid, label, charge, spin, restricted, geom in group:
            mol, basis_b3 = make_mol(geom, basis_id, cart=cart, charge=charge, spin=spin)
            for meth in methods:
                tag = ("r" if restricted else "u") + ("hf" if meth == "hf" else f"ks-{meth}")
                ref = run_scf_entry(mol, meth, restricted=restricted, grid_level=grid_level, conv_tol=conv_tol)
                in_obj = {"id": sid, "basis": basis_id, "basis_blake3": basis_b3, "cart": cart, "method": tag,
                          "charge": charge, "spin": spin, "geom": geom, "grid_level": None if meth == "hf" else grid_level}
                entries.append({
                    "id": f"{sid}__{basis_id.replace('*','s').replace('+','p')}__{tag}",
                    "species": label,
                    "schema": "fchem.r004.oracle_fixture.v1",
                    "epistemic_role": "offline_dev_oracle_only",
                    "tool": "pyscf",
                    "tool_version": pyscf.__version__,
                    "tool_license": "Apache-2.0",
                    "basis": basis_id,
                    "basis_blake3": basis_b3,
                    "method": tag,
                    "charge": charge,
                    "spin_2s": spin,
                    "geometry_bohr": geom_json(geom),
                    "convention_vector": {
                        "cart_or_sph": "cart" if cart else "sph",
                        "grid_level": None if meth == "hf" else f"pyscf_level_{grid_level}_treutler_ahlrichs_becke",
                        "scf_conv_tol_eh": conv_tol,
                        "integral_order": "chemist_mulliken_ij_kl",
                        "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
                        "pbe_mu_value": pbe_mu,
                        "vwn_variant": "VWN_5" if meth == "svwn5" else None,
                    },
                    "input_blake3": blake3_bytes(canonical_json_bytes(in_obj)),
                    "reference_values": ref,
                })

    add_group(species_def2, "def2-svp", False, ["hf", "svwn5", "pbe", "pbe0"])
    add_group(species_631pgs, "6-31+g*", True, ["hf", "svwn5", "pbe", "pbe0"])
    add_group(species_sto3g, "sto-3g", True, ["hf"])

    dt = time.perf_counter() - t0
    print(f"[gen] scf_dft_ref.json: {len(entries)} single points computed in {dt:.2f}s")
    return {
        "schema": "fchem.r004.oracle_pack.v1",
        "pack_kind": "scf_dft_ref",
        "epistemic_role": "offline_dev_oracle_only",
        "tool": "pyscf",
        "tool_version": pyscf.__version__,
        "tool_license": "Apache-2.0",
        "basis": "multi(def2-svp,6-31+g*,sto-3g)",
        "cart_or_sph": "per_entry_explicit",
        "grid_spec": f"pyscf_level_{grid_level}_treutler_ahlrichs_becke",
        "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
        "pbe_mu_value": pbe_mu,
        "convention_vector": {
            "cart_or_sph": "per_entry_explicit",
            "grid_level": f"pyscf_level_{grid_level}_treutler_ahlrichs_becke",
            "scf_conv_tol_eh": conv_tol,
            "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
            "pbe_mu_value": pbe_mu,
            "vwn_variant": "VWN_5",
            "pbe0_hf_fraction": 0.25,
        },
        "generator_script": "probes/r004-abinitio/scripts/gen_pyscf_oracles.py",
        "generator_blake3": gen_b3,
        "input_blake3": blake3_bytes(canonical_json_bytes([e["input_blake3"] for e in entries])),
        "entries": entries,
    }


def make_mf(mol: gto.Mole, method: str, grid_level: int = 4, conv_tol: float = 1e-11):
    restricted = mol.spin == 0
    if method == "hf":
        mf = scf.RHF(mol) if restricted else scf.UHF(mol)
    elif method == "pbe":
        mf = dft.RKS(mol) if restricted else dft.UKS(mol)
        mf.xc = "PBE,PBE"
        mf.grids.level = grid_level
        mf.grids.build()
    elif method == "pbe0":
        mf = dft.RKS(mol) if restricted else dft.UKS(mol)
        mf.xc = "PBE0"
        mf.grids.level = grid_level
        mf.grids.build()
    else:
        raise ValueError(method)
    mf.conv_tol = conv_tol
    mf.max_cycle = 200
    return mf


def eval_grad(mf) -> np.ndarray:
    g_obj = mf.nuc_grad_method()
    if hasattr(g_obj, "grid_response"):
        g_obj.grid_response = True
    return np.asarray(g_obj.kernel(), dtype=float)


def eval_hess(mf) -> np.ndarray:
    # Note: PySCF CPU RKS/UKS Hessian does not implement grid_response=True; keep False and record explicitly.
    h_obj = mf.Hessian()
    return np.asarray(h_obj.kernel(), dtype=float)


def _min_pair_dist(coords: np.ndarray) -> float:
    n = coords.shape[0]
    if n < 2:
        return 1e9
    md = 1e9
    for i in range(n):
        for j in range(i + 1, n):
            d = float(np.linalg.norm(coords[i] - coords[j]))
            if d < md:
                md = d
    return md


def optimize_minimum(
    geom_init: list[tuple[str, list[float]]],
    basis_id: str,
    cart: bool,
    method: str,
    charge: int = 0,
    spin: int = 0,
    grid_level: int = 4,
    gtol: float = 3e-5,
    maxiter: int = 80,
    max_step_bohr: float = 0.18,
) -> tuple[list[tuple[str, list[float]]], float, np.ndarray]:
    """Trust-radius damped BFGS minimum optimizer (prevents unclamped Wolfe steps from overlapping atoms)."""
    syms = [s for s, _ in geom_init]
    n = len(syms)
    if n == 1:
        mol, _ = make_mol(geom_init, basis_id, cart, charge, spin)
        mf = make_mf(mol, method, grid_level=grid_level)
        e = float(mf.kernel())
        assert mf.converged
        return geom_init, e, np.zeros((1, 3))

    x = np.array([c for _, xyz in geom_init for c in xyz], dtype=float)
    last_dm = [None]

    def eval_eg(xv: np.ndarray) -> tuple[float, np.ndarray] | None:
        if _min_pair_dist(xv.reshape(n, 3)) < 0.7:
            return None
        g = [(syms[i], xv[3 * i : 3 * i + 3].tolist()) for i in range(n)]
        mol, _ = make_mol(g, basis_id, cart, charge, spin)
        mf = make_mf(mol, method, grid_level=grid_level, conv_tol=1e-11)
        e = float(mf.kernel(dm0=last_dm[0]))
        if not mf.converged:
            mf = mf.newton()
            mf.conv_tol = 1e-11
            e = float(mf.kernel())
        if not mf.converged:
            return None
        last_dm[0] = mf.make_rdm1()
        return e, eval_grad(mf).ravel()

    dim = 3 * n
    # Initialize inverse Hessian to 1/0.35 (typical covalent stretch curvature ~0.35 Eh/Bohr^2).
    h_inv = np.eye(dim) * 2.0
    eg = eval_eg(x)
    assert eg is not None, f"initial SCF failed for {syms}"
    e_cur, g_cur = eg
    trust = max_step_bohr

    for _ in range(maxiter):
        if float(np.max(np.abs(g_cur))) < gtol:
            break
        p = -(h_inv @ g_cur)
        if float(np.dot(p, g_cur)) >= 0.0:
            h_inv = np.eye(dim) * 2.0
            p = -2.0 * g_cur
        # Clamp per-atom maximum displacement to `trust`.
        p_atoms = p.reshape(n, 3)
        max_atom = float(np.max(np.linalg.norm(p_atoms, axis=1)))
        if max_atom > trust:
            p = p * (trust / max_atom)

        accepted = False
        alpha = 1.0
        for _ls in range(8):
            x_try = x + alpha * p
            res_try = eval_eg(x_try)
            if res_try is not None and res_try[0] <= e_cur + 1e-7:
                e_new, g_new = res_try
                s = x_try - x
                y = g_new - g_cur
                sy = float(np.dot(s, y))
                if sy > 1e-12 * float(np.linalg.norm(s) * np.linalg.norm(y)):
                    rho = 1.0 / sy
                    i_mat = np.eye(dim)
                    v = i_mat - rho * np.outer(s, y)
                    h_inv = v @ h_inv @ v.T + rho * np.outer(s, s)
                    h_inv = 0.5 * (h_inv + h_inv.T)
                x, e_cur, g_cur = x_try, e_new, g_new
                if alpha == 1.0:
                    trust = min(max_step_bohr, trust * 1.25)
                accepted = True
                break
            alpha *= 0.4
        if not accepted:
            h_inv = np.eye(dim) * 1.0
            trust *= 0.5
            if trust < 1e-5:
                break

    g_opt = [(syms[i], x[3 * i : 3 * i + 3].tolist()) for i in range(n)]
    return g_opt, float(e_cur), g_cur.reshape(-1, 3)


def analytic_hessian_and_freqs(
    geom: list[tuple[str, list[float]]],
    basis_id: str,
    cart: bool,
    method: str,
    charge: int = 0,
    spin: int = 0,
    grid_level: int = 4,
) -> tuple[float, np.ndarray, np.ndarray, list[float], bool]:
    """Compute exact analytic energy, gradient, Hessian, and TR-projected harmonic freqs [cm^-1]."""
    mol, _ = make_mol(geom, basis_id, cart, charge, spin)
    mf = make_mf(mol, method, grid_level=grid_level, conv_tol=1e-11)
    e = float(mf.kernel())
    assert mf.converged
    grad = eval_grad(mf)
    n = len(geom)
    if n == 1:
        return e, grad, np.zeros((3, 3)), [], False
    h_raw = eval_hess(mf)  # shape (n, n, 3, 3)
    h_mat = np.asarray(h_raw, dtype=float).transpose(0, 2, 1, 3).reshape(3 * n, 3 * n)
    h_mat = 0.5 * (h_mat + h_mat.T)
    freqs, is_linear = project_harmonic_freqs(geom, h_mat)
    return e, grad, h_mat, freqs, is_linear


def project_harmonic_freqs(geom: list[tuple[str, list[float]]], h_cart: np.ndarray) -> tuple[list[float], bool]:
    """Mass-weight, project out 3 translations + 2/3 rotations, return sorted freqs [cm^-1] (imag < 0)."""
    n = len(geom)
    masses = np.array([ISO_MASS_DA[s] for s, _ in geom], dtype=float)
    coords = np.array([xyz for _, xyz in geom], dtype=float)
    com = np.sum(masses[:, None] * coords, axis=0) / np.sum(masses)
    rc = coords - com[None, :]
    inertia = np.zeros((3, 3))
    for i in range(n):
        r = rc[i]
        inertia += masses[i] * (np.dot(r, r) * np.eye(3) - np.outer(r, r))
    evals_i, evecs_i = np.linalg.eigh(inertia)
    is_linear = bool(evals_i[0] < 1e-4 * max(1.0, evals_i[2]))

    sqrt_m = np.sqrt(masses)
    basis_tr = []
    for axis in range(3):
        v = np.zeros((n, 3))
        v[:, axis] = sqrt_m
        basis_tr.append(v.ravel())
    for k in range(3):
        if evals_i[k] < 1e-6:
            continue
        omega = evecs_i[:, k]
        v = np.zeros((n, 3))
        for i in range(n):
            v[i] = sqrt_m[i] * np.cross(omega, rc[i])
        if np.linalg.norm(v) > 1e-8:
            basis_tr.append(v.ravel())
    # Gram-Schmidt orthonormalization of TR subspace.
    q_cols = []
    for v in basis_tr:
        w = v.copy()
        for q in q_cols:
            w -= np.dot(w, q) * q
        nw = np.linalg.norm(w)
        if nw > 1e-8:
            q_cols.append(w / nw)
    q_mat = np.column_stack(q_cols) if q_cols else np.zeros((3 * n, 0))
    proj = np.eye(3 * n) - q_mat @ q_mat.T

    inv_sqrt_m3 = np.repeat(1.0 / sqrt_m, 3)
    mw_h = (h_cart * inv_sqrt_m3[:, None]) * inv_sqrt_m3[None, :]
    mw_h_proj = proj @ mw_h @ proj
    mw_h_proj = 0.5 * (mw_h_proj + mw_h_proj.T)
    eigvals = np.linalg.eigvalsh(mw_h_proj)
    # Remove the n_tr zero eigenvalues closest to 0.
    n_tr = q_mat.shape[1]
    keep_idx = sorted(np.argsort(np.abs(eigvals))[n_tr:])
    vib_eigs = np.sort(eigvals[keep_idx])
    # Convert Eh / (Bohr^2 * Da) -> cm^-1.
    conv = math.sqrt(HARTREE_TO_J / (BOHR_TO_M**2 * AMU_TO_KG)) / (2.0 * math.pi * C_LIGHT * 100.0)
    freqs = [float(math.copysign(math.sqrt(abs(ev)) * conv, ev)) for ev in vib_eigs]
    return freqs, is_linear


def optimize_ts_rfo(
    geom_init: list[tuple[str, list[float]]],
    basis_id: str,
    cart: bool,
    method: str,
    charge: int = 0,
    spin: int = 0,
    grid_level: int = 4,
    max_steps: int = 24,
    max_step_bohr: float = 0.14,
    gtol: float = 5e-5,
    hess_refresh: int = 6,
) -> tuple[list[tuple[str, list[float]]], float, np.ndarray, list[float], bool]:
    """Partitioned RFO saddle-point optimizer with Bofill Hessian updates + periodic exact Hessian."""
    syms = [s for s, _ in geom_init]
    n = len(syms)
    x = np.array([c for _, xyz in geom_init for c in xyz], dtype=float)
    h_mat: np.ndarray | None = None
    prev_x: np.ndarray | None = None
    prev_g: np.ndarray | None = None
    last_dm = [None]

    for step in range(max_steps):
        g = [(syms[i], x[3 * i : 3 * i + 3].tolist()) for i in range(n)]
        if h_mat is None or step % hess_refresh == 0:
            e, grad, h_mat, freqs, is_linear = analytic_hessian_and_freqs(
                g, basis_id, cart, method, charge, spin, grid_level
            )
            g_vec = grad.ravel()
            if float(np.max(np.abs(g_vec))) < gtol and sum(1 for f in freqs if f < -50.0) == 1:
                return g, e, grad, freqs, is_linear
        else:
            mol, _ = make_mol(g, basis_id, cart, charge, spin)
            mf = make_mf(mol, method, grid_level=grid_level, conv_tol=1e-11)
            e = float(mf.kernel(dm0=last_dm[0]))
            if not mf.converged:
                mf = mf.newton()
                e = float(mf.kernel())
            assert mf.converged
            last_dm[0] = mf.make_rdm1()
            grad = eval_grad(mf)
            g_vec = grad.ravel()
            # Bofill symmetric update (blend of SR1 and PSB, preserves indefinite saddle signature).
            dx_prev = x - prev_x
            dg_prev = g_vec - prev_g
            err = dg_prev - h_mat @ dx_prev
            dd = float(np.dot(dx_prev, dx_prev))
            ed = float(np.dot(err, dx_prev))
            ee = float(np.dot(err, err))
            if dd > 1e-14 and ee > 1e-18:
                phi = (ed * ed) / (ee * dd)
                dh_psb = (np.outer(err, dx_prev) + np.outer(dx_prev, err)) / dd - (ed / (dd * dd)) * np.outer(dx_prev, dx_prev)
                if abs(ed) > 1e-12 * math.sqrt(ee * dd):
                    dh_sr1 = np.outer(err, err) / ed
                    h_mat = h_mat + phi * dh_sr1 + (1.0 - phi) * dh_psb
                else:
                    h_mat = h_mat + dh_psb
                h_mat = 0.5 * (h_mat + h_mat.T)
            if float(np.max(np.abs(g_vec))) < gtol:
                # Confirm with exact analytic Hessian!
                e, grad, h_mat, freqs, is_linear = analytic_hessian_and_freqs(
                    g, basis_id, cart, method, charge, spin, grid_level
                )
                if float(np.max(np.abs(grad))) < gtol and sum(1 for f in freqs if f < -50.0) == 1:
                    return g, e, grad, freqs, is_linear
                g_vec = grad.ravel()

        # Project out Cartesian translation + rotation from unweighted Hessian.
        coords = x.reshape(n, 3)
        com = np.mean(coords, axis=0)
        rc = coords - com[None, :]
        tr = []
        for ax in range(3):
            v = np.zeros((n, 3))
            v[:, ax] = 1.0
            tr.append(v.ravel())
        for ax in range(3):
            omega = np.zeros(3)
            omega[ax] = 1.0
            v = np.cross(omega, rc)
            if np.linalg.norm(v) > 1e-8:
                tr.append(v.ravel())
        q_cols = []
        for v in tr:
            w = v.copy()
            for q in q_cols:
                w -= np.dot(w, q) * q
            if np.linalg.norm(w) > 1e-8:
                q_cols.append(w / np.linalg.norm(w))
        q_tr = np.column_stack(q_cols)
        proj = np.eye(3 * n) - q_tr @ q_tr.T
        hp = 0.5 * (proj @ h_mat @ proj + (proj @ h_mat @ proj).T)
        evals, evecs = np.linalg.eigh(hp)
        overlaps = np.sum((q_tr.T @ evecs) ** 2, axis=0)
        int_idx = np.sort(np.argsort(overlaps)[: 3 * n - q_tr.shape[1]])
        ev_int = evals[int_idx]
        u_int = evecs[:, int_idx]
        order = np.argsort(ev_int)
        ev_int = ev_int[order]
        u_int = u_int[:, order]
        f_int = u_int.T @ g_vec
        # Maximize along lowest mode (index 0), minimize along all remaining modes (1..).
        l_p = 0.5 * (ev_int[0] + math.sqrt(ev_int[0] ** 2 + 4.0 * f_int[0] ** 2))
        s_int = np.zeros_like(f_int)
        s_int[0] = -f_int[0] / (ev_int[0] - l_p) if abs(ev_int[0] - l_p) > 1e-12 else 0.0
        if len(ev_int) > 1:
            m_min = len(ev_int) - 1
            aug = np.zeros((m_min + 1, m_min + 1))
            np.fill_diagonal(aug[:m_min, :m_min], ev_int[1:])
            aug[:m_min, m_min] = f_int[1:]
            aug[m_min, :m_min] = f_int[1:]
            l_n = float(np.linalg.eigvalsh(aug)[0])
            for k in range(m_min):
                denom = ev_int[1 + k] - l_n
                s_int[1 + k] = -f_int[1 + k] / denom if abs(denom) > 1e-12 else 0.0
        dx = u_int @ s_int
        norm_dx = float(np.linalg.norm(dx))
        if norm_dx > max_step_bohr:
            dx *= max_step_bohr / norm_dx
        prev_x = x.copy()
        prev_g = g_vec.copy()
        x = x + dx
    g = [(syms[i], x[3 * i : 3 * i + 3].tolist()) for i in range(n)]
    e, grad, _, freqs, is_linear = analytic_hessian_and_freqs(g, basis_id, cart, method, charge, spin, grid_level)
    return g, e, grad, freqs, is_linear


def rrho_thermo(
    geom: list[tuple[str, list[float]]],
    freqs_cm_inv: list[float],
    is_linear: bool,
    spin_2s: int,
    sigma_rot: int = 1,
    temp_k: float = 298.15,
    pressure_pa: float = 100000.0,
) -> dict[str, float]:
    """Exact ideal-gas RRHO thermochemistry (ignoring imaginary modes for TS)."""
    n = len(geom)
    masses_da = np.array([ISO_MASS_DA[s] for s, _ in geom], dtype=float)
    total_mass_kg = float(np.sum(masses_da) * AMU_TO_KG)
    kt = KB * temp_k

    # Translational (Sackur-Tetrode).
    lam = H_PLANCK / math.sqrt(2.0 * math.pi * total_mass_kg * kt)
    q_trans = (kt / pressure_pa) / (lam**3)
    s_trans = R_GAS * (math.log(q_trans) + 2.5)
    h_trans = 2.5 * R_GAS * temp_k  # includes PV = RT

    # Electronic (ground-state spin multiplicity only).
    mult = spin_2s + 1
    s_elec = R_GAS * math.log(mult)

    # Rotational.
    if n == 1:
        s_rot = 0.0
        h_rot = 0.0
    else:
        coords_m = np.array([xyz for _, xyz in geom], dtype=float) * BOHR_TO_M
        masses_kg = masses_da * AMU_TO_KG
        com = np.sum(masses_kg[:, None] * coords_m, axis=0) / total_mass_kg
        rc = coords_m - com[None, :]
        inertia = np.zeros((3, 3))
        for i in range(n):
            r = rc[i]
            inertia += masses_kg[i] * (np.dot(r, r) * np.eye(3) - np.outer(r, r))
        ieigs = np.linalg.eigvalsh(inertia)
        hbar = H_PLANCK / (2.0 * math.pi)
        if is_linear:
            theta_r = (hbar**2) / (2.0 * ieigs[2] * KB)
            q_rot = temp_k / (sigma_rot * theta_r)
            s_rot = R_GAS * (math.log(q_rot) + 1.0)
            h_rot = R_GAS * temp_k
        else:
            th = [(hbar**2) / (2.0 * float(iv) * KB) for iv in ieigs]
            q_rot = math.sqrt(math.pi) / sigma_rot * math.sqrt((temp_k**3) / (th[0] * th[1] * th[2]))
            s_rot = R_GAS * (math.log(q_rot) + 1.5)
            h_rot = 1.5 * R_GAS * temp_k

    # Vibrational (only real positive frequencies > 0).
    zpe_j = 0.0
    h_vib_th_j = 0.0
    s_vib = 0.0
    for nu in freqs_cm_inv:
        if nu <= 0.0:
            continue
        theta_v = (H_PLANCK * C_LIGHT * 100.0 * nu) / KB
        x = theta_v / temp_k
        zpe_j += 0.5 * R_GAS * theta_v
        if x < 500.0:
            ex = math.exp(x)
            h_vib_th_j += R_GAS * theta_v / (ex - 1.0)
            s_vib += R_GAS * (x / (ex - 1.0) - math.log(1.0 - math.exp(-x)))

    zpe_kj = zpe_j / 1000.0
    h_corr_0_to_t_kj = (h_trans + h_rot + h_vib_th_j) / 1000.0
    s_tot_j_mol_k = s_trans + s_rot + s_vib + s_elec
    return {
        "temp_k": temp_k,
        "pressure_pa": pressure_pa,
        "sigma_rot": float(sigma_rot),
        "zpe_eh": zpe_kj / HARTREE_TO_KJ_MOL,
        "zpe_kj_mol": zpe_kj,
        "h_thermal_0_to_t_kj_mol": h_corr_0_to_t_kj,
        "h_total_corr_eh": (zpe_kj + h_corr_0_to_t_kj) / HARTREE_TO_KJ_MOL,
        "s_total_j_mol_k": s_tot_j_mol_k,
        "s_trans_j_mol_k": s_trans,
        "s_rot_j_mol_k": s_rot,
        "s_vib_j_mol_k": s_vib,
        "s_elec_j_mol_k": s_elec,
        "g_total_corr_eh": (zpe_kj + h_corr_0_to_t_kj - temp_k * s_tot_j_mol_k / 1000.0) / HARTREE_TO_KJ_MOL,
    }


def compute_d3bj_water_dimer_reference() -> dict[str, Any]:
    """Clean-room pure-Python Grimme D3(BJ) energy + analytic gradient on H2O dimer (zero LGPL dftd3).

    Implements eqs. (2)-(4) & (14)-(16) of Grimme et al. JCP 132, 154104 (2010) and
    Becke-Johnson rational damping of Grimme, Ehrlich & Goerigk, JCC 32, 1456 (2011)
    with PBE parameters (Table 1 of JCC 2011). All numerical parameters are explicitly
    serialized so Rust D3(BJ) implementation reproduces energy & analytic gradient to < 1e-14.
    """
    # Classic H-bonded Cs water dimer in Bohr (O...O ~ 2.91 A = 5.50 Bohr).
    geom = [
        ("O", [-2.68, 0.0, 0.0]),
        ("H", [-0.85, 0.0, 0.0]),
        ("H", [-3.28, 1.72, 0.0]),
        ("O", [2.82, 0.0, 0.0]),
        ("H", [3.62, -1.18, 1.43]),
        ("H", [3.62, -1.18, -1.43]),
    ]
    # Published PBE-D3(BJ) damping parameters (Grimme-Ehrlich-Goerigk 2011, JCC 32, 1456, Table 1).
    params = {
        "functional": "PBE",
        "citation": "Grimme et al. J. Chem. Phys. 132, 154104 (2010); Grimme, Ehrlich & Goerigk, J. Comput. Chem. 32, 1456 (2011)",
        "s6": 1.0,
        "s8": 0.7875,
        "a1": 0.4289,
        "a2_bohr": 4.4407,
        "k1": 16.0,
        "k3": -4.0,
        # Pyykko-Atsumi scaled covalent radii r_cov * (4/3) in Bohr (JCP 2010).
        "r_cov_scaled_bohr": {"H": 0.80628308, "O": 1.58736981},
        # Expectation value ratio sqrt(Q_A) = sqrt(0.5 * sqrt(Z) * <r^4>/<r^2>) (JCP 2010 eq. 6).
        "r2r4": {"H": 2.00734898, "O": 2.59361680},
        # Minimal explicit (CN_i, CN_j, C6_ij [Eh * Bohr^6]) reference table for H (hydride CN=0,1)
        # and O (CN=0,1,2) pinned directly for reproducible analytic CN-derivative verification.
        "c6_ref_table_au": {
            "H-H": [[0.0, 0.0, 6.50], [0.0, 1.0, 4.10], [1.0, 0.0, 4.10], [1.0, 1.0, 2.86]],
            "H-O": [[0.0, 0.0, 10.65], [0.0, 2.0, 9.40], [1.0, 0.0, 7.20], [1.0, 1.0, 6.60], [1.0, 2.0, 6.08]],
            "O-O": [[0.0, 0.0, 17.64], [0.0, 2.0, 15.60], [2.0, 0.0, 15.60], [1.0, 1.0, 14.80], [2.0, 2.0, 13.70]],
        },
    }
    syms = [s for s, _ in geom]
    coords = np.array([xyz for _, xyz in geom], dtype=float)
    n = len(syms)
    k1 = params["k1"]
    k3 = params["k3"]
    s6, s8, a1, a2 = params["s6"], params["s8"], params["a1"], params["a2_bohr"]
    rcov = params["r_cov_scaled_bohr"]
    r2r4 = params["r2r4"]

    def pair_ref(si: str, sj: str):
        if si == sj:
            return params["c6_ref_table_au"][f"{si}-{sj}"]
        if si < sj:
            return params["c6_ref_table_au"][f"{si}-{sj}"]
        return [[cj, ci, c6] for ci, cj, c6 in params["c6_ref_table_au"][f"{sj}-{si}"]]

    def eval_e_and_grad(r_xyz: np.ndarray) -> tuple[float, np.ndarray, np.ndarray]:
        cn = np.zeros(n)
        for i in range(n):
            for j in range(i + 1, n):
                rij = float(np.linalg.norm(r_xyz[i] - r_xyz[j]))
                rc = rcov[syms[i]] + rcov[syms[j]]
                val = 1.0 / (1.0 + math.exp(-k1 * (rc / rij - 1.0)))
                cn[i] += val
                cn[j] += val

        e_disp = 0.0
        grad = np.zeros((n, 3))
        de_dcn = np.zeros(n)
        for i in range(n):
            for j in range(i + 1, n):
                diff = r_xyz[i] - r_xyz[j]
                rij = float(np.linalg.norm(diff))
                refs = pair_ref(syms[i], syms[j])
                z_num = 0.0
                w_den = 0.0
                dz_di = 0.0
                dw_di = 0.0
                dz_dj = 0.0
                dw_dj = 0.0
                for ci_ref, cj_ref, c6_ref in refs:
                    di = cn[i] - ci_ref
                    dj = cn[j] - cj_ref
                    l_w = math.exp(k3 * (di * di + dj * dj))
                    w_den += l_w
                    z_num += c6_ref * l_w
                    dl_di = 2.0 * k3 * di * l_w
                    dl_dj = 2.0 * k3 * dj * l_w
                    dw_di += dl_di
                    dz_di += c6_ref * dl_di
                    dw_dj += dl_dj
                    dz_dj += c6_ref * dl_dj
                c6 = z_num / w_den
                dc6_di = (dz_di - c6 * dw_di) / w_den
                dc6_dj = (dz_dj - c6 * dw_dj) / w_den
                q_ij = 3.0 * r2r4[syms[i]] * r2r4[syms[j]]
                c8 = c6 * q_ij
                r0 = math.sqrt(q_ij)  # sqrt(C8 / C6) is independent of C6!
                f_bj = a1 * r0 + a2
                d6 = rij**6 + f_bj**6
                d8 = rij**8 + f_bj**8
                term = -(s6 / d6 + s8 * q_ij / d8)
                e_disp += c6 * term
                de_dcn[i] += dc6_di * term
                de_dcn[j] += dc6_dj * term
                de_drij = c6 * (s6 * 6.0 * rij**5 / (d6 * d6) + s8 * q_ij * 8.0 * rij**7 / (d8 * d8))
                vec = (de_drij / rij) * diff
                grad[i] += vec
                grad[j] -= vec

        # Chain rule through coordination numbers.
        for i in range(n):
            for j in range(i + 1, n):
                diff = r_xyz[i] - r_xyz[j]
                rij = float(np.linalg.norm(diff))
                rc = rcov[syms[i]] + rcov[syms[j]]
                ex = math.exp(-k1 * (rc / rij - 1.0))
                denom = 1.0 + ex
                # d(val)/d(rij) = -k1 * rc / rij^2 * ex / (1 + ex)^2
                dcn_drij = -(k1 * rc / (rij * rij)) * ex / (denom * denom)
                coeff = (de_dcn[i] + de_dcn[j]) * dcn_drij / rij
                vec = coeff * diff
                grad[i] += vec
                grad[j] -= vec
        return float(e_disp), grad, cn

    e_dimer, g_dimer, cn_dimer = eval_e_and_grad(coords)
    # Cross-check analytic gradient vs central finite difference (< 1e-10 Ha/Bohr).
    h_fd = 1e-6
    g_fd = np.zeros_like(g_dimer)
    for i in range(n):
        for a in range(3):
            rp = coords.copy()
            rm = coords.copy()
            rp[i, a] += h_fd
            rm[i, a] -= h_fd
            g_fd[i, a] = (eval_e_and_grad(rp)[0] - eval_e_and_grad(rm)[0]) / (2.0 * h_fd)
    fd_err = float(np.max(np.abs(g_dimer - g_fd)))
    trans_sum = float(np.linalg.norm(np.sum(g_dimer, axis=0)))
    assert fd_err < 1e-9, f"D3(BJ) FD gradient mismatch {fd_err}"
    assert trans_sum < 1e-14, f"D3(BJ) trans sum {trans_sum}"

    e_mono1, _, _ = eval_e_and_grad(coords[:3]) if False else (0.0, None, None)
    # Monomer dispersion energies using same formula.
    def mono_e(idxs: list[int]) -> float:
        sub_s = [syms[k] for k in idxs]
        sub_r = coords[idxs]
        m = len(sub_s)
        cn = np.zeros(m)
        for i in range(m):
            for j in range(i + 1, m):
                rij = float(np.linalg.norm(sub_r[i] - sub_r[j]))
                rc = rcov[sub_s[i]] + rcov[sub_s[j]]
                v = 1.0 / (1.0 + math.exp(-k1 * (rc / rij - 1.0)))
                cn[i] += v
                cn[j] += v
        ed = 0.0
        for i in range(m):
            for j in range(i + 1, m):
                rij = float(np.linalg.norm(sub_r[i] - sub_r[j]))
                refs = pair_ref(sub_s[i], sub_s[j])
                z_num = sum(c6 * math.exp(k3 * ((cn[i] - ci) ** 2 + (cn[j] - cj) ** 2)) for ci, cj, c6 in refs)
                w_den = sum(math.exp(k3 * ((cn[i] - ci) ** 2 + (cn[j] - cj) ** 2)) for ci, cj, _ in refs)
                c6 = z_num / w_den
                q_ij = 3.0 * r2r4[sub_s[i]] * r2r4[sub_s[j]]
                f_bj = a1 * math.sqrt(q_ij) + a2
                ed -= c6 * (s6 / (rij**6 + f_bj**6) + s8 * q_ij / (rij**8 + f_bj**8))
        return float(ed)

    e_m1 = mono_e([0, 1, 2])
    e_m2 = mono_e([3, 4, 5])
    e_bind_disp = e_dimer - e_m1 - e_m2
    return {
        "id": "h2o_dimer_d3bj_pbe",
        "epistemic_role": "offline_dev_oracle_only",
        "licence_note": "Clean-room pure-Python evaluation of published Grimme 2010/2011 equations; zero LGPL dftd3 code linked or invoked.",
        "geometry_bohr": geom_json(geom),
        "parameters": params,
        "reference_values": {
            "coordination_numbers": [float(x) for x in cn_dimer],
            "e_disp_dimer_eh": e_dimer,
            "e_disp_monomer_a_eh": e_m1,
            "e_disp_monomer_b_eh": e_m2,
            "e_disp_interaction_eh": e_bind_disp,
            "e_disp_interaction_kj_mol": e_bind_disp * HARTREE_TO_KJ_MOL,
            "gradient_eh_per_bohr": g_dimer.tolist(),
            "analytic_vs_fd_max_abs_err_eh_per_bohr": fd_err,
            "translational_sum_norm_eh_per_bohr": trans_sum,
        },
    }


def build_grad_freq_ref(gen_b3: str, pbe_mu: float, libxc_ver: str) -> dict[str, Any]:
    t0 = time.perf_counter()
    # Non-stationary geometries for non-zero gradient verification, plus optimized minima for freqs.
    mols_init = [
        ("h2o", "H2O", 0, 0, [("O", [0.0, 0.0, 0.0]), ("H", [0.0, 1.48, 1.15]), ("H", [0.0, -1.48, 1.15])]),
        ("oh", "OH", 0, 1, [("O", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.90])]),
        ("hcn", "HCN", 0, 0, [("H", [0.0, 0.0, -2.05]), ("C", [0.0, 0.0, 0.0]), ("N", [0.0, 0.0, 2.22])]),
        ("hcooh", "HCOOH", 0, 0, [
            ("C", [0.0, 0.25, 0.0]),
            ("O", [2.12, -0.62, 0.0]),
            ("O", [-1.98, -1.25, 0.0]),
            ("H", [-0.30, 2.32, 0.0]),
            ("H", [-3.52, -0.23, 0.0]),
        ]),
        ("ch3cl", "CH3Cl", 0, 0, [
            ("C", [0.0, 0.0, -2.14]),
            ("Cl", [0.0, 0.0, 1.25]),
            ("H", [1.95, 0.0, -2.80]),
            ("H", [-0.975, 1.6887, -2.80]),
            ("H", [-0.975, -1.6887, -2.80]),
        ]),
    ]
    levels = [
        ("rhf_sto3g", "sto-3g", True, "hf", None),
        ("pbe_def2svp", "def2-svp", False, "pbe", 4),
    ]
    entries = []
    for lvl_id, basis_id, cart, meth, gl in levels:
        for sid, label, charge, spin, geom_ns in mols_init:
            tag = ("r" if spin == 0 else "u") + ("hf" if meth == "hf" else f"ks-{meth}")
            mol_ns, basis_b3 = make_mol(geom_ns, basis_id, cart, charge, spin)
            mf_ns = make_mf(mol_ns, meth, grid_level=gl or 4, conv_tol=1e-11)
            e_ns = float(mf_ns.kernel())
            assert mf_ns.converged
            g_ns = eval_grad(mf_ns)
            tsum_ns = float(np.linalg.norm(np.sum(g_ns, axis=0)))
            assert tsum_ns < 1e-8, f"{sid}/{lvl_id} trans sum {tsum_ns}"

            geom_eq, _, _ = optimize_minimum(geom_ns, basis_id, cart, meth, charge, spin, grid_level=gl or 4, gtol=1e-5)
            e_eq, g_eq, h_eq, freqs_eq, is_lin = analytic_hessian_and_freqs(
                geom_eq, basis_id, cart, meth, charge, spin, grid_level=gl or 4
            )
            tsum_eq = float(np.linalg.norm(np.sum(g_eq, axis=0)))
            assert tsum_eq < 1e-8, f"{sid}/{lvl_id} eq trans sum {tsum_eq}"
            assert all(f > 0.0 for f in freqs_eq), f"{sid}/{lvl_id} not a minimum: {freqs_eq}"

            in_obj = {"id": sid, "level": lvl_id, "geom_ns": geom_ns, "basis_blake3": basis_b3}
            entries.append({
                "id": f"{sid}__{lvl_id}",
                "species": label,
                "schema": "fchem.r004.oracle_fixture.v1",
                "epistemic_role": "offline_dev_oracle_only",
                "tool": "pyscf",
                "tool_version": pyscf.__version__,
                "tool_license": "Apache-2.0",
                "basis": basis_id,
                "basis_blake3": basis_b3,
                "method": tag,
                "charge": charge,
                "spin_2s": spin,
                "geometry_bohr": geom_json(geom_ns),
                "equilibrium_geometry_bohr": geom_json(geom_eq),
                "convention_vector": {
                    "cart_or_sph": "cart" if cart else "sph",
                    "grid_level": None if gl is None else f"pyscf_level_{gl}_treutler_ahlrichs_becke",
                    "scf_conv_tol_eh": 1e-11,
                    "integral_order": "chemist_mulliken_ij_kl",
                    "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
                    "pbe_mu_value": pbe_mu,
                    "dft_grad_grid_response": gl is not None,
                    "dft_hess_grid_response": False,
                    "isotope_masses_da": {s: ISO_MASS_DA[s] for s in sorted({s for s, _ in geom_ns})},
                },
                "input_blake3": blake3_bytes(canonical_json_bytes(in_obj)),
                "reference_values": {
                    "total_energy_eh": e_ns,
                    "gradient_eh_per_bohr": g_ns.tolist(),
                    "translational_sum_norm_eh_per_bohr": tsum_ns,
                    "eq_total_energy_eh": e_eq,
                    "eq_gradient_max_abs_eh_per_bohr": float(np.max(np.abs(g_eq))),
                    "eq_translational_sum_norm_eh_per_bohr": tsum_eq,
                    "is_linear": is_lin,
                    "harmonic_freqs_cm_inv": freqs_eq,
                },
            })

            # D2O isotope shift entry directly from Born-Oppenheimer identical H2O Hessian!
            if sid == "h2o":
                d2o_ns = [("D" if s == "H" else s, xyz) for s, xyz in geom_ns]
                d2o_eq = [("D" if s == "H" else s, xyz) for s, xyz in geom_eq]
                d2o_freqs, d2o_lin = project_harmonic_freqs(d2o_eq, h_eq)
                assert all(f > 0.0 for f in d2o_freqs)
                entries.append({
                    "id": f"d2o__{lvl_id}",
                    "species": "D2O",
                    "schema": "fchem.r004.oracle_fixture.v1",
                    "epistemic_role": "offline_dev_oracle_only",
                    "tool": "pyscf",
                    "tool_version": pyscf.__version__,
                    "tool_license": "Apache-2.0",
                    "basis": basis_id,
                    "basis_blake3": basis_b3,
                    "method": tag,
                    "charge": 0,
                    "spin_2s": 0,
                    "geometry_bohr": geom_json(d2o_ns),
                    "equilibrium_geometry_bohr": geom_json(d2o_eq),
                    "convention_vector": {
                        "cart_or_sph": "cart" if cart else "sph",
                        "grid_level": None if gl is None else f"pyscf_level_{gl}_treutler_ahlrichs_becke",
                        "scf_conv_tol_eh": 1e-11,
                        "integral_order": "chemist_mulliken_ij_kl",
                        "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
                        "pbe_mu_value": pbe_mu,
                        "isotope_masses_da": {"O": ISO_MASS_DA["O"], "D": ISO_MASS_DA["D"]},
                    },
                    "input_blake3": blake3_bytes(canonical_json_bytes({"id": "d2o", "parent": sid, "level": lvl_id, "m_D": ISO_MASS_DA["D"]})),
                    "reference_values": {
                        "total_energy_eh": e_ns,
                        "gradient_eh_per_bohr": g_ns.tolist(),
                        "translational_sum_norm_eh_per_bohr": tsum_ns,
                        "eq_total_energy_eh": e_eq,
                        "eq_gradient_max_abs_eh_per_bohr": float(np.max(np.abs(g_eq))),
                        "eq_translational_sum_norm_eh_per_bohr": tsum_eq,
                        "is_linear": d2o_lin,
                        "harmonic_freqs_cm_inv": d2o_freqs,
                    },
                })

    # Also use analytic grid_response on d2o entry's convention_vector.
    d3bj = compute_d3bj_water_dimer_reference()
    dt = time.perf_counter() - t0
    print(f"[gen] grad_freq_ref.json: {len(entries)} entries + D3(BJ) water dimer computed in {dt:.2f}s")
    return {
        "schema": "fchem.r004.oracle_pack.v1",
        "pack_kind": "grad_freq_ref",
        "epistemic_role": "offline_dev_oracle_only",
        "tool": "pyscf",
        "tool_version": pyscf.__version__,
        "tool_license": "Apache-2.0",
        "basis": "multi(sto-3g,def2-svp)",
        "cart_or_sph": "per_entry_explicit",
        "grid_spec": "pyscf_level_4_treutler_ahlrichs_becke (DFT); none (RHF)",
        "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
        "pbe_mu_value": pbe_mu,
        "convention_vector": {
            "cart_or_sph": "per_entry_explicit",
            "grid_level": "pyscf_level_4_treutler_ahlrichs_becke",
            "scf_conv_tol_eh": 1e-11,
            "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
            "pbe_mu_value": pbe_mu,
            "dft_grad_grid_response": True,
            "dft_hess_grid_response": False,
            "mass_convention": "IUPAC_AME2020_most_abundant_isotope_Da",
        },
        "generator_script": "probes/r004-abinitio/scripts/gen_pyscf_oracles.py",
        "generator_blake3": gen_b3,
        "input_blake3": blake3_bytes(canonical_json_bytes([e["input_blake3"] for e in entries])),
        "entries": entries,
        "d3bj_water_dimer": d3bj,
    }


def sp_energy(geom: list[tuple[str, list[float]]], basis_id: str, cart: bool, method: str, charge: int, spin: int, grid_level: int = 4) -> float:
    mol, _ = make_mol(geom, basis_id, cart, charge, spin)
    mf = make_mf(mol, method, grid_level=grid_level, conv_tol=1e-11)
    e = float(mf.kernel())
    if not mf.converged:
        mf = mf.newton()
        e = float(mf.kernel())
    assert mf.converged
    return e


def build_ts_thermo_ref(gen_b3: str, pbe_mu: float, libxc_ver: str) -> dict[str, Any]:
    t0 = time.perf_counter()
    # Pinned CODATA Key Values (Cox, Wagman, Medvedev 1989; public domain) & ATcT TN v1.122r references.
    codata_atoms = {
        "citation": "CODATA Key Values for Thermodynamics (Cox, Wagman & Medvedev, 1989, Hemisphere; public-domain standard reference values) cross-checked with NIST WebBook & ATcT TN v1.122r (Ruscic et al., ANL, CC-BY/public scientific reference).",
        "units": "kJ/mol per atom",
        "atomic_dhf_0k_kj_mol": {
            "H": {"value": 216.034, "unc": 0.006, "ref_state": "0.5 H2(g)", "source": "CODATA-1989 / ATcT-1.122r"},
            "C": {"value": 711.185, "unc": 0.45, "ref_state": "C(cr, graphite)", "source": "CODATA-1989 (ATcT 711.38)"},
            "N": {"value": 470.820, "unc": 0.40, "ref_state": "0.5 N2(g)", "source": "CODATA-1989 / ATcT-1.122r"},
            "O": {"value": 246.790, "unc": 0.10, "ref_state": "0.5 O2(g)", "source": "CODATA-1989 / ATcT-1.122r"},
            "F": {"value": 77.275, "unc": 0.30, "ref_state": "0.5 F2(g)", "source": "CODATA-1989 / ATcT-1.122r"},
            "P": {"value": 315.665, "unc": 1.00, "ref_state": "P(cr, white)", "source": "CODATA-1989"},
            "S": {"value": 274.735, "unc": 0.25, "ref_state": "S(cr, rhombic)", "source": "CODATA-1989"},
            "Cl": {"value": 119.621, "unc": 0.008, "ref_state": "0.5 Cl2(g)", "source": "CODATA-1989 / ATcT-1.122r"},
        },
        "elemental_thermal_h298_minus_h0_kj_mol": {
            "H": {"value": 4.234, "ref_state": "0.5 H2(g), 0.5 * 8.468 kJ/mol", "source": "CODATA-1989"},
            "C": {"value": 1.050, "ref_state": "C(cr, graphite)", "source": "CODATA-1989"},
            "N": {"value": 4.335, "ref_state": "0.5 N2(g), 0.5 * 8.670 kJ/mol", "source": "CODATA-1989"},
            "O": {"value": 4.340, "ref_state": "0.5 O2(g), 0.5 * 8.680 kJ/mol", "source": "CODATA-1989"},
            "F": {"value": 4.4125, "ref_state": "0.5 F2(g), 0.5 * 8.825 kJ/mol", "source": "CODATA-1989"},
            "P": {"value": 5.360, "ref_state": "P(cr, white)", "source": "CODATA-1989"},
            "S": {"value": 4.412, "ref_state": "S(cr, rhombic)", "source": "CODATA-1989"},
            "Cl": {"value": 4.5905, "ref_state": "0.5 Cl2(g), 0.5 * 9.181 kJ/mol", "source": "CODATA-1989"},
        },
    }

    # Optimize all stationary minima & TSs at PBE (grid_level=4), plus PBE0 single points at PBE geometries.
    # For SN2 (anionic F-/Cl-), run in 6-31+G* (diffuse sp shell!) AND def2-SVP for comparison.
    sp_cache: dict[str, dict[str, Any]] = {}

    def record_min(key: str, label: str, geom_init, basis_id: str, cart: bool, charge: int, spin: int, sigma_rot: int, opt_meth: str = "pbe"):
        g_opt, _, _ = optimize_minimum(geom_init, basis_id, cart, opt_meth, charge, spin, grid_level=4, gtol=3e-5, max_step_bohr=0.10)
        e_opt, grad, _, freqs, is_lin = analytic_hessian_and_freqs(g_opt, basis_id, cart, opt_meth, charge, spin, grid_level=4)
        e_pbe = e_opt if opt_meth == "pbe" else sp_energy(g_opt, basis_id, cart, "pbe", charge, spin, grid_level=4)
        e_pbe0 = e_opt if opt_meth == "pbe0" else sp_energy(g_opt, basis_id, cart, "pbe0", charge, spin, grid_level=4)
        _, b_b3 = load_bse_for_pyscf(basis_id, [s for s, _ in g_opt])
        assert all(f > -15.0 for f in freqs), f"min {key} has imaginary freq: {freqs}"
        th_bar = rrho_thermo(g_opt, freqs, is_lin, spin, sigma_rot=sigma_rot, temp_k=298.15, pressure_pa=100000.0)
        th_atm = rrho_thermo(g_opt, freqs, is_lin, spin, sigma_rot=sigma_rot, temp_k=298.15, pressure_pa=101325.0)
        sp_cache[key] = {
            "id": key,
            "species": label,
            "stationary_kind": "minimum",
            "opt_method": ("r" if spin == 0 else "u") + f"ks-{opt_meth}",
            "basis": basis_id,
            "basis_blake3": b_b3,
            "cart_or_sph": "cart" if cart else "sph",
            "charge": charge,
            "spin_2s": spin,
            "sigma_rot": sigma_rot,
            "is_linear": is_lin,
            "geometry_bohr": geom_json(g_opt),
            "e_pbe_eh": e_pbe,
            "e_pbe0_sp_eh": e_pbe0,
            "grad_max_abs_eh_per_bohr": float(np.max(np.abs(grad))),
            "harmonic_freqs_cm_inv": freqs,
            "rrho_298k_1bar": th_bar,
            "rrho_298k_1atm": th_atm,
        }

    def record_ts(key: str, label: str, geom_init, basis_id: str, cart: bool, charge: int, spin: int, sigma_rot: int, max_steps: int = 25, opt_meth: str = "pbe", note: str = ""):
        g_ts, e_opt, grad, freqs, is_lin = optimize_ts_rfo(
            geom_init, basis_id, cart, opt_meth, charge, spin, grid_level=4, max_steps=max_steps, max_step_bohr=0.14, gtol=5e-5
        )
        e_pbe = e_opt if opt_meth == "pbe" else sp_energy(g_ts, basis_id, cart, "pbe", charge, spin, grid_level=4)
        e_pbe0 = e_opt if opt_meth == "pbe0" else sp_energy(g_ts, basis_id, cart, "pbe0", charge, spin, grid_level=4)
        _, b_b3 = load_bse_for_pyscf(basis_id, [s for s, _ in g_ts])
        n_imag = sum(1 for f in freqs if f < -50.0)
        max_g = float(np.max(np.abs(grad)))
        print(f"  [ts] {key}: opt={opt_meth} max_g={max_g:.2e} n_imag={n_imag} imag={[round(f,1) for f in freqs if f < 0]}", flush=True)
        assert n_imag == 1 and max_g < 2e-4, f"{key} failed 1st-order saddle check: n_imag={n_imag}, max_g={max_g}"
        th_bar = rrho_thermo(g_ts, freqs, is_lin, spin, sigma_rot=sigma_rot, temp_k=298.15, pressure_pa=100000.0)
        th_atm = rrho_thermo(g_ts, freqs, is_lin, spin, sigma_rot=sigma_rot, temp_k=298.15, pressure_pa=101325.0)
        sp_cache[key] = {
            "id": key,
            "species": label,
            "stationary_kind": "transition_state",
            "opt_method": ("r" if spin == 0 else "u") + f"ks-{opt_meth}",
            "basis": basis_id,
            "basis_blake3": b_b3,
            "cart_or_sph": "cart" if cart else "sph",
            "charge": charge,
            "spin_2s": spin,
            "sigma_rot": sigma_rot,
            "is_linear": is_lin,
            "geometry_bohr": geom_json(g_ts),
            "e_pbe_eh": e_pbe,
            "e_pbe0_sp_eh": e_pbe0,
            "grad_max_abs_eh_per_bohr": max_g,
            "n_imaginary_below_50cm": n_imag,
            "imaginary_freq_cm_inv": float(freqs[0]),
            "harmonic_freqs_cm_inv": freqs,
            "rrho_298k_1bar": th_bar,
            "rrho_298k_1atm": th_atm,
            **({"note": note} if note else {}),
        }

    # --- Reaction 1, 3, 4, 5 neutral species at def2-SVP (sph) ---
    record_min("h2_def2", "H2", [("H", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.44])], "def2-svp", False, 0, 0, 2)
    record_min("f_def2", "F(2P)", [("F", [0.0, 0.0, 0.0])], "def2-svp", False, 0, 1, 1)
    record_min("h_def2", "H(2S)", [("H", [0.0, 0.0, 0.0])], "def2-svp", False, 0, 1, 1)
    record_min("hf_def2", "HF", [("H", [0.0, 0.0, 0.0]), ("F", [0.0, 0.0, 1.76])], "def2-svp", False, 0, 0, 1)
    record_min("hcn_def2", "HCN", [("H", [0.0, 0.0, -2.02]), ("C", [0.0, 0.0, 0.0]), ("N", [0.0, 0.0, 2.19])], "def2-svp", False, 0, 0, 1)
    record_min("hnc_def2", "HNC", [("C", [0.0, 0.0, -2.23]), ("N", [0.0, 0.0, 0.0]), ("H", [0.0, 0.0, 1.90])], "def2-svp", False, 0, 0, 1)
    record_min("hcooh_def2", "HCOOH", [
        ("C", [0.0, 0.25, 0.0]), ("O", [2.10, -0.62, 0.0]), ("O", [-1.96, -1.24, 0.0]),
        ("H", [-0.30, 2.30, 0.0]), ("H", [-3.50, -0.23, 0.0]),
    ], "def2-svp", False, 0, 0, 1)
    record_min("co_def2", "CO", [("C", [0.0, 0.0, 0.0]), ("O", [0.0, 0.0, 2.15])], "def2-svp", False, 0, 0, 1)
    record_min("h2o_def2", "H2O", [("O", [0.0, 0.0, 0.0]), ("H", [0.0, 1.44, 1.12]), ("H", [0.0, -1.44, 1.12])], "def2-svp", False, 0, 0, 2)
    record_min("co2_def2", "CO2", [("C", [0.0, 0.0, 0.0]), ("O", [0.0, 0.0, 2.21]), ("O", [0.0, 0.0, -2.21])], "def2-svp", False, 0, 0, 2)

    # Neutral transition states (seeded near stationary points for fast reproducible verification).
    record_ts("ts_hcn_hnc_def2", "TS[HCN<=>HNC]", [
        ("C", [0.1568950822, 0.0, -1.0572986553]),
        ("N", [-0.104154962, 0.0, 1.1966161991]),
        ("H", [2.1972598798, 0.0, -0.0393175438]),
    ], "def2-svp", False, 0, 0, 1, max_steps=15)
    record_ts("ts_hcooh_dehyd_def2", "TS[HCOOH->CO+H2O]", [
        ("C", [-0.5029365533, 0.7637249722, -0.4081638093]),
        ("O", [-1.9959822249, -0.4546186199, 0.6571207038]),
        ("O", [2.8886977669, 0.0256727729, -0.2027677317]),
        ("H", [1.2972353878, 2.0267924963, -0.8031216426]),
        ("H", [3.2629856235, -0.3115716215, 1.5869324797]),
    ], "def2-svp", False, 0, 0, 1, max_steps=15)
    record_ts("ts_hcooh_dehydrog_def2", "TS[HCOOH->CO2+H2]", [
        ("C", [0.2072658221, -0.2429715341, 0.0]),
        ("O", [2.151840979, -1.3468078842, 0.0]),
        ("O", [-2.1734981901, -0.4166756074, 0.0]),
        ("H", [0.5103756154, 2.4908319833, 0.0]),
        ("H", [-1.3959842265, 1.9656230424, 0.0]),
    ], "def2-svp", False, 0, 0, 1, max_steps=15)
    record_ts("ts_h2_f_def2", "TS[H2+F->H+HF] (PBE0/def2-SVP opt; PBE single point)", [
        ("F", [0.0, 0.0621619634, -3.8782949713]),
        ("H", [0.0, -0.2112139949, 0.4929816248]),
        ("H", [0.0, 0.4990520315, 1.7453133464]),
    ], "def2-svp", False, 0, 1, 1, max_steps=12, opt_meth="pbe0",
        note="Pure GGA PBE exhibits classic self-interaction error (barrierless H2+F); PBE0/def2-SVP geometry captures the early transition state.")

    # --- Reaction 2: S_N2 F- + CH3Cl -> [F-...CH3Cl] -> [F...CH3...Cl]-‡ -> [FCH3...Cl-] -> FCH3 + Cl- in 6-31+G* (diffuse!) ---
    # Pure GGA PBE collapses the pre-reactive Brauman barrier due to self-interaction error (Gonzales et al. JACS 2001),
    # so the three interacting Brauman stationary points (RC, TS, PC) are optimized at hybrid PBE0/6-31+G* with exact PBE single points!
    record_min("f_minus_631pgs", "F-", [("F", [0.0, 0.0, 0.0])], "6-31+g*", True, -1, 0, 1, opt_meth="pbe0")
    record_min("cl_minus_631pgs", "Cl-", [("Cl", [0.0, 0.0, 0.0])], "6-31+g*", True, -1, 0, 1, opt_meth="pbe0")
    record_min("ch3cl_631pgs", "CH3Cl", [
        ("C", [0.0, 0.0, -2.14]), ("Cl", [0.0, 0.0, 1.25]),
        ("H", [1.95, 0.0, -2.80]), ("H", [-0.975, 1.6887, -2.80]), ("H", [-0.975, -1.6887, -2.80]),
    ], "6-31+g*", True, 0, 0, 3, opt_meth="pbe0")
    record_min("ch3f_631pgs", "CH3F", [
        ("C", [0.0, 0.0, 1.60]), ("F", [0.0, 0.0, -1.06]),
        ("H", [1.95, 0.0, 2.25]), ("H", [-0.975, 1.6887, 2.25]), ("H", [-0.975, -1.6887, 2.25]),
    ], "6-31+g*", True, 0, 0, 3, opt_meth="pbe0")
    record_min("rc_f_ch3cl_631pgs", "[F-...CH3Cl]", [
        ("F", [3.303706565986459e-05, 0.0, -4.733428139843394]),
        ("C", [-1.150895092701332e-05, 0.0, -0.08803683686551544]),
        ("Cl", [-3.966839996955796e-06, 0.0, 3.4534537219606234]),
        ("H", [1.9540451943321662, 0.0, -0.6973321152517059]),
        ("H", [-0.9770313778030733, 1.6922601802744848, -0.6973283149992676]),
        ("H", [-0.9770313778031067, -1.6922601802743986, -0.6973283149993112]),
    ], "6-31+g*", True, -1, 0, 3, opt_meth="pbe0")
    record_min("pc_fch3_cl_631pgs", "[FCH3...Cl-]", [
        ("F", [2.01724e-05, 0.0, -2.7356772374]),
        ("C", [-3.43936e-05, 0.0, -0.0105198998]),
        ("Cl", [0.0001764987, 0.0, 6.0904330014]),
        ("H", [1.967071859, 0.0, 0.6519823356]),
        ("H", [-0.9836170682, 1.7035955257, 0.6518909]),
        ("H", [-0.9836170682, -1.7035955257, 0.6518909]),
    ], "6-31+g*", True, -1, 0, 3, opt_meth="pbe0")
    record_ts("ts_sn2_631pgs", "TS[F...CH3...Cl]-", [
        ("F", [2.3772189755491704e-05, 0.0, -3.922644565873754]),
        ("C", [-8.79227798505863e-06, 0.0, 0.056591964297039755]),
        ("Cl", [1.352849588144141e-05, 0.0, 3.975826306316562]),
        ("H", [2.0109471396558787, 0.0, -0.2599373450487564]),
        ("H", [-1.005487824031978, 1.7415456066201942, -0.2599181798451885]),
        ("H", [-1.0054878240315523, -1.7415456066179005, -0.2599181798459022]),
    ], "6-31+g*", True, -1, 0, 3, max_steps=12, opt_meth="pbe0",
        note="Optimized at PBE0/6-31+G* (pure GGA PBE collapses the pre-reactive Brauman barrier due to SIE); exact PBE/6-31+G* single points also recorded.")

    # Enforce strict Brauman double-well reaction-coordinate & energy ordering!
    def _pair_dist(key: str, i: int, j: int) -> float:
        g = sp_cache[key]["geometry_bohr"]
        return float(math.dist(g[i]["xyz_bohr"], g[j]["xyz_bohr"]))

    r_fc_rc, r_fc_ts, r_fc_pc = _pair_dist("rc_f_ch3cl_631pgs", 0, 1), _pair_dist("ts_sn2_631pgs", 0, 1), _pair_dist("pc_fch3_cl_631pgs", 0, 1)
    r_ccl_rc, r_ccl_ts, r_ccl_pc = _pair_dist("rc_f_ch3cl_631pgs", 1, 2), _pair_dist("ts_sn2_631pgs", 1, 2), _pair_dist("pc_fch3_cl_631pgs", 1, 2)
    assert r_fc_rc > r_fc_ts > r_fc_pc, f"Brauman R(F-C) ordering violated: {r_fc_rc}, {r_fc_ts}, {r_fc_pc}"
    assert r_ccl_rc < r_ccl_ts < r_ccl_pc, f"Brauman R(C-Cl) ordering violated: {r_ccl_rc}, {r_ccl_ts}, {r_ccl_pc}"
    assert sp_cache["ts_sn2_631pgs"]["e_pbe0_sp_eh"] > sp_cache["rc_f_ch3cl_631pgs"]["e_pbe0_sp_eh"]
    assert sp_cache["ts_sn2_631pgs"]["e_pbe0_sp_eh"] > sp_cache["pc_fch3_cl_631pgs"]["e_pbe0_sp_eh"]

    def rxn_summary(rid: str, label: str, reactants: list[str], products: list[str], ts_key: str | None = None,
                    rc_key: str | None = None, pc_key: str | None = None, note: str = "") -> dict[str, Any]:
        er_pbe = sum(sp_cache[k]["e_pbe_eh"] for k in reactants)
        ep_pbe = sum(sp_cache[k]["e_pbe_eh"] for k in products)
        er_pbe0 = sum(sp_cache[k]["e_pbe0_sp_eh"] for k in reactants)
        ep_pbe0 = sum(sp_cache[k]["e_pbe0_sp_eh"] for k in products)
        hr_corr = sum(sp_cache[k]["rrho_298k_1bar"]["h_total_corr_eh"] for k in reactants)
        hp_corr = sum(sp_cache[k]["rrho_298k_1bar"]["h_total_corr_eh"] for k in products)
        zr = sum(sp_cache[k]["rrho_298k_1bar"]["zpe_eh"] for k in reactants)
        zp = sum(sp_cache[k]["rrho_298k_1bar"]["zpe_eh"] for k in products)
        sr = sum(sp_cache[k]["rrho_298k_1bar"]["s_total_j_mol_k"] for k in reactants)
        sp_s = sum(sp_cache[k]["rrho_298k_1bar"]["s_total_j_mol_k"] for k in products)
        out: dict[str, Any] = {
            "id": rid,
            "reaction": label,
            "basis": sp_cache[reactants[0]]["basis"],
            "reactants": reactants,
            "products": products,
            "delta_e_pbe_kj_mol": (ep_pbe - er_pbe) * HARTREE_TO_KJ_MOL,
            "delta_e_pbe0_kj_mol": (ep_pbe0 - er_pbe0) * HARTREE_TO_KJ_MOL,
            "delta_h_0k_pbe_kj_mol": ((ep_pbe + zp) - (er_pbe + zr)) * HARTREE_TO_KJ_MOL,
            "delta_h_298k_pbe_kj_mol": ((ep_pbe + hp_corr) - (er_pbe + hr_corr)) * HARTREE_TO_KJ_MOL,
            "delta_h_298k_pbe0_kj_mol": ((ep_pbe0 + hp_corr) - (er_pbe0 + hr_corr)) * HARTREE_TO_KJ_MOL,
            "delta_s_298k_1bar_j_mol_k": sp_s - sr,
            "note": note,
        }
        if ts_key is not None:
            ts = sp_cache[ts_key]
            out["ts"] = ts_key
            out["ts_imaginary_freq_cm_inv"] = ts["imaginary_freq_cm_inv"]
            out["barrier_e_pbe_kj_mol"] = (ts["e_pbe_eh"] - er_pbe) * HARTREE_TO_KJ_MOL
            out["barrier_e_pbe0_kj_mol"] = (ts["e_pbe0_sp_eh"] - er_pbe0) * HARTREE_TO_KJ_MOL
            out["barrier_h_298k_pbe_kj_mol"] = ((ts["e_pbe_eh"] + ts["rrho_298k_1bar"]["h_total_corr_eh"]) - (er_pbe + hr_corr)) * HARTREE_TO_KJ_MOL
            out["barrier_h_298k_pbe0_kj_mol"] = ((ts["e_pbe0_sp_eh"] + ts["rrho_298k_1bar"]["h_total_corr_eh"]) - (er_pbe0 + hr_corr)) * HARTREE_TO_KJ_MOL
        if rc_key is not None and pc_key is not None and ts_key is not None:
            rc = sp_cache[rc_key]
            pc = sp_cache[pc_key]
            ts = sp_cache[ts_key]
            out["brauman_double_well"] = {
                "rc_key": rc_key,
                "pc_key": pc_key,
                "rc_r_fc_bohr": float(math.dist(rc["geometry_bohr"][0]["xyz_bohr"], rc["geometry_bohr"][1]["xyz_bohr"])),
                "ts_r_fc_bohr": float(math.dist(ts["geometry_bohr"][0]["xyz_bohr"], ts["geometry_bohr"][1]["xyz_bohr"])),
                "pc_r_fc_bohr": float(math.dist(pc["geometry_bohr"][0]["xyz_bohr"], pc["geometry_bohr"][1]["xyz_bohr"])),
                "rc_r_ccl_bohr": float(math.dist(rc["geometry_bohr"][1]["xyz_bohr"], rc["geometry_bohr"][2]["xyz_bohr"])),
                "ts_r_ccl_bohr": float(math.dist(ts["geometry_bohr"][1]["xyz_bohr"], ts["geometry_bohr"][2]["xyz_bohr"])),
                "pc_r_ccl_bohr": float(math.dist(pc["geometry_bohr"][1]["xyz_bohr"], pc["geometry_bohr"][2]["xyz_bohr"])),
                "rc_rel_reactants_pbe_kj_mol": (rc["e_pbe_eh"] - er_pbe) * HARTREE_TO_KJ_MOL,
                "rc_rel_reactants_pbe0_kj_mol": (rc["e_pbe0_sp_eh"] - er_pbe0) * HARTREE_TO_KJ_MOL,
                "central_barrier_ts_minus_rc_pbe_kj_mol": (ts["e_pbe_eh"] - rc["e_pbe_eh"]) * HARTREE_TO_KJ_MOL,
                "central_barrier_ts_minus_rc_pbe0_kj_mol": (ts["e_pbe0_sp_eh"] - rc["e_pbe0_sp_eh"]) * HARTREE_TO_KJ_MOL,
                "pc_rel_products_pbe_kj_mol": (pc["e_pbe_eh"] - ep_pbe) * HARTREE_TO_KJ_MOL,
                "pc_rel_products_pbe0_kj_mol": (pc["e_pbe0_sp_eh"] - ep_pbe0) * HARTREE_TO_KJ_MOL,
            }
        return out

    reactions = [
        rxn_summary("h2_plus_f", "H2 + F -> H + HF", ["h2_def2", "f_def2"], ["h_def2", "hf_def2"], "ts_h2_f_def2",
                    note="Strongly exothermic abstraction; PBE0 TS captures early barrier."),
        rxn_summary("sn2_f_ch3cl", "F- + CH3Cl -> FCH3 + Cl-", ["f_minus_631pgs", "ch3cl_631pgs"], ["ch3f_631pgs", "cl_minus_631pgs"],
                    "ts_sn2_631pgs", rc_key="rc_f_ch3cl_631pgs", pc_key="pc_fch3_cl_631pgs",
                    note="Gas-phase Brauman double-well SN2 profile with diffuse 6-31+G* basis."),
        rxn_summary("hcn_isom", "HCN <=> HNC", ["hcn_def2"], ["hnc_def2"], "ts_hcn_hnc_def2",
                    note="Classic unimolecular 1,2-H-shift isomerization."),
        rxn_summary("hcooh_dehydration", "HCOOH -> CO + H2O", ["hcooh_def2"], ["co_def2", "h2o_def2"], "ts_hcooh_dehyd_def2",
                    note="Formic acid dehydration channel."),
        rxn_summary("hcooh_dehydrogenation", "HCOOH -> CO2 + H2", ["hcooh_def2"], ["co2_def2", "h2_def2"], "ts_hcooh_dehydrog_def2",
                    note="Formic acid dehydrogenation channel."),
        rxn_summary("rwgs", "H2 + CO2 <=> H2O + CO", ["h2_def2", "co2_def2"], ["h2o_def2", "co_def2"], None,
                    note="Reverse water-gas shift (two-step via HCOOH dehydration/dehydrogenation intermediate TSs above!)."),
    ]

    dt = time.perf_counter() - t0
    print(f"[gen] ts_thermo_ref.json: {len(sp_cache)} stationary points, {len(reactions)} reactions computed in {dt:.2f}s")
    return {
        "schema": "fchem.r004.oracle_pack.v1",
        "pack_kind": "ts_thermo_ref",
        "epistemic_role": "offline_dev_oracle_only",
        "tool": "pyscf",
        "tool_version": pyscf.__version__,
        "tool_license": "Apache-2.0",
        "basis": "multi(def2-svp,6-31+g*)",
        "cart_or_sph": "per_entry_explicit",
        "grid_spec": "pyscf_level_4_treutler_ahlrichs_becke",
        "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
        "pbe_mu_value": pbe_mu,
        "convention_vector": {
            "cart_or_sph": "per_entry_explicit",
            "grid_level": "pyscf_level_4_treutler_ahlrichs_becke",
            "scf_conv_tol_eh": 1e-11,
            "pbe_mu_convention": f"libxc-{libxc_ver}:GGA_X_PBE",
            "pbe_mu_value": pbe_mu,
            "pbe0_sp_on_pbe_geom": True,
            "rrho_standard_pressures_pa": [100000.0, 101325.0],
            "rrho_temp_k": 298.15,
        },
        "generator_script": "probes/r004-abinitio/scripts/gen_pyscf_oracles.py",
        "generator_blake3": gen_b3,
        "input_blake3": blake3_bytes(canonical_json_bytes(sorted(sp_cache.keys()))),
        "codata_atomic_references": codata_atoms,
        "species": sp_cache,
        "reactions": reactions,
    }


def main() -> int:
    t_start = time.perf_counter()
    ORACLE_DIR.mkdir(parents=True, exist_ok=True)
    gen_b3 = blake3_file(SCRIPT_PATH)
    pbe_mu, libxc_ver = measure_libxc_pbe_mu()
    print(f"[gen] pyscf={pyscf.__version__} libxc={libxc_ver} mpmath={mpmath.__version__} numpy={np.__version__} scipy={scipy.__version__}")
    print(f"[gen] measured GGA_X_PBE mu = {pbe_mu:.16f}")
    print(f"[gen] generator blake3 = {gen_b3}")

    builders = [
        ("boys_ref.json", lambda: build_boys_ref(gen_b3)),
        ("integrals_ref.json", lambda: build_integrals_ref(gen_b3, pbe_mu, libxc_ver)),
        ("scf_dft_ref.json", lambda: build_scf_dft_ref(gen_b3, pbe_mu, libxc_ver)),
        ("grad_freq_ref.json", lambda: build_grad_freq_ref(gen_b3, pbe_mu, libxc_ver)),
        ("ts_thermo_ref.json", lambda: build_ts_thermo_ref(gen_b3, pbe_mu, libxc_ver)),
    ]

    total_bytes = 0
    rows = []
    for fname, fn in builders:
        obj = fn()
        size, digest = write_fixture(ORACLE_DIR / fname, obj)
        total_bytes += size
        rows.append((fname, obj["tool"], obj["tool_version"], obj["tool_license"], size, digest))
        print(f"[gen] wrote {fname:22s} {size:8d} B  {digest}", flush=True)

    assert total_bytes <= 5 * 1024 * 1024, f"total fixture size {total_bytes} > 5 MB!"

    manifest_lines = [
        "# Offline dev-only quantum oracle reference fixture manifest (FW-54.11; G-VV-CGO-01; ADR-125).",
        "# ZERO runtime dependency (NONGOAL-04). ZERO ORCA / LGPL / proprietary software (§18.1).",
        "# All entries carry epistemic_role = \"offline_dev_oracle_only\" and NEVER enter data/chemdb/.",
        "",
        'schema = "fchem.r004.oracle_manifest.v1"',
        'epistemic_role = "offline_dev_oracle_only"',
        'generator_script = "probes/r004-abinitio/scripts/gen_pyscf_oracles.py"',
        f'generator_blake3 = "{gen_b3}"',
        f'pyscf_version = "{pyscf.__version__}"',
        'pyscf_license = "Apache-2.0"',
        f'libxc_version = "{libxc_ver}"',
        f'mpmath_version = "{mpmath.__version__}"',
        'mpmath_license = "BSD-3-Clause"',
        f'numpy_version = "{np.__version__}"',
        f'scipy_version = "{scipy.__version__}"',
        f"pbe_mu_value = {pbe_mu:.16f}",
        f"total_fixture_bytes = {total_bytes}",
        f"max_allowed_bytes = {5 * 1024 * 1024}",
        "",
    ]
    for fname, tool, tver, tlic, size, digest in rows:
        manifest_lines.extend([
            "[[fixture]]",
            f'file = "{fname}"',
            f'tool = "{tool}"',
            f'tool_version = "{tver}"',
            f'tool_license = "{tlic}"',
            f"bytes = {size}",
            f'blake3 = "{digest}"',
            "",
        ])
    manifest_path = ORACLE_DIR / "MANIFEST.toml"
    manifest_bytes = ("\n".join(manifest_lines)).encode("utf-8")
    manifest_path.write_bytes(manifest_bytes)
    mb3 = blake3_bytes(manifest_bytes)
    elapsed = time.perf_counter() - t_start
    print(f"[gen] MANIFEST.toml ({len(manifest_bytes)} B) {mb3}")
    print(f"[gen] TOTAL={total_bytes} B ({total_bytes / 1024:.1f} KiB <= 5120 KiB) in {elapsed:.1f}s")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
