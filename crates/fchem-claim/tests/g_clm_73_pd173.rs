//! `BD-452.08`: `G-CLM-73` covariance-deletion (`PD-173`) arm in both directions
//! (`§6.7`, `§6.9`, `§47.5 CGR-06`, `§48.2`, `§50.2`, `§56.0 rule 3`).
//!
//! - Planted `PD-173`: a compiler variant that assumes independence (`ρ = 0`) when a covariance
//!   block is deleted. On the fixed negative-correlation graph (`ρ = −0.5`, SD `2` each in a
//!   difference), deleting the block narrows `3.46 -> 2.83` (honest: `4.00`); over `BD-452.05`'s
//!   `1,000`-case seeded random-graph generator, finds a narrowing counterexample and prints its
//!   seed.
//! - Honest: deleting any covariance block moves its pairs to unknown dependence (`+|c_i c_j|`),
//!   yielding `4.00` on the fixed graph and zero narrowings across `1,000` seeded random graphs.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::budget::{
    BudgetUnit, DerivedTerm, SensitivityRef, SourceContribution, SourceGraph, SourceMagnitude,
    SourceNode, SourceScope, UncertaintyKind, UncertaintySourceId, compile_budget, compile_derived,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{
    BD452_PROP_CASES, CheckLine, Rng, b3, master_seed, maybe_emit_bd452_log_line,
    random_graph_and_contribs,
};

const SEED_PD173_PLANTED: u64 = 0xBD45_2008_0001_1000;
const SEED_PD173_HONEST: u64 = 0xBD45_2008_0002_1000;

fn sid(name: &str) -> UncertaintySourceId {
    UncertaintySourceId::new(name).expect("valid source id")
}

/// Planted `PD-173` defective compiler variant (`#[cfg(test)]` equivalent inside this arm test):
/// evaluates a linear combination using declared pairwise correlations, EXCEPT that any pair
/// whose dependence block is absent (`Unknown`) is treated as **independent** (`ρ = 0`) instead
/// of conservative (`+|c_a c_b|`).
fn planted_sd_assuming_independence_on_missing_pair(
    graph: &SourceGraph,
    terms: &[DerivedTerm],
) -> f64 {
    let mut net: BTreeMap<UncertaintySourceId, f64> = BTreeMap::new();
    for term in terms {
        for c in &term.contributions {
            *net.entry(c.source.clone()).or_insert(0.0) += term.weight * c.sensitivity.value;
        }
    }
    let active: Vec<(UncertaintySourceId, f64)> = net
        .into_iter()
        .filter_map(|(id, s)| {
            let node = graph.node(&id)?;
            match node.magnitude {
                SourceMagnitude::Stated(u) => {
                    let lin = s * u;
                    (lin != 0.0).then_some((id, lin))
                }
                SourceMagnitude::Unstated => None,
            }
        })
        .collect();
    let corr_map = graph.pairwise_correlations();
    let mut var = 0.0;
    for a in 0..active.len() {
        var += active[a].1 * active[a].1;
        for b in (a + 1)..active.len() {
            let key = if active[a].0 <= active[b].0 {
                (active[a].0.clone(), active[b].0.clone())
            } else {
                (active[b].0.clone(), active[a].0.clone())
            };
            // PLANTED DEFECT (PD-173): missing pair defaults to ρ = 0.0 (independence)!
            let rho = corr_map.get(&key).copied().unwrap_or(0.0);
            var += 2.0 * active[a].1 * active[b].1 * rho;
        }
    }
    var.max(0.0).sqrt()
}

