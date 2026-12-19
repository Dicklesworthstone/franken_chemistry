//! BD-027.31/.32: J-A-01's real-anchor matrix pack is outside the data/chemdb seal, and the rights ledger says why. The
//! identity stage refuses `FCHEM-DATA-RIGHTS-PURPOSE` naming the pack, the source's record and the purposes it does not
//! grant; every other way for the pack to be missing stays `Failed`, and no later stage discloses a number either way.
//!
//! Each planted ledger is a scratch copy of `data/chemreg/rights` with one change, and each planted record is signed
//! again by `fchem_packs`, so it differs from the real one only in what it grants.
//!
//! Green does NOT prove: that the rights record states the law correctly (two curators sign it, §33.7), or that the pack
//! would resolve once a grant exists (the two-key seal is separate).

mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_packs::rights::types::RightsRecordDraft;
use fchem_packs::rights::{Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::entry::{workspace_corpus, workspace_rights};
use fchem_vv::journey::receipt::{JourneyReceipt, StageRecord};
use fchem_vv::journey::runner::RightsLedger;
use fchem_vv::journey::{StageOutcome, StageVerdict};
use support::{Log, journey_files, run_profile_rights};

const DIR: &str = "j-a-01-touch";
const PACK: &str = "fchem-matrix-fsri-memory-foam-pad-2022";
const SOURCE: &str = "fsri-materials";
const CODE: &str = "FCHEM-DATA-RIGHTS-PURPOSE";

type Files = BTreeMap<String, Vec<u8>>;

fn stage<'a>(receipt: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    receipt
        .stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("receipt has no stage `{name}`"))
}

fn day(text: &str) -> Date {
    Date::parse(text).expect("date")
}

/// The workspace's ledger at a fixed date, so no arm depends on the day it runs.
fn workspace() -> RightsLedger {
    RightsLedger {
        as_of: day("2026-12-19"),
        ..workspace_rights()
    }
}

fn record() -> RightsRecord {
    fchem_packs::rights::load_records_dir(&workspace().dir)
        .expect("the workspace rights ledger")
        .remove(SOURCE)
        .expect("the FSRI source has a record")
}

/// The FSRI record with a documented basis granting `purposes`, signed again.
fn granting(purposes: &[Purpose], expiry: Option<Date>) -> RightsRecord {
    let real = record();
    let grant = || Grant::new(true, PurposeScope::AnyUse, Vec::new()).expect("grant");
    RightsRecord::build(RightsRecordDraft {
        subject: real.subject,
        grants: purposes.iter().map(|p| (*p, grant())).collect(),
        provisional: Vec::new(),
        basis: RightsBasis::Contract {
            reference: "planted test permission".into(),
        },
        jurisdiction: real.jurisdiction,
        expiry,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: real.evidence,
        rationale: "planted test record".into(),
        signed_by: real.signed_by,
    })
    .expect("planted record")
}

/// A scratch copy of the workspace ledger with the FSRI record's text replaced (`None` leaves the record out).
fn planted(case: &str, fsri: Option<&str>) -> RightsLedger {
    let real = workspace();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd027-31-{}-{case}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch ledger");
    let own = format!("{SOURCE}.toml");
    for entry in std::fs::read_dir(&real.dir).expect("rights ledger") {
        let path = entry.expect("entry").path();
        let name = path.file_name().expect("file name").to_owned();
        if name != own.as_str() {
            std::fs::copy(&path, dir.join(name)).expect("copy record");
        }
    }
    if let Some(text) = fsri {
        std::fs::write(dir.join(own), text).expect("planted record");
    }
    RightsLedger { dir, ..real }
}

