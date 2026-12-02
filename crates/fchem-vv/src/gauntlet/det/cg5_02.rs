//! G-VV-CG5-02: goldens and `fchem-golden-couplings.json` (BD-062.03; plan §45.4, §45.6, §48.8 CG5-02; PD-40;
//! FrankenSim `GOLDEN_POLICY` lines 13-25).
//!
//! **The suite** ([`suite`]): exact computations whose output bytes are digested (BLAKE3) and frozen per ISA and build
//! mode. Inputs are fixed in this file, so a golden changes only when the computation does:
//! - `pcm-known-answer-spec` and `pu-network-spec`: the two flagship recipes compiled by fchem-formulation (the foam's
//!   PCM mass fractions; the coating's exact NCO:OH balance and achieved index). The spec id is a content hash over
//!   the slots, so identity work underneath (fchem-molgraph's canonical SMILES for the capsule core) is covered too.
//! - `journey-bundle-spec-hash`: fchem-vv's canonical bundle encoding and `spec_hash` over the two recipes.
//! - `pcm-overflow-spec` is never frozen: its exact sum overflows `i128` and fchem-formulation refuses
//!   `FCHEM-NUM-OVERFLOW` (OPEN-SUB-06 decides on bigints; the exact-rational owner raises it, BD-062.03's [U] default).
//!
//! **The registry** ([`Couplings`]; [U] schema following GOLDEN_POLICY's fields): per golden its owner crate, declared
//! replay scope, coupling version, bump history and a digest per `<arch>-<os>/<debug|release>`; refused goldens are
//! listed under `never_frozen` with their code. [U] path: `registries/fchem-golden-couplings.json` (the bead's default
//! is the workspace root; this wave's edit scope puts new registries under `registries/`).
//!
//! **Checks.** [`check_registry`]: debug and release digests agree on each ISA; ISAs agree; nothing is frozen on an ISA
//! without a recorded lane; no golden claims `cross-isa` without the cross-ISA arm (the single-ISA branch mints none).
//! [`check_change`] (base to candidate): a changed digest needs a coupling bump (PD-40), a bump keeps the old history
//! and adds a row, nothing is deleted, and a class promotion bumps every golden of that owner. [`check_run`]: the
//! current ISA and mode reproduce the frozen digest; on an ISA with no frozen digest the run is an observation
//! (`PENDING`, never `PASS`).
//!
//! What green does NOT prove: that the suite covers every operation a crate claims (it covers these four), that the
//! cross-ISA arm passes (deferred: `docs/delivery/SINGLE_ISA_BRANCH.md`), or that the change check ran against the
//! committed base (it runs over injected base and candidate texts; no test calls git).

use std::collections::BTreeMap;
use std::fmt;

use fchem_formulation::{CompiledRecipe, RecipeDecl};

use super::isa_branch::{Branch, Isa, IsaMatrix, MODES};
use super::rows::Scope;
use crate::harness::log::b3;
use crate::journey::bundle::Bundle;
use crate::journey::receipt::Json;

/// The known-answer PCM recipe (`data/journeys/j-a-01-touch/recipes/known-answer.toml` at BD-067.02, comments
/// dropped). ALL VALUES SYNTHETIC.
pub const KNOWN_ANSWER: &str = r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_fraction"
conversions = "PU-CONV-1"
slot = [
  { name = "pcm", role = "pcm_capsule", subassembly = "gf-02a-capsule", amount = "3/10" },
  { name = "matrix", role = "matrix", grade = "synthetic-matrix-pad", spec = "blake3:39c58948948c0798c00e6803b6131e94b85a1c3a40eb34133bed0832b6da9b08", spec_revision = "known-answer-profile", tier = "T-OPEN", amount = "7/10" },
]
[subassembly.gf-02a-capsule]
core = { smiles = "CCCCCCCCCCCCCCCCCC" }
shell = { grade = "illustrative-melamine-formaldehyde-shell", spec = "blake3:f2273abdac5bf2bde7281bd39da1b5d400e8cc7361041d1a2e2bc47ca4f8c947", spec_revision = "illustrative", tier = "T-OPEN" }
core_mass_fraction = [0.8, 0.8]
"#;

