//! BD-043.07: e2e checks `J0-network`/identity (J-B-01) and `J0-touch`/identity (J-A-01): the identity stage hashes
//! every ingredient reference into an identity record, opaque grades included (§31.1: "structure may stay hidden"),
//! and reports a stage outcome from the journey's allowed set; structure resolution is a separate non-stage check.
//!
//! Inputs are the bead-owned fixtures `data/journeys/<dir>/fixtures/identity.toml` and the journeys'
//! `ingredients.toml` (BD-018's layout). Every listed ingredient must have exactly one reference and every reference
//! must name a listed ingredient. Molecules are read and hashed by `fchem-molgraph`; a polymer is a `PolymerSpec` built
//! by `fchem-polymer` from the row's BigSMILES, architecture and MWD (its `PolymerSpecId`); the PCM capsule is §31.1's
//! `IngredientRef::PcmSubassembly { core, shell, core_mass_fraction }`; an opaque grade (or the capsule's shell) is
//! built from its fixture row's supplier, grade, spec revision and spec document, and the card's licence tier, each
//! required (a missing field refuses, nothing is defaulted). Per reference the test writes one journey line (stage `identity`, outcome `Evaluated`, the identity
//! record id) and one non-stage line (`identity/structure-resolution/<ingredient>`, outcome `PASS` when
//! `ResolveStructure::resolve` gives the fixture's `expect`: a `StructureRef` kind, `FCHEM-ID-UNKNOWN-COMPOSITION` for
//! an opaque grade, or `FCHEM-ID-MISSING-AXIS` for a polymer spec or capsule subassembly, which §30.2 gives no structure
//! kind; fail-closed).
//!
//! Green proves: both journeys' identity stages hash every reference into the store and report only outcomes in the
//! stage's M0 allowed set read from `journey.toml`; structure resolution gives the expected kind or code for every
//! reference; the log lines pass the §56.0 schema rules; a second run gives the same records apart from `ts`, `run`
//! and `elapsed_ms`; a fixture row missing an opaque-grade field, or with a blank one or an unknown tier, is refused.
//! Green does NOT prove: the stage's `formulation_id` output (BD-041/BD-065/BD-067), that the FSRI row's
//! `spec_doc` digest equals FrankenSim's manifest at the pinned rev (the file is not in this repo; it was computed
//! with b3sum when the fixture was written), or `crates_exercised` (G-SUB-06 is checked on BD-065's receipt; this
//! crate was created 2026-11-30).

mod support;

use fchem_elements::{Rational, RationalInterval};
use fchem_molgraph::{MoleculeId, read_smiles};
use fchem_polymer::{
    Architecture, MolarMass, Moments, Mwd, MwdBasis, MwdForm, ParametricFamily, parse_bigsmiles,
};
use fchem_registry::{
    IngredientRef, LicenseTier, OpaqueGrade, RecordStore, ResolveStructure, SpecRevisionRef,
    Supplier,
};
use fs_blake3::ContentHash;
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Budget, LogLine, b3};

const BEAD: &str = "BD-043.07";
const CRATE_CREATED: &str = "2026-11-30";

struct Journey {
    id: &'static str,
    fixture: &'static str,
    ingredients: &'static str,
    spec: &'static str,
}

const NETWORK: Journey = Journey {
    id: "J-B-01",
    fixture: include_str!("../../../data/journeys/j-b-01-network/fixtures/identity.toml"),
    ingredients: include_str!("../../../data/journeys/j-b-01-network/ingredients.toml"),
    spec: include_str!("../../../data/journeys/j-b-01-network/journey.toml"),
};

const TOUCH: Journey = Journey {
    id: "J-A-01",
    fixture: include_str!("../../../data/journeys/j-a-01-touch/fixtures/identity.toml"),
    ingredients: include_str!("../../../data/journeys/j-a-01-touch/ingredients.toml"),
    spec: include_str!("../../../data/journeys/j-a-01-touch/journey.toml"),
};

type Table = BTreeMap<String, String>;

