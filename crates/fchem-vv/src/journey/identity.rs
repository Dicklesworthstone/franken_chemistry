//! Stage `identity` (BD-067.03; §38.8 stage 2, owner `fchem-formulation`): a profile's cards resolved under their seal
//! and the profile's exact recipe compiled to a `FormulationId`.
//!
//! The stage reads the profile from the run, its cards from `ingredients.toml` ([`super::cards`]) and its
//! `fchem.recipe.v1` file from `recipe.toml`'s `[[profile]]` entry, and compiles the recipe with
//! `fchem_formulation::RecipeDecl::from_toml(..).compile()`. Every card must fill the recipe slot it names with its
//! own role and, for a fixture card, with a grade whose `spec` is the card file's BLAKE3 (a capsule's shell grade for a
//! capsule): the card and the recipe name the same ingredient. Every PU value the recipe states for a card's slot (OH
//! number, acid number, NCO content) must be that card's row, nominal and range, so the balance and the index are
//! computed from the cards. Every card must resolve under its seal; one that does
//! not makes the stage `Failed` (red), never a fallback card. A corpus card's pack must also come, in every one of its
//! provenance chains, from the document the recipe cites as the grade's `spec`: a pack sealed under the same id from
//! another specimen fails (BD-027.12). A recipe refusal is the stage's typed `Refused`.
//!
//! One card outside the seal is a typed refusal instead (BD-027.31; §33.7: a purpose no grant covers refuses): when
//! its listing names a `rights_source`, the rights ledger holds that source's two-curator record, and the record
//! grants no active `Obtain` or no active `Compute`, the stage refuses `FCHEM-DATA-RIGHTS-PURPOSE` naming the pack,
//! the record and the missing purposes. Any other reason (no ledger, no record, an altered record, rights that are
//! granted while the pack is merely unsealed, a broken seal) stays `Failed`.
//!
//! Output: `formulation_id` (`fchem:formulation:<hex64>`) and `ingredient_licence_status`, one `id: tier, status,
//! resolved under …` entry per card.
//!
//! Green does NOT prove: that the cards' values are right (BD-067.04/.05 use them), that the structure of an opaque
//! grade is known (fchem-registry refuses that, BD-043), or that any corpus pack is sealed at M0 (none is: BD-056).

use std::collections::BTreeMap;

use fchem_formulation::{
    CompiledRecipe, IngredientRef, OpaqueGrade, Rational, RecipeDecl, Role,
    parse_canonical_molecule_smiles, parse_linear_flory_schulz_polymer,
};
use fchem_packs::Rule;
use fchem_packs::rights::{self, FreezeLatch, Purpose, RightsProfile, audit_artefact};

use super::StageOutcome;
use super::cards::{self, Card, Resolved, Source, Uncertainty};
use super::reach::{Consumed, Destination};
use super::runner::{
    Attempt, Execution, RightsLedger, StageContext, StageImpl, StageReport, Value,
};
use crate::gauntlet::toml::{self, Value as Toml};

/// A profile's compiled recipe and its resolved cards.
#[derive(Debug)]
pub struct Identified {
    /// The compiled recipe.
    pub compiled: CompiledRecipe,
    /// The cards, resolved, in `ingredients.toml` order.
    pub cards: Vec<Resolved>,
    /// The recipe index entry.
    pub index: cards::RecipeIndex,
}

/// Why identity did not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotIdentified {
    /// The recipe compiler refused with a catalogued code.
    Refused {
        /// The crate whose operation refused.
        by: &'static str,
        /// `FCHEM-…`.
        code: String,
        /// The reason and what would decide it.
        decides: String,
    },
    /// Anything else: a malformed file, a card that does not resolve, a card the recipe does not hold.
    Failed(String),
}

/// The profile this run names; `None` for a journey that declares none (the runner refuses a run of a journey with
/// profiles that names none, and the card and recipe readers refuse it again).
///
/// # Errors
/// None at present; kept fallible for the stage adapters' `?` chains.
pub fn profile<'a>(ctx: &StageContext<'a>) -> Result<Option<&'a str>, NotIdentified> {
    Ok(ctx.profile)
}

/// [`identify_under`] with no rights ledger: a card outside the seal is `Failed`.
///
/// # Errors
/// See [`NotIdentified`].
pub fn identify<'a, 'p>(
    file: &dyn Fn(&str) -> Option<&'a [u8]>,
    profile: impl Into<Option<&'p str>>,
    corpus: Option<&std::path::Path>,
) -> Result<Identified, NotIdentified> {
    identify_under(file, profile, corpus, None)
}

