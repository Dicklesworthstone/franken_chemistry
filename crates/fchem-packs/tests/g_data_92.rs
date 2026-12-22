//! `BD-556.06`: `G-DATA-92` arms both ways (`FCHEM-DATA-EXTENSION-MISSING`, `Downgraded` view,
//! `L22` rights/covariance/protocol strip, compiled-bytes-only seal, and old-schema round trip).
//!
//! Every planted arm MUST fail (asserting `"planted defect not detected (CGR-06)"` if accepted);
//! every honest arm MUST pass. Zero tests are `#[ignore]`d (`CGR-06`).

mod support;

use fchem_packs::emit::{EmittedPack, Extension, emit as emit_pack, place};
use fchem_packs::licence::LicenseTier;
use fchem_packs::pack::compat::{CompatMatrix, PACK_COMPAT_FILE};
use fchem_packs::pack::composite::{
    ExtensionKind, downgrade_pack_dir, verify_composite_for_use,
};
use fchem_packs::pack::{COMPOSITE_FILE, CompositeManifest};
use fchem_packs::refusal::Rule;
use fchem_packs::seal::{Partition, SealedCorpus};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;
use support::{Line, b3, b3_of, emit, material, measured, request, scratch, workspace};

fn prony_composite_pack(id: &str, cov_val: u64) -> EmittedPack {
    let m = material(
        id,
        &format!("G-DATA-92 Prony fixture {id}"),
        "CC-BY-4.0",
        &[support::Scalar::new("storage_modulus", "5500000", "Pa")],
    );
    let mut req = request(id, m, measured(9), LicenseTier::OpenRedistributable);
    req.extensions.push(Extension {
        name: "uncertainty_ext".to_owned(),
        schema: "fchem.uncertainty-ext.v1".to_owned(),
        bytes: format!(
            "fchem.uncertainty-ext.v1\ncovariance\te_inf\te_1\t{cov_val}\nmarginal\te_1\t100000\n"
        )
        .into_bytes(),
    });
    req.extensions.push(Extension {
        name: "protocol_ext".to_owned(),
        schema: "fchem.protocol-ext.v1".to_owned(),
        bytes: b"fchem.protocol-ext.v1\nprotocol_id\tPROT-DMA-01\nextraction_convention\tharmonic\ninstrument_axis\t1Hz\n".to_vec(),
    });
    emit_pack(&req).expect("G-DATA-92 composite emits")
}

/// Evaluate a candidate strip consumer under G-DATA-92 Arm 1 (covariance, protocol, or rights / L22).
/// Returns `Ok(())` iff the consumer obeys INV-DATA-92 (refuses FCHEM-DATA-EXTENSION-MISSING on the
/// stripped use, produces a `Downgraded` view, and withdraws every permission backed by the stripped
/// extension); returns `Err` when a planted permission-keeping consumer retains withdrawn authority.
fn evaluate_g_data_92_strip_consumer(
    pack_dir: &Path,
    stripped: ExtensionKind,
    keep_original_permissions_planted: bool,
) -> Result<(), String> {
    let original_grants = [
        "SeedPrior",
        "RankGrant",
        "ContrastGrant",
        "JointUncertaintyConsumer",
        "AnchoredDelta",
        "ProtocolBoundThresholdGrant",
        "ChemdbPlacement",
        "RedistributeDerived",
        "RightsBackedUse",
    ];
    let view = downgrade_pack_dir(pack_dir, &[stripped.part_name()], None)
        .map_err(|e| format!("downgrade failed: {e}"))?;
    let after_grants: Vec<String> = if keep_original_permissions_planted {
        original_grants.iter().map(|s| (*s).to_owned()).collect()
    } else {
        view.restrict_permissions(&original_grants)
    };
    let after_set: BTreeSet<&str> = after_grants.iter().map(String::as_str).collect();
    for &withdrawn in stripped.withdrawn_permissions() {
        if after_set.contains(withdrawn) {
            return Err(format!(
                "L22 / INV-DATA-92 violation: consumer stripped {} yet retained withdrawn permission `{withdrawn}`",
                stripped.part_name()
            ));
        }
    }
    if view.marker != "Downgraded" {
        return Err("missing Downgraded view marker".to_owned());
    }
    let u = stripped.supported_uses()[0];
    match view.check_use(u) {
        Err(r) if r.rule == Rule::ExtensionMissing && r.code() == Some("FCHEM-DATA-EXTENSION-MISSING") => Ok(()),
        other => Err(format!(
            "expected FCHEM-DATA-EXTENSION-MISSING on stripped use {}, got {other:?}",
            u.as_str()
        )),
    }
}

