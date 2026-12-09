#![forbid(unsafe_code)]
//! Comprehensive oracle, conservativeness, invariance, NVE MD, thread-determinism, throughput,
//! and planted-negative verification suite for `r005-mlip-scout` (`FW-55.02`).
//!
//! Reads frozen offline PyTorch autograd fixtures from `tests/oracles/aimnet2_rxn_ref.json`
//! (`epistemic_role = "offline_dev_oracle_only"`, zero runtime Python/C/ONNX dependency).

use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use r005_mlip_scout::{
    AIMNET2_RXN_0_BLAKE3, AimNet2Model, BOHR_TO_ANG, BoundaryMode, ClaimClass,
    ConservativePotential, NveMdConfig, PROVENANCE_TAG, SafeTensorsFile, aimnet2_rxn_default_path,
    run_nve_md_angstrom,
};

// ---------------------------------------------------------------------------
// Minimal strict JSON reader for frozen oracle fixture (zero external crates)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum JVal {
    Num(f64),
    Str(String),
    Bool,
    Null,
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

impl JVal {
    fn field(&self, key: &str) -> &JVal {
        match self {
            Self::Obj(pairs) => pairs
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v)
                .unwrap_or_else(|| panic!("missing JSON key '{key}'")),
            _ => panic!("expected JSON object for key '{key}'"),
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Self::Str(s) => s,
            _ => panic!("expected JSON string, got {self:?}"),
        }
    }

    fn as_f64(&self) -> f64 {
        match self {
            Self::Num(v) => *v,
            _ => panic!("expected JSON number, got {self:?}"),
        }
    }

    fn as_arr(&self) -> &[JVal] {
        match self {
            Self::Arr(a) => a,
            _ => panic!("expected JSON array, got {self:?}"),
        }
    }

    fn as_u8_vec(&self) -> Vec<u8> {
        self.as_arr().iter().map(|v| v.as_f64() as u8).collect()
    }

    fn as_f64_vec(&self) -> Vec<f64> {
        self.as_arr().iter().map(JVal::as_f64).collect()
    }

    fn as_vec3_list(&self) -> Vec<[f64; 3]> {
        self.as_arr()
            .iter()
            .map(|row| {
                let a = row.as_arr();
                assert_eq!(a.len(), 3);
                [a[0].as_f64(), a[1].as_f64(), a[2].as_f64()]
            })
            .collect()
    }
}

struct JParser<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> JParser<'a> {
    fn skip_ws(&mut self) {
        while self.p < self.b.len() && matches!(self.b[self.p], b' ' | b'\t' | b'\r' | b'\n') {
            self.p += 1;
        }
    }

    fn parse_str(&mut self) -> String {
        self.skip_ws();
        assert_eq!(self.b[self.p], b'"');
        self.p += 1;
        let mut s = String::new();
        while self.p < self.b.len() {
            let c = self.b[self.p];
            self.p += 1;
            match c {
                b'"' => return s,
                b'\\' => {
                    let e = self.b[self.p];
                    self.p += 1;
                    match e {
                        b'"' => s.push('"'),
                        b'\\' => s.push('\\'),
                        b'/' => s.push('/'),
                        b'n' => s.push('\n'),
                        b'r' => s.push('\r'),
                        b't' => s.push('\t'),
                        other => panic!("unsupported escape \\{}", other as char),
                    }
                }
                _ => s.push(c as char),
            }
        }
        panic!("unterminated JSON string");
    }

    fn parse_val(&mut self) -> JVal {
        self.skip_ws();
        match self.b[self.p] {
            b'"' => JVal::Str(self.parse_str()),
            b'{' => {
                self.p += 1;
                let mut pairs = Vec::new();
                self.skip_ws();
                if self.b[self.p] == b'}' {
                    self.p += 1;
                    return JVal::Obj(pairs);
                }
                loop {
                    let k = self.parse_str();
                    self.skip_ws();
                    assert_eq!(self.b[self.p], b':');
                    self.p += 1;
                    let v = self.parse_val();
                    pairs.push((k, v));
                    self.skip_ws();
                    match self.b[self.p] {
                        b',' => self.p += 1,
                        b'}' => {
                            self.p += 1;
                            return JVal::Obj(pairs);
                        }
                        c => panic!("unexpected '{}' in object", c as char),
                    }
                }
            }
            b'[' => {
                self.p += 1;
                let mut items = Vec::new();
                self.skip_ws();
                if self.b[self.p] == b']' {
                    self.p += 1;
                    return JVal::Arr(items);
                }
                loop {
                    items.push(self.parse_val());
                    self.skip_ws();
                    match self.b[self.p] {
                        b',' => self.p += 1,
                        b']' => {
                            self.p += 1;
                            return JVal::Arr(items);
                        }
                        c => panic!("unexpected '{}' in array", c as char),
                    }
                }
            }
            b't' => {
                assert!(self.b[self.p..].starts_with(b"true"));
                self.p += 4;
                JVal::Bool
            }
            b'f' => {
                assert!(self.b[self.p..].starts_with(b"false"));
                self.p += 5;
                JVal::Bool
            }
            b'n' => {
                assert!(self.b[self.p..].starts_with(b"null"));
                self.p += 4;
                JVal::Null
            }
            _ => {
                let start = self.p;
                while self.p < self.b.len()
                    && matches!(
                        self.b[self.p],
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                    )
                {
                    self.p += 1;
                }
                let s = std::str::from_utf8(&self.b[start..self.p]).unwrap();
                JVal::Num(s.parse::<f64>().unwrap())
            }
        }
    }
}

