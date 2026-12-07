//! §33.7 `RightsRecord`, `ProvisionalGrant`, `Purpose`, `Grant`, and `RightsBasis` (BD-550.01).
//! Under OPEN-OWN-100's cooperative default, `signed_by` and `reviewers` carry recorded
//! attributions (§47.3, §47.7 rule 4) with BLAKE3 content integrity — never authenticated keys.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use fs_blake3::hash_domain;

use crate::refusal::{Refusal, Result, Rule};

pub const RIGHTS_SCHEMA: &str = "fchem.rights-record.v1";
const RIGHTS_DOMAIN: &str = "org.franken-chemistry.rights-record.v1";

pub(crate) fn bad(reason: impl Into<String>, repair: impl Into<String>) -> Refusal {
    Refusal::new(Rule::RightsPurpose, reason, repair)
}

/// Exact UTC calendar date (`YYYY-MM-DD`, no wall-clock access).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self> {
        let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
        let max_day = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        };
        if !(1900..=9999).contains(&year) || day == 0 || day > max_day {
            return Err(bad(format!("invalid UTC date {year:04}-{month:02}-{day:02}"), "use YYYY-MM-DD"));
        }
        Ok(Self { year, month, day })
    }

    pub fn parse(s: &str) -> Result<Self> {
        let parts: Vec<&str> = s.trim().split('-').collect();
        if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
            return Err(bad(format!("malformed UTC date `{s}`"), "format dates strictly as YYYY-MM-DD"));
        }
        let y = parts[0].parse().map_err(|_| bad(format!("bad year `{s}`"), "use YYYY-MM-DD"))?;
        let m = parts[1].parse().map_err(|_| bad(format!("bad month `{s}`"), "use YYYY-MM-DD"))?;
        let d = parts[2].parse().map_err(|_| bad(format!("bad day `{s}`"), "use YYYY-MM-DD"))?;
        Self::new(y, m, d)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Recorded curator / reviewer identifier (§47.3 attribution, never an authenticated key).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CuratorId(String);

impl CuratorId {
    pub fn new(name: impl Into<String>) -> Result<Self> {
        let trimmed = name.into().trim().to_owned();
        if trimmed.is_empty() {
            return Err(bad("curator identifier must be non-empty (§47.3)", "name two distinct curators"));
        }
        Ok(Self(trimmed))
    }
    pub fn as_str(&self) -> &str { &self.0 }
}

/// Content-addressed BLAKE3 rights-record identifier (`b3:<64 lowercase hex>`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RightsRecordId(String);

impl RightsRecordId {
    pub fn parse(s: impl Into<String>) -> Result<Self> {
        let s = s.into();
        if !is_b3(&s) {
            return Err(bad(format!("invalid RightsRecordId `{s}`"), "use b3:<hex64>"));
        }
        Ok(Self(s))
    }
    pub fn as_str(&self) -> &str { &self.0 }
}

pub(crate) fn is_b3(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| {
        h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// What a `RightsRecord` governs (§33.7: source, record, or derived artefact).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RightsSubject {
    Source(String),
    Record(String),
    DerivedArtefact(String),
}

impl RightsSubject {
    pub fn kind_str(&self) -> &'static str {
        match self { Self::Source(_) => "source", Self::Record(_) => "record", Self::DerivedArtefact(_) => "derived" }
    }
    pub fn id(&self) -> &str {
        match self { Self::Source(s) | Self::Record(s) | Self::DerivedArtefact(s) => s.as_str() }
    }
    pub fn from_parts(kind: &str, id: &str) -> Result<Self> {
        let id = id.trim();
        if id.is_empty() { return Err(bad("RightsSubject id must be non-empty", "name the subject")); }
        match kind {
            "source" => Ok(Self::Source(id.to_owned())),
            "record" => Ok(Self::Record(id.to_owned())),
            "derived" => Ok(Self::DerivedArtefact(id.to_owned())),
            other => Err(bad(format!("unknown RightsSubject kind `{other}`"), "use source|record|derived")),
        }
    }
}