#[test]
fn g_data_92_arm1_strip_extension_planted_permission_keeping_fails() {
    let started = Instant::now();
    let pack = prony_composite_pack("fchem-gdata92-strip-planted", 123);
    let dir = scratch("gdata92-arm1-planted");
    for (name, bytes) in &pack.files {
        std::fs::write(dir.join(name), bytes).expect("write");
    }

    // Run strip arm on covariance, protocol (§32.10), AND rights (§7.5 L22).
    for ext in [ExtensionKind::Uncertainty, ExtensionKind::Protocol, ExtensionKind::Rights] {
        let verdict = evaluate_g_data_92_strip_consumer(&dir, ext, true);
        assert!(
            verdict.is_err(),
            "planted defect not detected (CGR-06): permission-keeping strip of {} passed",
            ext.part_name()
        );
    }

    let line = Line::check("BD-556.06", "g-data-92/strip-planted", started)
        .input("composite", b3(&pack.files[COMPOSITE_FILE]))
        .extra("arms", "3".to_owned())
        .render();
    emit("bd556_06_arm1_planted.jsonl", &[line]);
}

#[test]
fn g_data_92_arm1_strip_extension_honest_refuses_and_downgrades() {
    let started = Instant::now();
    let pack = prony_composite_pack("fchem-gdata92-strip-honest", 123);
    let dir = scratch("gdata92-arm1-honest");
    for (name, bytes) in &pack.files {
        std::fs::write(dir.join(name), bytes).expect("write");
    }

    for ext in [ExtensionKind::Uncertainty, ExtensionKind::Protocol, ExtensionKind::Rights] {
        evaluate_g_data_92_strip_consumer(&dir, ext, false)
            .unwrap_or_else(|e| panic!("honest strip arm for {} failed: {e}", ext.part_name()));

        // Also confirm raw stripped pack directory on disk refuses FCHEM-DATA-EXTENSION-MISSING.
        let manifest = CompositeManifest::parse(
            std::str::from_utf8(&pack.files[COMPOSITE_FILE]).unwrap(),
        )
        .unwrap();
        let file = &manifest.part(ext.part_name()).unwrap().file;
        let stripped_dir = scratch(&format!("gdata92-arm1-disk-{}", ext.part_name()));
        for (name, bytes) in &pack.files {
            if name != file {
                std::fs::write(stripped_dir.join(name), bytes).expect("write");
            }
        }
        let err = verify_composite_for_use(&stripped_dir, ext.supported_uses()[0])
            .expect_err("stripped pack on disk must refuse FCHEM-DATA-EXTENSION-MISSING");
        assert_eq!(err.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));
    }

    let line = Line::check("BD-556.06", "g-data-92/strip-honest", started)
        .input("composite", b3(&pack.files[COMPOSITE_FILE]))
        .render();
    emit("bd556_06_arm1_honest.jsonl", &[line]);
}

#[test]
fn g_data_92_arm2_covariance_only_change_planted_compiled_only_seal_fails() {
    let started = Instant::now();
    let before = prony_composite_pack("fchem-gdata92-cov-planted", 100);
    let after = prony_composite_pack("fchem-gdata92-cov-planted", 999);

    // Planted seal: hashes only compiled `pack.bin` bytes, ignoring `uncertainty_ext`.
    let planted_seal_before = *fs_blake3::hash_bytes(&before.files["pack.bin"]).as_bytes();
    let planted_seal_after = *fs_blake3::hash_bytes(&after.files["pack.bin"]).as_bytes();
    let gate_pass = planted_seal_before != planted_seal_after;
    assert!(
        !gate_pass,
        "planted defect not detected (CGR-06): compiled-bytes-only seal changed despite identical pack.bin"
    );

    let line = Line::check("BD-556.06", "g-data-92/cov-only-planted", started)
        .input("before", b3(&before.files[COMPOSITE_FILE]))
        .input("after", b3(&after.files[COMPOSITE_FILE]))
        .render();
    emit("bd556_06_arm2_planted.jsonl", &[line]);
}

#[test]
fn g_data_92_arm2_covariance_only_change_honest_moves_composite_and_seal() {
    let started = Instant::now();
    let before = prony_composite_pack("fchem-gdata92-cov-honest", 100);
    let after = prony_composite_pack("fchem-gdata92-cov-honest", 999);
    assert_eq!(before.files["pack.bin"], after.files["pack.bin"]);

    let dir_a = scratch("gdata92-arm2-a").join("data/chemdb");
    let dir_b = scratch("gdata92-arm2-b").join("data/chemdb");
    place(&before, &dir_a).expect("place a");
    place(&after, &dir_b).expect("place b");

    let sa = SealedCorpus::scan(&dir_a, Partition::Root).expect("scan a");
    let sb = SealedCorpus::scan(&dir_b, Partition::Root).expect("scan b");
    assert_eq!(
        sa.packs[&before.pack_id].entry.content_hash,
        sb.packs[&after.pack_id].entry.content_hash
    );
    assert_ne!(
        sa.packs[&before.pack_id].entry.composite_digest,
        sb.packs[&after.pack_id].entry.composite_digest
    );
    assert_ne!(sa.digest, sb.digest);

    let line = Line::check("BD-556.06", "g-data-92/cov-only-honest", started)
        .input("seal_before", b3_of(&sa.digest))
        .input("seal_after", b3_of(&sb.digest))
        .render();
    emit("bd556_06_arm2_honest.jsonl", &[line]);
}

