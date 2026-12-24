#![forbid(unsafe_code)]
//! BD-561 (`G-DATA-95`): Part VII acquisition-lead eligibility reports, counting arm, dependence
//! arm (4 Palle films = 1 group; Serrano doctoral thesis root `SourceWorkId`), domain invariants,
//! `OPEN-OWN-06` gap routing, §56.0 non-journey JSON-lines logging, and 256-case seeded property.

use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::check_leads::{evaluate_workspace, max_allowed_clusters, recompute_report_seal};
use xtask::journey::b3;

mod ci_support;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn copy_dir(from: &Path, to: &Path, omit: &[PathBuf]) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("read_dir") {
        let e = e.expect("entry");
        let dst = to.join(e.file_name());
        if omit.contains(&dst) {
            continue;
        }
        if e.file_type().expect("type").is_dir() {
            copy_dir(&e.path(), &dst, omit);
        } else {
            std::fs::copy(e.path(), &dst).expect("copy");
        }
    }
}

fn scratch_ws(label: &str) -> PathBuf {
    let dir = ci_support::scratch(label);
    let real = repo_root();
    copy_dir(&real.join("data/chemreg"), &dir.join("data/chemreg"), &[]);
    reset_requests_to_queued(&dir.join("data/chemreg/leads/requests.toml"));
    dir
}

/// Put every request in a scratch copy back to unsent, so the planted edits do not depend on whether the owner has
/// sent the real emails yet.
fn reset_requests_to_queued(path: &Path) {
    let text: String = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|line| !line.starts_with("owner_disposition"))
        .map(|line| match line.split(" = ").next() {
            Some("status") => "status = \"QUEUED\"\n".to_owned(),
            Some("drafted_on") => "drafted_on = \"2026-12-05\"\n".to_owned(),
            Some("sent_on") => "sent_on = \"\"\n".to_owned(),
            _ => format!("{line}\n"),
        })
        .collect();
    std::fs::write(path, text).unwrap();
}

fn reseal_file(path: &Path) -> String {
    let raw = std::fs::read_to_string(path).expect("read");
    let (_, body) = raw.split_once('\n').expect("header line");
    let new_seal = format!("b3:{}", b3::hex(&b3::hash(body.as_bytes())));
    std::fs::write(path, format!("seal_digest = \"{new_seal}\"\n{body}")).expect("write");
    new_seal
}

#[test]
fn g_data_95_honest_workspace_passes_and_emits_56_0_log() {
    let started = Instant::now();
    let report = evaluate_workspace(&repo_root()).expect("evaluate_workspace");
    assert!(report.is_ok(), "{}", report.render_text());
    assert_eq!(report.reports_checked, 3);
    assert_eq!(report.census_rows, 6);
    assert_eq!(report.gaps_checked, 12);
    assert_eq!(report.requests_checked, 3);
    assert!(report.arm_ok("counting"));
    assert!(report.arm_ok("dependence"));
    assert!(report.arm_ok("completeness"));

    // Verify §56.0 non-journey JSON-lines format.
    let lines = report.log_lines(started, "honest").expect("render 56.0 log");
    assert_eq!(lines.len(), 3);
    for (line, arm) in lines.iter().zip(["counting", "dependence", "completeness"]) {
        assert!(line.contains("\"bead\":\"BD-561.07\""), "{line}");
        assert!(line.contains("\"journey\":null"), "{line}");
        assert!(line.contains(&format!("\"stage\":\"g-data-95/{arm}/honest\"")), "{line}");
        assert!(line.contains("\"outcome\":\"PASS\""), "{line}");
        assert!(line.contains("\"refusal\":null"), "{line}");
        assert!(line.contains("\"colour\":null"), "{line}");
    }

    // Verify CLI run returns 0 in text and JSON modes.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = xtask::check_leads::run_cli(&["--json".to_owned()], &mut out, &mut err);
    assert_eq!(code, 0, "stderr: {}", String::from_utf8_lossy(&err));
    let j = String::from_utf8(out).expect("utf8");
    assert!(j.contains("\"gate\":\"G-DATA-95\"") && j.contains("\"verdict\":\"PASS\""), "{j}");
}