/// The TOML subset these files use: comments, `[name]`/`[[name]]` headers, `key = "string"` or `key = bare`.
fn tables(text: &str) -> (Table, Vec<(String, Table)>) {
    let (mut top, mut tables) = (Table::new(), Vec::<(String, Table)>::new());
    let mut in_single = false;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if let Some(name) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
            tables.push((name.to_owned(), Table::new()));
            in_single = false;
        } else if line.starts_with('[') {
            in_single = true;
        } else if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or(value);
            let target = match tables.last_mut() {
                _ if in_single => continue,
                Some((_, table)) => table,
                None => &mut top,
            };
            assert!(
                target
                    .insert(key.trim().to_owned(), value.to_owned())
                    .is_none(),
                "duplicate key in {line}"
            );
        }
    }
    (top, tables)
}

fn per_run_budget(spec: &str) -> Budget {
    let get = |key: &str| -> u32 {
        spec.lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix(key)
                    .and_then(|r| r.trim().strip_prefix('='))
            })
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or_else(|| panic!("journey.toml has no {key}"))
    };
    (
        get("per_run_wall_s"),
        get("per_run_rss_mib"),
        get("per_run_cores"),
    )
}

fn molecule_id(ingredient: &str, smiles: &str) -> Result<(MoleculeId, usize), String> {
    let molecule =
        read_smiles(smiles).map_err(|r| format!("{ingredient}: SMILES {smiles}: {r:?}"))?;
    let sites = molecule.graph().attachment_sites().len();
    let id = MoleculeId::of(&molecule).map_err(|r| format!("{ingredient}: {r:?}"))?;
    Ok((id, sites))
}

fn rational(text: &str) -> Result<Rational, String> {
    let (n, d) = text
        .split_once('/')
        .ok_or("core_mass_fraction is not n/d")?;
    let n = n.parse().map_err(|e| format!("{text}: {e}"))?;
    let d = d.parse().map_err(|e| format!("{text}: {e}"))?;
    Rational::new(n, d).map_err(|r| format!("{text}: {r:?}"))
}

/// The raw text of the `[[ingredient]]` block whose `id` is `ingredient`: a synthetic card is its grade's spec.
fn card_block<'a>(ingredients: &'a str, ingredient: &str) -> Result<&'a str, String> {
    let wanted = format!("id = \"{ingredient}\"");
    let mut found = ingredients
        .split("[[ingredient]]")
        .skip(1)
        .filter(|block| block.lines().any(|l| l.trim() == wanted));
    match (found.next(), found.next()) {
        (Some(block), None) => Ok(block),
        (None, _) => Err(format!("{ingredient}: no [[ingredient]] card")),
        (Some(_), Some(_)) => Err(format!("{ingredient}: two [[ingredient]] cards")),
    }
}

fn digest(text: &str) -> Result<ContentHash, String> {
    let hex = text
        .strip_prefix("b3:")
        .filter(|h| {
            h.len() == 64
                && h.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .ok_or_else(|| format!("spec_doc {text:?} is neither `card` nor b3:<64 lowercase hex>"))?;
    let mut bytes = [0u8; 32];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|e| e.to_string())?;
    }
    Ok(ContentHash(bytes))
}