/// Compile `profile`'s recipe and resolve its cards. `file(path)` returns a declared input's bytes; `rights` is the
/// ledger a card outside the seal is judged against.
///
/// # Errors
/// See [`NotIdentified`].
pub fn identify_under<'a, 'p>(
    file: &dyn Fn(&str) -> Option<&'a [u8]>,
    profile: impl Into<Option<&'p str>>,
    corpus: Option<&std::path::Path>,
    rights: Option<&RightsLedger>,
) -> Result<Identified, NotIdentified> {
    let profile: Option<&str> = profile.into();
    let (index, compiled) = compile(file, profile)?;
    let need = |path: &str| {
        file(path).ok_or_else(|| {
            NotIdentified::Failed(format!("`{path}` is not among the stage's inputs"))
        })
    };
    let listed = cards::profile_cards(need("ingredients.toml")?, profile, file)
        .map_err(NotIdentified::Failed)?;
    let mut resolved = Vec::new();
    for (card, bytes) in &listed {
        bind(card, *bytes, &compiled).map_err(NotIdentified::Failed)?;
        let found =
            cards::resolve(card, *bytes, corpus).map_err(|e| unresolved(card, e, rights))?;
        comes_from_the_cited_document(&found, &compiled).map_err(NotIdentified::Failed)?;
        resolved.push(found);
    }
    // Every graded slot (an opaque grade, or a capsule whose shell is one) is a card's; a slot the recipe identifies
    // by its own structure (SMILES, or plain water) needs none.
    let filled: Vec<&String> = listed.iter().map(|(c, _)| &c.slot).collect();
    if let Some(unbound) = compiled
        .spec
        .slots()
        .iter()
        .find(|(name, slot)| graded(slot.ingredient()) && !filled.contains(name))
        .map(|(name, _)| name)
    {
        return Err(NotIdentified::Failed(format!(
            "graded recipe slot `{unbound}` is filled by none of the profile's cards"
        )));
    }
    Ok(Identified {
        compiled,
        cards: resolved,
        index,
    })
}

/// `profile`'s `recipe.toml` entry and its compiled `fchem.recipe.v1` file.
///
/// # Errors
/// A missing or malformed file is `Failed`; the recipe compiler's refusal (`FCHEM-NUM-OVERFLOW`,
/// `FCHEM-ID-COMPOSITION-UNCLOSED`, …) is `Refused` with its catalogued code.
pub fn compile<'a, 'p>(
    file: &dyn Fn(&str) -> Option<&'a [u8]>,
    profile: impl Into<Option<&'p str>>,
) -> Result<(cards::RecipeIndex, CompiledRecipe), NotIdentified> {
    let need = |path: &str| {
        file(path).ok_or_else(|| {
            NotIdentified::Failed(format!("`{path}` is not among the stage's inputs"))
        })
    };
    let index =
        cards::recipe_index(need("recipe.toml")?, profile).map_err(NotIdentified::Failed)?;
    let text = std::str::from_utf8(need(&index.recipe)?)
        .map_err(|_| NotIdentified::Failed(format!("{}: not UTF-8", index.recipe)))?;
    let compiled = RecipeDecl::from_toml(text)
        .and_then(|decl| decl.compile())
        .map_err(|r| NotIdentified::Refused {
            by: "fchem-formulation",
            code: r.code.as_str().to_owned(),
            decides: format!("{}: {r}", index.recipe),
        })?;
    Ok((index, compiled))
}

/// The purposes a journey needs of a corpus pack: the bytes obtained, then computed with.
const NEEDED: [Purpose; 2] = [Purpose::Obtain, Purpose::Compute];

/// The catalogued code for a purpose no grant covers (§29.6).
const RIGHTS_PURPOSE: &str = match Rule::RightsPurpose.code() {
    Some(code) => code,
    None => panic!("RightsPurpose has a catalogued code"),
};

