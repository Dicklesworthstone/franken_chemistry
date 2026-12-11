//! G-ID-70 gate arms in both directions (`BD-454.07`; §8.1, §50.1, §48.2, CGR-06) plus the
//! `BD-454.09` candidate-bound `gate_evidence` schema & stale-binding check:
//!
//! 1. **Relabelled convention (PD-176):** DSC midpoint relabelled as onset without a registered
//!    `ProtocolTransfer` — planted acceptance fails; honest `comparable` refuses
//!    `FCHEM-ID-ESTIMAND-MISMATCH`.
//! 2. **Software revision:** without a transfer refuses; honest with a registered `ProtocolTransfer`
//!    pools (`TransferRequired`) carrying `uncertainty: UncertaintySourceId`.
//! 3. **Uncalibrated axis:** same extraction code on an uncalibrated axis — planted equivalence
//!    fails; honest `comparable` returns `Incomparable`.

mod support;

use fchem_registry::{
    CalibrationStatus, CheckpointClass, Comparability, ConditionAxis, Estimand, EstimandOrImpl,
    InterventionSpec, MeasurementOperatorRef, MethodFamily, PopulationScale, ProtocolTransfer,
    RefusalCode, TargetCondition, TransferModelRef, TransferRegistry, UncertaintySourceId,
    comparable,
};
use fs_evidence::ValidityDomain;
use fs_qty::semantic::QuantityKind;
use std::path::Path;
use std::time::Instant;
use support::{LogLine, b3, json_str};

fn emit_bd454(line: &LogLine) {
    let rendered = line.render();
    if std::env::var("FCHEM_BD454_EMIT_LOGS").is_ok_and(|v| v == "1") {
        println!("BD454_LOG_LINE:{rendered}");
    }
}

fn dsc_case(convention: &str, impl_id: &str, calibration: CalibrationStatus) -> Estimand {
    Estimand::new(
        QuantityKind::AbsoluteTemperature,
        PopulationScale::Specimen,
        InterventionSpec::new("iso11357_2nd_heat", "as_received", CheckpointClass::Conditioned)
            .unwrap(),
        MeasurementOperatorRef::new(
            format!("op:dsc:{convention}"),
            MethodFamily::Dsc,
            convention,
            impl_id,
            calibration,
        )
        .unwrap(),
        TargetCondition::from_axes([("heating_rate", ConditionAxis::point(10.0).unwrap())]).unwrap(),
    )
}

/// Planted PD-176 defect: a buggy comparator that ignores `convention` and `operator_id` and
/// treats a DSC midpoint relabelled as an onset as `Same` without a transfer.
fn planted_pd176_accepts_relabelled_convention(a: &Estimand, b: &Estimand) -> Comparability {
    if a.quantity == b.quantity
        && a.operator.method_family == b.operator.method_family
        && a.condition == b.condition
    {
        Comparability::Same
    } else {
        comparable(a, b, &TransferRegistry::new())
    }
}

/// Planted arm-3 defect: a buggy comparator that treats identical extraction code
/// (`implementation_id`) as equivalent even when one axis is `Uncalibrated`.
fn planted_uncalibrated_same_code_equiv(a: &Estimand, b: &Estimand) -> Comparability {
    if a.operator.implementation_id == b.operator.implementation_id
        && a.quantity == b.quantity
        && a.operator.convention == b.operator.convention
    {
        Comparability::Same
    } else {
        comparable(a, b, &TransferRegistry::new())
    }
}

/// Shared G-ID-70 arm-1 gate predicate: DSC half-step midpoint vs extrapolated onset without a
/// transfer MUST return `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)`.
fn check_arm1_relabelled_convention_gate(
    comparator: impl Fn(&Estimand, &Estimand) -> Comparability,
) -> std::result::Result<(), Comparability> {
    let mid = dsc_case("dsc_half_step", "impl:dsc-v1", CalibrationStatus::Calibrated);
    let onset = dsc_case("dsc_extrapolated_onset", "impl:dsc-v1", CalibrationStatus::Calibrated);
    let verdict = comparator(&mid, &onset);
    if matches!(
        &verdict,
        Comparability::Incomparable(r) if r.code == RefusalCode::EstimandMismatch
    ) {
        Ok(())
    } else {
        Err(verdict)
    }
}

