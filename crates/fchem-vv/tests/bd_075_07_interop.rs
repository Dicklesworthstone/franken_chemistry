//! BD-075.07, check 1 (R1P-040): the runner slots BD-601 declares match the grants BD-602's allocator issues
//! (§46.8, §54.16).
//!
//! Both sides are the owners' code. `registries/capacity.toml` gives the slots of each scenario and the operations that
//! need a qualified runner. A `HostLedger` over that many qualified slots, with a live `Allocator`, admits what it can.
//! `xtask`'s `reconcile_grants` then matches the admitted operations to the grants the allocator issued.
//!
//! Green proves: in every scenario the allocator grants exactly the declared slots (none in the active one) and refuses
//! the next operation; a slot freed by a finished attempt takes a retry under its own grant; an operation claimed
//! without a grant, and a host that grants more slots than declared, fail and name both sides; two declared runners need
//! a recorded capacity authority, which does not exist at M0 (OPEN-SUB-100/170). Green does NOT prove that any real host
//! is qualified (the host here is a record), or that an operation ran.

use fchem_runtime::currency::ClockPrecision;
use fchem_runtime::currency::allocator::{Allocator, Share};
use fchem_runtime::host::{
    AggregateGrant, CapacityAuthority, HostAdmission, HostCapacity, HostLedger, JobId, JobRequest,
    RecordSlots, Slot, SlotId,
};
use fchem_runtime::{LineageId, RULE_1_1, ResourceError};
use fchem_vv::harness::log::{LogLine, b3, git_rev};
use std::path::Path;
use std::time::Instant;
use xtask::plan::capacity::{CapacityRegistry, ScenarioKind, build_scenario_inputs};
use xtask::plan::grants::{
    CapturedGrant, GrantFault, GrantLedger, GrantReport, LiveOperation, reconcile_grants,
};

const RUNNER: &str = "qualified_linux_runner";
const CORES: u16 = RULE_1_1.cores;
const SCENARIOS: [ScenarioKind; 3] = [
    ScenarioKind::Base,
    ScenarioKind::Stress,
    ScenarioKind::Optimistic,
];

/// The declared registry, its operations cut to the ones that need a runner, and each of those to that demand (an
/// allocator grants compute, not the agent the same operation needs).
fn registry() -> (String, CapacityRegistry) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries/capacity.toml");
    let text = std::fs::read_to_string(&path).expect("registries/capacity.toml");
    let mut reg = CapacityRegistry::parse_toml(&text).expect("the capacity registry parses");
    for bead in &mut reg.bead_capacities {
        bead.operations.retain(|o| o.demand.contains_key(RUNNER));
        for operation in &mut bead.operations {
            operation.demand.retain(|resource, _| resource == RUNNER);
        }
    }
    (text, reg)
}

fn operations(reg: &CapacityRegistry) -> Vec<String> {
    let all = reg.bead_capacities.iter().flat_map(|b| &b.operations);
    all.map(|o| o.id.clone()).collect()
}

/// A host with `qualified` eight-core slots and, last, one unqualified slot: the workers used at M0.
struct Host {
    allocator: Allocator,
    ledger: HostLedger,
    scheduler: RecordSlots,
    unqualified: u32,
    grants: Vec<CapturedGrant>,
    live: Vec<LiveOperation>,
}

impl Host {
    fn new(qualified: u32, authority: bool) -> Self {
        let slot = |id: u32| Slot {
            id: SlotId(id),
            qualified: id < qualified,
            cores: CORES,
        };
        let capacity = HostCapacity {
            host: "declared-runners".to_owned(),
            slots: (0..=qualified).map(slot).collect(),
            aggregate: AggregateGrant {
                cores: (qualified + 1) * u32::from(CORES),
                mem_bytes: 1 << 40,
                kernel_tasks: 1 << 16,
                service_overhead_cores: 0,
            },
            authority: authority.then(|| CapacityAuthority {
                approved_by: "fixture operator".to_owned(),
                record: fs_blake3::hash_bytes(b"fixture capacity authority"),
            }),
        };
        Self {
            allocator: Allocator::new(),
            ledger: HostLedger::new(capacity),
            scheduler: RecordSlots::default(),
            unqualified: qualified,
            grants: Vec::new(),
            live: Vec::new(),
        }
    }