/// A card that did not resolve: refused when it is outside the seal and its source's rights record explains why,
/// else `Failed` with the seal's reason first.
fn unresolved(card: &Card, e: cards::Unresolved, rights: Option<&RightsLedger>) -> NotIdentified {
    let (true, Some(source), Some(ledger)) = (e.outside_seal, &card.rights_source, rights) else {
        return NotIdentified::Failed(e.why);
    };
    match ungranted(source, ledger) {
        Ok((profile, missing)) if !missing.is_empty() => NotIdentified::Refused {
            by: "fchem-packs",
            code: RIGHTS_PURPOSE.to_owned(),
            decides: format!(
                "{}; its source `{source}` grants no active {} (record {}, {}): a verified basis or an unexpired \
                 ProvisionalGrant for {}, signed by two curators, then the two-key seal, decides it",
                e.why,
                missing.join(" or "),
                profile.record_id.as_str(),
                profile.basis,
                missing.join(" and "),
            ),
        },
        Ok(_) => NotIdentified::Failed(format!(
            "{}; its source `{source}` grants every purpose needed, so the pack is only unsealed",
            e.why
        )),
        Err(why) => NotIdentified::Failed(format!("{}; {why}", e.why)),
    }
}

/// `source`'s audited rights profile and the [`NEEDED`] purposes it does not allow under any scope. Reading the
/// record checks its id against its content and its two distinct signers.
fn ungranted(
    source: &str,
    ledger: &RightsLedger,
) -> Result<(RightsProfile, Vec<&'static str>), String> {
    let at = |e: &dyn std::fmt::Display| format!("the rights ledger does not say why: {e}");
    let records = rights::load_records_dir(&ledger.dir).map_err(|e| at(&e))?;
    let latch = std::fs::read_to_string(ledger.dir.join("freeze-latch.toml"))
        .map_err(|e| at(&format!("freeze-latch.toml: {e}")))
        .and_then(|text| FreezeLatch::parse(&text).map_err(|e| at(&e)))?;
    if !records
        .get(source)
        .is_some_and(|r| r.subject.kind_str() == "source")
    {
        return Err(at(&format!("no RightsRecord for source `{source}`")));
    }
    let profile =
        audit_artefact(source, &records, ledger.as_of, Some(&latch)).map_err(|e| at(&e))?;
    let missing = NEEDED
        .into_iter()
        .filter(|p| !profile.rows.iter().any(|r| r.purpose == *p && r.allowed))
        .map(Purpose::as_str)
        .collect();
    Ok((profile, missing))
}

fn graded(ingredient: &IngredientRef) -> bool {
    match ingredient {
        IngredientRef::OpaqueGrade(_) => true,
        IngredientRef::PcmSubassembly { shell, .. } => {
            matches!(shell.as_ref(), IngredientRef::OpaqueGrade(_))
        }
        _ => false,
    }
}

/// The grade of the slot `card` names, once the slot exists and has the card's role.
fn grade_of<'r>(card: &Card, compiled: &'r CompiledRecipe) -> Result<&'r OpaqueGrade, String> {
    let slot = compiled.spec.slots().get(&card.slot).ok_or_else(|| {
        format!(
            "card `{}` names slot `{}`, which the recipe lacks",
            card.id, card.slot
        )
    })?;
    let role = Role::from_name(&card.role)
        .ok_or_else(|| format!("card `{}`: unknown role `{}`", card.id, card.role))?;
    if slot.role() != role {
        return Err(format!(
            "card `{}` is a {} but slot `{}` is a {}",
            card.id,
            role.name(),
            card.slot,
            slot.role().name()
        ));
    }
    match slot.ingredient() {
        IngredientRef::OpaqueGrade(g) => Ok(g),
        IngredientRef::PcmSubassembly { shell, .. } => match shell.as_ref() {
            IngredientRef::OpaqueGrade(g) => Ok(g),
            _ => Err(format!(
                "slot `{}`: the capsule's shell is not a graded card",
                card.slot
            )),
        },
        _ => Err(format!("slot `{}` names no graded card", card.slot)),
    }
}

/// The document the recipe cites as the grade's spec is one that all the resolved card's values come from.
fn comes_from_the_cited_document(
    found: &Resolved,
    compiled: &CompiledRecipe,
) -> Result<(), String> {
    let card = &found.card;
    let cited = grade_of(card, compiled)?.spec().doc_hash();
    if found.documents.contains(&cited.0) {
        return Ok(());
    }
    Err(format!(
        "slot `{}` cites spec b3:{}, but not every value of card `{}` ({}, resolved under {}) comes from that \
         document; another specimen under the same id is another material",
        card.slot,
        cited.to_hex(),
        card.id,
        found.digest,
        found.under
    ))
}