/// Shared G-ID-70 arm-3 gate predicate: identical extraction code on an uncalibrated axis MUST
/// return `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)`.
fn check_arm3_uncalibrated_axis_gate(
    comparator: impl Fn(&Estimand, &Estimand) -> Comparability,
) -> std::result::Result<(), Comparability> {
    let cal = dsc_case("dsc_half_step", "impl:extract-v3", CalibrationStatus::Calibrated);
    let uncal = dsc_case("dsc_half_step", "impl:extract-v3", CalibrationStatus::Uncalibrated);
    let verdict = comparator(&cal, &uncal);
    if matches!(
        &verdict,
        Comparability::Incomparable(r) if r.code == RefusalCode::EstimandMismatch
    ) {
        Ok(())
    } else {
        Err(verdict)
    }
}

#[test]
fn g_id_70_relabelled_convention_planted_pd176_fails() {
    let started = Instant::now();
    let mid = dsc_case("dsc_half_step", "impl:dsc-v1", CalibrationStatus::Calibrated);
    let onset = dsc_case("dsc_extrapolated_onset", "impl:dsc-v1", CalibrationStatus::Calibrated);
    let err = check_arm1_relabelled_convention_gate(planted_pd176_accepts_relabelled_convention)
        .expect_err("G-ID-70 must fail when PD-176 accepts relabelled convention");
    assert_eq!(err, Comparability::Same);

    emit_bd454(
        &LogLine {
            bead: "BD-454.07",
            journey: None,
            stage: "g-id-70/relabelled-convention/planted-pd176".to_owned(),
            inputs: vec![
                ("dsc_midpoint".to_owned(), mid.digest_b3()),
                ("dsc_onset".to_owned(), onset.digest_b3()),
            ],
            outcome: "FAIL",
            refusal: Some(RefusalCode::EstimandMismatch.as_str().to_owned()),
            budget: support::RULE_1_1,
            extra: vec![("planted_defect".to_owned(), json_str("PD-176"))],
            started,
        },
    );
}

#[test]
fn g_id_70_relabelled_convention_honest_refuses_estimand_mismatch() {
    let started = Instant::now();
    let mid = dsc_case("dsc_half_step", "impl:dsc-v1", CalibrationStatus::Calibrated);
    let onset = dsc_case("dsc_extrapolated_onset", "impl:dsc-v1", CalibrationStatus::Calibrated);
    let empty = TransferRegistry::new();
    check_arm1_relabelled_convention_gate(|a, b| comparable(a, b, &empty))
        .expect("honest comparable must refuse PD-176 relabelled convention");

    emit_bd454(
        &LogLine::check("BD-454.07", "g-id-70/relabelled-convention/honest", started)
            .input("dsc_midpoint", mid.digest_b3())
            .input("dsc_onset", onset.digest_b3())
            .extra("refusal_observed", json_str("FCHEM-ID-ESTIMAND-MISMATCH")),
    );
}

#[test]
fn g_id_70_software_revision_without_transfer_refuses() {
    let started = Instant::now();
    let sw_v1 = dsc_case("dsc_half_step", "impl:ta-q2000-sw-v1", CalibrationStatus::Calibrated);
    let sw_v2 = dsc_case("dsc_half_step", "impl:ta-q2000-sw-v2", CalibrationStatus::Calibrated);
    let verdict = comparable(&sw_v1, &sw_v2, &TransferRegistry::new());
    match verdict {
        Comparability::Incomparable(r) => assert_eq!(r.code, RefusalCode::EstimandMismatch),
        other => panic!("software revision without transfer must refuse, got {other:?}"),
    }

    emit_bd454(
        &LogLine {
            bead: "BD-454.07",
            journey: None,
            stage: "g-id-70/software-revision/without-transfer".to_owned(),
            inputs: vec![
                ("sw_v1".to_owned(), sw_v1.digest_b3()),
                ("sw_v2".to_owned(), sw_v2.digest_b3()),
            ],
            outcome: "FAIL",
            refusal: Some(RefusalCode::EstimandMismatch.as_str().to_owned()),
            budget: support::RULE_1_1,
            extra: vec![],
            started,
        },
    );
}

