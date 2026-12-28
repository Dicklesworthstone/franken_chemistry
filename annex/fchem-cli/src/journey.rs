//! `fchem journey run`: the maintained journeys, through the runner that `cargo xtask journey run` uses (plan §37.3).
//!
//! It builds the same request, applies the same ledger ratchet, and writes nothing. The global `--out-receipt` saves the
//! whole result. `xtask` also checks the journey schema and the claims registry, and keeps the ledger. This verb does
//! none of that.

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use fchem_elements::codec::document_hash;
use fchem_packs::rights::RIGHTS_DIR;
use fchem_vv::gauntlet::toml::{self, Value as Toml};
use fchem_vv::harness::log::rev_or_sentinel;
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::entry::{self, Request};
use fchem_vv::journey::invalidation::EventRegister;
use fchem_vv::journey::ledger::{self, LedgerInputs};
use fchem_vv::journey::ratchet::{self, ContextBasis};
use fchem_vv::journey::receipt::{JourneyReceipt, StageRecord};
use fchem_vv::journey::runner::{RightsLedger, RunConfig};
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::{
    IntegrityStatus, JourneyVerdict, Phase, RunOutcome, StageOutcome, StageVerdict, stages,
};

use crate::envelope::{self, Outcome, Refused};
use crate::json::{self, Value};
use crate::passport;
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem journey run ID [--profile NAME] [--root DIR]";

/// The runner's own manifest. Its `fchem-*` dependencies are the receipt's `crates_linked`.
const RUNNER: &str = include_str!("../../../crates/fchem-vv/Cargo.toml");

fn unreadable(path: &Path, why: impl std::fmt::Display) -> Refused {
    Refused::usage(
        format!("cannot read {}: {why}", path.display()),
        "Run from the repository root, or pass --root DIR.",
    )
}

fn text(path: &Path) -> Result<String, Refused> {
    std::fs::read_to_string(path).map_err(|e| unreadable(path, e))
}

/// One row of `data/journeys/INDEX.toml`.
struct Listed {
    id: String,
    aliases: Vec<String>,
    dir: String,
}

fn index(root: &Path) -> Result<Vec<Listed>, Refused> {
    let path = root.join("data/journeys/INDEX.toml");
    let document = toml::parse(&text(&path)?).map_err(|e| unreadable(&path, e))?;
    let journeys = document
        .tables
        .iter()
        .filter(|table| table.array && table.path == ["journey"]);
    journeys
        .map(|table| {
            let field = |key: &str| table.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v);
            let word = |key: &str| match field(key) {
                Some(Toml::Str(word)) => Ok(word.clone()),
                _ => Err(unreadable(&path, format!("a journey has no {key}"))),
            };
            let aliases = match field("aliases") {
                Some(Toml::Array(items)) => items,
                _ => return Err(unreadable(&path, "a journey has no aliases")),
            };
            let dir = word("dir")?;
            if dir.is_empty() || dir.contains(['/', '\\']) || dir.starts_with('.') {
                return Err(unreadable(&path, format!("{dir:?} is not a folder name")));
            }
            Ok(Listed {
                id: word("id")?,
                aliases: aliases
                    .iter()
                    .filter_map(|alias| match alias {
                        Toml::Str(alias) => Some(alias.clone()),
                        _ => None,
                    })
                    .collect(),
                dir,
            })
        })
        .collect()
}

/// The keys of the claims registry rows that a journey number may cite.
fn claims_rows(root: &Path) -> Result<BTreeSet<String>, Refused> {
    let path = root.join("fchem-claims.json");
    let registry = Value::parse(&text(&path)?).map_err(|e| unreadable(&path, e))?;
    let rows = registry.get("rows").and_then(Value::as_array);
    rows.ok_or_else(|| unreadable(&path, "it has no rows"))?
        .iter()
        // A replaced row stays in the registry as history.
        .filter(|row| matches!(row.get("superseded_by"), None | Some(Value::Null)))
        .map(|row| {
            let mut key = Vec::new();
            for part in ["subject_family", "numerical_image", "qoi"] {
                let part = row.get(part).and_then(Value::as_str);
                key.push(part.ok_or_else(|| unreadable(&path, "a row has no key"))?);
            }
            Ok(key.join("/"))
        })
        .collect()
}