fn fixed_neg05_graph_and_diff_terms(unit: &BudgetUnit) -> (SourceGraph, Vec<DerivedTerm>) {
    let s1 = SensitivityRef::unit_scale(1.0, unit.clone()).unwrap();
    let (sx, sy) = (sid("term:x"), sid("term:y"));
    let mut g = SourceGraph::new();
    g.add_source(
        SourceNode::stated(
            sx.clone(),
            SourceScope::SharedFit,
            UncertaintyKind::StandardUncertainty,
            unit.clone(),
            2.0,
        )
        .unwrap(),
    )
    .unwrap();
    g.add_source(
        SourceNode::stated(
            sy.clone(),
            SourceScope::SharedFit,
            UncertaintyKind::StandardUncertainty,
            unit.clone(),
            2.0,
        )
        .unwrap(),
    )
    .unwrap();
    g.add_correlation_block(
        vec![sx.clone(), sy.clone()],
        vec![vec![1.0, -0.5], vec![-0.5, 1.0]],
    )
    .unwrap();
    let terms = vec![
        DerivedTerm::new(
            "x",
            1.0,
            vec![SourceContribution::new(
                sx,
                s1.clone(),
                UncertaintyKind::StandardUncertainty,
            )],
        ),
        DerivedTerm::new(
            "y",
            -1.0,
            vec![SourceContribution::new(
                sy,
                s1,
                UncertaintyKind::StandardUncertainty,
            )],
        ),
    ];
    (g, terms)
}

/// Planted `PD-173` arm (`G-CLM-73`, `BD-452.08`): deleting a covariance block under the planted
/// independence-assuming compiler narrows the fixed `ρ = −0.5` graph (`3.46 -> 2.83` vs honest
/// `4.00`) AND produces a counterexample on `BD-452.05`'s `1,000`-case seeded generator.
#[test]
fn g_clm_73_pd173_planted_deletion_narrows_fixed_and_1000_seeded_fails() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();

    // 1. Fixed negative-correlation graph (ρ = -0.5, SD 2 each in difference x - y).
    let (g_fixed, diff_terms) = fixed_neg05_graph_and_diff_terms(&k);
    let fixed_before = compile_derived(&g_fixed, &diff_terms, &k)
        .unwrap()
        .standard_sd()
        .unwrap();
    let g_fixed_del = g_fixed.without_block(0).unwrap();
    let fixed_honest = compile_derived(&g_fixed_del, &diff_terms, &k)
        .unwrap()
        .standard_sd()
        .unwrap();
    let fixed_planted = planted_sd_assuming_independence_on_missing_pair(&g_fixed_del, &diff_terms);

    assert!(
        (fixed_before - 12.0_f64.sqrt()).abs() < 1e-12 && (fixed_before - 3.46).abs() < 0.005,
        "fixed graph before deletion expected ~3.46, got {fixed_before:.6}"
    );
    assert!(
        (fixed_honest - 4.0).abs() < 1e-12,
        "fixed graph honest after deletion expected 4.00, got {fixed_honest:.6}"
    );
    assert!(
        (fixed_planted - 8.0_f64.sqrt()).abs() < 1e-12 && (fixed_planted - 2.83).abs() < 0.005,
        "fixed graph planted after deletion expected ~2.83, got {fixed_planted:.6}"
    );
    if fixed_planted >= fixed_before {
        panic!(
            "planted defect not detected (CGR-06): fixed PD-173 deletion did not narrow \
             (before={fixed_before:.6}, planted={fixed_planted:.6}, honest={fixed_honest:.6})"
        );
    }

    // 2. Property search over BD-452.05's exact generator and case count (1,000).
    let seed = master_seed(SEED_PD173_PLANTED);
    let mut rng = Rng::new(seed);
    let mut counterexample: Option<(usize, usize, f64, f64)> = None;
    for case in 0..BD452_PROP_CASES {
        let (graph, contribs) = random_graph_and_contribs(&mut rng, &k);
        let term = [DerivedTerm::new("case", 1.0, contribs)];
        let base_sd = compile_derived(&graph, &term, &k)
            .unwrap()
            .standard_sd()
            .unwrap();
        for blk_idx in 0..graph.blocks().len() {
            let deleted = graph.without_block(blk_idx).unwrap();
            let planted_after = planted_sd_assuming_independence_on_missing_pair(&deleted, &term);
            if planted_after + 1e-12 < base_sd {
                counterexample = Some((case, blk_idx, base_sd, planted_after));
                break;
            }
        }
        if counterexample.is_some() {
            break;
        }
    }
    let Some((ce_case, ce_blk, ce_before, ce_after)) = counterexample else {
        panic!(
            "planted defect not detected (CGR-06): PD-173 independence variant did not narrow \
             across {BD452_PROP_CASES} seeded graphs (seed={seed})"
        );
    };
    println!(
        "PD-173 planted counterexample detected: seed={seed} case={ce_case} deleted_block={ce_blk} \
         before={ce_before:.6} after_planted={ce_after:.6} (fixed: before={fixed_before:.6} \
         planted={fixed_planted:.6} honest={fixed_honest:.6})"
    );

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.08",
            stage: "g-clm-73/pd173/planted-independence-on-deletion".to_owned(),
            inputs: vec![
                ("seed".to_owned(), format!("seed:{seed}")),
                (
                    "fixed_fixture".to_owned(),
                    b3(b"pd173-fixed-neg05;sd=2;before=3.46;planted=2.83;honest=4.00"),
                ),
            ],
            outcome: "FAIL",
            refusal: None,
            extra: vec![
                ("case_count".to_owned(), BD452_PROP_CASES.to_string()),
                ("counterexample_case".to_owned(), ce_case.to_string()),
                ("deleted_block".to_owned(), ce_blk.to_string()),
                ("ce_before_sd".to_owned(), format!("{ce_before:.6}")),
                ("ce_planted_sd".to_owned(), format!("{ce_after:.6}")),
                ("fixed_before_sd".to_owned(), format!("{fixed_before:.6}")),
                ("fixed_planted_sd".to_owned(), format!("{fixed_planted:.6}")),
                ("fixed_honest_sd".to_owned(), format!("{fixed_honest:.6}")),
            ],
            started,
        }
        .render(),
    );
}

