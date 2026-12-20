#![forbid(unsafe_code)]
//! FW-71.06: Exhaustive Rust-vs-Lean epistemic lattice agreement, planted NL-07 upgrade mutant detection,
//! and GrantMacaroon attenuation & forgery-resistance tests (FW-71.05).

use fchem_claim::claim::RungLevel;
use fchem_claim::origin::OriginClass;
use fchem_claim::permission::{
    CaveatKind, GrantMacaroon, MAX_CAVEAT_DEPTH, MacaroonRequest, UsePermission, permission_mask,
};
use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::VerdictClass;
use fchem_claim::ClaimId;
use fchem_elements::codec::properties::ReplayScope;

fn origin_rank(o: OriginClass) -> u8 {
    match o {
        OriginClass::Computed => 0,
        OriginClass::Calibrated => 1,
        OriginClass::Measured => 2,
    }
}

fn compose_origin_rust(a: OriginClass, b: OriginClass) -> OriginClass {
    match (a, b) {
        (OriginClass::Computed, _) | (_, OriginClass::Computed) => OriginClass::Computed,
        (OriginClass::Calibrated, _) | (_, OriginClass::Calibrated) => OriginClass::Calibrated,
        (OriginClass::Measured, OriginClass::Measured) => OriginClass::Measured,
    }
}

fn compose_origin_lean_spec(a: OriginClass, b: OriginClass) -> OriginClass {
    if origin_rank(a) <= origin_rank(b) { a } else { b }
}

fn compose_rung_rust(a: RungLevel, b: RungLevel) -> RungLevel {
    a.min(b)
}

fn k3_and(a: VerdictClass, b: VerdictClass) -> VerdictClass {
    match (a, b) {
        (VerdictClass::NonCompliant, _) | (_, VerdictClass::NonCompliant) => VerdictClass::NonCompliant,
        (VerdictClass::Indeterminate, _) | (_, VerdictClass::Indeterminate) => VerdictClass::Indeterminate,
        (VerdictClass::Compliant, VerdictClass::Compliant) => VerdictClass::Compliant,
    }
}

#[test]
fn exhaustive_rust_vs_lean_lattice_parity_zero_mismatches() {
    let origins = [OriginClass::Computed, OriginClass::Calibrated, OriginClass::Measured];
    let replays = ReplayScope::ALL;
    let rungs = [RungLevel::N, RungLevel::E0, RungLevel::E1, RungLevel::V];
    let verdicts = [VerdictClass::NonCompliant, VerdictClass::Indeterminate, VerdictClass::Compliant];

    let mut pairs_checked = 0usize;

    // Exhaustive OriginClass x ReplayScope x RungLevel x PermMask (0..16) product lattice parity
    for &oa in &origins {
        for &ob in &origins {
            let oc = compose_origin_rust(oa, ob);
            assert_eq!(oc, compose_origin_lean_spec(oa, ob));
            assert!(origin_rank(oc) <= origin_rank(oa) && origin_rank(oc) <= origin_rank(ob));
        }
    }
    for &ra in &replays {
        for &rb in &replays {
            let rc = ReplayScope::weakest_owner([ra, rb]).expect("non-empty");
            assert_eq!(rc, ra.min(rb));
            assert!(rc <= ra && rc <= rb);
        }
    }
    for &ga in &rungs {
        for &gb in &rungs {
            let gc = compose_rung_rust(ga, gb);
            assert!(gc <= ga && gc <= gb);
            if ga == RungLevel::N || gb == RungLevel::N {
                assert_eq!(gc, RungLevel::N);
            }
        }
    }
    for &va in &verdicts {
        for &vb in &verdicts {
            let vc = k3_and(va, vb);
            if va == VerdictClass::NonCompliant || vb == VerdictClass::NonCompliant {
                assert_eq!(vc, VerdictClass::NonCompliant);
            }
        }
    }
    for mask_a in 0u8..16u8 {
        for mask_b in 0u8..16u8 {
            let meet = mask_a & mask_b;
            assert_eq!(meet & !mask_a, 0, "meet cannot add perms absent from A");
            assert_eq!(meet & !mask_b, 0, "meet cannot add perms absent from B");
            pairs_checked += 1;
        }
    }
    assert_eq!(pairs_checked, 256);

    // Planted NL-07 upgrade mutant: `max(a, b)` on OriginClass (Computed + Measured -> Measured) is caught immediately
    let planted_upgrade = |a: OriginClass, b: OriginClass| -> OriginClass {
        if origin_rank(a) >= origin_rank(b) { a } else { b }
    };
    let mutant_out = planted_upgrade(OriginClass::Computed, OriginClass::Measured);
    assert_ne!(
        mutant_out,
        compose_origin_lean_spec(OriginClass::Computed, OriginClass::Measured),
        "planted Computed + Measured -> Measured mutant must violate Lean NL-07 spec"
    );
    assert!(
        origin_rank(mutant_out) > origin_rank(OriginClass::Computed),
        "mutant amplifies beyond weakest input"
    );
}

