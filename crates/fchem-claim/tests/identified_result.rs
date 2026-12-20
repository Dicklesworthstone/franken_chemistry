//! BD-128.01 tests for §26.6 `IdentifiedResult`, `IdentifiedForm`, and `SetEnclosure` in `fchem-claim`.
//!
//! Covers:
//! - Unit construction of all three `IdentifiedForm` variants and `SetEnclosure::Sampled` default;
//! - §26.6 X05 Prony fixture (`Model A`, `Model B`, `Model C`; `E(t) >= 1.25 MPa` at 10 s, 4,000 s, 20,000 s);
//! - No conversion from `IdentifiedResult` to `ClaimForm` or `GrantSet`, and no point-value accessor for
//!   unidentified parameters (paired with `compile_fail` doctests in `src/identified.rs`);
//! - Seeded PRNG property test (`1,000` cases, §56.0 rule 3): a `Sampled` enclosure with one member outside a
//!   claimed invariance ALWAYS refutes it, and NO `Sampled` set ever certifies invariance (PD-482);
//! - §56.0 JSON-lines event emission (all 15 required fields, seed and case count in `inputs`).

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_claim::identified::{
    CompatibilityTolerance, CompatibleMember, ExtrapolationStatus, FunctionalId, IdentifiedForm,
    IdentifiedResult, InvarianceVerdict, InverseClaimKind, SetEnclosure, SetRepresentation,
};
use fchem_claim::refs::{MechanismId, UncertaintyPropagationRef};
use fs_blake3::ContentHash;
use fs_evidence::{Evidence, NumericalCertificate, ProvenanceHash, ValidityDomain};
use support::{Rng, case_seed, json_str, master_seed};

const DEFAULT_PROPERTY_SEED: u64 = 0xBD12_8001_2026_1219;
const PROPERTY_CASE_COUNT: u64 = 1_000;

fn prony_compatibility() -> CompatibilityTolerance {
    let mut tols = BTreeMap::new();
    tols.insert("max_rel_delta_E_prime".to_owned(), 1.0e-5);
    tols.insert("max_abs_delta_E_double_prime_mpa".to_owned(), 1.0e-3);
    CompatibilityTolerance::register(
        fs_blake3::hash_bytes(b"bd-128.01:x05-prony-compatibility-v1"),
        "DMA band compatibility: max rel dE' <= 1e-5 and max |dE''| <= 1e-3 MPa over [0.1, 100] rad/s",
        tols,
    )
    .expect("valid pre-fit compatibility tolerance")
}

fn dma_support() -> ValidityDomain {
    ValidityDomain::unconstrained().with("omega_rad_s", 0.1, 100.0)
}

fn propagation_ref(tag: &[u8]) -> UncertaintyPropagationRef {
    UncertaintyPropagationRef::from_full_bytes(fs_blake3::hash_bytes(tag).0)
}

fn member(label: &str, entries: &[(&str, f64)]) -> CompatibleMember {
    CompatibleMember {
        label: label.to_owned(),
        decision_values: entries
            .iter()
            .map(|(k, v)| ((*k).to_owned(), *v))
            .collect(),
    }
}

fn x05_prony_set_representation() -> SetRepresentation {
    SetRepresentation::new(
        "Every nonnegative Prony spectrum within registered DMA band compatibility tolerance (X05)",
        vec!["E_inf".to_owned(), "E_2".to_owned(), "tau_2".to_owned()],
        vec![
            member(
                "Model A",
                &[
                    ("E_10s_mpa", 1.50009),
                    ("E_4000s_mpa", 1.50000),
                    ("E_20000s_mpa", 1.50000),
                ],
            ),
            member(
                "Model B",
                &[
                    ("E_10s_mpa", 1.49959),
                    ("E_4000s_mpa", 1.33516),
                    ("E_20000s_mpa", 1.06767),
                ],
            ),
            member(
                "Model C",
                &[
                    ("E_10s_mpa", 1.49919),
                    ("E_4000s_mpa", 1.20329),
                    ("E_20000s_mpa", 0.72180),
                ],
            ),
        ],
    )
}

