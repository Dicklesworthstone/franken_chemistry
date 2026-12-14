//! The closed `chemreg` phase/morphology vocabulary for `MaterialStateId.phase` (§30.3; BD-043.03, BD-043.04).
//!
//! The vocabulary is the reviewed file `data/chemreg/phase_vocabulary.toml`, compiled in. A [`PhaseTag`] exists only
//! for a tag that file lists: [`PhaseTag::parse`] refuses any other text with `FCHEM-ID-STATE-REQUIRED` (an unknown
//! tag states no achieved state; BD-043.04 step 4 default), so two cards cannot spell one state two ways.
//!
//! [`PhaseVocabulary::check`] is the record check: the file is a strict TOML subset (full-line comments, one
//! `schema_version`, `[[entry]]` tables of `key = "string"` pairs, no escapes, no inline comments); every entry has a
//! well-formed unique tag and a definition; the four §30.3 examples are present with `origin = "plan-30.3"`, the only
//! entries that may carry it; every other entry carries `reviewed_by`, `review_date` (YYYY-MM-DD) and
//! `review_reason`. A file failing the check mints no tag at all.

use crate::refusal::{Refusal, RefusalCode};
use fs_blake3::{ContentHash, hash_bytes};
use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

/// The committed vocabulary file, compiled in.
pub const VOCABULARY_TEXT: &str = include_str!("../../../data/chemreg/phase_vocabulary.toml");

/// The schema line the file must carry.
pub const VOCABULARY_SCHEMA: &str = "fchem.chemreg.phase-vocabulary.v1";

/// The tag every state-sensitive law refuses (§30.3).
pub const UNSTATED: &str = "unstated";

/// The `origin` value reserved for the §30.3 examples.
pub const PLAN_ORIGIN: &str = "plan-30.3";

/// The four §30.3 examples, which the file must hold.
pub const PLAN_EXAMPLES: [&str; 4] = [
    "cured-network",
    "flexible-foam-open-cell",
    "pcm-capsule-dispersion",
    UNSTATED,
];

/// Why a vocabulary entry is in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryOrigin {
    /// One of the four §30.3 examples.
    Plan,
    /// Added by review.
    Reviewed {
        reviewed_by: String,
        review_date: String,
        review_reason: String,
    },
}

/// One vocabulary entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseEntry {
    pub tag: String,
    pub definition: String,
    pub origin: EntryOrigin,
    /// 1-based line of the entry's `[[entry]]` header.
    pub line: usize,
}

/// A record-check failure: the line and what is wrong there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VocabularyFault {
    pub line: usize,
    pub detail: String,
}

impl fmt::Display for VocabularyFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "phase vocabulary line {}: {}", self.line, self.detail)
    }
}

/// A vocabulary that passed the record check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseVocabulary {
    entries: BTreeMap<String, PhaseEntry>,
    digest: ContentHash,
}

impl PhaseVocabulary {
    /// The committed vocabulary, checked once.
    pub fn committed() -> Result<&'static Self, &'static VocabularyFault> {
        static COMMITTED: OnceLock<Result<PhaseVocabulary, VocabularyFault>> = OnceLock::new();
        COMMITTED
            .get_or_init(|| Self::check(VOCABULARY_TEXT))
            .as_ref()
    }

    /// Run the record check over a vocabulary text. Checking mints no tag: [`PhaseTag`]s come from the committed file.
    pub fn check(text: &str) -> Result<Self, VocabularyFault> {
        let mut schema = None;
        let mut raw: Vec<(usize, BTreeMap<String, String>)> = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            // lines() consumes LF and CRLF. A remaining CR is a bare control
            // character, even at the edge of a comment or quoted string.
            if line.bytes().any(|b| b.is_ascii_control() && b != b'\t') {
                return Err(fault(number, "invalid TOML control character".into()));
            }
            let trimmed = line.trim_matches([' ', '\t']);
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if trimmed == "[[entry]]" {
                raw.push((number, BTreeMap::new()));
                continue;
            }
            let (key, value) = parse_pair(number, trimmed)?;
            match raw.last_mut() {
                None if key == "schema_version" && schema.is_none() => schema = Some(value),
                None => return Err(fault(number, format!("unexpected top-level key {key:?}"))),
                Some((_, fields)) => {
                    if fields.insert(key.clone(), value).is_some() {
                        return Err(fault(number, format!("duplicate key {key:?} in one entry")));
                    }
                }
            }
        }
        if schema.as_deref() != Some(VOCABULARY_SCHEMA) {
            return Err(fault(
                1,
                format!("schema_version must be {VOCABULARY_SCHEMA:?}, found {schema:?}"),
            ));
        }
        let mut entries = BTreeMap::new();
        for (line, fields) in raw {
            let entry = check_entry(line, fields)?;
            if let Some(first) = entries.get(&entry.tag).map(|e: &PhaseEntry| e.line) {
                return Err(fault(
                    line,
                    format!("tag {:?} repeats the entry at line {first}", entry.tag),
                ));
            }
            entries.insert(entry.tag.clone(), entry);
        }
        for example in PLAN_EXAMPLES {
            match entries.get(example) {
                Some(entry) if entry.origin == EntryOrigin::Plan => {}
                Some(entry) => {
                    return Err(fault(
                        entry.line,
                        format!("§30.3 example {example:?} must carry origin {PLAN_ORIGIN:?}"),
                    ));
                }
                None => {
                    return Err(fault(
                        1,
                        format!("§30.3 example tag {example:?} is missing"),
                    ));
                }
            }
        }
        Ok(Self {
            entries,
            digest: hash_bytes(text.as_bytes()),
        })
    }

    pub fn entries(&self) -> impl Iterator<Item = &PhaseEntry> {
        self.entries.values()
    }

    pub fn contains(&self, tag: &str) -> bool {
        self.entries.contains_key(tag)
    }

    /// BLAKE3 of the checked text.
    pub fn digest(&self) -> ContentHash {
        self.digest
    }
}

