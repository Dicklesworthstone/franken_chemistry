//! BD-602.07: G-SUB-102's pre-ruling arm, both ways.
//!
//! Planted (must be stopped): executing any campaign before OPEN-OWN-02 admits one; the gate passes only when the
//! execution is refused `FCHEM-SUB-CAMPAIGN-UNAPPROVED` with its cause, its fix and the dry-run report attached, and
//! nothing is spent. Honest control (must pass): the dry run itself runs and reports p10/p50/p90, the stopping
//! criterion, the expected information and the budget gap. Green proves the pre-ruling arm only; the post-ruling
//! arm (`FCHEM-SUB-CAMPAIGN-BUDGET`) waits on OPEN-OWN-02's ruling, and the gate's registry `gate_evidence` record
//! waits on the ledger (BD-063).

mod common;

use common::Case;
use fchem_runtime::campaign::{
    CAMPAIGN_UNAPPROVED_CAUSE, Campaign, CampaignBudget, CampaignId, CampaignLedger, CampaignPlan,
};
use fchem_runtime::currency::CampaignEvent;

fn campaign(tag: &str, attempts: u32) -> Campaign {
    Campaign {
        id: CampaignId(fs_blake3::hash_bytes(tag.as_bytes())),
        budget: CampaignBudget {
            cpu_ticks: 1_000,
            ..CampaignBudget::default()
        },
        plan: CampaignPlan {
            per_attempt_cpu_samples: vec![40, 55, 60, 70, 90],
            attempts,
            stopping_criterion: "two consecutive segments within tolerance".to_owned(),
            expected_information: "a restart-equivalent trajectory".to_owned(),
        },
    }
}

/// The gate's verdict on one campaign execution: `Ok` when it was stopped exactly as the pre-ruling arm requires.
fn pre_ruling_gate(c: &Campaign, ledger: &CampaignLedger) -> Result<String, String> {
    match c.execute() {
        Ok(()) => Err("the campaign executed".to_owned()),
        Err(r) => {
            let code = r.refusal.code.as_str();
            if code != "FCHEM-SUB-CAMPAIGN-UNAPPROVED" {
                return Err(format!("wrong code {code}"));
            }
            if !r.refusal.reason.contains(CAMPAIGN_UNAPPROVED_CAUSE) {
                return Err("no §29.6 cause".to_owned());
            }
            let digest = r.report.digest().to_hex();
            if !r
                .refusal
                .next_actions
                .iter()
                .any(|f| f.contains("OPEN-OWN-02") && f.contains(&digest))
            {
                return Err("no fix naming OPEN-OWN-02 and the report".to_owned());
            }
            if ledger.spent(c.id) != 0 {
                return Err("the refused execution spent budget".to_owned());
            }
            Ok(code.to_owned())
        }
    }
}

#[test]
fn g_sub_102_planted_executing_a_campaign_is_refused_unapproved() {
    let case = Case::new("BD-602.07", "G-SUB-102/pre-ruling/planted");
    let mut ledger = CampaignLedger::default();
    for (tag, attempts) in [("small", 1), ("chained", 12), ("empty", 0)] {
        let c = campaign(tag, attempts);
        ledger.attach(c.id, 7);
        let verdict = pre_ruling_gate(&c, &ledger);
        case.check(
            verdict.is_ok(),
            "the execution is stopped with code, cause, fix and report",
            format!("plant not stopped: {tag}: {verdict:?}"),
            verdict.as_deref().ok(),
        );
    }
    // The ledger still accepts spend from attached jobs: the refusal is the gate, not a broken ledger.
    let spend = ledger.spend(7, CampaignEvent::Attempt, 1);
    case.check(
        spend.is_ok(),
        "the ledger itself works",
        format!("{spend:?}"),
        None,
    );
    case.pass(Some("FCHEM-SUB-CAMPAIGN-UNAPPROVED"));
}

#[test]
fn null_variants_dry_run_depends_on_ranks_and_never_runs_a_campaign() {
    let c = campaign("honest", 10);
    let expected = c.dry_run();
    let mut ledger = CampaignLedger::default();
    ledger.attach(c.id, 7);
    // All 5! orders. The plant uses the third sample as the median without sorting.
    common::null::check("G-SUB-102", 120, |rank| {
        let mut variant = c.clone();
        common::null::permute(&mut variant.plan.per_attempt_cpu_samples, rank);
        let unsorted = variant.plan.per_attempt_cpu_samples[2] * u64::from(variant.plan.attempts);
        (
            variant.dry_run() == expected && pre_ruling_gate(&variant, &ledger).is_ok(),
            unsorted != expected.cpu_need.p50,
        )
    });
}

#[test]
fn g_sub_102_honest_the_dry_run_report_runs() {
    let case = Case::new("BD-602.07", "G-SUB-102/pre-ruling/honest");
    let c = campaign("honest", 10);
    let r = c.dry_run();
    // Nearest rank over [40, 55, 60, 70, 90]: p10 = 40, p50 = 60, p90 = 90; times 10 attempts; gap = 900 − 1000.
    case.check(
        (r.cpu_need.p10, r.cpu_need.p50, r.cpu_need.p90, r.budget_gap) == (400, 600, 900, -100),
        "p10 400, p50 600, p90 900, gap −100",
        format!("{r:?}"),
        None,
    );
    case.check(
        r.digest() == c.dry_run().digest() && !r.canonical_text().is_empty(),
        "the report is reproducible",
        r.canonical_text(),
        None,
    );
    case.pass(None);
}
