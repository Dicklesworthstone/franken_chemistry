#!/usr/bin/env python3
"""Pre-registered structure-to-transfer model and scorer for fc-bd-001-ib43d.

Tests whether liquid transfer distinguishes o-, m-, and p-terphenyl connectivity
at matched molality (and infinite dilution) in common solvent pairs, prioritizing
1,4-dioxane relative to benzene.

Strict scientific discipline:
- All predictions are computed from locked group tables (Original & Dortmund UNIFAC)
  and zero-parameter 3D molecular geometry (Bondi vdW radii + Fibonacci-sphere SASA +
  steric/conjugation dihedral minimization).
- Zero parameters are fitted to Sugiura & Ogawa (2009) or any terphenyl solution data.
- Equal group-count comparators (Ideal, Original UNIFAC, Dortmund UNIFAC) predict
  identically 0.000 kJ/mol for every isomer contrast at matched molality.
- Forecast SHA-256 and scoring rules must be locked BEFORE searching or revealing any
  independently held terphenyl dataset.
"""

from __future__ import annotations

from dataclasses import dataclass
from hashlib import sha256
from html import unescape
import json
import math
from pathlib import Path
import re
import sys
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from thermal_activity import _DortmundGroups, _partial_excess_heat, check_binary_tangent, liquid_properties
from mixing import Mixture
from thermal_estimates import R, check, report

UNIFAC_ALLOWED_SHA256 = {
    "3c876c0e64f614adee34e3bfac72abbb86bf2151dd404ef9d70d99958cc3e9ad",
    "940bf1a4d54272e1bf15b1a71b5f820c411c866b1e87cc7b09c0882fdf4285cb",
}
DORTMUND_ALLOWED_SHA256 = {
    "a98af35e11f95298065890aef88af36d24b05950427ff16492774a69dd271f70",
    "79735df3df3cc3b9de002f15b319bb7111cc3e259605ef7e6df7338bdf4af5fc",
}


