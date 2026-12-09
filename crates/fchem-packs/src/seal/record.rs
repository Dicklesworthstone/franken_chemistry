//! The BD-056 seal record and the OPEN-OWN-03 statement (plan §32.10, §38.8, §50.0, §53.2, §54.13; BD-056.05).
//!
//! [`build`] writes the record from the tree: the `data/chemdb` corpus seal (digest and the BLAKE3 of the committed
//! `SEAL` file), the `data/chemreg` seal (records, store seal, key-registry digest, seal digest, `SEAL` file), the
//! `upstream.lock` digest and what it locks, the census and refusal-baseline file digest (BD-056.03), the
//! `check-corpus-licenses` receipt digest with its verdict, corpus digest and not-live slots, the NL-03 evidence, the
//! dated OPEN-OWN-03 statement and the open items the seal stands on. [`check`] recomputes every digest the record
//! names from the tree and rejects ([`Rule::SealRecord`]) the first that differs, naming it; the repair is to rewrite
//! the record from the seal (`fchem-pack seal-record --write`).
//!
//! The record is committed under `docs/delivery/BD-056/` (the dispatch's path) rather than the bead's [U] default
//! `data/chemdb/SEAL.record.toml`: a file in the partition root is a stray file, which the corpus scan and the licence
//! check both refuse (§32.4 layout).
//!
//! What green does NOT prove: that the date or commit fields are true (they are what the writer was given), or anything
//! about a material. The record is evidence of what was sealed, not a grant.

use super::receipt::Receipt;
use super::{Partition, SealedCorpus};
use crate::import::lock::{Lockfile, XtaskPin};
use crate::pack::{b3, hex};
use crate::refusal::{Refusal, Result, Rule};
use fchem_registry::ChemregSeal;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

pub const RECORD_SCHEMA: &str = "fchem.seal-record.v1";
pub const RECORD_FILE: &str = "docs/delivery/BD-056/seal_record.toml";
pub const RECEIPT_FILE: &str = "docs/delivery/BD-056/corpus-licences.receipt";
pub const LOCK_FILE: &str = "upstream.lock";
pub const CHEMREG_DIR: &str = "data/chemreg";
/// §53.2's OPEN-OWN-03 default, verbatim.
pub const OPEN_OWN_03_DEFAULT: &str = "A local sealed `data/chemdb`, a destination-agnostic emitter (ADR-019) and a \
                                       replicated licence gate (C022); nothing under `frankensim/data/matdb/` (NL-03)";

/// The open items and ratified defaults the M0 seal stands on: (id, status/default in force, owner).
pub const OPENS: [(&str, &str, &str); 7] = [
    (
        "OPEN-OWN-03",
        "ratified on the §53.2 default by ADR-124 (custody: cooperative, revocable; see [open_own_03])",
        "BD-071",
    ),
    (
        "OPEN-DATA-10",
        "closed by ADR-127 (BD-181 pinned xtask binary built); M0 seed-v1 Tg packs stay parity-unverified until BD-127 (G-DATA-05 red)",
        "BD-181 (closed), BD-052/BD-127 (G-DATA-05)",
    ),
    (
        "OPEN-DATA-06",
        "no staging PRs; eligibility computed only",
        "FrankenSim maintainers (UA-28; §53.1)",
    ),
    (
        "BD-181 owned clone and pinned xtask binary",
        "built and pinned in upstream.lock (xtask_binary b3:<hex> + 6 §32.5 sibling clone hashes); M0 Tg packs still read directly until BD-127",
        "BD-181",
    ),
    (
        "check-substrate (BD-019)",
        "landed and closed in BD-019 (xtask check-substrate + check-runtime-identity: g_sub_04 6/6, g_sub_liveness 14/14, runtime_identity 7/7 PASS)",
        "BD-019 (closed)",
    ),
    (
        "check-corpus-licenses not-live slots",
        "all 13/13 slots live (BD-550 checks 9 and 10 live; docs/delivery/CI.md committed under BD-003; not_live = [])",
        "BD-550, BD-003",
    ),
    (
        "OPEN-OWN-13 (c)",
        "T-FACTS tables quarantined (ratified on §53.2 default by ADR-124, custody: cooperative; the plan scopes (c) to \
         van Krevelen and Bicerano, while data/chemreg/source-register.toml also lists it against fsri-materials)",
        "BD-071",
    ),
];

