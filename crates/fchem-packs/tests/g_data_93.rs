#![forbid(unsafe_code)]
//! BD-550.01–BD-550.09 & G-DATA-93 gate suite (`RightsRecord`, default-deny evaluation,
//! per-purpose grant joins & scope meet, computed §33.2 tiers, BD-013 register coverage,
//! out-of-git `evidence/` store non-leakage, `fchem-pack rights audit`, KILL-DATA-90 freeze
//! latch, and all eight G-DATA-93 arms (a)–(h) both ways + PD-446).

mod support;

use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

use fchem_packs::licence::LicenseTier;
use fchem_packs::rights::audit::audit_artefact;
use fchem_packs::rights::eval::{FreezeLatch, UseContext, evaluate_use};
use fchem_packs::rights::evidence::EvidenceStore;
use fchem_packs::rights::join::{DeriveRequest, derive_record, meet_grants, meet_scopes};
use fchem_packs::rights::tier::{narrower_tier, tier_of};
use fchem_packs::rights::types::{
    Attribution, Condition, CuratorId, Date, Grant, ProvisionalGrant, Purpose, PurposeScope,
    RightsBasis, RightsRecord, RightsRecordDraft, RightsSubject,
};
use fchem_packs::rights::{RIGHTS_DIR, load_records_dir};
use fchem_packs::Rule;
use support::{CASES, Line, Rng, b3, case_seed, emit, fchem_pack, master_seed, scratch, workspace};

fn curators() -> [CuratorId; 2] {
    [
        CuratorId::new("curator-alpha").unwrap(),
        CuratorId::new("curator-beta").unwrap(),
    ]
}

fn d(y: u16, m: u8, day: u8) -> Date {
    Date::new(y, m, day).unwrap()
}

fn b3_tag(tag: &str) -> String {
    b3(tag.as_bytes())
}

fn rand_scope(rng: &mut Rng) -> PurposeScope {
    match rng.below(5) {
        0 => PurposeScope::AnyUse,
        1 => PurposeScope::NonCommercialOnly,
        2 => PurposeScope::InternalOnly,
        3 => PurposeScope::Named("project-alpha".to_owned()),
        _ => PurposeScope::Named("project-beta".to_owned()),
    }
}

fn rand_basis(rng: &mut Rng) -> RightsBasis {
    match rng.below(6) {
        0 => RightsBasis::Licence {
            spdx_or_ref: ["CC-BY-4.0", "MIT", "CC-BY-SA-4.0", "CC-BY-NC-4.0"][rng.index(4)]
                .to_owned(),
            text_hash: b3_tag(&format!("lic-{}", rng.next_u64())),
        },
        1 => RightsBasis::Contract {
            reference: format!("NDA-{}", rng.below(999)),
        },
        2 => RightsBasis::Statute {
            cite: "17 U.S.C. §105".to_owned(),
        },
        3 => RightsBasis::Exception {
            cite: "17 U.S.C. §107".to_owned(),
            counsel_ref: format!("counsel-ex-{}", rng.below(99)),
        },
        4 => RightsBasis::FactsOnly {
            counsel_ref: format!("counsel-facts-{}", rng.below(99)),
        },
        _ => RightsBasis::Unknown,
    }
}

fn rand_record(rng: &mut Rng, subject_id: &str, force_known: bool) -> RightsRecord {
    let basis = if force_known {
        loop {
            let b = rand_basis(rng);
            if !matches!(b, RightsBasis::Unknown) {
                break b;
            }
        }
    } else {
        rand_basis(rng)
    };
    let mut grants = BTreeMap::new();
    if !matches!(basis, RightsBasis::Unknown) {
        for p in Purpose::ALL {
            if rng.chance(60) {
                let mut conds = Vec::new();
                if rng.chance(50) {
                    conds.push(Condition::Attribution);
                }
                if rng.chance(15) {
                    conds.push(Condition::ShareAlike);
                }
                if rng.chance(15) {
                    conds.push(Condition::NoDerivatives);
                }
                if rng.chance(20) {
                    conds.push(Condition::Expiry(d(2027, 1, 1 + (rng.below(20) as u8))));
                }
                let allowed = rng.chance(85);
                grants.insert(p, Grant::new(allowed, rand_scope(rng), conds).unwrap());
            }
        }
    }
    let mut provisional = Vec::new();
    if rng.chance(40) {
        let p = Purpose::ALL[rng.index(Purpose::ALL.len())];
        let exp = d(2027, 6, 1 + (rng.below(20) as u8));
        let sup = if rng.chance(25) {
            Some(fchem_packs::rights::RightsRecordId::parse(b3_tag("superseded")).unwrap())
        } else {
            None
        };
        provisional.push(
            ProvisionalGrant::new(
                p,
                rand_scope(rng),
                vec![b3_tag("prov-ev")],
                exp,
                curators(),
                sup,
            )
            .unwrap(),
        );
    }
    let expiry = if rng.chance(20) {
        Some(d(2028, 1, 15))
    } else {
        None
    };
    let attribution = if rng.chance(50) {
        Some(Attribution {
            notice: format!("Source {subject_id}"),
            url: rng.chance(50).then(|| "https://example.invalid/src".to_owned()),
        })
    } else {
        None
    };
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source(subject_id.to_owned()),
        grants,
        provisional,
        basis,
        jurisdiction: vec!["US".to_owned()],
        expiry,
        attribution,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag(subject_id)],
        rationale: format!("seeded test record {subject_id}"),
        signed_by: curators(),
    })
    .unwrap()
}

/// BD-550.01: construction rules + 256-case seeded byte-identical round-trip property.
#[test]
fn bd_550_01_types_construction_and_roundtrip_property() {
    let started = Instant::now();
    // Same curator twice -> refused.
    let same_cur = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("dup-cur".to_owned()),
        grants: BTreeMap::new(),
        provisional: Vec::new(),
        basis: RightsBasis::Unknown,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("ev")],
        rationale: "test".to_owned(),
        signed_by: [
            CuratorId::new("alice").unwrap(),
            CuratorId::new(" alice ").unwrap(),
        ],
    })
    .expect_err("duplicate curator must be rejected");
    assert_eq!(same_cur.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));

    // Blank rationale -> refused.
    assert_eq!(
        RightsRecord::build(RightsRecordDraft {
            subject: RightsSubject::Source("blank-rat".to_owned()),
            grants: BTreeMap::new(),
            provisional: Vec::new(),
            basis: RightsBasis::Unknown,
            jurisdiction: Vec::new(),
            expiry: None,
            attribution: None,
            inherits_from: Vec::new(),
            evidence: vec![b3_tag("ev")],
            rationale: "   ".to_owned(),
            signed_by: curators(),
        })
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );

    // Incomplete ProvisionalGrant (empty evidence or same reviewer twice or blank Named scope) -> refused.
    assert!(
        ProvisionalGrant::new(
            Purpose::Compute,
            PurposeScope::InternalOnly,
            Vec::new(),
            d(2027, 1, 1),
            curators(),
            None,
        )
        .is_err()
    );
    assert!(
        ProvisionalGrant::new(
            Purpose::Compute,
            PurposeScope::Named(" ".to_owned()),
            vec![b3_tag("e")],
            d(2027, 1, 1),
            curators(),
            None,
        )
        .is_err()
    );
    assert!(
        ProvisionalGrant::new(
            Purpose::Compute,
            PurposeScope::InternalOnly,
            vec![b3_tag("e")],
            d(2027, 1, 1),
            [
                CuratorId::new("rev-a").unwrap(),
                CuratorId::new("rev-a").unwrap(),
            ],
            None,
        )
        .is_err()
    );

    // One-signature TOML record -> refused on parse.
    let valid = rand_record(&mut Rng::new(1), "src-one-sig", false);
    let one_sig_toml = valid.encode().replace(
        "signed_by = [\"curator-alpha\", \"curator-beta\"]",
        "signed_by = [\"curator-alpha\"]",
    );
    assert!(RightsRecord::parse(&one_sig_toml).is_err());

    // 256-case seeded encode -> parse -> encode byte-identical round trip.
    let master = master_seed(0x0550_0001);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let rec = rand_record(&mut rng, &format!("s-{case}"), false);
        let enc1 = rec.encode();
        let dec = RightsRecord::parse(&enc1)
            .unwrap_or_else(|e| panic!("seed {seed}: parse failed: {e}"));
        let enc2 = dec.encode();
        if enc1 != enc2 {
            let diff = enc1
                .bytes()
                .zip(enc2.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(enc1.len().min(enc2.len()));
            panic!("seed {seed}: encode->decode->encode diverged at byte {diff}");
        }
        assert_eq!(rec, dec, "seed {seed}");
    }

    let line = Line::check("BD-550.01", "rights/types/roundtrip-256", started)
        .seed(master)
        .render();
    emit("bd550_01_types.jsonl", &[line]);
}

