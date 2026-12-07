#![forbid(unsafe_code)]
//! BD-610 (`BD-610.01`–`.10`; `G-VV-101`; §54.0 rule 7; ADR-114; R3X AR19; R6X ED-21):
//! - Six-field scope tuple enforced on every gate, kill, and branch record (`BD-610.01`)
//! - Three separate §54.0 rule 7 status fields, closed lists, `UNMEASURED-KILLED` mapping (`BD-610.02`)
//! - Conclusion conditions, 63-per-arm superiority fixture (`0.20` -> `Inconclusive`, `-0.10` ->
//!   `EvidenceOfNoMaterialBenefit`), PD-15 deterministic violation (`CounterexampleFound`), and
//!   PD-458 status-map rejection (`BD-610.03`, `.08`, `.09`)
//! - Evidence-dependency graph (`science` + dataset→record links ONLY, never `policy`/`resource`)
//!   and 256-case seeded closure property (`BD-610.04`, `.05`)
//! - PU-series dataset removal arm (PCM `BD-148`/`BD-169`/`BD-400` and coating `BD-190`/`BD-353`
//!   still schedule; planted adjacency leak fails), single-law failure arm, and CLI e2e across the
//!   three §34.2 month-3 scenarios logged with §56.0 `RunLine` (`BD-610.06`, `.07`, `.10`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use xtask::journey::b3;
use xtask::journey::log::validate_log_line;
use xtask::journey::run_log::{RunLine, UNRECORDED_REV};
use xtask::json::{JsonValue, parse_json};
use xtask::plan::consequences::{
    StatusMapPolicy, Z_ALPHA_0_025, check_record_scopes, evaluate_superiority_trial,
    query_consequences, record_deterministic_counterexample, validate_scoped_propagation,
    validate_status_map_policy,
};
use xtask::plan::parse::{load_spec_dir, parse_spec_sources};
use xtask::plan::render::render_canonical_spec;
use xtask::plan::spec::{
    AllowedClaimEffectRecord, BeadEdge, BeadRecord, BranchConditionRecord, EdgeKind, GateRecord,
    KillRecord, OperationRecord, PlanSpec, RequiredEvidenceRecord,
};
use xtask::plan::status::{
    FallbackAction, PortfolioAction, ScientificConclusion, StatusScope, TestDisposition,
};

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fchem_bd610_{label}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir scratch");
        Self(dir)
    }
}

impl std::ops::Deref for ScratchDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        self.0.as_path()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn assert_valid_56_0_line(line: &str) {
    let findings: Vec<_> = validate_log_line(1, line)
        .into_iter()
        .filter(|f| !(f.field == "git_rev" && line.contains(UNRECORDED_REV)))
        .collect();
    assert!(
        findings.is_empty(),
        "invalid §56.0 log line: {findings:?}\n{line}"
    );
    assert!(
        line.contains("\"policy\":null"),
        "policy must be null: {line}"
    );
    assert!(
        line.contains("\"refusal\":null"),
        "refusal must be null: {line}"
    );
}

fn mk_scope(hyp: &str, op: &str, fam: &str, obs: &str, dom: &str, use_case: &str) -> StatusScope {
    StatusScope {
        hypothesis: hyp.into(),
        operation: op.into(),
        material_family: fam.into(),
        observable: obs.into(),
        domain: dom.into(),
        intended_use: use_case.into(),
    }
}

