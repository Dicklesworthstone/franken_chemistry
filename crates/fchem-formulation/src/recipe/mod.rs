//! `FormulationSpec` (= `ExactRecipe`), the commanded recipe, and its compiler (§31.1, §31.5–§31.7; BD-041.01, .02,
//! .04, .05).
//!
//! A recipe declares named slots (ingredient, role, package, stage), exact rational commanded amounts on one entry
//! basis (`mass_g`, `pphp` relative to a declared polyol slot set, or `mass_fraction`), optionally a target isocyanate
//! index (with its `count_water`, `count_amines` and `count_acids` conventions) and an isocyanate slot whose amount is
//! `from_index`. Compiling it:
//!
//! 1. checks the water rule: an index needs a declared water slot (an explicit `"0"` is the dry declaration) and
//!    `count_water = true` (§31.7; IW-05); `count_amines` must be declared true when an equivalent weight counts NH
//!    sites;
//! 2. compiles the active-hydrogen balance twice under `PU-CONV-1`: at the labelled nominal of every datasheet input
//!    (a midpoint is never taken, INV-DATA-04) and over the full datasheet ranges;
//! 3. resolves a `from_index` slot to the exact dose at the labelled nominals (a commanded amount is exact because it
//!    is a command), and reports the index that dose achieves over the ranges as an interval;
//! 4. derives the commanded bases `feed`, `package-<P>` per declared package and `solids` exactly, recording each step;
//!    a sum that does not close, a negative amount or a declared total that the slots do not reproduce refuses and no
//!    normalized simplex is emitted (§31.1 "a mass-balance error is refused, never normalized away").
//!
//! The `final-after-co2` basis is not a commanded basis: it belongs to a `RealizedComposition` (§31.8, BD-554).
//! `FormulationId` hashes the slots (ingredient, role, package, stage, volatility) and the exact simplex of every
//! derived basis; it does not hash batch size, entry basis, lots or receipts (§30.2).

pub mod bound;
mod file;
pub mod toml;
pub mod weighed;

use crate::MAX_SLOTS;
use crate::basis::{BasisStep, derive_bases};
use crate::design::{CandidateDesign, FormulationId, FormulationKind};
use crate::equivalents::{Conversion, ConversionReceipt, achieved_index};
use crate::formulation::{IngredientCard, IngredientKind, IngredientRef, Role};
use crate::pu::{
    AcidConvention, AcidInput, EquivalentInput, PolyolInput, PuBalance, PuRecipe,
    compile_pu_for_recipe_sites,
};
use crate::refusal::{FormulationRefusal, FormulationResult};
use crate::route::ProcessRoute;
use crate::simplex::ExactSimplex;
use crate::units::{CoreMassFraction, IsocyanateIndex, QuantityInput};
use fchem_elements::codec::{Canonical, Decoder, Encoder, Field, Id, malformed};
use fchem_elements::{Rational, RefusalCode};
use std::collections::{BTreeMap, BTreeSet};

pub use bound::{BoundRecipePu, RecipePuContext};
pub use file::{RECIPE_SCHEMA, ValueOrigin};

pub type SlotName = String;
pub type BasisName = String;

const MAX_LABEL_BYTES: usize = 128;

fn bad_label(text: &str) -> bool {
    text.trim().is_empty() || text.len() > MAX_LABEL_BYTES
}

/// One recipe slot (§31.1 `Slot { ingredient, role, package, stage }`), plus whether it is volatile for the `solids`
/// basis ([U] default: a solvent slot is volatile and no other is, unless the recipe says `volatile`; water is not
/// volatile by default because it reacts with isocyanate and stays largely in the polymer as urea).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    ingredient: IngredientRef,
    role: Role,
    package: Option<String>,
    stage: Option<String>,
    volatile: bool,
}