/// An opaque grade from the row's `<prefix>supplier`, `<prefix>grade`, `<prefix>spec_revision` and `<prefix>spec_doc`
/// fields and the card's licence tier; every field is required.
fn opaque_grade(
    ingredient: &str,
    prefix: &str,
    row: &Table,
    card: &Table,
    ingredients: &str,
) -> Result<OpaqueGrade, String> {
    let field = |key: &str| {
        let key = format!("{prefix}{key}");
        row.get(&key)
            .map(String::as_str)
            .ok_or_else(|| format!("{ingredient}: fixture lacks {key}"))
    };
    let supplier = match field("supplier")? {
        "not-named-by-spec" => Supplier::NOT_NAMED_BY_SPEC,
        name => Supplier::named(name).map_err(|r| format!("{ingredient}: {r}"))?,
    };
    let doc_hash = match field("spec_doc")? {
        "card" => fs_blake3::hash_bytes(card_block(ingredients, ingredient)?.as_bytes()),
        stated => {
            field("spec_doc_source")?;
            digest(stated)?
        }
    };
    let tier_name = card
        .get("licence_tier")
        .ok_or_else(|| format!("{ingredient}: card lacks licence_tier"))?;
    let tier = LicenseTier::from_display_name(tier_name)
        .ok_or_else(|| format!("{ingredient}: licence_tier {tier_name:?} is not a §33.2 tier"))?;
    let spec = SpecRevisionRef::new(doc_hash, field("spec_revision")?, tier)
        .map_err(|r| format!("{ingredient}: {r}"))?;
    OpaqueGrade::new(supplier, field("grade")?, spec).map_err(|r| format!("{ingredient}: {r}"))
}

/// A `PolymerSpecId` from the row's `bigsmiles`, `architecture` (`linear` only here) and `mwd`
/// (`number:flory-schulz:mn=<q>:mw=<q>`), each required.
fn polymer_spec(ingredient: &str, row: &Table) -> Result<fchem_polymer::PolymerSpecId, String> {
    let field = |key: &str| {
        row.get(key)
            .map(String::as_str)
            .ok_or_else(|| format!("{ingredient}: fixture lacks {key}"))
    };
    let architecture = match field("architecture")? {
        "linear" => Architecture::Linear,
        other => {
            return Err(format!(
                "{ingredient}: architecture {other:?} is not read here"
            ));
        }
    };
    let mwd_text = field("mwd")?;
    let moment = |name: &str| -> Result<Rational, String> {
        let text = mwd_text
            .split(':')
            .find_map(|part| part.strip_prefix(name))
            .ok_or_else(|| format!("{ingredient}: mwd {mwd_text:?} lacks {name}"))?;
        text.parse()
            .map_err(|r| format!("{ingredient}: {text}: {r:?}"))
    };
    if !mwd_text.starts_with("number:flory-schulz:") {
        return Err(format!(
            "{ingredient}: mwd {mwd_text:?} is not number:flory-schulz"
        ));
    }
    let mwd = Mwd::new(
        MwdBasis::Number,
        MwdForm::Parametric {
            family: ParametricFamily::FlorySchulz,
            moments: Moments::MnMw {
                mn: MolarMass::exact(moment("mn=")?),
                mw: MolarMass::exact(moment("mw=")?),
            },
        },
    )
    .map_err(|e| format!("{ingredient}: {e:?}"))?;
    let spec = parse_bigsmiles(field("bigsmiles")?)
        .map_err(|r| format!("{ingredient}: {r:?}"))?
        .into_spec(architecture, mwd)
        .map_err(|e| format!("{ingredient}: {e:?}"))?;
    Ok(spec.id())
}

/// Build one reference from its fixture row; every field it needs must be present, and nothing is defaulted.
fn ingredient_ref(
    ingredient: &str,
    row: &Table,
    card: &Table,
    ingredients: &str,
) -> Result<IngredientRef, String> {
    let field = |key: &str| {
        row.get(key)
            .map(String::as_str)
            .ok_or_else(|| format!("{ingredient}: fixture lacks {key}"))
    };
    match field("case")? {
        "molecule" => {
            let (id, sites) = molecule_id(ingredient, field("smiles")?)?;
            assert_eq!(sites, 0, "{ingredient}: a molecule has no attachment site");
            Ok(IngredientRef::Molecule(id))
        }
        "polymer" => Ok(IngredientRef::Polymer(polymer_spec(ingredient, row)?)),
        "pcm-subassembly" => {
            let (core, _) = molecule_id(ingredient, field("core_smiles")?)?;
            let shell = opaque_grade(ingredient, "shell_", row, card, ingredients)?;
            let fraction = rational(field("core_mass_fraction")?)?;
            IngredientRef::pcm_subassembly(
                IngredientRef::Molecule(core),
                IngredientRef::OpaqueGrade(shell),
                RationalInterval::point(fraction),
            )
            .map_err(|r| format!("{ingredient}: {r}"))
        }
        "opaque-grade" => {
            opaque_grade(ingredient, "", row, card, ingredients).map(IngredientRef::OpaqueGrade)
        }
        other => Err(format!("{ingredient}: unknown case {other:?}")),
    }
}

