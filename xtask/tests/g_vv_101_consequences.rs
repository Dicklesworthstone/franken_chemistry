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
use xtask::plan::capacity::classify_spec_edges;
use xtask::plan::consequences::{
    BD610_LEDGER_MARKER, ConclusionEvidence, EvidenceGraph, GateRecordBinding,
    REQUIRED_G_VV_101_ARMS, StatusMapPolicy, Z_ALPHA_0_025, check_record_scopes,
    check_record_statuses, evaluate_superiority_trial, query_consequences,
    record_deterministic_counterexample, superiority_design_metrics, validate_conclusion_evidence,
    validate_g_vv_101_gate_record, validate_scoped_propagation, validate_status_map_policy,
    validate_superiority_status_assignment,
};
use xtask::plan::evaluate::{HostCoverageManifest, PhaseExitStatus, evaluate_phases};
use xtask::plan::parse::{load_spec_dir, parse_spec_sources};
use xtask::plan::render::render_canonical_spec;
use xtask::plan::spec::{
    AllowedClaimEffectRecord, BeadEdge, BeadRecord, BranchConditionRecord, EdgeKind, GateRecord,
    KillRecord, OperationRecord, PlanSpec, RequiredEvidenceRecord,
};
use xtask::plan::status::{
    FallbackAction, KillRecordKind, PortfolioAction, ScientificConclusion, StatusRecord,
    StatusScope, TestDisposition, VALID_ACTIONS, VALID_CONCLUSIONS, VALID_DISPOSITIONS,
    is_criterion_met, render_50_0_status, validate_kill_policy_action, validate_status_record,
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
            test_disposition: Some(TestDisposition::Pending),
            scientific_conclusion: Some(ScientificConclusion::Inconclusive),
            portfolio_action: Some(PortfolioAction::Continue),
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
            test_disposition: Some(TestDisposition::Pending),
            scientific_conclusion: Some(ScientificConclusion::Inconclusive),
            portfolio_action: Some(PortfolioAction::Continue),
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
            test_disposition: Some(TestDisposition::Pending),
            scientific_conclusion: Some(ScientificConclusion::Inconclusive),
            portfolio_action: Some(PortfolioAction::Continue),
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
            test_disposition: Some(TestDisposition::Pending),
            scientific_conclusion: Some(ScientificConclusion::Inconclusive),
            portfolio_action: Some(PortfolioAction::Continue),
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
        test_disposition: Some(TestDisposition::Pending),
        scientific_conclusion: Some(ScientificConclusion::Inconclusive),
        portfolio_action: Some(PortfolioAction::Continue),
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
        test_disposition: Some(TestDisposition::Pending),
        scientific_conclusion: Some(ScientificConclusion::Inconclusive),
        portfolio_action: Some(PortfolioAction::Continue),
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

fn shuffle_with<T>(rng: &mut SplitMix64, slice: &mut [T]) {
    for i in (1..slice.len()).rev() {
        let j = (rng.next_u64() as usize) % (i + 1);
        slice.swap(i, j);
    }
}

fn dir_file_digests(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(dir).expect("read_dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            let name = entry.file_name().to_string_lossy().into_owned();
            let bytes = std::fs::read(&path).expect("read spec file");
            out.insert(name, b3::digest(&bytes));
        }
    }
    out
}

/// BD-610.01: six-field scope on every gate, kill, and branch in live `plan/spec/`; a fixture
/// missing `intended_use` fails `xtask plan check` naming both record ID and field; 1,000-case
/// seeded permutation property proving record reordering never changes check results (§56.0 rule 3).
#[test]
fn bd_610_01_missing_intended_use_and_1000_seeded_reordering_property() {
    let started = Instant::now();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_spec = load_spec_dir(&repo_root.join("plan/spec")).expect("live plan/spec loads");
    assert_eq!(live_spec.gates.len(), 264);
    assert_eq!(live_spec.kills.len(), 82);
    assert_eq!(live_spec.branch_conditions.len(), 5);
    assert!(
        check_record_scopes(&live_spec).is_empty(),
        "every gate, kill, and branch in plan/spec/ must carry all six scope fields"
    );

    // Unit test: a fixture record missing specifically `intended_use` fails `xtask plan check`
    // and names BOTH the record ID (`G-MISSING-INTENDED-USE`) AND the field (`intended_use`).
    let tmp = ScratchDir::new("bd610_01_missing_use");
    let spec_dir = tmp.join("spec");
    std::fs::create_dir_all(&spec_dir).unwrap();
    let gate_missing_use = r#"
[[gate]]
id = "G-MISSING-INTENDED-USE"
family = "G-VV"
section = "§50.3"
phase = "M1"
owner_crate = "xtask"
failing_implementation = "planted missing scope.intended_use"
acceptance_region = "all six scope fields required"
fallback = "fail plan check"
scope = { hypothesis = "H-1", operation = "OP-1", material_family = "pu", observable = "Tg", domain = "M1" }
test_disposition = "Pending"
scientific_conclusion = "Inconclusive"
portfolio_action = "Continue"
"#;
    std::fs::write(spec_dir.join("gates.toml"), gate_missing_use).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--require-scope",
        ])
        .output()
        .expect("spawn xtask plan check missing intended_use");
    assert!(
        !out.status.success(),
        "record missing scope.intended_use must fail xtask plan check"
    );
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        combined.contains("G-MISSING-INTENDED-USE") && combined.contains("intended_use"),
        "failure must name both record ID and field `intended_use`; got:\n{combined}"
    );

    // Property (§56.0 rule 3): 1,000-case seeded record-permutation invariance over BOTH the real
    // `plan/spec/` and scope-stripped fixture specs (one scope field removed at random).
    const SEED: u64 = 0xBD61_0001_1000_A114;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64(SEED);
    let base_fixture = month3_scoped_spec();

    for case in 0..CASES {
        if case.is_multiple_of(2) {
            let mut permuted = live_spec.clone();
            shuffle_with(&mut rng, &mut permuted.gates);
            shuffle_with(&mut rng, &mut permuted.kills);
            shuffle_with(&mut rng, &mut permuted.branch_conditions);
            let viols = check_record_scopes(&permuted);
            assert!(
                viols.is_empty(),
                "seed={SEED:#x} case={case} permutation of real plan/spec/ produced unexpected violations: {viols:?}"
            );
        } else {
            let mut stripped = base_fixture.clone();
            let field_idx = (rng.next_u64() % 6) as usize;
            let rec_kind = (rng.next_u64() % 3) as usize;
            let blank_field = |sc: &mut StatusScope, f: usize| match f {
                0 => sc.hypothesis.clear(),
                1 => sc.operation.clear(),
                2 => sc.material_family.clear(),
                3 => sc.observable.clear(),
                4 => sc.domain.clear(),
                _ => sc.intended_use.clear(),
            };
            match rec_kind {
                0 => {
                    let gi = (rng.next_u64() as usize) % stripped.gates.len();
                    blank_field(stripped.gates[gi].scope.as_mut().unwrap(), field_idx);
                }
                1 => {
                    blank_field(stripped.kills[0].scope.as_mut().unwrap(), field_idx);
                }
                _ => {
                    blank_field(
                        stripped.branch_conditions[0].scope.as_mut().unwrap(),
                        field_idx,
                    );
                }
            }
            let expected = check_record_scopes(&stripped);
            assert_eq!(
                expected.len(),
                1,
                "seed={SEED:#x} case={case}: stripped scope must yield exactly 1 violation"
            );
            let mut permuted = stripped.clone();
            shuffle_with(&mut rng, &mut permuted.gates);
            shuffle_with(&mut rng, &mut permuted.kills);
            shuffle_with(&mut rng, &mut permuted.branch_conditions);
            let perm_order: Vec<String> = permuted.gates.iter().map(|g| g.id.clone()).collect();
            let actual = check_record_scopes(&permuted);
            assert_eq!(
                actual, expected,
                "seed={SEED:#x} case={case} gate_perm={perm_order:?}: reordering changed scope check result"
            );
        }
    }

    let line = RunLine::check("BD-610.01", "scope-reordering-1000", started)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra("seed_hex", format!("\"{SEED:#x}\""))
        .extra("case_count", CASES.to_string())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.02: three separate §54.0 rule 7 status fields on every gate/kill/branch record in
