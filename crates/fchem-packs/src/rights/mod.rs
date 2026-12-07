//! Purpose-specific `RightsRecord`s, default-deny evaluation, grant joins, computed §33.2 tiers,
//! the out-of-git `evidence/` store, and `fchem-pack rights audit` (BD-550; plan §32.4, §33.7, ADR-093).
//!
//! Scientific admissibility (§6, §34), access rights, and redistribution rights are kept strictly
//! separate: nothing here mints an epistemic colour or reads a tier as an authorization.

pub mod audit;
pub mod eval;
pub mod evidence;
pub mod join;
pub mod tier;
pub mod types;

use std::collections::BTreeMap;
use std::path::Path;

use crate::refusal::{Refusal, Result, Rule};
pub use audit::{PurposeAuditRow, RightsProfile, audit_artefact};
pub use eval::{FreezeEntry, FreezeLatch, GrantDecision, UseContext, evaluate_use};
pub use evidence::{EvidenceStore, ManifestEntry, ValidationVerdict};
pub use join::{derive_record, meet_grants, meet_scopes};
pub use tier::{narrower_tier, tier_of};
pub use types::{
    Attribution, Condition, CuratorId, Date, Grant, ProvisionalGrant, Purpose, PurposeScope,
    RIGHTS_SCHEMA, RightsBasis, RightsRecord, RightsRecordId, RightsSubject,
};

/// Default directory under the workspace holding two-curator `RightsRecord` TOML files.
pub const RIGHTS_DIR: &str = "data/chemreg/rights";
/// Default KILL-DATA-90 freeze-latch state file.
pub const FREEZE_LATCH_FILE: &str = "data/chemreg/rights/freeze-latch.toml";

/// Load every `*.toml` `RightsRecord` file in `dir` (skipping `freeze-latch.toml`), indexed by subject id.
pub fn load_records_dir(dir: &Path) -> Result<BTreeMap<String, RightsRecord>> {
    let rd = std::fs::read_dir(dir).map_err(|e| Refusal::io("read rights directory", &e))?;
    let mut paths = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| Refusal::io("read rights entry", &e))?;
        let p = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str == "freeze-latch.toml" || !name_str.ends_with(".toml") {
            continue;
        }
        paths.push(p);
    }
    paths.sort();
    let mut out = BTreeMap::new();
    for p in paths {
        let text = std::fs::read_to_string(&p)
            .map_err(|e| Refusal::io(&format!("read {}", p.display()), &e))?;
        let rec = RightsRecord::parse(&text)?;
        let key = rec.subject.id().to_owned();
        if out.insert(key.clone(), rec).is_some() {
            return Err(Refusal::new(
                Rule::RightsPurpose,
                format!("duplicate RightsRecord for subject `{key}` in {}", p.display()),
                "keep one active RightsRecord per subject under data/chemreg/rights/",
            ));
        }
    }
    Ok(out)
}
