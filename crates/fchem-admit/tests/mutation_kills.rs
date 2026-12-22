//! FW-60.03 (KILL-VV-04): tests that kill the 74 public-surface non-equivalent survivors (plus 3 unit tests in
//! `src/admit/checks.rs` = 77 total kills) found by cargo-mutants 27.1.0 across `fchem-admit`. The remaining 4
//! survivors (`verifier/mod.rs:409`, `enclosure/farkas.rs:127, 138`, `verifier/phase_tpd.rs:42`) are provably
//! equivalent and documented in `docs/rigor/MUTATION_AUDIT.md`.

#![forbid(unsafe_code)]

mod support;

use fchem_admit::admit::checks::CheckOutcome;
use fchem_admit::admit::render::{G92Finding, Surface, check_no_batch_value};
use fchem_admit::enclosure::cech_conflict::{CechOverlap, SpecimenInterval, detect_1d_conflict};
use fchem_admit::enclosure::farkas::{verify_farkas_certificate, verify_primal_simplex};
use fchem_admit::enclosure::{Definition, Family, PuQuantity, Semantics, TableVersion};
use fchem_admit::verifier::evidence::{
    AcquisitionCommitment, ChainRoot, ChainStep, CommitmentAuthor, DatasetGrade, EvidenceRequest,
    ObservationUse, PredictionSeal, ProvenanceChain, Scoring, SpecimenNonce,
};
use fchem_admit::verifier::phase_tpd::{
    Composition, FloryHuggins, TpdWitnessVerdict, verify_tpd_instability,
};
use fchem_admit::{
    Admitter, ClaimDigest, DecisionKind, DigestField, KVerRequest, KverValue, MolarMassUnit,
    NoAdmissionCause, PolicyFingerprint, Query, RefusalCode,
};
use fchem_claim::claim::{MaturityLevel, QuantityKind};
use fchem_claim::refs::measurement::SpecimenId;
use fchem_claim::{ChemClaim, ClaimForm, ClaimParts};
use fchem_elements::codec::Encoder;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{
    AcidConvention, IsocyanateIndex, NcoContent, OhNumber, PolyolInput, PuRecipe, QuantityInput,
};
use fs_evidence::{
    Evidence, ModelEvidence, NumericalCertificate, ProvenanceHash, SensitivitySummary,
    StatisticalCertificate,
};
use std::collections::BTreeMap;
use support::*;

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn iv(lo: Rational, hi: Rational) -> RationalInterval {
    RationalInterval::new(lo, hi).unwrap()
}

