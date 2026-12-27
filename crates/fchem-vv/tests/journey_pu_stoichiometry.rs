//! BD-065.03, .04 and .06: the network journey's stage 1 (identity) and stage 2 (exact PU equivalents and index,
//! `Verified` through K-VER) on the checked-in `data/journeys/j-b-01-network`, the rescaling and reordering relations,
//! and the checked-in `transcript.jsonl` against a fresh run. One §56.0 line per case; the journey id is read from
//! the journey's spec.
//!
//! Green does NOT prove: any real batch's OH number or NCO content (the cards are illustrative, §31.5), the cure or
//! the network (stages 3–6 are M1). The checked-in recipe binds both nominal quantities under PU-CONV-1.

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_formulation::Rational;
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::identity::{self, NotIdentified};
use fchem_vv::journey::receipt::{JourneyReceipt, Json, StageRecord};
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::stoichiometry;
use fchem_vv::journey::{StageOutcome, StageVerdict};
use support::{
    Log, Rng, base_seed, case_seed, claims_rows, journey_files, run_profile_with, seed_input,
    take_transcript,
};

const DIR: &str = "j-b-01-network";
const RECIPE: &str = "recipes/network.toml";
const INDEX_ROW: &str = "formulation/sr0-pu-conv-1/commanded-isocyanate-index";
const BALANCE_ROW: &str = "formulation/sr0-pu-conv-1/active-hydrogen-equivalents";
/// §56.0 rule 3 default: 256 seeded cases per relation.
const CASES: u64 = 256;

type Files = BTreeMap<String, Vec<u8>>;

fn r(text: &str) -> Rational {
    text.parse().unwrap_or_else(|e| panic!("`{text}`: {e}"))
}

fn journey_id(files: &Files) -> String {
    JourneySpec::from_bundle(&Bundle::from_files(files.clone()).expect("bundle"))
        .expect("journey spec")
        .id
}

fn not_identified(e: &NotIdentified) -> String {
    match e {
        NotIdentified::Refused { by, code, decides } => {
            format!("Refused by {by}: {code}: {decides}")
        }
        NotIdentified::Failed(why) => format!("Failed: {why}"),
    }
}

fn stage<'a>(receipt: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    receipt
        .stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no stage `{name}`"))
}

fn run(files: &Files, bead: &str) -> fchem_vv::journey::entry::Executed {
    run_profile_with(
        files.clone(),
        None,
        None,
        Some(bead),
        &fchem_vv::journey::stages::library(),
    )
}

fn line(
    bead: &str,
    stage: &str,
    krate: &str,
    journey: &str,
    outcome: &'static str,
    t: Instant,
) -> LogLine {
    LogLine::check(bead, stage, t)
        .journey(journey, krate)
        .outcome(outcome)
}

