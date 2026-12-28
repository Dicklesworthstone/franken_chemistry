//! K-VER recomputation (§7.1): the four definitional families, each recomputed by this crate from the definition's
//! identity and the pinned input, never from a caller's interval. The result is an exact rational interval, the `f64`
//! interval the family's runtime path produces (fs-ivl outward rounding for molar mass and mass-unit conversion; the
//! tightest outward `f64` pair otherwise), and the conditional proposition the receipt records (§7.1; D12).

use crate::admit::digest::hash_as_version;
use crate::refusal::{Refusal, Result};
use fchem_elements::codec::bound::{BoundClaim, BoundStep, DomainId};
use fchem_elements::codec::properties::{BoundProvenance, NumericalSemantics};
use fchem_elements::codec::{Encoder, Id, IdKind};
use fchem_elements::isotope::{AtomKey, IsotopicDeclaration, LabelledCounts, MassBasis};
use fchem_elements::molar_mass::{self, MassEnclosure, MolarMassUnit};
use fchem_elements::nuclide::{self, NuclideMassTable};
use fchem_elements::table::{ApplicabilityPredicate, AtomicWeightTable};
use fchem_elements::{Rational, RationalInterval};
use fchem_formula::Formula;
use fchem_formulation::{AcidConvention, ExactSimplex, InputKind, PuRecipe, QuantityInput};
use std::collections::BTreeMap;

/// 1D Interval Cech 1-cocycle / Helly conflict witness over one `SpecimenId` (`FW-72.11`).
pub mod cech_conflict;
/// Zero-solver `O(mn)` exact rational primal simplex & Farkas duality verifier (`FW-71.07`).
pub mod farkas;

/// The four K-VER families (§7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Family {
    /// Molar mass over atomic-weight intervals.
    MolarMass,
    /// Exact equivalent and stoichiometric ratios (exact simplex, G-VV-CG0-04).
    ExactRatio,
    /// Element and charge balance (G-VV-CG0-01).
    Balance,
    /// Unit conversions with exact or interval receipts (IW-05).
    UnitConversion,
}

impl Family {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MolarMass => "molar-mass",
            Self::ExactRatio => "exact-ratio",
            Self::Balance => "element-charge-balance",
            Self::UnitConversion => "unit-conversion",
        }
    }
}

/// §45.5 numerical semantics of one recomputation: exact rational arithmetic (`ExactValue`, bound provenance
/// `Proof`) or an outward-rounded interval (`CertifiedEnclosure`, bound provenance `VerifiedInterval`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Semantics {
    ExactValue,
    CertifiedEnclosure,
}

impl Semantics {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExactValue => "ExactValue",
            Self::CertifiedEnclosure => "CertifiedEnclosure",
        }
    }

    pub const fn bound_provenance(self) -> &'static str {
        self.provenance().token()
    }

    /// The §45.5 numerical semantics in `fchem-elements`' property vocabulary.
    pub const fn numerical(self) -> NumericalSemantics {
        match self {
            Self::ExactValue => NumericalSemantics::ExactValue,
            Self::CertifiedEnclosure => NumericalSemantics::CertifiedEnclosure,
        }
    }

    /// The provenance of the bound the recomputation's own arithmetic establishes: exact rational arithmetic is a
    /// `Proof`; an fs-ivl outward-rounded interval is a `VerifiedInterval` (§45.5).
    pub const fn provenance(self) -> BoundProvenance {
        match self {
            Self::ExactValue => BoundProvenance::Proof,
            Self::CertifiedEnclosure => BoundProvenance::VerifiedInterval,
        }
    }

    /// The §45.5 rule-5 claim a `Verified` mint of this recomputation makes: the family as the operation, this
    /// semantics, one bound step (the provenance above) over the definition's own input domain (its identity hash: the
    /// recomputation is at exactly these inputs), and that same domain claimed. K-VER checks it with `fchem-elements`'
    /// `require_sound_bound` before it mints. It judges declared provenance, not whether a proof is correct.
    pub fn bound_claim(self, family: Family, definition: &DefinitionId) -> BoundClaim {
        let domain = DomainId::new(&format!("kver-input:{}", definition.display()));
        BoundClaim {
            operation: format!("K-VER {}", family.as_str()),
            semantics: self.numerical(),
            chain: vec![BoundStep {
                provenance: self.provenance(),
                domain: domain.clone(),
            }],
            domain,
        }
    }
}