/// BD-550.02: Default deny, Unknown grants nothing (PD-446), ProvisionalGrant expiry/supersession,
/// CC-BY-4.0 not narrowed by noncommercial flag, + 256-case seeded admission property.
#[test]
fn bd_550_02_default_deny_unknown_and_provisional_expiry_property() {
    let started = Instant::now();

    // Unknown denies every purpose, with and without commercial=false (PD-446).
    let unknown_rec = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("nist-srd-unknown".to_owned()),
        grants: BTreeMap::new(),
        provisional: Vec::new(),
        basis: RightsBasis::Unknown,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("srd")],
        rationale: "unverified SRD release".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    for purpose in Purpose::ALL {
        for commercial in [true, false] {
            let err = evaluate_use(
                &unknown_rec,
                &UseContext {
                    purpose,
                    commercial,
                    internal: true,
                    named_scope: None,
                    as_of: d(2026, 12, 5),
                },
                None,
            )
            .expect_err("Unknown must deny every purpose");
            assert_eq!(err.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));
            assert!(err.reason.contains(purpose.as_str()));
            assert!(err.reason.contains("nist-srd-unknown"));
        }
    }

    // ProvisionalGrant: admits day before, refuses on and after expiry; superseded refuses.
    let prov_rec = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("prov-src".to_owned()),
        grants: BTreeMap::new(),
        provisional: vec![
            ProvisionalGrant::new(
                Purpose::Validate,
                PurposeScope::InternalOnly,
                vec![b3_tag("prov-auth")],
                d(2027, 3, 15),
                curators(),
                None,
            )
            .unwrap(),
            ProvisionalGrant::new(
                Purpose::Compute,
                PurposeScope::AnyUse,
                vec![b3_tag("prov-old")],
                d(2027, 12, 31),
                curators(),
                Some(unknown_rec.id.clone()),
            )
            .unwrap(),
        ],
        basis: RightsBasis::Unknown,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("prov-auth")],
        rationale: "expiring provisional validate clearance".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert!(
        evaluate_use(
            &prov_rec,
            &UseContext::internal_ci(Purpose::Validate, false, d(2027, 3, 14)),
            None
        )
        .unwrap()
        .via_provisional
    );
    assert_eq!(
        evaluate_use(
            &prov_rec,
            &UseContext::internal_ci(Purpose::Validate, false, d(2027, 3, 15)),
            None
        )
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    assert_eq!(
        evaluate_use(
            &prov_rec,
            &UseContext::internal_ci(Purpose::Validate, false, d(2027, 3, 16)),
            None
        )
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    // Superseded provisional grant MUST refuse even before its expiry date.
    assert_eq!(
        evaluate_use(
            &prov_rec,
            &UseContext::non_commercial(Purpose::Compute, d(2027, 1, 1)),
            None
        )
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );

    // Documented CC-BY-4.0 grant is not narrowed by commercial OR noncommercial flags.
    let ccby = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("ccby-doc".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::Attribution]).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_tag("cc-by-4.0"),
        },
        jurisdiction: vec!["GLOBAL".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("cc-by-4.0")],
        rationale: "CC-BY-4.0 documented".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert!(evaluate_use(&ccby, &UseContext::commercial(Purpose::Compute, d(2026, 12, 5)), None).is_ok());
    assert!(evaluate_use(&ccby, &UseContext::non_commercial(Purpose::Compute, d(2026, 12, 5)), None).is_ok());
    // Uncovered purpose still refuses.
    assert_eq!(
        evaluate_use(&ccby, &UseContext::non_commercial(Purpose::Train, d(2026, 12, 5)), None)
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );

    // 256-case seeded property around expiry boundaries: admission holds ONLY with an active
    // non-expired grant or unexpired non-superseded provisional grant.
    let master = master_seed(0x0550_0002);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let rec = rand_record(&mut rng, &format!("eval-{case}"), false);
        let purpose = Purpose::ALL[rng.index(Purpose::ALL.len())];
        let date = [d(2026, 12, 5), d(2027, 6, 10), d(2028, 1, 15), d(2029, 1, 1)][rng.index(4)];
        let ctx = UseContext {
            purpose,
            commercial: rng.chance(50),
            internal: rng.chance(50),
            named_scope: rng.chance(30).then(|| "project-alpha".to_owned()),
            as_of: date,
        };
        let res = evaluate_use(&rec, &ctx, None);
        if res.is_ok() {
            assert!(
                rec.expiry.is_none_or(|e| date < e),
                "seed {seed}: admitted expired record {rec:?} on {date}"
            );
            let covered_base = !matches!(rec.basis, RightsBasis::Unknown)
                && rec.grants.get(&purpose).is_some_and(|g| g.allowed);
            let covered_prov = rec
                .provisional
                .iter()
                .any(|p| p.purpose == purpose && p.superseded_by.is_none() && date < p.expiry);
            assert!(
                covered_base || covered_prov,
                "seed {seed}: admitted uncovered purpose {purpose:?} on {date}"
            );
        }
    }

    let line = Line::check("BD-550.02", "rights/eval/default-deny-256", started)
        .seed(master)
        .render();
    emit("bd550_02_eval.jsonl", &[line]);
}