fn crates_linked() -> BTreeSet<String> {
    RUNNER
        .lines()
        .skip_while(|line| *line != "[dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| line.starts_with("fchem-"))
        .filter_map(|line| line.split(['.', ' ', '=']).next())
        .map(str::to_owned)
        .collect()
}

/// The registered invalidation events and the last clean receipt, as `xtask` hands them to the runner.
fn ledger_inputs(
    root: &Path,
    id: &str,
    profile: Option<&str>,
    sources: &Sources,
) -> Result<LedgerInputs, Refused> {
    let events_below = Path::new("ledger/invalidations");
    let events = root.join(events_below);
    let (register, rejected) = if sources.is_absent(events_below) {
        (EventRegister::new(), Vec::new())
    } else if sources.is_dir(events_below) {
        EventRegister::load_dir(&events).map_err(|e| unreadable(&events, e))?
    } else {
        return Err(unreadable(&events, "it is not a directory"));
    };
    let name = profile.map_or_else(
        || "baseline.json".to_owned(),
        |profile| format!("baseline.{profile}.json"),
    );
    let below = Path::new("ledger/journeys").join(id).join(name);
    // A link, file collision or unreadable baseline for this journey is an error, not a missing baseline.
    if let Some(refused) = sources.unreadable(&below) {
        return Err(refused.clone());
    }
    let path = root.join(below);
    let baseline = match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(unreadable(&path, e)),
        Ok(meta) if !meta.is_file() => {
            return Err(unreadable(&path, "it is not a regular file"));
        }
        Ok(_) => {
            let receipt = JourneyReceipt::parse(&text(&path)?).map_err(|e| unreadable(&path, e))?;
            if receipt.journey != id || receipt.profile.as_deref() != profile {
                return Err(unreadable(
                    &path,
                    "it belongs to another journey or profile",
                ));
            }
            let clean = !matches!(receipt.verdict(), JourneyVerdict::Red(_))
                && receipt.integrity == IntegrityStatus::Pass
                && receipt.run_outcome == RunOutcome::Completed
                && receipt.invalidations.is_empty()
                && receipt.budget_used.retries_charged;
            if !clean {
                return Err(unreadable(&path, "it is not the receipt of a clean run"));
            }
            Some(receipt)
        }
    };
    Ok(LedgerInputs {
        register,
        rejected,
        baseline,
    })
}

/// What decides a run besides its arguments and the files under `--root`: the date at which the rights are judged, the
/// host class, and the contracts of the crates, which the runner reads from the checkout this program was built in.
pub(crate) fn surroundings() -> String {
    let mut out = format!(
        "{}\n{}\n",
        entry::workspace_rights().as_of,
        entry::local_host().label()
    );
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut names: Vec<_> = std::fs::read_dir(&crates)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    names.sort();
    for name in names {
        if let Ok(contract) = std::fs::read(crates.join(&name).join("CONTRACT.md")) {
            let digest = document_hash(&contract).to_hex();
            out += &format!("{} {digest}\n", name.to_string_lossy());
        }
    }
    out
}

fn changed(what: &str) -> Refused {
    Refused::usage(
        format!("{what} changed while the journey ran, so its result belongs to neither version"),
        "Run it again.",
    )
}

/// Refuse a receipt whose stages used another contract than the one whose digest the result carries.
///
/// The runner opens the contracts itself. Its receipt holds one digest per stage over what that stage read, so the same
/// digests are made here from the contracts that were read before the run.
fn same_contracts(
    request: &Request,
    inputs: &LedgerInputs,
    receipt: &JourneyReceipt,
    surroundings: &str,
) -> Result<(), Refused> {
    let contracts: BTreeMap<String, String> = surroundings
        .lines()
        .skip(2)
        .filter_map(|line| line.split_once(' '))
        .map(|(name, digest)| (name.to_owned(), format!("b3:{digest}")))
        .collect();
    let spec = JourneySpec::from_bundle(&request.bundle);
    let spec = spec.map_err(|e| Refused::internal(format!("the journey no longer reads: {e}")))?;
    let profile = request.config.profile.as_deref();
    let staged: Vec<_> = spec.stages.iter().map(|s| s.for_profile(profile)).collect();
    let source = inputs.baseline.as_ref().unwrap_or(receipt);
    let derived = ratchet::derive(&staged, &request.bundle, &source.stages, &inputs.register);
    let expected = ratchet::contexts(
        &receipt.journey,
        &staged,
        &request.bundle,
        profile,
        request.config.phase,
        &derived,
        &ContextBasis::with_contracts(contracts),
    );
    if expected != receipt.contexts {
        return Err(changed("the CONTRACT.md of a crate"));
    }
    Ok(())
}

