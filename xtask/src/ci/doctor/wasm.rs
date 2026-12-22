//! Reconstruct the engine's inputs without building it or trusting a previous Cargo invocation.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::check_stack_lock::parse_cargo_lock;
use crate::journey::b3::digest;

const BUILD: &str = "web/wasm/build.rs";
const LOCK: &str = "web/wasm/Cargo.lock";

fn list(build: &str, name: &str) -> Result<Vec<String>, String> {
    build
        .split_once(&format!("const {name}:"))
        .and_then(|(_, rest)| rest.split_once("];"))
        .map(|(body, _)| {
            body.split('"')
                .skip(1)
                .step_by(2)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|names| !names.is_empty())
        .ok_or_else(|| format!("`{BUILD}` has no `{name}` list"))
}

fn read(root: &Path, rel: &str) -> Result<Vec<u8>, String> {
    let p = root.join(rel);
    if rel.split('/').any(|s| matches!(s, "" | "." | ".."))
        || rel.contains('\\')
        || !p.symlink_metadata().is_ok_and(|m| m.is_file())
    {
        return Err(format!("missing or non-regular build input: {rel}"));
    }
    fs::read(p).map_err(|e| format!("read `{rel}`: {e}"))
}

// The registry walker is best effort. A partial directory listing cannot identify a build.
fn walk(root: &Path, dir: &str, rust: bool, files: &mut BTreeSet<String>) -> Result<(), String> {
    let path = root.join(dir);
    if path.is_symlink() {
        return Err(format!("symlink in source tree: {dir}"));
    }
    let fail = |e| format!("list `{dir}`: {e}");
    for entry in fs::read_dir(path).map_err(fail)? {
        let entry = entry.map_err(fail)?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| format!("non-UTF-8 name in {dir}"))?;
        let rel = format!("{dir}/{name}");
        let kind = entry.file_type().map_err(fail)?;
        if kind.is_symlink() {
            return Err(format!("symlink in source tree: {rel}"));
        }
        if kind.is_dir() {
            walk(root, &rel, rust, files)?;
        } else if kind.is_file() && (!rust || name.ends_with(".rs")) {
            files.insert(rel);
        }
    }
    Ok(())
}

/// Compute the source digest and file count used by `web/wasm/build.rs`.
///
/// # Errors
/// A missing or unreadable input or a crate list that disagrees with the bridge lockfile.
pub fn wasm_closure(root: &Path) -> Result<(String, u64), String> {
    let text = |rel| String::from_utf8(read(root, rel)?).map_err(|e| format!("`{rel}`: {e}"));
    let build = text(BUILD)?;
    let crates = list(&build, "CONSUMED_CRATES")?;
    let mut locked: Vec<_> = parse_cargo_lock(&text(LOCK)?)?
        .into_iter()
        .filter(|p| p.source.is_none())
        .map(|p| p.name)
        .collect();
    let mut expected = crates.clone();
    expected.push("fchem-web".to_owned());
    expected.sort();
    locked.sort();
    if locked != expected
        || crates
            .iter()
            .any(|c| c.contains(['/', '\\']) || matches!(c.as_str(), "." | ".."))
    {
        return Err(format!(
            "`{BUILD}` does not cover the local packages in `{LOCK}`"
        ));
    }

    let mut files: BTreeSet<_> = ["web/wasm/Cargo.toml", LOCK, BUILD]
        .into_iter()
        .map(str::to_owned)
        .chain(list(&build, "INCLUDED_EXAMPLES")?)
        .collect();
    walk(root, "web/wasm/src", true, &mut files)?;
    for krate in crates {
        files.insert(format!("crates/{krate}/Cargo.toml"));
        let script = format!("crates/{krate}/build.rs");
        let path = root.join(&script);
        if !files.contains(&script)
            && (path.is_symlink()
                || path
                    .try_exists()
                    .map_err(|e| format!("inspect {script}: {e}"))?)
        {
            return Err(format!("unlisted build script: {script}"));
        }
        walk(root, &format!("crates/{krate}/src"), true, &mut files)?;
        let dir = format!("crates/{krate}/data");
        if root.join(&dir).is_symlink() {
            return Err(format!("symlink in source tree: {dir}"));
        }
        if root
            .join(&dir)
            .try_exists()
            .map_err(|e| format!("inspect {dir}: {e}"))?
        {
            walk(root, &dir, false, &mut files)?;
        }
    }
    let mut acc = b"org.franken-chemistry.web.wasm-closure.v1\n".to_vec();
    for rel in &files {
        acc.extend_from_slice(rel.as_bytes());
        acc.push(0);
        acc.extend_from_slice(
            digest(&read(root, rel)?)
                .trim_start_matches("b3:")
                .as_bytes(),
        );
        acc.push(b'\n');
    }
    Ok((digest(&acc), files.len() as u64))
}
