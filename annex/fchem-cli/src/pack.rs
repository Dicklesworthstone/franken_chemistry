//! `fchem pack`: read-only views of the sealed corpus, through `fchem-packs`.

use std::path::{Path, PathBuf};

use fchem_elements::codec::ContentHash;
use fchem_packs::licence::map::LicenceMap;
use fchem_packs::lint::Registry;
use fchem_packs::rights::{
    Date, FREEZE_LATCH_FILE, FreezeLatch, RIGHTS_DIR, RightsProfile, audit_artefact,
    load_records_dir,
};
use fchem_packs::seal::{Partition, SealedCorpus, SealedPack};
use fchem_registry::ChemregSeal;

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

const PARTITIONS: [Partition; 4] = [
    Partition::Root,
    Partition::Models,
    Partition::ShareAlike,
    Partition::Inferred,
];

/// `fchem-packs` rules without a catalogue code get a stable name here, which the envelope marks `proposed`.
pub(crate) fn refused(error: &fchem_packs::Refusal) -> Refused {
    if matches!(error.rule, fchem_packs::Rule::Io) {
        return Refused::usage(&error.reason, &error.repair);
    }
    Refused::typed(
        error.code().unwrap_or("FCHEM-DATA-PACK-RULE"),
        format!("{}: {}", error.rule.name(), error.reason),
        &error.repair,
    )
}

/// Where a reader finds the ids of the sealed packs.
pub(crate) const LIST_PACKS: &str = "Run `fchem pack verify` to list the sealed packs.";

/// A refusal for an id that is not among the `known` ones. The library tells a curator how to add an entry, but here
/// somebody typed the id, so the fix names the known ids within two edits of it, or says where they are listed.
pub(crate) fn unknown_id<'a>(
    error: &fchem_packs::Refusal,
    id: &str,
    known: impl Iterator<Item = &'a str>,
    list: &str,
) -> Refused {
    let near: Vec<&str> = known
        .filter(|known| crate::distance(known, id) <= 2)
        .collect();
    let fix = if near.is_empty() {
        list.to_owned()
    } else {
        format!("Did you mean {}?", near.join(" or "))
    };
    Refused {
        fix,
        ..refused(error)
    }
}

/// The private copy of the root, the value of each of `flags`, and the other words.
type Options<'a, const N: usize> = (PathBuf, [Option<&'a str>; N], Vec<&'a str>);

/// Read `--root DIR` and the options in `flags`, each of which takes a value.
pub(crate) fn options<'a, const N: usize>(
    args: &'a [String],
    sources: &Sources,
    flags: [&str; N],
) -> Result<Options<'a, N>, Refused> {
    let (mut root, mut given, mut rest) = (None, [None; N], Vec::new());
    let mut args = args.iter().map(String::as_str);
    while let Some(arg) = args.next() {
        let slot = if arg == "--root" {
            &mut root
        } else if let Some(at) = flags.iter().position(|flag| *flag == arg) {
            &mut given[at]
        } else if arg.starts_with('-') {
            return Err(Refused::usage(
                format!("unknown option {arg:?}"),
                "Run the verb with --help.",
            ));
        } else {
            rest.push(arg);
            continue;
        };
        let value = args.next().ok_or_else(|| {
            Refused::usage(format!("{arg} needs a value"), "Run the verb with --help.")
        })?;
        if arg == "--date" && value.starts_with("--") {
            return Err(Refused::usage(
                format!("--date needs a date before {value}"),
                "Write --date YYYY-MM-DD.",
            ));
        }
        if slot.replace(value).is_some() {
            return Err(Refused::usage(
                format!("{arg} is given twice"),
                "Give it once.",
            ));
        }
    }
    let root = sources.private_root(Path::new(root.unwrap_or(".")))?;
    if !root.join("data/chemdb").is_dir() {
        return Err(Refused::usage(
            format!("{} has no data/chemdb", root.display()),
            "Run from the repository root, or pass --root DIR.",
        ));
    }
    Ok((root, given, rest))
}

