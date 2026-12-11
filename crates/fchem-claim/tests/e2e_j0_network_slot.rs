//! BD-350.08: E2E integration test for `J0-network` (`J-B-01`, stage `network`) driving a bead-owned
//! fixture `SlotClaim` with plateau semantics, logging its `SlotSemantics` and a refused `G_N → e_inf`
//! fill (`FCHEM-RUNG-SLOT-SEMANTICS`) in §56.0 JSON-lines, recording the `BD-116` hand-off, and proving
//! byte-identical canonical determinism across two runs.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::{
    ProviderRef, SlotClaim, SlotConversionTable, SlotFill, SlotId, SlotRegistry, SlotSemantics,
    SlotValue,
};
use fs_qty::QtyAny;
use fs_qty::semantic::QuantityKind;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{
    BudgetJourneyLine, b3, json_str, make_slot_claim, make_slot_subject, maybe_emit_bd350_log_line,
};

const PIN: &str = "frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16";

fn toml_str<'a>(text: &'a str, key: &str) -> &'a str {
    let prefix = format!("{key} = \"");
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&prefix)
            && let Some(end) = rest.find('"')
        {
            return &rest[..end];
        }
    }
    panic!("missing key `{key}` in J-B-01 network fixture");
}

fn strip_ephemeral_fields(line: &str) -> String {
    let mut out = line.to_owned();
    for key in ["\"ts\":", "\"run\":", "\"elapsed_ms\":", "\"budget\":"] {
        if let Some(pos) = out.find(key) {
            let val_start = pos + key.len();
            let rest = &out[val_start..];
            let end_offset = if rest.starts_with('{') {
                rest.find('}').map(|i| i + 1).unwrap_or(rest.len())
            } else if let Some(stripped) = rest.strip_prefix('"') {
                stripped.find('"').map(|i| i + 2).unwrap_or(rest.len())
            } else {
                rest.find([',', '}']).unwrap_or(rest.len())
            };
            out.replace_range(val_start..(val_start + end_offset), "\"<REDACTED>\"");
        }
    }
    out
}

fn validate_section_56_schema(line: &str) {
    for required in [
        "\"ts\":",
        "\"run\":",
        "\"bead\":\"BD-350.08\"",
        "\"journey\":\"J-B-01\"",
        "\"stage\":\"network\"",
        "\"crate\":\"fchem-claim\"",
        "\"git_rev\":",
        "\"inputs\":{",
        "\"outcome\":",
        "\"refusal\":",
        "\"colour\":",
        "\"grants\":[]",
        "\"policy\":null",
        "\"budget\":{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}",
        "\"elapsed_ms\":",
    ] {
        assert!(
            line.contains(required),
            "§56.0 schema check failed: missing `{required}` in line:\n{line}"
        );
    }
}

