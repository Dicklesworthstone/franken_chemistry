//! A journey's ingredient cards and their resolution (BD-067.02, BD-067.03; §32.4, §32.5, §38.8 stage 2).
//!
//! `ingredients.toml` lists every card with its role, licence tier and uncertainty status, and `[[profile]]` blocks
//! name the cards each profile runs. A card is either a **synthetic fixture** (`card = "<path>"`, a
//! `fchem.journey-card.v1` file in the journey directory, covered by the journey's `spec_hash` and never written into
//! `data/chemdb`; BD-067.02's default) or a **corpus pack** (`pack_id = "<id>"`, resolved under the `data/chemdb` seal
//! through `fchem_packs::seal`). A corpus card that does not resolve is an error the identity stage reports as
//! `Failed`, or as a typed refusal when the card's `rights_source` shows the pack may not be obtained or computed
//! with ([`super::identity`]); there is no fallback card. Nothing here names a journey or a flagship (INV-WEDGE-01): ids and paths are
//! data.
//!
//! Green does NOT prove: that a synthetic card's values describe any real material (they are kernel-test values,
//! §38.8), or that a corpus pack's values are right: the pack must hold every property the card lists and exactly its
//! number of `unstated` rows (BD-027.12), but the values are not read, and a corpus card declared `stated` is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fchem_formulation::Rational;
use fchem_packs::Rule;
use fchem_packs::licence::{Placement, parse_tier, placement};
use fchem_packs::seal::{Partition, SealedCorpus, SealedPack};

use crate::gauntlet::toml::{self, Document, TableBlock, Value as T};

/// A card row's uncertainty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Uncertainty {
    /// A stated relative half-width.
    Stated(Rational),
    /// No uncertainty stated (fs-matdb maps this to the no-claim certificate).
    Unstated,
}

/// One card row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The property (`latent_heat`, `density`, …).
    pub property: String,
    /// The exact value, when the card states it (a corpus card's rows are not read at M0).
    pub value: Option<Rational>,
    /// The unit text.
    pub unit: String,
    /// Its uncertainty.
    pub uncertainty: Uncertainty,
}

/// Where a card lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A synthetic fixture file in the journey directory.
    Fixture(String),
    /// A pack in the sealed corpus.
    Corpus(String),
}

/// One ingredient card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The ingredient id.
    pub id: String,
    /// The recipe role (`pcm_capsule`, `matrix`).
    pub role: String,
    /// The recipe slot it fills.
    pub slot: String,
    /// The §33.2 licence tier display name.
    pub licence_tier: String,
    /// `stated` or `unstated`, as declared.
    pub uncertainty_status: String,
    /// Whether the card is synthetic (a kernel test, never a measurement).
    pub synthetic: bool,
    /// Where it lives.
    pub source: Source,
    /// The estimator a stated row's spread comes from.
    pub estimator: Option<String>,
    /// The validity window `[lo, hi]` in °C a latent row applies over.
    pub window_c: Option<(Rational, Rational)>,
    /// Its rows.
    pub rows: Vec<Row>,
    /// For a corpus card, the compiled properties its pack must hold.
    pub compiled_keys: Vec<String>,
    /// For a corpus card, the source register id whose rights record governs obtaining its pack.
    pub rights_source: Option<String>,
}

