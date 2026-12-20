//! `cargo xtask check-tolerances` (CGR-05), `check-non-deletion` (CGR-07) and `check-closures` (CGR-08) (BD-060.01,
//! BD-060.03, BD-060.04).
//!
//! Local-only arms: `--base REV` (CGR-05; default the merge base of `HEAD` with `main`) and CGR-07's base tree (default
//! `HEAD`) are read with `git`, which an rch worker does not have; `--base-file` and `--no-base` (CGR-05) need no git,
//! and CGR-08 reads only the tracked files on disk. A git base read from a workspace root below its git root is refused
//! (exit 2; [`crate::check_contracts::require_git_root`]): from there every base file would look absent. `--log PATH` writes one §56.0 line per changed entry, registry,
//! contract, bead or disposition (`git_rev` from `FCHEM_GIT_REV`, else `unrecorded`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use super::Finding;
use super::closures::{self, ClosureInput, check_closures, parse_dispositions, parse_issues};
use super::gate_tolerances::{self, Change, TolInput, check_tolerances};
use super::non_deletion::{
    INVENTORY, SEEDS, Tree, check_non_deletion_with, exception_id, is_contract, is_protected,
    parse_inventory,
};
use super::tol_file::{Region, TolFile};
use crate::check_chem_claims::check::read_gates;
use crate::check_chem_claims::model::Registry;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

/// The tolerance file, relative to the workspace root.
pub const TOLERANCES: &str = "crates/fchem-vv/fchem-gate-tolerances.toml";
/// The gate register.
pub const GATES: &str = "crates/fchem-vv/registers/gates.txt";

pub const TOL_USE: &str = "Usage: cargo xtask check-tolerances [--workspace-root PATH] [--file PATH] [--oc-dir DIR] [--base REV | --base-file PATH [--base-oc-dir DIR] | --no-base] [--claims PATH] [--gates PATH] [--log PATH] [--json] [-h|--help]\n";
pub const ND_USE: &str = "Usage: cargo xtask check-non-deletion [--workspace-root PATH] [--base REV | --base-dir DIR] [--log PATH] [--json] [-h|--help]\n";
pub const CL_USE: &str = "Usage: cargo xtask check-closures [--workspace-root PATH] [--issues PATH | --target-rev SHA] [--dispositions PATH] [--counts PATH] [--gates PATH] [--write-counts] [--log PATH] [--json] [-h|--help]\n       cargo xtask check-closures --check-reason TEXT [--bug] [--issues PATH] [--dispositions PATH] [--json]   (judge one reason before `br close`)\n";
/// The id the proposed bead of `--check-reason` is judged under.
const PROPOSED: &str = "(proposed)";

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("--no-replace-objects")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn resolve_rev(root: &Path, rev: &str) -> Result<String, String> {
    let spec = format!("{rev}^{{commit}}");
    let c = String::from_utf8_lossy(&git(root, &["rev-parse", "--verify", "--quiet", &spec])?)
        .trim()
        .to_owned();
    if c.is_empty() {
        return Err(format!("`{rev}` does not resolve to a commit"));
    }
    Ok(c)
}

/// The text of `path` at `commit`, `None` when the tree at `commit` has no such path. Absence is read from the tree
/// listing; a listed path that git cannot read (a missing object in a partial clone, a directory, any git failure) is
/// an error, never an absent base, so an unreadable base cannot turn every entry into a new one (fail-closed).
fn show(root: &Path, commit: &str, path: &str) -> Result<Option<String>, String> {
    let listing = git(root, &["ls-tree", "-z", "--name-only", commit, "--", path])?;
    if !listing.split(|b| *b == 0).any(|r| r == path.as_bytes()) {
        return Ok(None);
    }
    let spec = format!("{commit}:{path}");
    let bytes = git(root, &["cat-file", "blob", &spec])?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| format!("{spec} is not UTF-8"))
}

fn write_log(path: &Path, lines: &[String], out: &mut dyn Write) -> Result<(), String> {
    let mut text = String::new();
    for l in lines {
        text.push_str(l);
        text.push('\n');
    }
    if let Some(p) = path.parent()
        && !p.as_os_str().is_empty()
    {
        std::fs::create_dir_all(p).map_err(|e| format!("mkdir `{}`: {e}", p.display()))?;
    }
    std::fs::write(path, text.as_bytes())
        .map_err(|e| format!("write `{}`: {e}", path.display()))?;
    let _ = writeln!(
        out,
        "log {} lines {} {}",
        path.display(),
        lines.len(),
        digest(text.as_bytes())
    );
    Ok(())
}

fn findings_json<'a>(fs: impl Iterator<Item = &'a Finding>) -> String {
    format!(
        "[{}]",
        fs.map(Finding::to_json).collect::<Vec<_>>().join(",")
    )
}

