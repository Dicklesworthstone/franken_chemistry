#![forbid(unsafe_code)]
//! Integration, PySCF oracle-parity, property, spin-contamination, dissociation, SE(3), and
//! planted-negative verification suite for `FW-54.05` (RHF & UHF SCF + Pulay DIIS).
//!
//! Offline PySCF 2.15.0 (`Apache-2.0`) reference fixtures (`tests/oracles/scf_dft_ref.json`) are
//! used strictly inside this test binary (`G-VV-CGO-01`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use fchem_elements::Element;
use r004_abinitio::AngularConvention;
use r004_abinitio::basis::{BasisName, build_molecular_basis};
use r004_abinitio::integrals::compute_1e_integrals;
use r004_abinitio::scf::{ScfConfig, ScfMethod, run_scf};

// Minimal test-only RFC 8259 JSON parser (keeps Cargo.lock untouched).
#[allow(dead_code)]
#[derive(Debug)]
enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(BTreeMap<String, JVal>),
}

impl JVal {
    fn as_obj(&self) -> &BTreeMap<String, JVal> {
        match self {
            Self::Obj(m) => m,
            _ => panic!("expected JSON object"),
        }
    }
    fn as_arr(&self) -> &[JVal] {
        match self {
            Self::Arr(a) => a,
            _ => panic!("expected JSON array"),
        }
    }
    fn as_str(&self) -> &str {
        match self {
            Self::Str(s) => s,
            _ => panic!("expected JSON string"),
        }
    }
    fn as_f64(&self) -> f64 {
        match self {
            Self::Num(x) => *x,
            _ => panic!("expected JSON number"),
        }
    }
    fn as_bool(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            _ => panic!("expected JSON bool"),
        }
    }
    fn get(&self, key: &str) -> &JVal {
        self.as_obj()
            .get(key)
            .unwrap_or_else(|| panic!("missing JSON key '{key}'"))
    }
}

struct JParser<'a> {
    src: &'a str,
    b: &'a [u8],
    pos: usize,
}