fn run_j0_network_once(repo_root: &Path, crate_root: &Path) -> Vec<String> {
    let fixture_path =
        crate_root.join("tests/fixtures/j-b-01-network/network_plateau_slot_claim.toml");
    let fixture_bytes = std::fs::read(&fixture_path).expect("read network plateau fixture");
    let fixture_text = String::from_utf8(fixture_bytes.clone()).expect("UTF-8 fixture");

    let recipe_rel = toml_str(&fixture_text, "recipe_path");
    let journey_rel = toml_str(&fixture_text, "journey_path");
    let recipe_bytes = std::fs::read(repo_root.join(recipe_rel)).expect("read J-B-01 recipe");
    let journey_bytes = std::fs::read(repo_root.join(journey_rel)).expect("read J-B-01 journey");

    let plateau_slot = toml_str(&fixture_text, "plateau_slot");
    let plateau_consumer = toml_str(&fixture_text, "plateau_consumer");
    let plateau_sem_str = toml_str(&fixture_text, "plateau_semantics");
    let plateau_g_n_pa: f64 = toml_str(&fixture_text, "plateau_g_n_pa").parse().unwrap();

    let target_slot = toml_str(&fixture_text, "target_e_inf_slot");
    let target_consumer = toml_str(&fixture_text, "target_e_inf_consumer");
    let target_sem_str = toml_str(&fixture_text, "target_e_inf_semantics");
    let handoff_bead = toml_str(&fixture_text, "handoff_bead");
    let handoff_note = toml_str(&fixture_text, "handoff_note");

    let plateau_sem = SlotSemantics::parse_text(plateau_sem_str).expect("plateau semantics");
    let target_sem = SlotSemantics::parse_text(target_sem_str).expect("target e_inf semantics");

    // Load both SlotSpecs from data (never forged in code).
    let reg_text = format!(
        "schema = \"fchem.slots.v1\"\n\n\
         [[law]]\nid = \"{plateau_consumer}\"\nversion = \"fchem-rung-network@m1-fixture\"\n\
         unit_semantics = \"Pa\"\nsource = \"BD-116 fixture\"\n\n\
         [[law]]\nid = \"{target_consumer}\"\nversion = \"{PIN}\"\n\
         unit_semantics = \"Pa\"\nsource = \"frankensim GeneralizedMaxwell::e_inf\"\n\n\
         [[slot]]\nslot = \"{plateau_slot}\"\nconsumer = \"{plateau_consumer}\"\n\
         consumer_version = \"fchem-rung-network@m1-fixture\"\nconsumer_unit_semantics = \"Pa\"\n\
         kind = \"stress\"\nsemantics = \"{plateau_sem_str}\"\n\
         mandatory_axes = [\"cure_state\", \"T\", \"omega\"]\ncheaper_nulls = []\nmonotone_maps = []\n\n\
         [[slot]]\nslot = \"{target_slot}\"\nconsumer = \"{target_consumer}\"\n\
         consumer_version = \"{PIN}\"\nconsumer_unit_semantics = \"Pa\"\n\
         kind = \"stress\"\nsemantics = \"{target_sem_str}\"\n\
         mandatory_axes = [\"cure_state\", \"T\"]\ncheaper_nulls = []\nmonotone_maps = []\n"
    );
    let registry = SlotRegistry::load_str(&reg_text).expect("load J-B-01 fixture registry");
    let table = SlotConversionTable::load_default().expect("load §12.3 conversion table");

    // Deterministic CandidateDesign & StateCheckpointRef bound to the J-B-01 recipe hash.
    let recipe_hash = *fs_blake3::hash_bytes(&recipe_bytes).as_bytes();
    let journey_hash = *fs_blake3::hash_bytes(&journey_bytes).as_bytes();
    let subj = make_slot_subject(recipe_hash, journey_hash, "j-b-01-network-specimen-01", true);
    let slot_val = SlotValue::new(
        QtyAny::new(plateau_g_n_pa, QuantityKind::Stress.expected_dims()),
        QuantityKind::Stress,
    )
    .unwrap();
    let chem_claim = make_slot_claim(
        &subj,
        "plateau_modulus_bracket",
        slot_val,
        true,
        "bd-350.08:j0-network-fixture",
        24_610.8,
    );
    let provider =
        ProviderRef::new("fchem-rung-network", "PlateauModulusBracket", "mc-sr1b-fixture", "1")
            .unwrap();

    let common_inputs = vec![
        ("network_fixture".to_owned(), b3(&fixture_bytes)),
        ("j_b_01_recipe".to_owned(), b3(&recipe_bytes)),
        ("j_b_01_journey".to_owned(), b3(&journey_bytes)),
        ("conversion_table".to_owned(), table.digest_b3()),
    ];

    // Event 1: Honest plateau SlotClaim admitted to the plateau slot with canonical SlotSemantics logged.
    let t1 = Instant::now();
    let plateau_spec = registry.get(&SlotId::parse(plateau_slot).unwrap()).unwrap();
    let plateau_claim = SlotClaim::admit_with_conversion(
        plateau_spec,
        SlotFill {
            subject: subj.clone(),
            claim: chem_claim.clone(),
            anchor: None,
            provider: provider.clone(),
            offered: plateau_sem.clone(),
            rank_validity: None,
            calibration: None,
        },
        &table,
        None,
    )
    .expect("honest plateau SlotClaim passes");
    assert_eq!(plateau_claim.semantics(), &plateau_sem);

    let line1 = BudgetJourneyLine {
        bead: "BD-350.08",
        journey: "J-B-01",
        stage: "network",
        inputs: common_inputs.clone(),
        outcome: "Evaluated",
        refusal: None,
        colour: Some("Estimated"),
        extra: vec![
            ("slot".to_owned(), json_str(plateau_slot)),
            ("slot_claim_id".to_owned(), json_str(&plateau_claim.id().display())),
            ("slot_semantics".to_owned(), json_str(&plateau_claim.semantics().to_text())),
            ("plateau_g_n_pa".to_owned(), format!("{plateau_g_n_pa:.6}")),
            ("handoff_bead".to_owned(), json_str(handoff_bead)),
            ("handoff_note".to_owned(), json_str(handoff_note)),
        ],
        started: t1,
    }
    .render();

    // Event 2: Direct G_N -> GeneralizedMaxwell::e_inf fill refused with FCHEM-RUNG-SLOT-SEMANTICS.
    let t2 = Instant::now();
    let target_spec = registry.get(&SlotId::parse(target_slot).unwrap()).unwrap();
    let refused = SlotClaim::admit_or_refuse(
        target_spec,
        SlotFill {
            subject: subj,
            claim: chem_claim,
            anchor: None,
            provider,
            offered: plateau_sem.clone(),
            rank_validity: None,
            calibration: None,
        },
        &table,
        None,
    )
    .expect_err("G_N -> GeneralizedMaxwell::e_inf without conversion MUST refuse");
    assert_eq!(
        refused.code,
        RefusalCode::SlotSemantics,
        "expected FCHEM-RUNG-SLOT-SEMANTICS, got {:?}",
        refused.code
    );

    let line2 = BudgetJourneyLine {
        bead: "BD-350.08",
        journey: "J-B-01",
        stage: "network",
        inputs: common_inputs,
        outcome: "Refused",
        refusal: Some(refused.code.as_str()),
        colour: None,
        extra: vec![
            ("slot".to_owned(), json_str(target_slot)),
            ("offered_semantics".to_owned(), json_str(&plateau_sem.to_text())),
            ("target_semantics".to_owned(), json_str(&target_sem.to_text())),
            ("handoff_bead".to_owned(), json_str(handoff_bead)),
            ("handoff_note".to_owned(), json_str(handoff_note)),
        ],
        started: t2,
    }
    .render();

    vec![line1, line2]
}

