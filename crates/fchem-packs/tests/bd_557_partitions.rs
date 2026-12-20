//! BD-557.04: `data/chemdb/models/` and `data/inferred/` partitions, each with its own seal:
//! - Both committed partitions scan and pass `check_seal_file` independently of `data/chemdb/`.
//! - Each partition's seal changes when its own records change and NOT when the other partition changes.
//! - `data/chemdb/models/` binds `origin = Calibrated` and `role = calibrated-model`; `data/inferred/`
//!   binds `role = latent-state`; offering an observation to either partition refuses `FCHEM-DATA-ROLE-DESTINATION`.
//! - 256-case seeded file-order permutation property proving seal independence from write/file order.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::{emit, place};
use fchem_packs::emit::material_tsv::Scalar;
use fchem_packs::licence::LicenseTier;
use fchem_packs::pack::PackRole;
use fchem_packs::seal::{Partition, SealedCorpus};
use std::path::Path;
use support::{Rng, calibrated, material, measured, request, scratch, workspace};

const SEED_PERM: u64 = 0xBD55_7004_2026_1220;
const PERM_CASES: usize = 256;

fn emit_model_pack(id: &str, value: &str) -> fchem_packs::emit::EmittedPack {
    let m = material(
        id,
        &format!("calibrated prony card {id}"),
        "CC-BY-4.0",
        &[Scalar::new("density", value, "kg/m3")],
    );
    let mut req = request(id, m, calibrated(7), LicenseTier::OpenRedistributable);
    req.role = PackRole::CalibratedModel;
    emit(&req).expect("calibrated model pack emits")
}

fn emit_inferred_pack(id: &str, value: &str) -> fchem_packs::emit::EmittedPack {
    let m = material(
        id,
        &format!("latent-state inference {id}"),
        "CC-BY-4.0",
        &[Scalar::new("density", value, "kg/m3")],
    );
    let mut req = request(id, m, measured(9), LicenseTier::OpenRedistributable);
    req.role = PackRole::LatentState;
    emit(&req).expect("role-bound latent-state pack emits")
}

#[test]
fn bd_557_04_committed_partitions_and_independent_seals() {
    let ws = workspace();

    // 1. Committed `data/chemdb/models/` and `data/inferred/` partitions scan cleanly and verify their own SEALs.
    let models = SealedCorpus::scan(&ws.join(Partition::Models.relative_dir()), Partition::Models)
        .expect("committed data/chemdb/models scans");
    models
        .check_seal_file()
        .expect("committed data/chemdb/models/SEAL matches");

    let inferred = SealedCorpus::scan(
        &ws.join(Partition::Inferred.relative_dir()),
        Partition::Inferred,
    )
    .expect("committed data/inferred scans");
    inferred
        .check_seal_file()
        .expect("committed data/inferred/SEAL matches");

    // `data/chemdb` root seal stays untouched by models/ and inferred/.
    let root = SealedCorpus::scan(&ws.join(Partition::Root.relative_dir()), Partition::Root)
        .expect("committed data/chemdb scans");
    root.check_seal_file()
        .expect("committed data/chemdb/SEAL matches");

    // 2. Partition independence: mutating `models/` changes ONLY models' seal, mutating `inferred/` changes ONLY inferred's seal.
    let tmp = scratch("bd55704-partition-independence");
    let m_dir = tmp.join(Partition::Models.relative_dir());
    let i_dir = tmp.join(Partition::Inferred.relative_dir());

    let m0 = SealedCorpus::scan(&m_dir, Partition::Models).unwrap();
    let i0 = SealedCorpus::scan(&i_dir, Partition::Inferred).unwrap();
    m0.write_seal_file().unwrap();
    i0.write_seal_file().unwrap();

    // Add a calibrated model card to models/.
    let card1 = emit_model_pack("fchem-constitutive-prony-a", "1050");
    place(&card1, &m_dir).unwrap();
    let m1 = SealedCorpus::scan(&m_dir, Partition::Models).unwrap();
    let i1 = SealedCorpus::scan(&i_dir, Partition::Inferred).unwrap();
    assert_ne!(m1.digest, m0.digest, "adding a model pack must change models seal");
    assert_eq!(i1.digest, i0.digest, "adding a model pack must NOT change inferred seal");
    let m1_text = m1.seal_text();
    assert!(m1_text.contains("\tcalibrated\tcalibrated-model\t"));

    // Add a role-bound latent-state pack to inferred/.
    let inf1 = emit_inferred_pack("fchem-inferred-nue-a", "1020");
    place(&inf1, &i_dir).unwrap();
    let m2 = SealedCorpus::scan(&m_dir, Partition::Models).unwrap();
    let i2 = SealedCorpus::scan(&i_dir, Partition::Inferred).unwrap();
    assert_eq!(m2.digest, m1.digest, "adding an inferred pack must NOT change models seal");
    assert_ne!(i2.digest, i1.digest, "adding an inferred pack must change inferred seal");
    let i2_text = i2.seal_text();
    assert!(i2_text.contains("\tlatent-state\t"));

    // 3. Wrong partition placement refuses FCHEM-DATA-ROLE-DESTINATION.
    let bad_dir = scratch("bd55704-wrong-partition");
    let obs_pack = support::simple_pack("fchem-material-obs-a", "1000", LicenseTier::OpenRedistributable);
    place(&obs_pack, &bad_dir.join("models")).unwrap();
    let err_m = SealedCorpus::scan(&bad_dir.join("models"), Partition::Models)
        .expect_err("observation in models/ must refuse");
    assert_eq!(err_m.rule, Rule::RoleDestination);
    assert_eq!(err_m.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));

    place(&obs_pack, &bad_dir.join("inferred")).unwrap();
    let err_i = SealedCorpus::scan(&bad_dir.join("inferred"), Partition::Inferred)
        .expect_err("observation in inferred/ must refuse");
    assert_eq!(err_i.rule, Rule::RoleDestination);
    assert_eq!(err_i.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
}