#[test]
fn g_data_95_planted_counting_dependence_and_domain_defects_fail() {
    let started = Instant::now();

    // 1. Planted counting arm: lead counted on its abstract / FAIL verdict -> FAIL.
    let ws1 = scratch_ws("count_before_pass");
    let cpath = ws1.join("data/chemreg/leads/census.toml");
    let ctxt = std::fs::read_to_string(&cpath).unwrap();
    std::fs::write(&cpath, ctxt.replacen("counted_for_gate = 0", "counted_for_gate = 1", 1)).unwrap();
    let r1 = evaluate_workspace(&ws1).unwrap();
    assert!(!r1.arm_ok("counting"), "{}", r1.render_text());
    assert!(r1.findings.iter().any(|f| f.rule == "lead-counted-before-pass" && f.lead_id == "palle-2023"));
    let p_lines = r1.log_lines(started, "planted").unwrap();
    assert!(p_lines[0].contains("\"stage\":\"g-data-95/counting/planted\"") && p_lines[0].contains("\"outcome\":\"PASS\""));

    // 2. Planted dependence arm: 4 Palle NCO/OH formulations counted as 4 independent sources -> FAIL.
    let ws2 = scratch_ws("palle_four_sources");
    let cpath2 = ws2.join("data/chemreg/leads/census.toml");
    let ctxt2 = std::fs::read_to_string(&cpath2).unwrap();
    std::fs::write(&cpath2, ctxt2.replacen("max_independent_sources = 1", "max_independent_sources = 4", 1)).unwrap();
    let r2 = evaluate_workspace(&ws2).unwrap();
    assert!(!r2.arm_ok("dependence"), "{}", r2.render_text());
    assert!(r2.findings.iter().any(|f| f.rule == "formulations-counted-independent" && f.lead_id == "palle-2023"));

    // 3. Planted shared-thesis dependence arm: sibling entry sharing Serrano thesis root -> FAIL.
    let ws3 = scratch_ws("serrano_double_count");
    let cpath3 = ws3.join("data/chemreg/leads/census.toml");
    let mut ctxt3 = std::fs::read_to_string(&cpath3).unwrap();
    ctxt3.push_str(
        "\n[[entry]]\nlead_id = \"serrano-thesis-copy\"\nreport_file = \"serrano-2021.v1.toml\"\n\
         report_seal = \"b3:0000000000000000000000000000000000000000000000000000000000000000\"\n\
         use_id = \"ja_s01_process_morphology\"\n\
         root_source_work_id = \"thesis:serrano-angel-doctoral-thesis\"\n\
         dependence_group_id = \"dg-serrano-thesis-root\"\n\
         formulations_reported = 3\nmax_independent_sources = 1\n\
         counted_for_gate = 0\ncounted_for_mvc = 0\ncounted_clusters = 0\n\
         basis_note = \"planted duplicate thesis entry\"\n",
    );
    std::fs::write(&cpath3, ctxt3).unwrap();
    let r3 = evaluate_workspace(&ws3).unwrap();
    assert!(!r3.arm_ok("dependence"), "{}", r3.render_text());
    assert!(r3.findings.iter().any(|f| f.rule == "shared-root-max-exceeds-one"));

    // 4. Planted Palle nu_e promoted to IndependentEndpoint -> FAIL.
    let ws4 = scratch_ws("palle_nu_e_target");
    let p4 = ws4.join("data/chemreg/leads/palle-2023.v1.toml");
    let t4 = std::fs::read_to_string(&p4).unwrap();
    std::fs::write(&p4, t4.replacen("target_class = \"IndirectUnderModel\"", "target_class = \"IndependentEndpoint\"", 1)).unwrap();
    let new_s4 = reseal_file(&p4);
    let (decl, act) = recompute_report_seal(&std::fs::read_to_string(&p4).unwrap()).unwrap();
    assert_eq!(decl, new_s4);
    assert_eq!(act, new_s4);
    let r4 = evaluate_workspace(&ws4).unwrap();
    assert!(r4.findings.iter().any(|f| f.rule == "palle-target-class" && f.subject == "observable:nu_e"));

    // 5. Planted Serrano root_source_work_id replaced with article DOI -> FAIL.
    let ws5 = scratch_ws("serrano_article_root");
    let p5 = ws5.join("data/chemreg/leads/serrano-2021.v1.toml");
    let t5 = std::fs::read_to_string(&p5).unwrap();
    std::fs::write(&p5, t5.replace("thesis:serrano-angel-doctoral-thesis", "doi:10.3390/polym13142328")).unwrap();
    reseal_file(&p5);
    let r5 = evaluate_workspace(&ws5).unwrap();
    assert!(r5.findings.iter().any(|f| f.rule == "serrano-thesis-root"));

    // 6. Planted Vevere cooling-duty validation PASS -> FAIL.
    let ws6 = scratch_ws("vevere_cooling_pass");
    let p6 = ws6.join("data/chemreg/leads/vevere-2025.v1.toml");
    let t6 = std::fs::read_to_string(&p6).unwrap();
    std::fs::write(
        &p6,
        t6.replace(
            "use_id = \"ja_cooling_duty_validation\"\ndescription = \"Validation of J-A viscoelastic room-temperature cooling duty (explicitly out of scope per §34.8).\"\nverdict = \"FAIL\"",
            "use_id = \"ja_cooling_duty_validation\"\ndescription = \"Validation of J-A viscoelastic room-temperature cooling duty (explicitly out of scope per §34.8).\"\nverdict = \"PASS\"",
        ),
    )
    .unwrap();
    reseal_file(&p6);
    let r6 = evaluate_workspace(&ws6).unwrap();
    assert!(r6.findings.iter().any(|f| f.rule == "vevere-cooling-duty-scope"));

    // 7. Planted in-place edit without resealing -> seal-mismatch FAIL.
    let ws7 = scratch_ws("inplace_edit");
    let p7 = ws7.join("data/chemreg/leads/palle-2023.v1.toml");
    let mut t7 = std::fs::read_to_string(&p7).unwrap();
    t7.push_str("# tampered byte\n");
    std::fs::write(&p7, t7).unwrap();
    let r7 = evaluate_workspace(&ws7).unwrap();
    assert!(r7.findings.iter().any(|f| f.rule == "seal-mismatch" && f.lead_id == "palle-2023"));

    // 8. Planted empty mandatory §34.8 field -> empty-required-field FAIL.
    let ws8 = scratch_ws("empty_field");
    let p8 = ws8.join("data/chemreg/leads/vevere-2025.v1.toml");
    let t8 = std::fs::read_to_string(&p8).unwrap();
    std::fs::write(
        &p8,
        t8.replace(
            "uncertainty_components = \"MISSING: no raw foaming-exotherm/viscosity/DSC/DMA/ISO-8301 curves, thermocouple uncertainty, or §8.4 calibration records are archived.\"",
            "uncertainty_components = \"   \"",
        ),
    )
    .unwrap();
    reseal_file(&p8);
    let r8 = evaluate_workspace(&ws8).unwrap();
    assert!(r8.findings.iter().any(|f| f.rule == "empty-required-field" && f.subject.contains("uncertainty_components")));

    // 9. Planted missing OPEN-OWN-06 gap -> missing-open-own-06-gap FAIL.
    let ws9 = scratch_ws("missing_gap");
    let gpath = ws9.join("data/chemreg/leads/open_own_06_gaps.toml");
    let gtxt = std::fs::read_to_string(&gpath).unwrap();
    std::fs::write(&gpath, gtxt.replace("GAP-PALLE-01", "GAP-OTHER-99")).unwrap();
    let r9 = evaluate_workspace(&ws9).unwrap();
    assert!(r9.findings.iter().any(|f| f.rule == "missing-open-own-06-gap" && f.subject == "GAP-PALLE-01"));

    // 10. Planted SENT request with empty sent_on -> sent-without-date FAIL.
    let ws10 = scratch_ws("sent_no_date");
    let reqp = ws10.join("data/chemreg/leads/requests.toml");
    let reqt = std::fs::read_to_string(&reqp).unwrap();
    std::fs::write(&reqp, reqt.replacen("status = \"QUEUED\"", "status = \"SENT\"", 1)).unwrap();
    let r10 = evaluate_workspace(&ws10).unwrap();
    assert!(r10.findings.iter().any(|f| f.rule == "sent-without-date" && f.lead_id == "palle-2023"));

    // 11. Pass-2 regressions: emptied census.toml -> missing-census-row FAIL;
    //     revision 2 citing nonexistent supersedes -> missing-superseded-revision FAIL;
    //     path traversal in rights_source_id -> unsafe-rights-source-id FAIL.
    let ws11 = scratch_ws("empty_census");
    std::fs::write(
        ws11.join("data/chemreg/leads/census.toml"),
        "schema = \"fchem.lead-census.v1\"\nrecorded_on = \"2026-12-05\"\n",
    )
    .unwrap();
    let r11 = evaluate_workspace(&ws11).unwrap();
    assert!(r11.findings.iter().filter(|f| f.rule == "missing-census-row").count() == 6);

    let ws12 = scratch_ws("r7_orphan_v2");
    let p12_src = std::fs::read_to_string(ws12.join("data/chemreg/leads/palle-2023.v1.toml")).unwrap();
    let p12_v2 = p12_src
        .replace("revision = 1", "revision = 2")
        .replace(
            "supersedes = \"\"",
            &format!("supersedes = \"b3:{}\"", "9".repeat(64)),
        );
    let p12_path = ws12.join("data/chemreg/leads/palle-2023.v2.toml");
    std::fs::write(&p12_path, p12_v2).unwrap();
    reseal_file(&p12_path);
    let r12 = evaluate_workspace(&ws12).unwrap();
    assert!(r12.findings.iter().any(|f| f.rule == "missing-superseded-revision"));

    let ws13 = scratch_ws("rr_traversal");
    let p13 = ws13.join("data/chemreg/leads/vevere-2025.v1.toml");
    let t13 = std::fs::read_to_string(&p13).unwrap();
    std::fs::write(&p13, t13.replace("rights_source_id = \"lead-vevere-2025\"", "rights_source_id = \"../escape\"")).unwrap();
    reseal_file(&p13);
    let r13 = evaluate_workspace(&ws13).unwrap();
    assert!(r13.findings.iter().any(|f| f.rule == "unsafe-rights-source-id"));

    // 12. Turn 11 Pass-1 regressions: duplicate [[observable]] `nu_e` smuggling IndependentEndpoint,
    //     stray census use_id with count=0, duplicate reported_formulations, frozen RightsRecord,
    //     sent_on < drafted_on, invalid log_lines direction, and i64::MAX saturating addition.
    let ws14 = scratch_ws("dup_obs_smuggle");
    let p14 = ws14.join("data/chemreg/leads/palle-2023.v1.toml");
    let mut t14 = std::fs::read_to_string(&p14).unwrap();
    t14.push_str("\n[[observable]]\nname = \"nu_e\"\nsymbol = \"V_e\"\ntarget_class = \"IndependentEndpoint\"\noperator = \"smuggled\"\n");
    std::fs::write(&p14, t14).unwrap();
    reseal_file(&p14);
    let r14 = evaluate_workspace(&ws14).unwrap();
    assert!(r14.findings.iter().any(|f| f.rule == "duplicate-observable" && f.subject.contains("nu_e")));

    let ws15 = scratch_ws("stray_census_use");
    let cp15 = ws15.join("data/chemreg/leads/census.toml");
    let mut ct15 = std::fs::read_to_string(&cp15).unwrap();
    ct15.push_str(
        "\n[[entry]]\nlead_id = \"palle-2023\"\nreport_file = \"palle-2023.v1.toml\"\n\
         report_seal = \"b3:36ea66a94be1970145124601e935670d70da1e69c0203ee91ee985b7191a40ee\"\n\
         use_id = \"invented_use\"\nroot_source_work_id = \"doi:10.3390/polym15051154\"\n\
         dependence_group_id = \"dg-palle-2023-polym15051154\"\nformulations_reported = 4\n\
         max_independent_sources = 1\ncounted_for_gate = 0\ncounted_for_mvc = 0\ncounted_clusters = 0\n\
         basis_note = \"stray\"\n",
    );
    std::fs::write(&cp15, ct15).unwrap();
    let r15 = evaluate_workspace(&ws15).unwrap();
    assert!(r15.findings.iter().any(|f| f.rule == "unknown-census-use"));
    assert!(r15.log_lines(started, "bogus").is_err());

    let ws16 = scratch_ws("frozen_lead_rights");
    std::fs::write(
        ws16.join("data/chemreg/rights/freeze-latch.toml"),
        "schema = \"fchem.rights-freeze-latch.v1\"\n\n[[freeze]]\nsource_id = \"lead-palle-2023\"\nkill_id = \"KILL-DATA-90\"\nreason = \"test\"\nlatched_on = \"2026-12-05\"\n",
    ).unwrap();
    let r16 = evaluate_workspace(&ws16).unwrap();
    assert!(r16.findings.iter().any(|f| f.rule == "frozen-rights-record" && f.lead_id == "palle-2023"));

    let ws17 = scratch_ws("sent_before_draft");
    let rp17 = ws17.join("data/chemreg/leads/requests.toml");
    let rt17 = std::fs::read_to_string(&rp17).unwrap()
        .replacen("status = \"QUEUED\"", "status = \"SENT\"", 1)
        .replacen("sent_on = \"\"", "sent_on = \"2026-11-01\"", 1);
    std::fs::write(&rp17, rt17).unwrap();
    let r17 = evaluate_workspace(&ws17).unwrap();
    assert!(r17.findings.iter().any(|f| f.rule == "sent-before-drafted" && f.lead_id == "palle-2023"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let ws18 = ci_support::scratch("symlinks_rejected_without_reading");
        let schema_p = ws18.join("data/chemreg/leads/SCHEMA.md");
        let census_p = ws18.join("data/chemreg/leads/census.toml");
        copy_dir(
            &repo_root().join("data/chemreg"),
            &ws18.join("data/chemreg"),
            &[schema_p.clone(), census_p.clone()],
        );
        symlink(ws18.join("data/chemreg/leads/nonexistent_target"), &schema_p).unwrap();
        symlink(ws18.join("data/chemreg/leads/dangling_census"), &census_p).unwrap();
        let r18 = evaluate_workspace(&ws18).expect("dangling symlinks produce findings, not I/O abort");
        assert!(r18.findings.iter().any(|f| f.rule == "symlink-report" && f.subject == "SCHEMA.md"));
        assert!(r18.findings.iter().any(|f| f.rule == "symlink-report" && f.subject == "census.toml"));
    }
}

#[test]
fn property_max_allowed_clusters_deduplicates_root_works_256_seeded_cases() {
    let mut state: u64 = 0x0561_0007_0095;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let root_pool = ["thesis:a", "thesis:b", "doi:10.1/c", "doi:10.1/d", "doi:10.1/e"];
    for case in 0..256 {
        let n = 1 + (next_u64() as usize % 20);
        let mut rows: Vec<(String, &str, bool)> = Vec::with_capacity(n);
        for i in 0..n {
            let root = root_pool[(next_u64() as usize) % root_pool.len()];
            let passed = (next_u64() & 3) == 0;
            rows.push((format!("lead-{case}-{i}"), root, passed));
        }
        let c = max_allowed_clusters(rows.iter().map(|(l, r, p)| (l.as_str(), *r, *p)));
        assert!(c <= root_pool.len(), "case {case}: cluster count exceeded distinct root pool");
        let pass_count = rows.iter().filter(|(_, _, p)| *p).count();
        assert!(c <= pass_count, "case {case}: cluster count exceeded passed rows");
        if pass_count == 0 {
            assert_eq!(c, 0, "case {case}: failed leads must contribute 0 clusters");
        }
        // Duplicating every passing formulation from the same root NEVER increases cluster count.
        let mut duped = rows.clone();
        duped.extend(rows.iter().cloned());
        let c_dup = max_allowed_clusters(duped.iter().map(|(l, r, p)| (l.as_str(), *r, *p)));
        assert_eq!(c, c_dup, "case {case}: multiplying formulations widened cluster count!");
    }
}

#[test]
fn bd_561_09_verify_sent_gate_and_planted_correspondence_rejections() {
    use xtask::check_leads::{evaluate_workspace_with_options, run_cli};

    // 1. Unsent requests: `--verify-sent` refuses exit 0 and names all 3 leads
    let ws_queued = scratch_ws("bd561_09_queued");
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_cli(
        &[
            "--workspace-root".to_owned(),
            ws_queued.to_str().unwrap().to_owned(),
            "--verify-sent".to_owned(),
            "--json".to_owned(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, 1, "QUEUED requests must fail --verify-sent");
    let queued_rep = evaluate_workspace_with_options(&ws_queued, true).unwrap();
    for lid in ["palle-2023", "serrano-2021", "vevere-2025"] {
        assert!(
            queued_rep
                .findings
                .iter()
                .any(|f| f.rule == "lead-request-unsent" && f.lead_id == lid),
            "expected lead-request-unsent for {lid}, got {:?}",
            queued_rep.findings
        );
    }

    // 2. Planted forged SENT missing date or invalid recipient_role -> fails closed
    let ws_bad = scratch_ws("bd561_09_forged_sent");
    let rp_bad = ws_bad.join("data/chemreg/leads/requests.toml");
    let rt_bad = std::fs::read_to_string(&rp_bad)
        .unwrap()
        .replacen("status = \"QUEUED\"", "status = \"SENT\"", 1)
        .replacen("recipient_role = \"corresponding_author\"", "recipient_role = \"bot\"", 1);
    std::fs::write(&rp_bad, rt_bad).unwrap();
    let r_bad = evaluate_workspace_with_options(&ws_bad, true).unwrap();
    assert!(r_bad.findings.iter().any(|f| f.rule == "sent-without-date" && f.lead_id == "palle-2023"));
    assert!(r_bad.findings.iter().any(|f| f.rule == "bad-request-role" && f.lead_id == "palle-2023"));

    // 3. Planted mismatched DOI against sealed report -> fails closed
    let ws_doi = scratch_ws("bd561_09_wrong_doi");
    let rp_doi = ws_doi.join("data/chemreg/leads/requests.toml");
    let rt_doi = std::fs::read_to_string(&rp_doi)
        .unwrap()
        .replacen("10.3390/polym15051154", "10.9999/forged.0000", 1);
    std::fs::write(&rp_doi, rt_doi).unwrap();
    let r_doi = evaluate_workspace_with_options(&ws_doi, false).unwrap();
    assert!(r_doi.findings.iter().any(|f| f.rule == "request-doi-mismatch" && f.lead_id == "palle-2023"));

    // 4. Honest SENT (valid ISO date >= drafted_on) or exact ADR-129 hold disposition passes `--verify-sent`
    let ws_ok = scratch_ws("bd561_09_honest_sent_or_adr");
    let rp_ok = ws_ok.join("data/chemreg/leads/requests.toml");
    let rt_ok = std::fs::read_to_string(&rp_ok)
        .unwrap()
        .replacen("status = \"QUEUED\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"\"",
                  "status = \"SENT\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"2026-12-06\"", 2)
        .replacen("status = \"QUEUED\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"\"",
                  "status = \"QUEUED\"\nowner_disposition = \"ADR-129\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"\"", 1);
    std::fs::write(&rp_ok, rt_ok).unwrap();
    let r_ok = evaluate_workspace_with_options(&ws_ok, true).unwrap();
    assert!(r_ok.is_ok(), "honest SENT + ADR-129 hold disposition must pass --verify-sent: {}", r_ok.render_text());
}

#[test]
fn fc_bd_001_f7i4b_verify_sent_requires_exact_adr_129_and_forbids_hold_on_sent() {
    use xtask::check_leads::{evaluate_workspace_with_options, run_cli};

    let leads = ["palle-2023", "serrano-2021", "vevere-2025"];
    let rewrite_lead = |raw: &str, target: &str, replacement: &str| -> String {
        let marker = format!("lead_id = \"{target}\"");
        let start = raw.find(&marker).expect("lead marker");
        let needle = "status = \"QUEUED\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"\"";
        let rel = raw[start..].find(needle).expect("queued block");
        let at = start + rel;
        let mut out = String::with_capacity(raw.len() + replacement.len());
        out.push_str(&raw[..at]);
        out.push_str(replacement);
        out.push_str(&raw[at + needle.len()..]);
        out
    };

    // 1. All three held under exact ADR-129 with empty sent_on pass `--verify-sent`.
    let ws_held = scratch_ws("f7i4b_all_adr129");
    let rp_held = ws_held.join("data/chemreg/leads/requests.toml");
    let mut rt_held = std::fs::read_to_string(&rp_held).unwrap();
    for lid in leads {
        rt_held = rewrite_lead(
            &rt_held,
            lid,
            "status = \"QUEUED\"\nowner_disposition = \"ADR-129\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"\"",
        );
    }
    std::fs::write(&rp_held, &rt_held).unwrap();
    let rep_held = evaluate_workspace_with_options(&ws_held, true).unwrap();
    assert!(rep_held.is_ok(), "all ADR-129 held should pass: {}", rep_held.render_text());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let rc = run_cli(
        &[
            "--workspace-root".to_owned(),
            ws_held.to_str().unwrap().to_owned(),
            "--verify-sent".to_owned(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(rc, 0, "stderr: {}", String::from_utf8_lossy(&err));

    // 2. Each lead individually held under ADR-129 while the other two are valid dated SENT passes.
    for held_lid in leads {
        let ws = scratch_ws(&format!("f7i4b_mix_{held_lid}"));
        let rp = ws.join("data/chemreg/leads/requests.toml");
        let mut rt = std::fs::read_to_string(&rp).unwrap();
        for lid in leads {
            if lid == held_lid {
                rt = rewrite_lead(
                    &rt,
                    lid,
                    "status = \"QUEUED\"\nowner_disposition = \"ADR-129\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"\"",
                );
            } else {
                rt = rewrite_lead(
                    &rt,
                    lid,
                    "status = \"SENT\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"2026-12-06\"",
                );
            }
        }
        std::fs::write(&rp, rt).unwrap();
        let rep = evaluate_workspace_with_options(&ws, true).unwrap();
        assert!(rep.is_ok(), "mix holding {held_lid}: {}", rep.render_text());
    }

    // 3. Unrelated, substituted, empty, malformed, and non-string owner_disposition IDs fail closed.
    let bad_dispositions = [
        ("unrelated-adr-99999", "owner_disposition = \"ADR-99999\""),
        ("earlier-fixture-adr-126", "owner_disposition = \"ADR-126\""),
        ("empty-string", "owner_disposition = \"\""),
        ("lowercase-adr-129", "owner_disposition = \"adr-129\""),
        ("dotted-adr-129", "owner_disposition = \"ADR-129.1\""),
        ("trailing-space", "owner_disposition = \"ADR-129 \""),
        ("substituted-prefix", "owner_disposition = \"HOLD-129\""),
        ("non-string-int", "owner_disposition = 129"),
        ("non-string-bool", "owner_disposition = true"),
        ("non-string-array", "owner_disposition = [\"ADR-129\"]"),
    ];
    for (idx, (tag, disp_line)) in bad_dispositions.iter().enumerate() {
        let target = leads[idx % leads.len()];
        let ws = scratch_ws(&format!("f7i4b_bad_{tag}"));
        let rp = ws.join("data/chemreg/leads/requests.toml");
        let mut rt = std::fs::read_to_string(&rp).unwrap();
        for lid in leads {
            if lid == target {
                rt = rewrite_lead(
                    &rt,
                    lid,
                    &format!("status = \"QUEUED\"\n{disp_line}\ndrafted_on = \"2026-12-05\"\nsent_on = \"\""),
                );
            } else {
                rt = rewrite_lead(
                    &rt,
                    lid,
                    "status = \"QUEUED\"\nowner_disposition = \"ADR-129\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"\"",
                );
            }
        }
        std::fs::write(&rp, rt).unwrap();
        let rep = evaluate_workspace_with_options(&ws, true).unwrap();
        assert!(
            rep.findings
                .iter()
                .any(|f| f.rule == "bad-owner-disposition" && f.lead_id == target),
            "{tag} on {target}: expected bad-owner-disposition, got {:?}",
            rep.findings
        );
        assert!(
            rep.findings
                .iter()
                .any(|f| f.rule == "lead-request-unsent" && f.lead_id == target),
            "{tag} on {target}: expected lead-request-unsent, got {:?}",
            rep.findings
        );
    }

    // 4. A SENT (or RECEIVED) row must not keep the ADR-129 hold disposition.
    for status in ["SENT", "RECEIVED"] {
        let ws = scratch_ws(&format!("f7i4b_sent_hold_{status}"));
        let rp = ws.join("data/chemreg/leads/requests.toml");
        let mut rt = std::fs::read_to_string(&rp).unwrap();
        rt = rewrite_lead(
            &rt,
            "palle-2023",
            &format!(
                "status = \"{status}\"\nowner_disposition = \"ADR-129\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"2026-12-06\""
            ),
        );
        for lid in ["serrano-2021", "vevere-2025"] {
            rt = rewrite_lead(
                &rt,
                lid,
                "status = \"SENT\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"2026-12-06\"",
            );
        }
        std::fs::write(&rp, rt).unwrap();
        let rep = evaluate_workspace_with_options(&ws, true).unwrap();
        assert!(
            rep.findings
                .iter()
                .any(|f| f.rule == "sent-with-hold-disposition" && f.lead_id == "palle-2023"),
            "{status} keeping ADR-129 must fail with sent-with-hold-disposition, got {:?}",
            rep.findings
        );
    }

    // 5. Correspondence (SENT/RECEIVED or ADR-129 hold) never licenses a counted use in census.toml.
    let ws_count = scratch_ws("f7i4b_sent_cannot_count");
    let rp_count = ws_count.join("data/chemreg/leads/requests.toml");
    let mut rt_count = std::fs::read_to_string(&rp_count).unwrap();
    for lid in leads {
        rt_count = rewrite_lead(
            &rt_count,
            lid,
            "status = \"RECEIVED\"\ndrafted_on = \"2026-12-05\"\nsent_on = \"2026-12-06\"",
        );
    }
    std::fs::write(&rp_count, rt_count).unwrap();
    let cp_count = ws_count.join("data/chemreg/leads/census.toml");
    let ct_count = std::fs::read_to_string(&cp_count)
        .unwrap()
        .replacen("counted_for_gate = 0", "counted_for_gate = 1", 1);
    std::fs::write(&cp_count, ct_count).unwrap();
    let rep_count = evaluate_workspace_with_options(&ws_count, true).unwrap();
    assert!(!rep_count.arm_ok("counting"), "RECEIVED correspondence must never license counting");
    assert!(
        rep_count
            .findings
            .iter()
            .any(|f| f.arm == "counting"),
        "expected G-DATA-95 counting finding, got {:?}",
        rep_count.findings
    );
}
