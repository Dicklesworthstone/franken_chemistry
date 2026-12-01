//! Evidence rungs (§6.5): ER-N no claim, ER-E0 Estimated and unscored, ER-E1 benchmark-scored on a blind set (M2,
//! `fchem-vv`), ER-V Validated through `fchem-admit` (M4). A claim's rung is private and derived, never set by a
//! caller (§6.3; BD-047.04 step 3). At M0 the derivation reaches `None`, `ER-N` and `ER-E0` only.

use crate::refs::{CalibrationSplitRef, DatasetRef, ScoreRecordRef};
use fs_evidence::{NumericalKind, ValidityDomain};

/// A claim's evidence rung (§6.3).
#[derive(Clone, Debug, PartialEq)]
pub enum EvidenceRung {
    N,
    E0,
    E1 {
        blind_set: CalibrationSplitRef,
        score: ScoreRecordRef,
    },
    V {
        regime: ValidityDomain,
        dataset: DatasetRef,
    },
}

/// The rung's place in the order ER-N < ER-E0 < ER-E1 < ER-V.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RungLevel {
    N,
    E0,
    E1,
    V,
}

impl RungLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::N => "ER-N",
            Self::E0 => "ER-E0",
            Self::E1 => "ER-E1",
            Self::V => "ER-V",
        }
    }
}

impl EvidenceRung {
    pub fn level(&self) -> RungLevel {
        match self {
            Self::N => RungLevel::N,
            Self::E0 => RungLevel::E0,
            Self::E1 { .. } => RungLevel::E1,
            Self::V { .. } => RungLevel::V,
        }
    }
}

/// Capability maturity of the provider (§6.6). It labels the capability, never the claim; ER-E0 needs L2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MaturityLevel {
    L1,
    L2,
    L3,
    L4,
    L5,
}

impl MaturityLevel {
    pub const ALL: [MaturityLevel; 5] = [Self::L1, Self::L2, Self::L3, Self::L4, Self::L5];
}

/// Whether the quantity is definitional (§6.8 #1: a molar mass from a pinned atomic-weight table) or empirical.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuantityKind {
    Definitional,
    Empirical,
}

/// What §6.5's M0 moves read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RungInputs {
    pub(crate) numerical: NumericalKind,
    pub(crate) no_useful_bound: bool,
    pub(crate) in_domain: bool,
    /// The declared Estimated dispersion, `None` when nothing is declared.
    pub(crate) declared_dispersion: Option<f64>,
    pub(crate) quantity: QuantityKind,
    pub(crate) provider_level: MaturityLevel,
}

/// §6.5 at M0. `Some(ER-N)` under any GR-0 condition (`NoUsefulBound`; an out-of-domain input; NoClaim numerics, which
/// is also what an `Unstated` load-bearing uncertainty maps to). `None` only for a definitional quantity with a
/// model-free numerical bound (Exact or Enclosure; §6.3, §6.8 #1); a definitional quantity without one derives like
/// any other. `Some(ER-E0)` for a declared Estimated colour with finite dispersion, in domain, from a provider at L2
/// or above; no scoring record is needed. Everything else is `Some(ER-N)`. ER-E1 and ER-V are unreachable here.
pub(crate) fn derive(inputs: &RungInputs) -> Option<EvidenceRung> {
    let gr0 =
        inputs.no_useful_bound || inputs.numerical == NumericalKind::NoClaim || !inputs.in_domain;
    if gr0 {
        return Some(EvidenceRung::N);
    }
    if inputs.quantity == QuantityKind::Definitional
        && matches!(
            inputs.numerical,
            NumericalKind::Exact | NumericalKind::Enclosure
        )
    {
        return None;
    }
    match inputs.declared_dispersion {
        Some(d) if d.is_finite() && inputs.provider_level >= MaturityLevel::L2 => {
            Some(EvidenceRung::E0)
        }
        _ => Some(EvidenceRung::N),
    }
}

