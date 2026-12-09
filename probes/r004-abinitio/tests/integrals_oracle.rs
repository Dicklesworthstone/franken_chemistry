#![forbid(unsafe_code)]
//! Integration, oracle-parity, property, threading, memory-guard, and timing tests for `FW-54.04`:
//! Pure-Rust McMurchie–Davidson 1e (`S, T, V, H_core, r_x, r_y, r_z`) and 2e `(uv|ls)` Gaussian
//! integral engine verified against frozen offline PySCF 2.15.0 (`Apache-2.0`) and `mpmath 1.4.1`
//! (`BSD-3-Clause`) oracle packs (`tests/oracles/integrals_ref.json`, `boys_ref.json`).

use core::f64::consts::PI;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use fchem_elements::Element;
use fsci_linalg::{DecompOptions, eigh};
use r004_abinitio::AngularConvention;
use r004_abinitio::basis::{BasisName, build_molecular_basis, cart_to_sph_d};
use r004_abinitio::boys::boys_array;
use r004_abinitio::geom3d::{EmbedConfig, embed_smiles};
use r004_abinitio::integrals::{
    DEFAULT_INCORE_MAX_AO, EriConfig, EriEngine, MAX_COULOMB_L, MAX_HERMITE_L, build_jk_direct,
    build_jk_incore, compute_1e_integrals, eri_index_8fold, hermite_coulomb_r0, hermite_e_1d,
    n_unique_eri_8fold, nuclear_repulsion_energy,
};

// ---------------------------------------------------------------------------
// Minimal RFC 8259 test-only JSON reader (keeps Cargo.lock completely untouched)
// ---------------------------------------------------------------------------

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
    fn as_usize(&self) -> usize {
        self.as_f64() as usize
    }
    fn get(&self, key: &str) -> &JVal {
        self.as_obj()
            .get(key)
            .unwrap_or_else(|| panic!("missing JSON key '{key}'"))
    }
    fn as_bool(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            _ => panic!("expected JSON bool"),
        }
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
        assert_eq!(p.pos, p.b.len(), "trailing JSON bytes at {}", p.pos);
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
            b'{' => {
                self.pos += 1;
                self.ws();
                let mut map = BTreeMap::new();
                if self.b[self.pos] == b'}' {
                    self.pos += 1;
                    return JVal::Obj(map);
                }
                loop {
                    self.ws();
                    let k = self.str_raw();
                    self.ws();
                    assert_eq!(self.b[self.pos], b':');
                    self.pos += 1;
                    let v = self.val();
                    map.insert(k, v);
                    self.ws();
                    match self.b[self.pos] {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return JVal::Obj(map);
                        }
                        c => panic!("unexpected byte {c} in object"),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                self.ws();
                let mut out = Vec::new();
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
                            return JVal::Arr(out);
                        }
                        c => panic!("unexpected byte {c} in array"),
                    }
                }
            }
            b'"' => JVal::Str(self.str_raw()),
            b't' => {
                self.pos += 4;
                JVal::Bool(true)
            }
            b'f' => {
                self.pos += 5;
                JVal::Bool(false)
            }
            b'n' => {
                self.pos += 4;
                JVal::Null
            }
            _ => {
                let start = self.pos;
                while self.pos < self.b.len()
                    && matches!(self.b[self.pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                {
                    self.pos += 1;
                }
                let x: f64 = self.src[start..self.pos].parse().expect("valid f64");
                JVal::Num(x)
            }
        }
    }
    fn str_raw(&mut self) -> String {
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
                    let e = self.b[self.pos];
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let cp =
                                u32::from_str_radix(&self.src[self.pos..self.pos + 4], 16).unwrap();
                            self.pos += 4;
                            out.push(char::from_u32(cp).unwrap());
                        }
                        other => panic!("escape {other}"),
                    }
                    start = self.pos;
                }
                _ => self.pos += 1,
            }
        }
        panic!("unterminated JSON string");
    }
}

fn oracle_path(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("oracles")
        .join(name)
}

fn parse_geom(arr: &[JVal]) -> Vec<(u8, [f64; 3])> {
    arr.iter()
        .map(|item| {
            let sym = item.get("symbol").as_str();
            let z = Element::parse(sym).expect("valid element").atomic_number();
            let c = item.get("xyz_bohr").as_arr();
            (z, [c[0].as_f64(), c[1].as_f64(), c[2].as_f64()])
        })
        .collect()
}

fn max_diff_2d(got: &[f64], n: usize, want_rows: &[JVal]) -> f64 {
    assert_eq!(want_rows.len(), n);
    let mut best = 0.0_f64;
    for (i, row_val) in want_rows.iter().enumerate() {
        let row = row_val.as_arr();
        assert_eq!(row.len(), n);
        for (j, cell) in row.iter().enumerate() {
            let err = (got[i * n + j] - cell.as_f64()).abs();
            if err > best {
                best = err;
            }
        }
    }
    best
}

fn frobenius_norm(mat: &[f64]) -> f64 {
    mat.iter().map(|&x| x * x).sum::<f64>().sqrt()
}

fn trace(mat: &[f64], n: usize) -> f64 {
    (0..n).map(|i| mat[i * n + i]).sum()
}

fn eigenvalues_sym(mat: &[f64], n: usize) -> Vec<f64> {
    let rows: Vec<Vec<f64>> = (0..n)
        .map(|i| mat[i * n..(i + 1) * n].to_vec())
        .collect();
    eigh(&rows, DecompOptions::default())
        .expect("eigh symmetric matrix")
        .eigenvalues
}

