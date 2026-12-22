#![forbid(unsafe_code)]
//! BD-601 (`BD-601.01`–`.13`; `G-PORT-102`; §54.16; ADR-116):
//! - `registries/capacity.toml` std-only loader, malformed rejections, bead coverage + child
//!   inheritance, and 64-permutation Fisher-Yates order-independence property (`BD-601.01`)
//! - §54.16 item 2 edge classifier & exact set preservation (`BD-601.02`)
//! - Optimistic/Base/Stress scenario inputs, OPEN-PORT-100 fail-closed default, OPEN-OWN-01
//!   nothing-builds hold, and no-qualified-Linux-runner hold (`BD-601.03`)
//! - RCPSP core: precedence, resource-as-capacity, preemption, exact A/B fixture (10 -> 9 delaying
//!   `d`, `StableStartTimes`, worse-incumbent refusal, >cap exact refusal), and 256-case seeded
//!   capacity/resource/science->resource metamorphic property (`BD-601.04`)
//! - Three-scenario report, base-only feasibility, schedule deficit, OPEN monotonicity, runner
//!   slot reconciliation with BD-075 handoff, lead-time residual comparison, all 5 G-PORT-102
//!   two-directional planted+honest gate arms, and `cargo xtask plan schedule` CLI e2e (`BD-601.05`–`.13`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use xtask::journey::b3;
use xtask::journey::log::validate_log_line;
use xtask::journey::run_log::{RunLine, UNRECORDED_REV};
use xtask::json::{JsonValue, parse_json};
use xtask::plan::capacity::{
    BeadCapacity, BeadOperation, BuildPathState, CANONICAL_EDGE_KINDS, CapacityRegistry,
    OperationKind, OperationReceipt, PhaseDeadline, PreemptionRule, ResourceClass, ScenarioKind,
    build_scenario_inputs, classify_spec_edges, compare_lead_times, reconcile_runner_slots,
};
use xtask::plan::grants::{
    CapturedGrant, GrantFault, GrantLedger, LiveOperation, reconcile_grants,
};
use xtask::plan::parse::load_spec_dir;
use xtask::plan::render::render_canonical_spec;
use xtask::plan::scheduler::{
    EXACT_ENUMERATOR_CAP, ScenarioScheduleReport, SchedOp, SchedulePolicy, SolveOpts, SolverMode,
    generate_schedule_report, solve_schedule, validate_graph_order_feasibility_claim,
    validate_incumbent_not_worsened, validate_lab_delay_consequences, validate_linux_runner_loss,
    validate_owner_ruling_release, validate_reviewer_queue_no_overlap, validate_speedup_claim,
    verify_schedule_feasible,
};
use xtask::plan::spec::{
    BeadEdge, BeadRecord, EdgeKind, GateRecord, HostClassRecord, HostEnforcement, OpenItemRecord,
    PhaseTableRecord, PlanSpec, ResourceUnitRecord,
};
use xtask::plan::status::TestDisposition;

mod ci_support;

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

fn repo_capacity_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("registries/capacity.toml")
}

