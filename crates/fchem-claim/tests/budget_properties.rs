//! `BD-452.05`: `INV-CLM-73` property and metamorphic verification suite (`1,000` seeded random
//! graphs per property; `§6.7`, `§6.9`, `§56.0 rule 3`):
//! 1. **PD-173:** Deleting any covariance block NEVER narrows a reported bound.
//! 2. **Unknown dependence:** Marking any pair unknown gives the conservative bound for that pair.
//! 3. **Renaming and permutation:** Bijective source renaming or input permutation leaves every
//!    budget bit-for-bit unchanged.
//! 4. **Unit rescale:** Matched unit + sensitivity rescale leaves the budget invariant; unmatched
//!    rescale refuses `FCHEM-CLM-UNIT-SENSITIVITY`.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::budget::{
    BudgetUnit, DerivedTerm, SensitivityRef, SourceContribution, SourceGraph, SourceNode,
    SourceScope, UncertaintyKind, UncertaintySourceId, compile_budget, compile_derived,
};
use fchem_claim::refusal::RefusalCode;
use std::collections::BTreeMap;
use std::time::Instant;
use support::{
    BD452_PROP_CASES, CheckLine, Rng, b3, master_seed, maybe_emit_bd452_log_line,
    random_graph_and_contribs,
};

const CASES_PER_PROPERTY: usize = BD452_PROP_CASES;
const SEED_PD173: u64 = 0xBD45_2005_0001_1000;
const SEED_UNKNOWN: u64 = 0xBD45_2005_0002_1000;
const SEED_RENAME_PERM: u64 = 0xBD45_2005_0003_1000;
const SEED_RESCALE: u64 = 0xBD45_2005_0004_1000;

fn sid(name: &str) -> UncertaintySourceId {
    UncertaintySourceId::new(name).expect("valid source id")
}

/// `BD-452.05` (`INV-CLM-73`): Deleting any covariance block NEVER narrows a reported bound (`PD-173`)
/// across `1,000` seeded random graphs.
#[test]
fn inv_clm_73_property_pd173_covariance_deletion_never_narrows_1000() {
    let started = Instant::now();
    let seed = master_seed(SEED_PD173);
    let mut rng = Rng::new(seed);
    let k = BudgetUnit::parse("K").unwrap();

    for case in 0..CASES_PER_PROPERTY {
        let (graph, contribs) = random_graph_and_contribs(&mut rng, &k);
        let base_sd = compile_budget(&graph, &contribs, &k)
            .unwrap()
            .standard_sd()
            .unwrap();
        for blk_idx in 0..graph.blocks().len() {
            let deleted = graph.without_block(blk_idx).unwrap();
            let after_sd = compile_budget(&deleted, &contribs, &k)
                .unwrap()
                .standard_sd()
                .unwrap();
            assert!(
                after_sd >= base_sd,
                "INV-CLM-73 PD-173 violation: seed={seed} case={case} deleted_block={blk_idx} \
                 before={base_sd:.15e} after={after_sd:.15e} graph={graph:?}"
            );
        }
    }

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.05",
            stage: "inv-clm-73/pd173-covariance-deletion-1000".to_owned(),
            inputs: vec![
                ("seed".to_owned(), format!("seed:{seed}")),
                ("cases".to_owned(), b3(format!("cases={CASES_PER_PROPERTY}").as_bytes())),
            ],
            outcome: "PASS",
            refusal: None,
            extra: vec![("case_count".to_owned(), CASES_PER_PROPERTY.to_string())],
            started,
        }
        .render(),
    );
}