/// One polyurethane stoichiometry quantity (§31.2-§31.5, PU-CONV-1), recomputed by `fchem-formulation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PuQuantity {
    /// Total active-hydrogen equivalents: the equivalent balance.
    ActiveHEquivalents,
    /// NCO equivalents required at the target index.
    RequiredNcoEquivalents,
    /// Isocyanate (B-side) mass required at the target index, in grams.
    IsocyanateMass,
    /// The index `100 r`, `r = (m_B / EW_NCO) / Σ active-H equivalents`, for a stated B-side dose in grams.
    Index { isocyanate_mass_g: Rational },
}

/// A definitional quantity K-VER can recompute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Definition {
    /// Molar mass of a neutral formula, its material's isotopic composition undeclared. An unlabelled formula takes
    /// the pinned atomic-weight table; an isotope-labelled one (`[2]H`, §13.2) takes its labelled atoms' masses from
    /// the pinned nuclide-mass table and is a separate, isotope-specific claim (BD-551.02).
    MolarMass {
        formula: String,
        unit: MolarMassUnit,
    },
    /// Molar mass of a neutral formula for a material whose isotopic composition the requester declares (BD-551.03):
    /// declared outside the predicate without isotope data, it refuses `FCHEM-ID-ISOTOPE-CONVENTION`.
    MaterialMolarMass {
        formula: String,
        unit: MolarMassUnit,
        declared: IsotopicDeclaration,
    },
    /// One slot's fraction of the exact simplex derived from commanded masses.
    SimplexFraction {
        masses: BTreeMap<String, Rational>,
        slot: String,
    },
    /// The element and charge imbalance of a reaction (signed coefficients; reactants negative), exactly zero.
    ReactionBalance { terms: Vec<(String, Rational)> },
    /// A molar-mass value converted between g/mol and kg/mol.
    MassUnitConversion {
        value: RationalInterval,
        from: MolarMassUnit,
        to: MolarMassUnit,
    },
    /// A polyurethane stoichiometry quantity over a stated recipe.
    PuStoichiometry {
        recipe: Box<PuRecipe>,
        quantity: PuQuantity,
    },
}

#[doc(hidden)]
#[derive(Debug)]
pub enum DefinitionKind {}

impl IdKind for DefinitionKind {
    const KIND: &'static str = "kver-definition";
}

/// `fchem:kver-definition:<hex64>`: the identity hash a K-VER recomputation starts from.
pub type DefinitionId = Id<DefinitionKind>;

/// A formula as its composition, so that equivalent spellings (`H2O`, `OH2`) frame the same text. A text that does not
/// parse is framed as written. The two cannot collide, because a canonical text always parses.
fn composition(formula: &str) -> String {
    Formula::parse(formula).map_or_else(|_| formula.to_owned(), |parsed| parsed.canonical())
}

const fn unit_tag(unit: MolarMassUnit) -> u8 {
    match unit {
        MolarMassUnit::GramPerMole => 0,
        MolarMassUnit::KilogramPerMole => 1,
    }
}

pub(crate) const fn input_kind(kind: InputKind) -> &'static str {
    match kind {
        InputKind::Command => "command",
        InputKind::Specification => "specification",
        InputKind::Measurement => "measurement",
        InputKind::Illustrative => "illustrative",
        InputKind::Derived => "derived",
    }
}

fn encode_input(e: &mut Encoder, input: &QuantityInput) {
    e.field(&input.bounds().lo());
    e.field(&input.bounds().hi());
    e.str_field(input_kind(input.kind()));
    e.str_field(input.source());
}

