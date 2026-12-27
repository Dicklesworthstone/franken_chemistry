//! What a melting estimate or a measurement says about one lot, and what the foam questions need to know (FW-81.02).
//!
//! `screen melting` estimates the melting temperature of a pure compound in kelvin. The table of
//! [`decide_touch`](crate::decide_touch) wants the midpoint of a melting range in °C, the fusion heat per gram of PCM and
//! a freezing temperature, all of the lot in the foam. This module reads a record that says which value belongs to which
//! lot, sample, endpoint and mass basis, and how far each may be off. It then gives the inputs of the table, or it names
//! the measurement that is missing. It never fills a gap with a zero or with another lot's value.
//!
//! A record adds no authority. Everything computed from it stays Estimated and unadmitted, and what rests on an
//! assumption or on a model says so.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fmt::Write as _;

use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, Refusal, RefusalCode};
use fchem_formulation::recipe::toml::{self, Value};

use crate::decide_touch::{Dwell, SCENARIO, Study};
use crate::domain;
use crate::melting_neighbour::{Chain, RULE};

pub const SCHEMA: &str = "fchem.foam-duty.v1";
/// The name by which a transfer refers to the result of `screen melting`.
pub const SCREEN: &str = "screen";
/// What the melting endpoint of the table is: halfway between the onset and the end.
const MIDPOINT: &str = "midpoint";
/// How many measurements one record may plan. Every set of them is tried.
const MAX_PLANNED: usize = 8;
/// What `screen melting` estimates.
const PURE: &str = "pure-crystal";

/// Why a record cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The record contradicts itself or its schema (`FCHEM-IO-SCHEMA-INVALID`).
    Record { what: String, fix: String },
    /// A typed refusal of the calculation.
    Refused(Refusal),
}

impl From<Refusal> for Fault {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Record { what, .. } => f.write_str(what),
            Self::Refused(refusal) => refusal.fmt(f),
        }
    }
}

type Result<T> = std::result::Result<T, Fault>;

fn bad(what: impl Into<String>, fix: impl Into<String>) -> Fault {
    Fault::Record {
        what: what.into(),
        fix: fix.into(),
    }
}

fn unresolved(what: impl Into<String>, fix: &str) -> Fault {
    Refusal::new(RefusalCode::SourceUnresolved, what, fix).into()
}

/// A property of a lot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Property {
    Melting,
    Freezing,
    Supercooling,
    Fusion,
}

impl Property {
    const ALL: [Self; 4] = [
        Self::Melting,
        Self::Freezing,
        Self::Supercooling,
        Self::Fusion,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Melting => "melting",
            Self::Freezing => "freezing",
            Self::Supercooling => "supercooling",
            Self::Fusion => "fusion-heat",
        }
    }

    /// The unit of the normalized value.
    #[must_use]
    pub const fn unit(self) -> &'static str {
        match self {
            Self::Melting | Self::Freezing => "degC",
            Self::Supercooling => "K",
            Self::Fusion => "J/g",
        }
    }

    /// The unit of a difference.
    #[must_use]
    pub const fn step_unit(self) -> &'static str {
        match self {
            Self::Fusion => "J/g",
            _ => "K",
        }
    }

    /// The endpoint, or for a heat the mass basis, that the table uses.
    #[must_use]
    pub const fn wanted(self) -> &'static str {
        match self {
            Self::Fusion => "pcm",
            _ => MIDPOINT,
        }
    }

    const fn known(self) -> &'static [&'static str] {
        match self {
            Self::Melting => &["onset", "peak", MIDPOINT, "end", PURE],
            Self::Freezing | Self::Supercooling => &["onset", "peak", MIDPOINT, "end"],
            Self::Fusion => &["pcm", "capsule", "composite"],
        }
    }

    /// What to measure to know this property of one lot.
    #[must_use]
    pub const fn measurement(self) -> &'static str {
        match self {
            Self::Melting => {
                "Melt a sample of this lot in a DSC, prepared as in the foam. Report the onset and the end from the same sample (or their midpoint as endpoint = \"midpoint\") and the error of the temperature scale."
            }
            Self::Freezing | Self::Supercooling => {
                "Cool the same sample after melting it fully, at a rate and a sample size close to those of the foam. Report the onset and the end of freezing from the same sample (or their midpoint as endpoint = \"midpoint\") and their error."
            }
            Self::Fusion => {
                "Report the fusion heat from the same scan per gram of PCM, with the PCM mass and the error."
            }
        }
    }

    /// `value` in the unit of the table. A step is a difference, so 273.15 never enters it.
    fn normal(self, value: Rational, unit: &str, step: bool, at: &str) -> Result<Rational> {
        match (self, unit, step) {
            (Self::Fusion, "J/g" | "kJ/kg", _) => Ok(value),
            (Self::Fusion, "J/kg", _) => Ok(value.checked_div(Rational::integer(1000))?),
            (Self::Melting | Self::Freezing, "degC", false) => Ok(value),
            (Self::Melting | Self::Freezing, "K", false) => Ok(celsius(value)?),
            (Self::Supercooling, "K", _) | (Self::Melting | Self::Freezing, "K", true) => Ok(value),
            _ => Err(bad(
                format!("{at}: {unit:?} is not a unit for this"),
                match (self, step) {
                    (Self::Fusion, _) => "Use J/g, kJ/kg or J/kg.",
                    (Self::Melting | Self::Freezing, false) => "Use degC or K.",
                    _ => "A temperature difference is in K.",
                },
            )),
        }
    }
}

pub(crate) use fchem_rung_network::shown;

/// The exact Celsius temperature.
pub fn celsius(kelvin: Rational) -> fchem_elements::Result<Rational> {
    kelvin.checked_sub(Rational::new(27315, 100)?)
}

/// Where a statement comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Measured,
    /// Somebody assumed it. What follows from it is conditional for good.
    Assumed,
}

impl Status {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::Assumed => "assumed",
        }
    }
}

/// One declared error of a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Width {
    /// The statement that declares it.
    pub from: String,
    /// `None`: the record says that it is unknown.
    pub half: Option<Rational>,
    /// `range`, or something that does not bound the value.
    pub means: String,
    pub source: String,
    /// Errors with the same name move together, as from one calibration.
    pub shared: Option<String>,
}

impl Width {
    /// The half-width, if it is known and the record says that the value stays inside it.
    fn bound(&self) -> Option<Rational> {
        self.half.filter(|_| self.means == "range")
    }
}

const MEANS: [&str; 5] = [
    "range",
    "standard-deviation",
    "past-error",
    "tolerance",
    "unstated",
];

