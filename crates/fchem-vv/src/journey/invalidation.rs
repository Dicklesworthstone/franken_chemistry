//! Registered invalidation events (BD-068.07; §37.2 INV-WEDGE-03, §47.3, §47.7 rule 4, §30.8; OPEN-OWN-100).
//!
//! A registered invalidation event is a revocation, supersession, source-defect or scope-change record, or a checked
//! scope delta: an attributed, review-attested, immutable, content-addressed record binding its version, its kind,
//! the revoked or superseded target digest, its author, its reviewer, its rationale and the refusal or downgrade it
//! derives. Its text is canonical (`fchem.invalidation-event.v1`, one `<field>\t<value>` line per field in a fixed
//! order), so one record has one content address, `fchem:invalidation:<blake3 hex>`.
//!
//! [`EventRegister::offer`] rejects, leaving the ratchet in force: free text (an `"evidence changed"` label or anything
//! that is not the schema), a missing or blank author, reviewer or rationale, a self-review, an unknown or repeated
//! field, a `signature` field, and a non-canonical record. The register only grows: there is no removal, and offering
//! an accepted record again returns its id. [`EventRegister::load_dir`] reads a register directory whose files are named
//! by their content address [U: default `ledger/invalidations/` beside the receipts' `ledger/journeys/`].
//!
//! §47.3's reading: a content address gives integrity without authenticating an identity, so an accepted record is a
//! recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian.
//! The system holds no signing keys; no API here reports a record as authenticated or yields a verified signer
//! ([`Attribution`] carries the recorded names and [`Attribution::AUTHENTICATED`] is `false`). Green does NOT prove who
//! wrote or reviewed an event.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

/// The record schema line.
pub const EVENT_SCHEMA: &str = "fchem.invalidation-event.v1";

/// The id prefix of an event's content address.
pub const EVENT_ID_PREFIX: &str = "fchem:invalidation:";

/// The kind of event (INV-WEDGE-03's list).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventKind {
    /// A revocation (here: of an admission receipt, §7.3).
    Revocation,
    /// A supersession of a source record.
    Supersession,
    /// A source defect.
    SourceDefect,
    /// A scope change.
    ScopeChange,
    /// A checked scope delta.
    CheckedScopeDelta,
}

impl EventKind {
    /// Every kind.
    pub const ALL: [EventKind; 5] = [
        EventKind::Revocation,
        EventKind::Supersession,
        EventKind::SourceDefect,
        EventKind::ScopeChange,
        EventKind::CheckedScopeDelta,
    ];

    /// The record spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            EventKind::Revocation => "revocation",
            EventKind::Supersession => "supersession",
            EventKind::SourceDefect => "source-defect",
            EventKind::ScopeChange => "scope-change",
            EventKind::CheckedScopeDelta => "checked-scope-delta",
        }
    }

    fn parse(text: &str) -> Option<EventKind> {
        EventKind::ALL.into_iter().find(|k| k.as_str() == text)
    }
}

/// What an event derives for every stage in its dependency closure.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Derivation {
    /// The stage refuses with this code, naming the event.
    Refuse(String),
    /// The stage still evaluates, but its output's colour is lowered to this one (never the former grant).
    Downgrade(String),
}

impl fmt::Display for Derivation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Derivation::Refuse(code) => write!(f, "Refused({code})"),
            Derivation::Downgrade(colour) => write!(f, "Downgrade({colour})"),
        }
    }
}

impl Derivation {
    fn parse(text: &str) -> Option<Derivation> {
        if let Some(code) = text
            .strip_prefix("Refused(")
            .and_then(|r| r.strip_suffix(')'))
        {
            return super::is_refusal_code(code).then(|| Derivation::Refuse(code.to_owned()));
        }
        let colour = text.strip_prefix("Downgrade(")?.strip_suffix(')')?;
        // A downgrade lowers a grant: only to `Estimated` (the one colour a model output carries, §6.0).
        (colour == "Estimated").then(|| Derivation::Downgrade(colour.to_owned()))
    }
}