#[test]
fn g_id_70_software_revision_honest_with_registered_transfer_pools() {
    let started = Instant::now();
    let sw_v1 = dsc_case("dsc_half_step", "impl:ta-q2000-sw-v1", CalibrationStatus::Calibrated);
    let sw_v2 = dsc_case("dsc_half_step", "impl:ta-q2000-sw-v2", CalibrationStatus::Calibrated);
    let mut transfers = TransferRegistry::new();
    let xfer = ProtocolTransfer::new(
        EstimandOrImpl::implementation(sw_v1.digest(), "impl:ta-q2000-sw-v1").unwrap(),
        EstimandOrImpl::implementation(sw_v2.digest(), "impl:ta-q2000-sw-v2").unwrap(),
        TransferModelRef::new("model:ta-sw-v1-v2", "v1", [0x55u8; 32]).unwrap(),
        UncertaintySourceId::parse("xfer:ta-q2000-sw-v1-v2:u_cal").unwrap(),
        ValidityDomain::unconstrained().with("heating_rate", 5.0, 20.0),
        1,
    )
    .unwrap();
    transfers.register(xfer.clone()).unwrap();

    match comparable(&sw_v1, &sw_v2, &transfers) {
        Comparability::TransferRequired(got) => {
            assert_eq!(got.id(), xfer.id());
            assert_eq!(got.uncertainty.as_str(), "xfer:ta-q2000-sw-v1-v2:u_cal");
        }
        other => panic!("registered software-revision transfer must pool via TransferRequired, got {other:?}"),
    }

    emit_bd454(
        &LogLine::check("BD-454.07", "g-id-70/software-revision/honest", started)
            .input("sw_v1", sw_v1.digest_b3())
            .input("sw_v2", sw_v2.digest_b3())
            .input("transfer", b3(xfer.id().as_bytes()))
            .extra("uncertainty_source", json_str(xfer.uncertainty.as_str())),
    );
}

#[test]
fn g_id_70_uncalibrated_axis_planted_same_code_equiv_fails() {
    let started = Instant::now();
    let cal = dsc_case("dsc_half_step", "impl:extract-v3", CalibrationStatus::Calibrated);
    let uncal = dsc_case("dsc_half_step", "impl:extract-v3", CalibrationStatus::Uncalibrated);
    let err = check_arm3_uncalibrated_axis_gate(planted_uncalibrated_same_code_equiv)
        .expect_err("G-ID-70 must fail when identical extraction code on an uncalibrated axis is treated as equivalent");
    assert_eq!(err, Comparability::Same);

    emit_bd454(
        &LogLine {
            bead: "BD-454.07",
            journey: None,
            stage: "g-id-70/uncalibrated-axis/planted-same-code-equiv".to_owned(),
            inputs: vec![
                ("calibrated".to_owned(), cal.digest_b3()),
                ("uncalibrated".to_owned(), uncal.digest_b3()),
            ],
            outcome: "FAIL",
            refusal: Some(RefusalCode::EstimandMismatch.as_str().to_owned()),
            budget: support::RULE_1_1,
            extra: vec![("implementation_id".to_owned(), json_str("impl:extract-v3"))],
            started,
        },
    );
}

#[test]
fn g_id_70_uncalibrated_axis_honest_is_incomparable() {
    let started = Instant::now();
    let cal = dsc_case("dsc_half_step", "impl:extract-v3", CalibrationStatus::Calibrated);
    let uncal = dsc_case("dsc_half_step", "impl:extract-v3", CalibrationStatus::Uncalibrated);
    // Even if a transfer were registered targeting an uncalibrated axis, uncalibrated stays Incomparable!
    let mut transfers = TransferRegistry::new();
    let xfer = ProtocolTransfer::new(
        EstimandOrImpl::Estimand(cal.digest()),
        EstimandOrImpl::Estimand(uncal.digest()),
        TransferModelRef::new("model:forged-uncal", "v1", [0x99u8; 32]).unwrap(),
        UncertaintySourceId::parse("xfer:forged-uncal").unwrap(),
        ValidityDomain::unconstrained(),
        1,
    )
    .unwrap();
    transfers.register(xfer).unwrap();

    check_arm3_uncalibrated_axis_gate(|a, b| comparable(a, b, &transfers))
        .expect("uncalibrated axis must remain Incomparable even with a registered transfer");
    match comparable(&uncal, &uncal, &transfers) {
        Comparability::Incomparable(r) => assert_eq!(r.code, RefusalCode::EstimandMismatch),
        other => panic!("two uncalibrated axes must be Incomparable, got {other:?}"),
    }

    emit_bd454(
        &LogLine::check("BD-454.07", "g-id-70/uncalibrated-axis/honest", started)
            .input("calibrated", cal.digest_b3())
            .input("uncalibrated", uncal.digest_b3())
            .extra("refusal_observed", json_str("FCHEM-ID-ESTIMAND-MISMATCH")),
    );
}

