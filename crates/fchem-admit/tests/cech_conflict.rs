#![forbid(unsafe_code)]
//! FW-72.12: Property (1,000 interval covers) and planted disjoint-third-assay Helly/Cech 1-cocycle
//! conflict-witness tests for `fchem_admit::enclosure::cech_conflict` (FW-72.11).

use fchem_admit::enclosure::cech_conflict::{CechOverlap, SpecimenInterval, detect_1d_conflict};
use fchem_claim::refs::measurement::SpecimenId;

fn specimen(tag: u8) -> SpecimenId {
    SpecimenId::from_full_bytes([tag; 32])
}

#[test]
fn planted_overlapping_then_disjoint_third_assay_emits_helly_pair_witness() {
    let s = specimen(0x11);
    let i0 = SpecimenInterval::new(s, "dsc-ramp-1", 285.0, 292.0).expect("valid");
    let i1 = SpecimenInterval::new(s, "dsc-ramp-2", 290.0, 297.0).expect("valid");
    let i2 = SpecimenInterval::new(s, "dma-tand-3", 295.5, 301.0).expect("valid");

    // First two overlap cleanly on [290.0, 292.0]
    assert_eq!(
        detect_1d_conflict(&[i0.clone(), i1.clone()]),
        CechOverlap::Overlap { lo: 290.0, hi: 292.0 }
    );

    // Adding third disjoint assay emits exact size-2 Helly conflict witness (i0 vs i2; H^1 != 0)
    match detect_1d_conflict(&[i0.clone(), i1.clone(), i2.clone()]) {
        CechOverlap::Conflict(w) => {
            assert_eq!(w.specimen(), s);
            assert_eq!(w.pair_indices(), (0, 2));
            assert_eq!(w.pair_tags(), ("dsc-ramp-1", "dma-tand-3"));
            assert_eq!(w.gap(), (292.0, 295.5));
            assert!(i0.hi() < i2.lo(), "witness pair must be strictly disjoint");
        }
        other => panic!("expected Conflict witness, got {other:?}"),
    }

    // Invalid intervals & mixed specimens rejected cleanly
    assert!(SpecimenInterval::new(s, "inverted", 10.0, 9.0).is_none());
    assert!(SpecimenInterval::new(s, "nan", f64::NAN, 1.0).is_none());
    assert_eq!(detect_1d_conflict(&[]), CechOverlap::Empty);
    let other_s = specimen(0x22);
    let foreign = SpecimenInterval::new(other_s, "other", 289.0, 291.0).expect("valid");
    assert_eq!(detect_1d_conflict(&[i0, foreign]), CechOverlap::MixedSpecimen);
}

#[test]
fn property_1000_random_interval_covers_match_naive_intersection_and_helly_witness() {
    let s = specimen(0x7A);
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next_u64 = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };

    let mut overlap_cases = 0usize;
    let mut conflict_cases = 0usize;

    for case in 0..1000usize {
        let n = 1 + (next_u64() as usize % 12);
        let mut ivs = Vec::with_capacity(n);
        for k in 0..n {
            let a = ((next_u64() % 200) as f64) - 100.0;
            let span = (next_u64() % 80) as f64;
            ivs.push(SpecimenInterval::new(s, format!("assay-{case}-{k}"), a, a + span).expect("valid"));
        }

        // Naive intersection reference
        let naive_lo = ivs.iter().map(SpecimenInterval::lo).fold(f64::NEG_INFINITY, f64::max);
        let naive_hi = ivs.iter().map(SpecimenInterval::hi).fold(f64::INFINITY, f64::min);

        match detect_1d_conflict(&ivs) {
            CechOverlap::Overlap { lo, hi } => {
                overlap_cases += 1;
                assert!(naive_lo <= naive_hi, "case {case}: false overlap");
                assert_eq!((lo, hi), (naive_lo, naive_hi));
                for iv in &ivs {
                    assert!(iv.lo() <= lo && hi <= iv.hi());
                }
            }
            CechOverlap::Conflict(w) => {
                conflict_cases += 1;
                assert!(naive_lo > naive_hi, "case {case}: false conflict");
                let (u_idx, l_idx) = w.pair_indices();
                assert!(ivs[u_idx].hi() < ivs[l_idx].lo(), "case {case}: witness pair not disjoint");
                assert_eq!(w.gap(), (ivs[u_idx].hi(), ivs[l_idx].lo()));
                assert_eq!(w.gap(), (naive_hi, naive_lo));
            }
            other => panic!("case {case}: unexpected {other:?}"),
        }
    }

    assert!(overlap_cases > 50 && conflict_cases > 50, "expected both regimes: overlap={overlap_cases}, conflict={conflict_cases}");
}
