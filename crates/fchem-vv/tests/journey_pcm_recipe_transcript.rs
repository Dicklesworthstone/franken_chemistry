//! BD-067.08: the checked-in `transcript.jsonl` of `data/journeys/j-a-01-touch` against a fresh run of both profiles
//! (known-answer, then real-anchor) at M0 under the workspace's `data/chemdb` seal, and the stage outcomes §38.8
//! states for M0.
//!
//! The transcript is the §56.0 lines `cargo xtask journey run <id> --profile <p> --bead BD-067.08` printed. The
//! comparison keeps the fields a rerun reproduces (`bead`, `journey`, `stage`, `crate`, `outcome`, `refusal`,
//! `colour`, `grants`, `policy`, the `spec_hash` input and the `profile`, `verdict`, `journey_id`, `attempts`,
//! `consumed` and `counted` extras) and drops those it does not (`ts`, `run`, `git_rev`, `budget`, `elapsed_ms`,
//! digests over timed records). A change to a journey file or a
//! stage outcome is drift: empty `transcript.jsonl`, rerun the command above for each profile, and write the lines.
//! The transcript records the `spec_hash` of the directory with `transcript.jsonl` empty, since the hash covers the
//! whole directory and a transcript cannot record the hash of a directory holding it (`support::take_transcript`).
//!
//! Green does NOT prove: anything at M1 (stages 5–11 are `Absent`), or that the real-anchor pack is sealed: while
//! `data/chemdb` does not resolve it, the real-anchor identity stage is a typed rights refusal naming it (BD-027.31).

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_packs::seal::{Partition, SealedCorpus};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::entry::{workspace_corpus, workspace_rights};
use fchem_vv::journey::receipt::{JourneyReceipt, Json, StageRecord};
use fchem_vv::journey::{StageOutcome, StageVerdict};
use support::{Log, journey_files, run_profile, run_profile_rights, take_transcript};

const DIR: &str = "j-a-01-touch";
const FRACTION: &str = "formulation/sr0-exact-simplex/pcm-capsule-feed-mass-fraction";
const BUDGET: &str = "pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite";
const PROFILES: [&str; 2] = ["known-answer", "real-anchor"];
const FSRI_PACK: &str = "fchem-matrix-fsri-memory-foam-pad-2022";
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

fn stage<'a>(r: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    r.stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no stage `{name}`"))
}

fn value(r: &StageRecord, key: &str) -> Option<String> {
    r.produced
        .iter()
        .find(|p| p.key == key)
        .and_then(|p| p.value.clone())
}

fn fsri_sealed() -> bool {
    SealedCorpus::scan(&workspace_corpus(), Partition::Root)
        .is_ok_and(|c| c.resolve(FSRI_PACK).is_ok())
}