/// Kills all 10 survivors in `admit/mod.rs` (85, 97 x5, 139 x2, 205, 209), all 4 in `policy.rs` (45 x2, 77 x2),
/// all 4 in `refusal.rs` (26 x2, 101, 180), and `CheckOutcome::as_str` (checks.rs:25 x2).
#[test]
fn admit_query_handle_record_policy_refusal_and_check_outcome_are_pinned() {
    // Query::with & Query::context (admit/mod.rs:85, 97)
    let query = Query::new().with("definition", "h2o").with("unit", "g/mol");
    assert_eq!(query.context().len(), 2);
    assert_eq!(query.context().get("definition").map(String::as_str), Some("h2o"));
    assert_eq!(query.context().get("unit").map(String::as_str), Some("g/mol"));

    // PolicyFingerprint::display & DecisionKind::parse (policy.rs:45, 77)
    let policy = PolicyFingerprint::current();
    assert!(policy.display().starts_with("fchem:admission-policy:"));
    assert_eq!(policy.display().len(), "fchem:admission-policy:".len() + 64);
    assert_eq!(DecisionKind::parse("K-VER"), Some(DecisionKind::KVer));
    assert_eq!(DecisionKind::parse("K-OBS"), Some(DecisionKind::KObs));
    assert_eq!(DecisionKind::parse("K-PROMO"), Some(DecisionKind::KPromo));
    assert_eq!(DecisionKind::parse("unknown"), None);

    // NoAdmissionCause::as_str & Display for RefusalCode/Refusal (refusal.rs:26, 101, 180)
    assert_eq!(NoAdmissionCause::UnknownReceipt.as_str(), "unknown-receipt");
    assert_eq!(NoAdmissionCause::Revoked.as_str(), "revoked");
    assert_eq!(NoAdmissionCause::OutOfScope.as_str(), "out-of-scope");
    assert_eq!(NoAdmissionCause::Deserialized.as_str(), "deserialized");
    assert_eq!(NoAdmissionCause::ClaimChanged(DigestField::Value).as_str(), "value");
    assert_eq!(RefusalCode::VerifierDeny.to_string(), "FCHEM-CLM-VERIFIER-DENY");

    // CheckOutcome::as_str (admit/checks.rs:25)
    assert_eq!(CheckOutcome::Passed.as_str(), "passed");
    assert_eq!(CheckOutcome::Disagreed.as_str(), "disagreed");
    assert_eq!(CheckOutcome::Unavailable("U-CODE").as_str(), "U-CODE");

    // Two K-VER admissions pin AdmissionRecord::sequence (205: -> 1), is_active (209: -> false),
    // and ClaimAdmissionHandle::to_json (139).
    let def = Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let claim = honest("molar_mass_h2o", &def);
    let mut admitter = Admitter::new();
    let adm1 = admitter.admit_kver(&KVerRequest::new(&claim, &def, policy)).unwrap();
    let adm2 = admitter.admit_kver(&KVerRequest::new(&claim, &def, policy)).unwrap();
    let rec1 = admitter.record(adm1.handle().receipt()).unwrap();
    let rec2 = admitter.record(adm2.handle().receipt()).unwrap();
    assert_eq!(rec1.sequence(), 1);
    assert_eq!(rec2.sequence(), 2);
    assert!(rec1.is_active());
    assert!(admitter.revoke(adm1.handle().receipt()));
    assert!(!admitter.record(adm1.handle().receipt()).unwrap().is_active());

    let json = adm2.handle().to_json();
    assert!(json.contains("\"kind\":\"K-VER\""), "{json}");
    assert!(json.contains(&adm2.handle().receipt().display()), "{json}");
    assert!(json.contains(&adm2.handle().claim().hex()), "{json}");

    // Refusal::Display (refusal.rs:180)
    let err = admitter.reimport("{\"kind\":\"K-VER\"}");
    assert!(err.to_string().starts_with("FCHEM-CLM-NO-ADMISSION: "), "{err}");
}

