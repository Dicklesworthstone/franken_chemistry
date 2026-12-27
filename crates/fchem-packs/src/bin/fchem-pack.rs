//! `fchem-pack`: the Stockroom command line (plan §32.5, §32.8; §44.2 row 11).
//!
//! ```text
//! fchem-pack seal [--root <workspace>] [--write [--receipt <file>]]
//!                                                     lint, then verify (default) or rewrite every partition's SEAL
//!                                                     and data/chemreg/SEAL; with --receipt, the write first requires
//!                                                     a PASS check-corpus-licenses receipt bound to these inputs
//! fchem-pack lint [--root <workspace>] [--rules NL-01,…] [<pack-dir>…]
//!                                                     the no-laundering lint over the named pack directories, or
//!                                                     over every pack under data/chemdb, data/inferred and
//!                                                     ledger/computed; NL-04 also compares tiers with
//!                                                     data/chemreg/licence-map.toml when the root has one
//! fchem-pack resolve [--root <workspace>] <pack_id>   resolve a card's pack id under the data/chemdb seal
//! fchem-pack licence [--root <workspace>] <string>    the tier the licence map gives a verbatim licence string
//! fchem-pack rights audit [--root <workspace>] [--date YYYY-MM-DD] <artefact>
//! fchem-pack audit-lineage [--root <workspace>] --date YYYY-MM-DD <audit-directory>
//!                                                     print the eight-purpose RightsProfile table beside evidence colour
//!                                                     (omitting --date defaults fail-closed to 9999-12-31 so expiring grants stay denied)
//! fchem-pack tracked                                  read `git ls-files` on stdin; list tracked cache/evidence/quarantine paths
//! fchem-pack parity [--root <workspace>]              read the OPEN-DATA-10 seed packs; report parity and G-DATA-05
//! fchem-pack import-upstream --lock <f> --xtask <bin> --manifest <abs> --cache <abs> <pack_id>
//! fchem-pack upstream-lock [--root <workspace>] [--print|--write]
//!                                                     re-import every pack upstream.lock names (OPEN-DATA-10 default)
//!                                                     with the NL-03 tree guard and the INV-DATA-05 chemdb walk, or
//!                                                     print/write the lock for the pinned rev
//! fchem-pack census [--root <workspace>] [--print|--write]
//!                                                     recount the corpus census and refusal baseline (BD-056.03) and
//!                                                     compare with the committed tables, or print/write them
//! fchem-pack seal-record [--root <workspace>] [--print|--write --date <YYYY-MM-DD>]
//!                                                     check the BD-056 seal record's digests against the tree, or
//!                                                     print/write it from the seal (git rev from FCHEM_GIT_REV)
//! fchem-pack diff FIRST SECOND    Compare two canonical extraction files. Flags to stdout, §56.0 to stderr.
//! ```
//!
//! For diff, 0 means clean, 1 means flagged and 2 means malformed or unreadable input.
//! Exit codes: 0 success, 1 a refusal or a finding (an unknown rule id is a refusal), 2 a usage error: an unknown
//! command, an option the command does not take (`--root=<ws>` included: values are separate arguments), a missing
//! option value, or a positional argument a command does not take.

#![forbid(unsafe_code)]

#[path = "fchem-pack/stamp.rs"]
mod stamp;

use fchem_packs::identity::curation::{Pair, TwoKeyExtraction};
use fchem_packs::import::census::{self, CENSUS_FILE};
use fchem_packs::import::lock::{self, LOCK_FILE, Lockfile};
use fchem_packs::import::{self, Parity, UpstreamLock};
use fchem_packs::licence::map::LicenceMap;
use fchem_packs::lint::{LintReport, Registry, Subject};
use fchem_packs::quarantine;
use fchem_packs::rights::{
    Date, FREEZE_LATCH_FILE, FreezeLatch, RIGHTS_DIR, audit_artefact, load_records_dir,
};
use fchem_packs::seal::{Partition, SealedCorpus, receipt, record};
use fchem_packs::{Refusal, Result};
use fchem_registry::ChemregSeal;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: fchem-pack <seal|lint|resolve|licence|rights|tracked|parity|import-upstream|upstream-lock|census|seal-record|audit-lineage|diff|tripwire-count|downgrade> [options]";

fn usage(why: &str) -> ExitCode {
    eprintln!("fchem-pack: {why}\n{USAGE}");
    ExitCode::from(2)
}

struct Args {
    flags: Vec<(String, Option<String>)>,
    positional: Vec<String>,
}

