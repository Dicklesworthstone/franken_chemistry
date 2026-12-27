//! BD-602.05: the §46.8 objects under OPEN-OWN-02's fail-closed default.
//!
//! Green proves that executing a campaign refuses `FCHEM-SUB-CAMPAIGN-UNAPPROVED` with §29.6's cause verbatim and a
//! fix naming OPEN-OWN-02's owner ruling and the attached dry-run report's digest; that the report carries
//! p10/p50/p90, the stopping criterion, the expected information and the budget gap; that a resubmission, a new job
//! id, a restart or a warm cache never resets or creates a budget; that a `ResumableStudy` resumes only from the
//! recorded checkpoint and only within the lineage's remaining envelope, refusing `FCHEM-SUB-CHECKPOINT-MISMATCH`
//! otherwise; and that its restart-equivalence reference is declared before the first attempt. It does not prove
//! anything about the post-ruling arm (`FCHEM-SUB-CAMPAIGN-BUDGET` is not emitted) or about `study.estimate` (M1).

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::Case;
use fchem_runtime::campaign::{
    CAMPAIGN_UNAPPROVED_CAUSE, Campaign, CampaignBudget, CampaignId, CampaignLedger, CampaignPlan,
    ExecutionAttempt, ExecutionGroup, ExecutionGroupId, RestartReference, ResumableStudy,
};
use fchem_runtime::currency::allocator::{Allocator, AttemptOutcome, AttemptReport, Share};
use fchem_runtime::currency::measure::ManualClock;
use fchem_runtime::currency::{CampaignEvent, ClockPrecision, Currency};
use fchem_runtime::{Envelope, FchemError, LineageId, RULE_1_1, RefusalCode, ResourceError};

fn hash(tag: &str) -> fs_blake3::ContentHash {
    fs_blake3::hash_bytes(tag.as_bytes())
}

fn campaign() -> Campaign {
    Campaign {
        id: CampaignId(hash("campaign")),
        budget: CampaignBudget {
            cpu_ticks: 20,
            ..CampaignBudget::default()
        },
        plan: CampaignPlan {
            per_attempt_cpu_samples: (1..=10).rev().collect(),
            attempts: 3,
            stopping_criterion: "conversion standard error below 0.01".to_owned(),
            expected_information: "the gel point to ±2 % conversion".to_owned(),
        },
    }
}

fn share(wall_ticks: u64) -> Share {
    Share {
        cores: 2,
        runnable_threads: 2,
        io_threads: 0,
        mem_bytes: 1 << 30,
        wall_ticks,
    }
}