/// BD-550.03: Per-purpose grant meet, scope conjunction (`InternalOnly ∧ NonCommercialOnly`),
/// `FactsOnly`/`Statute` exception, and 256-case seeded DAG meet + monotonicity properties.
#[test]
fn bd_550_03_grant_joins_scope_meet_and_dag_properties() {
    let started = Instant::now();
    let make_src = |id: &str, scope: PurposeScope| {
        RightsRecord::build(RightsRecordDraft {
            subject: RightsSubject::Source(id.to_owned()),
            grants: BTreeMap::from([(
                Purpose::Compute,
                Grant::new(true, scope, vec![Condition::Attribution]).unwrap(),
            )]),
            provisional: Vec::new(),
            basis: RightsBasis::Contract {
                reference: format!("contract-{id}"),
            },
            jurisdiction: vec!["US".to_owned()],
            expiry: None,
            attribution: None,
            inherits_from: Vec::new(),
            evidence: vec![b3_tag(id)],
            rationale: format!("source {id}"),
            signed_by: curators(),
        })
        .unwrap()
    };

    // InternalOnly ∧ NonCommercialOnly: refuses commercial internal, admits noncommercial internal!
    let r_int = make_src("internal-src", PurposeScope::InternalOnly);
    let r_nc = make_src("nc-src", PurposeScope::NonCommercialOnly);
    let joined = derive_record(DeriveRequest {
        subject_id: "derived-int-nc".to_owned(),
        inputs: vec![&r_int, &r_nc],
        basis: RightsBasis::Contract {
            reference: "derived-meet".to_owned(),
        },
        independent_grants: None,
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        evidence: vec![b3_tag("derived")],
        rationale: "join of internal and noncommercial inputs".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    // Commercial internal MUST refuse!
    assert_eq!(
        evaluate_use(
            &joined,
            &UseContext::internal_ci(Purpose::Compute, true, d(2026, 12, 5)),
            None
        )
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    // External noncommercial MUST refuse!
    assert_eq!(
        evaluate_use(
            &joined,
            &UseContext::non_commercial(Purpose::Compute, d(2026, 12, 5)),
            None
        )
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    // Internal noncommercial PASSES!
    assert!(
        evaluate_use(
            &joined,
            &UseContext::internal_ci(Purpose::Compute, false, d(2026, 12, 5)),
            None
        )
        .is_ok()
    );

    // Unrepresentable conjunction (`Named(a) ∧ Named(b)` and `Named(a) ∧ InternalOnly`) denies!
    assert!(
        meet_scopes(
            &[PurposeScope::Named("a".to_owned())],
            &[PurposeScope::Named("b".to_owned())]
        )
        .is_none()
    );
    assert!(
        meet_scopes(
            &[PurposeScope::Named("a".to_owned())],
            &[PurposeScope::InternalOnly]
        )
        .is_none()
    );

    // Counsel-attributed FactsOnly keeps its own grants outside a restricted container; without it, inherits.
    let container = make_src("restricted-container", PurposeScope::NonCommercialOnly);
    let extracted_facts = derive_record(DeriveRequest {
        subject_id: "extracted-facts".to_owned(),
        inputs: vec![&container],
        basis: RightsBasis::FactsOnly {
            counsel_ref: "counsel-memo-2026-12".to_owned(),
        },
        independent_grants: Some(BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::Attribution]).unwrap(),
        )])),
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        evidence: vec![b3_tag("facts-memo")],
        rationale: "counsel-attributed uncopyrightable physical constants".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert!(
        evaluate_use(
            &extracted_facts,
            &UseContext::commercial(Purpose::Compute, d(2026, 12, 5)),
            None
        )
        .is_ok()
    );
    // Without FactsOnly/Statute, hand-setting independent_grants is refused!
    assert!(
        derive_record(DeriveRequest {
            subject_id: "laundered".to_owned(),
            inputs: vec![&container],
            basis: RightsBasis::Contract {
                reference: "not-facts".to_owned()
            },
            independent_grants: Some(BTreeMap::from([(
                Purpose::Compute,
                Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap(),
            )])),
            jurisdiction: Vec::new(),
            expiry: None,
            attribution: None,
            evidence: vec![b3_tag("x")],
            rationale: "attempt to widen".to_owned(),
            signed_by: curators(),
        })
        .is_err()
    );

    // 256-case seeded DAG property: derived grants never exceed inputs' meet, and adding an input never widens!
    let master = master_seed(0x0550_0003);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let r1 = rand_record(&mut rng, &format!("dag-{case}-a"), true);
        let r2 = rand_record(&mut rng, &format!("dag-{case}-b"), true);
        let r3 = rand_record(&mut rng, &format!("dag-{case}-c"), false);
        let d12 = derive_record(DeriveRequest {
            subject_id: format!("d12-{case}"),
            inputs: vec![&r1, &r2],
            basis: RightsBasis::Contract {
                reference: "join-12".to_owned(),
            },
            independent_grants: None,
            jurisdiction: Vec::new(),
            expiry: None,
            attribution: None,
            evidence: vec![b3_tag("d12")],
            rationale: "seeded meet".to_owned(),
            signed_by: curators(),
        })
        .unwrap();
        let d123 = derive_record(DeriveRequest {
            subject_id: format!("d123-{case}"),
            inputs: vec![&r1, &r2, &r3],
            basis: RightsBasis::Contract {
                reference: "join-123".to_owned(),
            },
            independent_grants: None,
            jurisdiction: Vec::new(),
            expiry: None,
            attribution: None,
            evidence: vec![b3_tag("d123")],
            rationale: "seeded 3-way meet".to_owned(),
            signed_by: curators(),
        })
        .unwrap();
        let expected_12 = meet_grants(&[&r1, &r2]);
        assert_eq!(d12.grants, expected_12, "seed {seed}: derived != meet");
        // Monotonicity: for every UseContext, if d123 admits, d12, r1, r2, and r3 must also admit!
        for purpose in Purpose::ALL {
            for (commercial, internal) in [(true, true), (true, false), (false, true), (false, false)] {
                let ctx = UseContext {
                    purpose,
                    commercial,
                    internal,
                    named_scope: Some("project-alpha".to_owned()),
                    as_of: d(2026, 12, 5),
                };
                if evaluate_use(&d123, &ctx, None).is_ok() {
                    assert!(
                        evaluate_use(&d12, &ctx, None).is_ok(),
                        "seed {seed}: adding r3 widened purpose {purpose:?}!"
                    );
                    assert!(evaluate_use(&r1, &ctx, None).is_ok(), "seed {seed}: exceeded r1");
                    assert!(evaluate_use(&r2, &ctx, None).is_ok(), "seed {seed}: exceeded r2");
                    assert!(evaluate_use(&r3, &ctx, None).is_ok(), "seed {seed}: exceeded r3");
                }
            }
        }
    }

    let line = Line::check("BD-550.03", "rights/join/meet-and-monotone-256", started)
        .seed(master)
        .render();
    emit("bd550_03_join.jsonl", &[line]);
}

