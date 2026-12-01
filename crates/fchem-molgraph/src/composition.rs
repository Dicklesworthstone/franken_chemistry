//! Exact composition projected from a validated molecular graph.

use crate::Molecule;
use fchem_elements::{Element, Result};
use fchem_formula::{Atom, Formula};
use std::collections::BTreeMap;

impl Molecule {
    /// Count every atom, implicit ordinary hydrogen, explicit isotope and formal
    /// charge in every component. Constitutional isomers may share this projection.
    pub fn formula(&self) -> Result<Formula> {
        let hydrogen = Atom {
            element: Element::from_atomic_number(1)?,
            isotope: None,
        };
        let mut counts = BTreeMap::new();
        let mut charge = 0_i128;
        // At most MAX_ATOMS vertices with u8 hydrogen counts and i8 charges.
        for site in self.atoms() {
            let atom = Atom {
                element: site.element,
                isotope: site.isotope,
            };
            *counts.entry(atom).or_default() += 1;
            if site.hydrogens > 0 {
                *counts.entry(hydrogen).or_default() += i128::from(site.hydrogens);
            }
            charge += i128::from(site.charge);
        }
        Formula::from_counts(counts, charge)
    }
}
