//! Unit and property tests for `BD-454.01`–`BD-454.05` (`Estimand`, `ProtocolTransfer`,
//! estimand-hashed keys, `comparable`, `FCHEM-ID-SOURCE-AMBIGUOUS`, `FCHEM-ID-JOINT-SUPPORT`).

mod support;

use fchem_elements::codec::{self, Id};
use fchem_registry::{
    AnchorRole, AxisState, CalibrationStatus, CardSelector, CheckpointClass, Comparability,
    ConditionAxis, EligibleCard, Estimand, EstimandOrImpl, InterventionSpec, JointSupportQuery,
    KeyEntry, KeyQuery, KeyRegistry, LEGACY_TG, MeasurementOperatorRef, MethodFamily,
    PopulationScale, ProtocolTransfer, QUANTITY_KINDS, RefusalCode, SupportRecord, TargetCondition,
    TransferModelRef, TransferRegistry, UncertaintySourceId, check_comparable_for_use,
    check_joint_support, comparable, compare_selected_cards, estimand_digest, select_card,
};
use fs_evidence::ValidityDomain;
use fs_qty::semantic::QuantityKind;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, json_str, master_seed};

fn emit_bd454(line: &LogLine) {
    let rendered = line.render();
    if std::env::var("FCHEM_BD454_EMIT_LOGS").is_ok_and(|v| v == "1") {
        println!("BD454_LOG_LINE:{rendered}");
    }
}

fn random_estimand(rng: &mut Rng) -> Estimand {
    let quantity = QUANTITY_KINDS[rng.below(QUANTITY_KINDS.len() as u64) as usize];
    let scale = PopulationScale::ALL[rng.below(PopulationScale::ALL.len() as u64) as usize];
    let cp = CheckpointClass::ALL[rng.below(CheckpointClass::ALL.len() as u64) as usize];
    let history = InterventionSpec::new(
        format!("cond_{}", rng.ident(8)),
        format!("route_{}", rng.ident(8)),
        cp,
    )
    .unwrap();
    let method = MethodFamily::ALL[rng.below(MethodFamily::ALL.len() as u64) as usize];
    let cal = if rng.below(5) == 0 {
        CalibrationStatus::Uncalibrated
    } else {
        CalibrationStatus::Calibrated
    };
    let operator = MeasurementOperatorRef::new(
        format!("op:{}", rng.ident(8)),
        method,
        format!("conv_{}", rng.ident(8)),
        format!("impl:{}", rng.ident(8)),
        cal,
    )
    .unwrap();
    let axis_pool = [
        "heating_rate",
        "cooling_rate",
        "frequency",
        "temperature",
        "relative_humidity",
        "specimen_mass",
        "strain_amplitude",
    ];
    let n_axes = 1 + rng.below(4) as usize;
    let mut axes = Vec::new();
    let mut used = BTreeSet::new();
    while axes.len() < n_axes {
        let ax = axis_pool[rng.below(axis_pool.len() as u64) as usize];
        if !used.insert(ax) {
            continue;
        }
        let state = if rng.below(4) == 0 {
            ConditionAxis::Unknown
        } else {
            let lo = (rng.below(500) as f64) * 0.5;
            let span = (rng.below(20) as f64) * 0.25;
            ConditionAxis::interval(lo, lo + span).unwrap()
        };
        axes.push((ax, state));
    }
    let condition = TargetCondition::from_axes(axes).unwrap();
    Estimand::new(quantity, scale, history, operator, condition)
}

fn dsc_estimand(
    convention: &str,
    impl_id: &str,
    rate_k_min: f64,
    cal: CalibrationStatus,
) -> Estimand {
    Estimand::new(
        QuantityKind::AbsoluteTemperature,
        PopulationScale::Specimen,
        InterventionSpec::new(
            "iso11357_2nd_heat",
            "as_received",
            CheckpointClass::Conditioned,
        )
        .unwrap(),
        MeasurementOperatorRef::new(
            format!("op:dsc:{convention}"),
            MethodFamily::Dsc,
            convention,
            impl_id,
            cal,
        )
        .unwrap(),
        TargetCondition::from_axes([
            ("heating_rate", ConditionAxis::point(rate_k_min).unwrap()),
            ("cooling_rate", ConditionAxis::point(10.0).unwrap()),
        ])
        .unwrap(),
    )
}

