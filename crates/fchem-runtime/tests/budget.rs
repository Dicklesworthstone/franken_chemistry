//! BD-029.04: the §42.4 mapping and `outer.meet(inner)`, with seeded properties.
//!
//! Green proves the mapping's arithmetic and that asupersync's `Budget::meet` at the pinned rev is a
//! commutative, associative, idempotent, never-loosening meet whose nesting order does not matter, over 1,000
//! random budgets per property from the logged seed. It does not prove the runtime honours a deadline (that is
//! tests/enter.rs and tests/region.rs) or that `mem`/`cores` are enforced (BD-030, BD-602).

mod common;

use std::time::Duration;

use asupersync::{Budget, Time};
use common::{Case, SplitMix64, master_seed};
use fchem_runtime::budget::{
    RunBudgetInputs, VerbClass, duration_nanos, loosens, map_run_budget, meet, nest,
};
use fchem_runtime::{Envelope, RULE_1_1};

const CASES: u64 = 1_000;
const DEFAULT_SEED: u64 = 0x0F0C_4E11_B0D6_E7A5;

fn inputs() -> RunBudgetInputs {
    RunBudgetInputs {
        run_start: Time::from_secs(100),
        envelope: RULE_1_1,
        lineage_charged: Duration::ZERO,
        study_deadline: None,
        session_deadline: None,
        cost_estimate: None,
        verb: VerbClass::StudyRun,
    }
}

