//! Computed transient packs (plan §7.4 NL-08; §32.7 item 4 `LedgerComputed`; §36.8 `ForwardPrediction`).
//!
//! A rung or worker output that is kept as a pack lives only under `ledger/computed/<pack_id>/`, never in a corpus
//! partition. It carries a `fchem.sidecar.v1` binding origin (`Computed`), role (`computed-transient`), wire version,
//! consumer and input selection (the run receipt first, then each input), and a `fchem.computed-claims.v1` claim list
//! with no observation column: a computed claim has zero observations and run-record provenance (NL-01). It is never
//! an observation, holdout data or a positive endpoint (NL-08); [`crate::lint`] refuses every such offer.
//!
//! This is the M0 form the NL-08 lint reads; the ledger that owns computed records (`fchem-ledger`) supersedes the
//! writer, not the sidecar rule.

use super::{PackId, Sidecar, SidecarRole, hex};
use crate::emit::{SIDECAR_FILE, WIRE_VERSION, write_new_dir};
use crate::lint;
use crate::refusal::{Refusal, Result, Rule};
use fchem_claim::origin::{ClaimOrigin, OriginClass};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where computed transient packs live, relative to the workspace root (§32.7 item 4 default, OPEN-OWN-03).
pub const LEDGER_COMPUTED: &str = "ledger/computed";
/// The claim list of a computed transient pack.
pub const CLAIMS_FILE: &str = "claims.tsv";
pub const CLAIMS_SCHEMA: &str = "fchem.computed-claims.v1";

/// One computed claim: a property, its value as written by the run, and its unit. There is no observation field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedClaim {
    pub property: String,
    pub value: String,
    pub unit: String,
}

/// A computed transient pack: the run that produced it, the inputs it selected, its consumer and its claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedPack {
    pack_id: PackId,
    run: [u8; 32],
    inputs: Vec<[u8; 32]>,
    consumer: String,
    claims: Vec<ComputedClaim>,
}

fn clean(field: &str, what: &str) -> Result<()> {
    if field.trim().is_empty() || field.contains(['\t', '\n', '\r']) {
        return Err(Refusal::new(
            Rule::EmitGrammar,
            format!("computed claim {what} {field:?} is empty or holds a tab or newline"),
            "write each computed claim's property, value and unit as one clean field",
        ));
    }
    Ok(())
}

impl ComputedPack {
    /// Build a computed transient pack from a `Computed` origin (its run receipt becomes the run-record provenance).
    /// Refuses a `Measured` or `Calibrated` origin (a computed transient holds model outputs only), a missing
    /// consumer (INV-DATA-07), no claims, and a malformed claim field.
    pub fn new(
        pack_id: PackId,
        origin: &ClaimOrigin,
        inputs: Vec<[u8; 32]>,
        consumer: &str,
        claims: Vec<ComputedClaim>,
    ) -> Result<Self> {
        let ClaimOrigin::Computed { run, .. } = origin else {
            return Err(Refusal::new(
                Rule::RoleDestination,
                format!(
                    "a {} origin is not a computed transient",
                    origin.class().as_str()
                ),
                "emit measured values through fchem-pack emit; a calibrated card goes to data/chemdb/models/",
            ));
        };
        lint::check_consumer(consumer)?;
        if claims.is_empty() {
            return Err(Refusal::new(
                Rule::EmitGrammar,
                "a computed transient pack with no claims",
                "keep at least one computed claim, or emit nothing",
            ));
        }
        for c in &claims {
            clean(&c.property, "property")?;
            clean(&c.value, "value")?;
            clean(&c.unit, "unit")?;
        }
        Ok(Self {
            pack_id,
            run: *run.id().as_bytes(),
            inputs,
            consumer: consumer.to_owned(),
            claims,
        })
    }

    pub fn pack_id(&self) -> &PackId {
        &self.pack_id
    }

    pub fn run(&self) -> [u8; 32] {
        self.run
    }

    pub fn claims(&self) -> &[ComputedClaim] {
        &self.claims
    }

    /// `run:b3:<hex64>` then `;input:b3:<hex64>` per selected input, in the order given.
    pub fn input_selection(&self) -> String {
        let mut out = format!("run:b3:{}", hex(&self.run));
        for input in &self.inputs {
            out.push_str(&format!(";input:b3:{}", hex(input)));
        }
        out
    }

    /// The `fchem.sidecar.v1` (origin `Computed`, role `computed-transient`).
    pub fn sidecar(&self) -> Sidecar {
        Sidecar {
            origin: OriginClass::Computed,
            role: SidecarRole::ComputedTransient,
            wire_version: WIRE_VERSION,
            consumer: self.consumer.clone(),
            input_selection: self.input_selection(),
        }
    }

    /// The `fchem.computed-claims.v1` text: one `claim` line per claim, no observation column.
    pub fn claims_text(&self) -> String {
        let mut out = format!("{CLAIMS_SCHEMA}\n");
        for c in &self.claims {
            out.push_str(&format!("claim\t{}\t{}\t{}\n", c.property, c.value, c.unit));
        }
        out
    }

    /// The pack's files: `sidecar.tsv` and `claims.tsv`.
    pub fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = BTreeMap::new();
        files.insert(
            SIDECAR_FILE.to_owned(),
            self.sidecar().encode().into_bytes(),
        );
        files.insert(CLAIMS_FILE.to_owned(), self.claims_text().into_bytes());
        files
    }
}

/// `true` when `dir` has no `..` parent-directory traversal, lies outside both the chemdb and inferred partitions
/// and FrankenSim's tree, and its last two components are `ledger/computed`.
pub fn is_ledger_computed(dir: &Path) -> bool {
    if lint::is_chemdb(dir)
        || lint::in_data_tree(dir, "inferred")
        || lint::check_not_frankensim(dir).is_err()
    {
        return false;
    }
    let mut parts = Vec::new();
    for component in dir.components() {
        match component {
            std::path::Component::CurDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => {}
            std::path::Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            std::path::Component::ParentDir => return false,
        }
    }
    parts.len() >= 2 && parts[parts.len() - 2] == "ledger" && parts[parts.len() - 1] == "computed"
}

/// Write a computed transient pack into `ledger_dir/<pack_id>/`, after [`check_place_computed`]. Append-only.
pub fn place_computed(pack: &ComputedPack, ledger_dir: &Path) -> Result<PathBuf> {
    check_place_computed(pack, ledger_dir)?;
    write_new_dir(&ledger_dir.join(pack.pack_id.as_str()), &pack.files())
}

/// Everything [`place_computed`] checks, without writing: `ledger_dir` is a `ledger/computed` directory, and the
/// no-laundering lint (every registered check; NL-02, NL-03 and NL-08 apply) finds nothing on the pack's own files.
pub fn check_place_computed(pack: &ComputedPack, ledger_dir: &Path) -> Result<()> {
    let target = lint::placement_target(ledger_dir)?;
    if !is_ledger_computed(&target) {
        return Err(Refusal::new(
            Rule::ComputedUse,
            format!(
                "{} is not a ledger/computed directory",
                ledger_dir.display()
            ),
            "place computed transient packs under ledger/computed/ only (§32.7 item 4); never in a corpus partition",
        ));
    }
    let subject =
        lint::Subject::from_files(&pack.files(), Some(pack.pack_id.as_str())).with_target(target);
    lint::Registry::standard().run(&subject).into_result()
}