impl Slot {
    /// Refuses a blank or overlong package or stage label (`FCHEM-ID-COMPOSITION-UNCLOSED`).
    pub fn new(
        ingredient: IngredientRef,
        role: Role,
        package: Option<String>,
        stage: Option<String>,
    ) -> FormulationResult<Self> {
        for label in package.iter().chain(stage.iter()) {
            if bad_label(label) {
                return Err(FormulationRefusal::core(
                    RefusalCode::CompositionUnclosed,
                    format!(
                        "package or stage label {label:?} is blank or longer than {MAX_LABEL_BYTES} bytes"
                    ),
                    "Name packages (A, B) and stages with short nonblank labels.",
                ));
            }
        }
        Ok(Self {
            ingredient,
            volatile: role == Role::Solvent,
            role,
            package,
            stage,
        })
    }
    /// Override the default volatility for the `solids` basis.
    pub fn with_volatile(mut self, volatile: bool) -> Self {
        self.volatile = volatile;
        self
    }
    pub const fn ingredient(&self) -> &IngredientRef {
        &self.ingredient
    }
    pub const fn role(&self) -> Role {
        self.role
    }
    pub fn package(&self) -> Option<&str> {
        self.package.as_deref()
    }
    pub fn stage(&self) -> Option<&str> {
        self.stage.as_deref()
    }
    pub const fn volatile(&self) -> bool {
        self.volatile
    }
}

/// The basis the commanded amounts are entered on (§31.1 `BasisDecl`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BasisDecl {
    MassGrams,
    /// Parts per hundred of the declared polyol slot set, whose parts total exactly 100. A ratio basis, never a simplex.
    Pphp {
        reference: BTreeSet<SlotName>,
    },
    /// Exact mass fractions that must already sum to one; never normalized.
    MassFraction,
}

/// A target isocyanate index and its counting conventions (§31.5–§31.6 `target_index`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetIndex {
    pub value: IsocyanateIndex,
    /// Must be `Some(true)` whenever the index is compiled (§31.7: mandatory with a water role).
    pub count_water: Option<bool>,
    /// Must be `Some(true)` when an equivalent weight counts NH sites.
    pub count_amines: Option<bool>,
    /// Whether declared acid (COOH) equivalents enter the index; default off (§31.2 [U]).
    pub count_acids: bool,
}

/// A slot's commanded amount: exact, or derived from the target index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AmountDecl {
    Exact(Rational),
    FromIndex,
}

/// One declared slot with its amount, its datasheet card and nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotDecl {
    pub name: SlotName,
    pub slot: Slot,
    pub amount: AmountDecl,
    pub card: Option<IngredientCard>,
}

/// A recipe as declared, before compilation (`fchem.recipe.v1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeDecl {
    pub entry_basis: BasisDecl,
    pub slots: Vec<SlotDecl>,
    pub target_index: Option<TargetIndex>,
    /// Declared totals by basis name (`feed`, `package-A`, …) in entry units; a mismatch is a mass-balance error.
    pub declared_totals: BTreeMap<BasisName, Rational>,
    pub route: Option<ProcessRoute>,
    /// The declared core mass fraction (range and labelled nominal) of each PCM-capsule slot.
    pub core_fractions: BTreeMap<SlotName, CoreMassFraction>,
}

/// The commanded recipe: slots, exact amounts, entry basis, the derived commanded simplices and their steps, and the
/// conversion receipts of its compilation (§31.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulationSpec {
    slots: BTreeMap<SlotName, Slot>,
    amounts: BTreeMap<SlotName, Rational>,
    entry_basis: BasisDecl,
    derived: BTreeMap<BasisName, ExactSimplex>,
    steps: Vec<BasisStep>,
    receipts: Vec<ConversionReceipt>,
}

/// The commanded recipe; exact because it is a command, not a measurement (§31.1).
pub type ExactRecipe = FormulationSpec;

fn unclosed(reason: impl Into<String>, repair: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::core(RefusalCode::CompositionUnclosed, reason, repair)
}

impl FormulationSpec {
    /// Build a spec from exact commanded amounts and derive its commanded bases. Refuses unknown or missing slots,
    /// more than [`MAX_SLOTS`] slots, negative amounts, a non-closing simplex and `i128` overflow.
    pub fn from_amounts(
        slots: BTreeMap<SlotName, Slot>,
        amounts: BTreeMap<SlotName, Rational>,
        entry_basis: BasisDecl,
    ) -> FormulationResult<Self> {
        Self::build(slots, amounts, entry_basis, &BTreeMap::new(), Vec::new())
    }

