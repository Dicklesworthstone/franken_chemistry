//! Cross-crate `BD-453.03` metamorphic check bridging `fchem_specimen::MeasurementModel` into
//! `BD-452.02`'s `fchem_claim::budget::compile_budget` compiler:
//! Permuting `MeasurementModel.components` or bijectively renaming `UncertaintySourceId`s leaves BOTH
//! `fchem_claim::budget::compile_budget` (bit-exact) AND `fchem_specimen::evaluate_reference_scope`
//! invariant across 256 seeded random models (`§56.0 rule 3`).

mod support;

use std::collections::BTreeMap;

use fchem_claim::budget::{
    BudgetUnit, SensitivityRef, SourceContribution, SourceGraph, SourceNode, SourceScope,
    UncertaintyKind, UncertaintySourceId as ClaimSourceId, compile_budget,
};
use fchem_specimen::measurement::{
    CalibrationRegime, ComponentKind, IndependenceGroupId, LabId, MeasurementModel, MethodId,
    ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent,
    UncertaintySourceId as SpecimenSourceId,
};
use fchem_specimen::scope::{ClaimScope, EvidenceRungTarget, evaluate_reference_scope};
use fchem_specimen::EstimandId;
use support::{Rng, case_seed, master_seed};

const SEED: u64 = 0xBD45_3003_0452_2026;
const CASES: u64 = 256;

fn compile_model_in_bd452(model: &MeasurementModel) -> f64 {
    let k = BudgetUnit::parse("K").expect("K unit");
    let mut graph = SourceGraph::new();
    let mut contribs = Vec::with_capacity(model.components.len());
    let n = f64::from(model.n_replicates);

    for comp in &model.components {
        let cid = ClaimSourceId::new(comp.source.as_str()).expect("claim source id");
        let sigma = comp.value.effective_sigma().expect("stated sigma");
        let scope = match comp.kind {
            ComponentKind::Calibration
            | ComponentKind::SystematicCorrection
            | ComponentKind::SharedEffect => SourceScope::Calibration,
            _ => SourceScope::MeasurementNoise,
        };
        let sens = match comp.kind {
            ComponentKind::Repeatability | ComponentKind::SpecimenHeterogeneity => 1.0 / n.sqrt(),
            _ => 1.0,
        };
        graph
            .add_source(
                SourceNode::stated(
                    cid.clone(),
                    scope,
                    UncertaintyKind::StandardUncertainty,
                    k.clone(),
                    sigma,
                )
                .expect("source node"),
            )
            .expect("add source");
        contribs.push(SourceContribution::new(
            cid,
            SensitivityRef::new(sens, k.clone(), k.clone()).expect("sens"),
            UncertaintyKind::StandardUncertainty,
        ));
    }

    compile_budget(&graph, &contribs, &k)
        .expect("BD-452.02 compile_budget succeeds")
        .standard_sd()
        .expect("compiled standard_sd")
}

#[test]
fn bd_453_03_cross_crate_metamorphic_bd452_compiler_and_scope_invariant_under_permute_rename() {
    let seed = master_seed(SEED);
    let lab = LabId::new("lab-ref-1").expect("lab");
    let method = MethodId::new("dma::ASTM_D7028-07").expect("method");
    let claim = ClaimScope::SameLab {
        lab: lab.clone(),
        instrument: "dma-q800".to_owned(),
        method: method.clone(),
    };

    for case_idx in 0..CASES {
        let cseed = case_seed(seed, case_idx);
        let mut rng = Rng::new(cseed);

        let mut comps = Vec::new();
        let mut renaming = BTreeMap::new();
        for (i, &kind) in ComponentKind::ALL.iter().enumerate() {
            // Always include the 4 same-lab kinds so both scope admission and compile_budget run; randomly include optional kinds.
            let include = i != 1 && i != 5 || rng.below(2) == 1;
            if !include {
                continue;
            }
            let sigma = ((rng.below(400) as f64) + 10.0) * 0.01;
            let orig = SpecimenSourceId::new(format!("orig.{case_idx}.{i}")).expect("orig");
            let ren = SpecimenSourceId::new(format!("z_ren.{}.{}", 9999 - case_idx, 9 - i))
                .expect("ren");
            renaming.insert(orig.clone(), ren);
            comps.push(
                UncertaintyComponent::new(
                    kind,
                    SigmaSource::DirectStdDev {
                        sigma,
                        unit: "K".to_owned(),
                        source_text: "seeded".to_owned(),
                    },
                    Some(8.0),
                    orig,
                    TransferCondition::SameScopeOnly {
                        source_text: "same lab".to_owned(),
                    },
                )
                .expect("comp"),
            );
        }

        let orig_model = MeasurementModel::new(
            EstimandId::from_full_bytes(fs_blake3::hash_bytes(&cseed.to_le_bytes()).0),
            method.clone(),
            Some(lab.clone()),
            IndependenceGroupId::new("ig-1").expect("ig"),
            comps.clone(),
            ReferenceScope::SameLab {
                lab: lab.clone(),
                instrument: "dma-q800".to_owned(),
                method: method.clone(),
            },
            3,
            CalibrationRegime::Controlled {
                source_text: "controlled".to_owned(),
            },
        )
        .expect("orig model");

        let mut shuffled = comps;
        for i in (1..shuffled.len()).rev() {
            let j = rng.below((i + 1) as u64) as usize;
            shuffled.swap(i, j);
        }
        let perm_renamed = MeasurementModel::new(
            orig_model.estimand,
            method.clone(),
            Some(lab.clone()),
            IndependenceGroupId::new("ig-1").expect("ig"),
            shuffled,
            orig_model.scope.clone(),
            3,
            orig_model.calibration_regime.clone(),
        )
        .expect("perm model")
        .with_renamed_sources(&renaming)
        .expect("rename");

        let sd_orig = compile_model_in_bd452(&orig_model);
        let sd_perm = compile_model_in_bd452(&perm_renamed);
        assert_eq!(
            sd_orig.to_bits(),
            sd_perm.to_bits(),
            "seed={seed} case={case_idx} cseed={cseed}: BD-452.02 compile_budget drifted under permute+rename: \
             orig={sd_orig} perm={sd_perm}"
        );

        let dec_orig = evaluate_reference_scope(&orig_model, &claim, EvidenceRungTarget::ErV, None)
            .expect("orig admitted");
        let dec_perm =
            evaluate_reference_scope(&perm_renamed, &claim, EvidenceRungTarget::ErV, None)
                .expect("perm admitted");
        assert_eq!(
            dec_orig, dec_perm,
            "seed={seed} case={case_idx}: scope decision drifted under permute+rename"
        );
    }
}