fn encode_recipe(e: &mut Encoder, recipe: &PuRecipe) {
    e.field(&(recipe.polyols.len() as u64));
    for p in &recipe.polyols {
        e.str_field(&p.name);
        e.field(&p.mass_g);
        encode_input(e, p.oh_number.input());
    }
    e.field(&(recipe.additional_active_h.len() as u64));
    for a in &recipe.additional_active_h {
        e.str_field(&a.name);
        e.field(&a.mass_g);
        encode_input(e, a.equivalent_weight.input());
    }
    e.field(&(recipe.acids.len() as u64));
    for a in &recipe.acids {
        e.str_field(&a.name);
        e.field(&a.mass_g);
        encode_input(e, a.acid_number.input());
    }
    e.field(&u8::from(
        recipe.acid_convention == AcidConvention::CountActiveHydrogen,
    ));
    e.field(&recipe.water_g.is_some());
    if let Some(water) = &recipe.water_g {
        encode_input(e, water);
    }
    encode_input(e, recipe.nco_content.input());
    e.field(&recipe.target_index.value());
}

impl Definition {
    pub fn family(&self) -> Family {
        match self {
            Self::MolarMass { .. } | Self::MaterialMolarMass { .. } => Family::MolarMass,
            Self::SimplexFraction { .. } | Self::PuStoichiometry { .. } => Family::ExactRatio,
            Self::ReactionBalance { .. } => Family::Balance,
            Self::MassUnitConversion { .. } => Family::UnitConversion,
        }
    }

    /// The identity hash of the definition: every field, canonically framed. A formula counts as its composition, not
    /// as its spelling (domain tag v2; v1 framed the text as written, fc-bd-001-j5j7l).
    pub fn id(&self) -> DefinitionId {
        let mut e = Encoder::new();
        match self {
            Self::MolarMass { formula, unit } => {
                e.field(&0u8);
                e.str_field(&composition(formula));
                e.field(&unit_tag(*unit));
            }
            Self::MaterialMolarMass {
                formula,
                unit,
                declared,
            } => {
                e.field(&5u8);
                e.str_field(&composition(formula));
                e.field(&unit_tag(*unit));
                e.str_field(&declared.label());
            }
            Self::SimplexFraction { masses, slot } => {
                e.field(&1u8);
                e.field(masses);
                e.str_field(slot);
            }
            Self::ReactionBalance { terms } => {
                e.field(&2u8);
                e.field(&(terms.len() as u64));
                for (formula, coefficient) in terms {
                    e.str_field(&composition(formula));
                    e.field(coefficient);
                }
            }
            Self::MassUnitConversion { value, from, to } => {
                e.field(&3u8);
                e.field(&value.lo());
                e.field(&value.hi());
                e.field(&unit_tag(*from));
                e.field(&unit_tag(*to));
            }
            Self::PuStoichiometry { recipe, quantity } => {
                e.field(&4u8);
                encode_recipe(&mut e, recipe);
                match quantity {
                    PuQuantity::ActiveHEquivalents => e.field(&0u8),
                    PuQuantity::RequiredNcoEquivalents => e.field(&1u8),
                    PuQuantity::IsocyanateMass => e.field(&2u8),
                    PuQuantity::Index { isocyanate_mass_g } => {
                        e.field(&3u8);
                        e.field(isocyanate_mass_g);
                    }
                }
            }
        }
        hash_as_version::<_, 2>(e.finish())
    }