/// The eight §33.7 purpose dimensions (absent from `grants` = denied).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Purpose {
    Obtain, Retain, Compute, Train, Validate, Publish, RedistributeRaw, RedistributeDerived,
}

impl Purpose {
    pub const ALL: [Self; 8] = [
        Self::Obtain, Self::Retain, Self::Compute, Self::Train,
        Self::Validate, Self::Publish, Self::RedistributeRaw, Self::RedistributeDerived,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Obtain => "Obtain", Self::Retain => "Retain", Self::Compute => "Compute",
            Self::Train => "Train", Self::Validate => "Validate", Self::Publish => "Publish",
            Self::RedistributeRaw => "RedistributeRaw", Self::RedistributeDerived => "RedistributeDerived",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        Self::ALL.into_iter().find(|p| p.as_str() == s)
            .ok_or_else(|| bad(format!("unknown Purpose `{s}`"), "use one of the eight §33.7 Purpose variants"))
    }
}

/// §33.7 purpose scope predicates (no total order assumed; orthogonal predicates conjoin).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PurposeScope { AnyUse, NonCommercialOnly, InternalOnly, Named(String) }

impl PurposeScope {
    pub fn encode_token(&self) -> String {
        match self {
            Self::AnyUse => "AnyUse".to_owned(),
            Self::NonCommercialOnly => "NonCommercialOnly".to_owned(),
            Self::InternalOnly => "InternalOnly".to_owned(),
            Self::Named(n) => format!("Named:{n}"),
        }
    }
    pub fn parse_token(s: &str) -> Result<Self> {
        match s {
            "AnyUse" => Ok(Self::AnyUse),
            "NonCommercialOnly" => Ok(Self::NonCommercialOnly),
            "InternalOnly" => Ok(Self::InternalOnly),
            _ => match s.strip_prefix("Named:") {
                Some(n) if !n.trim().is_empty() => Ok(Self::Named(n.trim().to_owned())),
                _ => Err(bad(format!("invalid PurposeScope `{s}`"), "use AnyUse|NonCommercialOnly|InternalOnly|Named:<id>")),
            },
        }
    }
    pub fn validate(&self) -> Result<()> {
        if let Self::Named(n) = self && n.trim().is_empty() {
            return Err(bad("PurposeScope::Named must be non-empty", "name the authorized scope"));
        }
        Ok(())
    }
}

/// §33.7 grant condition.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Condition { Attribution, NoDerivatives, ShareAlike, Expiry(Date) }

impl Condition {
    pub fn encode_token(&self) -> String {
        match self {
            Self::Attribution => "attribution".to_owned(),
            Self::NoDerivatives => "no-derivatives".to_owned(),
            Self::ShareAlike => "share-alike".to_owned(),
            Self::Expiry(d) => format!("expiry:{d}"),
        }
    }
    pub fn parse_token(s: &str) -> Result<Self> {
        match s {
            "attribution" => Ok(Self::Attribution),
            "no-derivatives" => Ok(Self::NoDerivatives),
            "share-alike" => Ok(Self::ShareAlike),
            _ => match s.strip_prefix("expiry:") {
                Some(d) => Ok(Self::Expiry(Date::parse(d)?)),
                None => Err(bad(format!("unknown Condition `{s}`"), "use attribution|no-derivatives|share-alike|expiry:YYYY-MM-DD")),
            },
        }
    }
}

/// Per-purpose grant carried in `RightsRecord::grants`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub allowed: bool,
    pub scope: PurposeScope,
    pub conjoined_scopes: Vec<PurposeScope>,
    pub conditions: Vec<Condition>,
}

impl Grant {
    pub fn new(allowed: bool, scope: PurposeScope, mut conditions: Vec<Condition>) -> Result<Self> {
        scope.validate()?;
        conditions.sort();
        conditions.dedup();
        Ok(Self { allowed, scope, conjoined_scopes: Vec::new(), conditions })
    }
    pub fn all_scopes(&self) -> impl Iterator<Item = &PurposeScope> {
        std::iter::once(&self.scope).chain(self.conjoined_scopes.iter())
    }
}

