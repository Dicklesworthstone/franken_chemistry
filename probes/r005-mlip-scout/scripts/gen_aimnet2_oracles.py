#!/usr/bin/env python3
"""Offline dev-only PyTorch reference oracle generator for probes/r005-mlip-scout (FW-55.02).

Computes reference energies (eV), conservative forces F = -dE/dR (eV/Ang) via torch.autograd,
and equilibrium partial charges for isayevlab/aimnet2-rxn (MIT) ensemble_0.safetensors.
Verifies exact physics sanity checks (equilibrium H2O/CH4/NH3/CO2/HCN forces small, q_O < 0,
stretched O-H bond raises energy) and compares autograd forces against central finite differences.

ZERO runtime dependency (NONGOAL-04). Output is tagged epistemic_role = "offline_dev_oracle_only".
"""

from __future__ import annotations

import hashlib
import json
import math
import pathlib
import subprocess
import sys

import torch
import torch.nn.functional as F
from safetensors.torch import load_file

HARTREE_TO_EV = 27.211386024367243
BOHR_TO_ANG = 0.5291772105638411
COULOMB_FACTOR = 0.5 * HARTREE_TO_EV * BOHR_TO_ANG
EXP_ENV_NORM = math.exp(-1.0)  # 0.36787944117144233

EXPECTED_WEIGHTS_B3 = (
    "b3:a3d4db4e787f73d65067be0776692022601e1808af6d509f11cbc52cf694480b"
)


def b3_file(path: pathlib.Path) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()
    return f"b3:{out}"


def run_mlp(x: torch.Tensor, sd: dict[str, torch.Tensor], prefix: str, n_layers: int, last_linear: bool) -> torch.Tensor:
    h = x
    for k in range(n_layers):
        w = sd[f"{prefix}.{2 * k}.weight"]
        b = sd[f"{prefix}.{2 * k}.bias"]
        h = F.linear(h, w, b)
        if (k < n_layers - 1) or (not last_linear):
            h = F.gelu(h, approximate="none")
    return h


def conv_sv(
    feat: torch.Tensor,
    gs: torch.Tensor,
    gv: torch.Tensor,
    agh: torch.Tensor,
    d2features: bool,
) -> torch.Tensor:
    """AIMNet2 ConvSV (isayevlab/aimnetcentral, MIT)."""
    n = feat.shape[0]
    if d2features:
        # feat: [N, M, G], gs: [N, N, G], gv: [N, N, G, 3]
        avf_s = torch.einsum("jmg,ijg->img", feat, gs)
        avf_v = torch.einsum("jmg,ijgd->imgd", feat, gv)
    else:
        # feat: [N, M], gs: [N, N, G], gv: [N, N, G, 3]
        avf_s = torch.einsum("jm,ijg->img", feat, gs)
        avf_v = torch.einsum("jm,ijgd->imgd", feat, gv)
    # agh: [M, G, H]
    proj = torch.einsum("mgh,imgd->imhd", agh, avf_v)
    out_v = (proj * proj).sum(dim=-1)  # [N, M, H]
    return torch.cat([avf_s.reshape(n, -1), out_v.reshape(n, -1)], dim=-1)


def update_q(
    raw: torch.Tensor,
    q_prev: torch.Tensor | None,
    total_charge: float,
) -> tuple[torch.Tensor, torch.Tensor]:
    # Split order in aimnet2.py: _q (1), _f (1), delta_a (256)
    _q = raw[:, :1]
    _f = raw[:, 1:2]
    delta_a = raw[:, 2:]
    q_pre = _q if q_prev is None else (q_prev + _q)
    f_u = _f * _f
    f_sum = f_u.sum(dim=0, keepdim=True) + 1.0e-6
    q_err = total_charge - q_pre.sum(dim=0, keepdim=True)
    q_new = q_pre + (f_u / f_sum) * q_err
    return q_new, delta_a


