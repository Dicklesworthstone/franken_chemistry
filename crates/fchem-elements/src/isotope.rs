//! Isotope-conditional molar mass (BD-551.01-.03; plan §13.1 "the exact proposition", §13.2, INV-ID-92).
//!
//! A molar mass is a claim conditional on what it was computed under. [`molar_mass_claim`] returns the enclosure with
//! the atomic-weight pack's version, content hash and applicability predicate ([`PackMetadata`]), and, for an
//! isotope-labelled formula, the nuclide-mass table's version and hash and the labelled atoms ([`MassBasis`]). So the
//! ordinary and the labelled version of one formula carry distinct claims (G-ID-92).
//!
//! The predicate check ([`check_predicate`]) decides which claim a request may get, from the formula's labels and the
//! material's declared isotopic composition ([`IsotopicDeclaration`]):
//! - no label, declared normal or undeclared: the ordinary claim, every atom from the standard intervals;
//! - a label, undeclared: the isotope-specific claim (labelled atoms from the nuclide table, unlabelled atoms from the
//!   standard intervals);
//! - declared isotopically modified in some elements: every atom of those elements must carry a label (the isotope
//!   data), else `FCHEM-ID-ISOTOPE-CONVENTION`: the standard interval does not apply to them and no isotope data says
//!   what does;
//! - declared normal but labelled: `FCHEM-ID-ISOTOPE-CONVENTION`, since a labelled nuclide is not normal material.
//!
//! What a claim does NOT establish: a batch's purity, identity or isotopic composition, nor that a lot is normal or
//! enriched (the declaration is the requester's, never checked against a measurement; measured isotope constraints are
//! K-OBS's, deny-all at M0). `Verified` (minted only by `fchem-admit`) covers the calculation over the formula under the
//! pinned tables and the predicate.

use crate::molar_mass::{
    self, ElementCounts, MassEnclosure, MolarMassUnit, UnitInterval, enclosure_sum,
    scale_by_molar_mass_constant,
};
use crate::nuclide::{self, NuclideMassTable};
use crate::table::{AtomicWeightTable, IsotopeLabel, PackMetadata, TableStamp};
use crate::{Element, Refusal, RefusalCode, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// One atom kind of a labelled composition: an element, with the mass number of its isotope label if it has one.
/// Ordered by element, then unlabelled before labelled (the formula grammar's canonical order, §13.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AtomKey {
    pub element: Element,
    pub mass_number: Option<u16>,
}

impl AtomKey {
    pub const fn unlabelled(element: Element) -> Self {
        Self {
            element,
            mass_number: None,
        }
    }

    pub const fn labelled(element: Element, mass_number: u16) -> Self {
        Self {
            element,
            mass_number: Some(mass_number),
        }
    }
}

impl fmt::Display for AtomKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.mass_number {
            Some(a) => write!(f, "[{a}]{}", self.element),
            None => write!(f, "{}", self.element),
        }
    }
}

/// Atom counts keyed by element and isotope label, e.g. ethanol-d6 as `{C: 2, [2]H: 6, O: 1}`.
pub type LabelledCounts = BTreeMap<AtomKey, i128>;

/// The isotopic composition a molar-mass request declares for its material (BD-551.03 [U] default: a field of the
/// request, `Undeclared` unless stated).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IsotopicDeclaration {
    /// Nothing stated: treated as inside the predicate for every unlabelled atom.
    Undeclared,
    /// Declared inside the pack's applicability predicate (normal terrestrial material).
    NormalTerrestrial,
    /// Declared outside the predicate: isotopically modified (enriched, depleted or otherwise not normal) in these
    /// elements.
    Modified { elements: BTreeSet<Element> },
}

impl IsotopicDeclaration {
    /// `Modified` in exactly these elements.
    pub fn modified(elements: impl IntoIterator<Item = Element>) -> Self {
        Self::Modified {
            elements: elements.into_iter().collect(),
        }
    }

    /// `Undeclared`, `NormalTerrestrial` or `Modified{H,C}` (elements in atomic-number order).
    pub fn label(&self) -> String {
        match self {
            Self::Undeclared => "Undeclared".to_owned(),
            Self::NormalTerrestrial => "NormalTerrestrial".to_owned(),
            Self::Modified { elements } => {
                let names: Vec<&str> = elements.iter().map(|e| e.symbol()).collect();
                format!("Modified{{{}}}", names.join(","))
            }
        }
    }
}

