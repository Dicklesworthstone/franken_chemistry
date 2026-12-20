//! BD-559.07: E2e corpus census over a bead-owned MVC-0 item 1 fixture manifest (12 n-alkanes
//! C14–C25 across T_m, delta_H_f, rho(T), c_p(T), k(T)): rows with stated measurement uncertainty
//! carry a `MeasurementModel` and pass A6; rows with only multi-source spread are labelled
//! `BetweenSourceSpread`, allowed for screening/curation, and refuse `FCHEM-DATA-SPREAD-AS-UNCERTAINTY`
//! for A6 reference use. Emits one §56.0 JSON-lines object per row (`journey = null`,
//! `stage = "mvc0-alkanes-fixture"`) and verifies two-run determinism (D1 Q-7).

use fchem_packs::identity::{DependenceGroupId, PhysicalMeasurementEventId};
use fchem_packs::licence::LicenseTier;
use fchem_packs::manifest::{MvcManifest, MvcRow, TargetClass, TypedRoot, UncertaintyStatus};
use fchem_packs::pack::PackId;
use fchem_specimen::{
    CalibrationRegime, ComponentKind, EstimandId, IndependenceGroupId, LabId, MeasurementModel,
    MethodId, ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent,
    UncertaintySourceId,
};
use fchem_vv::gauntlet::spread::{
    BetweenSourceSpread, CODE_SPREAD_AS_UNCERTAINTY, UncertaintyConsumer, UncertaintyInput,
    UseLabel, evaluate_uncertainty_use, require_a6_measurement_uncertainty,
};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use std::time::Instant;

const ALKANES: [&str; 12] = [
    "c14", "c15", "c16", "c17", "c18", "c19", "c20", "c21", "c22", "c23", "c24", "c25",
];
const PROPS: [&str; 5] = ["tm_dsc_onset", "dhf_dsc", "rho_t", "cp_t", "k_t"];

fn build_fixture_manifest() -> (MvcManifest, String) {
    let mut m = MvcManifest::default();
    let pack = PackId::parse("fchem-material-mvc0-alkanes-fixture").expect("valid PackId");
    let seal = [0x59; 32];
    for (ai, alk) in ALKANES.iter().enumerate() {
        for prop in PROPS {
            // Fixture convention: T_m, delta_H_f, rho(T), c_p(T) have stated MeasurementModels;
            // k(T) on odd-carbon alkanes is a multi-source spread-only fixture row (explicitly marked fixture).
            let spread_only = *prop == "k_t" && (ai % 2 == 1);
            let row = MvcRow {
                pack_id: pack.clone(),
                claim_id: format!("fixture-{alk}-{prop}"),
                tier: LicenseTier::OpenRedistributable,
                typed_root: Some(TypedRoot::ReportedEvent {
                    event: format!("ev-{alk}-{prop}"),
                    occurrence: format!("occ-{alk}-{prop}-k1"),
                }),
                uncertainty: if spread_only {
                    UncertaintyStatus::Unstated
                } else {
                    UncertaintyStatus::Stated
                },
                event_id: Some(format!("ev-{alk}-{prop}")),
                target: TargetClass::IndependentEndpoint,
                seal_digest: seal,
            };
            m.push(row).expect("valid MVC row");
        }
    }
    let text = m.encode();
    let decoded = MvcManifest::decode(&text).expect("MVC manifest round-trip");
    assert_eq!(decoded, m);
    (m, text)
}

fn fixture_measurement_model(tag: &str) -> MeasurementModel {
    let comp = |kind, v, suffix: &str| {
        UncertaintyComponent::new(
            kind,
            SigmaSource::DirectStdDev {
                sigma: v,
                unit: "K".to_owned(),
                source_text: format!("fixture:{tag}:{suffix}"),
            },
            Some(10.0),
            UncertaintySourceId::new(format!("src:{tag}:{suffix}")).expect("src id"),
            TransferCondition::SameScopeOnly {
                source_text: "fixture-same-lab".to_owned(),
            },
        )
        .expect("component")
    };
    MeasurementModel::new(
        EstimandId::from_full_bytes([0x59; 32]),
        MethodId::new("method:mvc0-fixture").expect("method"),
        Some(LabId::new("lab:mvc0-fixture").expect("lab")),
        IndependenceGroupId::new(format!("indep:{tag}")).expect("indep"),
        vec![
            comp(ComponentKind::Repeatability, 0.30, "r"),
            comp(ComponentKind::Calibration, 0.40, "cal"),
            comp(ComponentKind::SpecimenHeterogeneity, 0.25, "spec"),
            comp(ComponentKind::SystematicCorrection, 0.15, "sys"),
        ],
        ReferenceScope::SameLab {
            lab: LabId::new("lab:mvc0-fixture").expect("lab"),
            instrument: "inst:mvc0-dsc".to_owned(),
            method: MethodId::new("method:mvc0-fixture").expect("method"),
        },
        3,
        CalibrationRegime::Controlled {
            source_text: "fixture-cal-2026".to_owned(),
        },
    )
    .expect("valid MeasurementModel")
}