fn render_56_0_log_line(
    stage: &str,
    inputs_json: &str,
    outcome: &str,
    elapsed_ms: u64,
) -> String {
    let git_rev = "51ae946101886eb39008aee1fd6ae2a7cb1530b3";
    format!(
        "{{\"ts\":\"2026-12-20T02:00:00Z\",\"run\":\"bd-128-01-identified-result\",\
         \"bead\":\"BD-128.01\",\"journey\":null,\"stage\":{},\"crate\":\"fchem-claim\",\
         \"git_rev\":\"{}\",\"inputs\":{},\"outcome\":{},\"refusal\":null,\"colour\":null,\
         \"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":{:.3},\"rss_mib\":32,\"cores\":1}},\
         \"elapsed_ms\":{}}}",
        json_str(stage),
        git_rev,
        inputs_json,
        json_str(outcome),
        (elapsed_ms as f64) / 1000.0,
        elapsed_ms,
    )
}

#[test]
fn bd_128_01_all_three_identified_forms_construct_and_default_enclosure_is_sampled() {
    assert_eq!(SetEnclosure::default(), SetEnclosure::Sampled { members: 0 });
    assert!(!SetEnclosure::default().is_sound());
    assert!(!SetEnclosure::default().can_certify_invariance());

    // 1. IdentifiedFunctional
    let mut ev = Evidence::exact(1.50009, ProvenanceHash(12801));
    ev.numerical = NumericalCertificate::estimate(1.49907, 1.50009);
    let functional_form = IdentifiedForm::IdentifiedFunctional {
        functional: FunctionalId::new("E_relax_10s_mpa").expect("valid functional id"),
        value: ev.clone(),
    };
    assert_eq!(functional_form.functional_value(), Some(&ev));
    assert_eq!(functional_form.evaluate_set_invariance(true, |_| true), None);

    let functional_result = IdentifiedResult {
        form: functional_form,
        claim_kind: InverseClaimKind::IdentifiedCombination,
        compatibility: prony_compatibility(),
        support: dma_support(),
        status: ExtrapolationStatus::InSupport,
        propagation: propagation_ref(b"bd-128.01:functional"),
    };
    assert!(functional_result.status.is_in_support());

    // 2. IdentifiedSet defaults to SetEnclosure::Sampled
    let set_form = IdentifiedForm::identified_set(x05_prony_set_representation());
    assert_eq!(set_form.functional_value(), None);
    match &set_form {
        IdentifiedForm::IdentifiedSet { members, enclosure } => {
            assert_eq!(*enclosure, SetEnclosure::Sampled { members: 3 });
            assert!(!enclosure.is_sound());
            assert!(members.is_parameter_unidentified("E_inf"));
            assert!(members.is_parameter_unidentified("E_2"));
            assert!(members.is_parameter_unidentified("tau_2"));
            assert!(!members.is_parameter_unidentified("E_1"));
        }
        other => panic!("expected IdentifiedSet, got {other:?}"),
    }

    let set_result = IdentifiedResult {
        form: set_form,
        claim_kind: InverseClaimKind::PredictiveEffectiveParameter {
            endpoint: "E_relax_4000s_mpa".to_owned(),
        },
        compatibility: prony_compatibility(),
        support: dma_support(),
        status: ExtrapolationStatus::extrapolated(2.602).expect("positive distance"),
        propagation: propagation_ref(b"bd-128.01:set"),
    };
    assert!(!set_result.status.is_in_support());

    // 3. CompatibleExplanationDistribution
    let mech_a = MechanismId::from_full_bytes(fs_blake3::hash_bytes(b"mech:single-mode").0);
    let mech_b = MechanismId::from_full_bytes(fs_blake3::hash_bytes(b"mech:two-mode-slow-tail").0);
    let dist_form = IdentifiedForm::CompatibleExplanationDistribution {
        hypotheses: vec![(mech_a, 0.5), (mech_b, 0.5)],
    };
    assert_eq!(dist_form.functional_value(), None);
    assert_eq!(dist_form.evaluate_set_invariance(true, |_| true), None);

    let dist_result = IdentifiedResult {
        form: dist_form,
        claim_kind: InverseClaimKind::PhysicalParameterClaim,
        compatibility: prony_compatibility(),
        support: dma_support(),
        status: ExtrapolationStatus::InSupport,
        propagation: propagation_ref(b"bd-128.01:dist"),
    };
    assert_eq!(dist_result.claim_kind, InverseClaimKind::PhysicalParameterClaim);
}