/// Expiring provisional grant (§33.7; valid only before `expiry` and while not superseded).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvisionalGrant {
    pub purpose: Purpose,
    pub scope: PurposeScope,
    pub evidence: Vec<String>,
    pub expiry: Date,
    pub reviewers: [CuratorId; 2],
    pub superseded_by: Option<RightsRecordId>,
}

impl ProvisionalGrant {
    pub fn new(
        purpose: Purpose,
        scope: PurposeScope,
        evidence: Vec<String>,
        expiry: Date,
        reviewers: [CuratorId; 2],
        superseded_by: Option<RightsRecordId>,
    ) -> Result<Self> {
        scope.validate()?;
        if evidence.is_empty() || !evidence.iter().all(|h| is_b3(h)) {
            return Err(bad("ProvisionalGrant requires >= 1 valid b3:<hex64> evidence digest", "record evidence digest"));
        }
        if reviewers[0].as_str() == reviewers[1].as_str() {
            return Err(bad("ProvisionalGrant requires two distinct reviewers (§47.3)", "name two distinct reviewers"));
        }
        Ok(Self { purpose, scope, evidence, expiry, reviewers, superseded_by })
    }
}

/// §33.7 legal/documentary basis for a `RightsRecord`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RightsBasis {
    Licence { spdx_or_ref: String, text_hash: String },
    Contract { reference: String },
    Statute { cite: String },
    Exception { cite: String, counsel_ref: String },
    FactsOnly { counsel_ref: String },
    Unknown,
}