/// A material as delivered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lot {
    pub id: String,
    pub role: Role,
    pub material: String,
    /// The compound, if it is one that `screen melting` can estimate.
    pub structure: Option<Chain>,
    /// The supplier's label. Two lots of one file never share it.
    pub label: String,
    pub samples: BTreeSet<String>,
    pub preparation: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Rival,
    Reference,
}

impl Role {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rival => "rival",
            Self::Reference => "reference",
        }
    }
}

/// One value of one sample.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub id: String,
    pub lot: String,
    pub sample: String,
    pub property: Property,
    /// The endpoint, or for a heat the mass basis.
    pub endpoint: String,
    pub value: Rational,
    pub status: Status,
    pub method: String,
    pub source: String,
    pub preparation: String,
    pub pressure: String,
    pub widths: Vec<Width>,
}

/// A statement that carries a value to another lot, endpoint or preparation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub id: String,
    pub from: String,
    pub lot: String,
    pub property: Property,
    pub endpoint: String,
    pub shift: Rational,
    pub status: Status,
    pub source: String,
    pub widths: Vec<Width>,
}

/// One of the two questions of the table, with the state it starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// Heat into the foam per skin area. The layer was solid and then warmed to room temperature, so in a PCM that
    /// begins to melt below that, some has melted already.
    Contact(Dwell),
    /// Latent heat given back, as a share of the full capacity, from a liquid layer at skin temperature.
    Recharge { target: Rational },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duty {
    pub id: String,
    pub question: Question,
    /// Set for a recharge: who chose the target.
    pub target_source: Option<String>,
    /// The record does not say what happened to the foam before.
    pub unknown_history: bool,
    /// Shares of latent heat that the caller also knows. They are kept apart, and the table uses none of them.
    pub observed: BTreeMap<String, (Rational, String)>,
}

/// One of the materials that the lots may be, when the record lists them. It replaces values, and the errors stay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alternative {
    pub id: String,
    pub source: String,
    /// The new value of each evidence entry that it names.
    pub values: BTreeMap<String, Rational>,
}

/// A measurement that could still be made, with the half-widths of its error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub id: String,
    pub lot: String,
    pub property: Property,
    /// The errors that no other measurement shares.
    pub own: Rational,
    /// An error that is the same in every measurement which names it.
    pub shared: Option<(Rational, String)>,
}

/// The result of `screen melting`, with what limits it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub structure: Chain,
    pub tm_k: Rational,
    /// How far the estimate moves if the reference temperatures are off by a fixed amount.
    pub if_references_are_off_k: [Rational; 2],
    pub worst_past_error_k: Rational,
    pub exploratory: bool,
    pub references: Vec<(String, Rational)>,
    pub command: Vec<String>,
    /// Digest of the saved result.
    pub result_blake3: String,
    /// Digest of the frozen rule that made it.
    pub rule_blake3: String,
    pub limitations: Vec<String>,
}

/// A record after reading. Every number is in the unit of the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub lots: Vec<Lot>,
    pub evidence: Vec<Evidence>,
    pub transfers: Vec<Transfer>,
    pub duties: Vec<Duty>,
    /// Properties that cannot be known, with the reason.
    pub unknowable: BTreeMap<(String, Property), String>,
    pub alternatives: Vec<Alternative>,
    pub planned: Vec<Planned>,
    /// Who says that both foams are built as in the scenario of the table.
    pub construction: (Status, String),
}

/// A value of the table's kind, with everything that it rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub center: Rational,
    /// The sum of the half-widths.
    pub error: Rational,
    pub widths: Vec<Width>,
    /// The statements it came through, the first one last.
    pub through: Vec<String>,
    /// Why it is conditional. Empty for a measurement of the lot itself.
    pub conditions: Vec<String>,
}

/// Half-width of a signed sum of temperatures or differences. As in the joint duty search,
/// each named error moves with one common offset. Combine its signed contributions first.
fn temperature_slack(terms: &[(&[Width], i128)]) -> Result<Rational> {
    let mut slack = Rational::ZERO;
    let mut shared = BTreeMap::new();
    for &(widths, sign) in terms {
        for width in widths {
            let half = width.bound().ok_or_else(|| {
                unresolved(
                    format!("An error of {} has no known range.", width.from),
                    "Supply its range in K.",
                )
            })?;
            if let Some(name) = &width.shared {
                let by = shared.entry(name).or_insert(Rational::ZERO);
                *by = by.checked_add(half.checked_mul(Rational::integer(sign))?)?;
            } else {
                slack = slack.checked_add(half)?;
            }
        }
    }
    for by in shared.into_values() {
        slack = slack.checked_add(if by.is_negative() {
            by.checked_neg()?
        } else {
            by
        })?;
    }
    Ok(slack)
}

/// A midpoint requires at least one possible ordering of the two readings. Temperature
/// falls during freezing, while the amount of supercooling increases.
fn check_endpoint_order(onset: &Evidence, end: &Evidence) -> Result<()> {
    let (low, high, relation) = match onset.property {
        Property::Melting | Property::Supercooling => (onset, end, "above"),
        Property::Freezing => (end, onset, "below"),
        Property::Fusion => return Ok(()),
    };
    // A missing range is handled as a measurement need when the pair is consumed.
    if low.value <= high.value
        || [low, high]
            .iter()
            .any(|e| e.widths.is_empty() || e.widths.iter().any(|w| w.bound().is_none()))
    {
        return Ok(());
    }
    let slack = temperature_slack(&[(&low.widths, 1), (&high.widths, -1)])?;
    if low.value.checked_sub(high.value)? > slack {
        return Err(bad(
            format!(
                "the {} onset {} stays {relation} the end {} on sample {} of lot {} for every allowed error",
                onset.property.as_str(),
                onset.id,
                end.id,
                onset.sample,
                onset.lot
            ),
            "Check the onset and end labels, scan direction and shared calibration errors.",
        ));
    }
    Ok(())
}

/// How the freezing temperature of a lot is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Freezing {
    /// Supercooling below the melting point of the same lot, so an error of the melting point moves it too.
    Below(Input),
    /// Measured itself.
    Own(Input),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Material {
    pub lot: Lot,
    pub melting: Input,
    pub fusion: Input,
    /// Needed for a recharge only.
    pub freezing: Option<Freezing>,
}

/// Something that must be known first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    /// The lot, or the duty, that it is about.
    pub about: String,
    pub what: String,
    pub why: String,
    pub measure: String,
    /// The record says that nobody can know it.
    pub unknowable: Option<String>,
}