/// What one command takes: its options with a value, its options without one, and whether positional arguments
/// are allowed (their count is checked where they are read).
struct Spec {
    valued: &'static [&'static str],
    boolean: &'static [&'static str],
    positional: bool,
}

fn spec(cmd: &str) -> Option<Spec> {
    let (valued, boolean, positional): (&'static [&'static str], &'static [&'static str], bool) =
        match cmd {
            "seal" => (&["root", "receipt"], &["write"], false),
            "upstream-lock" | "census" => (&["root"], &["print", "write"], false),
            "seal-record" => (&["root", "date"], &["print", "write"], false),
            "lint" => (&["root", "rules"], &[], true),
            "diff" => (&[], &[], true),
            "resolve" | "licence" => (&["root"], &[], true),
            "rights" | "audit-lineage" => (&["root", "date"], &[], true),
            "tracked" => (&[], &[], false),
            "parity" => (&["root"], &[], false),
            "import-upstream" => (&["lock", "xtask", "manifest", "cache"], &[], true),
            "tripwire-count" => (&["root", "manifest"], &[], false),
            "downgrade" => (&["strip", "to-schema", "out"], &[], true),
            _ => return None,
        };
    Some(Spec {
        valued,
        boolean,
        positional,
    })
}

/// Parse `args` against `spec`. Fails closed: an unknown option or a stray positional argument is a usage error,
/// never silently ignored (an ignored `--root=<ws>` would lint or seal the current directory instead).
fn parse(cmd: &str, args: &[String], spec: &Spec) -> std::result::Result<Args, String> {
    let mut out = Args {
        flags: Vec::new(),
        positional: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if let Some(name) = a.strip_prefix("--") {
            if spec.valued.contains(&name) {
                let v = it.next().ok_or_else(|| format!("--{name} needs a value"))?;
                out.flags.push((name.to_owned(), Some(v.clone())));
            } else if spec.boolean.contains(&name) {
                out.flags.push((name.to_owned(), None));
            } else {
                return Err(format!("{cmd} takes no option {a:?}"));
            }
        } else if spec.positional {
            out.positional.push(a.clone());
        } else {
            return Err(format!("{cmd} takes no argument {a:?}"));
        }
    }
    Ok(out)
}

impl Args {
    fn value(&self, name: &str) -> Option<&str> {
        self.flags
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| v.as_deref())
    }

    fn has(&self, name: &str) -> bool {
        self.flags.iter().any(|(n, _)| n == name)
    }

    /// The workspace root (`--root`, default `.`). It must be a directory: a `--root` naming nothing (a typo) would
    /// otherwise find every partition absent, so `lint` would pass zero packs and `seal` report an empty, agreeing
    /// corpus with exit 0, the same fail-open an ignored `--root=<ws>` has.
    fn root(&self) -> Result<PathBuf> {
        let root = PathBuf::from(self.value("root").unwrap_or("."));
        let refuse = |why: String| {
            Refusal::new(
                fchem_packs::Rule::Io,
                format!("--root {}: {why}", root.display()),
                USAGE,
            )
        };
        match std::fs::metadata(&root) {
            Ok(m) if m.is_dir() => Ok(root),
            Ok(_) => Err(refuse("not a directory".to_owned())),
            Err(e) => Err(refuse(e.to_string())),
        }
    }
}

fn refused(r: &Refusal) -> ExitCode {
    eprintln!("fchem-pack: {r}");
    ExitCode::from(1)
}

/// Whether anything is at `path`. Absent only when the filesystem says nothing is there (`NotFound`): a dangling
/// symlink is present, so reading through it refuses, and any other stat error refuses (fail closed). `exists()` and
/// `try_exists()` would read a dangling symlink, or for `exists()` any stat error, as absent: a partition on an
/// unmounted volume would lint as zero packs, and a licence map behind one would silently drop NL-04's map comparison.
fn present(path: &Path) -> Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(Refusal::new(
            fchem_packs::Rule::Io,
            format!("{}: {e}", path.display()),
            USAGE,
        )),
    }
}

/// The standard registry, NL-04 with the root's licence map when it has one (see [`present`]: a map that is there but
/// cannot be read refuses).
fn registry(root: &Path) -> Result<Registry> {
    let map = root.join("data/chemreg/licence-map.toml");
    if present(&map)? {
        Ok(Registry::with_licence_map(LicenceMap::load(&map)?))
    } else {
        Ok(Registry::standard())
    }
}

/// Print a report: one `finding` line per finding, or one `pass` line.
fn print_report(report: &LintReport) {
    if report.findings.is_empty() {
        println!("pass\t{}", printable(&report.pack));
    }
    for f in &report.findings {
        println!(
            "finding\t{}\t{}\t{}\t{}\t{}",
            f.rule.as_str(),
            printable(&f.pack),
            f.defect.as_str(),
            f.code().unwrap_or("uncatalogued"),
            printable(&f.refusal.reason)
        );
    }
}