/// The card fills the slot it names, with its role, and (for a fixture card) with a grade whose spec is the card.
fn bind(card: &Card, bytes: Option<&[u8]>, compiled: &CompiledRecipe) -> Result<(), String> {
    let grade = grade_of(card, compiled)?;
    if grade.spec().tier().display_name() != card.licence_tier {
        return Err(format!(
            "slot `{}` states tier {} but card `{}` is listed {}",
            card.slot,
            grade.spec().tier().display_name(),
            card.id,
            card.licence_tier
        ));
    }
    if let (Source::Fixture(path), Some(bytes)) = (&card.source, bytes) {
        let hash = fs_blake3::hash_bytes(bytes);
        if grade.spec().doc_hash() != hash {
            return Err(format!(
                "slot `{}` cites spec {} but card file `{path}` is b3:{}",
                card.slot,
                grade.spec().doc_hash().to_hex(),
                hash.to_hex()
            ));
        }
    }
    bind_values(card, compiled)
}

/// Each declared OH number, acid number, NCO content or equivalent weight must match the card for its slot.
/// Compare the labelled nominal and the complete range
/// `[v·(1 − h), v·(1 + h)]` for the row's stated relative half-width `h`. A value the card does not state, or states
/// with no uncertainty, is refused, so a stage-2 number is never computed from figures the card does not carry
/// (§39.11 stage 1: the catalogue cards carry the OH number and NCO %; BD-065.03: r is computed from the cards).
fn bind_values(card: &Card, compiled: &CompiledRecipe) -> Result<(), String> {
    let Some(stated) = compiled.cards.get(&card.slot) else {
        return Ok(());
    };
    let kinds = [
        (
            "oh_number",
            stated
                .oh_number()
                .map(|v| (v.input().bounds(), v.input().nominal())),
        ),
        (
            "acid_number",
            stated
                .acid_number()
                .map(|v| (v.input().bounds(), v.input().nominal())),
        ),
        (
            "nco_content",
            stated
                .nco_content()
                .map(|v| (v.input().bounds(), v.input().nominal())),
        ),
        (
            "equivalent_weight",
            stated
                .equivalent_weight()
                .map(|v| (v.input().bounds(), v.input().nominal())),
        ),
    ];
    for (property, recipe) in kinds {
        let Some((bounds, nominal)) = recipe else {
            continue;
        };
        let at = format!(
            "slot `{}` states {property} {bounds} but card `{}`",
            card.slot, card.id
        );
        let row = card.row(property).ok_or_else(|| {
            format!("{at} has no `{property}` row; the recipe's value must be the card's")
        })?;
        let (Some(value), Uncertainty::Stated(h)) = (row.value, &row.uncertainty) else {
            return Err(format!(
                "{at} states no value with a stated uncertainty for it; an unstated row is never a range"
            ));
        };
        let one = Rational::integer(1);
        let scaled = |f: Result<Rational, _>| -> Result<Rational, String> {
            f.and_then(|k| value.checked_mul(k))
                .map_err(|e| format!("{at}: {e}"))
        };
        let (a, b) = (scaled(one.checked_sub(*h))?, scaled(one.checked_add(*h))?);
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        if bounds.lo() != lo || bounds.hi() != hi || nominal.is_some_and(|n| n != value) {
            return Err(format!(
                "{at} gives {value} with range [{lo}, {hi}]; the recipe's value must be the card's"
            ));
        }
    }
    Ok(())
}

fn has_molecule_ref(ingredient: &IngredientRef) -> bool {
    match ingredient {
        IngredientRef::Molecule(_) => true,
        IngredientRef::PcmSubassembly { core, shell, .. } => {
            has_molecule_ref(core) || has_molecule_ref(shell)
        }
        _ => false,
    }
}

