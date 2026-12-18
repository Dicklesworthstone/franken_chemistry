//! FW-60.02f. Hold the work fixed and change only its presentation or schedule.

use super::Case;

/// Mixed-radix enumeration. Ranks 0..n! visit every permutation once.
pub fn permute<T>(values: &mut [T], mut rank: usize) {
    for i in 0..values.len() {
        let choices = values.len() - i;
        values.swap(i, i + rank % choices);
        rank /= choices;
    }
    assert_eq!(rank, 0, "rank exceeds permutation space");
}

/// The second check is intentionally order-sensitive. A surviving plant is a failed test.
#[track_caller]
pub fn check(gate: &str, count: usize, mut variant: impl FnMut(usize) -> (bool, bool)) {
    let mut case = Case::new("BD-001", format!("FW-60.02/{gate}/null-variants"))
        .input_bytes("enumerator", include_bytes!("null.rs"));
    let mut first = None;
    let (mut alarms, mut planted) = (0, 0);
    for i in 0..count {
        let (accepted, plant_rejected) = variant(i);
        if !accepted {
            first.get_or_insert(i);
            alarms += 1;
        }
        planted += usize::from(plant_rejected);
    }
    case.field("variants", count.to_string())
        .field("false_alarms", alarms.to_string())
        .field("planted_false_alarms", planted.to_string());
    case.check(
        alarms == 0 && planted > 0,
        "all honest variants pass and the order-sensitive plant fires",
        format!("first false alarm {first:?}, planted alarms {planted}"),
        None,
    );
    case.pass(None);
}