/// BD-454.01: Estimand and ProtocolTransfer construction, operator-by-reference, closed enums,
/// -0.0 canonicalization, and 1,000-case seeded serialization round-trip property.
#[test]
fn bd_454_01_estimand_and_protocol_transfer_construct_refuse_unlisted_and_1000_round_trip() {
    let started = Instant::now();
    // Unlisted PopulationScale, CheckpointClass, and CalibrationStatus MUST refuse fail-closed.
    for bad in ["unknown", "population", "", "Specimen", "lot_average"] {
        let err = PopulationScale::parse(bad).expect_err("unlisted PopulationScale must refuse");
        assert_eq!(err.code(), Some(RefusalCode::MissingAxis), "scale `{bad}`");
    }
    assert_eq!(
        CheckpointClass::parse("unlisted").unwrap_err().code(),
        Some(RefusalCode::MissingAxis)
    );
    assert_eq!(
        CalibrationStatus::parse("maybe").unwrap_err().code(),
        Some(RefusalCode::MissingAxis)
    );
    // -0.0 normalizes to +0.0 so zero has one canonical bit pattern, and Ord sorts numerically.
    let neg_zero = ConditionAxis::point(-0.0).unwrap();
    let pos_zero = ConditionAxis::point(0.0).unwrap();
    assert_eq!(neg_zero, pos_zero);
    assert!(ConditionAxis::point(-20.0).unwrap() < ConditionAxis::point(-5.0).unwrap());
    assert!(ConditionAxis::point(-5.0).unwrap() < pos_zero);
    assert!(pos_zero < ConditionAxis::point(10.0).unwrap());

    // UncertaintySourceId matches fchem-claim syntax (must start with ASCII alphanumeric).
    for bad_unc in [".lead", "_lead", "-lead", "/lead", ":lead", ""] {
        assert_eq!(
            UncertaintySourceId::parse(bad_unc).unwrap_err().code(),
            Some(RefusalCode::MissingAxis),
            "bad UncertaintySourceId `{bad_unc}` must refuse"
        );
    }

    let e_a = dsc_estimand(
        "dsc_half_step",
        "impl:ta-q2000-v1",
        10.0,
        CalibrationStatus::Calibrated,
    );
    let e_b = dsc_estimand(
        "dsc_half_step",
        "impl:ta-q2000-v2",
        10.0,
        CalibrationStatus::Calibrated,
    );
    // Operator held strictly as MeasurementOperatorRef (no dereference into MeasurementModel).
    assert_eq!(e_a.operator.operator_id, "op:dsc:dsc_half_step");

    // Self-transfer and version == 0 refuse.
    let model = TransferModelRef::new("xfer:ta-v1-v2", "r1", [7u8; 32]).unwrap();
    let unc = UncertaintySourceId::parse("xfer:ta-v1-v2:u_transfer").unwrap();
    assert!(
        ProtocolTransfer::new(
            EstimandOrImpl::Estimand(e_a.digest()),
            EstimandOrImpl::Estimand(e_a.digest()),
            model.clone(),
            unc.clone(),
            ValidityDomain::unconstrained(),
            1,
        )
        .is_err()
    );
    // Struct-literal ProtocolTransfer with NaN bounds, version=0, from==to, or empty domain
    // MUST fail closed in validate(), domain_covers(), and TransferRegistry::register().
    let nan_xfer = ProtocolTransfer {
        from: EstimandOrImpl::Estimand(e_a.digest()),
        to: EstimandOrImpl::Estimand(e_b.digest()),
        mapping: model.clone(),
        uncertainty: unc.clone(),
        domain: ValidityDomain::unconstrained().with("heating_rate", f64::NAN, 10.0),
        version: 1,
    };
    assert!(!nan_xfer.domain_covers(&e_a.condition));
    assert!(TransferRegistry::new().register(nan_xfer).is_err());

    let bad_ver_xfer = ProtocolTransfer {
        from: EstimandOrImpl::Estimand(e_a.digest()),
        to: EstimandOrImpl::Estimand(e_b.digest()),
        mapping: model.clone(),
        uncertainty: unc.clone(),
        domain: ValidityDomain::unconstrained(),
        version: 0,
    };
    assert!(TransferRegistry::new().register(bad_ver_xfer).is_err());

    let empty_dom_xfer = ProtocolTransfer {
        from: EstimandOrImpl::Estimand(e_a.digest()),
        to: EstimandOrImpl::Estimand(e_b.digest()),
        mapping: model.clone(),
        uncertainty: unc.clone(),
        domain: ValidityDomain::unconstrained()
            .with("heating_rate", 20.0, 30.0)
            .intersect(&ValidityDomain::unconstrained().with("heating_rate", 1.0, 5.0)),
        version: 1,
    };
    assert!(!empty_dom_xfer.domain_covers(&e_a.condition));
    assert!(TransferRegistry::new().register(empty_dom_xfer).is_err());

    // SM-1 Re-Audit Finding 2: raw ConditionAxis::Stated with NaN, Inf, lo > hi, or -0.0 MUST refuse!
    for bad_axis in [
        ConditionAxis::Stated {
            lo_bits: f64::NAN.to_bits(),
            hi_bits: f64::NAN.to_bits(),
        },
        ConditionAxis::Stated {
            lo_bits: f64::NEG_INFINITY.to_bits(),
            hi_bits: 10.0f64.to_bits(),
        },
        ConditionAxis::Stated {
            lo_bits: 20.0f64.to_bits(),
            hi_bits: 10.0f64.to_bits(),
        },
        ConditionAxis::Stated {
            lo_bits: (-0.0f64).to_bits(),
            hi_bits: 0.0f64.to_bits(),
        },
    ] {
        assert_eq!(
            TargetCondition::from_axes([("heating_rate", bad_axis)])
                .unwrap_err()
                .code(),
            Some(RefusalCode::MissingAxis)
        );
        assert_eq!(
            TargetCondition::new()
                .with_axis("heating_rate", bad_axis)
                .unwrap_err()
                .code(),
            Some(RefusalCode::MissingAxis)
        );
    }

    // SM-1 Re-Audit Finding 3: struct-literal ProtocolTransfer with invalid mapping/endpoint tokens
    // MUST refuse in validate() and TransferRegistry::register().
    let bad_model_xfer = ProtocolTransfer {
        from: EstimandOrImpl::Estimand(e_a.digest()),
        to: EstimandOrImpl::Estimand(e_b.digest()),
        mapping: TransferModelRef {
            model_id: String::new(),
            revision: "v1".to_owned(),
            content_hash: [1u8; 32],
        },
        uncertainty: unc.clone(),
        domain: ValidityDomain::unconstrained(),
        version: 1,
    };
    assert!(TransferRegistry::new().register(bad_model_xfer).is_err());

    let bad_impl_xfer = ProtocolTransfer {
        from: EstimandOrImpl::Implementation {
            estimand: e_a.digest(),
            implementation_id: String::new(),
        },
        to: EstimandOrImpl::Estimand(e_b.digest()),
        mapping: model.clone(),
        uncertainty: unc.clone(),
        domain: ValidityDomain::unconstrained(),
        version: 1,
    };
    assert!(TransferRegistry::new().register(bad_impl_xfer).is_err());

    // Struct-literal Estimand with blank operator_id never returns Comparability::Same.
    let mut bad_est = e_a.clone();
    bad_est.operator.operator_id.clear();
    assert!(matches!(
        comparable(&bad_est, &bad_est, &TransferRegistry::new()),
        Comparability::Incomparable(r) if r.code == RefusalCode::EstimandMismatch
    ));

    // KeyRegistry::build refuses an entry whose attached Estimand has a mismatched MethodFamily.
    let bad_key = KeyEntry::new(
        "tg_dsc_custom",
        MethodFamily::Dsc,
        "DSC",
        &["heating_rate"],
        AnchorRole::MethodKey,
    )
    .with_estimand(Estimand::new(
        QuantityKind::AbsoluteTemperature,
        PopulationScale::Specimen,
        InterventionSpec::new("cond", "route", CheckpointClass::Conditioned).unwrap(),
        MeasurementOperatorRef::new(
            "op:dma:mismatch",
            MethodFamily::Dma,
            "dma_peak",
            "impl:dma-v1",
            CalibrationStatus::Calibrated,
        )
        .unwrap(),
        TargetCondition::new(),
    ));
    assert!(KeyRegistry::build(vec![bad_key], &[]).is_err());

    // 1,000-case seeded round-trip property for BOTH Estimand and ProtocolTransfer.
    let seed = master_seed(0xBD45_4001_0000_0001);
    let cases = 1000u64;
    for i in 0..cases {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let e1 = random_estimand(&mut rng);
        let bytes1 = codec::encode(&e1);
        let decoded1: Estimand = codec::decode(&bytes1)
            .unwrap_or_else(|err| panic!("Estimand round-trip failed at case {i} seed {s}: {err}"));
        assert_eq!(decoded1, e1, "case {i} seed {s}");
        assert_eq!(
            codec::encode(&decoded1),
            bytes1,
            "canonical bytes case {i} seed {s}"
        );
        assert_eq!(
            Id::of(&decoded1),
            e1.digest(),
            "id stable case {i} seed {s}"
        );

        let mut e2 = random_estimand(&mut rng);
        if e2.digest() == e1.digest() {
            e2.scale = if e1.scale == PopulationScale::Specimen {
                PopulationScale::Lot
            } else {
                PopulationScale::Specimen
            };
        }
        let from = if rng.below(2) == 0 {
            EstimandOrImpl::Estimand(e1.digest())
        } else {
            EstimandOrImpl::implementation(e1.digest(), e1.operator.implementation_id.clone())
                .unwrap()
        };
        let to = if rng.below(2) == 0 {
            EstimandOrImpl::Estimand(e2.digest())
        } else {
            EstimandOrImpl::implementation(e2.digest(), e2.operator.implementation_id.clone())
                .unwrap()
        };
        let dom = ValidityDomain::unconstrained().with(
            "heating_rate",
            1.0 + (rng.below(10) as f64),
            20.0 + (rng.below(40) as f64),
        );
        let xfer = ProtocolTransfer::new(
            from,
            to,
            TransferModelRef::new(format!("m:{}", rng.ident(6)), "v1", rng.bytes32()).unwrap(),
            UncertaintySourceId::parse(&format!("src:xfer:{}", rng.ident(6))).unwrap(),
            dom,
            1 + (rng.below(10) as u32),
        )
        .unwrap();
        let xbytes = codec::encode(&xfer);
        let xdec: ProtocolTransfer = codec::decode(&xbytes).unwrap_or_else(|err| {
            panic!("ProtocolTransfer round-trip failed at case {i} seed {s}: {err}")
        });
        assert_eq!(xdec, xfer, "xfer case {i} seed {s}");
        assert_eq!(
            codec::encode(&xdec),
            xbytes,
            "xfer canonical bytes case {i} seed {s}"
        );
    }

    emit_bd454(
        &LogLine::check("BD-454.01", "estimand-and-transfer-round-trip", started)
            .input("seed", format!("seed:{seed}"))
            .input("cases", b3(&cases.to_le_bytes()))
            .input("estimand_a", e_a.digest_b3())
            .extra("case_count", cases.to_string()),
    );
}

