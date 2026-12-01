//! `fchem-pack`: the Stockroom command line (plan §32.5, §32.8; §44.2 row 11).
//!
//! ```text
//! fchem-pack seal [--root <workspace>] [--write]      verify (default) or rewrite every partition's SEAL
//! fchem-pack resolve [--root <workspace>] <pack_id>   resolve a card's pack id under the data/chemdb seal
//! fchem-pack licence [--root <workspace>] <string>    the tier the licence map gives a verbatim licence string
//! fchem-pack tracked                                  read `git ls-files` on stdin; list tracked cache/evidence/quarantine paths
//! fchem-pack parity [--root <workspace>]              read the OPEN-DATA-10 seed packs; report parity and G-DATA-05
//! fchem-pack import-upstream --lock <f> --xtask <bin> --manifest <abs> --cache <abs> <pack_id>
//! ```
//!
//! Exit codes: 0 success, 1 a refusal or a finding, 2 a usage error.

#![forbid(unsafe_code)]

use fchem_packs::import::{self, Parity, UpstreamLock};
use fchem_packs::licence::map::LicenceMap;
use fchem_packs::quarantine;
use fchem_packs::seal::{Partition, SealedCorpus};
use fchem_packs::{Refusal, Result};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str =
    "usage: fchem-pack <seal|resolve|licence|tracked|parity|import-upstream> [options]";

fn usage(why: &str) -> ExitCode {
    eprintln!("fchem-pack: {why}\n{USAGE}");
    ExitCode::from(2)
}

struct Args {
    flags: Vec<(String, Option<String>)>,
    positional: Vec<String>,
}

fn parse(args: &[String], valued: &[&str]) -> std::result::Result<Args, String> {
    let mut out = Args {
        flags: Vec::new(),
        positional: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if let Some(name) = a.strip_prefix("--") {
            if valued.contains(&name) {
                let v = it.next().ok_or_else(|| format!("--{name} needs a value"))?;
                out.flags.push((name.to_owned(), Some(v.clone())));
            } else {
                out.flags.push((name.to_owned(), None));
            }
        } else {
            out.positional.push(a.clone());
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

    fn root(&self) -> PathBuf {
        PathBuf::from(self.value("root").unwrap_or("."))
    }
}

fn refused(r: &Refusal) -> ExitCode {
    eprintln!("fchem-pack: {r}");
    ExitCode::from(1)
}

fn seal(args: &Args) -> Result<()> {
    let root = args.root();
    for partition in [Partition::Root, Partition::Models, Partition::ShareAlike] {
        let corpus = SealedCorpus::scan(&root.join(partition.relative_dir()), partition)?;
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
        } else {
            corpus.check_seal_file()?;
            println!(
                "{}: {} packs, SEAL agrees",
                partition.relative_dir(),
                corpus.packs.len()
            );
        }
    }
    Ok(())
}

fn resolve(args: &Args, id: &str) -> Result<()> {
    let root = args.root();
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
    let map = LicenceMap::load(&args.root().join("data/chemreg/licence-map.toml"))?;
    let r = map.resolve(text);
    println!("{}\t{:?}", r.tier, r.resolution);
    Ok(())
}

fn parity(args: &Args) -> Result<bool> {
    let root = args.root();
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

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = argv.split_first() else {
        return usage("no command");
    };
    let args = match parse(rest, &["root", "lock", "xtask", "manifest", "cache"]) {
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
        "seal" => seal(&args),
        "resolve" => match one("pack id") {
            Ok(id) => resolve(&args, &id),
            Err(code) => return code,
        },
        "licence" => match one("licence string") {
            Ok(s) => licence(&args, &s),
            Err(code) => return code,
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
        other => return usage(&format!("unknown command {other:?}")),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(r) => refused(&r),
    }
}