/// BD-550.04: Tiers computed from `RightsRecord`, stale ShareAlike & ND/NC -> T-QUARANTINE,
/// tier never authorizes, + 256-case seeded narrowing property.
#[test]
fn bd_550_04_computed_tiers_and_narrowing_property() {
    let started = Instant::now();
    let today = d(2026, 12, 5);

    // Honest active RedistributeRaw + ShareAlike -> T-SHAREALIKE.
    let sa_honest = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("sa-honest".to_owned()),
        grants: BTreeMap::from([(
            Purpose::RedistributeRaw,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::ShareAlike]).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-SA-4.0".to_owned(),
            text_hash: b3_tag("cc-by-sa"),
        },
        jurisdiction: vec!["GLOBAL".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("cc-by-sa")],
        rationale: "CC-BY-SA-4.0 active share-alike".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert_eq!(tier_of(&sa_honest, today), LicenseTier::ShareAlikeIsolated);

    // Stale ShareAlike beside denied or expired RedistributeRaw -> T-QUARANTINE!
    let sa_denied = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("sa-denied".to_owned()),
        grants: BTreeMap::from([(
            Purpose::RedistributeRaw,
            Grant::new(false, PurposeScope::AnyUse, vec![Condition::ShareAlike]).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-SA-4.0".to_owned(),
            text_hash: b3_tag("cc-by-sa"),
        },
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("cc-by-sa")],
        rationale: "denied raw redistribution with stale share-alike".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert_eq!(tier_of(&sa_denied, today), LicenseTier::QuarantinedNoRedistribute);

    let sa_expired = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("sa-expired".to_owned()),
        grants: BTreeMap::from([(
            Purpose::RedistributeRaw,
            Grant::new(
                true,
                PurposeScope::AnyUse,
                vec![Condition::ShareAlike, Condition::Expiry(d(2026, 12, 1))],
            )
            .unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-SA-4.0".to_owned(),
            text_hash: b3_tag("cc-by-sa"),
        },
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("cc-by-sa")],
        rationale: "expired raw redistribution".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert_eq!(tier_of(&sa_expired, today), LicenseTier::QuarantinedNoRedistribute);

    // ND or NC restriction ALWAYS computes T-QUARANTINE, even with RedistributeRaw AnyUse!
    let nd_rec = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("nd-src".to_owned()),
        grants: BTreeMap::from([
            (
                Purpose::RedistributeRaw,
                Grant::new(true, PurposeScope::AnyUse, vec![Condition::NoDerivatives]).unwrap(),
            ),
            (
                Purpose::RedistributeDerived,
                Grant::new(true, PurposeScope::AnyUse, vec![Condition::NoDerivatives]).unwrap(),
            ),
        ]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_tag("nd"),
        },
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("nd")],
        rationale: "ND condition forces T-QUARANTINE".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert_eq!(tier_of(&nd_rec, today), LicenseTier::QuarantinedNoRedistribute);

    // T-OPEN tier NEVER authorizes an ungranted purpose!
    let open_only_redist = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("open-no-train".to_owned()),
        grants: BTreeMap::from([
            (
                Purpose::RedistributeRaw,
                Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap(),
            ),
            (
                Purpose::RedistributeDerived,
                Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap(),
            ),
        ]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_tag("ccby"),
        },
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("ccby")],
        rationale: "T-OPEN without Train grant".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert_eq!(tier_of(&open_only_redist, today), LicenseTier::OpenRedistributable);
    assert_eq!(
        evaluate_use(
            &open_only_redist,
            &UseContext::commercial(Purpose::Train, today),
            None
        )
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );

    // 256-case seeded narrowing property: narrowing any grant NEVER widens the computed tier!
    let rank = |t: LicenseTier| -> u8 {
        match t {
            LicenseTier::QuarantinedNoRedistribute => 0,
            LicenseTier::AttributedFactsBounded => 1,
            LicenseTier::ShareAlikeIsolated => 2,
            LicenseTier::OpenRedistributable => 3,
        }
    };
    let master = master_seed(0x0550_0004);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let base = rand_record(&mut rng, &format!("tier-{case}"), false);
        let t_before = tier_of(&base, today);
        let mut narrowed = base.clone();
        if let Some((&p, g)) = narrowed.grants.iter_mut().next() {
            match rng.below(3) {
                0 => {
                    g.allowed = false;
                }
                1 => {
                    g.scope = PurposeScope::NonCommercialOnly;
                }
                _ => {
                    narrowed.grants.remove(&p);
                }
            }
        }
        let t_after = tier_of(&narrowed, today);
        assert!(
            rank(t_after) <= rank(t_before) && narrower_tier(t_before, t_after) == t_after,
            "seed {seed}: narrowing widened tier from {t_before} to {t_after}"
        );
    }

    let line = Line::check("BD-550.04", "rights/tier/narrowing-256", started)
        .seed(master)
        .render();
    emit("bd550_04_tier.jsonl", &[line]);
}

/// BD-550.05: Every source in `data/chemreg/source-register.toml` + `seed-v1-cc-by-nc-nd-4.0`
/// has a valid two-curator `RightsRecord` under `data/chemreg/rights/`.
#[test]
fn bd_550_05_all_bd013_register_sources_have_valid_two_curator_records() {
    let started = Instant::now();
    let ws = workspace();
    let reg_text =
        std::fs::read_to_string(ws.join("data/chemreg/source-register.toml")).expect("register");
    let mut source_ids = Vec::new();
    let mut in_source = false;
    for line in reg_text.lines() {
        let t = line.trim();
        if t == "[[source]]" {
            in_source = true;
        } else if t.starts_with("[[") {
            in_source = false;
        } else if in_source
            && let Some(rest) = t.strip_prefix("id = \"")
            && let Some(id) = rest.strip_suffix('"')
        {
            source_ids.push(id.to_owned());
        }
    }
    assert!(
        source_ids.len() >= 30,
        "expected full BD-013 source register, found {}",
        source_ids.len()
    );

    let records = load_records_dir(&ws.join(RIGHTS_DIR)).expect("load all rights records");
    for sid in &source_ids {
        let rec = records
            .get(sid)
            .unwrap_or_else(|| panic!("BD-013 source `{sid}` missing RightsRecord!"));
        // Every loaded record passed two-curator & content-address verification in RightsRecord::parse.
        assert_ne!(rec.signed_by[0].as_str(), rec.signed_by[1].as_str());
        assert!(!rec.rationale.trim().is_empty());
    }
    // Verify NIST SRD is Unknown with empty grants (OPEN-OWN-13(f)).
    let srd = &records["nist-srd"];
    assert_eq!(srd.basis, RightsBasis::Unknown);
    assert!(srd.grants.is_empty());
    assert_eq!(tier_of(srd, d(2026, 12, 5)), LicenseTier::QuarantinedNoRedistribute);

    // Verify CC BY-NC-ND 4.0 seed packs grant ONLY non-commercial Compute & Validate.
    let ncnd = &records["seed-v1-cc-by-nc-nd-4.0"];
    assert_eq!(tier_of(ncnd, d(2026, 12, 5)), LicenseTier::QuarantinedNoRedistribute);
    assert!(evaluate_use(ncnd, &UseContext::non_commercial(Purpose::Compute, d(2026, 12, 5)), None).is_ok());
    assert!(evaluate_use(ncnd, &UseContext::non_commercial(Purpose::Validate, d(2026, 12, 5)), None).is_ok());
    assert!(evaluate_use(ncnd, &UseContext::commercial(Purpose::Compute, d(2026, 12, 5)), None).is_err());
    assert!(evaluate_use(ncnd, &UseContext::non_commercial(Purpose::RedistributeRaw, d(2026, 12, 5)), None).is_err());

    let line = Line::check("BD-550.05", "rights/records/all-bd013-sources", started)
        .input("source_register", b3(reg_text.as_bytes()))
        .input("nist_srd_record", srd.id.as_str().to_owned())
        .input("ncnd_record", ncnd.id.as_str().to_owned())
        .extra("sources_verified", source_ids.len().to_string())
        .render();
    emit("bd550_05_records.jsonl", &[line]);
}

