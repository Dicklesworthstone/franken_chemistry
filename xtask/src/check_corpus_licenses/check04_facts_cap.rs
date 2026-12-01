//! Check (4): T-FACTS packs hold ≤ 32 claims per source document, counted across the corpus (BD-054.04; plan §33.2,
//! §33.6; OPEN-DATA-07 default: keep the cap, ask counsel).
//!
//! The cap is a curation cap, not an authorization: passing it grants nothing (§33.2). Counting is per corpus, the
//! fail-closed [U] default, so splitting one source's claims across packs never escapes it; the corpus is every
//! T-FACTS pack in git, inside `data/chemdb` or tracked elsewhere (lead ruling J4). A claim is a `scalar`
//! record of the pack's declared source TSV. A source document is keyed two ways and the cap applies to each key
//! ([U] default, fail-closed: over-counting can only add findings):
//! - `citation:<text>`: the pack's citation (its provenance source, as `fchem-packs`' `FactsCap` keys it), lower-cased
//!   with whitespace collapsed so spelling variants of one citation cannot split a count;
//! - `register:<id>`: each register source the pack's `provenance_ext` names (the BD-054.04 default key is the
//!   register entry plus its file or page hash; the entry's evidence hash is fixed per id, so the id keys it).

use std::collections::BTreeMap;

use super::corpus::Corpus;
use super::licence::Tier;
use super::{CheckId, CheckRun, Finding};

/// The T-FACTS curation cap (§33.2).
pub const FACTS_CAP: usize = 32;

/// The citation key: lower-cased, whitespace collapsed.
#[must_use]
pub fn citation_key(citation: &str) -> String {
    format!(
        "citation:{}",
        citation
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    )
}

#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    let c = CheckId::FactsCap;
    let mut per_key: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    // Every T-FACTS pack wherever it is tracked (lead ruling J4): a pack outside `data/chemdb` still copies claims of
    // its source document, so the corpus-wide count includes it.
    for p in corpus.packs.iter().filter(|p| p.tier == Some(Tier::Facts)) {
        run.cases += 1;
        let Some(claims) = p.claims else {
            run.findings.push(
                Finding::new(
                    c,
                    "claims-unreadable",
                    p.id().to_owned(),
                    "a readable source TSV to count claims",
                    "none",
                )
                .with_input(p.composite_digest),
            );
            continue;
        };
        if p.citation().trim().is_empty() {
            run.findings.push(
                Finding::new(
                    c,
                    "facts-no-source-document",
                    p.id().to_owned(),
                    "every T-FACTS claim names its source document",
                    format!("{claims} claim(s) with a blank citation"),
                )
                .with_input(p.composite_digest),
            );
            continue;
        }
        let mut keys = vec![citation_key(p.citation())];
        keys.extend(
            p.provenance_sources
                .iter()
                .map(|id| format!("register:{id}")),
        );
        keys.sort();
        keys.dedup();
        for k in keys {
            *per_key
                .entry(k)
                .or_default()
                .entry(p.id().to_owned())
                .or_insert(0) += claims;
        }
    }
    for (key, packs) in per_key {
        let total: usize = packs.values().sum();
        if total > FACTS_CAP {
            let per_pack: Vec<String> = packs.iter().map(|(id, n)| format!("{id}={n}")).collect();
            run.findings.push(Finding::new(
                c,
                "facts-cap-exceeded",
                key,
                format!("<= {FACTS_CAP} claims per source document across T-FACTS packs (§33.2; OPEN-DATA-07)"),
                format!("{total} claims ({})", per_pack.join(", ")),
            ));
        }
    }
    run.findings.sort();
    run
}