/// Kills all 13 survivors in `enclosure.rs` (40 x2, 59 x2, 166 x2, 183, 190, 209, 409, 605, 628 x2).
#[test]
fn enclosure_strings_unit_tag_recipe_encoding_semantics_and_outward_pair_are_pinned() {
    assert_eq!(Family::MolarMass.as_str(), "molar-mass");
    assert_eq!(Family::ExactRatio.as_str(), "exact-ratio");
    assert_eq!(Family::Balance.as_str(), "element-charge-balance");
    assert_eq!(Family::UnitConversion.as_str(), "unit-conversion");

    assert_eq!(Semantics::ExactValue.as_str(), "ExactValue");
    assert_eq!(Semantics::CertifiedEnclosure.as_str(), "CertifiedEnclosure");

    // unit_tag (166: 0 / 1)
    let mm_g = Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let mm_kg = Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::KilogramPerMole,
    };
    assert_ne!(mm_g.id(), mm_kg.id());

    // TableVersion::display (628)
    let tv = TableVersion {
        id: "ciaaw-2024".into(),
        digest: "deadbeef".into(),
    };
    assert_eq!(tv.display(), "ciaaw-2024@deadbeef");

    // MassUnitConversion exact vs non-point interval semantics (409: == -> !=).
    let conv_pt = Definition::MassUnitConversion {
        value: RationalInterval::point(q(18, 1)),
        from: MolarMassUnit::GramPerMole,
        to: MolarMassUnit::KilogramPerMole,
    }
    .recompute()
    .unwrap();
    assert_eq!(conv_pt.semantics, Semantics::ExactValue);
    let conv_iv = Definition::MassUnitConversion {
        value: iv(q(18, 1), q(19, 1)),
        from: MolarMassUnit::GramPerMole,
        to: MolarMassUnit::KilogramPerMole,
    }
    .recompute()
    .unwrap();
    assert_eq!(conv_iv.semantics, Semantics::CertifiedEnclosure);

    // outward_pair (605: -> Ok((0.0, 0.0))) via nonzero SimplexFraction.
    let mut masses = BTreeMap::new();
    masses.insert("a".to_owned(), q(1, 1));
    masses.insert("b".to_owned(), q(1, 1));
    let simplex = Definition::SimplexFraction {
        masses,
        slot: "a".to_owned(),
    }
    .recompute()
    .unwrap();
    assert_eq!(simplex.lo, 0.5);
    assert_eq!(simplex.hi, 0.5);

    // encode_input (183), encode_recipe (190), and acid_convention == CountActiveHydrogen (209: == -> !=).
    let spec_a = QuantityInput::specified(RationalInterval::point(q(112, 1)), "spec-a").unwrap();
    let spec_b = QuantityInput::specified(RationalInterval::point(q(113, 1)), "spec-b").unwrap();
    let nco = QuantityInput::specified(RationalInterval::point(q(218, 10)), "nco-spec").unwrap();
    let recipe_count = PuRecipe {
        polyols: vec![PolyolInput {
            name: "p1".into(),
            mass_g: q(70, 1),
            oh_number: OhNumber::new(spec_a.clone()).unwrap(),
        }],
        additional_active_h: Vec::new(),
        acids: Vec::new(),
        acid_convention: AcidConvention::CountActiveHydrogen,
        water_g: None,
        nco_content: NcoContent::new(nco.clone()).unwrap(),
        target_index: IsocyanateIndex::new(q(105, 1)).unwrap(),
    };
    let mut recipe_diff_input = recipe_count.clone();
    recipe_diff_input.polyols[0].oh_number = OhNumber::new(spec_b).unwrap();
    let def_a = Definition::PuStoichiometry {
        recipe: Box::new(recipe_count.clone()),
        quantity: PuQuantity::ActiveHEquivalents,
    };
    let def_b = Definition::PuStoichiometry {
        recipe: Box::new(recipe_diff_input),
        quantity: PuQuantity::ActiveHEquivalents,
    };
    assert_ne!(def_a.id(), def_b.id());

    // Directly verify canonical framing of acid_convention == CountActiveHydrogen (1u8) against BLAKE3 domain hash.
    let mut e = Encoder::new();
    e.field(&4u8);
    e.field(&1u64);
    e.str_field("p1");
    e.field(&q(70, 1));
    e.field(&spec_a.bounds().lo());
    e.field(&spec_a.bounds().hi());
    e.str_field("specification");
    e.str_field("spec-a");
    e.field(&0u64);
    e.field(&0u64);
    e.field(&1u8); // CountActiveHydrogen => 1u8; mutant `!=` encodes 0u8
    e.field(&false);
    e.field(&nco.bounds().lo());
    e.field(&nco.bounds().hi());
    e.str_field("specification");
    e.str_field("nco-spec");
    e.field(&q(105, 1));
    e.field(&0u8); // ActiveHEquivalents
    let expected = fs_blake3::hash_domain("org.franken-chemistry.kver-definition.v1", &e.finish());
    assert_eq!(def_a.id().content_hash(), expected);
}

