//! Species columns in canonical order (BD-034.03): an element-by-species count matrix, a charge vector and `SpeciesId`
//! labels, built from parsed formulas only.
//!
//! Canonical order: elements by atomic number; species by their §30.1 content id (`Id<FormulaKind>`, the BLAKE3 domain
//! hash of the formula's canonical encoding). Two spellings of one composition (`H2O`, `OH2`) are one species with one
//! column. The fs-qty `ElementalMatrix` and `ChargeVector` views re-sort their axes by id text (fs-qty's own rule); the
//! values travel with their labels, so the views agree with this order element for element.
//!
//! A label is emitted only for a parsed formula. It names a composition, not a molecule: isomers share it. Isotope-
//! labelled formulas refuse, because an element column would erase the label.

use crate::{Atom, Formula};
use fchem_elements::codec::{Canonical, Decoder, Encoder, Field, Id, IdKind, malformed};
use fchem_elements::{Element, Refusal, RefusalCode, Result};
use fs_qty::chemistry::{ChargeVector, ChemistryError, ElementId, ElementalMatrix, SpeciesId};
use std::collections::{BTreeMap, BTreeSet};

/// The `Id<K>` kind of a formula: `fchem:formula:<hex64>`.
#[derive(Clone, Copy, Debug)]
pub struct FormulaKind;

impl IdKind for FormulaKind {
    const KIND: &'static str = "formula";
}

/// A formula's content id.
pub type FormulaId = Id<FormulaKind>;

/// The `Id<K>` kind of a composition matrix.
#[derive(Clone, Copy, Debug)]
pub struct MatrixKind;

impl IdKind for MatrixKind {
    const KIND: &'static str = "formula-matrix";
}

/// Bound on the species one matrix holds (the same bound as a reaction's terms).
pub const MAX_SPECIES: usize = 512;

impl Field for Atom {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.element);
        encoder.field(&self.isotope);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        Ok(Self {
            element: decoder.field()?,
            isotope: decoder.field()?,
        })
    }
}

/// Fields: the atom-count map in `BTreeMap` (atomic number, then isotope) order, then the net charge.
impl Canonical for Formula {
    type Kind = FormulaKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.atoms);
        encoder.field(&self.charge);
    }

    /// Decoding accepts only what the parser accepts: the decoded value's canonical string must parse back to it,
    /// which refuses empty compositions, non-positive counts, zero labels and over-long values.
    fn decode_fields(decoder: &mut Decoder<'_>) -> Result<Self> {
        let formula = Formula {
            atoms: decoder.field()?,
            charge: decoder.field()?,
        };
        match Formula::parse(&formula.canonical()) {
            Ok(reparsed) if reparsed == formula => Ok(formula),
            _ => Err(malformed(
                "the decoded formula is not one the parser produces",
            )),
        }
    }
}

impl Formula {
    /// The formula's §30.1 content id. Equal compositions (including charge and isotope labels) have equal ids.
    pub fn id(&self) -> FormulaId {
        Id::of(self)
    }

    /// The fs-qty species label for this composition: the id's pack-safe form `fchem.formula.<hex64>` (78 bytes,
    /// inside fs-qty's species-id grammar; all 32 digest bytes kept).
    pub fn species_id(&self) -> Result<SpeciesId> {
        SpeciesId::new(self.id().pack_safe()).map_err(upstream)
    }
}

/// Element-by-species counts, charges and labels for a set of parsed formulas, in canonical order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompositionMatrix {
    elements: Vec<Element>,
    species: Vec<(FormulaId, Formula)>,
    /// `columns[s][e]`: the count of `elements[e]` in species `s`.
    columns: Vec<Vec<i128>>,
}

impl CompositionMatrix {
    /// Build from any number of formulas in any order; equal compositions merge into one species.
    pub fn build(formulas: &[Formula]) -> Result<Self> {
        if formulas.is_empty() || formulas.len() > MAX_SPECIES {
            return Err(Refusal::new(
                RefusalCode::CompositionUnclosed,
                format!("a composition matrix needs between 1 and {MAX_SPECIES} formulas"),
                "Supply the parsed formulas of the species set; split larger sets.",
            ));
        }
        let species: BTreeMap<FormulaId, Formula> = formulas
            .iter()
            .map(|formula| (formula.id(), formula.clone()))
            .collect();
        // Checked in id order, so the refusal (which names a formula) does not depend on input order (CG3-01).
        for formula in species.values() {
            if let Some(atom) = formula.atoms.keys().find(|atom| atom.isotope.is_some()) {
                return Err(Refusal::new(
                    RefusalCode::CompositionUnclosed,
                    format!(
                        "{formula} carries the isotope label [{}]{}; an element column would erase it, and nuclide \
                         bookkeeping needs a nuclide-conservation adapter",
                        atom.isotope.unwrap_or_default(),
                        atom.element
                    ),
                    "Keep the label and use an isotope-aware adapter; never replace labelled atoms by the element.",
                ));
            }
        }
        let elements: Vec<Element> = species
            .values()
            .flat_map(|formula: &Formula| formula.atoms.keys().map(|atom| atom.element))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let columns = species
            .values()
            .map(|formula| {
                elements
                    .iter()
                    .map(|element| {
                        let atom = Atom {
                            element: *element,
                            isotope: None,
                        };
                        formula.atoms.get(&atom).copied().unwrap_or(0)
                    })
                    .collect()
            })
            .collect();
        Ok(Self {
            elements,
            species: species.into_iter().collect(),
            columns,
        })
    }