/// Why an offered record was rejected. Every rejection leaves the ratchet in force.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventRejection {
    /// Not an event record at all: a free-text label such as `"evidence changed"`.
    FreeText(String),
    /// A line that is not `<field>\t<value>`.
    Malformed(String),
    /// A field the schema does not have.
    UnknownField(String),
    /// A field given twice.
    RepeatedField(String),
    /// A `signature` field: nothing is accepted as an authenticated cryptographic signature (OPEN-OWN-100).
    SignatureOffered,
    /// A required field missing or blank; for `author`, `reviewer` and `rationale` this is an unattributed record
    /// (§47.3, §30.8).
    Missing(&'static str),
    /// The reviewer is the author: the record is not review-attested.
    SelfReviewed,
    /// A field value that does not parse.
    BadValue(&'static str, String),
    /// Not in canonical form (field order, spacing, trailing newline).
    NotCanonical,
    /// A register file whose name is not the content address of its record.
    MisnamedFile(String),
}

impl fmt::Display for EventRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventRejection::FreeText(text) => write!(
                f,
                "free text {text:?} is not a registered invalidation event; the ratchet stays in force"
            ),
            EventRejection::Malformed(line) => write!(f, "line {line:?} is not <field>\\t<value>"),
            EventRejection::UnknownField(name) => write!(f, "unknown field `{name}`"),
            EventRejection::RepeatedField(name) => write!(f, "field `{name}` appears twice"),
            EventRejection::SignatureOffered => f.write_str(
                "a `signature` field: no record is accepted as an authenticated signature (§47.3; OPEN-OWN-100); \
                 the record is an attribution carrying author, reviewer and rationale",
            ),
            EventRejection::Missing(name) => write!(f, "field `{name}` is missing or blank (§47.3; §30.8)"),
            EventRejection::SelfReviewed => {
                f.write_str("the reviewer is the author: the record is not review-attested")
            }
            EventRejection::BadValue(name, value) => write!(f, "field `{name}` has the bad value {value:?}"),
            EventRejection::NotCanonical => f.write_str("the record is not in canonical form"),
            EventRejection::MisnamedFile(name) => {
                write!(f, "register file `{name}` is not named by its record's content address")
            }
        }
    }
}

/// The recorded attribution of an accepted event: names as written, never authenticated (§47.3; OPEN-OWN-100).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribution {
    /// The recorded author.
    pub author: String,
    /// The recorded reviewer.
    pub reviewer: String,
    /// The recorded rationale.
    pub rationale: String,
}

impl Attribution {
    /// Whether the attribution is an authenticated identity: never, until OPEN-OWN-100's ruling names a custodian.
    pub const AUTHENTICATED: bool = false;

    /// What the record is: always a recorded attribution.
    #[must_use]
    pub const fn reading(&self) -> &'static str {
        "recorded attribution, not an authenticated signature (§47.3; OPEN-OWN-100)"
    }
}

/// A registered invalidation event record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidationEvent {
    /// The record version (`1` for a first record; a later version of the same event is a new record).
    pub version: u32,
    /// The kind.
    pub kind: EventKind,
    /// The revoked or superseded target: an admission receipt id, or the `b3:<hex64>` digest of a source file.
    pub target: String,
    /// What the target superseded or named, e.g. the superseded ingredient card's digest; `None` when nothing.
    pub superseded: Option<String>,
    /// The recorded author.
    pub author: String,
    /// The recorded reviewer.
    pub reviewer: String,
    /// The recorded rationale.
    pub rationale: String,
    /// What it derives for its dependency closure.
    pub derives: Derivation,
}

const FIELDS: [&str; 8] = [
    "version",
    "kind",
    "target",
    "superseded",
    "author",
    "reviewer",
    "rationale",
    "derives",
];

fn token(value: &str) -> bool {
    !value.is_empty() && !value.chars().any(char::is_whitespace)
}

fn text_value(value: &str) -> bool {
    !value.trim().is_empty() && !value.contains(['\t', '\n', '\r'])
}

impl InvalidationEvent {
    /// The canonical record text.
    #[must_use]
    pub fn encode(&self) -> String {
        format!(
            "{EVENT_SCHEMA}\nversion\t{}\nkind\t{}\ntarget\t{}\nsuperseded\t{}\nauthor\t{}\nreviewer\t{}\n\
             rationale\t{}\nderives\t{}\n",
            self.version,
            self.kind.as_str(),
            self.target,
            self.superseded.as_deref().unwrap_or("-"),
            self.author,
            self.reviewer,
            self.rationale,
            self.derives
        )
    }

    /// The content address, `fchem:invalidation:<blake3 hex of the canonical text>`.
    #[must_use]
    pub fn id(&self) -> String {
        format!(
            "{EVENT_ID_PREFIX}{}",
            fs_blake3::hash_bytes(self.encode().as_bytes()).to_hex()
        )
    }

    /// The recorded attribution (never an authenticated signer).
    #[must_use]
    pub fn attribution(&self) -> Attribution {
        Attribution {
            author: self.author.clone(),
            reviewer: self.reviewer.clone(),
            rationale: self.rationale.clone(),
        }
    }

