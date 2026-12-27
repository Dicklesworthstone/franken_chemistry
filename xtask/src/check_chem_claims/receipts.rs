//! Rule 2 (§49.3; BD-059.04): `green` is derived only from candidate-bound execution receipts, with rule 7's liveness
//! conditions read from the same receipts and the gate register.
//!
//! A `gate_evidence[gate].last_run` names a receipt either in tree (`receipt:<path>`) or out of tree by content
//! address (`ledger:b3:<hex>`, a file named `<hex>` in the delivery ledger or CI artefact store passed as
//! `--receipt-store`; its bytes must hash to the address). A receipt (schema [`RECEIPT_SCHEMA`]) records the gate and
//! row, the exact revision it ran at (or `null`), five digests of the gate's inputs (dependency, policy, obligation,
//! fixture, scope) under the versioned execution-input digest [`DIGEST_VERSION`], every path the run read, its run
//! environment, the planted and honest outcomes, and the subject it tested and the product subject it serves.
//!
//! A receipt is fresh at the candidate when it names the candidate revision exactly, or (digest reuse) when the gate
//! declares its input set in [`GATE_INPUTS_PATH`], every observed read lies inside that set, and the five digests
//! recomputed at the candidate equal the receipt's. A gate that read an undeclared input is ineligible for reuse and
//! runs at the exact revision. The digest projects out generated status and receipt fields (a row's `gate` and
//! `gate_evidence[*].last_run`, `receipt` evidence entries, and every path under a `receipts/` directory), so a receipt-only
//! commit keeps it while a one-byte change to any declared input changes it. A declared environment constraint (ISA,
//! host class) must match the receipt's before any reuse.
//!
//! A row derives `green` only when it is `implemented`, its `provider_scope` is resolved (rule 6), it is not `ER-V`
//! (rule 11), its `evidence` resolves, and every battery gate has a fresh receipt whose planted arm failed and honest
//! arm passed, with a declared `GateKind` (INV-VV-80); for a `StochasticOperatingCharacteristic` gate, rule 7 requires
//! a valid multi-seed candidate-bound CGR-80 OC-envelope summary (`oc_envelope`, BD-505.05). Anything missing, stale,
//! failed or inapplicable derives `ungated`; a stored value that differs from the derived one fails the check.
//! `refused` rows keep their stored state.
//!
//! What green does NOT prove: that a receipt's outcomes were produced honestly by the run it describes (the producer's
//! honesty and BD-136's activation run), that the declared input set is complete beyond the reads the run observed,
//! or that an exact-revision receipt's revision is the commit the candidate tree came from when no git is available.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use super::model::{
    ErRung, EvidenceKind, GateEvidence, GateState, ImplStatus, Registry, Row, RowKey,
};
use super::structural::Provenance;
use crate::journey::b3;
use crate::json::{JsonValue, parse_json_strict};

/// The gate receipt schema.
pub const RECEIPT_SCHEMA: &str = "franken-chemistry-gate-receipt-v1";
/// The execution-input digest version.
pub const DIGEST_VERSION: &str = "fchem-exec-input-v1";
/// Each gate's declared input set, relative to the workspace root (absent: no gate is eligible for digest reuse).
pub const GATE_INPUTS_PATH: &str = "registries/gate_inputs.toml";
/// The five digest groups, in receipt order.
pub const GROUPS: [&str; 5] = ["dependency", "policy", "obligation", "fixture", "scope"];

/// The group an input role's digest belongs to.
#[must_use]
pub fn group_of(role: &str) -> Option<&'static str> {
    Some(match role {
        "source" | "pin" | "toolchain" | "manifest" | "flags" => "dependency",
        "policy" => "policy",
        "obligation" => "obligation",
        "fixture" | "tolerance" | "corpus" => "fixture",
        "scope" => "scope",
        _ => return None,
    })
}

/// One gate's declared inputs: `(role, path)` with a directory path ending in `/`, plus environment constraints.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct GateInputs {
    pub inputs: Vec<(String, String)>,
    pub env: BTreeMap<String, String>,
}

impl GateInputs {
    /// True when `path` lies inside the declared set.
    #[must_use]
    pub fn covers(&self, path: &str) -> bool {
        self.inputs.iter().any(|(_, p)| {
            if p.ends_with('/') {
                path.starts_with(p.as_str())
            } else {
                path == p
            }
        })
    }
}