/// The inputs of the table for every duty of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    pub rival: Material,
    /// Needed for a contact only.
    pub reference: Option<Material>,
    pub duties: Vec<Duty>,
    /// Everything that is assumed or modelled, in words. Never empty: the table itself is a model of one scenario.
    pub conditions: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Handoff {
    Ready(Box<Resolved>),
    Needs(Vec<Need>),
}

/// The fields of one table of the file.
struct Fields<'a> {
    map: &'a BTreeMap<String, Value>,
    /// The name of the table.
    id: &'a str,
    /// Where it is, for messages.
    at: String,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Value, at: String, known: &[&str]) -> Result<Self> {
        let Value::Table(map) = value else {
            return Err(bad(
                format!("{at} is a {}, not a table", value.kind()),
                "Follow the example record.",
            ));
        };
        let fields = Self { map, id: "", at };
        fields.only(known)?;
        Ok(fields)
    }

    fn only(&self, known: &[&str]) -> Result<()> {
        match self.map.keys().find(|key| !known.contains(&key.as_str())) {
            Some(key) => Err(bad(
                format!("{}: unknown key {key:?}", self.at),
                format!("The keys are {}.", known.join(", ")),
            )),
            None => Ok(()),
        }
    }

    fn maybe(&self, key: &str) -> Result<Option<&'a str>> {
        match self.map.get(key) {
            None => Ok(None),
            Some(Value::Str(text)) if !text.trim().is_empty() => Ok(Some(text)),
            Some(_) => Err(bad(
                format!("{}: {key} is not a text with content", self.at),
                "Put texts and numbers in quotes.",
            )),
        }
    }

    fn text(&self, key: &str) -> Result<&'a str> {
        self.maybe(key)?.ok_or_else(|| {
            bad(
                format!("{} does not say its {key}", self.at),
                format!("Add {key} = \"...\"."),
            )
        })
    }

    fn owned(&self, key: &str) -> Result<String> {
        self.text(key).map(str::to_owned)
    }

    fn one_of(&self, key: &str, known: &[&str]) -> Result<&'a str> {
        let text = self.text(key)?;
        if known.contains(&text) {
            return Ok(text);
        }
        Err(bad(
            format!("{}: {key} = {text:?} is not known", self.at),
            format!("Use one of: {}.", known.join(", ")),
        ))
    }

    fn number(&self, key: &str) -> Result<Rational> {
        let text = self.text(key)?;
        text.parse().map_err(|_| {
            bad(
                format!("{}: {key} = {text:?} is not a number", self.at),
                "Write a plain decimal or a fraction in quotes.",
            )
        })
    }

    /// `value` with its `unit`, in the unit of the table.
    fn value(&self, property: Property) -> Result<Rational> {
        let raw = self.number("value")?;
        let unit = self.text("unit")?;
        if matches!(property, Property::Melting | Property::Freezing)
            && unit == "degC"
            && raw >= Rational::integer(150)
        {
            let as_c = celsius(raw)?;
            let fix = format!(
                "Give a temperature in °C, or set unit = \"K\". {} K is {} °C.",
                shown(raw),
                shown(as_c)
            );
            return Err(domain(
                format!(
                    "{}: {} is {} °C, which looks like kelvin written under degC",
                    self.at,
                    property.as_str(),
                    shown(raw)
                ),
                &fix,
            )
            .into());
        }
        let value = property.normal(raw, unit, false, &self.at)?;
        let wrong = match property {
            Property::Fusion => value <= Rational::ZERO,
            Property::Supercooling => value.is_negative(),
            Property::Melting | Property::Freezing => false,
        };
        if wrong {
            return Err(bad(
                format!("{}: {} is {}", self.at, property.as_str(), shown(value)),
                "Check the sign and the unit.",
            ));
        }
        Ok(value)
    }

    fn list(&self, key: &str) -> Result<&'a [Value]> {
        match self.map.get(key) {
            None => Ok(&[]),
            Some(Value::Array(items)) => Ok(items),
            Some(other) => Err(bad(
                format!("{}: {key} is a {}, not a list", self.at, other.kind()),
                "Follow the example record.",
            )),
        }
    }

    fn status(&self) -> Result<Status> {
        Ok(match self.one_of("status", &["measured", "assumed"])? {
            "measured" => Status::Measured,
            _ => Status::Assumed,
        })
    }

    fn property(&self) -> Result<Property> {
        let names = Property::ALL.map(Property::as_str);
        let name = self.one_of("property", &names)?;
        Ok(Property::ALL[names.iter().position(|n| *n == name).unwrap_or(0)])
    }

    /// The endpoint of a temperature is `endpoint`, the mass basis of a heat is `per`.
    fn endpoint(&self, property: Property) -> Result<String> {
        let (key, other) = match property {
            Property::Fusion => ("per", "endpoint"),
            _ => ("endpoint", "per"),
        };
        if self.map.contains_key(other) {
            return Err(bad(
                format!("{}: {} has no {other:?}", self.at, property.as_str()),
                format!("Use {key}."),
            ));
        }
        self.one_of(key, property.known()).map(str::to_owned)
    }

    fn widths(&self, property: Property, status: Status) -> Result<Vec<Width>> {
        let mut widths = Vec::new();
        for (i, item) in self.list("error")?.iter().enumerate() {
            let at = format!("{}, error {}", self.at, i + 1);
            let known = ["half_width", "unit", "means", "source", "shared"];
            let item = Fields::new(item, at, &known)?;
            let half = if item.text("half_width")? == "unknown" {
                None
            } else {
                let half = item.number("half_width")?;
                let half = property.normal(half, item.text("unit")?, true, &item.at)?;
                // An assumed value can be exact by assumption. A measured one cannot.
                if half.is_negative() || (half.is_zero() && status == Status::Measured) {
                    return Err(bad(
                        format!("{}: the half-width of a measurement is above zero", item.at),
                        "Write \"unknown\" if it is not known.",
                    ));
                }
                Some(half)
            };
            widths.push(Width {
                from: self.id.to_owned(),
                half,
                means: item.one_of("means", &MEANS)?.to_owned(),
                source: item.owned("source")?,
                shared: item.maybe("shared")?.map(str::to_owned),
            });
        }
        Ok(widths)
    }
}

fn unique<'a>(ids: impl Iterator<Item = &'a str>, what: &str) -> Result<()> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(bad(
                format!("two entries have the {what} {id:?}"),
                "Data of two lots or samples must never meet under one name. Rename one.",
            ));
        }
    }
    Ok(())
}