/// BD-454.02: Canonical estimand digest hashed into `fchem-registry` keys, exported for
/// `ProtocolCard`s without depending on `fchem-protocol`, sensitive to all 5 fields, order-free,
/// and injective across 1,000 seeded random estimands.
#[test]
fn bd_454_02_estimand_digest_hashed_into_keys_order_independent_and_1000_injective() {
    let started = Instant::now();
    let base = dsc_estimand(
        "dsc_half_step",
        "impl:dsc-v1",
        10.0,
        CalibrationStatus::Calibrated,
    );
    let d_base = estimand_digest(&base);

    // Order-independence of target condition axes.
    let reordered = Estimand::new(
        base.quantity,
        base.scale,
        base.history.clone(),
        base.operator.clone(),
        TargetCondition::from_axes([
            ("cooling_rate", ConditionAxis::point(10.0).unwrap()),
            ("heating_rate", ConditionAxis::point(10.0).unwrap()),
        ])
        .unwrap(),
    );
    assert_eq!(estimand_digest(&reordered), d_base);

    // Changing EACH of the 5 fields individually changes the estimand digest AND the key_id.
    let mut f1 = base.clone();
    f1.quantity = QuantityKind::TemperatureDifference;
    let mut f2 = base.clone();
    f2.scale = PopulationScale::Lot;
    let mut f3 = base.clone();
    f3.history.checkpoint_class = CheckpointClass::Aged;
    let mut f4 = base.clone();
    f4.operator.convention = "dsc_extrapolated_onset".to_owned();
    let mut f5 = base.clone();
    f5.condition = f5
        .condition
        .with_axis("heating_rate", ConditionAxis::point(20.0).unwrap())
        .unwrap();

    let key_base = KeyEntry::new(
        "tg_dsc_midpoint",
        MethodFamily::Dsc,
        "DSC half-step",
        &["heating_rate"],
        AnchorRole::AnchorKey,
    )
    .with_estimand(base.clone());
    assert_eq!(key_base.estimand_digest(), Some(d_base));

    for (label, changed) in [
        ("quantity", f1),
        ("scale", f2),
        ("history", f3),
        ("operator", f4),
        ("condition", f5),
    ] {
        assert_ne!(
            estimand_digest(&changed),
            d_base,
            "changing `{label}` must change estimand digest"
        );
        let key_changed = KeyEntry::new(
            "tg_dsc_midpoint",
            MethodFamily::Dsc,
            "DSC half-step",
            &["heating_rate"],
            AnchorRole::AnchorKey,
        )
        .with_estimand(changed);
        assert_ne!(
            key_changed.key_id(),
            key_base.key_id(),
            "changing `{label}` must mint a new EstimandKeyId"
        );
    }

    // All 7 §8.2 Tg keys in KeyRegistry::tg() carry distinct estimand digests.
    let tg = KeyRegistry::tg();
    let digests: BTreeSet<_> = tg
        .entries()
        .map(|e| e.estimand_digest().expect("§8.2 Tg key carries estimand"))
        .collect();
    assert_eq!(digests.len(), 7);

    // 1,000-case seeded injectivity + axis-order invariance property.
    let seed = master_seed(0xBD45_4002_0000_0001);
    let cases = 1000u64;
    let mut seen_by_digest: BTreeMap<_, Estimand> = BTreeMap::new();
    for i in 0..cases {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let e = random_estimand(&mut rng);
        let d = estimand_digest(&e);
        if let Some(prev) = seen_by_digest.get(&d) {
            assert_eq!(prev, &e, "digest collision at case {i} seed {s}");
        } else {
            seen_by_digest.insert(d, e.clone());
        }
        // Reverse axis insertion order yields identical digest.
        let rev_axes: Vec<(String, ConditionAxis)> = e
            .condition
            .axes()
            .iter()
            .rev()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        let e_rev = Estimand::new(
            e.quantity,
            e.scale,
            e.history.clone(),
            e.operator.clone(),
            TargetCondition::from_axes(rev_axes).unwrap(),
        );
        assert_eq!(
            estimand_digest(&e_rev),
            d,
            "order drift at case {i} seed {s}"
        );
    }

    emit_bd454(
        &LogLine::check("BD-454.02", "estimand-digest-keys-and-injectivity", started)
            .input("seed", format!("seed:{seed}"))
            .input("cases", b3(&cases.to_le_bytes()))
            .input("base_estimand", base.digest_b3())
            .extra("case_count", cases.to_string())
            .extra("distinct_digests", seen_by_digest.len().to_string()),
    );
}