fn place_in_order(dir: &Path, packs: &[fchem_packs::emit::EmittedPack], order: &[usize]) {
    for &idx in order {
        place(&packs[idx], dir).unwrap();
    }
}

#[test]
fn bd_557_04_property_partition_seals_order_independent_256_permutations() {
    let mut rng = Rng::new(SEED_PERM);
    let model_packs = vec![
        emit_model_pack("fchem-constitutive-p1", "1010"),
        emit_model_pack("fchem-constitutive-p2", "1020"),
        emit_model_pack("fchem-constitutive-p3", "1030"),
        emit_model_pack("fchem-constitutive-p4", "1040"),
    ];
    let inferred_packs = vec![
        emit_inferred_pack("fchem-inferred-n1", "910"),
        emit_inferred_pack("fchem-inferred-n2", "920"),
        emit_inferred_pack("fchem-inferred-n3", "930"),
        emit_inferred_pack("fchem-inferred-n4", "940"),
    ];

    let base_root = scratch("bd55704-perm-base");
    place_in_order(&base_root.join("models"), &model_packs, &[0, 1, 2, 3]);
    place_in_order(&base_root.join("inferred"), &inferred_packs, &[0, 1, 2, 3]);
    let base_m = SealedCorpus::scan(&base_root.join("models"), Partition::Models).unwrap().digest;
    let base_i = SealedCorpus::scan(&base_root.join("inferred"), Partition::Inferred).unwrap().digest;

    for case in 0..PERM_CASES {
        let mut order = [0usize, 1, 2, 3];
        for i in (1..4).rev() {
            let j = rng.below(i + 1);
            order.swap(i, j);
        }
        let dir = scratch(&format!("bd55704-perm-{case}"));
        place_in_order(&dir.join("models"), &model_packs, &order);
        place_in_order(&dir.join("inferred"), &inferred_packs, &order);
        let dm = SealedCorpus::scan(&dir.join("models"), Partition::Models).unwrap().digest;
        let di = SealedCorpus::scan(&dir.join("inferred"), Partition::Inferred).unwrap().digest;
        assert_eq!(
            dm, base_m,
            "seed={SEED_PERM:#x} case={case} partition=models seal depended on order={order:?}"
        );
        assert_eq!(
            di, base_i,
            "seed={SEED_PERM:#x} case={case} partition=inferred seal depended on order={order:?}"
        );
    }
}