/// `text` with every control character escaped (`\n`, `\t`, `\u{1b}`, …), so a pack id, a directory name the id fell
/// back to, or a reason quoting either can neither split a finding's tab-separated fields nor forge an output line.
fn printable(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() {
                c.escape_default().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// Every pack directory under the corpus partitions and `ledger/computed`.
fn pack_dirs(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for (dir, nested) in [
        ("data/chemdb", &["models", "sharealike"][..]),
        ("data/chemdb/models", &[][..]),
        ("data/chemdb/sharealike", &[][..]),
        (Partition::Inferred.relative_dir(), &[][..]),
        ("ledger/computed", &[][..]),
    ] {
        let dir = root.join(dir);
        let io = |path: &Path, e: std::io::Error| {
            Refusal::new(
                fchem_packs::Rule::Io,
                format!("{}: {e}", path.display()),
                USAGE,
            )
        };
        // A partition is absent only when nothing is there; a dangling symlink or a stat error refuses (fail closed).
        if !present(&dir)? {
            continue;
        }
        let entries = std::fs::read_dir(&dir).map_err(|e| io(&dir, e))?;
        let mut found: Vec<PathBuf> = Vec::new();
        for entry in entries {
            // An entry that cannot be read or stat'ed (a dangling symlink included) refuses: skipped, whatever it
            // names would go unlinted while the partition passed.
            let entry = entry.map_err(|e| io(&dir, e))?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_dir = std::fs::metadata(&path).map_err(|e| io(&path, e))?.is_dir();
            if is_dir && !nested.contains(&name.as_str()) {
                found.push(path);
            }
        }
        found.sort();
        out.extend(found);
    }
    Ok(out)
}

/// `fchem-pack lint`: `Ok(true)` when no pack has a finding.
fn lint(args: &Args) -> Result<bool> {
    let root = args.root()?;
    let mut registry = registry(&root)?;
    if let Some(rules) = args.value("rules") {
        let ids: Vec<&str> = rules.split(',').collect();
        registry = registry.select(&ids)?;
    }
    let dirs = if args.positional.is_empty() {
        pack_dirs(&root)?
    } else {
        args.positional.iter().map(PathBuf::from).collect()
    };
    let mut findings = 0;
    for dir in &dirs {
        // The partition a pack sits in is read from its parent, so the name is made absolute first: a bare
        // `<pack-dir>` has an empty parent and `.` none, which would lose the `data/chemdb` or `ledger/computed`
        // context. Symlinks are not resolved: the pack is checked where it is placed, as the scan of `--root` does.
        let dir = std::path::absolute(dir).map_err(|e| {
            Refusal::new(
                fchem_packs::Rule::Io,
                format!("{}: {e}", dir.display()),
                USAGE,
            )
        })?;
        let mut subject = Subject::from_dir(&dir)?;
        if let Some(parent) = dir.parent() {
            subject = subject.with_target(parent.to_path_buf());
        }
        let report = registry.run(&subject);
        findings += report.findings.len();
        print_report(&report);
    }
    println!("lint\tpacks={}\tfindings={findings}", dirs.len());
    Ok(findings == 0)
}

fn chemreg_refusal(e: &fchem_registry::Error) -> Refusal {
    Refusal::new(
        fchem_packs::Rule::CorpusLayout,
        format!("data/chemreg: {e}"),
        "fix the registry, then reseal with `fchem-pack seal --write` after the licence check",
    )
}

fn seal(args: &Args) -> Result<()> {
    let root = args.root()?;
    let registry = registry(&root)?;
    if args.has("receipt") && !args.has("write") {
        return Err(Refusal::new(
            fchem_packs::Rule::Io,
            "--receipt guards a seal write; it needs --write",
            USAGE,
        ));
    }
    // §33.6: a failing licence check writes no seal. The receipt is verified before anything is written, so a FAIL,
    // malformed or stale receipt leaves every committed SEAL as it was.
    if let Some(path) = args.value("receipt") {
        let text = std::fs::read_to_string(path).map_err(|e| {
            Refusal::new(
                fchem_packs::Rule::LicenceReceipt,
                format!("--receipt {path}: {e}"),
                USAGE,
            )
        })?;
        let r = receipt::verify(&text, &root)?;
        println!(
            "licence receipt: {} corpus b3:{} findings {} not live [{}]",
            r.verdict,
            fs_blake3::ContentHash(r.corpus).to_hex(),
            r.findings,
            r.not_live.join(",")
        );
    }
    let mut corpora = Vec::new();
    for partition in [
        Partition::Root,
        Partition::Models,
        Partition::ShareAlike,
        Partition::Inferred,
    ] {
        let corpus = SealedCorpus::scan(&root.join(partition.relative_dir()), partition)?;
        // The no-laundering lint blocks the seal (BD-053.01): any finding refuses before SEAL is written or accepted.
        for report in corpus.lint(&registry)? {
            if report.blocked() {
                print_report(&report);
                report.into_result()?;
            }
        }
        corpora.push((partition, corpus));
    }
    // data/chemreg has its own seal (§32.4; BD-056.04), scanned before any write so a refused registry writes nothing.
    let chemreg_dir = root.join("data/chemreg");
    let chemreg = if present(&chemreg_dir)? {
        Some(ChemregSeal::scan(&chemreg_dir).map_err(|e| chemreg_refusal(&e))?)
    } else {
        None
    };
    for (partition, corpus) in &corpora {
        if args.has("write") {
            if corpus.packs.is_empty() && !corpus.root.exists() {
                println!("{}: empty, no SEAL written", partition.relative_dir());
                continue;
            }
            let path = corpus.write_seal_file()?;
            println!(
                "{}: {} packs, wrote {}",
                partition.relative_dir(),
                corpus.packs.len(),
                path.display()
            );
        } else if corpus.packs.is_empty() && !corpus.root.exists() {
            // An absent partition (scanned as absent only when nothing is there) has no SEAL to agree with; saying
            // "SEAL agrees" would claim a check that did not run (BD-056.04).
            println!("{}: absent, no SEAL to check", partition.relative_dir());
        } else {
            corpus.check_seal_file()?;
            println!(
                "{}: {} packs, SEAL agrees",
                partition.relative_dir(),
                corpus.packs.len()
            );
        }
    }
    match &chemreg {
        None => println!("data/chemreg: absent, no registry seal"),
        Some(c) if args.has("write") => {
            let path = c.write_seal_file().map_err(|e| chemreg_refusal(&e))?;
            println!(
                "data/chemreg: {} records, {} files, wrote {} ({})",
                c.records,
                c.files.len(),
                path.display(),
                c.seal_b3()
            );
        }
        Some(c) => {
            c.check_seal_file().map_err(|e| chemreg_refusal(&e))?;
            println!(
                "data/chemreg: {} records, {} files, SEAL agrees ({})",
                c.records,
                c.files.len(),
                c.seal_b3()
            );
        }
    }
    Ok(())
}

/// The pinned FrankenSim checkout (`FCHEM_FRANKENSIM_ROOT`, `.deps/frankensim`, or the cargo git checkout).
fn frankensim(root: &Path) -> Result<PathBuf> {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cargo")));
    let explicit = std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from);
    import::locate_frankensim(root, explicit, home).ok_or_else(|| {
        Refusal::new(
            fchem_packs::Rule::Io,
            "no pinned FrankenSim checkout with data/matdb/seed-v1 found",
            "set FCHEM_FRANKENSIM_ROOT, or fetch the pinned rev (cargo fetch) so its git checkout exists",
        )
    })
}

fn io_refusal(e: &std::io::Error) -> Refusal {
    Refusal::new(fchem_packs::Rule::Io, e.to_string(), USAGE)
}

/// `--print` the text, or `--write` it to `<root>/<rel>`; `Ok(false)` when neither was asked for.
fn print_or_write(args: &Args, root: &Path, rel: &str, text: &str) -> Result<bool> {
    if args.has("print") && args.has("write") {
        return Err(Refusal::new(
            fchem_packs::Rule::Io,
            "--print and --write are exclusive",
            USAGE,
        ));
    }
    if args.has("print") {
        print!("{text}");
        return Ok(true);
    }
    if args.has("write") {
        let path = root.join(rel);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| io_refusal(&e))?;
        }
        std::fs::write(&path, text).map_err(|e| io_refusal(&e))?;
        println!(
            "wrote {rel} (b3:{})",
            fs_blake3::hash_bytes(text.as_bytes()).to_hex()
        );
        return Ok(true);
    }
    Ok(false)
}