/// BD-065.03 unit: stage 1 resolves the three catalogue cards (T-OPEN, stated) to a `FormulationId`; stage 2's index
/// is `100·(m_B/EW_NCO)/Σeq` exactly (EW_NCO = 4 201.7/21.8), not the declared target, and each of the four quantities
/// (balance and index, nominal and range) is `Verified` through K-VER, the nominal inside the range.
#[test]
fn stage_two_gives_the_exact_index_and_balance_verified_through_kver() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let mut log = Log::new("bd065_03_stoichiometry.jsonl");
    let t = Instant::now();
    let found =
        identity::identify(&get, None, None).unwrap_or_else(|e| panic!("{}", not_identified(&e)));
    assert_eq!(found.cards.len(), 3);
    for c in &found.cards {
        assert_eq!(
            (
                c.under,
                c.card.licence_tier.as_str(),
                c.card.derived_status()
            ),
            ("spec_hash", "T-OPEN", "stated")
        );
    }
    let fid = found.compiled.spec.id().display();
    log.push(
        line(
            "BD-065.03",
            "identity",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input("ingredients.toml", b3(&files["ingredients.toml"]))
        .input(RECIPE, b3(&files[RECIPE]))
        .extra("formulation_id", json_str(&fid)),
    );

    let t = Instant::now();
    let s = stoichiometry::stoichiometry(
        &found.compiled,
        found.compiled.spec.id().content_hash().0,
        [5; 32],
    )
    .unwrap_or_else(|e| panic!("{}", not_identified(&e)));
    assert_eq!(s.isocyanate, ("hdi_trimer".to_owned(), r("4153/100")));
    // Compute the two OH contributions and divalent water independently of the compiled balance.
    let hydroxyl = r("70")
        .checked_mul(r("112"))
        .unwrap()
        .checked_add(r("10").checked_mul(r("330")).unwrap())
        .unwrap()
        .checked_div(r("56105"))
        .unwrap();
    let water = r("6/100")
        .checked_mul(r("2"))
        .unwrap()
        .checked_div(r("18015/1000"))
        .unwrap();
    let equivalents = hydroxyl.checked_add(water).unwrap();
    assert_eq!(s.equivalents.nominal, equivalents);
    let ew_nco = r("42017/10").checked_div(r("109/5")).expect("EW_NCO");
    let by_hand = r("100")
        .checked_mul(s.isocyanate.1.checked_div(ew_nco).expect("eq NCO"))
        .and_then(|x| x.checked_div(equivalents))
        .expect("index");
    assert_eq!(
        s.index.nominal, by_hand,
        "100 (m_B / EW_NCO) / sum of active-H equivalents"
    );
    assert_ne!(
        s.index.nominal,
        r("105"),
        "the commanded dose's index, not the target echoed"
    );
    for (what, q) in [("index", &s.index), ("balance", &s.equivalents)] {
        assert!(
            q.range.0 <= q.nominal && q.nominal <= q.range.1,
            "{what}: nominal outside the range"
        );
        // §45.5 rule 3 (PD-483): the exact nominal is ExactValue; the datasheet-range interval is CertifiedEnclosure.
        assert_eq!(
            (q.admitted_nominal().semantics(), q.admitted_range().semantics()),
            ("ExactValue", "CertifiedEnclosure"),
            "{what}"
        );
        for a in [&q.admitted_nominal(), &q.admitted_range()] {
            assert_eq!(a.colour(), "Verified", "{what}");
            assert!(
                a.policy().starts_with("b3:") && !a.receipt().is_empty(),
                "{what}"
            );
        }
    }
    log.push(
        line(
            "BD-065.03",
            "stoichiometry",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input(RECIPE, b3(&files[RECIPE]))
        .colour(Some("Verified"))
        .and_then(|l| l.policy(Some(s.index.admitted_nominal().policy())))
        .expect("log line")
        .extra("nco_oh_index", json_str(&s.index.nominal.to_string()))
        .extra(
            "exact_equivalents_balance",
            json_str(&s.equivalents.nominal.to_string()),
        )
        .extra("kver_receipt", json_str(s.index.admitted_nominal().receipt())),
    );
    log.finish();
}

#[test]
fn every_coating_admission_is_addressable_and_a_revocation_withdraws_the_joint_statement() {
    use fchem_vv::journey::invalidation::{
        Derivation, EventKind, EventRegister, InvalidationEvent,
    };
    use fchem_vv::journey::ratchet;

    const BEAD: &str = "BD-027.09";
    const CODE: &str = "FCHEM-CLM-NO-ADMISSION";
    let files = journey_files(DIR);
    let bundle = Bundle::from_files(files.clone()).expect("bundle");
    let spec = JourneySpec::from_bundle(&bundle).expect("spec");
    let before = run(&files, BEAD).receipt;
    let active = stage(&before, "stoichiometry");
    assert_eq!(active.verdict, StageVerdict::Green);
    let mut seen = std::collections::BTreeSet::new();
    let mut log = Log::new("bd027_09_revocation.jsonl");
    for key in [
        "kver_receipt",
        "index_range_receipt",
        "balance_receipt",
        "balance_range_receipt",
    ] {
        let t = Instant::now();
        let target = active
            .produced
            .iter()
            .find(|p| p.key == key)
            .and_then(|p| p.value.clone())
            .expect(key);
        assert!(seen.insert(target.clone()), "duplicate receipt for {key}");
        let event = InvalidationEvent {
            version: 1,
            kind: EventKind::Revocation,
            target: target.clone(),
            superseded: None,
            author: "coating-fixture".into(),
            reviewer: "admission-fixture".into(),
            rationale: format!("Withdraw the illustrative coating admission {key}"),
            derives: Derivation::Refuse(CODE.into()),
        };
        let mut events = EventRegister::new();
        let id = events.offer(&event.encode()).expect("valid revocation");
        let derived = ratchet::derive(&spec.stages, &bundle, &before.stages, &events);
        assert_eq!(derived.len(), 1, "{key}");
        assert_eq!(derived[0].roots, ["stoichiometry".to_owned()].into());
        let after = support::run_profile_under(
            files.clone(),
            None,
            None,
            Some(BEAD),
            &fchem_vv::journey::stages::library(),
            ratchet::invalidations(&spec.stages, &derived),
            events,
        )
        .receipt;
        assert_eq!(stage(&after, "identity").verdict, StageVerdict::Green);
        let withdrawn = stage(&after, "stoichiometry");
        assert!(
            matches!(&withdrawn.outcome, StageOutcome::Refused { code, decides }
            if code == CODE && decides.contains(&id) && decides.contains(&target)),
            "{key}: {:?}",
            withdrawn.outcome
        );
        assert!(withdrawn.produced.is_empty());
        assert!(withdrawn.claim_colour.is_none() && withdrawn.admission_policy.is_none());
        assert!(
            after.stages[2..]
                .iter()
                .all(|s| matches!(s.outcome, StageOutcome::Absent { .. }))
        );
        log.push(
            line(BEAD, "stoichiometry", "fchem-admit", &spec.id, "Refused", t)
                .input(RECIPE, b3(&files[RECIPE]))
                .input("event", b3(event.encode().as_bytes()))
                .extra("revoked_key", json_str(key))
                .refusal(Some(CODE)),
        );
    }
    log.finish();
}

fn variant(files: &Files, edits: &[(&str, &str)]) -> Files {
    let mut text = String::from_utf8(files[RECIPE].clone()).expect("utf-8");
    for (from, to) in edits {
        assert_eq!(text.matches(from).count(), 1, "`{from}` once in {RECIPE}");
        text = text.replace(from, to);
    }
    let mut out = files.clone();
    out.insert(RECIPE.into(), text.into_bytes());
    out
}

/// The commanded dose's index of `files` (K-VER-admitted) and the admission policy.
fn compile_index(files: &Files) -> Result<(Rational, String), NotIdentified> {
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let (_, compiled) = identity::compile(&get, None)?;
    let s = stoichiometry::stoichiometry(&compiled, compiled.spec.id().content_hash().0, [6; 32])?;
    assert_eq!(s.index.admitted_nominal().colour(), "Verified");
    Ok((s.index.nominal, s.index.admitted_nominal().policy().to_owned()))
}

/// `x` rounds to `tenths / 10` at one decimal: |x - tenths/10| < 1/20.
fn rounds_to(x: Rational, tenths: i64) -> bool {
    let at = Rational::integer(i128::from(tenths))
        .checked_div(r("10"))
        .expect("tenths");
    let half = r("1/20");
    at.checked_sub(half).is_ok_and(|lo| lo <= x) && at.checked_add(half).is_ok_and(|hi| x < hi)
}

/// BD-065.03 unit, §31.5: the 40.18 g dose an agent picks ignoring water has index 105 on the dry recipe (water declared
/// `"0"`) but 101.6 on the recipe with its 0.06 g of water; water moves the index by 3.4 points. Both indices equal the
/// hand-derived exact rationals (eq OH = m·OHv/56 105, eq water = m/9.0075, EW_NCO = 4 201.7/21.8) and are K-VER
/// `Verified`. Planted: dropping the water slot, `count_water = false` with water present, or a diol OH range with no
/// labelled nominal refuses `FCHEM-CLM-UNSTATED-UNCERTAINTY` (an omitted water slot is not a dry declaration, §31.7;
/// unstated is never strengthened, §13.5).
///
/// Green does NOT prove any real batch's water content or that 0.06 g is the participating moisture.
#[test]
fn water_moves_the_index_three_point_four_and_cannot_be_dropped() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd065_03_water.jsonl");
    let t = Instant::now();
    let dose = ("amount = \"41.53\"", "amount = \"40.18\"");
    let wet = variant(&files, &[dose]);
    let dry = variant(&files, &[dose, ("amount = \"0.06\"", "amount = \"0\"")]);
    let ew_nco = r("42017/10").checked_div(r("109/5")).expect("EW_NCO");
    let eq_oh = r("7840/56105").checked_add(r("3300/56105")).expect("eq OH");
    let eq_water = r("0.06").checked_div(r("9.0075")).expect("eq water");
    let by_hand = |eq: Rational| {
        r("100")
            .checked_mul(r("40.18").checked_div(ew_nco).expect("eq NCO"))
            .and_then(|x| x.checked_div(eq))
            .expect("index")
    };
    let (wet_index, policy) =
        compile_index(&wet).unwrap_or_else(|e| panic!("wet: {}", not_identified(&e)));
    let (dry_index, _) =
        compile_index(&dry).unwrap_or_else(|e| panic!("dry: {}", not_identified(&e)));
    assert_eq!(dry_index, by_hand(eq_oh), "dry: 100 (m_B/EW_NCO) / eq OH");
    assert_eq!(
        wet_index,
        by_hand(eq_oh.checked_add(eq_water).expect("eq")),
        "wet: 100 (m_B/EW_NCO) / (eq OH + eq water)"
    );
    let shift = dry_index.checked_sub(wet_index).expect("shift");
    assert!(
        rounds_to(dry_index, 1050) && rounds_to(wet_index, 1016) && rounds_to(shift, 34),
        "§31.5 states 105, 101.6 and a 3.4-point shift; observed {dry_index}, {wet_index}, {shift}"
    );
    for (case, edits) in [
        (
            "water slot dropped",
            vec![(
                "  { name = \"water\", role = \"water\", package = \"A\", amount = \"0.06\" },\n",
                "",
            )],
        ),
        (
            "count_water false",
            vec![("count_water = true", "count_water = false")],
        ),
        // §13.5 weakest wins: a datasheet OH range with no labelled nominal is unstated, never a Verified index.
        ("diol OH nominal unstated", vec![(", nominal = 112", "")]),
    ] {
        match compile_index(&variant(&files, &edits)) {
            Err(NotIdentified::Refused { by, code, .. }) => {
                assert_eq!(
                    (by, code.as_str()),
                    ("fchem-formulation", "FCHEM-CLM-UNSTATED-UNCERTAINTY"),
                    "{case}"
                );
            }
            Err(other) => panic!("{case}: expected a refusal, got {}", not_identified(&other)),
            Ok((index, _)) => {
                panic!("{case}: compiled to index {index}; water was dropped silently")
            }
        }
    }
    log.push(
        line(
            "BD-065.03",
            "stoichiometry/water",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input("wet", b3(&wet[RECIPE]))
        .input("dry", b3(&dry[RECIPE]))
        .colour(Some("Verified"))
        .and_then(|l| l.policy(Some(&policy)))
        .expect("log line")
        .extra("index_dry", json_str(&dry_index.to_string()))
        .extra("index_wet", json_str(&wet_index.to_string())),
    );
    log.finish();
}

/// BD-065.03 unit: a dose whose exact equivalents overflow `i128` refuses `FCHEM-NUM-OVERFLOW` with no rounding
/// fallback, through the compiler and through the runner (no index produced).
#[test]
fn an_i128_overflowing_network_recipe_refuses_num_overflow() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd065_03_overflow.jsonl");
    let t = Instant::now();
    // 2^127 - 1 (prime) and 2^126 + 1: the exact sum's denominator is their product, beyond i128.
    let planted = variant(
        &files,
        &[
            (
                "amount = \"70\"",
                "amount = \"1/170141183460469231731687303715884105727\"",
            ),
            (
                "amount = \"10\"",
                "amount = \"1/85070591730234615865843651857942052865\"",
            ),
        ],
    );
    match compile_index(&planted) {
        Err(NotIdentified::Refused { code, .. }) => assert_eq!(code, "FCHEM-NUM-OVERFLOW"),
        Err(other) => panic!(
            "expected FCHEM-NUM-OVERFLOW, got {}",
            not_identified(&other)
        ),
        Ok((index, _)) => panic!("an i128-overflowing recipe gave index {index}"),
    }
    let receipt = run(&planted, "BD-065.03").receipt;
    let refused = receipt
        .stages
        .iter()
        .find_map(|s| s.outcome.refusal().map(|c| (s.name.clone(), c.to_owned())));
    assert_eq!(
        refused.as_ref().map(|(_, c)| c.as_str()),
        Some("FCHEM-NUM-OVERFLOW"),
        "{:?}",
        receipt
            .stages
            .iter()
            .map(|s| (&s.name, &s.outcome))
            .collect::<Vec<_>>()
    );
    assert!(
        receipt
            .stages
            .iter()
            .flat_map(|s| &s.produced)
            .all(|p| p.key != "nco_oh_index"),
        "no stage may produce a rounded index"
    );
    log.push(
        line(
            "BD-065.03",
            "stoichiometry/overflow",
            "fchem-formulation",
            &id,
            "Refused",
            t,
        )
        .input(RECIPE, b3(&planted[RECIPE]))
        .refusal(Some("FCHEM-NUM-OVERFLOW")),
    );
    log.finish();
}