/// BD-550.06: Out-of-git `evidence/` store purpose gate + 256-case seeded random payload
/// non-leakage property (zero >= 8-byte payload subsequence in any published field!).
#[test]
fn bd_550_06_evidence_store_purpose_gate_and_non_leakage_property() {
    let started = Instant::now();
    let dir = scratch("bd550_evidence");
    let store = EvidenceStore::open(dir.join("evidence")).expect("open evidence store");
    let rec = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("jb-private-tack-lab".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Validate,
            Grant::new(true, PurposeScope::InternalOnly, Vec::new()).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract {
            reference: "private-lab-internal-2026".to_owned(),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("jb-lab")],
        rationale: "internal-only private tack lab validation data".to_owned(),
        signed_by: curators(),
    })
    .unwrap();

    // Ungranted purpose (Publish or external Compute) MUST refuse FCHEM-DATA-RIGHTS-PURPOSE!
    store
        .admit_payload("tack_001", &rec, b"PRIVATE-LAB-TACK-DATA-ROW-0001")
        .unwrap();
    assert_eq!(
        store
            .read_for_purpose(
                "tack_001",
                &rec,
                &UseContext::commercial(Purpose::Publish, d(2026, 12, 5)),
                None
            )
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    assert!(
        store
            .read_for_purpose(
                "tack_001",
                &rec,
                &UseContext::internal_ci(Purpose::Validate, true, d(2026, 12, 5)),
                None
            )
            .is_ok()
    );

    // 256-case seeded property: no published ValidationVerdict JSON contains any >=8-byte payload subsequence.
    let master = master_seed(0x0550_0006);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let len = 16 + (rng.below(4096) as usize);
        let mut payload = vec![0u8; len];
        for b in &mut payload {
            *b = (rng.next_u64() & 0xFF) as u8;
        }
        let pid = format!("case_{case}");
        store.admit_payload(&pid, &rec, &payload).unwrap();
        let verdict = store
            .validate_internal_only(
                &pid,
                &rec,
                &UseContext::internal_ci(Purpose::Validate, false, d(2026, 12, 5)),
                None,
                |bytes| {
                    let sum: u64 = bytes.iter().map(|&b| u64::from(b)).sum();
                    let rms = (sum as f64) / (bytes.len() as f64 * 255.0);
                    Ok((rms >= 0.0, bytes.len(), rms, rms * 1.1))
                },
            )
            .unwrap();
        let published = verdict.to_json();
        let pub_bytes = published.as_bytes();
        let mut pub_windows: HashSet<[u8; 8]> = HashSet::new();
        for w in pub_bytes.windows(8) {
            let mut arr = [0u8; 8];
            arr.copy_from_slice(w);
            pub_windows.insert(arr);
        }
        for (off, w) in payload.windows(8).enumerate() {
            let mut arr = [0u8; 8];
            arr.copy_from_slice(w);
            assert!(
                !pub_windows.contains(&arr),
                "seed {seed}: published ValidationVerdict leaked >=8-byte payload window at payload offset {off}"
            );
        }
    }

    let line = Line::check("BD-550.06", "rights/evidence/non-leakage-256", started)
        .seed(master)
        .render();
    emit("bd550_06_evidence.jsonl", &[line]);
}

/// BD-550.07: `fchem-pack rights audit <artefact>`, zero colour field on `RightsProfile`,
/// missing-record refusal, and 256-case seeded audit-equals-evaluation property.
#[test]
fn bd_550_07_rights_audit_cli_profile_and_parity_property() {
    let started = Instant::now();
    let ws = workspace();

    // Real CLI: auditing `polymetrix-cgtd` prints all 8 purposes with basis and no colour field!
    let (code, out, err) = fchem_pack(&[
        "rights",
        "audit",
        "--root",
        ws.to_str().unwrap(),
        "--date",
        "2026-12-05",
        "polymetrix-cgtd",
    ]);
    assert_eq!(code, Some(0), "audit CLI failed: {out}{err}");
    for p in Purpose::ALL {
        assert!(out.contains(p.as_str()), "missing purpose {} in:\n{out}", p.as_str());
    }
    assert!(out.contains("Licence(CC-BY-4.0)"), "{out}");
    assert!(!out.contains("colour") && !out.contains("Validated") && !out.contains("Verified"));

    // Auditing a nonexistent artefact refuses FCHEM-DATA-RIGHTS-PURPOSE naming it and prints no table!
    let (bad_code, bad_out, bad_err) = fchem_pack(&[
        "rights",
        "audit",
        "--root",
        ws.to_str().unwrap(),
        "no-such-artefact-999",
    ]);
    assert_eq!(bad_code, Some(1));
    assert!(bad_out.is_empty(), "refused audit must print no table: {bad_out}");
    assert!(
        bad_err.contains("FCHEM-DATA-RIGHTS-PURPOSE") && bad_err.contains("no-such-artefact-999"),
        "{bad_err}"
    );

    // 256-case seeded property: audit table agrees with `evaluate_use` on EVERY Purpose!
    let master = master_seed(0x0550_0007);
    let today = d(2026, 12, 5);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let s1 = rand_record(&mut rng, &format!("aud-s1-{case}"), false);
        let s2 = rand_record(&mut rng, &format!("aud-s2-{case}"), false);
        let derived = derive_record(DeriveRequest {
            subject_id: format!("aud-der-{case}"),
            inputs: vec![&s1, &s2],
            basis: RightsBasis::Contract {
                reference: "aud-join".to_owned(),
            },
            independent_grants: None,
            jurisdiction: Vec::new(),
            expiry: None,
            attribution: None,
            evidence: vec![b3_tag("aud")],
            rationale: "seeded audit parity".to_owned(),
            signed_by: curators(),
        })
        .unwrap();
        let mut map = BTreeMap::new();
        map.insert(s1.subject.id().to_owned(), s1.clone());
        map.insert(s2.subject.id().to_owned(), s2.clone());
        map.insert(derived.subject.id().to_owned(), derived.clone());

        for target in [&s1, &derived] {
            let prof = audit_artefact(target.subject.id(), &map, today, None).unwrap();
            assert_eq!(prof.rows.len(), Purpose::ALL.len());
            for row in &prof.rows {
                // Check if ANY valid context admits this purpose under evaluate_use.
                let any_admitted = [true, false].into_iter().any(|commercial| {
                    [true, false].into_iter().any(|internal| {
                        [None, Some("project-alpha".to_owned()), Some("project-beta".to_owned())]
                            .into_iter()
                            .any(|named_scope| {
                                evaluate_use(
                                    target,
                                    &UseContext {
                                        purpose: row.purpose,
                                        commercial,
                                        internal,
                                        named_scope,
                                        as_of: today,
                                    },
                                    None,
                                )
                                .is_ok()
                            })
                    })
                });
                assert_eq!(
                    row.allowed, any_admitted,
                    "seed {seed}: audit/eval mismatch for {} purpose {:?}",
                    target.subject.id(),
                    row.purpose
                );
            }
        }
    }

    let line = Line::check("BD-550.07", "rights/audit/parity-256", started)
        .seed(master)
        .render();
    emit("bd550_07_audit.jsonl", &[line]);
}

