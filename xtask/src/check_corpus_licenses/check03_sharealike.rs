//! Check (3): no T-SHAREALIKE claim co-packed with T-OPEN; T-SHAREALIKE lives under `data/chemdb/sharealike/` with
//! its own seal (BD-054.04; plan §33.2, §33.6).
//!
//! At M0 a pack has one source, so every claim carries the pack's licence and provenance. A claim is share-alike when
//! the pack's licence string or citation carries share-alike terms (`CC-BY-SA-*`, "ShareAlike"), or its provenance
//! names a register source whose licence is share-alike or whose tier is T-SHAREALIKE. Such a claim in a T-OPEN pack
//! fails, as does a T-SHAREALIKE pack outside the share-alike partition (in another partition or tracked anywhere
//! else in git), any other pack inside it, a non-empty
//! share-alike partition without its own `SEAL`, and a `data/chemdb/SEAL` that lists a share-alike pack.

use super::corpus::{Corpus, Partition};
use super::licence::{Tier, share_alike};
use super::{CheckId, CheckRun, Finding};

#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    let c = CheckId::ShareAlike;
    let register = corpus.register.value();
    let mut share_ids = Vec::new();
    for p in &corpus.packs {
        run.cases += 1;
        let Some(tier) = p.tier else { continue };
        let in_share = p.partition == Some(Partition::ShareAlike);
        let mut push = |rule: &str, expected: &str, observed: String| {
            run.findings.push(
                Finding::new(c, rule, p.id().to_owned(), expected, observed)
                    .with_input(p.composite_digest),
            );
        };
        // A pack tracked outside `data/chemdb` (lead ruling J4): only the placement arm applies, so a T-SHAREALIKE
        // pack there is outside its partition; the co-packing and seal arms stay with the partitions.
        if p.partition.is_none() {
            if tier == Tier::ShareAlike {
                push(
                    "sharealike-outside-partition",
                    "T-SHAREALIKE packs only under data/chemdb/sharealike/, sealed apart (§33.2)",
                    format!("T-SHAREALIKE pack tracked at {}", p.dir),
                );
            }
            continue;
        }
        if tier == Tier::ShareAlike {
            share_ids.push(p.id().to_owned());
            if !in_share {
                push(
                    "sharealike-outside-partition",
                    "T-SHAREALIKE packs only under data/chemdb/sharealike/, sealed apart (§33.2)",
                    format!("T-SHAREALIKE pack in {}", p.dir),
                );
            }
        } else if in_share {
            push(
                "non-sharealike-in-sharealike-partition",
                "only T-SHAREALIKE packs under data/chemdb/sharealike/",
                format!("{} pack in {}", tier.code(), p.dir),
            );
        }
        if tier == Tier::Open {
            let mut why = Vec::new();
            if p.licence().is_some_and(share_alike) {
                why.push(format!("licence {:?}", p.licence().unwrap_or("")));
            }
            if share_alike(p.citation()) {
                why.push("citation names share-alike terms".to_owned());
            }
            if let Some(reg) = register {
                for id in &p.provenance_sources {
                    if let Some(s) = reg.get(id)
                        && (share_alike(&s.licence) || s.proposed_tier == Tier::ShareAlike)
                    {
                        why.push(format!("provenance source `{id}` is share-alike"));
                    }
                }
            }
            for w in why {
                push(
                    "sharealike-claim-in-open-pack",
                    "no T-SHAREALIKE claim co-packed with T-OPEN (§33.2)",
                    format!("T-OPEN pack holding a share-alike claim: {w}"),
                );
            }
        }
    }
    let share_packs = corpus
        .packs
        .iter()
        .filter(|p| p.partition == Some(Partition::ShareAlike))
        .count();
    if share_packs > 0 && !corpus.seals.contains_key(&Partition::ShareAlike) {
        run.findings.push(Finding::new(
            c,
            "sharealike-seal-missing",
            Partition::ShareAlike.dir(),
            "data/chemdb/sharealike/ carries its own SEAL (§33.2)",
            format!("{share_packs} pack(s) and no SEAL"),
        ));
    }
    if let Some(root_seal) = corpus.seals.get(&Partition::Root) {
        for line in root_seal.lines() {
            let cells: Vec<&str> = line.split('\t').collect();
            if cells.first() == Some(&"pack")
                && cells
                    .get(1)
                    .is_some_and(|id| share_ids.iter().any(|s| s == id))
            {
                run.findings.push(Finding::new(
                    c,
                    "sharealike-in-root-seal",
                    cells[1],
                    "share-alike packs sealed only in data/chemdb/sharealike/SEAL",
                    "listed in data/chemdb/SEAL",
                ));
            }
        }
    }
    run.findings.sort();
    run.findings.dedup();
    run
}