impl Card {
    /// `stated` when every row states its uncertainty, `unstated` when none does, else `mixed`.
    #[must_use]
    pub fn derived_status(&self) -> &'static str {
        let stated = self
            .rows
            .iter()
            .filter(|r| matches!(r.uncertainty, Uncertainty::Stated(_)))
            .count();
        match stated {
            0 => "unstated",
            n if n == self.rows.len() => "stated",
            _ => "mixed",
        }
    }

    /// Fixture rows are keyed by property. Check the units before values are
    /// compared with a recipe or included in a numerical claim.
    pub(super) fn check_rows(&self) -> Result<(), String> {
        let at = format!("slot `{}` card `{}`", self.slot, self.id);
        if self.window_c.is_some_and(|(lo, hi)| lo > hi) {
            return Err(format!("{at}: inverted window_c"));
        }
        let mut seen = BTreeSet::new();
        for row in &self.rows {
            let property = row.property.as_str();
            if property.is_empty() || property.trim() != property || !seen.insert(property) {
                return Err(format!(
                    "{at}: empty, padded or duplicate property `{property}`"
                ));
            }
            if matches!(row.uncertainty, Uncertainty::Stated(h) if h < Rational::ZERO) {
                return Err(format!("{at}: {property} has negative rel_half_width"));
            }
            // Unread corpus rows carry no value or unit and yield no claim.
            if matches!(self.source, Source::Corpus(_))
                && row.value.is_none()
                && row.uncertainty == Uncertainty::Unstated
            {
                continue;
            }
            let expected: &[&str] = match property {
                "oh_number" | "acid_number" => &["mg KOH/g"],
                "nco_content" => &["%", "mass %"],
                "equivalent_weight" => &["g/eq"],
                "latent_heat" => &["J/kg", "kJ/kg"],
                "specific_heat_capacity" => &["J/(kg*K)", "kJ/(kg*K)"],
                "thermal_conductivity" => &["W/(m*K)"],
                "density" => &["kg/m3"],
                _ => continue,
            };
            if !expected.contains(&row.unit.as_str()) {
                return Err(format!(
                    "{at}: {property} unit `{}` must be {}",
                    row.unit,
                    expected.join(" or ")
                ));
            }
        }
        Ok(())
    }

    /// The row for `property`.
    #[must_use]
    pub fn row(&self, property: &str) -> Option<&Row> {
        self.rows.iter().find(|r| r.property == property)
    }
}

/// A card resolved under a seal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// The card.
    pub card: Card,
    /// `b3:<hex64>` of the fixture file, or of the sealed pack's content.
    pub digest: String,
    /// What it resolved under: `spec_hash` (a journey fixture) or `data/chemdb seal`.
    pub under: &'static str,
    /// The BLAKE3 of each document all its values come from: the fixture file, or the documents every provenance
    /// chain of the sealed pack passes through. The identity stage holds these to the document the recipe cites.
    pub documents: Vec<[u8; 32]>,
}

/// The `[[profile]]` blocks of a file: profile name → its entries.
fn profiles(doc: &Document, file: &str) -> Result<BTreeMap<String, Vec<(String, T)>>, String> {
    let mut out = BTreeMap::new();
    for block in blocks(doc, "profile") {
        let name = string(&block.entries, "name", file)?;
        if out.insert(name.clone(), block.entries.clone()).is_some() {
            return Err(format!("{file}: profile `{name}` is declared twice"));
        }
    }
    Ok(out)
}

fn blocks<'a>(doc: &'a Document, name: &'a str) -> impl Iterator<Item = &'a TableBlock> {
    doc.tables
        .iter()
        .filter(move |b| b.array && b.path.len() == 1 && b.path[0] == name)
}

fn get<'a>(entries: &'a [(String, T)], key: &str) -> Option<&'a T> {
    entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn string(entries: &[(String, T)], key: &str, file: &str) -> Result<String, String> {
    match get(entries, key) {
        Some(T::Str(s)) => Ok(s.clone()),
        Some(_) => Err(format!("{file}: `{key}` is not a string")),
        None => Err(format!("{file}: `{key}` is missing")),
    }
}

fn opt_string(entries: &[(String, T)], key: &str, file: &str) -> Result<Option<String>, String> {
    match get(entries, key) {
        None => Ok(None),
        Some(T::Str(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("{file}: `{key}` is not a string")),
    }
}

fn boolean(entries: &[(String, T)], key: &str, file: &str) -> Result<bool, String> {
    match get(entries, key) {
        Some(T::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("{file}: `{key}` is not a boolean")),
        None => Err(format!("{file}: `{key}` is missing")),
    }
}

fn strings(entries: &[(String, T)], key: &str, file: &str) -> Result<Vec<String>, String> {
    match get(entries, key) {
        Some(T::Array(items)) => items
            .iter()
            .map(|v| match v {
                T::Str(s) => Ok(s.clone()),
                _ => Err(format!("{file}: `{key}` holds a non-string")),
            })
            .collect(),
        Some(_) => Err(format!("{file}: `{key}` is not an array")),
        None => Err(format!("{file}: `{key}` is missing")),
    }
}

/// An exact rational from a string (`"3/10"`, `"200"`, `"0.05"`); never from a float.
///
/// # Errors
/// Not a string, or not an exact rational.
pub fn rational(entries: &[(String, T)], key: &str, file: &str) -> Result<Rational, String> {
    let text = string(entries, key, file)?;
    text.parse::<Rational>()
        .map_err(|e| format!("{file}: `{key}` = {text:?} is not an exact rational: {e}"))
}

fn only_keys(entries: &[(String, T)], allowed: &[&str], file: &str) -> Result<(), String> {
    match entries.iter().find(|(k, _)| !allowed.contains(&k.as_str())) {
        Some((k, _)) => Err(format!("{file}: unknown key `{k}`")),
        None => Ok(()),
    }
}

fn parse(bytes: &[u8], file: &str) -> Result<Document, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| format!("{file}: not UTF-8"))?;
    toml::parse(text).map_err(|e| format!("{file}: {e}"))
}

