//! G-VV-CG5-01: an operation row's replay scope never exceeds its weakest owner's ceiling (BD-062.01; plan §45.5,
//! §48.8 CG5-01, INV-SUB-12; PD-39).
//!
//! Owners are the FrankenSim crates a row names ([`super::rows::owners`]; BD-062.01's [U] default reads an
//! evidence-reference column that no table has yet, BD-604.01). Ceilings come from `registries/determinism_ceilings.toml`
//! (FrankenSim's per-crate determinism at the pinned revision); an owner it does not record has ceiling `none`
//! (fail-closed), so any row above `none` over an unrecorded owner fails. fs-thermochem is capped at `one-host`
//! (plan FACT: FrankenSim `kitchen_claims.rs:74-80`), and the registry reader refuses a higher ceiling for it.
//!
//! Scope order (INV-SUB-12): `none` < `one-host` < `same-isa` < `cross-isa`; a `none` row never exceeds a ceiling. A
//! row is judged at its declared leading token (a would-be `cross-isa` is judged as `cross-isa`, the stricter
//! reading); an unreadable cell reads as `none` and is reported `unreadable` (BD-604.03 owns the typed reader).
//!
//! What green does NOT prove: that a row names every owner it depends on (an unnamed owner is invisible here; the
//! crate's dependency edges are G-SUB-05's), that the recorded ceilings match FrankenSim beyond the pinned revision,
//! or that the declared scope is achieved (CG5-02 runs goldens; CG5-03 lints the code).

use std::collections::BTreeMap;
use std::fmt;

use super::rows::{DetRow, DetSection, Scope};
use crate::gauntlet::toml::{self, Value};

/// The owner the plan caps at `one-host` (FACT).
pub const THERMOCHEM: &str = "fs-thermochem";

/// The per-owner ceiling registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ceilings {
    /// The FrankenSim revision the ceilings were read at.
    pub pin: String,
    /// Owner to (ceiling, source).
    pub owners: BTreeMap<String, (Scope, String)>,
}

impl Ceilings {
    /// Read `registries/determinism_ceilings.toml`: root `schema` and `frankensim_pin`, then `[[owner]]` rows keyed
    /// by `name`, with `ceiling` (a scope token) and `source`.
    ///
    /// # Errors
    /// A parse error, a wrong schema, a missing field, an unknown scope token, an owner not spelled `fs-<name>`, or
    /// fs-thermochem above `one-host`.
    pub fn parse(text: &str) -> Result<Ceilings, String> {
        let doc = toml::parse(text).map_err(|e| e.to_string())?;
        let root = |k: &str| {
            doc.root
                .iter()
                .find(|(n, _)| n == k)
                .and_then(|(_, v)| match v {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .ok_or_else(|| format!("missing root string `{k}`"))
        };
        if root("schema")? != "fchem-determinism-ceilings-v1" {
            return Err("schema is not `fchem-determinism-ceilings-v1`".to_owned());
        }
        let pin = root("frankensim_pin")?;
        let mut owners = BTreeMap::new();
        for t in &doc.tables {
            if !t.array || t.path.as_slice() != ["owner"] {
                return Err(format!("line {}: expected an `[[owner]]` row", t.line));
            }
            let string = |k: &str| {
                t.entries
                    .iter()
                    .find(|(n, _)| n == k)
                    .and_then(|(_, v)| match v {
                        Value::Str(s) => Some(s.clone()),
                        _ => None,
                    })
            };
            let name = string("name")
                .ok_or_else(|| format!("line {}: `[[owner]]` lacks string `name`", t.line))?;
            if !name.starts_with("fs-") || name.len() < 4 {
                return Err(format!(
                    "line {}: owner `{name}` is not a FrankenSim crate name `fs-<name>`",
                    t.line
                ));
            }
            let field = |k: &str| {
                string(k).ok_or_else(|| format!("line {}: `{name}` lacks string `{k}`", t.line))
            };
            let token = field("ceiling")?;
            let scope = Scope::parse(&token)
                .ok_or_else(|| format!("line {}: `{name}`: unknown scope `{token}`", t.line))?;
            if name == THERMOCHEM && scope > Scope::OneHost {
                return Err(format!(
                    "line {}: fs-thermochem is capped at one-host (plan FACT: kitchen_claims.rs:74-80), not {token}",
                    t.line
                ));
            }
            if owners
                .insert(name.clone(), (scope, field("source")?))
                .is_some()
            {
                return Err(format!("line {}: `{name}` listed twice", t.line));
            }
        }
        Ok(Ceilings { pin, owners })
    }

    /// An owner's ceiling: the recorded one, else `none` (fail-closed).
    #[must_use]
    pub fn ceiling(&self, owner: &str) -> Scope {
        self.owners.get(owner).map_or(Scope::None, |(s, _)| *s)
    }

    /// True when the owner is recorded.
    #[must_use]
    pub fn recorded(&self, owner: &str) -> bool {
        self.owners.contains_key(owner)
    }
}

/// One row's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowVerdict {
    /// The crate.
    pub krate: String,
    /// The row's `CONTRACT.md` line.
    pub line: usize,
    /// The row's short operation name.
    pub operation: String,
    /// The scope it is judged at.
    pub scope: Scope,
    /// True when the replay cell is unreadable (read as `none`).
    pub unreadable: bool,
    /// Its owners with their ceilings (`none` for an unrecorded owner).
    pub owners: Vec<(String, Scope, bool)>,
    /// The weakest owner ceiling, if it names any owner.
    pub weakest: Option<Scope>,
}

impl RowVerdict {
    /// True when the scope is at most the weakest owner's ceiling.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.weakest.is_none_or(|w| self.scope <= w)
    }
}

