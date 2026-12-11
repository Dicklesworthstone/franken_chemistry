//! The `SlotSpec` registry, loaded as data at start (§12.2; §8.6; BD-048.03).
//!
//! **Location.** One checked-in file, [`REGISTRY_PATH`] (`crates/fchem-claim/data/slots.toml`), compiled into the
//! crate and parsed by [`SlotRegistry::load_default`] (or once per process by [`SlotRegistry::shared`]). It holds the
//! consumer-law catalogue (`[[law]]`), one `[[slot]]` per `SlotId` and the per-provider `[[admission]]` histories.
//! No `SlotSpec` is written in code (its fields are private and the loader is its only producer).
//!
//! **Consumers.** `SlotSpec.consumer` is a `LawRef`: law id, version and unit semantics, a data identity and never an
//! fs-material Rust type (X3 E-3c; DR-X3-07). Every slot's consumer must equal a catalogue entry, and the slot id's
//! `<consumer-crate>::<law>` must be that law's id; `xtask check-slots` (G-RUNG-09) checks the same file again.
//!
//! **State sensitivity (INV-RUNG-02; §8.6).** `state_sensitive` defaults to `true`. A slot tagged with one of §8.6's
//! quantity classes (WLF T_ref, M_c, sol fraction, aged Tg, latent fraction after partial recharge) cannot be
//! registered state-independent, and a state-independent slot must say why (a formulation-level key is allowed only
//! for state-independent slots, DR-X3-06); both refuse `FCHEM-ID-STATE-REQUIRED`.
//!
//! **Digest.** BLAKE3, domain `org.franken-chemistry.slot-registry.v1`, over the canonical text: laws, slots and
//! admissions each sorted by identity and every list sorted. Load order never changes it.

use super::conversion_table::{ConversionLawId, SlotConversionTable};
use super::data::{self, Table, Value};
use super::semantics::{
    AxisId, Label, SlotId, SlotSemantics, check_law_path, parse_quantity_kind, quantity_kind_name,
    slot_id_refusal,
};
use super::verdict::{AdmissionVerdict, VerdictHistory};
use crate::refs::MonotoneMapRef;
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::Id;
use fs_qty::semantic::QuantityKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// The registry file's schema line.
pub const SCHEMA: &str = "fchem.slots.v1";
/// The checked-in registry, relative to the workspace root.
pub const REGISTRY_PATH: &str = "crates/fchem-claim/data/slots.toml";
/// The checked-in registry's bytes.
pub const REGISTRY_TEXT: &str = include_str!("../../data/slots.toml");
const DIGEST_DOMAIN: &str = "org.franken-chemistry.slot-registry.v1";

text_enum!(
    /// §8.6's state-sensitive quantity classes: a slot tagged with one is state-sensitive, always.
    StateClass {
        WlfTRef => "wlf-t-ref",
        Mc => "m-c",
        SolFraction => "sol-fraction",
        AgedTg => "aged-tg",
        LatentFractionAfterPartialRecharge => "latent-fraction-after-partial-recharge",
    }
);

fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn crate_name(text: &str) -> bool {
    text.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn type_name(text: &str) -> bool {
    text.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// A consuming law (§12.2): law id `<crate>::<law path>`, version and unit semantics. A data identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LawRef {
    law: String,
    version: String,
    unit_semantics: String,
}

impl LawRef {
    /// Refuses a malformed law id, a blank or space-holding version, or blank unit semantics.
    pub fn new(law: &str, version: &str, unit_semantics: &str) -> Result<Self> {
        check_law_path(law).map_err(|e| Refusal::malformed(&format!("law id {law:?}: {e}")))?;
        if blank(version) || version.contains(char::is_whitespace) {
            return Err(Refusal::malformed(&format!(
                "law {law:?}: the version is one non-blank token"
            )));
        }
        if blank(unit_semantics) {
            return Err(Refusal::malformed(&format!(
                "law {law:?}: unit semantics are required"
            )));
        }
        Ok(Self {
            law: law.to_owned(),
            version: version.to_owned(),
            unit_semantics: unit_semantics.to_owned(),
        })
    }

    /// `<crate>::<law path>`.
    pub fn law(&self) -> &str {
        &self.law
    }

    /// The consuming crate.
    pub fn consumer_crate(&self) -> &str {
        self.law.split("::").next().unwrap_or_default()
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn unit_semantics(&self) -> &str {
        &self.unit_semantics
    }
}

/// A consumer-law catalogue entry: the law and where it is defined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LawEntry {
    law: LawRef,
    source: String,
}

impl LawEntry {
    pub fn law(&self) -> &LawRef {
        &self.law
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

/// A cheaper null a slot's providers are compared with (§12.2; §25): R∅, NULL-0/1/2, Null-R, or a cheaper admitted
/// provider by label.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NullRef {
    /// R∅, the family nearest-neighbour data-only comparator.
    REmpty,
    Null0,
    Null1,
    Null2,
    NullR,
    Provider(Label),
}

impl NullRef {
    pub fn as_text(&self) -> String {
        match self {
            Self::REmpty => "R∅".into(),
            Self::Null0 => "NULL-0".into(),
            Self::Null1 => "NULL-1".into(),
            Self::Null2 => "NULL-2".into(),
            Self::NullR => "NULL-R".into(),
            Self::Provider(label) => format!("provider:{}", label.as_str()),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "R∅" => Self::REmpty,
            "NULL-0" => Self::Null0,
            "NULL-1" => Self::Null1,
            "NULL-2" => Self::Null2,
            "NULL-R" => Self::NullR,
            other => Self::Provider(Label::new(other.strip_prefix("provider:")?)?),
        })
    }
}

/// A slot provider (§6.3 `ProviderRef`): the rung crate, the output type it returns for the slot, its method card and
/// version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProviderRef {
    rung: String,
    output: String,
    method_card: Label,
    version: Label,
}