/// `plan/spec/`, closed lists with zero relabelling, `Pending`/`NotApplicable` never coerce to
/// `CriterionMet`, `UNMEASURED-KILLED` & `MEASURED-MISS` rules, kill-without-policy fallback rule,
/// and 1,000-case seeded random status-record parser property (§56.0 rule 3).
#[test]
fn bd_610_02_three_status_fields_unmeasured_kill_policy_and_1000_seeded_parser_property() {
    let started = Instant::now();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_spec = load_spec_dir(&repo_root.join("plan/spec")).expect("live plan/spec loads");

    // 1. Every gate, kill, and branch in live `plan/spec/` has all three status fields.
    let status_viols = check_record_statuses(&live_spec);
    assert!(
        status_viols.is_empty(),
        "every gate, kill, and branch in plan/spec/ must carry valid three-field statuses: {status_viols:?}"
    );
    for g in &live_spec.gates {
        assert!(
            g.test_disposition.is_some()
                && g.scientific_conclusion.is_some()
                && g.portfolio_action.is_some(),
            "gate `{}` missing inline rule-7 status fields",
            g.id
        );
    }
    for k in &live_spec.kills {
        assert!(
            k.test_disposition.is_some()
                && k.scientific_conclusion.is_some()
                && k.portfolio_action.is_some(),
            "kill `{}` missing inline rule-7 status fields",
            k.id
        );
    }
    for b in &live_spec.branch_conditions {
        assert!(
            b.test_disposition.is_some()
                && b.scientific_conclusion.is_some()
                && b.portfolio_action.is_some(),
            "branch `{}` missing inline rule-7 status fields",
            b.id
        );
    }

    // 2. Round-trip every valid value of all three closed lists through the spec parser.
    for (idx, disp) in VALID_DISPOSITIONS.iter().enumerate() {
        let toml = format!(
            "[[status_record]]\nid = \"SR-D-{idx}\"\nsubject_id = \"G-1\"\nevidence = \"ev\"\nscope = {{ hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }}\ntest_disposition = \"{disp}\"\nscientific_conclusion = \"Inconclusive\"\nportfolio_action = \"Continue\"\n"
        );
        let parsed = parse_spec_sources(&[("d.toml".into(), toml)])
            .unwrap_or_else(|e| panic!("disposition `{disp}` failed parse: {e}"));
        assert_eq!(parsed.status_records[0].test_disposition.as_str(), *disp);
    }
    for (idx, conc) in VALID_CONCLUSIONS.iter().enumerate() {
        let extra = match *conc {
            "Inconclusive" => String::new(),
            "EvidenceOfNoMaterialBenefit" => {
                "conclusion_rule = \"observed 95% CI upper 0.249 < 0.30\"\n".to_owned()
            }
            "CounterexampleFound" => {
                "conclusion_rule = \"witnessed PD-15 mass deficit\"\n".to_owned()
            }
            _ => "conclusion_rule = \"registered rule: hypothesis H refuted by obs O\"\n".to_owned(),
        };
        let toml = format!(
            "[[status_record]]\nid = \"SR-C-{idx}\"\nsubject_id = \"G-1\"\nevidence = \"ev\"\nscope = {{ hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }}\ntest_disposition = \"CriterionNotMet\"\nscientific_conclusion = \"{conc}\"\nportfolio_action = \"Stop\"\n{extra}"
        );
        let parsed = parse_spec_sources(&[("c.toml".into(), toml)])
            .unwrap_or_else(|e| panic!("conclusion `{conc}` failed parse: {e}"));
        assert_eq!(
            parsed.status_records[0].scientific_conclusion.as_str(),
            *conc
        );
    }
    for (idx, act) in VALID_ACTIONS.iter().enumerate() {
        let extra = if *act == "Shelve" || *act == "Reopen" {
            "reopen_conditions = \"reopen on fresh sealed series\"\n"
        } else {
            ""
        };
        let toml = format!(
            "[[status_record]]\nid = \"SR-A-{idx}\"\nsubject_id = \"G-1\"\nevidence = \"ev\"\nscope = {{ hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }}\ntest_disposition = \"Pending\"\nscientific_conclusion = \"Inconclusive\"\nportfolio_action = \"{act}\"\n{extra}"
        );
        let parsed = parse_spec_sources(&[("a.toml".into(), toml)])
            .unwrap_or_else(|e| panic!("action `{act}` failed parse: {e}"));
        assert_eq!(parsed.status_records[0].portfolio_action.as_str(), *act);
    }

    // 3. Two values in one field or cross-field value rejected (ED-21).
    let two_vals_array = r#"
[[status_record]]
id = "SR-TWO"
subject_id = "G-1"
evidence = "ev"
scope = { hypothesis = "H", operation = "O", material_family = "M", observable = "Ob", domain = "D", intended_use = "U" }
test_disposition = ["Pending", "CriterionMet"]
scientific_conclusion = "Inconclusive"
portfolio_action = "Continue"
"#;
    assert!(parse_spec_sources(&[("two.toml".into(), two_vals_array.into())]).is_err());

    let cross_field = r#"
[[status_record]]
id = "SR-CROSS"
subject_id = "G-1"
evidence = "ev"
scope = { hypothesis = "H", operation = "O", material_family = "M", observable = "Ob", domain = "D", intended_use = "U" }
test_disposition = "Stop"
scientific_conclusion = "Pending"
portfolio_action = "Inconclusive"
"#;
    assert!(parse_spec_sources(&[("cross.toml".into(), cross_field.into())]).is_err());

    // 4. Pending and NotApplicable NEVER evaluate as CriterionMet (G-VV-100).
    assert!(!is_criterion_met(TestDisposition::Pending));
    assert!(!is_criterion_met(TestDisposition::NotApplicable));
    assert_eq!(render_50_0_status(TestDisposition::Pending), "PENDING");
    assert_eq!(
        render_50_0_status(TestDisposition::NotApplicable),
        "NOT-APPLICABLE"
    );
    let mut phase_spec = month3_scoped_spec();
    phase_spec.phase_tables.push(xtask::plan::spec::PhaseTableRecord {
        id: "M2".into(),
        months: "6-12".into(),
        exit_gate: "G-RUNG-13".into(),
        tooling_exit: false,
        acceptance_gates: vec!["G-RUNG-13".into()],
        summary_obligations: vec![],
        phase_obligations: vec!["G-RUNG-13".into()],
    });
    let manifest = HostCoverageManifest {
        branch: "BRANCH-D003-SCOPED".into(),
        host_isas: vec!["x86_64".into()],
        claimed_capabilities: vec!["same-isa".into()],
        recorded_arms: BTreeMap::new(),
    };
    let eval = evaluate_phases(&phase_spec, &manifest);
    assert_ne!(
        eval.phases[0].exit_status,
        PhaseExitStatus::Passed,
        "Pending gate must never evaluate as CriterionMet / Passed"
    );

    // 5. UNMEASURED-KILLED and MEASURED-MISS (§56.7 item 5).
    for bad in [
        TestDisposition::Pending,
        TestDisposition::NotApplicable,
        TestDisposition::Superseded,
    ] {
        let rec = StatusRecord {
            id: "SR-UK-BAD".into(),
            subject_id: "KILL-1".into(),
            evidence: "deadline missed".into(),
            scope: mk_scope("H", "O", "M", "Ob", "D", "U"),
            test_disposition: bad,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            kill_kind: Some(KillRecordKind::UnmeasuredKilled),
            conclusion_rule: None,
            reopen_conditions: None,
        };
        assert!(validate_status_record(&rec).is_err());
    }
    for ok in [
        TestDisposition::Underpowered,
        TestDisposition::Unavailable,
        TestDisposition::AwaitingAcquisition,
        TestDisposition::OperationallyBlocked,
    ] {
        let rec = StatusRecord {
            id: "SR-UK-OK".into(),
            subject_id: "KILL-1".into(),
            evidence: "deadline missed".into(),
            scope: mk_scope("H", "O", "M", "Ob", "D", "U"),
            test_disposition: ok,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            kill_kind: Some(KillRecordKind::UnmeasuredKilled),
            conclusion_rule: None,
            reopen_conditions: None,
        };
        validate_status_record(&rec).expect("valid UNMEASURED-KILLED disposition must pass");
    }
    let measured_miss_no_measurement = StatusRecord {
        id: "SR-MM-UNMEASURED".into(),
        subject_id: "KILL-1".into(),
        evidence: "   ".into(),
        scope: mk_scope("H", "O", "M", "Ob", "D", "U"),
        test_disposition: TestDisposition::CriterionNotMet,
        scientific_conclusion: ScientificConclusion::Inconclusive,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: Some(KillRecordKind::MeasuredMiss),
        conclusion_rule: None,
        reopen_conditions: None,
    };
    assert!(
        validate_status_record(&measured_miss_no_measurement).is_err(),
        "MEASURED-MISS without a measurement must be rejected"
    );

    // 6. Kill with no registered policy (§54.0 rule 7 fallback-as-policy).
    validate_kill_policy_action(
        "KILL-NP-1",
        FallbackAction::Stop,
        None,
        None,
        true,
        Some(PortfolioAction::Stop),
    )
    .expect("fired kill with Stop fallback passes");
    validate_kill_policy_action(
        "KILL-NP-2",
        FallbackAction::Shelve,
        Some("reenter when series acquired"),
        None,
        true,
        Some(PortfolioAction::Shelve),
    )
    .expect("fired kill with Shelve fallback + reentry_criteria passes");
    assert!(
        validate_kill_policy_action(
            "KILL-NP-1",
            FallbackAction::Stop,
            None,
            None,
            true,
            Some(PortfolioAction::Continue),
        )
        .is_err(),
        "fired kill with no policy recording Continue must be rejected"
    );
    assert!(
        validate_kill_policy_action("KILL-NP-1", FallbackAction::Stop, None, None, true, None)
            .is_err(),
        "fired kill with empty portfolio_action must be rejected"
    );
    validate_kill_policy_action(
        "KILL-NP-1",
        FallbackAction::Stop,
        None,
        None,
        false,
        Some(PortfolioAction::Continue),
    )
    .expect("unfired kill with no policy recording Continue passes");
    assert!(
        validate_kill_policy_action(
            "KILL-NP-1",
            FallbackAction::Stop,
            None,
            None,
            false,
            Some(PortfolioAction::Stop),
        )
        .is_err(),
        "unfired kill with no policy recording Stop must be rejected"
    );

    // CLI check on a fired kill with no registered policy recording Continue -> rejected.
    let mut bad_kill_spec = month3_scoped_spec();
    bad_kill_spec.kills[0].registered_policy = None;
    bad_kill_spec.kills[0].test_disposition = Some(TestDisposition::CriterionNotMet);
    bad_kill_spec.kills[0].portfolio_action = Some(PortfolioAction::Continue);
    assert!(
        !check_record_statuses(&bad_kill_spec).is_empty(),
        "fired kill with no policy and Continue action must fail check_record_statuses"
    );

    // Unfired `CriterionMet` kill with no registered policy: Continue passes, Stop fails (SM-1 B1).
    let mut passed_kill_continue = month3_scoped_spec();
    passed_kill_continue.kills[0].registered_policy = None;
    passed_kill_continue.kills[0].test_disposition = Some(TestDisposition::CriterionMet);
    passed_kill_continue.kills[0].portfolio_action = Some(PortfolioAction::Continue);
    assert!(
        check_record_statuses(&passed_kill_continue).is_empty(),
        "unfired CriterionMet kill with Continue action must pass check_record_statuses: {:?}",
        check_record_statuses(&passed_kill_continue)
    );
    let mut passed_kill_stop = passed_kill_continue.clone();
    passed_kill_stop.kills[0].portfolio_action = Some(PortfolioAction::Stop);
    assert!(
        !check_record_statuses(&passed_kill_stop).is_empty(),
        "unfired CriterionMet kill with no policy and Stop action must fail check_record_statuses"
    );

    // Inline non-default scientific_conclusion without linked StatusRecord evidence -> rejected.
    let mut unsupported_conc = month3_scoped_spec();
    unsupported_conc.gates[0].scientific_conclusion = Some(ScientificConclusion::Disproven);
    assert!(
        !check_record_statuses(&unsupported_conc).is_empty(),
        "inline Disproven without linked status_id evidence must fail check_record_statuses"
    );

    // 7. Property (§56.0 rule 3): 1,000-case seeded random status-record parser property drawing
    //    0, 1, or 2 values per field from the three closed lists and cross-field lists.
    const SEED: u64 = 0xBD61_0002_1000_ED21;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64(SEED);
    let mut accepted_cases = 0usize;
    let mut rejected_cases = 0usize;

    for case in 0..CASES {
        let mut draw_field = |own: &[&str], other_a: &[&str], other_b: &[&str]| -> (Option<String>, bool) {
            let mode = rng.next_u64() % 5; // 0: missing(0), 1..=2: valid(1), 3: cross-field(1), 4: two values(2)
            match mode {
                0 => (None, false),
                1 | 2 => {
                    let v = own[(rng.next_u64() as usize) % own.len()];
                    (Some(format!("\"{v}\"")), true)
                }
                3 => {
                    let pool = if (rng.next_u64() & 1) == 0 {
                        other_a
                    } else {
                        other_b
                    };
                    let v = pool[(rng.next_u64() as usize) % pool.len()];
                    (Some(format!("\"{v}\"")), false)
                }
                _ => {
                    let v1 = own[(rng.next_u64() as usize) % own.len()];
                    let v2 = own[(rng.next_u64() as usize) % own.len()];
                    (Some(format!("[\"{v1}\", \"{v2}\"]")), false)
                }
            }
        };

        let (disp_toml, disp_ok) = draw_field(VALID_DISPOSITIONS, VALID_CONCLUSIONS, VALID_ACTIONS);
        let (conc_toml, conc_ok) = draw_field(VALID_CONCLUSIONS, VALID_DISPOSITIONS, VALID_ACTIONS);
        let (act_toml, act_ok) = draw_field(VALID_ACTIONS, VALID_DISPOSITIONS, VALID_CONCLUSIONS);

        let mut doc = format!(
            "[[status_record]]\nid = \"SR-RAND-{case}\"\nsubject_id = \"G-RAND\"\nevidence = \"observed-measurement-receipt\"\nscope = {{ hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }}\nconclusion_rule = \"observed registered bound and witnessed refutation\"\nreopen_conditions = \"fresh sealed dataset\"\n"
        );
        if let Some(ref d) = disp_toml {
            doc.push_str(&format!("test_disposition = {d}\n"));
        }
        if let Some(ref c) = conc_toml {
            doc.push_str(&format!("scientific_conclusion = {c}\n"));
        }
        if let Some(ref a) = act_toml {
            doc.push_str(&format!("portfolio_action = {a}\n"));
        }
        let expected_ok = disp_ok && conc_ok && act_ok;
        let actual_ok = parse_spec_sources(&[("rand.toml".into(), doc.clone())]).is_ok();
        assert_eq!(
            actual_ok, expected_ok,
            "seed={SEED:#x} case={case}: status parser accepted={actual_ok}, expected={expected_ok}\nrecord:\n{doc}"
        );
        if actual_ok {
            accepted_cases += 1;
        } else {
            rejected_cases += 1;
        }
    }
    assert!(accepted_cases > 0 && rejected_cases > 0);

    let line = RunLine::check("BD-610.02", "status-record-parser-1000", started)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra("seed_hex", format!("\"{SEED:#x}\""))
        .extra("case_count", CASES.to_string())
        .extra("accepted", accepted_cases.to_string())
        .extra("rejected", rejected_cases.to_string())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.03: conclusion conditions (`EvidenceOfNoMaterialBenefit` under registered observed bound
/// only; `Disproven` only with registered rule + refuting observation; `CounterexampleFound` only
/// with witness; `CriterionNotMet`/`Inconclusive`/`Stop` accepted) + 1,000-case seeded property.
#[test]
fn bd_610_03_conclusion_conditions_and_1000_seeded_property() {
    let started = Instant::now();

    // Unit cases:
    let good_enmb = ConclusionEvidence {
        registered_bound_present: true,
        observed_upper_bound: Some(0.249),
        min_useful_effect: 0.30,
        planned_power_only: false,
        witnessed_violation: false,
        registered_refuting_rule: false,
        refuting_observation_made: false,
    };
    validate_conclusion_evidence(ScientificConclusion::EvidenceOfNoMaterialBenefit, &good_enmb)
        .expect("observed upper bound below min useful effect must pass");

    let power_only = ConclusionEvidence {
        registered_bound_present: true,
        observed_upper_bound: Some(0.249),
        min_useful_effect: 0.30,
        planned_power_only: true,
        witnessed_violation: false,
        registered_refuting_rule: false,
        refuting_observation_made: false,
    };
    assert!(
        validate_conclusion_evidence(
            ScientificConclusion::EvidenceOfNoMaterialBenefit,
            &power_only
        )
        .is_err(),
        "planned power alone must be rejected for EvidenceOfNoMaterialBenefit"
    );

    let bound_above = ConclusionEvidence {
        observed_upper_bound: Some(0.549),
        ..good_enmb.clone()
    };
    assert!(
        validate_conclusion_evidence(
            ScientificConclusion::EvidenceOfNoMaterialBenefit,
            &bound_above
        )
        .is_err(),
        "observed upper bound >= min useful effect must be rejected"
    );

    let disp_missing_obs = ConclusionEvidence {
        registered_refuting_rule: true,
        refuting_observation_made: false,
        ..good_enmb.clone()
    };
    assert!(
        validate_conclusion_evidence(ScientificConclusion::Disproven, &disp_missing_obs).is_err()
    );
    let disp_missing_rule = ConclusionEvidence {
        registered_refuting_rule: false,
        refuting_observation_made: true,
        ..good_enmb.clone()
    };
    assert!(
        validate_conclusion_evidence(ScientificConclusion::Disproven, &disp_missing_rule).is_err()
    );
    let disp_ok = ConclusionEvidence {
        registered_refuting_rule: true,
        refuting_observation_made: true,
        ..good_enmb.clone()
    };
    validate_conclusion_evidence(ScientificConclusion::Disproven, &disp_ok)
        .expect("Disproven with registered rule and recorded refuting observation passes");

    assert!(
        validate_conclusion_evidence(ScientificConclusion::CounterexampleFound, &good_enmb)
            .is_err(),
        "CounterexampleFound without witnessed violation must be rejected"
    );
    let ce_ok = ConclusionEvidence {
        witnessed_violation: true,
        ..good_enmb
    };
    validate_conclusion_evidence(ScientificConclusion::CounterexampleFound, &ce_ok)
        .expect("CounterexampleFound with witnessed violation passes");

    // CriterionNotMet + Inconclusive + Stop is accepted.
    let cnm_inc_stop = StatusRecord {
        id: "SR-CNM-INC-STOP".into(),
        subject_id: "G-TEST".into(),
        evidence: "observed=0.20, CI=[-0.149, 0.549]".into(),
        scope: mk_scope("H", "O", "M", "Ob", "D", "U"),
        test_disposition: TestDisposition::CriterionNotMet,
        scientific_conclusion: ScientificConclusion::Inconclusive,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: Some(KillRecordKind::MeasuredMiss),
        conclusion_rule: None,
        reopen_conditions: None,
    };
    validate_status_record(&cnm_inc_stop).expect("CriterionNotMet/Inconclusive/Stop passes");

    // Property (§56.0 rule 3): 1,000-case seeded conclusion-condition property.
    const SEED: u64 = 0xBD61_0003_1000_0458;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64(SEED);
    let conclusions = [
        ScientificConclusion::Inconclusive,
        ScientificConclusion::EvidenceOfNoMaterialBenefit,
        ScientificConclusion::CounterexampleFound,
        ScientificConclusion::Disproven,
    ];
    for case in 0..CASES {
        let conc = conclusions[(rng.next_u64() as usize) % conclusions.len()];
        let reg_bound = (rng.next_u64() & 1) == 1;
        let obs_mode = rng.next_u64() % 3; // 0: None, 1: below 0.30, 2: above 0.30
        let obs_upper = match obs_mode {
            0 => None,
            1 => Some(0.10 + ((rng.next_u64() % 19) as f64) * 0.01),
            _ => Some(0.30 + ((rng.next_u64() % 50) as f64) * 0.01),
        };
        let planned_only = (rng.next_u64() & 1) == 1;
        let witness = (rng.next_u64() & 1) == 1;
        let ref_rule = (rng.next_u64() & 1) == 1;
        let ref_obs = (rng.next_u64() & 1) == 1;
        let ev = ConclusionEvidence {
            registered_bound_present: reg_bound,
            observed_upper_bound: obs_upper,
            min_useful_effect: 0.30,
            planned_power_only: planned_only,
            witnessed_violation: witness,
            registered_refuting_rule: ref_rule,
            refuting_observation_made: ref_obs,
        };
        let expected_ok = match conc {
            ScientificConclusion::Inconclusive => true,
            ScientificConclusion::EvidenceOfNoMaterialBenefit => {
                !planned_only && reg_bound && obs_upper.is_some_and(|u| u < 0.30)
            }
            ScientificConclusion::CounterexampleFound => witness,
            ScientificConclusion::Disproven => ref_rule && ref_obs,
        };
        let actual_ok = validate_conclusion_evidence(conc, &ev).is_ok();
        assert_eq!(
            actual_ok, expected_ok,
            "seed={SEED:#x} case={case}: conclusion={conc:?} ev={ev:?} actual={actual_ok} expected={expected_ok}"
        );
    }

    let line = RunLine::check("BD-610.03", "conclusion-conditions-1000", started)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra("seed_hex", format!("\"{SEED:#x}\""))
        .extra("case_count", CASES.to_string())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.04: evidence-dependency graph holds strictly `science` edges and dataset→record links,
/// matches BD-600's compiler edge classification on the real `plan/spec/`, and satisfies a
/// 1,000-case seeded record-order-invariance property (§56.0 rule 3).
#[test]
fn bd_610_04_evidence_graph_compiler_match_and_1000_seeded_order_invariance() {
    let started = Instant::now();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_spec = load_spec_dir(&repo_root.join("plan/spec")).expect("live plan/spec loads");

    // Unit: edge kinds match BD-600's compiler classification on the real `plan/spec/`.
    let classified = classify_spec_edges(&live_spec).expect("compiler classifies all spec edges");
    let graph = EvidenceGraph::from_spec(&live_spec);
    let compiler_science = classified
        .iter()
        .filter(|e| e.kind == EdgeKind::Science)
        .count();
    let compiler_policy = classified
        .iter()
        .filter(|e| e.kind == EdgeKind::Policy)
        .count();
    let compiler_resource = classified
        .iter()
        .filter(|e| e.kind == EdgeKind::Resource)
        .count();
    let graph_science: usize = graph
        .forward
        .values()
        .flat_map(|v| v.iter())
        .filter(|e| e.relation == xtask::plan::consequences::EvidenceRelation::ScienceBeadEdge)
        .count();
    assert_eq!(graph_science, compiler_science);
    assert_eq!(graph.ignored_policy_edges, compiler_policy);
    assert_eq!(graph.ignored_resource_edges, compiler_resource);

    // Unit: dataset->record-only IS in graph; policy-only and resource-only are NOT connected.
    let unit_spec = PlanSpec {
        beads: vec![
            BeadRecord {
                id: "BD-A".into(),
                title: "A".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![],
                evidence_deps: vec!["DS-ONLY".into()],
            },
            BeadRecord {
                id: "BD-POL".into(),
                title: "Pol".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-A".into(),
                    kind: EdgeKind::Policy,
                }],
                evidence_deps: vec![],
            },
            BeadRecord {
                id: "BD-RES".into(),
                title: "Res".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-A".into(),
                    kind: EdgeKind::Resource,
                }],
                evidence_deps: vec![],
            },
        ],
        ..PlanSpec::default()
    };
    let ug = EvidenceGraph::from_spec(&unit_spec);
    let closure = ug.forward_closure("DS-ONLY");
    assert!(closure.contains_key("BD-A"));
    assert!(!closure.contains_key("BD-POL"));
    assert!(!closure.contains_key("BD-RES"));
    assert_eq!(ug.ignored_policy_edges, 1);
    assert_eq!(ug.ignored_resource_edges, 1);

    // Property (§56.0 rule 3): 1,000-case seeded record-order-invariance property over shuffled
    // random fixtures with records, datasets, science/policy/resource edges, dataset->record links.
    const SEED: u64 = 0xBD61_0004_1000_5416;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64(SEED);
    for case in 0..CASES {
        let n = 5 + ((rng.next_u64() % 6) as usize);
        let mut spec = PlanSpec::default();
        for i in 0..n {
            let mut edges = Vec::new();
            for j in 0..i {
                match rng.next_u64() % 5 {
                    0 => edges.push(BeadEdge {
                        to: format!("BD-R{j}"),
                        kind: EdgeKind::Science,
                    }),
                    1 => edges.push(BeadEdge {
                        to: format!("BD-R{j}"),
                        kind: EdgeKind::Policy,
                    }),
                    2 => edges.push(BeadEdge {
                        to: format!("BD-R{j}"),
                        kind: EdgeKind::Resource,
                    }),
                    _ => {}
                }
            }
            let evidence_deps = if rng.next_u64().is_multiple_of(3) {
                vec![format!("DS-{}", rng.next_u64() % 3)]
            } else {
                vec![]
            };
            spec.beads.push(BeadRecord {
                id: format!("BD-R{i}"),
                title: format!("R{i}"),
                wp: "WP-37".into(),
                phase: "M2".into(),
                produces: vec![],
                edges,
                evidence_deps,
            });
        }
        let g_ref = EvidenceGraph::from_spec(&spec);

        let mut shuffled = spec.clone();
        shuffle_with(&mut rng, &mut shuffled.beads);
        for b in &mut shuffled.beads {
            shuffle_with(&mut rng, &mut b.edges);
            shuffle_with(&mut rng, &mut b.evidence_deps);
        }
        let g_shuf = EvidenceGraph::from_spec(&shuffled);
        assert_eq!(
            g_shuf, g_ref,
            "seed={SEED:#x} case={case}: record order changed EvidenceGraph (ref={g_ref:?}, shuf={g_shuf:?})"
        );
    }

    let line = RunLine::check("BD-610.04", "evidence-graph-order-invariance-1000", started)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra("seed_hex", format!("\"{SEED:#x}\""))
        .extra("case_count", CASES.to_string())
        .extra("science_edges", compiler_science.to_string())
        .extra("policy_edges_ignored", compiler_policy.to_string())
        .extra("resource_edges_ignored", compiler_resource.to_string())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