    /// Recompute the definition from its identity and the pinned input.
    pub fn recompute(&self) -> Result<Recomputed> {
        let id = self.id();
        let mut applicability = None;
        let mut nuclide_table = None;
        let (exact, f64_pair, semantics, table, predicate, inputs) = match self {
            Self::MolarMass { formula, unit } => {
                let table = AtomicWeightTable::pinned()?;
                let parsed = Formula::parse(formula)?;
                applicability = Some(table.predicate().clone());
                if parsed.atoms().keys().all(|atom| atom.isotope.is_none()) {
                    // The BD-050 path, unchanged: an unlabelled formula over the standard intervals.
                    let counts = parsed.neutral_element_counts()?;
                    let mass = molar_mass::molar_mass(table, &counts, *unit)?;
                    let inputs = vec![InputClaim::new(
                        "formula",
                        "identity",
                        parsed.canonical(),
                        format!("{} in {}", parsed.canonical(), unit.symbol()),
                    )];
                    (
                        mass.exact(),
                        enclosure_pair(&mass),
                        Semantics::CertifiedEnclosure,
                        Some(TableVersion::atomic_weights(table)),
                        table.applicability().to_owned(),
                        inputs,
                    )
                } else {
                    let claim =
                        material_claim(&parsed, *unit, &IsotopicDeclaration::Undeclared, false)?;
                    nuclide_table = claim.nuclides;
                    (
                        claim.exact,
                        claim.pair,
                        Semantics::CertifiedEnclosure,
                        Some(TableVersion::atomic_weights(table)),
                        claim.predicate,
                        claim.inputs,
                    )
                }
            }
            Self::MaterialMolarMass {
                formula,
                unit,
                declared,
            } => {
                let table = AtomicWeightTable::pinned()?;
                let parsed = Formula::parse(formula)?;
                applicability = Some(table.predicate().clone());
                let claim = material_claim(&parsed, *unit, declared, true)?;
                nuclide_table = claim.nuclides;
                (
                    claim.exact,
                    claim.pair,
                    Semantics::CertifiedEnclosure,
                    Some(TableVersion::atomic_weights(table)),
                    claim.predicate,
                    claim.inputs,
                )
            }
            Self::SimplexFraction { masses, slot } => {
                let derivation = ExactSimplex::from_masses(masses.clone())?;
                let fraction = derivation
                    .feed
                    .fractions()
                    .get(slot)
                    .copied()
                    .ok_or_else(|| {
                        Refusal::deny(
                            format!("slot {slot:?} is not in the commanded simplex"),
                            "Name a slot that has a commanded mass.",
                        )
                    })?;
                let inputs = masses
                    .iter()
                    .map(|(name, mass)| {
                        InputClaim::new(name, "command", "commanded mass", format!("{mass} g"))
                    })
                    .collect();
                let exact = RationalInterval::point(fraction);
                (
                    exact,
                    outward_pair(exact)?,
                    Semantics::ExactValue,
                    None,
                    format!(
                        "exact given the commanded masses (total {} g)",
                        derivation.total
                    ),
                    inputs,
                )
            }
            Self::ReactionBalance { terms } => {
                let parsed: Vec<(Formula, Rational)> = terms
                    .iter()
                    .map(|(f, c)| Ok((Formula::parse(f)?, *c)))
                    .collect::<Result<_>>()?;
                // Refuses with fchem-formula's own code when elements or charge do not balance.
                fchem_formula::conservation::verify_reaction(&parsed)?;
                let inputs = parsed
                    .iter()
                    .map(|(f, c)| {
                        InputClaim::new(
                            "species",
                            "identity",
                            f.canonical(),
                            format!("coefficient {c}"),
                        )
                    })
                    .collect();
                let exact = RationalInterval::point(Rational::ZERO);
                (
                    exact,
                    outward_pair(exact)?,
                    Semantics::ExactValue,
                    None,
                    "element and charge imbalance of the stated species and coefficients (A·N = 0, zᵀ·N = 0)".to_owned(),
                    inputs,
                )
            }
            Self::MassUnitConversion { value, from, to } => {
                let converted =
                    molar_mass::convert(MassEnclosure::from_exact(*value)?, *from, *to)?;
                let semantics = if value.lo() == value.hi() {
                    Semantics::ExactValue
                } else {
                    Semantics::CertifiedEnclosure
                };
                let inputs = vec![InputClaim::new(
                    "value",
                    "stated",
                    from.symbol(),
                    value.to_string(),
                )];
                (
                    converted.exact(),
                    enclosure_pair(&converted),
                    semantics,
                    None,
                    format!(
                        "exact SI factor between {} and {} (1 kg/mol = 1000 g/mol)",
                        from.symbol(),
                        to.symbol()
                    ),
                    inputs,
                )
            }
            Self::PuStoichiometry { recipe, quantity } => {
                let balance = fchem_formulation::compile_pu(recipe)?;
                let convention = fchem_formulation::pu_convention();
                let exact = match quantity {
                    PuQuantity::ActiveHEquivalents => balance.total_active_h_equivalents,
                    PuQuantity::RequiredNcoEquivalents => balance.required_nco_equivalents,
                    PuQuantity::IsocyanateMass => balance.required_isocyanate_mass_g,
                    PuQuantity::Index { isocyanate_mass_g } => {
                        if *isocyanate_mass_g <= Rational::ZERO {
                            return Err(Refusal::new(
                                crate::refusal::RefusalCode::Input(
                                    fchem_elements::RefusalCode::CompositionUnclosed,
                                ),
                                format!(
                                    "K-VER cannot recompute the definition: isocyanate dose {isocyanate_mass_g} g must be strictly positive"
                                ),
                                "Supply a strictly positive B-side isocyanate mass in grams.",
                            ));
                        }
                        RationalInterval::point(*isocyanate_mass_g)
                            .checked_div(balance.nco_equivalent_weight)?
                            .checked_mul(RationalInterval::point(Rational::integer(100)))?
                            .checked_div(balance.total_active_h_equivalents)?
                    }
                };
                let mut inputs: Vec<InputClaim> = Vec::new();
                for receipt in &balance.receipts {
                    for named in &receipt.inputs {
                        let claim = InputClaim::new(
                            &named.name,
                            input_kind(named.value.kind()),
                            named.value.source(),
                            named.value.bounds().to_string(),
                        );
                        if !inputs.contains(&claim) {
                            inputs.push(claim);
                        }
                    }
                }
                if let PuQuantity::Index { isocyanate_mass_g } = quantity {
                    inputs.push(InputClaim::new(
                        "isocyanate_dose",
                        "command",
                        "stated dose",
                        format!("{isocyanate_mass_g} g"),
                    ));
                }
                // §45.5 rule 3 (PD-483): an exact rational at point inputs is `ExactValue`; over datasheet ranges the
                // result is an interval, which is `CertifiedEnclosure`, never `ExactValue` (BD-065.03).
                let semantics = if exact.lo() == exact.hi() {
                    Semantics::ExactValue
                } else {
                    Semantics::CertifiedEnclosure
                };
                (
                    exact,
                    outward_pair(exact)?,
                    semantics,
                    Some(TableVersion {
                        id: convention.id.to_owned(),
                        digest: convention.content_blake3.clone(),
                    }),
                    format!(
                        "{}; exact given the stated inputs, which keep their own uncertainty and origin ({})",
                        convention.applicability, convention.status
                    ),
                    inputs,
                )
            }
        };
        let bound = semantics.bound_claim(self.family(), &id);
        Ok(Recomputed {
            exact,
            lo: f64_pair.0,
            hi: f64_pair.1,
            semantics,
            bound,
            proposition: Proposition {
                family: self.family(),
                definition: id,
                table,
                predicate,
                inputs,
                applicability,
                nuclide_table,
            },
        })
    }
}

