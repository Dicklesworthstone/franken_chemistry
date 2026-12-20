//! BD-158.03: Transitive-closure dependence-block freezing and grouped-split enforcement
//! (INV-DATA-01, INV-DATA-02, OPEN-DATA-03; `FCHEM-DATA-SPLIT-CUTS-GROUP`).

use fchem_vv::gauntlet::clusters::{
    DependenceProvenance, DependenceRelation, DependenceRelationKind, StratumScope,
    UnitProvenance, freeze_dependence_blocks,
};
use fchem_vv::harness::log::{LogLine, b3};
use std::time::Instant;

const SEED_BD_158_03: u64 = 0xBD15_8003_2026_1220;
const CASES: u64 = 256;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = (self.next() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

fn stratum(family: &str, method: &str) -> StratumScope {
    StratumScope {
        family_id: family.to_owned(),
        method_id: method.to_owned(),
        frozen_model_id: Some("model-v1".to_owned()),
    }
}

fn unit(
    id: &str,
    family: &str,
    lineage: Option<&str>,
    lot: Option<&str>,
    specimen: Option<&str>,
) -> UnitProvenance {
    UnitProvenance {
        unit_id: id.to_owned(),
        stratum: stratum(family, "tg_dsc_midpoint"),
        dependence: lineage.map(|l| DependenceProvenance {
            primary_reference_lineage: Some(l.to_owned()),
            lab_or_independence_group: None,
            lot_or_batch: lot.map(str::to_owned),
            specimen_id: specimen.map(str::to_owned),
            shared_draw_or_fit: None,
        }),
    }
}

#[test]
fn bd_158_03_unit_independent_clusters_grouped_split_and_missing_provenance() {
    let started = Instant::now();

    // u1 & u2 share lineage L1; u2 & u3 share lot LOT-A -> transitive closure collapses {u1, u2, u3} into 1 cluster.
    // u4 & u5 share specimen SP-9 -> 1 cluster.
    // u6 has SAME family ("pu_foam") & SAME frozen model, but independent lineage L3 -> stays SEPARATE cluster!
    let units = vec![
        unit("u1", "pu_foam", Some("L1"), None, None),
        unit("u2", "pu_foam", Some("L1"), Some("LOT-A"), None),
        unit("u3", "pu_foam", Some("L2"), Some("LOT-A"), None),
        unit("u4", "pu_foam", Some("L4"), None, Some("SP-9")),
        unit("u5", "pu_foam", Some("L5"), None, Some("SP-9")),
        unit("u6", "pu_foam", Some("L3"), None, None),
    ];

    let frozen = freeze_dependence_blocks(&units, &[]).expect("freeze succeeds");
    assert_eq!(frozen.n_rows, 6);
    assert_eq!(frozen.n_clusters, 3);
    assert!(frozen.promotion_eligible);
    frozen.check_promotion_eligible().expect("promotion eligible");

    assert_eq!(frozen.unit_to_cluster["u1"], frozen.unit_to_cluster["u3"]);
    assert_eq!(frozen.unit_to_cluster["u4"], frozen.unit_to_cluster["u5"]);
    assert_ne!(frozen.unit_to_cluster["u6"], frozen.unit_to_cluster["u1"]);
    assert_ne!(frozen.unit_to_cluster["u6"], frozen.unit_to_cluster["u4"]);

    // Pooled random split cutting {u1, u2, u3} refuses FCHEM-DATA-SPLIT-CUTS-GROUP.
    let cut_err = frozen
        .validate_grouped_split(&["u1", "u2", "u4", "u5"], &["u3", "u6"])
        .expect_err("split cutting dependence block must refuse");
    assert_eq!(cut_err.code, Some("FCHEM-DATA-SPLIT-CUTS-GROUP"));

    // Grouped split keeping every block intact passes.
    frozen
        .validate_grouped_split(&["u1", "u2", "u3", "u6"], &["u4", "u5"])
        .expect("grouped split must pass");

    // Explicit SharedDrawOrFit edge merges strata when units share fit data.
    let merged = freeze_dependence_blocks(
        &units,
        &[DependenceRelation {
            left_unit: "u1".into(),
            right_unit: "u6".into(),
            kind: DependenceRelationKind::SharedDrawOrFit,
            shared_key: "fit-cv-fold-0".into(),
        }],
    )
    .expect("freeze with edge");
    assert_eq!(merged.n_clusters, 2);

    // Missing dependence provenance blocks promotion.
    let mut with_missing = units;
    with_missing.push(unit("u7", "pu_foam", None, None, None));
    let blocked = freeze_dependence_blocks(&with_missing, &[]).expect("freezes with warning");
    assert!(!blocked.promotion_eligible);
    assert_eq!(blocked.missing_provenance_units, vec!["u7".to_owned()]);
    assert!(blocked.check_promotion_eligible().is_err());

    let mut line = LogLine::check("BD-158.03", "clusters", started);
    line.inputs
        .push(("manifest".into(), b3(&frozen.cluster_manifest_hash)));
    line.extra.push(("n_rows".into(), frozen.n_rows.to_string()));
    line.extra
        .push(("n_clusters".into(), frozen.n_clusters.to_string()));
    assert!(line.render().is_ok());
}

#[test]
fn bd_158_03_property_cluster_count_and_manifest_hash_invariance_256_cases() {
    let started = Instant::now();
    let mut rng = Rng(SEED_BD_158_03);
    for case in 0..CASES {
        let k_blocks = 2 + (rng.next() as usize % 5);
        let mut base_units = Vec::new();
        for b in 0..k_blocks {
            let block_size = 1 + (rng.next() as usize % 3);
            for m in 0..block_size {
                base_units.push(unit(
                    &format!("c{case}_b{b}_m{m}"),
                    "shared_family",
                    Some(&format!("lineage_{case}_{b}")),
                    None,
                    None,
                ));
            }
        }
        let ref_map = freeze_dependence_blocks(&base_units, &[])
            .unwrap_or_else(|e| panic!("seed={SEED_BD_158_03:#x} case={case} base failed: {e}"));
        assert_eq!(ref_map.n_clusters, k_blocks);

        // 1. Permutation invariance: shuffling units leaves n_clusters and cluster_manifest_hash identical.
        let mut permuted = base_units.clone();
        rng.shuffle(&mut permuted);
        let perm_map = freeze_dependence_blocks(&permuted, &[]).unwrap();
        assert_eq!(
            (perm_map.n_clusters, perm_map.cluster_manifest_hash),
            (ref_map.n_clusters, ref_map.cluster_manifest_hash),
            "seed={SEED_BD_158_03:#x} case={case} permutation changed cluster map"
        );

        // 2. Duplicating rows inside one dependence block leaves n_clusters and cluster_manifest_hash unchanged.
        let mut duped = base_units.clone();
        let target_block = rng.next() as usize % k_blocks;
        duped.push(unit(
            &format!("c{case}_dup_row"),
            "shared_family",
            Some(&format!("lineage_{case}_{target_block}")),
            None,
            None,
        ));
        let dup_map = freeze_dependence_blocks(&duped, &[]).unwrap();
        assert_eq!(
            (dup_map.n_clusters, dup_map.cluster_manifest_hash),
            (ref_map.n_clusters, ref_map.cluster_manifest_hash),
            "seed={SEED_BD_158_03:#x} case={case} row duplication inside block changed count/hash"
        );

        // 3. Adding an independent-lineage unit raises n_clusters by exactly 1.
        let mut plus_one = base_units;
        plus_one.push(unit(
            &format!("c{case}_independent"),
            "shared_family",
            Some(&format!("lineage_{case}_new_independent")),
            None,
            None,
        ));
        let plus_map = freeze_dependence_blocks(&plus_one, &[]).unwrap();
        assert_eq!(
            plus_map.n_clusters,
            ref_map.n_clusters + 1,
            "seed={SEED_BD_158_03:#x} case={case} adding independent unit did not increment n_clusters by 1"
        );
    }

    let mut line = LogLine::check("BD-158.03", "clusters", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_BD_158_03}")));
    line.extra.push(("cases".into(), CASES.to_string()));
    assert!(line.render().is_ok());
}
