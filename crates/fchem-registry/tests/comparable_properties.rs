//! Property and metamorphic tests for `BD-454.06`:
//! 1. Symmetry of `Same` across 1,000 seeded estimand pairs (`comparable(a, b) == Same` iff
//!    `comparable(b, a) == Same`).
//! 2. Operator separation across 1,000 seeded pairs differing only in `operator` (never `Same`).
//! 3. Metamorphic: re-keying all 5 `seed-v1` Tg rows (`data/chemreg/rekey/fchem.rekey.*.tsv`,
//!    BD-055.03) leaves every row's semantic estimand unchanged and mints zero anchors.

mod support;

use fchem_elements::codec;
use fchem_registry::record::rekey;
use fchem_registry::{
    CalibrationStatus, CheckpointClass, Comparability, ConditionAxis, Estimand, InterventionSpec,
    KeyRegistry, MeasurementOperatorRef, MethodFamily, PopulationScale, QUANTITY_KINDS, Rekey,
    TargetCondition, TransferRegistry, comparable, estimand_digest, estimand_for_seed_v1_row,
    estimand_of_rekey,
};
use std::path::Path;
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, master_seed};

fn emit_bd454(line: &LogLine) {
    let rendered = line.render();
    if std::env::var("FCHEM_BD454_EMIT_LOGS").is_ok_and(|v| v == "1") {
        println!("BD454_LOG_LINE:{rendered}");
    }
}

fn draw_estimand(rng: &mut Rng) -> Estimand {
    let quantity = QUANTITY_KINDS[rng.below(QUANTITY_KINDS.len() as u64) as usize];
    let scale = PopulationScale::ALL[rng.below(PopulationScale::ALL.len() as u64) as usize];
    let cp = CheckpointClass::ALL[rng.below(CheckpointClass::ALL.len() as u64) as usize];
    let history = InterventionSpec::new(
        format!("c{}", rng.below(4)),
        format!("r{}", rng.below(4)),
        cp,
    )
    .unwrap();
    let method = MethodFamily::ALL[rng.below(MethodFamily::ALL.len() as u64) as usize];
    let cal = if rng.below(4) == 0 {
        CalibrationStatus::Uncalibrated
    } else {
        CalibrationStatus::Calibrated
    };
    let operator = MeasurementOperatorRef::new(
        format!("op:{}", rng.below(4)),
        method,
        format!("conv_{}", rng.below(4)),
        format!("impl:{}", rng.below(4)),
        cal,
    )
    .unwrap();
    let rate = ConditionAxis::point(5.0 + (rng.below(4) as f64) * 5.0).unwrap();
    let condition = TargetCondition::from_axes([("heating_rate", rate)]).unwrap();
    Estimand::new(quantity, scale, history, operator, condition)
}

#[test]
fn bd_454_06_property_same_symmetry_over_1000_seeded_pairs() {
    let started = Instant::now();
    let seed = master_seed(0xBD45_4006_0000_0001);
    let cases = 1000u64;
    let transfers = TransferRegistry::new();
    let mut same_count = 0u64;

    for i in 0..cases {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let a = draw_estimand(&mut rng);
        let b = if rng.below(3) == 0 {
            a.clone()
        } else {
            draw_estimand(&mut rng)
        };
        let ab = comparable(&a, &b, &transfers) == Comparability::Same;
        let ba = comparable(&b, &a, &transfers) == Comparability::Same;
        assert_eq!(
            ab, ba,
            "Same symmetry violated at case {i} seed {s}: a={a:?}, b={b:?}"
        );
        if ab {
            same_count += 1;
        }
    }
    assert!(same_count > 100, "generator must exercise both Same and non-Same pairs");

    emit_bd454(
        &LogLine::check("BD-454.06", "property/same-symmetry", started)
            .input("seed", format!("seed:{seed}"))
            .input("cases", b3(&cases.to_le_bytes()))
            .input("replay", b3(&seed.to_le_bytes()))
            .extra("case_count", cases.to_string())
            .extra("same_pairs", same_count.to_string()),
    );
}

#[test]
fn bd_454_06_property_differing_operators_never_same_over_1000_seeded_pairs() {
    let started = Instant::now();
    let seed = master_seed(0xBD45_4006_0000_0002);
    let cases = 1000u64;
    let transfers = TransferRegistry::new();

    for i in 0..cases {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let a = draw_estimand(&mut rng);
        let mut b = a.clone();
        // Force b.operator to differ from a.operator while keeping all other 4 fields identical.
        match rng.below(4) {
            0 => b.operator.operator_id = format!("{}_alt", a.operator.operator_id),
            1 => b.operator.convention = format!("{}_alt", a.operator.convention),
            2 => b.operator.implementation_id = format!("{}_v2", a.operator.implementation_id),
            _ => {
                b.operator.method_family = if a.operator.method_family == MethodFamily::Dsc {
                    MethodFamily::Dma
                } else {
                    MethodFamily::Dsc
                };
            }
        }
        assert_ne!(a.operator, b.operator, "case {i} seed {s}");
        assert_ne!(
            comparable(&a, &b, &transfers),
            Comparability::Same,
            "differing operators returned Same at case {i} seed {s}: a={a:?}, b={b:?}"
        );
        assert_ne!(
            comparable(&b, &a, &transfers),
            Comparability::Same,
            "differing operators returned Same (reversed) at case {i} seed {s}"
        );
    }

    emit_bd454(
        &LogLine::check("BD-454.06", "property/differing-operators-never-same", started)
            .input("seed", format!("seed:{seed}"))
            .input("cases", b3(&cases.to_le_bytes()))
            .input("replay", b3(&seed.to_le_bytes()))
            .extra("case_count", cases.to_string()),
    );
}