/// Parse the gate-inputs declaration file (`schema = "fchem-gate-inputs-v1"`, `[[gate]] id, inputs = ["role:path"],
/// env = { isa = "…", host_class = "…" }`).
pub fn parse_gate_inputs(text: &str) -> Result<BTreeMap<String, GateInputs>, String> {
    use crate::registry_toml::{TomlValue, parse_toml};
    let root = parse_toml(text).map_err(|e| format!("{GATE_INPUTS_PATH}: {e}"))?;
    if root.get("schema").and_then(TomlValue::as_str) != Some("fchem-gate-inputs-v1") {
        return Err(format!(
            "{GATE_INPUTS_PATH}: schema must be \"fchem-gate-inputs-v1\""
        ));
    }
    let mut out = BTreeMap::new();
    let Some(v) = root.get("gate") else {
        return Ok(out);
    };
    for (i, t) in v
        .as_array()
        .ok_or("`[[gate]]` must be an array of tables")?
        .iter()
        .enumerate()
    {
        let t = t.as_table().ok_or("`[[gate]]` entries must be tables")?;
        let id = t
            .get("id")
            .and_then(TomlValue::as_str)
            .ok_or_else(|| format!("gate[{i}]: `id` is required"))?
            .to_owned();
        let mut g = GateInputs::default();
        for x in t.get("inputs").and_then(TomlValue::as_array).unwrap_or(&[]) {
            let s = x
                .as_str()
                .ok_or_else(|| format!("gate[{i}]: inputs are strings"))?;
            let (role, path) = s
                .split_once(':')
                .ok_or_else(|| format!("gate[{i}]: input {s:?} is not role:path"))?;
            if group_of(role).is_none() {
                return Err(format!("gate[{i}]: unknown input role {role:?}"));
            }
            if path.is_empty() || path.starts_with('/') || path.split('/').any(|c| c == "..") {
                return Err(format!(
                    "gate[{i}]: input path {path:?} is not workspace-relative"
                ));
            }
            g.inputs.push((role.to_owned(), path.to_owned()));
        }
        if let Some(env) = t.get("env").and_then(TomlValue::as_table) {
            for (k, v) in env {
                g.env.insert(
                    k.clone(),
                    v.as_str()
                        .ok_or_else(|| format!("gate[{i}]: env.{k} is a string"))?
                        .to_owned(),
                );
            }
        }
        if g.inputs.is_empty() {
            return Err(format!("gate[{i}] ({id}): declares no inputs"));
        }
        if out.insert(id.clone(), g).is_some() {
            return Err(format!("gate {id} declared twice"));
        }
    }
    Ok(out)
}

/// CGR-80 OC-envelope summary embedded inside a gate receipt for `StochasticOperatingCharacteristic`
/// battery gates (BD-505.05; §49.3 rule 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcEnvelopeSummary {
    /// Workspace-relative OC record path (`registries/oc/*.toml`).
    pub oc_record: String,
    /// `b3:<64hex>` digest of the sealed seed root.
    pub seed_root_digest: String,
    /// Number of independent honest seeds run (`>= 2`).
    pub honest_seeds: u64,
    /// Observed honest failures.
    pub honest_failures: u64,
    /// Registered honest failure cutoff (`accept_max_honest_failures`).
    pub accept_max_honest_failures: u64,
    /// True iff `honest_failures <= accept_max_honest_failures`.
    pub honest_accepted: bool,
    /// Number of independent planted seeds run (`>= 2`).
    pub planted_seeds: u64,
    /// Observed planted failures / detections.
    pub planted_failures: u64,
    /// Registered planted cutoff.
    pub planted_cutoff: u64,
    /// True iff the planted arm was detected / rejected by the envelope.
    pub planted_detected: bool,
}