fn generate_random_dag_and_event(rng: &mut SplitMix64) -> (PlanSpec, String, BTreeMap<String, Vec<String>>) {
    let n = 6 + ((rng.next_u64() % 7) as usize);
    let mut spec = PlanSpec::default();
    let mut sci_adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let ds_id = "DS-RAND-0";
    let law_id = "LAW-RAND-0";

    for i in 0..n {
        let id = format!("BD-D{i}");
        let mut edges = Vec::new();
        for j in 0..i {
            match rng.next_u64() % 6 {
                0 => {
                    let dep = format!("BD-D{j}");
                    edges.push(BeadEdge {
                        to: dep.clone(),
                        kind: EdgeKind::Science,
                    });
                    sci_adj.entry(dep).or_default().push(id.clone());
                }
                1 => edges.push(BeadEdge {
                    to: format!("BD-D{j}"),
                    kind: EdgeKind::Policy,
                }),
                2 => edges.push(BeadEdge {
                    to: format!("BD-D{j}"),
                    kind: EdgeKind::Resource,
                }),
                _ => {}
            }
        }
        let mut evidence_deps = Vec::new();
        if i == 0 || rng.next_u64().is_multiple_of(5) {
            evidence_deps.push(ds_id.to_owned());
            sci_adj.entry(ds_id.to_owned()).or_default().push(id.clone());
        }
        if i == 1 || rng.next_u64().is_multiple_of(6) {
            evidence_deps.push(law_id.to_owned());
            sci_adj.entry(law_id.to_owned()).or_default().push(id.clone());
        }
        spec.beads.push(BeadRecord {
            id,
            title: format!("DAG node {i}"),
            wp: "WP-37".into(),
            phase: "M2".into(),
            produces: vec![],
            edges,
            evidence_deps,
        });
    }
    let event = if (rng.next_u64() & 1) == 0 {
        format!("dataset:{ds_id}")
    } else {
        format!("law:{law_id}")
    };
    (spec, event, sci_adj)
}

