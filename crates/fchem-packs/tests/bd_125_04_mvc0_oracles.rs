//! `BD-125.04`: MVC-0 item 4 planted-truth analytical physics oracle fixtures — curated,
//! strictly synthetic (`NL-01`, `NL-05`), and sealed with closed-form references through
//! `BD-052`'s `CorpusSeal` (`fchem_packs::seal::seal_digest`).
//!
//! Scope boundary (`BD-125.04` §4): This test validates curation, synthetic labelling, closed-form
//! reference presence/consistency, and `BD-052.04`'s file-order & 1-byte tamper seal properties.
//! It NEVER claims a `G-VV-CG2-02` pass (executing `G-VV-CG2-02` on these sealed fixtures belongs
//! to `BD-136` and `BD-088`).

mod support;

use fchem_packs::pack::PackId;
use fchem_packs::seal::{SEAL_FILE, SealEntry, seal_digest};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;
use support::{CASES, Line, Rng, b3, b3_of, case_seed, emit, json_str, master_seed, scratch, workspace};

const ORACLE_DIR: &str = "data/mvc0-oracles";
const REQUIRED_ORACLES: [&str; 5] = [
    "fchem-oracle-contact-gf02b",
    "fchem-oracle-gf11",
    "fchem-oracle-gf54",
    "fchem-oracle-maxwell-wlf-gf01",
    "fchem-oracle-pcm-composite-gf02a",
];

#[derive(Debug, Clone)]
struct ParsedOracle {
    pack_id: PackId,
    file_name: String,
    file_digest: [u8; 32],
    ref_digest: [u8; 32],
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn unquote(raw: &str) -> Result<String, String> {
    let Some(inner) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return Err(format!("expected quoted string, got `{raw}`"));
    };
    Ok(inner.replace("\\\"", "\"").replace("\\\\", "\\"))
}

fn canonical_kv_bytes(map: &BTreeMap<String, String>) -> Vec<u8> {
    let mut out = String::new();
    for (k, v) in map {
        out.push_str(k);
        out.push('=');
        out.push_str(v);
        out.push('\n');
    }
    out.into_bytes()
}