#[test]
fn deadline_is_the_minimum_of_the_three_terms() {
    let case = Case::new("BD-029.04", "runtime/budget/deadline_min");
    let mut i = inputs();
    let d = map_run_budget(&i).deadline;
    case.check(
        d == Some(Time::from_secs(3700)),
        "start + 3600 s",
        format!("{d:?}"),
        None,
    );
    i.study_deadline = Some(Time::from_secs(900));
    i.session_deadline = Some(Time::from_secs(1200));
    let d = map_run_budget(&i).deadline;
    case.check(
        d == Some(Time::from_secs(900)),
        "study 900 s",
        format!("{d:?}"),
        None,
    );
    i.session_deadline = Some(Time::from_secs(500));
    let d = map_run_budget(&i).deadline;
    case.check(
        d == Some(Time::from_secs(500)),
        "session 500 s",
        format!("{d:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_lineage_charge_reduces_the_remaining_wall() {
    let case = Case::new("BD-029.04", "runtime/budget/lineage_charge");
    let mut i = inputs();
    i.lineage_charged = Duration::from_secs(3000);
    let d = map_run_budget(&i).deadline;
    case.check(
        d == Some(Time::from_secs(700)),
        "start + 600 s",
        format!("{d:?}"),
        None,
    );
    i.lineage_charged = Duration::from_secs(4000);
    let d = map_run_budget(&i).deadline;
    case.check(
        d == Some(Time::from_secs(100)),
        "exhausted lineage: deadline = start",
        format!("{d:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn rule_1_1_is_16_gib_8_cores_3600_s() {
    let case = Case::new("BD-029.04", "runtime/budget/rule_1_1");
    let expected = Envelope {
        mem_bytes: 17_179_869_184,
        cores: 8,
        wall: Duration::from_secs(3600),
    };
    case.check(
        RULE_1_1 == expected,
        format!("{expected:?}"),
        format!("{RULE_1_1:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn meet_at_a_nesting_point_session_3600_study_600() {
    let case = Case::new("BD-029.04", "runtime/budget/nesting_point");
    let now = Time::from_secs(0);
    let session = Budget::new()
        .with_deadline(now.saturating_add_nanos(duration_nanos(Duration::from_secs(3600))));
    let study = Budget::new()
        .with_deadline(now.saturating_add_nanos(duration_nanos(Duration::from_secs(600))));
    let met = meet(session, study);
    case.check(
        met.deadline == Some(Time::from_secs(600)),
        "study 600 s",
        format!("{met:?}"),
        None,
    );
    case.check(
        nest([session, study]) == met,
        "nest = meet",
        format!("{:?}", nest([session, study])),
        None,
    );
    case.check(
        nest(std::iter::empty()) == Budget::INFINITE,
        "empty nest = INFINITE",
        "",
        None,
    );
    case.pass(None);
}

#[test]
fn cost_and_priority_come_from_the_estimate_and_verb() {
    let case = Case::new("BD-029.04", "runtime/budget/cost_priority");
    let mut i = inputs();
    i.cost_estimate = Some(5_000);
    i.verb = VerbClass::InteractiveRead;
    let b = map_run_budget(&i);
    case.check(
        b.cost_quota == Some(5_000),
        "cost 5000",
        format!("{b:?}"),
        None,
    );
    case.check(
        b.poll_quota == Budget::new().poll_quota,
        "default poll quota",
        format!("{b:?}"),
        None,
    );
    let order = VerbClass::InteractiveRead.priority() > VerbClass::StudyRun.priority()
        && VerbClass::StudyRun.priority() > VerbClass::Background.priority();
    case.check(
        order && b.priority == VerbClass::InteractiveRead.priority(),
        "interactive > study > background",
        b.priority,
        None,
    );
    case.pass(None);
}

#[test]
fn loosens_detects_each_field() {
    let case = Case::new("BD-029.04", "runtime/budget/loosens_detector");
    let base = Budget::new()
        .with_deadline(Time::from_secs(10))
        .with_cost_quota(5)
        .with_poll_quota(7);
    let looser = [
        base.with_deadline(Time::from_secs(11)),
        Budget {
            deadline: None,
            ..base
        },
        base.with_cost_quota(6),
        Budget {
            cost_quota: None,
            ..base
        },
        base.with_poll_quota(8),
        base.with_priority(base.priority - 1),
    ];
    case.check(!loosens(&base, &base), "equal is not looser", "", None);
    for (k, l) in looser.iter().enumerate() {
        case.check(
            loosens(&base, l),
            format!("variant {k} detected"),
            format!("{l:?}"),
            None,
        );
    }
    case.pass(None);
}

fn random_budget(rng: &mut SplitMix64) -> Budget {
    let deadline = match rng.below(4) {
        0 => None,
        _ => Some(Time::from_nanos(rng.below(10_000_000_000))),
    };
    let poll_quota = match rng.below(4) {
        0 => u32::MAX,
        _ => u32::try_from(rng.below(10_000)).unwrap_or(0),
    };
    let cost_quota = match rng.below(3) {
        0 => None,
        _ => Some(rng.below(1_000_000)),
    };
    let priority = u8::try_from(rng.below(256)).unwrap_or(0);
    Budget {
        deadline,
        poll_quota,
        cost_quota,
        priority,
    }
}

#[test]
fn meet_is_commutative_associative_idempotent_and_never_loosens() {
    let seed = master_seed(DEFAULT_SEED);
    let case = Case::new("BD-029.04", "runtime/budget/meet_lattice").seed(seed);
    let mut rng = SplitMix64::new(seed);
    for n in 0..CASES {
        let (a, b, c) = (
            random_budget(&mut rng),
            random_budget(&mut rng),
            random_budget(&mut rng),
        );
        let ctx = || format!("seed {seed:#x} case {n}: a={a:?} b={b:?} c={c:?}");
        case.check(meet(a, b) == meet(b, a), "commutative", ctx(), None);
        case.check(
            meet(meet(a, b), c) == meet(a, meet(b, c)),
            "associative",
            ctx(),
            None,
        );
        case.check(meet(a, a) == a, "idempotent", ctx(), None);
        let m = meet(a, b);
        case.check(
            !loosens(&a, &m) && !loosens(&b, &m),
            "never loosens either side",
            format!("{} m={m:?}", ctx()),
            None,
        );
        case.check(
            meet(Budget::INFINITE, a) == a,
            "INFINITE is the identity",
            ctx(),
            None,
        );
    }
    case.pass(None);
}

#[test]
fn nesting_order_does_not_change_the_result() {
    let seed = master_seed(DEFAULT_SEED) ^ 0xA5A5_A5A5_A5A5_A5A5;
    let case = Case::new("BD-029.04", "runtime/budget/nesting_order").seed(seed);
    let mut rng = SplitMix64::new(seed);
    for n in 0..CASES {
        let levels = [
            random_budget(&mut rng),
            random_budget(&mut rng),
            random_budget(&mut rng),
            random_budget(&mut rng),
        ];
        let reference = nest(levels);
        // Every rotation and the reversal of the four levels.
        let mut orders: Vec<[Budget; 4]> = (0..4)
            .map(|r| {
                let mut l = levels;
                l.rotate_left(r);
                l
            })
            .collect();
        let mut reversed = levels;
        reversed.reverse();
        orders.push(reversed);
        for order in orders {
            let got = nest(order);
            case.check(
                got == reference,
                format!("{reference:?}"),
                format!("seed {seed:#x} case {n}: {got:?} for {order:?}"),
                None,
            );
        }
    }
    case.pass(None);
}