/// The parts of a molar-mass recomputation through `fchem-elements`' isotope-conditional claim (BD-551.02/.03).
struct MaterialParts {
    exact: RationalInterval,
    pair: (f64, f64),
    predicate: String,
    inputs: Vec<InputClaim>,
    nuclides: Option<TableVersion>,
}

/// Recompute a molar mass under `declared` through `fchem_elements::isotope::molar_mass_claim`: the predicate check,
/// then standard intervals for unlabelled atoms and nuclide masses for labelled ones. A charged formula refuses as on
/// the unlabelled path (the electron-mass term is not carried). `record_declaration` adds the declaration to the input
/// claims.
fn material_claim(
    parsed: &Formula,
    unit: MolarMassUnit,
    declared: &IsotopicDeclaration,
    record_declaration: bool,
) -> Result<MaterialParts> {
    if parsed.charge() != 0 {
        // `neutral_element_counts` refuses a charged formula with fchem-formula's own code and repair.
        parsed.neutral_element_counts()?;
    }
    let table = AtomicWeightTable::pinned()?;
    let nuclides = NuclideMassTable::pinned()?;
    let counts: LabelledCounts = parsed
        .atoms()
        .iter()
        .map(|(atom, n)| {
            (
                AtomKey {
                    element: atom.element,
                    mass_number: atom.isotope,
                },
                *n,
            )
        })
        .collect();
    let claim =
        fchem_elements::isotope::molar_mass_claim(table, nuclides, &counts, declared, unit)?;
    let canonical = parsed.canonical();
    let mut inputs = vec![InputClaim::new(
        "formula",
        "identity",
        canonical.clone(),
        format!("{canonical} in {}", unit.symbol()),
    )];
    if record_declaration {
        inputs.push(InputClaim::new(
            "isotopic_composition",
            "declaration",
            "the requester's declaration, not a measurement",
            declared.label(),
        ));
    }
    let (predicate, nuclides) = match &claim.basis {
        MassBasis::StandardAtomicWeights => (table.applicability().to_owned(), None),
        MassBasis::IsotopeSpecific {
            nuclides: stamp,
            labels,
        } => {
            let atoms: Vec<String> = labels
                .iter()
                .map(|(label, n)| format!("{} x{n}", nuclide::display(*label)))
                .collect();
            (
                format!(
                    "isotope-specified: {} at their atomic masses in {}; every unlabelled atom under {}",
                    atoms.join(", "),
                    stamp.version,
                    table.applicability()
                ),
                Some(TableVersion {
                    id: stamp.version.clone(),
                    digest: stamp.digest.to_hex(),
                }),
            )
        }
    };
    Ok(MaterialParts {
        exact: claim.enclosure.exact(),
        pair: enclosure_pair(&claim.enclosure),
        predicate,
        inputs,
        nuclides,
    })
}

