#![forbid(unsafe_code)]
//! `FW-54.12` — Subprocess end-to-end verification of the standalone `r004-abinitio`
//! JSON-lines CLI binary (`energy`, `opt`, `freq`, `aimd`, `neb`, `thermo`, `reactor`,
//! `--help-json`), deterministic replay, `< 1 s` preflight budget refusal (`exit 3`),
//! and planted negative refusals (`exit 2`).

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::Instant;

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_r004-abinitio")
}

fn run_cli(args: &[&str]) -> (Output, String) {
    let out = Command::new(bin_path())
        .args(args)
        .output()
        .expect("spawn r004-abinitio subprocess");
    let stdout = String::from_utf8(out.stdout.clone()).expect("UTF-8 stdout");
    (out, stdout)
}

fn assert_envelope_basics(line: &str, expected_class: &str) {
    assert!(!line.contains('\n'), "envelope must be single-line JSONL");
    assert!(line.starts_with('{') && line.ends_with('}'), "not JSON obj: {line}");
    assert!(line.contains("\"schema\":\"fchem.cli-envelope.v1\""), "missing schema: {line}");
    assert!(
        line.contains("\"provenance\":\"off-graph-probe:r004-abinitio\""),
        "missing provenance: {line}"
    );
    assert!(
        line.contains(&format!("\"claim_class\":\"{expected_class}\"")),
        "expected claim_class={expected_class} in {line}"
    );
    assert!(line.contains("\"admitted\":false"), "admitted must be false: {line}");
    assert!(line.contains("\"grants\":[]"), "grants must be []: {line}");
    assert!(
        line.contains("\"writes_to_chemdb\":false"),
        "writes_to_chemdb must be false: {line}"
    );
    assert!(line.contains("\"five_explicits\":{"), "missing five_explicits: {line}");
    assert!(line.contains("\"replay_handle\":{"), "missing replay_handle: {line}");
    assert!(line.contains("\"budget_used\":{"), "missing budget_used: {line}");
}

fn extract_json_f64(json: &str, key: &str) -> f64 {
    let needle = format!("\"{key}\":");
    let i = json
        .find(&needle)
        .unwrap_or_else(|| panic!("missing key '{key}' in {json}"))
        + needle.len();
    let tail = &json[i..];
    let end = tail
        .find([',', '}', ']'])
        .unwrap_or(tail.len());
    tail[..end]
        .trim()
        .parse::<f64>()
        .unwrap_or_else(|e| panic!("failed parsing {key}='{}': {e}", &tail[..end]))
}

fn scratch_path(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("r004_cli_e2e_{}_{name}", std::process::id()));
    p
}

/// The envelope's `git_rev` is the revision this build recorded, never a fixed string (fc-bd-001-ym3zm).
#[test]
fn the_envelope_reports_the_revision_it_was_built_from() {
    let (out, text) = run_cli(&["--help-json"]);
    assert!(out.status.success(), "{out:?}");
    let built = concat!("\"git_rev\":\"", env!("FCHEM_BUILD_GIT_REV"), "\"");
    assert!(text.contains(built), "expected {built} in {text}");
}

