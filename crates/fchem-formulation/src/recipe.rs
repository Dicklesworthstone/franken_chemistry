//! Commanded recipes with immutable, separately versioned ingredient references.
//!
//! This is the executable identity slice of plan §§30.2 and 31.1. A recipe's
//! identity describes its composition, roles and allocation to packages/stages;
//! its input amounts and basis remain available as a separate derivation trace.
//! Lot receipts and achieved composition never enter that identity. A digest of
//! an opaque grade is not a claim that its chemical structure is resolved.

use crate::{ExactSimplex, MAX_SLOTS, invalid, label, nonnegative};
use fchem_elements::codec::{Canonical, Encoder, Id, IdKind};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_molgraph::Molecule;
use fchem_polymer::PolymerSpec;
use std::collections::{BTreeMap, BTreeSet};

const MAX_INGREDIENT_DEPTH: usize = 8;
const MAX_INGREDIENT_NODES: usize = 64;

/// Caller-declared source classification, not a verified licence or use grant.
/// No source payload is stored or redistributed by these reference types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceTier {
    OpenRedistributable,
    ShareAlikeIsolated,
    AttributedFactsBounded,
    QuarantinedNoRedistribute,
}

impl SourceTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenRedistributable => "T-OPEN",
            Self::ShareAlikeIsolated => "T-SHAREALIKE",
            Self::AttributedFactsBounded => "T-FACTS",
            Self::QuarantinedNoRedistribute => "T-QUARANTINE",
        }
    }
}

/// One immutable specification revision, identified by the full document hash.
/// The hash and tier are declarations; they do not authenticate unseen bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecRevisionRef {
    document_blake3: String,
    revision: String,
    tier: SourceTier,
}

impl SpecRevisionRef {
    pub fn new(
        document_blake3: impl Into<String>,
        revision: impl Into<String>,
        tier: SourceTier,
    ) -> Result<Self> {
        let document_blake3 = document_blake3.into();
        if document_blake3.len() != 64
            || !document_blake3
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(invalid(
                "a specification reference needs a full 64-character lowercase BLAKE3 digest",
                "Hash the exact specification document; supply every digest byte, not a display prefix.",
            ));
        }
        let revision = revision.into();
        label(&revision, "specification revision")?;
        Ok(Self {
            document_blake3,
            revision,
            tier,
        })
    }

    pub fn document_blake3(&self) -> &str {
        &self.document_blake3
    }

    pub fn revision(&self) -> &str {
        &self.revision
    }

    pub fn tier(&self) -> SourceTier {
        self.tier
    }
}

