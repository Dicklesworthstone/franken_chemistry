//! Out-of-git `evidence/` store and CI `Validate` publisher (BD-550.06; plan §32.4, §33.7).
//! Mode `0700`/`0600` + purpose-gated reader enforce the Unix-user accidental-misuse barrier
//! under OPEN-OWN-100 without claiming same-user custody (strong separation requires BD-608).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use fs_blake3::hash_bytes;

use crate::refusal::{Refusal, Result, Rule};
use super::eval::{FreezeLatch, UseContext, evaluate_use};
use super::types::{Purpose, RightsRecord, RightsRecordId, bad, is_b3};

pub const EVIDENCE_MANIFEST_SCHEMA: &str = "fchem.evidence-manifest.v1";
pub const MANIFEST_FILE: &str = "MANIFEST.tsv";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestEntry {
    pub payload_id: String,
    pub record_id: RightsRecordId,
    pub len: usize,
    pub digest: String,
}

/// Published CI `Validate` summary — carries ZERO payload bytes (BD-550.06).
#[derive(Clone, Debug, PartialEq)]
pub struct ValidationVerdict {
    pub record_id: RightsRecordId,
    pub payload_digest: String,
    pub verdict: bool,
    pub sample_count: usize,
    pub residual_rms: f64,
    pub residual_max: f64,
}

impl ValidationVerdict {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"record_id\":\"{}\",\"payload_digest\":\"{}\",\"verdict\":{},\"sample_count\":{},\"residual_rms\":{:.12e},\"residual_max\":{:.12e}}}",
            self.record_id.as_str(), self.payload_digest, self.verdict, self.sample_count, self.residual_rms, self.residual_max
        )
    }
}

#[derive(Clone, Debug)]
pub struct EvidenceStore { root: PathBuf }

fn validate_payload_id(id: &str) -> Result<()> {
    if id.is_empty() || id.len() > 128 || id.starts_with('.') || id.contains('/') || id.contains('\\') || id.contains("..")
        || !id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(bad(format!("invalid evidence payload id `{id}`"), "use a plain ASCII filename token"));
    }
    Ok(())
}

fn write_private_file(path: &Path, bytes: &[u8], label: &str) -> Result<()> {
    use std::io::Write as _;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600);
    }
    let mut f = opts.open(path).map_err(|e| Refusal::io(label, &e))?;
    f.write_all(bytes).map_err(|e| Refusal::io(label, &e))?;
    set_owner_mode(path, 0o600)
}

#[cfg(unix)]
fn set_owner_mode(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    let mut perms = std::fs::metadata(path).map_err(|e| Refusal::io("stat evidence path", &e))?.permissions();
    perms.set_mode(mode);
    std::fs::set_permissions(path, perms).map_err(|e| Refusal::io("chmod evidence path", &e))
}

#[cfg(not(unix))]
fn set_owner_mode(_path: &Path, _mode: u32) -> Result<()> { Ok(()) }

impl EvidenceStore {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(&root).map_err(|e| Refusal::io("create evidence dir", &e))?;
        set_owner_mode(&root, 0o700)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path { &self.root }

    pub fn admit_payload(&self, payload_id: &str, record: &RightsRecord, bytes: &[u8]) -> Result<ManifestEntry> {
        validate_payload_id(payload_id)?;
        let digest = format!("b3:{}", hash_bytes(bytes).to_hex());
        let file_path = self.root.join(format!("{payload_id}.bin"));
        write_private_file(&file_path, bytes, "write evidence payload")?;
        let mut entries = self.read_manifest()?;
        let entry = ManifestEntry { payload_id: payload_id.to_owned(), record_id: record.id.clone(), len: bytes.len(), digest };
        entries.insert(payload_id.to_owned(), entry.clone());
        let mut out = format!("{EVIDENCE_MANIFEST_SCHEMA}\n");
        for e in entries.values() {
            let _ = writeln!(out, "{}\t{}\t{}\t{}", e.payload_id, e.record_id.as_str(), e.len, e.digest);
        }
        write_private_file(&self.root.join(MANIFEST_FILE), out.as_bytes(), "write evidence MANIFEST.tsv")?;
        Ok(entry)
    }

