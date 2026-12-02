//! The corpus census and the per-endpoint refusal baseline at the pinned FrankenSim revision (plan §32.2, §11.1,
//! §11.3; BD-056.03).
//!
//! [`census`] recounts, from the bytes of FrankenSim's `data/matdb/` at the pinned checkout, what §32.2 states as FACT:
//! `seed-v1` pack directories and pack directories with a manifest, the uncertainty rows of every source file a
//! manifest names (its `source` lines) and how many of them are `unstated`, the claims that carry a `*_known [0,0]`
//! validity axis, and `kitchen-v1`'s manifests per class. Each count stands beside its §32.2 figure and the
//! difference; a difference is listed with the revision, never an error (the bead's failure table). The counts are
//! bound to the bytes counted by the [`super::lock::tree_digest`] of `data/matdb/`.
//!
//! Definitions (text level, no compile): a pack directory is a directory directly under `seed-v1/`; an uncertainty row
//! is a source line whose first field is `uncertainty`, `unstated` when its third field is `unstated`; a claim with a
//! `*_known [0,0]` axis is a distinct (pack directory, source file, claim id) with a `validity` line whose axis ends
//! `_known` and whose lower and upper bounds both parse as 0.
//!
//! The refusal baseline (§11.1; [U] default of BD-056.03: one query per key with every mandatory axis supplied, so a
//! refusal comes from the record, not the query). The imported records are the rows the `data/chemreg` `rekey.v1`
//! records re-key in the packs `upstream.lock` names (under OPEN-DATA-10, the five Tg rows of the four seed packs,
//! `parity-unverified`). Every registered key of the §8.2 key registry is an endpoint, and each endpoint is asked of
//! every imported record: the query is the record's own context, its validity bounds plus the re-key's added axes
//! ([`KeyQuery::from_validity`]), so every mandatory axis the key needs must come from the record, and
//! [`KeyRegistry::check_query`] answers or refuses (`FCHEM-ID-MISSING-AXIS`).
//!
//! What green does NOT prove: that the corpus is right, that FrankenSim's compiler reads these files as this text
//! count does (parity is unverified), or that the baseline is a monitored band (§11.3's band is set later from it).
//! Nothing here emits a number about a material; the counts carry no colour.

use super::lock::{Lockfile, TreeDigest, check_record_refs, matdb_tree, tree_digest};
use super::rekey::{SealedRekeys, SourcePack};
use crate::pack::hex;
use crate::refusal::{Refusal, Result, Rule};
use fchem_registry::{KeyQuery, KeyRegistry, Rekey};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// The census file's schema.
pub const CENSUS_SCHEMA: &str = "fchem.census.v1";
/// Where the census is committed (BD-056.03 [U] default `data/chemreg/census/m0.toml`, moved to the seal record's
/// directory because the dispatch scopes `data/chemreg` to the seal registry).
pub const CENSUS_FILE: &str = "docs/delivery/BD-056/census.toml";
/// The seed corpus and the kitchen corpus under a FrankenSim checkout.
pub const SEED_V1: &str = "data/matdb/seed-v1";
pub const KITCHEN_V1: &str = "data/matdb/kitchen-v1";

/// §32.2's figures: (count name, figure, the revision §32.2 states it at, the §32.2 source).
pub const PLAN_FIGURES: [(&str, u64, &str, &str); 5] = [
    (
        "seed_v1_pack_dirs",
        874,
        "6383b27",
        "§32.2: 874 packs at 6383b27 (E013; B4's count)",
    ),
    (
        "seed_v1_manifests",
        873,
        "fc82b4a",
        "§32.2: 873 pack directories with a manifest at fc82b4a",
    ),
    (
        "seed_v1_uncertainty_rows",
        6397,
        "not stated",
        "§32.2: 6,397 uncertainty rows (B4; C032)",
    ),
    (
        "seed_v1_unstated_rows",
        6218,
        "not stated",
        "§32.2: 6,218 (97.2 %) of them unstated (B4; C032)",
    ),
    (
        "seed_v1_known_zero_claims",
        3805,
        "not stated",
        "§32.2: 3,805 of 6,397 claims carry a *_known [0,0] axis (X1 §3.1)",
    ),
];