impl Record {
    /// Read and check a record. Everything it names must exist, and nothing in it is ignored.
    pub fn read(text: &str) -> Result<Self> {
        let root = toml::parse(text).map_err(|e| {
            // The reader was made for recipe files, and says so.
            bad(e.reason.replacen("recipe file ", "", 1), "Repair the TOML.")
        })?;
        let root = Value::Table(root);
        let known = [
            "schema",
            "scenario",
            "lot",
            "evidence",
            "transfer",
            "unknowable",
            "duty",
            "alternative",
            "measurement",
        ];
        let root = Fields::new(&root, "the record".to_owned(), &known)?;
        root.one_of("schema", &[SCHEMA])?;

        let scenario = root.map.get("scenario").ok_or_else(|| {
            bad(
                "the record does not name its scenario",
                "Add [scenario] as in the example record.",
            )
        })?;
        let known = ["blake3", "status", "source"];
        let scenario = Fields::new(scenario, "scenario".to_owned(), &known)?;
        if scenario.text("blake3")? != format!("b3:{}", SCENARIO.blake3) {
            return Err(unresolved(
                format!("the record is not about the scenario {}", SCENARIO.path),
                "The table holds for that scenario only. Check the record against it and give its digest.",
            ));
        }
        let construction = (scenario.status()?, scenario.owned("source")?);

        let lots = tables(&root, "lot", Self::lot)?;
        unique(lots.iter().map(|lot| lot.label.as_str()), "label")?;
        unique(lots.iter().map(|lot| lot.role.as_str()), "role")?;
        unique(
            lots.iter().flat_map(|l| &l.samples).map(String::as_str),
            "sample",
        )?;
        let evidence = tables(&root, "evidence", Self::one_evidence)?;
        let transfers = tables(&root, "transfer", Self::one_transfer)?;
        let ids = evidence.iter().map(|e| &e.id);
        let ids = ids.chain(transfers.iter().map(|t| &t.id));
        unique(ids.map(String::as_str).chain([SCREEN]), "id")?;
        let mut unknowable = BTreeMap::new();
        for (lot, property, why) in tables(&root, "unknowable", |fields| {
            fields.only(&["lot", "property", "reason"])?;
            let property = fields.property()?;
            Ok((fields.owned("lot")?, property, fields.owned("reason")?))
        })? {
            unknowable.insert((lot, property), why);
        }
        let duties = tables(&root, "duty", Self::duty)?;
        if duties.is_empty() {
            return Err(bad(
                "the record asks nothing",
                "Add a [duty.NAME] as in the example record.",
            ));
        }
        let alternatives = tables(&root, "alternative", |fields| {
            Self::alternative(fields, &evidence)
        })?;
        for (i, one) in alternatives.iter().enumerate() {
            let mut others = alternatives.iter().take(i);
            if alternatives.len() == 1
                || !one.values.keys().eq(alternatives[0].values.keys())
                || others.any(|other| other.values == one.values)
            {
                return Err(bad(
                    "the alternatives are not two or more that differ and replace the same values",
                    "Give each alternative a value for the same entries of [evidence].",
                ));
            }
        }
        let planned = tables(&root, "measurement", Self::one_planned)?;
        if planned.len() > MAX_PLANNED {
            return Err(bad(
                format!("the record plans more than {MAX_PLANNED} measurements"),
                "Leave out those that cannot matter.",
            ));
        }
        let record = Self {
            lots,
            evidence,
            transfers,
            duties,
            unknowable,
            alternatives,
            planned,
            construction,
        };
        record.names_exist()?;
        Ok(record)
    }

    fn lot(fields: &Fields<'_>) -> Result<Lot> {
        fields.only(&[
            "role",
            "material",
            "structure",
            "label",
            "samples",
            "preparation",
        ])?;
        let samples = fields.list("samples")?.iter().map(|sample| match sample {
            Value::Str(name) if !name.trim().is_empty() => Ok(name.clone()),
            _ => Err(bad(
                format!("{}: a sample is not a name", fields.at),
                "Put sample names in quotes.",
            )),
        });
        Ok(Lot {
            id: fields.id.to_owned(),
            role: match fields.one_of("role", &["rival", "reference"])? {
                "rival" => Role::Rival,
                _ => Role::Reference,
            },
            material: fields.owned("material")?,
            structure: fields.maybe("structure")?.map(str::parse).transpose()?,
            label: fields.owned("label")?,
            samples: samples.collect::<Result<_>>()?,
            preparation: fields.owned("preparation")?,
        })
    }

    fn one_evidence(fields: &Fields<'_>) -> Result<Evidence> {
        fields.only(&[
            "lot",
            "sample",
            "property",
            "endpoint",
            "per",
            "value",
            "unit",
            "status",
            "method",
            "source",
            "preparation",
            "pressure",
            "error",
        ])?;
        let (property, status) = (fields.property()?, fields.status()?);
        let value = fields.value(property)?;
        let (widths, method) = (fields.widths(property, status)?, fields.owned("method")?);
        // The example assumes its values, so a copy of it says "none".
        if status == Status::Measured && method.trim().eq_ignore_ascii_case("none") {
            return Err(bad(
                format!(
                    "{}: it is measured, and its method is {method:?}",
                    fields.at
                ),
                "Name the method of the measurement, or write status = \"assumed\".",
            ));
        }
        Ok(Evidence {
            id: fields.id.to_owned(),
            lot: fields.owned("lot")?,
            sample: fields.owned("sample")?,
            property,
            endpoint: fields.endpoint(property)?,
            value,
            status,
            method,
            source: fields.owned("source")?,
            preparation: fields.owned("preparation")?,
            pressure: fields.owned("pressure")?,
            widths,
        })
    }

    fn one_transfer(fields: &Fields<'_>) -> Result<Transfer> {
        fields.only(&[
            "from", "lot", "property", "endpoint", "per", "shift", "unit", "status", "source",
            "error",
        ])?;
        let (property, status) = (fields.property()?, fields.status()?);
        let shift = property.normal(
            fields.number("shift")?,
            fields.text("unit")?,
            true,
            &fields.at,
        )?;
        Ok(Transfer {
            id: fields.id.to_owned(),
            from: fields.owned("from")?,
            lot: fields.owned("lot")?,
            property,
            endpoint: fields.endpoint(property)?,
            shift,
            status,
            source: fields.owned("source")?,
            widths: fields.widths(property, status)?,
        })
    }

