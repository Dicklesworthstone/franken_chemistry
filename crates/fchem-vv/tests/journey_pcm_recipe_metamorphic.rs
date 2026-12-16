//! BD-067.06: the two metamorphic relations of the latent-budget and recipe stages on the checked-in known-answer
//! profile (`data/journeys/j-a-01-touch`).
//!
//! 1. Weakest wins: turning any one composed `stated` row `unstated` (each matrix row, and the capsule card's latent
//!    heat) flips the budget to `NoClaim`; restoring it restores the `Prior`. A capsule row the budget does not compose
//!    (its c_p) does not flip it. Each case runs the whole journey through the runner, with the card's spec hash in the
//!    recipe re-derived so stage 2 still binds card to recipe.
//! 2. Exact rescaling: every recipe mass multiplied by a generated exact rational `p/q` (`p`, `q` in `[1, 10^9]`)
//!    leaves `w_pcm` exactly 3/10, still `Verified` through K-VER. Base seed `FCHEM_SEED` (default
//!    `support::DEFAULT_SEED`), at least 1,000 factors; a failing case prints its seed and factor.
//!
//! Green does NOT prove: the relations for recipes other than this two-slot one, for factors outside `[1, 10^9]`
//! (larger ones may refuse `FCHEM-NUM-OVERFLOW`, which is correct), or any physical claim about the composite.

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_admit::enclosure::Definition;
use fchem_formulation::Rational;
use fchem_vv::harness::log::{LogLine, b3};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::identity::{self, NotIdentified};
use fchem_vv::journey::receipt::JourneyReceipt;
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::{StageOutcome, recipe};
use support::{Log, Rng, base_seed, case_seed, journey_files, run_profile, seed_input};

const DIR: &str = "j-a-01-touch";
const MATRIX_CARD: &str = "cards/synthetic-matrix-pad.toml";
const PCM_CARD: &str = "cards/synthetic-gf-02a-pcm.toml";
const RECIPE: &str = "recipes/known-answer.toml";
/// §56.0 rule 3 [U] default: at least 1,000 rescaling factors.
const FACTORS: u64 = 1_000;

type Files = BTreeMap<String, Vec<u8>>;

fn text(files: &Files, path: &str) -> String {
    String::from_utf8(files[path].clone()).expect("utf-8")
}

