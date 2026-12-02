//! The BD-068.08 revocation fixture over `J0-touch`'s `w_pcm` K-VER receipt, shared by `tests/ratchet_revocation.rs`
//! and the PD-453 arms (`tests/ratchet_pd453.rs`), which include it by path beside `mod support;`.
//!
//! Run 1 is the `known-answer` profile with no events: `recipe` mints `w_pcm` = 3/10 `Verified` under K-VER and
//! records its receipt as `kver_receipt`; the ratchet is applied to it with no baseline. The revocation is then built
//! from that run (target: run 1's `kver_receipt`; superseded: the digest of the PCM ingredient card the receipt rests
//! on; author, reviewer and rationale as role names, a recorded attribution and never an authenticated signature,
//! OPEN-OWN-100), written to a scratch ledger directory under its content address and loaded back with
//! [`EventRegister::load_dir`]. Nothing here writes into `data/` or `ledger/` of the repository.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fchem_vv::harness::log::b3;
use fchem_vv::journey::Invalidation;
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::entry::{Executed, workspace_corpus};
use fchem_vv::journey::invalidation::{Derivation, EventKind, EventRegister, InvalidationEvent};
use fchem_vv::journey::ratchet::{self, ContextBasis, RatchetReport};
use fchem_vv::journey::receipt::{JourneyReceipt, StageRecord};
use fchem_vv::journey::runner::Library;
use fchem_vv::journey::spec::JourneySpec;

/// The journey directory.
pub const DIR: &str = "j-a-01-touch";
/// The profile the fixture runs.
pub const PROFILE: &str = "known-answer";
/// The PCM ingredient card the K-VER receipt rests on.
pub const CARD: &str = "cards/synthetic-gf-02a-pcm.toml";
/// The code a revoked receipt refuses with (§7.3).
pub const NO_ADMISSION: &str = "FCHEM-CLM-NO-ADMISSION";
/// The two stages the revocation withdraws: `w_pcm`'s stage and the latent budget that reads it.
pub const WITHDRAWN: [&str; 2] = ["recipe", "latent_budget"];

/// The fixture state after run 1 and the event's registration.
pub struct Fixture {
    /// The journey files (transcript emptied).
    pub files: BTreeMap<String, Vec<u8>>,
    /// The bundle.
    pub bundle: Bundle,
    /// The journey spec.
    pub spec: JourneySpec,
    /// Context basis: the owners' `CONTRACT.md` digests and the `fchem-admit` policy.
    pub basis: ContextBasis,
    /// Run 1, ratchet applied with no events.
    pub baseline: JourneyReceipt,
    /// The revocation record.
    pub event: InvalidationEvent,
    /// Its content address.
    pub event_id: String,
    /// The register loaded from the scratch ledger.
    pub register: EventRegister,
    /// The scratch ledger directory holding the record.
    pub ledger: PathBuf,
}

/// Each stage owner's `CONTRACT.md` digest (a crate without one is left out and digests as `unrecorded`).
#[must_use]
pub fn contracts(spec: &JourneySpec) -> BTreeMap<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    spec.stages
        .iter()
        .filter_map(|s| {
            let bytes = std::fs::read(root.join(&s.owner_crate).join("CONTRACT.md")).ok()?;
            Some((s.owner_crate.clone(), b3(&bytes)))
        })
        .collect()
}

/// A stage's record.
#[must_use]
pub fn stage<'a>(r: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    r.stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no stage `{name}`"))
}

/// A produced value.
#[must_use]
pub fn produced(r: &JourneyReceipt, stage_name: &str, key: &str) -> Option<String> {
    stage(r, stage_name)
        .produced
        .iter()
        .find(|p| p.key == key)
        .and_then(|p| p.value.clone())
}

fn run(
    files: &BTreeMap<String, Vec<u8>>,
    bead: &str,
    library: &Library,
    invalidations: Vec<Invalidation>,
    events: EventRegister,
) -> Executed {
    crate::support::run_profile_under(
        files.clone(),
        Some(PROFILE),
        Some(workspace_corpus()),
        Some(bead),
        library,
        invalidations,
        events,
    )
}

/// Run 1 and the registered revocation. `tag` names the scratch ledger directory.
#[must_use]
pub fn fixture(bead: &str, tag: &str) -> Fixture {
    let mut files = crate::support::journey_files(DIR);
    let _ = crate::support::take_transcript(&mut files);
    let bundle = Bundle::from_files(files.clone()).expect("bundle");
    let spec = JourneySpec::from_bundle(&bundle).expect("journey spec");
    let basis = ContextBasis::with_contracts(contracts(&spec));
    let mut baseline = run(
        &files,
        bead,
        &fchem_vv::journey::stages::library(),
        Vec::new(),
        EventRegister::new(),
    )
    .receipt;
    let first = ratchet::apply(
        &spec.stages,
        &bundle,
        None,
        &mut baseline,
        &EventRegister::new(),
        &basis,
    );
    assert!(
        first.derived.is_empty() && first.integrity.is_empty() && first.regressions.is_empty(),
        "run 1 under an empty register: {first:?}"
    );
    let target = produced(&baseline, "recipe", "kver_receipt")
        .expect("run 1's recipe stage records its K-VER receipt");
    let event = InvalidationEvent {
        version: 1,
        kind: EventKind::Revocation,
        target,
        superseded: Some(b3(files.get(CARD).expect("the PCM card"))),
        author: "ingredient-card-maintainer".into(),
        reviewer: "admission-policy-reviewer".into(),
        rationale: "the synthetic GF-02a PCM card this K-VER receipt rests on is superseded; withdraw the grant and \
                    every stage whose load-bearing input it was"
            .into(),
        derives: Derivation::Refuse(NO_ADMISSION.into()),
    };
    let ledger = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{tag}-{}", std::process::id()))
        .join("ledger/invalidations");
    std::fs::create_dir_all(&ledger).expect("scratch ledger");
    std::fs::write(
        ledger.join(EventRegister::file_name(&event)),
        event.encode(),
    )
    .expect("event record");
    let (register, rejected) = EventRegister::load_dir(&ledger).expect("load the register");
    let event_id = event.id();
    assert!(
        rejected.is_empty() && register.contains(&event_id) && register.len() == 1,
        "the scratch ledger holds exactly the revocation: {rejected:?}"
    );
    Fixture {
        files,
        bundle,
        spec,
        basis,
        baseline,
        event,
        event_id,
        register,
        ledger,
    }
}

