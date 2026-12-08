//! Conservative finite-film transport for declared nonreacting species.
//!
//! The numerical chain supports the local finite-volume fallback of plan §16.4
//! and BD-190. Time-step error estimates are diagnostics, not certified bounds.
//! Model results are Estimated and unadmitted.

mod history;
pub mod model;
pub mod molar;
mod run;
pub mod solver;

pub use history::{
    BoundaryChange, ConditionsChange, FilmAdvance, FilmEvent, FilmHistory, HistorySpecies,
    ReceiverReplacement,
};
pub use model::{
    BulkProfile, ExternalFilmBin, FilmBoundary, FilmGeometry, FilmProblem, FilmReservoir,
    FilmSelection, FilmSpecies, RetainedBoundaryConditions, SelectedCoefficient, TransportPhase,
};
pub use run::{FilmEvolution, SpeciesEvolution, evolve};
pub use solver::TimeControl;