fn spec_of(bytes: &[u8]) -> String {
    format!("blake3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

/// `card` with row `property` made `unstated` (its half-width dropped), the recipe's spec hash for that card
/// re-derived, and the card's listing status in `ingredients.toml` updated to what the rows now give.
fn unstate(files: &Files, card: &str, card_id: &str, property: &str) -> Files {
    let original = text(files, card);
    let marker = format!("property = \"{property}\"\n");
    let at = original
        .find(&marker)
        .unwrap_or_else(|| panic!("{card} has no row {property}"));
    let (head, rest) = original.split_at(at);
    let end = rest.find("\n\n").map_or(rest.len(), |i| i + 1);
    let (row, tail) = rest.split_at(end);
    let row: String = row
        .lines()
        .filter(|l| !l.starts_with("rel_half_width"))
        .map(|l| {
            if l.starts_with("uncertainty = ") {
                "uncertainty = \"unstated\""
            } else {
                l
            }
        })
        .map(|l| format!("{l}\n"))
        .collect();
    let planted = format!("{head}{row}{tail}");
    assert_ne!(planted, original);
    let mut out = files.clone();
    let recipe =
        text(files, RECIPE).replace(&spec_of(original.as_bytes()), &spec_of(planted.as_bytes()));
    assert_ne!(
        recipe,
        text(files, RECIPE),
        "the recipe cites {card}'s spec hash"
    );
    out.insert(RECIPE.into(), recipe.into_bytes());
    out.insert(card.into(), planted.into_bytes());
    let ingredients = text(files, "ingredients.toml");
    let listing = format!("id = \"{card_id}\"\n");
    let at = ingredients.find(&listing).expect("listed card");
    let (head, rest) = ingredients.split_at(at);
    let rest = rest.replacen(
        "uncertainty_status = \"stated\"",
        "uncertainty_status = \"mixed\"",
        1,
    );
    out.insert(
        "ingredients.toml".into(),
        format!("{head}{rest}").into_bytes(),
    );
    out
}

fn latent(receipt: &JourneyReceipt) -> (&StageOutcome, Vec<String>, String) {
    let rec = receipt
        .stages
        .iter()
        .find(|s| s.name == "latent_budget")
        .expect("latent_budget stage");
    let keys = rec.produced.iter().map(|p| p.key.clone()).collect();
    let passport = rec
        .produced
        .iter()
        .find(|p| p.key == "claim_passport_fragment")
        .and_then(|p| p.value.clone())
        .unwrap_or_default();
    (&rec.outcome, keys, passport)
}

fn assert_prior(receipt: &JourneyReceipt, case: &str) {
    let (outcome, keys, passport) = latent(receipt);
    assert_eq!(*outcome, StageOutcome::Evaluated, "{case}");
    assert!(
        keys.iter().any(|k| k == "latent_heat_budget_j_kg"),
        "{case}: {keys:?}"
    );
    assert!(passport.starts_with("budget Prior;"), "{case}: {passport}");
}

/// Relation 1: each composed stated row, made unstated, flips the budget to `NoClaim`; restored, it is `Prior` again.
#[test]
fn an_unstated_composed_row_flips_the_budget_to_no_claim_and_back() {
    let files = journey_files(DIR);
    let id = JourneySpec::from_bundle(&Bundle::from_files(files.clone()).expect("bundle"))
        .expect("spec")
        .id;
    let mut log = Log::new("bd067_06_unstated.jsonl");
    let base = run_profile(files.clone(), "known-answer", None, Some("BD-067.06")).receipt;
    assert_prior(&base, "baseline");
    let cases = [
        (MATRIX_CARD, "synthetic-matrix-pad", "density", true),
        (
            MATRIX_CARD,
            "synthetic-matrix-pad",
            "specific_heat_capacity",
            true,
        ),
        (
            MATRIX_CARD,
            "synthetic-matrix-pad",
            "thermal_conductivity",
            true,
        ),
        (PCM_CARD, "synthetic-gf-02a-pcm", "latent_heat", true),
        // Not composed into w*dh: must not flip.
        (
            PCM_CARD,
            "synthetic-gf-02a-pcm",
            "specific_heat_capacity",
            false,
        ),
    ];
    for (card, card_id, property, flips) in cases {
        let t = Instant::now();
        let case = format!("{card_id}.{property} unstated");
        let planted = unstate(&files, card, card_id, property);
        let receipt = run_profile(planted.clone(), "known-answer", None, Some("BD-067.06")).receipt;
        let (outcome, keys, passport) = latent(&receipt);
        assert_eq!(*outcome, StageOutcome::Evaluated, "{case}: {outcome:?}");
        if flips {
            assert_eq!(
                keys,
                ["claim_passport_fragment"],
                "{case}: a NoClaim budget reports no number"
            );
            assert!(
                passport.starts_with("budget NoClaim (weakest wins);"),
                "{case}: {passport}"
            );
            assert!(
                passport.contains(&format!("card {card_id} (fixture {card})")),
                "{case}: {passport}"
            );
        } else {
            assert_prior(&receipt, &case);
        }
        // Restore: the original files give the Prior again.
        let restored = run_profile(files.clone(), "known-answer", None, Some("BD-067.06")).receipt;
        assert_prior(&restored, &format!("{case}, restored"));
        assert_eq!(restored.spec_hash, base.spec_hash);
        log.push(
            LogLine::check("BD-067.06", "metamorphic", t)
                .journey(&id, "fchem-vv")
                .outcome("Evaluated")
                .input(card, b3(&planted[card]))
                .input("restored", format!("b3:{}", base.spec_hash))
                .colour(Some("Estimated"))
                .expect("log line")
                .extra("case", fchem_vv::harness::log::json_str(&case))
                .extra("flips", flips.to_string()),
        );
    }
    log.finish();
}

fn not_identified(e: &NotIdentified) -> String {
    match e {
        NotIdentified::Refused { by, code, decides } => {
            format!("Refused by {by}: {code}: {decides}")
        }
        NotIdentified::Failed(why) => format!("Failed: {why}"),
    }
}

/// Relation 2: exact rescaling of every recipe mass by `p/q` leaves `w_pcm` = 3/10, `Verified` through K-VER.
#[test]
fn exact_mass_rescaling_keeps_w_pcm_three_tenths_and_verified() {
    let files = journey_files(DIR);
    let id = JourneySpec::from_bundle(&Bundle::from_files(files.clone()).expect("bundle"))
        .expect("spec")
        .id;
    let original = text(&files, RECIPE);
    // On a mass basis (grams), so a rescaled recipe is still a valid entry; 3 g and 7 g give the same simplex.
    let as_mass = |k: (u64, u64)| {
        let s = original
            .replace(
                "entry_basis = \"mass_fraction\"",
                "entry_basis = \"mass_g\"",
            )
            .replace(
                "amount = \"3/10\"",
                &format!("amount = \"{}/{}\"", 3 * k.0, k.1),
            )
            .replace(
                "amount = \"7/10\"",
                &format!("amount = \"{}/{}\"", 7 * k.0, k.1),
            );
        assert_ne!(s, original);
        s
    };
    let three_tenths: Rational = "3/10".parse().expect("3/10");
    let base = base_seed();
    let mut log = Log::new("bd067_06_rescale.jsonl");
    for i in 0..FACTORS {
        let t = Instant::now();
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let k = (
            rng.inclusive(1, 1_000_000_000),
            rng.inclusive(1, 1_000_000_000),
        );
        let mut f = files.clone();
        f.insert(RECIPE.into(), as_mass(k).into_bytes());
        let get = |p: &str| f.get(p).map(Vec::as_slice);
        let fail = |what: &str| format!("seed {seed} factor {}/{}: {what}", k.0, k.1);
        let (index, compiled) = identity::compile(&get, "known-answer")
            .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        let w = recipe::fraction(&compiled, index.w_pcm.expect("w_pcm"))
            .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        assert_eq!(w.w, three_tenths, "{}", fail("w_pcm moved"));
        let definition = Definition::SimplexFraction {
            masses: compiled.spec.amounts().clone(),
            slot: w.slot.clone(),
        };
        let claim = recipe::claim(
            &definition,
            w.w,
            compiled.spec.id().content_hash().0,
            [3; 32],
        )
        .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        let admitted = recipe::admit(&claim, &definition)
            .unwrap_or_else(|e| panic!("{}", fail(&not_identified(&e))));
        assert_eq!(admitted.colour(), "Verified", "{}", fail("not Verified"));
        log.push(
            LogLine::check("BD-067.06", "metamorphic", t)
                .journey(&id, "fchem-vv")
                .outcome("Evaluated")
                .input("seed", seed_input(seed))
                .input(RECIPE, b3(&f[RECIPE]))
                .colour(Some("Verified"))
                .and_then(|l| l.policy(Some(&admitted.policy())))
                .expect("log line")
                .extra("factor", format!("\"{}/{}\"", k.0, k.1))
                .extra("w_pcm", format!("\"{}\"", w.w)),
        );
    }
    assert!(log.len() as u64 >= FACTORS);
    log.finish();
}