impl OcEnvelopeSummary {
    fn parse_obj(o: &BTreeMap<String, JsonValue>) -> Result<Self, String> {
        const ENV_FIELDS: [&str; 10] = [
            "oc_record",
            "seed_root_digest",
            "honest_seeds",
            "honest_failures",
            "accept_max_honest_failures",
            "honest_accepted",
            "planted_seeds",
            "planted_failures",
            "planted_cutoff",
            "planted_detected",
        ];
        if let Some(k) = o.keys().find(|k| !ENV_FIELDS.contains(&k.as_str())) {
            return Err(format!("receipt.oc_envelope: unknown field `{k}`"));
        }
        let get_u64 = |k: &str| -> Result<u64, String> {
            o.get(k)
                .and_then(JsonValue::as_u64)
                .ok_or_else(|| format!("receipt.oc_envelope: `{k}` must be a non-negative integer"))
        };
        let get_bool = |k: &str| -> Result<bool, String> {
            match o.get(k) {
                Some(JsonValue::Bool(b)) => Ok(*b),
                _ => Err(format!("receipt.oc_envelope: `{k}` must be a boolean")),
            }
        };
        Ok(Self {
            oc_record: obj_str(o, "oc_record")?.to_owned(),
            seed_root_digest: obj_str(o, "seed_root_digest")?.to_owned(),
            honest_seeds: get_u64("honest_seeds")?,
            honest_failures: get_u64("honest_failures")?,
            accept_max_honest_failures: get_u64("accept_max_honest_failures")?,
            honest_accepted: get_bool("honest_accepted")?,
            planted_seeds: get_u64("planted_seeds")?,
            planted_failures: get_u64("planted_failures")?,
            planted_cutoff: get_u64("planted_cutoff")?,
            planted_detected: get_bool("planted_detected")?,
        })
    }

    fn validate_for_gate(&self, gate: &str) -> Result<(), String> {
        if !self.oc_record.starts_with("registries/oc/")
            || !self.oc_record.ends_with(".toml")
            || self.oc_record.contains("..")
            || self.oc_record.contains('\\')
        {
            return Err(format!(
                "{gate}: CGR-80 envelope oc_record `{}` must be a clean relative path under `registries/oc/*.toml`",
                self.oc_record
            ));
        }
        let valid_b3 = self
            .seed_root_digest
            .strip_prefix("b3:")
            .is_some_and(|h| {
                h.len() == 64
                    && h.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            });
        if !valid_b3 {
            return Err(format!(
                "{gate}: CGR-80 envelope seed_root_digest `{}` is not valid `b3:<64hex>`",
                self.seed_root_digest
            ));
        }
        if self.honest_seeds < 2 || self.planted_seeds < 2 {
            return Err(format!(
                "{gate}: CGR-80 envelope requires independent multi-seed arms (got honest_seeds={}, planted_seeds={}); a single seeded run never makes a stochastic gate green",
                self.honest_seeds, self.planted_seeds
            ));
        }
        if self.honest_failures > self.honest_seeds
            || self.planted_failures > self.planted_seeds
            || self.accept_max_honest_failures >= self.honest_seeds
            || self.planted_cutoff >= self.planted_seeds
        {
            return Err(format!(
                "{gate}: CGR-80 envelope failure counts/cutoffs exceed seed counts (honest {}/{} cutoff {}, planted {}/{} cutoff {})",
                self.honest_failures,
                self.honest_seeds,
                self.accept_max_honest_failures,
                self.planted_failures,
                self.planted_seeds,
                self.planted_cutoff
            ));
        }
        if self.honest_failures > self.accept_max_honest_failures || !self.honest_accepted {
            return Err(format!(
                "{gate}: CGR-80 envelope honest arm failed (honest_failures={} > accept_max_honest_failures={}, honest_accepted={})",
                self.honest_failures, self.accept_max_honest_failures, self.honest_accepted
            ));
        }
        if self.planted_failures == 0
            || self.planted_failures < self.planted_cutoff
            || !self.planted_detected
        {
            return Err(format!(
                "{gate}: CGR-80 envelope planted arm was not detected (planted_failures={}, planted_cutoff={}, planted_detected={})",
                self.planted_failures, self.planted_cutoff, self.planted_detected
            ));
        }
        Ok(())
    }

    fn render_json(&self) -> String {
        use crate::json::format_json_string as j;
        format!(
            "{{\"oc_record\":{},\"seed_root_digest\":{},\"honest_seeds\":{},\"honest_failures\":{},\"accept_max_honest_failures\":{},\"honest_accepted\":{},\"planted_seeds\":{},\"planted_failures\":{},\"planted_cutoff\":{},\"planted_detected\":{}}}",
            j(&self.oc_record),
            j(&self.seed_root_digest),
            self.honest_seeds,
            self.honest_failures,
            self.accept_max_honest_failures,
            self.honest_accepted,
            self.planted_seeds,
            self.planted_failures,
            self.planted_cutoff,
            self.planted_detected,
        )
    }
}

/// One receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub gate: String,
    pub row: String,
    pub revision: Option<String>,
    pub digests: BTreeMap<String, String>,
    pub observed_reads: BTreeSet<String>,
    pub env: BTreeMap<String, String>,
    pub planted: String,
    pub honest: String,
    pub tested_subject: Option<String>,
    pub target_subject: Option<String>,
    /// Required for `StochasticOperatingCharacteristic` battery gates (rule 7; BD-505.05).
    pub oc_envelope: Option<OcEnvelopeSummary>,
}

