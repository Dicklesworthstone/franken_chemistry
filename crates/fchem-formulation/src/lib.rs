#![forbid(unsafe_code)]

//! Exact commanded compositions and water-aware polyurethane stoichiometry.
//! Outputs are conditional arithmetic, not measurements or admission grants.
//! Supplied ranges and provenance survive conversions. Conventional constants
//! are the illustrative PU-CONV-1 values in plan section 31.2.
//!
//! Module families (`registries/loc_budget.toml`): [`units`] (formulator-native kinds), [`equivalents`] (`PU-CONV-1`
//! and the §31.2 conversions with receipts), [`simplex`] (`ExactSimplex`), [`pu`] (the SR0 PU compiler), [`route`]
//! (`ProcessRoute`), [`design`] (`FormulationId`, `ProcessRouteId`, `CandidateDesign`), [`formulation`] (the
//! ingredient catalogue: `IngredientRef`, `SpecRevisionRef`, `LotReceipt`, `IngredientCard`), [`recipe`]
//! (`FormulationSpec` = `ExactRecipe` and the `fchem.recipe.v1` reader), [`basis`] (derived commanded bases) and
//! [`refusal`].

pub mod basis;
pub mod design;
pub mod equivalents;
pub mod formulation;
pub mod pu;
pub mod recipe;
pub mod refusal;
pub mod route;
pub mod simplex;
pub mod units;

pub use basis::coupled::{
    CoupledMassFraction, EnclosureMethod, EnclosureStatus, FractionEnclosure, MassState,
};
pub use basis::foam::{FoamGasPoint, FoamGasSupport, WaterReaction};
pub use basis::pcm_budget::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, JointLatentEnclosure, JointLatentPoint,
    LatentEnclosure, LatentPoint, LatentQuantityEnclosure, PcmJointState, PcmLatentBudget,
    PcmLatentSegment,
};
pub use basis::realized::{FoamComposition, FoamEnclosure, FoamRealization};
pub use basis::{BasisStep, FinalAfterCo2Rows};
pub use design::{CandidateDesign, FormulationId, ProcessRouteId};
pub use equivalents::{
    ConventionReceipt, Conversion, ConversionReceipt, PuConstants, pu_constants, pu_convention,
};
/// The exact rational every amount, fraction and simplex here is stated in (re-exported so a consumer that may not
/// depend on fchem-elements, such as the fchem-vv journey target, can name the values this crate hands out).
pub use fchem_elements::{Rational, RationalInterval};
pub use formulation::{
    IngredientCard, IngredientId, IngredientRef, LicenseTier, LotReceipt, OpaqueGrade, Role,
    SpecRevisionRef, Supplier, parse_canonical_molecule_smiles, parse_linear_flory_schulz_polymer,
};
pub use pu::bound::{BoundPuBalance, PuBinding, compile_bound_pu};
pub use pu::{
    AcidConvention, AcidInput, EquivalentInput, PolyolInput, PuBalance, PuRecipe, compile_pu,
    compile_pu_with_slots,
};
pub use recipe::{
    AmountDecl, BasisDecl, CompiledRecipe, ExactRecipe, FormulationSpec, RecipeDecl, Slot,
    SlotDecl, TargetIndex,
};
pub use refusal::{FormulationCode, FormulationRefusal, FormulationResult};
pub use route::{Operation, ProcessRoute};
pub use simplex::{AmountBasis, ExactSimplex, SimplexDerivation};
pub use units::{
    AcidNumber, CoreMassFraction, Density, EquivalentWeight, InputKind, IsocyanateIndex,
    NamedInput, NcoContent, OhNumber, QuantityInput, Unit,
};

pub const MAX_SLOTS: usize = 64;