/// Which masses a claim's atoms take.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BasisKind {
    /// Every atom from the standard atomic-weight intervals, under the pack's predicate.
    Standard,
    /// Labelled atoms from the nuclide-mass table; unlabelled atoms from the standard intervals.
    IsotopeSpecific,
}

/// The masses a claim's atoms took, with what they are conditional on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MassBasis {
    /// Every atom from the standard atomic-weight intervals, under the pack's predicate.
    StandardAtomicWeights,
    /// Labelled atoms from the nuclide-mass table (its version and hash, and the labelled atom counts); unlabelled
    /// atoms from the standard intervals under the pack's predicate.
    IsotopeSpecific {
        nuclides: TableStamp,
        labels: BTreeMap<IsotopeLabel, i128>,
    },
}

/// A molar-mass claim: the enclosure and everything it is conditional on (INV-ID-92). Two claims are the same claim
/// only when every field is equal.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarMassClaim {
    pub enclosure: MassEnclosure,
    pub unit: MolarMassUnit,
    /// The atomic-weight pack's version, content hash and applicability predicate.
    pub pack: PackMetadata,
    pub basis: MassBasis,
    pub declared: IsotopicDeclaration,
}

impl MolarMassClaim {
    /// The proposition's conditions in one line: the tables, the predicate and the labelled atoms.
    pub fn conditions(&self) -> String {
        let mut text = format!(
            "under {} and its predicate {} ({})",
            self.pack.table.display(),
            self.pack.predicate.kind.as_str(),
            self.pack.predicate.provenance.source_id
        );
        if let MassBasis::IsotopeSpecific { nuclides, labels } = &self.basis {
            let atoms: Vec<String> = labels
                .iter()
                .map(|(label, n)| format!("{}x{n}", nuclide::display(*label)))
                .collect();
            text.push_str(&format!(
                "; labelled atoms {} from {}",
                atoms.join(", "),
                nuclides.display()
            ));
        }
        text.push_str(&format!("; declared {}", self.declared.label()));
        text
    }

    /// Whether the claim took any atom from the nuclide table.
    pub fn is_isotope_specific(&self) -> bool {
        matches!(self.basis, MassBasis::IsotopeSpecific { .. })
    }
}

/// The predicate check (BD-551.03): the basis `counts` may take under `declared`, or `FCHEM-ID-ISOTOPE-CONVENTION`.
/// Exact and table-free; atoms with a zero count are ignored.
pub fn check_predicate(
    counts: &LabelledCounts,
    declared: &IsotopicDeclaration,
) -> Result<BasisKind> {
    let present = |key: &AtomKey| counts.get(key).is_some_and(|n| *n > 0);
    let labelled: Vec<AtomKey> = counts
        .keys()
        .filter(|k| k.mass_number.is_some() && present(k))
        .copied()
        .collect();
    match declared {
        IsotopicDeclaration::Modified { elements } if elements.is_empty() => Err(convention(
            "the material is declared outside the applicability predicate but names no modified element, so no \
             isotope data says which atoms the standard atomic weights do not cover"
                .to_owned(),
        )),
        IsotopicDeclaration::NormalTerrestrial if !labelled.is_empty() => Err(convention(format!(
            "the material is declared normal terrestrial, but the formula labels {}: a labelled nuclide is outside \
             the normal-material predicate",
            names(&labelled)
        ))),
        IsotopicDeclaration::Modified { elements } => {
            let bare: Vec<String> = elements
                .iter()
                .filter_map(|e| {
                    let n = counts
                        .get(&AtomKey::unlabelled(*e))
                        .copied()
                        .unwrap_or(0);
                    (n > 0).then(|| format!("{n} {e}"))
                })
                .collect();
            if bare.is_empty() {
                Ok(if labelled.is_empty() {
                    BasisKind::Standard
                } else {
                    BasisKind::IsotopeSpecific
                })
            } else {
                Err(convention(format!(
                    "the material is declared isotopically modified in {}, but {} atom(s) of it carry no isotope \
                     label: the standard atomic weight does not apply to them and no isotope data was given",
                    declared.label(),
                    bare.join(", ")
                )))
            }
        }
        IsotopicDeclaration::Undeclared | IsotopicDeclaration::NormalTerrestrial => {
            Ok(if labelled.is_empty() {
                BasisKind::Standard
            } else {
                BasisKind::IsotopeSpecific
            })
        }
    }
}