impl<'a> JParser<'a> {
    fn parse(src: &'a str) -> JVal {
        let mut p = Self {
            src,
            b: src.as_bytes(),
            pos: 0,
        };
        let v = p.val();
        p.ws();
        assert_eq!(p.pos, p.b.len(), "trailing JSON bytes");
        v
    }
    fn ws(&mut self) {
        while self.pos < self.b.len() && matches!(self.b[self.pos], b' ' | b'\n' | b'\r' | b'\t') {
            self.pos += 1;
        }
    }
    fn val(&mut self) -> JVal {
        self.ws();
        match self.b[self.pos] {
            b'{' => self.obj(),
            b'[' => self.arr(),
            b'"' => JVal::Str(self.string()),
            b't' => {
                assert!(self.src[self.pos..].starts_with("true"));
                self.pos += 4;
                JVal::Bool(true)
            }
            b'f' => {
                assert!(self.src[self.pos..].starts_with("false"));
                self.pos += 5;
                JVal::Bool(false)
            }
            b'n' => {
                assert!(self.src[self.pos..].starts_with("null"));
                self.pos += 4;
                JVal::Null
            }
            _ => self.num(),
        }
    }
    fn obj(&mut self) -> JVal {
        self.pos += 1;
        let mut m = BTreeMap::new();
        self.ws();
        if self.b[self.pos] == b'}' {
            self.pos += 1;
            return JVal::Obj(m);
        }
        loop {
            self.ws();
            let k = self.string();
            self.ws();
            assert_eq!(self.b[self.pos], b':');
            self.pos += 1;
            let v = self.val();
            m.insert(k, v);
            self.ws();
            match self.b[self.pos] {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    break;
                }
                c => panic!("unexpected byte {c} in object"),
            }
        }
        JVal::Obj(m)
    }
    fn arr(&mut self) -> JVal {
        self.pos += 1;
        let mut out = Vec::new();
        self.ws();
        if self.b[self.pos] == b']' {
            self.pos += 1;
            return JVal::Arr(out);
        }
        loop {
            out.push(self.val());
            self.ws();
            match self.b[self.pos] {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    break;
                }
                c => panic!("unexpected byte {c} in array"),
            }
        }
        JVal::Arr(out)
    }
    fn string(&mut self) -> String {
        assert_eq!(self.b[self.pos], b'"');
        self.pos += 1;
        let mut out = String::new();
        let mut start = self.pos;
        while self.pos < self.b.len() {
            match self.b[self.pos] {
                b'"' => {
                    out.push_str(&self.src[start..self.pos]);
                    self.pos += 1;
                    return out;
                }
                b'\\' => {
                    out.push_str(&self.src[start..self.pos]);
                    self.pos += 1;
                    let esc = self.b[self.pos];
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'u' => {
                            let hex = &self.src[self.pos..self.pos + 4];
                            let cp = u32::from_str_radix(hex, 16).expect("hex");
                            self.pos += 4;
                            out.push(char::from_u32(cp).expect("unicode"));
                        }
                        other => panic!("bad escape {other}"),
                    }
                    start = self.pos;
                }
                _ => self.pos += 1,
            }
        }
        panic!("unterminated JSON string")
    }
    fn num(&mut self) -> JVal {
        let start = self.pos;
        while self.pos < self.b.len()
            && matches!(self.b[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        JVal::Num(self.src[start..self.pos].parse::<f64>().expect("f64"))
    }
}

fn parse_basis_name(raw: &str) -> BasisName {
    match raw {
        "sto-3g" => BasisName::Sto3g,
        "3-21g" => BasisName::Pople321g,
        "6-31g*" | "6-31gs" => BasisName::Pople631gStar,
        "6-31+g*" | "6-31pgs" => BasisName::Pople631PlusGStar,
        "def2-svp" => BasisName::Def2Svp,
        other => panic!("unexpected oracle basis '{other}'"),
    }
}

fn trace_prod(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

fn max_idempotency_err(p: &[f64], s: &[f64], n: usize) -> f64 {
    let mut ps = vec![0.0_f64; n * n];
    for i in 0..n {
        for k in 0..n {
            let pik = p[i * n + k];
            for j in 0..n {
                ps[i * n + j] += pik * s[k * n + j];
            }
        }
    }
    let mut max_e = 0.0_f64;
    for i in 0..n {
        for j in 0..n {
            let mut sum = 0.0_f64;
            for k in 0..n {
                sum += ps[i * n + k] * p[k * n + j];
            }
            max_e = max_e.max((sum - p[i * n + j]).abs());
        }
    }
    max_e
}

fn rodrigues(axis: [f64; 3], angle: f64) -> [[f64; 3]; 3] {
    let norm = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let (x, y, z) = (axis[0] / norm, axis[1] / norm, axis[2] / norm);
    let c = angle.cos();
    let s = angle.sin();
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

fn rot_vec(r: [[f64; 3]; 3], v: [f64; 3], shift: [f64; 3]) -> [f64; 3] {
    [
        r[0][0] * v[0] + r[0][1] * v[1] + r[0][2] * v[2] + shift[0],
        r[1][0] * v[0] + r[1][1] * v[1] + r[1][2] * v[2] + shift[1],
        r[2][0] * v[0] + r[2][1] * v[1] + r[2][2] * v[2] + shift[2],
    ]
}

#[test]
fn pyscf_rhf_uhf_parity_all_23_fixtures() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracles/scf_dft_ref.json");
    let raw = std::fs::read_to_string(&path).expect("read scf_dft_ref.json");
    let doc = JParser::parse(&raw);
    let entries = doc.get("entries").as_arr();

    let mut rows_json = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    let mut o2_triplet_e = None;
    let mut o2_singlet_e = None;
    let mut global_max_e_err = 0.0_f64;
    let mut global_max_dip_err = 0.0_f64;
    let mut global_max_s2_err = 0.0_f64;
    let mut hf_count = 0usize;

    for entry in entries {
        let method_str = entry.get("method").as_str();
        let method = match method_str {
            "rhf" => ScfMethod::Rhf,
            "uhf" => ScfMethod::Uhf,
            _ => continue,
        };
        hf_count += 1;
        let id = entry.get("id").as_str();
        let basis_str = entry.get("basis").as_str();
        let basis_name = parse_basis_name(basis_str);
        let cart_or_sph = entry.get("convention_vector").get("cart_or_sph").as_str();
        let ang = AngularConvention::parse(cart_or_sph).expect("ang conv");
        let charge = entry.get("charge").as_f64() as i32;
        let spin_2s = entry.get("spin_2s").as_f64() as u32;
        let rv = entry.get("reference_values");
        assert!(rv.get("converged").as_bool(), "{id} ref not converged");

        let mut atoms = Vec::new();
        for a in entry.get("geometry_bohr").as_arr() {
            let sym = a.get("symbol").as_str();
            let el = Element::parse(sym).expect("valid element symbol");
            let xyz = a.get("xyz_bohr").as_arr();
            atoms.push((
                el.atomic_number(),
                [xyz[0].as_f64(), xyz[1].as_f64(), xyz[2].as_f64()],
            ));
        }

        let t0 = Instant::now();
        let basis = build_molecular_basis(basis_name, Some(ang), &atoms).expect("build basis");
        let mut cfg = match method {
            ScfMethod::Rhf => ScfConfig::rhf(charge),
            ScfMethod::Uhf => ScfConfig::uhf(charge, spin_2s),
        };
        cfg.conv_energy_eh = 1.0e-12;
        cfg.conv_diis_rms = 1.0e-10;
        cfg.max_iter = 150;
        let one_e = compute_1e_integrals(&basis, &atoms, [0.0; 3]).expect("1e");
        let res = match run_scf(&basis, &atoms, &cfg) {
            Ok(r) => r,
            Err(e) => {
                println!("[fw54/scf] FAIL {id}: {e}");
                failures.push(format!("{id}: SCF failed: {e}"));
                continue;
            }
        };
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

        assert!(res.converged);
        assert!(!res.admitted);
        assert!(!res.writes_to_chemdb);

        let e_ref = rv.get("total_energy_eh").as_f64();
        let e1_ref = rv.get("e_1e_eh").as_f64();
        let ej_ref = rv.get("e_j_eh").as_f64();
        let ek_ref = rv.get("e_k_eh").as_f64();
        let enn_ref = rv.get("nuclear_repulsion_eh").as_f64();
        let s2_ref = rv.get("s_squared").as_f64();
        let dip_ref_arr = rv.get("dipole_debye").as_arr();
        let dip_ref = [
            dip_ref_arr[0].as_f64(),
            dip_ref_arr[1].as_f64(),
            dip_ref_arr[2].as_f64(),
        ];

        let e_err = (res.total_energy_eh - e_ref).abs();
        let e1_err = (res.e_1e_eh - e1_ref).abs();
        let ej_err = (res.e_j_eh - ej_ref).abs();
        let ek_err = (res.e_k_eh - ek_ref).abs();
        let enn_err = (res.nuclear_repulsion_eh - enn_ref).abs();
        let part_res = ((res.e_1e_eh + res.e_j_eh + res.e_k_eh + res.nuclear_repulsion_eh)
            - res.total_energy_eh)
            .abs();
        let s2_err = (res.s_squared - s2_ref).abs();
        let dip_err = (0..3)
            .map(|c| (res.dipole_debye[c] - dip_ref[c]).abs())
            .fold(0.0_f64, f64::max);

        // Density trace and exact projector idempotency checks.
        let tr_ps = trace_prod(&res.p_total, &one_e.overlap);
        let tr_err = (tr_ps - (res.n_electrons as f64)).abs();
        let idem_a = max_idempotency_err(&res.p_alpha, &one_e.overlap, res.n_ao);
        let idem_b = max_idempotency_err(&res.p_beta, &one_e.overlap, res.n_ao);
        let mul_sum_err = (res.mulliken_charges.iter().sum::<f64>() - f64::from(charge)).abs();
        let low_sum_err = (res.lowdin_charges.iter().sum::<f64>() - f64::from(charge)).abs();

        println!(
            "[fw54/scf] {id:<34} nao={:>2} it={:>3} E={:>15.10} dE={e_err:.2e} dDip={dip_err:.2e} dS2={s2_err:.2e} tr={tr_err:.1e} idem={:.1e} ({elapsed_ms:.1}ms)",
            res.n_ao,
            res.iterations,
            res.total_energy_eh,
            idem_a.max(idem_b),
        );

        if e_err >= 1.0e-9 {
            failures.push(format!(
                "{id}: total_energy_eh err={e_err:.3e} (got {}, ref {e_ref})",
                res.total_energy_eh
            ));
        }
        if enn_err >= 1.0e-12 {
            failures.push(format!("{id}: enn_err={enn_err:.3e}"));
        }
        if part_res >= 1.0e-12 {
            failures.push(format!("{id}: partition residual={part_res:.3e}"));
        }
        // Individual E_1e/E_J/E_K are non-variational O(dP) ~ 1e-8..1e-6 while total energy is O(dP^2) < 1e-12.
        if e1_err >= 1.0e-5 || ej_err >= 1.0e-5 || ek_err >= 1.0e-5 {
            failures.push(format!(
                "{id}: partition component err e1={e1_err:.2e} ej={ej_err:.2e} ek={ek_err:.2e}"
            ));
        }
        // PySCF oracle was frozen with `mf.conv_tol = 1e-11` and default `conv_tol_grad = sqrt(1e-11) = 3.16e-6`,
        // leaving ~3e-7 relative O(dP) uncertainty on polar 52-AO HCOOH dipole (4.71 D -> 1.46e-6 D abs = 3.10e-7 rel).
        let dip_ref_norm =
            (dip_ref[0] * dip_ref[0] + dip_ref[1] * dip_ref[1] + dip_ref[2] * dip_ref[2]).sqrt();
        let dip_ok = dip_err < 1.0e-6 || dip_err / dip_ref_norm.max(1.0) < 5.0e-7;
        if !dip_ok {
            failures.push(format!(
                "{id}: dipole err={dip_err:.3e} D (rel={:.3e}, got {:?}, ref {:?})",
                dip_err / dip_ref_norm.max(1.0),
                res.dipole_debye,
                dip_ref
            ));
        }
        if s2_err >= 1.0e-6 {
            failures.push(format!(
                "{id}: <S^2> err={s2_err:.3e} (got {}, ref {s2_ref})",
                res.s_squared
            ));
        }
        if tr_err >= 1.0e-13 {
            failures.push(format!("{id}: tr(PS)-Ne={tr_err:.3e}"));
        }
        if idem_a >= 1.0e-12 || idem_b >= 1.0e-12 {
            failures.push(format!(
                "{id}: idempotency err a={idem_a:.3e} b={idem_b:.3e}"
            ));
        }
        if mul_sum_err >= 1.0e-12 || low_sum_err >= 1.0e-12 {
            failures.push(format!(
                "{id}: charge sum err mul={mul_sum_err:.3e} low={low_sum_err:.3e}"
            ));
        }

        if id == "o2_triplet__def2-svp__uhf" {
            o2_triplet_e = Some(res.total_energy_eh);
        } else if id == "o2_singlet__def2-svp__rhf" {
            o2_singlet_e = Some(res.total_energy_eh);
        }
        global_max_e_err = global_max_e_err.max(e_err);
        global_max_dip_err = global_max_dip_err.max(dip_err);
        global_max_s2_err = global_max_s2_err.max(s2_err);

        let mut row = String::new();
        let _ = write!(
            row,
            "{{\"id\":\"{id}\",\"method\":\"{method_str}\",\"basis\":\"{basis_str}\",\"n_ao\":{},\"charge\":{charge},\"spin_2s\":{spin_2s},\"iterations\":{},\"total_energy_eh\":{:.15},\"ref_energy_eh\":{e_ref:.15},\"abs_energy_err_eh\":{e_err:.6e},\"max_dipole_err_debye\":{dip_err:.6e},\"s_squared\":{:.12},\"s_squared_err\":{s2_err:.6e},\"tr_ps_err\":{tr_err:.6e},\"max_idem_err\":{:.6e},\"virial_ratio\":{:.8},\"elapsed_ms\":{elapsed_ms:.3}}}",
            res.n_ao,
            res.iterations,
            res.total_energy_eh,
            res.s_squared,
            idem_a.max(idem_b),
            res.virial_ratio.unwrap_or(0.0),
        );
        rows_json.push(row);
    }

    assert!(
        failures.is_empty(),
        "SCF parity failures ({}/{}):\n{}",
        failures.len(),
        hf_count,
        failures.join("\n")
    );
    assert_eq!(hf_count, 23, "expected all 23 RHF/UHF reference fixtures");
    let et = o2_triplet_e.expect("O2 triplet");
    let es = o2_singlet_e.expect("O2 singlet");
    assert!(
        et < es - 0.05,
        "O2 triplet ({et}) must beat closed-shell singlet ({es})!"
    );

    // Classic H2O/STO-3G textbook check (Szabo & Ostlund geometry: ~ -74.9629.. Ha).
    let h2o_sto = vec![
        (8u8, [0.0, 0.0, 0.0]),
        (1u8, [0.0, 1.43042809, 1.10715266]),
        (1u8, [0.0, -1.43042809, 1.10715266]),
    ];
    let b_sto = build_molecular_basis(BasisName::Sto3g, Some(AngularConvention::Cart), &h2o_sto)
        .expect("sto-3g");
    let r_sto = run_scf(&b_sto, &h2o_sto, &ScfConfig::rhf(0)).expect("h2o sto-3g");
    assert!(
        (r_sto.total_energy_eh - (-74.963)).abs() < 0.005,
        "unexpected H2O/STO-3G E={}",
        r_sto.total_energy_eh
    );

    println!("__FW54_05_PARITY_JSON_BEGIN__");
    println!(
        "{{\"hf_fixtures_verified\":{hf_count},\"global_max_energy_err_eh\":{global_max_e_err:.6e},\"global_max_dipole_err_debye\":{global_max_dip_err:.6e},\"global_max_s2_err\":{global_max_s2_err:.6e},\"o2_triplet_minus_singlet_eh\":{:.12},\"h2o_sto3g_eh\":{:.12},\"entries\":[{}]}}",
        et - es,
        r_sto.total_energy_eh,
        rows_json.join(","),
    );
    println!("__FW54_05_PARITY_JSON_END__");
}

#[test]
fn uhf_rhf_equivalence_h2_dissociation_se3_and_lindep() {
    let h2o = vec![
        (8u8, [0.0, 0.0, 0.0]),
        (1u8, [0.0, 1.43042809, 1.10715266]),
        (1u8, [0.0, -1.43042809, 1.10715266]),
    ];
    let b_h2o = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &h2o)
        .expect("h2o basis");
    let mut cfg_r = ScfConfig::rhf(0);
    cfg_r.conv_energy_eh = 1e-11;
    cfg_r.conv_diis_rms = 1e-9;
    let res_r1 = run_scf(&b_h2o, &h2o, &cfg_r).expect("RHF 1t");

    // Bitwise 1t vs 4t identity.
    let mut cfg_r4 = cfg_r;
    cfg_r4.n_threads = 4;
    let res_r4 = run_scf(&b_h2o, &h2o, &cfg_r4).expect("RHF 4t");
    assert_eq!(
        res_r1.total_energy_eh.to_bits(),
        res_r4.total_energy_eh.to_bits(),
        "RHF 1t vs 4t must be bitwise identical"
    );

    // Unbroken singlet UHF == RHF to < 1e-10 Ha.
    let mut cfg_u = ScfConfig::uhf(0, 0);
    cfg_u.conv_energy_eh = 1e-11;
    cfg_u.conv_diis_rms = 1e-9;
    let res_u = run_scf(&b_h2o, &h2o, &cfg_u).expect("unbroken UHF");
    assert!(
        (res_u.total_energy_eh - res_r1.total_energy_eh).abs() < 1.0e-10,
        "unbroken UHF ({}) != RHF ({})",
        res_u.total_energy_eh,
        res_r1.total_energy_eh
    );
    assert!(res_u.s_squared.abs() < 1.0e-12);
    assert!(!res_u.spin_contaminated);

    // SE(3) rigid rotation + translation invariance of E_tot (< 1e-11 Ha) and equivariance of dipole.
    let rmat = rodrigues([1.0, -2.0, 3.0], 1.173);
    let shift = [3.5, -6.25, 1.75];
    let h2o_rot: Vec<(u8, [f64; 3])> = h2o
        .iter()
        .map(|&(z, c)| (z, rot_vec(rmat, c, shift)))
        .collect();
    let b_rot = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &h2o_rot)
        .expect("rot basis");
    let mut cfg_rot = cfg_r;
    cfg_rot.dipole_origin_bohr = shift;
    let res_rot = run_scf(&b_rot, &h2o_rot, &cfg_rot).expect("rotated RHF");
    let e_drift = (res_rot.total_energy_eh - res_r1.total_energy_eh).abs();
    assert!(e_drift < 1.0e-11, "SE(3) E_tot drift={e_drift:.3e}");
    let expected_dip = rot_vec(rmat, res_r1.dipole_debye, [0.0; 3]);
    let dip_drift = (0..3)
        .map(|c| (res_rot.dipole_debye[c] - expected_dip[c]).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        dip_drift < 1.0e-7,
        "SE(3) dipole equivariance drift={dip_drift:.3e} D"
    );

    // H2 dissociation curve (0.5..6.0 Bohr) + asymptotic size consistency at R = 12.0 Bohr.
    let h_atom = vec![(1u8, [0.0, 0.0, 0.0])];
    let b_h = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &h_atom)
        .expect("H atom basis");
    let mut cfg_h = ScfConfig::uhf(0, 1);
    cfg_h.conv_energy_eh = 1e-12;
    cfg_h.conv_diis_rms = 1e-10;
    let e_h = run_scf(&b_h, &h_atom, &cfg_h).expect("H atom").total_energy_eh;

    let mut curve_rows = Vec::new();
    for &r_bohr in &[0.5_f64, 0.75, 1.0, 1.4, 2.0, 3.0, 4.0, 5.0, 6.0, 12.0, 16.0] {
        let h2 = vec![(1u8, [0.0, 0.0, 0.0]), (1u8, [0.0, 0.0, r_bohr])];
        let b2 = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &h2)
            .expect("H2 basis");
        let rr = run_scf(&b2, &h2, &cfg_r).expect("H2 RHF");
        let mut cu = ScfConfig::uhf(0, 0);
        cu.conv_energy_eh = 1e-12;
        cu.conv_diis_rms = 1e-10;
        cu.break_spin_symmetry = true;
        let ru = run_scf(&b2, &h2, &cu).expect("H2 BS-UHF");
        assert!(ru.total_energy_eh <= rr.total_energy_eh + 1e-10);
        if r_bohr >= 4.0 {
            assert!(
                ru.total_energy_eh < rr.total_energy_eh - 0.05,
                "at R={r_bohr}, BS-UHF should lie well below ionic RHF"
            );
            assert!(
                ru.spin_contaminated && ru.s_squared > 0.85,
                "at R={r_bohr}, BS-UHF should flag spin contamination (<S^2>={})",
                ru.s_squared
            );
        }
        if r_bohr >= 16.0 {
            let sc_err = (ru.total_energy_eh - 2.0 * e_h).abs();
            assert!(
                sc_err < 1.0e-9,
                "H2 UHF asymptotic size-consistency error at R=16 Bohr: {sc_err:.3e}"
            );
        }
        curve_rows.push(format!(
            "{{\"r_bohr\":{r_bohr:.2},\"e_rhf_eh\":{:.12},\"e_uhf_bs_eh\":{:.12},\"s_squared_uhf\":{:.8},\"spin_contaminated\":{}}}",
            rr.total_energy_eh, ru.total_energy_eh, ru.s_squared, ru.spin_contaminated
        ));
    }

    // 6-31+G* canonical orthogonalizer floor (1e-6) + deliberate near-linear-dep mode drop warning.
    let mut cfg_ld = ScfConfig::rhf(0);
    cfg_ld.lindep_thresh = 1.0e-6;
    let b_h2o_p = build_molecular_basis(
        BasisName::Pople631PlusGStar,
        Some(AngularConvention::Cart),
        &h2o,
    )
    .expect("6-31+G*");
    let _ = run_scf(&b_h2o_p, &h2o, &cfg_ld).expect("H2O/6-31+G* with 1e-6 floor");

    let tight_he2 = vec![(2u8, [0.0, 0.0, 0.0]), (2u8, [0.0, 0.0, 0.05])];
    let b_tight = build_molecular_basis(
        BasisName::Pople631PlusGStar,
        Some(AngularConvention::Cart),
        &tight_he2,
    )
    .expect("tight He2");
    let mut cfg_drop = ScfConfig::rhf(0);
    cfg_drop.lindep_thresh = 1.0e-2;
    let r_drop = run_scf(&b_tight, &tight_he2, &cfg_drop).expect("tight He2 drops lindep modes");
    assert!(r_drop.n_dropped_linear_dep > 0);
    assert!(!r_drop.warnings.is_empty());

    println!("__FW54_05_CURVE_JSON_BEGIN__");
    println!(
        "{{\"e_h_atom_def2svp_eh\":{e_h:.12},\"h2_curve\":[{}],\"tight_he2_dropped_modes\":{}}}",
        curve_rows.join(","),
        r_drop.n_dropped_linear_dep
    );
    println!("__FW54_05_CURVE_JSON_END__");
}