#[test]
fn fw54_12_cli_unit_help_preflight_and_planted_negatives() {
    let mut lines: Vec<String> = Vec::new();

    // 1. --help-json -> exit 0, NoClaim, lists all 7 subcommands.
    let (out, s) = run_cli(&["--help-json"]);
    assert_eq!(out.status.code(), Some(0), "help-json failed: {s}");
    let l = s.trim();
    assert_envelope_basics(l, "NoClaim");
    for sub in ["energy", "opt", "freq", "aimd", "neb", "thermo", "reactor"] {
        assert!(l.contains(&format!("\"name\":\"{sub}\"")), "missing subcommand {sub}");
    }
    lines.push(l.to_owned());

    // 2. --help -> human text, exit 0; --version -> exit 0 NoClaim envelope.
    let (out_h, sh) = run_cli(&["--help"]);
    assert_eq!(out_h.status.code(), Some(0));
    assert!(sh.contains("r004-abinitio") && sh.contains("reactor"));
    let (out_v, sv) = run_cli(&["--version"]);
    assert_eq!(out_v.status.code(), Some(0));
    assert_envelope_basics(sv.trim(), "NoClaim");
    lines.push(sv.trim().to_owned());

    // 3. Planted negative 1: XYZ omitting --unit and header unit -> exit 2 (FCHEM-IO-XYZ-UNIT-AMBIG).
    let ambig_xyz = scratch_path("ambig_water.xyz");
    fs::write(
        &ambig_xyz,
        "3\nwater without unit declaration\nO 0.0 0.0 0.0\nH 0.757 0.586 0.0\nH -0.757 0.586 0.0\n",
    )
    .expect("write ambig xyz");
    let (out_u, su) = run_cli(&["energy", "--xyz", ambig_xyz.to_str().unwrap(), "--basis", "sto-3g"]);
    assert_eq!(out_u.status.code(), Some(2), "expected exit 2 for missing XYZ unit: {su}");
    assert_envelope_basics(su.trim(), "Refused");
    assert!(su.contains("FCHEM-IO-XYZ-UNIT-AMBIG"), "wrong code: {su}");
    lines.push(su.trim().to_owned());

    // 4. Planted negative 2: impossible spin parity (H2O N_e=10, --mult 2) -> exit 2.
    let (out_s, ss) = run_cli(&[
        "energy",
        "--smiles",
        "O",
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--mult",
        "2",
    ]);
    assert_eq!(out_s.status.code(), Some(2), "expected exit 2 for bad spin parity: {ss}");
    assert_envelope_basics(ss.trim(), "Refused");
    assert!(ss.contains("FCHEM-RUNG-OUT-OF-DOMAIN"), "wrong code: {ss}");
    lines.push(ss.trim().to_owned());

    // 5. Planted negative 3: oversized 40-heavy-atom SMILES with def2-svp -> exit 3 in < 1 s!
    let c40 = "C".repeat(40);
    let t_pf = Instant::now();
    let (out_b, sb) = run_cli(&[
        "energy",
        "--smiles",
        &c40,
        "--method",
        "pbe",
        "--basis",
        "def2-svp",
    ]);
    let pf_elapsed_s = t_pf.elapsed().as_secs_f64();
    assert_eq!(out_b.status.code(), Some(3), "expected exit 3 FCHEM-RUNG-BUDGET: {sb}");
    assert!(
        pf_elapsed_s < 1.0,
        "preflight refusal must complete in < 1 s, took {pf_elapsed_s:.3} s"
    );
    assert_envelope_basics(sb.trim(), "Refused");
    assert!(sb.contains("FCHEM-RUNG-BUDGET"), "wrong code: {sb}");
    lines.push(sb.trim().to_owned());

    // 6. Planted negative 4: --strict-stereo refuses unspecified chiral center -> exit 2.
    let (out_st, sst) = run_cli(&[
        "energy",
        "--smiles",
        "CC(F)Cl",
        "--strict-stereo",
        "--basis",
        "sto-3g",
    ]);
    assert_eq!(out_st.status.code(), Some(2), "expected exit 2 stereo ambig: {sst}");
    assert_envelope_basics(sst.trim(), "Refused");
    assert!(sst.contains("FCHEM-IO-SMILES-STEREO-AMBIG"), "wrong code: {sst}");
    lines.push(sst.trim().to_owned());

    // 7. Planted negative 5: --out-nasa9 targeting data/chemdb/ (direct AND `..` traversal) refused -> exit 2 (NL-01).
    let (out_nl, snl) = run_cli(&[
        "thermo",
        "--smiles",
        "O",
        "--basis",
        "sto-3g",
        "--out-nasa9",
        "data/chemdb/should_refuse.json",
    ]);
    assert_eq!(out_nl.status.code(), Some(2), "expected exit 2 NL-01 chemdb guard: {snl}");
    assert_envelope_basics(snl.trim(), "Refused");
    assert!(snl.contains("FCHEM-CLM-OUT-OF-REGIME"), "wrong code: {snl}");
    lines.push(snl.trim().to_owned());

    let (out_nl2, snl2) = run_cli(&[
        "thermo",
        "--smiles",
        "O",
        "--basis",
        "sto-3g",
        "--out-nasa9",
        "data/tmp/../chemdb/should_refuse_traversal.json",
    ]);
    assert_eq!(out_nl2.status.code(), Some(2), "expected exit 2 NL-01 traversal guard: {snl2}");
    assert_envelope_basics(snl2.trim(), "Refused");
    assert!(snl2.contains("FCHEM-CLM-OUT-OF-REGIME"), "wrong code: {snl2}");
    lines.push(snl2.trim().to_owned());

    // 7b. Planted negative 5b: empty subcommand emits schema-valid command array (minLength >= 1) -> exit 1.
    let (out_empty, sempty) = run_cli(&[""]);
    assert_eq!(out_empty.status.code(), Some(1), "expected exit 1 empty subcmd: {sempty}");
    assert_envelope_basics(sempty.trim(), "Refused");
    assert!(!sempty.contains("\"command\":[\"r004-abinitio\",\"\"]"));
    lines.push(sempty.trim().to_owned());

    // 7c. Planted negative 5c: mismatched reactant/product charges in `neb` -> exit 2.
    let (out_q, sq) = run_cli(&[
        "neb",
        "--reactant",
        "C#N",
        "--product",
        "[C-]#N",
        "--basis",
        "sto-3g",
    ]);
    assert_eq!(out_q.status.code(), Some(2), "expected exit 2 charge mismatch: {sq}");
    assert_envelope_basics(sq.trim(), "Refused");
    assert!(sq.contains("FCHEM-RUNG-OUT-OF-DOMAIN"), "wrong code: {sq}");
    lines.push(sq.trim().to_owned());

    // 8. Planted negative 6: RULE 1.1 cap violation (--threads 16) -> exit 3.
    let (out_r11, sr11) = run_cli(&["energy", "--smiles", "O", "--threads", "16"]);
    assert_eq!(out_r11.status.code(), Some(3), "expected exit 3 RULE 1.1: {sr11}");
    assert_envelope_basics(sr11.trim(), "Refused");
    assert!(sr11.contains("FCHEM-GYM-EXCEEDS-MACHINE-LAW"), "wrong code: {sr11}");
    lines.push(sr11.trim().to_owned());

    // 9. Unknown subcommand -> exit 1.
    let (out_bad, sbad) = run_cli(&["bogus-subcommand"]);
    assert_eq!(out_bad.status.code(), Some(1), "expected exit 1: {sbad}");
    assert_envelope_basics(sbad.trim(), "Refused");
    lines.push(sbad.trim().to_owned());

    eprintln!("CLI_NEGATIVES_PASS count={} preflight_c40_ms={:.1}", lines.len(), pf_elapsed_s * 1_000.0);
    println!("===R004_CLI_NEG_JSONL_BEGIN===");
    for l in &lines {
        println!("{l}");
    }
    println!("===R004_CLI_NEG_JSONL_END===");
}