/// BD-454.03: `comparable(a, b, transfers)` unit tests per verdict (`Same`, `TransferRequired`,
/// `Incomparable`), PD-176 convention change, INV-ID-04 cross-method refusal, INV-ID-06 legacy
/// anchor refusal, OPEN-ID-01 mandatory `heating_rate`, and `UncertaintySourceId` budget hand-off.
#[test]
fn bd_454_03_comparable_verdicts_cross_method_legacy_anchor_heating_rate_and_budget_uncertainty() {
    let started = Instant::now();
    let empty = TransferRegistry::new();
    let dsc_mid = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v1",
        10.0,
        CalibrationStatus::Calibrated,
    );
    let dsc_onset = dsc_estimand(
        "dsc_extrapolated_onset",
        "impl:ta-v1",
        10.0,
        CalibrationStatus::Calibrated,
    );
    let dsc_mid_v2 = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v2",
        10.0,
        CalibrationStatus::Calibrated,
    );
    let dma_tan = Estimand::new(
        QuantityKind::AbsoluteTemperature,
        PopulationScale::Specimen,
        InterventionSpec::new("dma_ramp", "as_received", CheckpointClass::Conditioned).unwrap(),
        MeasurementOperatorRef::new(
            "op:dma:tan_delta",
            MethodFamily::Dma,
            "dma_tan_delta_peak",
            "impl:dma-v1",
            CalibrationStatus::Calibrated,
        )
        .unwrap(),
        TargetCondition::from_axes([("heating_rate", ConditionAxis::point(3.0).unwrap())]).unwrap(),
    );

    // 1. Same verdict
    assert_eq!(comparable(&dsc_mid, &dsc_mid, &empty), Comparability::Same);

    // 2. Incomparable: PD-176 DSC midpoint vs onset without transfer -> FCHEM-ID-ESTIMAND-MISMATCH
    match comparable(&dsc_mid, &dsc_onset, &empty) {
        Comparability::Incomparable(r) => assert_eq!(r.code, RefusalCode::EstimandMismatch),
        other => panic!("expected Incomparable(EstimandMismatch), got {other:?}"),
    }

    // 3. Incomparable: cross-method DSC vs DMA without transfer -> FCHEM-ID-POOLED-METHOD (INV-ID-04)
    match comparable(&dsc_mid, &dma_tan, &empty) {
        Comparability::Incomparable(r) => assert_eq!(r.code, RefusalCode::PooledMethod),
        other => panic!("expected Incomparable(PooledMethod), got {other:?}"),
    }

    // 4. TransferRequired: software revision with registered in-domain ProtocolTransfer
    let mut transfers = TransferRegistry::new();
    let unc = UncertaintySourceId::parse("transfer:ta-v1-to-v2:offset_sd").unwrap();
    let xfer = ProtocolTransfer::new(
        EstimandOrImpl::implementation(dsc_mid.digest(), "impl:ta-v1").unwrap(),
        EstimandOrImpl::implementation(dsc_mid_v2.digest(), "impl:ta-v2").unwrap(),
        TransferModelRef::new("model:ta-sw-bridge", "v1", [0x42u8; 32]).unwrap(),
        unc.clone(),
        ValidityDomain::unconstrained().with("heating_rate", 5.0, 20.0),
        1,
    )
    .unwrap();
    transfers.register(xfer.clone()).unwrap();

    match comparable(&dsc_mid, &dsc_mid_v2, &transfers) {
        Comparability::TransferRequired(got) => {
            assert_eq!(got.id(), xfer.id());
            // UncertaintySourceId carries exact BD-452.02 joint-graph identifier syntax.
            assert_eq!(got.uncertainty, unc);
            assert_eq!(got.uncertainty.as_str(), "transfer:ta-v1-to-v2:offset_sd");
        }
        other => panic!("expected TransferRequired, got {other:?}"),
    }

    // Out-of-domain heating rate (50 K/min outside [5, 20]) refuses transfer!
    let dsc_fast = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v1",
        50.0,
        CalibrationStatus::Calibrated,
    );
    let dsc_fast_v2 = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v2",
        50.0,
        CalibrationStatus::Calibrated,
    );
    let xfer_oob = ProtocolTransfer::new(
        EstimandOrImpl::Estimand(dsc_fast.digest()),
        EstimandOrImpl::Estimand(dsc_fast_v2.digest()),
        TransferModelRef::new("model:ta-sw-bridge", "v1", [0x43u8; 32]).unwrap(),
        unc,
        ValidityDomain::unconstrained().with("heating_rate", 5.0, 20.0),
        1,
    )
    .unwrap();
    transfers.register(xfer_oob).unwrap();
    assert!(matches!(
        comparable(&dsc_fast, &dsc_fast_v2, &transfers),
        Comparability::Incomparable(r) if r.code == RefusalCode::EstimandMismatch
    ));

    // 5. Legacy key anchor refusal (INV-ID-06) + mandatory heating_rate (OPEN-ID-01) +
    //    SM-1 Finding 3 PD-176 / legacy / method-key anchor / condition-axis consistency guards
    let keys = KeyRegistry::tg();
    let q_valid = KeyQuery::new("tg_dsc_midpoint")
        .stated("heating_rate", 10.0)
        .stated("cooling_rate", 10.0)
        .unknown("thermal_history")
        .unknown("specimen_mass");
    let q_onset = KeyQuery::new("tg_dsc_onset")
        .stated("heating_rate", 10.0)
        .stated("cooling_rate", 10.0)
        .unknown("thermal_history")
        .unknown("specimen_mass");
    let q_bad_rate = KeyQuery::new("tg_dsc_midpoint")
        .stated("heating_rate", 50.0)
        .stated("cooling_rate", 10.0)
        .unknown("thermal_history")
        .unknown("specimen_mass");
    let q_unknown_cool = KeyQuery::new("tg_dsc_midpoint")
        .stated("heating_rate", 10.0)
        .unknown("cooling_rate")
        .unknown("thermal_history")
        .unknown("specimen_mass");
    let q_no_rate = KeyQuery::new("tg_dsc_midpoint")
        .stated("cooling_rate", 10.0)
        .unknown("thermal_history")
        .unknown("specimen_mass");
    let q_legacy = KeyQuery::new(LEGACY_TG);

    let err_legacy = check_comparable_for_use(
        &keys, &q_legacy, &q_valid, &dsc_mid, &dsc_mid, &transfers, true,
    )
    .expect_err("legacy key must never anchor");
    assert_eq!(err_legacy.code(), Some(RefusalCode::EstimandMismatch));

    // MethodKey (tg_dsc_onset) cannot serve as anchor when require_anchor_a = true.
    let err_method_anchor = check_comparable_for_use(
        &keys, &q_onset, &q_onset, &dsc_onset, &dsc_onset, &transfers, true,
    )
    .expect_err("MethodKey tg_dsc_onset cannot serve as AnchorKey");
    assert_eq!(
        err_method_anchor.code(),
        Some(RefusalCode::EstimandMismatch)
    );

    // PD-176 convention spoofing: tg_dsc_onset paired with dsc_half_step estimand refuses!
    let err_pd176_spoof = check_comparable_for_use(
        &keys, &q_valid, &q_onset, &dsc_mid, &dsc_mid, &transfers, true,
    )
    .expect_err("tg_dsc_onset paired with dsc_half_step estimand must refuse");
    assert_eq!(err_pd176_spoof.code(), Some(RefusalCode::EstimandMismatch));

    // Quantity spoofing: tg_dsc_midpoint paired with Pressure estimand refuses!
    let mut pressure_est = dsc_mid.clone();
    pressure_est.quantity = QuantityKind::Pressure;
    let err_qty_spoof = check_comparable_for_use(
        &keys,
        &q_valid,
        &q_valid,
        &pressure_est,
        &dsc_mid,
        &transfers,
        true,
    )
    .expect_err("tg_dsc_midpoint paired with Pressure estimand must refuse");
    assert_eq!(err_qty_spoof.code(), Some(RefusalCode::EstimandMismatch));

    // Legacy key on right side paired with DSC estimand refuses!
    let err_legacy_right = check_comparable_for_use(
        &keys, &q_valid, &q_legacy, &dsc_mid, &dsc_mid, &transfers, true,
    )
    .expect_err("LEGACY_TG paired with DSC estimand must refuse");
    assert_eq!(err_legacy_right.code(), Some(RefusalCode::EstimandMismatch));

    // Query/Estimand condition axis mismatch (heating_rate=50 vs 10, or cooling_rate Unknown vs 10) refuses!
    let err_axis_mismatch = check_comparable_for_use(
        &keys,
        &q_bad_rate,
        &q_valid,
        &dsc_mid,
        &dsc_mid,
        &transfers,
        true,
    )
    .expect_err("heating_rate 50 vs estimand 10 must refuse");
    assert_eq!(
        err_axis_mismatch.code(),
        Some(RefusalCode::EstimandMismatch)
    );

    let err_unknown_axis = check_comparable_for_use(
        &keys,
        &q_unknown_cool,
        &q_valid,
        &dsc_mid,
        &dsc_mid,
        &transfers,
        true,
    )
    .expect_err("unknown cooling_rate vs stated estimand cooling_rate must refuse");
    assert_eq!(err_unknown_axis.code(), Some(RefusalCode::EstimandMismatch));

    // SM-1 Re-Audit Finding 1: inverted interval [320, 280] on a non-mandatory axis MUST refuse!
    let mut dsc_with_temp = dsc_mid.clone();
    dsc_with_temp.condition = dsc_with_temp
        .condition
        .with_axis(
            "temperature",
            ConditionAxis::interval(250.0, 350.0).unwrap(),
        )
        .unwrap();
    let q_inverted_temp = q_valid.clone().with(
        "temperature",
        AxisState::Stated {
            lo: 320.0,
            hi: 280.0,
        },
    );
    let err_inverted = check_comparable_for_use(
        &keys,
        &q_inverted_temp,
        &q_valid,
        &dsc_with_temp,
        &dsc_mid,
        &transfers,
        true,
    )
    .expect_err("inverted [320, 280] interval on non-mandatory axis must refuse");
    assert_eq!(err_inverted.code(), Some(RefusalCode::EstimandMismatch));

    let err_rate = check_comparable_for_use(
        &keys, &q_no_rate, &q_valid, &dsc_mid, &dsc_mid, &transfers, true,
    )
    .expect_err("missing heating_rate must refuse FCHEM-ID-MISSING-AXIS");
    assert_eq!(err_rate.code(), Some(RefusalCode::MissingAxis));

    // Spoofed key/estimand method mismatch (DSC key paired with DMA estimand) MUST refuse!
    let err_spoof = check_comparable_for_use(
        &keys, &q_valid, &q_valid, &dma_tan, &dsc_mid, &transfers, true,
    )
    .expect_err("DSC query paired with DMA estimand must refuse FCHEM-ID-ESTIMAND-MISMATCH");
    assert_eq!(err_spoof.code(), Some(RefusalCode::EstimandMismatch));

    let got_xfer = check_comparable_for_use(
        &keys,
        &q_valid,
        &q_valid,
        &dsc_mid,
        &dsc_mid_v2,
        &transfers,
        true,
    )
    .expect("valid anchor + registered transfer passes");
    assert!(got_xfer.is_some());

    emit_bd454(
        &LogLine::check("BD-454.03", "comparable-verdicts-and-guards", started)
            .input("dsc_midpoint", dsc_mid.digest_b3())
            .input("dsc_onset", dsc_onset.digest_b3())
            .input("dma_tan_delta", dma_tan.digest_b3())
            .extra(
                "transfer_uncertainty",
                json_str("transfer:ta-v1-to-v2:offset_sd"),
            ),
    );
}