    /// Parse and check a record.
    ///
    /// # Errors
    /// Every [`EventRejection`].
    pub fn parse(text: &str) -> Result<InvalidationEvent, EventRejection> {
        let mut lines = text.split_terminator('\n');
        if lines.next() != Some(EVENT_SCHEMA) {
            return Err(EventRejection::FreeText(text.chars().take(80).collect()));
        }
        let mut fields: BTreeMap<&str, &str> = BTreeMap::new();
        for line in lines {
            let (name, value) = line
                .split_once('\t')
                .ok_or_else(|| EventRejection::Malformed(line.to_owned()))?;
            if name.eq_ignore_ascii_case("signature") {
                return Err(EventRejection::SignatureOffered);
            }
            if !FIELDS.contains(&name) {
                return Err(EventRejection::UnknownField(name.to_owned()));
            }
            if fields.insert(name, value).is_some() {
                return Err(EventRejection::RepeatedField(name.to_owned()));
            }
        }
        let get = |name: &'static str| {
            fields
                .get(name)
                .copied()
                .filter(|v| !v.trim().is_empty())
                .ok_or(EventRejection::Missing(name))
        };
        let (author, reviewer, rationale) = (get("author")?, get("reviewer")?, get("rationale")?);
        for (name, value) in [
            ("author", author),
            ("reviewer", reviewer),
            ("rationale", rationale),
        ] {
            if !text_value(value) {
                return Err(EventRejection::BadValue(name, value.to_owned()));
            }
        }
        if author.trim() == reviewer.trim() {
            return Err(EventRejection::SelfReviewed);
        }
        let version = get("version")?;
        let version = version
            .parse::<u32>()
            .ok()
            .filter(|v| *v >= 1)
            .ok_or_else(|| EventRejection::BadValue("version", version.to_owned()))?;
        let kind = get("kind")?;
        let kind = EventKind::parse(kind)
            .ok_or_else(|| EventRejection::BadValue("kind", kind.to_owned()))?;
        let target = get("target")?;
        if !token(target) {
            return Err(EventRejection::BadValue("target", target.to_owned()));
        }
        let superseded = match get("superseded")? {
            "-" => None,
            v if token(v) => Some(v.to_owned()),
            v => return Err(EventRejection::BadValue("superseded", v.to_owned())),
        };
        let derives = get("derives")?;
        let derives = Derivation::parse(derives)
            .ok_or_else(|| EventRejection::BadValue("derives", derives.to_owned()))?;
        let event = InvalidationEvent {
            version,
            kind,
            target: target.to_owned(),
            superseded,
            author: author.to_owned(),
            reviewer: reviewer.to_owned(),
            rationale: rationale.to_owned(),
            derives,
        };
        if event.encode() != text {
            return Err(EventRejection::NotCanonical);
        }
        Ok(event)
    }
}

/// The content-addressed event register the ratchet reads. It only grows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventRegister {
    events: BTreeMap<String, InvalidationEvent>,
}

impl EventRegister {
    /// An empty register.
    #[must_use]
    pub fn new() -> EventRegister {
        EventRegister::default()
    }

    /// Offer a record: its id when accepted (again, when already registered); the rejection otherwise, which leaves
    /// the register and the ratchet unchanged.
    ///
    /// # Errors
    /// The record's [`EventRejection`].
    pub fn offer(&mut self, text: &str) -> Result<String, EventRejection> {
        let event = InvalidationEvent::parse(text)?;
        let id = event.id();
        self.events.entry(id.clone()).or_insert(event);
        Ok(id)
    }

    /// The event with this id, if registered.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&InvalidationEvent> {
        self.events.get(id)
    }

    /// Whether `id` is a registered event.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        self.events.contains_key(id)
    }

    /// Registered events in id order.
    pub fn events(&self) -> impl Iterator<Item = (&str, &InvalidationEvent)> {
        self.events.iter().map(|(id, e)| (id.as_str(), e))
    }

    /// Registered revocations of `target`, in id order.
    pub fn revoking<'a>(
        &'a self,
        target: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a InvalidationEvent)> {
        self.events()
            .filter(move |(_, e)| e.kind == EventKind::Revocation && e.target == target)
    }

    /// The number of registered events.
    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether nothing is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Load every `<hex64>.event` file under `dir` (a missing directory is an empty register). A file whose record is
    /// rejected, or whose name is not its record's content address, is reported and not registered.
    ///
    /// # Errors
    /// An unreadable directory or file.
    pub fn load_dir(dir: &Path) -> std::io::Result<(EventRegister, Vec<(String, EventRejection)>)> {
        let mut register = EventRegister::new();
        let mut rejected = Vec::new();
        if !dir.is_dir() {
            return Ok((register, rejected));
        }
        let mut names: Vec<String> = std::fs::read_dir(dir)?
            .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<_>>()?;
        names.sort();
        for name in names {
            let Some(stem) = name.strip_suffix(".event") else {
                continue;
            };
            let text = std::fs::read_to_string(dir.join(&name))?;
            match InvalidationEvent::parse(&text) {
                Ok(event) if event.id() == format!("{EVENT_ID_PREFIX}{stem}") => {
                    let _ = register.offer(&text);
                }
                Ok(_) => rejected.push((name.clone(), EventRejection::MisnamedFile(name))),
                Err(why) => rejected.push((name, why)),
            }
        }
        Ok((register, rejected))
    }

    /// The file name a record is registered under in a register directory.
    #[must_use]
    pub fn file_name(event: &InvalidationEvent) -> String {
        let id = event.id();
        format!("{}.event", &id[EVENT_ID_PREFIX.len()..])
    }
}
