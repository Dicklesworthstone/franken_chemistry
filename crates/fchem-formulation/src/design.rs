//! `FormulationId`, `CandidateDesign` and the identity kinds this crate owns (§30.2; §31.1; BD-041.05).
//!
//! `CandidateDesign = (FormulationId, ProcessRouteId, Option<MaterialArchitecture id>)` is the subject every claim is
//! built on (§13.4; §30.2 kind `candidate`). The recipe and the route are hashed separately, so the same recipe under a
//! different cure is a different candidate. At M0 the architecture is always `None`, meaning one uniform layer
//! (ADR-043; `MaterialArchitecture`, `Layer` and `Interface` are BD-308's working types at M2), and there is no
//! constructor that sets it.
//!
//! Identities of different kinds never convert into one another; a route id offered as a formulation id does not
//! compile:
//!
//! ```compile_fail,E0308
//! use fchem_formulation::{CandidateDesign, FormulationId, ProcessRouteId};
//! let route = ProcessRouteId::from_full_bytes([1u8; 32]);
//! let _ = CandidateDesign::new(route, route);
//! ```

pub use crate::route::{ProcessRouteId, RouteKind};
use fchem_elements::codec::{Canonical, Decoder, Encoder, Id, IdKind, malformed};

/// Identity kind of a formulation (§30.2 kind `formulation`).
#[derive(Debug)]
pub enum FormulationKind {}
impl IdKind for FormulationKind {
    const KIND: &'static str = "formulation";
}
/// `fchem:formulation:<hex64>`: the full 32-byte identity of a `FormulationSpec` (an `ExactRecipe`).
pub type FormulationId = Id<FormulationKind>;

/// Identity kind of a candidate design (§30.2 kind `candidate`).
#[derive(Debug)]
pub enum CandidateKind {}
impl IdKind for CandidateKind {
    const KIND: &'static str = "candidate";
}
pub type CandidateDesignId = Id<CandidateKind>;

/// Identity kind of a material architecture (BD-308, M2). No value of it is built at M0.
#[derive(Debug)]
pub enum ArchitectureKind {}
impl IdKind for ArchitectureKind {
    const KIND: &'static str = "architecture";
}
pub type MaterialArchitectureId = Id<ArchitectureKind>;

/// The (recipe, route, architecture) triple a claim's subject is built on (§31.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CandidateDesign {
    formulation: FormulationId,
    route: ProcessRouteId,
    architecture: Option<MaterialArchitectureId>,
}

impl CandidateDesign {
    /// The M0 candidate: `architecture` is `None`, one uniform layer.
    pub fn new(formulation: FormulationId, route: ProcessRouteId) -> Self {
        Self {
            formulation,
            route,
            architecture: None,
        }
    }
    pub const fn formulation(&self) -> FormulationId {
        self.formulation
    }
    pub const fn route(&self) -> ProcessRouteId {
        self.route
    }
    /// `None` at M0: one uniform layer.
    pub const fn architecture(&self) -> Option<MaterialArchitectureId> {
        self.architecture
    }
    /// `fchem:candidate:<hex64>`.
    pub fn id(&self) -> CandidateDesignId {
        Id::of(self)
    }
}

impl Canonical for CandidateDesign {
    type Kind = CandidateKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.formulation);
        encoder.field(&self.route);
        encoder.field(&self.architecture);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let formulation = decoder.field()?;
        let route = decoder.field()?;
        let architecture: Option<MaterialArchitectureId> = decoder.field()?;
        if architecture.is_some() {
            return Err(malformed(
                "a candidate with an architecture is BD-308's (M2); at M0 the architecture is None",
            ));
        }
        Ok(Self {
            formulation,
            route,
            architecture,
        })
    }
}