/// BD-454.04: `FCHEM-ID-SOURCE-AMBIGUOUS` — two eligible cards matching one estimand without a
/// registered selector refuse rather than pick one; registered selector records chosen card;
/// ineligible cards are ignored; 1,000-case source-order permutation property.
#[test]
fn bd_454_04_source_ambiguous_planted_two_source_selector_and_1000_permutation_property() {
    let started = Instant::now();
    let est = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v1",
        10.0,
        CalibrationStatus::Calibrated,
    );
    let c1 = EligibleCard::new("card:lab-alpha-001", est.clone(), true).unwrap();
    let c2 = EligibleCard::new("card:lab-beta-002", est.clone(), true).unwrap();
    let c_inelig = EligibleCard::new("card:unverified-003", est.clone(), false).unwrap();

    // Planted two-source query without selector -> refuses FCHEM-ID-SOURCE-AMBIGUOUS, returns neither.
    let ambig_err = select_card(&est, &[c1.clone(), c2.clone()], None)
        .expect_err("two eligible cards without selector must refuse FCHEM-ID-SOURCE-AMBIGUOUS");
    assert_eq!(ambig_err.code(), Some(RefusalCode::SourceAmbiguous));

    // With registered selector -> chooses named eligible card and records selector.
    let sel = CardSelector::new(
        "sel:primary-iso11357",
        "card:lab-beta-002",
        "ISO 11357 calibrated primary lab reference",
    )
    .unwrap();
    let picked = select_card(&est, &[c1.clone(), c2.clone()], Some(&sel))
        .expect("registered selector disambiguates cleanly");
    assert_eq!(picked.card.card_id, "card:lab-beta-002");
    assert_eq!(picked.selector_used.as_ref(), Some(&sel));

    // One eligible card + one ineligible card -> returns eligible card without refusal.
    let single = select_card(&est, &[c1.clone(), c_inelig.clone()], None)
        .expect("single eligible card succeeds alongside ineligible card");
    assert_eq!(single.card.card_id, "card:lab-alpha-001");
    assert!(single.selector_used.is_none());

    // Explicit selector pointing at an ineligible/absent card refuses fail-closed even when 1 card is eligible.
    let sel_mismatch = select_card(&est, &[c1.clone(), c_inelig.clone()], Some(&sel))
        .expect_err("explicit selector naming ineligible/missing card must refuse");
    assert_eq!(sel_mismatch.code(), Some(RefusalCode::MissingAxis));

    // SM-1 Re-Audit Finding 3: struct-literal blank CardSelector or EligibleCard refuses fail-closed!
    let blank_sel = CardSelector {
        selector_id: String::new(),
        preferred_card_id: "card:lab-beta-002".to_owned(),
        rationale: "   ".to_owned(),
    };
    assert_eq!(
        select_card(&est, &[c1.clone(), c2.clone()], Some(&blank_sel))
            .unwrap_err()
            .code(),
        Some(RefusalCode::MissingAxis)
    );
    let blank_card = EligibleCard {
        card_id: String::new(),
        estimand: est.clone(),
        eligible: true,
    };
    assert_eq!(
        select_card(&est, std::slice::from_ref(&blank_card), None)
            .unwrap_err()
            .code(),
        Some(RefusalCode::MissingAxis)
    );

    // Comparison enforces card selection BEFORE comparable(a, b).
    let cmp_err = compare_selected_cards(
        &est,
        &[c1.clone(), c2.clone()],
        None,
        &est,
        std::slice::from_ref(&c1),
        None,
        &TransferRegistry::new(),
    )
    .expect_err("ambiguous left side must fail before comparable");
    assert_eq!(cmp_err.code(), Some(RefusalCode::SourceAmbiguous));

    // 1,000-case seeded source-order permutation invariance property.
    let seed = master_seed(0xBD45_4004_0000_0001);
    let cases = 1000u64;
    let pool = vec![c1, c2, c_inelig];
    for i in 0..cases {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let mut perm = pool.clone();
        // Fisher-Yates shuffle
        for idx in (1..perm.len()).rev() {
            let j = rng.below((idx + 1) as u64) as usize;
            perm.swap(idx, j);
        }
        let no_sel = select_card(&est, &perm, None);
        assert_eq!(
            no_sel.unwrap_err().code(),
            Some(RefusalCode::SourceAmbiguous),
            "permutation altered refusal at case {i} seed {s}"
        );
        let with_sel = select_card(&est, &perm, Some(&sel)).unwrap();
        assert_eq!(
            with_sel.card.card_id, "card:lab-beta-002",
            "permutation altered chosen card at case {i} seed {s}"
        );
        assert_eq!(with_sel.selector_used.as_ref(), Some(&sel));
    }

    emit_bd454(
        &LogLine::check(
            "BD-454.04",
            "source-ambiguous-selection-and-1000-perm",
            started,
        )
        .input("seed", format!("seed:{seed}"))
        .input("cases", b3(&cases.to_le_bytes()))
        .input("estimand", est.digest_b3())
        .extra("case_count", cases.to_string())
        .extra("refusal_tested", json_str("FCHEM-ID-SOURCE-AMBIGUOUS")),
    );
}