#[test]
fn planted_negatives_refuse_cleanly() {
    let h2o = vec![
        (8u8, [0.0, 0.0, 0.0]),
        (1u8, [0.0, 1.43042809, 1.10715266]),
        (1u8, [0.0, -1.43042809, 1.10715266]),
    ];
    let b = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &h2o)
        .expect("basis");

    // 1. Impossible electron/spin parity: neutral H2O (10 e-) doublet (2S = 1).
    let e_par = run_scf(&b, &h2o, &ScfConfig::uhf(0, 1)).expect_err("must refuse bad parity");
    assert_eq!(e_par.code, "FCHEM-NUM-INVALID");

    // 2. Closed-shell RHF requested on open-shell triplet.
    let mut bad_rhf = ScfConfig::rhf(0);
    bad_rhf.spin_2s = 2;
    let e_rhf = run_scf(&b, &h2o, &bad_rhf).expect_err("must refuse RHF with 2S != 0");
    assert_eq!(e_rhf.code, "FCHEM-NUM-INVALID");

    // 3. Non-convergence at max_iter = 2 -> typed FCHEM-RUNG-BUDGET refusal!
    let mut tight = ScfConfig::rhf(0);
    tight.max_iter = 2;
    let e_nc = run_scf(&b, &h2o, &tight).expect_err("must refuse unconverged SCF");
    assert_eq!(e_nc.code, "FCHEM-RUNG-BUDGET");

    // 4. Overlapping nuclei (R_AB = 0) -> refused before 1/0.
    let overlap_atoms = vec![(1u8, [0.0, 0.0, 0.0]), (1u8, [0.0, 0.0, 0.0])];
    let b_ov = build_molecular_basis(BasisName::Sto3g, Some(AngularConvention::Cart), &overlap_atoms)
        .expect("sto3g");
    let e_ov = run_scf(&b_ov, &overlap_atoms, &ScfConfig::rhf(0)).expect_err("must refuse R_AB=0");
    assert_eq!(e_ov.code, "FCHEM-GEOM-BOUNDS-INCONSISTENT");
}