/// The stage's allowed outcomes in `phase`, read from `journey.toml`'s `[[stages]]` table named `stage`.
fn allowed(spec: &str, stage: &str, phase: &str) -> Vec<String> {
    let block = spec
        .split("[[stages]]")
        .skip(1)
        .find(|b| b.lines().any(|l| l.trim() == format!("name = \"{stage}\"")))
        .unwrap_or_else(|| panic!("journey.toml has no stage {stage}"));
    let line = block
        .lines()
        .find_map(|l| l.trim().strip_prefix("allowed"))
        .unwrap_or_else(|| panic!("stage {stage} has no allowed set"));
    let after = line
        .split_once(&format!("{phase} = ["))
        .unwrap_or_else(|| panic!("stage {stage} allows nothing in {phase}"))
        .1;
    let list = after.split_once(']').expect("closed list").0;
    list.split(',')
        .map(|v| v.trim().trim_matches('"').to_owned())
        .filter(|v| !v.is_empty())
        .collect()
}

struct Parsed {
    refs: Vec<(String, Table)>,
    cards: BTreeMap<String, Table>,
}

fn parse(journey: &Journey) -> Parsed {
    let (top, refs) = tables(journey.fixture);
    assert_eq!(top.get("journey_id").map(String::as_str), Some(journey.id));
    assert_eq!(top.get("stage").map(String::as_str), Some("identity"));
    assert_eq!(
        top.get("owner_crate").map(String::as_str),
        Some("fchem-registry")
    );
    let (_, cards) = tables(journey.ingredients);
    let cards: BTreeMap<String, Table> = cards
        .into_iter()
        .filter(|(name, _)| name == "ingredient")
        .map(|(_, t)| (t["id"].clone(), t))
        .collect();
    let referenced: Vec<&str> = refs.iter().map(|(_, t)| t["ingredient"].as_str()).collect();
    let mut sorted = referenced.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        referenced.len(),
        "{}: an ingredient has two references",
        journey.id
    );
    assert_eq!(
        sorted,
        cards.keys().map(String::as_str).collect::<Vec<_>>(),
        "{}: references != ingredient cards",
        journey.id
    );
    Parsed { refs, cards }
}

struct Run {
    stage_lines: Vec<String>,
    check_lines: Vec<String>,
    stable: Vec<String>,
}