    pub fn read_manifest(&self) -> Result<BTreeMap<String, ManifestEntry>> {
        let text = match std::fs::read_to_string(self.root.join(MANIFEST_FILE)) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(e) => return Err(Refusal::io("read evidence MANIFEST.tsv", &e)),
        };
        let mut lines = text.lines();
        if lines.next() != Some(EVIDENCE_MANIFEST_SCHEMA) {
            return Err(bad("malformed evidence MANIFEST.tsv header", "re-admit payloads"));
        }
        let mut out = BTreeMap::new();
        for line in lines.filter(|l| !l.trim().is_empty()) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() != 4 || !is_b3(cols[3]) {
                return Err(bad(format!("malformed evidence manifest row `{line}`"), "repair MANIFEST.tsv"));
            }
            validate_payload_id(cols[0])?;
            let len: usize = cols[2].parse().map_err(|_| bad("bad length in evidence manifest", "repair manifest"))?;
            let entry = ManifestEntry {
                payload_id: cols[0].to_owned(), record_id: RightsRecordId::parse(cols[1])?, len, digest: cols[3].to_owned(),
            };
            if out.insert(entry.payload_id.clone(), entry).is_some() {
                return Err(bad(format!("duplicate evidence manifest entry `{}`", cols[0]), "deduplicate MANIFEST.tsv"));
            }
        }
        Ok(out)
    }

    pub fn read_for_purpose(
        &self, payload_id: &str, record: &RightsRecord, ctx: &UseContext, freeze: Option<&FreezeLatch>,
    ) -> Result<(Vec<u8>, ManifestEntry)> {
        validate_payload_id(payload_id)?;
        let _ = evaluate_use(record, ctx, freeze)?;
        let manifest = self.read_manifest()?;
        let entry = manifest.get(payload_id)
            .ok_or_else(|| bad(format!("evidence payload `{payload_id}` absent from MANIFEST.tsv"), "admit payload first"))?;
        if entry.record_id != record.id {
            return Err(bad(format!("payload `{payload_id}` bound to {}, not {}", entry.record_id.as_str(), record.id.as_str()), "supply bound record"));
        }
        let bytes = std::fs::read(self.root.join(format!("{payload_id}.bin")))
            .map_err(|e| Refusal::io("read evidence payload", &e))?;
        let actual = format!("b3:{}", hash_bytes(&bytes).to_hex());
        if bytes.len() != entry.len || actual != entry.digest {
            return Err(bad(format!("evidence `{payload_id}` integrity mismatch: expected len={} {}, got len={} {actual}", entry.len, entry.digest, bytes.len()), "re-admit verified bytes"));
        }
        Ok((bytes, entry.clone()))
    }

    pub fn validate_internal_only<F>(
        &self, payload_id: &str, record: &RightsRecord, ctx: &UseContext, freeze: Option<&FreezeLatch>, validator: F,
    ) -> Result<ValidationVerdict>
    where
        F: FnOnce(&[u8]) -> Result<(bool, usize, f64, f64)>,
    {
        if ctx.purpose != Purpose::Validate {
            return Err(bad(format!("CI validation path requires Purpose::Validate, got {}", ctx.purpose.as_str()), "use Purpose::Validate"));
        }
        let (bytes, entry) = self.read_for_purpose(payload_id, record, ctx, freeze)?;
        let (verdict, sample_count, residual_rms, residual_max) = validator(&bytes)?;
        if !residual_rms.is_finite() || !residual_max.is_finite() {
            return Err(Refusal::new(Rule::NonFinite, "non-finite residual statistic from evidence validator", "return finite residuals"));
        }
        Ok(ValidationVerdict {
            record_id: record.id.clone(), payload_digest: entry.digest, verdict, sample_count, residual_rms, residual_max,
        })
    }
}
