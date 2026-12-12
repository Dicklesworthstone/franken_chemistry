//! G-DATA-03. Freeze a blind manifest projection before opening the source graph.
//! Registration protects one audit directory. It cannot attest to what a human
//! curator has seen, or confer permission to use the corpus as evidence.

use super::valid;
use crate::manifest::MvcManifest;
use crate::pack::{PackId, b3, frame, hex};
use crate::seal::{Partition, SealedCorpus};
use crate::{Refusal, Result, Rule};
use fchem_registry::structure::PolymerSpecId;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const RANK: &str = "org.franken-chemistry.audit.polymer-rank.v1";

fn refuse(why: &str) -> Refusal {
    Refusal::new(
        Rule::AuditSample,
        why,
        "Supply a complete sealed MVC slice and register the family draw once before opening its source records.",
    )
}

/// One classifier assignment per MVC claim. No citation, event, value or
/// lineage is exposed to the ranking function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditMember {
    pub pack_id: PackId,
    pub claim_id: String,
    pub polymer: PolymerSpecId,
    pub regime: String,
}

/// The entire population for each declared family, keyed by distinct polymer.
pub struct AuditFrame {
    root: PathBuf,
    seal: [u8; 32],
    membership: [u8; 32],
    families: BTreeMap<String, BTreeSet<PolymerSpecId>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AuditSample {
    pub selected: BTreeMap<String, Vec<PolymerSpecId>>,
    pub record: String,
}

/// Only successful exclusive registration constructs this single-use handle.
pub struct RegisteredSample {
    path: PathBuf,
    root: PathBuf,
    seal: [u8; 32],
    sample: AuditSample,
}

fn sealed(root: &Path) -> Result<SealedCorpus> {
    let corpus = SealedCorpus::scan(root, Partition::Root)?;
    corpus.check_seal_file()?;
    Ok(corpus)
}

impl AuditFrame {
    /// Join every claim exactly once, in the manifest's canonical order. The
    /// caller must explicitly name even the smallest regime entering ER-E1.
    pub fn new(
        root: &Path,
        manifest: &MvcManifest,
        regimes: &[&str],
        members: &[AuditMember],
    ) -> Result<Self> {
        let corpus = sealed(root)?;
        let mut families = BTreeMap::new();
        for &regime in regimes {
            if !valid(regime)
                || families
                    .insert(regime.to_owned(), BTreeSet::new())
                    .is_some()
            {
                return Err(refuse("invalid or repeated audit regime"));
            }
        }
        let mut index = BTreeMap::new();
        for m in members {
            if index.insert((&m.pack_id, &m.claim_id), m).is_some() {
                return Err(refuse("duplicate audit claim assignment"));
            }
        }
        let mut assignments = BTreeMap::new();
        let mut bytes = Vec::new();
        for row in manifest.rows() {
            let pack = corpus.resolve(row.pack_id.as_str())?;
            if row.seal_digest != corpus.digest || row.tier != pack.rights.tier {
                return Err(refuse(
                    "MVC seal or licence tier disagrees with the sealed partition",
                ));
            }
            let Some(m) = index.remove(&(&row.pack_id, &row.claim_id)) else {
                return Err(refuse("missing audit claim assignment"));
            };
            if assignments
                .insert(m.polymer, &m.regime)
                .is_some_and(|r| r != &m.regime)
            {
                return Err(refuse("inconsistent family assignment for one polymer"));
            }
            families
                .get_mut(&m.regime)
                .ok_or_else(|| refuse("undeclared audit regime"))?
                .insert(m.polymer);
            frame(&mut bytes, m.pack_id.as_str().as_bytes());
            frame(&mut bytes, m.claim_id.as_bytes());
            frame(&mut bytes, m.regime.as_bytes());
            bytes.extend_from_slice(m.polymer.as_bytes());
        }
        if !index.is_empty() || families.is_empty() || families.values().any(BTreeSet::is_empty) {
            return Err(refuse("unmatched membership or empty audit regime"));
        }
        Ok(Self {
            root: root.to_owned(),
            seal: corpus.digest,
            membership: b3(&bytes),
            families,
        })
    }

    /// Ascending BLAKE3 rank without replacement, breaking ties by full ID.
    /// Repeated reports cannot buy another ticket. A short stratum is a census.
    pub fn draw(&self, seed: u64, per_regime: usize) -> Result<AuditSample> {
        if per_regime == 0 {
            return Err(refuse("empty sample requested"));
        }
        let mut selected = BTreeMap::new();
        let mut record = format!(
            "fchem.audit-sample.v1\nrule\t{RANK}\nseed\t{seed}\nper_regime\t{per_regime}\nseal\tb3:{}\nmembership\tb3:{}\n",
            hex(&self.seal),
            hex(&self.membership)
        );
        for (regime, ids) in &self.families {
            let mut prefix = self.seal.to_vec();
            prefix.extend_from_slice(&seed.to_le_bytes());
            frame(&mut prefix, regime.as_bytes());
            let mut ranked: Vec<_> = ids.iter().copied().collect();
            ranked.sort_by_cached_key(|id| {
                let mut key = prefix.clone();
                key.extend_from_slice(id.as_bytes());
                (*fs_blake3::hash_domain(RANK, &key).as_bytes(), *id)
            });
            ranked.truncate(per_regime);
            record.push_str(&format!(
                "regime\t{regime}\t{}\t{}\n",
                ids.len(),
                ranked.len()
            ));
            for id in &ranked {
                record.push_str(&format!("polymer\t{}\n", id.display()));
            }
            selected.insert(regime.clone(), ranked);
        }
        Ok(AuditSample { selected, record })
    }

    /// For replay only. The caller independently pins the audit digest and
    /// the audit callback checks the existing registration on both sides.
    pub(super) fn replay(
        self,
        directory: &Path,
        seed: u64,
        size: usize,
    ) -> Result<RegisteredSample> {
        let sample = self.draw(seed, size)?;
        Ok(RegisteredSample {
            path: directory.join("sample.tsv"),
            root: self.root,
            seal: self.seal,
            sample,
        })
    }

    /// A preview is never accepted as input. Recompute and persist the draw
    /// before any audit callback may run. Never overwrite a prior registration.
    pub fn register(
        self,
        directory: &Path,
        seed: u64,
        per_regime: usize,
    ) -> Result<RegisteredSample> {
        if sealed(&self.root)?.digest != self.seal {
            return Err(refuse("corpus changed before registration"));
        }
        let sample = self.draw(seed, per_regime)?;
        let path = directory.join("sample.tsv");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| refuse(&format!("cannot register {} once: {e}", path.display())))?;
        file.write_all(sample.record.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|e| Refusal::io("persist audit sample", &e))?;
        Ok(RegisteredSample {
            path,
            sample,
            root: self.root,
            seal: self.seal,
        })
    }
}

impl RegisteredSample {
    fn verify(&self) -> Result<()> {
        if fs::read(&self.path).as_deref().ok() != Some(self.sample.record.as_bytes())
            || sealed(&self.root)?.digest != self.seal
        {
            return Err(refuse("missing or altered registration or changed corpus"));
        }
        Ok(())
    }

    /// Check both boundaries. Edits during the audit invalidate its result.
    pub fn audit<T>(self, read_lineage: impl FnOnce(&AuditSample) -> Result<T>) -> Result<T> {
        self.verify()?;
        let result = read_lineage(&self.sample)?;
        self.verify()?;
        Ok(result)
    }
}