/// CGR-06 meta-test: every G-ID-70 arm is registered in `CONTRACT.md` and exists unignored.
#[test]
fn g_id_70_meta_all_three_arms_registered_and_unignored() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = std::fs::read_to_string(root.join("tests/g_id_70.rs")).unwrap();
    let contract = std::fs::read_to_string(root.join("CONTRACT.md")).unwrap();
    let required_fns = [
        "g_id_70_relabelled_convention_planted_pd176_fails",
        "g_id_70_relabelled_convention_honest_refuses_estimand_mismatch",
        "g_id_70_software_revision_without_transfer_refuses",
        "g_id_70_software_revision_honest_with_registered_transfer_pools",
        "g_id_70_uncalibrated_axis_planted_same_code_equiv_fails",
        "g_id_70_uncalibrated_axis_honest_is_incomparable",
    ];
    for func in required_fns {
        let needle = format!("#[test]\nfn {func}(");
        assert!(src.contains(&needle), "missing unignored #[test] fn {func}");
        let idx = src.find(&needle).unwrap();
        let before = &src[idx.saturating_sub(64)..idx];
        assert!(
            !before.contains("#[ignore"),
            "G-ID-70 arm `{func}` MUST NOT be #[ignore]d (CGR-06)"
        );
        assert!(
            contract.contains(&format!("g_id_70::{func}")),
            "CONTRACT.md missing G-ID-70 conformance reference `{func}`"
        );
    }
}

/// Compute the deterministic crate-relative BLAKE3 execution-input digest covering every
/// `fchem-registry` estimand source, test arm, and `CONTRACT.md` input (`§50.0`, `BD-454.09`).
fn compute_g_id_70_execution_input_digest(crate_root: &Path) -> String {
    const INPUT_FILES: &[&str] = &[
        "CONTRACT.md",
        "src/estimand.rs",
        "src/estimand/comparable.rs",
        "src/lib.rs",
        "src/record/keys.rs",
        "src/refusal.rs",
        "tests/comparable_properties.rs",
        "tests/e2e_j0_touch_identity.rs",
        "tests/estimand_core.rs",
        "tests/g_id_70.rs",
        "tests/support/mod.rs",
    ];
    let mut payload = Vec::new();
    for rel in INPUT_FILES {
        let bytes = std::fs::read(crate_root.join(rel))
            .unwrap_or_else(|e| panic!("cannot hash G-ID-70 input `{rel}`: {e}"));
        let digest = b3(&bytes);
        payload.extend_from_slice(rel.as_bytes());
        payload.push(b'\t');
        payload.extend_from_slice(digest.as_bytes());
        payload.push(b'\n');
    }
    b3(&payload)
}

#[derive(Debug, PartialEq, Eq)]
enum GateRecordStatus {
    Pass,
    PendingStale(String),
    Incomplete(String),
}

fn extract_json_field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\": \"");
    let start = json.find(&needle)? + needle.len();
    let end = json[start..].find('"')? + start;
    Some(&json[start..end])
}

fn is_iso_date(text: &str) -> bool {
    let b = text.as_bytes();
    if b.len() != 10
        || !b[0..4].iter().all(u8::is_ascii_digit)
        || b[4] != b'-'
        || !b[5..7].iter().all(u8::is_ascii_digit)
        || b[7] != b'-'
        || !b[8..10].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let year: u32 = text[0..4].parse().unwrap_or(0);
    let month: u32 = text[5..7].parse().unwrap_or(0);
    let day: u32 = text[8..10].parse().unwrap_or(0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max_day).contains(&day)
}

