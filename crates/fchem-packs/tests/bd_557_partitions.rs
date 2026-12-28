//! BD-557.04: `data/chemdb/models/` and `data/inferred/` partitions, each with its own seal:
//! - Both committed partitions scan and pass `check_seal_file` independently of `data/chemdb/`.
//! - Each partition's seal changes when its own records change and NOT when the other partition changes.
//! - `data/chemdb/models/` binds `origin = Calibrated` and `role = calibrated-model`; `data/inferred/`
//!   binds `role = latent-state`; offering an observation to either partition refuses `FCHEM-DATA-ROLE-DESTINATION`.
//! - 256-case seeded file-order permutation property proving seal independence from write/file order.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::{emit, material_tsv, place};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{ClaimSelector, ProvenanceChain, RootKind, StepKind};
use fchem_packs::pack::PackRole;
use fchem_packs::seal::{Partition, SealedCorpus};
use std::path::Path;
use support::{
    Rng, Scalar, calibrated, chain, material, measured, provenance_ext, request, scratch, workspace,
};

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
    req.extensions = vec![provenance_ext(vec![chain(
        Some(RootKind::LabAcquisition),
        0x1a,
        &[StepKind::LatentStateInference],
    )])];
    emit(&req).expect("role-bound latent-state pack emits")
}