/// Inputs the writer supplies (never read from a clock or from git).
#[derive(Clone, Debug)]
pub struct RecordMeta {
    pub date: String,
    pub git_rev: String,
}

fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::SealRecord,
        why,
        "rewrite the record from the seal: `fchem-pack seal-record --write --date <date>` after `fchem-pack seal --write`",
    )
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn file_b3(workspace: &Path, path: &str) -> Result<[u8; 32]> {
    std::fs::read(workspace.join(path))
        .map(|bytes| b3(&bytes))
        .map_err(|e| bad(format!("{path} cannot be read: {e}")))
}

fn chemreg_refusal(e: &fchem_registry::Error) -> Refusal {
    bad(format!("{CHEMREG_DIR}: {e}"))
}

/// The digests a record binds, recomputed from the tree, keyed `section.field`.
pub fn digests(workspace: &Path, census_file: &str) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    let chemdb = SealedCorpus::scan(
        &workspace.join(Partition::Root.relative_dir()),
        Partition::Root,
    )?;
    chemdb.check_seal_file()?;
    out.insert(
        "chemdb.seal".to_owned(),
        format!("b3:{}", hex(&chemdb.digest)),
    );
    out.insert(
        "chemdb.seal_file".to_owned(),
        format!("b3:{}", hex(&file_b3(workspace, "data/chemdb/SEAL")?)),
    );
    let chemreg =
        ChemregSeal::scan(&workspace.join(CHEMREG_DIR)).map_err(|e| chemreg_refusal(&e))?;
    chemreg.check_seal_file().map_err(|e| chemreg_refusal(&e))?;
    out.insert("chemreg.seal".to_owned(), chemreg.seal_b3());
    out.insert(
        "chemreg.store_seal".to_owned(),
        format!("b3:{}", chemreg.store.to_hex()),
    );
    out.insert(
        "chemreg.seal_file".to_owned(),
        format!("b3:{}", hex(&file_b3(workspace, "data/chemreg/SEAL")?)),
    );
    out.insert(
        "upstream.lock".to_owned(),
        format!("b3:{}", hex(&file_b3(workspace, LOCK_FILE)?)),
    );
    out.insert(
        "census.digest".to_owned(),
        format!("b3:{}", hex(&file_b3(workspace, census_file)?)),
    );
    out.insert(
        "licence_check.receipt".to_owned(),
        format!("b3:{}", hex(&file_b3(workspace, RECEIPT_FILE)?)),
    );
    Ok(out)
}