/// `text` with the first occurrence of `from` replaced by `to` (which must occur).
fn replace_first(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "`{from}`");
    text.replacen(from, to, 1)
}

/// BD-065.03 "r computed from the cards" (§39.11 stage 1: the catalogue cards carry the OH number and NCO %): every OH
/// number and NCO content the recipe computes with is its card's own row, nominal and range. Planted (each card edit
/// re-cited as the recipe slot's spec, so the hash still binds card and slot): the diol card's OH number moved to 120,
/// its half-width narrowed to 1/56, the trimer card's NCO row made `unstated`, and that row dropped. Each is refused at
/// stage 1 naming the slot and the property; before this check every one loaded and stage 2 computed the index from
/// the recipe's figures, which no card carried. Honest: the checked-in cards agree with the recipe.
///
/// Green does NOT prove the card values are any supplier's (they are §31.5's illustrative ones).
#[test]
fn stage_one_refuses_a_recipe_value_that_is_not_the_cards() {
    const DIOL: &str = "cards/illustrative-ester-diol.toml";
    const TRIMER: &str = "cards/illustrative-hdi-trimer.toml";
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd065_03_card_values.jsonl");
    let t = Instant::now();
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    identity::identify(&get, None, None)
        .unwrap_or_else(|e| panic!("honest: {}", not_identified(&e)));
    log.push(
        line(
            "BD-065.03",
            "identity/card-values/honest",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input(RECIPE, b3(&files[RECIPE]))
        .input(DIOL, b3(&files[DIOL]))
        .input(TRIMER, b3(&files[TRIMER])),
    );
    let spec_of = |bytes: &[u8]| format!("blake3:{}", fs_blake3::hash_bytes(bytes).to_hex());
    let text = |p: &str| String::from_utf8(files[p].clone()).expect("utf-8");
    let nco_row = "[[row]]\nproperty = \"nco_content\"\nvalue = \"109/5\"\nunit = \"%\"\nuncertainty = \"stated\"\n\
                   rel_half_width = \"3/218\"\n\n";
    let duplicate_nco_row = format!("{nco_row}{nco_row}");
    for (case, card, from, to, slot, property, status) in [
        (
            "diol OH moved",
            DIOL,
            "value = \"112\"",
            "value = \"120\"",
            "polyester_diol",
            "oh_number",
            None,
        ),
        (
            "diol OH range narrowed",
            DIOL,
            "rel_half_width = \"1/28\"",
            "rel_half_width = \"1/56\"",
            "polyester_diol",
            "oh_number",
            None,
        ),
        (
            "trimer NCO unstated",
            TRIMER,
            "uncertainty = \"stated\"\nrel_half_width = \"3/218\"",
            "uncertainty = \"unstated\"",
            "hdi_trimer",
            "nco_content",
            Some("mixed"),
        ),
        (
            "trimer NCO row dropped",
            TRIMER,
            nco_row,
            "",
            "hdi_trimer",
            "nco_content",
            None,
        ),
        (
            "diol OH unit changed to K",
            DIOL,
            "unit = \"mg KOH/g\"",
            "unit = \"K\"",
            "polyester_diol",
            "oh_number",
            None,
        ),
        (
            "trimer NCO unit changed to fraction",
            TRIMER,
            "unit = \"%\"",
            "unit = \"fraction\"",
            "hdi_trimer",
            "nco_content",
            None,
        ),
        (
            "trimer equivalent weight unit changed to g",
            TRIMER,
            "unit = \"g/eq\"",
            "unit = \"g\"",
            "hdi_trimer",
            "equivalent_weight",
            None,
        ),
        (
            "diol OH negative half-width",
            DIOL,
            "rel_half_width = \"1/28\"",
            "rel_half_width = \"-1/28\"",
            "polyester_diol",
            "oh_number",
            None,
        ),
        (
            "trimer duplicated NCO property",
            TRIMER,
            nco_row,
            duplicate_nco_row.as_str(),
            "hdi_trimer",
            "nco_content",
            None,
        ),
    ] {
        let t = Instant::now();
        let original = text(card);
        let planted = replace_first(&original, from, to);
        let mut f = files.clone();
        f.insert(
            RECIPE.into(),
            replace_first(
                &text(RECIPE),
                &spec_of(original.as_bytes()),
                &spec_of(planted.as_bytes()),
            )
            .into_bytes(),
        );
        f.insert(card.into(), planted.into_bytes());
        if let Some(status) = status {
            // The listing follows its rows, so the card loads and reaches the value check.
            let anchor = "id = \"illustrative-hdi-trimer\"";
            let listing = text("ingredients.toml");
            let at = listing.find(anchor).expect("trimer listing");
            let (head, rest) = listing.split_at(at);
            let rest = replace_first(
                rest,
                "uncertainty_status = \"stated\"",
                &format!("uncertainty_status = \"{status}\""),
            );
            f.insert(
                "ingredients.toml".into(),
                format!("{head}{rest}").into_bytes(),
            );
        }
        let get = |p: &str| f.get(p).map(Vec::as_slice);
        let why = match identity::identify(&get, None, None) {
            Err(NotIdentified::Failed(why)) => why,
            Err(other) => panic!("{case}: expected Failed, got {}", not_identified(&other)),
            Ok(_) => panic!("{case}: a recipe value its card does not carry loaded"),
        };
        assert!(
            why.contains(&format!("slot `{slot}`")) && why.contains(property),
            "{case}: the refusal must name the slot and the property: {why}"
        );
        log.push(
            line(
                "BD-065.03",
                "identity/card-values/planted",
                "fchem-formulation",
                &id,
                "Failed",
                t,
            )
            .input(RECIPE, b3(&f[RECIPE]))
            .input(card, b3(&f[card]))
            .extra("case", json_str(case))
            .extra("refusal_reason", json_str(&why)),
        );
    }
    log.finish();
}

const TIER: &str = "licence_tier = \"T-OPEN\"\n";

/// `text` without the first licence-tier line after `anchor`.
fn drop_tier_after(text: &str, anchor: &str) -> String {
    let at = text.find(anchor).unwrap_or_else(|| panic!("`{anchor}`"));
    let tier = at + text[at..].find(TIER).expect("a licence_tier line");
    format!("{}{}", &text[..tier], &text[tier + TIER.len()..])
}

/// BD-065.02 failure row "a card without its licence tier: load refused", both ways (§37.2; [U] no §29.6 code, so
/// the refusal names the card). Planted: the triol's tier removed from its `ingredients.toml` listing, or from its card
/// fixture, and stage 1 refuses to load naming the card. Honest: the checked-in files load, every card `T-OPEN`.
///
/// Green does NOT prove the tiers are right for any real supplier grade (the cards are illustrative).
#[test]
fn a_card_without_its_licence_tier_is_refused_at_load() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd065_02_licence_tier.jsonl");
    let t = Instant::now();
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let honest = identity::identify(&get, None, None)
        .unwrap_or_else(|e| panic!("honest: {}", not_identified(&e)));
    assert_eq!(honest.cards.len(), 3);
    assert!(
        honest
            .cards
            .iter()
            .all(|c| c.card.licence_tier.as_str() == "T-OPEN")
    );
    log.push(
        line(
            "BD-065.02",
            "ingredients/honest",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input("ingredients.toml", b3(&files["ingredients.toml"])),
    );
    for (case, path, anchor) in [
        ("listing", "ingredients.toml", "id = \"illustrative-triol\""),
        ("card", "cards/illustrative-triol.toml", ""),
    ] {
        let t = Instant::now();
        let text = String::from_utf8(files[path].clone()).expect("utf-8");
        let mut planted = files.clone();
        planted.insert(path.into(), drop_tier_after(&text, anchor).into_bytes());
        assert_ne!(planted[path], files[path], "{case}: the tier was removed");
        let get = |p: &str| planted.get(p).map(Vec::as_slice);
        let why = match identity::identify(&get, None, None) {
            Err(e) => not_identified(&e),
            Ok(_) => panic!("{case}: a card without its licence tier loaded"),
        };
        assert!(
            why.contains("illustrative-triol") && why.contains("licence_tier"),
            "{case}: the refusal must name the card and the field: {why}"
        );
        log.push(
            line(
                "BD-065.02",
                &format!("ingredients/planted/{case}"),
                "fchem-formulation",
                &id,
                "Failed",
                t,
            )
            .input(path, b3(&planted[path]))
            .extra("refusal_reason", json_str(&why)),
        );
    }
    log.finish();
}

/// The distributed recipe must expose both exact quantities under their own rows.
/// K-VER covers the stated conditions. Stages 3–6 remain absent.
#[test]
fn the_runner_reports_both_stages_and_absent_network_stages() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd065_03_run.jsonl");
    let t = Instant::now();
    let receipt = run(&files, "BD-065.03").receipt;
    let one = stage(&receipt, "identity");
    assert_eq!(
        (&one.outcome, &one.verdict),
        (&StageOutcome::Evaluated, &StageVerdict::Green)
    );
    let two = stage(&receipt, "stoichiometry");
    assert_eq!(two.outcome, StageOutcome::Evaluated, "{:?}", two.verdict);
    assert_eq!(two.claim_colour.as_deref(), Some("Verified"));
    assert!(
        two.admission_policy
            .as_deref()
            .is_some_and(|p| p.starts_with("b3:"))
    );
    let rows = claims_rows();
    assert_eq!(two.verdict, StageVerdict::Green);
    for (key, row, nominal) in [
        ("nco_oh_index", INDEX_ROW, "6100465829017/58101023566"),
        ("exact_equivalents_balance", BALANCE_ROW, "2765596/13476421"),
    ] {
        let p = two.produced.iter().find(|p| p.key == key).expect(key);
        assert!(rows.contains(row), "{row}");
        assert_eq!(p.claims_row.as_deref(), Some(row), "{key}");
        assert_eq!(p.value.as_deref(), Some(nominal), "{key}");
    }
    for s in &receipt.stages[2..] {
        assert!(
            matches!(s.outcome, StageOutcome::Absent { .. }) && s.verdict == StageVerdict::Neither,
            "{}",
            s.name
        );
    }
    for krate in [
        "fchem-formulation",
        "fchem-admit",
        "fchem-formula",
        "fchem-elements",
        "fchem-xcheck",
    ] {
        assert!(receipt.crates_exercised.contains(krate), "{krate}");
    }
    log.push(
        line(
            "BD-065.03",
            "stoichiometry",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input("spec_hash", format!("b3:{}", receipt.spec_hash))
        .colour(two.claim_colour.as_deref())
        .and_then(|l| l.policy(two.admission_policy.as_deref()))
        .expect("log line"),
    );
    log.finish();
}

fn scale(text: &str, p: u64, q: u64) -> String {
    let mut out = text.to_owned();
    for (from, num, den) in [
        ("70", 70, 1),
        ("10", 10, 1),
        ("0.06", 6, 100),
        ("41.53", 4153, 100),
    ] {
        let a = format!("amount = \"{from}\"");
        assert!(out.contains(&a), "{a}");
        out = out.replacen(&a, &format!("amount = \"{}/{}\"", num * p, den * q), 1);
    }
    out
}

/// BD-065.04: exact rescaling of every mass by `p/q` (`p`, `q` in `[1, 10^9]`) keeps the `FormulationId` and the index,
/// and scales the balance by exactly `p/q`; a seeded permutation of the recipe's slot lines and the card listing keeps
/// both. Every case is K-VER-admitted.
#[test]
fn rescaling_and_reordering_keep_the_formulation_id_and_the_index() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let base_found =
        identity::identify(&get, None, None).unwrap_or_else(|e| panic!("{}", not_identified(&e)));
    let base_id = base_found.compiled.spec.id();
    let base =
        stoichiometry::stoichiometry(&base_found.compiled, base_id.content_hash().0, [5; 32])
            .unwrap_or_else(|e| panic!("{}", not_identified(&e)));
    let text = String::from_utf8(files[RECIPE].clone()).expect("utf-8");
    let seed0 = base_seed();
    let mut log = Log::new("bd065_04_metamorphic.jsonl");
    for i in 0..CASES {
        let t = Instant::now();
        let seed = case_seed(seed0, i);
        let mut rng = Rng::new(seed);
        let (p, q) = (
            rng.inclusive(1, 1_000_000_000),
            rng.inclusive(1, 1_000_000_000),
        );
        let mut f = files.clone();
        f.insert(RECIPE.into(), scale(&text, p, q).into_bytes());
        let get = |x: &str| f.get(x).map(Vec::as_slice);
        let fail = |why: &str| format!("seed {seed} factor {p}/{q}: {why}");
        let found = identity::identify(&get, None, None)
            .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        assert_eq!(
            found.compiled.spec.id(),
            base_id,
            "{}",
            fail("FormulationId moved")
        );
        let s = stoichiometry::stoichiometry(&found.compiled, base_id.content_hash().0, [5; 32])
            .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        assert_eq!(
            s.index.nominal,
            base.index.nominal,
            "{}",
            fail("index moved")
        );
        let k = r(&format!("{p}/{q}"));
        assert_eq!(
            Some(s.equivalents.nominal),
            base.equivalents.nominal.checked_mul(k).ok(),
            "{}",
            fail("balance")
        );
        log.push(
            line("BD-065.04", "metamorphic", "fchem-vv", &id, "Evaluated", t)
                .input("seed", seed_input(seed))
                .input(RECIPE, b3(&f[RECIPE]))
                .colour(Some("Verified"))
                .and_then(|l| l.policy(Some(s.index.admitted_nominal().policy())))
                .expect("log line")
                .extra("relation", json_str("rescale"))
                .extra("factor", json_str(&format!("{p}/{q}"))),
        );
    }
    // Reordering: shuffle the recipe's slot entries (each spans its own line or two) and the card listing.
    let slots_at = text.find("slot = [\n").expect("slot array") + "slot = [\n".len();
    let end = text[slots_at..]
        .find("]\n")
        .map(|e| slots_at + e)
        .expect("end");
    let entries: Vec<String> = text[slots_at..end]
        .split("\n  { ")
        .map(|e| {
            e.trim_start_matches("  { ")
                .trim_end_matches('\n')
                .to_owned()
        })
        .collect();
    assert_eq!(entries.len(), 4);
    let ingredients = String::from_utf8(files["ingredients.toml"].clone()).expect("utf-8");
    let (head, blocks) = ingredients
        .split_once("\n[[ingredient]]\n")
        .expect("ingredient blocks");
    let blocks: Vec<&str> = blocks.split("\n[[ingredient]]\n").collect();
    for i in 0..CASES {
        let t = Instant::now();
        let seed = case_seed(seed0 ^ 0x0065_0004, i);
        let mut rng = Rng::new(seed);
        let mut e = entries.clone();
        rng.shuffle(&mut e);
        let recipe = format!(
            "{}  {{ {}\n{}",
            &text[..slots_at],
            e.join("\n  { "),
            &text[end..]
        );
        let mut b = blocks.clone();
        rng.shuffle(&mut b);
        let listing = format!(
            "{head}\n[[ingredient]]\n{}\n",
            b.iter()
                .map(|x| x.trim_end_matches('\n'))
                .collect::<Vec<_>>()
                .join("\n\n[[ingredient]]\n")
        );
        let mut f = files.clone();
        f.insert(RECIPE.into(), recipe.into_bytes());
        f.insert("ingredients.toml".into(), listing.into_bytes());
        let get = |x: &str| f.get(x).map(Vec::as_slice);
        let fail = |why: &str| format!("seed {seed}: {why}");
        let found = identity::identify(&get, None, None)
            .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        assert_eq!(
            found.compiled.spec.id(),
            base_id,
            "{}",
            fail("FormulationId moved")
        );
        let s = stoichiometry::stoichiometry(&found.compiled, base_id.content_hash().0, [5; 32])
            .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        assert_eq!(
            s.index.nominal,
            base.index.nominal,
            "{}",
            fail("index moved")
        );
        log.push(
            line("BD-065.04", "metamorphic", "fchem-vv", &id, "Evaluated", t)
                .input("seed", seed_input(seed))
                .input(RECIPE, b3(&f[RECIPE]))
                .input("ingredients.toml", b3(&f["ingredients.toml"]))
                .extra("relation", json_str("reorder")),
        );
    }
    log.finish();
}