/// The PU network coating recipe (`data/journeys/j-b-01-network/recipes/network.toml` at BD-065.03, comments dropped).
pub const NETWORK: &str = r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
target_index = { value = "105", count_water = true }
slot = [
  { name = "polyester_diol", role = "polyol", package = "A", grade = "illustrative-ester-diol", spec = "blake3:53995b4ebfb0241e7376af47d49dff4f4728bf6011d72e0a3d833131691794a8", spec_revision = "illustrative", tier = "T-OPEN",
    oh_number = [108, 116], nominal = 112, amount = "70" },
  { name = "triol", role = "crosslinker", package = "A", grade = "illustrative-triol", spec = "blake3:4e69f1baf1ba414e1cf2ec76c693a0edacd7784b8b0deaacddc217ccec02ca23", spec_revision = "illustrative", tier = "T-OPEN",
    oh_number = [320, 340], nominal = 330, amount = "10" },
  { name = "water", role = "water", package = "A", amount = "0.06" },
  { name = "hdi_trimer", role = "isocyanate", package = "B", grade = "illustrative-hdi-trimer", spec = "blake3:1ec77570c68d5b072d1fec2b7e8220800e4917c3f6d2467604d336dd8fcc84b5", spec_revision = "illustrative", tier = "T-OPEN",
    nco_pct = [21.5, 22.1], nominal = 21.8, amount = "41.53" },
]
"#;

/// The known-answer recipe with amounts whose exact sum overflows `i128` (2^127 - 1 and 2^126 + 1 denominators).
#[must_use]
pub fn overflow_recipe() -> String {
    KNOWN_ANSWER
        .replacen(
            "amount = \"3/10\"",
            "amount = \"1/170141183460469231731687303715884105727\"",
            1,
        )
        .replacen(
            "amount = \"7/10\"",
            "amount = \"1/85070591730234615865843651857942052865\"",
            1,
        )
}

/// One golden of the suite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenDef {
    /// The golden's name.
    pub name: &'static str,
    /// The crate whose operation it pins.
    pub owner: &'static str,
}

/// The suite, in order.
pub const SUITE: [GoldenDef; 4] = [
    GoldenDef {
        name: "pcm-known-answer-spec",
        owner: "fchem-formulation",
    },
    GoldenDef {
        name: "pu-network-spec",
        owner: "fchem-formulation",
    },
    GoldenDef {
        name: "journey-bundle-spec-hash",
        owner: "fchem-vv",
    },
    GoldenDef {
        name: "pcm-overflow-spec",
        owner: "fchem-formulation",
    },
];

/// One computed golden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Computed {
    /// The golden's name.
    pub name: &'static str,
    /// Its owner crate.
    pub owner: &'static str,
    /// `b3:` of the input bytes.
    pub input: String,
    /// The rendered output, or the refusal code.
    pub output: Result<String, String>,
}

impl Computed {
    /// `b3:` of the rendered output; `None` for a refusal.
    #[must_use]
    pub fn digest(&self) -> Option<String> {
        self.output.as_ref().ok().map(|s| b3(s.as_bytes()))
    }
}

fn compile(text: &str) -> Result<CompiledRecipe, String> {
    RecipeDecl::from_toml(text)
        .and_then(|d| d.compile())
        .map_err(|r| r.code.as_str().to_owned())
}

