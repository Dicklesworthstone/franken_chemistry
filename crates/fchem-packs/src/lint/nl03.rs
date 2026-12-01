//! NL-03 (§7.4, §32.8): nothing is written under `frankensim/data/matdb/`. Type level: `place` has no FrankenSim
//! destination and refuses one first. Lint level: an offered target inside a `frankensim*` directory or any
//! `data/matdb` directory is a finding ([`super::check_not_frankensim`]). The CI path guard (`xtask check-substrate`)
//! is BD-019's. Uncatalogued (`Rule::FrankensimTree`).

use super::{Check, Defect, Finding, RuleId, Subject, check_not_frankensim};

/// The NL-03 check.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nl03;

impl Check for Nl03 {
    fn rule(&self) -> RuleId {
        RuleId::Nl03
    }

    fn check(&self, s: &Subject) -> Vec<Finding> {
        match s.target.as_deref().map(check_not_frankensim) {
            Some(Err(refusal)) => vec![Finding::new(
                RuleId::Nl03,
                s,
                Defect::FrankensimTarget,
                refusal,
            )],
            _ => Vec::new(),
        }
    }
}