fn run_census_pass(manifest: &MvcManifest, manifest_b3: &str) -> Vec<String> {
    let started = Instant::now();
    let mut lines = Vec::with_capacity(manifest.rows().len());
    let mut stated_count = 0usize;
    let mut spread_count = 0usize;

    for (idx, row) in manifest.rows().iter().enumerate() {
        let mut line = LogLine::check("BD-559.07", "mvc0-alkanes-fixture", started);
        line.inputs
            .push(("mvc0_fixture_manifest".into(), manifest_b3.to_owned()));
        line.extra
            .push(("claim_id".into(), json_str(&row.claim_id)));

        match row.uncertainty {
            UncertaintyStatus::Stated => {
                stated_count += 1;
                let mm = fixture_measurement_model(&row.claim_id);
                let admitted = require_a6_measurement_uncertainty(UncertaintyInput::MeasurementModel(&mm))
                    .expect("stated row MeasurementModel must pass A6");
                assert_eq!(admitted.components.len(), 4);
                line.outcome = "PASS";
                line.extra
                    .push(("uncertainty_label".into(), json_str("MeasurementModel")));
            }
            UncertaintyStatus::Unstated => {
                spread_count += 1;
                let mut eb1 = [0u8; 32];
                eb1[0] = idx as u8;
                eb1[1] = 1;
                let mut eb2 = [0u8; 32];
                eb2[0] = idx as u8;
                eb2[1] = 2;
                let spread = BetweenSourceSpread::new(
                    "k_t",
                    vec![
                        PhysicalMeasurementEventId::from_full_bytes(eb1),
                        PhysicalMeasurementEventId::from_full_bytes(eb2),
                    ],
                    vec!["fixture-grade-a".to_owned(), "fixture-grade-b".to_owned()],
                    vec!["transient-hot-wire".to_owned()],
                    vec!["liquid-298K".to_owned()],
                    vec![DependenceGroupId::from_full_bytes(eb1)],
                    0.140,
                    0.155,
                )
                .expect("valid BetweenSourceSpread");

                // Spread-only row is allowed as a labelled ScreeningPrior / CurationFlag...
                let prior = evaluate_uncertainty_use(
                    UncertaintyConsumer::ScreeningPrior,
                    UncertaintyInput::BetweenSourceSpread(&spread),
                )
                .expect("spread-only row allowed as screening prior");
                assert_eq!(prior.label, UseLabel::ScreeningPrior);

                // ...and MUST refuse FCHEM-DATA-SPREAD-AS-UNCERTAINTY when offered as A6 reference uncertainty.
                let err = require_a6_measurement_uncertainty(
                    UncertaintyInput::BetweenSourceSpread(&spread),
                )
                .expect_err("spread-only row must refuse A6 reference uncertainty");
                assert_eq!(err.code, Some(CODE_SPREAD_AS_UNCERTAINTY));

                line.outcome = "PASS";
                line.refusal = err.code.map(str::to_owned);
                line.extra
                    .push(("uncertainty_label".into(), json_str("BetweenSourceSpread")));
            }
        }
        let rendered = line.render().expect("valid §56.0 JSON-lines object");
        assert!(rendered.contains("\"bead\":\"BD-559.07\""));
        assert!(rendered.contains("\"journey\":null"));
        assert!(rendered.contains("\"stage\":\"mvc0-alkanes-fixture\""));
        assert!(rendered.contains("\"crate\":\"fchem-vv\""));
        lines.push(rendered);
    }

    assert_eq!(manifest.rows().len(), 60, "12 alkanes x 5 properties = 60 rows");
    assert_eq!(stated_count, 54);
    assert_eq!(spread_count, 6);
    lines
}

fn strip_volatile(line: &str) -> String {
    // Strip wall-clock/run-volatile fields (`ts`, `run`, `elapsed_ms`, `budget`) per D1 Q-7.
    let mut out = line.to_owned();
    for key in ["\"ts\":\"", "\"run\":\"", "\"elapsed_ms\":", "\"budget\":{"] {
        if let Some(pos) = out.find(key) {
            let after = &out[pos + key.len()..];
            let end_rel = if key.ends_with('"') {
                after.find('"').map(|i| i + 1)
            } else if key.ends_with('{') {
                after.find('}').map(|i| i + 1)
            } else {
                after.find([',', '}'])
            };
            if let Some(er) = end_rel {
                let end = pos + key.len() + er;
                out.replace_range(pos..end, &format!("{key}*"));
            }
        }
    }
    out
}

#[test]
fn bd_559_07_e2e_mvc0_item1_alkanes_labels_spread_only_and_is_two_run_deterministic() {
    let (manifest, text) = build_fixture_manifest();
    let manifest_b3 = b3(text.as_bytes());
    let run1 = run_census_pass(&manifest, &manifest_b3);
    let run2 = run_census_pass(&manifest, &manifest_b3);
    assert_eq!(run1.len(), run2.len());
    for (i, (a, b)) in run1.iter().zip(run2.iter()).enumerate() {
        assert_eq!(
            strip_volatile(a),
            strip_volatile(b),
            "row {i} differed between two deterministic runs"
        );
    }
}