const STABLE: [&str; 9] = [
    "bead", "journey", "stage", "crate", "outcome", "refusal", "colour", "grants", "policy",
];

fn project(line: &str) -> String {
    let Ok(Json::Obj(fields)) = Json::parse(line) else {
        panic!("not a JSON object line: {line}");
    };
    let mut kept: BTreeMap<String, Json> = STABLE
        .iter()
        .map(|k| {
            (
                (*k).to_owned(),
                fields.get(*k).cloned().unwrap_or(Json::Null),
            )
        })
        .collect();
    for extra in [
        "profile",
        "verdict",
        "journey_id",
        "attempts",
        "consumed",
        "counted",
    ] {
        if let Some(v) = fields.get(extra) {
            kept.insert(extra.to_owned(), v.clone());
        }
    }
    if let Some(Json::Obj(inputs)) = fields.get("inputs")
        && let Some(h) = inputs.get("spec_hash")
    {
        kept.insert("inputs.spec_hash".into(), h.clone());
    }
    Json::Obj(kept).render()
}

/// BD-065.06: the checked-in transcript (the §56.0 lines of `cargo xtask journey run <id> --bead BD-065.06`) matches a
/// fresh run on the fields a rerun reproduces (see the BD-067.08 test for the projection); drift fails. The run is over
/// the directory with `transcript.jsonl` empty, the state the transcript was generated from (`support::take_transcript`).
#[test]
fn the_transcript_matches_a_fresh_run() {
    let mut files = journey_files(DIR);
    let text = take_transcript(&mut files);
    let executed = run(&files, "BD-065.06");
    // BD-075.07, check 3: the fresh receipt holds the run's ResourceContract, its charge in each currency and every
    // attempt on the journey's one lineage.
    assert_eq!(executed.receipt.check_resources(), Ok(()));
    let fresh: Vec<String> = executed.lines.iter().map(|l| project(l)).collect();
    let recorded: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(project)
        .collect();
    assert!(!recorded.is_empty(), "transcript.jsonl is empty");
    for (i, (want, got)) in recorded.iter().zip(&fresh).enumerate() {
        assert_eq!(
            got,
            want,
            "transcript line {} drifts from the run (observed, then recorded)",
            i + 1
        );
    }
    assert_eq!(recorded.len(), fresh.len());
}