    fn duty(fields: &Fields<'_>) -> Result<Duty> {
        const OBSERVED: [&str; 3] = [
            "melted_in_contact",
            "left_after_rest",
            "returned_of_full_capacity",
        ];
        fields.only(&[
            "question",
            "seconds",
            "start_phase",
            "start_C",
            "before",
            "counts",
            "of",
            "target",
            "target_source",
            "observed",
        ])?;
        let study = Study::published()?;
        let id = fields.id.to_owned();
        let contact = fields.one_of("question", &["contact", "recharge"])? == "contact";
        // The two starts differ. A start that the table does not have cannot be replaced by the one it has.
        let (phase, start, counts, of) = if contact {
            (
                "warmed-from-solid",
                study.room_c,
                "heat-taken-up",
                "skin-area",
            )
        } else {
            (
                "liquid",
                study.skin_c,
                "latent-heat-given-back",
                "full-capacity",
            )
        };
        let given = (
            fields.one_of(
                "start_phase",
                &["warmed-from-solid", "liquid", "partly-melted"],
            )?,
            fields.number("start_C")?,
        );
        if given != (phase, start) {
            return Err(domain(
                format!(
                    "duty {id} starts {} at {} °C, and the table has {phase} at {} °C",
                    given.0,
                    shown(given.1),
                    shown(start)
                ),
                "Ask for the start that the table has, or measure this one.",
            )
            .into());
        }
        let told = (
            fields.one_of("counts", &["heat-taken-up", "latent-heat-given-back"])?,
            fields.one_of("of", &["skin-area", "full-capacity", "melted-in-contact"])?,
        );
        if told != (counts, of) {
            return Err(domain(
                format!(
                    "duty {id} counts {} of {}, and the table has {counts} of {of}",
                    told.0, told.1
                ),
                "A share of what melted is not a share of the full capacity. Ask for what the table has.",
            )
            .into());
        }
        let before = fields.text("before")?;
        if let Some(other) = before.strip_prefix("after ") {
            return Err(domain(
                format!(
                    "duty {id} continues from {other}. The table starts each question from its own state, so two answers never make a sequence"
                ),
                "Measure the heat over two contacts with the rest between them, or ask each question from its prescribed start.",
            )
            .into());
        }
        let unknown_history =
            fields.one_of("before", &["prescribed-start", "unknown"])? == "unknown";
        let seconds = fields.text("seconds")?;
        let target = fields.maybe("target")?;
        let question = match (contact, target) {
            (true, None) => Question::Contact(seconds.parse()?),
            (false, Some(_)) => {
                let target = fields.number("target")?;
                if seconds != Dwell::Night.seconds() || !study.targets.contains(&target) {
                    return Err(domain(
                        format!(
                            "the table has no recharge of {seconds} s to {}",
                            shown(target)
                        ),
                        "It has 28800 s and the targets 0.8, 0.9 and 0.95.",
                    )
                    .into());
                }
                Question::Recharge { target }
            }
            _ => {
                return Err(bad(
                    format!("duty {id}: a recharge has a target, and a contact has none"),
                    "Add or remove target and target_source.",
                ));
            }
        };
        let target_source = fields.maybe("target_source")?.map(str::to_owned);
        if target_source.is_some() == contact {
            return Err(bad(
                format!("duty {id}: say who chose the target, and only for a recharge"),
                "No owner threshold is set (OPEN-OWN-11). Write target_source = \"...\".",
            ));
        }
        let mut observed = BTreeMap::new();
        for item in fields.list("observed")? {
            let at = format!("duty {id}, observed");
            let item = Fields::new(item, at, &["share", "value", "source"])?;
            let share = item.one_of("share", &OBSERVED)?;
            let value = item.number("value")?;
            if value.is_negative() || value > Rational::ONE {
                return Err(bad(
                    format!("{}: {share} is outside 0 to 1", item.at),
                    "Give a fraction.",
                ));
            }
            let entry = (value, item.owned("source")?);
            if observed.insert(share.to_owned(), entry).is_some() {
                return Err(bad(
                    format!("{}: {share} is there twice", item.at),
                    "Keep one.",
                ));
            }
        }
        Ok(Duty {
            id,
            question,
            target_source,
            unknown_history,
            observed,
        })
    }

    fn alternative(fields: &Fields<'_>, evidence: &[Evidence]) -> Result<Alternative> {
        fields.only(&["source", "values"])?;
        let mut values = BTreeMap::new();
        for (i, item) in fields.list("values")?.iter().enumerate() {
            let at = format!("{}, value {}", fields.at, i + 1);
            let item = Fields::new(item, at, &["evidence", "value", "unit"])?;
            let name = item.text("evidence")?;
            let Some(replaced) = evidence.iter().find(|e| e.id == name) else {
                return Err(unresolved(
                    format!(
                        "{} replaces {name:?}, which the record does not have",
                        item.at
                    ),
                    "Name an entry of [evidence].",
                ));
            };
            let value = item.value(replaced.property)?;
            if values.insert(name.to_owned(), value).is_some() {
                return Err(bad(
                    format!("{} replaces {name:?} twice", fields.at),
                    "Keep one.",
                ));
            }
        }
        if values.is_empty() {
            return Err(bad(
                format!("{} replaces nothing", fields.at),
                "Add values = [{ evidence = \"...\", value = \"...\", unit = \"...\" }].",
            ));
        }
        Ok(Alternative {
            id: fields.id.to_owned(),
            source: fields.owned("source")?,
            values,
        })
    }

    fn one_planned(fields: &Fields<'_>) -> Result<Planned> {
        fields.only(&["lot", "property", "endpoint", "per", "error"])?;
        let property = fields.property()?;
        if fields.endpoint(property)? != property.wanted() {
            return Err(bad(
                format!("{} would not read what the table uses", fields.at),
                format!(
                    "The table uses {} for {}.",
                    property.wanted(),
                    property.as_str()
                ),
            ));
        }
        let (mut own, mut shared) = (Rational::ZERO, None);
        let widths = fields.widths(property, Status::Measured)?;
        for width in &widths {
            let Some(half) = width.bound() else {
                return Err(bad(
                    format!("{}: an error of it has no known range", fields.at),
                    "Give the half-width of the range that every reading stays in.",
                ));
            };
            match &width.shared {
                None => own = own.checked_add(half)?,
                Some(name) => {
                    if shared.replace((half, name.clone())).is_some() {
                        return Err(bad(
                            format!("{} has more than one shared error", fields.at),
                            "This program can follow one. Add the others up as an error of its own.",
                        ));
                    }
                }
            }
        }
        if widths.is_empty() {
            return Err(bad(
                format!("{} does not say how far a reading may be off", fields.at),
                "Add its error.",
            ));
        }
        Ok(Planned {
            id: fields.id.to_owned(),
            lot: fields.owned("lot")?,
            property,
            own,
            shared,
        })
    }