fn render_spec(c: &CompiledRecipe) -> String {
    let mut s = format!("id {}\n", c.spec.id().display());
    for (basis, simplex) in c.spec.derived() {
        let total = c
            .spec
            .basis_total(basis)
            .map_or_else(|| "-".to_owned(), |t| t.to_string());
        s.push_str(&format!("basis {basis} total {total}\n"));
        for (slot, f) in simplex.fractions() {
            s.push_str(&format!("  {slot} {f}\n"));
        }
    }
    for (label, bal) in [("nominal", &c.balance_nominal), ("range", &c.balance_range)] {
        if let Some(b) = bal {
            s.push_str(&format!(
                "balance {label} oh {} water {} additional {} acid {} active_h {} required_nco {}\n",
                b.hydroxyl_equivalents,
                b.water_equivalents,
                b.additional_equivalents,
                b.acid_equivalents,
                b.total_active_h_equivalents,
                b.required_nco_equivalents
            ));
        }
    }
    for (label, idx) in [
        ("nominal", &c.achieved_index_nominal),
        ("range", &c.achieved_index_range),
    ] {
        if let Some(i) = idx {
            s.push_str(&format!("achieved_index {label} {}\n", i.value));
        }
    }
    s
}

/// Compute one golden by name.
///
/// # Errors
/// An unknown name.
pub fn compute(name: &str) -> Result<Computed, String> {
    let def = SUITE
        .iter()
        .find(|d| d.name == name)
        .ok_or_else(|| format!("no golden `{name}`"))?;
    let (input, output) = match def.name {
        "pcm-known-answer-spec" => (
            KNOWN_ANSWER.as_bytes().to_vec(),
            compile(KNOWN_ANSWER).map(|c| render_spec(&c)),
        ),
        "pu-network-spec" => (
            NETWORK.as_bytes().to_vec(),
            compile(NETWORK).map(|c| render_spec(&c)),
        ),
        "pcm-overflow-spec" => {
            let text = overflow_recipe();
            let out = compile(&text).map(|c| render_spec(&c));
            (text.into_bytes(), out)
        }
        _ => {
            let files: BTreeMap<String, Vec<u8>> = [
                ("recipes/known-answer.toml", KNOWN_ANSWER),
                ("recipes/network.toml", NETWORK),
            ]
            .into_iter()
            .map(|(p, t)| (p.to_owned(), t.as_bytes().to_vec()))
            .collect();
            let bundle = Bundle::from_files(files).map_err(|e| format!("{e:?}"))?;
            let encoded = bundle.encode();
            (
                encoded.clone(),
                Ok(format!(
                    "spec_hash {}\nencoded {} bytes\n",
                    bundle.spec_hash().to_hex(),
                    encoded.len()
                )),
            )
        }
    };
    Ok(Computed {
        name: def.name,
        owner: def.owner,
        input: b3(&input),
        output,
    })
}

/// Compute the whole suite.
#[must_use]
pub fn suite() -> Vec<Computed> {
    SUITE
        .iter()
        .map(|d| compute(d.name).unwrap_or_else(|e| unreachable!("a SUITE name computes: {e}")))
        .collect()
}

/// The build mode of this binary.
#[must_use]
pub const fn mode() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

/// The digest key of this binary: `<arch>-<os>/<mode>`.
#[must_use]
pub fn current_key() -> String {
    format!(
        "{}-{}/{}",
        std::env::consts::ARCH,
        std::env::consts::OS,
        mode()
    )
}

/// Split a digest key into (platform, mode) and the ISA its platform names.
#[must_use]
pub fn split_key(key: &str) -> Option<(&str, &str, Option<Isa>)> {
    let (platform, mode) = key.split_once('/')?;
    if !MODES.contains(&mode) || platform.is_empty() {
        return None;
    }
    let arch = platform.split('-').next().unwrap_or("");
    Some((platform, mode, Isa::parse(arch)))
}

/// One frozen golden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frozen {
    /// The owner crate.
    pub owner: String,
    /// The replay scope the golden backs.
    pub replay_scope: Scope,
    /// The coupling version.
    pub coupling_version: u64,
    /// Digest per `<arch>-<os>/<mode>`.
    pub digests: BTreeMap<String, String>,
    /// `(version, bead, change)` rows, oldest first.
    pub history: Vec<(u64, String, String)>,
}