/// BD-551.05/.06 (G-ID-92's journey-output surface): from a full run of the checked-in journey, stage 2's produced
/// `stoichiometry_admission` text names, for every K-VER value it reports, the PU-CONV-1 table version, the predicate
/// and the input claims, and `fchem-admit`'s no-batch-value check passes it; the same text with those clauses cut (the
/// stage's pre-BD-551 wording) fails. Green does NOT prove any batch value: each is conditional on the illustrative cards.
#[test]
fn stage_two_journey_output_is_conditional_and_passes_g_id_92() {
    use fchem_admit::admit::render::{Surface, check_no_batch_value};
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let t = Instant::now();
    let executed = run(&files, "BD-551.06");
    let record = stage(&executed.receipt, "stoichiometry");
    let text = record
        .produced
        .iter()
        .find(|p| p.key == "stoichiometry_admission")
        .and_then(|p| p.value.clone())
        .expect("stage 2 prints its admission text");
    for part in [
        "index at the nominals: conditional on table PU-CONV-1@",
        "index over the ranges: conditional on table PU-CONV-1@",
        "balance at the nominals: conditional on table PU-CONV-1@",
        "; predicate ",
        ".oh_number (",
        "not a lot's purity, identity or isotopic composition",
    ] {
        assert!(text.contains(part), "stage 2 output lacks {part:?}: {text}");
    }
    assert_eq!(
        check_no_batch_value(Surface::JourneyOutput, &text),
        Ok(()),
        "{text}"
    );
    let cut = text
        .split("; index at the nominals")
        .next()
        .expect("the receipts part")
        .to_owned();
    assert!(
        check_no_batch_value(Surface::JourneyOutput, &cut).is_err(),
        "the unconditioned wording passed: {cut}"
    );
    let mut log = Log::new("bd551_06_journey_output.jsonl");
    log.push(
        line(
            "BD-551.06",
            "stoichiometry",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input(RECIPE, b3(&files[RECIPE]))
        .input("stoichiometry_admission", b3(text.as_bytes()))
        .extra("g_id_92", json_str("journey-output conditional")),
    );
    log.finish();
}

#[test]
fn custom_recipe_reports_only_bound_stoichiometric_quantities() {
    for (index, balance) in [
        (Some(INDEX_ROW), Some(BALANCE_ROW)),
        (Some(INDEX_ROW), None),
        (None, Some(BALANCE_ROW)),
        (None, None),
        (Some(BALANCE_ROW), Some(INDEX_ROW)),
        (Some(INDEX_ROW), Some(INDEX_ROW)),
        (Some("unknown"), Some(BALANCE_ROW)),
        (Some(INDEX_ROW), Some("unknown")),
    ] {
        let mut files = journey_files(DIR);
        let scaffold = files.get_mut("recipe.toml").expect("recipe scaffold");
        let mut bindings = String::new();
        for (field, row) in [
            ("index_claims_row", index),
            ("equivalents_claims_row", balance),
        ] {
            if let Some(row) = row {
                bindings.push_str(&format!("{field} = \"{row}\"\n"));
            }
        }
        for line in std::str::from_utf8(scaffold).expect("UTF-8").lines() {
            if !line.starts_with("index_claims_row =")
                && !line.starts_with("equivalents_claims_row =")
            {
                bindings.push_str(line);
                bindings.push('\n');
            }
        }
        *scaffold = bindings.into_bytes();
        let executed = run(&files, "BD-065.06");
        let two = stage(&executed.receipt, "stoichiometry");
        if index.is_some_and(|r| r != INDEX_ROW) || balance.is_some_and(|r| r != BALANCE_ROW) {
            assert!(matches!(two.outcome, StageOutcome::Failed { .. }));
            assert!(matches!(two.verdict, StageVerdict::Red(_)));
            assert!(two.produced.iter().all(|p| p.value.is_none()));
            continue;
        }

        assert_eq!(two.outcome, StageOutcome::Evaluated);
        assert_eq!(two.claim_colour.as_deref(), Some("Verified"));
        if index.is_some() && balance.is_some() {
            assert_eq!(two.verdict, StageVerdict::Green);
        } else {
            assert!(matches!(&two.verdict, StageVerdict::Red(why) if why.contains("withheld")));
        }
        for (key, row, nominal) in [
            ("nco_oh_index", index, "6100465829017/58101023566"),
            ("exact_equivalents_balance", balance, "2765596/13476421"),
        ] {
            let p = two.produced.iter().find(|p| p.key == key).expect(key);
            assert_eq!(p.claims_row.as_deref(), row, "{key}");
            assert_eq!(p.value.as_deref(), row.map(|_| nominal), "{key}");
        }
    }
}
