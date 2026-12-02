//! G-VV-CGO-03, parameter transcription (BD-061.04; plan §48.11, §27.1, §33.4, §47.3, §30.8, §47.7 rule 4;
//! OPEN-OWN-100; R3X review EP-24).
//!
//! FF and GC parameter files are checked against the primary publication's tables by an agent other than the
//! transcriber; a mismatch is a CG2 failure, not a tolerance issue. This is a workflow check, not independent evidence:
//! agents sharing weights or context can share an error, so the table also passes an independent numerical or analytic
//! check (a recomputed known value, a dimensional or a limiting-case test) recorded on the record. Parameters come
//! from two independent sources (§33.4).
//!
//! A [`TranscriptionRecord`] (one TOML file, schema [`SCHEMA`]) is content-addressed: `record_digest` is the BLAKE3 of
//! [`TranscriptionRecord::canonical`], every field but itself (the note included), and a mismatch is refused. It carries `transcriber`
//! (author), `checker` (reviewer), a non-blank `rationale` (§47.3, §30.8: refused without them), the transcribed
//! `fixture` and its `fixture_digest`, at least two `[[source]]` citations, and an `[independent_check]` table. The
//! driver ([`check_record`]) fails a record whose checker is its transcriber (case-folded, trimmed: PD-62), one missing
//! author, reviewer or rationale, one with fewer than two distinct sources, one without the independent check, one
//! whose check disagrees (a CG2 failure), and one whose digests do not verify.
//!
//! **Signed means attributed (§47.3).** Under OPEN-OWN-100's cooperative default a record's sign-off is the recorded
//! checker identity: "a content address gives integrity without authenticating an identity (§47.7 rule 4), so such a
//! record is a recorded attribution, never an authenticated signature". [`TranscriptionRecord::transcriber`] and
//! [`TranscriptionRecord::checker`] return [`Attribution`]s; [`TranscriptionRecord::authentication`] has one answer,
//! [`Authentication::RecordedAttributionOnly`]; nothing yields a signer.
//!
//! What green does NOT prove: that the transcribed numbers match the publication (only the recorded check and a
//! recomputation the caller runs can say that), or who actually reviewed it (an attribution is not an identity).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::{Finding, array, b3, block_str, is_b3, non_blank, root_str, table, unknown_key};
use crate::gauntlet::GateId;
use crate::gauntlet::toml;

/// The record schema line.
pub const SCHEMA: &str = "franken-chemistry-transcription-record-v1";

/// The gate.
pub const GATE: GateId = GateId::G_VV_CGO_03;

/// The independent-check kinds §48.11 names.
pub const CHECK_KINDS: [&str; 4] = [
    "recomputed-known-value",
    "dimensional",
    "limiting-case",
    "analytic",
];

/// Finding rules.
pub mod rule {
    /// The record does not parse, has the wrong schema, or an unknown key or table.
    pub const MALFORMED: &str = "cgo-03/malformed";
    /// Author, reviewer or rationale missing or blank (§47.3, §30.8).
    pub const MISSING_ATTRIBUTION: &str = "cgo-03/missing-attribution";
    /// The checker is the transcriber (PD-62).
    pub const SELF_CHECKED: &str = "cgo-03/self-checked";
    /// Fewer than two distinct sources (§33.4).
    pub const TOO_FEW_SOURCES: &str = "cgo-03/too-few-sources";
    /// No independent numerical or analytic check, or one of an unknown kind.
    pub const NO_INDEPENDENT_CHECK: &str = "cgo-03/no-independent-check";
    /// The independent check disagrees: a CG2 failure, not a tolerance issue.
    pub const CHECK_DISAGREES: &str = "cgo-03/independent-check-disagrees";
    /// `record_digest` missing or not the content address of the record.
    pub const RECORD_DIGEST: &str = "cgo-03/record-digest";
    /// `fixture_digest` missing, malformed, or not the digest of the transcribed file.
    pub const FIXTURE_DIGEST: &str = "cgo-03/fixture-digest";
}

/// A recorded name: who the record says did something. Never an authenticated identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribution(String);

impl Attribution {
    /// The recorded name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.0
    }

    fn folded(&self) -> String {
        self.0.trim().to_lowercase()
    }
}

/// What a record's sign-off is. One variant until OPEN-OWN-100's ruling names an external custodian (§47.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Authentication {
    /// A content-addressed attribution: integrity of the record, no authenticated signer (§47.7 rule 4).
    RecordedAttributionOnly,
}

/// One cited source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The citation.
    pub citation: String,
    /// Where in it (table, page, entry).
    pub locator: String,
}

/// The independent numerical or analytic check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndependentCheck {
    /// One of [`CHECK_KINDS`].
    pub kind: String,
    /// The quantity checked.
    pub quantity: String,
    /// How it was recomputed or tested.
    pub method: String,
    /// The value the check expects (exact text).
    pub expected: String,
    /// The value the transcription gives (exact text).
    pub observed: String,
    /// `agree` or `disagree`.
    pub result: String,
}

