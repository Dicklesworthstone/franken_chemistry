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
//! `data/chemdb` does not resolve it, the real-anchor identity stage is `Failed` naming the pack (BD-056).

mod support;

use std::collections::BTreeMap;

use fchem_packs::seal::{Partition, SealedCorpus};
use fchem_vv::journey::entry::workspace_corpus;
use fchem_vv::journey::receipt::{JourneyReceipt, Json, StageRecord};
use fchem_vv::journey::{StageOutcome, StageVerdict};
use support::{journey_files, run_profile, take_transcript};

const DIR: &str = "j-a-01-touch";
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
        let StageOutcome::Failed { error } = &identity.outcome else {
            panic!(
                "{}",
                fail("identity", "Failed (pack not sealed)", &identity.outcome)
            );
        };
        assert!(
            error.contains(FSRI_PACK),
            "{}",
            fail("identity", "the pack named", error)
        );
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
        assert!(
            passport.starts_with("budget Prior;"),
            "{}",
            fail("latent_budget", "Prior", &passport)
        );
    } else {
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
        let executed = run_profile(
            files.clone(),
            profile,
            Some(workspace_corpus()),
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