/// BD-601.01 & BD-601.02: committed `registries/capacity.toml` loads cleanly, all malformed
/// fields are refused, coverage + child inheritance work, 64 seeded Fisher-Yates permutations
/// parse identically, and §54.16 item 2 edge classifications preserve exact registered edges.
#[test]
fn bd_601_01_and_02_capacity_loader_64_permutations_and_edge_classification() {
    let started = Instant::now();
    let reg = CapacityRegistry::load(&repo_capacity_path()).expect("committed capacity.toml loads");
    assert_eq!(reg.resource_classes.len(), 10);
    assert!(!reg.open_port_100_resolved);

    // Child inheritance: `BD-600.01` inherits `BD-600`'s resource class and operations, and
    // sibling children of a parent with a non-prefixed op ID get distinct disambiguated op IDs.
    let child_cap = reg
        .resolve_bead_capacity("BD-600.01")
        .expect("BD-600.01 inherits from BD-600");
    assert_eq!(child_cap.primary_resource, "operator");
    assert!(child_cap.operations[0].id.starts_with("BD-600.01/"));

    let mut non_prefixed = reg.clone();
    non_prefixed
        .bead_capacities
        .iter_mut()
        .find(|b| b.bead_id == "BD-600")
        .unwrap()
        .operations[0]
        .id = "impl".into();
    let c1 = non_prefixed.resolve_bead_capacity("BD-600.01").unwrap();
    let c2 = non_prefixed.resolve_bead_capacity("BD-600.02").unwrap();
    assert_eq!(c1.operations[0].id, "BD-600.01/impl");
    assert_eq!(c2.operations[0].id, "BD-600.02/impl");
    assert_ne!(c1.operations[0].id, c2.operations[0].id);

    // Coverage check passes on covered + inherited beads and fails when a bead lacks a record.
    let mut spec = PlanSpec::default();
    spec.beads.push(BeadRecord {
        id: "BD-600.01".into(),
        title: "Schema".into(),
        wp: "WP-27".into(),
        phase: "M0".into(),
        produces: vec![],
        edges: vec![],
        evidence_deps: vec![],
    });
    reg.check_bead_coverage(&spec).unwrap();
    spec.beads.push(BeadRecord {
        id: "BD-999".into(),
        title: "Uncovered".into(),
        wp: "WP-27".into(),
        phase: "M0".into(),
        produces: vec![],
        edges: vec![],
        evidence_deps: vec![],
    });
    assert_eq!(reg.check_bead_coverage(&spec).unwrap_err(), vec!["BD-999"]);

    // Malformed field rejections: missing demand, inverted duration, unknown resource class,
    // external wait occupying an unreserved resource.
    let base_hdr = "schema_version = 1\nopen_port_100_resolved = false\nopen_own_01_build_path = \"approved-or-cooperative\"\n[[resource_class]]\nid = \"owner\"\nlabel = \"Owner\"\nscarce = true\noptimistic_slots = 1\nbase_slots = 1\nstress_slots = 1\ncalendar_hours_per_week = 5\nhost_capacity_max_slots = 1\n";
    let bad_cases = [
        (
            "missing_demand",
            format!(
                "{base_hdr}[[bead_capacity]]\nbead_id = \"BD-1\"\nprimary_resource = \"owner\"\noperations = [{{ id = \"o1\", kind = \"active_implementation\", demand = {{}}, min_hours = 1, base_hours = 2, max_hours = 3, calendar = \"c\", preemption = \"non_preemptive\", info_value = 1, uncertainty_pct = 0 }}]\n"
            ),
            "non-empty `demand`",
        ),
        (
            "inverted_duration",
            format!(
                "{base_hdr}[[bead_capacity]]\nbead_id = \"BD-1\"\nprimary_resource = \"owner\"\noperations = [{{ id = \"o1\", kind = \"active_implementation\", demand = {{ owner = 1 }}, min_hours = 5, base_hours = 2, max_hours = 3, calendar = \"c\", preemption = \"non_preemptive\", info_value = 1, uncertainty_pct = 0 }}]\n"
            ),
            "inverted duration range",
        ),
        (
            "unknown_resource",
            format!(
                "{base_hdr}[[bead_capacity]]\nbead_id = \"BD-1\"\nprimary_resource = \"unicorn\"\noperations = [{{ id = \"o1\", kind = \"active_implementation\", demand = {{ owner = 1 }}, min_hours = 1, base_hours = 2, max_hours = 3, calendar = \"c\", preemption = \"non_preemptive\", info_value = 1, uncertainty_pct = 0 }}]\n"
            ),
            "unknown `primary_resource`",
        ),
        (
            "external_wait_unreserved",
            format!(
                "{base_hdr}[[bead_capacity]]\nbead_id = \"BD-1\"\nprimary_resource = \"owner\"\noperations = [{{ id = \"o1\", kind = \"external_wait\", demand = {{ owner = 1 }}, min_hours = 1, base_hours = 2, max_hours = 3, calendar = \"c\", preemption = \"non_preemptive\", info_value = 1, uncertainty_pct = 0 }}]\n"
            ),
            "occupies unreserved resource",
        ),
        (
            "inverted_scenario_slots",
            "schema_version = 1\nopen_port_100_resolved = false\nopen_own_01_build_path = \"approved-or-cooperative\"\n[[resource_class]]\nid = \"owner\"\nlabel = \"Owner\"\nscarce = true\noptimistic_slots = 1\nbase_slots = 2\nstress_slots = 3\ncalendar_hours_per_week = 5\nhost_capacity_max_slots = 3\n".to_owned(),
            "inverted scenario slots",
        ),
        (
            "cross_bead_duplicate_op_id",
            format!(
                "{base_hdr}[[bead_capacity]]\nbead_id = \"BD-1\"\nprimary_resource = \"owner\"\noperations = [{{ id = \"shared-op\", kind = \"active_implementation\", demand = {{ owner = 1 }}, min_hours = 1, base_hours = 2, max_hours = 3, calendar = \"c\", preemption = \"non_preemptive\", info_value = 1, uncertainty_pct = 0 }}]\n[[bead_capacity]]\nbead_id = \"BD-2\"\nprimary_resource = \"owner\"\noperations = [{{ id = \"shared-op\", kind = \"active_implementation\", demand = {{ owner = 1 }}, min_hours = 1, base_hours = 2, max_hours = 3, calendar = \"c\", preemption = \"non_preemptive\", info_value = 1, uncertainty_pct = 0 }}]\n"
            ),
            "duplicate operation id",
        ),
    ];
    for (name, toml, needle) in bad_cases {
        let err =
            CapacityRegistry::parse_toml(&toml).expect_err(&format!("case `{name}` must fail"));
        assert!(err.contains(needle), "case `{name}` err=`{err}`");
    }

    // 64-permutation Fisher-Yates order-independence property (BD-601.01 R7).
    const PERM_SEED: u64 = 0xBD60_1001_5EED_0064;
    let mut rng = SplitMix64(PERM_SEED);
    let rc_blocks: Vec<String> = reg
        .resource_classes
        .iter()
        .map(|r| {
            format!(
                "[[resource_class]]\nid = \"{}\"\nlabel = \"{}\"\nscarce = {}\noptimistic_slots = {}\nbase_slots = {}\nstress_slots = {}\ncalendar_hours_per_week = {}\nhost_capacity_max_slots = {}\n",
                r.id,
                r.label,
                r.scarce,
                r.optimistic_slots,
                r.base_slots,
                r.stress_slots,
                r.calendar_hours_per_week,
                r.host_capacity_max_slots
            )
        })
        .collect();
    let mut base_rc_only = reg.clone();
    base_rc_only.phase_deadlines.clear();
    base_rc_only.bead_capacities.clear();
    base_rc_only.receipts.clear();
    for p in 0..64u64 {
        let mut perm = rc_blocks.clone();
        for i in (1..perm.len()).rev() {
            let j = (rng.next_u64() as usize) % (i + 1);
            perm.swap(i, j);
        }
        let doc = format!(
            "schema_version = 1\nopen_port_100_resolved = false\nopen_own_01_build_path = \"approved-or-cooperative\"\nopen_own_02_campaigns_allowed = false\ncalendars_and_observed_controls_present = false\n\n{}",
            perm.join("\n")
        );
        let parsed = CapacityRegistry::parse_toml(&doc)
            .unwrap_or_else(|e| panic!("seed={PERM_SEED} perm={p}: parse failed: {e}"));
        assert_eq!(
            parsed, base_rc_only,
            "seed={PERM_SEED} perm={p}: reordered resource_classes changed parsed registry"
        );
    }

    // BD-601.02: verify every §54.16 item 2 canonical edge classification + exact set preservation.
    let mut edge_spec = PlanSpec::default();
    let mut by_from: BTreeMap<&str, Vec<BeadEdge>> = BTreeMap::new();
    for &(from, to, kind) in CANONICAL_EDGE_KINDS {
        by_from.entry(from).or_default().push(BeadEdge {
            to: to.to_owned(),
            kind,
        });
    }
    for (from, edges) in &by_from {
        edge_spec.beads.push(BeadRecord {
            id: (*from).to_owned(),
            title: "Canonical".into(),
            wp: "WP-37".into(),
            phase: "M1".into(),
            produces: vec![],
            edges: edges.clone(),
            evidence_deps: vec![],
        });
    }
    let classified = classify_spec_edges(&edge_spec).expect("all canonical §54.16 edges pass");
    assert_eq!(classified.len(), CANONICAL_EDGE_KINDS.len());
    let reg_pairs: BTreeSet<(String, String)> = CANONICAL_EDGE_KINDS
        .iter()
        .map(|&(f, t, _)| (f.to_owned(), t.to_owned()))
        .collect();
    let cls_pairs: BTreeSet<(String, String)> = classified
        .iter()
        .map(|e| (e.from.clone(), e.to.clone()))
        .collect();
    assert_eq!(
        cls_pairs, reg_pairs,
        "classified edge set must equal registered set"
    );

    // Planted misclassified edge (`BD-505 -> BD-075` set to `science` instead of `policy`) fails.
    let mut bad_edge_spec = edge_spec;
    bad_edge_spec
        .beads
        .iter_mut()
        .find(|b| b.id == "BD-505")
        .unwrap()
        .edges[0]
        .kind = EdgeKind::Science;
    assert!(classify_spec_edges(&bad_edge_spec).is_err());

    let line = RunLine::check("BD-601.01", "capacity/load-64-perms", started)
        .input(
            "seed_config",
            b3::digest(format!("seed:{PERM_SEED}").as_bytes()),
        )
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-601.04: exact A/B fixture (`a(A,2)->b(B,2)->c(A,5)` + `e(A,3)` + `d(B,3)`), preemption,
/// exact cap refusal, heuristic label, and 256-case seeded RCPSP metamorphic properties.
#[test]
fn bd_601_04_ab_fixture_preemption_and_256_seeded_rcpsp_properties() {
    let started = Instant::now();

    // 1. Exact A/B fixture from §54.16 G-PORT-102.
    let ab_ops = vec![
        SchedOp {
            id: "a".into(),
            bead_id: "BD-A".into(),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 2,
            release_time: 0,
            demand: BTreeMap::from([("A".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 100,
            preds: vec![],
        },
        SchedOp {
            id: "b".into(),
            bead_id: "BD-B".into(),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 2,
            release_time: 0,
            demand: BTreeMap::from([("B".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 90,
            preds: vec!["a".into()],
        },
        SchedOp {
            id: "c".into(),
            bead_id: "BD-C".into(),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 5,
            release_time: 0,
            demand: BTreeMap::from([("A".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 80,
            preds: vec!["b".into()],
        },
        SchedOp {
            id: "e".into(),
            bead_id: "BD-E".into(),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 3,
            release_time: 0,
            demand: BTreeMap::from([("A".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 50,
            preds: vec![],
        },
        SchedOp {
            id: "d".into(),
            bead_id: "BD-D".into(),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 3,
            release_time: 0,
            demand: BTreeMap::from([("B".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 40,
            preds: vec![],
        },
    ];

    let slots_1_1 = BTreeMap::from([("A".into(), 1u32), ("B".into(), 1u32)]);
    let slots_2_1 = BTreeMap::from([("A".into(), 2u32), ("B".into(), 1u32)]);

    let sol_1_1 = solve_schedule(
        &ab_ops,
        &slots_1_1,
        &SolveOpts {
            require_exact: true,
            ..Default::default()
        },
    )
    .expect("A=1,B=1 exact solves");
    assert_eq!(sol_1_1.solver_mode, SolverMode::Exact);
    assert_eq!(sol_1_1.makespan, 10, "A=1,B=1 optimum must be 10");

    // Construct explicit 10-unit feasible schedule with `d` starting at 0 (`a:0..2, d:0..3, e:2..5, b:3..5, c:5..10`).
    let mut prior_10 = sol_1_1.clone();
    prior_10.ops.get_mut("a").unwrap().start = 0;
    prior_10.ops.get_mut("a").unwrap().finish = 2;
    prior_10.ops.get_mut("a").unwrap().intervals = vec![(0, 2)];
    prior_10.ops.get_mut("d").unwrap().start = 0;
    prior_10.ops.get_mut("d").unwrap().finish = 3;
    prior_10.ops.get_mut("d").unwrap().intervals = vec![(0, 3)];
    prior_10.ops.get_mut("e").unwrap().start = 2;
    prior_10.ops.get_mut("e").unwrap().finish = 5;
    prior_10.ops.get_mut("e").unwrap().intervals = vec![(2, 5)];
    prior_10.ops.get_mut("b").unwrap().start = 3;
    prior_10.ops.get_mut("b").unwrap().finish = 5;
    prior_10.ops.get_mut("b").unwrap().intervals = vec![(3, 5)];
    prior_10.ops.get_mut("c").unwrap().start = 5;
    prior_10.ops.get_mut("c").unwrap().finish = 10;
    prior_10.ops.get_mut("c").unwrap().intervals = vec![(5, 10)];
    prior_10.makespan = 10;
    verify_schedule_feasible(&ab_ops, &slots_1_1, &prior_10).unwrap();
    // Raising A from 1 -> 2 keeps the prior 10-unit schedule feasible!
    verify_schedule_feasible(&ab_ops, &slots_2_1, &prior_10).unwrap();

    // Default policy finds the 9-unit optimum (allowing `d` to shift later from 0 to 4).
    let sol_2_1_default = solve_schedule(
        &ab_ops,
        &slots_2_1,
        &SolveOpts {
            require_exact: true,
            policy: Some(SchedulePolicy::Default),
            prior_incumbent: Some(&prior_10),
        },
    )
    .unwrap();
    assert_eq!(sol_2_1_default.makespan, 9);
    assert!(
        sol_2_1_default.ops["d"].start >= 4,
        "9-unit optimum delays `d` past `b` (2..4), got d.start={}",
        sol_2_1_default.ops["d"].start
    );

    // StableStartTimes policy keeps `d.start <= 0`, so makespan stays 10 (never delays `d`!).
    let sol_2_1_stable = solve_schedule(
        &ab_ops,
        &slots_2_1,
        &SolveOpts {
            require_exact: true,
            policy: Some(SchedulePolicy::StableStartTimes),
            prior_incumbent: Some(&prior_10),
        },
    )
    .unwrap();
    assert_eq!(sol_2_1_stable.ops["d"].start, 0);
    assert_eq!(sol_2_1_stable.makespan, 10);

    // Worse incumbent (> 10) is rejected.
    let mut worse = prior_10.clone();
    worse.makespan = 11;
    assert!(validate_incumbent_not_worsened(&prior_10, &worse).is_err());

    // Exact mode refused above `EXACT_ENUMERATOR_CAP`; heuristic mode succeeds and is labelled `Heuristic`.
    let big_ops: Vec<SchedOp> = (0..=(EXACT_ENUMERATOR_CAP))
        .map(|i| SchedOp {
            id: format!("op-{i}"),
            bead_id: format!("BD-{i}"),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 1,
            release_time: 0,
            demand: BTreeMap::from([("A".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 10,
            preds: vec![],
        })
        .collect();
    assert!(
        solve_schedule(
            &big_ops,
            &slots_1_1,
            &SolveOpts {
                require_exact: true,
                ..Default::default()
            }
        )
        .unwrap_err()
        .contains("EXACT_ENUMERATOR_CAP")
    );
    let heur = solve_schedule(&big_ops, &slots_1_1, &SolveOpts::default()).unwrap();
    assert_eq!(heur.solver_mode, SolverMode::Heuristic);
    assert_eq!(heur.makespan, (EXACT_ENUMERATOR_CAP + 1) as u32);
    // Heuristic mode with StableStartTimes preserves feasible prior incumbent when capacity increases.
    let heur_stable = solve_schedule(
        &big_ops,
        &slots_2_1,
        &SolveOpts {
            require_exact: false,
            policy: Some(SchedulePolicy::StableStartTimes),
            prior_incumbent: Some(&heur),
        },
    )
    .unwrap();
    assert_eq!(heur_stable.solver_mode, SolverMode::Heuristic);
    assert!(heur_stable.makespan <= heur.makespan);
    for (id, prev) in &heur.ops {
        assert!(heur_stable.ops[id].start <= prev.start);
    }

    // Preemption rule honoured: preemptive op splits around a higher-priority op released at t=1.
    let preempt_ops = vec![
        SchedOp {
            id: "hi".into(),
            bead_id: "BD-HI".into(),
            phase: "M0".into(),
            kind: OperationKind::AuthorityAction,
            duration: 2,
            release_time: 1,
            demand: BTreeMap::from([("A".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 100,
            preds: vec![],
        },
        SchedOp {
            id: "lo".into(),
            bead_id: "BD-LO".into(),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 3,
            release_time: 0,
            demand: BTreeMap::from([("A".into(), 1)]),
            preemption: PreemptionRule::PreemptiveResume,
            info_value: 10,
            preds: vec![],
        },
    ];
    let p_sol = solve_schedule(&preempt_ops, &slots_1_1, &SolveOpts::default()).unwrap();
    assert_eq!(p_sol.makespan, 5);
    assert_eq!(p_sol.ops["lo"].intervals, vec![(0, 1), (3, 5)]);

    // 2. 256-case seeded RCPSP metamorphic property loop (BD-601.04 R7 & BD-601.02):
    //    (a) increasing capacity never makes a feasible schedule infeasible or worsens exact optimum;
    //    (b) relabelling a `science` edge to `resource` (removing precedence, keeping capacity) never
    //        worsens the exact optimum (adding a resource annotation adds zero precedence!).
    const PROP_SEED: u64 = 0xBD60_1004_2560_CAFE;
    let mut rng = SplitMix64(PROP_SEED);
    for case in 0..256u64 {
        let n = 3 + ((rng.next_u64() % 4) as usize); // 3..=6 ops (fast exact branch-and-bound)
        let cap_a = 1 + ((rng.next_u64() % 2) as u32);
        let cap_b = 1 + ((rng.next_u64() % 2) as u32);
        let slots_base = BTreeMap::from([("A".into(), cap_a), ("B".into(), cap_b)]);
        let slots_plus = BTreeMap::from([("A".into(), cap_a + 1), ("B".into(), cap_b)]);

        let mut ops = Vec::with_capacity(n);
        for i in 0..n {
            let res = if (rng.next_u64() & 1) == 0 { "A" } else { "B" };
            let dur = 1 + ((rng.next_u64() % 4) as u32);
            let mut preds = Vec::new();
            if i > 0 && rng.next_u64().is_multiple_of(3) {
                let p = (rng.next_u64() as usize) % i;
                preds.push(format!("op-{p}"));
            }
            ops.push(SchedOp {
                id: format!("op-{i}"),
                bead_id: format!("BD-{i}"),
                phase: "M0".into(),
                kind: OperationKind::ActiveImplementation,
                duration: dur,
                release_time: 0,
                demand: BTreeMap::from([(res.into(), 1)]),
                preemption: PreemptionRule::NonPreemptive,
                info_value: (rng.next_u64() % 100) as u32,
                preds,
            });
        }
        let s_base = solve_schedule(
            &ops,
            &slots_base,
            &SolveOpts {
                require_exact: true,
                ..Default::default()
            },
        )
        .unwrap_or_else(|e| panic!("seed={PROP_SEED} case={case}: base failed: {e}"));
        let s_plus = solve_schedule(
            &ops,
            &slots_plus,
            &SolveOpts {
                require_exact: true,
                prior_incumbent: Some(&s_base),
                ..Default::default()
            },
        )
        .unwrap_or_else(|e| panic!("seed={PROP_SEED} case={case}: plus-cap failed: {e}"));
        assert!(
            s_plus.makespan <= s_base.makespan,
            "seed={PROP_SEED} case={case}: adding capacity worsened makespan: base={s_base:?} plus={s_plus:?}"
        );

        // Science -> Resource edge relabelling: drop one precedence edge (modelling as capacity only).
        let mut ops_relabeled = ops.clone();
        if let Some(op_with_pred) = ops_relabeled.iter_mut().find(|o| !o.preds.is_empty()) {
            op_with_pred.preds.pop();
        }
        let s_relab = solve_schedule(
            &ops_relabeled,
            &slots_base,
            &SolveOpts {
                require_exact: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            s_relab.makespan <= s_base.makespan,
            "seed={PROP_SEED} case={case}: science->resource relabelling worsened makespan: base={s_base:?} relab={s_relab:?}"
        );
    }

    let line = RunLine::check("BD-601.04", "scheduler/exact-and-256-prop", started)
        .input(
            "seed_config",
            b3::digest(format!("seed:{PROP_SEED}").as_bytes()),
        )
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

fn fixture_spec_and_capacity() -> (PlanSpec, CapacityRegistry) {
    let mut spec = PlanSpec::default();
    spec.host_classes.push(HostClassRecord {
        id: "rch-x86_64-linux".into(),
        isa: "x86_64".into(),
        os: "linux".into(),
        max_gib: 16,
        max_cores: 8,
        max_wall_s: 3600,
        enforcement: HostEnforcement::HardOs,
    });
    spec.resource_units.push(ResourceUnitRecord {
        id: "RU-RUNNER".into(),
        resource: "qualified_linux_runner".into(),
        unit: "slots".into(),
        limit: Some(4),
        source: "BD-070".into(),
    });
    spec.open_items.push(OpenItemRecord {
        id: "OPEN-PORT-100".into(),
        owner: "operator".into(),
        deadline: "M0".into(),
        fail_closed_default: "base takes stress inputs".into(),
        resolution_path: "supply calendars".into(),
        status_id: None,
    });
    spec.gates.push(GateRecord {
        id: "G-WK-01".into(),
        family: "G-WK".into(),
        section: "§50.1".into(),
        phase: "M1".into(),
        owner_crate: "fsim-worker".into(),
        failing_implementation: "worker failure".into(),
        acceptance_region: "pass".into(),
        baseline_acceptance_region: None,
        requalification_history: vec![],
        engineering_completion: vec!["wk-1".into()],
        empirical_test: vec![],
        research_targets: vec![],
        allowed_claim_effects: vec![],
        engineering_claim_effects: vec![],
        fallback: "worker-free M1".into(),
        required_arms: vec!["same-isa".into()],
        cross_isa_arms: vec![],
        status_id: None,
        deferred_owner: None,
        deferred_date: None,
        deferred_acquisition: None,
        honest_arm_live: true,
        claimed_outcome_override: None,
        scope: None,
        evidence_deps: vec![],
        test_disposition: None,
        scientific_conclusion: None,
        portfolio_action: None,
    });
    spec.phase_tables.push(PhaseTableRecord {
        id: "M0".into(),
        months: "0-2".into(),
        exit_gate: "G-WEDGE-00".into(),
        tooling_exit: true,
        acceptance_gates: vec![],
        summary_obligations: vec![],
        phase_obligations: vec![],
    });
    spec.phase_tables.push(PhaseTableRecord {
        id: "M1".into(),
        months: "2-6".into(),
        exit_gate: "G-WEDGE-01".into(),
        tooling_exit: true,
        acceptance_gates: vec![],
        summary_obligations: vec![],
        phase_obligations: vec![],
    });
    spec.beads = vec![
        BeadRecord {
            id: "BD-CORE".into(),
            title: "Core worker-free M0 bead".into(),
            wp: "WP-01".into(),
            phase: "M0".into(),
            produces: vec![],
            edges: vec![],
            evidence_deps: vec![],
        },
        BeadRecord {
            id: "BD-WK".into(),
            title: "Worker M1 bead".into(),
            wp: "WP-02".into(),
            phase: "M1".into(),
            produces: vec![],
            edges: vec![BeadEdge {
                to: "BD-CORE".into(),
                kind: EdgeKind::Science,
            }],
            evidence_deps: vec![],
        },
        BeadRecord {
            id: "BD-LAB".into(),
            title: "Lab M1 bead".into(),
            wp: "WP-03".into(),
            phase: "M1".into(),
            produces: vec![],
            edges: vec![BeadEdge {
                to: "BD-CORE".into(),
                kind: EdgeKind::Science,
            }],
            evidence_deps: vec![],
        },
    ];

    let reg = CapacityRegistry {
        schema_version: 1,
        open_port_100_resolved: false,
        open_own_01_build_path: BuildPathState::ApprovedOrCooperative,
        open_own_02_campaigns_allowed: false,
        calendars_and_observed_controls_present: false,
        resource_classes: vec![
            ResourceClass {
                id: "agent".into(),
                label: "Agent".into(),
                scarce: false,
                optimistic_slots: 4,
                base_slots: 2,
                stress_slots: 1,
                calendar_hours_per_week: 40,
                host_capacity_max_slots: 8,
            },
            ResourceClass {
                id: "owner".into(),
                label: "Owner".into(),
                scarce: true,
                optimistic_slots: 1,
                base_slots: 1,
                stress_slots: 1,
                calendar_hours_per_week: 5,
                host_capacity_max_slots: 1,
            },
            ResourceClass {
                id: "reviewer".into(),
                label: "Reviewer".into(),
                scarce: true,
                optimistic_slots: 2,
                base_slots: 1,
                stress_slots: 1,
                calendar_hours_per_week: 20,
                host_capacity_max_slots: 2,
            },
            ResourceClass {
                id: "lab".into(),
                label: "Lab".into(),
                scarce: true,
                optimistic_slots: 1,
                base_slots: 0,
                stress_slots: 0,
                calendar_hours_per_week: 20,
                host_capacity_max_slots: 1,
            },
            ResourceClass {
                id: "qualified_linux_runner".into(),
                label: "Linux Runner".into(),
                scarce: true,
                optimistic_slots: 2,
                base_slots: 0,
                stress_slots: 0,
                calendar_hours_per_week: 40,
                host_capacity_max_slots: 4,
            },
        ],
        phase_deadlines: vec![
            PhaseDeadline {
                phase: "M0".into(),
                latest_close_hours: 100,
            },
            PhaseDeadline {
                phase: "M1".into(),
                latest_close_hours: 500,
            },
        ],
        bead_capacities: vec![
            BeadCapacity {
                bead_id: "BD-CORE".into(),
                primary_resource: "owner".into(),
                build_dependent: true,
                requires_qualified_linux_runner: false,
                requires_lab: false,
                rework_rate_pct: 10,
                operations: vec![BeadOperation {
                    id: "BD-CORE/impl".into(),
                    kind: OperationKind::ActiveImplementation,
                    demand: BTreeMap::from([("owner".into(), 1)]),
                    reserved_resources: vec![],
                    min_hours: 10,
                    base_hours: 20,
                    max_hours: 40,
                    calendar: "std".into(),
                    preemption: PreemptionRule::NonPreemptive,
                    info_value: 90,
                    uncertainty_pct: 20,
                }],
            },
            BeadCapacity {
                bead_id: "BD-WK".into(),
                primary_resource: "qualified_linux_runner".into(),
                build_dependent: true,
                requires_qualified_linux_runner: true,
                requires_lab: false,
                rework_rate_pct: 10,
                operations: vec![BeadOperation {
                    id: "BD-WK/run".into(),
                    kind: OperationKind::InstrumentOrRunnerOccupancy,
                    demand: BTreeMap::from([("qualified_linux_runner".into(), 1)]),
                    reserved_resources: vec![],
                    min_hours: 10,
                    base_hours: 20,
                    max_hours: 30,
                    calendar: "runner".into(),
                    preemption: PreemptionRule::NonPreemptive,
                    info_value: 80,
                    uncertainty_pct: 20,
                }],
            },
            BeadCapacity {
                bead_id: "BD-LAB".into(),
                primary_resource: "lab".into(),
                build_dependent: false,
                requires_qualified_linux_runner: false,
                requires_lab: true,
                rework_rate_pct: 10,
                operations: vec![BeadOperation {
                    id: "BD-LAB/test".into(),
                    kind: OperationKind::InstrumentOrRunnerOccupancy,
                    demand: BTreeMap::from([("lab".into(), 1)]),
                    reserved_resources: vec![],
                    min_hours: 20,
                    base_hours: 30,
                    max_hours: 40,
                    calendar: "lab".into(),
                    preemption: PreemptionRule::NonPreemptive,
                    info_value: 70,
                    uncertainty_pct: 30,
                }],
            },
        ],
        receipts: vec![
            OperationReceipt {
                bead_id: "BD-CORE".into(),
                op_id: "BD-CORE/impl".into(),
                predicted_hours: 20,
                observed_hours: 24,
                rework_cycles: 1,
            },
            OperationReceipt {
                bead_id: "BD-WK".into(),
                op_id: "BD-WK/run".into(),
                predicted_hours: 20,
                observed_hours: 18,
                rework_cycles: 0,
            },
        ],
    };
    (spec, reg)
}

/// BD-601.03, .05, .06, .07, .08, .09, .10, .11, .12, .13:
/// Scenarios, OPEN-PORT-100 fail-closed, OPEN-OWN-01 build-path hold, runner-slot reconciliation,
/// lead-time residuals, all 5 G-PORT-102 two-directional planted/honest arms, and CLI e2e.
#[test]
fn bd_601_03_to_13_scenarios_reconciliation_five_g_port_102_arms_and_cli_e2e() {
    let started = Instant::now();
    let (spec, mut reg) = fixture_spec_and_capacity();

    // BD-601.03: while OPEN-PORT-100 is open, base takes stress inputs fail-closed.
    let base_in = build_scenario_inputs(&reg, ScenarioKind::Base, 0, false);
    let stress_in = build_scenario_inputs(&reg, ScenarioKind::Stress, 0, false);
    assert!(base_in.open_port_100_fail_closed);
    assert_eq!(base_in.effective_source, ScenarioKind::Stress);
    assert_eq!(base_in.slots, stress_in.slots);
    assert!(!base_in.linux_runner_available);

    // OPEN-OWN-01 "nothing-builds" holds every build-dependent bead and reports M0 blocked, never a date.
    let mut no_build_reg = reg.clone();
    no_build_reg.open_own_01_build_path = BuildPathState::NothingBuilds;
    let nb_rep = generate_schedule_report(
        &spec,
        &no_build_reg,
        0,
        false,
        false,
        SchedulePolicy::Default,
    )
    .unwrap();
    assert!(!nb_rep.base_feasible);
    let m0_nb = nb_rep
        .base
        .phase_exits
        .iter()
        .find(|p| p.phase == "M0")
        .unwrap();
    assert!(m0_nb.earliest_exit_hours.is_none());
    assert!(
        m0_nb
            .blocked_reason
            .as_deref()
            .unwrap_or("")
            .contains("blocked on build path")
    );

    // BD-601.05: OPEN monotonicity — moving OPEN-PORT-100 from resolved (deadline) to
    // fail-closed default NEVER makes a scheduled exit earlier.
    let mut resolved_reg = reg.clone();
    resolved_reg.open_port_100_resolved = true;
    let rep_resolved = generate_schedule_report(
        &spec,
        &resolved_reg,
        0,
        false,
        false,
        SchedulePolicy::Default,
    )
    .unwrap();
    let rep_default =
        generate_schedule_report(&spec, &reg, 0, false, false, SchedulePolicy::Default).unwrap();
    assert!(
        rep_default.base.solution.makespan >= rep_resolved.base.solution.makespan,
        "fail-closed OPEN-PORT-100 default must never make base makespan earlier"
    );
    // Direct library call rejects uncovered beads (matches CLI invariant).
    let mut uncovered_spec = spec.clone();
    uncovered_spec.beads.push(BeadRecord {
        id: "BD-UNCOVERED".into(),
        title: "Missing capacity".into(),
        wp: "WP-01".into(),
        phase: "M0".into(),
        produces: vec![],
        edges: vec![],
        evidence_deps: vec![],
    });
    assert!(
        generate_schedule_report(
            &uncovered_spec,
            &reg,
            0,
            false,
            false,
            SchedulePolicy::Default
        )
        .unwrap_err()
        .contains("BD-UNCOVERED")
    );
    // M1 fail-closed note accurately names worker-form and lab holds instead of reporting empty.
    let m1_base = rep_default
        .base
        .phase_exits
        .iter()
        .find(|p| p.phase == "M1")
        .unwrap();
    assert!(m1_base.blocked_reason.is_none());
    let m1_note = m1_base.fail_closed_note.as_deref().unwrap_or("");
    assert!(
        m1_note.contains("fail-closed worker form") && m1_note.contains("lab-bound"),
        "expected fail-closed worker + lab note, got `{m1_note}`"
    );
    assert_eq!(m1_base.held_beads, vec!["BD-LAB", "BD-WK"]);

    // Zero-slot scarce resource (e.g. `second_isa_host = 0`) holds cross-ISA beads cleanly without crashing.
    let mut xisa_spec = spec.clone();
    xisa_spec.beads.push(BeadRecord {
        id: "BD-XISA".into(),
        title: "Cross-ISA arm".into(),
        wp: "WP-01".into(),
        phase: "M1".into(),
        produces: vec![],
        edges: vec![],
        evidence_deps: vec![],
    });
    let mut xisa_reg = reg.clone();
    xisa_reg.resource_classes.push(ResourceClass {
        id: "second_isa_host".into(),
        label: "Second ISA".into(),
        scarce: true,
        optimistic_slots: 1,
        base_slots: 0,
        stress_slots: 0,
        calendar_hours_per_week: 40,
        host_capacity_max_slots: 4,
    });
    xisa_reg.bead_capacities.push(BeadCapacity {
        bead_id: "BD-XISA".into(),
        primary_resource: "second_isa_host".into(),
        build_dependent: false,
        requires_qualified_linux_runner: false,
        requires_lab: false,
        rework_rate_pct: 0,
        operations: vec![BeadOperation {
            id: "BD-XISA/arm".into(),
            kind: OperationKind::InstrumentOrRunnerOccupancy,
            demand: BTreeMap::from([("second_isa_host".into(), 1)]),
            reserved_resources: vec![],
            min_hours: 4,
            base_hours: 8,
            max_hours: 12,
            calendar: "host".into(),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 50,
            uncertainty_pct: 10,
        }],
    });
    let xisa_rep = generate_schedule_report(
        &xisa_spec,
        &xisa_reg,
        0,
        false,
        false,
        SchedulePolicy::Default,
    )
    .expect("zero-slot second_isa_host holds BD-XISA cleanly");
    assert!(xisa_rep.base.held_beads.iter().any(|b| b == "BD-XISA"));
    assert!(
        xisa_rep
            .optimistic
            .proceeding_beads
            .iter()
            .any(|b| b == "BD-XISA")
    );

    // BD-601.06: Runner-slot reconciliation — honest passes + BD-075 handoff; macOS host class does
    // not contaminate Linux runner slot cap; planted excess fails.
    let mut mac_only_spec = spec.clone();
    mac_only_spec.host_classes = vec![HostClassRecord {
        id: "macos-dev".into(),
        isa: "aarch64".into(),
        os: "macos".into(),
        max_gib: 16,
        max_cores: 1, // tiny macOS core cap must NOT shrink `qualified_linux_runner` cap (2 slots)
        max_wall_s: 3600,
        enforcement: HostEnforcement::Cooperative,
    }];
    assert!(reconcile_runner_slots(&mac_only_spec, &reg).ok);
    let rec_ok = reconcile_runner_slots(&spec, &reg);
    assert!(
        rec_ok.ok,
        "honest runner slots failed: {:?}",
        rec_ok.violations
    );
    assert!(rec_ok.live_allocator_handoff.contains("BD-075"));

    let mut excess_reg = reg.clone();
    excess_reg
        .resource_classes
        .iter_mut()
        .find(|r| r.id == "qualified_linux_runner")
        .unwrap()
        .optimistic_slots = 9; // exceeds declared RU-RUNNER limit=4 & host_capacity_max_slots=4
    let rec_bad = reconcile_runner_slots(&spec, &excess_reg);
    assert!(!rec_bad.ok, "planted slot excess must fail reconciliation");

    // BD-601.07: Lead-time forecast vs observed actuals residuals.
    let cmp = compare_lead_times(&reg.receipts);
    assert_eq!(cmp.residuals.len(), 2);
    assert_eq!(cmp.residuals[0].residual_hours, 4);
    assert_eq!(cmp.residuals[1].residual_hours, -2);
    assert_eq!(cmp.mean_abs_error_tenths, 30); // (4 + 2) / 2 = 3.0 -> 30 tenths
    assert!(cmp.m1_calibration_ready);

    // BD-601.08 (G-PORT-102 arm: 3-month = 2160h lab delay).
    let rep_lab_base =
        generate_schedule_report(&spec, &reg, 0, false, false, SchedulePolicy::Default).unwrap();
    let rep_lab_delayed =
        generate_schedule_report(&spec, &reg, 2160, false, false, SchedulePolicy::Default).unwrap();
    // Under optimistic scenario (lab has 1 slot), BD-LAB/test shifts by >= 2160h while BD-CORE proceeds.
    validate_lab_delay_consequences(
        &rep_lab_base.optimistic,
        &rep_lab_delayed.optimistic,
        "BD-LAB/test",
        2160,
    )
    .expect("honest 3-month lab delay passes");
    // Planted defect: unpropagated delay fails validation.
    assert!(
        validate_lab_delay_consequences(
            &rep_lab_base.optimistic,
            &rep_lab_base.optimistic,
            "BD-LAB/test",
            2160
        )
        .is_err()
    );

    // BD-601.09 (G-PORT-102 arm: unavailable Linux runner holds worker beads & marks G-WK Unavailable).
    validate_linux_runner_loss(&rep_default.base, &["BD-WK"])
        .expect("honest runner-loss marks worker gates Unavailable and keeps BD-CORE proceeding");
    let mut planted_miss = rep_default.base.clone();
    planted_miss
        .worker_gate_dispositions
        .insert("G-WK-01".into(), TestDisposition::CriterionNotMet);
    assert!(
        validate_linux_runner_loss(&planted_miss, &["BD-WK"]).is_err(),
        "planted worker measured-miss must fail G-PORT-102"
    );

    // BD-601.10 (G-PORT-102 arm: over-subscribed owner on acyclic graph -> infeasible; graph-order-only fails).
    reg.phase_deadlines[0].latest_close_hours = 20; // BD-CORE takes 40h in stress/base -> deficit 20h!
    let rep_infeas =
        generate_schedule_report(&spec, &reg, 0, false, false, SchedulePolicy::Default).unwrap();
    assert!(!rep_infeas.base_feasible);
    assert_eq!(
        rep_infeas
            .base
            .phase_exits
            .iter()
            .find(|p| p.phase == "M0")
            .unwrap()
            .schedule_deficit_hours,
        20
    );
    assert!(
        validate_graph_order_feasibility_claim(&rep_infeas, true).is_err(),
        "planted graph-order-only feasible claim must fail"
    );
    validate_graph_order_feasibility_claim(&rep_infeas, false).unwrap();

    // BD-601.11 (G-PORT-102 arm: 1-slot reviewer calendar queues excess reviews, zero overlap).
    let rev_ops = vec![
        SchedOp {
            id: "rev-1".into(),
            bead_id: "BD-R1".into(),
            phase: "M0".into(),
            kind: OperationKind::IndependentReview,
            duration: 3,
            release_time: 0,
            demand: BTreeMap::from([("reviewer".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 50,
            preds: vec![],
        },
        SchedOp {
            id: "rev-2".into(),
            bead_id: "BD-R2".into(),
            phase: "M0".into(),
            kind: OperationKind::IndependentReview,
            duration: 3,
            release_time: 0,
            demand: BTreeMap::from([("reviewer".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 50,
            preds: vec![],
        },
    ];
    let rev_slots = BTreeMap::from([("reviewer".into(), 1u32)]);
    let rev_sol = solve_schedule(&rev_ops, &rev_slots, &SolveOpts::default()).unwrap();
    assert_eq!(rev_sol.makespan, 6);
    validate_reviewer_queue_no_overlap(&rev_sol, &["rev-1", "rev-2"]).unwrap();
    let mut planted_overlap = rev_sol;
    planted_overlap.ops.get_mut("rev-2").unwrap().intervals = vec![(0, 3)];
    assert!(validate_reviewer_queue_no_overlap(&planted_overlap, &["rev-1", "rev-2"]).is_err());

    // BD-601.12 (G-PORT-102 arm: 1-hour owner ruling + external wait releases owner time for
    // unrelated ruling while keeping science precedence intact; 3 failing plants).
    let ruling_ops = vec![
        SchedOp {
            id: "ruling-1".into(),
            bead_id: "BD-O1".into(),
            phase: "M0".into(),
            kind: OperationKind::AuthorityAction,
            duration: 1,
            release_time: 0,
            demand: BTreeMap::from([("owner".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 100,
            preds: vec![],
        },
        SchedOp {
            id: "ext-wait-1".into(),
            bead_id: "BD-O1".into(),
            phase: "M0".into(),
            kind: OperationKind::ExternalWait,
            duration: 100,
            release_time: 0,
            demand: BTreeMap::new(), // releases owner!
            preemption: PreemptionRule::NonPreemptive,
            info_value: 50,
            preds: vec!["ruling-1".into()],
        },
        SchedOp {
            id: "ruling-2-unrelated".into(),
            bead_id: "BD-O2".into(),
            phase: "M0".into(),
            kind: OperationKind::AuthorityAction,
            duration: 1,
            release_time: 0,
            demand: BTreeMap::from([("owner".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 90,
            preds: vec![],
        },
        SchedOp {
            id: "downstream-science".into(),
            bead_id: "BD-O3".into(),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 2,
            release_time: 0,
            demand: BTreeMap::from([("owner".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 60,
            preds: vec!["ext-wait-1".into()],
        },
    ];
    let owner_slots = BTreeMap::from([("owner".into(), 1u32)]);
    let ruling_sol = solve_schedule(&ruling_ops, &owner_slots, &SolveOpts::default()).unwrap();
    // Honest: ruling-2 runs at t=1 during ext-wait-1 (1..101), downstream-science runs at 101..103.
    assert_eq!(ruling_sol.ops["ruling-2-unrelated"].start, 1);
    assert_eq!(ruling_sol.ops["downstream-science"].start, 101);
    validate_owner_ruling_release(
        &ruling_ops,
        &owner_slots,
        &ruling_sol,
        "ext-wait-1",
        "ruling-2-unrelated",
        false,
        false,
    )
    .expect("honest owner-ruling replacement passes");

    // Planted defect 1: feasibility claimed without calendars/observed controls fails.
    assert!(
        validate_owner_ruling_release(
            &ruling_ops,
            &owner_slots,
            &ruling_sol,
            "ext-wait-1",
            "ruling-2-unrelated",
            false,
            true
        )
        .is_err()
    );
    // Planted defect 2: external wait occupies owner leaving released time unused.
    let mut bad_wait_ops = ruling_ops.clone();
    bad_wait_ops[1].demand.insert("owner".into(), 1);
    let bad_wait_sol = solve_schedule(&bad_wait_ops, &owner_slots, &SolveOpts::default()).unwrap();
    assert!(
        validate_owner_ruling_release(
            &bad_wait_ops,
            &owner_slots,
            &bad_wait_sol,
            "ext-wait-1",
            "ruling-2-unrelated",
            true,
            true
        )
        .is_err()
    );
    // Planted defect 3: rescheduled downstream violates science edge (`start < wait.finish`).
    let mut bad_sci_sol = ruling_sol;
    bad_sci_sol.ops.get_mut("downstream-science").unwrap().start = 2;
    bad_sci_sol
        .ops
        .get_mut("downstream-science")
        .unwrap()
        .finish = 4;
    bad_sci_sol
        .ops
        .get_mut("downstream-science")
        .unwrap()
        .intervals = vec![(2, 4)];
    assert!(
        validate_owner_ruling_release(
            &ruling_ops,
            &owner_slots,
            &bad_sci_sol,
            "ext-wait-1",
            "ruling-2-unrelated",
            true,
            true
        )
        .is_err()
    );

    // BD-601.13: CLI e2e `cargo xtask plan schedule --json` over fixture spec + committed capacity.toml.
    let tmp = ci_support::scratch("cli_schedule");
    let spec_dir = tmp.join("spec");
    std::fs::create_dir_all(&spec_dir).unwrap();
    let mut cli_spec = PlanSpec::default();
    cli_spec.beads.push(BeadRecord {
        id: "BD-017".into(),
        title: "Std-only xtask".into(),
        wp: "WP-01".into(),
        phase: "M0".into(),
        produces: vec![],
        edges: vec![],
        evidence_deps: vec![],
    });
    cli_spec.beads.push(BeadRecord {
        id: "BD-600".into(),
        title: "Plan compiler".into(),
        wp: "WP-27".into(),
        phase: "M0".into(),
        produces: vec![],
        edges: vec![BeadEdge {
            to: "BD-017".into(),
            kind: EdgeKind::Science,
        }],
        evidence_deps: vec![],
    });
    cli_spec.beads.push(BeadRecord {
        id: "BD-601".into(),
        title: "Plan schedule".into(),
        wp: "WP-37".into(),
        phase: "M0".into(),
        produces: vec![],
        edges: vec![BeadEdge {
            to: "BD-600".into(),
            kind: EdgeKind::Science,
        }],
        evidence_deps: vec![],
    });
    for (fname, content) in render_canonical_spec(&cli_spec) {
        std::fs::write(spec_dir.join(fname), content).unwrap();
    }

    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "schedule",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--capacity",
            repo_capacity_path().to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("spawn xtask plan schedule");
    assert!(
        out.status.success(),
        "plan schedule CLI failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed = parse_json(String::from_utf8_lossy(&out.stdout).trim()).expect("valid JSON");
    let root = parsed.as_object().unwrap();
    assert_eq!(root["ok"], JsonValue::Bool(true));
    assert_eq!(root["gate"].as_str(), Some("G-PORT-102"));
    assert_eq!(root["base_feasible"], JsonValue::Bool(true));

    // Live committed repo check: all 258 real beads + 694 edges schedule cleanly under G-PORT-102.
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_spec = load_spec_dir(&repo_root.join("plan/spec")).expect("live plan/spec loads");
    let live_reg = CapacityRegistry::load(&repo_capacity_path()).expect("live capacity.toml loads");
    assert_eq!(live_spec.beads.len(), 258);
    live_reg
        .check_bead_coverage(&live_spec)
        .expect("registries/capacity.toml covers all 258 beads");
    let live_edges = classify_spec_edges(&live_spec).expect("all 694 edges classify cleanly");
    assert_eq!(live_edges.len(), 694);
    let live_report = generate_schedule_report(
        &live_spec,
        &live_reg,
        0,
        false,
        false,
        SchedulePolicy::Default,
    )
    .expect("live 258-bead schedule report succeeds");
    assert!(live_report.base_feasible, "live base schedule feasible");
    assert!(
        live_report.runner_reconciliation.ok,
        "live runner slots reconcile"
    );
    assert_eq!(live_report.optimistic.proceeding_beads.len(), 258);
    assert!(live_report.optimistic.held_beads.is_empty());
    assert_eq!(
        live_report.base.held_beads,
        vec!["BD-130", "BD-148", "BD-161", "BD-169", "BD-189"]
    );
    assert_eq!(live_report.base.proceeding_beads.len(), 253);
    assert_eq!(
        live_report.base.worker_gate_dispositions.get("G-WK-01"),
        Some(&TestDisposition::Unavailable)
    );

    // Log one §56.0 event per scenario (`bead = "BD-601.13"`).
    for sc in ["optimistic", "base", "stress"] {
        let line = RunLine::check("BD-601.13", format!("schedule/{sc}"), started)
            .input("report", b3::digest(&out.stdout))
            .outcome("PASS")
            .render()
            .unwrap();
        assert_valid_56_0_line(&line);
    }
}

/// Fixture ids of one phase's row.
fn phase_row<'a>(
    r: &'a ScenarioScheduleReport,
    phase: &str,
) -> &'a xtask::plan::scheduler::PhaseExitSchedule {
    r.phase_exits.iter().find(|p| p.phase == phase).unwrap()
}

/// `read` is what the case read; its digest is the line's input.
fn log_case(bead: &str, stage: &str, read: &impl std::fmt::Debug, started: Instant) {
    let line = RunLine::check(bead, stage.to_owned(), started)
        .input("read", b3::digest(format!("{read:?}").as_bytes()))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
    println!("{line}");
}

/// BD-075.11, .12: a phase without work has no feasibility verdict, a lab delay that reaches no operation says so, and
/// a schedule that is shorter because it does less work is not a speedup.
#[test]
fn bd_075_12_empty_phases_and_dropped_work_earn_no_date_and_no_speedup() {
    let started = Instant::now();
    let report = |spec: &PlanSpec, reg: &CapacityRegistry, lab: u32, no_linux: bool| {
        generate_schedule_report(spec, reg, lab, no_linux, false, SchedulePolicy::Default).unwrap()
    };
    let (mut spec, reg) = fixture_spec_and_capacity();
    spec.phase_tables.push(PhaseTableRecord {
        id: "M3".into(),
        months: "later".into(),
        exit_gate: "G-LATER".into(),
        tooling_exit: true,
        acceptance_gates: vec![],
        summary_obligations: vec![],
        phase_obligations: vec![],
    });
    let base = report(&spec, &reg, 0, false);
    let m0 = phase_row(&base.base, "M0");
    assert_eq!(
        (
            m0.scheduled_operations,
            m0.scheduled_hours,
            m0.feasible_under_scenario
        ),
        (1, 40, Some(true))
    );
    // M3 has no beads. M1 has two, both held. Neither has a date, and only M1 names held work.
    for (phase, held) in [("M3", 0), ("M1", 2)] {
        let row = phase_row(&base.base, phase);
        assert_eq!(row.held_beads.len(), held, "{phase}");
        assert_eq!(
            (
                row.scheduled_operations,
                row.earliest_exit_hours,
                row.feasible_under_scenario
            ),
            (0, None, None),
            "{phase}"
        );
    }
    assert!(base.base_feasible, "M0 alone decides the base verdict");
    let json = parse_json(&base.to_json()).expect("valid JSON");
    let rows = json.as_object().unwrap()["scenarios"].as_object().unwrap()["base"]
        .as_object()
        .unwrap()["phase_exits"]
        .as_array()
        .unwrap();
    let m3 = rows
        .iter()
        .map(|r| r.as_object().unwrap())
        .find(|r| r["phase"].as_str() == Some("M3"))
        .unwrap();
    assert_eq!(m3["feasible"], JsonValue::Null);
    // With every bead held, nothing is scheduled and the base schedule is not feasible.
    let mut idle = reg.clone();
    for rc in &mut idle.resource_classes {
        (rc.base_slots, rc.stress_slots) = (0, 0);
    }
    assert!(!report(&spec, &idle, 0, false).base_feasible);
    log_case(
        "BD-075.12",
        "schedule/empty-phase",
        &(&spec, &idle),
        started,
    );

    // One lab slot (the optimistic scenario): the lab operation waits for its release, the runner's does not.
    let delayed = report(&spec, &reg, 720, false);
    assert_eq!(delayed.optimistic.lab_exposed_operations, 1);
    validate_lab_delay_consequences(&base.optimistic, &delayed.optimistic, "BD-LAB/test", 720)
        .unwrap();
    for control in ["BD-CORE/impl", "BD-WK/run"] {
        assert_eq!(
            base.optimistic.solution.ops[control], delayed.optimistic.solution.ops[control],
            "{control} does not need the lab"
        );
    }
    log_case("BD-075.12", "schedule/lab-delay", &(&spec, &reg), started);

    // Splitting one operation into two sequential halves keeps its hours, its order and the makespan.
    let mut split = reg.clone();
    let core = split
        .bead_capacities
        .iter_mut()
        .find(|b| b.bead_id == "BD-CORE")
        .unwrap();
    let mut half = core.operations[0].clone();
    (half.min_hours, half.base_hours, half.max_hours) = (5, 10, 20);
    core.operations = vec![half.clone(), half];
    core.operations[1].id = "BD-CORE/impl-2".into();
    let halves = report(&spec, &split, 0, false);
    for (a, b) in [
        (&base.optimistic, &halves.optimistic),
        (&base.base, &halves.base),
    ] {
        assert_eq!(a.solution.makespan, b.solution.makespan);
        let (pa, pb) = (phase_row(a, "M0"), phase_row(b, "M0"));
        assert_eq!(pa.scheduled_hours, pb.scheduled_hours);
        assert_eq!((pa.scheduled_operations, pb.scheduled_operations), (1, 2));
        assert!(b.solution.ops["BD-CORE/impl-2"].start >= b.solution.ops["BD-CORE/impl"].finish);
    }
    log_case("BD-075.11", "schedule/split", &(&spec, &split), started);

    // The live plan. No operation needs a lab, so a 720 h delay tests nothing. Losing the Linux runner shortens the
    // optimistic schedule only by dropping work.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_spec = load_spec_dir(&root.join("plan/spec")).expect("live plan/spec loads");
    let live_reg = CapacityRegistry::load(&repo_capacity_path()).expect("live capacity.toml loads");
    let live = report(&live_spec, &live_reg, 0, false);
    let live_delayed = report(&live_spec, &live_reg, 720, false);
    assert_eq!(live_delayed.optimistic.lab_exposed_operations, 0);
    assert_eq!(live.optimistic.solution, live_delayed.optimistic.solution);
    let no_linux = report(&live_spec, &live_reg, 0, true);
    let (full, less) = (&live.optimistic.solution, &no_linux.optimistic.solution);
    assert!(less.makespan < full.makespan, "the shorter schedule");
    assert!(less.ops.len() < full.ops.len(), "does less");
    let refusal = validate_speedup_claim(full, less).unwrap_err();
    assert!(
        no_linux
            .optimistic
            .held_beads
            .iter()
            .any(|b| refusal.contains(&format!("`{b}/"))),
        "the refusal names dropped work: {refusal}"
    );
    // The honest arm: the same work, one owner slot more, and a shorter schedule.
    let ops: Vec<SchedOp> = (0..2)
        .map(|i| SchedOp {
            id: format!("r{i}"),
            bead_id: format!("BD-R{i}"),
            phase: "M0".into(),
            kind: OperationKind::ActiveImplementation,
            duration: 3,
            release_time: 0,
            demand: BTreeMap::from([("owner".into(), 1)]),
            preemption: PreemptionRule::NonPreemptive,
            info_value: 1,
            preds: vec![],
        })
        .collect();
    let with = |slots: u32, ops: &[SchedOp]| {
        let slots = BTreeMap::from([("owner".to_owned(), slots)]);
        solve_schedule(ops, &slots, &SolveOpts::default()).unwrap()
    };
    validate_speedup_claim(&with(1, &ops), &with(2, &ops)).unwrap();
    validate_speedup_claim(&with(1, &ops), &with(1, &ops)).unwrap_err();
    validate_speedup_claim(&with(1, &ops), &with(1, &ops[..1])).unwrap_err();
    log_case(
        "BD-075.12",
        "schedule/dropped-work",
        &(&live_spec, &live_reg),
        started,
    );
}

const REV: &str = "0123456789abcdef0123456789abcdef01234567";

fn live_op(operation: &str, attempt: u32, host: &str) -> LiveOperation {
    LiveOperation {
        operation: operation.into(),
        attempt,
        host: host.into(),
    }
}

fn grant(
    id: &str,
    of: (&str, u32, &str),
    resource: &str,
    (start, finish): (u32, u32),
) -> CapturedGrant {
    CapturedGrant {
        id: id.into(),
        operation: of.0.into(),
        attempt: of.1,
        host: of.2.into(),
        revision: REV.into(),
        resource: resource.into(),
        slots: 1,
        start,
        finish,
    }
}

/// The verdict computed a second way: every hour is counted, and a claim stands only on grants that match it in full.
fn second_ledger(
    reg: &CapacityRegistry,
    slots: &BTreeMap<String, u32>,
    ledger: &GrantLedger,
) -> bool {
    let cap = |r: &str| slots.get(r).copied().unwrap_or(0);
    let last = ledger.grants.iter().map(|g| g.finish).max().unwrap_or(0);
    let within_slots = (0..last).all(|hour| {
        slots.keys().all(|r| {
            let held: u32 = ledger
                .grants
                .iter()
                .filter(|g| &g.resource == r && (g.start..g.finish).contains(&hour))
                .map(|g| g.slots)
                .sum();
            held <= cap(r)
        })
    });
    let distinct = |mut keys: Vec<String>| {
        let n = keys.len();
        keys.sort();
        keys.dedup();
        keys.len() == n
    };
    let claims_stand = ledger.operations.iter().all(|c| {
        let of_claim: Vec<_> = ledger
            .grants
            .iter()
            .filter(|g| (&g.operation, g.attempt) == (&c.operation, c.attempt))
            .collect();
        reg.bead_capacities
            .iter()
            .flat_map(|b| &b.operations)
            .find(|o| o.id == c.operation)
            .is_some_and(|o| {
                o.demand.iter().all(|(r, &need)| {
                    let mut on_r = of_claim.iter().filter(|g| &g.resource == r).peekable();
                    cap(r) > 0
                        && on_r.peek().is_some()
                        && on_r.all(|g| {
                            g.host == c.host
                                && g.revision == ledger.revision
                                && g.slots >= need
                                && g.finish > g.start
                        })
                })
            })
    });
    within_slots
        && claims_stand
        && distinct(ledger.grants.iter().map(|g| g.id.clone()).collect())
        && distinct(
            ledger
                .operations
                .iter()
                .map(|c| format!("{}#{}", c.operation, c.attempt))
                .collect(),
        )
}

/// BD-075.11, .12: a live claim stands only on a grant for its operation, attempt, host and revision within the slots.
/// The host and the lab are synthetic. A second ledger, counted hour by hour, must agree on every seeded case.
#[test]
fn bd_075_12_a_live_claim_needs_its_own_grant() {
    use GrantFault as F;
    let started = Instant::now();
    let (_, mut reg) = fixture_spec_and_capacity();
    let mut review = reg.bead_capacities[0].operations[0].clone();
    review.id = "BD-CORE/review".into();
    review.demand = BTreeMap::from([("reviewer".into(), 1)]);
    reg.bead_capacities[0].operations.push(review);
    let mut slots = build_scenario_inputs(&reg, ScenarioKind::Base, 0, false).slots;
    slots.insert("lab".into(), 1);
    assert_eq!(
        (slots["reviewer"], slots["qualified_linux_runner"]),
        (1, 0),
        "one reviewer and no qualified runner"
    );
    let (core, review, lab) = ("BD-CORE/impl", "BD-CORE/review", "BD-LAB/test");
    let honest = GrantLedger {
        revision: REV.into(),
        operations: vec![
            live_op(core, 1, "coop"),
            live_op(review, 1, "coop"),
            live_op(lab, 1, "synthetic-lab"),
        ],
        grants: vec![
            grant("g1", (core, 1, "coop"), "owner", (0, 20)),
            grant("g2", (review, 1, "coop"), "reviewer", (20, 24)),
            grant("g3", (lab, 1, "synthetic-lab"), "lab", (30, 60)),
        ],
    };
    let ok = reconcile_grants(&reg, &slots, &honest);
    assert!(ok.ok() && ok.unmatched_grants.is_empty(), "{ok:?}");
    assert!(second_ledger(&reg, &slots, &honest));

    let retry = |id: &str, span| grant(id, (review, 2, "coop"), "reviewer", span);
    let second_review = |l: &mut GrantLedger| l.operations.push(live_op(review, 2, "coop"));
    // Adjacent half-open reservations share an hour boundary, not an hour.
    let mut adjacent = honest.clone();
    second_review(&mut adjacent);
    adjacent.grants.push(retry("g4", (24, 28)));
    assert!(reconcile_grants(&reg, &slots, &adjacent).ok());
    assert!(second_ledger(&reg, &slots, &adjacent));

    type Plant<'a> = (&'a str, F, &'a str, &'a dyn Fn(&mut GrantLedger));
    let plants: [Plant<'_>; 11] = [
        ("absent grant", F::Absent, lab, &|l| {
            l.grants.pop();
        }),
        ("double reservation", F::OverSubscribed, review, &|l| {
            second_review(l);
            l.grants.push(retry("g4", (23, 27)));
        }),
        ("uncharged retry", F::UnchargedRetry, review, &|l| {
            second_review(l);
        }),
        ("one grant, two attempts", F::Repeated, review, &|l| {
            second_review(l);
            l.grants.push(retry("g2", (24, 28)));
        }),
        ("one attempt claimed twice", F::Repeated, core, &|l| {
            l.operations.push(live_op(core, 1, "coop"));
        }),
        ("another host", F::WrongHost, lab, &|l| {
            l.grants[2].host = "coop".into();
        }),
        ("superseded revision", F::WrongRevision, core, &|l| {
            l.grants[0].revision = "f".repeat(40);
        }),
        ("too few slots", F::TooFewSlots, core, &|l| {
            l.grants[0].slots = 0;
        }),
        ("no time", F::EmptyInterval, core, &|l| {
            l.grants[0].finish = 0;
        }),
        ("no such operation", F::Unsupported, "BD-999/x", &|l| {
            l.operations.push(live_op("BD-999/x", 1, "coop"));
        }),
        ("no qualified runner", F::NoCapacity, "BD-WK/run", &|l| {
            let of = ("BD-WK/run", 1, "runner");
            l.operations.push(live_op(of.0, of.1, of.2));
            l.grants
                .push(grant("g5", of, "qualified_linux_runner", (0, 10)));
        }),
    ];
    for (name, fault, operation, plant) in plants {
        let mut l = honest.clone();
        plant(&mut l);
        let r = reconcile_grants(&reg, &slots, &l);
        let found: Vec<_> = r
            .offences
            .iter()
            .map(|o| (o.operation.as_str(), o.fault))
            .collect();
        assert_eq!(found, [(operation, fault)], "{name}");
        assert!(
            !second_ledger(&reg, &slots, &l),
            "{name}: the second ledger"
        );
        log_case(
            "BD-075.12",
            &format!("grants/{}", name.replace([' ', ','], "-")),
            &(&reg, &l),
            started,
        );
    }

    // Seeded ledgers: both computations agree, and the order of the rows changes nothing.
    let mut rng = SplitMix64(0x0750_1200);
    let mut verdicts = [0usize; 2];
    for case in 0..2_000 {
        let mut l = GrantLedger {
            revision: REV.into(),
            operations: vec![],
            grants: vec![],
        };
        for (op, res) in [(core, "owner"), (review, "reviewer"), (lab, "lab")] {
            for attempt in 1..=2 {
                let r = rng.next_u64();
                if r.is_multiple_of(3) {
                    continue;
                }
                l.operations.push(live_op(op, attempt, "h"));
                let start = (r >> 8) as u32 % 24;
                let mut g = grant(
                    &format!("{op}#{attempt}"),
                    (op, attempt, "h"),
                    res,
                    (start, start + 1 + (r >> 16) as u32 % 6),
                );
                match (r >> 24) % 40 {
                    0 => continue,
                    1 => g.host = "other".into(),
                    2 => g.revision = "f".repeat(40),
                    3 => g.finish = g.start,
                    4 => g.slots = 0,
                    5 => g.id = "shared".into(),
                    6 => {
                        l.operations.pop();
                    }
                    _ => {}
                }
                l.grants.push(g);
            }
        }
        let report = reconcile_grants(&reg, &slots, &l);
        assert_eq!(
            report.ok(),
            second_ledger(&reg, &slots, &l),
            "case {case}: {report:?}\n{l:?}"
        );
        verdicts[usize::from(report.ok())] += 1;
        let mut reversed = l;
        reversed.operations.reverse();
        reversed.grants.reverse();
        assert_eq!(
            report,
            reconcile_grants(&reg, &slots, &reversed),
            "case {case}: row order"
        );
    }
    assert!(
        verdicts.iter().all(|&n| n > 200),
        "both verdicts occur often: {verdicts:?}"
    );
    log_case("BD-075.12", "grants/seeded", &(&reg, 0x0750_1200), started);
}

/// BD-075.11: `xtask plan schedule --grants` on the live plan passes a granted claim and exits 1 on an ungranted one.
#[test]
fn bd_075_11_the_schedule_command_checks_a_grant_ledger() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let dir = ci_support::scratch("cli_grants");
    let claim = format!(
        "revision = \"{REV}\"\n[[live_operation]]\noperation = \"BD-001/ruling\"\nattempt = 1\nhost = \"coop\"\n"
    );
    let granted = format!(
        "{claim}[[grant]]\nid = \"g1\"\noperation = \"BD-001/ruling\"\nattempt = 1\nhost = \"coop\"\n\
         revision = \"{REV}\"\nresource = \"owner\"\nslots = 1\nstart = 0\nfinish = 1\n"
    );
    for (name, text, code, want) in [
        ("granted", granted.as_str(), 0, "\"offences\":[]"),
        (
            "ungranted",
            claim.as_str(),
            1,
            "\"operation\":\"BD-001/ruling\",\"attempt\":1,\"fault\":\"absent-grant\"",
        ),
        ("misspelt", "revison = \"x\"\n", 2, "unknown key `revison`"),
    ] {
        let file = dir.join(format!("{name}.toml"));
        std::fs::write(&file, text).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(root)
            .args(["plan", "schedule", "--json", "--grants"])
            .arg(&file)
            .output()
            .expect("spawn xtask plan schedule");
        let shown = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(code), "{name}: {shown}");
        assert!(shown.contains(want), "{name}: {shown}");
    }
}