    fn names_exist(&self) -> Result<()> {
        let lot = |id: &str, who: &str| {
            self.lots.iter().find(|lot| lot.id == id).ok_or_else(|| {
                bad(
                    format!("{who} is about the lot {id:?}, which the record does not have"),
                    "Name one of its lots.",
                )
            })
        };
        for e in &self.evidence {
            if !lot(&e.lot, &e.id)?.samples.contains(&e.sample) {
                return Err(bad(
                    format!("{}: the lot {} has no sample {:?}", e.id, e.lot, e.sample),
                    "Check which lot was measured. List the sample there only if it was drawn from it.",
                ));
            }
        }
        for t in &self.transfers {
            lot(&t.lot, &t.id)?;
            if t.from != SCREEN && !self.evidence.iter().any(|e| e.id == t.from) {
                return Err(unresolved(
                    format!(
                        "{} starts from {:?}, which the record does not have",
                        t.id, t.from
                    ),
                    "Name an entry of [evidence], or \"screen\".",
                ));
            }
        }
        for (id, property) in self.unknowable.keys() {
            lot(id, property.as_str())?;
        }
        for planned in &self.planned {
            lot(&planned.lot, &planned.id)?;
        }
        Ok(())
    }

    /// The digest of what the record says, whatever units and order it was written in.
    #[must_use]
    pub fn meaning_blake3(&self) -> String {
        // Values are normalized, entries are in the order of their names, and `Debug` quotes every text. So two records
        // that say different things never print the same.
        let whole = format!("{SCHEMA} {self:?}");
        format!("b3:{}", document_hash(whole).to_hex())
    }

    /// The record with the values of one alternative in place.
    #[must_use]
    pub fn with(&self, alternative: &Alternative) -> Self {
        let mut record = self.clone();
        for e in &mut record.evidence {
            if let Some(value) = alternative.values.get(&e.id) {
                e.value = *value;
            }
        }
        record.alternatives.clear();
        record
    }

    /// The inputs of the table, or what is missing.
    pub fn resolve(&self, screen: Option<&Screen>) -> Result<Handoff> {
        if let Some(screen) = screen
            && screen.rule_blake3 != format!("b3:{}", RULE.blake3)
        {
            return Err(unresolved(
                "the saved screen was made with another rule",
                "Run screen melting again with this program.",
            ));
        }
        let mut needs = Vec::new();
        for duty in self.duties.iter().filter(|duty| duty.unknown_history) {
            needs.push(Need {
                about: duty.id.clone(),
                what: "thermal history".to_owned(),
                why: "The record does not say what happened to the foam before. That is not the same as a fresh start.".to_owned(),
                measure: "Record the temperature of the layer from its last full melting or freezing on, or start the test from the prescribed state.".to_owned(),
                unknowable: None,
            });
        }
        let asks = |contact: bool| {
            let mut duties = self.duties.iter();
            duties.any(|duty| matches!(duty.question, Question::Contact(_)) == contact)
        };
        let rival = self.material(Role::Rival, asks(false), screen, &mut needs)?;
        let reference = if asks(true) {
            self.material(Role::Reference, false, screen, &mut needs)?
        } else {
            None
        };
        let Some(rival) = rival.filter(|_| needs.is_empty()) else {
            return Ok(Handoff::Needs(needs));
        };
        let (status, source) = &self.construction;
        let mut conditions = vec![
            "The heat and recharge values come from a slab model that was run for one assumed scenario.".to_owned(),
            format!("Both foams are built as in that scenario ({}: {source}).", status.as_str()),
        ];
        for material in [Some(&rival), reference.as_ref()].into_iter().flatten() {
            let freezing = material.freezing.as_ref().map(|freezing| match freezing {
                Freezing::Below(input) | Freezing::Own(input) => input,
            });
            for input in [Some(&material.melting), Some(&material.fusion), freezing] {
                conditions.extend(input.into_iter().flat_map(|i| i.conditions.iter().cloned()));
            }
        }
        Ok(Handoff::Ready(Box::new(Resolved {
            rival,
            reference,
            duties: self.duties.clone(),
            conditions,
        })))
    }

    fn material(
        &self,
        role: Role,
        recharge: bool,
        screen: Option<&Screen>,
        needs: &mut Vec<Need>,
    ) -> Result<Option<Material>> {
        let Some(lot) = self.lots.iter().find(|lot| lot.role == role) else {
            needs.push(Need {
                about: role.as_str().to_owned(),
                what: "lot".to_owned(),
                why: format!("The record has no {} lot.", role.as_str()),
                measure: "Add the lot with its melting range and fusion heat, each with its error."
                    .to_owned(),
                unknowable: None,
            });
            return Ok(None);
        };
        let mut get = |property| self.input(lot, property, screen, needs);
        let melting = get(Property::Melting)?;
        let fusion = get(Property::Fusion)?;
        let freezing = if recharge {
            self.freezing(lot, melting.as_ref(), screen, needs)?
        } else {
            None
        };
        let (Some(melting), Some(fusion)) = (melting, fusion) else {
            return Ok(None);
        };
        Ok(Some(Material {
            lot: lot.clone(),
            melting,
            fusion,
            freezing,
        }))
    }

    /// The freezing temperature is measured, or it is the supercooling below the melting point of the same lot.
    fn freezing(
        &self,
        lot: &Lot,
        melting: Option<&Input>,
        screen: Option<&Screen>,
        needs: &mut Vec<Need>,
    ) -> Result<Option<Freezing>> {
        let has = |property| {
            self.evidence
                .iter()
                .any(|e| e.lot == lot.id && e.property == property)
                || self
                    .transfers
                    .iter()
                    .any(|t| t.lot == lot.id && t.property == property)
        };
        if !has(Property::Freezing) {
            let below = self.input(lot, Property::Supercooling, screen, needs)?;
            return Ok(below.map(Freezing::Below));
        }
        // Either one is enough. What the record says about the other is asked for only if neither fits.
        let mut missing = Vec::new();
        let own = self.input(lot, Property::Freezing, screen, &mut missing)?;
        let below = if has(Property::Supercooling) {
            self.input(lot, Property::Supercooling, screen, &mut missing)?
        } else {
            None
        };
        if own.is_none() && below.is_none() {
            needs.append(&mut missing);
        }
        if let (Some(melting), Some(own)) = (melting, &own) {
            let gap = melting.center.checked_sub(own.center)?;
            // Disjoint temperature ranges are a record error. Where they
            // overlap, the joint search checks the physical domain using
            // the shared offsets, including in its reduced-error searches.
            let slack = melting.error.checked_add(own.error)?;
            if gap.checked_add(slack)?.is_negative() {
                return Err(bad(
                    format!("the lot {} would freeze above its melting point", lot.id),
                    "Check the two temperatures and their samples.",
                ));
            }
            if let Some(below) = &below {
                let off = gap.checked_sub(below.center)?;
                let slack = temperature_slack(&[
                    (&melting.widths, 1),
                    (&own.widths, -1),
                    (&below.widths, -1),
                ])?;
                if off > slack || off < slack.checked_neg()? {
                    return Err(bad(
                        format!(
                            "the lot {}: melting minus freezing is {} K, and the supercooling is {} K",
                            lot.id,
                            shown(gap),
                            shown(below.center)
                        ),
                        "Check all three values, their lot and which calibration errors they share.",
                    ));
                }
            }
        }
        Ok(own.map(Freezing::Own).or(below.map(Freezing::Below)))
    }

