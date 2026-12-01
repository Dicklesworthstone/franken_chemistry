//! `SpecimenRef` (kind `specimen`): which physical or virtual object a readout is about (§24, §24.1, §30.2, §30.8;
//! BD-045.01).
//!
//! Hashed content (§30.2): the recipe and its revision, the realized route receipt (measured) or the nominal route and
//! the virtual binding (virtual), the geometry/stack, the cut and the parent links. A virtual specimen binds its solver
//! versions, seed and conditioning stage, is marked synthetic and has no lot (§24); a measured one has a lot and never
//! a solver or seed. `SpecimenRef` carries no foil role: a foil role belongs to an assignment in one task's frozen
//! cohort, never to the material (INV-GYM-15), so there is no field to set:
//!
//! ```compile_fail
//! # use fchem_specimen::SpecimenRef;
//! fn foil(s: &SpecimenRef) -> bool { s.foil_role().is_some() }
//! ```
//!
//! The wire-carried id newtypes (`specimen`, `exposure`, `checkpoint`) belong in `fchem-elements`' codec module
//! (§43.1, BD-032), which does not declare them yet; until it does, this crate declares the kinds and `Id<K>` aliases.

use crate::exposure::ExposureSegment;
use crate::history::{ExposureHistory, ExposureHistoryId};
use crate::refusal::{Refusal, RefusalCode};
use crate::{Hash32, blank, undecodable};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fchem_registry::{Chemistry, FormulationId, MaterialState, PhaseTag, ProcessRouteId};
use fs_blake3::ContentHash;
use std::collections::BTreeMap;

/// Identity kind of a specimen (§30.2 kind `specimen`).
#[derive(Debug)]
pub enum SpecimenKind {}

impl IdKind for SpecimenKind {
    const KIND: &'static str = "specimen";
}

/// The 32-byte id of a specimen.
pub type SpecimenId = Id<SpecimenKind>;

/// `CandidateDesign = (FormulationId, ProcessRouteId)` (§24.1, §31.1), interim here until BD-041.05's type lands. The
/// §31.1 `architecture` (`None` = one uniform layer) is not carried yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CandidateDesign {
    pub formulation: FormulationId,
    pub route: ProcessRouteId,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Origin {
    /// A physical specimen: its lot and the receipt of the route it actually went through.
    Measured {
        lot: String,
        route_receipt: ContentHash,
    },
    /// A virtual specimen: solver name → version, seed and the mandatory conditioning stage.
    Virtual {
        solvers: BTreeMap<String, String>,
        seed: u64,
        conditioning: ExposureHistory,
    },
}

/// A specimen identity. Built only by [`SpecimenRef::measured`], [`VirtualSpecimen::build`] and [`SpecimenRef::cut`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SpecimenRef {
    design: CandidateDesign,
    recipe_revision: u32,
    origin: Origin,
    geometry: String,
    cut: Option<String>,
    parents: Vec<SpecimenId>,
}

fn check_label(label: &str, field: &str, repair: &str) -> Result<(), Refusal> {
    if blank(label) {
        Err(Refusal::missing(field, repair))
    } else {
        Ok(())
    }
}

impl SpecimenRef {
    /// A physical specimen from a lab sheet or an open raw dataset: lot, realized route receipt, geometry/stack.
    ///
    /// §24.1 makes `ingest.observation` (capability `ingest:admin`, BD-151) the only verb that creates measured
    /// specimens; that verb is not built yet, so this identity constructor is public at M0 and the capability gate
    /// arrives with BD-151. It can never set a solver, a seed or the synthetic mark. Refuses `FCHEM-ID-MISSING-AXIS`
    /// for a blank lot or geometry.
    pub fn measured(
        design: CandidateDesign,
        recipe_revision: u32,
        lot: &str,
        route_receipt: ContentHash,
        geometry: &str,
    ) -> Result<Self, Refusal> {
        check_label(lot, "the lot", "State the lot printed on the lab sheet.")?;
        check_label(
            geometry,
            "the geometry/stack",
            "State the specimen geometry and layer stack.",
        )?;
        Ok(Self {
            design,
            recipe_revision,
            origin: Origin::Measured {
                lot: lot.to_owned(),
                route_receipt,
            },
            geometry: geometry.to_owned(),
            cut: None,
            parents: Vec::new(),
        })
    }