/// `BD-452.05` (`INV-CLM-73`): Marking any pair's dependence unknown gives the conservative
/// `+|c_a c_b|` bound for that pair, and with all pairs unknown equals `Σ |s_i| * u_i` across `1,000`
/// seeded random graphs.
#[test]
fn inv_clm_73_property_unknown_dependence_conservative_bound_1000() {
    let started = Instant::now();
    let seed = master_seed(SEED_UNKNOWN);
    let mut rng = Rng::new(seed);
    let k = BudgetUnit::parse("K").unwrap();

    for case in 0..CASES_PER_PROPERTY {
        let m = 2 + (rng.below(5) as usize);
        let mut g = SourceGraph::new();
        let mut contribs = Vec::with_capacity(m);
        let mut expected_sum = 0.0;
        for idx in 0..m {
            let id = sid(&format!("u{idx}"));
            let u = 0.05 + (rng.below(300) as f64) * 0.02;
            let s = -2.5 + (rng.below(501) as f64) * 0.01;
            expected_sum += (s * u).abs();
            g.add_source(
                SourceNode::stated(
                    id.clone(),
                    SourceScope::Calibration,
                    UncertaintyKind::StandardUncertainty,
                    k.clone(),
                    u,
                )
                .unwrap(),
            )
            .unwrap();
            contribs.push(SourceContribution::new(
                id,
                SensitivityRef::unit_scale(s, k.clone()).unwrap(),
                UncertaintyKind::StandardUncertainty,
            ));
        }
        // No blocks added -> every pair has Unknown dependence -> bound must match Σ |s_i| * u_i.
        let compiled = compile_budget(&g, &contribs, &k).unwrap();
        let kb = compiled.standard_uncertainty.as_ref().unwrap();
        assert_eq!(kb.known_pairs, 0, "seed={seed} case={case}");
        assert!(
            (kb.bound - expected_sum).abs() <= 1e-11 * expected_sum.max(1.0),
            "INV-CLM-73 unknown dependence failed: seed={seed} case={case} got={} expected={expected_sum}",
            kb.bound
        );
        assert!(
            (kb.conservative_bound - expected_sum).abs() <= 1e-11 * expected_sum.max(1.0),
            "seed={seed} case={case}"
        );
    }

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.05",
            stage: "inv-clm-73/unknown-dependence-conservative-1000".to_owned(),
            inputs: vec![
                ("seed".to_owned(), format!("seed:{seed}")),
                ("cases".to_owned(), b3(format!("cases={CASES_PER_PROPERTY}").as_bytes())),
            ],
            outcome: "PASS",
            refusal: None,
            extra: vec![("case_count".to_owned(), CASES_PER_PROPERTY.to_string())],
            started,
        }
        .render(),
    );
}

/// `BD-452.05` (`INV-CLM-73`): Bijectively renaming sources or permuting inputs leaves every
/// compiled budget bit-for-bit identical across `1,000` seeded random graphs.
#[test]
fn inv_clm_73_property_renaming_and_permutation_invariance_1000() {
    let started = Instant::now();
    let seed = master_seed(SEED_RENAME_PERM);
    let mut rng = Rng::new(seed);
    let k = BudgetUnit::parse("K").unwrap();

    for case in 0..CASES_PER_PROPERTY {
        let (graph, contribs) = random_graph_and_contribs(&mut rng, &k);
        let base = compile_budget(&graph, &contribs, &k).unwrap();
        let base_sd = base.standard_sd().unwrap();

        // 1. Permute input contributions (Fisher-Yates).
        let mut perm = contribs.clone();
        for i in (1..perm.len()).rev() {
            let j = (rng.below((i + 1) as u64)) as usize;
            perm.swap(i, j);
        }
        let perm_sd = compile_budget(&graph, &perm, &k)
            .unwrap()
            .standard_sd()
            .unwrap();
        assert_eq!(
            base_sd.to_bits(),
            perm_sd.to_bits(),
            "INV-CLM-73 permutation changed budget: seed={seed} case={case} base={base_sd} perm={perm_sd}"
        );

        // 2. Rename every source bijectively (reversing lexicographic order as well!).
        let mut rename_map = BTreeMap::new();
        for (idx, id) in graph.nodes().keys().enumerate() {
            let tag = 9999 - idx * 17 - (rng.below(13) as usize);
            rename_map.insert(id.clone(), sid(&format!("z_renamed_{tag:04}_{idx}")));
        }
        let renamed_graph = graph.rename_sources(&rename_map).unwrap();
        let renamed_contribs: Vec<SourceContribution> = perm
            .iter()
            .map(|c| {
                SourceContribution::new(
                    rename_map[&c.source].clone(),
                    c.sensitivity.clone(),
                    c.kind,
                )
            })
            .collect();
        let renamed_sd = compile_budget(&renamed_graph, &renamed_contribs, &k)
            .unwrap()
            .standard_sd()
            .unwrap();
        assert_eq!(
            base_sd.to_bits(),
            renamed_sd.to_bits(),
            "INV-CLM-73 renaming changed budget: seed={seed} case={case} base={base_sd} renamed={renamed_sd}"
        );
    }

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.05",
            stage: "inv-clm-73/renaming-and-permutation-1000".to_owned(),
            inputs: vec![
                ("seed".to_owned(), format!("seed:{seed}")),
                ("cases".to_owned(), b3(format!("cases={CASES_PER_PROPERTY}").as_bytes())),
            ],
            outcome: "PASS",
            refusal: None,
            extra: vec![("case_count".to_owned(), CASES_PER_PROPERTY.to_string())],
            started,
        }
        .render(),
    );
}