impl ProviderRef {
    /// `rung` is a crate name, `output` a Rust type name; refuses anything else.
    pub fn new(rung: &str, output: &str, method_card: &str, version: &str) -> Result<Self> {
        if !crate_name(rung) {
            return Err(Refusal::malformed(&format!(
                "provider rung {rung:?} is not a crate name"
            )));
        }
        if !type_name(output) {
            return Err(Refusal::malformed(&format!(
                "provider output {output:?} is not a type name"
            )));
        }
        let label = |text: &str, what: &str| {
            Label::new(text).ok_or_else(|| {
                Refusal::malformed(&format!("provider {what} {text:?} is not a label"))
            })
        };
        Ok(Self {
            rung: rung.to_owned(),
            output: output.to_owned(),
            method_card: label(method_card, "method card")?,
            version: label(version, "version")?,
        })
    }

    pub fn rung(&self) -> &str {
        &self.rung
    }

    pub fn output(&self) -> &str {
        &self.output
    }

    /// `<rung>::<Output>`: the output type the G-RUNG-09 lint maps to this slot.
    pub fn output_path(&self) -> String {
        format!("{}::{}", self.rung, self.output)
    }

    pub fn method_card(&self) -> &str {
        self.method_card.as_str()
    }

    pub fn version(&self) -> &str {
        self.version.as_str()
    }
}

/// One provider's admission record for a slot: its verdict history, tombstones included,
/// plus optional declared offered semantics and registered §12.3 conversion id.
#[derive(Clone, Debug, PartialEq)]
pub struct Admission {
    provider: ProviderRef,
    history: VerdictHistory,
    offered_semantics: Option<SlotSemantics>,
    conversion: Option<ConversionLawId>,
}

impl Admission {
    pub fn provider(&self) -> &ProviderRef {
        &self.provider
    }

    pub fn history(&self) -> &VerdictHistory {
        &self.history
    }

    pub fn current(&self) -> &AdmissionVerdict {
        self.history.current()
    }

    pub fn offered_semantics(&self) -> Option<&SlotSemantics> {
        self.offered_semantics.as_ref()
    }

    pub fn conversion(&self) -> Option<ConversionLawId> {
        self.conversion
    }
}

/// A slot's specification (§12.2). Built only by the registry loader.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotSpec {
    slot: SlotId,
    consumer: LawRef,
    kind: QuantityKind,
    semantics: SlotSemantics,
    state_sensitive: bool,
    state_class: Option<StateClass>,
    state_independence: Option<String>,
    mandatory_axes: Vec<AxisId>,
    cheaper_nulls: Vec<NullRef>,
    admissions: Vec<Admission>,
    monotone_maps: Vec<MonotoneMapRef>,
}

impl SlotSpec {
    pub fn slot(&self) -> &SlotId {
        &self.slot
    }

    pub fn consumer(&self) -> &LawRef {
        &self.consumer
    }

    pub fn kind(&self) -> QuantityKind {
        self.kind
    }

    pub fn semantics(&self) -> &SlotSemantics {
        &self.semantics
    }

    /// `true` ⇒ a `SlotClaim` subject must carry a `StateCheckpointRef` (INV-RUNG-02).
    pub fn state_sensitive(&self) -> bool {
        self.state_sensitive
    }

    pub fn state_class(&self) -> Option<StateClass> {
        self.state_class
    }

    /// Why a state-independent slot is state-independent.
    pub fn state_independence(&self) -> Option<&str> {
        self.state_independence.as_deref()
    }

    /// Sorted.
    pub fn mandatory_axes(&self) -> &[AxisId] {
        &self.mandatory_axes
    }

    /// Sorted.
    pub fn cheaper_nulls(&self) -> &[NullRef] {
        &self.cheaper_nulls
    }

    /// Sorted by provider.
    pub fn admissions(&self) -> &[Admission] {
        &self.admissions
    }

    pub fn admission(&self, provider: &ProviderRef) -> Option<&Admission> {
        self.admissions.iter().find(|a| &a.provider == provider)
    }

    /// Sorted.
    pub fn monotone_maps(&self) -> &[MonotoneMapRef] {
        &self.monotone_maps
    }
}

/// The loaded registry.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotRegistry {
    laws: BTreeMap<String, LawEntry>,
    slots: BTreeMap<SlotId, SlotSpec>,
    canonical: String,
    digest: [u8; 32],
}