#[test]
fn bd_128_01_x05_prony_invariance_sampled_never_certifies_and_sound_requires_outer_bound() {
    let requirement_mpa = 1.25;
    let rep = x05_prony_set_representation();

    // At t = 10 s: all 3 models pass (>= 1.25 MPa), yet Sampled MUST NOT certify invariance (PD-482).
    let sampled_form = IdentifiedForm::identified_set(rep.clone());
    let sampled_10s = sampled_form
        .evaluate_set_invariance(true, |m| {
            m.decision_values["E_10s_mpa"] >= requirement_mpa
        })
        .expect("IdentifiedSet yields verdict");
    assert_eq!(
        sampled_10s,
        InvarianceVerdict::UncertifiedSampled { checked_members: 3 },
        "form={sampled_form:?}: Sampled enclosure must NEVER certify invariance (PD-482)"
    );
    assert!(!sampled_10s.is_certified());

    // With a Sound outer enclosure receipt:
    let receipt: ContentHash = fs_blake3::hash_bytes(b"bd-128.01:x05-sound-outer-enclosure-10s");
    let sound_form = IdentifiedForm::identified_set_sound(rep.clone(), receipt);
    let sound_10s_certified = sound_form
        .evaluate_set_invariance(true, |m| {
            m.decision_values["E_10s_mpa"] >= requirement_mpa
        })
        .expect("IdentifiedSet yields verdict");
    assert_eq!(sound_10s_certified, InvarianceVerdict::Certified { receipt });
    assert!(sound_10s_certified.is_certified());

    // Unresolved Sound check counts as not invariant (§26.6).
    let sound_10s_unresolved = sound_form
        .evaluate_set_invariance(false, |m| {
            m.decision_values["E_10s_mpa"] >= requirement_mpa
        })
        .expect("IdentifiedSet yields verdict");
    assert_eq!(
        sound_10s_unresolved,
        InvarianceVerdict::UnresolvedSound { receipt }
    );
    assert!(!sound_10s_unresolved.is_certified());

    // At t = 4,000 s: Model C (1.20329 < 1.25) refutes invariance even on a Sound enclosure.
    let refuted_4000s = sampled_form
        .evaluate_set_invariance(false, |m| {
            m.decision_values["E_4000s_mpa"] >= requirement_mpa
        })
        .expect("IdentifiedSet yields verdict");
    assert_eq!(
        refuted_4000s,
        InvarianceVerdict::Refuted {
            counterexample_index: 2
        }
    );
    assert!(refuted_4000s.is_refuted());
    assert!(!refuted_4000s.is_certified());

    // Planted PD-482 check: finite enumeration of only Model A & Model B at t = 4,000 s (both >= 1.25)
    // stays Sampled and MUST NOT certify invariance!
    let ab_only = IdentifiedForm::identified_set(SetRepresentation::new(
        "Finite fitted pair A & B only (PD-482 trap)",
        vec!["E_inf".to_owned(), "E_2".to_owned(), "tau_2".to_owned()],
        rep.sampled_members()[..2].to_vec(),
    ));
    let ab_4000s = ab_only
        .evaluate_set_invariance(true, |m| {
            m.decision_values["E_4000s_mpa"] >= requirement_mpa
        })
        .expect("IdentifiedSet yields verdict");
    assert_eq!(
        ab_4000s,
        InvarianceVerdict::UncertifiedSampled { checked_members: 2 },
        "form={ab_only:?}: finite A&B enumeration must NEVER certify invariance (PD-482)"
    );
    assert!(!ab_4000s.is_certified());

    // At t = 20,000 s: Model B (1.06767 < 1.25) refutes invariance at index 1.
    let refuted_20000s = sampled_form
        .evaluate_set_invariance(false, |m| {
            m.decision_values["E_20000s_mpa"] >= requirement_mpa
        })
        .expect("IdentifiedSet yields verdict");
    assert_eq!(
        refuted_20000s,
        InvarianceVerdict::Refuted {
            counterexample_index: 1
        }
    );
}