/// §32.2's `kitchen-v1` classes and counts.
pub const PLAN_KITCHEN: [(&str, u64); 7] = [
    ("dielectrics", 6),
    ("foods", 68),
    ("gases", 4),
    ("kinetics", 16),
    ("oils", 8),
    ("refrigerants", 5),
    ("surfaces", 11),
];

/// One endpoint of the refusal baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub key: String,
    pub method: &'static str,
    pub mandatory_axes: usize,
    pub asked: u64,
    pub refused: u64,
    /// The §29.6 codes the refusals carry, with counts.
    pub codes: BTreeMap<String, u64>,
    /// The mandatory axis each refusal names, with counts.
    pub axes: BTreeMap<String, u64>,
}

/// The census and the baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Census {
    pub frankensim_rev: String,
    pub matdb: TreeDigest,
    pub counts: BTreeMap<&'static str, u64>,
    pub sources_by_format: BTreeMap<String, u64>,
    pub kitchen: BTreeMap<String, u64>,
    /// The imported records: (pack id, claim id, source key, target key).
    pub records: Vec<(String, String, String, String)>,
    pub endpoints: Vec<Endpoint>,
}

fn census_refusal(why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::UpstreamHash,
        why,
        "count only a complete pinned checkout; a source file a manifest names must exist and be UTF-8",
    )
}

fn sorted_entries(dir: &Path) -> Result<Vec<(String, std::path::PathBuf, bool)>> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| Refusal::io("list census directory", &e))? {
        let entry = entry.map_err(|e| Refusal::io("list census directory", &e))?;
        let name = entry.file_name().into_string().map_err(|n| {
            census_refusal(format!("{} holds a non-UTF-8 name {n:?}", dir.display()))
        })?;
        let is_dir = entry
            .file_type()
            .map_err(|e| Refusal::io("stat census entry", &e))?
            .is_dir();
        out.push((name, entry.path(), is_dir));
    }
    out.sort();
    Ok(out)
}

fn read_text(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| Refusal::io("read census file", &e))?;
    String::from_utf8(bytes).map_err(|_| census_refusal(format!("{} is not UTF-8", path.display())))
}

fn count_manifests(dir: &Path) -> Result<u64> {
    let mut n = 0;
    for (name, path, is_dir) in sorted_entries(dir)? {
        if is_dir {
            n += count_manifests(&path)?;
        } else if name == "manifest.tsv" {
            n += 1;
        }
    }
    Ok(n)
}

fn zero(text: &str) -> bool {
    text.parse::<f64>().is_ok_and(|v| v == 0.0)
}

