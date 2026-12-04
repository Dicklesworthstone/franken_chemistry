//! Element identities, the pinned CIAAW atomic-weight pack, interval molar mass and the §30.1 canonical encoding
//! (plan §13.1, §30.1; BD-031, BD-032).
//!
//! An [`Element`] recognizes a conventional element symbol. [`table::AtomicWeightTable`] is the pinned, sourced
//! standard-atomic-weight pack; [`molar_mass`] computes enclosures from it; [`codec`] is the canonical encoding and
//! [`codec::Id`] the content identity every FrankenChemistry identity is built on. [`nuclide`] is the pinned
//! nuclide-mass table and [`isotope`] the isotope-conditional molar-mass claim with its predicate check (BD-551).
//! Nothing here mints a colour, an observation, a validation or a grant.

#![forbid(unsafe_code)]

pub mod codec;
pub mod enclosure;
mod exact;
pub mod isotope;
pub mod molar_mass;
pub mod nuclide;
mod refusal;
pub mod table;

pub use exact::{Rational, RationalInterval};
pub use refusal::{Refusal, RefusalCode, Result};
use std::fmt;
use std::str::FromStr;

/// Conventional element symbols, indexed by atomic number minus one.
///
/// This identity table contains no atomic weights; those live in the pinned pack ([`table`]).
pub const ELEMENT_SYMBOLS: [&str; 118] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl",
    "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As",
    "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In",
    "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", "Pm", "Sm", "Eu", "Gd", "Tb",
    "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg", "Tl",
    "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U", "Np", "Pu", "Am", "Cm", "Bk",
    "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh",
    "Fl", "Mc", "Lv", "Ts", "Og",
];

/// An element identity, ordered by atomic number.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Element(u8);

impl Element {
    /// Resolve an exact, case-sensitive conventional element symbol.
    pub fn parse(symbol: &str) -> Result<Self> {
        ELEMENT_SYMBOLS
            .iter()
            .position(|candidate| *candidate == symbol)
            .map(|index| Self((index + 1) as u8))
            .ok_or_else(|| {
                Refusal::new(
                    RefusalCode::UnknownElement,
                    format!("unknown element symbol {symbol:?}"),
                    "Use a conventional case-sensitive element symbol; isotope labels must be explicit.",
                )
            })
    }

    /// Resolve an atomic number in the closed interval 1 through 118.
    pub fn from_atomic_number(number: u8) -> Result<Self> {
        if (1..=118).contains(&number) {
            Ok(Self(number))
        } else {
            Err(Refusal::new(
                RefusalCode::UnknownElement,
                format!("unknown atomic number {number}"),
                "Supply an atomic number from 1 through 118.",
            ))
        }
    }

    pub const fn atomic_number(self) -> u8 {
        self.0
    }

    pub fn symbol(self) -> &'static str {
        ELEMENT_SYMBOLS[usize::from(self.0) - 1]
    }
}

impl FromStr for Element {
    type Err = Refusal;

    fn from_str(symbol: &str) -> Result<Self> {
        Self::parse(symbol)
    }
}

impl fmt::Display for Element {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.symbol())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn all_symbols_are_unique_and_round_trip() {
        assert_eq!(ELEMENT_SYMBOLS.iter().collect::<BTreeSet<_>>().len(), 118);
        for (index, symbol) in ELEMENT_SYMBOLS.iter().enumerate() {
            let element = Element::parse(symbol).unwrap();
            assert_eq!(usize::from(element.atomic_number()), index + 1);
            assert_eq!(element.symbol(), *symbol);
            assert_eq!(
                Element::from_atomic_number(element.atomic_number()).unwrap(),
                element
            );
        }
    }

    #[test]
    fn names_cannot_silently_be_repaired_or_used_as_elements() {
        for symbol in [
            "", "h", "CL", "Xx", "D", "T", "[2]H", " U", "Uue", "Hydrogen",
        ] {
            assert_eq!(
                Element::parse(symbol).unwrap_err().code,
                RefusalCode::UnknownElement
            );
        }
        for number in [0, 119, 255] {
            assert_eq!(
                Element::from_atomic_number(number).unwrap_err().code,
                RefusalCode::UnknownElement
            );
        }
    }
}
