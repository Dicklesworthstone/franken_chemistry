//! `journey.toml` read into a [`JourneySpec`] (BD-064.01; the schema is BD-018.02's, validated in full by
//! `xtask journey --check-schema`). This reader keeps what the run needs and refuses anything it cannot place: an
//! unknown key, a wrong type, a phase or allowed outcome outside the grammar, a duplicate stage name, or a budget past
//! RULE 1.1. Green does NOT prove the schema rules this reader does not repeat (aliases, cadence ids, owning gates,
//! schedule rows): those are `--check-schema`'s.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use fchem_runtime::{Envelope, RULE_1_1};
use fs_blake3::ContentHash;

use super::bundle::Bundle;
use super::{AllowedOutcome, JourneyStage, Phase};
use crate::gauntlet::toml::{self, Value};

/// The `journey.toml` schema version read here.
pub const JOURNEY_SCHEMA: &str = "fchem.journey.v1";

/// The journey's budget (§37.3): a per-run envelope, the journey total, and whether retries are charged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JourneyBudget {
    /// Per stage run.
    pub per_run: Envelope,
    /// Over the whole journey, cumulative over retries and resumes.
    pub journey_total: Envelope,
    /// Retries and resumes are charged to the total (always `true` in BD-018's schema).
    pub retries_charged: bool,
}

/// A journey as the runner sees it (§37.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneySpec {
    /// `J-…` id.
    pub id: String,
    /// The flagship id (data, never a code identifier).
    pub flagship: String,
    /// BLAKE3 over the directory's canonical encoding.
    pub spec_hash: ContentHash,
    /// The stages in run order.
    pub stages: Vec<JourneyStage>,
    /// Task ids.
    pub tasks: Vec<String>,
    /// Null-arm ids (INV-WEDGE-06).
    pub nulls: Vec<String>,
    /// The foils file, if any.
    pub foils: Option<String>,
    /// The budget.
    pub budget: JourneyBudget,
    /// The cadence string.
    pub cadence: String,
    /// Declared profiles (§38.8), in file order; empty when the journey has one implicit profile.
    pub profiles: Vec<String>,
}

/// A refusal to read a journey spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecError(pub String);

impl std::fmt::Display for SpecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "journey.toml: {}", self.0)
    }
}

impl std::error::Error for SpecError {}

fn bad(msg: impl Into<String>) -> SpecError {
    SpecError(msg.into())
}

const ROOT_KEYS: [&str; 11] = [
    "schema_version",
    "profiles",
    "id",
    "aliases",
    "flagship",
    "first_phase",
    "owning_gate",
    "cadence",
    "tasks",
    "nulls",
    "foils",
];
const BUDGET_KEYS: [&str; 7] = [
    "per_run_wall_s",
    "per_run_rss_mib",
    "per_run_cores",
    "journey_total_wall_s",
    "journey_total_rss_mib",
    "journey_total_cores",
    "retries_charged",
];
const STAGE_KEYS: [&str; 8] = [
    "name",
    "owner_crate",
    "first_phase",
    "inputs",
    "produces",
    "known_answer",
    "allowed",
    "profile_refusals",
];

struct Fields<'a> {
    what: String,
    entries: BTreeMap<&'a str, &'a Value>,
}

impl<'a> Fields<'a> {
    fn new(
        what: String,
        entries: &'a [(String, Value)],
        known: &[&str],
    ) -> Result<Self, SpecError> {
        let mut map = BTreeMap::new();
        for (k, v) in entries {
            if !known.contains(&k.as_str()) {
                return Err(bad(format!("{what}: unknown key `{k}`")));
            }
            map.insert(k.as_str(), v);
        }
        Ok(Fields { what, entries: map })
    }

    fn opt_str(&self, key: &str) -> Result<Option<String>, SpecError> {
        match self.entries.get(key) {
            None => Ok(None),
            Some(Value::Str(s)) => Ok(Some(s.clone())),
            Some(_) => Err(bad(format!("{}: `{key}` must be a string", self.what))),
        }
    }

    fn str(&self, key: &str) -> Result<String, SpecError> {
        self.opt_str(key)?
            .ok_or_else(|| bad(format!("{}: missing `{key}`", self.what)))
    }