impl Canonical for SpecRevisionRef {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("specification-reference.v1", |e| {
            e.text(&self.document_blake3)?;
            e.text(&self.revision)?;
            e.text(self.tier.as_str())
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpaqueGrade {
    supplier: String,
    grade: String,
    spec: SpecRevisionRef,
}

impl OpaqueGrade {
    pub fn supplier(&self) -> &str {
        &self.supplier
    }

    pub fn grade(&self) -> &str {
        &self.grade
    }

    pub fn spec(&self) -> &SpecRevisionRef {
        &self.spec
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmSubassembly {
    core: Box<IngredientRef>,
    shell: Box<IngredientRef>,
    core_mass_fraction: RationalInterval,
}

impl PcmSubassembly {
    pub fn core(&self) -> &IngredientRef {
        &self.core
    }

    pub fn shell(&self) -> &IngredientRef {
        &self.shell
    }

    pub fn core_mass_fraction(&self) -> RationalInterval {
        self.core_mass_fraction
    }
}

/// A molecular constitution, polymer population specification, commercial grade, or capsule.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IngredientRef {
    Molecule(Molecule),
    Polymer(Box<PolymerSpec>),
    OpaqueGrade(OpaqueGrade),
    PcmSubassembly(PcmSubassembly),
}

impl IngredientRef {
    /// Retain the declared population and its distribution basis as a recipe ingredient.
    pub fn polymer(spec: PolymerSpec) -> Self {
        Self::Polymer(Box::new(spec))
    }

    pub fn opaque_grade(
        supplier: impl Into<String>,
        grade: impl Into<String>,
        spec: SpecRevisionRef,
    ) -> Result<Self> {
        let supplier = supplier.into();
        let grade = grade.into();
        label(&supplier, "supplier")?;
        label(&grade, "grade")?;
        Ok(Self::OpaqueGrade(OpaqueGrade {
            supplier,
            grade,
            spec,
        }))
    }

    /// Keep the capsule's declared core fraction as an interval, never a midpoint.
    pub fn pcm_subassembly(
        core: IngredientRef,
        shell: IngredientRef,
        core_mass_fraction: RationalInterval,
    ) -> Result<Self> {
        if core_mass_fraction.lo() < Rational::ZERO || core_mass_fraction.hi() > Rational::ONE {
            return Err(invalid(
                "capsule core mass fraction must lie in [0, 1]",
                "Supply the capsule specification's bounded core fraction without replacing it by a midpoint.",
            ));
        }
        let value = Self::PcmSubassembly(PcmSubassembly {
            core: Box::new(core),
            shell: Box::new(shell),
            core_mass_fraction,
        });
        let (depth, nodes) = value.shape();
        if depth > MAX_INGREDIENT_DEPTH || nodes > MAX_INGREDIENT_NODES {
            return Err(invalid(
                "ingredient subassembly exceeds the bounded reference tree",
                "Use at most 8 reference levels and 64 total core/shell references per ingredient.",
            ));
        }
        Ok(value)
    }

    fn shape(&self) -> (usize, usize) {
        match self {
            Self::Molecule(_) | Self::Polymer(_) | Self::OpaqueGrade(_) => (1, 1),
            Self::PcmSubassembly(pcm) => {
                let (core_depth, core_nodes) = pcm.core.shape();
                let (shell_depth, shell_nodes) = pcm.shell.shape();
                (
                    1 + core_depth.max(shell_depth),
                    1 + core_nodes + shell_nodes,
                )
            }
        }
    }

    /// Require known structural composition. A molecular graph provides no assay,
    /// property specification, or declaration of participating functional sites.
    pub fn require_resolved_composition(&self) -> Result<()> {
        let needed = match self {
            Self::Molecule(_) => return Ok(()),
            Self::Polymer(_) => "Supply an identified individual chain, including its degree of polymerization and end groups, for a single-formula calculation. The repeat unit and molar-mass moments describe a population.".into(),
            Self::OpaqueGrade(grade) => format!(
                "Resolve the chemical composition of supplier {:?}, grade {:?}, specification revision {:?} against document {} before performing a composition-dependent calculation.",
                grade.supplier, grade.grade, grade.spec.revision, grade.spec.document_blake3,
            ),
            Self::PcmSubassembly(_) => {
                "Resolve the core and shell structures/compositions against their pinned specifications; a core fraction alone does not resolve either component.".into()
            }
        };
        Err(Refusal::new(
            RefusalCode::UnknownComposition,
            "the ingredient reference retains unresolved chemical composition",
            needed,
        ))
    }
}

impl Canonical for IngredientRef {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        match self {
            Self::Molecule(molecule) => {
                encoder.record("ingredient.molecule.v1", |e| e.value(&molecule.id()?))
            }
            Self::Polymer(polymer) => {
                encoder.record("ingredient.polymer.v1", |e| e.value(&polymer.id()?))
            }
            Self::OpaqueGrade(grade) => encoder.record("ingredient.opaque-grade.v1", |e| {
                e.text(&grade.supplier)?;
                e.text(&grade.grade)?;
                e.value(&grade.spec)
            }),
            Self::PcmSubassembly(pcm) => encoder.record("ingredient.pcm-subassembly.v1", |e| {
                e.value(pcm.core.as_ref())?;
                e.value(pcm.shell.as_ref())?;
                e.rational(pcm.core_mass_fraction.lo())?;
                e.rational(pcm.core_mass_fraction.hi())
            }),
        }
    }
}

/// A batch's lot declaration, deliberately separate from commanded identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LotReceipt {
    ingredient: IngredientRef,
    lot: String,
    certificate_blake3: Option<String>,
}

impl LotReceipt {
    pub fn new(
        ingredient: IngredientRef,
        lot: impl Into<String>,
        certificate_blake3: Option<String>,
    ) -> Result<Self> {
        let lot = lot.into();
        label(&lot, "lot")?;
        if let Some(hash) = &certificate_blake3 {
            // Apply the same full-width document identity rule, without assigning
            // a licence tier to the certificate or storing its payload.
            SpecRevisionRef::new(hash, "certificate", SourceTier::QuarantinedNoRedistribute)?;
        }
        Ok(Self {
            ingredient,
            lot,
            certificate_blake3,
        })
    }

    pub fn ingredient(&self) -> &IngredientRef {
        &self.ingredient
    }

    pub fn lot(&self) -> &str {
        &self.lot
    }

    pub fn certificate_blake3(&self) -> Option<&str> {
        self.certificate_blake3.as_deref()
    }
}

/// Declared ingredient role, never an achieved material property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Polyol,
    Isocyanate,
    Extender,
    Crosslinker,
    Catalyst,
    Plasticizer,
    Water,
    Surfactant,
    Solvent,
    PcmCapsule,
    Filler,
}

impl Role {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Polyol => "polyol",
            Self::Isocyanate => "isocyanate",
            Self::Extender => "extender",
            Self::Crosslinker => "crosslinker",
            Self::Catalyst => "catalyst",
            Self::Plasticizer => "plasticizer",
            Self::Water => "water",
            Self::Surfactant => "surfactant",
            Self::Solvent => "solvent",
            Self::PcmCapsule => "pcm-capsule",
            Self::Filler => "filler",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    ingredient: IngredientRef,
    role: Role,
    package: String,
    stage: String,
}

impl Slot {
    pub fn new(
        ingredient: IngredientRef,
        role: Role,
        package: impl Into<String>,
        stage: impl Into<String>,
    ) -> Result<Self> {
        let package = package.into();
        let stage = stage.into();
        label(&package, "package")?;
        label(&stage, "stage")?;
        Ok(Self {
            ingredient,
            role,
            package,
            stage,
        })
    }