impl RightsBasis {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Licence { spdx_or_ref, text_hash } if spdx_or_ref.trim().is_empty() || !is_b3(text_hash) =>
                Err(bad("RightsBasis::Licence requires non-blank spdx_or_ref and b3:<hex64> text_hash", "record SPDX and BLAKE3")),
            Self::Contract { reference } if reference.trim().is_empty() =>
                Err(bad("RightsBasis::Contract requires non-blank reference", "cite contract")),
            Self::Statute { cite } if cite.trim().is_empty() =>
                Err(bad("RightsBasis::Statute requires non-blank cite", "cite statute")),
            Self::Exception { cite, counsel_ref } if cite.trim().is_empty() || counsel_ref.trim().is_empty() =>
                Err(bad("RightsBasis::Exception requires non-blank cite and counsel_ref", "record cite and counsel attribution")),
            Self::FactsOnly { counsel_ref } if counsel_ref.trim().is_empty() =>
                Err(bad("RightsBasis::FactsOnly requires non-blank counsel_ref (§33.7)", "record counsel attribution")),
            _ => Ok(()),
        }
    }
    pub fn label(&self) -> String {
        match self {
            Self::Licence { spdx_or_ref, .. } => format!("Licence({spdx_or_ref})"),
            Self::Contract { reference } => format!("Contract({reference})"),
            Self::Statute { cite } => format!("Statute({cite})"),
            Self::Exception { cite, counsel_ref } => format!("Exception({cite}; {counsel_ref})"),
            Self::FactsOnly { counsel_ref } => format!("FactsOnly({counsel_ref})"),
            Self::Unknown => "Unknown".to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution { pub notice: String, pub url: Option<String> }

/// Complete §33.7 purpose-specific rights record (content-addressed, two-curator attributed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightsRecord {
    pub id: RightsRecordId,
    pub subject: RightsSubject,
    pub grants: BTreeMap<Purpose, Grant>,
    pub provisional: Vec<ProvisionalGrant>,
    pub basis: RightsBasis,
    pub jurisdiction: Vec<String>,
    pub expiry: Option<Date>,
    pub attribution: Option<Attribution>,
    pub inherits_from: Vec<RightsRecordId>,
    pub evidence: Vec<String>,
    pub rationale: String,
    pub signed_by: [CuratorId; 2],
}

#[derive(Clone, Debug)]
pub struct RightsRecordDraft {
    pub subject: RightsSubject,
    pub grants: BTreeMap<Purpose, Grant>,
    pub provisional: Vec<ProvisionalGrant>,
    pub basis: RightsBasis,
    pub jurisdiction: Vec<String>,
    pub expiry: Option<Date>,
    pub attribution: Option<Attribution>,
    pub inherits_from: Vec<RightsRecordId>,
    pub evidence: Vec<String>,
    pub rationale: String,
    pub signed_by: [CuratorId; 2],
}

impl RightsRecord {
    /// Validate all §33.7 / §47.3 / PD-446 invariants and assign the canonical BLAKE3 `id`.
    pub fn build(mut draft: RightsRecordDraft) -> Result<Self> {
        if draft.subject.id().trim().is_empty() { return Err(bad("RightsRecord subject id is blank", "name subject")); }
        if draft.rationale.trim().is_empty() { return Err(bad("RightsRecord rationale must be non-blank (§33.7, §47.3)", "state rationale")); }
        if draft.signed_by[0].as_str() == draft.signed_by[1].as_str() {
            return Err(bad("RightsRecord requires two distinct curators in signed_by (§33.7, §47.3)", "name two distinct curators"));
        }
        draft.basis.validate()?;
        if matches!(draft.basis, RightsBasis::Unknown) && draft.grants.values().any(|g| g.allowed) {
            return Err(bad("RightsBasis::Unknown cannot carry active grants (PD-446; §33.7)", "leave grants empty on Unknown basis"));
        }
        for g in draft.grants.values_mut() {
            g.scope.validate()?;
            for s in &g.conjoined_scopes { s.validate()?; }
            let mut preds = std::collections::BTreeSet::new();
            for s in std::iter::once(&g.scope).chain(g.conjoined_scopes.iter()) {
                if *s != PurposeScope::AnyUse { preds.insert(s.clone()); }
            }
            if preds.iter().any(|s| matches!(s, PurposeScope::Named(_))) && preds.len() > 1 {
                return Err(bad("PurposeScope::Named cannot be conjoined with another distinct scope", "use a single Named scope or split grant"));
            }
            g.scope = preds.pop_first().unwrap_or(PurposeScope::AnyUse);
            g.conjoined_scopes = preds.into_iter().collect();
            g.conditions.sort();
            g.conditions.dedup();
        }
        for p in &draft.provisional {
            let _ = ProvisionalGrant::new(p.purpose, p.scope.clone(), p.evidence.clone(), p.expiry, p.reviewers.clone(), p.superseded_by.clone())?;
        }
        if !draft.evidence.iter().all(|h| is_b3(h)) {
            return Err(bad("RightsRecord evidence entries must be b3:<hex64>", "hash evidence with BLAKE3"));
        }
        if let Some(ref attr) = draft.attribution && attr.notice.trim().is_empty() {
            return Err(bad("Attribution notice must be non-blank when present", "supply notice"));
        }
        let mut rec = Self {
            id: RightsRecordId("b3:".to_owned() + &"0".repeat(64)),
            subject: draft.subject, grants: draft.grants, provisional: draft.provisional,
            basis: draft.basis, jurisdiction: draft.jurisdiction, expiry: draft.expiry,
            attribution: draft.attribution, inherits_from: draft.inherits_from,
            evidence: draft.evidence, rationale: draft.rationale, signed_by: draft.signed_by,
        };
        let body = rec.encode_body();
        if body.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
            return Err(bad("RightsRecord contains disallowed ASCII control character", "remove control chars"));
        }
        rec.id = RightsRecordId(format!("b3:{}", hash_domain(RIGHTS_DOMAIN, body.as_bytes()).to_hex()));
        Ok(rec)
    }

    fn encode_body(&self) -> String {
        let mut out = String::new();
        let (bk, bp, bs) = match &self.basis {
            RightsBasis::Licence { spdx_or_ref, text_hash } => ("licence", spdx_or_ref.as_str(), text_hash.as_str()),
            RightsBasis::Contract { reference } => ("contract", reference.as_str(), ""),
            RightsBasis::Statute { cite } => ("statute", cite.as_str(), ""),
            RightsBasis::Exception { cite, counsel_ref } => ("exception", cite.as_str(), counsel_ref.as_str()),
            RightsBasis::FactsOnly { counsel_ref } => ("facts_only", counsel_ref.as_str(), ""),
            RightsBasis::Unknown => ("unknown", "", ""),
        };
        let (an, au) = match &self.attribution { Some(a) => (a.notice.as_str(), a.url.as_deref().unwrap_or("")), None => ("", "") };
        let inh: Vec<String> = self.inherits_from.iter().map(|i| i.as_str().to_owned()).collect();
        let _ = write!(
            out,
            "schema = {}\nsubject_kind = {}\nsubject_id = {}\nbasis_kind = {}\nbasis_primary = {}\nbasis_secondary = {}\njurisdiction = {}\nexpiry = {}\nattribution_notice = {}\nattribution_url = {}\ninherits_from = {}\nevidence = {}\nrationale = {}\nsigned_by = [{}, {}]\n",
            q(RIGHTS_SCHEMA), q(self.subject.kind_str()), q(self.subject.id()),
            q(bk), q(bp), q(bs), arr(&self.jurisdiction),
            q(&self.expiry.map(|d| d.to_string()).unwrap_or_default()),
            q(an), q(au), arr(&inh), arr(&self.evidence), q(&self.rationale),
            q(self.signed_by[0].as_str()), q(self.signed_by[1].as_str())
        );
        for (purpose, g) in &self.grants {
            let cs: Vec<String> = g.conjoined_scopes.iter().map(PurposeScope::encode_token).collect();
            let conds: Vec<String> = g.conditions.iter().map(Condition::encode_token).collect();
            let _ = write!(
                out,
                "\n[[grant]]\npurpose = {}\nallowed = {}\nscope = {}\nconjoined_scopes = {}\nconditions = {}\n",
                q(purpose.as_str()), g.allowed, q(&g.scope.encode_token()), arr(&cs), arr(&conds)
            );
        }
        for p in &self.provisional {
            let _ = write!(
                out,
                "\n[[provisional]]\npurpose = {}\nscope = {}\nevidence = {}\nexpiry = {}\nreviewers = [{}, {}]\nsuperseded_by = {}\n",
                q(p.purpose.as_str()), q(&p.scope.encode_token()), arr(&p.evidence),
                q(&p.expiry.to_string()), q(p.reviewers[0].as_str()), q(p.reviewers[1].as_str()),
                q(p.superseded_by.as_ref().map_or("", RightsRecordId::as_str))
            );
        }
        out
    }

    pub fn encode(&self) -> String { format!("id = {}\n{}", q(self.id.as_str()), self.encode_body()) }

    pub fn parse(text: &str) -> Result<Self> {
        let (mut top, mut grants_raw, mut prov_raw) = (BTreeMap::new(), Vec::new(), Vec::new());
        let mut sec = 0u8;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            if line == "[[grant]]" { grants_raw.push(BTreeMap::new()); sec = 1; continue; }
            if line == "[[provisional]]" { prov_raw.push(BTreeMap::new()); sec = 2; continue; }
            let (k, v) = line.split_once('=').ok_or_else(|| bad(format!("malformed TOML `{line}`"), "fix syntax"))?;
            let target = match sec { 0 => &mut top, 1 => grants_raw.last_mut().expect("grant"), _ => prov_raw.last_mut().expect("prov") };
            if target.insert(k.trim().to_owned(), v.trim().to_owned()).is_some() {
                return Err(bad(format!("duplicate TOML key `{}`", k.trim()), "remove duplicate"));
            }
        }
        let s = |m: &BTreeMap<String, String>, k: &str| m.get(k).ok_or_else(|| bad(format!("missing `{k}`"), "add field")).and_then(|v| unquote(v));
        let a = |m: &BTreeMap<String, String>, k: &str| m.get(k).ok_or_else(|| bad(format!("missing `{k}`"), "add array")).and_then(|v| parse_str_array(v));
        let only_keys = |m: &BTreeMap<String, String>, allowed: &[&str]| -> Result<()> {
            for k in m.keys() {
                if !allowed.contains(&k.as_str()) { return Err(bad(format!("unknown RightsRecord key `{k}`"), "remove unhashed field")); }
            }
            Ok(())
        };
        only_keys(&top, &["id","schema","subject_kind","subject_id","basis_kind","basis_primary","basis_secondary","jurisdiction","expiry","attribution_notice","attribution_url","inherits_from","evidence","rationale","signed_by"])?;
        if s(&top, "schema")? != RIGHTS_SCHEMA { return Err(bad("wrong RightsRecord schema", "use fchem.rights-record.v1")); }
        let declared_id = RightsRecordId::parse(s(&top, "id")?)?;
        let subject = RightsSubject::from_parts(&s(&top, "subject_kind")?, &s(&top, "subject_id")?)?;
        let (bk, bp, bs) = (s(&top, "basis_kind")?, s(&top, "basis_primary")?, s(&top, "basis_secondary")?);
        let no_extra = |v: &str, f: &str| if v.is_empty() { Ok(()) } else { Err(bad(format!("unexpected `{f}` for basis `{bk}`"), "leave unused basis field empty")) };
        let basis = match bk.as_str() {
            "licence" => RightsBasis::Licence { spdx_or_ref: bp, text_hash: bs },
            "contract" => { no_extra(&bs, "basis_secondary")?; RightsBasis::Contract { reference: bp } }
            "statute" => { no_extra(&bs, "basis_secondary")?; RightsBasis::Statute { cite: bp } }
            "exception" => RightsBasis::Exception { cite: bp, counsel_ref: bs },
            "facts_only" => { no_extra(&bs, "basis_secondary")?; RightsBasis::FactsOnly { counsel_ref: bp } }
            "unknown" => { no_extra(&bp, "basis_primary")?; no_extra(&bs, "basis_secondary")?; RightsBasis::Unknown }
            other => return Err(bad(format!("unknown basis_kind `{other}`"), "use valid §33.7 basis")),
        };
        let exp_s = s(&top, "expiry")?;
        let expiry = (!exp_s.is_empty()).then(|| Date::parse(&exp_s)).transpose()?;
        let (an, au) = (s(&top, "attribution_notice")?, s(&top, "attribution_url")?);
        if an.is_empty() && !au.is_empty() { return Err(bad("attribution_url present without attribution_notice", "supply notice or clear url")); }
        let attribution = (!an.is_empty()).then(|| Attribution { notice: an, url: (!au.is_empty()).then_some(au) });
        let inherits_from = a(&top, "inherits_from")?.into_iter().map(RightsRecordId::parse).collect::<Result<Vec<_>>>()?;
        let signers = a(&top, "signed_by")?;
        if signers.len() != 2 { return Err(bad(format!("signed_by must have 2 curators, got {}", signers.len()), "name two curators")); }
        let signed_by = [CuratorId::new(&signers[0])?, CuratorId::new(&signers[1])?];
        let mut grants = BTreeMap::new();
        for gm in &grants_raw {
            only_keys(gm, &["purpose","allowed","scope","conjoined_scopes","conditions"])?;
            let purpose = Purpose::parse(&s(gm, "purpose")?)?;
            let allowed = match gm.get("allowed").map(String::as_str) {
                Some("true") => true, Some("false") => false, _ => return Err(bad("invalid `allowed` bool", "use true|false")),
            };
            let mut g = Grant::new(
                allowed,
                PurposeScope::parse_token(&s(gm, "scope")?)?,
                a(gm, "conditions")?.iter().map(|t| Condition::parse_token(t)).collect::<Result<Vec<_>>>()?,
            )?;
            g.conjoined_scopes = a(gm, "conjoined_scopes")?.iter().map(|t| PurposeScope::parse_token(t)).collect::<Result<Vec<_>>>()?;
            if grants.insert(purpose, g).is_some() { return Err(bad(format!("duplicate grant {}", purpose.as_str()), "keep one per Purpose")); }
        }
        let mut provisional = Vec::with_capacity(prov_raw.len());
        for pm in &prov_raw {
            only_keys(pm, &["purpose","scope","evidence","expiry","reviewers","superseded_by"])?;
            let revs = a(pm, "reviewers")?;
            if revs.len() != 2 { return Err(bad("provisional reviewers must have 2 curators", "name two reviewers")); }
            let sup_s = s(pm, "superseded_by")?;
            let superseded_by = (!sup_s.is_empty()).then(|| RightsRecordId::parse(sup_s)).transpose()?;
            provisional.push(ProvisionalGrant::new(
                Purpose::parse(&s(pm, "purpose")?)?, PurposeScope::parse_token(&s(pm, "scope")?)?,
                a(pm, "evidence")?, Date::parse(&s(pm, "expiry")?)?,
                [CuratorId::new(&revs[0])?, CuratorId::new(&revs[1])?], superseded_by,
            )?);
        }
        let built = Self::build(RightsRecordDraft {
            subject, grants, provisional, basis, jurisdiction: a(&top, "jurisdiction")?, expiry,
            attribution, inherits_from, evidence: a(&top, "evidence")?, rationale: s(&top, "rationale")?, signed_by,
        })?;
        if built.id != declared_id {
            return Err(bad(format!("RightsRecord id mismatch: declared {}, recomputed {}", declared_id.as_str(), built.id.as_str()), "re-encode record"));
        }
        Ok(built)
    }
}