/// Honest `PD-173` arm (`G-CLM-73`, `BD-452.08`): deleting a covariance block yields `4.00 >= 3.46`
/// on the fixed `ρ = −0.5` graph and NEVER narrows across `BD-452.05`'s `1,000`-case seeded
/// random-graph generator.
#[test]
fn g_clm_73_pd173_honest_deletion_never_narrows_fixed_and_1000_seeded_passes() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();

    // 1. Fixed negative-correlation graph: honest deletion widens 3.46 -> 4.00.
    let (g_fixed, diff_terms) = fixed_neg05_graph_and_diff_terms(&k);
    let fixed_before = compile_derived(&g_fixed, &diff_terms, &k)
        .unwrap()
        .standard_sd()
        .unwrap();
    let fixed_after = compile_derived(&g_fixed.without_block(0).unwrap(), &diff_terms, &k)
        .unwrap()
        .standard_sd()
        .unwrap();
    assert!(
        (fixed_after - 4.0).abs() < 1e-12 && fixed_after >= fixed_before,
        "honest fixed deletion failed: before={fixed_before:.6} after={fixed_after:.6}"
    );

    // 2. 1,000 seeded graphs using BD-452.05's shared generator.
    let seed = master_seed(SEED_PD173_HONEST);
    let mut rng = Rng::new(seed);
    let mut deletions_checked = 0usize;
    for case in 0..BD452_PROP_CASES {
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
                "PD-173 honest violation: seed={seed} case={case} deleted_block={blk_idx} \
                 before={base_sd:.15e} after={after_sd:.15e}"
            );
            deletions_checked += 1;
        }
    }

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.08",
            stage: "g-clm-73/pd173/honest".to_owned(),
            inputs: vec![
                ("seed".to_owned(), format!("seed:{seed}")),
                (
                    "fixed_fixture".to_owned(),
                    b3(b"pd173-fixed-neg05;sd=2;before=3.46;honest=4.00"),
                ),
            ],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("case_count".to_owned(), BD452_PROP_CASES.to_string()),
                ("deletions_checked".to_owned(), deletions_checked.to_string()),
                ("fixed_before_sd".to_owned(), format!("{fixed_before:.6}")),
                ("fixed_honest_sd".to_owned(), format!("{fixed_after:.6}")),
            ],
            started,
        }
        .render(),
    );
}