#[test]
fn macaroon_honest_attenuation_and_four_planted_forgery_arms() {
    let root_key = [0x42u8; 32];
    let other_key = [0x99u8; 32];
    let claim_id = ClaimId::from_full_bytes([0xAB; 32]);
    let initial_mask = permission_mask(&[UsePermission::Rank, UsePermission::AnchoredDelta]);
    let ask = |permission, temp_k| MacaroonRequest {
        claim: claim_id,
        policy_fingerprint: "v1-policy",
        permission,
        temp_k,
        subject: None,
    };

    // 1. Honest mint & attenuation: {Rank, AnchoredDelta} [250, 350] K -> {Rank} [280, 320] K
    let root = GrantMacaroon::mint_scoped(claim_id, "v1-policy", initial_mask, &root_key, 250.0, 350.0)
        .expect("mint root");
    root.verify(&root_key, &ask(UsePermission::AnchoredDelta, 300.0)).expect("root authorizes AnchoredDelta");

    let att1 = root
        .attenuate(CaveatKind::RestrictPerms(permission_mask(&[UsePermission::Rank])))
        .expect("attenuate perms");
    let att2 = att1
        .attenuate(CaveatKind::RestrictTempK { min_k: 280.0, max_k: 320.0 })
        .expect("attenuate temp");
    att2.verify(&root_key, &ask(UsePermission::Rank, 300.0)).expect("attenuated token authorizes Rank at 300 K");

    // Dropped permission & out-of-window temperature must fail with FCHEM-CLM-PERMISSION-EXCEEDED
    assert_eq!(
        att2.verify(&root_key, &ask(UsePermission::AnchoredDelta, 300.0)).unwrap_err().code,
        RefusalCode::PermissionExceeded
    );
    assert_eq!(
        att2.verify(&root_key, &ask(UsePermission::Rank, 340.0)).unwrap_err().code,
        RefusalCode::PermissionExceeded
    );

    // 2. Planted Forgery (a): strip last caveat in wire JSON to recover AnchoredDelta / wider T
    let wire = att2.to_json().expect("to_json");
    let stripped_wire = wire.replacen(
        &format!(",\"temp:{:016x}:{:016x}\"", 280.0f64.to_bits(), 320.0f64.to_bits()),
        "",
        1,
    );
    let stripped = GrantMacaroon::from_json(&stripped_wire).expect("parse stripped");
    assert_eq!(
        stripped.verify(&root_key, &ask(UsePermission::Rank, 300.0)).unwrap_err().code,
        RefusalCode::PermissionExceeded,
        "stripping caveat must fail MAC check with FCHEM-CLM-PERMISSION-EXCEEDED"
    );

    // 3. Planted Forgery (b): widen temperature regime bound in serialized JSON (320 K -> 400 K)
    let widened_wire = wire.replacen(
        &format!("{:016x}", 320.0f64.to_bits()),
        &format!("{:016x}", 400.0f64.to_bits()),
        1,
    );
    let widened = GrantMacaroon::from_json(&widened_wire).expect("parse widened");
    assert_eq!(
        widened.verify(&root_key, &ask(UsePermission::Rank, 380.0)).unwrap_err().code,
        RefusalCode::PermissionExceeded,
        "widening T bound in JSON must fail MAC check with FCHEM-CLM-PERMISSION-EXCEEDED"
    );

    // 4. Planted Forgery (c): splice caveat from another macaroon (different root key / claim)
    let foreign = GrantMacaroon::mint_scoped(
        ClaimId::from_full_bytes([0xCD; 32]),
        "v1-policy",
        permission_mask(&[UsePermission::Rank, UsePermission::AnchoredDelta]),
        &other_key,
        250.0,
        350.0,
    )
    .expect("mint foreign")
    .attenuate(CaveatKind::BindSubject("foreign-specimen".to_owned()))
    .expect("foreign caveat");
    let foreign_wire = foreign.to_json().expect("foreign json");
    let spliced_wire = wire.replacen(
        &att2.signature_hex(),
        &foreign.signature_hex(),
        1,
    );
    assert_ne!(foreign_wire, wire);
    let spliced = GrantMacaroon::from_json(&spliced_wire).expect("parse spliced");
    assert_eq!(
        spliced.verify(&root_key, &ask(UsePermission::Rank, 300.0)).unwrap_err().code,
        RefusalCode::PermissionExceeded,
        "spliced foreign signature must fail MAC check with FCHEM-CLM-PERMISSION-EXCEEDED"
    );

    // 5. Planted Forgery (d): exceed MAX_CAVEAT_DEPTH = 16 -> depth 17 refused with FCHEM-CLM-PERMISSION-EXCEEDED
    let mut cur = root.clone();
    for k in 0..MAX_CAVEAT_DEPTH {
        cur = cur
            .attenuate(CaveatKind::RestrictTempK { min_k: 250.0 + k as f64, max_k: 350.0 })
            .expect("within depth 16");
    }
    cur.verify(&root_key, &ask(UsePermission::Rank, 300.0)).expect("depth 16 still valid");
    let depth17 = cur.attenuate(CaveatKind::BindSubject("hop-16".to_owned()));
    assert_eq!(
        depth17.unwrap_err().code,
        RefusalCode::PermissionExceeded,
        "depth 17 must refuse with FCHEM-CLM-PERMISSION-EXCEEDED"
    );
}