    fn build(
        slots: BTreeMap<SlotName, Slot>,
        amounts: BTreeMap<SlotName, Rational>,
        entry_basis: BasisDecl,
        declared_totals: &BTreeMap<BasisName, Rational>,
        receipts: Vec<ConversionReceipt>,
    ) -> FormulationResult<Self> {
        if slots.is_empty() || slots.len() > MAX_SLOTS {
            return Err(unclosed(
                format!("a recipe needs 1..={MAX_SLOTS} slots"),
                "Declare a bounded, nonempty set of slots.",
            ));
        }
        if slots.keys().ne(amounts.keys()) {
            return Err(unclosed(
                "every slot needs exactly one commanded amount and every amount a slot",
                "Give each declared slot one amount.",
            ));
        }
        let (derived, steps) = derive_bases(&slots, &amounts, &entry_basis)?;
        for (basis, declared) in declared_totals {
            let step = steps.iter().find(|s| &s.basis == basis).ok_or_else(|| {
                unclosed(
                    format!(
                        "a declared total names basis {basis:?}, which the recipe does not derive"
                    ),
                    "Declare totals for `feed` or `package-<P>` bases only.",
                )
            })?;
            if step.total != *declared {
                return Err(unclosed(
                    format!(
                        "mass-balance error on {basis}: declared total {declared}, slots sum to {}; nothing is normalized",
                        step.total
                    ),
                    "Correct the slot amounts or the declared total; a mass-balance error is never normalized away.",
                ));
            }
        }
        Ok(Self {
            slots,
            amounts,
            entry_basis,
            derived,
            steps,
            receipts,
        })
    }

    pub const fn slots(&self) -> &BTreeMap<SlotName, Slot> {
        &self.slots
    }
    pub const fn amounts(&self) -> &BTreeMap<SlotName, Rational> {
        &self.amounts
    }
    pub const fn entry_basis(&self) -> &BasisDecl {
        &self.entry_basis
    }
    /// The derived commanded simplices: `feed`, `package-<P>`, `solids`.
    pub const fn derived(&self) -> &BTreeMap<BasisName, ExactSimplex> {
        &self.derived
    }
    pub fn basis(&self, name: &str) -> Option<&ExactSimplex> {
        self.derived.get(name)
    }
    /// The recorded derivation step of every basis.
    pub fn steps(&self) -> &[BasisStep] {
        &self.steps
    }
    /// The exact total (in entry units) a derived basis normalizes by.
    pub fn basis_total(&self, name: &str) -> Option<Rational> {
        self.steps.iter().find(|s| s.basis == name).map(|s| s.total)
    }
    pub fn receipts(&self) -> &[ConversionReceipt] {
        &self.receipts
    }

    /// Fractions on `basis` merged by ingredient identity: two slots holding the same ingredient count as one component
    /// (G-VV-CG3-07; the Gibbs-paradox guard, PD-31). Composition-dependent consumers read this, never the per-slot map.
    pub fn ingredient_fractions(
        &self,
        basis: &str,
    ) -> FormulationResult<BTreeMap<Id<IngredientKind>, Rational>> {
        let simplex = self.derived.get(basis).ok_or_else(|| {
            unclosed(
                format!("the recipe derives no basis {basis:?}"),
                "Ask for `feed`, `package-<P>` or `solids`.",
            )
        })?;
        let mut merged: BTreeMap<_, Rational> = BTreeMap::new();
        for (name, fraction) in simplex.fractions() {
            let id = self.slots[name].ingredient.id();
            let entry = merged.entry(id).or_insert(Rational::ZERO);
            *entry = entry.checked_add(*fraction)?;
        }
        Ok(merged)
    }

    /// `fchem:formulation:<hex64>` over slots and the exact simplex of every derived commanded basis.
    pub fn id(&self) -> FormulationId {
        Id::of(self)
    }
}

impl Field for Slot {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.canonical(&self.ingredient);
        encoder.field(&self.role.tag());
        encoder.field(&self.package);
        encoder.field(&self.stage);
        encoder.field(&self.volatile);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let ingredient: IngredientRef = decoder.canonical()?;
        let role = Role::from_tag(decoder.field()?)?;
        let package: Option<String> = decoder.field()?;
        let stage: Option<String> = decoder.field()?;
        let volatile: bool = decoder.field()?;
        Ok(Slot::new(ingredient, role, package, stage)
            .map_err(|r| malformed(&r.reason))?
            .with_volatile(volatile))
    }
}

