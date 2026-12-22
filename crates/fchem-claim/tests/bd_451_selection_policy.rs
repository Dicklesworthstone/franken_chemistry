//! BD-451.02: `SelectionPolicy` (`RandomFromFrame`, `PreNamed`, `OptimizerSelected{policy}`) with
//! `SelectionEpisodeId`, frame-generation law, pool size `M`, the four `SelectedEstimand`s,
//! revealed selection info, `ReplicationLevel`, `EpisodeDependenceDesign` (ED-20 / A9), canonical
//! round-trip, and 256-case field-wise equality property.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::permission::{
    EpisodeBatch, EpisodeDependenceDesign, ReplicationLevel, SelectedEstimand, SelectionEpisodeId,
    SelectionPolicy, SelectionPolicyKind, effective_sample_size,
};
use fchem_claim::refusal::RefusalCode;
use std::time::Instant;
use support::{CheckLine, Rng, b3};

const SEED_BD_451_02: u64 = 0xBD45_1002_2026_1220;
const PROP_CASES: usize = 256;

fn sample_policy(kind: SelectionPolicyKind, ep: u64, m: u64, est: SelectedEstimand) -> SelectionPolicy {
    SelectionPolicy::new(
        kind,
        SelectionEpisodeId::from_seed_and_index(42, ep),
        "iid-gaussian-frame-v1",
        m,
        est,
        "none-before-freeze",
        ReplicationLevel::IndependentEpisode,
    )
    .expect("valid SelectionPolicy")
}

#[test]
fn bd_451_02_unit_variants_roundtrip_field_equality_and_episode_dependence() {
    let started = Instant::now();

    // 1. Every variant + estimand + replication level round-trips canonically.
    let variants = [
        SelectionPolicyKind::RandomFromFrame,
        SelectionPolicyKind::PreNamed {
            candidate_tag: "cand-j-b-01-alpha".to_owned(),
        },
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-37-by-y-hat".to_owned(),
        },
    ];
    let reps = [
        ReplicationLevel::IndependentEpisode,
        ReplicationLevel::within_episode(0.9).unwrap(),
    ];
    for (idx, kind) in variants.iter().enumerate() {
        for &est in &SelectedEstimand::ALL {
            for &rep in &reps {
                let p = SelectionPolicy::new(
                    kind.clone(),
                    SelectionEpisodeId::from_seed_and_index(99, idx as u64),
                    "frame-law-v1",
                    100 + idx as u64,
                    est,
                    "scores-revealed-in-batch",
                    rep,
                )
                .expect("valid policy");
                let enc = p.encode();
                let dec = SelectionPolicy::decode(&enc).expect("round-trip decode");
                assert_eq!(p, dec, "policy failed canonical round-trip:\n{enc}");
                assert_eq!(dec.encode(), enc);
            }
        }
    }

    // 2. Two policies differing only in pool size M, stopping policy, or estimand compare unequal.
    let base = sample_policy(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-k-greedy".to_owned(),
        },
        1,
        20,
        SelectedEstimand::TopRankedItem,
    );
    let diff_m = sample_policy(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-k-greedy".to_owned(),
        },
        1,
        10_000,
        SelectedEstimand::TopRankedItem,
    );
    let diff_stop = sample_policy(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-k-early-stop".to_owned(),
        },
        1,
        20,
        SelectedEstimand::TopRankedItem,
    );
    let diff_est = sample_policy(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-k-greedy".to_owned(),
        },
        1,
        20,
        SelectedEstimand::AllItemsInBatch,
    );
    assert_ne!(base, diff_m, "pool size M difference must compare unequal");
    assert_ne!(base, diff_stop, "stopping policy difference must compare unequal");
    assert_ne!(base, diff_est, "estimand difference must compare unequal");

    // 3. Episode dependence (ED-20 / A9): 20 top picks from one episode = 1 independent unit;
    // 20 independent episodes = 20 units.
    let ep_single = SelectionEpisodeId::from_label("single-correlated-episode");
    let one_ep_design =
        EpisodeDependenceDesign::new(vec![EpisodeBatch::new(ep_single, 20, 0.9).unwrap()]);
    assert_eq!(one_ep_design.total_picks(), 20);
    assert_eq!(one_ep_design.independent_episodes(), 1);
    assert!((effective_sample_size(20, 0.9) - 1.1049723756906078).abs() < 1e-12);
    assert!((effective_sample_size(20, 1.0) - 1.0).abs() < 1e-12);
    let err = one_ep_design
        .require_independent_episodes(20)
        .expect_err("20 correlated picks from 1 episode must refuse FCHEM-CLM-INSUFFICIENT-CLUSTERS");
    assert_eq!(err.code, RefusalCode::InsufficientClusters);

    let twenty_eps: Vec<EpisodeBatch> = (0..20)
        .map(|i| {
            EpisodeBatch::new(SelectionEpisodeId::from_seed_and_index(7, i), 1, 0.0).unwrap()
        })
        .collect();
    let indep_design = EpisodeDependenceDesign::new(twenty_eps);
    assert_eq!(indep_design.independent_episodes(), 20);
    assert_eq!(indep_design.require_independent_episodes(20).unwrap(), 20);

    let line = CheckLine {
        bead: "BD-451.02",
        stage: "selection-policy-unit".to_owned(),
        inputs: vec![
            ("policy".to_owned(), base.digest_b3()),
            ("episode".to_owned(), ep_single.digest_b3()),
        ],
        outcome: "PASS",
        refusal: Some(err.code.as_str()),
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.02\""));
}