/// The five §30.6 pre-rekey `seed-v1` Tg rows typed directly from the upstream pack table
/// (independent of the on-disk `data/chemreg/rekey/` files): `(pack_id, claim_id, source_key,
/// method_family, unknown_axes)`.
const UPSTREAM_SEED_V1_ROWS: [(&str, &str, &str, MethodFamily, &[&str]); 5] = [
    (
        "glass-borosilicate-duran-ntrs-19860021558",
        "glass-transition-temperature",
        "glass_transition_temperature",
        MethodFamily::Unstated,
        &["test_method_known"],
    ),
    (
        "henkel-loctite-ea9466-seven-day-film-2025",
        "glass-transition",
        "glass_transition_temperature",
        MethodFamily::Dma,
        &["dma_convention_known"],
    ),
    (
        "rosin-glass-transition-woodhouse-euphonics-9-6",
        "violin-rosin-glass-transition",
        "violin_rosin_glass_transition_temperature",
        MethodFamily::Dsc,
        &["dsc_convention_known", "heating_rate_known"],
    ),
    (
        "rosin-glass-transition-woodhouse-euphonics-9-6",
        "bass-rosin-glass-transition",
        "double_bass_rosin_glass_transition_temperature",
        MethodFamily::Dsc,
        &["dsc_convention_known", "heating_rate_known"],
    ),
    (
        "rosin-violin-glass-transition-woodhouse-galluzzo-2025",
        "glass-transition-temperature",
        "glass_transition_temperature_about",
        MethodFamily::Calorimetry,
        &["dsc_convention_known", "heating_rate_known"],
    ),
];

#[test]
fn bd_454_06_metamorphic_rekeying_seed_v1_leaves_every_estimand_unchanged() {
    let started = Instant::now();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let rekey_dir = repo_root.join("data/chemreg/rekey");
    let keys = KeyRegistry::tg();
    let loaded = rekey::load_dir(&rekey_dir).expect("load 5 committed seed-v1 rekey.v1 records");
    assert_eq!(loaded.len(), 5, "all five seed-v1 Tg rekey records must exist");

    let mut payload = Vec::new();
    for (pack_id, claim_id, expected_source_key, method, unknown_axes) in UPSTREAM_SEED_V1_ROWS {
        let rec = loaded
            .iter()
            .find(|r| r.pack().pack_id() == pack_id && r.claim_id() == claim_id)
            .unwrap_or_else(|| panic!("missing rekey record for ({pack_id}, {claim_id})"));
        assert_eq!(rec.source_key(), expected_source_key);
        let target_entry = rec.validate(&keys).expect("committed rekey.v1 record validates");
        assert!(
            !rec.anchor_eligible(),
            "re-keying seed-v1 must never mint an anchor (KILL-ID-01)"
        );
        assert!(target_entry.estimand_digest().is_some());

        // 1. Pre-rekey semantic estimand from the upstream §30.6 row definition.
        let before = estimand_for_seed_v1_row(pack_id, claim_id, method, unknown_axes).unwrap();
        // 2. Post-rekey semantic estimand derived from the validated on-disk Rekey record,
        //    plus text & binary codec round-trips.
        let after = estimand_of_rekey(rec).unwrap();
        let via_text = Rekey::parse_text(&rec.to_text()).unwrap();
        let via_codec: Rekey = codec::decode(&codec::encode(rec)).unwrap();
        let after_text = estimand_of_rekey(&via_text).unwrap();
        let after_codec = estimand_of_rekey(&via_codec).unwrap();

        assert_eq!(
            estimand_digest(&before),
            estimand_digest(&after),
            "re-keying ({pack_id}, {claim_id}) from `{}` -> `{}` altered estimand!",
            rec.source_key(),
            rec.target_key()
        );
        assert_eq!(estimand_digest(&after_text), estimand_digest(&before));
        assert_eq!(estimand_digest(&after_codec), estimand_digest(&before));

        // 3. Re-keying ONLY key spelling fields (`source_key`, `compiled_key`, `source_label`)
        //    leaves the estimand invariant.
        let mut renamed_fields = rec.to_fields();
        renamed_fields.source_key = "renamed_upstream_tg_key".to_owned();
        renamed_fields.compiled_key = "renamed-upstream-tg-key".to_owned();
        renamed_fields.source_label = Some("renamed_upstream_tg_key".to_owned());
        let renamed_rec = Rekey::new(renamed_fields).unwrap();
        assert_eq!(
            estimand_digest(&estimand_of_rekey(&renamed_rec).unwrap()),
            estimand_digest(&before),
            "changing only key spelling must leave estimand unchanged"
        );

        // 4. Non-degeneracy sensitivity check: changing physical `method_family` DOES change the
        //    estimand digest (proving the metamorphic relation is non-tautological).
        let mut altered_method = rec.to_fields();
        altered_method.method_family = if method == MethodFamily::Tma {
            MethodFamily::Dsc
        } else {
            MethodFamily::Tma
        };
        let altered_rec = Rekey::new(altered_method).unwrap();
        assert_ne!(
            estimand_digest(&estimand_of_rekey(&altered_rec).unwrap()),
            estimand_digest(&before),
            "mutating method_family must change the estimand digest"
        );

        payload.extend_from_slice(pack_id.as_bytes());
        payload.extend_from_slice(claim_id.as_bytes());
        payload.extend_from_slice(estimand_digest(&after).as_bytes());
    }

    emit_bd454(
        &LogLine::check("BD-454.06", "metamorphic/seed-v1-rekey-estimand-invariance", started)
            .input("seed_v1_rekey_rows", b3(&payload))
            .extra("rows_checked", loaded.len().to_string()),
    );
}