/// Build the §34.2 month-3 D-003 scenario fixture containing:
/// - PU-series network lane (`DS-PU-SERIES` -> `BD-144` -> `G-RUNG-13`, `KILL-RUNG-01`, `CLM-PU-NETWORK`)
/// - Independent PCM thermal/crystallization lane (`DS-PCM-DSC` -> `BD-148`, `BD-169`, `BD-400`)
/// - Independent coating-transport lane (`DS-COAT-DIFF` -> `BD-190`, `BD-353`)
/// - Independent single-law lane (`LAW-VISCO-WLF` -> `OP-WLF-SHIFT` -> `CLM-WLF-SHIFT`, `G-RUNG-WLF`)
/// - Shared M2 phase-exit `BD-180` linked ONLY via `Policy` and `Resource` edges so adjacency
///   leakage is explicitly stress-tested!
fn month3_scoped_spec() -> PlanSpec {
    let pu_scope = mk_scope(
        "BET-05-PU-network",
        "network.gel_modulus",
        "crosslinked-PU",
        "Tg_DSC_and_DMA_plateau",
        "M2-network-qualification",
        "J-B-network-ranking",
    );
    let pcm_scope = mk_scope(
        "BET-05-PCM-thermal",
        "meso.pcm_crystallization",
        "paraffin-PCM-foam",
        "DSC_latent_heat_and_effusivity",
        "M2-thermal-qualification",
        "J-A-cooling-foam",
    );
    let coat_scope = mk_scope(
        "BET-05-coating-transport",
        "durability.sebum_diffusion",
        "soft-touch-PU-coating",
        "plasticizer_diffusion_coeff",
        "M2-transport-qualification",
        "J-B-no-tack-screen",
    );
    let wlf_scope = mk_scope(
        "HYP-WLF-shift",
        "polymer.wlf_shift",
        "viscoelastic-elastomer",
        "shift_factor_aT",
        "Tg_plus_10K_to_100K",
        "DMA-mastercurve",
    );

    let mut spec = PlanSpec::default();
    spec.operations.push(OperationRecord {
        id: "OP-WLF-SHIFT".into(),
        name: "WLF time-temperature superposition".into(),
        crate_name: "fchem-rung-meso".into(),
        determinism_class: "exact-det".into(),
        required_evidence: vec!["LAW-VISCO-WLF".into()],
        allowed_claim_effects: vec!["CLM-WLF-SHIFT".into()],
    });
    spec.gates = vec![
        GateRecord {
            id: "G-RUNG-13".into(),
            family: "G-RUNG".into(),
            section: "§50.2".into(),
            phase: "M2".into(),
            owner_crate: "fchem-rung-network".into(),
            failing_implementation: "uncalibrated PU gel modulus".into(),
            acceptance_region: "PU DMA plateau within band".into(),
            baseline_acceptance_region: None,
            requalification_history: vec![],
            engineering_completion: vec!["pu-gel-kernel".into()],
            empirical_test: vec!["DS-PU-SERIES".into()],
            research_targets: vec![],
            allowed_claim_effects: vec!["CLM-PU-NETWORK".into()],
            engineering_claim_effects: vec![],
            fallback: "KILL-RUNG-01".into(),
            required_arms: vec!["same-isa".into()],
            cross_isa_arms: vec![],
            status_id: None,
            deferred_owner: None,
            deferred_date: None,
            deferred_acquisition: None,
            honest_arm_live: true,
            claimed_outcome_override: None,
            scope: Some(pu_scope.clone()),
            evidence_deps: vec!["DS-PU-SERIES".into()],
        },
        GateRecord {
            id: "G-PCM-THERM".into(),
            family: "G-RUNG".into(),
            section: "§50.2".into(),
            phase: "M2".into(),
            owner_crate: "fchem-rung-meso".into(),
            failing_implementation: "wrong PCM enthalpy".into(),
            acceptance_region: "DSC enthalpy within 5%".into(),
            baseline_acceptance_region: None,
            requalification_history: vec![],
            engineering_completion: vec!["pcm-dsc-kernel".into()],
            empirical_test: vec!["DS-PCM-DSC".into()],
            research_targets: vec![],
            allowed_claim_effects: vec!["CLM-PCM-THERMAL".into()],
            engineering_claim_effects: vec![],
            fallback: "PCM-prior".into(),
            required_arms: vec!["same-isa".into()],
            cross_isa_arms: vec![],
            status_id: None,
            deferred_owner: None,
            deferred_date: None,
            deferred_acquisition: None,
            honest_arm_live: true,
            claimed_outcome_override: None,
            scope: Some(pcm_scope.clone()),
            evidence_deps: vec!["DS-PCM-DSC".into()],
        },
        GateRecord {
            id: "G-COAT-TRANS".into(),
            family: "G-RUNG".into(),
            section: "§50.2".into(),
            phase: "M2".into(),
            owner_crate: "fchem-durability".into(),
            failing_implementation: "zero diffusion bug".into(),
            acceptance_region: "diffusion rank tau >= 0.7".into(),
            baseline_acceptance_region: None,
            requalification_history: vec![],
            engineering_completion: vec!["coat-diff-kernel".into()],
            empirical_test: vec!["DS-COAT-DIFF".into()],
            research_targets: vec![],
            allowed_claim_effects: vec!["CLM-COAT-TRANSPORT".into()],
            engineering_claim_effects: vec![],
            fallback: "coating-refusal".into(),
            required_arms: vec!["same-isa".into()],
            cross_isa_arms: vec![],
            status_id: None,
            deferred_owner: None,
            deferred_date: None,
            deferred_acquisition: None,
            honest_arm_live: true,
            claimed_outcome_override: None,
            scope: Some(coat_scope),
            evidence_deps: vec!["DS-COAT-DIFF".into()],
        },
        GateRecord {
            id: "G-RUNG-WLF".into(),
            family: "G-RUNG".into(),
            section: "§50.2".into(),
            phase: "M2".into(),
            owner_crate: "fchem-rung-meso".into(),
            failing_implementation: "inverted WLF sign".into(),
            acceptance_region: "WLF shift residual <= 0.15 decade".into(),
            baseline_acceptance_region: None,
            requalification_history: vec![],
            engineering_completion: vec!["wlf-law".into()],
            empirical_test: vec!["LAW-VISCO-WLF".into()],
            research_targets: vec![],
            allowed_claim_effects: vec!["CLM-WLF-SHIFT".into()],
            engineering_claim_effects: vec![],
            fallback: "Arrhenius-fallback".into(),
            required_arms: vec!["same-isa".into()],
            cross_isa_arms: vec![],
            status_id: None,
            deferred_owner: None,
            deferred_date: None,
            deferred_acquisition: None,
            honest_arm_live: true,
            claimed_outcome_override: None,
            scope: Some(wlf_scope),
            evidence_deps: vec!["LAW-VISCO-WLF".into()],
        },
    ];
    spec.kills.push(KillRecord {
        id: "KILL-RUNG-01".into(),
        family: "KILL-RUNG".into(),
        phase_or_date: "month-6".into(),
        trigger: "no eligible PU-series dataset or measured miss".into(),
        fallback: "stop PU-network rung investment; preserve RankGrant".into(),
        fallback_action: FallbackAction::Stop,
        reentry_criteria: Some("rights-cleared >= 8-member PU series acquired".into()),
        registered_policy: None,
        superseded_by: None,
        status_id: None,
        scope: Some(pu_scope.clone()),
        evidence_deps: vec!["DS-PU-SERIES".into()],
    });
    spec.branch_conditions.push(BranchConditionRecord {
        id: "BRANCH-D003-SCOPED".into(),
        name: "D-003 month-3 scoped freeze".into(),
        requires_min_isas: 1,
        requires_workspace_non_empty: true,
        requires_locked_immutable: true,
        generates_lock_under_locked: false,
        allows_empty_workspace_compile: false,
        incompatible_with: vec![],
        requires_branches: vec![],
        activates_obligations: vec!["G-PCM-THERM".into(), "G-COAT-TRANS".into()],
        defers_arms: vec![],
        scope: Some(pu_scope),
        evidence_deps: vec!["DS-PU-SERIES".into()],
    });
    spec.allowed_claim_effects = vec![
        AllowedClaimEffectRecord {
            id: "CLM-PU-NETWORK".into(),
            label: "PU network plateau ranking".into(),
            empirical: true,
            requires_min_isas: 1,
            requires_gates: vec!["G-RUNG-13".into()],
        },
        AllowedClaimEffectRecord {
            id: "CLM-PCM-THERMAL".into(),
            label: "PCM thermal crystallization ranking".into(),
            empirical: true,
            requires_min_isas: 1,
            requires_gates: vec!["G-PCM-THERM".into()],
        },
        AllowedClaimEffectRecord {
            id: "CLM-COAT-TRANSPORT".into(),
            label: "Coating transport screen".into(),
            empirical: true,
            requires_min_isas: 1,
            requires_gates: vec!["G-COAT-TRANS".into()],
        },
        AllowedClaimEffectRecord {
            id: "CLM-WLF-SHIFT".into(),
            label: "WLF viscoelastic shift prediction".into(),
            empirical: true,
            requires_min_isas: 1,
            requires_gates: vec!["G-RUNG-WLF".into()],
        },
    ];
    spec.beads = vec![
        BeadRecord {
            id: "BD-144".into(),
            title: "PU network calibration".into(),
            wp: "WP-11".into(),
            phase: "M2".into(),
            produces: vec!["G-RUNG-13".into()],
            edges: vec![],
            evidence_deps: vec!["DS-PU-SERIES".into()],
        },
        BeadRecord {
            id: "BD-148".into(),
            title: "PCM thermal calibration".into(),
            wp: "WP-12".into(),
            phase: "M2".into(),
            produces: vec!["G-PCM-THERM".into()],
            edges: vec![BeadEdge {
                to: "BD-144".into(),
                kind: EdgeKind::Resource, // shared compute capacity ONLY — NEVER propagates!
            }],
            evidence_deps: vec!["DS-PCM-DSC".into()],
        },
        BeadRecord {
            id: "BD-169".into(),
            title: "PCM crystallization kinetics".into(),
            wp: "WP-12".into(),
            phase: "M2".into(),
            produces: vec![],
            edges: vec![BeadEdge {
                to: "BD-148".into(),
                kind: EdgeKind::Science,
            }],
            evidence_deps: vec![],
        },
        BeadRecord {
            id: "BD-400".into(),
            title: "PCM thermal module integration".into(),
            wp: "WP-12".into(),
            phase: "M2".into(),
            produces: vec![],
            edges: vec![BeadEdge {
                to: "BD-169".into(),
                kind: EdgeKind::Science,
            }],
            evidence_deps: vec![],
        },
        BeadRecord {
            id: "BD-190".into(),
            title: "Coating diffusion model".into(),
            wp: "WP-17".into(),
            phase: "M2".into(),
            produces: vec!["G-COAT-TRANS".into()],
            edges: vec![BeadEdge {
                to: "BD-144".into(),
                kind: EdgeKind::Policy, // phase-order policy edge ONLY — NEVER propagates!
            }],
            evidence_deps: vec!["DS-COAT-DIFF".into()],
        },
        BeadRecord {
            id: "BD-353".into(),
            title: "Coating transport verification".into(),
            wp: "WP-17".into(),
            phase: "M2".into(),
            produces: vec![],
            edges: vec![BeadEdge {
                to: "BD-190".into(),
                kind: EdgeKind::Science,
            }],
            evidence_deps: vec![],
        },
        BeadRecord {
            id: "BD-180".into(),
            title: "M2 phase exit record".into(),
            wp: "WP-37".into(),
            phase: "M2".into(),
            produces: vec![],
            edges: vec![
                BeadEdge {
                    to: "BD-144".into(),
                    kind: EdgeKind::Policy,
                },
                BeadEdge {
                    to: "BD-400".into(),
                    kind: EdgeKind::Policy,
                },
                BeadEdge {
                    to: "BD-353".into(),
                    kind: EdgeKind::Policy,
                },
            ],
            evidence_deps: vec![],
        },
    ];
    spec.required_evidence = vec![
        RequiredEvidenceRecord {
            id: "DS-PU-SERIES".into(),
            subject_id: "G-RUNG-13".into(),
            artifact_kind: "dataset".into(),
            producer_bead: Some("BD-144".into()),
            recorded: false,
        },
        RequiredEvidenceRecord {
            id: "DS-PCM-DSC".into(),
            subject_id: "G-PCM-THERM".into(),
            artifact_kind: "dataset".into(),
            producer_bead: Some("BD-148".into()),
            recorded: true,
        },
        RequiredEvidenceRecord {
            id: "DS-COAT-DIFF".into(),
            subject_id: "G-COAT-TRANS".into(),
            artifact_kind: "dataset".into(),
            producer_bead: Some("BD-190".into()),
            recorded: true,
        },
    ];
    spec
}