fn parse_oracle_file(path: &Path) -> Result<ParsedOracle, String> {
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let bytes = std::fs::read(path).map_err(|e| format!("{file_name}: read failed: {e}"))?;
    let file_digest = *fs_blake3::hash_bytes(&bytes).as_bytes();
    let text = std::str::from_utf8(&bytes)
        .map_err(|e| format!("{file_name} ({}): invalid UTF-8: {e}", b3_of(&file_digest)))?;

    let mut root = BTreeMap::new();
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut current_section: Option<String> = None;

    for (idx, raw_line) in text.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let Some(name) = rest.strip_suffix(']') else {
                return Err(format!(
                    "{file_name} ({}) line {}: unclosed section `{line}`",
                    b3_of(&file_digest),
                    idx + 1
                ));
            };
            current_section = Some(name.trim().to_owned());
            sections.entry(name.trim().to_owned()).or_default();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!(
                "{file_name} ({}) line {}: malformed key=value `{line}`",
                b3_of(&file_digest),
                idx + 1
            ));
        };
        let key = k.trim().to_owned();
        let val = v.trim().to_owned();
        match &current_section {
            None => {
                root.insert(key, val);
            }
            Some(sec) => {
                sections.entry(sec.clone()).or_default().insert(key, val);
            }
        }
    }

    // Check required check07_oracle fields and synthetic labelling (NL-01 / NL-05).
    for req_root in ["role", "tool", "version", "input_hash"] {
        if !root.contains_key(req_root) {
            return Err(format!(
                "{file_name} ({}): missing root field `{req_root}`",
                b3_of(&file_digest)
            ));
        }
    }
    if unquote(&root["role"])? != "oracle" {
        return Err(format!(
            "{file_name} ({}): role must be `oracle`",
            b3_of(&file_digest)
        ));
    }

    let meta = sections.get("meta").ok_or_else(|| {
        format!(
            "{file_name} ({}): missing `[meta]` section",
            b3_of(&file_digest)
        )
    })?;
    if meta.get("synthetic").map(String::as_str) != Some("true")
        || meta.get("measured_corpus_eligible").map(String::as_str) != Some("false")
        || meta.get("origin").and_then(|s| unquote(s).ok()).as_deref() != Some("Synthetic")
    {
        return Err(format!(
            "{file_name} ({}): NL-01/NL-05 violation — item 4 oracle must be synthetic=true, measured_corpus_eligible=false, origin=\"Synthetic\"",
            b3_of(&file_digest)
        ));
    }
    if meta.get("cg2_02_executed").map(String::as_str) != Some("false") {
        return Err(format!(
            "{file_name} ({}): BD-125.04 must never cite a G-VV-CG2-02 pass (cg2_02_executed must be false)",
            b3_of(&file_digest)
        ));
    }
    let pack_id_str = meta
        .get("pack_id")
        .ok_or_else(|| format!("{file_name} ({}): missing meta.pack_id", b3_of(&file_digest)))
        .and_then(|s| unquote(s))?;
    let pack_id = PackId::parse(&pack_id_str)
        .map_err(|e| format!("{file_name} ({}): invalid pack_id `{pack_id_str}`: {e}", b3_of(&file_digest)))?;

    let conv = sections.get("convention_vector").ok_or_else(|| {
        format!(
            "{file_name} ({}): missing `[convention_vector]`",
            b3_of(&file_digest)
        )
    })?;
    if conv.is_empty() {
        return Err(format!(
            "{file_name} ({}): empty `[convention_vector]`",
            b3_of(&file_digest)
        ));
    }

    let inputs_raw = sections.get("inputs").ok_or_else(|| {
        format!(
            "{file_name} ({}): missing `[inputs]`",
            b3_of(&file_digest)
        )
    })?;
    let mut inputs_decoded = BTreeMap::new();
    for (k, v) in inputs_raw {
        inputs_decoded.insert(k.clone(), unquote(v)?);
    }
    let want_input_hash = b3(&canonical_kv_bytes(&inputs_decoded));
    let got_input_hash = unquote(&root["input_hash"])?;
    if got_input_hash != want_input_hash {
        return Err(format!(
            "{file_name} ({}): input_hash mismatch: declared {got_input_hash}, computed {want_input_hash}",
            b3_of(&file_digest)
        ));
    }

    let ref_raw = sections.get("closed_form_reference").ok_or_else(|| {
        format!(
            "{file_name} ({}): missing `[closed_form_reference]` section",
            b3_of(&file_digest)
        )
    })?;
    if ref_raw.is_empty() {
        return Err(format!(
            "{file_name} ({}): empty `[closed_form_reference]` section",
            b3_of(&file_digest)
        ));
    }
    let mut ref_decoded = BTreeMap::new();
    for (k, v) in ref_raw {
        ref_decoded.insert(k.clone(), unquote(v)?);
    }
    let ref_digest = *fs_blake3::hash_bytes(&canonical_kv_bytes(&ref_decoded)).as_bytes();
    let declared_ref_b3 = meta
        .get("closed_form_reference_blake3")
        .ok_or_else(|| {
            format!(
                "{file_name} ({}): missing meta.closed_form_reference_blake3",
                b3_of(&file_digest)
            )
        })
        .and_then(|s| unquote(s))?;
    if declared_ref_b3 != b3_of(&ref_digest) {
        return Err(format!(
            "{file_name} ({}): closed_form_reference_blake3 mismatch: declared {declared_ref_b3}, computed {}",
            b3_of(&file_digest),
            b3_of(&ref_digest)
        ));
    }

    let crit = sections.get("cg2_02_criteria").ok_or_else(|| {
        format!(
            "{file_name} ({}): missing `[cg2_02_criteria]`",
            b3_of(&file_digest)
        )
    })?;
    if crit.get("closed_form_rel_tol").and_then(|s| unquote(s).ok()).as_deref() != Some("1e-9")
        || crit.get("discretised_gate").and_then(|s| unquote(s).ok()).as_deref()
            != Some("CG1-order-gate")
    {
        return Err(format!(
            "{file_name} ({}): missing required CG2-02 tolerances (1e-9 + CG1-order-gate)",
            b3_of(&file_digest)
        ));
    }

    Ok(ParsedOracle {
        pack_id,
        file_name,
        file_digest,
        ref_digest,
        sections,
    })
}

