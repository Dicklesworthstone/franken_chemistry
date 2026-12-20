//! BD-453.06 E2e `J0-touch`/identity (`J-A-01`, stage `identity`):
//! Reads the real GF-02a synthetic PCM DSC card (`data/journeys/j-a-01-touch/cards/synthetic-gf-02a-pcm.toml`),
//! attaches its target-scoped `MeasurementModel`, evaluates its OPEN-ID-04 same-lab scope decision, and emits
//! one §56.0 JSON-lines object per component plus one for the scope decision (deterministic across two runs
//! modulo `ts`, `run`, `elapsed_ms`, and `budget`).

use std::path::Path;
use std::time::Instant;

use fchem_registry::estimand::EstimandId;
use fchem_specimen::measurement::{
    CalibrationRegime, ComponentKind, IndependenceGroupId, LabId, MeasurementModel, MethodId,
    ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent, UncertaintySourceId,
};
use fchem_specimen::scope::{
    ClaimScope, EvidenceRungTarget, ScopeDecision, evaluate_reference_scope,
};

const GIT_REV: &str = "51ae946101886eb39008aee1fd6ae2a7cb1530b3";

fn gf02a_card_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/journeys/j-a-01-touch/cards/synthetic-gf-02a-pcm.toml")
}

fn run_j0_touch_identity_once(run_id: &str) -> Vec<(String, String)> {
    let t0 = Instant::now();
    let card_path = gf02a_card_path();
    let card_bytes = std::fs::read(&card_path)
        .unwrap_or_else(|e| panic!("failed to read GF-02a card at {}: {e}", card_path.display()));
    let card_text = std::str::from_utf8(&card_bytes).expect("UTF-8 GF-02a card");
    assert!(
        card_text.contains("id = \"synthetic-gf-02a-pcm\"")
            && card_text.contains("property = \"latent_heat\"")
            && card_text.contains("value = \"200\""),
        "unexpected GF-02a card contents:\n{card_text}"
    );
    let card_b3 = format!("b3:{}", fs_blake3::hash_bytes(&card_bytes).to_hex());

    // Build OPEN-ID-04 same-lab MeasurementModel for the GF-02a DSC latent_heat row (200 kJ/kg, rel_half_width 1/20 = 10 kJ/kg).
    let lab = LabId::new("lab-j0-touch-synthetic").expect("lab");
    let method = MethodId::new("latent_heat_fusion::ISO_11357-3").expect("method");
    let same = TransferCondition::SameScopeOnly {
        source_text: "OPEN-ID-04 same-lab DSC scope for GF-02a card".to_owned(),
    };
    let components = vec![
        UncertaintyComponent::new(
            ComponentKind::Repeatability,
            SigmaSource::DirectStdDev {
                sigma: 3.0,
                unit: "kJ/kg".to_owned(),
                source_text: "GF-02a DSC repeatability component".to_owned(),
            },
            Some(9.0),
            UncertaintySourceId::new("gf02a.dsc.repeatability").expect("src"),
            same.clone(),
        )
        .expect("rep"),
        UncertaintyComponent::new(
            ComponentKind::Calibration,
            SigmaSource::DirectStdDev {
                sigma: 2.0,
                unit: "kJ/kg".to_owned(),
                source_text: "GF-02a indium enthalpy calibration".to_owned(),
            },
            Some(6.0),
            UncertaintySourceId::new("gf02a.dsc.calibration").expect("src"),
            same.clone(),
        )
        .expect("cal"),
        UncertaintyComponent::new(
            ComponentKind::SpecimenHeterogeneity,
            SigmaSource::DirectStdDev {
                sigma: 4.0,
                unit: "kJ/kg".to_owned(),
                source_text: "GF-02a capsule loading heterogeneity".to_owned(),
            },
            Some(8.0),
            UncertaintySourceId::new("gf02a.dsc.specimen_heterogeneity").expect("src"),
            same.clone(),
        )
        .expect("het"),
        UncertaintyComponent::new(
            ComponentKind::SystematicCorrection,
            SigmaSource::BoundedHalfWidth {
                half_width: 1.5,
                unit: "kJ/kg".to_owned(),
                source_text: "GF-02a baseline integration systematic bound".to_owned(),
            },
            None,
            UncertaintySourceId::new("gf02a.dsc.systematic_correction").expect("src"),
            same,
        )
        .expect("sys"),
    ];

    let model = MeasurementModel::new(
        EstimandId::from_full_bytes(fs_blake3::hash_bytes(b"gf-02a:latent_heat_fusion").0),
        method.clone(),
        Some(lab.clone()),
        IndependenceGroupId::new("ig-gf-02a-dsc").expect("ig"),
        components,
        ReferenceScope::SameLab {
            lab: lab.clone(),
            instrument: "dsc-gf02a-01".to_owned(),
            method: method.clone(),
        },
        3,
        CalibrationRegime::Controlled {
            source_text: "Indium certified reference enthalpy calibration".to_owned(),
        },
    )
    .expect("GF-02a MeasurementModel");

    let claim = ClaimScope::SameLab {
        lab,
        instrument: "dsc-gf02a-01".to_owned(),
        method,
    };
    let decision = evaluate_reference_scope(&model, &claim, EvidenceRungTarget::ErV, None)
        .unwrap_or_else(|e| {
            panic!("GF-02a same-lab scope decision failed for model={model:?}: {e}")
        });
    let compiled = match &decision {
        ScopeDecision::Admitted { compiled, .. } => *compiled,
        other => panic!("expected Admitted for complete GF-02a same-lab DSC model, got {other:?}"),
    };

    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let mut rows = Vec::with_capacity(model.components.len() + 1);

    // One §56.0 JSON-lines object per component (`journey = "J-A-01"`, `stage = "identity"`, `outcome = "Evaluated"`).
    for comp in &model.components {
        let stable_payload = format!(
            "\"bead\":\"BD-453.06\",\"journey\":\"J-A-01\",\"stage\":\"identity\",\
             \"crate\":\"fchem-specimen\",\"git_rev\":\"{GIT_REV}\",\
             \"inputs\":{{\"gf02a_card\":\"{card_b3}\"}},\
             \"outcome\":\"Evaluated\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\
             \"entry\":\"component\",\"component_kind\":\"{:?}\",\"source_id\":\"{}\",\
             \"effective_sigma\":{:.6}",
            comp.kind,
            comp.source.as_str(),
            comp.value.effective_sigma().unwrap_or(0.0),
        );
        let full_line = format!(
            "{{\"ts\":\"2026-12-20T02:20:00Z\",\"run\":\"{run_id}\",{stable_payload},\
             \"budget\":{{\"wall_s\":{:.3},\"rss_mib\":32,\"cores\":1}},\"elapsed_ms\":{elapsed_ms}}}",
            (elapsed_ms as f64) / 1000.0
        );
        rows.push((stable_payload, full_line));
    }

    // One §56.0 JSON-lines object for the scope decision.
    let scope_stable = format!(
        "\"bead\":\"BD-453.06\",\"journey\":\"J-A-01\",\"stage\":\"identity\",\
         \"crate\":\"fchem-specimen\",\"git_rev\":\"{GIT_REV}\",\
         \"inputs\":{{\"gf02a_card\":\"{card_b3}\"}},\
         \"outcome\":\"Evaluated\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\
         \"entry\":\"scope_decision\",\"scope\":\"SameLab\",\"admitted\":true,\
         \"compiled_sd_kj_per_kg\":{:.6}",
        compiled.sd
    );
    let scope_full = format!(
        "{{\"ts\":\"2026-12-20T02:20:00Z\",\"run\":\"{run_id}\",{scope_stable},\
         \"budget\":{{\"wall_s\":{:.3},\"rss_mib\":32,\"cores\":1}},\"elapsed_ms\":{elapsed_ms}}}",
        (elapsed_ms as f64) / 1000.0
    );
    rows.push((scope_stable, scope_full));

    rows
}