/// What one case read: the journey directory, every file of the rights ledger at its date, and the corpus seal.
type Read = Vec<(&'static str, String)>;

/// One digest over the names and bytes of a ledger's files, in name order.
fn ledger_digest(ledger: &RightsLedger) -> String {
    let Ok(entries) = std::fs::read_dir(&ledger.dir) else {
        return "absent".into();
    };
    let files: BTreeMap<_, _> = entries
        .map(|entry| entry.expect("entry"))
        .filter(|entry| entry.path().is_file())
        .map(|entry| {
            let bytes = std::fs::read(entry.path()).expect("ledger file");
            (entry.file_name(), b3(&bytes))
        })
        .collect();
    b3(format!("{files:?}").as_bytes())
}

fn run(files: Files, corpus: &Path, rights: Option<RightsLedger>) -> (JourneyReceipt, Read) {
    let seal = std::fs::read(corpus.join("SEAL")).map_or("absent".into(), |bytes| b3(&bytes));
    let mut read = vec![("corpus_seal", seal)];
    match &rights {
        Some(ledger) => {
            read.push(("rights_ledger", ledger_digest(ledger)));
            read.push(("rights_as_of", ledger.as_of.to_string()));
        }
        None => read.push(("rights_ledger", "none given".into())),
    }
    let receipt = run_profile_rights(
        files,
        "real-anchor",
        Some(corpus.to_path_buf()),
        rights,
        Some("BD-027.32"),
    )
    .receipt;
    read.push(("spec_hash", format!("b3:{}", receipt.spec_hash)));
    (receipt, read)
}

/// No later stage ran, none produced anything, and the receipt carries no number and no FormulationId.
fn assert_nothing_disclosed(case: &str, receipt: &JourneyReceipt) {
    assert!(
        stage(receipt, "identity").produced.is_empty(),
        "{case}: identity produced a value"
    );
    for later in ["recipe", "latent_budget"] {
        let rec = stage(receipt, later);
        assert!(
            matches!(rec.outcome, StageOutcome::Failed { .. })
                && matches!(rec.verdict, StageVerdict::Red(_))
                && rec.produced.is_empty()
                && rec.attempts == 0,
            "{case}: stage `{later}` after identity did not resolve: {rec:?}"
        );
    }
    assert!(
        receipt.properties.is_empty(),
        "{case}: {:?}",
        receipt.properties
    );
}

fn refused<'a>(case: &str, receipt: &'a JourneyReceipt) -> &'a str {
    match &stage(receipt, "identity").outcome {
        StageOutcome::Refused { code, decides } => {
            assert_eq!(code, CODE, "{case}");
            decides
        }
        other => panic!("{case}: expected Refused({CODE}), observed {other:?}"),
    }
}

fn failed<'a>(case: &str, receipt: &'a JourneyReceipt) -> &'a str {
    let identity = stage(receipt, "identity");
    assert!(
        matches!(identity.verdict, StageVerdict::Red(_)),
        "{case}: {:?}",
        identity.verdict
    );
    match &identity.outcome {
        StageOutcome::Failed { error } => error,
        other => panic!("{case}: expected Failed, observed {other:?}"),
    }
}

fn line(case: &str, outcome: &'static str, why: &str, read: Read, t: Instant) -> LogLine {
    let line = LogLine::check("BD-027.32", "rights-refusal", t)
        .journey("J-A-01", "fchem-packs")
        .outcome(outcome)
        .extra("case", json_str(case))
        .extra("why", json_str(why));
    // The log takes only hashes as inputs. The ledger's date and a missing file go beside them.
    read.into_iter().fold(line, |line, (name, value)| {
        if value.starts_with("b3:") {
            line.input(name, value)
        } else {
            line.extra(name, json_str(&value))
        }
    })
}

fn ingredients(files: &Files, old: &str, new: &str) -> Files {
    let mut out = files.clone();
    let text = std::str::from_utf8(&files["ingredients.toml"]).expect("UTF-8");
    assert_eq!(text.matches(old).count(), 1, "{old}");
    out.insert(
        "ingredients.toml".into(),
        text.replace(old, new).into_bytes(),
    );
    out
}