/// BD-610.01, .02, .03, .08, .09: six-field scope enforcement & round-trip, §54.0 rule 7
/// 63-per-arm superiority fixture (`0.20` -> `Inconclusive`, `-0.10` -> `EvidenceOfNoMaterialBenefit`),
/// PD-15 deterministic mass-closure violation (`CounterexampleFound`), and PD-458 rejection.
#[test]
fn bd_610_01_02_03_08_09_scope_rule7_fixture_pd15_and_pd458() {
    let started = Instant::now();
    let mut spec = month3_scoped_spec();

    // BD-610.01: complete six-field scopes pass and survive render -> parse round-trip verbatim.
    assert!(check_record_scopes(&spec).is_empty());
    spec.canonicalize();
    let rendered = render_canonical_spec(&spec);
    let sources: Vec<(String, String)> = rendered.into_iter().collect();
    let mut reparsed = parse_spec_sources(&sources).expect("scoped spec round-trips");
    reparsed.canonicalize();
    assert_eq!(reparsed, spec);

    // Planted: dropping scope on a gate, kill, or branch record fails `check_record_scopes`.
    let mut missing_gate_scope = spec.clone();
    missing_gate_scope.gates[0].scope = None;
    let sv = check_record_scopes(&missing_gate_scope);
    assert_eq!(sv.len(), 1);
    assert_eq!(sv[0].record_kind, "gate");

    let mut blank_kill_scope = spec.clone();
    blank_kill_scope.kills[0].scope.as_mut().unwrap().observable = "   ".into();
    let sv_k = check_record_scopes(&blank_kill_scope);
    assert_eq!(sv_k.len(), 1);
    assert_eq!(sv_k[0].record_kind, "kill");

    let mut missing_branch_scope = spec.clone();
    missing_branch_scope.branch_conditions[0].scope = None;
    let sv_b = check_record_scopes(&missing_branch_scope);
    assert_eq!(sv_b.len(), 1);
    assert_eq!(sv_b[0].record_kind, "branch_condition");

    // BD-610.08: exact §54.0 rule 7 computed fixture (σ=1, n=63/arm, α=0.025, min_useful_effect=0.30).
    let miss_inconclusive = evaluate_superiority_trial(1.0, 63, 0.30, 0.20, Z_ALPHA_0_025).unwrap();
    assert!((miss_inconclusive.standard_error - 0.1782).abs() < 0.001);
    assert!((miss_inconclusive.z_stat - 1.1225).abs() < 0.005);
    assert!((miss_inconclusive.ci_lower - (-0.149)).abs() < 0.002);
    assert!((miss_inconclusive.ci_upper - 0.549).abs() < 0.002);
    assert_eq!(
        miss_inconclusive.test_disposition,
        TestDisposition::CriterionNotMet
    );
    assert_eq!(
        miss_inconclusive.scientific_conclusion,
        ScientificConclusion::Inconclusive
    );
    assert_eq!(miss_inconclusive.portfolio_action, PortfolioAction::Stop);

    // Twin: observed -0.10 -> 95% CI [-0.449, 0.249] wholly below 0.30 -> EvidenceOfNoMaterialBenefit.
    let miss_no_benefit = evaluate_superiority_trial(1.0, 63, 0.30, -0.10, Z_ALPHA_0_025).unwrap();
    assert!((miss_no_benefit.ci_lower - (-0.449)).abs() < 0.002);
    assert!((miss_no_benefit.ci_upper - 0.249).abs() < 0.002);
    assert_eq!(
        miss_no_benefit.test_disposition,
        TestDisposition::CriterionNotMet
    );
    assert_eq!(
        miss_no_benefit.scientific_conclusion,
        ScientificConclusion::EvidenceOfNoMaterialBenefit
    );
    assert_eq!(miss_no_benefit.portfolio_action, PortfolioAction::Stop);
    assert!(
        miss_no_benefit
            .conclusion_rule
            .as_deref()
            .unwrap_or("")
            .contains("observed 95% CI upper")
    );

    // Positive control: observed +0.50 meets criterion -> CriterionMet / Continue.
    let met = evaluate_superiority_trial(1.0, 63, 0.30, 0.50, Z_ALPHA_0_025).unwrap();
    assert_eq!(met.test_disposition, TestDisposition::CriterionMet);
    assert_eq!(met.portfolio_action, PortfolioAction::Continue);

    // BD-610.09: PD-15 deterministic mass-closure violation -> CounterexampleFound.
    let pd15 = record_deterministic_counterexample(
        "ST-PD15-MASS",
        "G-LAW-MASS-CLOSURE",
        "receipt:blake3:pd15-mass-deficit-1.2g",
        "deterministic mass-closure conservation violated by 1.2 g on reaction R-15",
        mk_scope(
            "HYP-mass-closure",
            "formula.reaction_balance",
            "stoichiometric-PU",
            "mass_residual_g",
            "exact-rational-balance",
            "conservation-gate",
        ),
    )
    .expect("PD-15 counterexample validates cleanly");
    assert_eq!(pd15.test_disposition, TestDisposition::CriterionNotMet);
    assert_eq!(
        pd15.scientific_conclusion,
        ScientificConclusion::CounterexampleFound
    );
    assert_eq!(pd15.portfolio_action, PortfolioAction::Stop);

    // BD-610.03 & .09: PD-458 status maps rejected; honest rule-7 map passes.
    validate_status_map_policy(&StatusMapPolicy::honest_rule_7()).unwrap();
    let pd458_disproven = StatusMapPolicy {
        maps_every_criterion_not_met_to_disproven: true,
        ..StatusMapPolicy::honest_rule_7()
    };
    assert!(
        validate_status_map_policy(&pd458_disproven)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("PD-458") && e.contains("Disproven"))
    );
    let pd458_power_only = StatusMapPolicy {
        infers_no_benefit_from_planned_power_alone: true,
        ..StatusMapPolicy::honest_rule_7()
    };
    assert!(
        validate_status_map_policy(&pd458_power_only)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("PD-458") && e.contains("planned power alone"))
    );

    let line = RunLine::check("BD-610.03", "G-VV-101/scope-rule7-pd15-pd458", started)
        .input("fixture", b3::digest(b"rule7-63-arm-pd15-pd458"))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.04 & BD-610.05: 256-case seeded property test proving an event NEVER reaches any node