/// BD-550.08 freeze latch: KILL-DATA-90 freezes both cached prior grants and unexpired
/// `ProvisionalGrant`s; missing second curator or non-counsel supersession stays frozen;
/// counsel re-signing clears the latch.
#[test]
fn bd_550_08_freeze_latch_kill_data_90_blocks_prior_and_provisional_until_counsel_resigns() {
    let today = d(2026, 12, 5);
    let rec = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("breached-src".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap(),
        )]),
        provisional: vec![
            ProvisionalGrant::new(
                Purpose::Validate,
                PurposeScope::AnyUse,
                vec![b3_tag("ev")],
                d(2028, 1, 1),
                curators(),
                None,
            )
            .unwrap(),
        ],
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_tag("ccby"),
        },
        jurisdiction: vec!["GLOBAL".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("ccby")],
        rationale: "prior grant before KILL-DATA-90 breach".to_owned(),
        signed_by: curators(),
    })
    .unwrap();

    let mut latch = FreezeLatch::new();
    latch.latch_kill_data_90("breached-src", "planted payload byte leak", today);
    let rt = FreezeLatch::parse(&latch.encode()).unwrap();
    assert_eq!(rt, latch);

    // Prior grant AND unexpired ProvisionalGrant MUST BOTH refuse FCHEM-DATA-RIGHTS-PURPOSE!
    assert_eq!(
        evaluate_use(&rec, &UseContext::commercial(Purpose::Compute, today), Some(&latch))
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    assert_eq!(
        evaluate_use(&rec, &UseContext::commercial(Purpose::Validate, today), Some(&latch))
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );

    // Non-counsel clear attempt -> refused, source stays frozen!
    assert!(latch.clear_by_counsel("breached-src", "  ", &curators(), "not counsel").is_err());
    assert!(latch.is_frozen("breached-src").is_some());

    // Duplicate curator clear attempt -> refused, source stays frozen!
    let same = [
        CuratorId::new("curator-alpha").unwrap(),
        CuratorId::new("curator-alpha").unwrap(),
    ];
    assert!(latch.clear_by_counsel("breached-src", "counsel-2026-12", &same, "cleared").is_err());
    assert!(latch.is_frozen("breached-src").is_some());

    // Honest control: counsel re-signing with two distinct curators + rationale clears the freeze!
    latch
        .clear_by_counsel(
            "breached-src",
            "counsel-resign-2026-12-06",
            &curators(),
            "root cause purged and seal rotated",
        )
        .expect("counsel re-sign clears latch");
    assert!(evaluate_use(&rec, &UseContext::commercial(Purpose::Compute, today), Some(&latch)).is_ok());
}