pub(crate) fn q(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c { '\\' => out.push_str("\\\\"), '"' => out.push_str("\\\""), '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"), c => out.push(c) }
    }
    out.push('"');
    out
}

pub(crate) fn arr(items: &[String]) -> String {
    format!("[{}]", items.iter().map(|s| q(s)).collect::<Vec<_>>().join(", "))
}

pub(crate) fn unquote(raw: &str) -> Result<String> {
    let inner = raw.trim().strip_prefix('"').and_then(|x| x.strip_suffix('"'))
        .ok_or_else(|| bad(format!("expected TOML string, got `{raw}`"), "quote string"))?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'), Some('"') => out.push('"'), Some('n') => out.push('\n'),
                Some('r') => out.push('\r'), Some('t') => out.push('\t'),
                other => return Err(bad(format!("unsupported escape `\\{other:?}`"), "use valid escapes")),
            }
        } else if c == '"' || (c.is_control() && c != '\t') {
            return Err(bad(format!("invalid unescaped character `{c:?}` in TOML string"), "escape quotes and control chars"));
        } else { out.push(c); }
    }
    Ok(out)
}

pub(crate) fn parse_str_array(raw: &str) -> Result<Vec<String>> {
    let inner = raw.trim().strip_prefix('[').and_then(|x| x.strip_suffix(']'))
        .ok_or_else(|| bad(format!("expected TOML array, got `{raw}`"), "use [...]"))?.trim();
    if inner.is_empty() { return Ok(Vec::new()); }
    let (mut out, mut cur, mut in_str, mut esc) = (Vec::new(), String::new(), false, false);
    for ch in inner.chars() {
        if in_str {
            cur.push(ch);
            if esc { esc = false; } else if ch == '\\' { esc = true; } else if ch == '"' { in_str = false; }
        } else if ch == '"' { in_str = true; cur.push(ch); }
        else if ch == ',' { out.push(unquote(&cur)?); cur.clear(); }
        else if !ch.is_whitespace() { return Err(bad(format!("unexpected `{ch}` in array"), "quote elements")); }
    }
    if in_str { return Err(bad("unterminated string in array", "close quotes")); }
    if !cur.trim().is_empty() { out.push(unquote(&cur)?); }
    Ok(out)
}