fn committed(root: &Path, rel: &str) -> Result<String> {
    std::fs::read_to_string(root.join(rel)).map_err(|e| {
        Refusal::new(
            fchem_packs::Rule::Io,
            format!("{rel}: {e}"),
            "write it first with --write",
        )
    })
}

fn stale(rel: &str, what: &str) -> Refusal {
    Refusal::new(
        fchem_packs::Rule::UpstreamHash,
        format!("{rel} differs from {what} recomputed at the pinned rev"),
        "review the difference, then rerun with --write; a rev bump re-imports every pack and diffs content hashes",
    )
}

/// `fchem-pack upstream-lock`: re-import against the committed lock (default), or print/write the lock.
fn upstream_lock(args: &Args) -> Result<()> {
    let root = args.root()?;
    let fs = frankensim(&root)?;
    let tree = lock::matdb_tree(&fs);
    let lock_path = root.join(LOCK_FILE);
    let existing = if lock_path.exists() {
        Some(Lockfile::load(&lock_path)?)
    } else {
        None
    };
    let notes = existing
        .as_ref()
        .filter(|l| !l.notes.is_empty())
        .map(|l| l.notes.clone())
        .unwrap_or_else(|| {
            lock::DEFAULT_NOTES
                .iter()
                .map(|n| (*n).to_owned())
                .collect()
        });
    let (fresh, before) = lock::guarded(&tree, || lock::default_lock(&fs, notes))?;
    let fresh = match existing.as_ref() {
        Some(locked) => fresh.with_pin(locked.xtask, locked.clones.clone())?,
        None => fresh,
    };
    if print_or_write(args, &root, LOCK_FILE, &fresh.encode())? {
        return Ok(());
    }
    let locked = match existing {
        Some(locked) => locked,
        None => Lockfile::load(&lock_path)?,
    };
    let (imported, after) = lock::guarded(&tree, || lock::import_default(&locked, &fs))?;
    for r in &imported {
        println!(
            "pack\t{}\tlocked b3:{}\timported b3:{}\t{}",
            r.pack_id,
            fs_blake3::ContentHash(r.locked).to_hex(),
            fs_blake3::ContentHash(r.imported).to_hex(),
            r.parity.as_str()
        );
    }
    let files = lock::check_no_upstream_copy(&root.join("data/chemdb"), &locked, &imported)?;
    let records = fchem_registry::record::rekey::load_dir(&root.join("data/chemreg/rekey"))
        .map_err(|e| chemreg_refusal(&e))?;
    lock::check_record_refs(&locked, &records)?;
    println!(
        "nl-03\tdata/matdb\tfiles={}\tb3:{}\tunchanged by the import",
        after.files,
        fs_blake3::ContentHash(after.digest).to_hex()
    );
    println!("inv-data-05\tdata/chemdb\tfiles={files}\tno upstream pack copied");
    println!("records\t{}\tname locked UpstreamPackRefs", records.len());
    let changes = lock::diff(&locked, &fresh);
    for c in &changes {
        println!("change\t{c:?}");
    }
    if !changes.is_empty() || before != after {
        return Err(stale(LOCK_FILE, "the lock"));
    }
    Ok(())
}