/// outside its evidence-dependency (`science` + dataset→record) closure and that adding arbitrary
/// `policy` or `resource` edges leaves propagation strictly unchanged.
#[test]
fn bd_610_04_and_05_256_seeded_evidence_closure_property() {
    let started = Instant::now();
    const SEED: u64 = 0xBD61_0005_2560_A114;
    let mut rng = SplitMix64(SEED);

    for case in 0..256u64 {
        let n = 6 + ((rng.next_u64() % 7) as usize); // 6..=12 beads
        let mut base = PlanSpec::default();
        let mut sci_adj: BTreeMap<String, Vec<String>> = BTreeMap::new();

        for i in 0..n {
            let id = format!("BD-N{i}");
            let mut edges = Vec::new();
            for j in 0..i {
                if rng.next_u64().is_multiple_of(4) {
                    let dep = format!("BD-N{j}");
                    edges.push(BeadEdge {
                        to: dep.clone(),
                        kind: EdgeKind::Science,
                    });
                    sci_adj.entry(dep).or_default().push(id.clone());
                }
            }
            let evidence_deps = if i == 0 {
                sci_adj
                    .entry("DS-ROOT".to_owned())
                    .or_default()
                    .push(id.clone());
                vec!["DS-ROOT".into()]
            } else {
                vec![]
            };
            base.beads.push(BeadRecord {
                id,
                title: format!("Node {i}"),
                wp: "WP-37".into(),
                phase: "M2".into(),
                produces: vec![],
                edges,
                evidence_deps,
            });
        }

        // Compute independent reference BFS closure over science+dataset edges only.
        let mut expected = BTreeSet::new();
        let mut queue = std::collections::VecDeque::from(["DS-ROOT".to_owned()]);
        while let Some(u) = queue.pop_front() {
            if let Some(nexts) = sci_adj.get(&u) {
                for v in nexts {
                    if expected.insert(v.clone()) {
                        queue.push_back(v.clone());
                    }
                }
            }
        }

        let rep_base = query_consequences(&base, "DS-ROOT");
        let got_base: BTreeSet<String> = rep_base.affected.iter().map(|a| a.id.clone()).collect();
        assert_eq!(
            got_base, expected,
            "seed={SEED} case={case}: base closure mismatch"
        );

        // Add arbitrary `policy` and `resource` edges from EVERY node (including unreachable ones)
        // to reachable ones — propagation MUST remain identical!
        let mut with_non_ev = base.clone();
        let mut added_policy = 0usize;
        let mut added_resource = 0usize;
        for (i, bead) in with_non_ev.beads.iter_mut().enumerate().take(n).skip(1) {
            let target_idx = (rng.next_u64() as usize) % i;
            let kind = if (rng.next_u64() & 1) == 0 {
                added_policy += 1;
                EdgeKind::Policy
            } else {
                added_resource += 1;
                EdgeKind::Resource
            };
            bead.edges.push(BeadEdge {
                to: format!("BD-N{target_idx}"),
                kind,
            });
        }
        let rep_non_ev = query_consequences(&with_non_ev, "DS-ROOT");
        let got_non_ev: BTreeSet<String> =
            rep_non_ev.affected.iter().map(|a| a.id.clone()).collect();
        assert_eq!(
            got_non_ev, expected,
            "seed={SEED} case={case}: policy/resource edges leaked outside evidence closure"
        );
        assert_eq!(rep_non_ev.ignored_policy_edges, added_policy);
        assert_eq!(rep_non_ev.ignored_resource_edges, added_resource);
    }

    let line = RunLine::check("BD-610.05", "G-VV-101/closure-property-256", started)
        .input("seed_config", b3::digest(format!("seed:{SEED}").as_bytes()))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.06, .07, .10 (G-VV-101): PU-series removal arm (PCM + coating still schedule; planted
/// adjacency leak fails), single-law failure arm (exact requalification set), and CLI e2e over
/// all three §34.2 month-3 scenarios logged with §56.0 `RunLine`.
#[test]
fn bd_610_06_07_10_pu_series_single_law_and_month3_cli_e2e() {
    let started = Instant::now();
    let spec = month3_scoped_spec();

    // BD-610.06: Removing ONLY `DS-PU-SERIES` blocks PU-network qualification while PCM
    // (BD-148, BD-169, BD-400) and coating-transport (BD-190, BD-353) STILL schedule!
    let pu_rep = query_consequences(&spec, "DS-PU-SERIES");
    validate_scoped_propagation(
        &pu_rep,
        &[
            "BD-144",
            "G-RUNG-13",
            "KILL-RUNG-01",
            "BRANCH-D003-SCOPED",
            "CLM-PU-NETWORK",
        ],
        &[
            "BD-148",
            "BD-169",
            "BD-400",
            "BD-190",
            "BD-353",
            "BD-180",
            "G-PCM-THERM",
            "G-COAT-TRANS",
            "CLM-PCM-THERMAL",
            "CLM-COAT-TRANSPORT",
            "G-RUNG-WLF",
            "CLM-WLF-SHIFT",
        ],
    )
    .expect("honest PU-series consequence propagation passes G-VV-101");
    for unaffected in ["BD-148", "BD-169", "BD-400", "BD-190", "BD-353"] {
        assert!(
            pu_rep.unaffected_beads.iter().any(|b| b == unaffected),
            "expected `{unaffected}` to remain schedulable"
        );
    }
    assert!(pu_rep.ignored_policy_edges >= 4);
    assert!(pu_rep.ignored_resource_edges >= 1);

    // Planted defect: a phase-adjacency leak adding `BD-148` fails G-VV-101 validation.
    let mut planted_leak = pu_rep.clone();
    planted_leak
        .affected
        .push(xtask::plan::consequences::AffectedRecord {
            id: "BD-148".into(),
            kind: "bead".into(),
            scope: None,
            witness_path: vec![
                "DS-PU-SERIES".into(),
                "M2-adjacency".into(),
                "BD-148".into(),
            ],
        });
    assert!(
        validate_scoped_propagation(&planted_leak, &["BD-144"], &["BD-148"]).is_err(),
        "planted phase-adjacency leak into BD-148 must fail G-VV-101"
    );

    // BD-610.07: Measured failure of one law (`LAW-VISCO-WLF`) changes ONLY its dependent claims
    // and names the exact requalification set.
    let wlf_rep = query_consequences(&spec, "LAW-VISCO-WLF");
    validate_scoped_propagation(
        &wlf_rep,
        &["OP-WLF-SHIFT", "G-RUNG-WLF", "CLM-WLF-SHIFT"],
        &[
            "G-RUNG-13",
            "G-PCM-THERM",
            "G-COAT-TRANS",
            "CLM-PU-NETWORK",
            "CLM-PCM-THERMAL",
            "CLM-COAT-TRANSPORT",
        ],
    )
    .expect("single-law failure propagates strictly to its dependent claims");
    assert_eq!(
        wlf_rep.requalification_set,
        vec!["CLM-WLF-SHIFT", "G-RUNG-WLF", "OP-WLF-SHIFT"]
    );

    // BD-610.10: CLI e2e across the three §34.2 month-3 scenarios via `cargo xtask plan check`.
    let tmp = ScratchDir::new("month3_cli");
    let spec_dir = tmp.join("spec");
    std::fs::create_dir_all(&spec_dir).unwrap();
    for (fname, content) in render_canonical_spec(&spec) {
        std::fs::write(spec_dir.join(fname), content).unwrap();
    }

    let scenarios = [
        ("month3-s1-series-found", "EVENT-NONE", 0usize),
        ("month3-s2-no-series-lab-funded", "DS-PU-SERIES", 5usize),
        ("month3-s3-no-series-no-lab-freeze", "DS-PU-SERIES", 5usize),
    ];
    for (label, event, exp_affected) in scenarios {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args([
                "plan",
                "check",
                "--spec",
                spec_dir.to_str().unwrap(),
                "--require-scope",
                "--consequences",
                event,
                "--json",
            ])
            .output()
            .expect("spawn xtask plan check --consequences");
        assert!(
            out.status.success(),
            "CLI failed for {label}: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let parsed = parse_json(String::from_utf8_lossy(&out.stdout).trim()).expect("valid JSON");
        let root = parsed.as_object().unwrap();
        assert_eq!(root["ok"], JsonValue::Bool(true));
        let csq = root["consequences"].as_object().unwrap();
        assert_eq!(csq["gate"].as_str(), Some("G-VV-101"));
        assert_eq!(csq["event"].as_str(), Some(event));
        assert_eq!(csq["affected_count"].as_u64(), Some(exp_affected as u64));

        let line = RunLine::check("BD-610.10", format!("G-VV-101/{label}"), started)
            .input("cli_report", b3::digest(&out.stdout))
            .outcome("PASS")
            .render()
            .unwrap();
        assert_valid_56_0_line(&line);
    }

    // Planted CLI negative arm: `--require-scope` exits 1 when a gate lacks its 6-field scope.
    let mut bad_spec = spec;
    bad_spec.gates[0].scope = None;
    let bad_dir = tmp.join("bad_spec");
    std::fs::create_dir_all(&bad_dir).unwrap();
    for (fname, content) in render_canonical_spec(&bad_spec) {
        std::fs::write(bad_dir.join(fname), content).unwrap();
    }
    let bad_out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            bad_dir.to_str().unwrap(),
            "--require-scope",
        ])
        .output()
        .expect("spawn bad --require-scope");
    assert_eq!(bad_out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad_out.stderr).contains("G-VV-101/missing-scope"));

    // Live committed repo check: all 264 gates, 82 kills, and 5 branches carry 6-field scopes,
    // and `--consequences DS-PU-SERIES` on the real 258-bead plan blocks PU-network while keeping
    // PCM (BD-148, BD-169, BD-400) and coating transport (BD-190, BD-353) 100% unaffected.
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_spec = load_spec_dir(&repo_root.join("plan/spec")).expect("live plan/spec loads");
    let live_scope_viols = check_record_scopes(&live_spec);
    assert!(
        live_scope_viols.is_empty(),
        "live repo scope violations: {live_scope_viols:?}"
    );
    let live_pu = query_consequences(&live_spec, "DS-PU-SERIES");
    validate_scoped_propagation(
        &live_pu,
        &[
            "BD-153",
            "BD-155",
            "BD-171",
            "G-RUNG-13",
            "KILL-RUNG-01",
            "KILL-WEDGE-12",
            "CE-J-B-04-SCREEN",
        ],
        &["BD-148", "BD-169", "BD-400", "BD-190", "BD-353"],
    )
    .expect("live repo DS-PU-SERIES propagation stays strictly scoped");
    assert_eq!(live_pu.unaffected_beads.len(), 255);
}