def load_ddbst_tables(
    unifac_path: Path = Path("quarantine/unifac.html"),
    dortmund_path: Path = Path("quarantine/dortmund.html"),
) -> tuple[dict[str, Any], dict[str, str]]:
    """Parse locked Original UNIFAC and Dortmund UNIFAC parameter tables from DDBST HTML."""
    u_raw = unifac_path.read_bytes()
    d_raw = dortmund_path.read_bytes()
    u_sha = sha256(u_raw).hexdigest()
    d_sha = sha256(d_raw).hexdigest()
    check(u_sha in UNIFAC_ALLOWED_SHA256, f"unpinned unifac.html sha256={u_sha}")
    check(d_sha in DORTMUND_ALLOWED_SHA256, f"unpinned dortmund.html sha256={d_sha}")

    # Original UNIFAC subgroups & pairwise interaction_K
    orig_groups_spec = {
        "CH3": "[1]CH2", "CH2": "[1]CH2", "ACH": "[3]ACH", "AC": "[3]ACH",
        "CH2O": "[13]CH2O", "CHCL3": "[23]CCL3",
    }
    main_of = {k: re.fullmatch(r"\[([0-9]+)\].+", v)[1] for k, v in orig_groups_spec.items()}
    orig_sub: dict[str, list[Any]] = {}
    orig_int: dict[str, dict[str, float]] = {m: {} for m in sorted(set(main_of.values()))}
    u_page = u_raw.decode("utf-8")
    for row in re.findall(r"<tr\b[^>]*>(.*?)</tr>", u_page, re.S):
        cells = [unescape(c).strip() for c in re.findall(r"<td\b[^>]*>(.*?)</td>", row, re.S)]
        if len(cells) == 5 and cells[1] in orig_groups_spec:
            _, name, group, r, q = cells
            check(orig_groups_spec[name] == group and name not in orig_sub, f"ambiguous UNIFAC subgroup {name}")
            orig_sub[name] = [main_of[name], float(r), float(q)]
        if len(cells) == 4 and all(k in orig_int for k in cells[:2]):
            a, b, ab, ba = cells
            check(a != b and a not in orig_int[b], f"duplicate UNIFAC pair {a},{b}")
            orig_int[a][b], orig_int[b][a] = float(ab), float(ba)
    check(orig_sub.keys() == orig_groups_spec.keys(), "missing Original UNIFAC subgroups")

    # Dortmund UNIFAC subgroups & temperature-dependent polynomials
    dort_spec = {
        "CH3": "1", "CH2": "1", "ACH": "3", "AC": "3",
        "CY-CH2": "42", "CY-CH2O": "43", "CHCL3": "45",
    }
    dort_sub: dict[str, list[Any]] = {}
    dort_int: dict[str, dict[str, list[float]]] = {m: {} for m in sorted(set(dort_spec.values()))}
    d_page = d_raw.decode("utf-8")
    for row in re.findall(r"<tr\b[^>]*>(.*?)</tr>", d_page, re.S):
        c = [unescape(cell).strip() for cell in re.findall(r"<td\b[^>]*>(.*?)</td>", row, re.S)]
        if len(c) == 6 and c[1] in dort_spec:
            _, name, main, _, r, q = c
            check(main == dort_spec[name] and name not in dort_sub, f"ambiguous Dortmund subgroup {name}")
            dort_sub[name] = [main, float(r), float(q)]
        if len(c) == 8 and c[0] in dort_int and c[1] in dort_int:
            i, j = c[:2]
            check(i != j and j not in dort_int[i], f"duplicate Dortmund pair {i},{j}")
            for a, b, values in ((i, j, c[2:5]), (j, i, c[5:8])):
                check(values[0] and (values[1] or not values[2]), f"incomplete Dortmund polynomial {a},{b}")
                dort_int[a][b] = [float(v or 0) for v in values]
    check(dort_sub.keys() == dort_spec.keys(), "missing Dortmund subgroups")

    tables = {
        "original": {"subgroups": orig_sub, "interaction_K": orig_int},
        "dortmund": {"model": "dortmund", "subgroups": dort_sub, "interaction_K": dort_int},
    }
    return tables, {"unifac_html_sha256": u_sha, "dortmund_html_sha256": d_sha}

# Standard aromatic geometry (Angstrom) and Bondi (1964) van der Waals radii (Angstrom).
R_CC_AROM = 1.395
R_CC_INTER = 1.485
R_CH = 1.085
BONDI_R = {"C": 1.70, "H": 1.20}

# Standard generic OPLS-AA aromatic nonbonded LJ parameters (Jorgensen et al., 1996)
# used solely to find steric-minimum gas/solution inter-ring dihedral angles
# (zero fitting to terphenyl solution or transfer measurements):
#   C(arom): sigma = 3.55 A, epsilon = 0.29288 kJ/mol (0.070 kcal/mol)
#   H(arom): sigma = 2.42 A, epsilon = 0.12552 kJ/mol (0.030 kcal/mol)
# Plus biphenyl-like pi-conjugation torsional barrier V2 = 8.4 kJ/mol (2.0 kcal/mol)
# favouring coplanarity: E_conj(phi) = 0.5 * V2 * (1 - cos(2 * phi)).
LJ_SIGMA = {"C": 3.55, "H": 2.42}
LJ_EPS_KJ = {"C": 0.29288, "H": 0.12552}
V2_CONJ_KJ = 8.4

ISOMERS = ("o-terphenyl", "m-terphenyl", "p-terphenyl")
ISOMER_META = {
    "o-terphenyl": {"inchikey_prefix": "OIAQMFOKAXHPNH", "attach_vertices": (0, 1)},
    "m-terphenyl": {"inchikey_prefix": "YJTKZCDBKVTVBY", "attach_vertices": (0, 2)},
    "p-terphenyl": {"inchikey_prefix": "XJKSTNDFUHDPQJ", "attach_vertices": (0, 3)},
}