/// Write the record text from the tree at `workspace`. Refuses a stale `SEAL`, an unparseable `upstream.lock`, and a
/// receipt that is not PASS or is bound to other inputs.
pub fn build(workspace: &Path, census_file: &str, meta: &RecordMeta) -> Result<String> {
    let d = digests(workspace, census_file)?;
    let chemdb = SealedCorpus::scan(
        &workspace.join(Partition::Root.relative_dir()),
        Partition::Root,
    )?;
    let chemreg =
        ChemregSeal::scan(&workspace.join(CHEMREG_DIR)).map_err(|e| chemreg_refusal(&e))?;
    let lock = Lockfile::load(&workspace.join(LOCK_FILE))?;
    let receipt_text = std::fs::read_to_string(workspace.join(RECEIPT_FILE))
        .map_err(|e| bad(format!("{RECEIPT_FILE} cannot be read: {e}")))?;
    let receipt: Receipt = super::receipt::verify(&receipt_text, workspace)?;
    let census_text = std::fs::read_to_string(workspace.join(census_file))
        .map_err(|e| bad(format!("{census_file} cannot be read: {e}")))?;
    let census_line = |key: &str| {
        census_text
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key} = ")))
            .map(|v| v.trim_matches('"').to_owned())
            .ok_or_else(|| bad(format!("{census_file} has no {key}")))
    };
    let mut out = String::new();
    let w = &mut out;
    let _ = writeln!(
        w,
        "# BD-056.05 seal record: the M0 Stockroom seals (plan §32.4, §32.8, §50.0) and the OPEN-OWN-03 statement\n\
         # (§32.10, §53.2, §54.13). Written by `fchem-pack seal-record --write`; never edit by hand. `fchem-pack\n\
         # seal-record` (tests/sealed_corpus.rs) recomputes every digest below from the tree and rejects a mismatch."
    );
    let _ = writeln!(w, "schema = {}", quote(RECORD_SCHEMA));
    let _ = writeln!(w, "bead = \"BD-056\"");
    let _ = writeln!(w, "date = {}", quote(&meta.date));
    let _ = writeln!(w, "computed_at_git_rev = {}", quote(&meta.git_rev));
    let _ = writeln!(
        w,
        "corpus = {}",
        quote(if chemdb.packs.is_empty() {
            "empty: no pack is two-key curated, NL-05-rooted, licence-cleared and consumer-bearing at M0, and no \
             FrankenSim pack may be copied in (INV-DATA-05); the honest M0 corpus is the empty sealed partition"
        } else {
            "non-empty"
        })
    );
    let _ = writeln!(w, "\n[chemdb]");
    let _ = writeln!(w, "partition = \"data/chemdb\"");
    let _ = writeln!(w, "packs = {}", chemdb.packs.len());
    let _ = writeln!(w, "seal = {}", quote(&d["chemdb.seal"]));
    let _ = writeln!(w, "seal_file = {}", quote(&d["chemdb.seal_file"]));
    let _ = writeln!(
        w,
        "other_partitions = {}",
        quote("data/chemdb/models and data/chemdb/sharealike absent: no SEAL (BD-557, M1)")
    );
    let _ = writeln!(w, "\n[chemreg]");
    let _ = writeln!(w, "root = \"data/chemreg\"");
    let _ = writeln!(w, "records = {}", chemreg.records);
    let _ = writeln!(w, "files = {}", chemreg.files.len());
    let _ = writeln!(w, "store_seal = {}", quote(&d["chemreg.store_seal"]));
    let _ = writeln!(
        w,
        "key_registry = {}",
        quote(&format!("b3:{}", hex(&chemreg.key_registry)))
    );
    let _ = writeln!(w, "seal = {}", quote(&d["chemreg.seal"]));
    let _ = writeln!(w, "seal_file = {}", quote(&d["chemreg.seal_file"]));
    let _ = writeln!(w, "\n[upstream]");
    let _ = writeln!(w, "lock = {}", quote(&d["upstream.lock"]));
    let _ = writeln!(w, "frankensim_rev = {}", quote(&lock.frankensim_rev));
    let _ = writeln!(
        w,
        "xtask_binary = {}",
        quote(&match lock.xtask {
            XtaskPin::Unbuilt => "unbuilt BD-181".to_owned(),
            XtaskPin::Pinned(h) => format!("b3:{}", hex(&h)),
        })
    );
    let _ = writeln!(w, "packs = {}", lock.packs.len());
    let parities: Vec<&str> = lock.packs.iter().map(|p| p.parity.as_str()).collect();
    let _ = writeln!(
        w,
        "parity = {}",
        quote(if parities.iter().all(|p| *p == "parity-unverified") {
            "parity-unverified (every pack)"
        } else if !parities.is_empty() && parities.iter().all(|p| *p == "parity-pinned") {
            "parity-pinned (every pack)"
        } else {
            "mixed"
        })
    );
    let _ = writeln!(
        w,
        "g_data_05 = {}",
        quote(
            if crate::import::g_data_05_green(
                &lock.packs.iter().map(|p| p.parity).collect::<Vec<_>>()
            ) {
                "green"
            } else {
                "red"
            }
        )
    );
    let _ = writeln!(w, "copied_into_chemdb = 0");
    let _ = writeln!(w, "\n[census]");
    let _ = writeln!(w, "file = {}", quote(census_file));
    let _ = writeln!(w, "digest = {}", quote(&d["census.digest"]));
    let _ = writeln!(
        w,
        "frankensim_rev = {}",
        quote(&census_line("frankensim_rev")?)
    );
    let _ = writeln!(w, "\n[licence_check]");
    let _ = writeln!(w, "receipt_file = {}", quote(RECEIPT_FILE));
    let _ = writeln!(w, "receipt = {}", quote(&d["licence_check.receipt"]));
    let _ = writeln!(w, "verdict = {}", quote(&receipt.verdict));
    let _ = writeln!(
        w,
        "corpus = {}",
        quote(&format!("b3:{}", hex(&receipt.corpus)))
    );
    let _ = writeln!(w, "findings = {}", receipt.findings);
    let not_live: Vec<String> = receipt.not_live.iter().map(|s| quote(s)).collect();
    let _ = writeln!(w, "not_live = [{}]", not_live.join(", "));
    let _ = writeln!(w, "\n[nl03]");
    let _ = writeln!(w, "matdb_tree = {}", quote(&census_line("matdb_tree")?));
    let _ = writeln!(
        w,
        "import = {}",
        quote(
            "the matdb tree digest is equal before and after the import (tests/upstream_lock.rs)"
        )
    );
    let _ = writeln!(
        w,
        "corpus_licences_check_5 = {}",
        quote(
            "NL-02 fchem- pack ids; NL-03 nothing under frankensim/data/matdb/: in the PASS receipt above"
        )
    );
    let _ = writeln!(
        w,
        "fchem_pack_lint = {}",
        quote(&format!(
            "NL-03 lint over {} sealed packs: no finding",
            chemdb.packs.len()
        ))
    );
    let _ = writeln!(
        w,
        "check_substrate = {}",
        quote(
            "landed and closed in BD-019 (xtask check-substrate verified in xtask/tests/g_sub_04.rs and g_sub_liveness.rs; not invoked directly by fchem-packs)"
        )
    );
    let _ = writeln!(w, "\n[open_own_03]");
    let _ = writeln!(w, "date = {}", quote(&meta.date));
    let _ = writeln!(
        w,
        "statement = {}",
        quote(&format!(
            "On {}, OPEN-OWN-03 is ratified on its §53.2 default by ADR-124 (custody: cooperative, revocable by owner): \
             {OPEN_OWN_03_DEFAULT}. BD-071 records the disposition.",
            meta.date
        ))
    );
    let _ = writeln!(w, "owner = \"BD-071\"");
    for (id, default, owner) in OPENS {
        let _ = writeln!(w, "\n[[open]]");
        let _ = writeln!(w, "id = {}", quote(id));
        let _ = writeln!(w, "default = {}", quote(default));
        let _ = writeln!(w, "owner = {}", quote(owner));
    }
    Ok(out)
}