fn rules_json<'a>(fs: impl Iterator<Item = &'a Finding>) -> String {
    let rules: BTreeSet<&str> = fs.map(|f| f.rule).collect();
    format!(
        "[{}]",
        rules.iter().map(|r| jstr(r)).collect::<Vec<_>>().join(",")
    )
}

fn not_checked_json(items: &[(&str, &str)]) -> String {
    let v: Vec<String> = items
        .iter()
        .map(|(w, b)| format!("{{\"what\":{},\"owner\":{}}}", jstr(w), jstr(b)))
        .collect();
    format!("[{}]", v.join(","))
}

fn root_of(ws: Option<PathBuf>) -> Result<PathBuf, String> {
    match ws {
        Some(r) => Ok(r),
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}")),
    }
}

fn oc_paths(f: &TolFile) -> BTreeSet<String> {
    f.entries
        .values()
        .filter_map(|e| match &e.region {
            Region::Statistical { oc_record, .. } => Some(oc_record.clone()),
            _ => None,
        })
        .collect()
}

/// Gate id → `live_default: "yes"` claims rows whose battery holds it.
pub fn live_default_map(claims_text: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let reg = Registry::parse(claims_text).map_err(|e| e.to_string())?;
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in reg.rows.iter().filter(|r| r.live_default.as_str() == "yes") {
        for g in &r.gate_battery {
            out.entry(g.clone()).or_default().push(r.key.to_string());
        }
    }
    Ok(out)
}