struct Asked<'a> {
    id: &'a str,
    profile: Option<&'a str>,
    root: PathBuf,
}

fn asked(args: &[String]) -> Result<Asked<'_>, Refused> {
    let wrong = |what: String| Refused::usage(what, format!("Usage: {USAGE}"));
    let (mut id, mut profile, mut root) = (None, None, None);
    let mut rest = args.iter().map(String::as_str);
    while let Some(arg) = rest.next() {
        let (slot, value) = match arg {
            "--profile" => (&mut profile, rest.next()),
            "--root" => (&mut root, rest.next()),
            flag if flag.starts_with('-') => {
                return Err(wrong(format!("unknown option {flag:?}")));
            }
            word => (&mut id, Some(word)),
        };
        let value = value.ok_or_else(|| wrong(format!("{arg} needs a value")))?;
        if slot.replace(value).is_some() {
            return Err(wrong(format!("{arg:?} is one value too many")));
        }
    }
    Ok(Asked {
        id: id.ok_or_else(|| wrong("name a journey".to_owned()))?,
        profile,
        root: PathBuf::from(root.unwrap_or(".")),
    })
}

/// One stage: how it ended, what it says about itself, and its passport if it produced something.
fn stage_json(receipt: &JourneyReceipt, stage: &StageRecord) -> Result<String, Refused> {
    let passport = if stage.outcome == StageOutcome::Evaluated {
        let place = format!("{}/{}", stage.owner_crate, stage.name);
        let missing = |what: &str| Refused::internal(format!("stage {place} has no {what}"));
        let stamp = passport::stage(&stage.owner_crate, &stage.name)
            .ok_or_else(|| missing("passport entry"))?;
        // It covers the stage's inputs, and the contract of the crate that owns the stage.
        let context = receipt.contexts.iter().find(|c| c.stage == stage.name);
        let context = context.ok_or_else(|| missing("evaluation context"))?;
        stamp.stage_json(stage.claim_colour.as_deref(), &context.context)
    } else {
        "null".to_owned()
    };
    Ok(format!(
        "{{\"name\":{},\"owner\":{},\"outcome\":{},\"refusal\":{},\"verdict\":{},\"passport\":{passport}}}",
        json::string(&stage.name),
        json::string(&stage.owner_crate),
        json::string(stage.outcome.label()),
        json::optional(stage.outcome.refusal()),
        json::string(stage.verdict.label()),
    ))
}

fn in_words(stage: &StageRecord) -> String {
    let more = match &stage.outcome {
        StageOutcome::Absent { crate_name } => format!(" ({crate_name} is not built yet)"),
        StageOutcome::Refused { code, .. } => format!(" ({code})"),
        StageOutcome::Failed { error } => format!(" ({error})"),
        StageOutcome::Evaluated | StageOutcome::Indeterminate { .. } => String::new(),
    };
    format!("{}: {}{more}", stage.name, stage.outcome.label())
}