    /// Ask for `slot` for one attempt of `operation`, held during `hour`. A grant is captured as issued.
    fn ask(
        &mut self,
        operation: &str,
        attempt: u32,
        slot: u32,
        hour: u32,
    ) -> Result<HostAdmission, ResourceError> {
        let root = LineageId(fs_blake3::hash_bytes(operation.as_bytes()));
        self.allocator
            .open_lineage(root, RULE_1_1, ClockPrecision::SECOND);
        let request = JobRequest {
            job: JobId(u64::from(slot)),
            root,
            slot: SlotId(slot),
            share: Share {
                cores: CORES,
                runnable_threads: CORES,
                io_threads: 0,
                mem_bytes: 8 << 30,
                wall_ticks: 60,
            },
        };
        let admission = self
            .ledger
            .admit(&self.allocator, &mut self.scheduler, &request)?;
        let host = self.ledger.capacity().host.clone();
        self.live.push(LiveOperation {
            operation: operation.to_owned(),
            attempt,
            host: host.clone(),
        });
        self.grants.push(CapturedGrant {
            id: format!("grant-{}", admission.grant.id.0),
            operation: operation.to_owned(),
            attempt,
            host,
            revision: git_rev(),
            resource: RUNNER.to_owned(),
            slots: 1,
            start: hour,
            finish: hour + 1,
        });
        Ok(admission)
    }

    fn finish(&mut self, admission: &HostAdmission) {
        self.ledger
            .retire(&self.allocator, &mut self.scheduler, admission.job);
    }

    fn captured(&self) -> GrantLedger {
        GrantLedger {
            revision: git_rev(),
            operations: self.live.clone(),
            grants: self.grants.clone(),
        }
    }
}

/// The comparison check 1 makes. A disagreement names both sides.
fn agree(
    scenario: ScenarioKind,
    declared: u32,
    held: usize,
    report: &GrantReport,
) -> Result<(), String> {
    if report.ok() && usize::try_from(declared) == Ok(held) {
        return Ok(());
    }
    Err(format!(
        "{}: the schedule declares {declared} runner slot(s), the allocator holds {held} grant(s): {}",
        scenario.as_str(),
        report.to_json()
    ))
}

fn log(text: &str, stage: String, started: Instant, report: &GrantReport) {
    let line = LogLine::check("BD-075.07", stage, started)
        .input("registries/capacity.toml", b3(text.as_bytes()))
        .extra("reconciliation", report.to_json());
    println!("{}", line.render().expect("a conformant line"));
}

#[test]
fn declared_runner_slots_match_the_allocators_live_grants() {
    let (text, reg) = registry();
    let operations = operations(&reg);
    for scenario in SCENARIOS {
        let started = Instant::now();
        let slots = build_scenario_inputs(&reg, scenario, 0, false).slots;
        let declared = slots[RUNNER];
        assert!(
            operations.len() > declared as usize,
            "one operation more than the slots, so that a refusal is seen"
        );
        let mut host = Host::new(declared, true);
        let mut admitted = Vec::new();
        for (operation, slot) in operations.iter().zip(0..declared) {
            let admission = host.ask(operation, 1, slot, 0);
            admitted.push(admission.unwrap_or_else(|e| panic!("{operation}, slot {slot}: {e:?}")));
        }
        // The next operation has only the unqualified slot, which the host ledger never grants.
        let next = &operations[declared as usize];
        let refused = host.ask(next, 1, host.unqualified, 0);
        assert!(
            matches!(refused, Err(ResourceError::HostCapacityWithheld(_))),
            "{next}: {refused:?}"
        );
        let report = reconcile_grants(&reg, &slots, &host.captured());
        assert_eq!(
            agree(scenario, declared, host.ledger.live().len(), &report),
            Ok(())
        );
        assert_eq!(
            (report.claimed, report.unmatched_grants.len()),
            (declared as usize, 0)
        );

        // A finished attempt frees its slot, and the retry holds a grant of its own in the next hour.
        if let Some(first) = admitted.first() {
            host.finish(first);
            host.ask(&operations[0], 2, first.slot.0, 1)
                .expect("the freed slot takes the retry");
            let retried = reconcile_grants(&reg, &slots, &host.captured());
            assert_eq!(
                agree(scenario, declared, host.ledger.live().len(), &retried),
                Ok(())
            );
        }
        let stage = format!("g-wedge-00/interop/1/{}", scenario.as_str());
        log(&text, stage, started, &report);
    }
    let active = build_scenario_inputs(&reg, ScenarioKind::Base, 0, false);
    assert_eq!(
        (active.slots[RUNNER], active.linux_runner_available),
        (0, false),
        "no runner is qualified in the active scenario"
    );
}