fn obj_str<'a>(o: &'a BTreeMap<String, JsonValue>, k: &str) -> Result<&'a str, String> {
    o.get(k)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| format!("receipt: `{k}` must be a string"))
}

fn opt_str(o: &BTreeMap<String, JsonValue>, k: &str) -> Result<Option<String>, String> {
    match o.get(k) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(JsonValue::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("receipt: `{k}` must be a string or null")),
    }
}

fn str_map(o: &BTreeMap<String, JsonValue>, k: &str) -> Result<BTreeMap<String, String>, String> {
    o.get(k)
        .and_then(JsonValue::as_object)
        .ok_or_else(|| format!("receipt: `{k}` must be an object"))?
        .iter()
        .map(|(a, b)| {
            b.as_str()
                .map(|s| (a.clone(), s.to_owned()))
                .ok_or_else(|| format!("receipt: `{k}.{a}` must be a string"))
        })
        .collect()
}

/// Parse a receipt (strict JSON: a repeated key is refused).
pub fn parse_receipt(text: &str) -> Result<Receipt, String> {
    let root = parse_json_strict(text).map_err(|e| format!("receipt: {e}"))?;
    let o = root.as_object().ok_or("receipt: not an object")?;
    const FIELDS: [&str; 12] = [
        "schema",
        "gate",
        "row",
        "revision",
        "digest_version",
        "digests",
        "observed_reads",
        "env",
        "outcomes",
        "tested_subject",
        "target_subject",
        "oc_envelope",
    ];
    if let Some(k) = o.keys().find(|k| !FIELDS.contains(&k.as_str())) {
        return Err(format!("receipt: unknown field `{k}`"));
    }
    if obj_str(o, "schema")? != RECEIPT_SCHEMA {
        return Err(format!("receipt: schema is not {RECEIPT_SCHEMA}"));
    }
    if obj_str(o, "digest_version")? != DIGEST_VERSION {
        return Err(format!(
            "receipt: digest_version is not {DIGEST_VERSION} (a receipt under another digest version is never reused)"
        ));
    }
    let digests = str_map(o, "digests")?;
    let keys: BTreeSet<&str> = digests.keys().map(String::as_str).collect();
    if keys != GROUPS.into_iter().collect() {
        return Err(format!(
            "receipt: digests must be exactly {{{}}}",
            GROUPS.join(", ")
        ));
    }
    let outcomes = str_map(o, "outcomes")?;
    let revision = opt_str(o, "revision")?;
    if let Some(r) = &revision
        && !(r.len() == 40
            && r.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    {
        return Err("receipt: revision must be 40 lowercase hex or null".into());
    }
    Ok(Receipt {
        gate: obj_str(o, "gate")?.to_owned(),
        row: obj_str(o, "row")?.to_owned(),
        revision,
        digests,
        observed_reads: o
            .get("observed_reads")
            .and_then(JsonValue::as_array)
            .ok_or("receipt: `observed_reads` must be an array")?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| "receipt: observed_reads hold strings".to_owned())
            })
            .collect::<Result<_, _>>()?,
        env: str_map(o, "env")?,
        planted: outcomes
            .get("planted")
            .cloned()
            .ok_or("receipt: outcomes.planted is required")?,
        honest: outcomes
            .get("honest")
            .cloned()
            .ok_or("receipt: outcomes.honest is required")?,
        tested_subject: opt_str(o, "tested_subject")?,
        target_subject: opt_str(o, "target_subject")?,
        oc_envelope: match o.get("oc_envelope") {
            None | Some(JsonValue::Null) => None,
            Some(JsonValue::Object(eo)) => Some(OcEnvelopeSummary::parse_obj(eo)?),
            Some(_) => return Err("receipt: `oc_envelope` must be an object or null".into()),
        },
    })
}