    /// Start a virtual specimen of `design` with geometry class `geometry` (§24.1 `specimen.new`).
    pub fn virtual_specimen(design: CandidateDesign, geometry: &str) -> VirtualSpecimen {
        VirtualSpecimen {
            design,
            geometry: geometry.to_owned(),
            recipe_revision: 0,
            solvers: BTreeMap::new(),
            seed: None,
            conditioning: None,
        }
    }

    /// A cut of this specimen: a new specimen whose parent link is this one, with cut label `label`. The recipe,
    /// route, origin and geometry are inherited. Refuses `FCHEM-ID-MISSING-AXIS` for a blank label.
    pub fn cut(&self, label: &str) -> Result<Self, Refusal> {
        check_label(
            label,
            "the cut label",
            "Name the cut (position, orientation, piece).",
        )?;
        Ok(Self {
            cut: Some(label.to_owned()),
            parents: vec![self.id()],
            ..self.clone()
        })
    }

    /// `true` for a virtual specimen (§24: `synthetic: true`), so it is never mistaken for a lot.
    pub fn is_synthetic(&self) -> bool {
        matches!(self.origin, Origin::Virtual { .. })
    }

    /// The lot; `None` for a virtual specimen, which has none.
    pub fn lot(&self) -> Option<&str> {
        match &self.origin {
            Origin::Measured { lot, .. } => Some(lot),
            Origin::Virtual { .. } => None,
        }
    }

    /// The realized route receipt; `None` for a virtual specimen.
    pub fn route_receipt(&self) -> Option<ContentHash> {
        match &self.origin {
            Origin::Measured { route_receipt, .. } => Some(*route_receipt),
            Origin::Virtual { .. } => None,
        }
    }

    /// The virtual binding: solver versions, seed and conditioning stage; `None` for a measured specimen.
    pub fn virtual_binding(&self) -> Option<(&BTreeMap<String, String>, u64, &ExposureHistory)> {
        match &self.origin {
            Origin::Virtual {
                solvers,
                seed,
                conditioning,
            } => Some((solvers, *seed, conditioning)),
            Origin::Measured { .. } => None,
        }
    }

    /// The conditioning history's id, for a virtual specimen.
    pub fn conditioning_id(&self) -> Option<ExposureHistoryId> {
        self.virtual_binding().map(|(_, _, c)| c.id())
    }

    pub const fn design(&self) -> CandidateDesign {
        self.design
    }

    pub const fn recipe_revision(&self) -> u32 {
        self.recipe_revision
    }

    pub fn geometry(&self) -> &str {
        &self.geometry
    }

    pub fn cut_label(&self) -> Option<&str> {
        self.cut.as_deref()
    }

    pub fn parents(&self) -> &[SpecimenId] {
        &self.parents
    }

    /// The §30.3 material state of this specimen's material: the recipe's formulation, the achieved phase and the
    /// nominal route. The specimen, its lot, cut, parents and any exposure never enter it (INV-ID-11; G-ID-06).
    pub fn material_state(&self, phase: PhaseTag) -> MaterialState {
        MaterialState::new(
            Chemistry::Formulation(self.design.formulation),
            phase,
            self.design.route,
        )
    }

    /// The specimen's id: BLAKE3 over its canonical encoding under `org.franken-chemistry.specimen.v1`.
    pub fn id(&self) -> SpecimenId {
        Id::of(self)
    }

    /// `fchem:specimen:<hex64>`.
    pub fn display(&self) -> String {
        self.id().display()
    }

    /// `fchem.specimen.<hex64>`.
    pub fn pack_safe(&self) -> String {
        self.id().pack_safe()
    }
}

/// A virtual specimen under construction. [`VirtualSpecimen::build`] refuses it without solver versions, a seed or a
/// conditioning stage; nothing is defaulted.
#[derive(Clone, Debug)]
pub struct VirtualSpecimen {
    design: CandidateDesign,
    geometry: String,
    recipe_revision: u32,
    solvers: BTreeMap<String, String>,
    seed: Option<u64>,
    conditioning: Option<ExposureHistory>,
}

impl VirtualSpecimen {
    #[must_use]
    pub fn recipe_revision(mut self, revision: u32) -> Self {
        self.recipe_revision = revision;
        self
    }

    /// Bind one solver and its version (repeat for each solver the specimen's rung runs).
    #[must_use]
    pub fn solver(mut self, name: &str, version: &str) -> Self {
        self.solvers.insert(name.to_owned(), version.to_owned());
        self
    }