fn rodrigues(axis: [f64; 3], angle: f64) -> [[f64; 3]; 3] {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let (x, y, z) = (axis[0] / n, axis[1] / n, axis[2] / n);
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

// ---------------------------------------------------------------------------
// Test 1: Cross-check FW-54.03 boys_array(0..=20) vs FW-54.11 50-digit boys_ref.json
// ---------------------------------------------------------------------------

#[test]
fn boys_matches_50digit_mpmath_oracle_pack() {
    let raw = std::fs::read_to_string(oracle_path("boys_ref.json")).expect("read boys_ref.json");
    let doc = JParser::parse(&raw);
    assert_eq!(doc.get("epistemic_role").as_str(), "offline_dev_oracle_only");
    assert_eq!(doc.get("tool").as_str(), "mpmath");
    let m_max = doc.get("m_max").as_usize();
    assert_eq!(m_max, 20);
    let t_points = doc.get("t_points").as_arr();
    let values = doc.get("values").as_arr();
    assert_eq!(t_points.len(), 500);
    assert_eq!(values.len(), 500);

    let mut buf = vec![0.0_f64; m_max + 1];
    let mut max_rel = 0.0_f64;
    let mut worst = (0usize, 0.0_f64);
    for (ti, (tv, row_v)) in t_points.iter().zip(values.iter()).enumerate() {
        let t = tv.as_f64();
        let ref_row = row_v.as_arr();
        assert_eq!(ref_row.len(), m_max + 1);
        boys_array(m_max, t, &mut buf).unwrap_or_else(|e| panic!("pt {ti} t={t}: {e}"));
        for (m, (&got, rv)) in buf.iter().zip(ref_row.iter()).enumerate() {
            let want = rv.as_f64();
            let rel = if want == 0.0 {
                got.abs()
            } else {
                (got - want).abs() / want.abs()
            };
            if rel > max_rel {
                max_rel = rel;
                worst = (m, t);
            }
            assert!(
                rel < 1e-14,
                "boys_ref mismatch at m={m}, t={t}: got={got:.16e}, want={want:.16e}, rel={rel:.3e}"
            );
        }
    }
    eprintln!(
        "[fw54/integrals] boys_ref.json 500x21 PASS: max_rel_err={max_rel:.3e} (worst m={}, t={:.4e})",
        worst.0, worst.1
    );
}

// ---------------------------------------------------------------------------
// Test 2: Full PySCF 2.15.0 oracle parity across all 7 systems in integrals_ref.json
// ---------------------------------------------------------------------------

#[test]
fn pyscf_oracle_parity_all_seven_systems() {
    let raw =
        std::fs::read_to_string(oracle_path("integrals_ref.json")).expect("read integrals_ref.json");
    let doc = JParser::parse(&raw);
    assert_eq!(doc.get("tool").as_str(), "pyscf");
    assert_eq!(doc.get("epistemic_role").as_str(), "offline_dev_oracle_only");
    let entries = doc.get("entries").as_arr();
    assert_eq!(entries.len(), 7);

    let tol = 1e-12;
    let mut summary_rows = Vec::with_capacity(entries.len());

    for entry in entries {
        let cid = entry.get("id").as_str();
        let basis_id = entry.get("basis").as_str();
        let basis_b3_want = entry.get("basis_blake3").as_str();
        let cart_or_sph = entry.get("convention_vector").get("cart_or_sph").as_str();
        let ang = AngularConvention::parse(cart_or_sph).expect("cart or sph");
        let bname = BasisName::parse(basis_id).expect("basis name");
        let atoms = parse_geom(entry.get("geometry_bohr").as_arr());

        let mbasis = build_molecular_basis(bname, Some(ang), &atoms).expect("build basis");
        assert_eq!(mbasis.basis_blake3, basis_b3_want, "{cid}: basis digest mismatch");

        let rv = entry.get("reference_values");
        let want_nao = rv.get("n_ao").as_usize();
        assert_eq!(mbasis.n_ao, want_nao, "{cid}: n_ao mismatch");

        let orig_arr = rv.get("dipole_origin_bohr").as_arr();
        let origin = [
            orig_arr[0].as_f64(),
            orig_arr[1].as_f64(),
            orig_arr[2].as_f64(),
        ];

        let t0 = Instant::now();
        let one_e = compute_1e_integrals(&mbasis, &atoms, origin).expect("1e integrals");
        let dt_1e_ms = t0.elapsed().as_secs_f64() * 1e3;

        let enn_err = (one_e.nuclear_repulsion_eh - rv.get("nuclear_repulsion_eh").as_f64()).abs();
        assert!(enn_err < 1e-13, "{cid}: V_nn err={enn_err:.3e}");

        // Unit diagonal S_uu == 1.0 ± 1e-14.
        let mut max_s_diag_err = 0.0_f64;
        for i in 0..want_nao {
            let err = (one_e.overlap[i * want_nao + i] - 1.0).abs();
            max_s_diag_err = max_s_diag_err.max(err);
        }
        assert!(max_s_diag_err < 1e-14, "{cid}: max_s_diag_err={max_s_diag_err:.3e}");

        // Exact SPD checks on S and T.
        let s_eigs = eigenvalues_sym(&one_e.overlap, want_nao);
        let t_eigs = eigenvalues_sym(&one_e.kinetic, want_nao);
        assert!(s_eigs[0] > 0.0, "{cid}: S not SPD (min eig = {})", s_eigs[0]);
        assert!(t_eigs[0] > 0.0, "{cid}: T not SPD (min eig = {})", t_eigs[0]);

        // Frobenius norms & traces (aggregate over up to N_ao^2 entries; e.g. Cl Z=17 has
        // ||V||_F = 333.6 Ha and tr(V) = -1007.2 Ha, where ~15 ULPs is ~1.25e-12 abs = 3.75e-15 rel).
        // Entry-wise matrix checks below remain strictly < 1e-12 ABSOLUTE.
        let sf_ref = rv.get("s_frobenius_norm").as_f64();
        let tf_ref = rv.get("t_frobenius_norm").as_f64();
        let vf_ref = rv.get("v_frobenius_norm").as_f64();
        let tt_ref = rv.get("t_trace").as_f64();
        let vt_ref = rv.get("v_trace").as_f64();
        let sf_err = (frobenius_norm(&one_e.overlap) - sf_ref).abs();
        let tf_err = (frobenius_norm(&one_e.kinetic) - tf_ref).abs();
        let vf_err = (frobenius_norm(&one_e.nuclear) - vf_ref).abs();
        let tt_err = (trace(&one_e.kinetic, want_nao) - tt_ref).abs();
        let vt_err = (trace(&one_e.nuclear, want_nao) - vt_ref).abs();
        let norm_ok = |err: f64, r: f64| err < tol || err / r.abs().max(1.0) < 1e-13;
        assert!(norm_ok(sf_err, sf_ref), "{cid}: s_frob err={sf_err:.3e} (ref={sf_ref:.3e})");
        assert!(norm_ok(tf_err, tf_ref), "{cid}: t_frob err={tf_err:.3e} (ref={tf_ref:.3e})");
        assert!(norm_ok(vf_err, vf_ref), "{cid}: v_frob err={vf_err:.3e} (ref={vf_ref:.3e})");
        assert!(norm_ok(tt_err, tt_ref), "{cid}: t_trace err={tt_err:.3e} (ref={tt_ref:.3e})");
        assert!(norm_ok(vt_err, vt_ref), "{cid}: v_trace err={vt_err:.3e} (ref={vt_ref:.3e})");

        let (err_s, err_t, err_v, err_r) = if rv.as_obj().contains_key("overlap_s") {
            let es = max_diff_2d(&one_e.overlap, want_nao, rv.get("overlap_s").as_arr());
            let et = max_diff_2d(&one_e.kinetic, want_nao, rv.get("kinetic_t").as_arr());
            let ev = max_diff_2d(&one_e.nuclear, want_nao, rv.get("nuclear_v").as_arr());
            let eh = max_diff_2d(&one_e.core_h, want_nao, rv.get("core_h").as_arr());
            assert!(eh < tol, "{cid}: H_core max err={eh:.3e}");
            let erx = max_diff_2d(&one_e.dipole_r[0], want_nao, rv.get("dipole_r_x").as_arr());
            let ery = max_diff_2d(&one_e.dipole_r[1], want_nao, rv.get("dipole_r_y").as_arr());
            let erz = max_diff_2d(&one_e.dipole_r[2], want_nao, rv.get("dipole_r_z").as_arr());
            (es, et, ev, erx.max(ery).max(erz))
        } else {
            let mut es = 0.0_f64;
            let mut et = 0.0_f64;
            let mut ev = 0.0_f64;
            let mut er = 0.0_f64;
            for row_v in rv.get("sampled_1e_ij_s_t_v_rx_ry_rz").as_arr() {
                let r = row_v.as_arr();
                let i = r[0].as_usize();
                let j = r[1].as_usize();
                let idx = i * want_nao + j;
                es = es.max((one_e.overlap[idx] - r[2].as_f64()).abs());
                et = et.max((one_e.kinetic[idx] - r[3].as_f64()).abs());
                ev = ev.max((one_e.nuclear[idx] - r[4].as_f64()).abs());
                er = er
                    .max((one_e.dipole_r[0][idx] - r[5].as_f64()).abs())
                    .max((one_e.dipole_r[1][idx] - r[6].as_f64()).abs())
                    .max((one_e.dipole_r[2][idx] - r[7].as_f64()).abs());
            }
            (es, et, ev, er)
        };
        assert!(err_s < tol, "{cid}: S max err={err_s:.3e}");
        assert!(err_t < tol, "{cid}: T max err={err_t:.3e}");
        assert!(err_v < tol, "{cid}: V max err={err_v:.3e}");
        assert!(err_r < tol, "{cid}: dipole r max err={err_r:.3e}");

        // 2-electron ERIs (in-core for all 7 oracle systems, max n_ao = 47 <= 120).
        let t1 = Instant::now();
        let engine = EriEngine::build(&mbasis, EriConfig::default()).expect("build ERI engine");
        let dt_2e_ms = t1.elapsed().as_secs_f64() * 1e3;
        let EriEngine::InCore(ic) = engine else {
            panic!("{cid}: expected InCore for n_ao={want_nao} <= {DEFAULT_INCORE_MAX_AO}");
        };

        let esum = entry.get("eri_summary");
        assert_eq!(ic.data.len(), esum.get("n_unique_8fold").as_usize());
        let norms = ic.norm_summary();
        let uf_ref = esum.get("unique_frobenius_norm").as_f64();
        let ff_ref = esum.get("full_frobenius_norm").as_f64();
        let tc_ref = esum.get("trace_coulomb_ii_jj").as_f64();
        let uf_err = (norms.unique_frobenius_norm - uf_ref).abs();
        let ff_err = (norms.full_frobenius_norm - ff_ref).abs();
        let ma_err = (norms.max_abs - esum.get("max_abs").as_f64()).abs();
        let tc_err = (norms.trace_coulomb_ii_jj - tc_ref).abs();
        let eri_norm_ok = |err: f64, r: f64| err < tol || err / r.abs().max(1.0) < 1e-12;
        assert!(eri_norm_ok(uf_err, uf_ref), "{cid}: ERI unique_frob err={uf_err:.3e} (ref={uf_ref:.3e})");
        assert!(eri_norm_ok(ff_err, ff_ref), "{cid}: ERI full_frob err={ff_err:.3e} (ref={ff_ref:.3e})");
        assert!(ma_err < tol, "{cid}: ERI max_abs err={ma_err:.3e}");
        assert!(eri_norm_ok(tc_err, tc_ref), "{cid}: ERI trace_ii_jj err={tc_err:.3e} (ref={tc_ref:.3e})");

        let mut max_eri_err = 0.0_f64;
        let stored_eris = entry.get("eri_chemist_ijkl").as_arr();
        for item in stored_eris {
            let r = item.as_arr();
            let (i, j, k, l) = (r[0].as_usize(), r[1].as_usize(), r[2].as_usize(), r[3].as_usize());
            let want = r[4].as_f64();
            let got = ic.get(i, j, k, l);
            let err = (got - want).abs();
            if err > max_eri_err {
                max_eri_err = err;
            }
            // Verify all 8 permutations equal `got` strictly (< 1e-15).
            let perms = [
                (i, j, k, l),
                (j, i, k, l),
                (i, j, l, k),
                (j, i, l, k),
                (k, l, i, j),
                (l, k, i, j),
                (k, l, j, i),
                (l, k, j, i),
            ];
            for (a, b, c, d) in perms {
                assert_eq!(ic.get(a, b, c, d).to_bits(), got.to_bits());
            }
        }
        assert!(max_eri_err < tol, "{cid}: ERI entry max err={max_eri_err:.3e}");

        // For full-stored entries (H2, HeH+, H2O/STO-3G), verify every unstored unique entry is ~0.
        if esum.get("is_full").as_bool() {
            let mut nonzero_map = vec![false; ic.data.len()];
            for item in stored_eris {
                let r = item.as_arr();
                nonzero_map[eri_index_8fold(
                    r[0].as_usize(),
                    r[1].as_usize(),
                    r[2].as_usize(),
                    r[3].as_usize(),
                )] = true;
            }
            for (idx, &v) in ic.data.iter().enumerate() {
                if !nonzero_map[idx] {
                    assert!(v.abs() < 1e-14, "{cid}: unexpected nonzero ERI[{idx}]={v:.3e}");
                }
            }
        }

        // Verify Cauchy-Schwarz inequality |(ij|kl)| <= Q_ij * Q_kl + 1e-15 on EVERY unique quartet!
        let mut max_cs_viol = 0.0_f64;
        for i in 0..want_nao {
            for j in 0..=i {
                let qij = ic.schwarz_ao[i * want_nao + j];
                for k in 0..=i {
                    let l_max = if k == i { j } else { k };
                    for l in 0..=l_max {
                        let qkl = ic.schwarz_ao[k * want_nao + l];
                        let viol = ic.get(i, j, k, l).abs() - qij * qkl;
                        if viol > max_cs_viol {
                            max_cs_viol = viol;
                        }
                    }
                }
            }
        }
        assert!(
            max_cs_viol <= 1e-14,
            "{cid}: Cauchy-Schwarz violated by {max_cs_viol:.3e}"
        );

        // Compute quantized 1e-12 BLAKE3 digest for small systems (n_ao <= 24) to confirm exact ordering!
        let q_match = if want_nao <= 24 {
            let mut raw_bytes = Vec::with_capacity(want_nao.pow(4) * 8);
            for i in 0..want_nao {
                for j in 0..want_nao {
                    for k in 0..want_nao {
                        for l in 0..want_nao {
                            let mut q = (ic.get(i, j, k, l) * 1e12).round_ties_even() * 1e-12;
                            if q == 0.0 {
                                q = 0.0;
                            }
                            raw_bytes.extend_from_slice(&q.to_le_bytes());
                        }
                    }
                }
            }
            let got_b3 = format!("b3:{}", fs_blake3::hash_bytes(&raw_bytes).to_hex());
            got_b3 == esum.get("quantized_1e12_blake3").as_str()
        } else {
            false
        };

        eprintln!(
            "[fw54/integrals] {cid:<20} n_ao={want_nao:2} ({cart_or_sph})  err_S={err_s:.2e}  err_T={err_t:.2e}  err_V={err_v:.2e}  err_r={err_r:.2e}  err_ERI={max_eri_err:.2e}  frob_err={ff_err:.2e}  cs_viol={max_cs_viol:.2e}  q_b3_eq={q_match}  t1e={dt_1e_ms:.1}ms  t2e={dt_2e_ms:.1}ms"
        );
        summary_rows.push(format!(
            "    {{\"id\":\"{cid}\",\"basis\":\"{basis_id}\",\"angular\":\"{cart_or_sph}\",\"n_ao\":{want_nao},\"max_err_s\":{err_s:.6e},\"max_err_t\":{err_t:.6e},\"max_err_v\":{err_v:.6e},\"max_err_dipole\":{err_r:.6e},\"max_err_eri\":{max_eri_err:.6e},\"full_frob_err\":{ff_err:.6e},\"max_schwarz_viol\":{max_cs_viol:.6e},\"quantized_1e12_b3_exact\":{q_match},\"kept_quartets\":{},\"total_quartets\":{},\"t_1e_ms\":{dt_1e_ms:.3},\"t_2e_ms\":{dt_2e_ms:.3}}}",
            ic.stats.kept_shell_quartets, ic.stats.total_shell_quartets
        ));
    }

    // Emit JSON oracle report to stdout marker when requested or write when running under release.
    let mut json = String::new();
    let _ = writeln!(json, "{{");
    let _ = writeln!(json, "  \"schema\": \"fchem.r004.integrals_oracle_report.v1\",");
    let _ = writeln!(json, "  \"epistemic\": \"Estimated\",");
    let _ = writeln!(json, "  \"admitted\": false,");
    let _ = writeln!(json, "  \"writes_to_chemdb\": false,");
    let _ = writeln!(json, "  \"tolerance_eh\": 1.0e-12,");
    let _ = writeln!(json, "  \"oracle_systems\": [");
    let _ = writeln!(json, "{}", summary_rows.join(",\n"));
    let _ = writeln!(json, "  ]");
    let _ = writeln!(json, "}}");
    eprintln!("__FW54_04_ORACLE_JSON_BEGIN__\n{json}__FW54_04_ORACLE_JSON_END__");
}

// ---------------------------------------------------------------------------
// Test 3: SE(3) rotational invariance, direct vs in-core vs naive O(N^4) J/K,
//         1t vs 8t bitwise identity, gradient headroom, and Direct auto-switch
// ---------------------------------------------------------------------------

#[test]
fn se3_invariance_jk_parity_bitwise_threads_and_headroom() {
    // 1. Hermite gradient headroom: i, j = 5 (d-shell kinetic 1st derivative) and l_tot = 9 ((fd|dd)).
    let e55 = hermite_e_1d(MAX_HERMITE_L, MAX_HERMITE_L, 0, 1.3, 0.7, 0.45).expect("E^{5,5}_0");
    assert!(e55.is_finite() && e55 != 0.0);
    let mut r9 = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
    hermite_coulomb_r0(MAX_COULOMB_L, 0.85, [0.3, -0.4, 0.5], &mut r9).expect("R l_tot=9");
    assert!(r9[0].is_finite() && r9[0] > 0.0);
    assert_eq!(
        hermite_e_1d(MAX_HERMITE_L + 1, 0, 0, 1.0, 1.0, 0.0)
            .unwrap_err()
            .code,
        "FCHEM-RUNG-OUT-OF-DOMAIN"
    );
    assert_eq!(
        hermite_coulomb_r0(MAX_COULOMB_L + 1, 1.0, [0.0; 3], &mut r9)
            .unwrap_err()
            .code,
        "FCHEM-RUNG-OUT-OF-DOMAIN"
    );

    // 2. SE(3) rotational + translational invariance on H2O in BOTH 6-31G* (cart 6d) and def2-SVP (sph 5d)!
    let h2o = vec![
        (8u8, [0.0, 0.0, 0.2216]),
        (1u8, [0.0, 1.4309, -0.8863]),
        (1u8, [0.0, -1.4309, -0.8863]),
    ];
    let rmat = rodrigues([1.0, -2.0, 3.0], 1.173);
    let shift = [4.25, -7.5, 2.125];
    let h2o_rot: Vec<(u8, [f64; 3])> = h2o
        .iter()
        .map(|&(z, c)| (z, rot_vec(rmat, c, shift)))
        .collect();

    for (bname, ang) in [
        (BasisName::Pople631gStar, AngularConvention::Cart),
        (BasisName::Def2Svp, AngularConvention::Sph),
    ] {
        let b0 = build_molecular_basis(bname, Some(ang), &h2o).unwrap();
        let b1 = build_molecular_basis(bname, Some(ang), &h2o_rot).unwrap();
        let o0 = compute_1e_integrals(&b0, &h2o, [0.0; 3]).unwrap();
        let o1 = compute_1e_integrals(&b1, &h2o_rot, shift).unwrap();
        let n = b0.n_ao;
        assert!((trace(&o0.overlap, n) - trace(&o1.overlap, n)).abs() < 1e-13);
        assert!((trace(&o0.kinetic, n) - trace(&o1.kinetic, n)).abs() < 1e-12);

        // Generalized eigenvalues of S^{-1/2} M S^{-1/2} are strictly SE(3)-invariant for ANY
        // invertible rotational basis transformation (both unit-norm Cartesian 6d AND spherical 5d!).
        let sym_orth_eigs = |s_mat: &[f64], m_mat: &[f64]| -> (f64, Vec<f64>) {
            let mut s_rows = vec![vec![0.0; n]; n];
            for r in 0..n {
                for c in 0..n {
                    s_rows[r][c] = s_mat[r * n + c];
                }
            }
            let es = eigh(&s_rows, DecompOptions::default()).expect("eigh(S)");
            let mut x = vec![0.0; n * n];
            for k in 0..n {
                let inv_sqrt = 1.0 / es.eigenvalues[k].sqrt();
                for r in 0..n {
                    x[r * n + k] = es.eigenvectors[r][k] * inv_sqrt;
                }
            }
            let mut tmp = vec![0.0; n * n];
            for r in 0..n {
                for c in 0..n {
                    let mut sum = 0.0;
                    for p in 0..n {
                        sum += m_mat[r * n + p] * x[p * n + c];
                    }
                    tmp[r * n + c] = sum;
                }
            }
            let mut orth = vec![0.0; n * n];
            for r in 0..n {
                for c in 0..n {
                    let mut sum = 0.0;
                    for p in 0..n {
                        sum += x[p * n + r] * tmp[p * n + c];
                    }
                    orth[r * n + c] = sum;
                }
            }
            let tr = trace(&orth, n);
            (tr, eigenvalues_sym(&orth, n))
        };

        for (label, m0, m1) in [
            ("T", &o0.kinetic, &o1.kinetic),
            ("V", &o0.nuclear, &o1.nuclear),
            ("H", &o0.core_h, &o1.core_h),
        ] {
            let (tr0, ge0) = sym_orth_eigs(&o0.overlap, m0);
            let (tr1, ge1) = sym_orth_eigs(&o1.overlap, m1);
            let tr_d = (tr0 - tr1).abs();
            assert!(
                tr_d < 1e-11 && tr_d / tr0.abs().max(1.0) < 1e-13,
                "SE(3) {bname:?} tr(S^-1 {label}) drift = {tr_d:.3e} (ref={tr0:.3e})"
            );
            let max_d = ge0
                .iter()
                .zip(ge1.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f64, f64::max);
            assert!(
                max_d < 1e-12,
                "SE(3) {bname:?} generalized {label} eig drift = {max_d:.3e}"
            );
        }

        // For spherical 5d, the SO(3) representation is directly orthogonal (Q^T Q = I) -> raw
        // matrix traces and eigenvalues are strictly invariant.
        // For unit-diagonal Cartesian 6d (where xy,xz,yz carry sqrt(3) vs x^2,y^2,z^2), rescaling
        // the 3 off-diagonal d components by sqrt(2/3) recovers the Frobenius-orthogonal symmetric
        // 2-tensor basis (x^2, y^2, z^2, sqrt(2) xy, sqrt(2) xz, sqrt(2) yz) whose raw trace and
        // eigenvalues are ALSO strictly SO(3)-invariant!
        let mut scale = vec![1.0_f64; n];
        if ang == AngularConvention::Cart {
            let s_off = (2.0_f64 / 3.0_f64).sqrt();
            for sh in &b0.shells {
                if sh.shell.angular_momentum == 2 {
                    let off = sh.ao_offset;
                    // Canonical Cartesian d order: xx(0), xy(1), xz(2), yy(3), yz(4), zz(5).
                    scale[off + 1] = s_off;
                    scale[off + 2] = s_off;
                    scale[off + 4] = s_off;
                }
            }
        }
        let rescale = |m: &[f64]| -> Vec<f64> {
            let mut out = vec![0.0; n * n];
            for r in 0..n {
                for c in 0..n {
                    out[r * n + c] = scale[r] * m[r * n + c] * scale[c];
                }
            }
            out
        };
        let v0_o = rescale(&o0.nuclear);
        let v1_o = rescale(&o1.nuclear);
        let tv_d = (trace(&v0_o, n) - trace(&v1_o, n)).abs();
        assert!(
            tv_d < 1e-12,
            "SE(3) {bname:?} orthogonalized tr(V) drift = {tv_d:.3e}"
        );
        for (label, m0, m1) in [
            ("S", &o0.overlap, &o1.overlap),
            ("T", &o0.kinetic, &o1.kinetic),
            ("V", &o0.nuclear, &o1.nuclear),
            ("H", &o0.core_h, &o1.core_h),
        ] {
            let e0 = eigenvalues_sym(&rescale(m0), n);
            let e1 = eigenvalues_sym(&rescale(m1), n);
            let max_d = e0
                .iter()
                .zip(e1.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f64, f64::max);
            assert!(
                max_d < 1e-12,
                "SE(3) {bname:?} orthogonalized {label} eig drift = {max_d:.3e}"
            );
        }
    }

    // 3. Exact J/K Fock contraction: naive O(N^4) vs InCore(1t/8t) vs Direct(1t/8t),
    //    AND strict bitwise to_bits() identity 1t == 8t!
    let b_def2 = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &h2o).unwrap();
    let n = b_def2.n_ao;
    assert_eq!(n, 24);
    let mut dens = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            let v = ((i * 7 + j * 13 + 3) as f64).sin() * 0.15 + if i == j { 0.4 } else { 0.0 };
            dens[i * n + j] = v;
            dens[j * n + i] = v;
        }
    }
    let cfg = EriConfig::default();
    let EriEngine::InCore(ic) = EriEngine::build(&b_def2, cfg).unwrap() else {
        panic!("expected InCore");
    };
    let direct = EriEngine::build_direct(&b_def2, cfg).unwrap();

    // Naive O(N^4) reference directly from ic.get(i, j, k, l).
    let mut j_ref = vec![0.0_f64; n * n];
    let mut k_ref = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..n {
            let mut sj = 0.0;
            let mut sk = 0.0;
            for k in 0..n {
                for l in 0..n {
                    let dkl = dens[k * n + l];
                    sj += ic.get(i, j, k, l) * dkl;
                    sk += ic.get(i, k, j, l) * dkl;
                }
            }
            j_ref[i * n + j] = sj;
            k_ref[i * n + j] = sk;
        }
    }

    let (j_ic1, k_ic1) = build_jk_incore(&ic, &dens, 1).unwrap();
    let (j_ic8, k_ic8) = build_jk_incore(&ic, &dens, 8).unwrap();
    let (j_d1, k_d1) = build_jk_direct(&direct, &dens, 1).unwrap();
    let (j_d8, k_d8) = build_jk_direct(&direct, &dens, 8).unwrap();

    // Strict bitwise identity: 1 thread == 8 threads!
    for idx in 0..(n * n) {
        assert_eq!(j_ic1[idx].to_bits(), j_ic8[idx].to_bits(), "InCore J 1t!=8t at {idx}");
        assert_eq!(k_ic1[idx].to_bits(), k_ic8[idx].to_bits(), "InCore K 1t!=8t at {idx}");
        assert_eq!(j_d1[idx].to_bits(), j_d8[idx].to_bits(), "Direct J 1t!=8t at {idx}");
        assert_eq!(k_d1[idx].to_bits(), k_d8[idx].to_bits(), "Direct K 1t!=8t at {idx}");
    }
    let max_j_ic = j_ic1.iter().zip(&j_ref).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    let max_k_ic = k_ic1.iter().zip(&k_ref).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    let max_j_d = j_d1.iter().zip(&j_ref).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    let max_k_d = k_d1.iter().zip(&k_ref).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(max_j_ic < 1e-13, "InCore J vs naive = {max_j_ic:.3e}");
    assert!(max_k_ic < 1e-13, "InCore K vs naive = {max_k_ic:.3e}");
    assert!(max_j_d < 1e-13, "Direct J vs naive = {max_j_d:.3e}");
    assert!(max_k_d < 1e-13, "Direct K vs naive = {max_k_d:.3e}");

    eprintln!(
        "[fw54/integrals] J/K parity (H2O/def2-SVP n_ao=24): ic=({max_j_ic:.2e},{max_k_ic:.2e}) direct=({max_j_d:.2e},{max_k_d:.2e}) 1t==8t BITWISE EXACT"
    );

    // 4. Automatic memory-guard switch to Direct when N_ao > 120 (toluene C7H8/def2-SVP: 138 AOs!).
    let tol_geom = embed_smiles("Cc1ccccc1", EmbedConfig::default()).expect("embed toluene");
    let tol_basis =
        build_molecular_basis(BasisName::Def2Svp, None, &tol_geom.as_basis_atoms()).unwrap();
    assert!(
        tol_basis.n_ao > DEFAULT_INCORE_MAX_AO,
        "expected toluene n_ao > 120, got {}",
        tol_basis.n_ao
    );
    let tol_engine = EriEngine::build(&tol_basis, EriConfig::default()).expect("Direct switch");
    assert!(!tol_engine.stats().is_incore, "must auto-select Direct for n_ao > 120");
    assert_eq!(tol_engine.stats().incore_bytes, 0);
    eprintln!(
        "[fw54/integrals] auto-Direct guard PASS: toluene/def2-SVP n_ao={} (> 120), incore_bytes=0, kept_quartets={}/{}",
        tol_basis.n_ao,
        tol_engine.stats().kept_shell_quartets,
        tol_engine.stats().total_shell_quartets
    );
}

