//! G-SUB-07. The merge lane measures both trees. A supplied file can
//! explain a measured change, but cannot choose its size or omit a path.
use super::{LocBudget, count, crate_rel_dir, thresholds::CrateMergeDelta};
use crate::journey::b3::digest;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

type Tree = BTreeMap<String, String>;
type Deltas = BTreeMap<String, CrateMergeDelta>;

fn git(root: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(root).arg("--no-replace-objects");
    cmd
}

fn query(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = git(root).args(args).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "LOC comparison unavailable: git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

fn tree(root: &Path, rev: &str) -> Result<Tree, String> {
    query(root, &["ls-tree", "--full-tree", "-rz", rev])?
        .split_terminator('\0')
        .map(|row| {
            let (header, path) = row.split_once('\t').ok_or("invalid Git tree")?;
            Ok((path.to_owned(), header.to_owned()))
        })
        .collect()
}

fn read_blob(
    input: &mut impl Write,
    output: &mut impl BufRead,
    id: &str,
) -> std::io::Result<String> {
    writeln!(input, "{id}")?;
    let mut line = String::new();
    output.read_line(&mut line)?;
    let size = line
        .trim_end()
        .strip_prefix(&format!("{id} blob "))
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| std::io::Error::other(format!("missing Git blob {id}")))?;
    let mut text = String::new();
    output.take(size).read_to_string(&mut text)?;
    let mut delimiter = [0];
    output.read_exact(&mut delimiter)?;
    if text.len() as u64 != size || delimiter != [b'\n'] {
        return Err(std::io::Error::other(
            "invalid Git blob length or terminator",
        ));
    }
    Ok(text)
}

fn sources(tree: &Tree, dir: &str) -> Vec<PathBuf> {
    tree.keys()
        .filter(|path| {
            path.strip_prefix(dir)
                .is_some_and(|p| p == "build.rs" || p.starts_with("src/") && p.ends_with(".rs"))
        })
        .map(PathBuf::from)
        .collect()
}

fn reconcile(measured: &mut Deltas, declared: Deltas) -> Result<(), String> {
    if !measured.keys().eq(declared.keys()) {
        return Err("merge-deltas must cover exactly the measured crates".into());
    }
    for (name, mut row) in declared {
        row.touched_paths.sort();
        let actual = &measured[&name];
        if row.touched_paths != actual.touched_paths
            || row.non_test_loc_delta != actual.non_test_loc_delta
        {
            return Err(format!(
                "{name}: merge-deltas mismatch, measured {actual:?}"
            ));
        }
        measured.insert(name, row);
    }
    Ok(())
}

/// Verify the selected revision, checkout and registry before using a merge
/// disposition. The caller supplies the installed base, never a fallback HEAD.
pub(crate) fn compare(
    root: &Path,
    budget: &LocBudget,
    base: &str,
    rev: &str,
    declared: Option<Deltas>,
) -> Result<Deltas, String> {
    if [base, rev].iter().any(|id| {
        id.len() != 40
            || !id
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    }) || base == rev
        || query(root, &["rev-parse", "--verify", "HEAD"])?.trim() != rev
    {
        return Err("LOC needs distinct full FCHEM_MERGE_BASE and candidate commit at HEAD".into());
    }
    query(root, &["merge-base", "--is-ancestor", base, rev])?;
    let old = tree(root, base)?;
    let new = tree(root, rev)?;
    let changes: BTreeSet<_> = old
        .keys()
        .chain(new.keys())
        .filter(|p| old.get(*p) != new.get(*p))
        .collect();
    let mut child = git(root)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let result = (|| {
        let mut input = child.stdin.take().ok_or("missing Git stdin")?;
        let mut output = BufReader::new(child.stdout.take().ok_or("missing Git stdout")?);
        let mut blob = |tree: &Tree, path: &Path| -> Result<String, String> {
            let entry = tree
                .get(path.to_str().ok_or("invalid Git path")?)
                .ok_or_else(|| format!("untracked LOC input {}", path.display()))?;
            let id = entry
                .strip_prefix("100644 blob ")
                .or_else(|| entry.strip_prefix("100755 blob "))
                .ok_or("expected regular LOC input")?;
            read_blob(&mut input, &mut output, id).map_err(|e| e.to_string())
        };
        let mut measured = Deltas::new();
        let policy = Path::new("registries/loc_budget.toml");
        if blob(&new, policy)? != crate::read_text(&root.join(policy))? {
            return Err("LOC budget differs from candidate".into());
        }
        for row in &budget.crates {
            let dir = format!("{}/", crate_rel_dir(&row.name, &row.workspace));
            let paths = sources(&new, &dir);
            let disk: BTreeSet<_> = count::source_paths(&root.join(&dir))?.into_iter().collect();
            if disk != paths.iter().map(|p| root.join(p)).collect() {
                return Err(format!("{dir} source inventory differs from candidate"));
            }
            for p in &paths {
                if blob(&new, p)? != crate::read_text(&root.join(p))? {
                    return Err(format!("{} differs from candidate", p.display()));
                }
            }
            let touched_paths: Vec<_> = changes
                .iter()
                .filter(|p| p.starts_with(&dir))
                .map(|p| (*p).clone())
                .collect();
            if touched_paths.is_empty() {
                continue;
            }
            let mut count = |tree: &Tree, paths: &[PathBuf]| {
                count::count_sources(Path::new(&dir), paths, |p| blob(tree, p))
                    .map(|s| s.total_non_test_lines as i64)
            };
            let delta = count(&new, &paths)? - count(&old, &sources(&old, &dir))?;
            measured.insert(
                row.name.clone(),
                CrateMergeDelta {
                    crate_name: row.name.clone(),
                    non_test_loc_delta: delta,
                    touched_paths,
                    declared_kind: None,
                    debt_id: None,
                    amendment_id: None,
                },
            );
        }
        if let Some(d) = declared {
            reconcile(&mut measured, d)?;
        }
        Ok(measured)
    })();
    let status = child.wait().map_err(|e| e.to_string())?;
    let deltas = result?;
    if !status.success() {
        return Err("LOC Git object read failed".into());
    }
    eprintln!(
        "LOC base={base} candidate={rev} deltas={} {deltas:?}",
        digest(format!("{deltas:?}").as_bytes())
    );
    Ok(deltas)
}