/// The molar-mass claim for `counts` under `declared`, in `unit` (BD-551.01-.03).
///
/// The predicate check runs first ([`check_predicate`]). A formula with no label takes exactly
/// [`molar_mass::molar_mass`]'s enclosure; a labelled atom takes its nuclide's mass interval from `nuclides`
/// (`FCHEM-ID-UNKNOWN-ELEMENT` when the table has no row) and every unlabelled atom its element's standard interval,
/// summed exactly and with fs-ivl outward rounding, then multiplied by the pack's `M_u` on the same path.
///
/// Refuses: `FCHEM-ID-ISOTOPE-CONVENTION` (the predicate check); `FCHEM-ID-UNKNOWN-ELEMENT` (an element without a
/// standard atomic weight, or an isotope without a nuclide row); `FCHEM-ID-COMPOSITION-UNCLOSED` and
/// `FCHEM-NUM-OVERFLOW` as [`molar_mass::relative_molecular_mass`] does.
pub fn molar_mass_claim(
    table: &AtomicWeightTable,
    nuclides: &NuclideMassTable,
    counts: &LabelledCounts,
    declared: &IsotopicDeclaration,
    unit: MolarMassUnit,
) -> Result<MolarMassClaim> {
    if let Some((key, n)) = counts.iter().find(|(_, n)| **n < 0) {
        return Err(Refusal::new(
            RefusalCode::CompositionUnclosed,
            format!("{key} has negative count {n}"),
            "Element counts are non-negative integers.",
        ));
    }
    let kind = check_predicate(counts, declared)?;
    let (enclosure, basis) = match kind {
        BasisKind::Standard => {
            // Standard basis: no labelled key has a positive count, and none is negative (checked above), so only the
            // unlabelled keys contribute.
            let plain: ElementCounts = counts
                .iter()
                .filter(|(k, _)| k.mass_number.is_none())
                .map(|(k, n)| (k.element, *n))
                .collect();
            (
                molar_mass::molar_mass(table, &plain, unit)?,
                MassBasis::StandardAtomicWeights,
            )
        }
        BasisKind::IsotopeSpecific => {
            let terms: Vec<(AtomKey, i128)> = counts.iter().map(|(k, n)| (*k, *n)).collect();
            let mr = enclosure_sum(&terms, |key| match key.mass_number {
                None => Ok(table.standard_atomic_weight(key.element)?.interval),
                Some(a) => Ok(nuclides.mass(key.element, a)?.interval),
            })?;
            let m_u = UnitInterval {
                value: table.molar_mass_constant().interval_g_per_mol,
                unit: MolarMassUnit::GramPerMole,
            };
            let labels = counts
                .iter()
                .filter(|(_, n)| **n > 0)
                .filter_map(|(k, n)| {
                    k.mass_number.map(|a| {
                        (
                            IsotopeLabel {
                                element: k.element,
                                mass_number: a,
                            },
                            *n,
                        )
                    })
                })
                .collect();
            (
                scale_by_molar_mass_constant(mr, m_u, unit)?,
                MassBasis::IsotopeSpecific {
                    nuclides: nuclides.stamp(),
                    labels,
                },
            )
        }
    };
    Ok(MolarMassClaim {
        enclosure,
        unit,
        pack: table.metadata(),
        basis,
        declared: declared.clone(),
    })
}

/// The ordinary claim for an unlabelled element-count vector, undeclared: [`molar_mass::molar_mass`]'s enclosure
/// with the pack's metadata (BD-551.01).
pub fn ordinary_molar_mass_claim(
    table: &AtomicWeightTable,
    counts: &ElementCounts,
    unit: MolarMassUnit,
) -> Result<MolarMassClaim> {
    Ok(MolarMassClaim {
        enclosure: molar_mass::molar_mass(table, counts, unit)?,
        unit,
        pack: table.metadata(),
        basis: MassBasis::StandardAtomicWeights,
        declared: IsotopicDeclaration::Undeclared,
    })
}

fn names(keys: &[AtomKey]) -> String {
    keys.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn convention(reason: String) -> Refusal {
    Refusal::new(
        RefusalCode::IsotopeConvention,
        reason,
        "Label every atom of each modified element with its nuclide (e.g. [2]H) so the claim is isotope-specific, or \
         declare the material normal terrestrial if it is; a measured isotopic composition is K-OBS's (deny-all at M0). \
         Never drop a label or substitute the standard atomic weight.",
    )
}