/// Honest: the checked-in journey, seal and ledger. Identity refuses and says what is missing; the profile stays red,
/// because the later stages have no FormulationId and list no such outcome.
#[test]
fn the_real_anchor_refuses_naming_the_pack_the_record_and_the_missing_purposes() {
    let mut log = Log::new("bd027_32_honest.jsonl");
    let t = Instant::now();
    let (receipt, read) = run(journey_files(DIR), &workspace_corpus(), Some(workspace()));
    let why = refused("workspace", &receipt);
    for part in [PACK, SOURCE, record().id.as_str(), "Obtain or Compute"] {
        assert!(why.contains(part), "`{part}` is not named: {why}");
    }
    let identity = stage(&receipt, "identity");
    assert_eq!(identity.verdict, StageVerdict::Green);
    assert!(
        identity
            .consumed
            .iter()
            .any(|c| c.krate == "fchem-packs" && c.operation.contains("audit_artefact")),
        "{:?}",
        identity.consumed
    );
    assert_nothing_disclosed("workspace", &receipt);
    assert!(
        receipt
            .stages
            .iter()
            .any(|s| matches!(s.verdict, StageVerdict::Red(_))),
        "a refused identity must not turn the profile green"
    );
    log.push(line("workspace", "Refused", why, read, t).refusal(Some(CODE)));
    log.finish();
}

/// A grant decides it one purpose at a time, and only while it is active.
#[test]
fn the_refusal_follows_the_grants_and_their_expiry() {
    let mut log = Log::new("bd027_32_grants.jsonl");
    let empty = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bd027-empty-chemdb");
    std::fs::create_dir_all(&empty).expect("scratch corpus");
    let files = journey_files(DIR);
    let both = [Purpose::Obtain, Purpose::Compute];
    for (case, granted, missing) in [
        ("obtain-only", &both[..1], "no active Compute ("),
        ("compute-only", &both[1..], "no active Obtain ("),
    ] {
        let t = Instant::now();
        let ledger = planted(case, Some(&granting(granted, None).encode()));
        let (receipt, read) = run(files.clone(), &empty, Some(ledger));
        let why = refused(case, &receipt);
        assert!(why.contains(missing), "{case}: {why}");
        assert_nothing_disclosed(case, &receipt);
        log.push(line(case, "Refused", why, read, t).refusal(Some(CODE)));
    }

    // Both granted: the pack is merely unsealed, which is a failure, not a rights refusal.
    let t = Instant::now();
    let text = granting(&both, Some(day("2027-01-01"))).encode();
    let ledger = planted("both", Some(&text));
    let (receipt, read) = run(files.clone(), &empty, Some(ledger.clone()));
    let why = failed("both", &receipt);
    assert!(why.contains(PACK) && why.contains("only unsealed"), "{why}");
    assert_nothing_disclosed("both", &receipt);
    log.push(line("both", "Failed", why, read, t));

    // The same record on its expiry date, and the same record frozen, grant nothing.
    let t = Instant::now();
    let expired = RightsLedger {
        as_of: day("2027-01-01"),
        ..ledger
    };
    let (receipt, read) = run(files.clone(), &empty, Some(expired));
    let why = refused("expired", &receipt);
    assert!(why.contains("Obtain or Compute"), "{why}");
    log.push(line("expired", "Refused", why, read, t).refusal(Some(CODE)));

    let t = Instant::now();
    let frozen = planted("frozen", Some(&text));
    let mut latch = fchem_packs::rights::FreezeLatch::new();
    latch.latch_kill_data_90(SOURCE, "planted takedown", day("2026-12-18"));
    std::fs::write(frozen.dir.join("freeze-latch.toml"), latch.encode()).expect("planted latch");
    let (receipt, read) = run(files, &empty, Some(frozen));
    let why = refused("frozen", &receipt);
    assert!(why.contains("Obtain or Compute"), "{why}");
    log.push(line("frozen", "Refused", why, read, t).refusal(Some(CODE)));
    log.finish();
}