impl fmt::Display for RowVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let owners: Vec<String> = self
            .owners
            .iter()
            .map(|(o, s, rec)| {
                format!(
                    "{o}={}{}",
                    s.token(),
                    if *rec { "" } else { " (unrecorded)" }
                )
            })
            .collect();
        write!(
            f,
            "{} {}/CONTRACT.md:{} `{}`: {}{} over [{}]",
            if self.ok() { "PASS" } else { "FAIL" },
            self.krate,
            self.line,
            self.operation,
            self.scope.token(),
            if self.unreadable {
                " (unreadable, read as none)"
            } else {
                ""
            },
            owners.join(", ")
        )?;
        if !self.ok() {
            write!(
                f,
                ": exceeds the weakest owner's ceiling {} (INV-SUB-12)",
                self.weakest.map_or("-", Scope::token)
            )?;
        }
        Ok(())
    }
}

/// Judge one row.
#[must_use]
pub fn check_row(krate: &str, row: &DetRow, ceilings: &Ceilings) -> RowVerdict {
    let owners: Vec<(String, Scope, bool)> = super::rows::owners(&row.text)
        .into_iter()
        .map(|o| {
            let c = ceilings.ceiling(&o);
            let rec = ceilings.recorded(&o);
            (o, c, rec)
        })
        .collect();
    RowVerdict {
        krate: krate.to_owned(),
        line: row.line,
        operation: row.short_op(),
        scope: row.scope(),
        unreadable: row.declared.is_none(),
        weakest: owners.iter().map(|(_, c, _)| *c).min(),
        owners,
    }
}

/// A crate's CG5-01 verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateVerdict {
    /// The crate.
    pub krate: String,
    /// False when the contract has no `## Determinism class` table (a finding: §45.5 rows are per operation).
    pub has_table: bool,
    /// Per-row verdicts.
    pub rows: Vec<RowVerdict>,
}

impl CrateVerdict {
    /// True when the table exists, has rows, and every row passes.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.has_table && !self.rows.is_empty() && self.rows.iter().all(RowVerdict::ok)
    }
}

/// Judge one crate's section.
#[must_use]
pub fn check_crate(krate: &str, section: &DetSection, ceilings: &Ceilings) -> CrateVerdict {
    CrateVerdict {
        krate: krate.to_owned(),
        has_table: section.present && !section.rows.is_empty(),
        rows: section
            .rows
            .iter()
            .map(|r| check_row(krate, r, ceilings))
            .collect(),
    }
}