const INGREDIENT_KEYS: [&str; 14] = [
    "id",
    "role",
    "slot",
    "profile",
    "licence_tier",
    "uncertainty_status",
    "synthetic",
    "note",
    "card",
    "pack_id",
    "compiled_keys",
    "uncertainty_rows",
    "rights_source",
    "status",
];
const CARD_KEYS: [&str; 7] = [
    "schema_version",
    "id",
    "synthetic",
    "licence_tier",
    "estimator",
    "window_c",
    "note",
];
const ROW_KEYS: [&str; 5] = ["property", "value", "unit", "uncertainty", "rel_half_width"];
/// The card file schema.
pub const CARD_SCHEMA: &str = "fchem.journey-card.v1";

/// A listed card and its fixture's bytes (`None` for a card held in a pack rather than as a journey fixture).
pub type ListedCard<'a> = (Card, Option<&'a [u8]>);

/// The cards `profile` runs, in the order `ingredients.toml` names them; with no profile (a journey that declares
/// none) every listed card, in listing order. `fixture(path)` returns a fixture file's bytes (the stage's declared
/// inputs); a missing fixture is an error.
///
/// # Errors
/// A malformed file, an unknown profile, a card the profile names but the file does not list, a card whose listing is
/// `status = "licence-pending"`, or a fixture that disagrees with its listing (id, tier, status or `synthetic`).
pub fn profile_cards<'a, 'p>(
    ingredients: &[u8],
    profile: impl Into<Option<&'p str>>,
    fixture: &dyn Fn(&str) -> Option<&'a [u8]>,
) -> Result<Vec<ListedCard<'a>>, String> {
    let file = "ingredients.toml";
    let doc = parse(ingredients, file)?;
    let profiles = profiles(&doc, file)?;
    let mut listed: BTreeMap<String, &TableBlock> = BTreeMap::new();
    let mut order = Vec::new();
    for block in blocks(&doc, "ingredient") {
        only_keys(&block.entries, &INGREDIENT_KEYS, file)?;
        let id = string(&block.entries, "id", file)?;
        if listed.insert(id.clone(), block).is_some() {
            return Err(format!("{file}: ingredient `{id}` is listed twice"));
        }
        order.push(id);
    }
    let profile: Option<&str> = profile.into();
    let wanted = match (profile, profiles.is_empty()) {
        (Some(profile), _) => {
            let entries = profiles
                .get(profile)
                .ok_or_else(|| format!("{file}: no [[profile]] `{profile}`"))?;
            only_keys(entries, &["name", "cards", "note"], file)?;
            strings(entries, "cards", file)?
        }
        (None, true) => order,
        (None, false) => return Err(format!("{file} declares profiles; the run names none")),
    };
    let profile = profile.unwrap_or("(none)");
    let mut out = Vec::new();
    for id in wanted {
        let block = listed.get(&id).ok_or_else(|| {
            format!("{file}: profile `{profile}` names `{id}`, which is not listed")
        })?;
        out.push(card(&block.entries, fixture)?);
    }
    Ok(out)
}

