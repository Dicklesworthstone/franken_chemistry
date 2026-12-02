//! The CGR-04 no-promotion lint (BD-023.03; plan §48.10 CGR-04, §47.5 `check-color` row: "numerical APIs return no
//! authority"; FrankenSim's `check-no-promotion` analogue), over rustdoc JSON.
//!
//! **Scope.** Numerical-only packages are the workspace packages that `registries/schedule.toml` places on a layer
//! named in `registries/authority_types.toml` `[numerical_only] layers` (L2 and L3: every rung crate, and the L3
//! Cx-free numerical crates), plus any `[[numerical_package]]` row. With none present (M0) the lint passes on the
//! empty set and never fails for absence. The protocol kernels live inside `fchem-protocol` (L4, not yet created);
//! a module-scoped row for them is OPEN until that crate exists.
//!
//! **Rule.** Every function of such a package that rustdoc reports `public` or `default` (inherent and trait
//! methods, trait declarations) may not return an authority-bearing type, directly or anywhere inside its return
//! type (`Option`, `Result`, `Vec`, tuples, arrays, references, `impl Trait<Item = …>`, `Box<dyn Fn() -> …>`, …),
//! and no associated type it defines may be one. Authority-bearing types are the `[[authority_type]]` rows (by crate
//! and name), every type defined by an `[[authority_crate]]` (every type `fchem-admit` exports), and every foreign
//! type an authority crate re-exports (read from its own document when present). Local and first-party type aliases
//! are resolved.
//!
//! What green does NOT prove: that a returned struct holds no authority inside it (a private
//! `ClaimAdmissionHandle` field is the handle rule's business and allowed by §6.3), that a function outside the
//! numerical scope is honest, or anything about non-function items.

use std::collections::BTreeSet;
use std::path::Path;

use super::rustdoc::{Doc, TypeRef, Universe, inner, visibility};
use crate::json::JsonValue;
use crate::registry_toml::{TomlValue, parse_toml};
use crate::schedule::Schedule;

/// The configuration file, relative to the workspace root.
pub const CONFIG_PATH: &str = "registries/authority_types.toml";

/// The expected `schema`.
pub const SCHEMA: &str = "fchem.authority-types.v1";

/// `registries/authority_types.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AuthorityConfig {
    /// `(crate, type name)` rows, crate names with `-` normalised to `_`.
    pub types: Vec<(String, String)>,
    /// Crates every type of which is authority-bearing (normalised).
    pub crates: Vec<String>,
    /// Schedule layers whose packages are numerical-only.
    pub layers: Vec<String>,
    /// Further numerical-only packages.
    pub packages: Vec<String>,
}

fn norm(c: &str) -> String {
    c.replace('-', "_")
}

impl AuthorityConfig {
    /// Parse the configuration.
    ///
    /// # Errors
    /// A wrong schema, a row missing a field, or no authority type at all.
    pub fn parse(text: &str) -> Result<AuthorityConfig, String> {
        let t = parse_toml(text).map_err(|e| format!("{CONFIG_PATH}: {e}"))?;
        if t.get("schema").and_then(TomlValue::as_str) != Some(SCHEMA) {
            return Err(format!("{CONFIG_PATH}: schema must be `{SCHEMA}`"));
        }
        let rows = |key: &str| -> Vec<&std::collections::BTreeMap<String, TomlValue>> {
            t.get(key)
                .and_then(TomlValue::as_array)
                .unwrap_or(&[])
                .iter()
                .filter_map(TomlValue::as_table)
                .collect()
        };
        let field = |row: &std::collections::BTreeMap<String, TomlValue>, k: &str, what: &str| {
            row.get(k)
                .and_then(TomlValue::as_str)
                .map(str::to_owned)
                .ok_or_else(|| format!("{CONFIG_PATH}: a `{what}` row has no `{k}`"))
        };
        let mut c = AuthorityConfig::default();
        for r in rows("authority_type") {
            let krate = field(r, "crate", "authority_type")?;
            let name = field(r, "name", "authority_type")?;
            let id = field(r, "id", "authority_type")?;
            if id != format!("{krate}::{name}") {
                return Err(format!(
                    "{CONFIG_PATH}: authority_type id `{id}` is not `{krate}::{name}`"
                ));
            }
            c.types.push((norm(&krate), name));
        }
        for r in rows("authority_crate") {
            c.crates.push(norm(&field(r, "crate", "authority_crate")?));
        }
        for r in rows("numerical_package") {
            c.packages.push(field(r, "package", "numerical_package")?);
        }
        c.layers = t
            .get("numerical_only")
            .and_then(TomlValue::as_table)
            .and_then(|n| n.get("layers"))
            .and_then(TomlValue::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        if c.types.is_empty() && c.crates.is_empty() {
            return Err(format!("{CONFIG_PATH}: no authority type or crate"));
        }
        if c.layers.is_empty() {
            return Err(format!("{CONFIG_PATH}: `[numerical_only] layers` is empty"));
        }
        Ok(c)
    }

    /// Read the configuration file.
    ///
    /// # Errors
    /// Unreadable or invalid.
    pub fn load(path: &Path) -> Result<AuthorityConfig, String> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read `{}`: {e}", path.display()))?;
        AuthorityConfig::parse(&text)
    }
}

/// The numerical-only packages among `present`, by the schedule's layers and the configured extras.
#[must_use]
pub fn numerical_packages(
    schedule: &Schedule,
    config: &AuthorityConfig,
    present: &[String],
) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    for c in schedule.rows.iter().flat_map(|r| &r.crates) {
        if config.layers.iter().any(|l| l == c.layer.as_str()) && present.contains(&c.name) {
            out.insert(c.name.clone());
        }
    }
    for p in &config.packages {
        if present.contains(p) {
            out.insert(p.clone());
        }
    }
    out.into_iter().collect()
}