    fn strs(&self, key: &str) -> Result<Vec<String>, SpecError> {
        match self.entries.get(key) {
            None => Ok(Vec::new()),
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| match v {
                    Value::Str(s) => Ok(s.clone()),
                    _ => Err(bad(format!("{}: `{key}` must hold strings", self.what))),
                })
                .collect(),
            Some(_) => Err(bad(format!("{}: `{key}` must be an array", self.what))),
        }
    }

    fn uint(&self, key: &str) -> Result<u64, SpecError> {
        match self.entries.get(key) {
            Some(Value::Int(n)) if *n > 0 => Ok(n.unsigned_abs()),
            Some(_) => Err(bad(format!(
                "{}: `{key}` must be a positive integer",
                self.what
            ))),
            None => Err(bad(format!("{}: missing `{key}`", self.what))),
        }
    }

    fn phase(&self, key: &str) -> Result<Phase, SpecError> {
        let text = self.str(key)?;
        Phase::parse(&text)
            .ok_or_else(|| bad(format!("{}: `{key}` = `{text}` is not M0…M6", self.what)))
    }
}

fn envelope(wall_s: u64, rss_mib: u64, cores: u64, what: &str) -> Result<Envelope, SpecError> {
    let env = Envelope {
        mem_bytes: rss_mib.saturating_mul(1 << 20),
        cores: u16::try_from(cores).map_err(|_| bad(format!("{what}: cores out of range")))?,
        wall: Duration::from_secs(wall_s),
    };
    if !env.fits_within(&RULE_1_1) {
        return Err(bad(format!(
            "{what} exceeds RULE 1.1 (16 GiB, 8 cores, 3600 s)"
        )));
    }
    Ok(env)
}

fn allowed(value: &Value, stage: &str) -> Result<BTreeMap<Phase, Vec<AllowedOutcome>>, SpecError> {
    let Value::Table(rows) = value else {
        return Err(bad(format!(
            "stage `{stage}`: `allowed` must be an inline table"
        )));
    };
    let mut out = BTreeMap::new();
    for (phase, list) in rows {
        let p = Phase::parse(phase)
            .ok_or_else(|| bad(format!("stage `{stage}`: allowed phase `{phase}`")))?;
        let Value::Array(items) = list else {
            return Err(bad(format!(
                "stage `{stage}`: allowed.{phase} must be an array"
            )));
        };
        let mut outcomes = Vec::new();
        for item in items {
            let parsed = match item {
                Value::Str(s) => AllowedOutcome::parse(s),
                _ => None,
            };
            outcomes.push(
                parsed.ok_or_else(|| {
                    bad(format!("stage `{stage}`: allowed.{phase} entry {item:?}"))
                })?,
            );
        }
        out.insert(p, outcomes);
    }
    Ok(out)
}

/// `{ <profile> = { <phase> = ["Refused(<code>)", …] } }`. Only refusals: a profile never gains `Evaluated` this way.
fn profile_refusals(
    value: &Value,
    stage: &str,
) -> Result<BTreeMap<String, BTreeMap<Phase, Vec<AllowedOutcome>>>, SpecError> {
    let Value::Table(rows) = value else {
        return Err(bad(format!(
            "stage `{stage}`: `profile_refusals` must be an inline table"
        )));
    };
    let mut out = BTreeMap::new();
    for (profile, phases) in rows {
        let own = allowed(phases, stage)?;
        let only_refusals = |list: &Vec<AllowedOutcome>| {
            !list.is_empty() && list.iter().all(|o| matches!(o, AllowedOutcome::Refused(_)))
        };
        if own.is_empty() || !own.values().all(only_refusals) {
            return Err(bad(format!(
                "stage `{stage}`: profile_refusals.{profile} must list refusals, and nothing else"
            )));
        }
        out.insert(profile.clone(), own);
    }
    Ok(out)
}

/// Check only the outer task reference. Its clauses belong to the stage
/// that interprets the requirement, and some stages first run after M0.
fn task_header(text: &str) -> Option<&str> {
    fn skip(mut rest: &str) -> &str {
        loop {
            rest = rest.trim_start();
            if !rest.starts_with(';') {
                return rest;
            }
            rest = rest.split_once('\n').map_or("", |(_, next)| next);
        }
    }
    fn word(rest: &str) -> (&str, &str) {
        let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ';' | '"'));
        rest.split_at(end.unwrap_or(rest.len()))
    }
    let (kind, rest) = word(skip(skip(text).strip_prefix('(')?));
    let (id, body) = word(skip(rest));
    (kind == "task" && !id.is_empty() && skip(body).starts_with('(')).then_some(id)
}