fn card<'a>(
    e: &[(String, T)],
    fixture: &dyn Fn(&str) -> Option<&'a [u8]>,
) -> Result<ListedCard<'a>, String> {
    let file = "ingredients.toml";
    let id = string(e, "id", file)?;
    let at = |what: &str| format!("{file} `{id}`: {what}");
    // A listing missing its tier, status or label is refused naming the card (BD-065.02: no §29.6 code, [U]).
    let label = at("listing");
    let listed_tier = string(e, "licence_tier", &label)?;
    let parsed_tier = parse_tier(&listed_tier)
        .ok_or_else(|| at(&format!("licence_tier `{listed_tier}` is not a §33.2 tier")))?;
    if placement(parsed_tier) == Placement::Quarantine {
        return Err(at(&format!(
            "licence_tier `{listed_tier}` places the card in quarantine; quarantined material never runs in a journey"
        )));
    }
    let listed_status = string(e, "uncertainty_status", &label)?;
    let synthetic = boolean(e, "synthetic", &label)?;
    // A listing marked `licence-pending` is named for the record only (§38.8: GF-02a stands in until the licence
    // clears); a profile that names it is refused here, whatever its source or seal (fail-closed).
    if let Some(status) = opt_string(e, "status", file)?
        && status == "licence-pending"
    {
        return Err(at(
            "its licence is pending (`status = \"licence-pending\"`); no profile may run it until it clears",
        ));
    }
    let rights_source = opt_string(e, "rights_source", file)?;
    if rights_source.is_some() && opt_string(e, "pack_id", file)?.is_none() {
        return Err(at(
            "`rights_source` governs a corpus pack; a fixture card has none",
        ));
    }
    let (source, bytes, estimator, window_c, rows, compiled_keys) = match (
        opt_string(e, "card", file)?,
        opt_string(e, "pack_id", file)?,
    ) {
        (Some(path), None) => {
            let bytes = fixture(&path)
                .ok_or_else(|| at(&format!("fixture `{path}` is not among the stage's inputs")))?;
            let doc = parse(bytes, &path)?;
            only_keys(&doc.root, &CARD_KEYS, &path)?;
            if string(&doc.root, "schema_version", &path)? != CARD_SCHEMA {
                return Err(format!("{path}: schema_version is not {CARD_SCHEMA}"));
            }
            if string(&doc.root, "id", &path)? != id
                || string(&doc.root, "licence_tier", &path)? != listed_tier
                || boolean(&doc.root, "synthetic", &path)? != synthetic
            {
                return Err(at(&format!(
                    "`{path}` disagrees with the listing on id, tier or synthetic"
                )));
            }
            let window_c = match get(&doc.root, "window_c") {
                None => None,
                Some(T::Array(v)) if v.len() == 2 => {
                    let pair: Vec<(String, T)> =
                        vec![("lo".into(), v[0].clone()), ("hi".into(), v[1].clone())];
                    Some((rational(&pair, "lo", &path)?, rational(&pair, "hi", &path)?))
                }
                Some(_) => return Err(format!("{path}: `window_c` is not [lo, hi]")),
            };
            let mut rows = Vec::new();
            for block in doc.tables.iter() {
                if !(block.array && block.path == ["row"]) {
                    return Err(format!("{path}: unknown table at line {}", block.line));
                }
                only_keys(&block.entries, &ROW_KEYS, &path)?;
                let uncertainty = match string(&block.entries, "uncertainty", &path)?.as_str() {
                    "stated" => {
                        Uncertainty::Stated(rational(&block.entries, "rel_half_width", &path)?)
                    }
                    "unstated" if get(&block.entries, "rel_half_width").is_none() => {
                        Uncertainty::Unstated
                    }
                    other => {
                        return Err(format!(
                            "{path}: uncertainty `{other}` (an unstated row has no spread)"
                        ));
                    }
                };
                rows.push(Row {
                    property: string(&block.entries, "property", &path)?,
                    value: Some(rational(&block.entries, "value", &path)?),
                    unit: string(&block.entries, "unit", &path)?,
                    uncertainty,
                });
            }
            (
                Source::Fixture(path.clone()),
                Some(bytes),
                opt_string(&doc.root, "estimator", &path)?,
                window_c,
                rows,
                Vec::new(),
            )
        }
        (None, Some(pack)) => {
            if listed_status != "unstated" {
                return Err(at(
                    "a corpus card's stated rows are read from its sealed pack (BD-056); refused at M0",
                ));
            }
            let n = match get(e, "uncertainty_rows") {
                Some(T::Int(n)) if (1..=256).contains(n) => usize::try_from(*n).unwrap_or(0),
                _ => return Err(at("`uncertainty_rows` must be an integer in 1..=256")),
            };
            let keys = strings(e, "compiled_keys", file)?;
            let rows = (1..=n)
                .map(|i| Row {
                    property: format!("uncertainty-row-{i}"),
                    value: None,
                    unit: String::new(),
                    uncertainty: Uncertainty::Unstated,
                })
                .collect();
            (Source::Corpus(pack), None, None, None, rows, keys)
        }
        _ => {
            return Err(at(
                "give exactly one of `card` (a fixture) or `pack_id` (a corpus pack)",
            ));
        }
    };
    let card = Card {
        role: string(e, "role", file)?,
        slot: string(e, "slot", file)?,
        licence_tier: listed_tier,
        uncertainty_status: listed_status,
        synthetic,
        source,
        estimator,
        window_c,
        rows,
        compiled_keys,
        rights_source,
        id,
    };
    card.check_rows()?;
    if card.derived_status() != card.uncertainty_status {
        return Err(format!(
            "{file} `{}`: listed `{}` but its rows are `{}`",
            card.id,
            card.uncertainty_status,
            card.derived_status()
        ));
    }
    Ok((card, bytes))
}