#[test]
fn g_data_92_arm3_old_schema_round_trip_honest_full_loss_report() {
    let started = Instant::now();
    let matrix = CompatMatrix::load(&workspace().join(PACK_COMPAT_FILE))
        .expect("load registries/pack-compat.toml");
    let pack = prony_composite_pack("fchem-gdata92-oldschema", 512);
    let orig_comp = &pack.files[COMPOSITE_FILE];
    let comp_digest = *fs_blake3::hash_bytes(orig_comp).as_bytes();

    // Downgrade composite manifest through oldest supported schema (`fchem.composite-manifest.v0-legacy`).
    let outcome = matrix
        .migrate(
            &pack.pack_id,
            comp_digest,
            "fchem.composite-manifest.v1",
            "fchem.composite-manifest.v0-legacy",
            orig_comp,
        )
        .expect("lossy downgrade to oldest schema succeeds with LossReport");
    let report = outcome
        .loss_report()
        .expect("oldest-schema downgrade MUST carry a full LossReport");
    assert_eq!(
        report.target_schema.as_deref(),
        Some("fchem.composite-manifest.v0-legacy")
    );
    let dropped = &report.dropped[0];
    for field in ["uncertainty_ext", "protocol_ext", "provenance_ext", "rights_ext"] {
        assert!(
            dropped.dropped_fields.iter().any(|f| f == field),
            "LossReport missing dropped field `{field}`"
        );
    }
    for perm in ["ContrastGrant", "JointUncertaintyConsumer", "AnchoredDelta", "RedistributeDerived"] {
        assert!(
            dropped.withdrawn_permissions.iter().any(|p| p == perm),
            "LossReport missing withdrawn permission `{perm}`"
        );
    }

    // Reverse from lossy legacy schema back to v1 MUST refuse (never reconstruct dropped semantics).
    let rev = matrix.migrate(
        &pack.pack_id,
        comp_digest,
        "fchem.composite-manifest.v0-legacy",
        "fchem.composite-manifest.v1",
        outcome.bytes(),
    );
    assert_eq!(rev.unwrap_err().rule, Rule::ExtensionMissing);

    let line = Line::check("BD-556.06", "g-data-92/old-schema-round-trip", started)
        .input("compat_matrix", b3_of(&matrix.digest))
        .input("composite", b3_of(&comp_digest))
        .render();
    emit("bd556_06_arm3_honest.jsonl", &[line]);
}

#[test]
fn g_data_92_meta_test_all_arms_registered_and_unignored() {
    let contract = std::fs::read_to_string(workspace().join("crates/fchem-packs/CONTRACT.md"))
        .expect("read CONTRACT.md");
    let this_file = std::fs::read_to_string(workspace().join("crates/fchem-packs/tests/g_data_92.rs"))
        .expect("read g_data_92.rs");
    for (row, tests) in [
        (
            "| G-DATA-92 strip extension (BD-556.06) |",
            vec![
                "g_data_92_arm1_strip_extension_planted_permission_keeping_fails",
                "g_data_92_arm1_strip_extension_honest_refuses_and_downgrades",
            ],
        ),
        (
            "| G-DATA-92 covariance-only change (BD-556.06) |",
            vec![
                "g_data_92_arm2_covariance_only_change_planted_compiled_only_seal_fails",
                "g_data_92_arm2_covariance_only_change_honest_moves_composite_and_seal",
            ],
        ),
        (
            "| G-DATA-92 old-schema round trip (BD-556.06) |",
            vec!["g_data_92_arm3_old_schema_round_trip_honest_full_loss_report"],
        ),
    ] {
        assert!(contract.contains(row), "CONTRACT.md missing `{row}`");
        for tname in tests {
            assert!(
                contract.contains(&format!("tests/g_data_92.rs::{tname}")),
                "CONTRACT.md missing test `{tname}`"
            );
            assert!(
                this_file.contains(&format!("fn {tname}(")),
                "tests/g_data_92.rs missing listed test fn `{tname}` (§48.2)"
            );
        }
    }
    assert!(
        !this_file
            .lines()
            .any(|l| l.trim_start().starts_with("#[ignore")),
        "CGR-06: no G-DATA-92 test may be ignored"
    );
}