/// BD-454.05: `FCHEM-ID-JOINT-SUPPORT` — disjoint marginal axis supports refuse and are never
/// pooled; a single joint record succeeds; 1,000-case property proving adding marginal records
/// never makes an unsupported combination supported.
#[test]
fn bd_454_05_joint_support_planted_marginal_only_and_1000_marginal_addition_property() {
    let started = Instant::now();
    let est_id = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v1",
        10.0,
        CalibrationStatus::Calibrated,
    )
    .digest();

    let query = JointSupportQuery::new(
        est_id,
        BTreeMap::from([
            ("heating_rate".to_owned(), 10.0),
            ("relative_humidity".to_owned(), 50.0),
            ("temperature".to_owned(), 300.0),
        ]),
    )
    .unwrap();

    // Planted marginal-only support: each axis covered by a DIFFERENT record -> MUST refuse!
    let marg_1 = SupportRecord::new(
        "rec:rate-only",
        est_id,
        BTreeMap::from([("heating_rate".to_owned(), (5.0, 20.0))]),
    )
    .unwrap();
    let marg_2 = SupportRecord::new(
        "rec:rh-only",
        est_id,
        BTreeMap::from([("relative_humidity".to_owned(), (20.0, 80.0))]),
    )
    .unwrap();
    let marg_3 = SupportRecord::new(
        "rec:temp-only",
        est_id,
        BTreeMap::from([("temperature".to_owned(), (250.0, 350.0))]),
    )
    .unwrap();

    let err = check_joint_support(&query, &[marg_1.clone(), marg_2.clone(), marg_3.clone()])
        .expect_err("disjoint marginal records must refuse FCHEM-ID-JOINT-SUPPORT");
    assert_eq!(err.code(), Some(RefusalCode::JointSupport));

    // A single record covering all three axes jointly succeeds.
    let joint = SupportRecord::new(
        "rec:joint-full",
        est_id,
        BTreeMap::from([
            ("heating_rate".to_owned(), (5.0, 20.0)),
            ("relative_humidity".to_owned(), (20.0, 80.0)),
            ("temperature".to_owned(), (250.0, 350.0)),
        ]),
    )
    .unwrap();
    let records = [marg_1, marg_2, marg_3, joint];
    let ok = check_joint_support(&query, &records).expect("single joint record satisfies query");
    assert_eq!(ok.len(), 1);
    assert_eq!(ok[0].record_id, "rec:joint-full");

    // SM-1 Finding 4: struct-literal empty / NaN JointSupportQuery and non-finite SupportRecord fail closed.
    let empty_q = JointSupportQuery {
        estimand: est_id,
        requested_axes: BTreeMap::new(),
    };
    assert_eq!(
        check_joint_support(&empty_q, &records).unwrap_err().code(),
        Some(RefusalCode::MissingAxis)
    );
    let nan_q = JointSupportQuery {
        estimand: est_id,
        requested_axes: BTreeMap::from([("heating_rate".to_owned(), f64::NAN)]),
    };
    assert_eq!(
        check_joint_support(&nan_q, &records).unwrap_err().code(),
        Some(RefusalCode::MissingAxis)
    );
    let inf_rec = SupportRecord {
        record_id: "rec:forged-inf".to_owned(),
        estimand: est_id,
        covered_axes: BTreeMap::from([
            (
                "heating_rate".to_owned(),
                (f64::NEG_INFINITY, f64::INFINITY),
            ),
            (
                "relative_humidity".to_owned(),
                (f64::NEG_INFINITY, f64::INFINITY),
            ),
            ("temperature".to_owned(), (f64::NEG_INFINITY, f64::INFINITY)),
        ]),
    };
    assert_eq!(
        check_joint_support(&query, std::slice::from_ref(&inf_rec))
            .unwrap_err()
            .code(),
        Some(RefusalCode::JointSupport)
    );

    // 1,000-case property: adding arbitrary marginal records (each holding fewer than all
    // requested axes) NEVER makes an unsupported combination supported.
    let seed = master_seed(0xBD45_4005_0000_0001);
    let cases = 1000u64;
    let axis_names = [
        "heating_rate",
        "relative_humidity",
        "temperature",
        "frequency",
        "strain_amplitude",
    ];
    for i in 0..cases {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let k = 2 + rng.below(4) as usize; // 2..=5 requested axes
        let mut req = BTreeMap::new();
        for &ax in &axis_names[..k] {
            req.insert(ax.to_owned(), 10.0 + (rng.below(100) as f64));
        }
        let q = JointSupportQuery::new(est_id, req.clone()).unwrap();
        let n_marginals = 2 + rng.below(6) as usize;
        let mut recs = Vec::with_capacity(n_marginals);
        for m in 0..n_marginals {
            // Omit at least one requested axis so every added record is strictly marginal.
            let omit_idx = rng.below(k as u64) as usize;
            let mut covered = BTreeMap::new();
            for (idx, (ax, val)) in req.iter().enumerate() {
                if idx != omit_idx && rng.below(3) != 0 {
                    covered.insert(ax.clone(), (val - 5.0, val + 5.0));
                }
            }
            recs.push(SupportRecord::new(format!("rec:marg:{i}:{m}"), est_id, covered).unwrap());
        }
        let res = check_joint_support(&q, &recs);
        assert_eq!(
            res.unwrap_err().code(),
            Some(RefusalCode::JointSupport),
            "marginal records falsely pooled at case {i} seed {s}"
        );
    }

    emit_bd454(
        &LogLine::check("BD-454.05", "joint-support-marginal-refusal-1000", started)
            .input("seed", format!("seed:{seed}"))
            .input("cases", b3(&cases.to_le_bytes()))
            .input("estimand", b3(est_id.as_bytes()))
            .extra("case_count", cases.to_string())
            .extra("refusal_tested", json_str("FCHEM-ID-JOINT-SUPPORT")),
    );
}

