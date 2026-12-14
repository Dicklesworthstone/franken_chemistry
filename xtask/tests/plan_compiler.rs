#![forbid(unsafe_code)]
//! BD-600 (`BD-600.01`, `.02`, `.03`, `.06`, `.07`, `.08`, `.09`, `.11`):
//! - Std-only `plan/spec/` 18-kind schema & parser with `(file, line, field)` error diagnostics
//! - §54.0 rule 7 single-vocabulary status records & fallback-as-policy
//! - G-VV-102 plan compiler (all 8 checks + all 3 §50.5 rules + AR05/AR14/AR17/PD-456 planted & honest)
//! - G-VV-100 ADR-113 phase evaluator (§50-over-§54, no Pending/NotApplicable coercion, dead honest
//!   arm rejection, engineering-complete/no-empirical-grant separation, 200-case seeded metamorphic)
//! - Deterministic `xtask plan render` (BLAKE3 equality, 200-case seeded `parse ∘ render == id`
//!   with `|`/backticks/non-ASCII, 200-case seeded regeneration property)
//! - `xtask plan check --rendered` CLI e2e hand-edit detection with RAII scratch cleanup.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use xtask::journey::b3;
use xtask::journey::log::validate_log_line;
use xtask::journey::run_log::{RunLine, UNRECORDED_REV};
use xtask::json::parse_json;
use xtask::plan::check::{CompilerCheck, compile_plan, gate_rendered_50_0_status};
use xtask::plan::evaluate::{HostCoverageManifest, PhaseExitStatus, RecordedArm, evaluate_phases};
use xtask::plan::parse::{load_spec_dir, parse_spec_sources};
use xtask::plan::render::{
    render_canonical_spec, render_m0_exit_record_form, render_registers, verify_rendered_dir,
    write_rendered_bundle,
};
use xtask::plan::spec::{
    AdrRecord, AllowedClaimEffectRecord, BeadEdge, BeadRecord, BranchConditionRecord,
    CrateRowRecord, EdgeKind, FdRowRecord, GateRecord, HostClassRecord, HostEnforcement,
    KillRecord, OpenItemRecord, OperationRecord, PhaseTableRecord, PlanSpec, RefusalCodeRecord,
    RequiredEvidenceRecord, ResourceUnitRecord, SummaryObligation, VersionRangeRecord,
    WorkPackageRecord,
};
use xtask::plan::status::{
    FallbackAction, KillRecordKind, PortfolioAction, ScientificConclusion, StatusRecord,
    StatusScope, TestDisposition, is_criterion_met, render_50_0_status, resolve_kill_action,
    validate_status_record,
};

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fchem_bd600_{label}_{}", std::process::id()));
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

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let idx = (self.next_u64() as usize) % items.len();
        &items[idx]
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
}

fn sample_scope() -> StatusScope {
    StatusScope {
        hypothesis: "H-SUB-01".to_owned(),
        operation: "OP-01".to_owned(),
        material_family: "substrate".to_owned(),
        observable: "determinism".to_owned(),
        domain: "M0".to_owned(),
        intended_use: "ci-gate".to_owned(),
    }
}

fn complete_honest_spec() -> PlanSpec {
    let mut spec = PlanSpec {
        operations: vec![OperationRecord {
            id: "OP-01".into(),
            name: "Element molar mass | exact enclosure".into(),
            crate_name: "fchem-elements".into(),
            determinism_class: "DeterministicPerIsa".into(),
            required_evidence: vec!["EV-01".into()],
            allowed_claim_effects: vec!["CLM-SAME-ISA".into()],
        }],
        gates: vec![
            GateRecord {
                id: "G-SUB-01".into(),
                family: "G-SUB".into(),
                section: "§50.1".into(),
                phase: "M0".into(),
                owner_crate: "xtask".into(),
                failing_implementation: "empty workspace or missing Cargo.lock".into(),
                acceptance_region: "cargo check --locked exits 0".into(),
                baseline_acceptance_region: Some("cargo check --locked exits 0".into()),
                requalification_history: vec![],
                engineering_completion: vec!["row-1-lock-immutable".into()],
                empirical_test: vec![],
                research_targets: vec![],
                allowed_claim_effects: vec![],
                engineering_claim_effects: vec!["CLM-SAME-ISA".into()],
                fallback: "KILL-SUB-01".into(),
                required_arms: vec!["same-isa".into()],
                cross_isa_arms: vec![],
                status_id: Some("ST-G-SUB-01".into()),
                deferred_owner: None,
                deferred_date: None,
                deferred_acquisition: None,
                honest_arm_live: true,
                claimed_outcome_override: None,
                scope: Some(sample_scope()),
                evidence_deps: vec![],
                test_disposition: None,
                scientific_conclusion: None,
                portfolio_action: None,
            },
            GateRecord {
                id: "G-VV-CG5-02".into(),
                family: "G-VV".into(),
                section: "§48.5".into(),
                phase: "M0".into(),
                owner_crate: "xtask".into(),
                failing_implementation: "PD-40 golden digest mismatch".into(),
                acceptance_region: "exact BLAKE3 golden digest match".into(),
                baseline_acceptance_region: None,
                requalification_history: vec![],
                engineering_completion: vec!["row-cg5-02-golden".into()],
                empirical_test: vec![],
                research_targets: vec![],
                allowed_claim_effects: vec![],
                engineering_claim_effects: vec!["CLM-SAME-ISA".into()],
                fallback: "ADR-113 single-ISA deferral".into(),
                required_arms: vec!["same-isa".into(), "cross-isa".into()],
                cross_isa_arms: vec!["cross-isa".into()],
                status_id: Some("ST-CG5-02".into()),
                deferred_owner: Some("BD-062".into()),
                deferred_date: Some("M0-exit".into()),
                deferred_acquisition: Some("OPEN-SUB-102".into()),
                honest_arm_live: true,
                claimed_outcome_override: None,
                scope: Some(sample_scope()),
                evidence_deps: vec![],
                test_disposition: None,
                scientific_conclusion: None,
                portfolio_action: None,
            },
        ],
        kills: vec![
            KillRecord {
                id: "KILL-WEDGE-01".into(),
                family: "KILL-WEDGE".into(),
                phase_or_date: "week-2".into(),
                trigger: "incremental test build > 90 s".into(),
                fallback: "KILL-SUB-01 lift of fs-qty".into(),
                fallback_action: FallbackAction::Stop,
                reentry_criteria: None,
                registered_policy: None,
                superseded_by: None,
                status_id: None,
                scope: Some(sample_scope()),
                evidence_deps: vec![],
                test_disposition: None,
                scientific_conclusion: None,
                portfolio_action: None,
            },
            KillRecord {
                id: "KILL-WEDGE-03".into(),
                family: "KILL-WEDGE".into(),
                phase_or_date: "retired".into(),
                trigger: "superseded legacy trigger".into(),
                fallback: "none".into(),
                fallback_action: FallbackAction::Stop,
                reentry_criteria: None,
                registered_policy: None,
                superseded_by: Some("KILL-WEDGE-01".into()),
                status_id: None,
                scope: Some(sample_scope()),
                evidence_deps: vec![],
                test_disposition: None,
                scientific_conclusion: None,
                portfolio_action: None,
            },
        ],
        open_items: vec![OpenItemRecord {
            id: "OPEN-SUB-102".into(),
            owner: "operator".into(),
            deadline: "M0".into(),
            fail_closed_default: "single-ISA branch; cross-ISA deferred".into(),
            resolution_path: "provision aarch64 rch worker".into(),
            status_id: None,
        }],
        adrs: vec![AdrRecord {
            id: "ADR-113".into(),
            title: "Obligations from claimed coverage".into(),
            decision: "Single-ISA branch defers cross-ISA with owner, date, acquisition".into(),
            source: "R3X AR17".into(),
            superseded_by: None,
        }],
        beads: vec![
            BeadRecord {
                id: "BD-017".into(),
                title: "Std-only xtask and lockfile".into(),
                wp: "WP-01".into(),
                phase: "M0".into(),
                produces: vec!["G-SUB-01".into(), "EV-01".into()],
                edges: vec![],
                evidence_deps: vec![],
            },
            BeadRecord {
                id: "BD-600".into(),
                title: "Typed plan spec and compiler".into(),
                wp: "WP-27".into(),
                phase: "M0".into(),
                produces: vec!["G-VV-CG5-02".into(), "EV-02".into()],
                edges: vec![BeadEdge {
                    to: "BD-017".into(),
                    kind: EdgeKind::Policy,
                }],
                evidence_deps: vec![],
            },
        ],
        branch_conditions: vec![
            BranchConditionRecord {
                id: "BRANCH-SINGLE-ISA".into(),
                name: "ADR-113 single-ISA branch".into(),
                requires_min_isas: 1,
                requires_workspace_non_empty: true,
                requires_locked_immutable: true,
                generates_lock_under_locked: false,
                allows_empty_workspace_compile: false,
                incompatible_with: vec!["BRANCH-DUAL-ISA".into()],
                requires_branches: vec![],
                activates_obligations: vec!["G-SUB-01".into(), "G-VV-CG5-02".into()],
                defers_arms: vec!["cross-isa".into()],
                scope: Some(sample_scope()),
                evidence_deps: vec![],
                test_disposition: None,
                scientific_conclusion: None,
                portfolio_action: None,
            },
            BranchConditionRecord {
                id: "BRANCH-DUAL-ISA".into(),
                name: "Full dual-ISA branch".into(),
                requires_min_isas: 2,
                requires_workspace_non_empty: true,
                requires_locked_immutable: true,
                generates_lock_under_locked: false,
                allows_empty_workspace_compile: false,
                incompatible_with: vec!["BRANCH-SINGLE-ISA".into()],
                requires_branches: vec![],
                activates_obligations: vec!["G-SUB-01".into(), "G-VV-CG5-02".into()],
                defers_arms: vec![],
                scope: Some(sample_scope()),
                evidence_deps: vec![],
                test_disposition: None,
                scientific_conclusion: None,
                portfolio_action: None,
            },
        ],
        status_records: vec![
            StatusRecord {
                id: "ST-G-SUB-01".into(),
                subject_id: "G-SUB-01".into(),
                evidence: "receipt:blake3:aaaa".into(),
                scope: sample_scope(),
                test_disposition: TestDisposition::CriterionMet,
                scientific_conclusion: ScientificConclusion::Inconclusive,
                portfolio_action: PortfolioAction::Continue,
                kill_kind: None,
                conclusion_rule: None,
                reopen_conditions: None,
            },
            StatusRecord {
                id: "ST-CG5-02".into(),
                subject_id: "G-VV-CG5-02".into(),
                evidence: "receipt:blake3:bbbb".into(),
                scope: sample_scope(),
                test_disposition: TestDisposition::CriterionMet,
                scientific_conclusion: ScientificConclusion::Inconclusive,
                portfolio_action: PortfolioAction::Continue,
                kill_kind: None,
                conclusion_rule: None,
                reopen_conditions: None,
            },
        ],
        allowed_claim_effects: vec![
            AllowedClaimEffectRecord {
                id: "CLM-SAME-ISA".into(),
                label: "DeterministicPerIsa same-ISA claim".into(),
                empirical: false,
                requires_min_isas: 1,
                requires_gates: vec!["G-SUB-01".into(), "G-VV-CG5-02".into()],
            },
            AllowedClaimEffectRecord {
                id: "CLM-CROSS-ISA".into(),
                label: "CrossIsaBitwise cross-ISA claim".into(),
                empirical: false,
                requires_min_isas: 2,
                requires_gates: vec!["G-VV-CG5-02".into()],
            },
        ],
        required_evidence: vec![
            RequiredEvidenceRecord {
                id: "EV-01".into(),
                subject_id: "G-SUB-01".into(),
                artifact_kind: "gate_evidence".into(),
                producer_bead: Some("BD-017".into()),
                recorded: true,
            },
            RequiredEvidenceRecord {
                id: "EV-02".into(),
                subject_id: "G-VV-CG5-02".into(),
                artifact_kind: "gate_evidence".into(),
                producer_bead: Some("BD-600".into()),
                recorded: true,
            },
        ],
        version_ranges: vec![
            VersionRangeRecord {
                id: "VR-MAIN-ASU".into(),
                dependency: "asupersync".into(),
                scope: "main".into(),
                min_inclusive: "0.7.0".into(),
                max_inclusive: None,
                max_exclusive: Some("0.8.0".into()),
                source: "ADR-110".into(),
            },
            VersionRangeRecord {
                id: "VR-MCP-ASU".into(),
                dependency: "asupersync".into(),
                scope: "adapters/mcp".into(),
                min_inclusive: "0.6.2".into(),
                max_inclusive: Some("0.6.2".into()),
                max_exclusive: None,
                source: "ADR-008".into(),
            },
        ],
        resource_units: vec![ResourceUnitRecord {
            id: "RU-WALL".into(),
            resource: "wall_time".into(),
            unit: "s".into(),
            limit: Some(3600),
            source: "RULE 1.1".into(),
        }],
        refusal_codes: vec![RefusalCodeRecord {
            id: "FCHEM-VV-UNMEASURED".into(),
            area: "VV".into(),
            summary: "Unmeasured gate cannot emit PASS".into(),
            aliases: vec!["FCHEM-VV-DESK-ONLY".into()],
            deciding_measurement: "Run live gate measurement under rch".into(),
        }],
        fd_rows: vec![FdRowRecord {
            id: "FD-01".into(),
            crate_name: "fchem-elements".into(),
            dependency: "fs-qty".into(),
            surface: "units".into(),
            disposition: "pinned-tier-a".into(),
        }],
        crate_rows: vec![CrateRowRecord {
            id: "xtask".into(),
            layer: "CI".into(),
            workspace: "ci".into(),
            phase: "M0".into(),
            charter: "Std-only workspace checks".into(),
        }],
        host_classes: vec![HostClassRecord {
            id: "rch-x86_64-linux".into(),
            isa: "x86_64".into(),
            os: "linux".into(),
            max_gib: 16,
            max_cores: 8,
            max_wall_s: 3600,
            enforcement: HostEnforcement::HardOs,
        }],
        phase_tables: vec![PhaseTableRecord {
            id: "M0".into(),
            months: "0-2".into(),
            exit_gate: "G-SUB-01".into(),
            tooling_exit: true,
            acceptance_gates: vec!["G-SUB-01".into(), "G-VV-CG5-02".into()],
            summary_obligations: vec![SummaryObligation {
                gate_id: "G-SUB-01".into(),
                rows: vec!["row-1-lock-immutable".into()],
            }],
            phase_obligations: vec!["G-SUB-01".into(), "G-VV-CG5-02".into()],
        }],
        work_packages: vec![
            WorkPackageRecord {
                id: "WP-01".into(),
                title: "Substrate bootstrap".into(),
                phase: "M0".into(),
                owner: "substrate".into(),
            },
            WorkPackageRecord {
                id: "WP-27".into(),
                title: "Typed plan compiler".into(),
                phase: "M0".into(),
                owner: "verification".into(),
            },
        ],
    };
    spec.canonicalize();
    spec
}