fn load_oracle_json() -> JVal {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/oracles/aimnet2_rxn_ref.json");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let mut parser = JParser {
        b: raw.as_bytes(),
        p: 0,
    };
    parser.parse_val()
}

fn read_peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let num = rest.split_whitespace().next()?;
            return num.parse::<u64>().ok();
        }
    }
    None
}

fn build_water_cluster(n_target_atoms: usize) -> (Vec<u8>, Vec<[f64; 3]>) {
    // Pack neutral non-overlapping water + methanol-like H/C/N/O molecules on a 3.2 A cubic lattice,
    // padded with single H2/N2/CO molecules so exact atom count equals `n_target_atoms`.
    let mut z = Vec::with_capacity(n_target_atoms);
    let mut r = Vec::with_capacity(n_target_atoms);
    let spacing = 3.35_f64;
    let side = ((n_target_atoms as f64 / 3.0).cbrt().ceil() as usize).max(2);
    let mut site = 0usize;
    while z.len() + 3 <= n_target_atoms {
        let ix = site % side;
        let iy = (site / side) % side;
        let iz = site / (side * side);
        let ox = (ix as f64) * spacing + 0.13 * ((site % 5) as f64);
        let oy = (iy as f64) * spacing + 0.11 * ((site % 3) as f64);
        let oz = (iz as f64) * spacing + 0.09 * ((site % 7) as f64);
        if site % 4 == 1 {
            // HCN linear molecule (exercises C and N too)
            z.extend_from_slice(&[1, 6, 7]);
            r.push([ox - 1.06, oy, oz]);
            r.push([ox, oy, oz]);
            r.push([ox + 1.15, oy, oz]);
        } else {
            // H2O molecule with alternating slight rotation
            let ang = 0.35 * (site as f64);
            let ca = ang.cos();
            let sa = ang.sin();
            z.extend_from_slice(&[8, 1, 1]);
            r.push([ox, oy, oz]);
            r.push([ox + 0.96 * ca, oy + 0.96 * sa, oz]);
            r.push([
                ox + (-0.24 * ca - 0.93 * sa),
                oy + (-0.24 * sa + 0.93 * ca),
                oz,
            ]);
        }
        site += 1;
    }
    let rem = n_target_atoms - z.len();
    if rem > 0 {
        let ox = (side as f64) * spacing + 1.5;
        if rem == 2 {
            z.extend_from_slice(&[7, 7]);
            r.push([ox, 0.0, 0.0]);
            r.push([ox + 1.10, 0.0, 0.0]);
        } else if rem == 1 {
            // Replace last H2O (3) with CH2O (4) so every molecule is closed-shell neutral!
            z.truncate(z.len() - 3);
            r.truncate(r.len() - 3);
            z.extend_from_slice(&[6, 8, 1, 1]);
            r.push([ox, 0.0, 0.0]);
            r.push([ox, 1.21, 0.0]);
            r.push([ox + 0.94, -0.59, 0.0]);
            r.push([ox - 0.94, -0.59, 0.0]);
        }
    }
    assert_eq!(z.len(), n_target_atoms);
    assert_eq!(r.len(), n_target_atoms);
    (z, r)
}

