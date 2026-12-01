//! Ingredient identity and structure resolution: an ingredient reference is hashed into an identity record whatever its
//! case, and resolved to a [`StructureRef`] or a typed refusal (§30.2, §30.7 J-A note, §31.1; BD-043.07).
//!
//! [`IngredientRef`], [`OpaqueGrade`], [`SpecRevisionRef`], [`Supplier`] and [`LicenseTier`] are `fchem-formulation`'s
//! (BD-041.03, the §30.2 owner), re-exported here; the opaque-grade design first built here as an interim stand-in
//! moved there unchanged in encoding, except that `IngredientRef`'s `Canonical` VERSION is 2: `Polymer` carries a
//! `PolymerSpecId` and `PcmSubassembly` its core, shell and core mass fraction (§31.1), so a version-1 record (polymer
//! by repeat-unit `MoleculeId`, subassembly by formulation id) cannot decode as the new layout. An opaque grade is a
//! first-class identity (§31.1 "structure may stay hidden"; §31.4): [`IngredientRef::id`] hashes it like any other
//! case, and only [`ResolveStructure::resolve`], which asks for a structure, refuses it.
//!
//! Resolution is fail-closed where §30.2 names no structure kind: `StructureKind` has no polymer-spec member and no
//! capsule-subassembly member, so a `Polymer` or `PcmSubassembly` reference refuses `FCHEM-ID-MISSING-AXIS` rather
//! than relabel a spec hash as a repeat unit or a capsule as a formulation (OPEN; the plan names the kind first).
//!
//! An ingredient reference carries no lot: a lot is a receipt and never part of an ingredient reference (INV-ID-08),
//! so there is no lot case or field to build:
//!
//! ```compile_fail
//! let _ = fchem_registry::IngredientRef::Lot("lot-0001".to_owned());
//! ```

use crate::refusal::{Refusal, RefusalCode};
use crate::structure::StructureRef;

pub use fchem_formulation::formulation::{
    IngredientKind, IngredientRef, LicenseTier, OpaqueGrade, SpecRevisionRef, Supplier,
};

/// Structure resolution for an ingredient reference (an extension of `fchem-formulation`'s type).
pub trait ResolveStructure {
    /// The ingredient's structure, or a typed refusal: `FCHEM-ID-UNKNOWN-COMPOSITION` for an opaque grade (nothing is
    /// inferred from a grade name), `FCHEM-ID-MISSING-AXIS` for a polymer spec or a capsule subassembly (no §30.2
    /// structure kind). This is structure resolution, not identity: every case still has an [`IngredientRef::id`].
    fn resolve(&self) -> Result<StructureRef, Refusal>;
}

impl ResolveStructure for IngredientRef {
    fn resolve(&self) -> Result<StructureRef, Refusal> {
        match self {
            Self::Molecule(id) => Ok(StructureRef::molecule(id)),
            Self::Polymer(id) => Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!(
                    "polymer spec {} has no §30.2 structure kind: StructureKind names no polymer-spec member, and a \
                     spec hash is not a repeat-unit graph",
                    id.display()
                ),
                "Resolve the spec's repeat units as RepeatUnit structures, or wait for the plan to name a polymer \
                 structure kind keyed by PolymerSpecId.",
            )),
            Self::PcmSubassembly { .. } => Err(Refusal::new(
                RefusalCode::MissingAxis,
                "a capsule subassembly (core, shell, core mass fraction) has no §30.2 structure kind and is not a \
                 formulation identity",
                "Resolve the core and the shell as ingredients of their own.",
            )),
            Self::OpaqueGrade(grade) => Err(Refusal::new(
                RefusalCode::UnknownComposition,
                format!(
                    "opaque grade {:?} (supplier {}, spec revision {:?}, {}) has no stated composition",
                    grade.grade(),
                    grade
                        .supplier()
                        .name()
                        .map_or_else(|| "not named by its spec".to_owned(), |n| format!("{n:?}")),
                    grade.spec().revision(),
                    grade.spec().tier(),
                ),
                "Supply the grade's composition as molecules or a polymer spec, or keep it opaque and use measured \
                 cards only.",
            )),
        }
    }
}