/// Recount `seed-v1` and `kitchen-v1` under `frankensim` (text level).
fn count_corpus(frankensim: &Path, census: &mut Census) -> Result<()> {
    let seed = frankensim.join(SEED_V1);
    let (mut dirs, mut manifests, mut sources) = (0u64, 0u64, 0u64);
    let (mut uncertainty, mut unstated) = (0u64, 0u64);
    let mut known_zero: BTreeSet<(String, String, String)> = BTreeSet::new();
    for (name, path, is_dir) in sorted_entries(&seed)? {
        if !is_dir {
            continue;
        }
        dirs += 1;
        let manifest = path.join("manifest.tsv");
        if !manifest.is_file() {
            continue;
        }
        manifests += 1;
        for line in read_text(&manifest)?.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields[0] != "source" {
                continue;
            }
            let (Some(file), Some(format)) = (fields.get(2), fields.get(3)) else {
                return Err(census_refusal(format!(
                    "{name}/manifest.tsv: a source line without file and format: {line:?}"
                )));
            };
            sources += 1;
            *census
                .sources_by_format
                .entry((*format).to_owned())
                .or_default() += 1;
            for row in read_text(&path.join(file))?.lines().skip(1) {
                let f: Vec<&str> = row.split('\t').collect();
                match f[0] {
                    "uncertainty" => {
                        uncertainty += 1;
                        if f.get(2) == Some(&"unstated") {
                            unstated += 1;
                        }
                    }
                    "validity"
                        if f.len() > 4 && f[2].ends_with("_known") && zero(f[3]) && zero(f[4]) =>
                    {
                        known_zero.insert((name.clone(), (*file).to_owned(), f[1].to_owned()));
                    }
                    _ => {}
                }
            }
        }
    }
    census.counts.insert("seed_v1_pack_dirs", dirs);
    census.counts.insert("seed_v1_manifests", manifests);
    census.counts.insert("seed_v1_source_files", sources);
    census
        .counts
        .insert("seed_v1_uncertainty_rows", uncertainty);
    census.counts.insert("seed_v1_unstated_rows", unstated);
    census
        .counts
        .insert("seed_v1_known_zero_claims", known_zero.len() as u64);
    let kitchen = frankensim.join(KITCHEN_V1);
    let mut total = 0;
    for (name, path, is_dir) in sorted_entries(&kitchen)? {
        if is_dir {
            let n = count_manifests(&path)?;
            total += n;
            census.kitchen.insert(name, n);
        }
    }
    census.counts.insert("kitchen_v1_manifests", total);
    Ok(())
}

/// The mandatory axis a `FCHEM-ID-MISSING-AXIS` refusal names (`… mandatory axis `<axis>` …`).
fn named_axis(reason: &str) -> String {
    reason
        .split_once("mandatory axis `")
        .and_then(|(_, rest)| rest.split_once('`'))
        .map_or_else(|| "-".to_owned(), |(axis, _)| axis.to_owned())
}

/// The context of one source row: its `validity` lines as axis → (lower, upper).
fn row_bounds(pack: &SourcePack, claim_id: &str) -> Result<BTreeMap<String, (f64, f64)>> {
    let row = pack.row(claim_id).ok_or_else(|| {
        census_refusal(format!(
            "{} has no claim {claim_id}",
            pack.reference().pack_id()
        ))
    })?;
    let mut bounds = BTreeMap::new();
    for (_, line) in row.lines() {
        let text = std::str::from_utf8(line)
            .map_err(|_| census_refusal(format!("{claim_id}: a non-UTF-8 row")))?;
        let f: Vec<&str> = text.split('\t').collect();
        if f[0] != "validity" {
            continue;
        }
        let parse = |s: &str| {
            s.parse::<f64>().map_err(|_| {
                census_refusal(format!("{claim_id}: validity bound {s:?} is not a number"))
            })
        };
        if f.len() < 5 {
            return Err(census_refusal(format!(
                "{claim_id}: short validity line {text:?}"
            )));
        }
        bounds.insert(f[2].to_owned(), (parse(f[3])?, parse(f[4])?));
    }
    Ok(bounds)
}