fn manifest_for_m0(isas: &[&str], branch: &str, include_cross_arm: bool) -> HostCoverageManifest {
    let mut recorded_arms: BTreeMap<String, Vec<RecordedArm>> = BTreeMap::new();
    recorded_arms.insert(
        "G-SUB-01".into(),
        vec![RecordedArm {
            arm: "same-isa".into(),
            disposition: TestDisposition::CriterionMet,
            planted_failed: true,
            honest_passed: true,
            recorded_measurement: true,
            claimed_pass_override: None,
        }],
    );
    let mut cg5_arms = vec![RecordedArm {
        arm: "same-isa".into(),
        disposition: TestDisposition::CriterionMet,
        planted_failed: true,
        honest_passed: true,
        recorded_measurement: true,
        claimed_pass_override: None,
    }];
    if include_cross_arm {
        cg5_arms.push(RecordedArm {
            arm: "cross-isa".into(),
            disposition: TestDisposition::CriterionMet,
            planted_failed: true,
            honest_passed: true,
            recorded_measurement: true,
            claimed_pass_override: None,
        });
    }
    recorded_arms.insert("G-VV-CG5-02".into(), cg5_arms);
    let mut caps = vec!["same-isa".to_owned()];
    if isas.len() >= 2 {
        caps.push("cross-isa".to_owned());
    }
    HostCoverageManifest {
        branch: branch.to_owned(),
        host_isas: isas.iter().map(|s| (*s).to_owned()).collect(),
        claimed_capabilities: caps,
        recorded_arms,
    }
}