fn draw_policy(rng: &mut Rng) -> SelectionPolicy {
    let kind = match rng.below(3) {
        0 => SelectionPolicyKind::RandomFromFrame,
        1 => SelectionPolicyKind::PreNamed {
            candidate_tag: format!("cand-{}", rng.below(16)),
        },
        _ => SelectionPolicyKind::OptimizerSelected {
            policy: format!("opt-rule-{}", rng.below(16)),
        },
    };
    let ep = SelectionEpisodeId::from_seed_and_index(rng.below(64), rng.below(64));
    let frame_law = format!("frame-law-{}", rng.below(8));
    let pool_size_m = 1 + rng.below(20_000);
    let estimand = SelectedEstimand::ALL[(rng.below(4)) as usize];
    let revealed_info = format!("revealed-{}", rng.below(8));
    let rep = if rng.below(2) == 0 {
        ReplicationLevel::IndependentEpisode
    } else {
        let icc = (rng.below(101) as f64) / 100.0;
        ReplicationLevel::within_episode(icc).unwrap()
    };
    SelectionPolicy::new(kind, ep, frame_law, pool_size_m, estimand, revealed_info, rep).unwrap()
}

/// Property (§56.0 rule 3): generator draws 256 seeded policy pairs over the 3 variants and all 7
/// fields with single-field perturbations; equality holds iff every field matches.
#[test]
fn bd_451_02_property_field_wise_equality_256_seeded_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_451_02);

    for case in 0..PROP_CASES {
        let a = draw_policy(&mut rng);
        let a_clone = SelectionPolicy::decode(&a.encode()).expect("canonical round-trip");
        assert_eq!(
            a, a_clone,
            "seed={SEED_BD_451_02:#x} case={case}: identical decoded policy compared unequal\na={a:?}\nb={a_clone:?}"
        );

        let mut b = a.clone();
        let field_idx = rng.below(7);
        let field_name = match field_idx {
            0 => {
                b.kind = match &a.kind {
                    SelectionPolicyKind::RandomFromFrame => SelectionPolicyKind::PreNamed {
                        candidate_tag: "perturbed".to_owned(),
                    },
                    SelectionPolicyKind::PreNamed { candidate_tag } => {
                        SelectionPolicyKind::PreNamed {
                            candidate_tag: format!("{candidate_tag}-alt"),
                        }
                    }
                    SelectionPolicyKind::OptimizerSelected { policy } => {
                        SelectionPolicyKind::OptimizerSelected {
                            policy: format!("{policy}-alt"),
                        }
                    }
                };
                "kind"
            }
            1 => {
                let mut raw = *a.episode_id.as_bytes();
                raw[0] ^= 0xff;
                b.episode_id = SelectionEpisodeId::from_full_bytes(raw);
                "episode_id"
            }
            2 => {
                b.frame_law = format!("{}-alt", a.frame_law);
                "frame_law"
            }
            3 => {
                b.pool_size_m = a.pool_size_m.saturating_add(1);
                "pool_size_m"
            }
            4 => {
                let next_idx = (SelectedEstimand::ALL
                    .iter()
                    .position(|e| *e == a.estimand)
                    .unwrap()
                    + 1)
                    % SelectedEstimand::ALL.len();
                b.estimand = SelectedEstimand::ALL[next_idx];
                "estimand"
            }
            5 => {
                b.revealed_info = format!("{}-alt", a.revealed_info);
                "revealed_info"
            }
            _ => {
                b.replication_level = match a.replication_level {
                    ReplicationLevel::IndependentEpisode => {
                        ReplicationLevel::within_episode(0.5).unwrap()
                    }
                    ReplicationLevel::WithinEpisode { .. } => ReplicationLevel::IndependentEpisode,
                };
                "replication_level"
            }
        };

        assert_ne!(
            a, b,
            "seed={SEED_BD_451_02:#x} case={case} differing_field={field_name}: perturbed policy compared equal\na={a:?}\nb={b:?}"
        );
        assert_ne!(
            a.digest_b3(),
            b.digest_b3(),
            "seed={SEED_BD_451_02:#x} case={case} differing_field={field_name}: digest collision"
        );
    }

    let line = CheckLine {
        bead: "BD-451.02",
        stage: "field-wise-equality-256".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_02}")),
            ("cases".to_owned(), b3(format!("cases={PROP_CASES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.02\""));
}

/// fc-bd-451-gpa.12: only the canonical text decodes. Before the fix, the last of two repeated rows won.
#[test]
fn bd_451_02_only_canonical_policy_text_decodes() {
    let policy = sample_policy(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-k-greedy".to_owned(),
        },
        1,
        20,
        SelectedEstimand::AllItemsInBatch,
    );
    let text = policy.encode();
    assert_eq!(SelectionPolicy::decode(&text).unwrap(), policy);
    let row = "pool_size_m\t20\n";
    assert!(text.contains(row));
    for (what, planted) in [
        ("a repeated row", format!("{text}pool_size_m\t10000\n")),
        ("a moved row", format!("{}{row}", text.replace(row, ""))),
        ("a respelled number", text.replace(row, "pool_size_m\t+20\n")),
        ("a blank line", text.replace(row, "\npool_size_m\t20\n")),
    ] {
        let err = SelectionPolicy::decode(&planted).expect_err(what);
        assert_eq!(err.code, RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed), "{what}");
    }
}