/// The bundle supplies the evidence named by the declaration, even when a stage
/// is not scheduled yet. Executing the nulls and foils belongs to the arena.
fn control_ids(
    bundle: &Bundle,
    file: &str,
    kind: &str,
    schema: &str,
    journey: &str,
) -> Result<BTreeSet<String>, SpecError> {
    let invalid = |why: &str| bad(format!("INV-WEDGE-06: {file}: {why}"));
    let bytes = bundle.file(file).ok_or_else(|| invalid("missing file"))?;
    let text = std::str::from_utf8(bytes).map_err(|_| invalid("not UTF-8"))?;
    let doc = toml::parse(text).map_err(|e| invalid(&e.to_string()))?;
    for (key, expected) in [("schema_version", schema), ("journey_id", journey)] {
        if !doc
            .root
            .iter()
            .any(|(k, v)| k == key && matches!(v, Value::Str(s) if s == expected))
        {
            return Err(invalid(&format!("expected {key} = {expected:?}")));
        }
    }
    let mut ids = BTreeSet::new();
    for table in doc.tables.iter().filter(|t| t.array && t.path == [kind]) {
        let Some((_, Value::Str(id))) = table.entries.iter().find(|(k, _)| k == "id") else {
            return Err(invalid(&format!("[[{kind}]] needs an id")));
        };
        if id.is_empty() || id.trim() != id || !ids.insert(id.clone()) {
            return Err(invalid(&format!("invalid or repeated {kind} id {id:?}")));
        }
    }
    if ids.is_empty() {
        return Err(invalid(&format!("no [[{kind}]] entries")));
    }
    Ok(ids)
}

impl JourneySpec {
    fn check_declarations(&self, bundle: &Bundle) -> Result<(), SpecError> {
        let budget = &self.budget;
        if !budget.retries_charged {
            return Err(bad("budget.retries_charged must be true (RULE 1.1)"));
        }
        if budget.per_run.wall > budget.journey_total.wall {
            return Err(bad("budget.per_run_wall_s exceeds journey_total_wall_s"));
        }
        if budget.per_run.mem_bytes > budget.journey_total.mem_bytes {
            return Err(bad("budget.per_run_rss_mib exceeds journey_total_rss_mib"));
        }
        if budget.per_run.cores > budget.journey_total.cores {
            return Err(bad("budget.per_run_cores exceeds journey_total_cores"));
        }
        if self.stages.is_empty() {
            return Err(bad("missing [[stages]]"));
        }
        for stage in &self.stages {
            if stage.name.trim().is_empty() || stage.owner_crate.trim().is_empty() {
                return Err(bad(format!(
                    "stage {:?} needs a name and an owner_crate",
                    stage.name
                )));
            }
        }
        let mut seen = BTreeSet::new();
        if self.tasks.is_empty()
            || self
                .tasks
                .iter()
                .any(|task| task.trim().is_empty() || !seen.insert(task))
        {
            return Err(bad(
                "tasks must name at least one task, without blanks or duplicates",
            ));
        }
        for task in &self.tasks {
            let path = format!("tasks/{task}.req");
            let declared = bundle
                .file(&path)
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .and_then(task_header);
            if task.contains(['/', '\\']) || declared != Some(task.as_str()) {
                return Err(bad(format!("{path} must declare task {task:?}")));
            }
        }
        Ok(())
    }

    fn check_controls(&self, bundle: &Bundle) -> Result<(), SpecError> {
        let required = self.stages.iter().any(|stage| {
            !stage.profile_refusals.is_empty()
                || stage
                    .allowed
                    .values()
                    .flatten()
                    .any(|a| !matches!(a, AllowedOutcome::Indeterminate))
        });
        if !required {
            return Ok(());
        }
        let Some(foils) = self.foils.as_deref().filter(|s| !s.trim().is_empty()) else {
            return Err(bad("INV-WEDGE-06: missing foil set"));
        };
        if self.nulls.is_empty() {
            return Err(bad("INV-WEDGE-06: missing null arms"));
        }
        let mut ids = control_ids(
            bundle,
            "nulls.toml",
            "null_arm",
            "fchem.journey-nulls.v1",
            &self.id,
        )?;
        for id in &self.nulls {
            if !ids.remove(id) {
                return Err(bad(format!(
                    "INV-WEDGE-06: undefined or repeated null arm {id:?}"
                )));
            }
        }
        control_ids(bundle, foils, "foil", "fchem.journey-foils.v1", &self.id)?;
        Ok(())
    }

