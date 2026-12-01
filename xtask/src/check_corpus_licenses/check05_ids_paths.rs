//! Check (5): NL-02 and NL-03 over the committed corpus (BD-054.05; plan §7.4, §33.6).
//!
//! NL-02: every pack id (directory name, `COMPOSITE` id and manifest id) matches `fchem-<family>-<slug>[-r<n>]` in
//! ASCII `[A-Za-z0-9._-]`, at most 128 bytes, family lower-case alphanumeric (`fchem-packs`' `PackId::parse`), and
//! the three agree. NL-03: no pack directory sits in FrankenSim's tree (a `frankensim*` component or a `data/matdb`
//! pair, as `fchem-packs`' `check_not_frankensim` reads a target) and no tracked path lies under a `data/matdb`
//! directory. NL-01 and NL-05 stay in `fchem-packs lint` (G-DATA-01, -02; BD-053); the shared-tree path guard of
//! `check-substrate` stays BD-019's.

use super::corpus::Corpus;
use super::{CheckId, CheckRun, Finding};
use crate::journey::b3;

/// Why `id` is not an NL-02 pack id, or `None`.
#[must_use]
pub fn nl02_violation(id: &str) -> Option<&'static str> {
    if id.len() > 128 {
        return Some("longer than 128 bytes");
    }
    if !id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Some("characters outside [A-Za-z0-9._-]");
    }
    let Some(rest) = id.strip_prefix("fchem-") else {
        return Some("does not start with fchem- (NL-02)");
    };
    let Some((family, slug)) = rest.split_once('-') else {
        return Some("no slug after the family");
    };
    if family.is_empty()
        || !family
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return Some("family is not lower-case alphanumeric");
    }
    let base = match id.rsplit_once("-r") {
        Some((head, tail))
            if !tail.is_empty()
                && !tail.starts_with('0')
                && tail.bytes().all(|b| b.is_ascii_digit()) =>
        {
            head
        }
        _ => id,
    };
    let base_slug = base
        .split_once('-')
        .and_then(|(_, r)| r.split_once('-'))
        .map_or("", |(_, s)| s);
    if slug.is_empty() || base_slug.is_empty() {
        return Some("empty slug");
    }
    None
}

/// A path inside FrankenSim's tree, read as `fchem-packs` reads an emit target.
#[must_use]
pub fn in_frankensim_tree(path: &str) -> bool {
    let parts: Vec<&str> = path
        .split('/')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    parts
        .iter()
        .any(|p| p.to_ascii_lowercase().starts_with("frankensim"))
        || under_matdb(path)
}

/// A path under a `data/matdb` directory.
#[must_use]
pub fn under_matdb(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.windows(2).any(|w| w[0] == "data" && w[1] == "matdb")
}

#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    let c = CheckId::IdsPaths;
    for p in &corpus.packs {
        run.cases += 1;
        let mut ids = vec![("directory", p.dir_name().to_owned())];
        if let Some(id) = &p.composite_id {
            ids.push(("COMPOSITE", id.clone()));
        }
        if let Some(m) = &p.manifest {
            ids.push(("manifest", m.pack_id.clone()));
        }
        for (what, id) in &ids {
            if let Some(why) = nl02_violation(id) {
                run.findings.push(
                    Finding::new(
                        c,
                        "nl-02-pack-id",
                        p.dir.clone(),
                        "fchem-<family>-<slug>[-r<n>] (NL-02)",
                        format!("{what} id {id:?}: {why}"),
                    )
                    .with_input(p.composite_digest),
                );
            }
        }
        if ids.iter().any(|(_, id)| *id != ids[0].1) {
            let seen: Vec<String> = ids.iter().map(|(w, id)| format!("{w}={id}")).collect();
            run.findings.push(
                Finding::new(
                    c,
                    "pack-id-disagrees",
                    p.dir.clone(),
                    "one pack id across directory, COMPOSITE and manifest",
                    seen.join(", "),
                )
                .with_input(p.composite_digest),
            );
        }
        if in_frankensim_tree(&p.dir) {
            run.findings.push(
                Finding::new(
                    c,
                    "nl-03-frankensim-target",
                    p.dir.clone(),
                    "nothing written under frankensim/data/matdb/ (NL-03)",
                    "a pack emitted into FrankenSim's tree",
                )
                .with_input(p.composite_digest),
            );
        }
    }
    for t in corpus.tracked.as_deref().unwrap_or(&[]) {
        if under_matdb(&t.path) {
            run.findings.push(
                Finding::new(
                    c,
                    "nl-03-tracked-under-matdb",
                    t.path.clone(),
                    "nothing written under frankensim/data/matdb/ (NL-03)",
                    "a tracked path under data/matdb",
                )
                .with_input(b3::hash(t.path.as_bytes())),
            );
        }
    }
    run.findings.sort();
    run.findings.dedup();
    run
}