/// `fchem-pack census`: recount and compare with the committed tables (default), or print/write them.
fn census_cmd(args: &Args) -> Result<()> {
    let root = args.root()?;
    let fs = frankensim(&root)?;
    let locked = Lockfile::load(&root.join(LOCK_FILE))?;
    let (c, _) = lock::guarded(&lock::matdb_tree(&fs), || {
        census::census(&fs, &locked, &root.join("data/chemreg/rekey"))
    })?;
    let text = c.to_toml();
    if print_or_write(args, &root, CENSUS_FILE, &text)? {
        return Ok(());
    }
    for (name, value, plan, diff) in c.differences() {
        println!("count\t{name}\t{value}\tplan {plan}\tdifference {diff}");
    }
    for e in &c.endpoints {
        println!("endpoint\t{}\trefused {}/{}", e.key, e.refused, e.asked);
    }
    if committed(&root, CENSUS_FILE)? != text {
        return Err(stale(CENSUS_FILE, "the census"));
    }
    println!("census\t{CENSUS_FILE}\tagrees");
    Ok(())
}

/// `fchem-pack seal-record`: check the committed record's digests (default), or print/write it from the seal.
fn seal_record(args: &Args) -> Result<()> {
    let root = args.root()?;
    if args.has("print") || args.has("write") {
        let date = args.value("date").ok_or_else(|| {
            Refusal::new(
                fchem_packs::Rule::Io,
                "--date is required to print or write the record",
                USAGE,
            )
        })?;
        let meta = record::RecordMeta {
            date: date.to_owned(),
            git_rev: std::env::var("FCHEM_GIT_REV").unwrap_or_else(|_| "unrecorded".to_owned()),
        };
        let text = record::build(&root, CENSUS_FILE, &meta)?;
        print_or_write(args, &root, record::RECORD_FILE, &text)?;
        return Ok(());
    }
    let text = committed(&root, record::RECORD_FILE)?;
    let n = record::check(&text, &root, CENSUS_FILE)?;
    println!(
        "seal-record\t{}\tdigests={n}\tagree with the tree",
        record::RECORD_FILE
    );
    Ok(())
}