/// The couplings registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Couplings {
    /// Frozen goldens by name.
    pub goldens: BTreeMap<String, Frozen>,
    /// Goldens never frozen, with the refusal code their computation raises.
    pub never_frozen: BTreeMap<String, String>,
}

fn obj<'a>(v: &'a Json, what: &str) -> Result<&'a BTreeMap<String, Json>, String> {
    match v {
        Json::Obj(m) => Ok(m),
        _ => Err(format!("{what}: not an object")),
    }
}

fn field<'a>(m: &'a BTreeMap<String, Json>, k: &str, what: &str) -> Result<&'a Json, String> {
    m.get(k).ok_or_else(|| format!("{what}: missing `{k}`"))
}

fn string(v: &Json, what: &str) -> Result<String, String> {
    match v {
        Json::Str(s) => Ok(s.clone()),
        _ => Err(format!("{what}: not a string")),
    }
}

fn int(v: &Json, what: &str) -> Result<u64, String> {
    match v {
        Json::Int(n) => Ok(*n),
        _ => Err(format!("{what}: not an unsigned integer")),
    }
}

fn is_b3(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

impl Couplings {
    /// Parse and validate `fchem-golden-couplings.json`.
    ///
    /// # Errors
    /// Bad JSON or schema; a malformed digest key or value; a history that is empty, not numbered 1, 2, … or whose
    /// last version is not `coupling_version`; an unknown replay scope.
    pub fn parse(text: &str) -> Result<Couplings, String> {
        let root = Json::parse(text)?;
        let root = obj(&root, "root")?;
        if string(field(root, "schema", "root")?, "schema")? != "fchem-golden-couplings-v1" {
            return Err("schema is not `fchem-golden-couplings-v1`".to_owned());
        }
        let mut goldens = BTreeMap::new();
        for (name, g) in obj(field(root, "goldens", "root")?, "goldens")? {
            let w = format!("golden `{name}`");
            let g = obj(g, &w)?;
            let scope_token = string(field(g, "replay_scope", &w)?, &w)?;
            let replay_scope = Scope::parse(&scope_token)
                .ok_or_else(|| format!("{w}: unknown replay scope `{scope_token}`"))?;
            let coupling_version = int(field(g, "coupling_version", &w)?, &w)?;
            let mut digests = BTreeMap::new();
            for (k, v) in obj(field(g, "digests", &w)?, &w)? {
                if split_key(k).is_none() {
                    return Err(format!(
                        "{w}: digest key `{k}` is not `<arch>-<os>/<debug|release>`"
                    ));
                }
                let d = string(v, &w)?;
                if !is_b3(&d) {
                    return Err(format!("{w}: digest `{k}` is not `b3:<hex64>`"));
                }
                digests.insert(k.clone(), d);
            }
            let Json::Arr(rows) = field(g, "history", &w)? else {
                return Err(format!("{w}: history is not an array"));
            };
            let mut history = Vec::new();
            for (i, r) in rows.iter().enumerate() {
                let r = obj(r, &w)?;
                let v = int(field(r, "version", &w)?, &w)?;
                if v != i as u64 + 1 {
                    return Err(format!("{w}: history row {} has version {v}", i + 1));
                }
                history.push((
                    v,
                    string(field(r, "bead", &w)?, &w)?,
                    string(field(r, "change", &w)?, &w)?,
                ));
            }
            if history.last().map(|h| h.0) != Some(coupling_version) {
                return Err(format!(
                    "{w}: coupling_version {coupling_version} has no history row (a bump records why)"
                ));
            }
            goldens.insert(
                name.clone(),
                Frozen {
                    owner: string(field(g, "owner", &w)?, &w)?,
                    replay_scope,
                    coupling_version,
                    digests,
                    history,
                },
            );
        }
        let mut never_frozen = BTreeMap::new();
        if let Some(n) = root.get("never_frozen") {
            for (name, e) in obj(n, "never_frozen")? {
                let e = obj(e, name)?;
                never_frozen.insert(name.clone(), string(field(e, "refusal", name)?, name)?);
            }
        }
        Ok(Couplings {
            goldens,
            never_frozen,
        })
    }
}

/// A CG5-02 finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The golden.
    pub golden: String,
    /// The rule.
    pub rule: &'static str,
    /// What is wrong.
    pub detail: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.rule, self.golden, self.detail)
    }
}