/// Run one journey's identity stage, then the structure-resolution checks.
fn run(journey: &Journey) -> Run {
    let Parsed { refs, cards } = parse(journey);
    let allowed_m0 = allowed(journey.spec, "identity", "M0");
    let budget = per_run_budget(journey.spec);
    let mut store = RecordStore::new();
    let mut out = Run {
        stage_lines: Vec::new(),
        check_lines: Vec::new(),
        stable: Vec::new(),
    };
    for (_, row) in &refs {
        let started = Instant::now();
        let ingredient = row["ingredient"].as_str();
        let card = &cards[ingredient];
        let reference = ingredient_ref(ingredient, row, card, journey.ingredients)
            .unwrap_or_else(|e| panic!("{}: {e}", journey.id));
        assert_eq!(reference.case(), row["case"], "{ingredient}: case");

        // The identity stage: hash the reference into the store, whatever its case.
        let id = store
            .insert(&reference)
            .unwrap_or_else(|e| panic!("{ingredient}: {e}"));
        assert_eq!(id, reference.id(), "{ingredient}: store id != reference id");
        let back: IngredientRef = store
            .get(&id)
            .unwrap_or_else(|e| panic!("{ingredient}: {e}"))
            .unwrap_or_else(|| panic!("{ingredient}: record not stored"));
        assert_eq!(back, reference, "{ingredient}: record does not read back");
        let outcome = "Evaluated";
        assert!(
            allowed_m0.iter().any(|a| a == outcome),
            "{} identity: {outcome} outside the M0 allowed set {allowed_m0:?}",
            journey.id
        );
        let licence = card["licence_tier"].as_str();
        let mut line = LogLine::check(BEAD, "identity", started);
        line.journey = Some(journey.id);
        line.outcome = outcome;
        line.budget = budget;
        let mut line = line
            .input("fixture", b3(journey.fixture.as_bytes()))
            .input("ingredients", b3(journey.ingredients.as_bytes()))
            .extra("ingredient", support::json_str(ingredient))
            .extra("ingredient_case", support::json_str(reference.case()))
            .extra("ingredient_ref", support::json_str(&reference.display()))
            .extra("ingredient_licence_status", support::json_str(licence))
            .extra("crate_created", support::json_str(CRATE_CREATED));
        if let IngredientRef::OpaqueGrade(grade) = &reference {
            line = line
                .extra(
                    "supplier",
                    grade
                        .supplier()
                        .name()
                        .map_or("null".to_owned(), support::json_str),
                )
                .extra("spec_revision", support::json_str(grade.spec().revision()))
                .extra(
                    "spec_doc",
                    support::json_str(&format!("b3:{}", grade.spec().doc_hash().to_hex())),
                )
                .extra(
                    "spec_tier",
                    support::json_str(grade.spec().tier().display_name()),
                );
        }
        out.stage_lines.push(line.render());
        out.stable
            .push(format!("{ingredient}|{outcome}|{}", reference.display()));

        // Structure resolution: not a stage outcome. An opaque grade has an identity but no structure.
        let started = Instant::now();
        let expect = row["expect"].as_str();
        let (refusal, structure) = match reference.resolve() {
            Ok(sref) => {
                assert_eq!(
                    sref.kind().as_str(),
                    expect,
                    "{} {ingredient}: expected {expect}, got {}",
                    journey.id,
                    sref.kind()
                );
                store
                    .insert(&sref)
                    .unwrap_or_else(|e| panic!("{ingredient}: {e}"));
                (None, Some(sref))
            }
            Err(refusal) => {
                assert_eq!(
                    refusal.code.as_str(),
                    expect,
                    "{} {ingredient}: expected {expect}, got {refusal}",
                    journey.id
                );
                assert!(
                    matches!(
                        (&reference, refusal.code.as_str()),
                        (
                            IngredientRef::OpaqueGrade(_),
                            "FCHEM-ID-UNKNOWN-COMPOSITION"
                        ) | (
                            IngredientRef::Polymer(_) | IngredientRef::PcmSubassembly { .. },
                            "FCHEM-ID-MISSING-AXIS"
                        )
                    ),
                    "{ingredient}: only an opaque grade (UNKNOWN-COMPOSITION) or a case without a §30.2 structure \
                     kind (MISSING-AXIS) may refuse a structure"
                );
                (Some(refusal.code.as_str().to_owned()), None)
            }
        };
        let structure_json =
            structure.map_or("null".to_owned(), |s| support::json_str(&s.display()));
        let kind_json =
            structure.map_or("null".to_owned(), |s| support::json_str(s.kind().as_str()));
        out.stable
            .push(format!("{ingredient}|resolve|{refusal:?}|{structure_json}"));
        let mut line = LogLine::check(
            BEAD,
            format!("identity/structure-resolution/{ingredient}"),
            started,
        );
        line.refusal = refusal;
        out.check_lines.push(
            line.input("fixture", b3(journey.fixture.as_bytes()))
                .input("ingredients", b3(journey.ingredients.as_bytes()))
                .extra("journey_id", support::json_str(journey.id))
                .extra("ingredient", support::json_str(ingredient))
                .extra("ingredient_ref", support::json_str(&reference.display()))
                .extra("expect", support::json_str(expect))
                .extra("structure_ref", structure_json)
                .extra("structure_kind", kind_json)
                .render(),
        );
    }
    out.stable.push(format!("seal|{}", store.seal().to_hex()));
    out
}