/// The refusal baseline over the records `records` re-key in the packs `lock` names.
fn baseline(
    frankensim: &Path,
    lock: &Lockfile,
    records: Vec<Rekey>,
    keys: &KeyRegistry,
    census: &mut Census,
) -> Result<()> {
    check_record_refs(lock, &records)?;
    let packs = lock
        .packs
        .iter()
        .map(|p| SourcePack::read_seed(frankensim, &p.pack_id))
        .collect::<Result<Vec<_>>>()?;
    let sealed = SealedRekeys::seal(records, keys)?;
    let view = sealed.rekeyer().read(&packs)?;
    let mut contexts = Vec::new();
    for claim in view.claims() {
        let pack = packs
            .iter()
            .find(|p| p.reference() == claim.pack())
            .ok_or_else(|| census_refusal("a re-keyed claim names a pack that was not read"))?;
        let mut bounds = row_bounds(pack, claim.claim_id())?;
        for axis in claim.added_axes() {
            let (lo, hi) = axis.bounds();
            bounds.insert(axis.name().to_owned(), (f64::from(lo), f64::from(hi)));
        }
        census.records.push((
            claim.pack().pack_id().to_owned(),
            claim.claim_id().to_owned(),
            claim.source_key().to_owned(),
            claim.target_key().to_owned(),
        ));
        contexts.push(bounds);
    }
    for entry in keys.entries() {
        let mut endpoint = Endpoint {
            key: entry.name().to_owned(),
            method: entry.method().as_str(),
            mandatory_axes: entry.mandatory_axes().len(),
            asked: 0,
            refused: 0,
            codes: BTreeMap::new(),
            axes: BTreeMap::new(),
        };
        for bounds in &contexts {
            endpoint.asked += 1;
            let query = KeyQuery::from_validity(entry.name(), bounds);
            if let Err(e) = keys.check_query(&query) {
                endpoint.refused += 1;
                let code = e
                    .code()
                    .map_or_else(|| "uncoded".to_owned(), |c| c.to_string());
                *endpoint.codes.entry(code).or_default() += 1;
                let axis = e
                    .refusal()
                    .map_or_else(|| "-".to_owned(), |r| named_axis(&r.reason));
                *endpoint.axes.entry(axis).or_default() += 1;
            }
        }
        census.endpoints.push(endpoint);
    }
    Ok(())
}