    pub fn ingredient(&self) -> &IngredientRef {
        &self.ingredient
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn package(&self) -> &str {
        &self.package
    }

    pub fn stage(&self) -> &str {
        &self.stage
    }
}

impl Canonical for Slot {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("formulation-slot.v1", |e| {
            e.value(&self.ingredient)?;
            e.text(self.role.as_str())?;
            e.text(&self.package)?;
            e.text(&self.stage)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecipeBasis {
    MassGrams,
    MassFraction,
    Pphp { polyol_reference: BTreeSet<String> },
}

/// Typed names avoid collisions between a package called "feed" and feed itself.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BasisScope {
    Feed,
    Package(String),
    Stage(String),
    Solids,
}

impl Canonical for BasisScope {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("commanded-basis-scope.v1", |e| match self {
            Self::Feed => e.text("feed"),
            Self::Solids => e.text("solids"),
            Self::Package(name) => {
                e.text("package")?;
                e.text(name)
            }
            Self::Stage(name) => {
                e.text("stage")?;
                e.text(name)
            }
        })
    }
}

/// Trace of one explicit normalization, retaining the declared units/basis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasisDerivation {
    source_basis: RecipeBasis,
    source_amounts: BTreeMap<String, Rational>,
    total: Rational,
    simplex: ExactSimplex,
}

impl BasisDerivation {
    fn normalize(
        source_basis: &RecipeBasis,
        source_amounts: BTreeMap<String, Rational>,
        total: Rational,
    ) -> Result<Self> {
        let fractions = source_amounts
            .iter()
            .map(|(name, amount)| Ok((name.clone(), amount.checked_div(total)?)))
            .collect::<Result<_>>()?;
        Ok(Self {
            source_basis: source_basis.clone(),
            source_amounts,
            total,
            simplex: ExactSimplex::new(fractions)?,
        })
    }