fn scan_oracle_dir(dir: &Path) -> Result<(Vec<ParsedOracle>, [u8; 32], String), String> {
    let mut names = Vec::new();
    let rd = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot list oracle dir `{}`: {e}", dir.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| format!("read_dir entry failed: {e}"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == SEAL_FILE {
            continue;
        }
        if !name.ends_with(".toml") {
            return Err(format!("stray non-TOML file `{name}` in {}", dir.display()));
        }
        names.push(name);
    }
    names.sort();

    let mut oracles = Vec::with_capacity(names.len());
    let mut entries = Vec::with_capacity(names.len());
    for name in &names {
        let parsed = parse_oracle_file(&dir.join(name))?;
        entries.push(SealEntry {
            pack_id: parsed.pack_id.clone(),
            content_hash: parsed.file_digest,
            composite_digest: parsed.ref_digest,
            kind: "synthetic-oracle-v1".to_owned(),
            origin: "Synthetic".to_owned(),
            role: "oracle".to_owned(),
            wire_version: 1,
        });
        oracles.push(parsed);
    }
    let digest = seal_digest(&entries);
    entries.sort_by(|a, b| a.pack_id.cmp(&b.pack_id));

    let mut seal_text = format!(
        "fchem.corpus-seal.v1\npartition\t{ORACLE_DIR}\npacks\t{}\n",
        entries.len()
    );
    for e in &entries {
        seal_text.push_str(&format!(
            "pack\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            e.pack_id,
            e.kind,
            e.origin,
            e.role,
            e.wire_version,
            b3_of(&e.content_hash),
            b3_of(&e.composite_digest)
        ));
    }
    seal_text.push_str(&format!("seal\t{}\n", b3_of(&digest)));

    Ok((oracles, digest, seal_text))
}

fn verify_sealed_oracle_dir(dir: &Path) -> Result<(Vec<ParsedOracle>, [u8; 32], String), String> {
    let (oracles, digest, expected_seal) = scan_oracle_dir(dir)?;
    let seal_path = dir.join(SEAL_FILE);
    let on_disk = std::fs::read_to_string(&seal_path).map_err(|_| {
        format!(
            "missing SEAL at `{}` (recomputed seal {})",
            seal_path.display(),
            b3_of(&digest)
        )
    })?;
    if on_disk != expected_seal {
        return Err(format!(
            "SEAL mismatch in `{}`: recomputed {} disagrees with SEAL on disk",
            dir.display(),
            b3_of(&digest)
        ));
    }
    Ok((oracles, digest, expected_seal))
}

fn ref_f64(oracle: &ParsedOracle, key: &str) -> f64 {
    let raw = oracle.sections["closed_form_reference"]
        .get(key)
        .unwrap_or_else(|| panic!("{}: missing reference key `{key}`", oracle.file_name));
    unquote(raw)
        .expect("quoted float")
        .parse::<f64>()
        .unwrap_or_else(|e| panic!("{}: parse f64 `{key}`={raw}: {e}", oracle.file_name))
}

fn inp_f64(oracle: &ParsedOracle, key: &str) -> f64 {
    let raw = oracle.sections["inputs"]
        .get(key)
        .unwrap_or_else(|| panic!("{}: missing input key `{key}`", oracle.file_name));
    unquote(raw)
        .expect("quoted float")
        .parse::<f64>()
        .unwrap_or_else(|e| panic!("{}: parse f64 `{key}`={raw}: {e}", oracle.file_name))
}