/// Render a receipt in canonical form (the producer side; tests and BD-136's activation run use it).
#[must_use]
pub fn render_receipt(r: &Receipt) -> String {
    use crate::json::format_json_string as j;
    let map = |m: &BTreeMap<String, String>| {
        format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!("{}:{}", j(k), j(v)))
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    let opt = |v: &Option<String>| v.as_deref().map_or_else(|| "null".to_owned(), j);
    let env_tail = match &r.oc_envelope {
        None => String::new(),
        Some(ev) => format!(",\"oc_envelope\":{}", ev.render_json()),
    };
    format!(
        "{{\"schema\":{},\"gate\":{},\"row\":{},\"revision\":{},\"digest_version\":{},\"digests\":{},\
         \"observed_reads\":[{}],\"env\":{},\"outcomes\":{{\"planted\":{},\"honest\":{}}},\"tested_subject\":{},\
         \"target_subject\":{}{}}}\n",
        j(RECEIPT_SCHEMA),
        j(&r.gate),
        j(&r.row),
        opt(&r.revision),
        j(DIGEST_VERSION),
        map(&r.digests),
        r.observed_reads
            .iter()
            .map(|p| j(p))
            .collect::<Vec<_>>()
            .join(","),
        map(&r.env),
        j(&r.planted),
        j(&r.honest),
        opt(&r.tested_subject),
        opt(&r.target_subject),
        env_tail,
    )
}

/// The digests of each declared input set at each tree, or why they could not be computed.
type DigestMemo = BTreeMap<(PathBuf, GateInputs), Result<BTreeMap<String, String>, String>>;

/// Where receipts and declared inputs are read from.
#[derive(Debug, Clone, Default)]
pub struct ReceiptEnv {
    /// The candidate tree.
    pub root: PathBuf,
    /// The content-addressed store for `ledger:` refs (`None`: such refs do not resolve).
    pub store: Option<PathBuf>,
    /// The candidate revision (40 hex), when known.
    pub candidate_rev: Option<String>,
    /// Declared input sets by gate id.
    pub declarations: BTreeMap<String, GateInputs>,
    /// Declared `GateKind` by register gate id (`None`: no kind declared).
    pub kinds: BTreeMap<String, Option<String>>,
    /// `vvreg:` ids of the corpus manifest, for `vvreg` evidence.
    pub corpus: Option<BTreeSet<String>>,
    /// Digests kept for a run that judges one fixed tree (`None`: read the inputs again for every receipt). Several
    /// rows share a gate, and a gate can declare the whole workspace.
    pub digest_memo: Option<Arc<Mutex<DigestMemo>>>,
}

impl ReceiptEnv {
    /// The five digests of `decl` at this tree.
    fn digests(&self, decl: &GateInputs) -> Result<BTreeMap<String, String>, String> {
        let Some(memo) = &self.digest_memo else {
            return compute_digests(&self.root, decl);
        };
        memo.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry((self.root.clone(), decl.clone()))
            .or_insert_with(|| compute_digests(&self.root, decl))
            .clone()
    }
}

fn is_receipt_path(p: &str) -> bool {
    p.split('/').any(|c| c == "receipts")
}

/// The projected bytes of one input file: generated status and receipt fields removed.
fn project(path: &str, bytes: &[u8]) -> Vec<u8> {
    if path.rsplit('/').next() == Some("fchem-claims.json")
        && let Ok(text) = std::str::from_utf8(bytes)
        && let Ok(mut reg) = Registry::parse(text)
    {
        for r in &mut reg.rows {
            r.gate = GateState::Ungated;
            for ge in r.gate_evidence.values_mut() {
                ge.last_run = None;
            }
            r.evidence.retain(|e| e.kind != EvidenceKind::Receipt);
        }
        reg.gate_evidence = None;
        return reg.render().into_bytes();
    }
    bytes.to_vec()
}

pub(crate) fn files_under(root: &Path, rel: &str) -> Result<Vec<String>, String> {
    let p = root.join(rel.trim_end_matches('/'));
    if rel.ends_with('/') {
        let mut out = Vec::new();
        let mut stack = vec![p.clone()];
        while let Some(d) = stack.pop() {
            let entries = std::fs::read_dir(&d)
                .map_err(|e| format!("declared input {rel} does not resolve: {e}"))?;
            for e in entries.flatten() {
                let q = e.path();
                if q.is_dir() {
                    stack.push(q);
                } else {
                    let r = q
                        .strip_prefix(root)
                        .unwrap_or(&q)
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(r);
                }
            }
        }
        out.sort();
        Ok(out)
    } else if p.is_file() {
        Ok(vec![rel.to_owned()])
    } else {
        Err(format!("declared input {rel} does not resolve"))
    }
}