/// Why a card did not resolve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unresolved {
    /// The seal agrees with its packs and the card's pack is not among them (fchem-packs `Rule::OutsideSeal`).
    pub outside_seal: bool,
    /// The reason, with the fchem-packs rule.
    pub why: String,
}

impl From<String> for Unresolved {
    fn from(why: String) -> Self {
        Self {
            outside_seal: false,
            why,
        }
    }
}

impl From<Unresolved> for String {
    fn from(e: Unresolved) -> Self {
        e.why
    }
}

/// Resolve `card`: a synthetic fixture under the journey's `spec_hash` (its bytes are part of the bundle), a corpus
/// card under the `data/chemdb` seal at `corpus`. §32.4: a non-synthetic card never resolves as a fixture, and a
/// synthetic card never resolves from the corpus.
///
/// # Errors
/// The card does not resolve: no corpus partition named, the seal disagrees with the packs, the pack is outside the
/// seal, or the sealed pack's tier or rows differ from the listing. The message carries the fchem-packs rule.
pub fn resolve(
    card: &Card,
    bytes: Option<&[u8]>,
    corpus: Option<&Path>,
) -> Result<Resolved, Unresolved> {
    match (&card.source, bytes) {
        (Source::Fixture(path), Some(bytes)) => {
            if !card.synthetic {
                return Err(format!(
                    "card `{}`: a non-synthetic card resolves only under the corpus seal, never as fixture `{path}`",
                    card.id
                )
                .into());
            }
            let hash = fs_blake3::hash_bytes(bytes);
            Ok(Resolved {
                digest: format!("b3:{}", hash.to_hex()),
                card: card.clone(),
                under: "spec_hash",
                documents: vec![hash.0],
            })
        }
        (Source::Corpus(pack), _) => {
            if card.synthetic {
                return Err(format!(
                    "card `{}`: a synthetic card never resolves from data/chemdb (§32.4)",
                    card.id
                )
                .into());
            }
            let root = corpus.ok_or_else(|| {
                format!(
                    "card `{}` (pack `{pack}`): the run names no corpus partition",
                    card.id
                )
            })?;
            let fail = |e: fchem_packs::Refusal| {
                format!(
                    "card `{}` (pack `{pack}`) does not resolve under the data/chemdb seal: {e}",
                    card.id
                )
            };
            let sealed = SealedCorpus::scan(root, Partition::Root).map_err(fail)?;
            sealed.check_seal_file().map_err(fail)?;
            let found = sealed.resolve(pack).map_err(|e| Unresolved {
                outside_seal: e.rule == Rule::OutsideSeal,
                why: fail(e),
            })?;
            if found.rights.tier.display_name() != card.licence_tier {
                return Err(format!(
                    "card `{}`: sealed pack `{pack}` is {} but the card is listed {}",
                    card.id,
                    found.rights.tier.display_name(),
                    card.licence_tier
                )
                .into());
            }
            holds_the_listed_rows(card, pack, found)?;
            Ok(Resolved {
                digest: format!("b3:{}", hex(&found.entry.content_hash)),
                card: card.clone(),
                under: "data/chemdb seal",
                documents: found.documents(),
            })
        }
        (Source::Fixture(path), None) => {
            Err(format!("card `{}`: fixture `{path}` was not read", card.id).into())
        }
    }
}