fn at(table: &str, line: usize, refusal: Refusal) -> Refusal {
    Refusal {
        reason: format!(
            "slot registry [[{table}]] at line {line}: {}",
            refusal.reason
        ),
        ..refusal
    }
}

fn state_required(reason: String) -> Refusal {
    Refusal::new(
        RefusalCode::StateRequired,
        reason,
        "Register the slot state-sensitive (the §8.6 default), so its subject carries a StateCheckpointRef; register \
         a slot state-independent only with the stated reason its value cannot depend on state (DR-X3-06).",
    )
}

/// Reads one table's keys, refusing a missing required key, a wrong type or a key it does not know.
struct Fields<'a> {
    table: &'a Table,
    seen: BTreeSet<&'static str>,
}

impl<'a> Fields<'a> {
    fn new(table: &'a Table) -> Self {
        Self {
            table,
            seen: BTreeSet::new(),
        }
    }

    fn opt(&mut self, key: &'static str) -> Option<&'a Value> {
        self.seen.insert(key);
        self.table.get(key)
    }

    fn string(&mut self, key: &'static str) -> Result<&'a str> {
        match self.opt(key) {
            Some(Value::Str(s)) => Ok(s),
            Some(_) => Err(Refusal::malformed(&format!("{key} must be a string"))),
            None => Err(Refusal::malformed(&format!("missing {key}"))),
        }
    }

    fn opt_string(&mut self, key: &'static str) -> Result<Option<&'a str>> {
        match self.opt(key) {
            Some(Value::Str(s)) => Ok(Some(s)),
            Some(_) => Err(Refusal::malformed(&format!("{key} must be a string"))),
            None => Ok(None),
        }
    }

    fn opt_bool(&mut self, key: &'static str) -> Result<Option<bool>> {
        match self.opt(key) {
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => Err(Refusal::malformed(&format!("{key} must be true or false"))),
            None => Ok(None),
        }
    }

    fn list(&mut self, key: &'static str) -> Result<&'a [String]> {
        match self.opt(key) {
            Some(Value::List(items)) => Ok(items),
            Some(_) => Err(Refusal::malformed(&format!(
                "{key} must be an array of strings"
            ))),
            None => Err(Refusal::malformed(&format!(
                "missing {key} (write [] for none)"
            ))),
        }
    }

    fn finish(self) -> Result<()> {
        match self
            .table
            .entries
            .iter()
            .find(|(k, _)| !self.seen.contains(k.as_str()))
        {
            Some((k, _)) => Err(Refusal::malformed(&format!("unknown key {k:?}"))),
            None => Ok(()),
        }
    }
}

/// Parse each item, refuse a repeat, and return them sorted.
fn sorted_unique<T: Ord>(
    items: &[String],
    what: &str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<Vec<T>> {
    let mut out = BTreeSet::new();
    for item in items {
        let value =
            parse(item).ok_or_else(|| Refusal::malformed(&format!("{item:?} is not a {what}")))?;
        if !out.insert(value) {
            return Err(Refusal::malformed(&format!("{what} {item:?} is repeated")));
        }
    }
    Ok(out.into_iter().collect())
}

fn law_entry(table: &Table) -> Result<LawEntry> {
    let mut f = Fields::new(table);
    let law = LawRef::new(
        f.string("id")?,
        f.string("version")?,
        f.string("unit_semantics")?,
    )?;
    let source = f.string("source")?.to_owned();
    f.finish()?;
    if blank(&source) {
        return Err(Refusal::malformed("a catalogue law names its source"));
    }
    Ok(LawEntry { law, source })
}

fn slot_spec(table: &Table, laws: &BTreeMap<String, LawEntry>) -> Result<SlotSpec> {
    let mut f = Fields::new(table);
    let text = f.string("slot")?;
    let slot = SlotId::parse(text).map_err(|e| slot_id_refusal(text, e))?;
    let consumer = LawRef::new(
        f.string("consumer")?,
        f.string("consumer_version")?,
        f.string("consumer_unit_semantics")?,
    )?;
    if laws.get(consumer.law()).map(LawEntry::law) != Some(&consumer) {
        return Err(Refusal::malformed(&format!(
            "consumer {:?} (version {:?}, unit semantics {:?}) does not resolve to a catalogue [[law]]",
            consumer.law(),
            consumer.version(),
            consumer.unit_semantics()
        )));
    }
    if slot.law() != consumer.law() {
        return Err(Refusal::malformed(&format!(
            "slot {slot} names law {:?}, but its consumer is {:?}",
            slot.law(),
            consumer.law()
        )));
    }
    let kind_text = f.string("kind")?;
    let kind = parse_quantity_kind(kind_text).ok_or_else(|| {
        Refusal::malformed(&format!("{kind_text:?} is not an fs-qty quantity kind"))
    })?;
    let semantics = SlotSemantics::parse_text(f.string("semantics")?)?;
    let declared = f.opt_bool("state_sensitive")?;
    let state_class =
        match f.opt_string("state_class")? {
            None => None,
            Some(text) => Some(StateClass::parse(text).ok_or_else(|| {
                Refusal::malformed(&format!("{text:?} is not a §8.6 state class"))
            })?),
        };
    let state_independence = f.opt_string("state_independence")?.map(str::to_owned);
    let state_sensitive = declared.unwrap_or(true);
    if !state_sensitive {
        if let Some(class) = state_class {
            return Err(state_required(format!(
                "slot {slot} is a §8.6 {} quantity, which is state-sensitive; it cannot be registered \
                 state_sensitive = false",
                class.as_str()
            )));
        }
        if state_independence.as_deref().is_none_or(blank) {
            return Err(state_required(format!(
                "slot {slot} is registered state-independent without a state_independence reason"
            )));
        }
    } else if state_independence.is_some() {
        return Err(Refusal::malformed(&format!(
            "slot {slot} is state-sensitive but carries a state_independence reason"
        )));
    }
    let mandatory_axes = sorted_unique(f.list("mandatory_axes")?, "axis id", AxisId::new)?;
    let cheaper_nulls = sorted_unique(f.list("cheaper_nulls")?, "cheaper null", NullRef::parse)?;
    let monotone_maps = sorted_unique(f.list("monotone_maps")?, "monotone map id", |t| {
        Id::from_display(t).ok().map(MonotoneMapRef::from_id)
    })?;
    f.finish()?;
    Ok(SlotSpec {
        slot,
        consumer,
        kind,
        semantics,
        state_sensitive,
        state_class,
        state_independence,
        mandatory_axes,
        cheaper_nulls,
        admissions: Vec::new(),
        monotone_maps,
    })
}

fn admission(table: &Table) -> Result<(SlotId, Admission)> {
    let mut f = Fields::new(table);
    let text = f.string("slot")?;
    let slot = SlotId::parse(text).map_err(|e| slot_id_refusal(text, e))?;
    let provider = ProviderRef::new(
        f.string("rung")?,
        f.string("output")?,
        f.string("method_card")?,
        f.string("version")?,
    )?;
    let verdicts = f
        .list("verdicts")?
        .iter()
        .map(|v| AdmissionVerdict::parse(v))
        .collect::<Result<Vec<_>>>()?;
    let offered_semantics = match f.opt_string("offered_semantics")? {
        Some(raw) => Some(SlotSemantics::parse_text(raw)?),
        None => None,
    };
    let conversion = match f.opt_string("conversion")? {
        Some(raw) => Some(ConversionLawId::parse(raw).ok_or_else(|| {
            Refusal::new(
                RefusalCode::SlotSemantics,
                format!("admission for {slot} names unregistered §12.3 conversion id {raw:?}"),
                "Use a registered conversion id declared in crates/fchem-claim/data/slot_conversions.toml.",
            )
        })?),
        None => None,
    };
    f.finish()?;
    if offered_semantics.is_none() && conversion.is_some() {
        return Err(Refusal::malformed(
            "admission declares `conversion` without `offered_semantics`",
        ));
    }
    let history = VerdictHistory::from_entries(verdicts)
        .ok_or_else(|| Refusal::malformed("an admission holds at least one verdict"))?;
    Ok((
        slot,
        Admission {
            provider,
            history,
            offered_semantics,
            conversion,
        },
    ))
}

impl SlotRegistry {
    /// The checked-in registry ([`REGISTRY_PATH`]).
    pub fn load_default() -> Result<Self> {
        Self::load_str(REGISTRY_TEXT)
    }

    /// The checked-in registry, loaded once per process at first use.
    pub fn shared() -> Result<&'static SlotRegistry> {
        static SHARED: OnceLock<Result<SlotRegistry>> = OnceLock::new();
        SHARED
            .get_or_init(SlotRegistry::load_default)
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Load a registry file's text. Refuses (codec code) malformed text, an unknown key or table, a duplicate law,
    /// `SlotId` or provider, an unresolved consumer, or an admission for an unknown slot; `FCHEM-ID-STATE-REQUIRED`
    /// for a §8.6 state class registered state-independent or an unexplained state-independent slot;
    /// `FCHEM-RUNG-SLOT-SEMANTICS` for a semantics §12.2 forbids; `FCHEM-CLM-NO-ADMISSION` for an `admitted` verdict.
    pub fn load_str(text: &str) -> Result<Self> {
        let doc = data::parse(text)?;
        let mut top = Fields::new(&doc.top);
        let schema = top.string("schema")?;
        top.finish()?;
        if schema != SCHEMA {
            return Err(Refusal::malformed(&format!(
                "schema {schema:?} is not {SCHEMA:?}"
            )));
        }
        let mut laws = BTreeMap::new();
        for (name, table) in doc.arrays.iter().filter(|(n, _)| n == "law") {
            let entry = law_entry(table).map_err(|r| at(name, table.line, r))?;
            let id = entry.law.law.clone();
            if laws.insert(id.clone(), entry).is_some() {
                return Err(at(
                    name,
                    table.line,
                    Refusal::malformed(&format!("duplicate law {id:?}")),
                ));
            }
        }
        let mut slots: BTreeMap<SlotId, SlotSpec> = BTreeMap::new();
        for (name, table) in doc.arrays.iter().filter(|(n, _)| n == "slot") {
            let spec = slot_spec(table, &laws).map_err(|r| at(name, table.line, r))?;
            if slots.contains_key(&spec.slot) {
                return Err(at(
                    name,
                    table.line,
                    Refusal::malformed(&format!(
                        "duplicate SlotId {}: one SlotSpec per slot",
                        spec.slot
                    )),
                ));
            }
            slots.insert(spec.slot.clone(), spec);
        }
        for (name, table) in doc.arrays.iter().filter(|(n, _)| n == "admission") {
            let (slot, entry) = admission(table).map_err(|r| at(name, table.line, r))?;
            let spec = slots.get_mut(&slot).ok_or_else(|| {
                at(
                    name,
                    table.line,
                    Refusal::malformed(&format!("admission for unknown slot {slot}")),
                )
            })?;
            if spec.admission(&entry.provider).is_some() {
                return Err(at(
                    name,
                    table.line,
                    Refusal::malformed(&format!(
                        "duplicate provider {} for slot {slot}",
                        entry.provider.output_path()
                    )),
                ));
            }
            if let Some(offered) = &entry.offered_semantics {
                if offered == &spec.semantics {
                    if entry.conversion.is_some() {
                        return Err(at(
                            name,
                            table.line,
                            Refusal::new(
                                RefusalCode::SlotSemantics,
                                format!(
                                    "admission for {slot} declares a conversion when offered_semantics already equals slot semantics"
                                ),
                                "Omit `conversion` when offered_semantics matches the target slot semantics.",
                            ),
                        ));
                    }
                } else {
                    let conv_id = entry.conversion.ok_or_else(|| {
                        at(
                            name,
                            table.line,
                            Refusal::new(
                                RefusalCode::SlotSemantics,
                                format!(
                                    "admission for {slot} offers `{}` for target `{}` with no registered §12.3 conversion",
                                    offered.to_text(),
                                    spec.semantics.to_text()
                                ),
                                "Declare a registered conversion row from slot_conversions.toml or match the slot semantics.",
                            ),
                        )
                    })?;
                    let conv_table = SlotConversionTable::shared()
                        .map_err(|r| at(name, table.line, r.clone()))?;
                    let matches = conv_table
                        .get(conv_id)
                        .is_some_and(|law| law.matches_pair(offered, &spec.semantics));
                    if !matches {
                        return Err(at(
                            name,
                            table.line,
                            Refusal::new(
                                RefusalCode::SlotSemantics,
                                format!(
                                    "registered conversion `{conv_id}` does not cover `{}` -> `{}` for slot {slot}",
                                    offered.to_text(),
                                    spec.semantics.to_text()
                                ),
                                "Select a registered §12.3 conversion row matching the offered and target SlotSemantics.",
                            ),
                        ));
                    }
                }
            }
            spec.admissions.push(entry);
            spec.admissions.sort_by(|a, b| a.provider.cmp(&b.provider));
        }
        if let Some((name, table)) = doc
            .arrays
            .iter()
            .find(|(n, _)| !matches!(n.as_str(), "law" | "slot" | "admission"))
        {
            return Err(at(
                name,
                table.line,
                Refusal::malformed("unknown table (law, slot and admission only)"),
            ));
        }
        let canonical = emit(&laws, &slots);
        let digest = *fs_blake3::hash_domain(DIGEST_DOMAIN, canonical.as_bytes()).as_bytes();
        Ok(Self {
            laws,
            slots,
            canonical,
            digest,
        })
    }

    pub fn get(&self, slot: &SlotId) -> Option<&SlotSpec> {
        self.slots.get(slot)
    }

    /// Every slot, sorted by `SlotId`.
    pub fn slots(&self) -> impl Iterator<Item = &SlotSpec> {
        self.slots.values()
    }

    /// The consumer-law catalogue, sorted by law id.
    pub fn laws(&self) -> impl Iterator<Item = &LawEntry> {
        self.laws.values()
    }

    /// The canonical text: re-loading it gives an equal registry, and emitting that again gives the same bytes.
    pub fn to_text(&self) -> &str {
        &self.canonical
    }

    /// BLAKE3 over the canonical text (domain `org.franken-chemistry.slot-registry.v1`).
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }

    /// `b3:<hex64>`.
    pub fn digest_b3(&self) -> String {
        format!("b3:{}", fs_blake3::ContentHash(self.digest).to_hex())
    }

    /// Every way this registry loses an earlier registry's admission record: a removed admission, or a history that
    /// no longer extends the earlier one (a deleted, reordered or rewritten verdict, tombstones named). Empty when
    /// every earlier history survives as a prefix (§54.0 rule 7).
    pub fn supersedes(&self, earlier: &SlotRegistry) -> Vec<String> {
        let mut problems = Vec::new();
        for old in earlier.slots() {
            for record in old.admissions() {
                let provider = record.provider.output_path();
                match self
                    .get(&old.slot)
                    .and_then(|s| s.admission(&record.provider))
                {
                    None => problems.push(format!(
                        "{}: the admission record of {provider} was removed",
                        old.slot
                    )),
                    Some(new) if !new.history.extends(&record.history) => {
                        let lost: Vec<String> = new
                            .history
                            .missing_tombstones(&record.history)
                            .iter()
                            .map(|(i, v)| format!("{} at {i}", v.as_str()))
                            .collect();
                        problems.push(format!(
                            "{}: the history of {provider} no longer extends the earlier one; lost tombstones {lost:?}",
                            old.slot
                        ));
                    }
                    Some(_) => {}
                }
            }
        }
        problems
    }
}

fn emit(laws: &BTreeMap<String, LawEntry>, slots: &BTreeMap<SlotId, SlotSpec>) -> String {
    use data::{quote, quote_list};
    let mut out = format!("schema = {}\n", quote(SCHEMA));
    for entry in laws.values() {
        out.push_str(&format!(
            "\n[[law]]\nid = {}\nversion = {}\nunit_semantics = {}\nsource = {}\n",
            quote(&entry.law.law),
            quote(&entry.law.version),
            quote(&entry.law.unit_semantics),
            quote(&entry.source)
        ));
    }
    for spec in slots.values() {
        out.push_str(&format!(
            "\n[[slot]]\nslot = {}\nconsumer = {}\nconsumer_version = {}\nconsumer_unit_semantics = {}\nkind = {}\n\
             semantics = {}\nstate_sensitive = {}\n",
            quote(spec.slot.as_str()),
            quote(&spec.consumer.law),
            quote(&spec.consumer.version),
            quote(&spec.consumer.unit_semantics),
            quote(quantity_kind_name(spec.kind)),
            quote(&spec.semantics.to_text()),
            spec.state_sensitive
        ));
        if let Some(class) = spec.state_class {
            out.push_str(&format!("state_class = {}\n", quote(class.as_str())));
        }
        if let Some(reason) = &spec.state_independence {
            out.push_str(&format!("state_independence = {}\n", quote(reason)));
        }
        let nulls: Vec<String> = spec.cheaper_nulls.iter().map(NullRef::as_text).collect();
        let maps: Vec<String> = spec.monotone_maps.iter().map(|m| m.display()).collect();
        out.push_str(&format!(
            "mandatory_axes = {}\ncheaper_nulls = {}\nmonotone_maps = {}\n",
            quote_list(spec.mandatory_axes.iter().map(AxisId::as_str)),
            quote_list(nulls.iter().map(String::as_str)),
            quote_list(maps.iter().map(String::as_str))
        ));
    }
    for spec in slots.values() {
        for record in &spec.admissions {
            let p = &record.provider;
            out.push_str(&format!(
                "\n[[admission]]\nslot = {}\nrung = {}\noutput = {}\nmethod_card = {}\nversion = {}\nverdicts = {}\n",
                quote(spec.slot.as_str()),
                quote(&p.rung),
                quote(&p.output),
                quote(p.method_card.as_str()),
                quote(p.version.as_str()),
                quote_list(record.history.entries().iter().map(AdmissionVerdict::as_str))
            ));
            if let Some(offered) = &record.offered_semantics {
                out.push_str(&format!("offered_semantics = {}\n", quote(&offered.to_text())));
            }
            if let Some(conv) = record.conversion {
                out.push_str(&format!("conversion = {}\n", quote(conv.as_str())));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAW: &str = "fs-material::visco::TemperatureShift";
    const PIN: &str = "frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16";
    const UNITS: &str = "K";

    fn law_block() -> String {
        format!(
            "[[law]]\nid = \"{LAW}\"\nversion = \"{PIN}\"\nunit_semantics = \"{UNITS}\"\nsource = \"test\"\n"
        )
    }

    /// One `[[slot]]` for parameter `p` with `state` lines (or none) and the consumer `consumer`.
    fn slot_block(p: &str, consumer: &str, state: &str) -> String {
        format!(
            "[[slot]]\nslot = \"{LAW}::{p}\"\nconsumer = \"{consumer}\"\nconsumer_version = \"{PIN}\"\n\
             consumer_unit_semantics = \"{UNITS}\"\nkind = \"absolute-temperature\"\nsemantics = \"scalar\"\n{state}\
             mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n"
        )
    }

    fn registry(blocks: &[String]) -> Result<SlotRegistry> {
        SlotRegistry::load_str(&format!("schema = \"{SCHEMA}\"\n\n{}", blocks.join("\n")))
    }

    fn admission(output: &str, verdicts: &str) -> String {
        format!(
            "[[admission]]\nslot = \"{LAW}::p\"\nrung = \"fchem-rung-x\"\noutput = \"{output}\"\n\
             method_card = \"mc\"\nversion = \"1\"\nverdicts = {verdicts}\n"
        )
    }

    /// Honest: the checked-in registry loads with its two slots, the shift reference temperature state-sensitive
    /// (§8.6 WLF T_ref) and the PCM mass fraction state-independent with its stated reason; every consumer resolves
    /// to a catalogue law; the canonical text reloads to an equal registry with the same digest. Green does NOT prove
    /// the catalogue matches the FrankenSim source (it is declared data; OPEN in the BD-048 report).
    #[test]
    fn default_registry_loads_resolves_and_round_trips() {
        let registry = SlotRegistry::load_default().expect("checked-in registry");
        assert_eq!(registry.slots().count(), 2);
        assert_eq!(registry.laws().count(), 2);
        let wlf = registry
            .get(
                &SlotId::parse("fs-material::visco::TemperatureShift::reference_temperature")
                    .unwrap(),
            )
            .expect("WLF T_ref slot");
        assert!(wlf.state_sensitive());
        assert_eq!(wlf.state_class(), Some(StateClass::WlfTRef));
        assert_eq!(wlf.kind(), QuantityKind::AbsoluteTemperature);
        assert_eq!(wlf.mandatory_axes().len(), 3);
        let pcm = registry
            .get(&SlotId::parse("fs-material::phase::PcmComposite::pcm_mass_fraction").unwrap())
            .expect("PCM slot");
        assert!(!pcm.state_sensitive());
        assert!(pcm.state_independence().is_some_and(|r| r.contains("C083")));
        for spec in registry.slots() {
            let entry = registry
                .laws()
                .find(|l| l.law() == spec.consumer())
                .expect("resolves");
            assert_eq!(entry.law().law(), spec.slot().law());
            assert!(spec.admissions().is_empty(), "no rung exists at M0");
        }
        let again = SlotRegistry::load_str(registry.to_text()).expect("canonical reload");
        assert_eq!(again, registry);
        assert_eq!(again.to_text(), registry.to_text());
        assert_eq!(again.digest(), registry.digest());
        assert!(registry.digest_b3().starts_with("b3:") && registry.digest_b3().len() == 67);
        assert_eq!(SlotRegistry::shared().expect("shared"), &registry);
        assert_eq!(REGISTRY_PATH, "crates/fchem-claim/data/slots.toml");
    }

    /// Honest: each §8.6 class defaults to state-sensitive. Planted: each registered `state_sensitive = false`
    /// refuses `FCHEM-ID-STATE-REQUIRED`, as does an unexplained state-independent slot; a state-sensitive slot with
    /// an independence reason is malformed.
    #[test]
    fn section_8_6_classes_default_state_sensitive_and_refuse_false() {
        for class in StateClass::ALL {
            let state = format!("state_class = \"{}\"\n", class.as_str());
            let loaded = registry(&[law_block(), slot_block("p", LAW, &state)]).expect("default");
            assert!(
                loaded.slots().all(SlotSpec::state_sensitive),
                "{}",
                class.as_str()
            );
            let planted = format!(
                "state_sensitive = false\nstate_class = \"{}\"\nstate_independence = \"claimed\"\n",
                class.as_str()
            );
            let refused = registry(&[law_block(), slot_block("p", LAW, &planted)]).unwrap_err();
            assert_eq!(
                refused.code,
                RefusalCode::StateRequired,
                "{}",
                class.as_str()
            );
        }
        let unexplained = registry(&[
            law_block(),
            slot_block("p", LAW, "state_sensitive = false\n"),
        ]);
        assert_eq!(unexplained.unwrap_err().code, RefusalCode::StateRequired);
        let contradictory = registry(&[
            law_block(),
            slot_block("p", LAW, "state_independence = \"because\"\n"),
        ]);
        assert_eq!(
            contradictory.unwrap_err().code.as_str(),
            "FCHEM-ID-COMPOSITION-UNCLOSED"
        );
        let unclassed = registry(&[law_block(), slot_block("p", LAW, "")]).expect("no class");
        assert!(
            unclassed.slots().all(SlotSpec::state_sensitive),
            "the default is true"
        );
    }

    /// Planted: a duplicate `SlotId`, an unresolved consumer, a consumer version that differs from the catalogue, a
    /// slot whose law is not its consumer, an unknown key or table, a wrong schema, an admission for an unknown slot,
    /// a duplicate provider, a forbidden semantics and an `admitted` verdict all refuse, each with its code.
    #[test]
    fn malformed_registries_refuse_with_their_codes() {
        let malformed = "FCHEM-ID-COMPOSITION-UNCLOSED";
        let honest = [law_block(), slot_block("p", LAW, "")];
        registry(&honest).expect("honest");
        let cases: Vec<(Vec<String>, &str, &str)> = vec![
            (vec![law_block(), slot_block("p", LAW, ""), slot_block("p", LAW, "")], malformed, "duplicate SlotId"),
            (vec![slot_block("p", LAW, "")], malformed, "does not resolve"),
            (
                vec![law_block(), slot_block("p", LAW, "").replace(PIN, "frankensim@main")],
                malformed,
                "does not resolve",
            ),
            (
                vec![
                    law_block(),
                    law_block().replace(LAW, "fs-material::visco::Other"),
                    slot_block("p", "fs-material::visco::Other", ""),
                ],
                malformed,
                "names law",
            ),
            (vec![law_block(), slot_block("p", LAW, "colour = \"Verified\"\n")], malformed, "unknown key"),
            (vec![law_block(), "[[rung]]\nid = \"x\"\n".into()], malformed, "unknown table"),
            (vec![law_block(), admission("Out", "[\"pending\"]")], malformed, "unknown slot"),
            (
                vec![
                    law_block(),
                    slot_block("p", LAW, ""),
                    admission("Out", "[\"pending\"]"),
                    admission("Out", "[\"measured-miss\"]"),
                ],
                malformed,
                "duplicate provider",
            ),
            (
                vec![
                    law_block(),
                    slot_block("p", LAW, "").replace(
                        "semantics = \"scalar\"",
                        "semantics = \"diffusion(kind=fick-mutual,frame=volume,basis=mass-fraction,dependence=T)\"",
                    ),
                ],
                "FCHEM-RUNG-SLOT-SEMANTICS",
                "D(T, c, state)",
            ),
            (
                vec![law_block(), slot_block("p", LAW, ""), admission("Out", "[\"admitted\"]")],
                "FCHEM-CLM-NO-ADMISSION",
                "BD-450",
            ),
        ];
        for (blocks, code, reason) in cases {
            let refused = registry(&blocks).expect_err(reason);
            assert_eq!(refused.code.as_str(), code, "{reason}: {}", refused.reason);
            assert!(
                refused.reason.contains(reason),
                "{reason}: {}",
                refused.reason
            );
        }
        let wrong_schema = SlotRegistry::load_str("schema = \"fchem.slots.v0\"\n").unwrap_err();
        assert_eq!(wrong_schema.code.as_str(), malformed);
    }

    /// Honest: a later registry whose admission history extends the earlier one supersedes it. Planted: a history
    /// that dropped its `measured-miss` tombstone, and a removed admission record, are each named.
    #[test]
    fn supersession_keeps_every_earlier_history_and_tombstone() {
        let base = [law_block(), slot_block("p", LAW, "")];
        let with = |verdicts: &str| {
            let mut blocks = base.to_vec();
            blocks.push(admission("Out", verdicts));
            registry(&blocks).expect("registry")
        };
        let earlier = with("[\"pending\", \"measured-miss\"]");
        assert!(
            with("[\"pending\", \"measured-miss\", \"seed-prior-only\"]")
                .supersedes(&earlier)
                .is_empty()
        );
        let lossy = with("[\"pending\", \"seed-prior-only\"]").supersedes(&earlier);
        assert_eq!(lossy.len(), 1);
        assert!(lossy[0].contains("measured-miss at 1"), "{}", lossy[0]);
        let removed = registry(&base).expect("registry").supersedes(&earlier);
        assert!(
            removed.len() == 1 && removed[0].contains("removed"),
            "{removed:?}"
        );
    }

    /// BD-350.01: A `SlotSpec` without `semantics` fails to load, while a registry entry for each of the four
    /// §12.2 variants (`Mechanical`, `Diffusion`, `Source`, `Scalar`) loads with all of its fields intact.
    #[test]
    fn bd_350_01_mandatory_semantics_and_all_four_variants_load() {
        let missing_semantics = slot_block("p", LAW, "").replace("semantics = \"scalar\"\n", "");
        let refused = registry(&[law_block(), missing_semantics]).expect_err("missing semantics");
        assert!(
            refused.reason.contains("missing semantics"),
            "expected missing semantics refusal, got: {}",
            refused.reason
        );

        let inv_id = crate::refs::MobileSpeciesInventoryRef::from_full_bytes([7; 32]).display();
        let mech = "mechanical(measure=shear,mode=shear,volume_basis=reference,prestate=prestate(predeformation=F0,prestress=S0,constraint=undrained),limit=plateau(omega=0.1..10,temperature_k=296),contribution=permanent)";
        let diff = "diffusion(kind=fick-mutual,frame=volume,basis=volume-fraction,dependence=T|c|state)";
        let src = format!("source(inventory={inv_id},sol_total=0.01..0.05)");
        let blocks = vec![
            law_block(),
            slot_block("mech_slot", LAW, "")
                .replace("kind = \"absolute-temperature\"", "kind = \"stress\"")
                .replace("semantics = \"scalar\"", &format!("semantics = \"{mech}\"")),
            slot_block("diff_slot", LAW, "")
                .replace("semantics = \"scalar\"", &format!("semantics = \"{diff}\"")),
            slot_block("src_slot", LAW, "")
                .replace(
                    "kind = \"absolute-temperature\"",
                    "kind = \"composition-mass-fraction\"",
                )
                .replace("semantics = \"scalar\"", &format!("semantics = \"{src}\"")),
            slot_block("scalar_slot", LAW, ""),
        ];
        let loaded = registry(&blocks).expect("all four §12.2 SlotSemantics variants load");
        assert_eq!(loaded.slots().count(), 4);
        assert_eq!(
            loaded
                .get(&SlotId::parse(&format!("{LAW}::mech_slot")).unwrap())
                .unwrap()
                .semantics()
                .variant(),
            "mechanical"
        );
        assert_eq!(
            loaded
                .get(&SlotId::parse(&format!("{LAW}::diff_slot")).unwrap())
                .unwrap()
                .semantics()
                .variant(),
            "diffusion"
        );
        assert_eq!(
            loaded
                .get(&SlotId::parse(&format!("{LAW}::src_slot")).unwrap())
                .unwrap()
                .semantics()
                .variant(),
            "source"
        );
        assert_eq!(
            loaded
                .get(&SlotId::parse(&format!("{LAW}::scalar_slot")).unwrap())
                .unwrap()
                .semantics()
                .variant(),
            "scalar"
        );
    }
}