/// The five digests of a gate's declared inputs at `root`.
pub fn compute_digests(root: &Path, decl: &GateInputs) -> Result<BTreeMap<String, String>, String> {
    let mut lines: BTreeMap<&str, Vec<String>> = GROUPS.iter().map(|g| (*g, Vec::new())).collect();
    for (role, rel) in &decl.inputs {
        let group = group_of(role).ok_or_else(|| format!("unknown role {role}"))?;
        for f in files_under(root, rel)? {
            if is_receipt_path(&f) {
                continue;
            }
            let bytes = std::fs::read(root.join(&f)).map_err(|e| format!("{f}: {e}"))?;
            lines
                .get_mut(group)
                .expect("group")
                .push(format!("{role}\t{f}\t{}", b3::digest(&project(&f, &bytes))));
        }
    }
    Ok(lines
        .into_iter()
        .map(|(g, mut v)| {
            v.sort();
            v.dedup();
            let text = format!("{DIGEST_VERSION}\n{g}\n{}\n", v.join("\n"));
            (g.to_owned(), b3::digest(text.as_bytes()))
        })
        .collect())
}

/// How a receipt was found fresh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    ExactRevision,
    DigestReuse,
}

fn is_clean_workspace_rel(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path
            .split('/')
            .any(|c| c.is_empty() || c == "." || c == "..")
}

fn is_lower_hex64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Resolve a `last_run` ref to the receipt's text.
pub fn resolve_ref(env: &ReceiptEnv, r: &str) -> Result<String, String> {
    if let Some(path) = r.strip_prefix("receipt:") {
        if !is_clean_workspace_rel(path) {
            return Err(format!("receipt ref {r} is not workspace-relative"));
        }
        return std::fs::read_to_string(env.root.join(path))
            .map_err(|e| format!("in-tree receipt {path} does not resolve: {e}"));
    }
    if let Some(hex) = r.strip_prefix("ledger:b3:") {
        if !is_lower_hex64(hex) {
            return Err(format!(
                "receipt {r} is not a valid lowercase 64-hex BLAKE3 content address"
            ));
        }
        let store = env.store.as_ref().ok_or_else(|| {
            format!("receipt {r} is out of tree and no receipt store was given (--receipt-store)")
        })?;
        let bytes = std::fs::read(store.join(hex))
            .map_err(|e| format!("receipt {r} is not in the store: {e}"))?;
        if b3::digest(&bytes) != format!("b3:{hex}") {
            return Err(format!(
                "store entry {hex} does not hash to its address; refused"
            ));
        }
        return String::from_utf8(bytes).map_err(|e| format!("receipt {r}: {e}"));
    }
    Err(format!(
        "last_run {r:?} is neither `receipt:<path>` nor `ledger:b3:<hex>`"
    ))
}

/// Publication without self-reference: a gate run at the candidate revision publishes its receipt out of tree, so the
/// candidate's rows cannot cite it. With no `last_run`, the store is searched for a receipt of this gate and row that
/// names the candidate revision exactly (every entry's bytes must hash to its name).
pub fn store_lookup(env: &ReceiptEnv, gate: &str, row: &RowKey) -> Result<String, String> {
    let store = env.store.as_ref().ok_or_else(|| {
        format!("{gate}: no last_run receipt and no receipt store (--receipt-store) to find one in (missing evidence)")
    })?;
    let cand = env.candidate_rev.as_deref().ok_or_else(|| {
        format!("{gate}: no last_run receipt and no candidate revision to look one up by (missing evidence)")
    })?;
    let mut names: Vec<String> = std::fs::read_dir(store)
        .map_err(|e| format!("receipt store: {e}"))?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            n.len() == 64
                && n.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .collect();
    names.sort();
    let key = row.to_string();
    for n in names {
        let bytes = std::fs::read(store.join(&n)).map_err(|e| format!("receipt store {n}: {e}"))?;
        if b3::digest(&bytes) != format!("b3:{n}") {
            return Err(format!(
                "receipt store entry {n} does not hash to its name; the store is refused"
            ));
        }
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if let Ok(rc) = parse_receipt(&text)
            && rc.gate == gate
            && rc.row == key
            && rc.revision.as_deref() == Some(cand)
        {
            return Ok(text);
        }
    }
    Err(format!(
        "{gate}: no last_run receipt and none in the store at the candidate revision (missing evidence)"
    ))
}

