//! `BD-556.07`: E2e emit, strip (`fchem-pack downgrade`), and re-read a Prony `constitutive-v1`
//! card with covariance (`uncertainty_ext`), verifying `Downgraded`, `LossReport`, refusal
//! `FCHEM-DATA-EXTENSION-MISSING` on covariance-needing uses, and deterministic JSON-lines replay.

mod support;

use fchem_claim::origin::{ClaimOrigin, ModelSource};
use fchem_claim::refs::{CalibrationSplitRef, RunReceiptRef, RungId};
use fchem_packs::emit::Extension;
use fchem_packs::emit::agnostic::{AgnosticEmitRequest, FamilyPayload, emit_agnostic};
use fchem_packs::emit::constitutive::{
    ConstitutivePackSpec, ModelAxisSpec, ModelCardSpec, ModelParamSpec, ParameterScale,
};
use fchem_packs::emit::material_tsv::PackHeader;
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{
    ChainRoot, ClaimSelector, ProvenanceChain, ProvenanceExt, ProvenanceStep, RootKind, StepKind,
};
use fchem_packs::pack::composite::{PackUse, downgrade_pack_dir, verify_composite_for_use};
use fchem_packs::pack::{COMPOSITE_FILE, PackId, PackKind, PackRole, RightsExt};
use fchem_packs::refusal::Rule;
use fchem_packs::rights::types::RightsRecordId;
use fs_blake3::hash_bytes;
use fs_matdb::InitialStatePolicy;
use fs_qty::Dims;
use std::time::Instant;
use support::{Line, b3, b3_of, emit, fchem_pack, json_str, scratch};