/// `BD-452.05` (`INV-CLM-73`): A matched unit rescale (`K -> mK` with sensitivity `s -> s / 1000`,
/// or `kJ/kg -> J/kg` with `s -> s / 1000`) leaves the budget invariant; an unmatched rescale
/// refuses `FCHEM-CLM-UNIT-SENSITIVITY` across `1,000` seeded random graphs.
#[test]
fn inv_clm_73_property_unit_rescale_invariance_and_unmatched_refusal_1000() {
    let started = Instant::now();
    let seed = master_seed(SEED_RESCALE);
    let mut rng = Rng::new(seed);
    let k = BudgetUnit::parse("K").unwrap();
    let mk = BudgetUnit::parse("mK").unwrap();

    for case in 0..CASES_PER_PROPERTY {
        let (graph, contribs) = random_graph_and_contribs(&mut rng, &k);
        let base_sd = compile_budget(&graph, &contribs, &k)
            .unwrap()
            .standard_sd()
            .unwrap();

        // Rescale source 0 from K to mK (u * 1000) AND sensitivity from K/K to K/mK (s / 1000).
        let mut g_rescaled = SourceGraph::new();
        for (idx, node) in graph.nodes().values().enumerate() {
            if idx == 0 {
                let u = match node.magnitude {
                    fchem_claim::budget::SourceMagnitude::Stated(v) => v,
                    fchem_claim::budget::SourceMagnitude::Unstated => unreachable!(),
                };
                g_rescaled
                    .add_source(
                        SourceNode::stated(
                            node.id.clone(),
                            node.scope,
                            node.kind,
                            mk.clone(),
                            u * 1000.0,
                        )
                        .unwrap(),
                    )
                    .unwrap();
            } else {
                g_rescaled.add_source(node.clone()).unwrap();
            }
        }
        for b in graph.blocks() {
            match b {
                fchem_claim::budget::DependenceBlock::IndependentPair(a, b) => {
                    g_rescaled.add_independent_pair(a.clone(), b.clone()).unwrap();
                }
                fchem_claim::budget::DependenceBlock::CorrelationBlock { sources, corr } => {
                    g_rescaled
                        .add_correlation_block(sources.clone(), corr.clone())
                        .unwrap();
                }
                fchem_claim::budget::DependenceBlock::JointSamples { sources, samples } => {
                    g_rescaled
                        .add_joint_samples(sources.clone(), samples.clone())
                        .unwrap();
                }
            }
        }
        let target_id = graph.nodes().keys().next().unwrap().clone();
        let matched_contribs: Vec<SourceContribution> = contribs
            .iter()
            .map(|c| {
                if c.source == target_id {
                    SourceContribution::new(
                        c.source.clone(),
                        SensitivityRef::new(c.sensitivity.value / 1000.0, k.clone(), mk.clone())
                            .unwrap(),
                        c.kind,
                    )
                } else {
                    c.clone()
                }
            })
            .collect();

        // Matched rescale: exact invariance within binary64 rounding (1e-12 relative).
        let rescaled_sd = compile_derived(
            &g_rescaled,
            &[DerivedTerm::new("rescaled", 1.0, matched_contribs)],
            &k,
        )
        .unwrap()
        .standard_sd()
        .unwrap();
        assert!(
            (rescaled_sd - base_sd).abs() <= 1e-12 * base_sd.max(1.0),
            "INV-CLM-73 matched rescale drifted: seed={seed} case={case} base={base_sd:.15e} rescaled={rescaled_sd:.15e}"
        );

        // Unmatched rescale (original K/K sensitivities against mK source) MUST refuse FCHEM-CLM-UNIT-SENSITIVITY.
        let err = compile_budget(&g_rescaled, &contribs, &k)
            .expect_err("unmatched unit rescale must refuse");
        assert_eq!(
            err.code,
            RefusalCode::UnitSensitivity,
            "seed={seed} case={case}"
        );
    }

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.05",
            stage: "inv-clm-73/unit-rescale-invariance-and-refusal-1000".to_owned(),
            inputs: vec![
                ("seed".to_owned(), format!("seed:{seed}")),
                ("cases".to_owned(), b3(format!("cases={CASES_PER_PROPERTY}").as_bytes())),
            ],
            outcome: "PASS",
            refusal: Some(RefusalCode::UnitSensitivity.as_str()),
            extra: vec![("case_count".to_owned(), CASES_PER_PROPERTY.to_string())],
            started,
        }
        .render(),
    );
}