/// The §38.8 M0 outcomes per profile: identity and recipe `Evaluated` (`w_pcm` 3/10 `Verified`), the latent budget
/// `Evaluated` (`Prior` known-answer; `NoClaim` naming the pack real-anchor), stages 5–11 `Absent`.
fn assert_m0(profile: &str, r: &JourneyReceipt) {
    let fail = |stage: &str, expected: &str, observed: &dyn std::fmt::Debug| {
        format!("profile {profile}, stage {stage}: expected {expected}, observed {observed:?}")
    };
    assert_eq!(r.profile.as_deref(), Some(profile));
    for s in &r.stages[3..] {
        assert!(
            matches!(s.outcome, StageOutcome::Absent { .. }) && s.verdict == StageVerdict::Neither,
            "{}",
            fail(&s.name, "Absent", &s.outcome)
        );
    }
    let identity = stage(r, "identity");
    if profile == "real-anchor" && !fsri_sealed() {
        let StageOutcome::Refused { code, decides } = &identity.outcome else {
            panic!(
                "{}",
                fail(
                    "identity",
                    "Refused (no grant for the pack)",
                    &identity.outcome
                )
            );
        };
        assert!(
            code == "FCHEM-DATA-RIGHTS-PURPOSE" && decides.contains(FSRI_PACK),
            "{}",
            fail(
                "identity",
                "the rights code and the pack named",
                &identity.outcome
            )
        );
        for later in ["recipe", "latent_budget"] {
            let rec = stage(r, later);
            assert!(
                rec.outcome.refusal() == Some("FCHEM-DATA-RIGHTS-PURPOSE")
                    && rec.verdict == StageVerdict::Green
                    && rec.produced.is_empty(),
                "{}",
                fail(later, "the same refusal and nothing produced", &rec.outcome)
            );
        }
        return;
    }
    assert_eq!(
        identity.outcome,
        StageOutcome::Evaluated,
        "{}",
        fail("identity", "Evaluated", &identity.outcome)
    );
    let recipe = stage(r, "recipe");
    assert_eq!(
        recipe.outcome,
        StageOutcome::Evaluated,
        "{}",
        fail("recipe", "Evaluated", &recipe.outcome)
    );
    assert_eq!(
        value(recipe, "w_pcm").as_deref(),
        Some("3/10"),
        "{}",
        fail("recipe", "w_pcm 3/10", &recipe.produced)
    );
    assert_eq!(recipe.claim_colour.as_deref(), Some("Verified"));
    assert_eq!(recipe.verdict, StageVerdict::Green);
    assert!(
        recipe
            .produced
            .iter()
            .any(|p| p.key == "w_pcm" && p.claims_row.as_deref() == Some(FRACTION))
    );
    let latent = stage(r, "latent_budget");
    assert_eq!(
        latent.outcome,
        StageOutcome::Evaluated,
        "{}",
        fail("latent_budget", "Evaluated", &latent.outcome)
    );
    assert_eq!(latent.claim_colour.as_deref(), Some("Estimated"));
    let passport = value(latent, "claim_passport_fragment").unwrap_or_default();
    if profile == "known-answer" {
        assert_eq!(latent.verdict, StageVerdict::Green);
        assert!(latent.admission_policy.is_none());
        assert!(
            latent
                .produced
                .iter()
                .any(|p| p.key == "latent_heat_budget_j_kg"
                    && p.claims_row.as_deref() == Some(BUDGET)
                    && p.value.as_deref() == Some("60000"))
        );
        assert!(passport.contains("J/kg composite") && passport.contains("unscored"));
        assert!(
            passport.starts_with("budget Prior;"),
            "{}",
            fail("latent_budget", "Prior", &passport)
        );
    } else {
        assert_eq!(value(latent, "latent_heat_budget_j_kg"), None);
        assert!(
            passport.starts_with("budget NoClaim") && passport.contains(FSRI_PACK),
            "{}",
            fail("latent_budget", "NoClaim naming the pack", &passport)
        );
    }
    for krate in ["fchem-formulation", "fchem-admit", "fchem-claim"] {
        assert!(
            r.crates_exercised.contains(krate),
            "profile {profile}: {krate} not exercised"
        );
    }
}

#[test]
fn the_transcript_matches_a_fresh_run_of_both_profiles() {
    let mut files = journey_files(DIR);
    let text = take_transcript(&mut files);
    let mut fresh = Vec::new();
    for profile in PROFILES {
        let executed = run_profile_rights(
            files.clone(),
            profile,
            Some(workspace_corpus()),
            Some(workspace_rights()),
            Some("BD-067.08"),
        );
        assert_m0(profile, &executed.receipt);
        fresh.extend(executed.lines.iter().map(|l| project(l)));
    }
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
    assert_eq!(
        recorded.len(),
        fresh.len(),
        "transcript has {} lines, the run {}",
        recorded.len(),
        fresh.len()
    );
}