/// Kills all 10 non-equivalent survivors in `verifier/mod.rs` (47 x3, 53 x2, 190 x2, 383 x3).
#[test]
fn verifier_kver_value_within_bits_and_value_qoi_bounds_are_pinned() {
    let unit = iv(q(0, 1), q(1, 1));
    // KverValue for f64 (47: -> true, && -> || x2)
    assert!(0.5_f64.within(unit, 0.0, 1.0));
    assert!(!f64::INFINITY.within(unit, 0.0, f64::INFINITY));
    assert!(!(-0.5_f64).within(unit, 0.0, 1.0));
    assert!(!(1.5_f64).within(unit, 0.0, 1.0));

    // KverValue for Rational (53: -> true / false)
    assert!(q(1, 2).within(unit, 0.0, 1.0));
    assert!(!q(2, 1).within(unit, 0.0, 1.0));

    let def = Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let r = def.recompute().unwrap();
    let policy = PolicyFingerprint::current();
    let mut admitter = Admitter::new();

    // bits() formatting in mismatch refusal (190: "" / "xyzzy")
    let bad_iv_claim = definitional("molar_mass_h2o", r.lo, r.lo - 0.1, r.hi);
    let err = admitter
        .admit_kver(&KVerRequest::new(&bad_iv_claim, &def, policy))
        .unwrap_err();
    assert!(err.reason.contains("(bits "), "{}", err.reason);

    // kver_matches value vs qoi bounds (383: || -> &&, both && -> ||).
    let make_rat_claim = |val: Rational, qoi: f64| -> ChemClaim<Rational> {
        let evidence = Evidence {
            value: val,
            qoi,
            numerical: NumericalCertificate::enclosure(r.lo, r.hi),
            statistical: StatisticalCertificate::None,
            model: ModelEvidence::none(),
            sensitivity: SensitivitySummary::default(),
            provenance: ProvenanceHash(7),
            adjoint_ref: None,
        };
        ChemClaim::computed(
            ClaimParts {
                key: key("molar_mass_h2o"),
                subject: subject(1),
                evidence,
                form: ClaimForm::Absolute,
                quantity: QuantityKind::Definitional,
                provider_level: MaturityLevel::L2,
            },
            rung(2),
            run(3),
            declared(0.0),
        )
    };
    // Honest Rational claim admits.
    let good_rat = make_rat_claim(r.exact.lo(), r.lo);
    assert!(admitter.admit_kver(&KVerRequest::new(&good_rat, &def, policy)).is_ok());

    // Valid value, qoi > hi (kills || -> && and second && -> ||).
    let hi_qoi = make_rat_claim(r.exact.lo(), r.hi + 1.0);
    assert!(admitter.admit_kver(&KVerRequest::new(&hi_qoi, &def, policy)).is_err());

    // Valid value, qoi < lo (kills first && -> ||).
    let lo_qoi = make_rat_claim(r.exact.lo(), r.lo - 1.0);
    assert!(admitter.admit_kver(&KVerRequest::new(&lo_qoi, &def, policy)).is_err());

    // Out-of-enclosure Rational value, valid qoi (kills || -> &&).
    let bad_val = make_rat_claim(q(1, 1), r.lo);
    assert!(admitter.admit_kver(&KVerRequest::new(&bad_val, &def, policy)).is_err());
}