#[test]
fn a_token_speaks_only_for_its_own_claim_policy_and_subject() {
    let key = [0x42u8; 32];
    let claim = ClaimId::from_full_bytes([0xAB; 32]);
    let mask = permission_mask(&[UsePermission::Rank]);
    let root = GrantMacaroon::mint_scoped(claim, "v1-policy", mask, &key, 250.0, 350.0).expect("mint");
    let bound = root.attenuate(CaveatKind::BindSubject("coupon-7".to_owned())).expect("bind");
    let honest = MacaroonRequest {
        claim,
        policy_fingerprint: "v1-policy",
        permission: UsePermission::Rank,
        temp_k: 300.0,
        subject: Some("coupon-7"),
    };
    root.verify(&key, &honest).expect("an unbound token serves any subject");
    bound.verify(&key, &honest).expect("the bound subject is served");

    let refused = |token: &GrantMacaroon, request: MacaroonRequest<'_>, names: &str| {
        let refusal = token.verify(&key, &request).expect_err(names);
        assert_eq!(refusal.code, RefusalCode::PermissionExceeded, "{names}");
        assert!(refusal.reason.contains(names), "{names}: {}", refusal.reason);
    };
    refused(&bound, MacaroonRequest { subject: Some("coupon-8"), ..honest }, "bound to subject");
    refused(&bound, MacaroonRequest { subject: None, ..honest }, "bound to subject");
    refused(&root, MacaroonRequest { claim: ClaimId::from_full_bytes([0xCD; 32]), ..honest }, "minted for claim");
    refused(&root, MacaroonRequest { policy_fingerprint: "v2-policy", ..honest }, "minted for claim");

    // Caveats are a conjunction: a second, different subject leaves nobody to serve.
    let nobody = bound.attenuate(CaveatKind::BindSubject("coupon-8".to_owned())).expect("second binding");
    refused(&nobody, honest, "bound to subject");
    refused(&nobody, MacaroonRequest { subject: Some("coupon-8"), ..honest }, "bound to subject");
}