    /// One input of the table from the one statement that fits the lot. Otherwise it says why none does.
    fn input(
        &self,
        lot: &Lot,
        property: Property,
        screen: Option<&Screen>,
        needs: &mut Vec<Need>,
    ) -> Result<Option<Input>> {
        let mut found = Vec::new();
        let mut why = Vec::new();
        let mut paired: BTreeSet<&str> = BTreeSet::new();
        let mut endpoints_by_sample: BTreeMap<&str, (Vec<&Evidence>, Vec<&Evidence>)> =
            BTreeMap::new();
        for e in self.evidence.iter().filter(|e| e.property == property) {
            if misfit(e, lot, property).is_none() {
                found.push(Input {
                    center: e.value,
                    error: Rational::ZERO,
                    widths: e.widths.clone(),
                    through: vec![e.id.clone()],
                    conditions: assumed(e.status, property, lot, &e.source),
                });
            } else if property.wanted() == MIDPOINT
                && e.lot == lot.id
                && e.preparation == lot.preparation
                && e.pressure == "ambient"
                && matches!(e.endpoint.as_str(), "onset" | "end")
            {
                let entry = endpoints_by_sample.entry(e.sample.as_str()).or_default();
                if e.endpoint == "onset" {
                    entry.0.push(e);
                } else {
                    entry.1.push(e);
                }
            }
        }
        let mut saw_unpaired_onset = false;
        let mut saw_unpaired_end = false;
        // Used only if the record has no midpoint, stated or carried over from elsewhere. Many reports give all three.
        let mut pairs: Vec<Result<Input>> = Vec::new();
        for (sample, (onsets, ends)) in endpoints_by_sample {
            if onsets.is_empty() || ends.is_empty() {
                saw_unpaired_onset |= !onsets.is_empty();
                saw_unpaired_end |= !ends.is_empty();
                continue;
            }
            if onsets.len() > 1 {
                let names: Vec<&str> = onsets.iter().map(|e| e.id.as_str()).collect();
                pairs.push(Err(bad(
                    format!(
                        "the lot {} has more than one {} onset on sample {}: {}",
                        lot.id,
                        property.as_str(),
                        sample,
                        names.join(", ")
                    ),
                    "Keep the one that describes the lot in the foam. This program does not choose.",
                )));
                continue;
            }
            if ends.len() > 1 {
                let names: Vec<&str> = ends.iter().map(|e| e.id.as_str()).collect();
                pairs.push(Err(bad(
                    format!(
                        "the lot {} has more than one {} end on sample {}: {}",
                        lot.id,
                        property.as_str(),
                        sample,
                        names.join(", ")
                    ),
                    "Keep the one that describes the lot in the foam. This program does not choose.",
                )));
                continue;
            }
            let (onset, end) = (onsets[0], ends[0]);
            paired.insert(onset.id.as_str());
            paired.insert(end.id.as_str());
            if let Err(fault) = check_endpoint_order(onset, end) {
                pairs.push(Err(fault));
                continue;
            }
            let two = Rational::integer(2);
            let center = onset.value.checked_add(end.value)?.checked_div(two)?;
            // In midpoint = (onset + end) / 2, each error contributes half its half-width.
            // A shared error present on both onset and end sums back to (s_onset + s_end) / 2
            // under its single shared key in joint::Space, counting once; independent reading
            // errors stay distinct with half-widths d_onset / 2 and d_end / 2.
            let mut widths = Vec::with_capacity(onset.widths.len() + end.widths.len());
            for width in onset.widths.iter().chain(&end.widths) {
                let mut scaled = width.clone();
                scaled.half = scaled.half.map(|h| h.checked_div(two)).transpose()?;
                widths.push(scaled);
            }
            let mut conditions = assumed(onset.status, property, lot, &onset.source);
            for condition in assumed(end.status, property, lot, &end.source) {
                if !conditions.contains(&condition) {
                    conditions.push(condition);
                }
            }
            pairs.push(Ok(Input {
                center,
                error: Rational::ZERO,
                widths,
                through: vec![onset.id.clone(), end.id.clone()],
                conditions,
            }));
        }
        for e in self.evidence.iter().filter(|e| e.property == property) {
            if paired.contains(e.id.as_str()) {
                continue;
            }
            if let Some(reason) = misfit(e, lot, property)
                && e.lot == lot.id
            {
                why.push(reason);
            }
        }
        if pairs.is_empty() && saw_unpaired_onset && saw_unpaired_end {
            why.push(
                "Onset and end are on different samples; supply both from the same sample, or write endpoint = \"midpoint\" halfway between onset and end."
                    .to_owned(),
            );
        }
        for t in &self.transfers {
            if t.lot != lot.id || t.property != property {
                continue;
            }
            if t.endpoint != property.wanted() {
                why.push(format!(
                    "{} leads to {}, and the table uses {}.",
                    t.id,
                    t.endpoint,
                    property.wanted()
                ));
            } else if let Some(input) = self.carried(t, lot, property, screen)? {
                found.push(input);
            } else {
                why.push(format!(
                    "{} starts from a saved screen, and none was given.",
                    t.id
                ));
            }
        }
        if found.is_empty() {
            found = pairs.into_iter().collect::<Result<_>>()?;
        }
        if found.len() > 1 {
            let names: Vec<String> = found
                .iter()
                .map(|input| input.through.join(" from "))
                .collect();
            return Err(bad(
                format!(
                    "the lot {} has more than one {}: {}",
                    lot.id,
                    property.as_str(),
                    names.join(", ")
                ),
                "Keep the one that describes the lot in the foam. This program does not choose.",
            ));
        }
        let mut need = |why: String| {
            needs.push(Need {
                about: lot.id.clone(),
                what: property.as_str().to_owned(),
                why,
                measure: property.measurement().to_owned(),
                unknowable: self.unknowable.get(&(lot.id.clone(), property)).cloned(),
            });
        };
        let Some(mut input) = found.pop() else {
            if property == Property::Melting
                && screen.is_some_and(|s| lot.structure == Some(s.structure))
            {
                why.push("The screen estimates the pure crystal of this compound. Nothing says how far this lot is from it.".to_owned());
            }
            if why.is_empty() {
                why.push("The record has no value for it.".to_owned());
            }
            need(why.join(" "));
            return Ok(None);
        };
        // One value fits, so the others do not matter. Each statement on the way must say how far it may be off.
        let mut why = Vec::new();
        for step in &input.through {
            let mut own = input.widths.iter().filter(|w| w.from == *step).peekable();
            if step == SCREEN {
                continue;
            }
            if own.peek().is_none() {
                why.push(format!("{step} does not say how far it may be off."));
            }
            for width in own {
                match width.bound() {
                    Some(half) => input.error = input.error.checked_add(half)?,
                    None if width.half.is_none() => {
                        why.push(format!("An error of {step} is unknown ({}).", width.source));
                    }
                    None => why.push(format!(
                        "An error of {step} is a {}, which does not say where the value lies.",
                        width.means
                    )),
                }
            }
        }
        if why.is_empty() {
            return Ok(Some(input));
        }
        need(why.join(" "));
        Ok(None)
    }