/// Read a partition and check its packs against its SEAL.
pub(crate) fn sealed(root: &Path, partition: Partition) -> Result<SealedCorpus, Refused> {
    let corpus = SealedCorpus::scan(&root.join(partition.relative_dir()), partition)
        .map_err(|e| refused(&e))?;
    corpus.check_seal_file().map_err(|e| refused(&e))?;
    Ok(corpus)
}

fn hash(bytes: [u8; 32]) -> String {
    json::string(&format!("b3:{}", ContentHash(bytes).to_hex()))
}

fn pack_json(partition: Partition, pack: &SealedPack) -> String {
    let sources: Vec<String> = pack
        .claims_per_source
        .iter()
        .map(|(source, claims)| {
            format!(
                "{{\"source\":{},\"claims\":{claims}}}",
                json::string(source)
            )
        })
        .collect();
    let parts: Vec<&str> = pack
        .composite
        .parts
        .iter()
        .map(|part| part.name.as_str())
        .collect();
    format!(
        "\"pack_id\":{},\"partition\":{},\"kind\":{},\"origin\":{},\"role\":{},\"licence_tier\":{},\"licence\":{},\"consumer\":{},\"content_hash\":{},\"composite_digest\":{},\"parts\":{},\"sources\":[{}]",
        json::string(pack.composite.pack_id.as_str()),
        json::string(partition.relative_dir()),
        json::string(&pack.entry.kind),
        json::string(&pack.entry.origin),
        json::string(&pack.entry.role),
        json::string(&pack.rights.tier.to_string()),
        json::string(&pack.rights.licence),
        json::string(&pack.composite.consumer),
        hash(pack.entry.content_hash),
        hash(pack.entry.composite_digest),
        json::strings(&parts),
        sources.join(",")
    )
}

/// `pack inspect ID`.
pub(crate) fn inspect(args: &[String], sources: &Sources) -> Outcome {
    let (root, [], rest) = options(args, sources, [])?;
    let [id] = rest[..] else {
        return Err(Refused::usage(
            "inspect takes one pack id",
            "`fchem pack verify` lists the ids.",
        ));
    };
    let mut known = Vec::new();
    for partition in PARTITIONS {
        let corpus = sealed(&root, partition)?;
        if let Some(pack) = corpus
            .packs
            .values()
            .find(|p| p.entry.pack_id.as_str() == id)
        {
            return Ok(format!(
                "{{\"schema\":\"fchem.pack-inspect.v1\",{}}}",
                pack_json(partition, pack)
            ));
        }
        known.extend(corpus.packs.keys().map(|id| id.as_str().to_owned()));
    }
    // The library owns the refusal for a card outside the seal.
    match sealed(&root, Partition::Root)?.resolve(id) {
        Ok(_) => Err(Refused::internal(format!(
            "{id} resolved but was not listed"
        ))),
        Err(e) => {
            let known = known.iter().map(String::as_str);
            Err(unknown_id(&e, id, known, LIST_PACKS))
        }
    }
}

/// `pack verify`: the checks `fchem-pack seal` runs, without its `--write`.
pub(crate) fn verify(args: &[String], sources: &Sources) -> Outcome {
    let (root, [], rest) = options(args, sources, [])?;
    if !rest.is_empty() {
        return Err(Refused::usage(
            "verify takes no pack id",
            "It checks every partition.",
        ));
    }
    let map = root.join("data/chemreg/licence-map.toml");
    let registry = Registry::with_licence_map(LicenceMap::load(&map).map_err(|e| refused(&e))?);
    let mut partitions = Vec::new();
    for partition in PARTITIONS {
        let dir = partition.relative_dir();
        let corpus = sealed(&root, partition)?;
        if corpus.packs.is_empty() && !corpus.root.exists() {
            partitions.push(format!(
                "{{\"partition\":{},\"state\":\"absent, nothing checked\"}}",
                json::string(dir)
            ));
            continue;
        }
        for report in corpus.lint(&registry).map_err(|e| refused(&e))? {
            if report.blocked() {
                report.into_result().map_err(|e| refused(&e))?;
            }
        }
        let ids: Vec<&str> = corpus.packs.keys().map(|id| id.as_str()).collect();
        partitions.push(format!(
            "{{\"partition\":{},\"state\":\"seal agrees, lint clean\",\"packs\":{},\"seal\":{}}}",
            json::string(dir),
            json::strings(&ids),
            hash(corpus.digest)
        ));
    }
    let broken = |e: fchem_registry::Error| {
        Refused::typed(
            "FCHEM-DATA-PACK-RULE",
            format!("data/chemreg: {e}"),
            "Restore the registry, or reseal it with `fchem-pack seal --write` after the licence check.",
        )
    };
    let chemreg = ChemregSeal::scan(&root.join("data/chemreg")).map_err(broken)?;
    chemreg.check_seal_file().map_err(broken)?;
    Ok(format!(
        "{{\"schema\":\"fchem.pack-verify.v1\",\"partitions\":[{}],\"chemreg\":{{\"state\":\"seal agrees\",\"records\":{},\"files\":{}}},\"limitations\":[\"An agreeing seal shows that no sealed byte changed. It says nothing about whether a source is right.\"]}}",
        partitions.join(","),
        chemreg.records,
        chemreg.files.len()
    ))
}