#[test]
fn registry_build_and_comparable_reject_unvalidated_estimands_omitted_stated_axes_and_neg_zero_unknown()
 {
    // 1. KeyRegistry::build must validate attached Estimands (catching invalid struct literals).
    let mut bad_est = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v1",
        10.0,
        CalibrationStatus::Calibrated,
    );
    bad_est.operator.operator_id = "bad operator id with spaces".to_owned();
    let bad_entry = KeyEntry::new(
        "tg_dsc_custom",
        MethodFamily::Dsc,
        "DSC half-step",
        &["heating_rate"],
        AnchorRole::MethodKey,
    )
    .with_estimand(bad_est);
    KeyRegistry::build(vec![bad_entry], &[])
        .expect_err("KeyRegistry::build must refuse an attached Estimand that fails validate()");

    // 2. check_comparable_for_use must refuse when a query omits a ConditionAxis::Stated axis
    //    required by its paired Estimand (not only when explicitly marked Unknown).
    let keys = KeyRegistry::tg();
    let transfers = TransferRegistry::new();
    let mut dsc_with_temp = dsc_estimand(
        "dsc_half_step",
        "impl:ta-v1",
        10.0,
        CalibrationStatus::Calibrated,
    );
    dsc_with_temp.condition = dsc_with_temp
        .condition
        .with_axis(
            "temperature",
            ConditionAxis::interval(250.0, 350.0).unwrap(),
        )
        .unwrap();
    let q_omits_temp = KeyQuery::new("tg_dsc_midpoint")
        .stated("heating_rate", 10.0)
        .stated("cooling_rate", 10.0)
        .unknown("thermal_history")
        .unknown("specimen_mass");
    let q_with_temp = q_omits_temp.clone().stated("temperature", 300.0);

    let err_omit_left = check_comparable_for_use(
        &keys,
        &q_omits_temp,
        &q_with_temp,
        &dsc_with_temp,
        &dsc_with_temp,
        &transfers,
        true,
    )
    .expect_err("omitting a stated estimand condition axis on left query must refuse");
    assert_eq!(err_omit_left.code(), Some(RefusalCode::EstimandMismatch));

    let err_omit_right = check_comparable_for_use(
        &keys,
        &q_with_temp,
        &q_omits_temp,
        &dsc_with_temp,
        &dsc_with_temp,
        &transfers,
        true,
    )
    .expect_err("omitting a stated estimand condition axis on right query must refuse");
    assert_eq!(err_omit_right.code(), Some(RefusalCode::EstimandMismatch));

    assert!(
        check_comparable_for_use(
            &keys,
            &q_with_temp,
            &q_with_temp,
            &dsc_with_temp,
            &dsc_with_temp,
            &transfers,
            true,
        )
        .expect("supplying the stated condition axis on both queries passes")
        .is_none()
    );

    // 3. KeyQuery::from_validity must recognize (-0.0, 0.0) on *_known as AxisState::Unknown.
    let mut bounds = BTreeMap::new();
    bounds.insert("heating_rate".to_owned(), (10.0, 10.0));
    bounds.insert("heating_rate_known".to_owned(), (-0.0, 0.0));
    bounds.insert("cooling_rate".to_owned(), (10.0, 10.0));
    bounds.insert("thermal_history_known".to_owned(), (0.0, -0.0));
    bounds.insert("specimen_mass_known".to_owned(), (-0.0, -0.0));
    let q_neg_zero = KeyQuery::from_validity("tg_dsc_midpoint", &bounds);
    assert_eq!(
        q_neg_zero.axes().get("heating_rate"),
        Some(&AxisState::Unknown)
    );
    assert_eq!(
        q_neg_zero.axes().get("thermal_history"),
        Some(&AxisState::Unknown)
    );
    assert_eq!(
        q_neg_zero.axes().get("specimen_mass"),
        Some(&AxisState::Unknown)
    );
    let err = keys
        .check_query(&q_neg_zero)
        .expect_err("(-0.0, 0.0) heating_rate_known must trigger OPEN-ID-01 refusal");
    assert_eq!(err.code(), Some(RefusalCode::MissingAxis));
}