fn validate_g_id_70_record(
    md: &str,
    json: &str,
    live_input_digest: &str,
    strict_commit: Option<&str>,
) -> GateRecordStatus {
    let Some(schema) = extract_json_field(json, "schema") else {
        return GateRecordStatus::Incomplete("missing `schema` in gate_evidence.json".to_owned());
    };
    if schema != "fchem.gate-arm-record.v1" {
        return GateRecordStatus::Incomplete(format!("unexpected BD-063 schema `{schema}`"));
    }
    let Some(outcome) = extract_json_field(json, "outcome") else {
        return GateRecordStatus::Incomplete("missing `outcome` in gate_evidence.json".to_owned());
    };
    if outcome != "PASS" {
        return GateRecordStatus::Incomplete(format!("gate outcome `{outcome}` != PASS"));
    }
    let Some(date) = extract_json_field(json, "date") else {
        return GateRecordStatus::Incomplete("missing `date` in gate_evidence.json".to_owned());
    };
    if !is_iso_date(date) || !md.contains(date) {
        return GateRecordStatus::Incomplete(format!(
            "invalid or unmatched gate record date `{date}`"
        ));
    }
    let Some(commit) = extract_json_field(json, "commit") else {
        return GateRecordStatus::Incomplete("missing `commit` in gate_evidence.json".to_owned());
    };
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return GateRecordStatus::Incomplete(format!("malformed commit `{commit}`"));
    }
    if let Some(exp) = strict_commit
        && commit != exp
    {
        return GateRecordStatus::PendingStale(format!(
            "stale commit: record=`{commit}`, candidate=`{exp}` (PENDING)"
        ));
    }
    let Some(exec_digest) = extract_json_field(json, "execution_input_digest") else {
        return GateRecordStatus::Incomplete("missing `execution_input_digest`".to_owned());
    };
    if exec_digest != live_input_digest {
        return GateRecordStatus::PendingStale(format!(
            "execution_input_digest mismatch: record=`{exec_digest}` live=`{live_input_digest}` (PENDING)"
        ));
    }
    if !md.contains(commit) || !md.contains(live_input_digest) {
        return GateRecordStatus::PendingStale(
            "G-ID-70.md missing matching commit or live execution_input_digest (PENDING)".to_owned(),
        );
    }
    if json.matches("\"planted_outcome\": \"FAIL\"").count() != 3
        || json.contains("\"planted_outcome\": \"PASS\"")
    {
        return GateRecordStatus::Incomplete(
            "gate_evidence.json must record planted_outcome == FAIL for all 3 G-ID-70 arms"
                .to_owned(),
        );
    }
    if json.matches("\"honest_outcome\": \"PASS\"").count() != 3
        || json.contains("\"honest_outcome\": \"FAIL\"")
    {
        return GateRecordStatus::Incomplete(
            "gate_evidence.json must record honest_outcome == PASS for all 3 G-ID-70 arms"
                .to_owned(),
        );
    }
    for (needle, label) in [
        ("G-ID-70", "gate ID"),
        ("ADR-073", "ADR-073"),
        ("BD-452", "ADR-073 sibling BD-452"),
        ("BD-453", "ADR-073 sibling BD-453"),
        ("PD-176", "PD-176 arm"),
        ("FCHEM-ID-ESTIMAND-MISMATCH", "FCHEM-ID-ESTIMAND-MISMATCH"),
        ("no cross-protocol pooling", "fallback rule"),
        ("ingested into `fchem-ledger` at BD-142", "BD-142 ledger-ingestion marker"),
        ("g_id_70_relabelled_convention_planted_pd176_fails", "arm 1 planted"),
        ("g_id_70_relabelled_convention_honest_refuses_estimand_mismatch", "arm 1 honest"),
        ("g_id_70_software_revision_without_transfer_refuses", "arm 2 without transfer"),
        ("g_id_70_software_revision_honest_with_registered_transfer_pools", "arm 2 honest"),
        ("g_id_70_uncalibrated_axis_planted_same_code_equiv_fails", "arm 3 planted"),
        ("g_id_70_uncalibrated_axis_honest_is_incomparable", "arm 3 honest"),
    ] {
        if !md.contains(needle) {
            return GateRecordStatus::Incomplete(format!("G-ID-70.md missing {label} (`{needle}`)"));
        }
        if !json.contains(needle) {
            return GateRecordStatus::Incomplete(format!("gate_evidence.json missing {label} (`{needle}`)"));
        }
    }
    GateRecordStatus::Pass
}