/// BD-610.05: five hand-built small unit graphs (chain, diamond, policy-only, resource-only,
/// dataset→record-only), `plan/spec/` byte-identical check under `--consequences`, and 1,000 cases
/// EACH for Closure, Monotonicity, and Determinism using one shared seeded DAG-and-event generator.
#[test]
fn bd_610_05_five_unit_graphs_immutability_and_1000_seeded_closure_mono_det() {
    let started = Instant::now();

    // 1. Five small hand-built unit graphs:
    let five = PlanSpec {
        beads: vec![
            // Chain: DS-CHAIN -> BD-C1 -> BD-C2 -> BD-C3
            BeadRecord {
                id: "BD-C1".into(),
                title: "C1".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![],
                evidence_deps: vec!["DS-CHAIN".into()],
            },
            BeadRecord {
                id: "BD-C2".into(),
                title: "C2".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-C1".into(),
                    kind: EdgeKind::Science,
                }],
                evidence_deps: vec![],
            },
            BeadRecord {
                id: "BD-C3".into(),
                title: "C3".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-C2".into(),
                    kind: EdgeKind::Science,
                }],
                evidence_deps: vec![],
            },
            // Diamond: LAW-DIA -> BD-D1 -> {BD-D2, BD-D3} -> BD-D4
            BeadRecord {
                id: "BD-D1".into(),
                title: "D1".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![],
                evidence_deps: vec!["LAW-DIA".into()],
            },
            BeadRecord {
                id: "BD-D2".into(),
                title: "D2".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-D1".into(),
                    kind: EdgeKind::Science,
                }],
                evidence_deps: vec![],
            },
            BeadRecord {
                id: "BD-D3".into(),
                title: "D3".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-D1".into(),
                    kind: EdgeKind::Science,
                }],
                evidence_deps: vec![],
            },
            BeadRecord {
                id: "BD-D4".into(),
                title: "D4".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![
                    BeadEdge {
                        to: "BD-D2".into(),
                        kind: EdgeKind::Science,
                    },
                    BeadEdge {
                        to: "BD-D3".into(),
                        kind: EdgeKind::Science,
                    },
                ],
                evidence_deps: vec![],
            },
            // Policy-only & Resource-only attached to BD-C1 (NEVER reached!)
            BeadRecord {
                id: "BD-POL-ONLY".into(),
                title: "Policy only".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-C1".into(),
                    kind: EdgeKind::Policy,
                }],
                evidence_deps: vec![],
            },
            BeadRecord {
                id: "BD-RES-ONLY".into(),
                title: "Resource only".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![BeadEdge {
                    to: "BD-C1".into(),
                    kind: EdgeKind::Resource,
                }],
                evidence_deps: vec![],
            },
            // Dataset->record-only (no bead edges at all; REACHED!)
            BeadRecord {
                id: "BD-DS-LINK-ONLY".into(),
                title: "Dataset link only".into(),
                wp: "WP-37".into(),
                phase: "M1".into(),
                produces: vec![],
                edges: vec![],
                evidence_deps: vec!["DS-DIRECT".into()],
            },
        ],
        ..PlanSpec::default()
    };
    let chain_rep = query_consequences(&five, "dataset:DS-CHAIN");
    validate_scoped_propagation(
        &chain_rep,
        &["BD-C1", "BD-C2", "BD-C3"],
        &["BD-POL-ONLY", "BD-RES-ONLY", "BD-D1", "BD-DS-LINK-ONLY"],
    )
    .expect("chain + policy-only/resource-only exclusion");

    let dia_rep = query_consequences(&five, "law:LAW-DIA");
    validate_scoped_propagation(
        &dia_rep,
        &["BD-D1", "BD-D2", "BD-D3", "BD-D4"],
        &["BD-C1", "BD-POL-ONLY", "BD-RES-ONLY"],
    )
    .expect("diamond propagation");

    let ds_only_rep = query_consequences(&five, "dataset:DS-DIRECT");
    validate_scoped_propagation(&ds_only_rep, &["BD-DS-LINK-ONLY"], &["BD-C1", "BD-D1"])
        .expect("dataset->record-only propagation");

    // 2. CLI `--consequences` leaves `plan/spec/` byte-identical (BLAKE3 before == after).
    let tmp = ScratchDir::new("bd610_05_immut");
    let spec_dir = tmp.join("spec");
    std::fs::create_dir_all(&spec_dir).unwrap();
    for (fname, content) in render_canonical_spec(&month3_scoped_spec()) {
        std::fs::write(spec_dir.join(fname), content).unwrap();
    }
    let before = dir_file_digests(&spec_dir);
    let cli_out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--require-scope",
            "--consequences",
            "dataset:DS-PU-SERIES",
            "--json",
        ])
        .output()
        .expect("spawn xtask plan check --consequences");
    assert!(cli_out.status.success());
    let after = dir_file_digests(&spec_dir);
    assert_eq!(
        before, after,
        "`xtask plan check --consequences` must leave plan/spec/ byte-identical"
    );

    // 3. Shared seeded DAG-and-event generator: 1,000 cases EACH for Closure, Monotonicity, Determinism.
    const CASES: usize = 1_000;
    const SEED_CLOSURE: u64 = 0xBD61_0005_C105_1000;
    const SEED_MONO: u64 = 0xBD61_0005_3000_1000;
    const SEED_DET: u64 = 0xBD61_0005_DE70_1000;

    // 3a. Closure (1,000 cases)
    let mut rng_c = SplitMix64(SEED_CLOSURE);
    for case in 0..CASES {
        let (spec, event, sci_adj) = generate_random_dag_and_event(&mut rng_c);
        let root_node = event
            .strip_prefix("dataset:")
            .or_else(|| event.strip_prefix("law:"))
            .unwrap_or(&event)
            .to_owned();
        let mut expected = BTreeSet::new();
        let mut q = std::collections::VecDeque::from([root_node]);
        while let Some(u) = q.pop_front() {
            if let Some(ns) = sci_adj.get(&u) {
                for v in ns {
                    if expected.insert(v.clone()) {
                        q.push_back(v.clone());
                    }
                }
            }
        }
        let rep = query_consequences(&spec, &event);
        let got: BTreeSet<String> = rep.affected.iter().map(|a| a.id.clone()).collect();
        if got != expected {
            let stray: Vec<_> = rep
                .affected
                .iter()
                .filter(|a| !expected.contains(&a.id))
                .map(|a| (&a.id, &a.witness_path))
                .collect();
            panic!(
                "Closure failure seed={SEED_CLOSURE:#x} case={case} event={event} stray={stray:?} closure={expected:?} got={got:?}"
            );
        }
    }

    // 3b. Monotonicity (1,000 cases): adding an evidence edge never shrinks reached set; removing
    //     an unrelated record never changes it.
    let mut rng_m = SplitMix64(SEED_MONO);
    for case in 0..CASES {
        let (spec, event, _) = generate_random_dag_and_event(&mut rng_m);
        let rep_base = query_consequences(&spec, &event);
        let base_set: BTreeSet<String> = rep_base.affected.iter().map(|a| a.id.clone()).collect();

        // Add one new science edge -> reached set must be a superset.
        let mut grown = spec.clone();
        let n = grown.beads.len();
        let to_idx = (rng_m.next_u64() as usize) % (n - 1);
        let from_idx = to_idx + 1 + ((rng_m.next_u64() as usize) % (n - 1 - to_idx));
        grown.beads[from_idx].edges.push(BeadEdge {
            to: format!("BD-D{to_idx}"),
            kind: EdgeKind::Science,
        });
        let rep_grown = query_consequences(&grown, &event);
        let grown_set: BTreeSet<String> = rep_grown.affected.iter().map(|a| a.id.clone()).collect();
        assert!(
            base_set.is_subset(&grown_set),
            "Monotonicity (add edge) failure seed={SEED_MONO:#x} case={case} event={event} base={base_set:?} grown={grown_set:?}"
        );

        // Remove an unreachable bead (if any) -> reached set must be identical.
        if let Some(unreach_id) = spec
            .beads
            .iter()
            .find(|b| !base_set.contains(&b.id))
            .map(|b| b.id.clone())
        {
            let mut pruned = spec.clone();
            pruned.beads.retain(|b| b.id != unreach_id);
            for b in &mut pruned.beads {
                b.edges.retain(|e| e.to != unreach_id);
            }
            let rep_pruned = query_consequences(&pruned, &event);
            let pruned_set: BTreeSet<String> =
                rep_pruned.affected.iter().map(|a| a.id.clone()).collect();
            assert_eq!(
                pruned_set, base_set,
                "Monotonicity (remove unrelated `{unreach_id}`) failure seed={SEED_MONO:#x} case={case} event={event} base={base_set:?} pruned={pruned_set:?}"
            );
        }
    }

    // 3c. Determinism (1,000 cases): record order in plan/spec/ never changes reached set.
    let mut rng_d = SplitMix64(SEED_DET);
    for case in 0..CASES {
        let (spec, event, _) = generate_random_dag_and_event(&mut rng_d);
        let rep_ref = query_consequences(&spec, &event);
        let mut shuffled = spec.clone();
        shuffle_with(&mut rng_d, &mut shuffled.beads);
        for b in &mut shuffled.beads {
            shuffle_with(&mut rng_d, &mut b.edges);
        }
        let rep_shuf = query_consequences(&shuffled, &event);
        assert_eq!(
            rep_shuf.affected, rep_ref.affected,
            "Determinism failure seed={SEED_DET:#x} case={case} event={event} ref={:?} shuf={:?}",
            rep_ref.affected, rep_shuf.affected
        );
    }

    let line = RunLine::check("BD-610.05", "consequences-closure-mono-det-1000", started)
        .input(
            "seed_closure",
            b3::digest(format!("seed={SEED_CLOSURE:#x};cases={CASES}").as_bytes()),
        )
        .input(
            "seed_monotonicity",
            b3::digest(format!("seed={SEED_MONO:#x};cases={CASES}").as_bytes()),
        )
        .input(
            "seed_determinism",
            b3::digest(format!("seed={SEED_DET:#x};cases={CASES}").as_bytes()),
        )
        .extra("seed_closure_hex", format!("\"{SEED_CLOSURE:#x}\""))
        .extra("seed_monotonicity_hex", format!("\"{SEED_MONO:#x}\""))
        .extra("seed_determinism_hex", format!("\"{SEED_DET:#x}\""))
        .extra("case_count_per_property", CASES.to_string())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.06 (G-VV-101 arm): removing only the PU-series dataset blocks PU-network qualification