    /// Read `journey.toml` from `bundle`; `spec_hash` is the bundle's.
    pub fn from_bundle(bundle: &Bundle) -> Result<JourneySpec, SpecError> {
        let bytes = bundle
            .file("journey.toml")
            .ok_or_else(|| bad("the bundle has no journey.toml"))?;
        let text = std::str::from_utf8(bytes).map_err(|_| bad("not UTF-8"))?;
        let doc = toml::parse(text).map_err(|e| bad(e.to_string()))?;
        let root = Fields::new("root".into(), &doc.root, &ROOT_KEYS)?;
        let schema = root.str("schema_version")?;
        if schema != JOURNEY_SCHEMA {
            return Err(bad(format!(
                "schema_version `{schema}` is not `{JOURNEY_SCHEMA}`"
            )));
        }
        if root.entries.contains_key("first_phase") {
            root.phase("first_phase")?;
        }
        let mut budget = None;
        let mut stages: Vec<JourneyStage> = Vec::new();
        for block in &doc.tables {
            match (block.path.as_slice(), block.array) {
                ([name], false) if name == "budget" => {
                    let f = Fields::new("[budget]".into(), &block.entries, &BUDGET_KEYS)?;
                    let retries = match f.entries.get("retries_charged") {
                        Some(Value::Bool(b)) => *b,
                        _ => return Err(bad("[budget]: `retries_charged` must be a boolean")),
                    };
                    budget = Some(JourneyBudget {
                        per_run: envelope(
                            f.uint("per_run_wall_s")?,
                            f.uint("per_run_rss_mib")?,
                            f.uint("per_run_cores")?,
                            "per-run budget",
                        )?,
                        journey_total: envelope(
                            f.uint("journey_total_wall_s")?,
                            f.uint("journey_total_rss_mib")?,
                            f.uint("journey_total_cores")?,
                            "journey total budget",
                        )?,
                        retries_charged: retries,
                    });
                }
                ([name], true) if name == "stages" => {
                    let f = Fields::new(
                        format!("stage {}", stages.len() + 1),
                        &block.entries,
                        &STAGE_KEYS,
                    )?;
                    let stage_name = f.str("name")?;
                    let allowed = match f.entries.get("allowed") {
                        Some(v) => allowed(v, &stage_name)?,
                        None => {
                            return Err(bad(format!("stage `{stage_name}`: missing `allowed`")));
                        }
                    };
                    let profile_refusals = match f.entries.get("profile_refusals") {
                        Some(v) => profile_refusals(v, &stage_name)?,
                        None => BTreeMap::new(),
                    };
                    if stages.iter().any(|s| s.name == stage_name) {
                        return Err(bad(format!("duplicate stage `{stage_name}`")));
                    }
                    stages.push(JourneyStage {
                        owner_crate: f.str("owner_crate")?,
                        first_phase: f.phase("first_phase")?,
                        inputs: f.strs("inputs")?,
                        produces: f.strs("produces")?,
                        known_answer: f.opt_str("known_answer")?,
                        allowed,
                        profile_refusals,
                        name: stage_name,
                    });
                }
                _ => {
                    return Err(bad(format!(
                        "line {}: unexpected table [{}]",
                        block.line,
                        block.path.join(".")
                    )));
                }
            }
        }
        let produced: BTreeSet<&str> = stages
            .iter()
            .flat_map(|s| s.produces.iter().map(String::as_str))
            .collect();
        if produced.len() != stages.iter().map(|s| s.produces.len()).sum::<usize>() {
            return Err(bad("two stages produce the same key"));
        }
        let profiles = root.strs("profiles")?;
        let mut seen = BTreeSet::new();
        for p in &profiles {
            let kebab = !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                && !p.starts_with('-')
                && !p.ends_with('-');
            if !kebab || !seen.insert(p.as_str()) {
                return Err(bad(format!(
                    "`profiles`: `{p}` is not a unique kebab-case name"
                )));
            }
        }
        for stage in &stages {
            if let Some(p) = stage
                .profile_refusals
                .keys()
                .find(|p| !profiles.contains(p))
            {
                return Err(bad(format!(
                    "stage `{}`: profile_refusals names `{p}`, which `profiles` does not declare",
                    stage.name
                )));
            }
        }
        let spec = JourneySpec {
            id: root.str("id")?,
            profiles,
            flagship: root.str("flagship")?,
            spec_hash: bundle.spec_hash(),
            tasks: root.strs("tasks")?,
            nulls: root.strs("nulls")?,
            foils: root.opt_str("foils")?,
            cadence: root.str("cadence")?,
            budget: budget.ok_or_else(|| bad("missing [budget]"))?,
            stages,
        };
        spec.check_declarations(bundle)?;
        spec.check_controls(bundle)?;
        Ok(spec)
    }
}