/// `check-tolerances` (CGR-05).
pub fn run_check_tolerances(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut ws, mut file, mut base_rev, mut base_file, mut base_oc_dir) =
        (None, None, None, None, None);
    let mut oc_dir = None;
    let (mut claims, mut gates_p, mut log, mut no_base, mut jm, mut i) =
        (None, None, None, false, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{TOL_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--no-base" => {
                no_base = true;
                i += 1;
            }
            "--workspace-root" => ws = crate::next_path(args, &mut i, "--workspace-root")?,
            "--file" => file = crate::next_path(args, &mut i, "--file")?,
            "--base-file" => base_file = crate::next_path(args, &mut i, "--base-file")?,
            "--base-oc-dir" => base_oc_dir = crate::next_path(args, &mut i, "--base-oc-dir")?,
            "--oc-dir" => oc_dir = crate::next_path(args, &mut i, "--oc-dir")?,
            "--claims" => claims = crate::next_path(args, &mut i, "--claims")?,
            "--gates" => gates_p = crate::next_path(args, &mut i, "--gates")?,
            "--log" => log = crate::next_path(args, &mut i, "--log")?,
            "--base" => base_rev = Some(crate::next_arg(args, &mut i, "--base")?.to_owned()),
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-tolerances`\n\n{TOL_USE}"
                ));
            }
        }
    }
    if usize::from(no_base) + usize::from(base_file.is_some()) + usize::from(base_rev.is_some()) > 1
    {
        return Err(format!(
            "--base, --base-file and --no-base are exclusive\n\n{TOL_USE}"
        ));
    }
    let started = Instant::now();
    let root = root_of(ws)?;
    let file = file.unwrap_or_else(|| root.join(TOLERANCES));
    let now_text = crate::read_text(&file)?;
    let now = TolFile::parse(&now_text).map_err(|e| format!("{}: {e}", file.display()))?;
    let oc_dir = oc_dir.unwrap_or_else(|| root.clone());
    let mut now_oc = BTreeMap::new();
    for p in oc_paths(&now) {
        if let Ok(t) = std::fs::read_to_string(oc_dir.join(&p)) {
            now_oc.insert(p, t);
        }
    }
    let mut base_oc = BTreeMap::new();
    let (base, base_text, label) = if no_base {
        (None, None, "none (static rules only)".to_owned())
    } else if let Some(bf) = base_file {
        let t = crate::read_text(&bf)?;
        let b = TolFile::parse(&t).map_err(|e| format!("{}: {e}", bf.display()))?;
        match &base_oc_dir {
            // Every record the base file names must be there: a missing one (a wrong directory, say) would leave its
            // entry's registered characteristics uncompared, as no directory at all would.
            Some(dir) => {
                for p in oc_paths(&b) {
                    let x = std::fs::read_to_string(dir.join(&p)).map_err(|e| {
                        format!(
                            "{}: base OC record `{p}` is unreadable under --base-oc-dir {}: {e}\n\n{TOL_USE}",
                            bf.display(),
                            dir.display()
                        )
                    })?;
                    base_oc.insert(p, x);
                }
            }
            // Without the base records every statistical entry would read as changed (its seed count unknown) and
            // its registered characteristics would go uncompared.
            None if !oc_paths(&b).is_empty() => {
                return Err(format!(
                    "{} has statistical entries: give their base OC records with --base-oc-dir\n\n{TOL_USE}",
                    bf.display()
                ));
            }
            None => {}
        }
        (Some(b), Some(t), format!("file {}", bf.display()))
    } else {
        crate::check_contracts::require_git_root(&root)?;
        let rev = match base_rev {
            Some(r) => r,
            None => String::from_utf8_lossy(&git(&root, &["merge-base", "HEAD", "main"])?)
                .trim()
                .to_owned(),
        };
        let commit = resolve_rev(&root, &rev)?;
        let rel = file.strip_prefix(&root).map_or_else(
            |_| TOLERANCES.to_owned(),
            |p| p.to_string_lossy().replace('\\', "/"),
        );
        let (b, t) = match show(&root, &commit, &rel)? {
            Some(t) => (
                TolFile::parse(&t).map_err(|e| format!("{rel} at {rev}: {e}"))?,
                Some(t),
            ),
            None => (TolFile::default(), None),
        };
        for p in oc_paths(&b) {
            if let Some(x) = show(&root, &commit, &p)? {
                base_oc.insert(p, x);
            }
        }
        let short: String = commit.chars().take(10).collect();
        (Some(b), t, format!("{rev} ({short})"))
    };
    let gates = read_gates(&crate::read_text(
        &gates_p.unwrap_or_else(|| root.join(GATES)),
    )?);
    let claims_path = claims.unwrap_or_else(|| root.join("fchem-claims.json"));
    let live_default = if claims_path.is_file() {
        live_default_map(&crate::read_text(&claims_path)?)
            .map_err(|e| format!("{}: {e}", claims_path.display()))?
    } else {
        BTreeMap::new()
    };
    // History evidence resolves to a file: a directory (`docs/delivery/`) names no record.
    let exists = |p: &str| root.join(p).is_file() || oc_dir.join(p).is_file();
    let v = check_tolerances(&TolInput {
        base: base.as_ref(),
        now: &now,
        base_oc: &base_oc,
        now_oc: &now_oc,
        gates: &gates,
        live_default: &live_default,
        exists: Some(&exists),
    });
    let count = |c: Change| v.reports.iter().filter(|r| r.change == c).count();
    let mut text = String::new();
    let tag = if v.is_ok() { "PASS" } else { "FAIL" };
    let _ = writeln!(
        text,
        "{tag} check-tolerances (G-VV-CGR-05): entries={}, new={}, changed={}, removed={}, base={label}, findings={}",
        now.entries.len(),
        count(Change::New),
        count(Change::Changed),
        count(Change::Removed),
        v.findings().count()
    );
    let listed = |r: &&gate_tolerances::EntryReport| {
        !matches!(r.change, Change::Unchanged | Change::Unknown) || !r.findings.is_empty()
    };
    for r in v.reports.iter().filter(listed) {
        let _ = write!(text, "  entry {} {}", r.key, r.change.as_str());
        if let Some(rc) = &r.recomputed {
            let _ = write!(
                text,
                " (false rejection {}",
                rc.false_rejection.to_fixed(10)
            );
            if let Some(d) = &rc.detection {
                let _ = write!(text, ", detection {}", d.to_fixed(10));
            }
            text.push(')');
        }
        text.push('\n');
    }
    let nc: Vec<String> = gate_tolerances::NOT_CHECKED
        .iter()
        .map(|(w, b)| format!("{w} ({b})"))
        .collect();
    let _ = writeln!(text, "  NOT checked: {}", nc.join("; "));
    for f in v.findings() {
        let _ = writeln!(text, "  - {f}");
    }
    let changed: Vec<String> = v
        .reports
        .iter()
        .filter(listed)
        .map(|r| {
            format!(
                "{{\"entry\":{},\"change\":{},\"old_region\":{},\"new_region\":{},\"false_rejection\":{},\"detection\":{},\"rules\":{}}}",
                jstr(&r.key.to_string()),
                jstr(r.change.as_str()),
                crate::opt_jstr(r.old_region.as_deref()),
                crate::opt_jstr(r.new_region.as_deref()),
                crate::opt_jstr(r.recomputed.as_ref().map(|x| x.false_rejection.to_fixed(10)).as_deref()),
                crate::opt_jstr(r.recomputed.as_ref().and_then(|x| x.detection.as_ref()).map(|d| d.to_fixed(10)).as_deref()),
                rules_json(r.findings.iter())
            )
        })
        .collect();
    let json = format!(
        "{{\"ok\":{},\"gate\":\"G-VV-CGR-05\",\"file\":{},\"base\":{},\"base_checked\":{},\"entries\":{},\"reported\":[{}],\"not_checked\":{},\"findings\":{}}}",
        v.is_ok(),
        jstr(&digest(now_text.as_bytes())),
        jstr(&label),
        v.base_checked,
        now.entries.len(),
        changed.join(","),
        not_checked_json(&gate_tolerances::NOT_CHECKED),
        findings_json(v.findings())
    );
    if let Some(lp) = log {
        let mut lines = Vec::new();
        for r in v.reports.iter().filter(listed) {
            let mut line = RunLine::check(
                "BD-060.01",
                format!(
                    "cgr-05/{}/{}",
                    r.key.gate,
                    r.key.arm.as_deref().unwrap_or("-")
                ),
                started,
            )
            .outcome(if r.findings.is_empty() {
                "PASS"
            } else {
                "FAIL"
            })
            .input("file", digest(now_text.as_bytes()))
            .extra("change", jstr(r.change.as_str()))
            .extra("findings", findings_json(r.findings.iter()));
            if let Some(o) = &r.old_region {
                line = line.input("old_region", digest(o.as_bytes()));
            }
            if let Some(n) = &r.new_region {
                line = line.input("new_region", digest(n.as_bytes()));
            }
            if let Some(rc) = &r.recomputed {
                line = line.extra("false_rejection", jstr(&rc.false_rejection.to_fixed(10)));
            }
            lines.push(line.render()?);
        }
        let mut summary = RunLine::check("BD-060.01", "cgr-05/summary", started)
            .outcome(if v.is_ok() { "PASS" } else { "FAIL" })
            .input("file", digest(now_text.as_bytes()))
            .extra("base", jstr(&label))
            .extra("entries", now.entries.len().to_string())
            .extra("findings", v.findings().count().to_string());
        if let Some(bt) = &base_text {
            summary = summary.input("base_file", digest(bt.as_bytes()));
        }
        lines.push(summary.render()?);
        write_log(&lp, &lines, out)?;
    }
    Ok(crate::emit(v.is_ok(), &text, &json, jm, out, err))
}

// Optional subtrees can be absent. All other directory and entry errors matter.
fn entries(dir: &Path) -> Result<Vec<std::fs::DirEntry>, String> {
    let error = |e| format!("read `{}`: {e}", dir.display());
    match std::fs::read_dir(dir) {
        Ok(rd) => rd.collect::<Result<_, _>>().map_err(error),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(error(e)),
    }
}

fn walk(
    root: &Path,
    rel: &str,
    keep: &dyn Fn(&str) -> bool,
    tree: &mut Tree,
) -> Result<(), String> {
    for e in entries(&root.join(rel))? {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = format!("{rel}/{name}");
        let p = e.path();
        if p.is_dir() {
            walk(root, &child, keep, tree)?;
        } else if p.is_file() && keep(&child) {
            let t = std::fs::read_to_string(&p)
                .map_err(|er| format!("read `{}`: {er}", p.display()))?;
            tree.insert(child, t);
        }
    }
    Ok(())
}

/// The candidate tree from disk: protected files, contracts, docs, and the inventory's paths and producers.
pub fn candidate_tree(root: &Path) -> Result<Tree, String> {
    let mut tree = Tree::new();
    let all = |_: &str| true;
    let md = |p: &str| p.ends_with(".md");
    walk(root, "registries", &all, &mut tree)?;
    walk(root, "docs", &md, &mut tree)?;
    walk(root, "data/chemreg", &all, &mut tree)?;
    // Directory bases have no Git listing to fill in contracts from the independent annex.
    for parent in ["crates", "annex"] {
        for e in entries(&root.join(parent))? {
            if e.path().is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            if parent == "crates" {
                walk(root, &format!("crates/{name}/registers"), &all, &mut tree)?;
                walk(root, &format!("crates/{name}/data"), &all, &mut tree)?;
            }
            walk(
                root,
                &format!("{parent}/{name}/contracts"),
                &is_contract,
                &mut tree,
            )?;
            let c = format!("{parent}/{name}/CONTRACT.md");
            if root.join(&c).is_file() {
                let t = std::fs::read_to_string(root.join(&c))
                    .map_err(|err| format!("read `{c}`: {err}"))?;
                tree.insert(c, t);
            }
        }
    }
    let mut extra: BTreeSet<String> = SEEDS.iter().map(|s| (*s).to_owned()).collect();
    extra.insert("xtask/CONTRACT.md".to_owned());
    if let Some(inv) = tree.get(INVENTORY).and_then(|t| parse_inventory(t).ok()) {
        for c in inv.values() {
            extra.insert(c.path.clone());
            extra.extend(c.producer.clone());
        }
    }
    for p in extra {
        if let Ok(t) = std::fs::read_to_string(root.join(&p)) {
            tree.insert(p, t);
        }
    }
    Ok(tree)
}

/// Read from disk every path of `base` that the candidate walk did not visit (a `CONTRACT.md` outside `crates/<crate>/`,
/// `xtask/` and `docs/`, say), so each base file is compared with its candidate bytes, never with an absence the walk
/// created. A path deleted on disk stays absent.
pub fn fill_from_disk(root: &Path, base: &Tree, now: &mut Tree) -> Result<(), String> {
    for p in base.keys() {
        let f = root.join(p);
        if now.contains_key(p) || !f.is_file() {
            continue;
        }
        let t = std::fs::read_to_string(&f).map_err(|e| format!("read `{}`: {e}", f.display()))?;
        now.insert(p.clone(), t);
    }
    Ok(())
}

/// The base tree at `commit` (local-only: needs `.git`).
pub fn base_tree(root: &Path, commit: &str) -> Result<Tree, String> {
    let listing = git(root, &["ls-tree", "-r", "-z", "--name-only", commit])?;
    let paths: Vec<String> = listing
        .split(|b| *b == 0)
        .filter(|r| !r.is_empty())
        .map(|r| String::from_utf8_lossy(r).into_owned())
        .collect();
    let mut tree = Tree::new();
    let mut want: BTreeSet<String> = paths
        .iter()
        .filter(|p| is_protected(p) || is_contract(p))
        .cloned()
        .collect();
    if let Some(t) = show(root, commit, INVENTORY)?
        && let Ok(inv) = parse_inventory(&t)
    {
        for c in inv.values() {
            want.insert(c.path.clone());
            want.extend(c.producer.clone());
        }
    }
    for p in want {
        if let Some(t) = show(root, commit, &p)? {
            tree.insert(p, t);
        }
    }
    Ok(tree)
}

/// What the lint behind allowlist `path` finds under `root` with no allowlist applied
/// ([`super::non_deletion::StillFound`]). A source item the lint could not read is an error: it may hide a finding.
fn still_found(root: &Path, path: &str) -> Option<Result<BTreeSet<String>, String>> {
    use crate::{check_status_fields as fields, check_test_liveness as liveness};
    let judge = |refused: usize, ids: BTreeSet<String>| match refused {
        0 => Ok(ids),
        n => Err(format!("{n} source item(s) could not be read")),
    };
    if path == fields::ALLOWLIST {
        Some(fields::load_workspace(root).and_then(|packages| {
            let r = fields::check(&packages, &[]);
            let ids = r
                .findings
                .iter()
                .map(|f| exception_id(&f.package, &f.file, &f.name));
            judge(r.refused.len(), ids.collect())
        }))
    } else if path == liveness::ALLOWLIST {
        Some(liveness::load_workspace(root).and_then(|packages| {
            let r = liveness::check(&packages, &[]);
            let ids = r
                .findings
                .iter()
                .map(|f| exception_id(&f.package, &f.file, &f.name));
            judge(r.refused.len(), ids.collect())
        }))
    } else {
        None
    }
}

/// `check-non-deletion` (CGR-07).
pub fn run_check_non_deletion(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut ws, mut rev, mut log, mut jm, mut i) = (None, None, None, false, 0);
    let mut base_dir = None;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{ND_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--workspace-root" => ws = crate::next_path(args, &mut i, "--workspace-root")?,
            "--log" => log = crate::next_path(args, &mut i, "--log")?,
            "--base" => rev = Some(crate::next_arg(args, &mut i, "--base")?.to_owned()),
            "--base-dir" => base_dir = crate::next_path(args, &mut i, "--base-dir")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-non-deletion`\n\n{ND_USE}"
                ));
            }
        }
    }
    let started = Instant::now();
    let root = root_of(ws)?;
    let (base, label) = match (rev, base_dir) {
        (Some(_), Some(_)) => {
            return Err(format!("--base and --base-dir are exclusive\n\n{ND_USE}"));
        }
        (None, Some(d)) => {
            let base = candidate_tree(&d)?;
            if !base.keys().any(|p| is_protected(p) || is_contract(p)) {
                return Err(format!(
                    "--base-dir {} has no comparison inputs",
                    d.display()
                ));
            }
            (base, format!("dir {}", d.display()))
        }
        (rev, None) => {
            crate::check_contracts::require_git_root(&root)?;
            let rev = rev.unwrap_or_else(|| "HEAD".to_owned());
            let commit = resolve_rev(&root, &rev)?;
            let label = format!("{rev} ({})", commit.chars().take(10).collect::<String>());
            (base_tree(&root, &commit)?, label)
        }
    };
    let mut now = candidate_tree(&root)?;
    fill_from_disk(&root, &base, &mut now)?;
    let v = check_non_deletion_with(&base, &now, &label, &|p| still_found(&root, p));
    let tag = if v.is_ok() { "PASS" } else { "FAIL" };
    let removed: usize = v.registries.iter().map(|r| r.removed.len()).sum();
    let mut text = String::new();
    let _ = writeln!(
        text,
        "{tag} check-non-deletion (G-VV-CGR-07): registries={}, contracts={}, removed ids={removed}, base={label}, findings={}",
        v.registries.len(),
        v.contracts.len(),
        v.findings().count()
    );
    for r in &v.registries {
        let n = |x: Option<usize>| x.map_or_else(|| "-".to_owned(), |n| n.to_string());
        let _ = writeln!(
            text,
            "  registry {}: base ids {}, candidate ids {}{}",
            r.path,
            n(r.base_ids),
            n(r.now_ids),
            if r.findings.is_empty() { "" } else { " FAIL" }
        );
        for id in &r.retired {
            let _ = writeln!(text, "    retired with the code it excused: {id}");
        }
    }
    for f in v.findings() {
        let _ = writeln!(text, "  - {f}");
    }
    let regs: Vec<String> = v
        .registries
        .iter()
        .map(|r| {
            format!(
                "{{\"path\":{},\"base_ids\":{},\"candidate_ids\":{},\"removed\":{},\"retired\":{}}}",
                jstr(&r.path),
                r.base_ids
                    .map_or_else(|| "null".to_owned(), |n| n.to_string()),
                r.now_ids
                    .map_or_else(|| "null".to_owned(), |n| n.to_string()),
                r.removed.len(),
                r.retired.len()
            )
        })
        .collect();
    let json = format!(
        "{{\"ok\":{},\"gate\":\"G-VV-CGR-07\",\"base\":{},\"registries\":[{}],\"contracts\":{},\"findings\":{}}}",
        v.is_ok(),
        jstr(&label),
        regs.join(","),
        v.contracts.len(),
        findings_json(v.findings())
    );
    if let Some(lp) = log {
        let mut lines = Vec::new();
        for r in &v.registries {
            let mut l = RunLine::check("BD-060.03", format!("cgr-07/{}", r.path), started)
                .outcome(if r.findings.is_empty() {
                    "PASS"
                } else {
                    "FAIL"
                })
                .extra(
                    "removed",
                    format!(
                        "[{}]",
                        r.removed
                            .iter()
                            .map(|x| jstr(x))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                )
                .extra(
                    "retired",
                    format!(
                        "[{}]",
                        r.retired
                            .iter()
                            .map(|x| jstr(x))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                )
                .extra("findings", findings_json(r.findings.iter()));
            l = match (base.get(&r.path), now.get(&r.path)) {
                (None, None) => l.input("declared_absent", digest(r.path.as_bytes())),
                (b, n) => {
                    let mut l = l;
                    if let Some(b) = b {
                        l = l.input("base", digest(b.as_bytes()));
                    }
                    if let Some(n) = n {
                        l = l.input("candidate", digest(n.as_bytes()));
                    }
                    l
                }
            };
            lines.push(l.render()?);
        }
        for c in &v.contracts {
            let mut l = RunLine::check("BD-060.03", format!("cgr-07/{}", c.path), started)
                .outcome(if c.findings.is_empty() {
                    "PASS"
                } else {
                    "FAIL"
                })
                .extra("base_bytes", c.base_bytes.to_string())
                .extra("candidate_bytes", c.now_bytes.to_string())
                .extra("findings", findings_json(c.findings.iter()));
            if let Some(b) = base.get(&c.path) {
                l = l.input("base", digest(b.as_bytes()));
            }
            if let Some(n) = now.get(&c.path) {
                l = l.input("candidate", digest(n.as_bytes()));
            }
            lines.push(l.render()?);
        }
        write_log(&lp, &lines, out)?;
    }
    Ok(crate::emit(v.is_ok(), &text, &json, jm, out, err))
}

// RCH excludes the Beads directory. Use only the candidate's tracked JSONL,
// and reject a divergent local export instead of hiding it behind Git.
pub(super) fn committed_issues(root: &Path, rev: &str) -> Result<String, String> {
    const ISSUES: &str = ".beads/issues.jsonl";
    if !crate::check_gates::is_sha40(rev) || resolve_rev(root, "HEAD")? != rev {
        return Err("a full --target-rev matching HEAD is required".into());
    }
    let entry = git(root, &["ls-tree", "-z", rev, "--", ISSUES])?;
    if !entry.starts_with(b"100644 blob ") {
        return Err(format!("missing regular {rev}:{ISSUES}"));
    }
    let raw = git(root, &["cat-file", "blob", &format!("{rev}:{ISSUES}")])?;
    let path = root.join(ISSUES);
    if root.join(".beads").is_symlink() || path.is_symlink() {
        return Err(format!("symlink in {ISSUES}"));
    }
    match std::fs::read(path) {
        Ok(bytes) if bytes != raw => return Err(format!("{ISSUES} differs from {rev}")),
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{ISSUES}: {e}")),
        _ => {}
    }
    String::from_utf8(raw).map_err(|_| format!("{rev}:{ISSUES} is not UTF-8"))
}

/// `check-closures` (CGR-08).
pub fn run_check_closures(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut ws, mut issues_p, mut disp_p, mut counts_p, mut log) = (None, None, None, None, None);
    let mut target_rev = None;
    let mut gates_p = None;
    let (mut proposed, mut bug) = (None, false);
    let (mut write_counts, mut jm, mut i) = (false, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--check-reason" => {
                proposed = Some(crate::next_arg(args, &mut i, "--check-reason")?.to_owned());
            }
            "--bug" => {
                bug = true;
                i += 1;
            }
            "-h" | "--help" => {
                let _ = write!(out, "{CL_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--write-counts" => {
                write_counts = true;
                i += 1;
            }
            "--workspace-root" => ws = crate::next_path(args, &mut i, "--workspace-root")?,
            "--issues" => issues_p = crate::next_path(args, &mut i, "--issues")?,
            "--target-rev" => target_rev = Some(crate::next_arg(args, &mut i, "--target-rev")?),
            "--dispositions" => disp_p = crate::next_path(args, &mut i, "--dispositions")?,
            "--counts" => counts_p = crate::next_path(args, &mut i, "--counts")?,
            "--gates" => gates_p = crate::next_path(args, &mut i, "--gates")?,
            "--log" => log = crate::next_path(args, &mut i, "--log")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-closures`\n\n{CL_USE}"
                ));
            }
        }
    }
    let started = Instant::now();
    let root = root_of(ws)?;
    if issues_p.is_some() && target_rev.is_some() {
        return Err("--issues conflicts with --target-rev".into());
    }
    if proposed.is_none() && bug {
        return Err("--bug says the bead of --check-reason is a bug; give both".into());
    }
    if proposed.is_some() && (write_counts || log.is_some()) {
        return Err("--check-reason judges one reason; it writes no counts and no log".into());
    }
    let issues_p = issues_p.unwrap_or_else(|| root.join(".beads/issues.jsonl"));
    let issues_text = match target_rev {
        Some(rev) => committed_issues(&root, rev)?,
        None => crate::read_text(&issues_p)?,
    };
    let mut issues =
        parse_issues(&issues_text).map_err(|e| format!("{}: {e}", issues_p.display()))?;
    let disp_p = disp_p.unwrap_or_else(|| root.join(closures::DISPOSITIONS));
    let disp_text = disp_p
        .is_file()
        .then(|| crate::read_text(&disp_p))
        .transpose()?;
    let dispositions = disp_text
        .as_deref()
        .map(parse_dispositions)
        .transpose()
        .map_err(|e| format!("{}: {e}", disp_p.display()))?;
    if let Some(reason) = proposed {
        // The reason is judged as one more closed bead among the real ones, by the check itself.
        let cited: Vec<&str> = closures::cited_evidence(&reason).into_iter().collect();
        issues.push(closures::Issue {
            id: PROPOSED.to_owned(),
            issue_type: if bug { "bug" } else { "task" }.to_owned(),
            status: "closed".to_owned(),
            close_reason: Some(reason),
        });
        let v = check_closures(&ClosureInput {
            issues: &issues,
            dispositions: dispositions.as_deref(),
            dispositions_digest: None,
            gates: &BTreeSet::new(),
            published_counts: None,
        });
        let found: Vec<_> = v.about(PROPOSED).collect();
        let ok = found.is_empty();
        let mut text = format!(
            "{} check-closures --check-reason: cites {}\n",
            if ok { "PASS" } else { "FAIL" },
            if cited.is_empty() {
                "nothing CGR-08 reads".to_owned()
            } else {
                cited.join(", ")
            }
        );
        for f in &found {
            let _ = writeln!(text, "  - {f}");
        }
        if !ok {
            text.push_str(
                "  Cite in full: crates/<c>/tests/<t>.rs::<test>, docs/delivery/<d>/test_<m>.py::<Class>::test_<name>, \
                 web/src/<t>.test.ts, docs/delivery/<record>, ADR-<n> or b3:<hex>; a bug needs a test or a DISP-<n>.\n",
            );
        }
        let json = format!(
            "{{\"ok\":{ok},\"gate\":\"G-VV-CGR-08\",\"cites\":[{}],\"findings\":{}}}",
            cited.iter().map(|c| jstr(c)).collect::<Vec<_>>().join(","),
            findings_json(found.into_iter())
        );
        return Ok(crate::emit(ok, &text, &json, jm, out, err));
    }
    let disp_digest = disp_text.as_deref().map(|t| digest(t.as_bytes()));
    let gates = read_gates(&crate::read_text(
        &gates_p.unwrap_or_else(|| root.join(GATES)),
    )?);
    let counts_p = counts_p.unwrap_or_else(|| root.join(closures::COUNTS));
    let published = counts_p
        .is_file()
        .then(|| crate::read_text(&counts_p))
        .transpose()?;
    let input = |published: Option<&str>| {
        check_closures(&ClosureInput {
            issues: &issues,
            dispositions: dispositions.as_deref(),
            dispositions_digest: disp_digest.as_deref(),
            gates: &gates,
            published_counts: published,
        })
    };
    let mut v = input(published.as_deref());
    let mut wrote = None;
    if write_counts {
        let rendered = v.counts_json();
        if let Some(p) = counts_p.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("mkdir `{}`: {e}", p.display()))?;
        }
        std::fs::write(&counts_p, rendered.as_bytes())
            .map_err(|e| format!("write `{}`: {e}", counts_p.display()))?;
        wrote = Some(digest(rendered.as_bytes()));
        v = input(Some(&rendered));
    }
    let closed = v.checked.iter().filter(|c| c.kind == "bead").count();
    let disp = v.checked.iter().filter(|c| c.kind == "disposition").count();
    let (eligible, attributed) = v.counts.values().fold((0, 0), |(e, a), c| {
        (e + c.eligible_incidents, a + c.attributed_catches)
    });
    let tag = if v.is_ok() { "PASS" } else { "FAIL" };
    let mut text = String::new();
    let _ = writeln!(
        text,
        "{tag} check-closures (G-VV-CGR-08): closed beads={closed}, dispositions={disp}{}, families={}, eligible incidents={eligible}, attributed catches={attributed}, findings={}",
        if dispositions.is_none() {
            " (registry absent)"
        } else {
            ""
        },
        v.counts.len(),
        v.findings().count()
    );
    if let Some(d) = &wrote {
        let _ = writeln!(text, "  wrote {} {d}", counts_p.display());
    }
    let nc: Vec<String> = closures::NOT_CHECKED
        .iter()
        .map(|(w, b)| format!("{w} ({b})"))
        .collect();
    let _ = writeln!(text, "  NOT checked: {}", nc.join("; "));
    for f in v.findings() {
        let _ = writeln!(text, "  - {f}");
    }
    let issues_digest = digest(issues_text.as_bytes());
    let json = format!(
        "{{\"ok\":{},\"gate\":\"G-VV-CGR-08\",\"issues\":{},\"dispositions\":{},\"closed_beads\":{closed},\"checked_dispositions\":{disp},\"eligible_incidents\":{eligible},\"attributed_catches\":{attributed},\"counts_written\":{},\"not_checked\":{},\"findings\":{}}}",
        v.is_ok(),
        jstr(&issues_digest),
        crate::opt_jstr(disp_digest.as_deref()),
        crate::opt_jstr(wrote.as_deref()),
        not_checked_json(&closures::NOT_CHECKED),
        findings_json(v.findings())
    );
    if let Some(lp) = log {
        let mut lines = Vec::new();
        for c in &v.checked {
            lines.push(
                RunLine::check("BD-060.04", format!("cgr-08/{}", c.kind), started)
                    .outcome(if c.findings.is_empty() {
                        "PASS"
                    } else {
                        "FAIL"
                    })
                    .input("id", digest(c.id.as_bytes()))
                    .input("issues", issues_digest.clone())
                    .extra("subject", jstr(&c.id))
                    .extra("findings", findings_json(c.findings.iter()))
                    .render()?,
            );
        }
        let counts = v.counts_json();
        lines.push(
            RunLine::check("BD-060.04", "cgr-08/counts", started)
                .outcome(if v.file_findings.is_empty() {
                    "PASS"
                } else {
                    "FAIL"
                })
                .input("counts", digest(counts.as_bytes()))
                .input("issues", issues_digest)
                .extra("eligible_incidents", eligible.to_string())
                .extra("attributed_catches", attributed.to_string())
                .extra("findings", findings_json(v.file_findings.iter()))
                .render()?,
        );
        write_log(&lp, &lines, out)?;
    }
    Ok(crate::emit(v.is_ok(), &text, &json, jm, out, err))
}