/// Validate `[[ref]]` rows in a declared `fixtures/identity.toml` input (`case = "polymer"` through `fchem-polymer`
/// and `case = "molecule"` through `fchem-molgraph`, both via `fchem-formulation`; unknown `case` or `expect` values
/// refused). Returns `(verified_polymers, verified_molecules)`.
fn verify_identity_fixture(
    bytes: &[u8],
    resolved: &[Resolved],
) -> Result<(usize, usize), NotIdentified> {
    const EXPECTED_SCHEMA: &str = "fchem.journey-identity-fixture.v1";
    const ALLOWED_KEYS: &[&str] = &[
        "ingredient",
        "case",
        "bigsmiles",
        "architecture",
        "mwd",
        "smiles",
        "expect",
    ];
    let text = std::str::from_utf8(bytes)
        .map_err(|_| NotIdentified::Failed("fixtures/identity.toml: not UTF-8".into()))?;
    let doc = toml::parse(text)
        .map_err(|e| NotIdentified::Failed(format!("fixtures/identity.toml: {e}")))?;
    let schema = doc
        .root
        .iter()
        .find(|(k, _)| k == "schema_version")
        .and_then(|(_, v)| match v {
            Toml::Str(s) => Some(s.as_str()),
            _ => None,
        });
    if schema != Some(EXPECTED_SCHEMA) {
        return Err(NotIdentified::Failed(format!(
            "fixtures/identity.toml: schema_version {schema:?}, expected `{EXPECTED_SCHEMA}`"
        )));
    }
    let mut verified_polymers = 0usize;
    let mut verified_molecules = 0usize;
    for block in &doc.tables {
        if !(block.array && block.path == ["ref"]) {
            return Err(NotIdentified::Failed(format!(
                "fixtures/identity.toml: unexpected table `{}`",
                block.path.join(".")
            )));
        }
        if let Some((unknown, _)) = block
            .entries
            .iter()
            .find(|(ek, _)| !ALLOWED_KEYS.contains(&ek.as_str()))
        {
            return Err(NotIdentified::Failed(format!(
                "fixtures/identity.toml: `[[ref]]` has unknown key `{unknown}`"
            )));
        }
        let str_key = |k: &str| -> Option<&str> {
            block
                .entries
                .iter()
                .find(|(ek, _)| ek == k)
                .and_then(|(_, v)| match v {
                    Toml::Str(s) => Some(s.as_str()),
                    _ => None,
                })
        };
        let ingredient = str_key("ingredient").ok_or_else(|| {
            NotIdentified::Failed("fixtures/identity.toml: row lacks `ingredient`".into())
        })?;
        if !resolved.iter().any(|r| r.card.id == ingredient) {
            return Err(NotIdentified::Failed(format!(
                "fixtures/identity.toml: row names `{ingredient}`, which is not among the profile's cards"
            )));
        }
        match str_key("case") {
            Some("molecule") => {
                let smiles = str_key("smiles").ok_or_else(|| {
                    NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: molecule row lacks `smiles`"
                    ))
                })?;
                if smiles.trim().is_empty() {
                    return Err(NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: molecule row has blank `smiles`"
                    )));
                }
                if let Some(expect) = str_key("expect")
                    && expect != "molecule"
                {
                    return Err(NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: molecule row has unsupported expect `{expect}`"
                    )));
                }
                parse_canonical_molecule_smiles(smiles).map_err(|r| NotIdentified::Refused {
                    by: "fchem-molgraph",
                    code: r.code.as_str().to_owned(),
                    decides: format!("fixtures/identity.toml `{ingredient}`: {r}"),
                })?;
                verified_molecules += 1;
                continue;
            }
            Some("polymer") => {
                if let Some(expect) = str_key("expect")
                    && expect != "FCHEM-ID-MISSING-AXIS"
                {
                    return Err(NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: polymer row has unsupported expect `{expect}`"
                    )));
                }
            }
            other => {
                return Err(NotIdentified::Failed(format!(
                    "fixtures/identity.toml `{ingredient}`: unsupported case {other:?}"
                )));
            }
        }
        let architecture = str_key("architecture").ok_or_else(|| {
            NotIdentified::Failed(format!(
                "fixtures/identity.toml `{ingredient}`: lacks `architecture`"
            ))
        })?;
        if architecture != "linear" {
            return Err(NotIdentified::Failed(format!(
                "fixtures/identity.toml `{ingredient}`: unsupported architecture `{architecture}`"
            )));
        }
        let bigsmiles = str_key("bigsmiles").ok_or_else(|| {
            NotIdentified::Failed(format!(
                "fixtures/identity.toml `{ingredient}`: lacks `bigsmiles`"
            ))
        })?;
        let mwd_text = str_key("mwd").ok_or_else(|| {
            NotIdentified::Failed(format!(
                "fixtures/identity.toml `{ingredient}`: lacks `mwd`"
            ))
        })?;
        let parts: Vec<&str> = mwd_text.split(':').collect();
        if parts.len() != 4 || parts[0] != "number" || parts[1] != "flory-schulz" {
            return Err(NotIdentified::Failed(format!(
                "fixtures/identity.toml `{ingredient}`: mwd `{mwd_text}` must be `number:flory-schulz:mn=<r>:mw=<r>`"
            )));
        }
        let mut mn: Option<Rational> = None;
        let mut mw: Option<Rational> = None;
        for kv in &parts[2..] {
            if let Some(raw) = kv.strip_prefix("mn=") {
                if mn.is_some() {
                    return Err(NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: duplicate `mn=` in `{mwd_text}`"
                    )));
                }
                mn = Some(raw.parse::<Rational>().map_err(|e| {
                    NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: `{raw}` is not an exact rational: {e}"
                    ))
                })?);
            } else if let Some(raw) = kv.strip_prefix("mw=") {
                if mw.is_some() {
                    return Err(NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: duplicate `mw=` in `{mwd_text}`"
                    )));
                }
                mw = Some(raw.parse::<Rational>().map_err(|e| {
                    NotIdentified::Failed(format!(
                        "fixtures/identity.toml `{ingredient}`: `{raw}` is not an exact rational: {e}"
                    ))
                })?);
            } else {
                return Err(NotIdentified::Failed(format!(
                    "fixtures/identity.toml `{ingredient}`: unknown mwd segment `{kv}` in `{mwd_text}`"
                )));
            }
        }
        let (Some(mn), Some(mw)) = (mn, mw) else {
            return Err(NotIdentified::Failed(format!(
                "fixtures/identity.toml `{ingredient}`: mwd `{mwd_text}` must supply both `mn=` and `mw=`"
            )));
        };
        parse_linear_flory_schulz_polymer(bigsmiles, mn, mw).map_err(|r| {
            NotIdentified::Refused {
                by: "fchem-polymer",
                code: r.code.as_str().to_owned(),
                decides: format!("fixtures/identity.toml `{ingredient}`: {r}"),
            }
        })?;
        verified_polymers += 1;
    }
    Ok((verified_polymers, verified_molecules))
}