/// What the records under `root` allow for `artefact`.
///
/// With no date, every grant that can expire counts as expired. The wall clock is never read. `unrecorded` words the
/// refusal for an artefact without a record, from the library's refusal and the artefacts that have one.
pub(crate) fn profile(
    root: &Path,
    artefact: &str,
    date: Option<&str>,
    unrecorded: impl FnOnce(&fchem_packs::Refusal, &[&str]) -> Refused,
) -> Result<RightsProfile, Refused> {
    // Somebody typed the date, so one that does not parse is a usage error, not a right that is missing.
    let as_of = Date::parse(date.unwrap_or("9999-12-31")).map_err(|e| {
        Refused::usage(
            format!("--date: {}", e.reason),
            "Write the date as YYYY-MM-DD, such as 2026-12-25.",
        )
    })?;
    let records = load_records_dir(&root.join(RIGHTS_DIR)).map_err(|e| refused(&e))?;
    let latch_path = root.join(FREEZE_LATCH_FILE);
    let latch = match std::fs::read_to_string(&latch_path) {
        Ok(text) => Some(FreezeLatch::parse(&text).map_err(|e| refused(&e))?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(Refused::usage(
                format!("{}: {e}", latch_path.display()),
                "Make the freeze latch readable.",
            ));
        }
    };
    audit_artefact(artefact, &records, as_of, latch.as_ref()).map_err(|e| {
        let known: Vec<&str> = records.keys().map(String::as_str).collect();
        unrecorded(&e, &known)
    })
}

/// `pack rights ARTEFACT`.
pub(crate) fn rights(args: &[String], sources: &Sources) -> Outcome {
    let (root, [date], rest) = options(args, sources, ["--date"])?;
    let [artefact] = rest[..] else {
        return Err(Refused::usage(
            "rights takes one artefact id",
            "The records are in data/chemreg/rights.",
        ));
    };
    let profile = profile(&root, artefact, date, |e, known| {
        unknown_id(
            e,
            artefact,
            known.iter().copied(),
            "The files in data/chemreg/rights are named for the artefacts that have a record. A new artefact needs a two-curator record there.",
        )
    })?;
    let rows: Vec<String> = profile
        .rows
        .iter()
        .map(|row| {
            let conditions: Vec<String> =
                row.conditions.iter().map(|c| c.encode_token()).collect();
            format!(
                "{{\"purpose\":{},\"allowed\":{},\"scope\":{},\"conditions\":{},\"provisional_expiry\":{}}}",
                json::string(row.purpose.as_str()),
                row.allowed,
                json::string(&row.scope),
                json::strings(&conditions),
                json::optional(row.provisional_expiry.map(|d| d.to_string()).as_deref())
            )
        })
        .collect();
    Ok(format!(
        "{{\"schema\":\"fchem.pack-rights.v1\",\"artefact\":{},\"record_id\":{},\"basis\":{},\"licence_tier\":{},\"as_of\":{},\"purposes\":[{}]}}",
        json::string(&profile.artefact),
        json::string(profile.record_id.as_str()),
        json::string(&profile.basis),
        json::string(&profile.computed_tier.to_string()),
        json::string(date.unwrap_or("no date given: grants that can expire are denied")),
        rows.join(",")
    ))
}