fn resolve(args: &Args, id: &str) -> Result<()> {
    let root = args.root()?;
    let corpus = SealedCorpus::scan(&root.join(Partition::Root.relative_dir()), Partition::Root)?;
    corpus.check_seal_file()?;
    let pack = corpus.resolve(id)?;
    println!(
        "{id}\t{}\t{}",
        pack.rights.tier,
        pack.composite.role.as_str()
    );
    Ok(())
}

fn licence(args: &Args, text: &str) -> Result<()> {
    let map = LicenceMap::load(&args.root()?.join("data/chemreg/licence-map.toml"))?;
    let r = map.resolve(text);
    println!("{}\t{:?}", r.tier, r.resolution);
    Ok(())
}

fn rights_cmd(args: &Args, artefact: &str) -> Result<()> {
    let root = args.root()?;
    // Fail closed on expiring records/provisional grants when --date is omitted (no wall clock).
    let as_of = Date::parse(args.value("date").unwrap_or("9999-12-31"))?;
    let records = load_records_dir(&root.join(RIGHTS_DIR))?;
    let latch_path = root.join(FREEZE_LATCH_FILE);
    let latch = if present(&latch_path)? {
        let raw = std::fs::read_to_string(&latch_path).map_err(|e| io_refusal(&e))?;
        Some(FreezeLatch::parse(&raw)?)
    } else {
        None
    };
    let profile = audit_artefact(artefact, &records, as_of, latch.as_ref())?;
    print!("{}", profile.format_table());
    Ok(())
}

fn parity(args: &Args) -> Result<bool> {
    let root = args.root()?;
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cargo")));
    let explicit = std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from);
    let fs = import::locate_frankensim(&root, explicit, home).ok_or_else(|| {
        Refusal::new(
            fchem_packs::Rule::Io,
            "no pinned FrankenSim checkout with data/matdb/seed-v1 found",
            "set FCHEM_FRANKENSIM_ROOT, or fetch the pinned rev (cargo fetch) so its git checkout exists",
        )
    })?;
    let mut parities = Vec::new();
    for (id, ..) in import::SEED_TG_PACKS {
        let p = import::read_seed_pack(&fs, id)?;
        println!(
            "{id}\t{}\tclaims={}",
            p.parity.as_str(),
            p.material.pack.claims().claims_ordered().count()
        );
        parities.push(p.parity);
    }
    let green = import::g_data_05_green(&parities);
    println!("G-DATA-05\t{}", if green { "green" } else { "red" });
    Ok(parities.iter().all(|p| *p == Parity::Pinned))
}

fn import_upstream(args: &Args, id: &str) -> Result<()> {
    let need = |n: &str| {
        args.value(n)
            .map(PathBuf::from)
            .ok_or_else(|| Refusal::new(fchem_packs::Rule::Io, format!("--{n} is required"), USAGE))
    };
    let lock_text = std::fs::read_to_string(need("lock")?)
        .map_err(|e| Refusal::new(fchem_packs::Rule::Io, e.to_string(), USAGE))?;
    let lock = UpstreamLock::parse(&lock_text)?;
    let pack = import::compile_upstream(
        &lock,
        &need("xtask")?,
        &need("manifest")?,
        &need("cache")?,
        id,
    )?;
    println!("{id}\tb3:{}", pack.content_hash().to_hex());
    Ok(())
}