/// The stage adapter.
pub struct Identity;

impl StageImpl for Identity {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        let done = |outcome, produced, consumed| {
            Attempt::Done(StageReport {
                outcome,
                produced,
                consumed,
                spans: Vec::new(),
                colour: None,
                policy: None,
            })
        };
        if ctx.checkpoint.checkpoint().is_err() {
            return done(
                StageOutcome::Failed {
                    error: "cancelled before the operation".into(),
                },
                Vec::new(),
                Vec::new(),
            );
        }
        let result = profile(ctx).and_then(|p| {
            let found = identify_under(&|path| ctx.file(path), p, ctx.corpus, ctx.rights)?;
            let (polymers, molecules) = if ctx
                .inputs
                .iter()
                .any(|path| path == "fixtures/identity.toml")
            {
                let bytes = ctx.file("fixtures/identity.toml").ok_or_else(|| {
                    NotIdentified::Failed(
                        "declared input `fixtures/identity.toml` is missing from the journey bundle"
                            .into(),
                    )
                })?;
                verify_identity_fixture(bytes, &found.cards)?
            } else {
                (0, 0)
            };
            Ok((found, polymers, molecules))
        });
        match result {
            Ok((found, polymers, molecules)) => {
                let status: Vec<String> = found
                    .cards
                    .iter()
                    .map(|r| {
                        format!(
                            "{}: {}, {}, resolved under {} ({})",
                            r.card.id,
                            r.card.licence_tier,
                            r.card.uncertainty_status,
                            r.under,
                            r.digest
                        )
                    })
                    .collect();
                let mut consumed = vec![
                    Consumed {
                        krate: "fchem-runtime".into(),
                        operation: "fchem_runtime::Checkpoint::checkpoint".into(),
                        into: Destination::Quantity("formulation_id".into()),
                    },
                    Consumed {
                        krate: "fchem-formulation".into(),
                        operation: "fchem_formulation::RecipeDecl::compile / FormulationSpec::id"
                            .into(),
                        into: Destination::Quantity("formulation_id".into()),
                    },
                    Consumed {
                        krate: "fchem-elements".into(),
                        operation: "fchem_elements::codec::Id::of / Rational".into(),
                        into: Destination::Quantity("formulation_id".into()),
                    },
                    Consumed {
                        krate: "fchem-packs".into(),
                        operation: "fchem_packs::licence::parse_tier / placement".into(),
                        into: Destination::Quantity("ingredient_licence_status".into()),
                    },
                ];
                if molecules > 0
                    || found
                        .compiled
                        .spec
                        .slots()
                        .values()
                        .any(|s| has_molecule_ref(s.ingredient()))
                {
                    consumed.push(Consumed {
                        krate: "fchem-molgraph".into(),
                        operation: "fchem_molgraph::read_smiles / MoleculeId::of".into(),
                        into: Destination::Quantity("formulation_id".into()),
                    });
                }
                if polymers > 0 {
                    consumed.push(Consumed {
                        krate: "fchem-polymer".into(),
                        operation: "fchem_polymer::parse_bigsmiles / PolymerSpec::id".into(),
                        into: Destination::Quantity("formulation_id".into()),
                    });
                }
                if found
                    .cards
                    .iter()
                    .any(|r| matches!(r.card.source, Source::Corpus(_)))
                {
                    consumed.push(Consumed {
                        krate: "fchem-packs".into(),
                        operation: "fchem_packs::seal::SealedCorpus::resolve".into(),
                        into: Destination::Quantity("ingredient_licence_status".into()),
                    });
                }
                done(
                    StageOutcome::Evaluated,
                    vec![
                        (
                            "formulation_id".into(),
                            Value::Id(found.compiled.spec.id().display()),
                        ),
                        (
                            "ingredient_licence_status".into(),
                            Value::Text(status.join("; ")),
                        ),
                    ],
                    consumed,
                )
            }
            Err(NotIdentified::Refused { by, code, decides }) => done(
                StageOutcome::Refused {
                    code: code.clone(),
                    decides,
                },
                Vec::new(),
                vec![Consumed {
                    krate: by.into(),
                    operation: if by == "fchem-polymer" {
                        "fchem_polymer::parse_bigsmiles / PolymerSpec::id".into()
                    } else if by == "fchem-molgraph" {
                        "fchem_molgraph::read_smiles / MoleculeId::of".into()
                    } else if by == "fchem-packs" {
                        "fchem_packs::rights::audit_artefact / SealedCorpus::resolve".into()
                    } else {
                        "fchem_formulation::RecipeDecl::compile".into()
                    },
                    into: Destination::Refusal(code),
                }],
            ),
            Err(NotIdentified::Failed(error)) => {
                done(StageOutcome::Failed { error }, Vec::new(), Vec::new())
            }
        }
    }
}