/// Registry membership alone cannot bind a different physical quantity to either output. BD-027.13 GOAL-01: each
/// wrong key is refused at the stage that reads it, carries no grant, and no later stage shows a value, a colour
/// or a policy; one check line per case records the stage, field, attempted key, value presence, the later
/// stages' values and the grant (`bd027_13_wrong_key.jsonl`), and the runs' own §56.0 lines are kept beside it.
#[test]
fn unrelated_registered_rows_cannot_release_pcm_numbers() {
    const CLOSURE: &str = "formulation/sr0-exact-simplex/composition-closure";
    const INDEX: &str = "formulation/sr0-pu-conv-1/commanded-isocyanate-index";
    const DSC: &str = "pcm-composite/wk-phase-composite-dsc/dsc-integrated-enthalpy";
    let rows = support::claims_rows();
    for row in [FRACTION, BUDGET, CLOSURE, INDEX, DSC] {
        assert!(rows.contains(row), "test needs a real registry row: {row}");
    }
    let mut log = Log::new("bd027_13_wrong_key.jsonl");
    let mut runs = Vec::new();
    for (field, row) in [
        ("w_pcm_claims_row", INDEX),
        ("w_pcm_claims_row", DSC),
        ("w_pcm_claims_row", CLOSURE),
        ("w_pcm_claims_row", BUDGET),
        ("budget_claims_row", INDEX),
        ("budget_claims_row", FRACTION),
        ("budget_claims_row", DSC),
    ] {
        let mut files = journey_files(DIR);
        let fraction = field == "w_pcm_claims_row";
        let path = if fraction {
            "recipe.toml"
        } else {
            "ingredients.toml"
        };
        let input = std::str::from_utf8(&files[path]).unwrap();
        let changed = if fraction {
            input.replace(FRACTION, row)
        } else {
            input.replace(BUDGET, row)
        };
        assert_ne!(input, changed);
        let planted = b3(changed.as_bytes());
        files.insert(path.into(), changed.into_bytes());
        let t = Instant::now();
        let result = run_profile(
            files,
            "known-answer",
            Some(workspace_corpus()),
            Some("BD-027.11"),
        );
        let recipe = stage(&result.receipt, "recipe");
        let latent = stage(&result.receipt, "latent_budget");
        let rejected = if fraction { recipe } else { latent };
        // Every stage after the rejected one: what it shows (a value), and what it was granted.
        let later: Vec<&StageRecord> = result
            .receipt
            .stages
            .iter()
            .skip_while(|s| s.name != rejected.name)
            .skip(1)
            .collect();
        let shown: Vec<String> = later
            .iter()
            .flat_map(|s| {
                s.produced
                    .iter()
                    .filter(|p| p.value.is_some())
                    .map(move |p| format!("{}.{}", s.name, p.key))
            })
            .collect();
        let granted: Vec<String> = std::iter::once(rejected)
            .chain(later.iter().copied())
            .filter(|s| s.claim_colour.is_some() || s.admission_policy.is_some())
            .map(|s| format!("{} {:?} {:?}", s.name, s.claim_colour, s.admission_policy))
            .collect();
        let list = |v: &[String]| {
            format!("[{}]", v.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(","))
        };
        log.push(
            LogLine::check("BD-027.13", "wrong_key", t)
                .input(path, planted)
                .extra("rejected_stage", json_str(&rejected.name))
                .extra("field", json_str(field))
                .extra("attempted_key", json_str(row))
                .extra("value_present", (!rejected.produced.is_empty()).to_string())
                .extra("later_values", list(&shown))
                .extra("later_grants", list(&granted)),
        );
        runs.extend(result.lines.iter().cloned());
        assert!(shown.is_empty(), "{field} = {row}: a later stage shows {shown:?}");
        assert!(granted.is_empty(), "{field} = {row}: granted {granted:?}");
        assert!(
            matches!(&rejected.outcome, StageOutcome::Failed { error } if error.contains(field)),
            "{field} = {row}: {:?}",
            rejected.outcome
        );
        assert!(matches!(rejected.verdict, StageVerdict::Red(_)));
        assert!(rejected.produced.is_empty());
        assert_eq!(rejected.claim_colour, None);
        assert_eq!(
            value(recipe, "w_pcm").as_deref(),
            (!fraction).then_some("3/10")
        );
        assert_eq!(value(latent, "latent_heat_budget_j_kg"), None);
        assert!(matches!(latent.verdict, StageVerdict::Red(_)));
    }
    assert_eq!(log.len(), 7);
    log.finish();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    fchem_vv::harness::log::emit(Some(dir), "bd027_13_wrong_key_runs.jsonl", &runs)
        .expect("runs log");
}