/// Count the corpus under the pinned checkout `frankensim` and run the refusal baseline over the records under
/// `rekey_dir` (`data/chemreg/rekey`) and the packs `lock` names. Refuses a lock at another revision.
pub fn census(frankensim: &Path, lock: &Lockfile, rekey_dir: &Path) -> Result<Census> {
    if lock.frankensim_rev != super::FRANKENSIM_REV {
        return Err(census_refusal(format!(
            "upstream.lock is at {}, not the pinned {}",
            lock.frankensim_rev,
            super::FRANKENSIM_REV
        )));
    }
    let records = fchem_registry::record::rekey::load_dir(rekey_dir).map_err(|e| {
        Refusal::new(
            Rule::Rekey,
            format!("data/chemreg/rekey: {e}"),
            "fix the record set (BD-055) before the census",
        )
    })?;
    let mut census = Census {
        frankensim_rev: lock.frankensim_rev.clone(),
        matdb: tree_digest(&matdb_tree(frankensim))?,
        counts: BTreeMap::new(),
        sources_by_format: BTreeMap::new(),
        kitchen: BTreeMap::new(),
        records: Vec::new(),
        endpoints: Vec::new(),
    };
    count_corpus(frankensim, &mut census)?;
    baseline(frankensim, lock, records, &KeyRegistry::tg(), &mut census)?;
    Ok(census)
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn inline_map(map: &BTreeMap<String, u64>) -> String {
    if map.is_empty() {
        return "{}".to_owned();
    }
    let body: Vec<String> = map
        .iter()
        .map(|(k, v)| format!("{} = {v}", quote(k)))
        .collect();
    format!("{{ {} }}", body.join(", "))
}

impl Census {
    /// The count `name`, if counted.
    pub fn count(&self, name: &str) -> Option<u64> {
        self.counts.get(name).copied()
    }

    /// Every (count name, count, §32.2 figure, difference) where §32.2 states a figure.
    pub fn differences(&self) -> Vec<(&'static str, u64, u64, i64)> {
        PLAN_FIGURES
            .iter()
            .filter_map(|(name, plan, ..)| {
                let value = self.count(name)?;
                Some((*name, value, *plan, value as i64 - *plan as i64))
            })
            .collect()
    }

    /// The deterministic TOML text committed at [`CENSUS_FILE`].
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "# BD-056.03 corpus census and per-endpoint refusal baseline at the pinned FrankenSim rev (plan §32.2, §11.1,\n\
             # §11.3). Generated by `fchem-pack census`; never edit by hand. tests/census.rs recounts at the same rev\n\
             # and compares byte for byte. A difference from §32.2 is listed with the rev, never an error."
        );
        let _ = writeln!(out, "schema = {}", quote(CENSUS_SCHEMA));
        let _ = writeln!(out, "frankensim_rev = {}", quote(&self.frankensim_rev));
        let _ = writeln!(
            out,
            "matdb_tree = {}",
            quote(&format!("b3:{}", hex(&self.matdb.digest)))
        );
        let _ = writeln!(out, "matdb_files = {}", self.matdb.files);
        for (name, value) in &self.counts {
            out.push_str("\n[[count]]\n");
            let _ = writeln!(out, "name = {}", quote(name));
            let _ = writeln!(out, "value = {value}");
            if let Some((_, plan, rev, source)) = PLAN_FIGURES.iter().find(|f| f.0 == *name) {
                let _ = writeln!(out, "plan_value = {plan}");
                let _ = writeln!(out, "plan_rev = {}", quote(rev));
                let _ = writeln!(out, "plan_source = {}", quote(source));
                let _ = writeln!(out, "difference = {}", *value as i64 - *plan as i64);
            } else if *name == "kitchen_v1_manifests" {
                let _ = writeln!(out, "plan_value = 118");
                let _ = writeln!(out, "plan_rev = \"not stated\"");
                let _ = writeln!(out, "plan_source = \"§32.2: kitchen-v1 has 118\"");
                let _ = writeln!(out, "difference = {}", *value as i64 - 118);
            }
        }
        for (class, n) in &self.kitchen {
            out.push_str("\n[[kitchen]]\n");
            let _ = writeln!(out, "class = {}", quote(class));
            let _ = writeln!(out, "manifests = {n}");
            if let Some((_, plan)) = PLAN_KITCHEN.iter().find(|k| k.0 == class) {
                let _ = writeln!(out, "plan_value = {plan}");
                let _ = writeln!(out, "difference = {}", *n as i64 - *plan as i64);
            }
        }
        for (format, n) in &self.sources_by_format {
            out.push_str("\n[[source_format]]\n");
            let _ = writeln!(out, "format = {}", quote(format));
            let _ = writeln!(out, "sources = {n}");
        }
        out.push_str("\n[baseline]\n");
        let _ = writeln!(
            out,
            "definition = {}",
            quote(
                "every registered key is asked of every imported record; the query is the record's own context \
                 (validity bounds plus the re-key's added axes), so a refusal comes from the record, not the query \
                 (BD-056.03 [U] default)"
            )
        );
        let _ = writeln!(out, "imported_records = {}", self.records.len());
        for (pack, claim, source_key, target_key) in &self.records {
            out.push_str("\n[[baseline.record]]\n");
            let _ = writeln!(out, "pack_id = {}", quote(pack));
            let _ = writeln!(out, "claim_id = {}", quote(claim));
            let _ = writeln!(out, "source_key = {}", quote(source_key));
            let _ = writeln!(out, "target_key = {}", quote(target_key));
        }
        for e in &self.endpoints {
            out.push_str("\n[[endpoint]]\n");
            let _ = writeln!(out, "key = {}", quote(&e.key));
            let _ = writeln!(out, "method = {}", quote(e.method));
            let _ = writeln!(out, "mandatory_axes = {}", e.mandatory_axes);
            let _ = writeln!(out, "asked = {}", e.asked);
            let _ = writeln!(out, "refused = {}", e.refused);
            let _ = writeln!(
                out,
                "refusal_rate = {}",
                quote(&format!("{}/{}", e.refused, e.asked))
            );
            let _ = writeln!(out, "codes = {}", inline_map(&e.codes));
            let _ = writeln!(out, "axes = {}", inline_map(&e.axes));
        }
        out
    }
}