/// Kills all 9 survivors in `admit/digest.rs` (100 x2, 176, 193 x2, 198 x2, 215 x2).
#[test]
fn claim_digest_kind_tag_quantity_framing_bytes_and_hex_are_pinned() {
    let make_with_cert = |cert: NumericalCertificate| {
        let mut evidence = Evidence::exact(18.0_f64, ProvenanceHash(7));
        evidence.numerical = cert;
        ChemClaim::computed(
            ClaimParts {
                key: key("molar_mass_h2o"),
                subject: subject(1),
                evidence,
                form: ClaimForm::Absolute,
                quantity: QuantityKind::Definitional,
                provider_level: MaturityLevel::L2,
            },
            rung(2),
            run(3),
            declared(0.0),
        )
    };
    let d_exact = ClaimDigest::of(&make_with_cert(NumericalCertificate::exact(18.0)));
    let d_enc = ClaimDigest::of(&make_with_cert(NumericalCertificate::enclosure(18.0, 18.0)));
    let d_est = ClaimDigest::of(&make_with_cert(NumericalCertificate::estimate(18.0, 18.0)));
    // Kills kind_tag -> 0 and kind_tag -> 1 (100).
    assert_ne!(d_exact.field(DigestField::Uncertainty), d_enc.field(DigestField::Uncertainty));
    assert_ne!(d_exact.field(DigestField::Uncertainty), d_est.field(DigestField::Uncertainty));
    assert_ne!(d_enc.field(DigestField::Uncertainty), d_est.field(DigestField::Uncertainty));

    // Kills as_bytes (193), hex (198), and internal hex() (215).
    assert_ne!(d_exact.as_bytes(), &[0u8; 32]);
    assert_ne!(d_exact.as_bytes(), &[1u8; 32]);
    let expected_hex: String = d_exact.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(d_exact.hex(), expected_hex);
    assert_eq!(expected_hex.len(), 64);

    // Kills quantity == Empirical -> != (176) by checking the canonical Quantity sub-digest for Definitional (0u8).
    let mut e = Encoder::new();
    e.field(&(DigestField::Quantity as u8));
    e.field(&0u8); // Definitional => 0u8; mutant `!=` writes 1u8
    e.field(&(MaturityLevel::L2 as u8));
    let expected_qty = fs_blake3::hash_domain("org.franken-chemistry.admission-claim-digest.v1", &e.finish());
    assert_eq!(d_exact.field(DigestField::Quantity), *expected_qty.as_bytes());
}

/// Kills all 5 survivors in `admit/render.rs` (98 x2, 138, 155, 158).
#[test]
fn render_surface_finding_display_and_names_verified_boundaries_are_pinned() {
    assert_eq!(Surface::Receipt.as_str(), "receipt");
    assert_eq!(Surface::JsonLine.as_str(), "json-line");
    assert_eq!(Surface::JourneyOutput.as_str(), "journey-output");

    let f_batch = G92Finding::BatchLabel {
        surface: Surface::Receipt,
        label: "verified batch",
    };
    assert!(f_batch.to_string().contains("receipt"), "{f_batch}");
    let f_uncond = G92Finding::Unconditioned {
        surface: Surface::JsonLine,
        missing: "table version",
    };
    assert!(f_uncond.to_string().contains("json-line"), "{f_uncond}");
    let f_shared = G92Finding::SharedClaim("same".into());
    assert!(f_shared.to_string().contains("distinct-claims"), "{f_shared}");
    let f_conv = G92Finding::ConventionMissed("bad".into());
    assert!(f_conv.to_string().contains("isotope-convention"), "{f_conv}");

    // names_verified -> true (155) and && -> || (158)
    assert!(check_no_batch_value(Surface::Receipt, "Estimated value 18.015 g/mol").is_ok());
    assert!(check_no_batch_value(Surface::Receipt, "UnVerified value 18.015 g/mol").is_ok());
    assert!(check_no_batch_value(Surface::Receipt, "Verified2 value 18.015 g/mol").is_ok());
    assert!(check_no_batch_value(Surface::Receipt, "Verified value 18.015 g/mol").is_err());
}