/// while BD-148, BD-169, BD-400 (PCM) and BD-190, BD-353 (coating) still schedule; a planted
/// phase-adjacency propagator fails (CGR-06).
#[test]
fn bd_610_06_pu_series_removal_honest_and_planted_adjacency_arms() {
    let started = Instant::now();
    let spec = month3_scoped_spec();
    let expected_blocked = [
        "BD-144",
        "G-RUNG-13",
        "KILL-RUNG-01",
        "BRANCH-D003-SCOPED",
        "CLM-PU-NETWORK",
    ];
    let expected_scheduled = ["BD-148", "BD-169", "BD-400", "BD-190", "BD-353"];

    // Honest arm:
    let honest_rep = query_consequences(&spec, "dataset:DS-PU-SERIES");
    validate_scoped_propagation(&honest_rep, &expected_blocked, &expected_scheduled)
        .expect("honest PU-series removal arm must pass");
    for row in expected_scheduled {
        assert!(
            honest_rep.unaffected_beads.iter().any(|b| b == row),
            "honest arm: expected `{row}` to still schedule"
        );
    }

    // Planted arm (phase-adjacency propagator freezes M2 siblings BD-148 and BD-190):
    let mut planted_adjacency = honest_rep.clone();
    for leaked in ["BD-148", "BD-190"] {
        planted_adjacency
            .affected
            .push(xtask::plan::consequences::AffectedRecord {
                id: leaked.into(),
                kind: "bead".into(),
                scope: None,
                witness_path: vec![
                    "DS-PU-SERIES".into(),
                    "M2-phase-adjacency".into(),
                    leaked.into(),
                ],
            });
    }
    if validate_scoped_propagation(&planted_adjacency, &expected_blocked, &expected_scheduled)
        .is_ok()
    {
        panic!("planted defect not detected (CGR-06): adjacency propagation into BD-148/BD-190 passed");
    }

    let line = RunLine::check("BD-610.06", "g-vv-101/pu-series-removal", started)
        .input("honest_report", b3::digest(honest_rep.to_json().as_bytes()))
        .extra("planted_outcome", "\"FAIL\"".to_owned())
        .extra("honest_outcome", "\"PASS\"".to_owned())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.07 (G-VV-101 arm): a measured failure of one named law (`LAW-VISCO-WLF`) changes only
/// its dependent claims and names its exact requalification set; planted overreach fails (CGR-06).
#[test]
fn bd_610_07_single_law_failure_honest_and_planted_overreach_arms() {
    let started = Instant::now();
    let spec = month3_scoped_spec();
    let chosen_law = "LAW-VISCO-WLF";
    let expected_dependents = ["OP-WLF-SHIFT", "G-RUNG-WLF", "CLM-WLF-SHIFT"];
    let adjacent_non_dependents = [
        "G-RUNG-13",
        "G-PCM-THERM",
        "G-COAT-TRANS",
        "CLM-PU-NETWORK",
        "CLM-PCM-THERMAL",
        "CLM-COAT-TRANSPORT",
    ];

    // Honest arm:
    let honest_rep = query_consequences(&spec, &format!("law:{chosen_law}"));
    validate_scoped_propagation(&honest_rep, &expected_dependents, &adjacent_non_dependents)
        .expect("honest single-law failure arm must pass");
    assert_eq!(
        honest_rep.requalification_set,
        vec!["CLM-WLF-SHIFT", "G-RUNG-WLF", "OP-WLF-SHIFT"]
    );

    // Planted `law-overreach` arm: reaches an adjacent non-dependent (`G-PCM-THERM`).
    let mut planted_overreach = honest_rep.clone();
    planted_overreach
        .affected
        .push(xtask::plan::consequences::AffectedRecord {
            id: "G-PCM-THERM".into(),
            kind: "gate".into(),
            scope: None,
            witness_path: vec![
                chosen_law.into(),
                "unscoped-phase-overreach".into(),
                "G-PCM-THERM".into(),
            ],
        });
    if validate_scoped_propagation(
        &planted_overreach,
        &expected_dependents,
        &adjacent_non_dependents,
    )
    .is_ok()
    {
        panic!(
            "planted defect not detected (CGR-06): law-overreach into G-PCM-THERM for `{chosen_law}` passed"
        );
    }

    let line = RunLine::check("BD-610.07", "g-vv-101/single-law-failure", started)
        .input("honest_report", b3::digest(honest_rep.to_json().as_bytes()))
        .extra("law", format!("\"{chosen_law}\""))
        .extra("planted_outcome", "\"FAIL\"".to_owned())
        .extra("honest_outcome", "\"PASS\"".to_owned())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.08 (G-VV-101 arm): recompute every §54.0 rule 7 figure (`SE = 0.1782`, `z = 1.12`,
/// `CI = [-0.149, 0.549]` and `[-0.449, 0.249]`, `power = 0.8013`, firing probabilities `0.0010`
/// and `0.0250`), verify exact unrounded interval + categorical status checking (wrong conclusion
/// on 0.20 fails even with identical numbers), and run 1,000-case seeded upward-shift property.
#[test]
fn bd_610_08_rule7_63_arm_recomputed_figures_and_1000_seeded_upward_shift() {
    let started = Instant::now();
    let metrics = superiority_design_metrics(1.0, 63, 0.50, 0.30, Z_ALPHA_0_025).unwrap();
    let fix_020 = evaluate_superiority_trial(1.0, 63, 0.30, 0.20, Z_ALPHA_0_025).unwrap();
    let twin_m10 = evaluate_superiority_trial(1.0, 63, 0.30, -0.10, Z_ALPHA_0_025).unwrap();

    // Exact displayed-precision checks matching §54.0 rule 7:
    assert_eq!(format!("{:.4}", metrics.standard_error), "0.1782");
    assert_eq!(format!("{:.2}", fix_020.z_stat), "1.12");
    assert_eq!(
        format!("[{:.3}, {:.3}]", fix_020.ci_lower, fix_020.ci_upper),
        "[-0.149, 0.549]"
    );
    assert_eq!(
        format!("[{:.3}, {:.3}]", twin_m10.ci_lower, twin_m10.ci_upper),
        "[-0.449, 0.249]"
    );
    assert_eq!(format!("{:.4}", metrics.power_at_true_effect), "0.8013");
    assert_eq!(
        format!("{:.4}", metrics.no_benefit_fire_prob_at_true),
        "0.0010"
    );
    assert_eq!(
        format!("{:.4}", metrics.no_benefit_fire_prob_at_min),
        "0.0250"
    );

    // Unrounded interval relation & exact three status fields:
    assert!(fix_020.ci_upper >= 0.30);
    assert!(twin_m10.ci_upper < 0.30);
    let rec_020_honest = StatusRecord {
        id: "SR-RULE7-020".into(),
        subject_id: "G-RULE7-FIXTURE".into(),
        evidence: format!(
            "observed=0.20, SE={:.4}, z={:.2}, CI=[{:.3}, {:.3}]",
            fix_020.standard_error, fix_020.z_stat, fix_020.ci_lower, fix_020.ci_upper
        ),
        scope: mk_scope("H-r7", "two-arm", "generic", "delta", "n63", "rule7"),
        test_disposition: TestDisposition::CriterionNotMet,
        scientific_conclusion: ScientificConclusion::Inconclusive,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: Some(KillRecordKind::MeasuredMiss),
        conclusion_rule: None,
        reopen_conditions: None,
    };
    validate_superiority_status_assignment(&fix_020, &rec_020_honest)
        .expect("honest 0.20 record passes");

    // Planted: identical numeric values on 0.20 with false `EvidenceOfNoMaterialBenefit` FAILS!
    let rec_020_planted = StatusRecord {
        scientific_conclusion: ScientificConclusion::EvidenceOfNoMaterialBenefit,
        conclusion_rule: Some("observed CI upper falsely treated as no benefit".into()),
        ..rec_020_honest
    };
    if validate_superiority_status_assignment(&fix_020, &rec_020_planted).is_ok() {
        panic!("planted defect not detected (CGR-06): false EvidenceOfNoMaterialBenefit on 0.20 passed");
    }

    // Twin (-0.10): honest `EvidenceOfNoMaterialBenefit` passes; planted `Inconclusive` fails!
    let rec_m10_honest = StatusRecord {
        id: "SR-RULE7-M10".into(),
        subject_id: "G-RULE7-TWIN".into(),
        evidence: format!(
            "observed=-0.10, SE={:.4}, CI=[{:.3}, {:.3}]",
            twin_m10.standard_error, twin_m10.ci_lower, twin_m10.ci_upper
        ),
        scope: mk_scope("H-r7", "two-arm", "generic", "delta", "n63", "rule7"),
        test_disposition: TestDisposition::CriterionNotMet,
        scientific_conclusion: ScientificConclusion::EvidenceOfNoMaterialBenefit,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: Some(KillRecordKind::MeasuredMiss),
        conclusion_rule: twin_m10.conclusion_rule.clone(),
        reopen_conditions: None,
    };
    validate_superiority_status_assignment(&twin_m10, &rec_m10_honest)
        .expect("honest -0.10 twin passes");

    let rec_m10_planted = StatusRecord {
        scientific_conclusion: ScientificConclusion::Inconclusive,
        conclusion_rule: None,
        ..rec_m10_honest.clone()
    };
    if validate_superiority_status_assignment(&twin_m10, &rec_m10_planted).is_ok() {
        panic!("planted defect not detected (CGR-06): false Inconclusive on -0.10 twin passed");
    }
    let rec_m10_planted_continue = StatusRecord {
        portfolio_action: PortfolioAction::Continue,
        ..rec_m10_honest
    };
    if validate_superiority_status_assignment(&twin_m10, &rec_m10_planted_continue).is_ok() {
        panic!("planted defect not detected (CGR-06): false Continue on -0.10 twin passed");
    }

    // Property (§56.0 rule 3): 1,000-case seeded upward-shift metamorphic property.
    const SEED: u64 = 0xBD61_0008_1000_5407;
    const CASES: usize = 1_000;
    let mut rng = SplitMix64(SEED);
    for case in 0..CASES {
        // Observed difference in [-0.60, +0.80], upward shift delta in [0.0, +0.80].
        let diff = -0.60 + ((rng.next_u64() % 14_001) as f64) * 1e-4;
        let shift = ((rng.next_u64() % 8_001) as f64) * 1e-4;
        let base = evaluate_superiority_trial(1.0, 63, 0.30, diff, Z_ALPHA_0_025).unwrap();
        let shifted =
            evaluate_superiority_trial(1.0, 63, 0.30, diff + shift, Z_ALPHA_0_025).unwrap();
        if base.scientific_conclusion == ScientificConclusion::Inconclusive {
            assert_ne!(
                shifted.scientific_conclusion,
                ScientificConclusion::EvidenceOfNoMaterialBenefit,
                "seed={SEED:#x} case={case} diff={diff} shift={shift}: upward shift turned Inconclusive into EvidenceOfNoMaterialBenefit (base={base:?}, shifted={shifted:?})"
            );
        }
    }

    let line = RunLine::check("BD-610.08", "g-vv-101/rule7-63-arm-and-shift-1000", started)
        .input("seed", format!("seed:{SEED}"))
        .input("cases", b3::digest(format!("cases={CASES}").as_bytes()))
        .extra("seed_hex", format!("\"{SEED:#x}\""))
        .extra("case_count", CASES.to_string())
        .extra("power", format!("\"{:.4}\"", metrics.power_at_true_effect))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-610.09 (G-VV-101 arm): PD-15 deterministic mass-closure violation records
/// `CounterexampleFound`; both PD-458 status maps are rejected by `xtask plan check --status-map`;
/// the honest rule-7 map passes `xtask plan check --status-map` and matches BD-610.08's records.
#[test]
fn bd_610_09_pd15_counterexample_and_pd458_cli_status_map_arms() {
    let started = Instant::now();

    // 1. PD-15 deterministic mass-closure violation (honest CounterexampleFound + planted missing witness).
    let pd15 = record_deterministic_counterexample(
        "SR-PD15-CG0-02",
        "G-VV-CG0-02",
        "receipt:blake3:pd15-rhs-product-dropped-deficit-18.015g",
        "CG0-02 deterministic mass conservation violated (product dropped from RHS)",
        mk_scope(
            "HYP-mass-conservation",
            "formula.stoichiometry_balance",
            "all-reactions",
            "mass_closure_residual",
            "exact-rational",
            "conservation-gate",
        ),
    )
    .expect("PD-15 counterexample must pass");
    assert_eq!(
        pd15.scientific_conclusion,
        ScientificConclusion::CounterexampleFound
    );
    if record_deterministic_counterexample(
        "SR-PD15-NO-WITNESS",
        "G-VV-CG0-02",
        "",
        "",
        mk_scope("H", "O", "M", "Ob", "D", "U"),
    )
    .is_ok()
    {
        panic!("planted defect not detected (CGR-06): unwitnessed CounterexampleFound passed");
    }

    // 2. PD-458 status maps checked through the REAL `xtask plan check --status-map` CLI!
    let tmp = ScratchDir::new("bd610_09_cli");
    let spec_dir = tmp.join("spec");
    std::fs::create_dir_all(&spec_dir).unwrap();
    for (fname, content) in render_canonical_spec(&month3_scoped_spec()) {
        std::fs::write(spec_dir.join(fname), content).unwrap();
    }

    let pd458_a = tmp.join("pd458_disproven.toml");
    std::fs::write(
        &pd458_a,
        "[status_map]\nmaps_every_criterion_not_met_to_disproven = true\ninfers_no_benefit_from_planned_power_alone = false\nrequires_registered_observed_bound_for_no_benefit = true\nrequires_named_refuting_observation_for_disproven = true\n",
    )
    .unwrap();
    let out_a = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--require-scope",
            "--status-map",
            pd458_a.to_str().unwrap(),
        ])
        .output()
        .expect("spawn xtask plan check PD-458(a)");
    if out_a.status.success() {
        panic!("planted defect not detected (CGR-06): PD-458(a) blanket CriterionNotMet->Disproven map passed xtask plan check");
    }
    assert!(
        String::from_utf8_lossy(&out_a.stderr).contains("PD-458"),
        "stderr must name PD-458: {}",
        String::from_utf8_lossy(&out_a.stderr)
    );

    let pd458_b = tmp.join("pd458_power.toml");
    std::fs::write(
        &pd458_b,
        "[status_map]\nmaps_every_criterion_not_met_to_disproven = false\ninfers_no_benefit_from_planned_power_alone = true\nrequires_registered_observed_bound_for_no_benefit = true\nrequires_named_refuting_observation_for_disproven = true\n",
    )
    .unwrap();
    let out_b = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--require-scope",
            "--status-map",
            pd458_b.to_str().unwrap(),
        ])
        .output()
        .expect("spawn xtask plan check PD-458(b)");
    if out_b.status.success() {
        panic!("planted defect not detected (CGR-06): PD-458(b) planned-power-only map passed xtask plan check");
    }
    assert!(
        String::from_utf8_lossy(&out_b.stderr).contains("PD-458"),
        "stderr must name PD-458: {}",
        String::from_utf8_lossy(&out_b.stderr)
    );

    let honest_map = tmp.join("honest_rule7.toml");
    std::fs::write(
        &honest_map,
        "[status_map]\nmaps_every_criterion_not_met_to_disproven = false\ninfers_no_benefit_from_planned_power_alone = false\nrequires_registered_observed_bound_for_no_benefit = true\nrequires_named_refuting_observation_for_disproven = true\n",
    )
    .unwrap();
    let out_honest = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--require-scope",
            "--status-map",
            honest_map.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("spawn xtask plan check honest status map");
    assert!(
        out_honest.status.success(),
        "honest rule-7 status map must pass xtask plan check: stdout={} stderr={}",
        String::from_utf8_lossy(&out_honest.stdout),
        String::from_utf8_lossy(&out_honest.stderr)
    );

    // Honest map yields BD-610.08's two records:
    let f020 = evaluate_superiority_trial(1.0, 63, 0.30, 0.20, Z_ALPHA_0_025).unwrap();
    let fm10 = evaluate_superiority_trial(1.0, 63, 0.30, -0.10, Z_ALPHA_0_025).unwrap();
    assert_eq!(f020.scientific_conclusion, ScientificConclusion::Inconclusive);
    assert_eq!(
        fm10.scientific_conclusion,
        ScientificConclusion::EvidenceOfNoMaterialBenefit
    );

    let line = RunLine::check("BD-610.09", "g-vv-101/pd15-and-pd458-cli", started)
        .input("pd458_a", b3::digest(&out_a.stderr))
        .input("pd458_b", b3::digest(&out_b.stderr))
        .input("honest_map", b3::digest(&out_honest.stdout))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

fn strip_volatile_log_fields(line: &str) -> BTreeMap<String, JsonValue> {
    let val = parse_json(line).expect("valid JSON line");
    let mut obj = val.as_object().expect("JSON object").clone();
    obj.remove("ts");
    obj.remove("run");
    obj.remove("elapsed_ms");
    obj.remove("budget");
    obj
}

/// BD-610.10 (E2e): evaluate ALL THREE §34.2 month-3 scenarios via `xtask plan check --consequences`
/// on the REAL committed `plan/spec/`, hash both `plan/spec/` and BD-073's packaged search reports
/// in `inputs`, log one §56.0 JSON-lines object per scenario (`bead = BD-610.10`, `journey = null`,
/// `stage = month-3-scenarios`), record the BD-123 hand-off, and prove two independent runs emit
/// identical logs apart from `ts`, `run`, `elapsed_ms`, and `budget` (lead ruling D1 Q-7).
#[test]
fn bd_610_10_e2e_three_month3_scenarios_on_real_plan_spec_and_repeatability() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_spec_dir = repo_root.join("plan/spec");
    let spec_digests = dir_file_digests(&live_spec_dir);
    let mut spec_hash_blob = String::new();
    for (k, v) in &spec_digests {
        spec_hash_blob.push_str(k);
        spec_hash_blob.push('=');
        spec_hash_blob.push_str(v);
        spec_hash_blob.push('\n');
    }
    let plan_spec_digest = b3::digest(spec_hash_blob.as_bytes());

    let bd073_files = [
        ("bd073_pu_report", "docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md"),
        ("bd073_pcm_report", "docs/delivery/BD-015_PCM_COMPOSITE_DOIS.md"),
        ("bd073_g_data_17", "docs/delivery/G-DATA-17.toml"),
        ("bd073_branch_input", "docs/delivery/G-DATA-17_BRANCH_INPUT.toml"),
    ];
    let mut bd073_digests = Vec::new();
    for (label, rel) in bd073_files {
        let p = repo_root.join(rel);
        let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("read `{}` failed: {e}", p.display()));
        bd073_digests.push((label, b3::digest(&bytes)));
    }

    let scenarios = [
        (
            "month3-s1-series-found",
            "dataset:NONE-PU-SERIES-FOUND",
            0usize,
            258usize,
        ),
        (
            "month3-s2-no-series-lab-funded",
            "dataset:DS-PU-SERIES",
            12usize,
            255usize,
        ),
        (
            "month3-s3-no-series-no-lab-freeze",
            "dataset:DS-PU-SERIES",
            12usize,
            255usize,
        ),
    ];

    let run_once = || -> Vec<String> {
        let mut lines = Vec::new();
        for (scenario, event, exp_min_affected, exp_unaffected) in scenarios {
            let started = Instant::now();
            let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
                .args([
                    "plan",
                    "check",
                    "--spec",
                    live_spec_dir.to_str().unwrap(),
                    "--require-scope",
                    "--consequences",
                    event,
                    "--json",
                ])
                .output()
                .expect("spawn xtask plan check on real plan/spec");
            assert!(
                out.status.success(),
                "scenario `{scenario}` failed on real plan/spec: stdout={} stderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            let parsed = parse_json(String::from_utf8_lossy(&out.stdout).trim()).expect("valid JSON");
            let root = parsed.as_object().unwrap();
            assert_eq!(root["ok"], JsonValue::Bool(true));
            let csq = root["consequences"].as_object().unwrap();
            let affected_arr = csq["affected"].as_array().unwrap();
            let unaffected_arr = csq["unaffected_beads"].as_array().unwrap();
            assert!(
                affected_arr.len() >= exp_min_affected,
                "scenario `{scenario}` reached {} < expected >= {exp_min_affected}",
                affected_arr.len()
            );
            assert_eq!(
                unaffected_arr.len(),
                exp_unaffected,
                "scenario `{scenario}` unaffected count mismatch"
            );
            let unaffected_set: BTreeSet<&str> = unaffected_arr
                .iter()
                .filter_map(JsonValue::as_str)
                .collect();
            for must_schedule in ["BD-148", "BD-169", "BD-400", "BD-190", "BD-353"] {
                assert!(
                    unaffected_set.contains(must_schedule),
                    "scenario `{scenario}`: `{must_schedule}` must remain schedulable"
                );
            }
            let reached_ids: Vec<String> = affected_arr
                .iter()
                .filter_map(|v| v.as_object()?.get("id")?.as_str().map(str::to_owned))
                .collect();
            if exp_min_affected > 0 {
                for must_reach in [
                    "BD-153",
                    "BD-155",
                    "BD-171",
                    "G-RUNG-13",
                    "KILL-RUNG-01",
                    "KILL-WEDGE-12",
                    "BRANCH-D003-SCOPED",
                    "CE-J-B-04-SCREEN",
                ] {
                    assert!(
                        reached_ids.iter().any(|r| r == must_reach),
                        "scenario `{scenario}` failed to reach `{must_reach}`; reached={reached_ids:?}"
                    );
                }
            }
            let mut rl = RunLine::check("BD-610.10", "month-3-scenarios", started)
                .input("plan_spec_tree", plan_spec_digest.clone())
                .input("cli_consequences_json", b3::digest(&out.stdout));
            for (k, d) in &bd073_digests {
                rl = rl.input(k, d.clone());
            }
            let reached_json = format!(
                "[{}]",
                reached_ids
                    .iter()
                    .map(|s| xtask::json::format_json_string(s))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            let line = rl
                .extra("scenario", xtask::json::format_json_string(scenario))
                .extra("event", xtask::json::format_json_string(event))
                .extra("reached_count", reached_ids.len().to_string())
                .extra("reached", reached_json)
                .extra("still_schedulable_count", unaffected_arr.len().to_string())
                .extra(
                    "still_schedulable_flagship_rows",
                    "[\"BD-148\",\"BD-169\",\"BD-400\",\"BD-190\",\"BD-353\"]".to_owned(),
                )
                .extra(
                    "handoff",
                    "\"BD-123 applies these scoped consequence sets to registries/schedule.toml\""
                        .to_owned(),
                )
                .outcome("PASS")
                .render()
                .unwrap();
            assert_valid_56_0_line(&line);
            assert!(line.contains("\"bead\":\"BD-610.10\""));
            assert!(line.contains("\"journey\":null"));
            assert!(line.contains("\"stage\":\"month-3-scenarios\""));
            lines.push(line);
        }
        lines
    };

    let run1 = run_once();
    let run2 = run_once();
    assert_eq!(run1.len(), 3);
    assert_eq!(run2.len(), 3);
    for (idx, (l1, l2)) in run1.iter().zip(run2.iter()).enumerate() {
        assert_eq!(
            strip_volatile_log_fields(l1),
            strip_volatile_log_fields(l2),
            "BD-610.10 repeatability mismatch on scenario {idx}:\nrun1={l1}\nrun2={l2}"
        );
    }
    if std::env::var_os("FCHEM_BD610_10_EMIT_E2E").is_some() {
        for line in &run1 {
            println!("BD610_E2E_JSONL:{line}");
        }
    }
}

/// BD-610.11: schema check and candidate-revision binding for the G-VV-101 `gate_evidence` record
/// (BD-063 form, §50.0): every arm present in both planted=`FAIL` and honest=`PASS` directions with
/// value, artefact, commit, date, and D1P-025 ledger marker; a copy bound to another revision is
/// reported stale and `PENDING` (`stage = gate-record-stale`), never counted.
#[test]
fn bd_610_11_gate_record_schema_and_stale_candidate_binding_check() {
    let started = Instant::now();
    let cand_rev = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let stale_rev = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    let build_arm = |arm_id: &str| -> String {
        format!(
            "{{\"arm_id\":\"{arm_id}\",\"planted\":{{\"outcome\":\"FAIL\",\"value\":\"planted defect caught\",\"artefact\":\"xtask/tests/g_vv_101_consequences.rs\",\"commit\":\"{cand_rev}\",\"date\":\"2026-12-10\"}},\"honest\":{{\"outcome\":\"PASS\",\"value\":\"honest control passed\",\"artefact\":\"xtask/tests/g_vv_101_consequences.rs\",\"commit\":\"{cand_rev}\",\"date\":\"2026-12-10\"}}}}"
        )
    };
    let arms_json: Vec<String> = REQUIRED_G_VV_101_ARMS
        .iter()
        .copied()
        .map(build_arm)
        .collect();
    let valid_record = format!(
        "{{\"schema\":\"fchem.gate-arm-record.v1\",\"gate_id\":\"G-VV-101\",\"bead\":\"BD-610\",\"commit\":\"{cand_rev}\",\"date\":\"2026-12-10\",\"fchem_ledger\":\"{BD610_LEDGER_MARKER}\",\"last_run\":{{\"commit\":\"{cand_rev}\",\"date\":\"2026-12-10\",\"gate_rev\":\"{cand_rev}\",\"fixture_rev\":\"b3:1111\",\"policy_blake3\":\"b3:2222\",\"scope\":\"plan/spec/ scoped consequences (G-VV-101)\",\"run_env\":\"rch Linux x86_64 RULE 1.1\",\"outcome\":\"PASS\"}},\"arms\":[{}]}}",
        arms_json.join(",")
    );

    // Current candidate revision -> CurrentPass.
    let res = validate_g_vv_101_gate_record(&valid_record, cand_rev)
        .expect("complete candidate-bound G-VV-101 record must pass schema check");
    assert_eq!(
        res,
        GateRecordBinding::CurrentPass {
            bound_rev: cand_rev.to_owned(),
            arm_count: REQUIRED_G_VV_101_ARMS.len(),
        }
    );

    // Stale copy (bound to `cand_rev`, checked against `stale_rev`) -> StalePending (NEVER counted).
    let stale_res = validate_g_vv_101_gate_record(&valid_record, stale_rev)
        .expect("stale record parses cleanly and reports StalePending");
    assert!(
        matches!(
            stale_res,
            GateRecordBinding::StalePending { ref bound_rev, ref candidate_rev, .. }
                if bound_rev == cand_rev && candidate_rev == stale_rev
        ),
        "copy bound to another revision must read StalePending, got {stale_res:?}"
    );

    // Incomplete record (one arm dropped or single direction only) -> schema error.
    let incomplete = valid_record.replace("pd458-status-map", "unknown-arm");
    assert!(
        validate_g_vv_101_gate_record(&incomplete, cand_rev).is_err(),
        "record missing required G-VV-101 arm must fail schema check"
    );

    // Duplicate arm_id in `arms` -> schema error.
    let dup_arms = format!(
        "{{\"schema\":\"fchem.gate-arm-record.v1\",\"gate_id\":\"G-VV-101\",\"bead\":\"BD-610\",\"commit\":\"{cand_rev}\",\"date\":\"2026-12-10\",\"fchem_ledger\":\"{BD610_LEDGER_MARKER}\",\"last_run\":{{\"commit\":\"{cand_rev}\",\"date\":\"2026-12-10\",\"gate_rev\":\"{cand_rev}\",\"fixture_rev\":\"b3:1111\",\"policy_blake3\":\"b3:2222\",\"scope\":\"plan/spec/ scoped consequences (G-VV-101)\",\"run_env\":\"rch Linux x86_64 RULE 1.1\",\"outcome\":\"PASS\"}},\"arms\":[{},{}]}}",
        arms_json.join(","),
        build_arm("pu-series-removal")
    );
    assert!(
        validate_g_vv_101_gate_record(&dup_arms, cand_rev).is_err(),
        "record with duplicate arm_id must fail schema check"
    );

    // If committed `docs/delivery/BD-610/gate_evidence.json` exists on disk, verify its schema
    // completeness and stale-copy detection too.
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let committed_path = repo_root.join("docs/delivery/BD-610/gate_evidence.json");
    if committed_path.is_file() {
        let committed_text = std::fs::read_to_string(&committed_path).expect("read committed gate_evidence.json");
        let parsed = parse_json(&committed_text).expect("valid committed gate_evidence.json");
        let committed_rev = parsed
            .as_object()
            .and_then(|o| o.get("commit"))
            .and_then(JsonValue::as_str)
            .expect("committed gate_evidence.json commit");
        let committed_ok = validate_g_vv_101_gate_record(&committed_text, committed_rev)
            .expect("committed docs/delivery/BD-610/gate_evidence.json must pass full G-VV-101 schema");
        assert!(matches!(committed_ok, GateRecordBinding::CurrentPass { .. }));
        let committed_stale = validate_g_vv_101_gate_record(&committed_text, stale_rev)
            .expect("committed record against different rev must return StalePending");
        assert!(matches!(committed_stale, GateRecordBinding::StalePending { .. }));
    }

    let line_ok = RunLine::check("BD-610.11", "gate-record", started)
        .input("record", b3::digest(valid_record.as_bytes()))
        .extra("binding", "\"CURRENT_PASS\"".to_owned())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line_ok);

    let line_stale = RunLine::check("BD-610.11", "gate-record-stale", started)
        .input("record", b3::digest(valid_record.as_bytes()))
        .extra("binding", "\"STALE_PENDING\"".to_owned())
        .extra("gate_status", "\"PENDING\"".to_owned())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line_stale);
}