fn diff(args: &Args) -> std::result::Result<ExitCode, String> {
    let start = std::time::Instant::now();
    let [first, second] = args.positional.as_slice() else {
        return Err("diff requires FIRST and SECOND extraction files".into());
    };
    let read = |path: &str| {
        let mut text = String::new();
        const MAX: u64 = 1 << 20;
        let len = std::fs::File::open(path)
            .and_then(|file| file.take(MAX + 1).read_to_string(&mut text))
            .map_err(|e| format!("{path:?}: {e}"))?;
        if len as u64 > MAX {
            return Err(format!(
                "{path:?}: expected a single extraction of at most 1 MiB"
            ));
        }
        let row = TwoKeyExtraction::parse(&text).map_err(|e| format!("{path:?}: {e}"))?;
        Ok((row, fs_blake3::hash_bytes(text.as_bytes()).to_hex()))
    };
    let (a, x) = read(first)?;
    let (b, y) = read(second)?;
    let comparison = Pair::new(&a, &b)
        .and_then(|p| p.diff())
        .map_err(|e| format!("{first:?} and {second:?}: {e}"))?;
    let flagged = !comparison.flags().is_empty();
    let outcome = if flagged { "FAIL" } else { "PASS" };
    let ts = stamp::rfc3339_now();
    let rev = stamp::git_rev();
    let pid = std::process::id();
    let elapsed = start.elapsed().as_millis();
    let flags = comparison.flags_json();
    eprintln!(
        concat!(
            r#"{{"ts":"{}","run":"pack-diff-{}-{}","bead":"BD-121.05","journey":null,"stage":"diff/{}-{}","#,
            r#""crate":"fchem-packs","git_rev":"{}","inputs":{{"first":"b3:{}","second":"b3:{}"}},"#,
            r#""outcome":"{}","refusal":null,"colour":null,"grants":[],"policy":null,"#,
            r#""budget":{{"wall_s":3600,"rss_mib":16384,"cores":8}},"elapsed_ms":{},"flags":{}}}"#
        ),
        ts, pid, ts, x, y, rev, x, y, outcome, elapsed, flags
    );
    print!("{}", comparison.encode());
    Ok(ExitCode::from(u8::from(flagged)))
}

fn tripwire_count(args: &Args) -> Result<()> {
    use fchem_packs::manifest::tripwire::{
        TripwireManifest, UnmeasuredReason, count_tripwire, evaluate_tripwire,
        validate_tripwire_evaluation,
    };
    let manifest = if let Some(path) = args.value("manifest") {
        let text = std::fs::read_to_string(path)
            .map_err(|e| Refusal::new(fchem_packs::Rule::Io, format!("{path}: {e}"), USAGE))?;
        TripwireManifest::decode(&text)?
    } else {
        let root = args.root()?;
        TripwireManifest::scan_workspace_chemdb(&root)?
    };
    let counts = count_tripwire(&manifest);
    let eval = evaluate_tripwire(Some(counts.clone()), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&eval)?;
    println!("manifest\t{}", counts.manifest_name);
    println!("manifest_digest\t{}", counts.manifest_digest_b3);
    println!("admitted_pcm_benchmarks\t{}", counts.admitted_pcm_benchmarks);
    println!("matched_formulation_pairs\t{}", counts.matched_formulation_pairs);
    println!("g_data_18\t{}", eval.g_data_18.test_disposition.as_str());
    println!("pm3_fired\t{}", eval.pm3_fired);
    println!("pm6_fired\t{}", eval.pm6_fired);
    println!("kill_data_03\t{}\t{}\t{}\t{}",
        eval.kill_data_03.fire_kind.as_str(),
        eval.kill_data_03.status.test_disposition.as_str(),
        eval.kill_data_03.status.scientific_conclusion.as_str(),
        eval.kill_data_03.status.portfolio_action.as_str(),
    );
    println!("kill_wedge_09\t{}\t{}\t{}\t{}",
        eval.kill_wedge_09.fire_kind.as_str(),
        eval.kill_wedge_09.status.test_disposition.as_str(),
        eval.kill_wedge_09.status.scientific_conclusion.as_str(),
        eval.kill_wedge_09.status.portfolio_action.as_str(),
    );
    println!("risk_06_proxy_warning\t{}", eval.risk_06_proxy_transfer_warning);
    println!("estimated_ceiling\t{}", eval.estimated_ceiling);
    Ok(())
}

/// `--out` may not lie in a pack or in a sealed partition, this pack's or another's. `LOSS_REPORT` there is a file that
/// its COMPOSITE or SEAL does not list, and the next scan refuses the whole partition.
fn refuse_inside_a_pack(out: &Path) -> Result<()> {
    let existing = out
        .ancestors()
        .find(|p| p.exists())
        .unwrap_or(Path::new("."));
    let real = existing.canonicalize().map_err(|e| {
        Refusal::new(
            fchem_packs::Rule::Io,
            format!("resolve --out {}: {e}", out.display()),
            "supply a readable --out directory",
        )
    })?;
    let inside = real.ancestors().find(|dir| {
        dir.join(fchem_packs::pack::COMPOSITE_FILE).exists()
            || dir.join(fchem_packs::seal::SEAL_FILE).exists()
    });
    let Some(dir) = inside else {
        return Ok(());
    };
    Err(Refusal::new(
        fchem_packs::Rule::CorpusLayout,
        format!(
            "--out {} is inside the pack or partition {}",
            out.display(),
            dir.display()
        ),
        "write LOSS_REPORT to a directory outside every pack and partition",
    ))
}