/// Kills all 4 survivors in `enclosure/cech_conflict.rs` (21 x2, 53, 54).
#[test]
fn cech_conflict_source_tag_and_tie_breaking_indices_are_pinned() {
    let s = SpecimenId::from_full_bytes([0x33; 32]);
    let a = SpecimenInterval::new(s, "tag-first", 5.0, 6.0).unwrap();
    assert_eq!(a.source_tag(), "tag-first");

    // Tie on max_lo (5.0 at indices 0 and 1): strict `>` keeps index 0 ("tag-first"), mutant `>=` picks 1.
    let b = SpecimenInterval::new(s, "tag-second", 5.0, 7.0).unwrap();
    let c = SpecimenInterval::new(s, "tag-low", 1.0, 2.0).unwrap();
    match detect_1d_conflict(&[a, b, c]) {
        CechOverlap::Conflict(w) => {
            assert_eq!(w.pair_indices(), (2, 0));
            assert_eq!(w.pair_tags(), ("tag-low", "tag-first"));
        }
        other => panic!("expected Conflict, got {other:?}"),
    }

    // Tie on min_hi (2.0 at indices 0 and 1): strict `<` keeps index 0 ("hi-first"), mutant `<=` picks 1.
    let h0 = SpecimenInterval::new(s, "hi-first", 1.0, 2.0).unwrap();
    let h1 = SpecimenInterval::new(s, "hi-second", 0.5, 2.0).unwrap();
    let h2 = SpecimenInterval::new(s, "high-only", 5.0, 6.0).unwrap();
    match detect_1d_conflict(&[h0, h1, h2]) {
        CechOverlap::Conflict(w) => {
            assert_eq!(w.pair_indices(), (0, 2));
            assert_eq!(w.pair_tags(), ("hi-first", "high-only"));
        }
        other => panic!("expected Conflict, got {other:?}"),
    }
}

/// Kills all 8 non-equivalent survivors in `enclosure/farkas.rs` (27 x2, 31 x2, 56, 62, 81 x2).
#[test]
fn farkas_dims_accessors_validation_and_zero_vertex_are_pinned() {
    // 2x3 matrix with feasible boundary vertex x = [0, 1, 0] (kills rows 27, cols 31, and xj < 0 -> <= / == at 81).
    let m = vec![
        vec![q(1, 1), q(1, 1), q(1, 1)],
        vec![q(-1, 1), q(0, 1), q(1, 1)],
    ];
    let d = vec![q(1, 1), q(0, 1)];
    let ver = verify_primal_simplex("scope-2x3", &m, &d, &[q(0, 1), q(1, 1), q(0, 1)]).unwrap();
    assert_eq!(ver.rows(), 2);
    assert_eq!(ver.cols(), 3);

    // Negative x entry (-1 != 0) kills xj < 0 -> == at 81.
    assert_eq!(
        verify_primal_simplex("scope-2x3", &m, &d, &[q(-1, 1), q(2, 1), q(0, 1)])
            .unwrap_err()
            .code,
        RefusalCode::VerifierDeny
    );

    // check_matrix_dims guards (56: || -> &&, 62: || -> &&).
    assert_eq!(
        verify_primal_simplex("   ", &m, &d, &[q(0, 1), q(1, 1), q(0, 1)])
            .unwrap_err()
            .code,
        RefusalCode::WitnessScope
    );
    assert_eq!(
        verify_primal_simplex("ok", &[], &[], &[]).unwrap_err().code,
        RefusalCode::WitnessScope
    );
    assert_eq!(
        verify_primal_simplex("ok", &m, &[q(1, 1)], &[q(0, 1), q(1, 1), q(0, 1)])
            .unwrap_err()
            .code,
        RefusalCode::WitnessScope
    );
    assert_eq!(
        verify_primal_simplex("ok", &[vec![]], &[q(0, 1)], &[]).unwrap_err().code,
        RefusalCode::WitnessScope
    );
    assert_eq!(
        verify_farkas_certificate(
            "ok",
            &[vec![q(1, 1), q(2, 1)], vec![q(1, 1)]],
            &[q(1, 1), q(1, 1)],
            &[q(1, 1), q(1, 1)],
        )
        .unwrap_err()
        .code,
        RefusalCode::WitnessScope
    );
}