    /// The specimen seed. Sibling specimens of one stochastic rung take distinct seeds (§24.1).
    #[must_use]
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }

    /// The conditioning stage: the ordered exposure the specimen goes through before its test.
    #[must_use]
    pub fn conditioning(mut self, segments: Vec<ExposureSegment>) -> Self {
        self.conditioning = Some(ExposureHistory::new(segments));
        self
    }

    /// Refuses `FCHEM-ID-MISSING-AXIS` without a solver version or seed (or with a blank solver name, version or
    /// geometry), and `FCHEM-PROT-NO-CONDITIONING` without a non-empty conditioning stage (§24.1).
    pub fn build(self) -> Result<SpecimenRef, Refusal> {
        if self.solvers.is_empty() {
            return Err(Refusal::missing(
                "the solver version",
                "Bind every solver the virtual specimen's rung runs, with its version.",
            ));
        }
        for (name, version) in &self.solvers {
            check_label(name, "a solver name", "Name the solver.")?;
            check_label(version, "a solver version", "State the solver's version.")?;
        }
        let Some(seed) = self.seed else {
            return Err(Refusal::missing(
                "the specimen seed",
                "Give the virtual specimen its seed; siblings take distinct seeds.",
            ));
        };
        let conditioning = match self.conditioning {
            Some(history) if !history.is_empty() => history,
            _ => {
                return Err(Refusal::new(
                    RefusalCode::NoConditioning,
                    "a virtual specimen without a conditioning stage",
                    "Supply the conditioning history the protocol requires before the test.",
                ));
            }
        };
        check_label(
            &self.geometry,
            "the geometry class",
            "Name the geometry class.",
        )?;
        Ok(SpecimenRef {
            design: self.design,
            recipe_revision: self.recipe_revision,
            origin: Origin::Virtual {
                solvers: self.solvers,
                seed,
                conditioning,
            },
            geometry: self.geometry,
            cut: None,
            parents: Vec::new(),
        })
    }
}

impl Canonical for SpecimenRef {
    type Kind = SpecimenKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.design.formulation);
        encoder.field(&self.design.route);
        encoder.field(&self.recipe_revision);
        match &self.origin {
            Origin::Measured { lot, route_receipt } => {
                encoder.field(&1u8);
                encoder.str_field(lot);
                encoder.field(&Hash32(*route_receipt));
            }
            Origin::Virtual {
                solvers,
                seed,
                conditioning,
            } => {
                encoder.field(&2u8);
                encoder.field(solvers);
                encoder.field(seed);
                encoder.canonical(conditioning);
            }
        }
        encoder.str_field(&self.geometry);
        encoder.field(&self.cut);
        encoder.field(&self.parents);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let design = CandidateDesign {
            formulation: decoder.field()?,
            route: decoder.field()?,
        };
        let recipe_revision: u32 = decoder.field()?;
        let specimen = match decoder.field::<u8>()? {
            1 => {
                let lot: String = decoder.field()?;
                let Hash32(route_receipt) = decoder.field()?;
                let geometry: String = decoder.field()?;
                SpecimenRef::measured(design, recipe_revision, &lot, route_receipt, &geometry)
                    .map_err(undecodable)?
            }
            2 => {
                let solvers: BTreeMap<String, String> = decoder.field()?;
                let seed: u64 = decoder.field()?;
                let conditioning: ExposureHistory = decoder.canonical()?;
                let geometry: String = decoder.field()?;
                let mut builder = SpecimenRef::virtual_specimen(design, &geometry)
                    .recipe_revision(recipe_revision)
                    .seed(seed)
                    .conditioning(conditioning.segments().to_vec());
                for (name, version) in &solvers {
                    builder = builder.solver(name, version);
                }
                builder.build().map_err(undecodable)?
            }
            other => {
                return Err(codec::malformed(&format!(
                    "specimen origin byte {other} is neither measured (1) nor virtual (2)"
                )));
            }
        };
        let cut: Option<String> = decoder.field()?;
        if let Some(label) = &cut {
            check_label(label, "the cut label", "").map_err(undecodable)?;
        }
        let parents: Vec<SpecimenId> = decoder.field()?;
        Ok(SpecimenRef {
            cut,
            parents,
            ..specimen
        })
    }
}