/// BD-350.08: Two runs with identical `J0-network` fixture inputs validate the full §56.0 schema
/// and produce byte-identical canonical events after excluding `ts`, `run`, `elapsed_ms`, and `budget`.
#[test]
fn bd_350_08_e2e_j0_network_plateau_semantics_and_refused_fill_deterministic() {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root: PathBuf = crate_root
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();

    let run1 = run_j0_network_once(&repo_root, crate_root);
    let run2 = run_j0_network_once(&repo_root, crate_root);
    assert_eq!(run1.len(), 2);
    assert_eq!(run1.len(), run2.len());

    for (idx, (a, b)) in run1.iter().zip(run2.iter()).enumerate() {
        validate_section_56_schema(a);
        validate_section_56_schema(b);
        let ca = strip_ephemeral_fields(a);
        let cb = strip_ephemeral_fields(b);
        assert_eq!(
            ca, cb,
            "two-run determinism mismatch at event index {idx}:\nrun1={ca}\nrun2={cb}"
        );
    }

    if std::env::var("FCHEM_BD350_EMIT_E2E").as_deref() == Ok("1") {
        for line in &run1 {
            println!("BD350_E2E_LINE:{line}");
        }
    }
    for line in &run1 {
        maybe_emit_bd350_log_line(line);
    }
}