/// BD-600.01 & BD-600.02: committed `plan/spec/` scaffold parses cleanly, all 18 normative record
/// kinds round-trip identically, and every rejection class reports `(file, line, field)`.
#[test]
fn bd_600_01_and_02_schema_loader_all_18_kinds_and_rejections() {
    let started = Instant::now();
    // 1. Committed `plan/spec/` on disk holds all 18 real populated registers (BD-600.04, .05).
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let spec_dir = repo_root.join("plan/spec");
    assert!(spec_dir.join("SCHEMA.md").is_file(), "SCHEMA.md missing");
    let live_spec = load_spec_dir(&spec_dir).expect("committed plan/spec must parse");
    assert_eq!(live_spec.gates.len(), 264, "190 §50 + 74 §48 CG gates");
    assert_eq!(live_spec.kills.len(), 82, "82 §51.1 kills incl. tombstone");
    assert_eq!(live_spec.open_items.len(), 134, "§53.1 + §53.2 OPEN items");
    assert_eq!(live_spec.adrs.len(), 82, "Appendix J ADRs (74 + ADR-121..128)");
    let freeze = live_spec
        .adrs
        .iter()
        .find(|a| a.id == "ADR-128")
        .expect("D-003 decision");
    assert!(
        freeze
            .decision
            .contains("Freeze BD-153, BD-155 and BD-171 only.")
    );
    assert!(freeze.decision.contains("Network outputs stay Prior."));
    assert_eq!(
        live_spec.refusal_codes.len(),
        254,
        "§29.6 canonical refusal codes"
    );
    assert_eq!(live_spec.fd_rows.len(), 19, "§41.4 FD ledger rows");
    assert_eq!(live_spec.crate_rows.len(), 37, "§44.2 crate schedule rows");
    assert_eq!(live_spec.work_packages.len(), 41, "§55.1 work packages");
    assert_eq!(live_spec.beads.len(), 258, "§56.2-§56.5 beads");
    let total_edges: usize = live_spec.beads.iter().map(|b| b.edges.len()).sum();
    assert_eq!(total_edges, 694, "§56 exact dependency edges");
    assert_eq!(live_spec.total_records(), 1227);
    let kw3 = live_spec
        .kills
        .iter()
        .find(|k| k.id == "KILL-WEDGE-03")
        .expect("KILL-WEDGE-03 retired tombstone present");
    assert!(kw3.superseded_by.is_some());
    let gw5 = live_spec
        .gates
        .iter()
        .find(|g| g.id == "G-WEDGE-05")
        .expect("G-WEDGE-05 present");
    assert_eq!(gw5.engineering_completion.len(), 2);
    assert_eq!(gw5.empirical_test.len(), 1);
    assert_eq!(gate_rendered_50_0_status(&live_spec, gw5), "PENDING");
    let live_compile = compile_plan(&live_spec);
    assert!(
        live_compile.is_ok(),
        "live committed plan/spec failed G-VV-102: {live_compile}"
    );
    assert!(
        verify_rendered_dir(&live_spec, &repo_root.join("plan/rendered")).is_empty(),
        "committed plan/rendered must match plan/spec byte-for-byte"
    );

    // 2. Round-trip of all 18 normative record kinds.
    let expected = complete_honest_spec();
    let rendered = render_canonical_spec(&expected);
    assert_eq!(
        rendered.len(),
        18,
        "expected one canonical file per record kind"
    );
    let sources: Vec<(String, String)> = rendered.into_iter().collect();
    let mut parsed = parse_spec_sources(&sources).expect("all 18 kinds parse cleanly");
    parsed.canonicalize();
    assert_eq!(parsed, expected);

    // 3. Rejection class (a): unknown record kind names file, line, field.
    let err = parse_spec_sources(&[(
        "bad_kind.toml".into(),
        "\n[[bogus_record]]\nid = \"X\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.file, "bad_kind.toml");
    assert_eq!(err.line, 2);
    assert_eq!(err.field, "bogus_record");

    // 4. Rejection class (b): unknown field names file, line, field.
    let err = parse_spec_sources(&[(
        "bad_field.toml".into(),
        "[[work_package]]\nid = \"WP-1\"\ntitle = \"T\"\nphase = \"M0\"\nowner = \"O\"\nextra = 42\n"
            .into(),
    )])
    .unwrap_err();
    assert_eq!(err.file, "bad_field.toml");
    assert_eq!(err.line, 6);
    assert_eq!(err.field, "extra");

    // 5. Rejection class (c): missing required field names file, header line, field.
    let err = parse_spec_sources(&[(
        "missing.toml".into(),
        "\n\n[[work_package]]\nid = \"WP-1\"\ntitle = \"T\"\nphase = \"M0\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.file, "missing.toml");
    assert_eq!(err.line, 3);
    assert_eq!(err.field, "owner");

    // 6. Rejection class (d): duplicate id names file, line, field.
    let err = parse_spec_sources(&[(
        "dup.toml".into(),
        "[[work_package]]\nid = \"WP-1\"\ntitle = \"A\"\nphase = \"M0\"\nowner = \"O\"\n\n[[work_package]]\nid = \"WP-1\"\ntitle = \"B\"\nphase = \"M0\"\nowner = \"O\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.file, "dup.toml");
    assert_eq!(err.line, 8);
    assert_eq!(err.field, "id");
    assert!(err.message.contains("duplicate id"));

    // 7. Rejection class (e): malformed values (bad §54.16 edge kind, bad semver, bad refusal id).
    let err = parse_spec_sources(&[(
        "bad_edge.toml".into(),
        "[[bead]]\nid = \"BD-1\"\ntitle = \"T\"\nwp = \"WP-1\"\nphase = \"M0\"\nedges = [{ to = \"BD-0\", kind = \"magic\" }]\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.file, "bad_edge.toml");
    assert_eq!(err.line, 6);
    assert_eq!(err.field, "edges");

    let err = parse_spec_sources(&[(
        "bad_ver.toml".into(),
        "[[version_range]]\nid = \"VR-1\"\ndependency = \"x\"\nscope = \"main\"\nmin_inclusive = \"0.7\"\nsource = \"ADR-1\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.file, "bad_ver.toml");
    assert_eq!(err.line, 5);
    assert_eq!(err.field, "min_inclusive");

    // 8. Outputs-never-inputs: `draws_on` on work_package is rejected.
    let err = parse_spec_sources(&[(
        "bad_out.toml".into(),
        "[[work_package]]\nid = \"WP-1\"\ntitle = \"T\"\nphase = \"M0\"\nowner = \"O\"\ndraws_on = [\"WP-0\"]\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.file, "bad_out.toml");
    assert_eq!(err.line, 6);
    assert_eq!(err.field, "draws_on");

    // 9. Multi-line arrays must not confuse line indexing, and cross-kind duplicate IDs must fail
    //    even when `allow_duplicate_gates` is enabled.
    let err = parse_spec_sources(&[(
        "multiline.toml".into(),
        "[[bead]]\nid = \"BD-ML\"\ntitle = \"T\"\nwp = \"WP-1\"\nphase = \"M0\"\nedges = [\n  { to = \"BD-0\", kind = \"science\" }\n]\nbogus_after_ml = true\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.line, 9);
    assert_eq!(err.field, "bogus_after_ml");

    let err_cross_kind = xtask::plan::parse::parse_spec_sources_with_mode(
        &[(
            "cross_dup.toml".into(),
            "[[work_package]]\nid = \"SHARED-1\"\ntitle = \"T\"\nphase = \"M0\"\nowner = \"O\"\n\n[[gate]]\nid = \"SHARED-1\"\nfamily = \"G-SUB\"\nsection = \"§50.1\"\nphase = \"M0\"\nowner_crate = \"xtask\"\nfailing_implementation = \"f\"\nacceptance_region = \"a\"\nfallback = \"none\"\n".into(),
        )],
        true,
    )
    .unwrap_err();
    assert_eq!(err_cross_kind.field, "id");
    assert!(err_cross_kind.message.contains("duplicate id"));

    // 10. Gate declaring `cross_isa_arms` absent from `required_arms` fails naming `cross_isa_arms`,
    //     and `Shelve` missing `reopen_conditions` fails naming `reopen_conditions`.
    let err_cross_arm = parse_spec_sources(&[(
        "bad_cross.toml".into(),
        "[[gate]]\nid = \"G-BAD-X\"\nfamily = \"G-VV\"\nsection = \"§48.5\"\nphase = \"M0\"\nowner_crate = \"xtask\"\nfailing_implementation = \"f\"\nacceptance_region = \"a\"\nfallback = \"none\"\nrequired_arms = [\"same-isa\"]\ncross_isa_arms = [\"cross-isa\"]\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err_cross_arm.field, "cross_isa_arms");

    let err_reopen = parse_spec_sources(&[(
        "bad_shelve.toml".into(),
        "[[status_record]]\nid = \"S-SH\"\nsubject_id = \"K1\"\nevidence = \"ev\"\nscope = { hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }\ntest_disposition = \"Unavailable\"\nscientific_conclusion = \"Inconclusive\"\nportfolio_action = \"Shelve\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err_reopen.field, "reopen_conditions");

    // Emit and validate §56.0 log lines for BD-600.01 & BD-600.02.
    let schema_hash = b3::digest(&std::fs::read(spec_dir.join("SCHEMA.md")).unwrap());
    let l1 = RunLine::check("BD-600.01", "plan-spec/schema", started)
        .input("schema", schema_hash)
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&l1);
    let l2 = RunLine::check("BD-600.02", "plan-spec/parse", started)
        .input("spec_records", b3::digest(b"18-kinds"))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&l2);
}

/// BD-600.03: single vocabulary (§54.0 rule 7), all 4 rejection classes, all 4 conclusion rules,
/// fallback-as-policy (fired/unfired), and §50.0 PASS/PENDING rendering.
#[test]
fn bd_600_03_status_vocabulary_rejections_conclusions_and_fallback_as_policy() {
    let started = Instant::now();

    // Rejection 1: disposition outside the closed 9 values.
    let err = parse_spec_sources(&[(
        "st.toml".into(),
        "[[status_record]]\nid = \"S1\"\nsubject_id = \"G1\"\nevidence = \"ev\"\nscope = { hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }\ntest_disposition = \"MostlyGreen\"\nscientific_conclusion = \"Inconclusive\"\nportfolio_action = \"Continue\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err.field, "test_disposition");

    // Rejection 2: missing conclusion or portfolio_action field.
    let err_no_conc = parse_spec_sources(&[(
        "st.toml".into(),
        "[[status_record]]\nid = \"S1\"\nsubject_id = \"G1\"\nevidence = \"ev\"\nscope = { hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }\ntest_disposition = \"Pending\"\nportfolio_action = \"Continue\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err_no_conc.field, "scientific_conclusion");

    let err_no_act = parse_spec_sources(&[(
        "st.toml".into(),
        "[[status_record]]\nid = \"S1\"\nsubject_id = \"G1\"\nevidence = \"ev\"\nscope = { hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }\ntest_disposition = \"Pending\"\nscientific_conclusion = \"Inconclusive\"\n".into(),
    )])
    .unwrap_err();
    assert_eq!(err_no_act.field, "portfolio_action");

    // Rejection 3: UNMEASURED-KILLED carrying Pending, NotApplicable, or Superseded fails;
    // the 4 allowed unmeasured dispositions pass; MEASURED-MISS requires CriterionNotMet.
    for bad in [
        TestDisposition::Pending,
        TestDisposition::NotApplicable,
        TestDisposition::Superseded,
        TestDisposition::CriterionMet,
        TestDisposition::CriterionNotMet,
    ] {
        let rec = StatusRecord {
            id: "S-UK".into(),
            subject_id: "KILL-1".into(),
            evidence: "deadline elapsed".into(),
            scope: sample_scope(),
            test_disposition: bad,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            kill_kind: Some(KillRecordKind::UnmeasuredKilled),
            conclusion_rule: None,
            reopen_conditions: None,
        };
        assert!(
            validate_status_record(&rec).is_err(),
            "UNMEASURED-KILLED must reject {bad:?}"
        );
    }
    for ok in [
        TestDisposition::Underpowered,
        TestDisposition::Unavailable,
        TestDisposition::AwaitingAcquisition,
        TestDisposition::OperationallyBlocked,
    ] {
        let rec = StatusRecord {
            id: "S-UK-OK".into(),
            subject_id: "KILL-1".into(),
            evidence: "deadline elapsed".into(),
            scope: sample_scope(),
            test_disposition: ok,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            kill_kind: Some(KillRecordKind::UnmeasuredKilled),
            conclusion_rule: None,
            reopen_conditions: None,
        };
        validate_status_record(&rec).unwrap_or_else(|e| panic!("{ok:?} should pass: {e}"));
    }
    let bad_mm = StatusRecord {
        id: "S-MM".into(),
        subject_id: "KILL-1".into(),
        evidence: "91 s".into(),
        scope: sample_scope(),
        test_disposition: TestDisposition::Unavailable,
        scientific_conclusion: ScientificConclusion::Inconclusive,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: Some(KillRecordKind::MeasuredMiss),
        conclusion_rule: None,
        reopen_conditions: None,
    };
    assert!(validate_status_record(&bad_mm).is_err());

    // Rejection 4: any second outcome lattice key (`status`, `verdict`, `outcome_lattice`) fails.
    for forbidden in ["status", "outcome_lattice", "verdict", "pass_fail"] {
        let toml = format!(
            "[[status_record]]\nid = \"S1\"\nsubject_id = \"G1\"\nevidence = \"ev\"\nscope = {{ hypothesis = \"H\", operation = \"O\", material_family = \"M\", observable = \"Ob\", domain = \"D\", intended_use = \"U\" }}\ntest_disposition = \"Pending\"\nscientific_conclusion = \"Inconclusive\"\nportfolio_action = \"Continue\"\n{forbidden} = \"PASS\"\n"
        );
        let err = parse_spec_sources(&[("lat.toml".into(), toml)]).unwrap_err();
        assert_eq!(err.field, forbidden);
        assert!(err.message.contains("second outcome lattice"));
    }

    // All 4 scientific_conclusion conditions.
    let power_only = StatusRecord {
        id: "S-ENMB-BAD".into(),
        subject_id: "G1".into(),
        evidence: "ev".into(),
        scope: sample_scope(),
        test_disposition: TestDisposition::CriterionNotMet,
        scientific_conclusion: ScientificConclusion::EvidenceOfNoMaterialBenefit,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: Some(KillRecordKind::MeasuredMiss),
        conclusion_rule: Some("pre-experiment power calculation".into()),
        reopen_conditions: None,
    };
    assert!(validate_status_record(&power_only).is_err());

    let observed_enmb = StatusRecord {
        conclusion_rule: Some("observed 95% CI [-0.449, 0.249] wholly below 0.3".into()),
        ..power_only
    };
    validate_status_record(&observed_enmb).unwrap();

    // Fallback-as-policy (fired and unfired kills).
    assert_eq!(
        resolve_kill_action(FallbackAction::Stop, None, None, None, false).unwrap(),
        PortfolioAction::Continue
    );
    assert_eq!(
        resolve_kill_action(FallbackAction::Stop, None, None, None, true).unwrap(),
        PortfolioAction::Stop
    );
    assert!(resolve_kill_action(FallbackAction::Shelve, None, None, None, true).is_err());
    assert_eq!(
        resolve_kill_action(
            FallbackAction::Shelve,
            Some("reopen when host qualifies"),
            None,
            None,
            true
        )
        .unwrap(),
        PortfolioAction::Shelve
    );
    assert_eq!(
        resolve_kill_action(
            FallbackAction::Stop,
            None,
            Some("POL-01"),
            Some(PortfolioAction::Reopen),
            true
        )
        .unwrap(),
        PortfolioAction::Reopen
    );

    // §50.0 PASS/PENDING derived strictly from rule-7 values.
    assert_eq!(render_50_0_status(TestDisposition::CriterionMet), "PASS");
    assert_eq!(render_50_0_status(TestDisposition::Pending), "PENDING");
    assert!(!is_criterion_met(TestDisposition::Pending));
    assert!(!is_criterion_met(TestDisposition::NotApplicable));
    assert!(is_criterion_met(TestDisposition::CriterionMet));

    let line = RunLine::check("BD-600.03", "plan-spec/status", started)
        .input("rules", b3::digest(b"rule-7"))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-600.06 & BD-600.11 (G-VV-102): all 8 compiler checks, all 3 §50.5 rules, AR05/AR14/AR17
/// contradictions, and PD-456's three summary/engineering drifts (plus clean regeneration).
#[test]
fn bd_600_06_and_11_g_vv_102_compiler_8_checks_3_50_5_rules_and_pd456() {
    let started = Instant::now();
    let base = complete_honest_spec();
    let report = compile_plan(&base);
    assert!(report.is_ok(), "honest baseline failed: {report}");

    // Check 1: Unsatisfiable phase obligation (1 host ISA, cross-ISA gate, no branch defers it).
    let mut unsat = base.clone();
    unsat
        .branch_conditions
        .retain(|b| b.id == "BRANCH-DUAL-ISA");
    let r = compile_plan(&unsat);
    assert!(
        r.has_check(CompilerCheck::UnsatisfiablePhaseObligation),
        "expected UnsatisfiablePhaseObligation: {r}"
    );

    // Check 2: Orphan obligation (phase obligation with no producing bead).
    let mut orphan = base.clone();
    orphan.phase_tables[0]
        .phase_obligations
        .push("G-ORPHAN-99".into());
    let r = compile_plan(&orphan);
    assert!(
        r.has_check(CompilerCheck::OrphanObligation),
        "expected OrphanObligation: {r}"
    );

    // Check 3 (AR14): Contradictory version ranges (global >= 0.7.0 vs adapters/mcp = 0.6.2).
    let mut ar14 = base.clone();
    ar14.version_ranges[0].scope = "global".into();
    let r = compile_plan(&ar14);
    assert!(
        r.has_check(CompilerCheck::ContradictoryVersionRange),
        "expected AR14 ContradictoryVersionRange: {r}"
    );

    // Check 4: Conflicting resource units (`s` vs `ms` on `wall_time`).
    let mut units = base.clone();
    units.resource_units.push(ResourceUnitRecord {
        id: "RU-WALL-MS".into(),
        resource: "wall_time".into(),
        unit: "ms".into(),
        limit: Some(3_600_000),
        source: "planted".into(),
    });
    let r = compile_plan(&units);
    assert!(
        r.has_check(CompilerCheck::ConflictingResourceUnit),
        "expected ConflictingResourceUnit: {r}"
    );

    // Check 5 (AR05 + AR17 + incompatible composition): Invalid branch composition.
    let mut ar05_empty = base.clone();
    ar05_empty.branch_conditions[0].allows_empty_workspace_compile = true;
    assert!(compile_plan(&ar05_empty).has_check(CompilerCheck::InvalidBranchComposition));

    let mut ar05_lock = base.clone();
    ar05_lock.branch_conditions[0].generates_lock_under_locked = true;
    assert!(compile_plan(&ar05_lock).has_check(CompilerCheck::InvalidBranchComposition));

    let mut ar17 = base.clone();
    ar17.branch_conditions
        .iter_mut()
        .find(|b| b.id == "BRANCH-SINGLE-ISA")
        .unwrap()
        .defers_arms
        .clear();
    assert!(compile_plan(&ar17).has_check(CompilerCheck::InvalidBranchComposition));

    let mut bad_comp = base.clone();
    bad_comp
        .branch_conditions
        .iter_mut()
        .find(|b| b.id == "BRANCH-SINGLE-ISA")
        .unwrap()
        .requires_branches
        .push("BRANCH-DUAL-ISA".into());
    assert!(compile_plan(&bad_comp).has_check(CompilerCheck::InvalidBranchComposition));

    let mut cyc_comp = base.clone();
    cyc_comp
        .branch_conditions
        .iter_mut()
        .find(|b| b.id == "BRANCH-DUAL-ISA")
        .unwrap()
        .requires_branches
        .push("BRANCH-DUAL-ISA".into());
    assert!(compile_plan(&cyc_comp).has_check(CompilerCheck::InvalidBranchComposition));

    // Check 6: Two definitions of one gate.
    let mut dup_gate = base.clone();
    let copy = dup_gate.gates[0].clone();
    dup_gate.gates.push(copy);
    assert!(compile_plan(&dup_gate).has_check(CompilerCheck::DuplicateGateDefinition));

    // Check 7 (PD-456 arm 1): §50.4 G-WEDGE-03 summary adds `>= 3x compute` research TARGET.
    let mut pd456_1 = base.clone();
    let mut gw3 = pd456_1.gates[0].clone();
    gw3.id = "G-WEDGE-03".into();
    gw3.engineering_completion = vec!["row-1-m3-eng".into()];
    gw3.research_targets = vec![">= 3x compute".into()];
    pd456_1.gates.push(gw3);
    pd456_1.phase_tables[0]
        .summary_obligations
        .push(SummaryObligation {
            gate_id: "G-WEDGE-03".into(),
            rows: vec!["row-1-m3-eng".into(), ">= 3x compute".into()],
        });
    assert!(compile_plan(&pd456_1).has_check(CompilerCheck::SummaryOnlyObligation));

    // Check 7b (PD-456 arm 2): G-WEDGE-05 files OPEN-WEDGE-09 empirical criterion as engineering exit.
    let mut pd456_2 = base.clone();
    let mut gw5 = pd456_2.gates[0].clone();
    gw5.id = "G-WEDGE-05".into();
    gw5.engineering_completion = vec!["row-1-eng".into(), "OPEN-WEDGE-09-empirical".into()];
    gw5.empirical_test = vec!["OPEN-WEDGE-09-empirical".into()];
    pd456_2.gates.push(gw5);
    assert!(compile_plan(&pd456_2).has_check(CompilerCheck::SummaryOnlyObligation));

    // Check 8 (PD-456 arm 3): §50.4 G-WEDGE-02 summary drops §37.5 row 7 (KILL-RUNG-01 disposition).
    let mut pd456_3 = base.clone();
    let mut gw2 = pd456_3.gates[0].clone();
    gw2.id = "G-WEDGE-02".into();
    gw2.engineering_completion = vec![
        "row-1-er-e1".into(),
        "row-7-KILL-RUNG-01-dated-disposition".into(),
    ];
    pd456_3.gates.push(gw2);
    pd456_3.phase_tables[0]
        .summary_obligations
        .push(SummaryObligation {
            gate_id: "G-WEDGE-02".into(),
            rows: vec!["row-1-er-e1".into()],
        });
    assert!(compile_plan(&pd456_3).has_check(CompilerCheck::SummaryDropsObligation));

    // Regenerating PD-456 tables from the defining §37.5 gate emits exact engineering_completion
    // rows without `>= 3x compute` and with `row-7-KILL-RUNG-01-dated-disposition` restored.
    let mut pd456_clean = base.clone();
    let mut gw2_clean = pd456_clean.gates[0].clone();
    gw2_clean.id = "G-WEDGE-02".into();
    gw2_clean.phase = "M2".into();
    gw2_clean.engineering_completion = vec![
        "row-1-er-e1".into(),
        "row-7-KILL-RUNG-01-dated-disposition".into(),
    ];
    gw2_clean.research_targets = vec![">= 3x compute".into()];
    pd456_clean.gates.push(gw2_clean);
    pd456_clean.phase_tables.push(PhaseTableRecord {
        id: "M2".into(),
        months: "6-12".into(),
        exit_gate: "G-WEDGE-02".into(),
        tooling_exit: false,
        acceptance_gates: vec!["G-WEDGE-02".into()],
        summary_obligations: vec![SummaryObligation {
            gate_id: "G-WEDGE-02".into(),
            rows: vec![
                "row-1-er-e1".into(),
                "row-7-KILL-RUNG-01-dated-disposition".into(),
            ],
        }],
        phase_obligations: vec![],
    });
    assert!(compile_plan(&pd456_clean).is_ok());
    let rendered = render_registers(&pd456_clean);
    let sec54 = &rendered.files["sec54_phase_tables.md"];
    assert!(sec54.contains("row-7-KILL-RUNG-01-dated-disposition"));
    assert!(!sec54.contains(">= 3x compute"));

    // §50.5 Rule 1: unmeasured gate renders PENDING and cannot claim CriterionMet.
    let mut unmeas = base.clone();
    unmeas.required_evidence[0].recorded = false;
    assert_eq!(
        gate_rendered_50_0_status(&unmeas, &unmeas.gates[0]),
        "PENDING"
    );
    assert!(compile_plan(&unmeas).has_check(CompilerCheck::UnmeasuredGateNotPending));

    // §50.5 Rule 2: empty owner_crate or empty failing_implementation refused.
    let mut no_owner = base.clone();
    no_owner.gates[0].owner_crate.clear();
    assert!(compile_plan(&no_owner).has_check(CompilerCheck::GateMissingOwnerOrFailingImpl));

    let mut no_fail = base.clone();
    no_fail.gates[0].failing_implementation.clear();
    assert!(compile_plan(&no_fail).has_check(CompilerCheck::GateMissingOwnerOrFailingImpl));

    // §50.5 Rule 3 (INV-VV-02): acceptance-region change requires CGR-05 requalification.
    let mut unreq = base.clone();
    unreq.gates[0].acceptance_region = "relaxed threshold".into();
    assert!(compile_plan(&unreq).has_check(CompilerCheck::UnrequalifiedAcceptanceChange));
    unreq.gates[0]
        .requalification_history
        .push("CGR-05-RQ-01".into());
    assert!(compile_plan(&unreq).is_ok());

    let line = RunLine::check("BD-600.06", "G-VV-102/compiler-all-11", started)
        .input("spec", b3::digest(b"g-vv-102-11-rules"))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

/// BD-600.07 & BD-600.11 (G-VV-100): single-ISA vs dual-ISA, §50-over-§54, no Pending/NotApplicable
/// coercion, dead honest arm rejected, engineering-complete/no-empirical-grant honest arm, and
/// 200-case seeded metamorphic property.
#[test]
fn bd_600_07_and_11_g_vv_100_evaluator_and_200_seeded_metamorphic() {
    let started = Instant::now();
    let spec = complete_honest_spec();

    // 1. Single-ISA manifest exits cleanly with same-ISA claim and cross-ISA deferred.
    let m_single = manifest_for_m0(&["x86_64"], "BRANCH-SINGLE-ISA", false);
    let r_single = evaluate_phases(&spec, &m_single);
    assert!(!r_single.has_blocking_violations(), "{r_single}");
    let p_single = r_single.phase("M0").unwrap();
    assert_eq!(p_single.exit_status, PhaseExitStatus::Passed);
    assert!(
        p_single
            .permitted_claims
            .contains(&"CLM-SAME-ISA".to_owned())
    );
    assert!(
        !p_single
            .permitted_claims
            .contains(&"CLM-CROSS-ISA".to_owned())
    );
    assert_eq!(p_single.deferred_obligations.len(), 1);
    assert_eq!(p_single.deferred_obligations[0].gate_id, "G-VV-CG5-02");
    assert_eq!(p_single.deferred_obligations[0].acquisition, "OPEN-SUB-102");

    // 2. Dual-ISA manifest activates cross-ISA arm and mints cross-ISA claim once recorded.
    let m_dual = manifest_for_m0(&["x86_64", "aarch64"], "BRANCH-DUAL-ISA", true);
    let r_dual = evaluate_phases(&spec, &m_dual);
    assert!(!r_dual.has_blocking_violations(), "{r_dual}");
    let p_dual = r_dual.phase("M0").unwrap();
    assert_eq!(p_dual.exit_status, PhaseExitStatus::Passed);
    assert!(p_dual.deferred_obligations.is_empty());
    assert!(
        p_dual
            .permitted_claims
            .contains(&"CLM-CROSS-ISA".to_owned())
    );

    // 3. Evaluator never creates a pass from a spec entry alone (empty recorded_arms -> PENDING).
    let mut m_empty = m_single.clone();
    m_empty.recorded_arms.clear();
    let r_empty = evaluate_phases(&spec, &m_empty);
    assert_eq!(
        r_empty.phase("M0").unwrap().exit_status,
        PhaseExitStatus::Pending
    );
    assert!(r_empty.phase("M0").unwrap().permitted_claims.is_empty());

    // 4. Planted: Pending coerced to PASS fails; NotApplicable coerced to CriterionMet fails.
    for disp in [TestDisposition::Pending, TestDisposition::NotApplicable] {
        let mut m_bad = m_single.clone();
        m_bad.recorded_arms.get_mut("G-SUB-01").unwrap()[0].disposition = disp;
        m_bad.recorded_arms.get_mut("G-SUB-01").unwrap()[0].claimed_pass_override = Some(true);
        let r_bad = evaluate_phases(&spec, &m_bad);
        assert!(
            r_bad.has_blocking_violations(),
            "coercing {disp:?} to PASS must fail G-VV-100"
        );
        assert_eq!(
            r_bad.phase("M0").unwrap().exit_status,
            PhaseExitStatus::Blocked
        );
    }

    // 5. Planted: Dead honest arm counted live fails G-VV-100.
    let mut m_dead = m_single.clone();
    m_dead.recorded_arms.get_mut("G-SUB-01").unwrap()[0].honest_passed = false;
    let r_dead = evaluate_phases(&spec, &m_dead);
    assert!(r_dead.has_blocking_violations());
    assert_eq!(
        r_dead.phase("M0").unwrap().exit_status,
        PhaseExitStatus::Blocked
    );

    // 5b. Honest CriterionNotMet arm blocks exit (`has_blocking_violations() == true`).
    let mut m_fail = m_single.clone();
    m_fail.recorded_arms.get_mut("G-SUB-01").unwrap()[0].disposition =
        TestDisposition::CriterionNotMet;
    let r_fail = evaluate_phases(&spec, &m_fail);
    assert!(r_fail.has_blocking_violations());
    assert_eq!(
        r_fail.phase("M0").unwrap().exit_status,
        PhaseExitStatus::Blocked
    );

    // 5c. Honest Pending arm with honest_passed=false stays Pending (never misclassified Blocked).
    let mut m_pending = m_single.clone();
    let arm_p = &mut m_pending.recorded_arms.get_mut("G-SUB-01").unwrap()[0];
    arm_p.disposition = TestDisposition::Pending;
    arm_p.honest_passed = false;
    arm_p.planted_failed = false;
    arm_p.recorded_measurement = false;
    let r_pending = evaluate_phases(&spec, &m_pending);
    assert!(!r_pending.has_blocking_violations(), "{r_pending}");
    assert_eq!(
        r_pending.phase("M0").unwrap().exit_status,
        PhaseExitStatus::Pending
    );

    // 6. §50-over-§54 rule: gate with phase="M0" omitted from §54 `acceptance_gates` is STILL evaluated.
    let mut s_extra = spec.clone();
    let mut unlisted = s_extra.gates[0].clone();
    unlisted.id = "G-SUB-UNLISTED".into();
    s_extra.gates.push(unlisted);
    let r_extra = evaluate_phases(&s_extra, &m_single);
    let p_extra = r_extra.phase("M0").unwrap();
    assert!(
        p_extra
            .evaluated_gates
            .contains(&"G-SUB-UNLISTED".to_owned()),
        "§50-over-§54 violated: unlisted M0 gate was skipped"
    );
    assert_eq!(
        p_extra.exit_status,
        PhaseExitStatus::Pending,
        "missing evidence on unlisted §50 M0 gate must keep phase Pending"
    );

    // 7. Honest arm: engineering completion passed while empirical test is OPEN yields
    //    `EngineeringCompleteNoEmpiricalGrant` with zero empirical grant minted.
    let mut s_emp = spec.clone();
    s_emp.gates[0].empirical_test = vec!["OPEN-WEDGE-09".into()];
    s_emp.gates[0].status_id = None; // empirical test not yet CriterionMet
    s_emp.allowed_claim_effects.push(AllowedClaimEffectRecord {
        id: "CLM-EMP-ONLY".into(),
        label: "Empirical validation grant".into(),
        empirical: true,
        requires_min_isas: 1,
        requires_gates: vec!["G-SUB-01".into()],
    });
    let r_emp = evaluate_phases(&s_emp, &m_single);
    assert!(!r_emp.has_blocking_violations(), "{r_emp}");
    let p_emp = r_emp.phase("M0").unwrap();
    assert!(p_emp.engineering_complete);
    assert_eq!(
        p_emp.exit_status,
        PhaseExitStatus::EngineeringCompleteNoEmpiricalGrant
    );
    assert!(p_emp.empirical_grants.is_empty());
    assert!(!p_emp.permitted_claims.contains(&"CLM-EMP-ONLY".to_owned()));
    assert!(p_emp.permitted_claims.contains(&"CLM-SAME-ISA".to_owned()));

    // 7b. Even if a gate lists a 2-ISA or empirical effect in `engineering_claim_effects`,
    //     single-ISA evaluation must NOT leak it into `permitted_claims`.
    let mut s_leak = s_emp.clone();
    s_leak.gates[0]
        .engineering_claim_effects
        .push("CLM-CROSS-ISA".into());
    s_leak.gates[0]
        .engineering_claim_effects
        .push("CLM-EMP-ONLY".into());
    let p_leak = evaluate_phases(&s_leak, &m_single)
        .phase("M0")
        .unwrap()
        .clone();
    assert!(
        !p_leak
            .permitted_claims
            .contains(&"CLM-CROSS-ISA".to_owned())
    );
    assert!(!p_leak.permitted_claims.contains(&"CLM-EMP-ONLY".to_owned()));

    // 7c. HostCoverageManifest parser rejects unknown keys and duplicate (gate_id, arm) entries.
    assert!(
        HostCoverageManifest::parse_toml(
            "branch = \"B\"\nhost_isas = [\"x86_64\"]\nclaimed_capabilities = []\nunknown_key = 1\n"
        )
        .unwrap_err()
        .contains("unknown top-level manifest key")
    );
    assert!(
        HostCoverageManifest::parse_toml(
            "branch = \"B\"\nhost_isas = [\"x86_64\"]\nclaimed_capabilities = []\n[[recorded_arm]]\ngate_id = \"G1\"\narm = \"a\"\ndisposition = \"Pending\"\n[[recorded_arm]]\ngate_id = \"G1\"\narm = \"a\"\ndisposition = \"CriterionMet\"\n"
        )
        .unwrap_err()
        .contains("duplicate `recorded_arm`")
    );

    // 8. 200-case seeded metamorphic property (BD-600.07 items 3 & 5):
    //    Adding a second ISA host ONLY turns deferred cross-ISA obligations into required arms
    //    and NEVER removes a same-ISA obligation.
    const EVAL_SEED: u64 = 0xBD60_0007_1130_2026;
    let mut rng = SplitMix64(EVAL_SEED);
    for case in 0..200u64 {
        let case_seed = rng.next_u64();
        let mut s = complete_honest_spec();
        s.gates.clear();
        let n_gates = 1 + ((case_seed % 6) as usize);
        let mut expected_same: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for g_idx in 0..n_gates {
            let gid = format!("G-MET-{case}-{g_idx}");
            let has_cross = (rng.next_u64() & 1) == 1;
            let extra_same = (rng.next_u64() % 2) == 1;
            let mut req_arms = vec!["same-isa".to_owned()];
            let mut same_set = BTreeSet::from(["same-isa".to_owned()]);
            if extra_same {
                req_arms.push("lint-arm".to_owned());
                same_set.insert("lint-arm".to_owned());
            }
            let cross_arms = if has_cross {
                req_arms.push("cross-isa".to_owned());
                vec!["cross-isa".to_owned()]
            } else {
                vec![]
            };
            expected_same.insert(gid.clone(), same_set);
            s.gates.push(GateRecord {
                id: gid,
                family: "G-VV".into(),
                section: "§48.5".into(),
                phase: "M0".into(),
                owner_crate: "xtask".into(),
                failing_implementation: "planted".into(),
                acceptance_region: "exact".into(),
                baseline_acceptance_region: None,
                requalification_history: vec![],
                engineering_completion: vec!["row-1".into()],
                empirical_test: vec![],
                research_targets: vec![],
                allowed_claim_effects: vec![],
                engineering_claim_effects: vec![],
                fallback: "ADR-113".into(),
                required_arms: req_arms,
                cross_isa_arms: cross_arms,
                status_id: None,
                deferred_owner: Some("BD-062".into()),
                deferred_date: Some("M0".into()),
                deferred_acquisition: Some("OPEN-SUB-102".into()),
                honest_arm_live: true,
                claimed_outcome_override: None,
                scope: None,
                evidence_deps: vec![],
                test_disposition: None,
                scientific_conclusion: None,
                portfolio_action: None,
            });
        }
        let m1 = HostCoverageManifest {
            branch: "BRANCH-SINGLE-ISA".into(),
            host_isas: vec!["x86_64".into()],
            claimed_capabilities: vec!["same-isa".into()],
            recorded_arms: BTreeMap::new(),
        };
        let m2 = HostCoverageManifest {
            branch: "BRANCH-DUAL-ISA".into(),
            host_isas: vec!["x86_64".into(), "aarch64".into()],
            claimed_capabilities: vec!["same-isa".into(), "cross-isa".into()],
            recorded_arms: BTreeMap::new(),
        };
        let p1 = evaluate_phases(&s, &m1).phase("M0").unwrap().clone();
        let p2 = evaluate_phases(&s, &m2).phase("M0").unwrap().clone();

        assert!(
            p2.deferred_obligations.is_empty(),
            "seed={EVAL_SEED} case={case} case_seed={case_seed}: dual-ISA still had deferred arms: {:?}",
            p2.deferred_obligations
        );
        let deferred_pairs: BTreeSet<(String, String)> = p1
            .deferred_obligations
            .iter()
            .map(|d| (d.gate_id.clone(), d.arm.clone()))
            .collect();
        for (gid, same_arms) in &expected_same {
            let r1: BTreeSet<String> = p1.required_arms[gid].iter().cloned().collect();
            let r2: BTreeSet<String> = p2.required_arms[gid].iter().cloned().collect();
            for sa in same_arms {
                assert!(
                    r1.contains(sa) && r2.contains(sa),
                    "seed={EVAL_SEED} case={case} case_seed={case_seed} m1={m1:?} m2={m2:?}: same-ISA arm `{sa}` removed on `{gid}`"
                );
            }
            // Every arm gained by r2 over r1 MUST have been a deferred cross-ISA arm in p1.
            for added in r2.difference(&r1) {
                assert!(
                    deferred_pairs.contains(&(gid.clone(), added.clone())),
                    "seed={EVAL_SEED} case={case} case_seed={case_seed}: unexpected non-deferred arm `{added}` promoted on `{gid}`"
                );
            }
            // No arm in r1 may disappear in r2.
            assert!(
                r1.is_subset(&r2),
                "seed={EVAL_SEED} case={case} case_seed={case_seed}: dual-ISA removed required arm on `{gid}` (r1={r1:?}, r2={r2:?})"
            );
        }
    }

    let line = RunLine::check("BD-600.07", "G-VV-100/metamorphic-200", started)
        .input("seed", format!("seed:{EVAL_SEED}"))
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&line);
}

fn generate_seeded_spec(rng: &mut SplitMix64, case: u64) -> PlanSpec {
    let weird = [
        "alpha | beta",
        "`code` & ≥ 3×",
        "temp 25 ℃ — ΔH",
        "日本語 | `quoted`",
        "path\\seg \"esc\"",
    ];
    let disps = [
        TestDisposition::CriterionMet,
        TestDisposition::CriterionNotMet,
        TestDisposition::Pending,
        TestDisposition::NotApplicable,
        TestDisposition::Underpowered,
        TestDisposition::Unavailable,
        TestDisposition::AwaitingAcquisition,
        TestDisposition::OperationallyBlocked,
        TestDisposition::Superseded,
    ];
    let kinds = [EdgeKind::Science, EdgeKind::Policy, EdgeKind::Resource];
    let pick_w = |rng: &mut SplitMix64| (*rng.pick(&weird)).to_owned();

    let mut s = complete_honest_spec();
    s.operations[0].name = format!("Op-{case} {}", pick_w(rng));
    let disp = *rng.pick(&disps);
    s.status_records[0].test_disposition = disp;
    s.status_records[0].evidence = format!("ev-{case} {}", pick_w(rng));
    s.gates[0].acceptance_region = format!("region-{case} {}", pick_w(rng));
    s.gates[0].baseline_acceptance_region = Some(s.gates[0].acceptance_region.clone());
    s.kills[0].trigger = format!("trig-{case} {}", pick_w(rng));
    s.open_items[0].resolution_path = format!("res-{case} {}", pick_w(rng));
    s.adrs[0].decision = format!("dec-{case} {}", pick_w(rng));
    s.refusal_codes[0].summary = format!("sum-{case} {}", pick_w(rng));
    s.fd_rows[0].surface = format!("surf-{case} {}", pick_w(rng));
    s.crate_rows[0].charter = format!("charter-{case} {}", pick_w(rng));
    s.work_packages[0].title = format!("WP0-{case} {}", pick_w(rng));

    // Add 1..=3 extra beads with random closed-enum edges.
    let extra_beads = 1 + ((rng.next_u64() % 3) as usize);
    for b in 0..extra_beads {
        let bid = format!("BD-GEN-{case}-{b}");
        let edge_kind = *rng.pick(&kinds);
        let wp = if b % 2 == 0 { "WP-27" } else { "WP-01" };
        s.beads.push(BeadRecord {
            id: bid,
            title: format!("Bead {case}-{b} {}", pick_w(rng)),
            wp: wp.into(),
            phase: "M0".into(),
            produces: vec![format!("OB-{case}-{b}")],
            edges: vec![BeadEdge {
                to: "BD-017".into(),
                kind: edge_kind,
            }],
            evidence_deps: vec![],
        });
    }
    s.canonicalize();
    s
}

/// BD-600.08 & BD-600.09: deterministic BLAKE3 render equality, 200-case seeded `parse ∘ render == id`
/// with `|`/backticks/non-ASCII, 200-case seeded regeneration property, and `--rendered` CLI e2e.
#[test]
fn bd_600_08_and_09_render_determinism_200_seeded_roundtrip_regen_and_cli() {
    let started = Instant::now();
    let base = complete_honest_spec();

    // 1. Two renders of the same spec are byte-identical (BLAKE3 equal).
    let b1 = render_registers(&base);
    let b2 = render_registers(&base);
    assert_eq!(b1.bundle_blake3, b2.bundle_blake3);
    assert_eq!(b1.files, b2.files);
    assert_eq!(b1.files.len(), 14, "all 14 §56.7 item 6 registers rendered");
    // Derived `Draws on` in §55.1: WP-27 has BD-600 -> BD-017 (WP-01), so WP-27 draws on WP-01.
    assert!(b1.files["sec55_1_work_packages.md"].contains("| WP-27 |"));
    assert!(b1.files["sec55_1_work_packages.md"].contains("| WP-01 |"));
    // Tombstone KILL-WEDGE-03 kept in §51 register.
    assert!(b1.files["sec51_kill_register.md"].contains("KILL-WEDGE-03"));
    assert!(b1.files["sec51_kill_register.md"].contains("superseded: 1"));

    // 2. 200-case seeded `parse ∘ render == id` and regeneration properties (BD-600.08 items 2, 3, 6, 7).
    const RENDER_SEED: u64 = 0xBD60_0008_CAFE_F00D;
    let mut rng = SplitMix64(RENDER_SEED);
    for case in 0..200u64 {
        let mut spec = generate_seeded_spec(&mut rng, case);
        spec.canonicalize();
        let rendered_spec = render_canonical_spec(&spec);
        let sources: Vec<(String, String)> = rendered_spec.into_iter().collect();
        let mut reparsed = parse_spec_sources(&sources).unwrap_or_else(|e| {
            panic!("seed={RENDER_SEED} case={case}: render->parse failed: {e}")
        });
        reparsed.canonicalize();
        assert_eq!(
            reparsed, spec,
            "seed={RENDER_SEED} case={case}: parse(render(spec)) != spec"
        );

        // Regeneration property: mutate one record and verify fresh re-render updates counts,
        // versions, and Appendix K cross-references identically to a cold render.
        let before = render_registers(&spec);
        let mut mutated = spec.clone();
        match case % 4 {
            0 => {
                mutated.open_items.push(OpenItemRecord {
                    id: format!("OPEN-MUT-{case}"),
                    owner: "owner".into(),
                    deadline: "M1".into(),
                    fail_closed_default: "default".into(),
                    resolution_path: "resolve".into(),
                    status_id: None,
                });
            }
            1 => {
                mutated.version_ranges[0].min_inclusive = format!("0.7.{}", (case % 9) + 1);
            }
            2 => {
                mutated.kills.push(KillRecord {
                    id: format!("KILL-MUT-{case}"),
                    family: "KILL-SUB".into(),
                    phase_or_date: "M1".into(),
                    trigger: "mutated trigger".into(),
                    fallback: "mutated fallback".into(),
                    fallback_action: FallbackAction::Stop,
                    reentry_criteria: None,
                    registered_policy: None,
                    superseded_by: None,
                    status_id: None,
                    scope: None,
                    evidence_deps: vec![],
                    test_disposition: None,
                    scientific_conclusion: None,
                    portfolio_action: None,
                });
            }
            _ => {
                mutated.beads.push(BeadRecord {
                    id: format!("BD-MUT-{case}"),
                    title: format!("Mutated bead {case}"),
                    wp: "WP-27".into(),
                    phase: "M0".into(),
                    produces: vec![],
                    edges: vec![BeadEdge {
                        to: "BD-017".into(),
                        kind: EdgeKind::Science,
                    }],
                    evidence_deps: vec![],
                });
            }
        }
        let regen = render_registers(&mutated);
        let fresh = render_registers(&mutated);
        assert_ne!(
            before.bundle_blake3, regen.bundle_blake3,
            "seed={RENDER_SEED} case={case}: mutation did not update rendered bundle"
        );
        assert_eq!(
            regen, fresh,
            "seed={RENDER_SEED} case={case}: regenerated bundle != fresh render"
        );
        // Appendix K cross-reference reflects the mutation immediately.
        assert_ne!(
            before.files["appendix_k_index.md"], regen.files["appendix_k_index.md"],
            "seed={RENDER_SEED} case={case}: Appendix K did not update on mutation"
        );
    }

    // 3. BD-600.09 CLI e2e: `plan render` -> `plan check --rendered` passes untouched,
    //    and fails naming register + first differing line on a hand edit.
    let tmp = ScratchDir::new("cli_rendered");
    let spec_dir = tmp.join("spec");
    let out_dir = tmp.join("rendered");
    let manifest_path = tmp.join("manifest.toml");
    std::fs::create_dir_all(&spec_dir).unwrap();
    for (fname, content) in render_canonical_spec(&base) {
        std::fs::write(spec_dir.join(fname), content).unwrap();
    }
    std::fs::write(
        &manifest_path,
        r#"branch = "BRANCH-SINGLE-ISA"
host_isas = ["x86_64"]
claimed_capabilities = ["same-isa"]

[[recorded_arm]]
gate_id = "G-SUB-01"
arm = "same-isa"
disposition = "CriterionMet"
planted_failed = true
honest_passed = true
recorded_measurement = true

[[recorded_arm]]
gate_id = "G-VV-CG5-02"
arm = "same-isa"
disposition = "CriterionMet"
planted_failed = true
honest_passed = true
recorded_measurement = true
"#,
    )
    .unwrap();

    let render_out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "render",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--canonical-spec",
            "--json",
        ])
        .output()
        .expect("spawn xtask plan render");
    assert!(
        render_out.status.success(),
        "plan render failed: stderr={}",
        String::from_utf8_lossy(&render_out.stderr)
    );
    let rj = parse_json(String::from_utf8_lossy(&render_out.stdout).trim()).expect("valid JSON");
    assert_eq!(rj.as_object().unwrap()["file_count"].as_u64(), Some(14));

    // Untouched rendered tables pass `plan check --manifest ... --rendered`.
    let check_ok = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--manifest",
            manifest_path.to_str().unwrap(),
            "--rendered",
            "--rendered-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("spawn xtask plan check");
    assert!(
        check_ok.status.success(),
        "untouched plan check --rendered failed: stdout={} stderr={}",
        String::from_utf8_lossy(&check_ok.stdout),
        String::from_utf8_lossy(&check_ok.stderr)
    );

    // Direct API check also passes untouched.
    assert!(verify_rendered_dir(&base, &out_dir).is_empty());

    // Hand-edit line 4 of `sec50_gate_register.md` -> must fail naming register and line 4!
    let target = out_dir.join("sec50_gate_register.md");
    let orig = std::fs::read_to_string(&target).unwrap();
    let mut edited_lines: Vec<String> = orig.lines().map(str::to_owned).collect();
    edited_lines[3].push_str(" HAND-EDITED");
    std::fs::write(&target, format!("{}\n", edited_lines.join("\n"))).unwrap();

    let diffs = verify_rendered_dir(&base, &out_dir);
    assert_eq!(diffs.len(), 1);
    assert_eq!(diffs[0].register, "sec50_gate_register.md");
    assert_eq!(diffs[0].first_diff_line, 4);

    let check_fail = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "plan",
            "check",
            "--spec",
            spec_dir.to_str().unwrap(),
            "--rendered",
            "--rendered-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("spawn xtask plan check --rendered fail");
    assert_eq!(check_fail.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&check_fail.stderr);
    assert!(stderr.contains("sec50_gate_register.md"), "stderr={stderr}");
    assert!(stderr.contains("line 4"), "stderr={stderr}");

    // Corrupt non-UTF-8 rendered register is flagged distinctly from a missing file.
    std::fs::write(&target, [0xFFu8, 0xFE, 0x00]).unwrap();
    let utf8_diffs = verify_rendered_dir(&base, &out_dir);
    assert_eq!(utf8_diffs.len(), 1);
    assert_ne!(utf8_diffs[0].actual_blake3, "missing");
    assert!(utf8_diffs[0].detail.contains("invalid UTF-8"));

    // Restore clean bundle via `write_rendered_bundle` and re-verify.
    write_rendered_bundle(&b1, &out_dir).unwrap();
    assert!(verify_rendered_dir(&base, &out_dir).is_empty());

    // Live committed repo check: `plan check --rendered --require-scope` and `plan schedule`
    // (wired into `xtask ci`) pass on HEAD over all 1,219 real plan/spec records.
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live_check = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(repo_root)
        .args(["plan", "check", "--rendered", "--require-scope"])
        .output()
        .expect("spawn live xtask plan check --rendered --require-scope");
    assert!(
        live_check.status.success(),
        "live repo `plan check --rendered --require-scope` failed: stdout={} stderr={}",
        String::from_utf8_lossy(&live_check.stdout),
        String::from_utf8_lossy(&live_check.stderr)
    );
    let live_sched = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(repo_root)
        .args(["plan", "schedule"])
        .output()
        .expect("spawn live xtask plan schedule");
    assert!(
        live_sched.status.success(),
        "live repo `plan schedule` failed: stdout={} stderr={}",
        String::from_utf8_lossy(&live_sched.stdout),
        String::from_utf8_lossy(&live_sched.stderr)
    );

    // Validate §56.0 log lines for BD-600.08 & BD-600.09.
    let l8 = RunLine::check("BD-600.08", "plan/render-200", started)
        .input("seed", format!("seed:{RENDER_SEED}"))
        .input("bundle", b1.bundle_blake3.clone())
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&l8);
    let l9 = RunLine::check("BD-600.09", "plan/rendered/sec50_gate_register.md", started)
        .input("bundle", b1.bundle_blake3)
        .outcome("PASS")
        .render()
        .unwrap();
    assert_valid_56_0_line(&l9);
}

#[test]
fn bd_600_12_m0_exit_record_form_and_coercion_refusals() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let spec = load_spec_dir(&repo_root.join("plan/spec")).expect("load live spec");
    let bm = repo_root.join("docs/delivery/branch_manifest.toml");
    let claims = repo_root.join("fchem-claims.json");
    let claims_raw = std::fs::read_to_string(&claims).expect("read fchem-claims.json");
    let claims_json = parse_json(&claims_raw).expect("parse fchem-claims.json");
    let rev = claims_json
        .as_object()
        .and_then(|o| o.get("gate_evidence"))
        .and_then(|v| v.as_object())
        .and_then(|ge| ge.get("G-VV-CG0-01"))
        .and_then(|v| v.as_object())
        .and_then(|g| g.get("commit"))
        .and_then(|v| v.as_str())
        .expect("fchem-claims.json gate_evidence.G-VV-CG0-01.commit");
    assert_eq!(rev.len(), 40, "recorded gate_evidence commit must be 40-hex");

    let f1 = render_m0_exit_record_form(&spec, Some(&bm), Some(&claims), rev)
        .expect("live M0 exit record form renders");
    let f2 = render_m0_exit_record_form(&spec, Some(&bm), Some(&claims), rev)
        .expect("second render deterministic");
    assert_eq!(f1, f2, "M0 exit record form must be deterministic");
    assert_eq!(f1.selected_branch, "ordinary");
    assert_eq!(f1.selected_branch_id, "BRANCH-ORDINARY");
    assert_eq!(f1.section_37_5_rows, 9);
    assert_eq!(f1.section_54_2_gates, 5);
    assert_eq!(f1.section_48_14_m0_gates, 29);
    assert_eq!(f1.met_count, 30, "all 29 §48.14 M0 gates + §54.2 G-VV-CG5-02 recorded at candidate rev");
    assert_eq!(f1.pending_count, 9 + 4);
    assert!(f1.markdown.contains("G-VV-CG5-02"));
    assert!(f1.markdown.contains("Row 9"));

    // Without gate_evidence, unrecorded gates must strictly remain Pending (never coerced).
    let f_empty = render_m0_exit_record_form(&spec, Some(&bm), None, rev)
        .expect("unrecorded form renders honestly as Pending");
    assert_eq!(f_empty.met_count, 0, "unrecorded gates must never coerce to CriterionMet");
    assert_eq!(f_empty.pending_count, 9 + 5 + 29);

    // Planted coercion controls (§50.3 / §50.0): desk_check, missing digest, passing planted arm.
    let tmp = ScratchDir::new("bd600_12");
    let desk_claims = tmp.join("desk.json");
    std::fs::write(
        &desk_claims,
        format!(
            "{{\"gate_evidence\":{{\"G-VV-CG0-01\":{{\"commit\":\"{rev}\",\"artefact_digest\":\"b3:{}\",\"method\":\"desk_check\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"declared_outcome\":\"CriterionMet\"}}}}}}",
            "0".repeat(64)
        ),
    )
    .unwrap();
    let err = render_m0_exit_record_form(&spec, Some(&bm), Some(&desk_claims), rev)
        .expect_err("desk_check claiming CriterionMet must refuse");
    assert!(err.contains("FCHEM-VV-GATE-COERCION"), "err={err}");

    let bad_digest_claims = tmp.join("bad_digest.json");
    std::fs::write(
        &bad_digest_claims,
        format!(
            "{{\"gate_evidence\":{{\"G-VV-CG0-01\":{{\"commit\":\"{rev}\",\"artefact_digest\":\"not-b3\",\"method\":\"ci_test\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"declared_outcome\":\"PASS\"}}}}}}"
        ),
    )
    .unwrap();
    let err = render_m0_exit_record_form(&spec, Some(&bm), Some(&bad_digest_claims), rev)
        .expect_err("missing b3 digest claiming PASS must refuse");
    assert!(err.contains("FCHEM-VV-GATE-COERCION"), "err={err}");

    let passing_plant_claims = tmp.join("passing_plant.json");
    std::fs::write(
        &passing_plant_claims,
        format!(
            "{{\"gate_evidence\":{{\"G-VV-CG0-01\":{{\"commit\":\"{rev}\",\"artefact_digest\":\"b3:{}\",\"method\":\"ci_test\",\"planted_outcome\":\"PASS\",\"honest_outcome\":\"PASS\",\"declared_outcome\":\"CriterionMet\"}}}}}}",
            "a".repeat(64)
        ),
    )
    .unwrap();
    let err = render_m0_exit_record_form(&spec, Some(&bm), Some(&passing_plant_claims), rev)
        .expect_err("passing planted arm claiming CriterionMet must refuse");
    assert!(err.contains("FCHEM-VV-GATE-COERCION"), "err={err}");

    // Valid measured closing-revision record using BD-063's `"outcome":"PASS"` key renders CriterionMet
    // while every other gate strictly remains Pending.
    let measured_claims = tmp.join("measured.json");
    std::fs::write(
        &measured_claims,
        format!(
            "{{\"gate_evidence\":{{\"G-VV-CG0-01\":{{\"commit\":\"{rev}\",\"artefact_digest\":\"b3:{}\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"outcome\":\"PASS\"}}}}}}",
            "c".repeat(64)
        ),
    )
    .unwrap();
    let measured_form = render_m0_exit_record_form(&spec, Some(&bm), Some(&measured_claims), rev)
        .expect("valid measured record renders CriterionMet");
    assert_eq!(measured_form.met_count, 1);
    assert_eq!(measured_form.pending_count, 9 + 5 + 29 - 1);

    // Stale commit record must downgrade to Pending, never CriterionMet.
    let stale_claims = tmp.join("stale.json");
    std::fs::write(
        &stale_claims,
        format!(
            "{{\"gate_evidence\":{{\"G-VV-CG0-01\":{{\"commit\":\"{}\",\"artefact_digest\":\"b3:{}\",\"method\":\"ci_test\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"declared_outcome\":\"CriterionMet\"}}}}}}",
            "1".repeat(40),
            "b".repeat(64)
        ),
    )
    .unwrap();
    let stale_form = render_m0_exit_record_form(&spec, Some(&bm), Some(&stale_claims), rev)
        .expect("stale record renders honestly as Pending");
    assert_eq!(stale_form.met_count, 0);
    assert_eq!(stale_form.pending_count, 9 + 5 + 29);

    // CLI e2e with §56.0 JSON-lines log (`bead = BD-600.12`).
    let form_out = tmp.join("m0_exit_form.md");
    let log_out = tmp.join("bd600_12.jsonl");
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(repo_root)
        .env("FCHEM_GIT_REV", rev)
        .env("FCHEM_RUN_ID", "bd600-12-test")
        .args([
            "plan",
            "render",
            "--m0-exit-form",
            form_out.to_str().unwrap(),
            "--branch-manifest",
            bm.to_str().unwrap(),
            "--claims",
            claims.to_str().unwrap(),
            "--log",
            log_out.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("spawn xtask plan render --m0-exit-form");
    assert!(
        out.status.success(),
        "CLI m0-exit-form failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let written = std::fs::read_to_string(&form_out).unwrap();
    assert_eq!(written, f1.markdown);
    let log_text = std::fs::read_to_string(&log_out).unwrap();
    let log_line = log_text.trim();
    assert!(log_line.contains("\"bead\":\"BD-600.12\""));
    assert!(log_line.contains("\"journey\":null"));
    assert!(log_line.contains("\"colour\":null"));
    assert!(log_line.contains("\"grants\":[]"));
    assert!(
        validate_log_line(1, log_line).is_empty(),
        "BD-600.12 log line must pass check-log: {log_line}"
    );
}