fn downgrade_cmd(args: &Args, pack_dir: &str) -> Result<()> {
    let out = args.value("out").map(Path::new);
    if let Some(out) = out {
        refuse_inside_a_pack(out)?;
    }
    let strip: Vec<&str> = args
        .value("strip")
        .map(|s| s.split(',').map(str::trim).filter(|x| !x.is_empty()).collect())
        .unwrap_or_default();
    let view = fchem_packs::pack::composite::downgrade_pack_dir(
        Path::new(pack_dir),
        &strip,
        args.value("to-schema"),
    )?;
    let encoded = view.encode();
    if let Some(out_path) = out {
        std::fs::create_dir_all(out_path).map_err(|e| {
            Refusal::new(
                fchem_packs::Rule::CorpusLayout,
                format!("create downgrade output dir {}: {e}", out_path.display()),
                "supply a writable --out directory",
            )
        })?;
        // Again, now that the directory exists and its real path is known.
        refuse_inside_a_pack(out_path)?;
        std::fs::write(out_path.join("LOSS_REPORT"), encoded.as_bytes()).map_err(|e| {
            Refusal::new(
                fchem_packs::Rule::CorpusLayout,
                format!("write LOSS_REPORT in {}: {e}", out_path.display()),
                "ensure --out directory is writable",
            )
        })?;
    }
    print!("{encoded}");
    Ok(())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = argv.split_first() else {
        return usage("no command");
    };
    let Some(spec) = spec(cmd) else {
        return usage(&format!("unknown command {cmd:?}"));
    };
    let args = match parse(cmd, rest, &spec) {
        Ok(a) => a,
        Err(why) => return usage(&why),
    };
    let one = |what: &str| -> std::result::Result<String, ExitCode> {
        match args.positional.as_slice() {
            [v] => Ok(v.clone()),
            _ => Err(usage(&format!("{cmd} takes one {what}"))),
        }
    };
    let outcome = match cmd.as_str() {
        "diff" => return diff(&args).unwrap_or_else(|e| usage(&e)),
        "audit-lineage" => {
            let directory = match one("audit directory") {
                Ok(d) => PathBuf::from(d),
                Err(code) => return code,
            };
            let Some(date) = args.value("date") else {
                return usage("audit-lineage requires --date");
            };
            let audit = args.root().and_then(|root| {
                fchem_packs::identity::audit::run(
                    &root.join("data/chemdb"),
                    &directory,
                    Date::parse(date)?,
                )
            });
            match audit {
                Ok(text) => {
                    print!("{text}");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("outcome=refused");
                    Err(e)
                }
            }
        }
        "seal" => seal(&args),
        "lint" => match lint(&args) {
            Ok(true) => return ExitCode::SUCCESS,
            Ok(false) => return ExitCode::from(1),
            Err(r) => Err(r),
        },
        "resolve" => match one("pack id") {
            Ok(id) => resolve(&args, &id),
            Err(code) => return code,
        },
        "licence" => match one("licence string") {
            Ok(s) => licence(&args, &s),
            Err(code) => return code,
        },
        "rights" => match args.positional.as_slice() {
            [sub, artefact] if sub == "audit" => rights_cmd(&args, artefact),
            [sub, _] => {
                return usage(&format!(
                    "unknown `rights` subcommand `{sub}` (expected `audit`)"
                ));
            }
            _ => return usage("rights takes `audit <artefact>`"),
        },
        "tracked" => {
            let mut listing = String::new();
            if std::io::stdin().read_to_string(&mut listing).is_err() {
                return usage("stdin is not UTF-8");
            }
            let found = quarantine::check_tracked(&listing);
            for path in &found {
                println!("tracked\t{path}");
            }
            println!("tracked_untracked_dirs\t{}", found.len());
            return if found.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            };
        }
        "parity" => match parity(&args) {
            Ok(true) => return ExitCode::SUCCESS,
            Ok(false) => return ExitCode::from(1),
            Err(r) => Err(r),
        },
        "import-upstream" => match one("pack id") {
            Ok(id) => import_upstream(&args, &id),
            Err(code) => return code,
        },
        "upstream-lock" => upstream_lock(&args),
        "census" => census_cmd(&args),
        "seal-record" => seal_record(&args),
        "tripwire-count" => tripwire_count(&args),
        "downgrade" => match one("pack directory") {
            Ok(dir) => downgrade_cmd(&args, &dir),
            Err(code) => return code,
        },
        other => return usage(&format!("unknown command {other:?}")),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(r) => refused(&r),
    }
}