/// Verify one battery gate's evidence for `row`: the receipt resolves, describes this gate and row, its planted arm
/// failed and honest arm passed, it is fresh at the candidate, and any declared environment constraint matches.
pub fn verify(
    env: &ReceiptEnv,
    row: &RowKey,
    gate: &str,
    ge: &GateEvidence,
) -> Result<(Freshness, Receipt), String> {
    if ge.planted.trim().is_empty() || ge.honest.trim().is_empty() {
        return Err(format!(
            "{gate}: gate_evidence needs planted and honest refs"
        ));
    }
    let text = match ge.last_run.as_deref() {
        Some(r) => resolve_ref(env, r)?,
        None => store_lookup(env, gate, row)?,
    };
    let rc = parse_receipt(&text).map_err(|e| format!("{gate}: {e}"))?;
    if rc.gate != gate || rc.row != row.to_string() {
        return Err(format!(
            "{gate}: the receipt is for {} on {}, not this gate and row (inapplicable)",
            rc.gate, rc.row
        ));
    }
    if rc.planted != "failed" || rc.honest != "passed" {
        return Err(format!(
            "{gate}: planted arm {} and honest arm {} (needs planted failed, honest passed; failed evidence)",
            rc.planted, rc.honest
        ));
    }
    let decl = env.declarations.get(gate);
    if let Some(d) = decl {
        for (k, v) in &d.env {
            if rc.env.get(k) != Some(v) {
                return Err(format!(
                    "{gate}: required environment {k} = {v} does not match the receipt's {} (inapplicable)",
                    rc.env.get(k).map_or("unset", String::as_str)
                ));
            }
        }
    }
    let digests_now = decl.map(|d| env.digests(d)).transpose();
    let exact = rc.revision.is_some() && rc.revision == env.candidate_rev;
    if exact {
        if let Some(now) = digests_now? {
            for g in GROUPS {
                if now.get(g) != rc.digests.get(g) {
                    return Err(format!(
                        "{gate}: the receipt names the candidate revision but its {g} digest differs from the \
                         candidate's inputs"
                    ));
                }
            }
        }
        return Ok((Freshness::ExactRevision, rc));
    }
    let d = decl.ok_or_else(|| {
        format!(
            "{gate}: declares no input set in {GATE_INPUTS_PATH}, so it is ineligible for digest reuse and runs at the \
             exact revision (stale)"
        )
    })?;
    if rc.observed_reads.is_empty() {
        return Err(format!(
            "{gate}: receipt declares empty observed_reads; ineligible for digest reuse, it runs at the exact \
             revision (stale)"
        ));
    }
    if let Some(p) = rc.observed_reads.iter().find(|p| !d.covers(p)) {
        return Err(format!(
            "{gate}: the run read {p}, outside its declared input set; ineligible for digest reuse, it runs at the \
             exact revision (stale)"
        ));
    }
    let now = digests_now?.expect("declared");
    for g in GROUPS {
        if now.get(g) != rc.digests.get(g) {
            return Err(format!(
                "{gate}: {g} digest changed since the receipt (stale: a changed implementation, fixture or \
                 definition under the same test names)"
            ));
        }
    }
    Ok((Freshness::DigestReuse, rc))
}

fn resolve_evidence(env: &ReceiptEnv, kind: EvidenceKind, r: &str) -> Result<(), String> {
    match kind {
        EvidenceKind::Test => {
            let (file, name) = r
                .split_once("::")
                .ok_or_else(|| format!("test ref {r} is not <path>::<name>"))?;
            if !is_clean_workspace_rel(file) {
                return Err(format!("test ref {r} is not workspace-relative"));
            }
            let text = std::fs::read_to_string(env.root.join(file))
                .map_err(|e| format!("test ref {r} does not resolve: {e}"))?;
            text.contains(&format!("fn {name}("))
                .then_some(())
                .ok_or_else(|| format!("test ref {r}: no fn {name} in {file}"))
        }
        EvidenceKind::Fixture => {
            if !is_clean_workspace_rel(r) {
                return Err(format!("fixture ref {r} is not workspace-relative"));
            }
            env.root
                .join(r)
                .is_file()
                .then_some(())
                .ok_or_else(|| format!("fixture ref {r} does not resolve to a file"))
        }
        EvidenceKind::Receipt => resolve_ref(env, r).map(|_| ()),
        EvidenceKind::Vvreg => env
            .corpus
            .as_ref()
            .is_some_and(|c| c.contains(r))
            .then_some(())
            .ok_or_else(|| format!("vvreg ref {r} does not resolve into chem-v1.tsv")),
    }
}

/// A row's derived gate state, the reasons it is not `green`, the rule-7 liveness reasons among them, and the
/// provenance of its gate records (for the §49.5 proxy check).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derived {
    pub state: GateState,
    pub reasons: Vec<String>,
    pub liveness: Vec<String>,
    pub records: Vec<Option<Provenance>>,
}