fn finding(golden: &str, rule: &'static str, detail: String) -> Finding {
    Finding {
        golden: golden.to_owned(),
        rule,
        detail,
    }
}

/// Static checks over one registry under `matrix` (see the module docs).
#[must_use]
pub fn check_registry(c: &Couplings, matrix: &IsaMatrix) -> Vec<Finding> {
    let mut out = Vec::new();
    for (name, g) in &c.goldens {
        if c.never_frozen.contains_key(name) {
            out.push(finding(
                name,
                "cg5-02/frozen-refusal",
                "listed both frozen and never frozen".to_owned(),
            ));
        }
        let mut by_platform: BTreeMap<&str, BTreeMap<&str, &str>> = BTreeMap::new();
        for (k, d) in &g.digests {
            if let Some((platform, mode, isa)) = split_key(k) {
                by_platform.entry(platform).or_default().insert(mode, d);
                match isa {
                    Some(i) if matrix.lanes(i) > 0 => {}
                    _ => out.push(finding(
                        name,
                        "cg5-02/unrecorded-lane",
                        format!("digest `{k}` is frozen on an ISA with no recorded lane"),
                    )),
                }
            }
        }
        for isa in matrix.live() {
            for mode in MODES {
                let present = by_platform.iter().any(|(p, m)| {
                    p.starts_with(&format!("{}-", isa.token())) && m.contains_key(mode)
                });
                if !present {
                    out.push(finding(
                        name,
                        "cg5-02/arm-not-frozen",
                        format!("no {}/{mode} digest on a live lane", isa.token()),
                    ));
                }
            }
        }
        for (platform, modes) in &by_platform {
            if let (Some(d), Some(r)) = (modes.get("debug"), modes.get("release"))
                && d != r
            {
                out.push(finding(
                    name,
                    "cg5-02/debug-release-mismatch",
                    format!(
                        "debug and release digests differ on {platform}: fix the reduction; the §45.4 \
                         DeterministicPerIsa downgrade covers an ISA split, not a build-mode split"
                    ),
                ));
            }
        }
        for mode in MODES {
            let ds: Vec<(&str, &str)> = by_platform
                .iter()
                .filter_map(|(p, m)| m.get(mode).map(|d| (*p, *d)))
                .collect();
            if ds.windows(2).any(|w| w[0].1 != w[1].1) {
                out.push(finding(
                    name,
                    "cg5-02/isa-mismatch",
                    format!(
                        "{mode} digests differ across ISAs: downgrade {} to DeterministicPerIsa or fix the reduction \
                         (§45.4)",
                        g.owner
                    ),
                ));
            }
        }
        if g.replay_scope == Scope::CrossIsa && matrix.branch() != Branch::DualIsa {
            out.push(finding(
                name,
                "cg5-02/cross-isa-unshown",
                "replay scope cross-isa without the cross-ISA arm: the single-ISA branch mints no cross-isa claim \
                 (OPEN-SUB-102)"
                    .to_owned(),
            ));
        }
    }
    out.sort();
    out
}