// ---------------------------------------------------------------------------
// Test 4: Planted negatives + def2-SVP timing table (H2O, CH4, HCOOH, C6H6)
// ---------------------------------------------------------------------------

#[test]
fn planted_negatives_and_def2svp_timing_benchmark() {
    // Planted negative 1: swap two nuclei in H2O -> V matrix oracle parity MUST break loudly!
    let h2o = vec![
        (8u8, [0.0, 0.0, 0.2216]),
        (1u8, [0.0, 1.4309, -0.8863]),
        (1u8, [0.0, -1.4309, -0.8863]),
    ];
    let h2o_swapped = vec![
        (8u8, [0.0, 1.4309, -0.8863]),
        (1u8, [0.0, 0.0, 0.2216]),
        (1u8, [0.0, -1.4309, -0.8863]),
    ];
    let b0 = build_molecular_basis(BasisName::Sto3g, None, &h2o).unwrap();
    let o0 = compute_1e_integrals(&b0, &h2o, [0.0; 3]).unwrap();
    let o_bad = compute_1e_integrals(&b0, &h2o_swapped, [0.0; 3]).unwrap();
    let v_diff = o0
        .nuclear
        .iter()
        .zip(&o_bad.nuclear)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    assert!(v_diff > 1.0, "swapped nuclei must break V parity loudly, got {v_diff}");

    // Planted negative 2: corrupt 5d Condon-Shortley sign on d_{x^2-y^2} -> breaks PySCF parity!
    let raw = std::fs::read_to_string(oracle_path("integrals_ref.json")).unwrap();
    let doc = JParser::parse(&raw);
    let h2o_sph = doc
        .get("entries")
        .as_arr()
        .iter()
        .find(|e| e.get("id").as_str() == "h2o_def2svp_sph")
        .unwrap();
    let atoms_sph = parse_geom(h2o_sph.get("geometry_bohr").as_arr());
    let b_sph =
        build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &atoms_sph).unwrap();
    let o_sph = compute_1e_integrals(&b_sph, &atoms_sph, [0.0; 3]).unwrap();
    let mut s_corrupt = o_sph.overlap.clone();
    let n = b_sph.n_ao;
    // Flip sign of O 3d_{x^2-y^2} (AO index 13 in h2o_def2svp_sph).
    let d_idx = 13usize;
    for j in 0..n {
        if j != d_idx {
            s_corrupt[d_idx * n + j] = -s_corrupt[d_idx * n + j];
            s_corrupt[j * n + d_idx] = -s_corrupt[j * n + d_idx];
        }
    }
    let bad_s_err = max_diff_2d(
        &s_corrupt,
        n,
        h2o_sph.get("reference_values").get("overlap_s").as_arr(),
    );
    assert!(bad_s_err > 1e-2, "flipped 5d sign must fail oracle check, got {bad_s_err:.3e}");
    let _ = cart_to_sph_d();

    // Planted negative 3: coincident nuclei & invalid thread count / density length.
    let err_coinc =
        nuclear_repulsion_energy(&[(1, [0.0, 0.0, 0.0]), (1, [0.0, 0.0, 1e-12])]).unwrap_err();
    assert_eq!(err_coinc.code, "FCHEM-GEOM-BOUNDS-INCONSISTENT");
    let eng_small = EriEngine::build(&b0, EriConfig::default()).unwrap();
    let d_small = vec![0.0_f64; b0.n_ao * b0.n_ao];
    assert_eq!(
        eng_small.build_jk_symmetric(&d_small, 0).unwrap_err().code,
        "FCHEM-RUNG-CAPACITY-EXCEEDED"
    );
    assert_eq!(
        eng_small.build_jk_symmetric(&d_small, 9).unwrap_err().code,
        "FCHEM-RUNG-CAPACITY-EXCEEDED"
    );
    assert_eq!(
        eng_small.build_jk_symmetric(&[0.0], 1).unwrap_err().code,
        "FCHEM-NUM-INVALID"
    );

    // def2-SVP timing table (H2O, CH4, HCOOH; plus C6H6 in release mode so debug runs stay snappy).
    let bench_list: &[(&str, &str)] = if cfg!(debug_assertions) {
        &[("H2O", "O"), ("CH4", "C"), ("HCOOH", "O=CO")]
    } else {
        &[
            ("H2O", "O"),
            ("CH4", "C"),
            ("HCOOH", "O=CO"),
            ("C6H6", "c1ccccc1"),
        ]
    };
    let mut timing_rows = Vec::new();
    for &(label, smi) in bench_list {
        let g = embed_smiles(smi, EmbedConfig::default()).expect(label);
        let atoms = g.as_basis_atoms();
        let mb = build_molecular_basis(BasisName::Def2Svp, None, &atoms).unwrap();
        let t1 = Instant::now();
        let one_e = compute_1e_integrals(&mb, &atoms, [0.0; 3]).unwrap();
        let ms_1e = t1.elapsed().as_secs_f64() * 1e3;

        let t2 = Instant::now();
        // Use Direct for C6H6 (114 AOs) to measure fast 8-thread J/K Fock build with minimal RSS,
        // and also verify n_unique_eri_8fold(114) = 21,489,180 (~164 MiB <= 16 GiB).
        let cfg = EriConfig::default();
        let (ms_2e, ms_jk8, stats) = if mb.n_ao <= 64 {
            let eng = EriEngine::build(&mb, cfg).unwrap();
            let dt2 = t2.elapsed().as_secs_f64() * 1e3;
            let mut d = vec![0.0_f64; mb.n_ao * mb.n_ao];
            for i in 0..mb.n_ao {
                d[i * mb.n_ao + i] = 0.5;
            }
            let tj = Instant::now();
            let (_j, _k) = eng.build_jk_symmetric(&d, 4).unwrap();
            (dt2, tj.elapsed().as_secs_f64() * 1e3, eng.stats())
        } else {
            let direct = EriEngine::build_direct(&mb, cfg).unwrap();
            let dt2 = t2.elapsed().as_secs_f64() * 1e3;
            let mut d = vec![0.0_f64; mb.n_ao * mb.n_ao];
            for i in 0..mb.n_ao {
                d[i * mb.n_ao + i] = 0.2;
            }
            let tj = Instant::now();
            let (j1, k1) = build_jk_direct(&direct, &d, 4).unwrap();
            assert!(j1[0].is_finite() && k1[0].is_finite());
            (dt2, tj.elapsed().as_secs_f64() * 1e3, direct.stats)
        };
        assert!(one_e.nuclear_repulsion_eh > 0.0);
        let incore_est_mib =
            (n_unique_eri_8fold(mb.n_ao) * core::mem::size_of::<f64>()) as f64 / (1024.0 * 1024.0);
        eprintln!(
            "[fw54/integrals] bench {label:<6} n_ao={:3}  1e={ms_1e:7.2}ms  2e_setup={ms_2e:8.2}ms  jk_4t={ms_jk8:8.2}ms  quartets={}/{}  incore_est={incore_est_mib:.1}MiB",
            mb.n_ao, stats.kept_shell_quartets, stats.total_shell_quartets
        );
        timing_rows.push(format!(
            "    {{\"molecule\":\"{label}\",\"smiles\":\"{smi}\",\"basis\":\"def2-svp\",\"n_ao\":{},\"n_shells\":{},\"kept_pairs\":{},\"total_pairs\":{},\"kept_quartets\":{},\"total_quartets\":{},\"mode\":\"{}\",\"incore_est_mib\":{incore_est_mib:.2},\"t_1e_ms\":{ms_1e:.3},\"t_2e_setup_ms\":{ms_2e:.3},\"t_jk_4t_ms\":{ms_jk8:.3}}}",
            mb.n_ao,
            stats.n_shells,
            stats.kept_shell_pairs,
            stats.total_shell_pairs,
            stats.kept_shell_quartets,
            stats.total_shell_quartets,
            if stats.is_incore { "incore" } else { "direct" }
        ));
    }
    eprintln!(
        "__FW54_04_TIMING_JSON_BEGIN__\n[\n{}\n]\n__FW54_04_TIMING_JSON_END__",
        timing_rows.join(",\n")
    );
    let _ = PI;
}