/// BD-454.09: Verify candidate-bound `G-ID-70` gate record (`docs/delivery/gates/G-ID-70.md` +
/// `docs/delivery/BD-454/gate_evidence.json`) under `§50.0` / `INV-WEDGE-04` (bound by verified
/// `execution_input_digest` so receipt/unrelated commits never stale it, while any edit to the 11
/// `INPUT_FILES`, stale commit copy, or corrupted BD-063 schema/outcomes fails closed).
#[test]
fn bd_454_09_gate_record_schema_and_stale_binding_check() {
    let started = Instant::now();
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_root.parent().unwrap().parent().unwrap();
    let live_digest = compute_g_id_70_execution_input_digest(crate_root);
    let md_path = repo_root.join("docs/delivery/gates/G-ID-70.md");
    let json_path = repo_root.join("docs/delivery/BD-454/gate_evidence.json");
    let require_record = std::env::var("FCHEM_BD454_REQUIRE_RECORD").is_ok_and(|v| v == "1");

    // Half-present record ALWAYS fails (never silently skip when one of the two files is missing).
    assert_eq!(
        md_path.exists(),
        json_path.exists(),
        "half-present G-ID-70 gate record: md_exists={} json_exists={}",
        md_path.exists(),
        json_path.exists()
    );
    if !md_path.exists() {
        assert!(
            !require_record,
            "FCHEM_BD454_REQUIRE_RECORD=1 set but G-ID-70 gate record files are missing (live_digest={live_digest})"
        );
        return;
    }

    let md = std::fs::read_to_string(&md_path).unwrap();
    let json = std::fs::read_to_string(&json_path).unwrap();

    // Live check binds via execution_input_digest + matching 40-hex commit in md & json
    // (INV-WEDGE-04: committing the receipt itself or unrelated files must not stale the record).
    let status = validate_g_id_70_record(&md, &json, &live_digest, None);
    assert_eq!(
        status,
        GateRecordStatus::Pass,
        "G-ID-70 record validation failed (md={}, json={}): {status:?}",
        b3(md.as_bytes()),
        b3(json.as_bytes())
    );

    // Negative check 1: stale commit copy MUST yield PendingStale (PENDING), never PASS!
    let stale_commit = "0000000000000000000000000000000000000000";
    let real_commit = extract_json_field(&json, "commit").unwrap();
    let stale_json = json.replace(real_commit, stale_commit);
    let stale_md = md.replace(real_commit, stale_commit);
    let stale_status = validate_g_id_70_record(
        &stale_md,
        &stale_json,
        &live_digest,
        Some(real_commit),
    );
    assert!(
        matches!(stale_status, GateRecordStatus::PendingStale(_)),
        "stale commit must yield PendingStale, got {stale_status:?}"
    );
    // Negative check 2: mutated live execution_input_digest MUST yield PendingStale!
    let mutated = validate_g_id_70_record(
        &md,
        &json,
        "b3:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        None,
    );
    assert!(
        matches!(mutated, GateRecordStatus::PendingStale(_)),
        "mismatched execution_input_digest must yield PendingStale, got {mutated:?}"
    );
    // Negative check 3: corrupted BD-063 schema/outcomes/date MUST yield Incomplete!
    for bad_json in [
        json.replace("\"outcome\": \"PASS\"", "\"outcome\": \"FAIL\""),
        json.replace("\"planted_outcome\": \"FAIL\"", "\"planted_outcome\": \"PASS\""),
        json.replace("\"honest_outcome\": \"PASS\"", "\"honest_outcome\": \"FAIL\""),
        json.replace("\"schema\": \"fchem.gate-arm-record.v1\"", "\"schema\": \"wrong\""),
        json.replace("\"date\": \"", "\"removed_date\": \""),
    ] {
        assert!(
            matches!(
                validate_g_id_70_record(&md, &bad_json, &live_digest, None),
                GateRecordStatus::Incomplete(_)
            ),
            "corrupted BD-063 record must fail Incomplete"
        );
    }

    emit_bd454(
        &LogLine::check("BD-454.09", "gate-record", started)
            .input("gate_md", b3(md.as_bytes()))
            .input("gate_json", b3(json.as_bytes()))
            .input("execution_input_digest", live_digest.clone()),
    );
    emit_bd454(
        &LogLine {
            bead: "BD-454.09",
            journey: None,
            stage: "gate-record-stale".to_owned(),
            inputs: vec![
                ("stale_md".to_owned(), b3(stale_md.as_bytes())),
                ("stale_json".to_owned(), b3(stale_json.as_bytes())),
            ],
            outcome: "PENDING",
            refusal: None,
            budget: support::RULE_1_1,
            extra: vec![("stale_commit".to_owned(), json_str(stale_commit))],
            started,
        },
    );
}