/// Change checks from `base` to `now` (see the module docs).
#[must_use]
pub fn check_change(base: &Couplings, now: &Couplings) -> Vec<Finding> {
    let mut out = Vec::new();
    for (name, b) in &base.goldens {
        let Some(n) = now.goldens.get(name) else {
            out.push(finding(
                name,
                "cg5-02/deleted",
                "a frozen golden was deleted".to_owned(),
            ));
            continue;
        };
        let refrozen = b.digests.iter().any(|(k, d)| n.digests.get(k) != Some(d));
        if n.coupling_version < b.coupling_version {
            out.push(finding(
                name,
                "cg5-02/version-decreased",
                format!(
                    "coupling_version fell from {} to {}",
                    b.coupling_version, n.coupling_version
                ),
            ));
        }
        if refrozen && n.coupling_version <= b.coupling_version {
            out.push(finding(
                name,
                "cg5-02/refrozen-without-bump",
                format!(
                    "a digest changed but coupling_version stayed {} (PD-40): bump it and record why",
                    n.coupling_version
                ),
            ));
        }
        if n.history.len() < b.history.len() || n.history[..b.history.len()] != b.history[..] {
            out.push(finding(
                name,
                "cg5-02/history-rewritten",
                "the bump history must keep every earlier row".to_owned(),
            ));
        }
        if n.replay_scope > b.replay_scope {
            for (other, ob) in &base.goldens {
                let same_owner = ob.owner == b.owner;
                let bumped = now
                    .goldens
                    .get(other)
                    .is_some_and(|on| on.coupling_version > ob.coupling_version);
                if same_owner && !bumped {
                    out.push(finding(
                        other,
                        "cg5-02/promotion-without-refreeze",
                        format!(
                            "{name} promotes {} from {} to {}: every golden of the owner is re-frozen (bumped) in the \
                             same change",
                            b.owner,
                            b.replay_scope.token(),
                            n.replay_scope.token()
                        ),
                    ));
                }
            }
        }
    }
    for name in base.never_frozen.keys() {
        if now.goldens.contains_key(name) {
            out.push(finding(
                name,
                "cg5-02/frozen-refusal",
                "a refused golden was frozen".to_owned(),
            ));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The verdict of one golden at the current key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    /// The frozen digest reproduced.
    Reproduced,
    /// The computation refused with the code `never_frozen` lists (never frozen: correct).
    RefusedAsListed(String),
    /// No digest is frozen for this ISA: an observation against the frozen digest of the same mode on another ISA
    /// (`true` when equal). Never `PASS`.
    Observation(Option<bool>),
    /// A failure.
    Failed(String),
}

impl RunOutcome {
    /// The §56.0 outcome: an observation is `PENDING`, never `PASS`.
    #[must_use]
    pub const fn outcome(&self) -> &'static str {
        match self {
            RunOutcome::Reproduced | RunOutcome::RefusedAsListed(_) => "PASS",
            RunOutcome::Observation(_) => "PENDING",
            RunOutcome::Failed(_) => "FAIL",
        }
    }
}

/// Judge one computed golden at `key` against the registry.
#[must_use]
pub fn check_run(c: &Couplings, computed: &Computed, key: &str) -> RunOutcome {
    match (&computed.output, c.goldens.get(computed.name)) {
        (Err(code), None) => match c.never_frozen.get(computed.name) {
            Some(listed) if listed == code => RunOutcome::RefusedAsListed(code.clone()),
            Some(listed) => RunOutcome::Failed(format!("refused {code}, registry lists {listed}")),
            None => RunOutcome::Failed(format!("refused {code} and not listed under never_frozen")),
        },
        (Err(code), Some(_)) => {
            RunOutcome::Failed(format!("refused {code} but a digest is frozen"))
        }
        (Ok(_), None) => RunOutcome::Failed("computed but not frozen".to_owned()),
        (Ok(_), Some(g)) => {
            let digest = computed.digest().unwrap_or_default();
            match g.digests.get(key) {
                Some(d) if *d == digest => RunOutcome::Reproduced,
                Some(d) => RunOutcome::Failed(format!("{key}: computed {digest}, frozen {d}")),
                None => {
                    let mode = split_key(key).map_or("", |(_, m, _)| m);
                    let other = g
                        .digests
                        .iter()
                        .find(|(k, _)| split_key(k).is_some_and(|(_, m, _)| m == mode))
                        .map(|(_, d)| *d == digest);
                    RunOutcome::Observation(other)
                }
            }
        }
    }
}