/// The simplex of one basis as a field (its slot→fraction map).
struct SimplexField(BTreeMap<SlotName, Rational>);
impl Field for SimplexField {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let map: BTreeMap<SlotName, Rational> = decoder.field()?;
        ExactSimplex::new(map.clone())?;
        Ok(Self(map))
    }
}

/// The identity content of a spec: what `FormulationId` hashes. Decoding it yields the slots and simplices back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulationContent {
    pub slots: BTreeMap<SlotName, Slot>,
    pub bases: BTreeMap<BasisName, ExactSimplex>,
}

fn encode_content(
    encoder: &mut Encoder,
    slots: &BTreeMap<SlotName, Slot>,
    bases: &BTreeMap<BasisName, ExactSimplex>,
) {
    encoder.field(slots);
    let simplices: BTreeMap<BasisName, SimplexField> = bases
        .iter()
        .map(|(name, simplex)| (name.clone(), SimplexField(simplex.fractions().clone())))
        .collect();
    encoder.field(&simplices);
}

impl Canonical for FormulationSpec {
    type Kind = FormulationKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encode_content(encoder, &self.slots, &self.derived);
    }
    /// A spec cannot be rebuilt from its identity alone (amounts and entry basis are not hashed); decode the
    /// [`FormulationContent`] instead.
    fn decode_fields(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Err(malformed(
            "a FormulationSpec is not decoded from its identity encoding; decode FormulationContent",
        ))
    }
}

impl Canonical for FormulationContent {
    type Kind = FormulationKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encode_content(encoder, &self.slots, &self.bases);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let slots: BTreeMap<SlotName, Slot> = decoder.field()?;
        let simplices: BTreeMap<BasisName, SimplexField> = decoder.field()?;
        let mut bases = BTreeMap::new();
        for (name, SimplexField(map)) in simplices {
            if map.keys().any(|slot| !slots.contains_key(slot)) {
                return Err(malformed(
                    "a basis names a slot the content does not declare",
                ));
            }
            bases.insert(name, ExactSimplex::new(map)?);
        }
        Ok(Self { slots, bases })
    }
}

impl FormulationSpec {
    /// The identity content ([`FormulationContent`]) this spec hashes.
    pub fn content(&self) -> FormulationContent {
        FormulationContent {
            slots: self.slots.clone(),
            bases: self.derived.clone(),
        }
    }
}

/// A compiled recipe: the commanded spec, the active-hydrogen balance at the labelled nominals and over the datasheet
/// ranges, and the index the commanded isocyanate dose achieves. Nothing here is admitted; `admitted()` is false.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledRecipe {
    pub spec: FormulationSpec,
    pub cards: BTreeMap<SlotName, IngredientCard>,
    pub target_index: Option<TargetIndex>,
    /// The balance at every input's labelled nominal (exact points).
    pub balance_nominal: Option<PuBalance>,
    /// The balance over the full datasheet ranges (exact interval endpoints).
    pub balance_range: Option<PuBalance>,
    /// The index the commanded isocyanate amount achieves at the nominals.
    pub achieved_index_nominal: Option<Conversion>,
    /// The index the commanded isocyanate amount achieves over the ranges.
    pub achieved_index_range: Option<Conversion>,
    /// The exact PU inputs `balance_nominal` was compiled from (BD-065: a K-VER `PuStoichiometry` definition
    /// recomputes the balance from these, never from the reported result).
    pub pu_nominal: Option<PuRecipe>,
    /// The exact PU inputs `balance_range` was compiled from.
    pub pu_range: Option<PuRecipe>,
    pub route: Option<ProcessRoute>,
    pub core_fractions: BTreeMap<SlotName, CoreMassFraction>,
}

impl CompiledRecipe {
    pub fn admitted(&self) -> bool {
        false
    }
    /// The candidate design `(FormulationId, ProcessRouteId)` when the recipe declares a route (architecture `None`).
    pub fn candidate(&self) -> Option<CandidateDesign> {
        self.route
            .as_ref()
            .map(|route| CandidateDesign::new(self.spec.id(), route.id()))
    }
}

