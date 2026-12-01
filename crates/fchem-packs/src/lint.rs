//! Pack lints (plan §32.4, §32.7, §32.8; NL-01, NL-03, INV-DATA-05, INV-DATA-07; G-DATA-01).
//!
//! The origin lint takes a whole [`ClaimOrigin`], not a class name: a `Measured` origin exists only through
//! fchem-claim's ingest capability (NL-01), so the lint cannot be satisfied by a string.

use crate::pack::PackRole;
use crate::refusal::{Refusal, Result, Rule};
use fchem_claim::origin::{ClaimOrigin, OriginClass};
use std::path::{Component, Path};

/// G-DATA-01 / §32.7 item 4: the origin a role admits. An observation or reference pack carries measured values only;
/// a calibrated card goes to `data/chemdb/models/` with a `Calibrated` origin; a `Computed` value enters no chemdb
/// pack at M0. Anything else refuses `FCHEM-DATA-ROLE-DESTINATION`.
pub fn check_role(role: PackRole, origin: &ClaimOrigin) -> Result<()> {
    let class = origin.class();
    let admitted = match role {
        PackRole::Observation | PackRole::Reference => class == OriginClass::Measured,
        PackRole::CalibratedModel => class == OriginClass::Calibrated,
    };
    if admitted {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::RoleDestination,
        format!(
            "a {} origin cannot be emitted as a {} pack",
            class.as_str(),
            role.as_str()
        ),
        match role {
            PackRole::CalibratedModel => {
                "a calibrated-model pack carries the Calibrated origin of the card's fit (data/chemdb/models/)"
            }
            _ => {
                "a model output is never an observation: keep it as an Estimated claim, or emit a calibrated card to \
                 data/chemdb/models/"
            }
        },
    ))
}

/// INV-DATA-07: every emitted pack names its consumer.
pub fn check_consumer(consumer: &str) -> Result<()> {
    if consumer.trim().is_empty() || consumer.chars().any(char::is_control) {
        return Err(Refusal::new(
            Rule::ConsumerMissing,
            "the pack names no consumer",
            "name the FrankenSim consumer (card family or journey step) that reads the pack",
        ));
    }
    Ok(())
}

fn components(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}

/// NL-03: nothing is written into FrankenSim's tree. Refuses a target under a `frankensim*` directory or any
/// `data/matdb` directory.
pub fn check_not_frankensim(target: &Path) -> Result<()> {
    let parts = components(target);
    let in_tree = parts
        .iter()
        .any(|p| p.to_ascii_lowercase().starts_with("frankensim"))
        || parts.windows(2).any(|w| w[0] == "data" && w[1] == "matdb");
    if in_tree {
        return Err(Refusal::new(
            Rule::FrankensimTree,
            format!("target {} is inside FrankenSim's tree", target.display()),
            "emit into data/chemdb/ (or cache/ for compiled upstream packs); FrankenSim reads from its own pinned rev",
        ));
    }
    Ok(())
}

/// INV-DATA-05: an upstream pack is compiled into `cache/`, never copied into `data/chemdb`.
pub fn check_not_chemdb(target: &Path) -> Result<()> {
    let parts = components(target);
    if parts.windows(2).any(|w| w[0] == "data" && w[1] == "chemdb") {
        return Err(Refusal::new(
            Rule::ChemdbCopy,
            format!("upstream output {} is inside data/chemdb", target.display()),
            "compile upstream packs into cache/upstream/<rev>/<pack_id>/; data/chemdb holds only fchem packs",
        ));
    }
    Ok(())
}