/// Kills all 5 survivors in `verifier/evidence.rs` (40, 268, 282 x3) and the 1 survivor in `verifier/phase_tpd.rs` (42).
#[test]
fn evidence_observational_steps_timestamp_ties_and_zero_tpd_boundary_are_pinned() {
    let policy = PolicyFingerprint::current();
    let admitter = Admitter::new();
    let meas = measured("tg_dsc", 300.0, 9);

    // ChainStep::is_observational -> true (evidence.rs:40)
    let mut req_model = EvidenceRequest::new(
        DecisionKind::KObs,
        policy,
        &meas,
        ObservationUse::Reference,
        ProvenanceChain {
            root: ChainRoot::AuthenticatedAcquisition,
            steps: vec![ChainStep::Acquisition, ChainStep::ForwardPrediction],
        },
    );
    req_model.grade = DatasetGrade::OriginalRaw;
    assert_eq!(
        admitter.admit_evidence(&req_model).unwrap_err().code,
        RefusalCode::SyntheticProvenance
    );

    // Equal timestamps acquired_at == sealed_at (evidence.rs:268: < -> <=) and issued_at == sealed_at (282: < -> ==, <=).
    let body = [0xAB; 32];
    let seal = PredictionSeal {
        sealed_at: 100,
        body,
    };
    let make_scoring_req = |acquired_at: u64, nonce_body: [u8; 32], issued_at: u64| {
        let mut req = EvidenceRequest::new(
            DecisionKind::KObs,
            policy,
            &meas,
            ObservationUse::Scoring(Scoring {
                seal,
                ingested_at: 200,
                ledger_seq: 1,
                raw_checksum_ok: true,
                nonce: Some(SpecimenNonce {
                    derived_from: nonce_body,
                    issued_at,
                }),
                commitment: Some(AcquisitionCommitment {
                    author: CommitmentAuthor::Independent,
                    acquired_at,
                }),
            }),
            ProvenanceChain {
                root: ChainRoot::AuthenticatedAcquisition,
                steps: vec![ChainStep::Acquisition],
            },
        );
        req.grade = DatasetGrade::OriginalRaw;
        req
    };

    // Equal timestamps must NOT refuse SealAfterAcquisition or NoncePreseal; they reach NoAcquisitionCommitment.
    assert_eq!(
        admitter.admit_evidence(&make_scoring_req(100, body, 100)).unwrap_err().code,
        RefusalCode::NoAcquisitionCommitment
    );
    // Matching body with issued_at strictly before seal (99 < 100) must refuse NoncePreseal (kills 282 || -> &&, < -> ==).
    assert_eq!(
        admitter.admit_evidence(&make_scoring_req(100, body, 99)).unwrap_err().code,
        RefusalCode::NoncePreseal
    );
    // Wrong body with issued_at after seal (105 > 100) must refuse NoncePreseal (kills 282 || -> &&).
    assert_eq!(
        admitter.admit_evidence(&make_scoring_req(100, [0xCD; 32], 105)).unwrap_err().code,
        RefusalCode::NoncePreseal
    );

    // verifier/phase_tpd.rs:42 (`tpd.hi() < 0.0` -> `<= 0.0`) is provably equivalent under fs-ivl outward rounding
    // (every final `Interval::add` applies `next_up()`, and `-2^-1074` is unreachable from `i128` rationals).
    // Still pin that `TPD(phi_0; phi_0)` stays strictly positive on its upper bound and returns `NotProved`.
    let fh = FloryHuggins::new(
        &[RationalInterval::point(q(1, 1)), RationalInterval::point(q(1, 1))],
        &[RationalInterval::point(q(3, 1))],
    )
    .unwrap();
    let phi = Composition::new(vec![q(1, 2), q(1, 2)]).unwrap();
    match verify_tpd_instability(&fh, &phi, &phi).unwrap() {
        TpdWitnessVerdict::NotProved { tpd } => assert!(tpd.hi() > 0.0),
        other => panic!("TPD(phi_0; phi_0) must not certify instability, got {other:?}"),
    }
}