/// The authority-bearing types: configured rows and crates, plus the authority crates' public re-exports of foreign
/// types read from their documents.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuthoritySet {
    types: BTreeSet<(String, String)>,
    crates: BTreeSet<String>,
    reexports: BTreeSet<String>,
}

impl AuthoritySet {
    /// Build from the configuration and any authority crate's document in `u`.
    #[must_use]
    pub fn new(config: &AuthorityConfig, u: &Universe) -> AuthoritySet {
        let mut s = AuthoritySet {
            types: config.types.iter().cloned().collect(),
            crates: config.crates.iter().cloned().collect(),
            reexports: BTreeSet::new(),
        };
        for d in &u.docs {
            if !s.crates.contains(&d.crate_name) {
                continue;
            }
            for (_, item) in d.local_items() {
                if visibility(item) != "public" {
                    continue;
                }
                let Some(("use", payload)) = inner(item) else {
                    continue;
                };
                let Some(id) =
                    payload
                        .as_object()
                        .and_then(|o| o.get("id"))
                        .and_then(|v| match v {
                            JsonValue::Number(n) => Some(n.clone()),
                            _ => None,
                        })
                else {
                    continue;
                };
                if let Some(r) = d.type_ref(&id)
                    && r.krate != d.crate_name
                {
                    s.reexports.insert(r.display());
                }
            }
        }
        s
    }

    /// True when a reached type carries authority.
    #[must_use]
    pub fn matches(&self, r: &TypeRef) -> bool {
        if r.krate.is_empty() {
            return self.types.iter().any(|(_, n)| n == r.name());
        }
        self.types.contains(&(r.krate.clone(), r.name().to_owned()))
            || (self.crates.contains(&r.krate)
                && matches!(
                    r.kind.as_str(),
                    "struct" | "enum" | "union" | "type_alias" | "trait" | "unknown"
                ))
            || self.reexports.contains(&r.display())
    }
}

/// One finding: a numerical-only API returning authority.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PromotionFinding {
    /// The package.
    pub package: String,
    /// The function (or associated type) path.
    pub item: String,
    /// The authority type found.
    pub authority: String,
    /// `file:line`.
    pub span: String,
}

impl std::fmt::Display for PromotionFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[cgr-04/no-promotion] {}: `{}` returns authority-bearing `{}` at {}: numerical-only APIs return no \
             validation authority (CGR-04); return a plain numerical type or an EstimatedDeclaration",
            self.package, self.item, self.authority, self.span
        )
    }
}

/// The display names of a document's methods: `Type::method` / `Trait::method`.
fn owners(d: &Doc) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    for (id, item) in d.local_items() {
        let Some((kind, payload)) = inner(item) else {
            continue;
        };
        let o = payload.as_object();
        let (owner, items) = match kind {
            "impl" => {
                let owner = o
                    .and_then(|o| o.get("for"))
                    .and_then(|t| super::rustdoc::tagged(t))
                    .and_then(|(_, p)| p.as_object())
                    .and_then(|p| p.get("path"))
                    .and_then(JsonValue::as_str)
                    .unwrap_or("impl")
                    .to_owned();
                (owner, o.and_then(|o| o.get("items")))
            }
            "trait" => (
                item.get("name")
                    .and_then(JsonValue::as_str)
                    .unwrap_or(&id)
                    .to_owned(),
                o.and_then(|o| o.get("items")),
            ),
            _ => continue,
        };
        for m in items.and_then(JsonValue::as_array).unwrap_or(&[]) {
            if let JsonValue::Number(n) = m {
                out.insert(n.clone(), owner.clone());
            }
        }
    }
    out
}

/// Lint one numerical-only package's document.
///
/// # Errors
/// A return type the walker refuses (the rule fails closed on it).
pub fn check_package(
    u: &Universe,
    doc: usize,
    auth: &AuthoritySet,
) -> Result<Vec<PromotionFinding>, Vec<String>> {
    let d = &u.docs[doc];
    let owners = owners(d);
    let mut found = Vec::new();
    let mut refusals = Vec::new();
    for (id, item) in d.local_items() {
        if !matches!(visibility(item), "public" | "default") {
            continue;
        }
        let name = item.get("name").and_then(JsonValue::as_str).unwrap_or("?");
        let (ty, label) = match inner(item) {
            Some(("function", f)) => {
                let Some(out) = f
                    .as_object()
                    .and_then(|o| o.get("sig"))
                    .and_then(JsonValue::as_object)
                    .and_then(|s| s.get("output"))
                else {
                    continue;
                };
                (out, "")
            }
            Some(("assoc_type", a)) => {
                let Some(t) = a
                    .as_object()
                    .and_then(|o| o.get("type"))
                    .filter(|t| !matches!(t, JsonValue::Null))
                else {
                    continue;
                };
                (t, " (associated type)")
            }
            _ => continue,
        };
        let path = match owners.get(&id) {
            Some(o) => format!("{}::{o}::{name}", d.crate_name),
            None => d.display_path(&id),
        };
        let mut hits: BTreeSet<String> = BTreeSet::new();
        if let Err(e) = u.visit_type(doc, ty, &mut |r: &TypeRef| {
            if auth.matches(r) {
                hits.insert(r.display());
            }
        }) {
            refusals.push(format!("{}: `{path}`: {e}", d.package));
            continue;
        }
        for h in hits {
            found.push(PromotionFinding {
                package: d.package.clone(),
                item: format!("{path}{label}"),
                authority: h,
                span: Doc::span(item),
            });
        }
    }
    if refusals.is_empty() {
        found.sort();
        Ok(found)
    } else {
        Err(refusals)
    }
}
