//! NL-02 (§7.4, §32.8): fchem pack ids start with `fchem-`; grammar `fchem-<family>-<slug>[-r<n>]`, ASCII
//! `[A-Za-z0-9._-]`, at most 128 bytes. Type level: [`crate::pack::PackId`] (`emit` cannot be given anything else).
//! Lint level: the id a pack is known by on disk or in an offer is parsed with the same newtype, so a `seed-…` pack, a
//! 129-byte id or a non-ASCII id is a finding. Uncatalogued (`Rule::PackId`).

use super::{Check, Defect, Finding, RuleId, Subject};
use crate::pack::PackId;

/// The NL-02 check.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nl02;

impl Check for Nl02 {
    fn rule(&self) -> RuleId {
        RuleId::Nl02
    }

    fn check(&self, s: &Subject) -> Vec<Finding> {
        match PackId::parse(&s.pack_id) {
            Ok(_) => Vec::new(),
            Err(refusal) => vec![Finding::new(RuleId::Nl02, s, Defect::PackId, refusal)],
        }
    }
}