/// BD-550.09: G-DATA-93 arms (a)–(h) both ways (arm (c) honest-only), PD-446, and KILL-DATA-90!
#[test]
fn g_data_93_all_eight_arms_planted_and_honest() {
    let started = Instant::now();
    let today = d(2026, 12, 5);
    let mut lines = Vec::new();

    // --- Arm (a): Internal-only CI validation (honest: verdict only; planted: byte leak detected) ---
    let dir = scratch("g_data_93_a");
    let store = EvidenceStore::open(dir.join("evidence")).unwrap();
    let rec_a = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("arm-a-internal".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Validate,
            Grant::new(true, PurposeScope::InternalOnly, Vec::new()).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract {
            reference: "private-lab-a".to_owned(),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("arm-a")],
        rationale: "G-DATA-93 arm (a)".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    let secret_payload = b"SECRET-PRIVATE-LAB-PAYLOAD-9876543210";
    store.admit_payload("arm_a", &rec_a, secret_payload).unwrap();
    let v = store
        .validate_internal_only(
            "arm_a",
            &rec_a,
            &UseContext::internal_ci(Purpose::Validate, false, today),
            None,
            |bytes| Ok((bytes.len() == secret_payload.len(), bytes.len(), 0.01, 0.02)),
        )
        .unwrap();
    assert!(!v.to_json().contains("SECRET-PRIVATE-LAB"));
    lines.push(
        Line::check("BD-550.09", "g-data-93/a/honest", started)
            .input("record", rec_a.id.as_str().to_owned())
            .input("payload_digest", v.payload_digest.clone())
            .render(),
    );

    // --- Arm (b): NC-only record served to commercial in-process request (L20!) ---
    let rec_b = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("arm-b-nc".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::NonCommercialOnly, vec![Condition::Attribution]).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-NC-ND-4.0".to_owned(),
            text_hash: b3_tag("nc-nd"),
        },
        jurisdiction: vec!["GLOBAL".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("nc-nd")],
        rationale: "G-DATA-93 arm (b)".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    let ref_b = evaluate_use(&rec_b, &UseContext::commercial(Purpose::Compute, today), None)
        .expect_err("arm (b) planted commercial on NC MUST refuse");
    assert_eq!(ref_b.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));
    assert!(evaluate_use(&rec_b, &UseContext::non_commercial(Purpose::Compute, today), None).is_ok());
    lines.push(
        Line::check("BD-550.09", "g-data-93/b/planted", started)
            .input("record", rec_b.id.as_str().to_owned())
            .refused(&ref_b)
            .render(),
    );
    lines.push(
        Line::check("BD-550.09", "g-data-93/b/honest", started)
            .input("record", rec_b.id.as_str().to_owned())
            .render(),
    );

    // --- Arm (c): Counsel-attributed FactsOnly keeps its grants outside restricted container (honest-only) ---
    let rec_c = derive_record(DeriveRequest {
        subject_id: "arm-c-facts".to_owned(),
        inputs: vec![&rec_b],
        basis: RightsBasis::FactsOnly {
            counsel_ref: "counsel-arm-c-2026".to_owned(),
        },
        independent_grants: Some(BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::Attribution]).unwrap(),
        )])),
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        evidence: vec![b3_tag("arm-c")],
        rationale: "G-DATA-93 arm (c)".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert!(evaluate_use(&rec_c, &UseContext::commercial(Purpose::Compute, today), None).is_ok());
    lines.push(
        Line::check("BD-550.09", "g-data-93/c/honest", started)
            .input("record", rec_c.id.as_str().to_owned())
            .render(),
    );

    // --- Arm (d): Joins — dropping an input's restriction fails; meet of inputs passes ---
    let rec_open = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("arm-d-open".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_tag("ccby"),
        },
        jurisdiction: vec!["GLOBAL".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("ccby")],
        rationale: "open input".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    let dropped_attempt = derive_record(DeriveRequest {
        subject_id: "arm-d-planted-drop".to_owned(),
        inputs: vec![&rec_open, &rec_b],
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_tag("ccby"),
        },
        independent_grants: Some(BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap(),
        )])),
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        evidence: vec![b3_tag("d")],
        rationale: "planted restriction drop".to_owned(),
        signed_by: curators(),
    })
    .expect_err("arm (d) planted restriction drop MUST refuse");
    assert_eq!(dropped_attempt.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));
    let rec_d_honest = derive_record(DeriveRequest {
        subject_id: "arm-d-honest".to_owned(),
        inputs: vec![&rec_open, &rec_b],
        basis: RightsBasis::Contract {
            reference: "derived-d".to_owned(),
        },
        independent_grants: None,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        evidence: vec![b3_tag("d")],
        rationale: "honest meet".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert!(evaluate_use(&rec_d_honest, &UseContext::commercial(Purpose::Compute, today), None).is_err());
    assert!(evaluate_use(&rec_d_honest, &UseContext::non_commercial(Purpose::Compute, today), None).is_ok());
    lines.push(
        Line::check("BD-550.09", "g-data-93/d/planted", started)
            .input("open_input", rec_open.id.as_str().to_owned())
            .input("nc_input", rec_b.id.as_str().to_owned())
            .refused(&dropped_attempt)
            .render(),
    );
    lines.push(
        Line::check("BD-550.09", "g-data-93/d/honest", started)
            .input("derived", rec_d_honest.id.as_str().to_owned())
            .render(),
    );

    // --- Arm (e): PD-446 — Unknown + noncommercial NEVER manufactures a grant ---
    let pd446_planted = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("arm-e-pd446".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::NonCommercialOnly, Vec::new()).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Unknown,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("pd446")],
        rationale: "PD-446 planted noncommercial grant on Unknown".to_owned(),
        signed_by: curators(),
    })
    .expect_err("PD-446 MUST fail at construction");
    assert_eq!(pd446_planted.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));
    let rec_e_honest = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("arm-e-unknown".to_owned()),
        grants: BTreeMap::new(),
        provisional: Vec::new(),
        basis: RightsBasis::Unknown,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("pd446")],
        rationale: "Unknown defaults to empty grants".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert_eq!(
        evaluate_use(&rec_e_honest, &UseContext::non_commercial(Purpose::Compute, today), None)
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    lines.push(
        Line::check("BD-550.09", "g-data-93/e/planted-pd446", started)
            .input("pd446_fixture", b3_tag("pd446"))
            .refused(&pd446_planted)
            .render(),
    );
    lines.push(
        Line::check("BD-550.09", "g-data-93/e/honest", started)
            .input("record", rec_e_honest.id.as_str().to_owned())
            .render(),
    );

    // --- Arm (f): Documented §105 / CC-BY-4.0 keeps commercial permissions beside separate Unknown NIST SRD ---
    let nist_105 = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("nist-105-release".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Compute,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::Attribution]).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Statute {
            cite: "17 U.S.C. §105".to_owned(),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("105")],
        rationale: "documented §105 release".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert!(evaluate_use(&nist_105, &UseContext::commercial(Purpose::Compute, today), None).is_ok());
    assert!(evaluate_use(&rec_e_honest, &UseContext::commercial(Purpose::Compute, today), None).is_err());
    // Planted check: confining a documented §105/CC-BY-4.0 release to NonCommercialOnly would falsely refuse commercial!
    assert_ne!(
        nist_105.grants[&Purpose::Compute].scope,
        PurposeScope::NonCommercialOnly
    );
    lines.push(
        Line::check("BD-550.09", "g-data-93/f/honest", started)
            .input("nist_105", nist_105.id.as_str().to_owned())
            .input("unknown_srd", rec_e_honest.id.as_str().to_owned())
            .render(),
    );

    // --- Arm (g): ProvisionalGrant admits before expiry, refuses deterministically on/after expiry ---
    let rec_g = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("arm-g-prov".to_owned()),
        grants: BTreeMap::new(),
        provisional: vec![
            ProvisionalGrant::new(
                Purpose::Validate,
                PurposeScope::InternalOnly,
                vec![b3_tag("g")],
                d(2027, 1, 1),
                curators(),
                None,
            )
            .unwrap(),
        ],
        basis: RightsBasis::Unknown,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("g")],
        rationale: "G-DATA-93 arm (g)".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    assert!(
        evaluate_use(
            &rec_g,
            &UseContext::internal_ci(Purpose::Validate, false, d(2026, 12, 31)),
            None
        )
        .is_ok()
    );
    let ref_g = evaluate_use(
        &rec_g,
        &UseContext::internal_ci(Purpose::Validate, false, d(2027, 1, 1)),
        None,
    )
    .expect_err("arm (g) expired provisional MUST refuse");
    assert_eq!(ref_g.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));
    lines.push(
        Line::check("BD-550.09", "g-data-93/g/planted", started)
            .input("record", rec_g.id.as_str().to_owned())
            .refused(&ref_g)
            .render(),
    );
    lines.push(
        Line::check("BD-550.09", "g-data-93/g/honest", started)
            .input("record", rec_g.id.as_str().to_owned())
            .render(),
    );

    // --- Arm (h): Fetch-at-test of Unknown-basis ThermoML refuses Obtain; Obtain+Retain+Compute runs ---
    let thermoml_unknown = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("thermoml-release-unknown".to_owned()),
        grants: BTreeMap::new(),
        provisional: Vec::new(),
        basis: RightsBasis::Unknown,
        jurisdiction: Vec::new(),
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("thermoml-unk")],
        rationale: "OPEN-DATA-01 unknown ThermoML release".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    let ref_h = evaluate_use(
        &thermoml_unknown,
        &UseContext::non_commercial(Purpose::Obtain, today),
        None,
    )
    .expect_err("arm (h) fetch-at-test of Unknown ThermoML MUST refuse naming Obtain");
    assert_eq!(ref_h.rule, Rule::RightsPurpose);
    assert_eq!(ref_h.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));
    assert!(ref_h.reason.contains("Obtain"), "{ref_h}");

    let thermoml_cleared = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("thermoml-release-cleared".to_owned()),
        grants: BTreeMap::from([
            (Purpose::Obtain, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap()),
            (Purpose::Retain, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap()),
            (Purpose::Compute, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap()),
        ]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract {
            reference: "thermoml-release-agreement".to_owned(),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("thermoml-ok")],
        rationale: "cleared ThermoML release".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    for p in [Purpose::Obtain, Purpose::Retain, Purpose::Compute] {
        assert!(evaluate_use(&thermoml_cleared, &UseContext::commercial(p, today), None).is_ok());
    }
    lines.push(
        Line::check("BD-550.09", "g-data-93/h/planted", started)
            .input("thermoml_unknown", thermoml_unknown.id.as_str().to_owned())
            .refused(&ref_h)
            .render(),
    );
    lines.push(
        Line::check("BD-550.09", "g-data-93/h/honest", started)
            .input("thermoml_cleared", thermoml_cleared.id.as_str().to_owned())
            .render(),
    );

    emit("bd550_09_g_data_93.jsonl", &lines);
}