/// The sealed pack holds every property the card lists, and as many claims as the card has rows, all of them unstated.
fn holds_the_listed_rows(card: &Card, id: &str, pack: &SealedPack) -> Result<(), String> {
    let differs = |what: String| {
        format!(
            "card `{}`: sealed pack `{id}` {what}, so it is not the material the card lists",
            card.id
        )
    };
    if let Some(key) = card
        .compiled_keys
        .iter()
        .find(|key| !pack.claims.iter().any(|c| c.property == **key))
    {
        return Err(differs(format!("holds no `{key}` row")));
    }
    if let Some(claim) = pack.claims.iter().find(|c| c.stated) {
        return Err(differs(format!(
            "states an uncertainty for `{}`, which the card lists as unstated",
            claim.property
        )));
    }
    if pack.claims.len() != card.rows.len() {
        return Err(differs(format!(
            "holds {} rows where the card lists {}",
            pack.claims.len(),
            card.rows.len()
        )));
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// The `[[profile]]` entry of `recipe.toml` for `profile`: the fchem.recipe.v1 file it compiles, the declared `w_pcm`
/// it must reproduce and the claims-registry row the fraction is shown under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeIndex {
    /// The fchem.recipe.v1 file (a journey path).
    pub recipe: String,
    /// The declared exact capsule mass fraction (`w_pcm_rational`), when the journey has a capsule.
    pub w_pcm: Option<Rational>,
    /// The `fchem-claims.json` row key the fraction cites (`w_pcm_claims_row`).
    pub claims_row: Option<String>,
}

/// Read `recipe.toml` for `profile`: its `[[profile]]` entry, or with no profile the root key `recipe`.
///
/// # Errors
/// A malformed file, an unknown profile, or a missing declaration.
pub fn recipe_index<'p>(
    text: &[u8],
    profile: impl Into<Option<&'p str>>,
) -> Result<RecipeIndex, String> {
    let file = "recipe.toml";
    let doc = parse(text, file)?;
    let w_pcm = match get(&doc.root, "w_pcm_rational") {
        Some(_) => Some(rational(&doc.root, "w_pcm_rational", file)?),
        None => None,
    };
    let claims_row = opt_string(&doc.root, "w_pcm_claims_row", file)?;
    let profiles = profiles(&doc, file)?;
    let recipe = match (profile.into(), profiles.is_empty()) {
        (Some(profile), _) => {
            let entries = profiles
                .get(profile)
                .ok_or_else(|| format!("{file}: no [[profile]] `{profile}`"))?;
            only_keys(entries, &["name", "recipe", "note"], file)?;
            string(entries, "recipe", file)?
        }
        (None, true) => string(&doc.root, "recipe", file)?,
        (None, false) => return Err(format!("{file} declares profiles; the run names none")),
    };
    Ok(RecipeIndex {
        recipe,
        w_pcm,
        claims_row,
    })
}

/// The upper budget multiplies the whole capsule feed fraction by a capsule-specific latent heat.
/// A core-specific enthalpy would require a separate conversion including the core loading.
/// Without a row the runner still withholds the computed prior (§37.3).
///
/// # Errors
/// A malformed file, unrelated quantity or mismatched mass basis.
pub fn budget_claims_row(ingredients: &[u8]) -> Result<Option<String>, String> {
    const ROW: &str = "pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite";
    let file = "ingredients.toml";
    let doc = parse(ingredients, file)?;
    let row = opt_string(&doc.root, "budget_claims_row", file)?;
    if let Some(key) = &row {
        if key != ROW {
            return Err(format!(
                "{file}: budget_claims_row must name {ROW}, found {key}"
            ));
        }
        if string(&doc.root, "latent_heat_basis", file)? != "capsule_mass" {
            return Err(format!("{file}: latent_heat_basis must be capsule_mass"));
        }
    }
    Ok(row)
}

/// An optional root string `key` of the TOML file `file` (`bytes`).
///
/// # Errors
/// A malformed file or a non-string value.
pub fn root_string(bytes: &[u8], file: &str, key: &str) -> Result<Option<String>, String> {
    let doc = parse(bytes, file)?;
    opt_string(&doc.root, key, file)
}