    pub fn source_basis(&self) -> &RecipeBasis {
        &self.source_basis
    }

    pub fn source_amounts(&self) -> &BTreeMap<String, Rational> {
        &self.source_amounts
    }

    /// Total in the entered basis, not necessarily grams.
    pub fn total(&self) -> Rational {
        self.total
    }

    pub fn simplex(&self) -> &ExactSimplex {
        &self.simplex
    }
}

#[derive(Debug)]
pub enum FormulationKind {}

impl IdKind for FormulationKind {
    const KIND: &'static str = "formulation";
}

pub type FormulationId = Id<FormulationKind>;

/// Validated commanded recipe. Entry trace and normalized semantic identity are
/// distinct: uniformly scaling all commanded masses preserves `FormulationId`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulationSpec {
    slots: BTreeMap<String, Slot>,
    amounts: BTreeMap<String, Rational>,
    entry_basis: RecipeBasis,
    bases: BTreeMap<BasisScope, BasisDerivation>,
    nonvolatile_fractions: Option<BTreeMap<String, Rational>>,
}

pub type ExactRecipe = FormulationSpec;

impl FormulationSpec {
    pub fn new(
        slots: BTreeMap<String, Slot>,
        amounts: BTreeMap<String, Rational>,
        entry_basis: RecipeBasis,
    ) -> Result<Self> {
        if slots.is_empty() || slots.len() > MAX_SLOTS || slots.keys().ne(amounts.keys()) {
            return Err(invalid(
                "a recipe needs 1..=64 slots and exactly one commanded amount for every slot",
                "Supply identical slot/amount key sets; missing ingredients and unmatched amounts are never inferred.",
            ));
        }
        for (name, amount) in &amounts {
            label(name, "slot name")?;
            nonnegative(*amount, "commanded slot amount")?;
        }
        let feed = match &entry_basis {
            RecipeBasis::MassGrams => ExactSimplex::from_masses(amounts.clone())?.feed,
            RecipeBasis::MassFraction => ExactSimplex::new(amounts.clone())?,
            RecipeBasis::Pphp { polyol_reference } => {
                for name in polyol_reference {
                    if slots.get(name).map(Slot::role) != Some(Role::Polyol) {
                        return Err(invalid(
                            format!(
                                "pphp reference slot {name:?} is absent or not declared as a polyol"
                            ),
                            "Name only declared polyol slots in the 100-part reference; use a mass basis for another reference convention.",
                        ));
                    }
                }
                ExactSimplex::from_pphp(amounts.clone(), polyol_reference.clone())?.feed
            }
        };
        let total = sum(&amounts)?;
        let mut bases = BTreeMap::from([(
            BasisScope::Feed,
            BasisDerivation {
                source_basis: entry_basis.clone(),
                source_amounts: amounts.clone(),
                total,
                simplex: feed,
            },
        )]);
        let mut groups: BTreeMap<BasisScope, BTreeMap<String, Rational>> = BTreeMap::new();
        for (name, slot) in &slots {
            for scope in [
                BasisScope::Package(slot.package.clone()),
                BasisScope::Stage(slot.stage.clone()),
            ] {
                groups
                    .entry(scope)
                    .or_default()
                    .insert(name.clone(), amounts[name]);
            }
        }
        for (scope, source_amounts) in groups {
            let total = sum(&source_amounts)?;
            // A zero-only group has no normalization denominator. Its explicit
            // zero commands stay in slots/amounts/feed, with no invented basis.
            if total.is_zero() {
                continue;
            }
            bases.insert(
                scope,
                BasisDerivation::normalize(&entry_basis, source_amounts, total)?,
            );
        }
        Ok(Self {
            slots,
            amounts,
            entry_basis,
            bases,
            nonvolatile_fractions: None,
        })
    }