/// Cards by slot, for the later stages.
#[must_use]
pub fn by_slot(found: &Identified) -> BTreeMap<&str, &Resolved> {
    found
        .cards
        .iter()
        .map(|r| (r.card.slot.as_str(), r))
        .collect()
}

#[cfg(test)]
mod fixture_tests {
    use super::*;

    fn sample_resolved(ids: &[&str]) -> Vec<Resolved> {
        ids.iter()
            .map(|id| Resolved {
                card: Card {
                    id: (*id).to_owned(),
                    role: "polyol".into(),
                    slot: (*id).to_owned(),
                    licence_tier: "T-OPEN".into(),
                    uncertainty_status: "stated".into(),
                    synthetic: true,
                    source: Source::Fixture(format!("fixtures/{id}.toml")),
                    estimator: None,
                    window_c: None,
                    rows: Vec::new(),
                    compiled_keys: Vec::new(),
                    rights_source: None,
                },
                digest: "b3:0000000000000000000000000000000000000000000000000000000000000000"
                    .into(),
                under: "spec_hash",
                documents: Vec::new(),
            })
            .collect()
    }

    const VALID_FIXTURE: &str = r#"
schema_version = "fchem.journey-identity-fixture.v1"

[[ref]]
ingredient = "sample-diol"
case = "polymer"
bigsmiles = "{[][<]OCCCCO[<],[>]C(=O)CCCCC(=O)[>];[>][H][]}"
architecture = "linear"
mwd = "number:flory-schulz:mn=2000:mw=3900"
expect = "FCHEM-ID-MISSING-AXIS"

[[ref]]
ingredient = "sample-triol"
case = "molecule"
smiles = "CCC(CO)(CO)CO"
expect = "molecule"
"#;

    #[test]
    fn verify_identity_fixture_honest_accepts_valid_polymer_and_molecule() {
        let cards = sample_resolved(&["sample-diol", "sample-triol"]);
        let counts = verify_identity_fixture(VALID_FIXTURE.as_bytes(), &cards)
            .expect("valid identity fixture passes");
        assert_eq!(counts, (1, 1));
    }

