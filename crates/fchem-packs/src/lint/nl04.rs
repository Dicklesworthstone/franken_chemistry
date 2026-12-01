//! NL-04 (§7.4, §33.2, §33.3; DR-X2-12): the licence allow-list, the pack-side lint arm. `xtask
//! check-corpus-licenses` and G-DATA-06 are BD-054's.
//!
//! Every corpus pack carries a `LicenseTier` (its `rights_ext`); a pack without one is a finding. Over that tier:
//!
//! - a hard-rejected source named in the licence or the citation (§33.2: PoLyInfo, MatWeb, CAMPUS, UL Prospector);
//! - NC or ND terms in the licence string under any tier but T-QUARANTINE, and NIST SRD terms under T-OPEN or
//!   T-SHAREALIKE (§33.2: "NIST SRD … never T-OPEN"; T-FACTS or T-QUARANTINE until OPEN-DATA-01). Detection is on
//!   lower-cased alphanumeric words of the licence string and fails closed (a stray word `NC`, `ND` or `SRD` refuses
//!   a permissive tier; repair: resolve the string through the licence map to T-QUARANTINE). It never reads the
//!   citation, which may quote a site licence the extracted facts are not under;
//! - when a licence map is given, a tier other than the one the map gives the verbatim licence string (§33.3: the tier
//!   is computed from the map, never assigned beside it).
//!
//! Hard rejects keep `Rule::HardReject`; the rest is `Rule::LicenceAllowList`. Both are uncatalogued.

use super::{Check, Defect, Finding, Form, RuleId, Subject};
use crate::licence::map::LicenceMap;
use crate::licence::{LicenseTier, check_source};
use crate::refusal::{Refusal, Rule};

/// Restricted licence terms (§33.2 T-QUARANTINE admits "NIST SRD, NC or ND terms").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Restricted {
    NonCommercial,
    NoDerivatives,
    NistSrd,
}

impl Restricted {
    pub const fn name(self) -> &'static str {
        match self {
            Self::NonCommercial => "NC (non-commercial)",
            Self::NoDerivatives => "ND (no derivatives)",
            Self::NistSrd => "NIST SRD",
        }
    }

    /// The tiers §33.2 allows for a licence carrying these terms.
    pub const fn admits(self, tier: LicenseTier) -> bool {
        match self {
            Self::NonCommercial | Self::NoDerivatives => {
                matches!(tier, LicenseTier::QuarantinedNoRedistribute)
            }
            Self::NistSrd => matches!(
                tier,
                LicenseTier::AttributedFactsBounded | LicenseTier::QuarantinedNoRedistribute
            ),
        }
    }
}

/// Every restricted term named in a licence string.
pub fn restricted(licence: &str) -> Vec<Restricted> {
    let words: Vec<String> = licence
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let has = |w: &str| words.iter().any(|x| x == w);
    let pair = |a: &str, b: &str| words.windows(2).any(|p| p[0] == a && p[1] == b);
    let mut out = Vec::new();
    if has("nc") || has("noncommercial") || pair("non", "commercial") {
        out.push(Restricted::NonCommercial);
    }
    if has("nd")
        || has("noderivatives")
        || has("noderivs")
        || has("noderivative")
        || pair("no", "derivatives")
        || pair("no", "derivs")
        || pair("no", "derivative")
    {
        out.push(Restricted::NoDerivatives);
    }
    if has("srd")
        || has("nistsrd")
        || words
            .windows(3)
            .any(|t| t[0] == "standard" && t[1] == "reference" && t[2] == "data")
    {
        out.push(Restricted::NistSrd);
    }
    out
}

/// The NL-04 check, with the committed licence map when the caller has it.
#[derive(Clone, Debug, Default)]
pub struct Nl04 {
    map: Option<LicenceMap>,
}

impl Nl04 {
    pub fn new(map: Option<LicenceMap>) -> Self {
        Self { map }
    }
}

impl Check for Nl04 {
    fn rule(&self) -> RuleId {
        RuleId::Nl04
    }

    fn check(&self, s: &Subject) -> Vec<Finding> {
        if s.form != Form::CorpusPack {
            return Vec::new();
        }
        let finding = |defect, refusal| Finding::new(RuleId::Nl04, s, defect, refusal);
        let Some(rights) = &s.rights else {
            return vec![finding(
                Defect::NoTier,
                Refusal::new(
                    Rule::LicenceAllowList,
                    format!("{}: the pack carries no licence tier", s.pack_id),
                    "emit the pack with its rights_ext (tier from data/chemreg/licence-map.toml)",
                ),
            )];
        };
        let mut out = Vec::new();
        for text in [Some(rights.licence.as_str()), s.citation.as_deref()]
            .into_iter()
            .flatten()
        {
            if let Err(refusal) = check_source(text) {
                out.push(finding(Defect::HardReject, refusal));
            }
        }
        for term in restricted(&rights.licence) {
            if !term.admits(rights.tier) {
                out.push(finding(
                    Defect::RestrictedLicence,
                    Refusal::new(
                        Rule::LicenceAllowList,
                        format!(
                            "{}: licence {:?} carries {} terms but is tagged {}",
                            s.pack_id,
                            rights.licence,
                            term.name(),
                            rights.tier
                        ),
                        "NC/ND terms are T-QUARANTINE and NIST SRD is never T-OPEN (§33.2, DR-X2-12): resolve the \
                         string through the licence map",
                    ),
                ));
            }
        }
        if let Some(map) = &self.map {
            let resolved = map.resolve(&rights.licence);
            if resolved.tier != rights.tier {
                out.push(finding(
                    Defect::TierDisagreesWithMap,
                    Refusal::new(
                        Rule::LicenceAllowList,
                        format!(
                            "{}: tier {} but the licence map gives {:?} {} ({:?})",
                            s.pack_id,
                            rights.tier,
                            rights.licence,
                            resolved.tier,
                            resolved.resolution
                        ),
                        "take the tier the licence map computes; never assign a tier beside it (§33.3)",
                    ),
                ));
            }
        }
        out
    }
}
