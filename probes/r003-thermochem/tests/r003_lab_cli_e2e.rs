#![forbid(unsafe_code)]
//! Real subprocess E2E integration tests for the compiled `r003-lab` binary (`FW-52.10`).
//! Verifies real OS exit codes (`0`, `1`, `2`, `3`), full RFC 8259 JSON parsing of all 17
//! canonical `fchem.cli-envelope.v1` keys, physics observables, `--format json|table`,
//! `--help-json`, `--schema`, `--out-receipt` (incl. error exit 1 & `data/chemdb/` refusal),
//! `--flux-svg` (with arrowheads), `--svg`, `--spec`, compiled-binary species-order invariance,
//! and all planted negatives & audit regression cases.

#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use std::env;
use std::fs;
use std::process::{self, Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use mini_json::{JsonValue, parse_json};

static RUN_SEQ: AtomicU64 = AtomicU64::new(0);

fn run_bin(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_r003-lab-fw52"))
        .args(args)
        .output()
        .expect("spawn r003-lab-fw52 binary")
}

fn code_of(out: &Output) -> i32 {
    out.status.code().expect("process exit code")
}

fn stdout_str(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("UTF-8 stdout")
}

fn parse_and_check_envelope(line: &str, expect_claim: &str) -> JsonValue {
    let v = parse_json(line.trim()).unwrap_or_else(|e| panic!("invalid JSON: {e}: {line}"));
    let obj = v.as_obj().expect("envelope must be JSON object");
    assert_eq!(obj.len(), 17, "expected exact 17 top-level keys, got {}", obj.len());
    assert_eq!(v.get("schema").and_then(JsonValue::as_str), Some("fchem.cli-envelope.v1"));
    assert_eq!(v.get("provenance").and_then(JsonValue::as_str), Some("off-graph-probe:r003-thermochem"));
    assert_eq!(v.get("claim_class").and_then(JsonValue::as_str), Some(expect_claim));
    assert_eq!(v.get("admitted").and_then(JsonValue::as_bool), Some(false));
    assert_eq!(v.get("grants").and_then(JsonValue::as_arr).map(<[JsonValue]>::len), Some(0));
    assert_eq!(v.get("writes_to_chemdb").and_then(JsonValue::as_bool), Some(false));
    let cmd = v.get("command").and_then(JsonValue::as_arr).expect("command array");
    assert!(!cmd.is_empty());
    assert!(cmd.iter().all(|c| c.as_str().is_some_and(|s| !s.is_empty())), "empty command token in {line}");
    let b3 = v.get("inputs_blake3").and_then(JsonValue::as_str).expect("inputs_blake3");
    assert!(b3.starts_with("b3:") && b3.len() == 67, "bad inputs_blake3: {b3}");
    v
}

/// The envelope's `git_rev` is the revision this build recorded, never a fixed string (fc-bd-001-ym3zm).
#[test]
fn the_envelope_reports_the_revision_it_was_built_from() {
    let out = run_bin(&["--format", "json", "bz", "--f", "1.0", "--t-end", "5"]);
    assert_eq!(code_of(&out), 0, "{out:?}");
    let text = stdout_str(&out);
    let envelope = parse_and_check_envelope(&text, "Estimated");
    let built = env!("FCHEM_BUILD_GIT_REV");
    assert_eq!(envelope.get("git_rev").and_then(JsonValue::as_str), Some(built), "{text}");
}

#[test]
fn mix_reports_the_scope_of_the_azeotrope_search() {
    fn mixture(args: &[&str]) -> JsonValue {
        let mut flags = vec!["--format", "json", "mix"];
        flags.extend_from_slice(args);
        let out = run_bin(&flags);
        assert_eq!(code_of(&out), 0, "{out:?}");
        let result = parse_and_check_envelope(&stdout_str(&out), "Estimated");
        let payload = result.get("payload").unwrap();
        let gamma = payload
            .get("min_thermo_factor_gamma")
            .and_then(JsonValue::as_f64)
            .unwrap();
        assert_eq!(
            payload
                .get("spinodal_unstable")
                .and_then(JsonValue::as_bool),
            Some(gamma < 0.0)
        );
        payload.clone()
    }

    fn scan(args: &[&str]) -> JsonValue {
        mixture(args).get("azeotrope").unwrap().clone()
    }

    for model in ["nrtl", "uniquac"] {
        let candidate = scan(&["--model", model, "--system", "etoh-h2o"]);
        assert_eq!(
            candidate.get("status").and_then(JsonValue::as_str),
            Some("candidate")
        );
        assert_eq!(
            candidate.get("found").and_then(JsonValue::as_bool),
            Some(true)
        );
        let x = candidate.get("x1_az").and_then(JsonValue::as_f64).unwrap();
        assert!((0.80..0.97).contains(&x));
        // Re-evaluate at the reported candidate and test the two component
        // conditions directly, independently of the solver's residual fields.
        let t = candidate.get("t_az_k").and_then(JsonValue::as_f64).unwrap();
        let at_root = mixture(&[
            "--model",
            model,
            "--x1",
            &x.to_string(),
            "--t-k",
            &t.to_string(),
        ]);
        let activity = at_root
            .get("activity_coefficients")
            .and_then(JsonValue::as_arr)
            .unwrap();
        for (i, (a, b, c)) in [(8.20417, 1642.89, 230.300), (8.07131, 1730.63, 233.426)]
            .into_iter()
            .enumerate()
        {
            let psat_mmhg = 10.0_f64.powf(a - b / (t - 273.15 + c));
            let ratio = activity[i].as_f64().unwrap() * psat_mmhg / 760.0;
            assert!((ratio - 1.0).abs() < 1e-8, "{model} component {i}: {ratio}");
        }
        for key in ["pressure_relative_error", "abs_y1_minus_x1"] {
            let error = candidate.get(key).and_then(JsonValue::as_f64).unwrap();
            assert!((0.0..=1e-10).contains(&error));
        }
        let skipped = scan(&["--model", model, "--system", "h2o-1buoh"]);
        assert_eq!(
            skipped.get("status").and_then(JsonValue::as_str),
            Some("not_evaluated")
        );
        assert_eq!(skipped.get("found"), Some(&JsonValue::Null));
        let incomplete = scan(&["--model", model, "--p-pa", "1000000000"]);
        assert_eq!(
            incomplete.get("status").and_then(JsonValue::as_str),
            Some("incomplete")
        );
        assert_eq!(incomplete.get("found"), Some(&JsonValue::Null));
        assert_eq!(
            incomplete
                .get("unbracketed_points")
                .and_then(JsonValue::as_f64),
            Some(79.0)
        );
    }

    // Zero interactions give the ideal-liquid control. Both vapor pressures
    // bracket a bubble point, but their ratio never crosses one on this grid.
    let ideal = scan(&["--spec", "tests/data/ideal-azeotrope-scan.json"]);
    assert_eq!(
        ideal.get("status").and_then(JsonValue::as_str),
        Some("not_found_in_scan")
    );
    assert_eq!(ideal.get("found").and_then(JsonValue::as_bool), Some(false));
    let table = run_bin(&["--format", "table", "mix", "--system", "h2o-1buoh"]);
    assert_eq!(code_of(&table), 0);
    assert!(stdout_str(&table).contains("not evaluated"));
}

#[test]
fn compiled_binary_all_8_subcommands_table_and_exit_codes() {
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = env::temp_dir().join(format!("r003_lab_e2e_{}_{}", process::id(), seq));
    fs::create_dir_all(&tmp).expect("mkdir temp");
    let flux_svg = tmp.join("oh_h_flux.svg");
    let pen_svg = tmp.join("h2_pen.svg");
    let receipt = tmp.join("eq_receipt.json");
    let bad_mech = tmp.join("unbalanced_mech.json");
    fs::write(
        &bad_mech,
        r#"{"mechanism_id":"bad-unbal","mechanism_version":1,"rate_units":"m-mol-s-J","reactions":[{"id":"r-bad","reactants":{"CH4":1,"O2":1},"products":{"CO2":1,"H2O":1},"reversible":true,"arrhenius":{"a":1.0e6,"b":0.0,"ea":50000.0}}]}"#,
    )
    .expect("write bad mech");
    let flash_spec = tmp.join("flash_spec.json");
    fs::write(
        &flash_spec,
        r#"{"t_k":315.0,"p_pa":6000000.0,"components":[{"name":"CH4","tc_k":190.564,"pc_pa":4599200.0,"omega":0.01142,"molar_mass_kg_mol":0.0160425,"z":0.75},{"name":"nC4H10","tc_k":425.125,"pc_pa":3796000.0,"omega":0.20016,"molar_mass_kg_mol":0.0581222,"z":0.25}]}"#,
    )
    .expect("write flash spec");
    let extreme_pka = tmp.join("extreme_pka.json");
    fs::write(&extreme_pka, r#"{"acid":"super","pkas":[-400.0],"c_acid_m":0.01,"equiv":0.5}"#)
        .expect("write extreme pka");

    // Discovery flags -> exit 0, valid satisfiable JSON Schema (must include "properties").
    let hj = run_bin(&["--help-json"]);
    assert_eq!(code_of(&hj), 0);
    let hj_val = parse_json(stdout_str(&hj).trim()).expect("parse help-json");
    assert_eq!(hj_val.get("envelope_schema").and_then(JsonValue::as_str), Some("fchem.cli-envelope.v1"));
    assert_eq!(hj_val.get("subcommands").and_then(JsonValue::as_arr).map(<[JsonValue]>::len), Some(8));

    let sc = run_bin(&["--schema"]);
    assert_eq!(code_of(&sc), 0);
    let sc_val = parse_json(stdout_str(&sc).trim()).expect("parse --schema");
    assert_eq!(
        sc_val.get("properties").and_then(JsonValue::as_obj).map(<[_]>::len),
        Some(17),
        "--schema must define all 17 properties alongside additionalProperties:false"
    );

    // The all-channel sweep can use the entire wall budget. Exercise the other
    // commands first, but keep the original order in the successful artifact.
    let sensitivity = [
        "--format", "json",
        "reactor", "--mech", "ohmech", "--mix", "H2:2,O2:1,N2:7", "--mode", "uv",
        "--t-k", "1100", "--p-pa", "101325", "--t-end-s", "0.002", "--steps", "10",
        "--rop", "--flux-element", "H", "--flux-svg", flux_svg.to_str().unwrap(),
        "--sensitivity", "--sens-top", "3",
    ];
    let mut lines: Vec<String> = Vec::new();
    let cases_ok: Vec<Vec<&str>> = vec![
        vec![
            "--format", "json", "--out-receipt", receipt.to_str().unwrap(),
            "equilibrate", "--mix", "CH4:1,O2:2,N2:7.52", "--mode", "hp", "--t-k", "300", "--p-pa", "101325",
        ],
        vec![
            "--format", "json",
            "reactor", "--mech", "gri30", "--mix", "CH4:0.6,O2:2,N2:7.52", "--mode", "hp",
            "--t-k", "1600", "--p-pa", "1013250", "--t-end-s", "0.0002", "--steps", "8",
        ],
        vec![
            "--format", "json",
            "peninsula", "--t-min", "760", "--t-max", "900", "--p-min", "4000", "--p-max", "40000",
            "--nt", "2", "--np", "2", "--bath", "n2", "--t-max-s", "0.2", "--svg", pen_svg.to_str().unwrap(),
        ],
        vec!["--format", "json", "flash", "--spec", flash_spec.to_str().unwrap()],
        vec!["--format", "json", "mix", "--model", "nrtl", "--system", "etoh-h2o", "--t-k", "298.15", "--x1", "0.5"],
        vec!["--format", "json", "mix", "--model", "uniquac", "--system", "h2o-1buoh", "--t-k", "298.15", "--x1", "0.5"],
        vec!["--format", "json", "cure", "--thickness-mm", "10", "--t-end-s", "600"],
        vec!["--format", "json", "bz", "--f", "1.0", "--t-end", "30"],
        vec!["--format", "json", "titrate", "--acid", "h3po4", "--c-acid-m", "0.005", "--equiv", "0.5", "--curve"],
    ];
    fn checked_success(args: &[&str]) -> (String, JsonValue) {
        let start = Instant::now();
        let out = run_bin(args);
        eprintln!("FW-52.10 {args:?} exit={} elapsed={:?}", code_of(&out), start.elapsed());
        let s = stdout_str(&out);
        assert_eq!(code_of(&out), 0, "failed {args:?}: stdout={s}");
        assert_eq!(s.lines().count(), 1, "expected single JSON line for {args:?}: {s}");
        let parsed = parse_and_check_envelope(&s, "Estimated");
        (s.trim().to_owned(), parsed)
    }
    let mut parsed_ok = Vec::new();
    for args in &cases_ok {
        let (line, parsed) = checked_success(args);
        lines.push(line);
        parsed_ok.push(parsed);
    }
    // gri30 automatic irreversible disclosure, peninsula SVG and receipt.
    assert!(lines[1].contains("16 originally irreversible channels"));
    let psvg = fs::read_to_string(&pen_svg).expect("read pen svg");
    assert!(psvg.starts_with("<svg ") && psvg.trim_end().ends_with("</svg>"));
    let rec = fs::read_to_string(&receipt).expect("read receipt");
    assert_eq!(rec.trim(), lines[0]);

    // Compiled-binary species-order invariance check (identical inputs_blake3 & T_eq).
    let eq_rev = run_bin(&[
        "--format", "json", "equilibrate", "--mix", "N2:7.52,O2:2,CH4:1", "--mode", "hp", "--t-k", "300", "--p-pa", "101325",
    ]);
    assert_eq!(code_of(&eq_rev), 0);
    let eq_rev_v = parse_and_check_envelope(&stdout_str(&eq_rev), "Estimated");
    assert_eq!(
        parsed_ok[0].get("inputs_blake3").and_then(JsonValue::as_str),
        eq_rev_v.get("inputs_blake3").and_then(JsonValue::as_str),
    );

    // Audit regression checks on compiled binary:
    // H1: bz --f 0.3 has x* ~ 0.7007 > 0.25 and MUST be classified steady_low_f, NOT oscillatory!
    let bz_low = run_bin(&["--format", "json", "bz", "--f", "0.3", "--t-end", "20"]);
    assert_eq!(code_of(&bz_low), 0);
    let bz_low_v = parse_and_check_envelope(&stdout_str(&bz_low), "Estimated");
    assert_eq!(bz_low_v.get("payload").and_then(|p| p.get("regime")).and_then(JsonValue::as_str), Some("steady_low_f"));

    // H2: compressed single-phase liquid nC4H10 must emit vapor_fraction_mol: null (not 1.0!).
    let fl_liq = run_bin(&["--format", "json", "flash", "--mix", "nC4H10:1", "--t-k", "300", "--p-pa", "5000000"]);
    assert_eq!(code_of(&fl_liq), 0);
    let fl_liq_v = parse_and_check_envelope(&stdout_str(&fl_liq), "Estimated");
    assert_eq!(fl_liq_v.get("payload").and_then(|p| p.get("state")).and_then(JsonValue::as_str), Some("single_phase"));
    assert_eq!(fl_liq_v.get("payload").and_then(|p| p.get("vapor_fraction_mol")), Some(&JsonValue::Null));

    // C2: log-sum-exp ion_fracs handles pKa = -400 cleanly (pH ~ 2.301 for 0.01 M strong acid + 0.005 M NaOH).
    let ext = run_bin(&["--format", "json", "titrate", "--spec", extreme_pka.to_str().unwrap()]);
    assert_eq!(code_of(&ext), 0, "ext: {}", stdout_str(&ext));
    let ext_v = parse_and_check_envelope(&stdout_str(&ext), "Estimated");
    let ph_ext = ext_v.get("payload").and_then(|p| p.get("ph")).and_then(JsonValue::as_f64).unwrap();
    assert!((ph_ext - 2.30103).abs() < 1e-3, "expected pH ~ 2.301 for strong acid half-neut, got {ph_ext}");

    // M2: titrate --spec with vs without --curve must produce distinct inputs_blake3.
    let ext_c = run_bin(&["--format", "json", "titrate", "--spec", extreme_pka.to_str().unwrap(), "--curve"]);
    assert_eq!(code_of(&ext_c), 0);
    let ext_cv = parse_and_check_envelope(&stdout_str(&ext_c), "Estimated");
    assert_ne!(
        ext_v.get("inputs_blake3").and_then(JsonValue::as_str),
        ext_cv.get("inputs_blake3").and_then(JsonValue::as_str),
    );

    // Table format sanity
    for args in [
        &["--format", "table", "equilibrate", "--mix", "H2:2,O2:1", "--mode", "tp", "--t-k", "1000", "--p-pa", "101325"][..],
        &["--format", "table", "mix", "--model", "nrtl", "--system", "etoh-h2o", "--t-k", "298.15"][..],
        &["--format", "table", "titrate", "--acid", "ch3cooh", "--c-acid-m", "0.01", "--equiv", "0.5"][..],
    ] {
        let out = run_bin(args);
        assert_eq!(code_of(&out), 0);
        assert!(stdout_str(&out).contains("Claim Passport: Estimated"));
    }

    // Planted negatives + audit guards -> exact exit codes & §29.6 refusal envelopes
    let negatives: Vec<(Vec<&str>, i32, &str)> = vec![
        (vec!["equilibrate", "--mix", "H2:2,O2:1", "--mode", "tp", "--t-k", "6000", "--p-pa", "101325"], 2, "FCHEM-CLM-OUT-OF-REGIME"),
        (vec!["titrate", "--acid", "h3po4", "--c-acid-m", "0.5", "--equiv", "1.0"], 2, "FCHEM-CLM-OUT-OF-REGIME"),
        (vec!["reactor", "--mech", bad_mech.to_str().unwrap(), "--mix", "CH4:1,O2:1", "--mode", "uv", "--t-k", "1000", "--p-pa", "101325", "--t-end-s", "0.001"], 2, "FCHEM-ID-COMPOSITION-UNCLOSED"),
        (vec!["reactor", "--mech", "ohmech", "--mix", "H2:2,O2:1", "--mode", "uv", "--t-k", "1000", "--p-pa", "101325", "--t-end-s", "0.001", "--sensitivity", "--as-confidence-interval"], 2, "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL"),
        (vec!["--service-life-years", "5", "cure", "--thickness-mm", "10"], 2, "FCHEM-DUR-SERVICE-LIFE"),
        (vec!["--service-life-years", "5"], 2, "FCHEM-DUR-SERVICE-LIFE"),
        (vec!["--out-receipt", "data/chemdb/evil.json", "titrate", "--acid", "ch3cooh", "--c-acid-m", "0.01", "--equiv", "0.5"], 2, "FCHEM-CLM-OUT-OF-REGIME"),
        (vec!["--out-receipt", "/no_such_dir_fchem_xyz/r.json", "titrate", "--acid", "ch3cooh", "--c-acid-m", "0.01", "--equiv", "0.5"], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (vec!["--budget-wall-s", "7200", "bz", "--f", "1.0"], 3, "FCHEM-GYM-EXCEEDS-MACHINE-LAW"),
        (vec!["--budget-cores", "9", "bz", "--f", "1.0"], 3, "FCHEM-GYM-EXCEEDS-MACHINE-LAW"),
        (vec![""], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (vec!["unknown-verb"], 1, "FCHEM-IO-SCHEMA-INVALID"),
    ];
    for (args, exp_code, exp_fchem) in &negatives {
        let out = run_bin(args);
        let s = stdout_str(&out);
        assert_eq!(code_of(&out), *exp_code, "args={args:?} stdout={s}");
        assert_eq!(s.lines().count(), 1, "expected 1 JSON line for refusal {args:?}");
        let v = parse_and_check_envelope(&s, "Refused");
        assert_eq!(
            v.get("refusal").and_then(|r| r.get("code")).and_then(JsonValue::as_str),
            Some(*exp_fchem),
            "args={args:?} stdout={s}"
        );
        lines.push(s.trim().to_owned());
    }

    let (line, reactor) = checked_success(&sensitivity);
    // Reactor sensitivity must actually recover nonzero bisected tau_ign sensitivity (C4 fix!).
    let top_sens = reactor
        .get("payload").unwrap()
        .get("sensitivity").unwrap()
        .get("rankings").unwrap()
        .as_arr().unwrap();
    let s0 = top_sens[0].get("s_q").and_then(JsonValue::as_f64).expect("nonzero s_q");
    assert!(s0.abs() > 0.1, "expected meaningful tau_ign sensitivity, got {s0}");
    let fsvg = fs::read_to_string(&flux_svg).expect("read flux svg");
    assert!(fsvg.starts_with("<svg ") && fsvg.contains("marker-end=\"url(#arrow)\"") && fsvg.trim_end().ends_with("</svg>"));
    lines.insert(1, line);
    assert_eq!(lines.len(), 22, "all FW-52.10 cases must be present");
    println!("<<<ARTIFACT:r003_lab_e2e.jsonl>>>");
    for ln in &lines {
        println!("{ln}");
    }
    println!("<<<END:r003_lab_e2e.jsonl>>>");
}