#[test]
fn e2e_j0_network_identity_resolves_every_ingredient_ref() {
    let first = run(&NETWORK);
    let second = run(&NETWORK);
    assert_eq!(
        first.stable, second.stable,
        "J-B-01 identity is not reproducible"
    );
    assert_eq!(first.stage_lines.len(), 3);
    assert_eq!(first.check_lines.len(), 3);
    for line in &first.stage_lines {
        assert!(
            line.contains("\"outcome\":\"Evaluated\",\"refusal\":null"),
            "{line}"
        );
    }
    assert!(
        first.check_lines[0].contains("\"outcome\":\"PASS\",\"refusal\":\"FCHEM-ID-MISSING-AXIS\""),
        "the ester diol is a polymer spec, which has no §30.2 structure kind (fail-closed): {}",
        first.check_lines[0]
    );
    for line in &first.check_lines[1..] {
        assert!(
            line.contains("\"outcome\":\"PASS\",\"refusal\":null"),
            "{line}"
        );
    }
    let lines: Vec<String> = first
        .stage_lines
        .into_iter()
        .chain(first.check_lines)
        .collect();
    support::emit("bd-043-07-e2e-j-b-01-identity.jsonl", &lines);
}

#[test]
fn e2e_j0_touch_identity_hashes_opaque_grades_and_refuses_only_their_structure() {
    let first = run(&TOUCH);
    let second = run(&TOUCH);
    assert_eq!(
        first.stable, second.stable,
        "J-A-01 identity is not reproducible"
    );
    assert_eq!(first.stage_lines.len(), 4);
    assert_eq!(first.check_lines.len(), 4);
    for line in &first.stage_lines {
        assert!(
            line.contains("\"journey\":\"J-A-01\"")
                && line.contains("\"outcome\":\"Evaluated\",\"refusal\":null")
                && line.contains("\"ingredient_ref\":\"fchem:ingredient:"),
            "every J-A-01 identity line is Evaluated with an identity record: {line}"
        );
    }
    assert!(
        first.check_lines[0].contains("\"outcome\":\"PASS\",\"refusal\":\"FCHEM-ID-MISSING-AXIS\"")
            && first.check_lines[0].contains("\"structure_kind\":null"),
        "the PCM capsule is a subassembly, which has no §30.2 structure kind (fail-closed): {}",
        first.check_lines[0]
    );
    for line in &first.check_lines[1..3] {
        assert!(
            line.contains("\"journey\":null")
                && line
                    .contains("\"outcome\":\"PASS\",\"refusal\":\"FCHEM-ID-UNKNOWN-COMPOSITION\"")
                && line.contains("\"structure_ref\":null"),
            "an opaque grade's structure must refuse UNKNOWN-COMPOSITION, off the stage: {line}"
        );
    }
    assert!(
        first.check_lines[3].contains("\"outcome\":\"PASS\",\"refusal\":null")
            && first.check_lines[3].contains("\"structure_kind\":\"molecule\""),
        "the MVC-0 card is n-octadecane, a molecule with a structure: {}",
        first.check_lines[3]
    );
    for line in &first.stage_lines[1..3] {
        assert!(
            line.contains("\"supplier\":null"),
            "neither matrix spec names a supplier: {line}"
        );
    }
    assert!(first.stage_lines[1].contains("\"spec_tier\":\"T-OPEN\""));
    assert!(first.stage_lines[2].contains(
        "\"spec_doc\":\"b3:34ded06eaf26148a37030d725ff1f6a4e6fe83f00fe2d383635c54618f66737a\""
    ));
    assert!(first.stage_lines[2].contains("\"spec_tier\":\"T-FACTS\""));
    let lines: Vec<String> = first
        .stage_lines
        .into_iter()
        .chain(first.check_lines)
        .collect();
    support::emit("bd-043-07-e2e-j-a-01-identity.jsonl", &lines);
}