    #[test]
    fn verify_identity_fixture_planted_defects_are_rejected() {
        let cards = sample_resolved(&["sample-diol", "sample-triol"]);

        // Wrong schema_version
        let bad_schema = VALID_FIXTURE.replace(
            "fchem.journey-identity-fixture.v1",
            "fchem.journey-identity-fixture.v99",
        );
        assert!(matches!(
            verify_identity_fixture(bad_schema.as_bytes(), &cards),
            Err(NotIdentified::Failed(msg)) if msg.contains("schema_version")
        ));

        // Unlisted ingredient
        let bad_ing = VALID_FIXTURE.replace("sample-diol", "unknown-diol");
        assert!(matches!(
            verify_identity_fixture(bad_ing.as_bytes(), &cards),
            Err(NotIdentified::Failed(msg)) if msg.contains("not among the profile's cards")
        ));

        // Unknown case
        let bad_case = VALID_FIXTURE.replace("case = \"molecule\"", "case = \"crystal\"");
        assert!(matches!(
            verify_identity_fixture(bad_case.as_bytes(), &cards),
            Err(NotIdentified::Failed(msg)) if msg.contains("unsupported case")
        ));

        // Unknown key on [[ref]]
        let bad_key = format!("{VALID_FIXTURE}bogus_key = \"x\"\n");
        assert!(matches!(
            verify_identity_fixture(bad_key.as_bytes(), &cards),
            Err(NotIdentified::Failed(msg)) if msg.contains("unknown key `bogus_key`")
        ));

        // Duplicate mn= in MWD
        let dup_mn = VALID_FIXTURE.replace(
            "number:flory-schulz:mn=2000:mw=3900",
            "number:flory-schulz:mn=2000:mn=3900",
        );
        assert!(matches!(
            verify_identity_fixture(dup_mn.as_bytes(), &cards),
            Err(NotIdentified::Failed(msg)) if msg.contains("duplicate `mn=`")
        ));

        // Trailing MWD segment
        let extra_seg = VALID_FIXTURE.replace(
            "number:flory-schulz:mn=2000:mw=3900",
            "number:flory-schulz:mn=2000:mw=3900:extra=1",
        );
        assert!(matches!(
            verify_identity_fixture(extra_seg.as_bytes(), &cards),
            Err(NotIdentified::Failed(msg)) if msg.contains("must be `number:flory-schulz:mn=<r>:mw=<r>`")
        ));

        // Mw < Mn refuses with canonical FCHEM-IO-MWD-INVALID
        let inv_mwd = VALID_FIXTURE.replace("mn=2000:mw=3900", "mn=4000:mw=2000");
        assert!(matches!(
            verify_identity_fixture(inv_mwd.as_bytes(), &cards),
            Err(NotIdentified::Refused { by: "fchem-polymer", ref code, .. })
                if code == "FCHEM-IO-MWD-INVALID"
        ));

        // Malformed BigSMILES refuses with canonical FCHEM-IO-BIGSMILES-DESC
        let bad_bs = VALID_FIXTURE.replace(
            "{[][<]OCCCCO[<],[>]C(=O)CCCCC(=O)[>];[>][H][]}",
            "not-bigsmiles",
        );
        assert!(matches!(
            verify_identity_fixture(bad_bs.as_bytes(), &cards),
            Err(NotIdentified::Refused { by: "fchem-polymer", ref code, .. })
                if code == "FCHEM-IO-BIGSMILES-DESC"
        ));

        // Malformed molecule SMILES refuses via fchem-molgraph with a canonical FCHEM-* code
        let bad_smiles = VALID_FIXTURE.replace("CCC(CO)(CO)CO", "NOT-A-VALID-SMILES@@@");
        assert!(matches!(
            verify_identity_fixture(bad_smiles.as_bytes(), &cards),
            Err(NotIdentified::Refused { by: "fchem-molgraph", ref code, .. })
                if code.starts_with("FCHEM-")
        ));

        // Unsupported expect value is rejected
        let bad_expect = VALID_FIXTURE.replace("expect = \"molecule\"", "expect = \"bogus\"");
        assert!(matches!(
            verify_identity_fixture(bad_expect.as_bytes(), &cards),
            Err(NotIdentified::Failed(msg)) if msg.contains("unsupported expect")
        ));
    }
}