fn known(files: BTreeMap<String, Vec<u8>>) -> JourneyReceipt {
    run_profile(
        files,
        "known-answer",
        Some(workspace_corpus()),
        Some("BD-027.11"),
    )
    .receipt
}

#[test]
fn omission_or_wrong_mass_basis_cannot_disclose_the_budget() {
    for (path, field) in [
        ("ingredients.toml", "budget_claims_row"),
        ("recipe.toml", "w_pcm_claims_row"),
        ("ingredients.toml", "latent_heat_basis"),
    ] {
        let mut files = journey_files(DIR);
        let input = std::str::from_utf8(&files[path]).unwrap();
        let changed = if field == "latent_heat_basis" {
            input.replace("\"capsule_mass\"", "\"core_mass\"")
        } else {
            input
                .lines()
                .filter(|l| !l.starts_with(field))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_ne!(input.trim(), changed.trim());
        files.insert(path.into(), changed.into_bytes());
        let result = known(files);
        let latent = stage(&result, "latent_budget");
        assert_eq!(value(latent, "latent_heat_budget_j_kg"), None);
        assert!(matches!(latent.verdict, StageVerdict::Red(_)));
        match field {
            "w_pcm_claims_row" => {
                assert!(stage(&result, "recipe").produced.is_empty());
                assert_eq!(latent.attempts, 0);
            }
            "budget_claims_row" => {
                assert_eq!(latent.outcome, StageOutcome::Evaluated);
                assert!(
                    matches!(&latent.verdict, StageVerdict::Red(why) if why.contains("withheld"))
                );
                assert_eq!(
                    value(stage(&result, "recipe"), "w_pcm").as_deref(),
                    Some("3/10")
                );
            }
            _ => assert!(
                matches!(&latent.outcome, StageOutcome::Failed{error} if error.contains(field))
            ),
        }
    }
}

#[test]
fn equal_closure_is_not_equal_loading_and_mass_scale_cancels() {
    for (basis, pcm, matrix, fraction, complement, joules) in [
        ("mass_fraction", "1/5", "4/5", "1/5", "4/5", "40000"),
        ("mass_fraction", "3/10", "7/10", "3/10", "7/10", "60000"),
        ("mass_g", "3", "7", "3/10", "7/10", "60000"),
        ("mass_g", "300", "700", "3/10", "7/10", "60000"),
    ] {
        let mut files = journey_files(DIR);
        for path in ["recipe.toml", "recipes/known-answer.toml"] {
            let input = std::str::from_utf8(&files[path]).unwrap();
            let (x, y) = if path == "recipe.toml" {
                (fraction, complement)
            } else {
                (pcm, matrix)
            };
            let changed = input
                .replace("\"mass_fraction\"", &format!("\"{basis}\""))
                .replace("\"3/10\"", &format!("\"{x}\""))
                .replace("\"7/10\"", &format!("\"{y}\""));
            files.insert(path.into(), changed.into_bytes());
        }
        let receipt = known(files);
        let recipe = stage(&receipt, "recipe");
        let latent = stage(&receipt, "latent_budget");
        assert_eq!(
            value(recipe, "w_pcm").as_deref(),
            Some(fraction),
            "{recipe:?}"
        );
        assert_eq!(
            value(latent, "latent_heat_budget_j_kg").as_deref(),
            Some(joules),
            "{latent:?}"
        );
        assert_eq!(latent.verdict, StageVerdict::Green);
        assert_eq!(latent.claim_colour.as_deref(), Some("Estimated"));
    }
}