/// Planted negatives on the fixture loader: an opaque-grade row missing any field, or with a blank one, an unknown
/// tier or a malformed digest, is refused; the honest row builds. Identity is sensitive to each field.
#[test]
fn e2e_j0_touch_identity_refuses_an_opaque_grade_row_it_cannot_fill() {
    let Parsed { refs, cards } = parse(&TOUCH);
    let (_, row) = refs
        .iter()
        .find(|(_, r)| r["ingredient"] == "fsri-memory-foam-pad-unconditioned-2022")
        .expect("FSRI row");
    let card = &cards["fsri-memory-foam-pad-unconditioned-2022"];
    let build = |row: &Table, card: &Table| ingredient_ref("fsri", row, card, TOUCH.ingredients);
    let honest = build(row, card).expect("the honest row builds");

    for key in [
        "supplier",
        "grade",
        "spec_revision",
        "spec_doc",
        "spec_doc_source",
    ] {
        let mut planted = row.clone();
        planted.remove(key);
        let err = build(&planted, card).expect_err(key);
        assert!(
            err.contains(&format!("fixture lacks {key}")),
            "{key}: {err}"
        );
    }
    for (key, value, code) in [
        ("supplier", " ", "FCHEM-ID-MISSING-AXIS"),
        ("grade", "", "FCHEM-ID-MISSING-AXIS"),
        ("spec_revision", "  ", "FCHEM-ID-MISSING-AXIS"),
        ("spec_doc", "b3:34DED06E", "neither `card` nor b3"),
    ] {
        let mut planted = row.clone();
        planted.insert(key.to_owned(), value.to_owned());
        let err = build(&planted, card).expect_err(key);
        assert!(err.contains(code), "{key} = {value:?}: {err}");
    }
    let mut no_tier = card.clone();
    no_tier.remove("licence_tier");
    assert!(
        build(row, &no_tier)
            .expect_err("tier")
            .contains("card lacks licence_tier")
    );
    let mut bad_tier = card.clone();
    bad_tier.insert("licence_tier".to_owned(), "t-facts".to_owned());
    assert!(
        build(row, &bad_tier)
            .expect_err("tier")
            .contains("not a §33.2 tier")
    );

    for (key, value) in [
        ("supplier", "a-named-supplier"),
        ("grade", "another-grade"),
        ("spec_revision", "seed-v2"),
        (
            "spec_doc",
            "b3:0000000000000000000000000000000000000000000000000000000000000000",
        ),
    ] {
        let mut changed = row.clone();
        changed.insert(key.to_owned(), value.to_owned());
        let other = build(&changed, card).expect(key);
        assert_ne!(other.id(), honest.id(), "{key} must enter the identity");
    }
    let mut open = card.clone();
    open.insert("licence_tier".to_owned(), "T-OPEN".to_owned());
    assert_ne!(
        build(row, &open).expect("tier").id(),
        honest.id(),
        "the tier must enter the identity"
    );
}

/// The log `git_rev` convention: `FCHEM_GIT_REV` when it is 40 lowercase hex, else the `unrecorded` sentinel; no git
/// call and no panic. Planted: unset, empty, uppercase, short and non-hex values all give the sentinel.
#[test]
fn e2e_log_git_rev_is_the_env_value_or_the_unrecorded_sentinel() {
    let rev = "299281ed5d0123456789abcdef0123456789abcd";
    assert_eq!(support::rev_or_sentinel(Some(rev)), rev);
    for planted in [
        None,
        Some(""),
        Some("299281ED5D0123456789ABCDEF0123456789ABCD"),
        Some(&rev[..39]),
        Some("299281ed5d0123456789abcdef0123456789abcg"),
        Some("HEAD"),
    ] {
        assert_eq!(
            support::rev_or_sentinel(planted),
            support::UNRECORDED_REV,
            "{planted:?}"
        );
    }
    let live = support::git_rev();
    assert!(
        live == support::UNRECORDED_REV || live.len() == 40,
        "{live}"
    );
}
