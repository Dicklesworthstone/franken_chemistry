//! Check (2): no T-QUARANTINE bytes in git, by path and by content hash against quarantine digests; NL-11
//! (BD-054.03; plan §32.4, §33.2, §33.6).
//!
//! Arms:
//! - **by path**: no tracked or staged path under `quarantine/` (the listing is the index, so a staged file counts);
//! - **by content hash**: no tracked file (working-tree bytes, and staged bytes where they differ) and no pack file
//!   whose BLAKE3 equals a quarantine payload digest (receipt-listed, or of a non-receipt file under `quarantine/`;
//!   never the empty file, nor the generated `sidecar` part a quarantined pack's `COMPOSITE` names, which is
//!   metadata byte-identical across packs of one kind; fail-closed when the `COMPOSITE` is missing or unparseable).
//!   Renaming or moving a quarantined file changes neither digest, so it is still caught;
//! - **quarantine tier in a pack**: a pack whose `rights_ext` says T-QUARANTINE, in a `data/chemdb` partition or
//!   tracked anywhere else in git;
//! - **NL-11**: a redistributable pack (in a partition or tracked elsewhere) whose provenance (the `provenance_ext`
//!   source list, its citation and its provenance text; BD-054.03 [U] default) names a quarantined pack or locator, a
//!   register source whose effective tier is T-QUARANTINE, or a source absent from the register (the register's
//!   default tier, INV-DATA-09), fails: no value derived from a T-QUARANTINE source enters a redistributable pack.
//!
//! The by-path and by-hash arms need the tracked-file listing; without one (no git, no `--tracked-list`) the check
//! fails closed with `git-unavailable`. A receipt's own text may be cited anywhere (§32.4: locators, digests and
//! derived receipts), so receipt bytes are never payload digests.

use super::corpus::{Corpus, QUARANTINE};
use super::licence::Tier;
use super::{CheckId, CheckRun, Finding};
use crate::journey::b3;

#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    let c = CheckId::Quarantine;
    let digests = &corpus.quarantine.digests;
    match &corpus.tracked {
        None => run.findings.push(Finding::new(
            c,
            "git-unavailable",
            "<tracked files>",
            "a tracked-file listing (git ls-files -z, or --tracked-list)",
            "none: the by-path and by-hash arms cannot run, so check (2) fails closed",
        )),
        Some(tracked) => {
            for t in tracked {
                run.cases += 1;
                if t.path.split('/').next() == Some(QUARANTINE) && t.path.contains('/') {
                    run.findings.push(
                        Finding::new(
                            c,
                            "tracked-quarantine-path",
                            t.path.clone(),
                            "nothing under quarantine/ tracked or staged (§32.4; .gitignore /quarantine/)",
                            "tracked or staged",
                        )
                        .with_input(b3::hash(t.path.as_bytes())),
                    );
                }
                if !digests.is_empty() && !t.readable {
                    run.findings.push(Finding::new(
                        c,
                        "tracked-file-unreadable",
                        t.path.clone(),
                        "tracked bytes readable for the content-hash arm",
                        "neither the working tree nor the index gave bytes",
                    ));
                }
                for d in &t.digests {
                    if let Some(origin) = digests.get(d) {
                        run.findings.push(
                            Finding::new(
                                c,
                                "quarantine-bytes-by-hash",
                                t.path.clone(),
                                "no tracked bytes equal to a quarantine payload",
                                format!("b3:{} matches {origin}", b3::hex(d)),
                            )
                            .with_input(*d),
                        );
                    }
                }
            }
            if !digests.is_empty() && !corpus.hashed {
                run.findings.push(Finding::new(
                    c,
                    "tracked-not-hashed",
                    "<tracked files>",
                    "tracked contents hashed when quarantine digests exist",
                    "not hashed",
                ));
            }
        }
    }
    let names = corpus.quarantine.names();
    let register = corpus.register.value();
    for p in &corpus.packs {
        for f in &p.files {
            if let Some(origin) = digests.get(&f.digest) {
                run.findings.push(
                    Finding::new(
                        c,
                        "quarantine-bytes-in-pack",
                        format!("{}/{}", p.dir, f.name),
                        "no pack file equal to a quarantine payload",
                        format!("b3:{} matches {origin}", b3::hex(&f.digest)),
                    )
                    .with_input(f.digest),
                );
            }
        }
        // Every pack the corpus holds: a chemdb partition's, or one tracked anywhere else in git.
        run.cases += 1;
        if p.tier == Some(Tier::Quarantine) {
            run.findings.push(
                Finding::new(
                    c,
                    "quarantine-tier-in-pack",
                    p.id().to_owned(),
                    "T-QUARANTINE only under quarantine/ (outside git), never in a pack partition or elsewhere in git",
                    format!("T-QUARANTINE pack in {}", p.dir),
                )
                .with_input(p.composite_digest),
            );
        }
        if !p.tier.is_some_and(Tier::redistributable) {
            continue;
        }
        let text = format!("{}\n{}", p.citation(), p.provenance_text).to_lowercase();
        let mut derived: Vec<String> = names
            .iter()
            .filter(|n| text.contains(&n.to_lowercase()))
            .map(|n| format!("quarantined {n}"))
            .collect();
        // A source absent from the register (or with no readable register) is the register's default T-QUARANTINE.
        let unregistered = |id: &&String| register.is_none_or(|reg| reg.get(id).is_none());
        for id in p.provenance_sources.iter().filter(unregistered) {
            derived.push(format!(
                "source `{id}`, absent from the register (default T-QUARANTINE)"
            ));
        }
        if let Some(reg) = register {
            for s in reg
                .sources
                .iter()
                .filter(|s| s.effective_tier() == Tier::Quarantine)
            {
                let by_id = p.provenance_sources.contains(&s.id);
                let by_locator = s.identifiers().iter().any(|i| text.contains(i));
                if by_id || by_locator {
                    derived.push(format!(
                        "register source `{}` (effective T-QUARANTINE)",
                        s.id
                    ));
                }
            }
        }
        derived.sort();
        derived.dedup();
        for d in derived {
            run.findings.push(
                Finding::new(
                    c,
                    "nl-11-derived-from-quarantine",
                    p.id().to_owned(),
                    "no value derived from a T-QUARANTINE source in a redistributable pack (NL-11)",
                    format!(
                        "{} pack whose provenance names {d}",
                        p.tier.map_or("?", Tier::code)
                    ),
                )
                .with_input(p.composite_digest),
            );
        }
    }
    run.findings.sort();
    run.findings.dedup();
    run
}