impl Fixture {
    /// The invalidations the registered revocation derives (one per stage of its closure).
    #[must_use]
    pub fn derived_invalidations(&self) -> Vec<Invalidation> {
        let derived = ratchet::derive(
            &self.spec.stages,
            &self.bundle,
            &self.baseline.stages,
            &self.register,
        );
        ratchet::invalidations(&self.spec.stages, &derived)
    }

    /// Run 2 with `library`, handing the runner `invalidations` and `events`.
    #[must_use]
    pub fn rerun(
        &self,
        bead: &str,
        library: &Library,
        invalidations: Vec<Invalidation>,
        events: EventRegister,
    ) -> Executed {
        run(&self.files, bead, library, invalidations, events)
    }

    /// Apply the ratchet to `current` against the baseline under `register`.
    pub fn apply(&self, current: &mut JourneyReceipt, register: &EventRegister) -> RatchetReport {
        ratchet::apply(
            &self.spec.stages,
            &self.bundle,
            Some(&self.baseline),
            current,
            register,
            &self.basis,
        )
    }

    /// The honest revocation: run 2 with the registered event and the invalidations it derives, ratchet applied.
    #[must_use]
    pub fn honest(&self, bead: &str) -> (JourneyReceipt, RatchetReport) {
        let mut now = self
            .rerun(
                bead,
                &fchem_vv::journey::stages::library(),
                self.derived_invalidations(),
                self.register.clone(),
            )
            .receipt;
        let report = self.apply(&mut now, &self.register);
        (now, report)
    }

    /// The honest observable's failures (empty when it holds): exactly [`WITHDRAWN`] refuse `FCHEM-CLM-NO-ADMISSION`
    /// naming the event, green and with no colour; every other stage keeps run 1's outcome, verdict and values;
    /// integrity passes; evaluation coverage falls by exactly two with the schedule unchanged.
    #[must_use]
    pub fn honest_failures(&self, now: &JourneyReceipt, report: &RatchetReport) -> Vec<String> {
        let mut failures = Vec::new();
        for record in &now.stages {
            let before = stage(&self.baseline, &record.name);
            if WITHDRAWN.contains(&record.name.as_str()) {
                let ok = matches!(&record.outcome, fchem_vv::journey::StageOutcome::Refused { code, decides }
                    if code == NO_ADMISSION && decides.contains(&self.event_id))
                    && record.verdict == fchem_vv::journey::StageVerdict::Green
                    && record.claim_colour.is_none()
                    && record.produced.is_empty();
                if !ok {
                    failures.push(format!(
                        "stage {}: expected Refused({NO_ADMISSION}) naming {} (green, no colour), observed {:?} \
                         {:?} colour {:?}; inputs {}",
                        record.name,
                        self.event_id,
                        record.outcome,
                        record.verdict,
                        record.claim_colour,
                        b3(format!("{record:?}").as_bytes())
                    ));
                }
            } else if record.outcome != before.outcome
                || record.verdict != before.verdict
                || record.produced != before.produced
            {
                failures.push(format!(
                    "stage {}: expected unchanged {:?} {:?}, observed {:?} {:?}",
                    record.name, before.outcome, before.verdict, record.outcome, record.verdict
                ));
            }
        }
        if now.integrity != fchem_vv::journey::IntegrityStatus::Pass {
            failures.push(format!(
                "stage receipt: expected integrity Pass, observed {:?}",
                now.integrity
            ));
        }
        let (b, a) = (
            self.baseline.evaluation_coverage(),
            now.evaluation_coverage(),
        );
        if b.scheduled != a.scheduled || b.evaluated.checked_sub(a.evaluated) != Some(2) {
            failures.push(format!(
                "stage receipt: expected coverage to fall by exactly two stages, observed {b:?} -> {a:?}"
            ));
        }
        let two: std::collections::BTreeSet<String> =
            WITHDRAWN.iter().map(|s| (*s).to_owned()).collect();
        if report.lost != two
            || report.withdrawn != two
            || !report.regressions.is_empty()
            || !report.rejected.is_empty()
        {
            failures.push(format!(
                "stage ratchet: expected {two:?} lost and withdrawn with no regression or rejection, observed {report:?}"
            ));
        }
        failures
    }
}