fn enclosure_pair(mass: &MassEnclosure) -> (f64, f64) {
    (mass.enclosure().lo(), mass.enclosure().hi())
}

fn outward_pair(exact: RationalInterval) -> Result<(f64, f64)> {
    let interval = molar_mass::outward(exact)?;
    Ok((interval.lo(), interval.hi()))
}

/// The version of the pinned table or convention a proposition is conditional on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableVersion {
    /// The table edition or convention id.
    pub id: String,
    /// Lowercase hex BLAKE3 digest of its content.
    pub digest: String,
}

impl TableVersion {
    fn atomic_weights(table: &AtomicWeightTable) -> Self {
        Self {
            id: table.edition().to_owned(),
            digest: table.digest().to_hex(),
        }
    }

    /// `id@digest`, the scope value a consuming query states.
    pub fn display(&self) -> String {
        format!("{}@{}", self.id, self.digest)
    }
}

/// One input the proposition is conditional on, with its own kind and source (§7.1: inputs keep their own
/// uncertainty and origin).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputClaim {
    pub name: String,
    /// `identity`, `command`, `specification`, `measurement`, `illustrative`, `derived` or `stated`.
    pub kind: String,
    pub source: String,
    pub value: String,
}

impl InputClaim {
    fn new(name: &str, kind: &str, source: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.to_owned(),
            kind: kind.to_owned(),
            source: source.into(),
            value: value.into(),
        }
    }
}

/// The conditional proposition a K-VER receipt records: the value holds under this table version and predicate,
/// given these inputs. It never states an experimentally verified batch property (G-ID-92, BD-551).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposition {
    pub family: Family,
    pub definition: DefinitionId,
    /// `None` when the family uses no table (exact simplex, balance, SI conversion).
    pub table: Option<TableVersion>,
    pub predicate: String,
    pub inputs: Vec<InputClaim>,
    /// The atomic-weight pack's applicability predicate (kind, the source's wording, its locator) for a molar mass
    /// (INV-ID-92; BD-551.01/.04); `None` for families without one.
    pub applicability: Option<ApplicabilityPredicate>,
    /// The nuclide-mass table an isotope-specific molar mass is conditional on (BD-551.02); `None` otherwise.
    pub nuclide_table: Option<TableVersion>,
}

impl Proposition {
    /// The scope a consuming query must state exactly: the definition and the table version.
    pub(crate) fn scope(&self) -> BTreeMap<String, String> {
        let mut scope = BTreeMap::new();
        scope.insert("definition".to_owned(), self.definition.display());
        scope.insert(
            "table".to_owned(),
            self.table
                .as_ref()
                .map_or_else(|| "none".to_owned(), TableVersion::display),
        );
        if let Some(nuclides) = &self.nuclide_table {
            scope.insert("nuclide_table".to_owned(), nuclides.display());
        }
        scope
    }
}

/// A recomputed enclosure.
#[derive(Clone, Debug, PartialEq)]
pub struct Recomputed {
    /// The exact rational interval.
    pub exact: RationalInterval,
    /// The `f64` interval the family's runtime path produces; it contains `exact`.
    pub lo: f64,
    pub hi: f64,
    pub semantics: Semantics,
    /// The §45.5 rule-5 bound claim K-VER checks before it mints `Verified` ([`Semantics::bound_claim`]).
    pub bound: BoundClaim,
    pub proposition: Proposition,
}