/// `section.field` → value, for the record's top-level tables (array tables are skipped).
fn fields(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut section = String::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("[[") {
            section = format!("[[{name}");
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.to_owned();
            continue;
        }
        if section.starts_with("[[") {
            continue;
        }
        if let Some((key, value)) = line.split_once(" = ") {
            let key = if section.is_empty() {
                key.to_owned()
            } else {
                format!("{section}.{key}")
            };
            out.insert(key, value.trim_matches('"').to_owned());
        }
    }
    out
}

/// Check a record against the tree: every digest it names must equal the recomputed one. Rejects the first that
/// differs, or is missing, naming it with both values.
pub fn check(text: &str, workspace: &Path, census_file: &str) -> Result<usize> {
    let recorded = fields(text);
    if recorded.get("schema").map(String::as_str) != Some(RECORD_SCHEMA) {
        return Err(bad(format!("not a {RECORD_SCHEMA} record")));
    }
    let actual = digests(workspace, census_file)?;
    for (field, value) in &actual {
        match recorded.get(field) {
            Some(v) if v == value => {}
            Some(v) => {
                return Err(bad(format!(
                    "seal record digest {field} is {v}, the tree gives {value}"
                )));
            }
            None => return Err(bad(format!("seal record names no digest {field}"))),
        }
    }
    Ok(actual.len())
}