    /// Element rows, ascending atomic number.
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    /// Species, ascending content id, each with the formula it was built from.
    pub fn species(&self) -> &[(FormulaId, Formula)] {
        &self.species
    }

    /// The count column of species `index`, in [`Self::elements`] order.
    pub fn column(&self, index: usize) -> Option<&[i128]> {
        self.columns.get(index).map(Vec::as_slice)
    }

    /// Net charges, in species order.
    pub fn charges(&self) -> Vec<i128> {
        self.species
            .iter()
            .map(|(_, formula)| formula.charge)
            .collect()
    }

    /// Position of a species by id.
    pub fn index_of(&self, id: &FormulaId) -> Option<usize> {
        self.species
            .binary_search_by(|(other, _)| other.cmp(id))
            .ok()
    }

    /// fs-qty species labels, in species order.
    pub fn species_ids(&self) -> Result<Vec<SpeciesId>> {
        self.species
            .iter()
            .map(|(_, formula)| formula.species_id())
            .collect()
    }

    /// The fs-qty `ElementalMatrix` view (fs-qty re-sorts both axes by id text, values with them).
    pub fn elemental_matrix(&self) -> Result<ElementalMatrix> {
        let elements = self
            .elements
            .iter()
            .map(|element| ElementId::new(element.symbol()).map_err(upstream))
            .collect::<Result<Vec<_>>>()?;
        let rows = (0..self.elements.len())
            .map(|row| self.columns.iter().map(|column| column[row]).collect())
            .collect();
        ElementalMatrix::new(elements, self.species_ids()?, rows).map_err(upstream)
    }

    /// The fs-qty `ChargeVector` view.
    pub fn charge_vector(&self) -> Result<ChargeVector> {
        ChargeVector::new(self.species_ids()?, self.charges()).map_err(upstream)
    }

    /// The matrix's §30.1 content id.
    pub fn id(&self) -> Id<MatrixKind> {
        Id::of(self)
    }
}

/// Fields: the species formulas (id order), then the derived element list, species ids, columns and charges, so the
/// bytes show every output a caller reads. Decoding rebuilds from the formulas and refuses any disagreement.
impl Canonical for CompositionMatrix {
    type Kind = MatrixKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        let formulas: Vec<Formula> = self.species.iter().map(|(_, f)| f.clone()).collect();
        let ids: Vec<FormulaId> = self.species.iter().map(|(id, _)| *id).collect();
        encoder.canonical_seq(&formulas);
        encoder.field(&self.elements);
        encoder.field(&ids);
        encoder.field(&self.columns);
        encoder.field(&self.charges());
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> Result<Self> {
        let formulas: Vec<Formula> = decoder.canonical_seq()?;
        let elements: Vec<Element> = decoder.field()?;
        let ids: Vec<FormulaId> = decoder.field()?;
        let columns: Vec<Vec<i128>> = decoder.field()?;
        let charges: Vec<i128> = decoder.field()?;
        let rebuilt = Self::build(&formulas)
            .map_err(|_| malformed("the decoded species set does not build a matrix"))?;
        let rebuilt_ids: Vec<FormulaId> = rebuilt.species.iter().map(|(id, _)| *id).collect();
        let in_order = rebuilt.species.len() == formulas.len()
            && rebuilt
                .species
                .iter()
                .zip(&formulas)
                .all(|((_, ours), theirs)| ours == theirs);
        if !in_order
            || rebuilt.elements != elements
            || rebuilt_ids != ids
            || rebuilt.columns != columns
            || rebuilt.charges() != charges
        {
            return Err(malformed(
                "the decoded matrix disagrees with the matrix its formulas build",
            ));
        }
        Ok(rebuilt)
    }
}

pub(crate) fn upstream(error: ChemistryError) -> Refusal {
    let code = if matches!(error, ChemistryError::ArithmeticOverflow { .. }) {
        RefusalCode::Overflow
    } else {
        RefusalCode::CompositionUnclosed
    };
    Refusal::new(
        code,
        format!("FrankenSim chemistry refused: {error}"),
        "Check every species formula, signed coefficient and net charge; include any omitted products or charged species.",
    )
}
