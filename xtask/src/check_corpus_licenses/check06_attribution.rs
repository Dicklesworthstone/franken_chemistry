//! Check (6): every manifest's citation is non-blank, and CC-BY attribution reaches derived artefacts (BD-054.05;
//! plan §33.2 "Redistributable: Yes, with attribution", §33.6).
//!
//! Derived artefacts at M0 are emitted packs and their TSVs ([U] default): the pack's `manifest.tsv` carries its
//! `citation`. A pack is derived from a CC-BY source when its `provenance_ext` names a register source whose licence is
//! a Creative Commons Attribution licence; its citation must then carry that source's attribution, read as the
//! source's DOI or locator (either, case-insensitive). A pack with no readable manifest has no citation and fails.
//! Both findings are unattributed data, so they fire KILL-WEDGE-04 (§51.1; BD-054.09).

use super::corpus::Corpus;
use super::licence::cc_by;
use super::{CheckId, CheckRun, Finding};

#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    let c = CheckId::Attribution;
    let register = corpus.register.value();
    for p in &corpus.packs {
        run.cases += 1;
        let citation = p.citation();
        if citation.trim().is_empty() {
            run.findings.push(
                Finding::new(
                    c,
                    "blank-citation",
                    p.id().to_owned(),
                    "a non-blank citation in manifest.tsv",
                    if p.manifest.is_some() {
                        "blank citation"
                    } else {
                        "no readable manifest"
                    },
                )
                .with_input(p.composite_digest),
            );
            continue;
        }
        let Some(reg) = register else { continue };
        let lower = citation.to_lowercase();
        for id in &p.provenance_sources {
            let Some(s) = reg.get(id) else { continue };
            if !cc_by(&s.licence) {
                continue;
            }
            let ids = s.identifiers();
            if ids.is_empty() || !ids.iter().any(|i| lower.contains(i)) {
                run.findings.push(
                    Finding::new(
                        c,
                        "attribution-missing",
                        p.id().to_owned(),
                        format!(
                            "the citation of a pack derived from CC-BY source `{id}` names it ({})",
                            ids.join(" or ")
                        ),
                        format!("citation {citation:?}"),
                    )
                    .with_input(p.composite_digest),
                );
            }
        }
    }
    run.findings.sort();
    run.findings.dedup();
    run
}