fn manual(wall_s: u64) -> (Allocator, ManualClock, LineageId) {
    let clock = ManualClock::new();
    let alloc = Allocator::with_clock(Arc::new(clock.clone()));
    let l = LineageId(hash("study"));
    alloc.open_lineage(
        l,
        Envelope {
            wall: Duration::from_secs(wall_s),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    (alloc, clock, l)
}

#[test]
fn executing_a_campaign_refuses_unapproved_with_cause_fix_and_report() {
    let case = Case::new("BD-602.05", "campaign/unapproved");
    let c = campaign();
    let refused = c.execute();
    let Err(r) = refused else {
        case.check(false, "a refusal", "executed", None);
        unreachable!()
    };
    let code = r.refusal.code.as_str();
    case.check(
        code == "FCHEM-SUB-CAMPAIGN-UNAPPROVED",
        "FCHEM-SUB-CAMPAIGN-UNAPPROVED",
        code,
        Some(code),
    );
    case.check(
        r.refusal.reason.contains(CAMPAIGN_UNAPPROVED_CAUSE)
            && CAMPAIGN_UNAPPROVED_CAUSE == "a chained campaign before OPEN-OWN-02 admits one",
        "§29.6's cause verbatim",
        &r.refusal.reason,
        Some(code),
    );
    let digest = r.report.digest().to_hex();
    case.check(
        r.refusal
            .next_actions
            .first()
            .is_some_and(|f| f.contains("OPEN-OWN-02") && f.contains(&digest)),
        "a fix naming OPEN-OWN-02's ruling and the report digest",
        format!("{:?}", r.refusal.next_actions),
        Some(code),
    );
    case.check(
        *r.report == c.dry_run(),
        "the attached report is the dry run",
        format!("{:?}", r.report),
        Some(code),
    );
    case.pass(Some(code));
}

#[test]
fn the_dry_run_report_carries_quantiles_criterion_information_and_gap() {
    let case = Case::new("BD-602.05", "campaign/dry_run");
    let r = campaign().dry_run();
    // Nearest rank over 1..=10: p10 = 1, p50 = 5, p90 = 9; times 3 attempts. Gap = p90 need − budget = 27 − 20.
    case.check(
        (r.cpu_need.p10, r.cpu_need.p50, r.cpu_need.p90) == (3, 15, 27) && r.budget_gap == 7,
        "p10 3, p50 15, p90 27, gap +7",
        format!("{r:?}"),
        None,
    );
    case.check(
        !r.stopping_criterion.is_empty() && !r.expected_information.is_empty(),
        "criterion and expected information carried",
        format!("{r:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_resubmission_or_new_job_id_cannot_reset_a_campaign_budget() {
    let case = Case::new("BD-602.05", "campaign/no_reset");
    let id = campaign().id;
    let mut ledger = CampaignLedger::default();
    ledger.attach(id, 1);
    let spent = ledger.spend(1, CampaignEvent::Attempt, 5);
    ledger.attach(id, 2);
    let after_new_id = ledger.spent(id);
    ledger.attach(id, 1);
    let after_resubmit = ledger.spent(id);
    let more = ledger.spend(2, CampaignEvent::Resume, 3);
    let free = ledger.spend(2, CampaignEvent::Checkpoint, 0);
    case.check(
        spent.is_ok()
            && after_new_id == 5
            && after_resubmit == 5
            && more.is_ok()
            && ledger.spent(id) == 8
            && free == Err(ResourceError::FreeEvent),
        "5 after a new id and a resubmission; 8 after a resume; no free checkpoint",
        format!("{after_new_id} {after_resubmit} {}", ledger.spent(id)),
        None,
    );
    case.pass(None);
}

#[test]
fn a_restart_or_warm_cache_creates_no_new_budget() {
    let case = Case::new("BD-602.05", "campaign/restart_same_budget");
    let (alloc, clock, l) = manual(3600);
    let group = ExecutionGroup::open(
        &alloc,
        ExecutionGroupId(hash("group")),
        l,
        RULE_1_1,
        ClockPrecision::SECOND,
    );
    let Ok(lease) = alloc.begin_attempt(
        l,
        fchem_runtime::currency::allocator::AttemptKind::First,
        share(60),
    ) else {
        unreachable!()
    };
    clock.advance(Duration::from_secs(40));
    let _ = alloc.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Failed));
    let created = group.restart(&alloc, RULE_1_1, ClockPrecision::SECOND);
    let warm = ExecutionGroup::open(&alloc, group.id, l, RULE_1_1, ClockPrecision::SECOND);
    let wall = alloc
        .contract(l)
        .map(|c| c.charge(Currency::ElapsedWall).value);
    case.check(
        !created
            && warm.lineage == l
            && wall == Ok(40)
            && alloc.remaining_wall_ticks(l) == Ok(3560),
        "the restarted group keeps its 40 s charge and 3560 s remaining",
        format!("created {created}, wall {wall:?}"),
        None,
    );
    let attempt = ExecutionAttempt::new(
        l,
        group.id,
        Envelope {
            mem_bytes: 64 << 30,
            cores: 32,
            wall: Duration::from_secs(10_000),
        },
    );
    case.check(
        attempt.envelope() == RULE_1_1,
        "an ExecutionAttempt's envelope never exceeds RULE 1.1",
        format!("{:?}", attempt.envelope()),
        None,
    );
    case.pass(None);
}

#[test]
fn a_matching_checkpoint_resumes_within_the_remaining_envelope() {
    let case = Case::new("BD-602.05", "campaign/resume_match");
    let (alloc, clock, l) = manual(100);
    let mut study = ResumableStudy::new(l, "residual below 1e-6");
    let declared = study.declare_reference(RestartReference::CheckpointFreeMultiSegment);
    let Ok(first) = study.begin_attempt(&alloc, share(60)) else {
        unreachable!()
    };
    clock.advance(Duration::from_secs(60));
    let _ = alloc.finish_attempt(first, AttemptReport::ended(AttemptOutcome::Cancelled));
    let id = study.record_checkpoint(b"saved state after segment 1");
    let resumed = study.resume(&alloc, b"saved state after segment 1", share(40));
    case.check(
        declared.is_ok() && study.checkpoint() == Some(id) && resumed.is_ok(),
        "the matching saved state resumes with the remaining 40 s",
        format!("{resumed:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_resume_past_the_remaining_envelope_is_refused() {
    let case = Case::new("BD-602.05", "campaign/resume_past_envelope");
    let (alloc, clock, l) = manual(100);
    let mut study = ResumableStudy::new(l, "residual below 1e-6");
    let _ = study.declare_reference(RestartReference::SingleRun);
    let Ok(first) = study.begin_attempt(&alloc, share(80)) else {
        unreachable!()
    };
    clock.advance(Duration::from_secs(80));
    let _ = alloc.finish_attempt(first, AttemptReport::ended(AttemptOutcome::Cancelled));
    study.record_checkpoint(b"state");
    let resumed = study.resume(&alloc, b"state", share(30));
    case.check(
        matches!(
            resumed,
            Err(FchemError::Resource(ResourceError::LineageExhausted {
                remaining: 20,
                ..
            }))
        ),
        "a 30 s resume with 20 s left is refused",
        format!("{resumed:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_mismatched_checkpoint_refuses_checkpoint_mismatch_with_cause_and_fix() {
    let case = Case::new("BD-602.05", "campaign/resume_mismatch");
    let (alloc, _clock, l) = manual(100);
    let mut study = ResumableStudy::new(l, "residual below 1e-6");
    let _ = study.declare_reference(RestartReference::SingleRun);
    let recorded = study.record_checkpoint(b"the real state");
    let resumed = study.resume(&alloc, b"a tampered state", share(10));
    let Err(FchemError::Refused(r)) = resumed else {
        case.check(false, "a refusal", format!("{resumed:?}"), None);
        unreachable!()
    };
    let code = r.code.as_str();
    case.check(
        r.code == RefusalCode::CheckpointMismatch
            && r.reason.contains(&recorded.to_hex())
            && !r.next_actions.is_empty()
            && r.next_actions.iter().all(|a| !a.is_empty()),
        "FCHEM-SUB-CHECKPOINT-MISMATCH with a cause naming the recorded identity and a fix",
        format!("{r:?}"),
        Some(code),
    );
    case.check(
        alloc.attempts(l).map(|a| a.len()) == Ok(0) && alloc.remaining_wall_ticks(l) == Ok(100),
        "nothing reserved or charged",
        format!("{:?}", alloc.remaining_wall_ticks(l)),
        Some(code),
    );
    case.pass(Some(code));
}

#[test]
fn an_undeclared_restart_reference_is_rejected_before_the_first_attempt() {
    let case = Case::new("BD-602.05", "campaign/reference_undeclared");
    let (alloc, _clock, l) = manual(100);
    let mut study = ResumableStudy::new(l, "residual below 1e-6");
    let undeclared = study.begin_attempt(&alloc, share(10));
    case.check(
        matches!(undeclared, Err(ResourceError::ReferenceUndeclared)),
        "no attempt before the reference kind is declared",
        format!("{undeclared:?}"),
        None,
    );
    let _ = study.declare_reference(RestartReference::SingleRun);
    let first = study.begin_attempt(&alloc, share(10));
    let late = study.declare_reference(RestartReference::CheckpointFreeMultiSegment);
    case.check(
        first.is_ok()
            && late == Err(ResourceError::ReferenceUndeclared)
            && study.reference() == Some(RestartReference::SingleRun),
        "the kind cannot change after the first attempt",
        format!("{late:?} {:?}", study.reference()),
        None,
    );
    case.pass(None);
}

#[test]
fn saturating_bucket_totals_never_overflow_or_reset_campaign_and_resource_charges() {
    use fchem_runtime::currency::{ResourceContract, StorageSink, TaskClass};

    let id = campaign().id;
    let half_plus_one = (u64::MAX / 2) + 1;

    // CampaignLedger::spent must saturate across event buckets instead of panicking or wrapping.
    let mut ledger = CampaignLedger::default();
    ledger.attach(id, 1);
    ledger
        .spend(1, CampaignEvent::Attempt, half_plus_one)
        .expect("attempt spend");
    ledger
        .spend(1, CampaignEvent::Checkpoint, half_plus_one)
        .expect("checkpoint spend");
    assert_eq!(ledger.spent(id), u64::MAX);

    // ResourceContract multi-bucket totals (KernelTasks, StorageBytes, CampaignBudget) must also saturate.
    let mut contract =
        ResourceContract::new(LineageId(hash("sat")), RULE_1_1, ClockPrecision::SECOND);
    contract.acquire_tasks(TaskClass::Execution, half_plus_one);
    contract.acquire_tasks(TaskClass::Blocking, half_plus_one);
    assert_eq!(contract.charge(Currency::KernelTasks).value, u64::MAX);

    contract.record_storage(StorageSink::Ledger, half_plus_one);
    contract.record_storage(StorageSink::Scratch, half_plus_one);
    assert_eq!(contract.charge(Currency::StorageBytes).value, u64::MAX);

    contract
        .spend_campaign(CampaignEvent::Attempt, half_plus_one)
        .expect("campaign attempt");
    contract
        .spend_campaign(CampaignEvent::Resume, half_plus_one)
        .expect("campaign resume");
    assert_eq!(contract.charge(Currency::CampaignBudget).value, u64::MAX);
}
