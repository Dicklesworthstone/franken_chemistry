#![forbid(unsafe_code)]
//! Honest control (INV-WEDGE-01): all six permitted scientific names pass in crate, module,
//! public type, and cfg feature positions.

pub mod foam {}
pub mod cellular_solid {}
pub mod coating {}
pub mod polymer_network {}
pub mod capsule_population {}
pub mod contact_mechanics {}

#[cfg(feature = "foam")]
pub struct FoamModel;

#[cfg(feature = "cellular-solid")]
pub struct CellularSolidModel;

#[cfg(feature = "coating")]
pub struct CoatingFilmModel;

#[cfg(feature = "polymer-network")]
pub struct PolymerNetworkModel;

#[cfg(feature = "capsule-population")]
pub struct CapsulePopulationModel;

#[cfg(feature = "contact-mechanics")]
pub struct ContactMechanicsModel;