/// Everything the ledger does not explain stays `Failed`: a refusal is never the way out of a broken input.
#[test]
fn an_unexplained_missing_pack_still_fails() {
    let mut log = Log::new("bd027_32_failures.jsonl");
    let files = journey_files(DIR);
    let real = record().encode();
    let corpus = workspace_corpus();
    let altered = real.replace("fail-closed", "fail-open");
    let resigned = real.replace("second-curator", "third-curator");
    let one_curator = {
        let [first, second] = record().signed_by;
        real.replace(second.as_str(), first.as_str())
    };
    for text in [&altered, &resigned, &one_curator] {
        assert_ne!(text, &real);
    }
    let absent_dir = RightsLedger {
        dir: PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bd027-31-no-such-ledger"),
        ..workspace()
    };
    let pack_line = format!("pack_id = \"{PACK}\"");
    let source_line = format!("rights_source = \"{SOURCE}\"");
    let cases: Vec<(&str, Files, Option<RightsLedger>, &str)> = vec![
        ("no-ledger", files.clone(), None, PACK),
        ("absent-ledger", files.clone(), Some(absent_dir), PACK),
        (
            "no-record",
            files.clone(),
            Some(planted("no-record", None)),
            "no RightsRecord for source",
        ),
        (
            "altered-record",
            files.clone(),
            Some(planted("altered", Some(&altered))),
            "does not say why",
        ),
        (
            "resigned-record",
            files.clone(),
            Some(planted("resigned", Some(&resigned))),
            "does not say why",
        ),
        (
            "one-curator",
            files.clone(),
            Some(planted("one-curator", Some(&one_curator))),
            "does not say why",
        ),
        (
            "no-source-named",
            ingredients(&files, &source_line, ""),
            Some(workspace()),
            PACK,
        ),
        (
            "unknown-source",
            ingredients(&files, &source_line, "rights_source = \"no-such-source\""),
            Some(workspace()),
            "no RightsRecord for source `no-such-source`",
        ),
        // Another sealed pack under the FSRI slot resolves under the seal but is not the card's material.
        (
            "substituted-pack",
            ingredients(&files, &pack_line, "pack_id = \"fchem-pcm-ma11101896\""),
            Some(workspace()),
            "fchem-pcm-ma11101896",
        ),
    ];
    for (case, files, rights, needle) in cases {
        let t = Instant::now();
        let (receipt, read) = run(files, &corpus, rights);
        let why = failed(case, &receipt);
        assert!(why.contains(needle), "{case}: `{needle}` not in: {why}");
        assert_nothing_disclosed(case, &receipt);
        log.push(line(case, "Failed", why, read, t));
    }

    // A seal that disagrees with its packs is a corpus fault, whatever the ledger says.
    let t = Instant::now();
    let broken = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd027-31-broken-seal-{}", std::process::id()));
    std::fs::create_dir_all(&broken).expect("scratch corpus");
    std::fs::copy(corpus.join("SEAL"), broken.join("SEAL")).expect("copy SEAL without its packs");
    let (receipt, read) = run(files, &broken, Some(workspace()));
    let why = failed("broken-seal", &receipt);
    assert!(!why.contains(SOURCE), "{why}");
    assert_nothing_disclosed("broken-seal", &receipt);
    log.push(line("broken-seal", "Failed", why, read, t));
    log.finish();
}

/// BD-027.32 arm (c): publishing any synthetic budget value or downstream property after an identity
/// `StageOutcome::Refused(FCHEM-DATA-RIGHTS-PURPOSE)` violates the withholding invariant.
fn refusal_withholding_violation(receipt: &JourneyReceipt) -> Option<String> {
    let id_refused = matches!(
        &stage(receipt, "identity").outcome,
        StageOutcome::Refused { code, .. } if code == CODE
    );
    if !id_refused {
        return None;
    }
    if !receipt.properties.is_empty() {
        return Some(format!(
            "refused identity leaked {} properties",
            receipt.properties.len()
        ));
    }
    for later in ["recipe", "latent_budget"] {
        let rec = stage(receipt, later);
        if !rec.produced.is_empty() || matches!(rec.outcome, StageOutcome::Evaluated) {
            return Some(format!(
                "stage `{later}` published output after identity refusal: {:?}",
                rec.outcome
            ));
        }
    }
    None
}

#[test]
fn planted_synthetic_budget_after_identity_refusal_is_caught() {
    let (mut receipt, _) = run(journey_files(DIR), &workspace_corpus(), Some(workspace()));
    assert_eq!(
        refusal_withholding_violation(&receipt),
        None,
        "honest refused real-anchor receipt must withhold every downstream budget"
    );
    // Planted control: inject a synthetic latent_budget property after identity refused.
    receipt
        .properties
        .insert("latent_budget_j_per_g".to_owned(), "185.0".to_owned());
    let caught = refusal_withholding_violation(&receipt)
        .expect("planted synthetic budget after identity refusal must be rejected");
    assert!(caught.contains("leaked 1 properties"), "{caught}");
}