#[test]
fn fw55_02_planted_negatives_and_scope_refusals() {
    let wpath = aimnet2_rxn_default_path();
    let mut tampered = fs::read(&wpath)
        .unwrap_or_else(|e| panic!("failed to read weights at {}: {e}", wpath.display()));
    // Planted negative 1: flip 1 byte in weights payload -> refused BEFORE touching any tensor!
    let mid = tampered.len() / 2;
    tampered[mid] ^= 0x01;
    let err_tamper = SafeTensorsFile::from_bytes_verified(tampered, AIMNET2_RXN_0_BLAKE3)
        .expect_err("1-byte tampered weights must fail closed");
    assert_eq!(err_tamper.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    // Also test flipping 1 byte inside header length prefix.
    let mut tampered_hdr = fs::read(&wpath).unwrap();
    tampered_hdr[0] ^= 0x80;
    let err_hdr = SafeTensorsFile::from_bytes_verified(tampered_hdr, AIMNET2_RXN_0_BLAKE3)
        .expect_err("1-byte tampered header must fail closed");
    assert_eq!(err_hdr.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    let model = AimNet2Model::load_default().expect("load verified aimnet2-rxn");
    assert_eq!(model.weights_blake3(), AIMNET2_RXN_0_BLAKE3);

    // Planted negative 2: unsupported elements U (Z=92) and Cl (Z=17) -> FCHEM-RUNG-MLIP-OOD.
    let err_u = model
        .eval_angstrom(&[92, 8], &[[0.0, 0.0, 0.0], [1.8, 0.0, 0.0]])
        .expect_err("Uranium Z=92 must be refused");
    assert_eq!(err_u.code, "FCHEM-RUNG-MLIP-OOD");

    let err_cl = model
        .eval_angstrom(&[6, 1, 1, 1, 17], &[
            [0.0, 0.0, 0.0],
            [0.6, 0.6, 0.6],
            [0.6, -0.6, -0.6],
            [-0.6, 0.6, -0.6],
            [-1.0, -1.0, 1.0],
        ])
        .expect_err("Chlorine Z=17 must be refused");
    assert_eq!(err_cl.code, "FCHEM-RUNG-MLIP-OOD");

    let err_shift = model
        .atomic_shift_ev(92)
        .expect_err("atomic_shift for Z=92 must be refused");
    assert_eq!(err_shift.code, "FCHEM-RUNG-MLIP-OOD");

    // Planted negative 3: PBC box < 2 * r_cut (both AEV r_cut=5.0 -> 10.0 A and DSF rc=15 -> 30 A).
    let h2o_z = [8u8, 1, 1];
    let h2o_r = [[0.0, 0.0, 0.0], [0.96, 0.0, 0.0], [-0.24, 0.93, 0.0]];
    let err_pbc_aev = model
        .eval_angstrom_with_state(
            &h2o_z,
            &h2o_r,
            0,
            1,
            BoundaryMode::PeriodicDsf {
                cell_ang: [9.99, 12.0, 12.0],
                rc_dsf_ang: 4.5,
                alpha_per_ang: 0.2,
            },
        )
        .expect_err("PBC box < 2 * rc_aev must fail closed");
    assert_eq!(err_pbc_aev.code, "FCHEM-RUNG-MLIP-PBC-BOX-TOO-SMALL");

    let err_pbc_dsf = model
        .eval_angstrom_with_state(
            &h2o_z,
            &h2o_r,
            0,
            1,
            BoundaryMode::PeriodicDsf {
                cell_ang: [32.0, 29.9, 32.0],
                rc_dsf_ang: 15.0,
                alpha_per_ang: 0.2,
            },
        )
        .expect_err("PBC box < 2 * rc_dsf must fail closed");
    assert_eq!(err_pbc_dsf.code, "FCHEM-RUNG-MLIP-PBC-BOX-TOO-SMALL");

    // Scope refusals: non-zero charge and open-shell spin multiplicity.
    let err_chg = model
        .eval_angstrom_with_state(&h2o_z, &h2o_r, 1, 1, BoundaryMode::Open)
        .expect_err("charged system must fail closed");
    assert_eq!(err_chg.code, "FCHEM-RUNG-MLIP-OOD");

    let err_spin = model
        .eval_angstrom_with_state(&h2o_z, &h2o_r, 0, 2, BoundaryMode::Open)
        .expect_err("open-shell doublet must fail closed");
    assert_eq!(err_spin.code, "FCHEM-RUNG-MLIP-OOD");

    // Odd-electron neutral singlet refusal (OH radical, 9 e-).
    let err_odd = model
        .eval_angstrom(&[8, 1], &[[0.0, 0.0, 0.0], [0.97, 0.0, 0.0]])
        .expect_err("odd-electron neutral singlet OH must fail closed");
    assert_eq!(err_odd.code, "FCHEM-RUNG-MLIP-OOD");

    // Overlapping atom pair refusal (even-electron O2).
    let err_overlap = model
        .eval_angstrom(&[8, 8], &[[0.0, 0.0, 0.0], [1.0e-10, 0.0, 0.0]])
        .expect_err("overlapping atoms must fail closed");
    assert_eq!(err_overlap.code, "FCHEM-NUM-SINGULAR-GEOMETRY");

    // Extreme-coordinate PBC minimum-image wrap must agree with origin copy (no unwrapped drift).
    let shift_x = 32.0 * 1.0e8;
    let far_pbc = model
        .eval_angstrom_with_state(
            &[8, 1, 1],
            &[
                [shift_x, 0.0, 0.0],
                [shift_x + 0.757, 0.586, 0.0],
                [shift_x - 0.757, 0.586, 0.0],
            ],
            0,
            1,
            BoundaryMode::PeriodicDsf {
                cell_ang: [32.0, 32.0, 32.0],
                rc_dsf_ang: 15.0,
                alpha_per_ang: 0.2,
            },
        )
        .expect("large wrapped PBC coordinates must agree with origin copy");
    let orig_pbc = model
        .eval_angstrom_with_state(
            &[8, 1, 1],
            &[[0.0, 0.0, 0.0], [0.757, 0.586, 0.0], [-0.757, 0.586, 0.0]],
            0,
            1,
            BoundaryMode::PeriodicDsf {
                cell_ang: [32.0, 32.0, 32.0],
                rc_dsf_ang: 15.0,
                alpha_per_ang: 0.2,
            },
        )
        .unwrap();
    assert!((far_pbc.energy_ev - orig_pbc.energy_ev).abs() < 1.0e-6);

    println!(
        "PLANTED_NEGATIVES_PASS tamper={} u92={} pbc_aev={} pbc_dsf={} charge={} spin={}",
        err_tamper.code, err_u.code, err_pbc_aev.code, err_pbc_dsf.code, err_chg.code, err_spin.code
    );
}

#[test]
fn fw55_02_oracle_parity_fd_conservativeness_invariance_nve_and_bench() {
    let oracle = load_oracle_json();
    assert_eq!(oracle.field("weights_blake3").as_str(), AIMNET2_RXN_0_BLAKE3);

    let model_1t = AimNet2Model::load_default()
        .expect("load default aimnet2-rxn")
        .with_threads(1);
    let model_8t = model_1t.with_threads(8);

    // 1. Reference (E, F, q) parity on all 18 frozen offline PyTorch autograd snapshots.
    let entries = oracle.field("entries").as_arr();
    assert!(entries.len() >= 15, "need >= 15 reference snapshots");
    let mut max_e_err_per_atom = 0.0_f64;
    let mut max_f_err = 0.0_f64;
    let mut max_q_err = 0.0_f64;
    let mut max_newton3 = 0.0_f64;
    let mut max_fd_err = 0.0_f64;
    let mut snap_rows = Vec::new();

    for entry in entries {
        let id = entry.field("id").as_str();
        let cat = entry.field("category").as_str();
        let z = entry.field("z").as_u8_vec();
        let r = entry.field("r_ang").as_vec3_list();
        let e_ref = entry.field("energy_ev_f64").as_f64();
        let q_ref = entry.field("charges_f64").as_f64_vec();
        let f_ref = entry.field("forces_ev_per_ang_f64").as_vec3_list();

        let out = model_1t.eval_angstrom(&z, &r).expect("eval snapshot");
        assert_eq!(out.claim_class, ClaimClass::Estimated);
        assert_eq!(out.provenance, PROVENANCE_TAG);
        assert!(!out.admitted);
        assert!(!out.writes_to_chemdb);

        let e_err_atom = (out.energy_ev - e_ref).abs() / (z.len() as f64);
        let mut f_err_snap = 0.0_f64;
        let mut f_sum = [0.0_f64; 3];
        for (fa, fr) in out.forces_ev_per_ang.iter().zip(f_ref.iter()) {
            for d in 0..3 {
                f_err_snap = f_err_snap.max((fa[d] - fr[d]).abs());
                f_sum[d] += fa[d];
            }
        }
        let n3 = (f_sum[0] * f_sum[0] + f_sum[1] * f_sum[1] + f_sum[2] * f_sum[2]).sqrt();
        let q_err_snap = out
            .charges_e
            .iter()
            .zip(q_ref.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        let q_sum: f64 = out.charges_e.iter().sum();

        assert!(
            e_err_atom < 1.0e-5,
            "{id}: |E - E_ref|/N = {e_err_atom:.3e} >= 1e-5 (got {}, ref {e_ref})",
            out.energy_ev
        );
        assert!(
            f_err_snap < 1.0e-4,
            "{id}: max|F - F_ref| = {f_err_snap:.3e} >= 1e-4"
        );
        assert!(q_err_snap < 1.0e-10, "{id}: max|q - q_ref| = {q_err_snap:.3e}");
        assert!(q_sum.abs() < 1.0e-6, "{id}: |sum q| = {:.3e}", q_sum.abs());
        assert!(n3 < 1.0e-7, "{id}: ||sum F|| = {n3:.3e} >= 1e-7");

        // Exact central finite-difference conservativeness check on representative subset
        // covering every category (eq, stretched, cutoff-spanning dimer, TS-like, 4-element HCNO).
        let fd_snap = if matches!(
            id,
            "h2o_eq"
                | "h2o_stretched"
                | "hcn_hnc_ts_like"
                | "h2o_dimer_cutoff_span"
                | "formamide_isom_ts_like"
                | "urea_hcno_eq"
        ) {
            let h = 1.0e-6_f64;
            let mut ferr = 0.0_f64;
            for i in 0..z.len() {
                for d in 0..3 {
                    let mut rp = r.clone();
                    let mut rm = r.clone();
                    rp[i][d] += h;
                    rm[i][d] -= h;
                    let ep = model_1t.eval_angstrom(&z, &rp).unwrap().energy_ev;
                    let em = model_1t.eval_angstrom(&z, &rm).unwrap().energy_ev;
                    let ffd = -(ep - em) / (2.0 * h);
                    ferr = ferr.max((ffd - out.forces_ev_per_ang[i][d]).abs());
                }
            }
            assert!(
                ferr < 1.0e-6,
                "{id}: central FD force error {ferr:.3e} >= 1e-6 eV/A"
            );
            max_fd_err = max_fd_err.max(ferr);
            Some(ferr)
        } else {
            None
        };

        max_e_err_per_atom = max_e_err_per_atom.max(e_err_atom);
        max_f_err = max_f_err.max(f_err_snap);
        max_q_err = max_q_err.max(q_err_snap);
        max_newton3 = max_newton3.max(n3);

        let fd_str = match fd_snap {
            Some(v) => format!("{v:.3e}"),
            None => "null".to_owned(),
        };
        snap_rows.push(format!(
            "{{\"id\":\"{id}\",\"category\":\"{cat}\",\"n_atoms\":{},\"energy_ev\":{:.12},\"e_err_per_atom_ev\":{e_err_atom:.3e},\"f_max_err_ev_per_ang\":{f_err_snap:.3e},\"q_max_err_e\":{q_err_snap:.3e},\"newton3_norm\":{n3:.3e},\"central_fd_err_ev_per_ang\":{fd_str}}}",
            z.len(),
            out.energy_ev
        ));
    }

    // 2. PBC orthorhombic DSF wrap-around oracle parity + central FD check.
    let pbc = &oracle.field("pbc_entries").as_arr()[0];
    let pbc_z = pbc.field("z").as_u8_vec();
    let pbc_r = pbc.field("r_ang").as_vec3_list();
    let cell_v = pbc.field("cell_ang").as_f64_vec();
    let pbc_mode = BoundaryMode::PeriodicDsf {
        cell_ang: [cell_v[0], cell_v[1], cell_v[2]],
        rc_dsf_ang: pbc.field("rc_dsf_ang").as_f64(),
        alpha_per_ang: pbc.field("alpha_dsf_per_ang").as_f64(),
    };
    let pbc_out = model_1t
        .eval_angstrom_with_state(&pbc_z, &pbc_r, 0, 1, pbc_mode)
        .expect("eval PBC DSF");
    let pbc_e_err =
        (pbc_out.energy_ev - pbc.field("energy_ev_f64").as_f64()).abs() / (pbc_z.len() as f64);
    let pbc_f_ref = pbc.field("forces_ev_per_ang_f64").as_vec3_list();
    let mut pbc_f_err = 0.0_f64;
    for (fa, fr) in pbc_out.forces_ev_per_ang.iter().zip(pbc_f_ref.iter()) {
        for d in 0..3 {
            pbc_f_err = pbc_f_err.max((fa[d] - fr[d]).abs());
        }
    }
    assert!(pbc_e_err < 1.0e-11, "PBC E err {pbc_e_err:.3e}");
    assert!(pbc_f_err < 1.0e-11, "PBC F err {pbc_f_err:.3e}");
    let mut pbc_fd_err = 0.0_f64;
    for i in 0..pbc_z.len() {
        for d in 0..3 {
            let h = 1.0e-6;
            let mut rp = pbc_r.clone();
            let mut rm = pbc_r.clone();
            rp[i][d] += h;
            rm[i][d] -= h;
            let ep = model_1t
                .eval_angstrom_with_state(&pbc_z, &rp, 0, 1, pbc_mode)
                .unwrap()
                .energy_ev;
            let em = model_1t
                .eval_angstrom_with_state(&pbc_z, &rm, 0, 1, pbc_mode)
                .unwrap()
                .energy_ev;
            let ffd = -(ep - em) / (2.0 * h);
            pbc_fd_err = pbc_fd_err.max((ffd - pbc_out.forces_ev_per_ang[i][d]).abs());
        }
    }
    assert!(pbc_fd_err < 1.0e-6, "PBC FD err {pbc_fd_err:.3e}");

    // 3. ConservativePotential trait in atomic units (Bohr / Hartree / Ha/Bohr) + ensemble API.
    let urea = entries.iter().find(|e| e.field("id").as_str() == "urea_hcno_eq").unwrap();
    let uz = urea.field("z").as_u8_vec();
    let ur_ang = urea.field("r_ang").as_vec3_list();
    let ur_bohr: Vec<[f64; 3]> = ur_ang
        .iter()
        .map(|p| [p[0] / BOHR_TO_ANG, p[1] / BOHR_TO_ANG, p[2] / BOHR_TO_ANG])
        .collect();
    let (e_ha, f_au) = model_1t.eval(&uz, &ur_bohr).expect("trait eval");
    let h_bohr = 2.0e-6;
    let mut rp_b = ur_bohr.clone();
    let mut rm_b = ur_bohr.clone();
    rp_b[1][1] += h_bohr;
    rm_b[1][1] -= h_bohr;
    let (ep_ha, _) = model_1t.eval(&uz, &rp_b).unwrap();
    let (em_ha, _) = model_1t.eval(&uz, &rm_b).unwrap();
    let fd_au = -(ep_ha - em_ha) / (2.0 * h_bohr);
    assert!(
        (fd_au - f_au[1][1]).abs() < 1.0e-7 && e_ha.is_finite(),
        "atomic-unit trait FD mismatch: {:.3e}",
        (fd_au - f_au[1][1]).abs()
    );
    let ens = AimNet2Model::eval_ensemble_angstrom(
        &[model_1t.clone(), model_8t.clone()],
        &uz,
        &ur_ang,
        BoundaryMode::Open,
    )
    .expect("ensemble eval");
    assert_eq!(ens.n_members, 2);
    assert_eq!(ens.energy_std_ev, 0.0);
    assert_eq!(ens.force_max_std_ev_per_ang, 0.0);

    // 4. SE(3) invariance (arbitrary proper rotation via unit quaternion + large translation)
    //    and atom-permutation invariance on 4-element formamide TS-like geometry.
    let form = entries
        .iter()
        .find(|e| e.field("id").as_str() == "formamide_isom_ts_like")
        .unwrap();
    let fz = form.field("z").as_u8_vec();
    let fr = form.field("r_ang").as_vec3_list();
    let base_out = model_1t.eval_angstrom(&fz, &fr).unwrap();

    // Unit quaternion (w, x, y, z) normalized -> exact SO(3) matrix.
    let qn = (0.41_f64.powi(2) + 0.57_f64.powi(2) + (-0.33_f64).powi(2) + 0.63_f64.powi(2)).sqrt();
    let (qw, qx, qy, qz) = (0.41 / qn, 0.57 / qn, -0.33 / qn, 0.63 / qn);
    let rot = [
        [
            1.0 - 2.0 * (qy * qy + qz * qz),
            2.0 * (qx * qy - qz * qw),
            2.0 * (qx * qz + qy * qw),
        ],
        [
            2.0 * (qx * qy + qz * qw),
            1.0 - 2.0 * (qx * qx + qz * qz),
            2.0 * (qy * qz - qx * qw),
        ],
        [
            2.0 * (qx * qz - qy * qw),
            2.0 * (qy * qz + qx * qw),
            1.0 - 2.0 * (qx * qx + qy * qy),
        ],
    ];
    let shift = [13.7, -24.2, 41.9];
    let apply_rot = |v: [f64; 3]| -> [f64; 3] {
        [
            rot[0][0] * v[0] + rot[0][1] * v[1] + rot[0][2] * v[2],
            rot[1][0] * v[0] + rot[1][1] * v[1] + rot[1][2] * v[2],
            rot[2][0] * v[0] + rot[2][1] * v[1] + rot[2][2] * v[2],
        ]
    };
    let fr_se3: Vec<[f64; 3]> = fr
        .iter()
        .map(|&p| {
            let rp = apply_rot(p);
            [rp[0] + shift[0], rp[1] + shift[1], rp[2] + shift[2]]
        })
        .collect();
    let se3_out = model_1t.eval_angstrom(&fz, &fr_se3).unwrap();
    let se3_e_err = (se3_out.energy_ev - base_out.energy_ev).abs();
    let mut se3_f_err = 0.0_f64;
    for (fb, fs) in base_out
        .forces_ev_per_ang
        .iter()
        .zip(se3_out.forces_ev_per_ang.iter())
    {
        let rfb = apply_rot(*fb);
        for d in 0..3 {
            se3_f_err = se3_f_err.max((rfb[d] - fs[d]).abs());
        }
    }
    assert!(se3_e_err < 1.0e-7, "SE(3) E err {se3_e_err:.3e}");
    assert!(se3_f_err < 1.0e-6, "SE(3) F err {se3_f_err:.3e}");

    let perm = [4usize, 1, 5, 0, 3, 2];
    let pz: Vec<u8> = perm.iter().map(|&i| fz[i]).collect();
    let pr: Vec<[f64; 3]> = perm.iter().map(|&i| fr[i]).collect();
    let pout = model_1t.eval_angstrom(&pz, &pr).unwrap();
    let perm_e_err = (pout.energy_ev - base_out.energy_ev).abs();
    let mut perm_f_err = 0.0_f64;
    for (new_i, &old_i) in perm.iter().enumerate() {
        for d in 0..3 {
            perm_f_err =
                perm_f_err.max((pout.forces_ev_per_ang[new_i][d] - base_out.forces_ev_per_ang[old_i][d]).abs());
        }
    }
    assert!(perm_e_err < 1.0e-12, "perm E err {perm_e_err:.3e}");
    assert!(perm_f_err < 1.0e-12, "perm F err {perm_f_err:.3e}");

    // 5. 200-step symplectic Velocity-Verlet NVE MD energy conservation on 8-atom HCNO urea (300 K).
    let md_res = run_nve_md_angstrom(
        &model_1t,
        &uz,
        &ur_ang,
        NveMdConfig {
            dt_fs: 0.25,
            n_steps: 200,
            init_temp_k: 300.0,
            seed: 20261208,
        },
    )
    .expect("200-step NVE MD");
    assert_eq!(md_res.claim_class, ClaimClass::Estimated);
    assert!(!md_res.admitted);
    assert!(!md_res.writes_to_chemdb);
    assert!(
        md_res.max_abs_delta_e_ev < 5.0e-3,
        "NVE max|ΔE| = {:.3e} eV >= 5e-3 eV",
        md_res.max_abs_delta_e_ev
    );
    assert!(
        md_res.drift_slope_ev_per_fs.abs() < 5.0e-5,
        "NVE drift slope = {:.3e} eV/fs",
        md_res.drift_slope_ev_per_fs
    );
    assert!(
        md_res.max_com_drift_ang < 1.0e-12,
        "NVE COM drift = {:.3e} A",
        md_res.max_com_drift_ang
    );

    // 6. Throughput benchmark + BITWISE 1t vs 8t identity for N = 10, 32, 64, 150 atoms!
    let mut bench_rows = Vec::new();
    for (n_atoms, reps) in [(10usize, 5usize), (32, 3), (64, 2), (150, 2)] {
        let (bz, br) = build_water_cluster(n_atoms);
        let o1 = model_1t.eval_angstrom(&bz, &br).unwrap();
        let o8 = model_8t.eval_angstrom(&bz, &br).unwrap();
        assert_eq!(
            o1.energy_ev.to_bits(),
            o8.energy_ev.to_bits(),
            "N={n_atoms}: 1t vs 8t energy NOT bitwise identical!"
        );
        for i in 0..n_atoms {
            assert_eq!(
                o1.charges_e[i].to_bits(),
                o8.charges_e[i].to_bits(),
                "N={n_atoms}: charge[{i}] 1t vs 8t mismatch"
            );
            for d in 0..3 {
                assert_eq!(
                    o1.forces_ev_per_ang[i][d].to_bits(),
                    o8.forces_ev_per_ang[i][d].to_bits(),
                    "N={n_atoms}: force[{i}][{d}] 1t vs 8t mismatch"
                );
            }
        }
        let t1 = Instant::now();
        for _ in 0..reps {
            let _ = model_1t.eval_angstrom(&bz, &br).unwrap();
        }
        let ms_1t = (t1.elapsed().as_secs_f64() * 1000.0) / (reps as f64);

        let t8 = Instant::now();
        for _ in 0..reps {
            let _ = model_8t.eval_angstrom(&bz, &br).unwrap();
        }
        let ms_8t = (t8.elapsed().as_secs_f64() * 1000.0) / (reps as f64);
        bench_rows.push(format!(
            "{{\"n_atoms\":{n_atoms},\"reps\":{reps},\"ms_per_step_1t\":{ms_1t:.3},\"ms_per_step_8t\":{ms_8t:.3},\"bitwise_1t_eq_8t\":true}}"
        ));
    }

    let rss_str = match read_peak_rss_kib() {
        Some(k) => format!("{k}"),
        None => "null".to_owned(),
    };
    let mut json = String::new();
    let _ = write!(
        json,
        "{{\"schema\":\"fchem.fw55.mlip_kernel_verify.v1\",\"claim_class\":\"Estimated\",\"admitted\":false,\"writes_to_chemdb\":false,\"weights_blake3\":\"{AIMNET2_RXN_0_BLAKE3}\",\"n_open_snapshots\":{},\"max_e_err_per_atom_ev\":{max_e_err_per_atom:.3e},\"max_f_err_ev_per_ang\":{max_f_err:.3e},\"max_q_err_e\":{max_q_err:.3e},\"max_newton3_norm_ev_per_ang\":{max_newton3:.3e},\"max_central_fd_err_ev_per_ang\":{max_fd_err:.3e},\"pbc_dsf\":{{\"e_err_per_atom_ev\":{pbc_e_err:.3e},\"f_max_err_ev_per_ang\":{pbc_f_err:.3e},\"central_fd_err_ev_per_ang\":{pbc_fd_err:.3e}}},\"se3_e_err_ev\":{se3_e_err:.3e},\"se3_f_err_ev_per_ang\":{se3_f_err:.3e},\"perm_e_err_ev\":{perm_e_err:.3e},\"perm_f_err_ev_per_ang\":{perm_f_err:.3e},\"nve_md_urea_200steps\":{{\"dt_fs\":0.25,\"n_steps\":200,\"init_temp_k\":300.0,\"e_tot_initial_ev\":{:.12},\"max_abs_delta_e_ev\":{:.3e},\"rms_delta_e_ev\":{:.3e},\"drift_slope_ev_per_fs\":{:.3e},\"max_com_drift_ang\":{:.3e}}},\"peak_rss_kib\":{rss_str},\"throughput\":[{}],\"snapshots\":[{}]}}",
        entries.len(),
        md_res.e_tot_initial_ev,
        md_res.max_abs_delta_e_ev,
        md_res.rms_delta_e_ev,
        md_res.drift_slope_ev_per_fs,
        md_res.max_com_drift_ang,
        bench_rows.join(","),
        snap_rows.join(","),
    );
    println!("===MLIP_VERIFY_JSON_BEGIN===\n{json}\n===MLIP_VERIFY_JSON_END===");
}