    /// Derive a commanded solids basis from explicit nonvolatile mass fractions.
    /// Fractions are declarations for each wet ingredient, including mixtures.
    /// The projection does not assert a measured dry yield or a cured film state.
    pub fn with_solids(
        mut self,
        nonvolatile_fractions: BTreeMap<String, Rational>,
    ) -> Result<Self> {
        if self.amounts.keys().ne(nonvolatile_fractions.keys()) {
            return Err(invalid(
                "the solids declaration must cover exactly the commanded slots",
                "Declare one nonvolatile mass fraction for every slot; use exact zero for a fully volatile ingredient.",
            ));
        }
        let mut contributions = BTreeMap::new();
        for (name, fraction) in &nonvolatile_fractions {
            if !(Rational::ZERO..=Rational::ONE).contains(fraction) {
                return Err(invalid(
                    format!("nonvolatile mass fraction for {name:?} is outside [0,1]"),
                    "Supply the declared nonvolatile mass fraction as an exact number from zero to one.",
                ));
            }
            contributions.insert(name.clone(), self.amounts[name].checked_mul(*fraction)?);
        }
        let total = sum(&contributions)?;
        if total.is_zero() {
            return Err(invalid(
                "the declared solids basis has a zero denominator",
                "Use the feed basis for an entirely volatile recipe, or correct the declared nonvolatile contributions.",
            ));
        }
        let basis = BasisDerivation::normalize(&self.entry_basis, contributions, total)?;
        self.bases.insert(BasisScope::Solids, basis);
        self.nonvolatile_fractions = Some(nonvolatile_fractions);
        Ok(self)
    }

    pub fn nonvolatile_fractions(&self) -> Option<&BTreeMap<String, Rational>> {
        self.nonvolatile_fractions.as_ref()
    }

    pub fn slots(&self) -> &BTreeMap<String, Slot> {
        &self.slots
    }

    pub fn amounts(&self) -> &BTreeMap<String, Rational> {
        &self.amounts
    }

    pub fn entry_basis(&self) -> &RecipeBasis {
        &self.entry_basis
    }

    pub fn feed(&self) -> &ExactSimplex {
        // Every successful constructor stores the feed before grouping.
        &self.bases[&BasisScope::Feed].simplex
    }

    pub fn bases(&self) -> &BTreeMap<BasisScope, BasisDerivation> {
        &self.bases
    }

    pub fn id(&self) -> Result<FormulationId> {
        FormulationId::of(self)
    }

    /// Exact commanded fractions are bookkeeping, not batch property admission.
    pub const fn admitted(&self) -> bool {
        false
    }
}

fn sum(amounts: &BTreeMap<String, Rational>) -> Result<Rational> {
    amounts
        .values()
        .try_fold(Rational::ZERO, |total, value| total.checked_add(*value))
}

impl Canonical for FormulationSpec {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("formulation.v1", |e| {
            e.sequence(|e| {
                for (name, slot) in &self.slots {
                    e.record("named-slot.v1", |e| {
                        e.text(name)?;
                        e.value(slot)
                    })?;
                }
                Ok(())
            })?;
            e.sequence(|e| {
                for (scope, basis) in &self.bases {
                    e.record("named-commanded-simplex.v1", |e| {
                        e.value(scope)?;
                        e.value(basis.simplex.fractions())
                    })?;
                }
                Ok(())
            })?;
            // Absent declarations retain the original canonical byte sequence.
            // The projection's simplex alone loses the absolute solids loading.
            if let Some(fractions) = &self.nonvolatile_fractions {
                e.record("commanded-nonvolatile-fractions.v1", |e| e.value(fractions))?;
            }
            Ok(())
        })
    }
}