/// A parsed transcription record (its fields as recorded; [`check_record`] judges them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptionRecord {
    /// The record id.
    pub id: String,
    /// The transcribed file, relative to the record.
    pub fixture: String,
    /// `b3:` of the transcribed file.
    pub fixture_digest: String,
    transcriber: Attribution,
    checker: Attribution,
    /// Why the transcription is believed right.
    pub rationale: String,
    /// A free note (covered by the content address like every other field).
    pub note: String,
    /// The cited sources.
    pub sources: Vec<Source>,
    /// The independent check, if recorded.
    pub independent_check: Option<IndependentCheck>,
    /// The recorded content address.
    pub record_digest: String,
}

fn frame(out: &mut String, name: &str, value: &str) {
    let _ = writeln!(out, "{name}={}:{value}", value.len());
}

impl TranscriptionRecord {
    /// The transcriber (author), as recorded.
    #[must_use]
    pub fn transcriber(&self) -> &Attribution {
        &self.transcriber
    }

    /// The checker (reviewer), as recorded.
    #[must_use]
    pub fn checker(&self) -> &Attribution {
        &self.checker
    }

    /// What the sign-off is: always a recorded attribution (§47.3; OPEN-OWN-100).
    #[must_use]
    pub const fn authentication(&self) -> Authentication {
        Authentication::RecordedAttributionOnly
    }

    /// The canonical byte string `record_digest` covers: every field but the digest, each framed
    /// `name=<byte length>:<value>` on its own line, sources in record order.
    #[must_use]
    pub fn canonical(&self) -> String {
        let mut s = String::new();
        frame(&mut s, "schema", SCHEMA);
        frame(&mut s, "id", &self.id);
        frame(&mut s, "fixture", &self.fixture);
        frame(&mut s, "fixture_digest", &self.fixture_digest);
        frame(&mut s, "transcriber", self.transcriber.name());
        frame(&mut s, "checker", self.checker.name());
        frame(&mut s, "rationale", &self.rationale);
        frame(&mut s, "note", &self.note);
        for src in &self.sources {
            frame(&mut s, "source.citation", &src.citation);
            frame(&mut s, "source.locator", &src.locator);
        }
        if let Some(c) = &self.independent_check {
            frame(&mut s, "check.kind", &c.kind);
            frame(&mut s, "check.quantity", &c.quantity);
            frame(&mut s, "check.method", &c.method);
            frame(&mut s, "check.expected", &c.expected);
            frame(&mut s, "check.observed", &c.observed);
            frame(&mut s, "check.result", &c.result);
        }
        s
    }

    /// The content address of [`TranscriptionRecord::canonical`].
    #[must_use]
    pub fn content_address(&self) -> String {
        b3(self.canonical().as_bytes())
    }

    /// Parse a record (fields as written; blank or missing strings read as empty for the driver to judge).
    pub fn parse(text: &str) -> Result<TranscriptionRecord, String> {
        let doc = toml::parse(text).map_err(|e| e.to_string())?;
        if root_str(&doc, "schema") != Some(SCHEMA) {
            return Err(format!("the record must declare schema = \"{SCHEMA}\""));
        }
        const ROOT: [&str; 9] = [
            "schema",
            "id",
            "fixture",
            "fixture_digest",
            "transcriber",
            "checker",
            "rationale",
            "record_digest",
            "note",
        ];
        if let Some(k) = unknown_key(&doc.root, &ROOT) {
            return Err(format!("unknown key `{k}`"));
        }
        if let Some(t) = doc.tables.iter().find(|t| {
            t.path.len() != 1
                || !((t.array && t.path[0] == "source")
                    || (!t.array && t.path[0] == "independent_check"))
        }) {
            return Err(format!(
                "unknown table `{}` (line {})",
                t.path.join("."),
                t.line
            ));
        }
        let s = |k: &str| root_str(&doc, k).unwrap_or_default().to_owned();
        let mut sources = Vec::new();
        for b in array(&doc, "source") {
            if let Some(k) = unknown_key(&b.entries, &["citation", "locator"]) {
                return Err(format!("source: unknown key `{k}`"));
            }
            sources.push(Source {
                citation: block_str(b, "citation").unwrap_or_default().to_owned(),
                locator: block_str(b, "locator").unwrap_or_default().to_owned(),
            });
        }
        let independent_check = match table(&doc, "independent_check") {
            None => None,
            Some(b) => {
                const KEYS: [&str; 6] = [
                    "kind", "quantity", "method", "expected", "observed", "result",
                ];
                if let Some(k) = unknown_key(&b.entries, &KEYS) {
                    return Err(format!("independent_check: unknown key `{k}`"));
                }
                let g = |k: &str| block_str(b, k).unwrap_or_default().to_owned();
                Some(IndependentCheck {
                    kind: g("kind"),
                    quantity: g("quantity"),
                    method: g("method"),
                    expected: g("expected"),
                    observed: g("observed"),
                    result: g("result"),
                })
            }
        };
        Ok(TranscriptionRecord {
            id: s("id"),
            fixture: s("fixture"),
            fixture_digest: s("fixture_digest"),
            transcriber: Attribution(s("transcriber")),
            checker: Attribution(s("checker")),
            rationale: s("rationale"),
            note: s("note"),
            sources,
            independent_check,
            record_digest: s("record_digest"),
        })
    }
}

