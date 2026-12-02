//! Conditional formula-derived molar mass (§13.1, BD-551). All bounds
//! are over the supplied table values and the declared isotope convention.
use crate::Formula;
use fchem_elements::mass_table::{MassTable, MassTableKind, TableReference};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsotopeConvention {
    /// Unlabelled sites satisfy the normal terrestrial material predicate.
    NormalTerrestrial,
    /// No normal-material assumption. Every site needs an explicit label.
    ExplicitOnly,
}

impl IsotopeConvention {
    pub const fn label(self) -> &'static str {
        match self {
            Self::NormalTerrestrial => "normal-terrestrial",
            Self::ExplicitOnly => "explicit-only",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct FormulaMass {
    pub canonical_formula: String,
    pub convention: IsotopeConvention,
    pub grams_per_mole: RationalInterval,
    pub standard_table: Option<TableReference>,
    pub nuclide_table: Option<TableReference>,
}

/// Exact interval sum for a neutral formula. Only tables actually used enter
/// the receipt. Explicitly labelled sites always use the nuclide table.
pub fn molar_mass(
    formula: &Formula,
    convention: IsotopeConvention,
    standard_table: Option<&MassTable>,
    nuclide_table: Option<&MassTable>,
) -> Result<FormulaMass> {
    if formula.charge() != 0 {
        return Err(Refusal::new(
            RefusalCode::IsotopeConvention,
            "neutral-atom mass tables do not specify ionic mass corrections",
            "Supply a neutral composition for neutral-atom molar mass, or use a mass convention that covers the ion.",
        ));
    }
    if convention == IsotopeConvention::ExplicitOnly
        && formula.atoms().keys().any(|atom| atom.isotope.is_none())
    {
        return Err(Refusal::new(
            RefusalCode::IsotopeConvention,
            "unlabelled sites require the normal terrestrial applicability predicate",
            "Provide explicit nuclide counts for every site or establish that the unlabelled sites satisfy the normal terrestrial predicate.",
        ));
    }
    let mut receipt = FormulaMass {
        canonical_formula: formula.canonical(),
        convention,
        grams_per_mole: RationalInterval::point(Rational::ZERO),
        standard_table: None,
        nuclide_table: None,
    };
    for (atom, &count) in formula.atoms() {
        let (kind, table, reference) = if atom.isotope.is_some() {
            (
                MassTableKind::Nuclides,
                nuclide_table,
                &mut receipt.nuclide_table,
            )
        } else {
            (
                MassTableKind::NormalTerrestrial,
                standard_table,
                &mut receipt.standard_table,
            )
        };
        let table = table.filter(|table| table.reference().kind == kind).ok_or_else(|| Refusal::new(
            RefusalCode::IsotopeConvention, format!("{} table required for {}", kind.label(), atom.element),
            "Supply the versioned table for this kind of site; an isotope mass number cannot stand in for its mass."))?;
        let bounds = table.lookup(atom.element, atom.isotope)?;
        receipt.grams_per_mole = receipt
            .grams_per_mole
            .checked_add(bounds.checked_mul(RationalInterval::point(Rational::integer(count)))?)?;
        reference.get_or_insert_with(|| table.reference().clone());
    }
    Ok(receipt)
}