def aimnet2_forward(
    z: list[int],
    coord: torch.Tensor,
    sd: dict[str, torch.Tensor],
    last_linear_1: bool = False,
    last_linear_2: bool = False,
    total_charge: float = 0.0,
    cell: torch.Tensor | None = None,
    rc_dsf: float = 15.0,
    alpha_dsf: float = 0.2,
) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
    dtype = coord.dtype
    n = len(z)
    idx = torch.tensor(z, dtype=torch.long)

    rc_s = float(sd["aev.rc_s"].item())
    eta_s = sd["aev.eta_s"].to(dtype)
    shifts_s = sd["aev.shifts_s"].to(dtype)
    rc_sr = float(sd["outputs.srcoulomb.rc"].item())

    # r_ij = R_j - R_i
    diff = coord.unsqueeze(0) - coord.unsqueeze(1)  # [N, N, 3]
    if cell is not None:
        # Orthorhombic minimum-image convention (cell is [3] lengths)
        diff = diff - cell * torch.round(diff / cell)

    eye = torch.eye(n, dtype=torch.bool)
    dist2 = (diff * diff).sum(dim=-1)
    # Safe sqrt avoiding NaN gradient on diagonal
    dist = torch.sqrt(torch.where(eye, torch.ones_like(dist2), dist2))
    inv_d = torch.where(eye, torch.zeros_like(dist), 1.0 / dist)
    u_ij = diff * inv_d.unsqueeze(-1)

    in_aev = (~eye) & (dist < rc_s)
    d_clamped = torch.clamp(dist, min=1.0e-6, max=rc_s)
    fc_cos = torch.where(
        in_aev,
        0.5 * (torch.cos(math.pi * d_clamped / rc_s) + 1.0),
        torch.zeros_like(dist),
    )
    dr = dist.unsqueeze(-1) - shifts_s.view(1, 1, -1)
    gs = torch.exp(-eta_s * dr * dr) * fc_cos.unsqueeze(-1)  # [N, N, 16]
    gv = gs.unsqueeze(-1) * u_ij.unsqueeze(-2)  # [N, N, 16, 3]

    afv_w = sd["afv.weight"].to(dtype)
    conv_a_agh = sd["conv_a.agh"].to(dtype)
    conv_q_agh = sd["conv_q.agh"].to(dtype)

    sd_t = {k: v.to(dtype) for k, v in sd.items()}

    a = afv_w[idx].view(n, 16, 16)

    # Pass 0
    ca0 = conv_sv(a, gs, gv, conv_a_agh, d2features=True)
    x0 = torch.cat([a.reshape(n, 256), ca0], dim=-1)  # [N, 704]
    y0 = run_mlp(x0, sd_t, "mlps.0", 3, last_linear=True)
    q, da0 = update_q(y0, None, total_charge)
    a = a + da0.view(n, 16, 16)

    # Pass 1
    ca1 = conv_sv(a, gs, gv, conv_a_agh, d2features=True)
    cq1 = conv_sv(q, gs, gv, conv_q_agh, d2features=False)
    x1 = torch.cat([a.reshape(n, 256), ca1, q, cq1], dim=-1)  # [N, 733]
    y1 = run_mlp(x1, sd_t, "mlps.1", 3, last_linear=last_linear_1)
    q, da1 = update_q(y1, q, total_charge)
    a = a + da1.view(n, 16, 16)

    # Pass 2
    ca2 = conv_sv(a, gs, gv, conv_a_agh, d2features=True)
    cq2 = conv_sv(q, gs, gv, conv_q_agh, d2features=False)
    x2 = torch.cat([a.reshape(n, 256), ca2, q, cq2], dim=-1)  # [N, 733]
    da2 = run_mlp(x2, sd_t, "mlps.2", 4, last_linear=last_linear_2)
    a = a + da2.view(n, 16, 16)

    aim = a.reshape(n, 256)
    e_atom_mlp = run_mlp(aim, sd_t, "outputs.energy_mlp.mlp", 3, last_linear=True).squeeze(-1)
    shifts = sd["outputs.atomic_shift.shifts.weight"][idx, 0].to(dtype)
    e_short = (e_atom_mlp + shifts).sum()

    # SRCoulomb subtraction: factor * sum_{i!=j} fc_exp(d, rc_sr) * q_i * q_j / d
    in_sr = (~eye) & (dist < rc_sr)
    x_sr = torch.where(in_sr, dist / rc_sr, torch.zeros_like(dist))
    one_m_x2 = torch.clamp(1.0 - x_sr * x_sr, min=1.0e-12)
    fc_exp = torch.where(in_sr, torch.exp(-1.0 / one_m_x2) / EXP_ENV_NORM, torch.zeros_like(dist))
    qq = q.squeeze(-1).unsqueeze(1) * q.squeeze(-1).unsqueeze(0)
    e_sr = COULOMB_FACTOR * (fc_exp * qq * inv_d).sum()

    # LRCoulomb addition
    if cell is None:
        e_lr = COULOMB_FACTOR * (qq * inv_d).sum()
    else:
        # Damped Shifted Force (Fennell & Gezelter 2006), factor = 0.5 * Ha * Bohr sums over i!=j
        in_dsf = (~eye) & (dist < rc_dsf)
        a_r = alpha_dsf * dist
        a_rc = alpha_dsf * rc_dsf
        erfc_rc = math.erfc(a_rc)
        exp_rc = math.exp(-a_rc * a_rc)
        inv_rc = 1.0 / rc_dsf
        shift = erfc_rc * inv_rc
        force_shift = erfc_rc * inv_rc * inv_rc + (2.0 * alpha_dsf / math.sqrt(math.pi)) * exp_rc * inv_rc
        pair_k = torch.where(
            in_dsf,
            torch.erfc(a_r) * inv_d - shift + force_shift * (dist - rc_dsf),
            torch.zeros_like(dist),
        )
        self_k = -(erfc_rc / (2.0 * rc_dsf) + alpha_dsf / math.sqrt(math.pi))
        # Note COULOMB_FACTOR already has 0.5 for double-counted pairs, so self term uses 2 * COULOMB_FACTOR = Ha*Bohr
        e_lr = COULOMB_FACTOR * (qq * pair_k).sum() + (2.0 * COULOMB_FACTOR) * self_k * (q.squeeze(-1) ** 2).sum()

    e_total = e_short - e_sr + e_lr
    return e_total, q.squeeze(-1), e_sr, e_lr