    /// `None` if it starts from a screen that was not given.
    fn carried(
        &self,
        t: &Transfer,
        lot: &Lot,
        property: Property,
        screen: Option<&Screen>,
    ) -> Result<Option<Input>> {
        let mut conditions = Vec::new();
        let (start, mut widths) = if t.from == SCREEN {
            let Some(screen) = screen else {
                return Ok(None);
            };
            if property != Property::Melting {
                return Err(bad(
                    format!("{}: a screen gives a melting temperature only", t.id),
                    "Start from a measurement of this property.",
                ));
            }
            if lot.structure != Some(screen.structure) {
                return Err(unresolved(
                    format!(
                        "the screen is about {}, and the lot {} is {}",
                        screen.structure,
                        lot.id,
                        lot.structure
                            .map_or_else(|| "of no stated structure".to_owned(), |s| s.to_string())
                    ),
                    "Screen the compound of this lot, or correct the lot's structure.",
                ));
            }
            conditions.push(format!(
                "The melting point of {} rests on a model estimate for the pure compound, {} K. Past estimates of this kind were up to {} K off, and that is not a bound.",
                lot.id, shown(screen.tm_k), shown(screen.worst_past_error_k)
            ));
            if screen.exploratory {
                conditions.push("That estimate is exploratory: the compound is outside the families of the study.".to_owned());
            }
            (celsius(screen.tm_k)?, Vec::new())
        } else {
            let from = self.evidence.iter().find(|e| e.id == t.from);
            // `names_exist` has looked it up.
            let from =
                from.ok_or_else(|| unresolved(format!("no evidence {}", t.from), "Add it."))?;
            if from.property != property {
                return Err(bad(
                    format!(
                        "{} turns {} into {}",
                        t.id,
                        from.property.as_str(),
                        property.as_str()
                    ),
                    "A transfer keeps the property.",
                ));
            }
            conditions.extend(assumed(from.status, property, lot, &from.source));
            (from.value, from.widths.clone())
        };
        widths.extend(t.widths.iter().cloned());
        conditions.push(format!(
            "The {} of {} is carried over from {} ({}: {}).",
            property.as_str(),
            lot.id,
            t.from,
            t.status.as_str(),
            t.source
        ));
        Ok(Some(Input {
            center: start.checked_add(t.shift)?,
            error: Rational::ZERO,
            widths,
            through: vec![t.id.clone(), t.from.clone()],
            conditions,
        }))
    }
}

/// The tables under `key`, in the order of their names.
fn tables<T>(
    root: &Fields<'_>,
    key: &str,
    read: impl Fn(&Fields<'_>) -> Result<T>,
) -> Result<Vec<T>> {
    let entries = match root.map.get(key) {
        None => return Ok(Vec::new()),
        Some(Value::Table(entries)) => entries.iter(),
        Some(other) => {
            return Err(bad(
                format!("{key} is a {}", other.kind()),
                format!("Write [{key}.NAME] as in the example record."),
            ));
        }
    };
    entries
        .map(|(id, entry)| {
            let Value::Table(map) = entry else {
                return Err(bad(
                    format!("{key}.{id} is a {}", entry.kind()),
                    format!("Write [{key}.NAME] as in the example record."),
                ));
            };
            read(&Fields {
                map,
                id,
                at: format!("{key} {id}"),
            })
        })
        .collect()
}

/// Why a value cannot stand for this property of this lot.
fn misfit(e: &Evidence, lot: &Lot, property: Property) -> Option<String> {
    let mut why = String::new();
    if e.lot != lot.id {
        why += " It belongs to another lot.";
    }
    if e.endpoint != property.wanted() {
        let _ = write!(
            why,
            " It is the {} value, and the table uses {}.",
            e.endpoint,
            property.wanted()
        );
        if property.wanted() == MIDPOINT {
            match e.endpoint.as_str() {
                "peak" => {
                    why += " A peak is not the end; supply the end value from the same sample, or write endpoint = \"midpoint\" halfway between onset and end.";
                }
                "onset" => {
                    why += " Supply the matching end value from the same sample, or write endpoint = \"midpoint\" halfway between onset and end.";
                }
                "end" => {
                    why += " Supply the matching onset value from the same sample, or write endpoint = \"midpoint\" halfway between onset and end.";
                }
                _ => {}
            }
        }
    }
    if e.preparation != lot.preparation {
        let _ = write!(
            why,
            " Its sample was prepared differently ({}).",
            e.preparation
        );
    }
    if e.pressure != "ambient" {
        let _ = write!(why, " It was measured at {}.", e.pressure);
    }
    (!why.is_empty()).then(|| format!("{} does not fit.{why}", e.id))
}

fn assumed(status: Status, property: Property, lot: &Lot, source: &str) -> Vec<String> {
    match status {
        Status::Measured => Vec::new(),
        Status::Assumed => vec![format!(
            "The {} of {} is assumed ({source}).",
            property.as_str(),
            lot.id
        )],
    }
}

/// What a formulator needs besides a screen, when there is no record at all.
#[must_use]
pub fn needs_after(screen: &Screen) -> Vec<Need> {
    [Property::Melting, Property::Fusion, Property::Supercooling]
        .into_iter()
        .map(|property| Need {
            about: screen.structure.to_string(),
            what: property.as_str().to_owned(),
            why: match property {
                Property::Melting => "The screen estimates the pure crystal. It says nothing about the melting range of a lot.",
                _ => "The screen says nothing about it.",
            }
            .to_owned(),
            measure: property.measurement().to_owned(),
            unknowable: None,
        })
        .collect()
}