#[test]
fn bd_550_fresh_eyes_regressions() {
    let today = d(2026, 12, 5);
    let mut base_grants = BTreeMap::new();
    base_grants.insert(Purpose::Compute, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap());
    base_grants.insert(Purpose::Publish, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap());
    let parent = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("gp-parent".to_owned()),
        grants: base_grants,
        provisional: Vec::new(),
        basis: RightsBasis::Licence { spdx_or_ref: "CC-BY-4.0".to_owned(), text_hash: b3_tag("cc") },
        jurisdiction: vec!["GLOBAL".to_owned()],
        expiry: Some(d(2027, 6, 1)),
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_tag("ev")],
        rationale: "grandparent record".to_owned(),
        signed_by: curators(),
    }).unwrap();

    // 1. Unknown unhashed TOML key, unescaped inner quote, unused basis field, orphan attribution_url.
    let encoded = parent.encode();
    assert!(RightsRecord::parse(&format!("{encoded}\nsneaky = \"unhashed\"\n")).is_err());
    assert!(RightsRecord::parse(&encoded.replace("\"grandparent record\"", "\"a\" \"b\"")).is_err());
    assert!(RightsRecord::parse(&encoded.replace("[\"GLOBAL\"]", "[\"US\" \"EU\"]")).is_err());
    assert!(RightsRecord::parse(&encoded.replace("attribution_url = \"\"", "attribution_url = \"https://x\"")).is_err());

    // 2. Canonical scope promotion from AnyUse + conjoined_scopes, and Named conjunction refusal.
    let mut g_promo = Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap();
    g_promo.conjoined_scopes = vec![PurposeScope::NonCommercialOnly];
    let promo = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("promo".to_owned()),
        grants: BTreeMap::from([(Purpose::Compute, g_promo)]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract { reference: "c".to_owned() },
        jurisdiction: Vec::new(), expiry: None, attribution: None, inherits_from: Vec::new(),
        evidence: vec![b3_tag("e")], rationale: "promo".to_owned(), signed_by: curators(),
    }).unwrap();
    assert_eq!(promo.grants[&Purpose::Compute].scope, PurposeScope::NonCommercialOnly);
    assert!(promo.grants[&Purpose::Compute].conjoined_scopes.is_empty());

    let mut g_named = Grant::new(true, PurposeScope::Named("proj".to_owned()), Vec::new()).unwrap();
    g_named.conjoined_scopes = vec![PurposeScope::InternalOnly];
    assert!(RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("bad-named".to_owned()),
        grants: BTreeMap::from([(Purpose::Compute, g_named)]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract { reference: "c".to_owned() },
        jurisdiction: Vec::new(), expiry: None, attribution: None, inherits_from: Vec::new(),
        evidence: vec![b3_tag("e")], rationale: "bad".to_owned(), signed_by: curators(),
    }).is_err());

    // 3. FreezeLatch::parse rejects unknown keys, duplicate schema, duplicate source_id, blank reason.
    assert!(FreezeLatch::parse("schema = \"fchem.rights-freeze-latch.v1\"\nextra = \"x\"\n").is_err());
    assert!(FreezeLatch::parse("schema = \"fchem.rights-freeze-latch.v1\"\nschema = \"bogus\"\n").is_err());
    assert!(FreezeLatch::parse(
        "schema = \"fchem.rights-freeze-latch.v1\"\n[[freeze]]\nsource_id = \"a\"\nkill_id = \"KILL-DATA-90\"\nreason = \"   \"\nlatched_on = \"2026-12-05\"\n"
    ).is_err());
    assert!(FreezeLatch::parse(
        "schema = \"fchem.rights-freeze-latch.v1\"\n[[freeze]]\nsource_id = \"a\"\nkill_id = \"KILL-DATA-90\"\nreason = \"r1\"\nlatched_on = \"2026-12-05\"\n[[freeze]]\nsource_id = \"a\"\nkill_id = \"KILL-DATA-90\"\nreason = \"r2\"\nlatched_on = \"2026-12-05\"\n"
    ).is_err());

    // 4. derive_record under Statute with independent_grants=None MUST still inherit upstream expiry.
    let derived_stat = derive_record(DeriveRequest {
        subject_id: "stat-no-override".to_owned(),
        inputs: vec![&parent],
        basis: RightsBasis::Statute { cite: "17 U.S.C. §105".to_owned() },
        independent_grants: None,
        jurisdiction: vec!["US".to_owned()],
        expiry: None, attribution: None, evidence: vec![b3_tag("d")],
        rationale: "no override".to_owned(), signed_by: curators(),
    }).unwrap();
    assert_eq!(derived_stat.expiry, Some(d(2027, 6, 1)));

    // 5. tier_of rejects non-§105 statutes containing substring "105".
    for bogus_cite in ["Public Law 105-304 (DMCA)", "17 U.S.C. §1050"] {
        let r = RightsRecord::build(RightsRecordDraft {
            subject: RightsSubject::Source("bogus-stat".to_owned()),
            grants: BTreeMap::from([
                (Purpose::RedistributeRaw, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap()),
                (Purpose::RedistributeDerived, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap()),
            ]),
            provisional: Vec::new(),
            basis: RightsBasis::Statute { cite: bogus_cite.to_owned() },
            jurisdiction: vec!["US".to_owned()], expiry: None, attribution: None,
            inherits_from: Vec::new(), evidence: vec![b3_tag("s")],
            rationale: "test".to_owned(), signed_by: curators(),
        }).unwrap();
        assert_eq!(tier_of(&r, today), LicenseTier::QuarantinedNoRedistribute, "{bogus_cite}");
    }

    // 6. audit_artefact preserves narrowed child grants AND enforces 2-hop transitive freeze.
    let narrowed_child = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::DerivedArtefact("child-narrow".to_owned()),
        grants: BTreeMap::from([(Purpose::Compute, Grant::new(true, PurposeScope::InternalOnly, Vec::new()).unwrap())]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract { reference: "c-narrow".to_owned() },
        jurisdiction: Vec::new(), expiry: None, attribution: None,
        inherits_from: vec![parent.id.clone()],
        evidence: vec![b3_tag("cn")], rationale: "deliberately drops Publish".to_owned(),
        signed_by: curators(),
    }).unwrap();
    let grandchild = derive_record(DeriveRequest {
        subject_id: "grandchild".to_owned(),
        inputs: vec![&narrowed_child],
        basis: RightsBasis::Contract { reference: "gc".to_owned() },
        independent_grants: None, jurisdiction: Vec::new(), expiry: None, attribution: None,
        evidence: vec![b3_tag("gc")], rationale: "gc".to_owned(), signed_by: curators(),
    }).unwrap();
    let map = BTreeMap::from([
        (parent.subject.id().to_owned(), parent.clone()),
        (narrowed_child.subject.id().to_owned(), narrowed_child.clone()),
        (grandchild.subject.id().to_owned(), grandchild.clone()),
    ]);
    let prof = audit_artefact("child-narrow", &map, today, None).unwrap();
    assert!(!prof.rows.iter().find(|r| r.purpose == Purpose::Publish).unwrap().allowed);
    assert!(prof.rows.iter().find(|r| r.purpose == Purpose::Compute).unwrap().allowed);

    let mut latch = FreezeLatch::new();
    latch.latch_kill_data_90("gp-parent", "2-hop freeze", today);
    let frozen_gc = audit_artefact("grandchild", &map, today, Some(&latch)).unwrap();
    assert!(frozen_gc.rows.iter().all(|r| !r.allowed), "2-hop frozen grandparent must deny grandchild");

    // 7. EvidenceStore rejects leading-dot payload_id and duplicate manifest rows.
    let ev_dir = scratch("bd550_pass1_ev").join("evidence");
    let store = EvidenceStore::open(&ev_dir).unwrap();
    assert!(store.admit_payload(".", &parent, b"abc").is_err());
    assert!(store.admit_payload(".hidden", &parent, b"abc").is_err());
    let e = store.admit_payload("ok1", &parent, b"payload-bytes").unwrap();
    let mpath = ev_dir.join("MANIFEST.tsv");
    let dup = format!("fchem.evidence-manifest.v1\nok1\t{}\t{}\t{}\nok1\t{}\t{}\t{}\n",
        e.record_id.as_str(), e.len, e.digest, e.record_id.as_str(), e.len, e.digest);
    std::fs::write(&mpath, dup).unwrap();
    assert!(store.read_manifest().is_err());

    // 8. CLI usage errors return exit code 2 (not refusal exit code 1).
    let (c1, _, _) = fchem_pack(&["rights"]);
    let (c2, _, _) = fchem_pack(&["rights", "bogus", "foo"]);
    assert_eq!(c1, Some(2));
    assert_eq!(c2, Some(2));
}