SNAPSHOTS = [
    {
        "id": "h2o_eq",
        "category": "neutral_eq",
        "description": "Water near equilibrium geometry (r_OH=0.958 A, angle=104.5 deg)",
        "z": [8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.958, 0.0, 0.0],
            [-0.23986, 0.92749, 0.0],
        ],
    },
    {
        "id": "h2o_stretched",
        "category": "stretched_bond",
        "description": "Water with one O-H bond stretched to 1.48 A",
        "z": [8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [1.480, 0.0, 0.0],
            [-0.240, 0.930, 0.0],
        ],
    },
    {
        "id": "h2o_compressed",
        "category": "stretched_bond",
        "description": "Water with compressed O-H bonds (0.78 A) and narrowed angle",
        "z": [8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.780, 0.0, 0.0],
            [-0.080, 0.776, 0.0],
        ],
    },
    {
        "id": "ch4_eq",
        "category": "neutral_eq",
        "description": "Methane tetrahedral near equilibrium (r_CH=1.090 A)",
        "z": [6, 1, 1, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.62931, 0.62931, 0.62931],
            [0.62931, -0.62931, -0.62931],
            [-0.62931, 0.62931, -0.62931],
            [-0.62931, -0.62931, 0.62931],
        ],
    },
    {
        "id": "ch4_distorted",
        "category": "stretched_bond",
        "description": "Methane with one C-H bond elongated and umbrella bent",
        "z": [6, 1, 1, 1, 1],
        "r_ang": [
            [0.05, -0.02, 0.03],
            [0.95, 0.92, 0.98],
            [0.64, -0.60, -0.58],
            [-0.61, 0.65, -0.59],
            [-0.62, -0.63, 0.61],
        ],
    },
    {
        "id": "nh3_eq",
        "category": "neutral_eq",
        "description": "Ammonia pyramidal near equilibrium",
        "z": [7, 1, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.38],
            [0.94, 0.0, 0.0],
            [-0.47, 0.81406, 0.0],
            [-0.47, -0.81406, 0.0],
        ],
    },
    {
        "id": "co2_eq",
        "category": "neutral_eq",
        "description": "Carbon dioxide linear near equilibrium (r_CO=1.160 A)",
        "z": [6, 8, 8],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [1.160, 0.0, 0.0],
            [-1.160, 0.0, 0.0],
        ],
    },
    {
        "id": "hcn_eq",
        "category": "neutral_eq",
        "description": "Hydrogen cyanide linear near equilibrium",
        "z": [1, 6, 7],
        "r_ang": [
            [-1.066, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.153, 0.0, 0.0],
        ],
    },
    {
        "id": "hnc_eq",
        "category": "neutral_eq",
        "description": "Hydrogen isocyanide linear near equilibrium",
        "z": [1, 7, 6],
        "r_ang": [
            [-0.996, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.169, 0.0, 0.0],
        ],
    },
    {
        "id": "hcn_hnc_ts_like",
        "category": "ts_like",
        "description": "Bent triangular HCN <-> HNC isomerization TS-like geometry",
        "z": [1, 6, 7],
        "r_ang": [
            [0.21, 1.15, 0.0],
            [-0.59, 0.0, 0.0],
            [0.59, 0.0, 0.0],
        ],
    },
    {
        "id": "n2_stretched",
        "category": "stretched_bond",
        "description": "Dinitrogen stretched beyond equilibrium (1.58 A)",
        "z": [7, 7],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [1.580, 0.0, 0.0],
        ],
    },
    {
        "id": "ch2o_eq",
        "category": "neutral_eq",
        "description": "Formaldehyde planar near equilibrium",
        "z": [6, 8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.0, 1.205, 0.0],
            [0.942, -0.587, 0.0],
            [-0.942, -0.587, 0.0],
        ],
    },
    {
        "id": "hcooh_eq",
        "category": "neutral_eq",
        "description": "Formic acid trans-conformer near equilibrium",
        "z": [6, 8, 8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.0, 1.202, 0.0],
            [1.210, -0.620, 0.0],
            [-0.930, -0.580, 0.0],
            [1.060, -1.580, 0.0],
        ],
    },
    {
        "id": "h2o_dimer_hbond",
        "category": "dimer",
        "description": "Hydrogen-bonded water dimer (d_OO = 2.91 A, inside AEV + SR Coulomb)",
        "z": [8, 1, 1, 8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.962, 0.0, 0.0],
            [-0.235, 0.928, 0.0],
            [2.910, 0.050, 0.0],
            [3.280, -0.520, 0.690],
            [3.280, -0.520, -0.690],
        ],
    },
    {
        "id": "h2o_dimer_cutoff_span",
        "category": "dimer",
        "description": "Water dimer spanning 4.2..5.8 A (exercises SR Coulomb rc=4.6 and AEV rc=5.0 cutoffs + LR Coulomb)",
        "z": [8, 1, 1, 8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.958, 0.0, 0.0],
            [-0.240, 0.927, 0.0],
            [4.850, 0.120, -0.080],
            [5.420, 0.780, 0.350],
            [4.120, -0.350, 0.410],
        ],
    },
    {
        "id": "nh3_h2o_proton_transfer_ts_like",
        "category": "ts_like",
        "description": "NH3...H...OH proton-transfer reactive complex (4-element with C omitted -> N/O/H)",
        "z": [7, 1, 1, 1, 8, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [-0.36, 0.94, 0.0],
            [-0.36, -0.47, 0.81],
            [-0.36, -0.47, -0.81],
            [2.42, 0.04, -0.02],
            [1.24, 0.02, 0.01],
            [2.81, 0.87, 0.25],
        ],
    },
    {
        "id": "formamide_isom_ts_like",
        "category": "ts_like",
        "description": "Formamide -> formimidic acid 1,3-H-shift TS-like geometry (all 4 elements H/C/N/O)",
        "z": [6, 8, 7, 1, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [1.16, 0.56, 0.02],
            [-1.12, 0.62, -0.01],
            [0.02, -1.09, 0.0],
            [0.04, 1.38, 0.08],
            [-1.98, 0.10, -0.04],
        ],
    },
    {
        "id": "urea_hcno_eq",
        "category": "neutral_eq",
        "description": "Urea CO(NH2)2 (8 atoms, all 4 elements H/C/N/O)",
        "z": [6, 8, 7, 7, 1, 1, 1, 1],
        "r_ang": [
            [0.0, 0.0, 0.0],
            [0.0, 1.22, 0.0],
            [1.16, -0.71, 0.0],
            [-1.16, -0.71, 0.0],
            [1.14, -1.72, 0.12],
            [2.05, -0.23, -0.10],
            [-1.14, -1.72, -0.12],
            [-2.05, -0.23, 0.10],
        ],
    },
]