/// Pure-Rust erf(x) (Abramowitz & Stegun / rational series to < 1e-15 on [0, 3]) for independent
/// analytical cross-checking of the curated closed-form references.
fn erf_precise(x: f64) -> f64 {
    // Power series for small/moderate x (converges to machine precision in <= 40 terms for |x| <= 2.5).
    let mut sum = x;
    let mut term = x;
    let x2 = x * x;
    for n in 1..60 {
        term *= -x2 / (n as f64);
        let add = term / (2 * n + 1) as f64;
        sum += add;
        if add.abs() <= 1e-17 * sum.abs() {
            break;
        }
    }
    (2.0 / std::f64::consts::PI.sqrt()) * sum
}

fn assert_rel_close(label: &str, got: f64, want: f64, rel_tol: f64) {
    let denom = want.abs().max(1e-15);
    let rel = (got - want).abs() / denom;
    assert!(
        rel <= rel_tol,
        "{label}: got={got:.15e}, want={want:.15e}, rel_err={rel:.3e} > {rel_tol:.1e}"
    );
}

#[test]
fn bd_125_04_item4_fixtures_curated_synthetic_and_sealed_with_closed_form_references() {
    let started = Instant::now();
    let dir = workspace().join(ORACLE_DIR);
    let (oracles, seal_hash, _seal_text) = verify_sealed_oracle_dir(&dir)
        .unwrap_or_else(|e| panic!("BD-125.04 sealed oracle check failed: {e}"));

    let got_ids: Vec<&str> = oracles.iter().map(|o| o.pack_id.as_str()).collect();
    assert_eq!(got_ids, REQUIRED_ORACLES, "exact 5 MVC-0 item 4 fixtures");

    // Independent closed-form sanity cross-checks for all 5 fixtures (NEVER citing a G-VV-CG2-02 pass).
    let by_id: BTreeMap<&str, &ParsedOracle> =
        oracles.iter().map(|o| (o.pack_id.as_str(), o)).collect();

    // 1. GF-11 one-phase Stefan slab
    let gf11 = by_id["fchem-oracle-gf11"];
    let lam11 = ref_f64(gf11, "lambda");
    let ste11 = inp_f64(gf11, "stefan_number_hot");
    let lhs11 = lam11 * (lam11 * lam11).exp() * erf_precise(lam11);
    assert_rel_close("GF-11 transcendental root", lhs11, ste11 / std::f64::consts::PI.sqrt(), 1e-12);
    let c_surf11 = ref_f64(gf11, "surface_flux_coeff_w_m2_s_half");
    let c_lat11 = ref_f64(gf11, "latent_front_flux_coeff_w_m2_s_half");
    assert_rel_close("GF-11 C_surface", c_surf11, 473.262845815466, 1e-11);
    assert_rel_close("GF-11 C_latent", c_lat11, 450.899182901365, 1e-11);
    assert_rel_close(
        "GF-11 front = exp(-lam^2)*surface",
        c_lat11,
        (-lam11 * lam11).exp() * c_surf11,
        1e-12,
    );
    let q_bal11 = ref_f64(gf11, "q_surface_300s_j_m2")
        - (ref_f64(gf11, "q_sensible_liquid_300s_j_m2") + ref_f64(gf11, "q_latent_300s_j_m2"));
    assert!(q_bal11.abs() < 1e-9, "GF-11 balance residual {q_bal11:.3e}");

    // 2. GF-54 two-phase subcooled Stefan slab + 4 ledgers + 10 mm plane arm
    let gf54 = by_id["fchem-oracle-gf54"];
    let lam54 = ref_f64(gf54, "lambda");
    let ste_h = inp_f64(gf54, "stefan_number_hot");
    let ste_s = inp_f64(gf54, "stefan_number_subcool");
    let erf54 = erf_precise(lam54);
    let erfc54 = 1.0 - erf54;
    let rhs54 = (ste_h / erf54 - ste_s / erfc54) * (-lam54 * lam54).exp();
    assert_rel_close("GF-54 transcendental root", std::f64::consts::PI.sqrt() * lam54, rhs54, 1e-12);
    let c_surf54 = ref_f64(gf54, "surface_flux_coeff_w_m2_s_half");
    let c_lat54 = ref_f64(gf54, "latent_front_flux_coeff_w_m2_s_half");
    assert_rel_close("GF-54 C_surface", c_surf54, 629.254760213752, 1e-11);
    assert_rel_close("GF-54 C_latent", c_lat54, 336.734055056561, 1e-11);
    assert!(c_surf54 > c_surf11, "PD-154 physical check: subcooled surface flux exceeds GF-11");
    let q_surf54 = ref_f64(gf54, "q_surface_300s_j_m2");
    let q_liq54 = ref_f64(gf54, "q_sensible_liquid_300s_j_m2");
    let q_sol10 = ref_f64(gf54, "q_sensible_solid_10mm_slab_300s_j_m2");
    let q_lat54 = ref_f64(gf54, "q_latent_300s_j_m2");
    let q_plane10 = ref_f64(gf54, "q_rear_plane_10mm_300s_j_m2");
    assert_rel_close("GF-54 10 mm rear ledger", q_plane10, 4_165.477792824134, 1e-11);
    let bal54_10 = q_surf54 - (q_liq54 + q_sol10 + q_lat54 + q_plane10);
    assert!(bal54_10.abs() < 1e-9, "GF-54 10 mm 4-ledger residual {bal54_10:.3e}");

    // 3. Contact step GF-02b
    let contact = by_id["fchem-oracle-contact-gf02b"];
    let es = inp_f64(contact, "e_skin_w_s_half_m2_k");
    let em = inp_f64(contact, "e_material_w_s_half_m2_k");
    let ts = inp_f64(contact, "t_skin_k");
    let tm = inp_f64(contact, "t_material_k");
    let tc = (es * ts + em * tm) / (es + em);
    assert_rel_close("GF-02b T_c K", ref_f64(contact, "t_contact_k"), tc, 1e-14);
    assert_rel_close("GF-02b T_c C", ref_f64(contact, "t_contact_c"), 26.5, 1e-14);

    // 4. Generalized Maxwell harmonic + WLF (GF-01 + CG3-05)
    let mw = by_id["fchem-oracle-maxwell-wlf-gf01"];
    assert_rel_close("GF-01 E'", ref_f64(mw, "e_storage_ref_pa"), 5.5e6, 1e-14);
    assert_rel_close("GF-01 E''", ref_f64(mw, "e_loss_ref_pa"), 4.5e6, 1e-14);
    assert_rel_close("GF-01 tan_delta", ref_f64(mw, "tan_delta_ref"), 9.0 / 11.0, 1e-14);
    let c1 = inp_f64(mw, "wlf_c1");
    let c2 = inp_f64(mw, "wlf_c2_k");
    let tref = inp_f64(mw, "wlf_t_ref_k");
    let treref = inp_f64(mw, "wlf_t_reref_k");
    let teval = inp_f64(mw, "wlf_t_eval_k");
    let c1_p = ref_f64(mw, "wlf_reref_c1");
    let c2_p = ref_f64(mw, "wlf_reref_c2_k");
    assert_rel_close("WLF pole invariant", treref - c2_p, tref - c2, 1e-14);
    let log_direct = -c1 * (teval - tref) / (c2 + (teval - tref));
    let log_via_reref =
        -c1 * (treref - tref) / (c2 + (treref - tref)) - c1_p * (teval - treref) / (c2_p + (teval - treref));
    assert!((log_direct - log_via_reref).abs() < 1e-13, "WLF transitivity");

    // 5. PcmComposite enthalpy & entropy closure (GF-02a)
    let pcm = by_id["fchem-oracle-pcm-composite-gf02a"];
    assert_rel_close("GF-02a PCM enthalpy", ref_f64(pcm, "delta_h_pcm_j_kg"), 240_000.0, 1e-14);
    let w_p = inp_f64(pcm, "w_pcm");
    let w_m = inp_f64(pcm, "w_matrix");
    let dh_comp = w_m * ref_f64(pcm, "delta_h_matrix_j_kg") + w_p * ref_f64(pcm, "delta_h_pcm_j_kg");
    assert_rel_close("PcmComposite additive enthalpy", ref_f64(pcm, "delta_h_composite_j_kg"), dh_comp, 1e-14);
    let ds_total = ref_f64(pcm, "delta_s_sensible_j_kg_k") + ref_f64(pcm, "delta_s_latent_j_kg_k");
    assert_rel_close("PcmComposite entropy closure", ref_f64(pcm, "delta_s_composite_j_kg_k"), ds_total, 1e-14);

    // Negative arms: unsealed directory and reference-missing fixture MUST fail clearly.
    let unsealed = scratch("bd125-04-unsealed");
    for o in &oracles {
        let src = dir.join(&o.file_name);
        std::fs::copy(&src, unsealed.join(&o.file_name)).expect("copy fixture");
    }
    let err_unsealed = verify_sealed_oracle_dir(&unsealed)
        .expect_err("unsealed oracle directory must fail");
    assert!(err_unsealed.contains("missing SEAL"), "{err_unsealed}");

    let no_ref_dir = scratch("bd125-04-no-ref");
    for o in &oracles {
        let raw = std::fs::read_to_string(dir.join(&o.file_name)).expect("read");
        let body = if o.pack_id.as_str() == "fchem-oracle-gf11" {
            raw.split("[closed_form_reference]").next().expect("prefix").to_owned()
        } else {
            raw
        };
        std::fs::write(no_ref_dir.join(&o.file_name), body).expect("write");
    }
    let err_no_ref = scan_oracle_dir(&no_ref_dir)
        .expect_err("fixture missing closed_form_reference must fail");
    assert!(
        err_no_ref.contains("fchem-oracle-gf11.toml")
            && err_no_ref.contains("closed_form_reference")
            && err_no_ref.contains("b3:"),
        "failing check must print fixture, missing reference, and hash: {err_no_ref}"
    );

    let mut line = Line::check("BD-125.04", "mvc0-item4", started)
        .input("seal", b3_of(&seal_hash))
        .extra("fixture_count", oracles.len().to_string())
        .extra("cg2_02_cited", "false".to_owned());
    for o in &oracles {
        line = line.input(o.pack_id.as_str(), b3_of(&o.file_digest));
    }
    emit("bd125_04_sealed_check.jsonl", &[line.render()]);
}