/// Derive `r`'s gate state from its receipts.
#[must_use]
pub fn derive(r: &Row, env: &ReceiptEnv) -> Derived {
    let mut common = Vec::new();
    let mut liveness = Vec::new();
    let mut records = Vec::new();
    for (gate, ge) in &r.gate_evidence {
        if let Some(lr) = &ge.last_run {
            records.push(
                resolve_ref(env, lr)
                    .ok()
                    .and_then(|t| parse_receipt(&t).ok())
                    .map(|rc| Provenance {
                        tested: rc.tested_subject,
                        target: rc.target_subject,
                    }),
            );
        } else if r.gate_battery.contains(gate)
            && let Ok(t) = store_lookup(env, gate, &r.key)
            && let Ok(rc) = parse_receipt(&t)
        {
            records.push(Some(Provenance {
                tested: rc.tested_subject,
                target: rc.target_subject,
            }));
        }
    }
    if r.gate_battery.is_empty() {
        common.push("empty gate_battery".into());
    }
    if r.evidence.is_empty() {
        common.push("no resolvable evidence (§49.1 `evidence` is empty)".into());
    }
    for e in &r.evidence {
        if let Err(m) = resolve_evidence(env, e.kind, &e.reference) {
            common.push(m);
        }
    }
    for g in &r.gate_battery {
        let verified_rc = match r.gate_evidence.get(g) {
            None => {
                common.push(format!("{g}: no gate_evidence entry (missing evidence)"));
                None
            }
            Some(ge) => match verify(env, &r.key, g, ge) {
                Ok((_, rc)) => Some(rc),
                Err(m) => {
                    common.push(m);
                    None
                }
            },
        };
        match env.kinds.get(g) {
            None => liveness.push(format!("{g} is not in the gate register")),
            Some(None) => liveness.push(format!(
                "{g} declares no GateKind (INV-VV-80), so no liveness pair can register (CGR-06)"
            )),
            Some(Some(k)) if k.starts_with("StochasticOperatingCharacteristic") => {
                match verified_rc.as_ref().and_then(|rc| rc.oc_envelope.as_ref()) {
                    Some(oc_env) => {
                        if let Err(err) = oc_env.validate_for_gate(g) {
                            liveness.push(err);
                        }
                    }
                    None => liveness.push(format!(
                        "{g} is a StochasticOperatingCharacteristic gate: needs a current candidate-bound CGR-80 \
                         envelope receipt (BD-505); a single seeded run never makes it green"
                    )),
                }
            }
            Some(Some(_)) => {}
        }
    }
    common.extend(liveness.iter().cloned());
    // A `refused` row proves its refusal fires: it keeps `refused` only on the same fresh receipts.
    if r.gate == GateState::Refused {
        return Derived {
            state: if common.is_empty() {
                GateState::Refused
            } else {
                GateState::Ungated
            },
            reasons: common,
            liveness,
            records,
        };
    }
    let mut reasons = Vec::new();
    if r.implementation_status != ImplStatus::Implemented {
        reasons.push("not `implemented`".into());
    }
    if r.provider_scope.is_none() {
        reasons.push("`provider_scope` is null (never green; rule 6, PD-52)".into());
    }
    if r.er_rung == ErRung::V {
        reasons.push("`ER-V` while Validated is deny-all (rule 11, D-005)".into());
    }
    reasons.extend(common);
    Derived {
        state: if reasons.is_empty() {
            GateState::Green
        } else {
            GateState::Ungated
        },
        reasons,
        liveness,
        records,
    }
}

/// Declared kinds from the gate register text (`<id>` or `<id> <Kind>` per line).
#[must_use]
pub fn read_kinds(text: &str) -> BTreeMap<String, Option<String>> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let id = it.next()?.to_owned();
            Some((id, it.next().map(str::to_owned)))
        })
        .collect()
}

/// The candidate revision: `FCHEM_GIT_REV` when it is 40 lowercase hex, else `git rev-parse HEAD` at `root`.
#[must_use]
pub fn candidate_rev(root: &Path) -> Option<String> {
    let ok = |s: &str| {
        s.len() == 40
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    if let Ok(v) = std::env::var("FCHEM_GIT_REV")
        && ok(&v)
    {
        return Some(v);
    }
    let out = std::process::Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    let s = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    (out.status.success() && ok(&s)).then_some(s)
}