fn missing_axis(reason: impl Into<String>, repair: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::core(RefusalCode::MissingAxis, reason, repair)
}
fn unstated(reason: impl Into<String>, repair: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::core(RefusalCode::UnstatedUncertainty, reason, repair)
}

/// Inputs for the PU balance: the active-H rows, the water total, the isocyanate slot.
struct BalanceInputs<'a> {
    polyols: Vec<(String, Rational, &'a crate::units::OhNumber)>,
    equivalents: Vec<(String, Rational, &'a crate::units::EquivalentWeight)>,
    acids: Vec<(String, Rational, &'a crate::units::AcidNumber)>,
    water: Rational,
    opaque_water: bool,
    isocyanate: (&'a str, &'a crate::units::NcoContent),
}

impl BalanceInputs<'_> {
    fn recipe(&self, target: &TargetIndex, nominal: bool) -> FormulationResult<PuRecipe> {
        let pick = |q: &QuantityInput| -> FormulationResult<QuantityInput> {
            if nominal {
                Ok(q.at_nominal()?)
            } else {
                Ok(q.clone())
            }
        };
        Ok(PuRecipe {
            polyols: self
                .polyols
                .iter()
                .map(|(name, mass, oh)| {
                    Ok(PolyolInput {
                        name: name.clone(),
                        mass_g: *mass,
                        oh_number: crate::units::OhNumber::new(pick(oh.input())?)?,
                    })
                })
                .collect::<FormulationResult<_>>()?,
            additional_active_h: self
                .equivalents
                .iter()
                .map(|(name, mass, ew)| {
                    Ok(EquivalentInput {
                        name: name.clone(),
                        mass_g: *mass,
                        equivalent_weight: crate::units::EquivalentWeight::new(pick(ew.input())?)?,
                    })
                })
                .collect::<FormulationResult<_>>()?,
            acids: self
                .acids
                .iter()
                .map(|(name, mass, an)| {
                    Ok(AcidInput {
                        name: name.clone(),
                        mass_g: *mass,
                        acid_number: crate::units::AcidNumber::new(pick(an.input())?)?,
                    })
                })
                .collect::<FormulationResult<_>>()?,
            acid_convention: if target.count_acids {
                AcidConvention::CountActiveHydrogen
            } else {
                AcidConvention::ExcludeDeclared
            },
            water_g: Some(if self.opaque_water {
                QuantityInput::specified(
                    crate::RationalInterval::point(self.water),
                    "sum of commanded water-role masses; opaque water grades are declared wholly ordinary H2O under PU-CONV-1, not measured batch purity",
                )?
                .with_nominal(self.water)?
            } else {
                QuantityInput::command(self.water)
            }),
            nco_content: crate::units::NcoContent::new(pick(self.isocyanate.1.input())?)?,
            target_index: target.value,
        })
    }
}

impl RecipeDecl {
    /// Parse a `fchem.recipe.v1` document (the TOML subset of §31.5–§31.6).
    pub fn from_toml(text: &str) -> FormulationResult<Self> {
        file::read(text)
    }

    /// Check the declaration before either the production balance or its water counterfactual reads it.
    fn validate_declaration(&self) -> FormulationResult<Option<&SlotDecl>> {
        if self.slots.is_empty() || self.slots.len() > MAX_SLOTS {
            return Err(unclosed(
                format!("a recipe needs 1..={MAX_SLOTS} slots"),
                "Declare a bounded, nonempty set of slots.",
            ));
        }
        let mut names = BTreeSet::new();
        for decl in &self.slots {
            crate::units::label(&decl.name, "slot name")?;
            if let AmountDecl::Exact(value) = decl.amount {
                crate::units::nonnegative(value, &decl.name)?;
            }
            if !names.insert(decl.name.as_str()) {
                return Err(unclosed(
                    format!("slot {:?} is declared twice", decl.name),
                    "Give every slot a unique name; split one ingredient into two slots only under two names.",
                ));
            }
            if let Some(card) = &decl.card {
                if card.ingredient() != decl.slot.ingredient() {
                    return Err(unclosed(
                        format!(
                            "slot {:?} carries a datasheet card for a different ingredient identity",
                            decl.name
                        ),
                        "Bind the datasheet card to the slot's exact ingredient and specification revision; a matching name does not establish matching chemistry.",
                    ));
                }
                if !card.roles().contains(&decl.slot.role()) {
                    return Err(unclosed(
                        format!(
                            "slot {:?} uses role {:?}, which its ingredient card does not declare",
                            decl.name,
                            decl.slot.role().name()
                        ),
                        "Declare the intended role on the matching ingredient card, or correct the slot's role.",
                    ));
                }
            }
        }
        let from_index: Vec<&SlotDecl> = self
            .slots
            .iter()
            .filter(|d| d.amount == AmountDecl::FromIndex)
            .collect();
        if from_index.len() > 1 {
            return Err(unclosed(
                "more than one slot is `from_index`",
                "Derive one isocyanate slot from the index; command the others exactly.",
            ));
        }
        if let Some(decl) = from_index.first() {
            if decl.slot.role() != Role::Isocyanate {
                return Err(unclosed(
                    format!(
                        "slot {:?} is `from_index` but its role is not isocyanate",
                        decl.name
                    ),
                    "Only the isocyanate slot's amount derives from the target index.",
                ));
            }
            if self.target_index.is_none() {
                return Err(missing_axis(
                    "a `from_index` amount needs a target_index",
                    "Declare target_index = { value = \"…\", count_water = true }.",
                ));
            }
            if self.entry_basis == BasisDecl::MassFraction {
                return Err(unclosed(
                    "a `from_index` amount cannot be resolved on a mass-fraction entry basis",
                    "Enter the recipe in mass_g or pphp; fractions follow from the derived feed basis.",
                ));
            }
        }
        // PU-CONV-1 is for ordinary, neutral H2O. The water role does not turn another explicitly named
        // molecule or an isotope-labelled one into that species. Opaque water grades retain the same declared
        // ordinary-water convention as compile_bound_pu; their identity never establishes batch purity.
        if self
            .slots
            .iter()
            .any(|decl| decl.slot.role() == Role::Water)
        {
            let ordinary_water = fchem_molgraph::read_smiles("O")?.id()?;
            for decl in &self.slots {
                if decl.slot.role() == Role::Water
                    && !matches!(decl.slot.ingredient(), IngredientRef::OpaqueGrade(_))
                    && !matches!(
                        decl.slot.ingredient(),
                        IngredientRef::Molecule(id) if *id == ordinary_water
                    )
                {
                    return Err(unclosed(
                        format!(
                            "water slot {:?} does not identify the ordinary H2O molecule required by PU-CONV-1",
                            decl.name
                        ),
                        "Supply neutral, unlabelled water, or declare an opaque water grade as wholly ordinary H2O; isotope-specific and mixed water inventories need their own conversion convention.",
                    ));
                }
            }
        }
        Ok(from_index.first().copied())
    }

    /// Compile the declared recipe (module docs, steps 1–4).
    pub fn compile(&self) -> FormulationResult<CompiledRecipe> {
        let from_index = self.validate_declaration()?;
        let cards: BTreeMap<SlotName, IngredientCard> = self
            .slots
            .iter()
            .filter_map(|d| d.card.clone().map(|c| (d.name.clone(), c)))
            .collect();

        let mut amounts: BTreeMap<SlotName, Rational> = BTreeMap::new();
        for decl in &self.slots {
            if let AmountDecl::Exact(value) = decl.amount {
                amounts.insert(decl.name.clone(), value);
            }
        }

        let mut receipts = Vec::new();
        let (mut balance_nominal, mut balance_range) = (None, None);
        let (mut achieved_nominal, mut achieved_range) = (None, None);
        let (mut pu_nominal, mut pu_range) = (None, None);
        if let Some(target) = &self.target_index {
            let inputs = self.balance_inputs(target, &amounts)?;
            let nominal_inputs = inputs.recipe(target, true)?;
            let range_inputs = inputs.recipe(target, false)?;
            let (nominal, _) = compile_pu_for_recipe_sites(&nominal_inputs)?;
            let (range, _) = compile_pu_for_recipe_sites(&range_inputs)?;
            pu_nominal = Some(nominal_inputs);
            pu_range = Some(range_inputs);
            if let Some(decl) = from_index {
                // A command is exact: the dose at the labelled nominals, with its trace in the receipts.
                amounts.insert(decl.name.clone(), nominal.required_isocyanate_mass_g.lo());
            }
            let iso_amount = amounts[inputs.isocyanate.0];
            let nco = inputs.isocyanate.1;
            achieved_nominal = Some(achieved_index(
                iso_amount,
                &crate::units::NcoContent::new(nco.input().at_nominal()?)?,
                nominal.total_active_h_equivalents,
            )?);
            achieved_range = Some(achieved_index(
                iso_amount,
                nco,
                range.total_active_h_equivalents,
            )?);
            receipts.extend(nominal.receipts.iter().cloned());
            balance_nominal = Some(nominal);
            balance_range = Some(range);
        }

        let slots: BTreeMap<SlotName, Slot> = self
            .slots
            .iter()
            .map(|d| (d.name.clone(), d.slot.clone()))
            .collect();
        let spec = FormulationSpec::build(
            slots,
            amounts,
            self.entry_basis.clone(),
            &self.declared_totals,
            receipts,
        )?;
        if let Some(route) = &self.route {
            if route.inputs().is_some() {
                route.validate_recipe_binding(&spec)?;
            }
        }
        Ok(CompiledRecipe {
            spec,
            cards,
            target_index: self.target_index,
            balance_nominal,
            balance_range,
            achieved_index_nominal: achieved_nominal,
            pu_nominal,
            pu_range,
            achieved_index_range: achieved_range,
            route: self.route.clone(),
            core_fractions: self.core_fractions.clone(),
        })
    }

    fn balance_inputs<'a>(
        &'a self,
        target: &TargetIndex,
        amounts: &BTreeMap<SlotName, Rational>,
    ) -> FormulationResult<BalanceInputs<'a>> {
        let water_slots: Vec<&SlotDecl> = self
            .slots
            .iter()
            .filter(|d| d.slot.role() == Role::Water)
            .collect();
        if water_slots.is_empty() {
            return Err(unstated(
                "an index is compiled but the recipe declares no water slot; an absent water slot is not a dry-batch \
                 declaration",
                "Declare a water slot with the total participating water including residual moisture, or amount \"0\" \
                 as an explicit dry assumption.",
            ));
        }
        if target.count_water != Some(true) {
            return Err(unstated(
                "count_water is not set true for a recipe with a water slot: water would be dropped from the index",
                "Set count_water = true in target_index; water is two active-hydrogen equivalents per mole (§31.7).",
            ));
        }
        let mut water = Rational::ZERO;
        for decl in &water_slots {
            let AmountDecl::Exact(value) = decl.amount else {
                return Err(unclosed(
                    "a water slot cannot be `from_index`",
                    "Command the water amount exactly.",
                ));
            };
            water = water.checked_add(value)?;
        }
        let mut inputs = BalanceInputs {
            polyols: Vec::new(),
            equivalents: Vec::new(),
            acids: Vec::new(),
            water,
            opaque_water: water_slots
                .iter()
                .any(|decl| matches!(decl.slot.ingredient(), IngredientRef::OpaqueGrade(_))),
            isocyanate: ("", self.isocyanate_card()?.1),
        };
        inputs.isocyanate.0 = self.isocyanate_card()?.0;
        // OH and COOH are disjoint site families, even when their capacities come from one ingredient card.
        // When a recipe needs both, qualify *every* contribution with the slot's ordinal in lexicographic
        // name order and its site family. This is injective even when a user names another slot like one of
        // the generated labels. Append the human-readable name when it fits the kernel's label bound; the
        // full name always remains in the specification. Single-channel recipes keep their original labels.
        let qualify_sites = self.slots.iter().any(|decl| {
            !matches!(decl.slot.role(), Role::Water | Role::Isocyanate)
                && decl
                    .card
                    .as_ref()
                    .is_some_and(|card| card.oh_number().is_some() && card.acid_number().is_some())
        });
        let slot_ordinals: BTreeMap<&str, usize> = if qualify_sites {
            self.slots
                .iter()
                .map(|decl| decl.name.as_str())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .enumerate()
                .map(|(ordinal, name)| (name, ordinal))
                .collect()
        } else {
            BTreeMap::new()
        };
        let site_name = |name: &str, family: &str| {
            if qualify_sites {
                let site = format!("slot:{:02}:{family}", slot_ordinals[name]);
                if site.len() + 1 + name.len() <= crate::units::MAX_LABEL_BYTES {
                    format!("{site}:{name}")
                } else {
                    site
                }
            } else {
                name.to_owned()
            }
        };
        for decl in &self.slots {
            let role = decl.slot.role();
            if matches!(role, Role::Water | Role::Isocyanate) {
                continue;
            }
            let Some(card) = &decl.card else {
                if matches!(role, Role::Polyol | Role::Crosslinker | Role::Extender) {
                    return Err(missing_axis(
                        format!(
                            "{} slot {:?} states no OH number or equivalent weight",
                            role.name(),
                            decl.name
                        ),
                        "State the datasheet OH number range (with its labelled nominal) or the active-H equivalent \
                         weight.",
                    ));
                }
                continue;
            };
            let mass = amounts[&decl.name];
            if card.equivalent_weight().is_some()
                && (card.oh_number().is_some() || card.acid_number().is_some())
            {
                return Err(unclosed(
                    format!(
                        "slot {:?} declares a total active-H equivalent weight together with OH or acid capacity",
                        decl.name
                    ),
                    "Use either the total active-H equivalent weight or disjoint OH and COOH site capacities; the same hydrogen sites cannot be counted twice.",
                ));
            }
            if let Some(oh) = card.oh_number() {
                inputs.polyols.push((site_name(&decl.name, "OH"), mass, oh));
            }
            if let Some(ew) = card.equivalent_weight() {
                if target.count_amines != Some(true) {
                    return Err(missing_axis(
                        format!(
                            "slot {:?} counts active hydrogen through an equivalent weight, which includes NH sites, \
                             but count_amines is not declared true",
                            decl.name
                        ),
                        "Declare count_amines = true, or supply an NH-free equivalent weight for the slot.",
                    ));
                }
                inputs
                    .equivalents
                    .push((site_name(&decl.name, "active-H"), mass, ew));
            }
            if let Some(an) = card.acid_number() {
                inputs.acids.push((site_name(&decl.name, "COOH"), mass, an));
            }
            if matches!(role, Role::Polyol | Role::Crosslinker | Role::Extender)
                && card.oh_number().is_none()
                && card.equivalent_weight().is_none()
            {
                return Err(missing_axis(
                    format!(
                        "{} slot {:?} states no OH number or equivalent weight",
                        role.name(),
                        decl.name
                    ),
                    "State the datasheet OH number range or the active-H equivalent weight.",
                ));
            }
        }
        Ok(inputs)
    }

    fn isocyanate_card(&self) -> FormulationResult<(&str, &crate::units::NcoContent)> {
        let isocyanates: Vec<&SlotDecl> = self
            .slots
            .iter()
            .filter(|d| d.slot.role() == Role::Isocyanate)
            .collect();
        let [decl] = isocyanates.as_slice() else {
            return Err(missing_axis(
                format!(
                    "an index needs exactly one isocyanate slot; the recipe has {}",
                    isocyanates.len()
                ),
                "Declare one isocyanate slot with its NCO content; blends of isocyanates are not compiled at M0.",
            ));
        };
        let nco = decl
            .card
            .as_ref()
            .and_then(IngredientCard::nco_content)
            .ok_or_else(|| {
                missing_axis(
                    format!("isocyanate slot {:?} states no NCO content", decl.name),
                    "State the datasheet NCO mass percent range with its labelled nominal.",
                )
            })?;
        Ok((decl.name.as_str(), nco))
    }

    /// The balance with water forced to an explicit zero: the "water forgotten" counterfactual of §31.5–§31.6 (the
    /// IW-05 under-dose), computed for comparison rows only after the original recipe compiles, including its
    /// basis and declared totals. It is never a recipe's compiled balance.
    pub fn counterfactual_without_water(&self) -> FormulationResult<PuBalance> {
        let mut inputs = self.compile()?.pu_nominal.ok_or_else(|| {
            missing_axis(
                "the counterfactual needs a target_index",
                "Declare target_index.",
            )
        })?;
        inputs.water_g = Some(QuantityInput::command(Rational::ZERO));
        Ok(compile_pu_for_recipe_sites(&inputs)?.0)
    }
}