#[test]
fn bd_453_06_e2e_j0_touch_identity_logs_gf02a_components_and_scope_deterministically() {
    let run_a = run_j0_touch_identity_once("bd-453-06-run-a");
    let run_b = run_j0_touch_identity_once("bd-453-06-run-b");

    // 4 components + 1 scope decision = 5 JSON lines.
    assert_eq!(run_a.len(), 5);
    assert_eq!(run_b.len(), 5);

    // Lead ruling D1 Q-7: two runs at one revision produce byte-identical stable fields
    // (apart from ts, run, elapsed_ms, budget).
    for (idx, ((stable_a, full_a), (stable_b, _))) in run_a.iter().zip(run_b.iter()).enumerate() {
        assert_eq!(
            stable_a, stable_b,
            "run A vs run B drifted at line {idx}:\nA={stable_a}\nB={stable_b}"
        );
        assert!(full_a.contains("\"bead\":\"BD-453.06\""));
        assert!(full_a.contains("\"journey\":\"J-A-01\""));
        assert!(full_a.contains("\"stage\":\"identity\""));
        assert!(full_a.contains("\"crate\":\"fchem-specimen\""));
        assert!(full_a.contains("\"outcome\":\"Evaluated\""));
    }

    if let Ok(path) = std::env::var("FCHEM_BD_453_06_LOG") {
        let joined: String = run_a
            .iter()
            .map(|(_, line)| format!("{line}\n"))
            .collect();
        std::fs::write(path, joined).expect("write BD-453.06 log");
    }
}