/// The weakest of `candidates` (the first at the lowest level), or `fallback` when there is none.
pub(crate) fn weakest<'a>(
    candidates: impl IntoIterator<Item = &'a EvidenceRung>,
    fallback: EvidenceRung,
) -> EvidenceRung {
    candidates
        .into_iter()
        .min_by_key(|r| r.level())
        .cloned()
        .map_or(fallback.clone(), |r| {
            if r.level() <= fallback.level() {
                r
            } else {
                fallback
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> RungInputs {
        RungInputs {
            numerical: NumericalKind::Estimate,
            no_useful_bound: false,
            in_domain: true,
            declared_dispersion: Some(0.1),
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        }
    }

    #[test]
    fn m0_derivation_reaches_none_n_and_e0_only() {
        assert_eq!(derive(&inputs()), Some(EvidenceRung::E0));
        // GR-0 conditions each force ER-N.
        for gr0 in [
            RungInputs {
                no_useful_bound: true,
                ..inputs()
            },
            RungInputs {
                numerical: NumericalKind::NoClaim,
                ..inputs()
            },
            RungInputs {
                in_domain: false,
                ..inputs()
            },
        ] {
            assert_eq!(derive(&gr0), Some(EvidenceRung::N));
        }
        // E0's other conditions: finite dispersion, a declaration, a provider at L2.
        assert_eq!(
            derive(&RungInputs {
                declared_dispersion: Some(f64::INFINITY),
                ..inputs()
            }),
            Some(EvidenceRung::N)
        );
        assert_eq!(
            derive(&RungInputs {
                declared_dispersion: None,
                ..inputs()
            }),
            Some(EvidenceRung::N)
        );
        assert_eq!(
            derive(&RungInputs {
                provider_level: MaturityLevel::L1,
                ..inputs()
            }),
            Some(EvidenceRung::N)
        );
        // A definitional quantity with a model-free bound has no rung; without one it derives normally.
        let definitional = RungInputs {
            quantity: QuantityKind::Definitional,
            numerical: NumericalKind::Enclosure,
            ..inputs()
        };
        assert_eq!(derive(&definitional), None);
        assert_eq!(
            derive(&RungInputs {
                numerical: NumericalKind::Estimate,
                ..definitional
            }),
            Some(EvidenceRung::E0)
        );
        assert_eq!(
            derive(&RungInputs {
                numerical: NumericalKind::NoClaim,
                ..definitional
            }),
            Some(EvidenceRung::N)
        );
        // Exhaustively over the M0 input space, the derivation never yields E1 or V.
        for numerical in [
            NumericalKind::Exact,
            NumericalKind::Enclosure,
            NumericalKind::Estimate,
            NumericalKind::NoClaim,
        ] {
            for level in MaturityLevel::ALL {
                for quantity in [QuantityKind::Definitional, QuantityKind::Empirical] {
                    for flags in 0..4u8 {
                        let r = derive(&RungInputs {
                            numerical,
                            no_useful_bound: flags & 1 == 1,
                            in_domain: flags & 2 == 2,
                            declared_dispersion: Some(0.2),
                            quantity,
                            provider_level: level,
                        });
                        assert!(
                            r.as_ref().is_none_or(|r| r.level() <= RungLevel::E0),
                            "{r:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn weakest_takes_the_lowest_level_and_respects_the_cap() {
        let e1 = EvidenceRung::E1 {
            blind_set: CalibrationSplitRef::from_full_bytes([1; 32]),
            score: ScoreRecordRef::from_full_bytes([2; 32]),
        };
        assert_eq!(
            weakest([&e1, &EvidenceRung::E0], EvidenceRung::E0),
            EvidenceRung::E0
        );
        assert_eq!(weakest([&e1], EvidenceRung::E0), EvidenceRung::E0);
        assert_eq!(
            weakest([&e1, &EvidenceRung::N], EvidenceRung::E0),
            EvidenceRung::N
        );
        assert_eq!(
            weakest(std::iter::empty(), EvidenceRung::E0),
            EvidenceRung::E0
        );
        assert_eq!(weakest([&e1], e1.clone()), e1);
    }
}