#[test]
fn fw54_12_cli_live_e2e_all_seven_subcommands_and_replay() {
    let mut lines: Vec<String> = Vec::new();

    // 1. energy (H2O, pbe/def2-svp) + deterministic replay check!
    let (o_e1, se1) = run_cli(&[
        "energy",
        "--smiles",
        "O",
        "--method",
        "pbe",
        "--basis",
        "def2-svp",
        "--grid",
        "medium",
        "--d3bj",
        "--seed",
        "42",
        "--threads",
        "2",
        "--canonical-timing",
    ]);
    assert_eq!(o_e1.status.code(), Some(0), "energy def2-svp failed: {se1}");
    let (o_e2, se2) = run_cli(&[
        "energy",
        "--smiles",
        "O",
        "--method",
        "pbe",
        "--basis",
        "def2-svp",
        "--grid",
        "medium",
        "--d3bj",
        "--seed",
        "42",
        "--threads",
        "2",
        "--canonical-timing",
    ]);
    assert_eq!(o_e2.status.code(), Some(0));
    assert_eq!(se1, se2, "energy replay must be byte-identical");
    assert_envelope_basics(se1.trim(), "Estimated");
    assert!(se1.contains("\"s_squared\":") && se1.contains("\"delta_n_e\":") && se1.contains("\"d3bj\":true"));
    let e_h2o = extract_json_f64(se1.trim(), "total_energy_eh");
    assert!(e_h2o < -76.2 && e_h2o > -76.4, "unexpected H2O PBE/def2-SVP E={e_h2o}");
    lines.push(se1.trim().to_owned());

    // Table format sanity check on RHF/STO-3G.
    let (o_tbl, stbl) = run_cli(&[
        "energy",
        "--smiles",
        "O",
        "--method",
        "rhf",
        "--basis",
        "sto-3g",
        "--format",
        "table",
    ]);
    assert_eq!(o_tbl.status.code(), Some(0), "table failed: {stbl}");
    assert!(stbl.contains("r004-abinitio energy [Estimated]") && stbl.contains("E_tot"));

    // 2. Open-shell radical OH via --xyz --unit bohr --charge 0 --mult 2 (UKS doublet!).
    let oh_xyz = scratch_path("oh_rad.xyz");
    fs::write(&oh_xyz, "2\nOH radical\nO 0.0 0.0 0.0\nH 0.0 0.0 1.84\n").expect("write OH xyz");
    let (o_oh, soh) = run_cli(&[
        "energy",
        "--xyz",
        oh_xyz.to_str().unwrap(),
        "--unit",
        "bohr",
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--charge",
        "0",
        "--mult",
        "2",
        "--threads",
        "2",
    ]);
    assert_eq!(o_oh.status.code(), Some(0), "OH UKS failed: {soh}");
    assert_envelope_basics(soh.trim(), "Estimated");
    let s2_oh = extract_json_f64(soh.trim(), "s_squared");
    assert!((s2_oh - 0.75).abs() < 0.05, "expected OH doublet <S^2> ~ 0.75, got {s2_oh}");
    lines.push(soh.trim().to_owned());

    // 3. opt (H2O, pbe/sto-3g) writing explicit-unit XYZ.
    let h2o_opt_xyz = scratch_path("h2o_opt.xyz");
    let (o_opt, sopt) = run_cli(&[
        "opt",
        "--smiles",
        "O",
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--threads",
        "2",
        "--out-xyz",
        h2o_opt_xyz.to_str().unwrap(),
    ]);
    assert_eq!(o_opt.status.code(), Some(0), "opt failed: {sopt}");
    assert_envelope_basics(sopt.trim(), "Estimated");
    assert!(sopt.contains("\"converged\":true"));
    let xyz_out = fs::read_to_string(&h2o_opt_xyz).expect("read opt xyz");
    assert!(xyz_out.contains("unit=angstrom"));
    lines.push(sopt.trim().to_owned());

    // 4. freq (H2O vs D2O via --isotopes '1:2H,2:2H' on optimized geometry!).
    let (o_fh, sfh) = run_cli(&[
        "freq",
        "--xyz",
        h2o_opt_xyz.to_str().unwrap(),
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--threads",
        "2",
    ]);
    assert_eq!(o_fh.status.code(), Some(0), "freq H2O failed: {sfh}");
    assert_envelope_basics(sfh.trim(), "Estimated");
    assert!(sfh.contains("\"stationary_kind\":\"Minimum\"") && sfh.contains("\"n_imaginary\":0"));
    let zpe_h2o = extract_json_f64(sfh.trim(), "zpe_kj_mol");
    lines.push(sfh.trim().to_owned());

    let (o_fd, sfd) = run_cli(&[
        "freq",
        "--xyz",
        h2o_opt_xyz.to_str().unwrap(),
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--isotopes",
        "1:2H,2:2H",
        "--threads",
        "2",
    ]);
    assert_eq!(o_fd.status.code(), Some(0), "freq D2O failed: {sfd}");
    assert_envelope_basics(sfd.trim(), "Estimated");
    let zpe_d2o = extract_json_f64(sfd.trim(), "zpe_kj_mol");
    let zpe_ratio = zpe_h2o / zpe_d2o;
    assert!(
        zpe_ratio > 1.30 && zpe_ratio < 1.42,
        "expected H2O/D2O ZPE ratio ~1.37, got {zpe_ratio:.4} ({zpe_h2o:.2}/{zpe_d2o:.2})"
    );
    lines.push(sfd.trim().to_owned());

    // 5. aimd (H2O, pbe/sto-3g, 8 steps NVE).
    let (o_md, smd) = run_cli(&[
        "aimd",
        "--xyz",
        h2o_opt_xyz.to_str().unwrap(),
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--steps",
        "8",
        "--dt-fs",
        "0.25",
        "--temp-k",
        "200",
        "--seed",
        "7",
        "--threads",
        "2",
    ]);
    assert_eq!(o_md.status.code(), Some(0), "aimd failed: {smd}");
    assert_envelope_basics(smd.trim(), "Estimated");
    assert!(extract_json_f64(smd.trim(), "max_com_drift_bohr") < 1.0e-10);
    lines.push(smd.trim().to_owned());

    // 6. thermo (HCOOH, pbe/sto-3g, --out-nasa9 -> origin="Computed").
    let nasa9_path = scratch_path("hcooh_nasa9.json");
    let (o_th, sth) = run_cli(&[
        "thermo",
        "--smiles",
        "O=CO",
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--grid",
        "coarse",
        "--species-id",
        "HCOOH",
        "--t-min",
        "200",
        "--t-max",
        "3000",
        "--threads",
        "2",
        "--out-nasa9",
        nasa9_path.to_str().unwrap(),
    ]);
    assert_eq!(o_th.status.code(), Some(0), "thermo HCOOH failed: {sth}");
    assert_envelope_basics(sth.trim(), "Estimated");
    assert!(sth.contains("\"origin\":\"Computed\""));
    let card_txt = fs::read_to_string(&nasa9_path).expect("read nasa9 card");
    assert!(card_txt.contains("\"origin\":\"Computed\"") && card_txt.contains("\"writes_to_chemdb\":false"));
    assert!(extract_json_f64(&card_txt, "seam_err_cp_over_r") < 1.0e-10);
    lines.push(sth.trim().to_owned());

    // 7. neb (HCN -> HNC, pbe/sto-3g, --polish --irc!).
    let mep_path = scratch_path("hcn_cli_mep.xyz");
    let (o_neb, sneb) = run_cli(&[
        "neb",
        "--reactant",
        "C#N",
        "--product",
        "[C-]#[NH+]",
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--grid",
        "medium",
        "--neb-grid",
        "coarse",
        "--images",
        "7",
        "--polish",
        "--irc",
        "--threads",
        "2",
        "--out-xyz",
        mep_path.to_str().unwrap(),
    ]);
    assert_eq!(o_neb.status.code(), Some(0), "neb HCN failed: {sneb}");
    assert_envelope_basics(sneb.trim(), "Estimated");
    assert!(sneb.contains("\"confirmed\":true"), "neb IRC not confirmed: {sneb}");
    assert!(extract_json_f64(sneb.trim(), "imag_freq_cm_inv") < -500.0);
    assert!(fs::read_to_string(&mep_path).expect("read mep").contains("r004_abinitio_neb_mep"));
    lines.push(sneb.trim().to_owned());

    // 8. reactor (HCN <=> HNC end-to-end SMILES -> DFT -> CI-NEB/P-RFO -> NASA-9/TST -> fs-gas!).
    let (o_rx, srx) = run_cli(&[
        "reactor",
        "--reactants",
        "C#N",
        "--products",
        "[C-]#[NH+]",
        "--method",
        "pbe",
        "--basis",
        "sto-3g",
        "--grid",
        "medium",
        "--neb-grid",
        "coarse",
        "--t-k",
        "1600",
        "--p-pa",
        "100000",
        "--t-end-s",
        "1.0",
        "--threads",
        "2",
    ]);
    assert_eq!(o_rx.status.code(), Some(0), "reactor HCN failed: {srx}");
    assert_envelope_basics(srx.trim(), "Estimated");
    let q_fin = extract_json_f64(srx.trim(), "q_final");
    let k_eq = extract_json_f64(srx.trim(), "k_eq_at_t_final");
    let eq_err = (q_fin - k_eq).abs() / k_eq;
    assert!(eq_err < 1.0e-5, "reactor HCN Q={q_fin:.8e} vs K_eq={k_eq:.8e} err={eq_err:.3e}");
    assert!(extract_json_f64(srx.trim(), "entropy_change_j_k") > 0.0);
    lines.push(srx.trim().to_owned());

    eprintln!(
        "CLI_LIVE_PASS envelopes={} e_h2o_def2={e_h2o:.6}Ha zpe_ratio={zpe_ratio:.4} hcn_rx_err={eq_err:.2e}",
        lines.len()
    );
    println!("===R004_CLI_LIVE_JSONL_BEGIN===");
    for l in &lines {
        println!("{l}");
    }
    println!("===R004_CLI_LIVE_JSONL_END===");
}