#[test]
fn inferred_claims_each_need_a_typed_inference_on_a_covering_chain() {
    let id = "fchem-inferred-coverage";
    let m = material(
        id,
        "synthetic latent-state comparison",
        "CC-BY-4.0",
        &[
            Scalar::new("density", "1010", "kg/m3"),
            Scalar::new("glass_transition_temperature", "320", "K"),
        ],
    );
    // A claim's id holds the digest of the table it was read from, and `emit` writes that table
    // anew. So the ids come from the table as emitted, not from the one handed in.
    let emitted = material_tsv::read(&material_tsv::write(&m).unwrap()).unwrap();
    let selectors: Vec<_> = emitted
        .pack
        .claims()
        .claims_ordered()
        .map(|(id, _)| {
            let fs_blake3::ContentHash(digest) = id.0;
            ClaimSelector::Claim(digest)
        })
        .collect();
    assert_eq!(selectors.len(), 2);
    let mut req = request(id, m, measured(9), LicenseTier::OpenRedistributable);
    emit(&req).expect("the original acquisitions can enter the observation partition");
    req.role = PackRole::LatentState;
    let mut acquisition = chain(Some(RootKind::LabAcquisition), 1, &[StepKind::Acquisition]);
    acquisition.steps[0].label = "latent-state-inference".into();
    let inference = |claims| ProvenanceChain {
        claims,
        ..chain(
            Some(RootKind::LabAcquisition),
            2,
            &[StepKind::LatentStateInference],
        )
    };
    for chains in [
        vec![chain(Some(RootKind::LabAcquisition), 1, &[])],
        vec![acquisition.clone()],
        vec![
            acquisition.clone(),
            inference(ClaimSelector::Claim([0xee; 32])),
        ],
        vec![acquisition.clone(), inference(selectors[0])],
    ] {
        req.extensions = vec![provenance_ext(chains)];
        let refused = emit(&req).expect_err("an observation cannot stand in for an inference");
        assert_eq!(refused.rule, Rule::RoleDestination);
        assert!(
            refused.reason.contains("latent-state-inference"),
            "{}",
            refused.reason
        );
    }
    // Supporting acquisition chains may be present in either order.
    req.extensions = vec![provenance_ext(vec![
        inference(selectors[0]),
        acquisition,
        inference(selectors[1]),
    ])];
    let pack = emit(&req).expect("each claim is covered by a typed inference");

    // A coherent COMPOSITE with a new extension digest can arrive from
    // outside the emitter. Check the same claim binding when scanning.
    let good_root = scratch("bd55704-typed");
    let good = good_root.join(Partition::Inferred.relative_dir());
    place(&pack, &good).unwrap();
    SealedCorpus::scan(&good, Partition::Inferred).unwrap();
    let bad_root = scratch("bd55704-root-only");
    let bad = bad_root.join(Partition::Inferred.relative_dir());
    let files = support::with_part(
        &pack.files,
        "provenance_ext",
        &support::lab_provenance().bytes,
    );
    support::plant_dir(&bad.join(id), &files);
    let refused = SealedCorpus::scan(&bad, Partition::Inferred)
        .expect_err("an authenticated file list cannot replace an inference");
    assert_eq!(refused.rule, Rule::RoleDestination);
    assert!(refused.reason.contains("latent-state-inference"));

    // Root lint must visit this partition. It reports every finding and
    // honours --rules independently of the stricter scan above.
    let lint = |root: &Path, rules: &str| {
        support::fchem_pack(&["lint", "--root", root.to_str().unwrap(), "--rules", rules])
    };
    for (root, rules) in [(&good_root, "NL-05"), (&bad_root, "NL-01")] {
        let (code, out, err) = lint(root, rules);
        assert_eq!(code, Some(0), "{out}{err}");
        assert!(out.contains("lint\tpacks=1\tfindings=0"), "{out}");
    }
    let (code, out, err) = lint(&bad_root, "NL-05");
    assert_eq!(code, Some(1), "{out}{err}");
    let finding = format!("finding\tNL-05\t{id}\tmissing-inference\t");
    assert_eq!(out.matches(&finding).count(), 2, "{out}");
    assert!(out.contains("lint\tpacks=1\tfindings=2"), "{out}");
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
    assert!(m1_text.contains("\tCalibrated\tcalibrated-model\t"));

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
        for i in (1..4usize).rev() {
            let j = rng.index(i + 1);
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

#[test]
fn relative_placement_keeps_the_working_directory() {
    // Isolate each working directory from the rest of the test process.
    const CASE: &str = "FCHEM_BD557_RELATIVE_TARGET";
    if let Some(case) = std::env::var_os(CASE) {
        let here = Path::new(".");
        let obs = support::simple_pack(
            "fchem-relative-obs",
            "1000",
            LicenseTier::OpenRedistributable,
        );
        let latent = emit_inferred_pack("fchem-relative-latent", "1020");
        let check = fchem_packs::emit::check_place;
        let refuse_seal = |partition, rule| {
            let empty = SealedCorpus::scan(here, partition).unwrap();
            assert!(empty.packs.is_empty());
            assert_eq!(empty.write_seal_file().unwrap_err().rule, rule);
            assert!(std::fs::read_dir(here).unwrap().next().is_none());
        };
        match case.to_str().unwrap() {
            "data/inferred" => {
                check(&latent, here).unwrap();
                assert_eq!(check(&obs, here).unwrap_err().rule, Rule::RoleDestination);
                assert_eq!(
                    check(&latent, Path::new("../chemdb")).unwrap_err().rule,
                    Rule::RoleDestination
                );
                for partition in [Partition::Root, Partition::Models] {
                    refuse_seal(partition, Rule::RoleDestination);
                }
            }
            "data/chemdb" => {
                check(&obs, here).unwrap();
                assert_eq!(
                    check(&latent, here).unwrap_err().rule,
                    Rule::RoleDestination
                );
                assert_eq!(
                    check(&obs, Path::new("../inferred")).unwrap_err().rule,
                    Rule::RoleDestination
                );
                refuse_seal(Partition::Inferred, Rule::RoleDestination);
            }
            "frankensim/data/matdb" => {
                assert_eq!(check(&obs, here).unwrap_err().rule, Rule::FrankensimTree);
                refuse_seal(Partition::Root, Rule::FrankensimTree);
            }
            _ => panic!("unexpected placement case"),
        }
        println!("relative placement checked");
        return;
    }
    let root = scratch("bd557-relative-paths");
    for case in ["data/inferred", "data/chemdb", "frankensim/data/matdb"] {
        std::fs::create_dir_all(root.join(case)).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .current_dir(root.join(case))
            .env(CASE, case)
            .args([
                "--exact",
                "relative_placement_keeps_the_working_directory",
                "--nocapture",
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success()
                && String::from_utf8_lossy(&result.stdout).contains("relative placement checked"),
            "{case}: {result:?}"
        );
    }
}

#[test]
fn physical_data_inferred_and_chemdb_role_placement_checks() {
    let obs_id = "fchem-material-inferred-obs";
    let obs = support::simple_pack(obs_id, "1000", LicenseTier::OpenRedistributable);
    let latent_id = "fchem-inferred-role-ctrl";
    let latent = emit_inferred_pack(latent_id, "1020");

    // 1. Direct placement of an observation under ROOT/data/inferred refuses and writes nothing.
    let obs_root = scratch("bd55704-phys-obs-inferred");
    let obs_inferred = obs_root.join(Partition::Inferred.relative_dir());
    let err =
        place(&obs, &obs_inferred).expect_err("observation placed under data/inferred must refuse");
    assert_eq!(err.rule, Rule::RoleDestination);
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    assert!(
        !obs_inferred.join(obs_id).exists(),
        "refused placement must not write the pack directory"
    );

    // 2. Root lint --rules NL-01 reports inference-placement on the directly planted observation.
    support::plant_dir(&obs_inferred.join(obs_id), &obs.files);
    let (code, out, err) = support::fchem_pack(&[
        "lint",
        "--root",
        obs_root.to_str().unwrap(),
        "--rules",
        "NL-01",
    ]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        out.contains(&format!(
            "finding\tNL-01\t{obs_id}\tinference-placement\tFCHEM-DATA-ROLE-DESTINATION\t"
        )),
        "{out}"
    );
    assert!(out.contains("lint\tpacks=1\tfindings=1"), "{out}");

    // 3. Valid latent-state control places and passes root lint under ROOT/data/inferred,
    //    but direct placement under ROOT/data/chemdb refuses without writing.
    let ctrl_root = scratch("bd55704-phys-latent-ctrl");
    let ctrl_inferred = ctrl_root.join(Partition::Inferred.relative_dir());
    let ctrl_chemdb = ctrl_root.join(Partition::Root.relative_dir());
    place(&latent, &ctrl_inferred).expect("valid latent pack places under data/inferred");
    let (code, out, err) = support::fchem_pack(&["lint", "--root", ctrl_root.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains(&format!("pass\t{latent_id}\n")), "{out}");
    assert!(out.contains("lint\tpacks=1\tfindings=0"), "{out}");

    let err =
        place(&latent, &ctrl_chemdb).expect_err("latent pack placed under data/chemdb must refuse");
    assert_eq!(err.rule, Rule::RoleDestination);
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    assert!(
        !ctrl_chemdb.join(latent_id).exists(),
        "refused placement must not write the pack directory"
    );
}