# Candidate solvents present in the already-locked Dortmund & Original UNIFAC tables
# (zero new empirical parameters introduced).
SOLVENT_SPECS = {
    "benzene":     {"mass": 78.11184, "orig": {"ACH": 6}, "dort": {"ACH": 6}, "probe_A": 1.40},
    "1,4-dioxane": {"mass": 88.10512, "orig": {"CH2": 2, "CH2O": 2}, "dort": {"CY-CH2": 2, "CY-CH2O": 2}, "probe_A": 1.40},
    "cyclohexane": {"mass": 84.15948, "orig": {"CH2": 6}, "dort": {"CY-CH2": 6}, "probe_A": 1.40},
    "chloroform":  {"mass": 119.3776, "orig": {"CHCL3": 1}, "dort": {"CHCL3": 1}, "probe_A": 1.40},
    "heptane":     {"mass": 100.20194, "orig": {"CH3": 2, "CH2": 5}, "dort": {"CH3": 2, "CH2": 5}, "probe_A": 1.40},
}


def _vadd(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def _vsub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def _vscale(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def _vdot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _vcross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def _vnorm(a):
    return math.sqrt(_vdot(a, a))


def _vunit(a):
    n = _vnorm(a)
    return (a[0] / n, a[1] / n, a[2] / n)


def _rodrigues(vec, axis, rad):
    k = _vunit(axis)
    c = math.cos(rad)
    s = math.sin(rad)
    kd = _vdot(k, vec)
    cr = _vcross(k, vec)
    return (
        vec[0] * c + cr[0] * s + k[0] * kd * (1.0 - c),
        vec[1] * c + cr[1] * s + k[1] * kd * (1.0 - c),
        vec[2] * c + cr[2] * s + k[2] * kd * (1.0 - c),
    )


def build_terphenyl_coords(isomer: str, phi1_deg: float, phi2_deg: float) -> list[tuple[str, int, tuple[float, float, float]]]:
    """Build exact 3D coordinates (element, ring_id, (x,y,z)) for a terphenyl isomer.

    Central ring (ring_id=0) lies in the xy-plane centered at the origin with
    regular hexagonal vertices k=0..5 at angle k*60 deg.
    Outer rings (ring_id=1, 2) attach at ISOMER_META[isomer]['attach_vertices']
    along the outward radial C-C inter-ring bond of length R_CC_INTER, twisted by
    dihedral angles phi1_deg and phi2_deg around their respective inter-ring bond axes.
    """
    check(isomer in ISOMER_META, f"unknown terphenyl isomer: {isomer}")
    attach = set(ISOMER_META[isomer]["attach_vertices"])
    atoms: list[tuple[str, int, tuple[float, float, float]]] = []

    # Central ring carbons and non-substituted hydrogens
    ring0_c = []
    for k in range(6):
        ang = math.radians(60.0 * k)
        u = (math.cos(ang), math.sin(ang), 0.0)
        c_pos = _vscale(u, R_CC_AROM)
        ring0_c.append((c_pos, u))
        atoms.append(("C", 0, c_pos))
        if k not in attach:
            atoms.append(("H", 0, _vadd(c_pos, _vscale(u, R_CH))))

    # Attach two outer phenyl rings
    for idx, (k, phi_deg) in enumerate(zip(ISOMER_META[isomer]["attach_vertices"], (phi1_deg, phi2_deg), strict=True), start=1):
        c_attach, u = ring0_c[k]
        # Axis of outer ring along u; in-plane perpendicular v_inplane = (-u_y, u_x, 0)
        v0 = (-u[1], u[0], 0.0)
        # Pivot carbon C1' of outer ring is at c_attach + R_CC_INTER * u
        c1_prime = _vadd(c_attach, _vscale(u, R_CC_INTER))
        center_prime = _vadd(c1_prime, _vscale(u, R_CC_AROM))
        phi = math.radians(phi_deg)
        for m in range(6):
            # m=0 is the ipso carbon (pointing back along -u from center_prime)
            local_ang = math.radians(60.0 * m)
            radial_plane = _vadd(_vscale(u, -math.cos(local_ang)), _vscale(v0, math.sin(local_ang)))
            radial_rot = _rodrigues(radial_plane, u, phi)
            pos_c = _vadd(center_prime, _vscale(radial_rot, R_CC_AROM))
            atoms.append(("C", idx, pos_c))
            if m != 0:
                atoms.append(("H", idx, _vadd(pos_c, _vscale(radial_rot, R_CH))))

    check(len(atoms) == 32, "terphenyl must have 32 atoms (C18H14)")
    return atoms


def inter_ring_energy_kj(atoms: list[tuple[str, int, tuple[float, float, float]]], phi1_deg: float, phi2_deg: float) -> float:
    """Inter-ring nonbonded OPLS-AA LJ energy + conjugation barrier (kJ/mol).

    Only pairs on distinct rings are summed (intra-ring geometry is rigid).
    Applies standard OPLS-AA topological scaling (Jorgensen et al. 1996):
    - 1-2 inter-ring bond (C-C, 1.485 A) and 1-3 angle pairs (C-C, ~2.50 A): excluded (0.0)
    - 1-4 dihedral pairs (ortho C-C across inter-ring bond, ~2.8-3.7 A between ring 0 and outer ring): 0.5
    - 1-5+ pairs (all H-H, C-H, and ring1-ring2 pairs): 1.0
    """
    e_lj = 0.0
    n = len(atoms)
    for i in range(n):
        el_i, r_i, p_i = atoms[i]
        for j in range(i + 1, n):
            el_j, r_j, p_j = atoms[j]
            if r_i == r_j:
                continue
            d = _vnorm(_vsub(p_i, p_j))
            # Exclude 1-2 inter-ring C-C (1.485 A) and 1-3 C-C-C (~2.495 A)
            if el_i == "C" and el_j == "C" and d < 2.55 and (r_i == 0 or r_j == 0):
                continue
            if d < 0.5:
                return 1e12
            # Standard OPLS-AA 1-4 scaling (0.5) for ortho C-C across the central-to-outer inter-ring bond
            # (In biphenyl/terphenyl geometry, the 1-4 C2-C2' distance ranges 2.91 A at 0 deg to 3.74 A at 90 deg,
            # while 1-5 C2-C3' is >= 4.2 A; for r_i=1, r_j=2 all contacts are >= 1-5.)
            scale_14 = 0.5 if (el_i == "C" and el_j == "C" and (r_i == 0 or r_j == 0) and d < 3.85) else 1.0
            sig = math.sqrt(LJ_SIGMA[el_i] * LJ_SIGMA[el_j])
            eps = math.sqrt(LJ_EPS_KJ[el_i] * LJ_EPS_KJ[el_j])
            sr = sig / d
            sr6 = sr ** 6
            e_lj += scale_14 * 4.0 * eps * (sr6 * sr6 - sr6)
    e_conj = 0.5 * V2_CONJ_KJ * ((1.0 - math.cos(2.0 * math.radians(phi1_deg))) + (1.0 - math.cos(2.0 * math.radians(phi2_deg))))
    return e_lj + e_conj


def optimize_dihedrals(isomer: str) -> tuple[float, float, float]:
    """Deterministic coarse-to-fine grid search for steric minimum (phi1, phi2) in [0, 180) deg."""
    best = (1e18, 45.0, 45.0)
    # Coarse 5-degree scan (exploit symmetry phi1 in [0, 90], phi2 in [0, 180))
    for p1 in range(0, 91, 5):
        for p2 in range(0, 180, 5):
            e = inter_ring_energy_kj(build_terphenyl_coords(isomer, float(p1), float(p2)), float(p1), float(p2))
            if e < best[0]:
                best = (e, float(p1), float(p2))
    # Fine 0.5-degree refinement around best
    _, b1, b2 = best
    for i1 in range(-10, 11):
        p1 = b1 + 0.5 * i1
        for i2 in range(-10, 11):
            p2 = b2 + 0.5 * i2
            e = inter_ring_energy_kj(build_terphenyl_coords(isomer, p1, p2), p1, p2)
            if e < best[0]:
                best = (e, p1, p2)
    return best[1], best[2], best[0]


def _fibonacci_sphere(n_points: int) -> list[tuple[float, float, float]]:
    golden = math.pi * (3.0 - math.sqrt(5.0))
    pts = []
    for i in range(n_points):
        y = 1.0 - (2.0 * i + 1.0) / n_points
        rad = math.sqrt(max(0.0, 1.0 - y * y))
        theta = golden * i
        pts.append((math.cos(theta) * rad, y, math.sin(theta) * rad))
    return pts


def compute_sasa_A2(atoms: list[tuple[str, int, tuple[float, float, float]]], probe_A: float, n_points: int = 1024) -> float:
    """Deterministic Shrake-Rupley SASA (A^2) using Fibonacci-sphere quadrature."""
    sphere = _fibonacci_sphere(n_points)
    radii = [BONDI_R[el] + probe_A for el, _, _ in atoms]
    radii_sq = [r * r for r in radii]
    pos = [p for _, _, p in atoms]
    total = 0.0
    for i, (pi, ri) in enumerate(zip(pos, radii, strict=True)):
        # Neighbor list of overlapping spheres
        nbrs = []
        for j, (pj, rj) in enumerate(zip(pos, radii, strict=True)):
            if i == j:
                continue
            dx, dy, dz = pi[0] - pj[0], pi[1] - pj[1], pi[2] - pj[2]
            if dx * dx + dy * dy + dz * dz < (ri + rj) ** 2:
                nbrs.append((pj[0], pj[1], pj[2], radii_sq[j]))
        exposed = 0
        for ux, uy, uz in sphere:
            qx = pi[0] + ri * ux
            qy = pi[1] + ri * uy
            qz = pi[2] + ri * uz
            buried = False
            for nx, ny, nz, r2 in nbrs:
                dx, dy, dz = qx - nx, qy - ny, qz - nz
                if dx * dx + dy * dy + dz * dz < r2:
                    buried = True
                    break
            if not buried:
                exposed += 1
        total += 4.0 * math.pi * ri * ri * (exposed / n_points)
    return total


def geometry_profile(probe_radii_A: tuple[float, ...] = (0.0, 1.4, 2.0, 2.6)) -> dict[str, Any]:
    """Compute zero-parameter 3D geometry & SASA ratios across probe radii."""
    out: dict[str, Any] = {}
    for iso in ISOMERS:
        p1, p2, e_min = optimize_dihedrals(iso)
        coords = build_terphenyl_coords(iso, p1, p2)
        sasa = {f"{r:.1f}": round(compute_sasa_A2(coords, r), 4) for r in probe_radii_A}
        out[iso] = {
            "phi1_deg": p1,
            "phi2_deg": p2,
            "inter_ring_energy_kJ_mol": round(e_min, 4),
            "sasa_A2": sasa,
        }
    # Ratios relative to p-terphenyl (the uncrowded linear reference)
    for iso in ISOMERS:
        out[iso]["sasa_ratio_vs_para"] = {
            r_key: round(out[iso]["sasa_A2"][r_key] / out["p-terphenyl"]["sasa_A2"][r_key], 6)
            for r_key in out[iso]["sasa_A2"]
        }
    return out


def _dortmund_scaled_params(base_params: dict[str, Any], scale_q: float) -> dict[str, Any]:
    """Scale solute aromatic subgroup surface parameters Q by geometric SASA ratio.

    Only the solute's dedicated group labels ('S_ACH', 'S_AC') are scaled so the
    solvent's own aromatic subgroups ('ACH' in benzene) remain completely untouched!
    Interaction parameters use the exact same main-group id ('3') as ACH/AC.
    """
    sub = dict(base_params["subgroups"])
    ach = sub["ACH"]
    ac = sub["AC"]
    sub["S_ACH"] = [ach[0], ach[1], ach[2] * scale_q]
    sub["S_AC"] = [ac[0], ac[1], ac[2] * scale_q]
    return {"model": base_params["model"], "subgroups": sub, "interaction_K": base_params["interaction_K"]}


def transfer_properties(
    solvent_name: str,
    ref_solvent_name: str,
    molality: float,
    temp_K: float,
    dort_params: dict[str, Any],
    orig_params: dict[str, Any],
    scale_q: float = 1.0,
) -> dict[str, dict[str, float]]:
    """Compute transfer enthalpy (kJ/mol) and transfer excess Gibbs energy (kJ/mol)
    from ref_solvent -> solvent at matched molality and temperature.

    For Dortmund/Original UNIFAC at matched molality:
      Delta_H_tr = h^E_integral(solvent) - h^E_integral(ref_solvent)
      Delta_G_tr_molality = RT * [ln(gamma_x(solvent)) - ln(gamma_x(ref_solvent))
                                  + ln(M_ref / M_solv * (1 + b*M_solv/1000) / (1 + b*M_ref/1000))]
      Delta_G_tr_molefrac = RT * [ln(gamma_x(solvent)) - ln(gamma_x(ref_solvent))]
    """
    def eval_one(solv_key: str, model_key: str, params: dict[str, Any], scaled: bool) -> tuple[float, float, float]:
        spec = SOLVENT_SPECS[solv_key]
        mass = spec["mass"]
        x = molality / (molality + 1000.0 / mass)
        if not scaled:
            counts = {"terphenyl": {"ACH": 14, "AC": 4}, solv_key: spec[model_key]}
            res = liquid_properties(["terphenyl", solv_key], 101325.0, x, temp_K, counts, params)
            return res["integral_excess_H_per_mol_first"] / 1000.0, res["ln_gamma"][0], x
        use_params = _dortmund_scaled_params(params, scale_q)
        c_list = [{"S_ACH": 14, "S_AC": 4}, spec[model_key]]
        active_sub = {k: use_params["subgroups"][k] for row in c_list for k in row}
        keys = {v[0] for v in active_sub.values()}
        active_int = {i: {j: use_params["interaction_K"][i][j] for j in keys if i != j} for i in keys}
        bulk = Mixture(counts=c_list, subgroups=active_sub, interaction_K=active_int, model="dortmund")
        groups = _DortmundGroups(bulk, temp_K)
        profile = bulk.at(temp_K)
        check_binary_tangent(x, groups, temp_K, profile)
        z = [x, 1.0 - x]
        ln_g = groups.log_gamma(z, temp_K)[0]
        _, h_j_mol, _ = profile(z)
        h_kj = (h_j_mol / x) / 1000.0
        return h_kj, ln_g, x

    h_d_s, lng_d_s, x_s = eval_one(solvent_name, "dort", dort_params, False)
    h_d_r, lng_d_r, x_r = eval_one(ref_solvent_name, "dort", dort_params, False)
    h_o_s, lng_o_s, _ = eval_one(solvent_name, "orig", orig_params, False)
    h_o_r, lng_o_r, _ = eval_one(ref_solvent_name, "orig", orig_params, False)
    h_g_s, lng_g_s, _ = eval_one(solvent_name, "dort", dort_params, True)
    h_g_r, lng_g_r, _ = eval_one(ref_solvent_name, "dort", dort_params, True)

    rt_kj = R * temp_K / 1000.0
    # Ideal molality conversion term RT ln(x_s / x_r) cancels between isomers at matched molality!
    dg_ideal_molality = rt_kj * math.log(x_s / x_r)

    return {
        "ideal": {
            "dH_tr_kJ_mol": 0.0,
            "dG_tr_molefrac_kJ_mol": 0.0,
            "dG_tr_molality_kJ_mol": round(dg_ideal_molality, 6),
        },
        "original_unifac": {
            "dH_tr_kJ_mol": round(h_o_s - h_o_r, 6),
            "dG_tr_molefrac_kJ_mol": round(rt_kj * (lng_o_s - lng_o_r), 6),
            "dG_tr_molality_kJ_mol": round(rt_kj * (lng_o_s - lng_o_r) + dg_ideal_molality, 6),
        },
        "dortmund_unifac": {
            "dH_tr_kJ_mol": round(h_d_s - h_d_r, 6),
            "dG_tr_molefrac_kJ_mol": round(rt_kj * (lng_d_s - lng_d_r), 6),
            "dG_tr_molality_kJ_mol": round(rt_kj * (lng_d_s - lng_d_r) + dg_ideal_molality, 6),
        },
        "dortmund_sasa_3d": {
            "dH_tr_kJ_mol": round(h_g_s - h_g_r, 6),
            "dG_tr_molefrac_kJ_mol": round(rt_kj * (lng_g_s - lng_g_r), 6),
            "dG_tr_molality_kJ_mol": round(rt_kj * (lng_g_s - lng_g_r) + dg_ideal_molality, 6),
        },
    }


def pre_register_forecast(
    temp_K: float = 298.15,
    molalities: tuple[float, ...] = (0.001, 0.01),
    probe_A: float = 1.4,
    solvents: tuple[str, ...] = ("1,4-dioxane", "cyclohexane", "chloroform", "heptane"),
    ref_solvent: str = "benzene",
    unifac_path: Path = Path("quarantine/unifac.html"),
    dortmund_path: Path = Path("quarantine/dortmund.html"),
) -> dict[str, Any]:
    """Generate the complete pre-reveal forecast packet before searching any new data."""
    tabs, table_digests = load_ddbst_tables(unifac_path, dortmund_path)
    geom = geometry_profile(probe_radii_A=(0.0, 1.4, 2.0, 2.6))
    probe_key = f"{probe_A:.1f}"

    predictions: list[dict[str, Any]] = []
    for solv in solvents:
        for b in molalities:
            per_isomer = {}
            for iso in ISOMERS:
                ratio = geom[iso]["sasa_ratio_vs_para"][probe_key]
                per_isomer[iso] = transfer_properties(
                    solv, ref_solvent, b, temp_K, tabs["dortmund"], tabs["original"], scale_q=ratio
                )
            # Pairwise isomer contrasts: (o - m), (o - p), (m - p)
            contrasts = {}
            for a, c, label in (
                ("o-terphenyl", "m-terphenyl", "o_minus_m"),
                ("o-terphenyl", "p-terphenyl", "o_minus_p"),
                ("m-terphenyl", "p-terphenyl", "m_minus_p"),
            ):
                contrasts[label] = {
                    arm: {
                        prop: round(per_isomer[a][arm][prop] - per_isomer[c][arm][prop], 6)
                        for prop in ("dH_tr_kJ_mol", "dG_tr_molefrac_kJ_mol", "dG_tr_molality_kJ_mol")
                    }
                    for arm in ("ideal", "original_unifac", "dortmund_unifac", "dortmund_sasa_3d")
                }
            predictions.append({
                "solvent": solv,
                "reference_solvent": ref_solvent,
                "temperature_K": temp_K,
                "molality_mol_kg": b,
                "per_isomer": per_isomer,
                "isomer_contrasts": contrasts,
            })

    scoring_rule = {
        "bead": "fc-bd-001-ib43d",
        "long_range_goal": "mem_01MA5ZJWVRETGB2D63SX0VF07H",
        "prior_exposure": (
            "Sugiura & Ogawa (2009) J. Chem. Thermodyn. 41:1012-1017 "
            "(10.1016/j.jct.2009.06.001) previously exposed in fc-bd-001-rtit2. "
            "Excluded from independent test scoring; zero parameters fitted to it."
        ),
        "eligibility_requirements": [
            "Independent publication/source distinct from Sugiura & Ogawa (2009).",
            "At least two (ideally all three) of o-, m-, p-terphenyl in a common solvent pair (prioritizing 1,4-dioxane vs benzene).",
            "Matched molality (or explicit infinite-dilution limit) at declared T and P.",
            "Declared initial solid crystal form (or direct liquid-liquid / vapor-liquid transfer free of crystal form), reference state convention, replicates, and uncertainty.",
            "Lawful rights-clean primary source.",
        ],
        "decisive_test": (
            "On every eligible isomer contrast (o-m, o-p, m-p) at matched molality, "
            "compare (1) equal-group-count null (Ideal / Original UNIFAC / Dortmund UNIFAC = 0.000 kJ/mol) "
            "against (2) zero-parameter 3D SASA-scaled Dortmund (dortmund_sasa_3d). "
            "Primary hypothesis H_SASA wins only if it predicts the correct sign on >=2/3 isomer contrasts, "
            "achieves MAE < equal-group-count null MAE on eligible contrasts, and has MAE <= 0.50 kJ/mol "
            "on transfer contrasts (or within combined expanded uncertainty bands). "
            "Any significant non-zero isomer contrast with opposite sign to dortmund_sasa_3d falsifies pure "
            "steric-surface-shielding and points to local electrostatic/quadrupole or conformational solvation."
        ),
        "no_claim": (
            "Estimated calculation with zero scientific grant; absence of qualifying independent "
            "matched-molality data is recorded honestly as an experimental/data gap, never filled by "
            "post-hoc fitting or re-scoring Sugiura & Ogawa (2009)."
        ),
    }

    return report(
        bead="fc-bd-001-ib43d",
        probe_A=probe_A,
        table_digests=table_digests,
        geometry=geom,
        predictions=predictions,
        scoring_rule=scoring_rule,
        basis="Pre-reveal zero-parameter 3D SASA + locked Dortmund/Original UNIFAC forecast for terphenyl isomer liquid transfer.",
    )


def canonical_hash(obj: dict[str, Any]) -> str:
    payload = json.dumps(obj, sort_keys=True, separators=(",", ":")).encode("utf-8")
    return sha256(payload).hexdigest()


if __name__ == "__main__":
    pkt = pre_register_forecast()
    digest = canonical_hash(pkt)
    if "--summary" in sys.argv[1:]:
        print(f"forecast_sha256={digest}")
        for iso in ISOMERS:
            g = pkt["geometry"][iso]
            print(f"  {iso}: phi=({g['phi1_deg']}, {g['phi2_deg']}) deg, SASA(1.4A)={g['sasa_A2']['1.4']} A^2, ratio={g['sasa_ratio_vs_para']['1.4']}")
        for row in pkt["predictions"]:
            if row["molality_mol_kg"] == 0.01:
                c = row["isomer_contrasts"]
                d0 = row["per_isomer"]["p-terphenyl"]["dortmund_unifac"]
                print(
                    f"  {row['solvent']} vs {row['reference_solvent']} (b=0.01): "
                    f"Dortmund(p) dH={d0['dH_tr_kJ_mol']:+.4f} dG_x={d0['dG_tr_molefrac_kJ_mol']:+.4f} | "
                    f"SASA3D o-p dH={c['o_minus_p']['dortmund_sasa_3d']['dH_tr_kJ_mol']:+.4f} "
                    f"dG_x={c['o_minus_p']['dortmund_sasa_3d']['dG_tr_molefrac_kJ_mol']:+.4f} | "
                    f"o-m dH={c['o_minus_m']['dortmund_sasa_3d']['dH_tr_kJ_mol']:+.4f} "
                    f"m-p dH={c['m_minus_p']['dortmund_sasa_3d']['dH_tr_kJ_mol']:+.4f}"
                )
    else:
        sys.stdout.write(json.dumps({"forecast_sha256": digest, **pkt}, sort_keys=True, indent=2) + "\n")