#[test]
fn bd_128_01_validation_guards_and_no_claim_form_or_grant_conversions() {
    assert!(FunctionalId::new("").is_none());
    assert!(FunctionalId::new("  padded ").is_none());
    assert!(ExtrapolationStatus::extrapolated(0.0).is_none());
    assert!(ExtrapolationStatus::extrapolated(-1.0).is_none());
    assert!(ExtrapolationStatus::extrapolated(f64::NAN).is_none());
    assert!(ExtrapolationStatus::extrapolated(f64::INFINITY).is_none());

    let h = fs_blake3::hash_bytes(b"bd-128.01:tol-check");
    assert!(CompatibilityTolerance::register(h, "", BTreeMap::from([("a".into(), 0.1)])).is_none());
    assert!(CompatibilityTolerance::register(h, "desc", BTreeMap::new()).is_none());
    assert!(
        CompatibilityTolerance::register(h, "desc", BTreeMap::from([("a".into(), -1e-6)])).is_none()
    );
    assert!(
        CompatibilityTolerance::register(h, "desc", BTreeMap::from([("a".into(), f64::NAN)]))
            .is_none()
    );

    // Structural source audit (complementary to the compile_fail doctests in src/identified.rs):
    // confirm production Rust lines in `src/identified.rs` define no conversion to ClaimForm/GrantSet
    // and no point_value accessor.
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/identified.rs"),
    )
    .expect("read src/identified.rs");
    let prod_code: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    for forbidden in [
        "impl From<IdentifiedResult>",
        "impl From<IdentifiedForm>",
        "impl Into<ClaimForm>",
        "impl Into<GrantSet>",
        "impl TryFrom<IdentifiedResult>",
        "-> ClaimForm",
        "-> GrantSet",
        "fn point_value",
        "fn parameter_value",
    ] {
        assert!(
            !prod_code.contains(forbidden),
            "forbidden conversion or accessor `{forbidden}` found in src/identified.rs"
        );
    }
}