fn fault(line: usize, detail: String) -> VocabularyFault {
    VocabularyFault { line, detail }
}

fn parse_pair(line: usize, text: &str) -> Result<(String, String), VocabularyFault> {
    let (key, value) = text
        .split_once('=')
        .ok_or_else(|| fault(line, format!("expected `key = \"value\"`, found {text:?}")))?;
    let key = key.trim_matches([' ', '\t']);
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
        return Err(fault(line, format!("key {key:?} is not [a-z_]+")));
    }
    let value = value.trim_matches([' ', '\t']);
    let inner = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .filter(|v| !v.contains('"') && !v.contains('\\'))
        .ok_or_else(|| {
            fault(
                line,
                format!("value of {key:?} must be one plain quoted string, found {value:?}"),
            )
        })?;
    Ok((key.to_owned(), inner.to_owned()))
}

fn take(
    line: usize,
    fields: &mut BTreeMap<String, String>,
    key: &str,
) -> Result<Option<String>, VocabularyFault> {
    match fields.remove(key) {
        Some(value) if value.trim().is_empty() => Err(fault(line, format!("{key:?} is empty"))),
        other => Ok(other),
    }
}

fn check_entry(
    line: usize,
    mut fields: BTreeMap<String, String>,
) -> Result<PhaseEntry, VocabularyFault> {
    let tag =
        take(line, &mut fields, "tag")?.ok_or_else(|| fault(line, "entry has no tag".into()))?;
    if !is_valid_tag(&tag) {
        return Err(fault(
            line,
            format!("tag {tag:?} is not 1-64 bytes of [a-z0-9-] starting with a letter"),
        ));
    }
    let definition = take(line, &mut fields, "definition")?
        .ok_or_else(|| fault(line, format!("tag {tag:?} has no definition")))?;
    let origin = take(line, &mut fields, "origin")?;
    let review = [
        take(line, &mut fields, "reviewed_by")?,
        take(line, &mut fields, "review_date")?,
        take(line, &mut fields, "review_reason")?,
    ];
    if let Some(unknown) = fields.keys().next() {
        return Err(fault(
            line,
            format!("tag {tag:?} has unknown key {unknown:?}"),
        ));
    }
    let origin = match (origin.as_deref(), review) {
        (Some(PLAN_ORIGIN), [None, None, None]) if PLAN_EXAMPLES.contains(&tag.as_str()) => {
            EntryOrigin::Plan
        }
        (Some(PLAN_ORIGIN), _) => {
            return Err(fault(
                line,
                format!("tag {tag:?} is not a §30.3 example and cannot carry {PLAN_ORIGIN:?}"),
            ));
        }
        (Some(other), _) => {
            return Err(fault(
                line,
                format!("tag {tag:?} has unknown origin {other:?}"),
            ));
        }
        (None, [Some(reviewed_by), Some(review_date), Some(review_reason)]) => {
            if !is_iso_date(&review_date) {
                return Err(fault(
                    line,
                    format!(
                        "tag {tag:?} review_date {review_date:?} is not YYYY-MM-DD on the Gregorian calendar"
                    ),
                ));
            }
            EntryOrigin::Reviewed {
                reviewed_by,
                review_date,
                review_reason,
            }
        }
        (None, _) => {
            return Err(fault(
                line,
                format!(
                    "tag {tag:?} was added without a review record (reviewed_by, review_date, review_reason)"
                ),
            ));
        }
    };
    Ok(PhaseEntry {
        tag,
        definition,
        origin,
        line,
    })
}

fn is_valid_tag(tag: &str) -> bool {
    let bytes = tag.as_bytes();
    (1..=64).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

fn is_iso_date(text: &str) -> bool {
    fn decimal(field: &str, width: usize) -> Option<u32> {
        if field.len() != width || !field.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        field.parse().ok()
    }

    let mut fields = text.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return false;
    };
    let (Some(year), Some(month), Some(day)) = (decimal(y, 4), decimal(m, 2), decimal(d, 2)) else {
        return false;
    };
    let last_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) => {
            29
        }
        2 => 28,
        _ => return false,
    };
    (1..=last_day).contains(&day)
}

/// An achieved phase/morphology tag from the committed closed vocabulary.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhaseTag(String);

impl PhaseTag {
    /// The tag `text`, if the committed vocabulary lists it; otherwise `FCHEM-ID-STATE-REQUIRED`.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        let vocabulary = PhaseVocabulary::committed().map_err(|fault| {
            Refusal::new(
                RefusalCode::StateRequired,
                format!("the committed phase vocabulary fails its record check ({fault}), so no tag is admitted"),
                "Repair data/chemreg/phase_vocabulary.toml under review and rebuild.",
            )
        })?;
        if vocabulary.contains(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(Refusal::new(
                RefusalCode::StateRequired,
                format!(
                    "phase tag {text:?} is not in the closed chemreg vocabulary, so it states no achieved state"
                ),
                "Use a listed tag (or `unstated`), or add the tag to data/chemreg/phase_vocabulary.toml by review.",
            ))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_unstated(&self) -> bool {
        self.0 == UNSTATED
    }
}

impl fmt::Display for PhaseTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
