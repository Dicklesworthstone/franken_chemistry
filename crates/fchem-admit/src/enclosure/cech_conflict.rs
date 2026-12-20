//! 1D Interval Cech 1-cocycle / Helly conflict witness over one `SpecimenId` (`FW-72.11`).
//! By Helly's theorem in R^1, finite closed intervals have empty intersection iff `max_i lo_i > min_j hi_j`.

use fchem_claim::refs::measurement::SpecimenId;

#[derive(Clone, Debug, PartialEq)]
pub struct SpecimenInterval {
    specimen: SpecimenId,
    source_tag: String,
    lo: f64,
    hi: f64,
}

impl SpecimenInterval {
    #[must_use]
    pub fn new(specimen: SpecimenId, source_tag: impl Into<String>, lo: f64, hi: f64) -> Option<Self> {
        (lo.is_finite() && hi.is_finite() && lo <= hi)
            .then(|| Self { specimen, source_tag: source_tag.into(), lo, hi })
    }
    #[must_use] pub const fn specimen(&self) -> SpecimenId { self.specimen }
    #[must_use] pub fn source_tag(&self) -> &str { &self.source_tag }
    #[must_use] pub const fn lo(&self) -> f64 { self.lo }
    #[must_use] pub const fn hi(&self) -> f64 { self.hi }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConflictWitness {
    specimen: SpecimenId,
    upper_idx: usize,
    lower_idx: usize,
    upper_tag: String,
    lower_tag: String,
    gap_lo: f64,
    gap_hi: f64,
}

impl ConflictWitness {
    #[must_use] pub const fn specimen(&self) -> SpecimenId { self.specimen }
    #[must_use] pub const fn pair_indices(&self) -> (usize, usize) { (self.upper_idx, self.lower_idx) }
    #[must_use] pub fn pair_tags(&self) -> (&str, &str) { (&self.upper_tag, &self.lower_tag) }
    #[must_use] pub const fn gap(&self) -> (f64, f64) { (self.gap_lo, self.gap_hi) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CechOverlap { Empty, MixedSpecimen, Overlap { lo: f64, hi: f64 }, Conflict(ConflictWitness) }

#[must_use]
pub fn detect_1d_conflict(intervals: &[SpecimenInterval]) -> CechOverlap {
    let Some(first) = intervals.first() else { return CechOverlap::Empty; };
    let (specimen, mut max_lo, mut max_lo_i, mut min_hi, mut min_hi_i) = (first.specimen, first.lo, 0, first.hi, 0);
    for (i, iv) in intervals.iter().enumerate().skip(1) {
        if iv.specimen != specimen { return CechOverlap::MixedSpecimen; }
        if iv.lo > max_lo { max_lo = iv.lo; max_lo_i = i; }
        if iv.hi < min_hi { min_hi = iv.hi; min_hi_i = i; }
    }
    if max_lo <= min_hi { CechOverlap::Overlap { lo: max_lo, hi: min_hi } } else {
        CechOverlap::Conflict(ConflictWitness {
            specimen, upper_idx: min_hi_i, lower_idx: max_lo_i,
            upper_tag: intervals[min_hi_i].source_tag.clone(), lower_tag: intervals[max_lo_i].source_tag.clone(),
            gap_lo: min_hi, gap_hi: max_lo,
        })
    }
}