#[test]
fn bd_128_01_property_sampled_enclosure_refutes_outside_member_and_never_certifies() {
    let t0 = Instant::now();
    let seed = master_seed(DEFAULT_PROPERTY_SEED);

    for case_idx in 0..PROPERTY_CASE_COUNT {
        let cseed = case_seed(seed, case_idx);
        let mut rng = Rng::new(cseed);

        let n_members = (rng.below(32) as usize) + 1;
        let bad_pos = rng.below(n_members as u64) as usize;
        let threshold = (rng.below(10_000) as f64) * 0.01 + 1.0;

        let mut all_pass_members = Vec::with_capacity(n_members);
        let mut one_outside_members = Vec::with_capacity(n_members);

        for i in 0..n_members {
            let margin_above = ((rng.below(5_000) as f64) + 1.0) * 1.0e-3;
            let good_val = threshold + margin_above;
            let pass_m = member(&format!("m{i}"), &[("qoi", good_val)]);
            all_pass_members.push(pass_m.clone());

            if i == bad_pos {
                let margin_below = ((rng.below(5_000) as f64) + 1.0) * 1.0e-3;
                let bad_val = threshold - margin_below;
                one_outside_members.push(member(&format!("m{i}_outside"), &[("qoi", bad_val)]));
            } else {
                one_outside_members.push(pass_m);
            }
        }

        // Case A: Sampled set with one member outside the claimed invariance MUST refute it at bad_pos.
        let form_refute = IdentifiedForm::identified_set(SetRepresentation::new(
            "seeded sampled compatible set (one outside)",
            vec!["theta_unidentified".to_owned()],
            one_outside_members,
        ));
        let enclosure_refute = match &form_refute {
            IdentifiedForm::IdentifiedSet { enclosure, .. } => *enclosure,
            _ => unreachable!(),
        };
        let verdict_refute = form_refute
            .evaluate_set_invariance(true, |m| m.decision_values["qoi"] >= threshold)
            .expect("IdentifiedSet yields verdict");
        assert_eq!(
            verdict_refute,
            InvarianceVerdict::Refuted {
                counterexample_index: bad_pos
            },
            "seed={seed} case={case_idx} cseed={cseed} form={form_refute:?} enclosure={enclosure_refute:?}: \
             Sampled set with out-of-invariance member at {bad_pos} failed to refute"
        );
        assert!(
            !verdict_refute.is_certified(),
            "seed={seed} case={case_idx} form={form_refute:?} enclosure={enclosure_refute:?}: \
             refuted Sampled set falsely certified invariance"
        );

        // Case B: Sampled set where EVERY sampled member passes MUST NEVER certify invariance (PD-482),
        // even when sound_outer_bound_holds is mistakenly passed as true.
        let form_all_pass = IdentifiedForm::identified_set(SetRepresentation::new(
            "seeded sampled compatible set (all passing)",
            vec!["theta_unidentified".to_owned()],
            all_pass_members,
        ));
        let enclosure_pass = match &form_all_pass {
            IdentifiedForm::IdentifiedSet { enclosure, .. } => *enclosure,
            _ => unreachable!(),
        };
        let verdict_pass = form_all_pass
            .evaluate_set_invariance(true, |m| m.decision_values["qoi"] >= threshold)
            .expect("IdentifiedSet yields verdict");
        assert_eq!(
            verdict_pass,
            InvarianceVerdict::UncertifiedSampled {
                checked_members: n_members as u32
            },
            "seed={seed} case={case_idx} cseed={cseed} form={form_all_pass:?} enclosure={enclosure_pass:?}: \
             Sampled set must NEVER certify invariance (PD-482)"
        );
        assert!(
            !verdict_pass.is_certified(),
            "seed={seed} case={case_idx} form={form_all_pass:?} enclosure={enclosure_pass:?}: \
             Sampled set certified invariance"
        );
    }

    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let src_digest = fs_blake3::hash_bytes(
        &std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/identified.rs"))
            .expect("read src/identified.rs"),
    );
    let inputs_json = format!(
        "{{\"seed\":\"seed:{seed}\",\"case_count\":\"b3:{}\",\"identified_src\":\"b3:{}\"}}",
        fs_blake3::hash_bytes(PROPERTY_CASE_COUNT.to_string().as_bytes()).to_hex(),
        src_digest.to_hex(),
    );
    let line = render_56_0_log_line(
        "identified/property-sampled-refutes-never-certifies",
        &inputs_json,
        "PASS",
        elapsed_ms,
    );
    assert!(line.contains("\"bead\":\"BD-128.01\""));
    assert!(line.contains("\"journey\":null"));
    assert!(line.contains("\"crate\":\"fchem-claim\""));
    assert!(line.contains(&format!("\"seed\":\"seed:{seed}\"")));
    if let Ok(path) = std::env::var("FCHEM_BD_128_01_LOG") {
        std::fs::write(path, format!("{line}\n")).expect("write BD-128.01 JSON-lines log");
    }
}