/// One record's check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCheck {
    /// The record id (or the caller's subject when it does not parse).
    pub subject: String,
    /// The parsed record.
    pub record: Option<TranscriptionRecord>,
    /// Every finding.
    pub findings: Vec<Finding>,
    /// `b3:` of the record text.
    pub digest: String,
}

impl RecordCheck {
    /// True when the record passed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

/// The CGO-03 driver over one record. `fixture` is the transcribed file's bytes (`None` when it is not available,
/// which leaves `fixture_digest` unverifiable: a finding).
#[must_use]
pub fn check_record(subject: &str, text: &str, fixture: Option<&[u8]>) -> RecordCheck {
    let digest = b3(text.as_bytes());
    let r = match TranscriptionRecord::parse(text) {
        Ok(r) => r,
        Err(e) => {
            return RecordCheck {
                subject: subject.to_owned(),
                record: None,
                findings: vec![Finding::new(rule::MALFORMED, subject, e)],
                digest,
            };
        }
    };
    let subject = non_blank(Some(&r.id)).unwrap_or(subject).to_owned();
    let mut f = Vec::new();
    let mut missing = Vec::new();
    for (name, value) in [
        ("transcriber", r.transcriber.name()),
        ("checker", r.checker.name()),
        ("rationale", r.rationale.as_str()),
    ] {
        if value.trim().is_empty() {
            missing.push(name);
        }
    }
    if !missing.is_empty() {
        f.push(Finding::new(
            rule::MISSING_ATTRIBUTION,
            &subject,
            format!("missing or blank {missing:?}; a signed record carries author, reviewer and rationale (§47.3, §30.8)"),
        ));
    }
    if !r.transcriber.name().trim().is_empty() && r.transcriber.folded() == r.checker.folded() {
        f.push(Finding::new(
            rule::SELF_CHECKED,
            &subject,
            format!(
                "the checker `{}` is the transcriber (PD-62): the check is by an agent other than the transcriber",
                r.checker.name()
            ),
        ));
    }
    let distinct: BTreeSet<String> = r
        .sources
        .iter()
        .filter(|s| !s.citation.trim().is_empty())
        .map(|s| s.citation.trim().to_lowercase())
        .collect();
    if distinct.len() < 2 {
        f.push(Finding::new(
            rule::TOO_FEW_SOURCES,
            &subject,
            format!("{} distinct source(s); parameters are transcribed from two independent sources (§33.4)", distinct.len()),
        ));
    }
    match &r.independent_check {
        None => f.push(Finding::new(
            rule::NO_INDEPENDENT_CHECK,
            &subject,
            "no [independent_check]: a second-agent check alone is not independent evidence (§27.1; EP-24)",
        )),
        Some(c) => {
            let blank: Vec<&str> = [
                ("kind", &c.kind),
                ("quantity", &c.quantity),
                ("method", &c.method),
                ("expected", &c.expected),
                ("observed", &c.observed),
                ("result", &c.result),
            ]
            .into_iter()
            .filter(|(_, v)| v.trim().is_empty())
            .map(|(k, _)| k)
            .collect();
            if !blank.is_empty() || !CHECK_KINDS.contains(&c.kind.as_str()) {
                f.push(Finding::new(
                    rule::NO_INDEPENDENT_CHECK,
                    &subject,
                    format!("independent check incomplete (blank {blank:?}) or of a kind outside {CHECK_KINDS:?}"),
                ));
            } else if c.result != "agree" || c.expected.trim() != c.observed.trim() {
                f.push(Finding::new(
                    rule::CHECK_DISAGREES,
                    &subject,
                    format!(
                        "{}: expected {} observed {} (result `{}`): a mismatch with the primary table is a CG2 failure, \
                         not a tolerance issue",
                        c.quantity, c.expected, c.observed, c.result
                    ),
                ));
            }
        }
    }
    if !is_b3(&r.record_digest) || r.record_digest != r.content_address() {
        f.push(Finding::new(
            rule::RECORD_DIGEST,
            &subject,
            format!(
                "record_digest `{}` is not the record's content address {}",
                r.record_digest,
                r.content_address()
            ),
        ));
    }
    match fixture {
        _ if !is_b3(&r.fixture_digest) => f.push(Finding::new(
            rule::FIXTURE_DIGEST,
            &subject,
            format!("fixture_digest `{}` is not b3:<hex64>", r.fixture_digest),
        )),
        None => f.push(Finding::new(
            rule::FIXTURE_DIGEST,
            &subject,
            format!(
                "the transcribed file `{}` is not available to verify its digest",
                r.fixture
            ),
        )),
        Some(bytes) if b3(bytes) != r.fixture_digest => f.push(Finding::new(
            rule::FIXTURE_DIGEST,
            &subject,
            format!(
                "`{}` hashes to {}, not fixture_digest",
                r.fixture,
                b3(bytes)
            ),
        )),
        Some(_) => {}
    }
    f.sort();
    RecordCheck {
        subject,
        record: Some(r),
        findings: f,
        digest,
    }
}
