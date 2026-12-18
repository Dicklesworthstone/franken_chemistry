//! FW-60.05. Exercise the streaming and whole-sequence paths to the same
//! history. A segment repeated at a join is still two exposures.
mod support;

use fchem_specimen::ExposureHistory;
use support::{Rng, case_seed, make::random_history, master_seed};

fn append(a: &ExposureHistory, b: &ExposureHistory) -> ExposureHistory {
    b.segments()
        .iter()
        .cloned()
        .fold(a.clone(), ExposureHistory::then)
}

#[test]
fn history_concatenation_and_order() {
    let seed = master_seed(0x6005_0000_0001);
    let mut reversals = 0;
    let mut dropped = 0;
    let mut palindromes = 0;
    for i in 0..512 {
        let mut rng = Rng::new(case_seed(seed, i));
        let a = random_history(&mut rng, 0, 4);
        let b = random_history(&mut rng, 1, 4);
        let mut c = random_history(&mut rng, 0, 4);
        if i % 3 == 0 {
            c = ExposureHistory::new(vec![b.segments().last().unwrap().clone()]);
        }
        let left = append(&append(&a, &b), &c);
        let right = append(&a, &append(&b, &c));
        let flat = ExposureHistory::new([a.segments(), b.segments(), c.segments()].concat());
        for joined in [left, right] {
            assert_eq!(joined.segments(), flat.segments(), "seed={seed} case={i}");
            assert_eq!(joined.id(), flat.id(), "seed={seed} case={i}");
        }
        let mut reverse = flat.segments().to_vec();
        reverse.reverse();
        let reversed = ExposureHistory::new(reverse);
        if flat.segments() == reversed.segments() {
            assert_eq!(flat.id(), reversed.id());
            palindromes += 1;
        } else {
            assert_ne!(flat.id(), reversed.id(), "seed={seed} case={i}");
            // A planted identity based on total duration would pool this pair.
            assert_eq!(
                flat.total_duration_s().unwrap(),
                reversed.total_duration_s().unwrap()
            );
            reversals += 1;
        }
        // A planted chunk reader coalesces consecutive identical exposures.
        let mut coalesced = flat.segments().to_vec();
        coalesced.dedup();
        if coalesced.len() != flat.len() {
            assert_ne!(ExposureHistory::new(coalesced).id(), flat.id());
            dropped += 1;
        }
    }
    assert!(reversals >= 256 && dropped >= 128 && palindromes > 0);
    println!(
        "history seed={seed} cases=512 reversals={reversals} palindromes={palindromes} coalesced={dropped}"
    );
}