#[test]
fn bd_125_04_seal_file_order_and_tamper_properties_256_cases() {
    let started = Instant::now();
    let dir = workspace().join(ORACLE_DIR);
    let (committed_oracles, committed_seal, committed_seal_text) = verify_sealed_oracle_dir(&dir)
        .expect("committed sealed item 4 fixtures");
    let raw_files: Vec<(String, Vec<u8>)> = committed_oracles
        .iter()
        .map(|o| {
            let bytes = std::fs::read(dir.join(&o.file_name)).expect("read committed oracle");
            (o.file_name.clone(), bytes)
        })
        .collect();

    // BD-052.04's exact generator (SplitMix64 Rng, master_seed/case_seed) and case count (CASES = 256).
    let master = master_seed(0x5eed_0125_0004);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);

        // 1. File-order invariance over independently shuffled write orders & entry orders.
        let mut order_a: Vec<usize> = (0..raw_files.len()).collect();
        let mut order_b: Vec<usize> = (0..raw_files.len()).collect();
        rng.shuffle(&mut order_a);
        rng.shuffle(&mut order_b);

        let dir_a = scratch("bd125-04-order-a");
        let dir_b = scratch("bd125-04-order-b");
        for &i in &order_a {
            std::fs::write(dir_a.join(&raw_files[i].0), &raw_files[i].1).expect("write a");
        }
        std::fs::write(dir_a.join(SEAL_FILE), &committed_seal_text).expect("seal a");
        for &i in &order_b {
            std::fs::write(dir_b.join(&raw_files[i].0), &raw_files[i].1).expect("write b");
        }
        std::fs::write(dir_b.join(SEAL_FILE), &committed_seal_text).expect("seal b");

        let (oa, da, ta) = verify_sealed_oracle_dir(&dir_a).unwrap_or_else(|e| {
            panic!("seed={seed} case={case} order_a={order_a:?}: {e}")
        });
        let (_ob, db, tb) = verify_sealed_oracle_dir(&dir_b).unwrap_or_else(|e| {
            panic!("seed={seed} case={case} order_b={order_b:?}: {e}")
        });
        assert_eq!(
            da, db,
            "seed={seed} case={case}: file order moved seal: order_a={order_a:?} ({}) vs order_b={order_b:?} ({})",
            b3_of(&da),
            b3_of(&db)
        );
        assert_eq!(da, committed_seal, "seed={seed} case={case}: drifted from committed seal");
        assert_eq!(ta, tb, "seed={seed} case={case}: seal text differed");

        let mut entries: Vec<SealEntry> = oa
            .iter()
            .map(|o| SealEntry {
                pack_id: o.pack_id.clone(),
                content_hash: o.file_digest,
                composite_digest: o.ref_digest,
                kind: "synthetic-oracle-v1".to_owned(),
                origin: "Synthetic".to_owned(),
                role: "oracle".to_owned(),
                wire_version: 1,
            })
            .collect();
        rng.shuffle(&mut entries);
        let shuffled_digest = seal_digest(&entries);
        assert_eq!(
            shuffled_digest,
            committed_seal,
            "seed={seed} case={case}: SealEntry order moved seal ({} vs {})",
            b3_of(&shuffled_digest),
            b3_of(&committed_seal)
        );

        // 2. One-byte tamper of a random fixture at a random byte offset changes the seal or refuses parse.
        let victim_idx = rng.index(raw_files.len());
        let (victim_name, orig_bytes) = &raw_files[victim_idx];
        let mut tampered = orig_bytes.clone();
        let offset = rng.index(tampered.len());
        let bit = rng.below(8);
        tampered[offset] ^= 1 << bit;
        std::fs::write(dir_a.join(victim_name), &tampered).expect("write tampered");

        // Verification against the committed SEAL MUST fail.
        assert!(
            verify_sealed_oracle_dir(&dir_a).is_err(),
            "seed={seed} case={case}: 1-byte tamper of `{victim_name}` at offset={offset} (bit {bit}) went undetected against committed seal {}",
            b3_of(&committed_seal)
        );
        // Even if the tampered file still parses as valid TOML, its recomputed CorpusSeal digest MUST differ.
        let tampered_hash = *fs_blake3::hash_bytes(&tampered).as_bytes();
        let mut tampered_entries: Vec<SealEntry> = committed_oracles
            .iter()
            .enumerate()
            .map(|(i, o)| SealEntry {
                pack_id: o.pack_id.clone(),
                content_hash: if i == victim_idx {
                    tampered_hash
                } else {
                    o.file_digest
                },
                composite_digest: o.ref_digest,
                kind: "synthetic-oracle-v1".to_owned(),
                origin: "Synthetic".to_owned(),
                role: "oracle".to_owned(),
                wire_version: 1,
            })
            .collect();
        let after_digest = seal_digest(&tampered_entries);
        assert_ne!(
            after_digest,
            committed_seal,
            "seed={seed} case={case}: 1-byte tamper of `{victim_name}` at offset={offset} left seal unchanged: before={} after={}",
            b3_of(&committed_seal),
            b3_of(&after_digest)
        );
        // Also verify shuffling tampered entries still differs from committed_seal.
        rng.shuffle(&mut tampered_entries);
        assert_ne!(seal_digest(&tampered_entries), committed_seal);
    }

    let mut line = Line::check("BD-125.04", "mvc0-item4", started)
        .seed(master)
        .input("seal", b3_of(&committed_seal))
        .extra("cases", CASES.to_string())
        .extra(
            "generator",
            json_str("BD-052.04 SplitMix64 Rng: 256 seeded file-order shuffles and 1-byte bit-flip tampers"),
        )
        .extra("cg2_02_cited", "false".to_owned());
    for o in &committed_oracles {
        line = line.input(o.pack_id.as_str(), b3_of(&o.file_digest));
    }
    emit("bd125_04_property.jsonl", &[line.render()]);
}