#[test]
fn a_slot_without_a_grant_and_a_grant_beyond_the_declared_slots_fail() {
    let (_, reg) = registry();
    let operations = operations(&reg);
    for scenario in SCENARIOS {
        let slots = build_scenario_inputs(&reg, scenario, 0, false).slots;
        let declared = slots[RUNNER];

        // An operation claimed live that the allocator never granted.
        let mut host = Host::new(declared, true);
        for (operation, slot) in operations.iter().zip(0..declared) {
            host.ask(operation, 1, slot, 0).expect("a declared slot");
        }
        let mut claimed = host.captured();
        let ungranted = &operations[declared as usize];
        claimed.operations.push(LiveOperation {
            operation: ungranted.clone(),
            attempt: 1,
            host: "declared-runners".to_owned(),
        });
        let report = reconcile_grants(&reg, &slots, &claimed);
        let fault = match declared {
            0 => GrantFault::NoCapacity,
            _ => GrantFault::Absent,
        };
        let found: Vec<_> = report
            .offences
            .iter()
            .map(|o| (&o.operation, o.fault))
            .collect();
        assert_eq!(found, [(ungranted, fault)], "{}", scenario.as_str());
        let both = agree(scenario, declared, host.ledger.live().len(), &report).unwrap_err();
        assert!(
            both.contains(&format!("declares {declared} runner")) && both.contains(ungranted),
            "{both}"
        );

        // A host record with one slot more than the schedule declares: the allocator grants it, the check refuses it.
        let mut wide = Host::new(declared + 1, true);
        for (operation, slot) in operations.iter().zip(0..=declared) {
            wide.ask(operation, 1, slot, 0)
                .expect("a slot of the wider record");
        }
        let report = reconcile_grants(&reg, &slots, &wide.captured());
        assert!(!report.ok(), "{}: {report:?}", scenario.as_str());
        let both = agree(scenario, declared, wide.ledger.live().len(), &report).unwrap_err();
        assert!(
            both.contains(&format!("holds {} grant", declared + 1)),
            "{both}"
        );
    }
}

/// The optimistic scenario's second runner is not available on today's record: the ceiling is one eight-core run until
/// an authority is recorded.
#[test]
fn two_declared_runners_need_a_recorded_capacity_authority() {
    let (_, reg) = registry();
    let operations = operations(&reg);
    let declared = build_scenario_inputs(&reg, ScenarioKind::Optimistic, 0, false).slots[RUNNER];
    assert_eq!(declared, 2, "the optimistic scenario declares two runners");
    let mut host = Host::new(declared, false);
    host.ask(&operations[0], 1, 0, 0)
        .expect("one run fits the default ceiling");
    let second = host.ask(&operations[1], 1, 1, 0);
    assert!(
        matches!(&second, Err(ResourceError::HostCapacityWithheld(why)) if why.contains("no recorded capacity authority")),
        "{second:?}"
    );
}