pub(crate) fn run(args: &[String], sources: &Sources) -> Outcome {
    let mut asked = asked(args)?;
    asked.root = sources.private_root(&asked.root)?;
    let listed = index(&asked.root)?;
    let journey = listed
        .iter()
        .find(|j| j.id == asked.id || j.aliases.iter().any(|alias| alias == asked.id))
        .ok_or_else(|| {
            let names: Vec<String> = listed
                .iter()
                .map(|j| {
                    [std::slice::from_ref(&j.id), &j.aliases]
                        .concat()
                        .join(" or ")
                })
                .collect();
            Refused::usage(
                format!("data/journeys/INDEX.toml lists no journey {:?}", asked.id),
                format!("Run one of: {}.", names.join(", ")),
            )
        })?;
    let dir = asked.root.join("data/journeys").join(&journey.dir);
    let bundle = Bundle::from_dir(&dir).map_err(|e| unreadable(&dir, e))?;
    let spec = JourneySpec::from_bundle(&bundle).map_err(|e| {
        Refused::usage(
            format!("{}: {e}", journey.id),
            "Correct the named field or file in this journey before running it.",
        )
    })?;
    let known = |profile: &str| spec.profiles.iter().any(|p| p == profile);
    if asked
        .profile
        .map_or(!spec.profiles.is_empty(), |p| !known(p))
    {
        let fix = if spec.profiles.is_empty() {
            "Leave out --profile.".to_owned()
        } else {
            format!("Add --profile {}.", spec.profiles.join(" or --profile "))
        };
        // In words: `{:?}` printed `has the profiles []` for a journey without profiles, and never named the wrong one.
        let names = spec.profiles.join(" and ");
        let what = match asked.profile {
            Some(profile) if spec.profiles.is_empty() => {
                format!(
                    "{} has no profiles, so --profile {profile} does not fit it",
                    spec.id
                )
            }
            Some(profile) => format!(
                "{} has no profile {profile}: its profiles are {names}",
                spec.id
            ),
            None => format!("{} runs with one of its profiles: {names}", spec.id),
        };
        return Err(Refused::usage(what, fix));
    }

    let rights = RightsLedger {
        dir: asked.root.join(RIGHTS_DIR),
        ..entry::workspace_rights()
    };
    let rights_as_of = rights.as_of.to_string();
    if sources.surroundings().lines().next() != Some(rights_as_of.as_str()) {
        return Err(changed("the date"));
    }
    let request = Request {
        bundle,
        id: Some(journey.id.clone()),
        config: RunConfig {
            phase: Phase::M0,
            host: entry::local_host(),
            max_attempts: 2,
            claims_rows: claims_rows(&asked.root)?,
            invalidations: Vec::new(),
            events: EventRegister::new(),
            git_rev: rev_or_sentinel(Some(envelope::git_rev())),
            toolchain: "unrecorded".to_owned(),
            crates_linked: crates_linked(),
            profile: asked.profile.map(str::to_owned),
            corpus: Some(asked.root.join("data/chemdb")),
            rights: Some(rights),
        },
        bead: None,
    };
    let inputs = ledger_inputs(&asked.root, &journey.id, asked.profile, sources)?;
    let ran = ledger::execute(&request, &stages::library(), &inputs)
        .map_err(|e| Refused::internal(format!("the journey did not run: {e}")))?;

    let receipt = &ran.executed.receipt;
    same_contracts(&request, &inputs, receipt, sources.surroundings())?;
    let verdict = receipt.verdict();
    let reasons: &[String] = match &verdict {
        JourneyVerdict::Red(reasons) => reasons,
        JourneyVerdict::Green | JourneyVerdict::Neither => &[],
    };
    let stages: Vec<String> = receipt
        .stages
        .iter()
        .map(|stage| stage_json(receipt, stage))
        .collect::<Result<_, _>>()?;
    let summary: Vec<String> = receipt.stages.iter().map(in_words).collect();
    let limitations = [
        "Green means that every stage ended in a way the journey allows at this phase. It is not a claim about a material.",
        "The admission receipts in `receipt` were issued to the test harness while it ran. This program admits nothing.",
        "A profile that runs on synthetic cards, such as `known-answer`, checks the calculation. Its numbers describe no real foam.",
        "The revision is the one that the program was built from. The journey files are read when it runs.",
    ];
    let payload = format!(
        "{{\"schema\":\"fchem.journey-run.v1\",\"journey\":{},\"profile\":{},\"verdict\":{},\"reasons\":{},\"summary\":{},\"stages\":[{}],\"receipt\":{},\"ratchet\":{},\"log\":[{}],\"rights_as_of\":{},\"limitations\":{}}}",
        json::string(&receipt.journey),
        json::optional(receipt.profile.as_deref()),
        json::string(verdict.label()),
        json::strings(reasons),
        json::strings(&summary),
        stages.join(","),
        receipt.render().trim_end(),
        ledger::summary_json(&ran),
        ran.executed.lines.join(","),
        json::string(&rights_as_of),
        json::strings(&limitations),
    );
    if reasons.is_empty() {
        return Ok(payload);
    }
    // A red run is not an answer. If a refusal made it red, that refusal says what would help.
    let refusing = receipt
        .stages
        .iter()
        .filter(|stage| matches!(stage.verdict, StageVerdict::Red(_)))
        .find_map(|stage| match &stage.outcome {
            StageOutcome::Refused { code, decides } => Some((code, decides)),
            _ => None,
        });
    let what = format!("the journey is red: {}", reasons.join("; "));
    let mut refused = match refusing {
        Some((code, decides)) => Refused::typed(code, what, decides),
        None => Refused::typed(
            "FCHEM-GYM-JOURNEY-RED",
            what,
            "Read `payload.stages` for the stage that failed, and `payload.receipt` for its record.",
        ),
    };
    refused.payload = Some(payload);
    Err(refused)
}