fn emit_prony_with_covariance(pack_id: &str) -> fchem_packs::emit::agnostic::AgnosticEmittedPack {
    let pid = PackId::parse(pack_id).expect("valid pack id");
    let spec = ConstitutivePackSpec {
        header: PackHeader {
            pack_id: pack_id.to_owned(),
            citation: format!("BD-556.07 Prony fixture {pack_id}"),
            licence: "CC-BY-4.0".to_owned(),
            redistribution_terms: "CC-BY-4.0".to_owned(),
        },
        models: vec![ModelCardSpec {
            id: "prony-dma-coating-fixture".to_owned(),
            law_id: "prony-viscoelastic-gf01".to_owned(),
            law_version: 1,
            state_schema_version: 0,
            initial_state: InitialStatePolicy::ZeroInternalState,
            parameters: vec![
                ModelParamSpec {
                    name: "e_inf".to_owned(),
                    value: 1.0e6,
                    unit: "Pa".to_owned(),
                    dims: Dims([-1, 1, -2, 0, 0, 0]),
                    scale: ParameterScale::Linear,
                },
                ModelParamSpec {
                    name: "e_1".to_owned(),
                    value: 9.0e6,
                    unit: "Pa".to_owned(),
                    dims: Dims([-1, 1, -2, 0, 0, 0]),
                    scale: ParameterScale::Linear,
                },
            ],
            axes: vec![ModelAxisSpec {
                axis: "temperature".to_owned(),
                lo: 280.0,
                hi: 340.0,
                unit: "K".to_owned(),
                dims: Dims([0, 0, 0, 1, 0, 0]),
            }],
            licence: "CC-BY-4.0".to_owned(),
        }],
    };
    let h = hash_bytes(pack_id.as_bytes()).0;
    let origin = ClaimOrigin::Calibrated {
        by: ModelSource::Rung(RungId::from_full_bytes(h)),
        run: RunReceiptRef::from_full_bytes(hash_bytes(&h).0),
        calibration_set: CalibrationSplitRef::from_full_bytes(hash_bytes(&[h[0]; 32]).0),
    };
    let fit = hash_bytes(b"bd556-07-prov").0;
    let provenance = ProvenanceExt {
        chains: vec![ProvenanceChain {
            claims: ClaimSelector::Every,
            root: Some(ChainRoot {
                kind: RootKind::LabAcquisition,
                record: hash_bytes(b"bd556-07-raw").0,
            }),
            root_label: "fixture DMA trace".to_owned(),
            steps: vec![ProvenanceStep {
                kind: StepKind::FitReceipt,
                record: fit,
                label: "fixture Prony fit".to_owned(),
            }],
        }],
    };
    let req = AgnosticEmitRequest {
        pack_id: pid,
        family: PackKind::ConstitutiveV1,
        payload: FamilyPayload::Constitutive(spec),
        licence: RightsExt {
            tier: LicenseTier::OpenRedistributable,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin,
        role: PackRole::CalibratedModel,
        consumer: "fchem-protocol".to_owned(),
        rights_id: RightsRecordId::parse(b3(b"bd556-07-rights")).unwrap(),
        provenance: vec![fit],
        supersedes: None,
        extensions: vec![
            Extension {
                name: "provenance_ext".to_owned(),
                schema: ProvenanceExt::SCHEMA.to_owned(),
                bytes: provenance.encode().into_bytes(),
            },
            Extension {
                name: "uncertainty_ext".to_owned(),
                schema: "fchem.uncertainty-ext.v1".to_owned(),
                bytes: b"fchem.uncertainty-ext.v1\ncovariance\te_inf\te_1\t-12500.0\nmarginal\te_inf\t25000.0\nmarginal\te_1\t90000.0\n".to_vec(),
            },
            Extension {
                name: "protocol_ext".to_owned(),
                schema: "fchem.protocol-ext.v1".to_owned(),
                bytes: b"fchem.protocol-ext.v1\nprotocol_id\tPROT-DMA-01\nextraction_convention\tharmonic\ninstrument_axis\t1Hz\n".to_vec(),
            },
        ],
        required_axes: vec!["temperature".to_owned()],
        present_axes: vec!["temperature".to_owned()],
        input_selection: None,
        mandatory_extensions_upstream_homed: false,
    };
    emit_agnostic(&req).expect("Prony card with covariance emits via BD-127.03")
}

fn run_prony_strip_once(tag: &str) -> (String, Vec<(String, String)>) {
    let started = Instant::now();
    let emitted = emit_prony_with_covariance("fchem-prony-bd556-e2e");
    let pack_dir = scratch(&format!("bd556-07-pack-{tag}"));
    for (name, bytes) in &emitted.files {
        std::fs::write(pack_dir.join(name), bytes).expect("write emitted file");
    }

    // Step 1: full composite verifies before strip.
    let full = verify_composite_for_use(&pack_dir, PackUse::JointUncertaintyContrast)
        .expect("full Prony card verifies with uncertainty_ext");
    let grants_before = ["SeedPrior", "RankGrant", "ContrastGrant", "JointUncertaintyConsumer"];

    // Step 2: run real `fchem-pack downgrade --strip uncertainty_ext --out <out_dir> <pack_dir>`.
    let out_dir = scratch(&format!("bd556-07-out-{tag}"));
    let (code, stdout, stderr) = fchem_pack(&[
        "downgrade",
        "--strip",
        "uncertainty_ext",
        "--out",
        out_dir.to_str().unwrap(),
        pack_dir.to_str().unwrap(),
    ]);
    assert_eq!(code, Some(0), "fchem-pack downgrade failed: {stderr}");
    assert!(stdout.contains("marker\tDowngraded\n"), "{stdout}");
    assert!(stdout.contains("stripped_extensions\tuncertainty_ext\n"), "{stdout}");
    assert!(stdout.contains("ContrastGrant"), "{stdout}");
    assert!(stdout.contains("JointUncertaintyConsumer"), "{stdout}");
    assert!(stdout.contains("marginal half-widths retained"), "{stdout}");
    let written_report = std::fs::read_to_string(out_dir.join("LOSS_REPORT")).expect("LOSS_REPORT");
    assert_eq!(written_report, stdout);

    // Step 3: downgraded view withdraws ContrastGrant & JointUncertaintyConsumer, refuses covariance use.
    let view = downgrade_pack_dir(&pack_dir, &["uncertainty_ext"], None).expect("downgrade view");
    assert_eq!(view.marker, "Downgraded");
    let grants_after = view.restrict_permissions(&grants_before);
    assert_eq!(grants_after, vec!["SeedPrior".to_owned(), "RankGrant".to_owned()]);
    let view_refusal = view
        .check_use(PackUse::JointUncertaintyContrast)
        .expect_err("covariance use on downgraded view must refuse");
    assert_eq!(view_refusal.rule, Rule::ExtensionMissing);
    assert_eq!(view_refusal.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));

    // Step 4: re-reading a directory stripped of uncertainty_ext.bin refuses FCHEM-DATA-EXTENSION-MISSING.
    let stripped_dir = scratch(&format!("bd556-07-stripped-{tag}"));
    for (name, bytes) in &emitted.files {
        if name != "uncertainty_ext.bin" {
            std::fs::write(stripped_dir.join(name), bytes).expect("write stripped");
        }
    }
    let reread_refusal = verify_composite_for_use(&stripped_dir, PackUse::JointUncertaintyContrast)
        .expect_err("re-reading stripped Prony card must refuse FCHEM-DATA-EXTENSION-MISSING");
    assert_eq!(reread_refusal.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));

    let comp_b3 = b3_of(&full.composite_digest);
    let report_b3 = b3(written_report.as_bytes());
    let l1 = Line::check("BD-556.07", "prony-covariance-card/emit", started)
        .input("composite", comp_b3.clone())
        .input("manifest_file", b3(&emitted.files[COMPOSITE_FILE]))
        .extra("grants_before", json_str(&grants_before.join(",")))
        .render();
    let l2 = Line::check("BD-556.07", "prony-covariance-card/downgrade", started)
        .input("composite", comp_b3.clone())
        .input("loss_report", report_b3.clone())
        .extra("view_marker", json_str(view.marker))
        .extra("grants_before", json_str(&grants_before.join(",")))
        .extra("grants_after", json_str(&grants_after.join(",")))
        .render();
    let l3 = Line::check("BD-556.07", "prony-covariance-card/reread-stripped", started)
        .input("composite", comp_b3.clone())
        .input("loss_report", report_b3)
        .refused(&reread_refusal)
        .extra("grants_after", json_str(&grants_after.join(",")))
        .render();

    emit("bd556_07_e2e_prony_strip.jsonl", &[l1.clone(), l2.clone(), l3.clone()]);

    // Extract deterministic signature (everything except ts, run, elapsed_ms, budget).
    let strip_volatile = |line: &str| -> String {
        let mut out = String::new();
        for part in line.split(',') {
            if part.contains("\"ts\":")
                || part.contains("\"run\":")
                || part.contains("\"elapsed_ms\":")
                || part.contains("\"budget\":")
                || part.contains("\"rss_mib\":")
                || part.contains("\"cores\":")
            {
                continue;
            }
            out.push_str(part);
            out.push(',');
        }
        out
    };
    (
        stdout,
        vec![
            ("emit".to_owned(), strip_volatile(&l1)),
            ("downgrade".to_owned(), strip_volatile(&l2)),
            ("reread".to_owned(), strip_volatile(&l3)),
        ],
    )
}

#[test]
fn e2e_prony_strip_emit_downgrade_reread_and_deterministic_replay() {
    let (out_a, sig_a) = run_prony_strip_once("run-a");
    let (out_b, sig_b) = run_prony_strip_once("run-b");
    assert_eq!(out_a, out_b, "CLI downgrade output must be byte-identical across runs");
    assert_eq!(
        sig_a, sig_b,
        "BD-556.07 replay must produce identical JSON-lines apart from ts, run, elapsed_ms and budget"
    );
}