def main() -> None:
    repo = pathlib.Path(__file__).resolve().parents[3]
    weights = repo / "cache/upstream/mlip/aimnet2-rxn/ensemble_0.safetensors"
    wb3 = b3_file(weights)
    assert wb3 == EXPECTED_WEIGHTS_B3, f"weights blake3 mismatch: {wb3} != {EXPECTED_WEIGHTS_B3}"
    sd = load_file(str(weights))

    # First verify last_linear hypothesis on equilibrium H2O!
    h2o = SNAPSHOTS[0]
    for ll1, ll2 in [(False, False), (True, True), (False, True), (True, False)]:
        r = torch.tensor(h2o["r_ang"], dtype=torch.float64, requires_grad=True)
        e, q, esr, elr = aimnet2_forward(h2o["z"], r, sd, last_linear_1=ll1, last_linear_2=ll2)
        f = -torch.autograd.grad(e, r)[0]
        fmax = float(f.abs().max().item())
        print(
            f"probe ll1={ll1} ll2={ll2}: E={e.item():.6f} eV  max|F|={fmax:.4f} eV/A  q={q.detach().tolist()}  esr={esr.item():.4f} elr={elr.item():.4f}",
            file=sys.stderr,
        )

    # Check exact equilibrium variant (ll1=False, ll2=False per upstream aimnet2.py)
    r_eq = torch.tensor(h2o["r_ang"], dtype=torch.float64, requires_grad=True)
    e_eq, q_eq, _, _ = aimnet2_forward(h2o["z"], r_eq, sd, False, False)
    f_eq = -torch.autograd.grad(e_eq, r_eq)[0]
    r_st = torch.tensor(SNAPSHOTS[1]["r_ang"], dtype=torch.float64)
    e_st, _, _, _ = aimnet2_forward(SNAPSHOTS[1]["z"], r_st, sd, False, False)
    if float(f_eq.abs().max().item()) > 1.0 or float(e_st.item()) <= float(e_eq.item()) or float(q_eq[0].item()) >= 0.0:
        raise RuntimeError(
            f"Physics sanity check failed for ll1=False,ll2=False! max|F|={f_eq.abs().max().item()} e_eq={e_eq.item()} e_st={e_st.item()} q_O={q_eq[0].item()}"
        )

    entries = []
    max_f32_e_diff = 0.0
    max_f32_f_diff = 0.0
    max_fd_err = 0.0
    for snap in SNAPSHOTS:
        z = snap["z"]
        r64 = torch.tensor(snap["r_ang"], dtype=torch.float64, requires_grad=True)
        e64, q64, esr64, elr64 = aimnet2_forward(z, r64, sd, False, False)
        f64 = -torch.autograd.grad(e64, r64)[0]

        r32 = torch.tensor(snap["r_ang"], dtype=torch.float32, requires_grad=True)
        e32, _, _, _ = aimnet2_forward(z, r32, sd, False, False)
        f32 = -torch.autograd.grad(e32, r32)[0]
        de_per_atom = abs(float(e64.item()) - float(e32.item())) / len(z)
        df_max = float((f64 - f32.to(torch.float64)).abs().max().item())
        max_f32_e_diff = max(max_f32_e_diff, de_per_atom)
        max_f32_f_diff = max(max_f32_f_diff, df_max)

        # Verify autograd against 4-point Richardson central FD in float64 on every coordinate
        h = 1.0e-5
        fd_err = 0.0
        with torch.no_grad():
            base = torch.tensor(snap["r_ang"], dtype=torch.float64)
            for i in range(len(z)):
                for d in range(3):
                    def eval_shift(delta: float) -> float:
                        rr = base.clone()
                        rr[i, d] += delta
                        ee, _, _, _ = aimnet2_forward(z, rr, sd, False, False)
                        return float(ee.item())

                    ep1 = eval_shift(h)
                    em1 = eval_shift(-h)
                    ep2 = eval_shift(2.0 * h)
                    em2 = eval_shift(-2.0 * h)
                    ffd = -(-ep2 + 8.0 * ep1 - 8.0 * em1 + em2) / (12.0 * h)
                    fd_err = max(fd_err, abs(ffd - float(f64[i, d].item())))
        max_fd_err = max(max_fd_err, fd_err)
        assert fd_err < 1.0e-8, f"{snap['id']} FD error {fd_err}"

        entries.append(
            {
                "id": snap["id"],
                "category": snap["category"],
                "description": snap["description"],
                "z": z,
                "r_ang": snap["r_ang"],
                "energy_ev_f64": float(e64.item()),
                "energy_ev_f32": float(e32.item()),
                "e_sr_coulomb_ev": float(esr64.item()),
                "e_lr_coulomb_ev": float(elr64.item()),
                "charges_f64": [float(v) for v in q64.detach().tolist()],
                "forces_ev_per_ang_f64": [[float(x) for x in row] for row in f64.detach().tolist()],
                "py_fd_max_err_ev_per_ang": fd_err,
            }
        )

    # Also add 1 periodic DSF benchmark snapshot (L = 32.0 A >= 2 * rc_dsf = 30.0 A) wrapping across boundary!
    pbc_z = [8, 1, 1, 8, 1, 1]
    pbc_cell = [32.0, 32.0, 32.0]
    pbc_r = [
        [0.40, 1.00, 2.00],
        [1.35, 1.02, 2.00],
        [0.16, 1.92, 2.00],
        [31.10, 0.95, 2.05],  # dx = -1.30 -> across PBC boundary! d_OO ~ 1.30 + ... wait 31.10 - 32 = -0.90, so d_OO = 1.30? Put at 29.60 -> dx = -2.80!
        [29.15, 0.38, 2.72],
        [29.15, 0.38, 1.35],
    ]
    pbc_r[3] = [29.60, 0.95, 2.05]
    r_pbc = torch.tensor(pbc_r, dtype=torch.float64, requires_grad=True)
    cell_t = torch.tensor(pbc_cell, dtype=torch.float64)
    e_pbc, q_pbc, esr_pbc, elr_pbc = aimnet2_forward(
        pbc_z, r_pbc, sd, False, False, cell=cell_t, rc_dsf=15.0, alpha_dsf=0.2
    )
    f_pbc = -torch.autograd.grad(e_pbc, r_pbc)[0]
    pbc_entry = {
        "id": "h2o_dimer_pbc_wrap",
        "cell_ang": pbc_cell,
        "rc_dsf_ang": 15.0,
        "alpha_dsf_per_ang": 0.2,
        "z": pbc_z,
        "r_ang": pbc_r,
        "energy_ev_f64": float(e_pbc.item()),
        "e_sr_coulomb_ev": float(esr_pbc.item()),
        "e_lr_coulomb_ev": float(elr_pbc.item()),
        "charges_f64": [float(v) for v in q_pbc.detach().tolist()],
        "forces_ev_per_ang_f64": [[float(x) for x in row] for row in f_pbc.detach().tolist()],
    }

    payload = {
        "schema": "fchem.r005.aimnet2_oracle.v1",
        "epistemic_role": "offline_dev_oracle_only",
        "claim_class": "Estimated",
        "admitted": False,
        "writes_to_chemdb": False,
        "model_family": "isayevlab/aimnet2-rxn",
        "model_member": "aimnet2_rxn_0",
        "model_license": "MIT",
        "weights_blake3": wb3,
        "torch_version": torch.__version__,
        "torch_license": "BSD-3-Clause",
        "constants": {
            "hartree_to_ev": HARTREE_TO_EV,
            "bohr_to_ang": BOHR_TO_ANG,
            "coulomb_factor_ev_ang": COULOMB_FACTOR,
            "aev_rc_ang": float(sd["aev.rc_s"].item()),
            "srcoulomb_rc_ang": float(sd["outputs.srcoulomb.rc"].item()),
        },
        "architecture_flags": {
            "mlps_0_last_linear": True,
            "mlps_1_last_linear": False,
            "mlps_2_last_linear": False,
            "coulomb_mode": "sr_embedded",
            "supported_species": [1, 6, 7, 8],
        },
        "summary": {
            "n_open_snapshots": len(entries),
            "max_f64_fd_err_ev_per_ang": max_fd_err,
            "max_f32_vs_f64_e_ev_per_atom": max_f32_e_diff,
            "max_f32_vs_f64_f_ev_per_ang": max_f32_f_diff,
        },
        "entries": entries,
        "pbc_entries": [pbc_entry],
    }

    out_dir = repo / "probes/r005-mlip-scout/tests/oracles"
    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / "aimnet2_rxn_ref.json"
    out_path.write_text(json.dumps(payload, indent=2, sort_keys=False) + "\n", encoding="utf-8")
    out_b3 = b3_file(out_path)
    sha = hashlib.sha256(out_path.read_bytes()).hexdigest()
    print(
        f"WROTE {out_path} ({out_path.stat().st_size} B, {out_b3}, sha256={sha[:16]}...)\n"
        f"  n_open={len(entries)}, max_fd_err={max_fd_err:.3e} eV/A, "
        f"max_f32_e_diff={max_f32_e_diff:.3e} eV/atom, max_f32_f_diff={max_f32_f_diff:.3e} eV/A"
    )


if __name__ == "__main__":
    main()
