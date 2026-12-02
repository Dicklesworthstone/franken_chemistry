//! Rustdoc JSON for `check-color`'s handle rule and the CGR-04 no-promotion lint (BD-023.02, BD-023.03: "public
//! signatures come from rustdoc JSON", "struct fields, private ones included, from rustdoc JSON").
//!
//! [`generate`] runs `cargo rustdoc -p <package> --lib --locked` through plain `cargo` (the rch shim, which runs
//! rustdoc locally) with `--output-format json --document-private-items --document-hidden-items`, enabling every
//! feature of the package that pulls in no optional dependency. [`Doc::parse`] refuses a format version it was not
//! verified against, a document without private items, and a struct or enum with stripped fields or variants: the
//! rules fail closed rather than read a partial surface. [`Universe::visit_type`] walks a type through every
//! container (generic arguments, tuples, arrays, slices, references, pointers, `impl`/`dyn` bounds and their
//! associated-type bindings, function pointers) and resolves type aliases through the defining crate's document.
//!
//! What it does NOT see: items behind a `cfg` other than the enabled features (another target OS, `test`, an
//! optional-dependency feature), and the contents of aliases defined in crates with no document here (except that
//! an `fs-evidence` alias refuses, as it could name an authority type).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::json::{JsonValue, parse_json};
use crate::registry_toml::{TomlValue, parse_toml};

/// Rustdoc JSON format versions the reader was verified against (nightly-2026-08-31 writes 61). Another version
/// refuses until its layout is checked.
pub const SUPPORTED_FORMAT_VERSIONS: &[u64] = &[61];

/// Crates whose type aliases must resolve (they could alias an authority type); an alias from one with no document
/// here refuses.
pub const MUST_RESOLVE_ALIASES: &[&str] = &["fs_evidence"];

type Obj = BTreeMap<String, JsonValue>;

/// A type a walk reached: its defining crate, canonical path and rustdoc kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TypeRef {
    /// The defining crate (`fs_evidence`), or empty when rustdoc gave no path entry.
    pub krate: String,
    /// The canonical path, crate first (`["fs_evidence", "admitted", "AdmittedColor"]`).
    pub path: Vec<String>,
    /// `struct`, `enum`, `union`, `type_alias`, `trait`, … (or `unknown`).
    pub kind: String,
}

impl TypeRef {
    /// The last path segment.
    #[must_use]
    pub fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }

    /// `crate::…::Name`.
    #[must_use]
    pub fn display(&self) -> String {
        self.path.join("::")
    }
}

/// One crate's rustdoc JSON document.
#[derive(Debug, Clone)]
pub struct Doc {
    /// The package it documents (the key every verdict uses).
    pub package: String,
    /// The crate name (the root module).
    pub crate_name: String,
    /// The document's format version.
    pub format_version: u64,
    root: JsonValue,
}

fn obj<'a>(v: &'a JsonValue, what: &str) -> Result<&'a Obj, String> {
    v.as_object()
        .ok_or_else(|| format!("rustdoc JSON: `{what}` is not an object"))
}

fn id_key(v: &JsonValue) -> Option<String> {
    match v {
        JsonValue::Number(n) => Some(n.clone()),
        JsonValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// The single key of an externally tagged rustdoc enum value, and its payload.
pub(crate) fn tagged(v: &JsonValue) -> Option<(&str, &JsonValue)> {
    match v {
        JsonValue::Object(o) if o.len() == 1 => o.iter().next().map(|(k, v)| (k.as_str(), v)),
        _ => None,
    }
}

impl Doc {
    /// Parse and validate a document for `package`.
    ///
    /// # Errors
    /// Malformed JSON, an unverified format version, a document without private items, or no root module.
    pub fn parse(package: &str, text: &str) -> Result<Doc, String> {
        let root = parse_json(text).map_err(|e| format!("rustdoc JSON for `{package}`: {e}"))?;
        let o = obj(&root, "root")?;
        let fv = o
            .get("format_version")
            .and_then(JsonValue::as_u64)
            .ok_or_else(|| format!("rustdoc JSON for `{package}`: no `format_version`"))?;
        if !SUPPORTED_FORMAT_VERSIONS.contains(&fv) {
            return Err(format!(
                "rustdoc JSON for `{package}`: format_version {fv} is not one the reader was verified against \
                 ({SUPPORTED_FORMAT_VERSIONS:?}); check the layout and extend the list"
            ));
        }
        if !matches!(o.get("includes_private"), Some(JsonValue::Bool(true))) {
            return Err(format!(
                "rustdoc JSON for `{package}` was built without --document-private-items"
            ));
        }
        let root_id = o
            .get("root")
            .and_then(id_key)
            .ok_or("rustdoc JSON: no `root`")?;
        let index = obj(o.get("index").ok_or("rustdoc JSON: no `index`")?, "index")?;
        let crate_name = index
            .get(&root_id)
            .and_then(JsonValue::as_object)
            .and_then(|m| m.get("name"))
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("rustdoc JSON for `{package}`: root module missing"))?
            .to_owned();
        for key in ["paths", "external_crates"] {
            obj(
                o.get(key)
                    .ok_or_else(|| format!("rustdoc JSON: no `{key}`"))?,
                key,
            )?;
        }
        Ok(Doc {
            package: package.to_owned(),
            crate_name,
            format_version: fv,
            root,
        })
    }

    fn top(&self, key: &str) -> &Obj {
        // Checked present by `parse`.
        self.root
            .as_object()
            .and_then(|o| o.get(key))
            .and_then(JsonValue::as_object)
            .expect("validated in Doc::parse")
    }

    /// Every item id defined in this crate (crate id 0), sorted numerically.
    #[must_use]
    pub fn local_items(&self) -> Vec<(String, &Obj)> {
        let mut out: Vec<(String, &Obj)> = self
            .top("index")
            .iter()
            .filter_map(|(k, v)| v.as_object().map(|o| (k.clone(), o)))
            .filter(|(_, o)| o.get("crate_id").and_then(JsonValue::as_u64) == Some(0))
            .collect();
        out.sort_by_key(|(k, _)| k.parse::<u64>().unwrap_or(u64::MAX));
        out
    }

    /// An item by id.
    #[must_use]
    pub fn item(&self, id: &str) -> Option<&Obj> {
        self.top("index").get(id).and_then(JsonValue::as_object)
    }

    fn crate_name_of(&self, crate_id: u64) -> String {
        if crate_id == 0 {
            return self.crate_name.clone();
        }
        self.top("external_crates")
            .get(&crate_id.to_string())
            .and_then(JsonValue::as_object)
            .and_then(|o| o.get("name"))
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .to_owned()
    }

    /// The canonical reference for an id: the `paths` entry, else a local index item, else `None`.
    #[must_use]
    pub fn type_ref(&self, id: &str) -> Option<TypeRef> {
        if let Some(p) = self.top("paths").get(id).and_then(JsonValue::as_object) {
            let crate_id = p
                .get("crate_id")
                .and_then(JsonValue::as_u64)
                .unwrap_or(u64::MAX);
            let path: Vec<String> = p
                .get("path")
                .and_then(JsonValue::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let kind = p
                .get("kind")
                .and_then(JsonValue::as_str)
                .unwrap_or("unknown")
                .to_owned();
            return Some(TypeRef {
                krate: self.crate_name_of(crate_id),
                path,
                kind,
            });
        }
        let it = self.item(id)?;
        let name = it
            .get("name")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .to_owned();
        let kind = it
            .get("inner")
            .and_then(tagged)
            .map_or("unknown", |(k, _)| k)
            .to_owned();
        let crate_id = it
            .get("crate_id")
            .and_then(JsonValue::as_u64)
            .unwrap_or(u64::MAX);
        Some(TypeRef {
            krate: self.crate_name_of(crate_id),
            path: vec![self.crate_name_of(crate_id), name],
            kind,
        })
    }

    /// `crate::path` → local type-alias id, from this crate's `paths`.
    fn local_aliases(&self) -> BTreeMap<String, String> {
        self.top("paths")
            .iter()
            .filter_map(|(id, p)| {
                let p = p.as_object()?;
                (p.get("crate_id").and_then(JsonValue::as_u64) == Some(0)
                    && p.get("kind").and_then(JsonValue::as_str) == Some("type_alias"))
                .then(|| {
                    let path: Vec<&str> = p
                        .get("path")
                        .and_then(JsonValue::as_array)
                        .map(|a| a.iter().filter_map(JsonValue::as_str).collect())
                        .unwrap_or_default();
                    (path.join("::"), id.clone())
                })
            })
            .collect()
    }

    /// `file:line` of an item's span, if any.
    #[must_use]
    pub fn span(item: &Obj) -> String {
        let Some(s) = item.get("span").and_then(JsonValue::as_object) else {
            return String::new();
        };
        let file = s.get("filename").and_then(JsonValue::as_str).unwrap_or("");
        let line = s
            .get("begin")
            .and_then(JsonValue::as_array)
            .and_then(|a| a.first())
            .and_then(JsonValue::as_u64)
            .unwrap_or(0);
        format!("{file}:{line}")
    }

    /// The display path of a local item: its `paths` entry, else its name.
    #[must_use]
    pub fn display_path(&self, id: &str) -> String {
        self.type_ref(id)
            .map_or_else(|| id.to_owned(), |r| r.display())
    }
}

/// An item's visibility as a word: `public`, `default` (enum fields, trait items), `crate` or `restricted`.
#[must_use]
pub fn visibility(item: &Obj) -> &'static str {
    match item.get("visibility") {
        Some(JsonValue::String(s)) if s == "public" => "public",
        Some(JsonValue::String(s)) if s == "default" => "default",
        Some(JsonValue::String(_)) => "crate",
        _ => "restricted",
    }
}

/// The inner payload of an item: `(kind, payload)`.
#[must_use]
pub fn inner(item: &Obj) -> Option<(&str, &JsonValue)> {
    item.get("inner").and_then(tagged)
}

/// Every document, with cross-crate alias resolution.
#[derive(Debug, Clone, Default)]
pub struct Universe {
    /// The documents.
    pub docs: Vec<Doc>,
    by_crate: BTreeMap<String, usize>,
    aliases: Vec<BTreeMap<String, String>>,
}

impl Universe {
    /// Build from documents.
    #[must_use]
    pub fn new(docs: Vec<Doc>) -> Universe {
        let by_crate = docs
            .iter()
            .enumerate()
            .map(|(i, d)| (d.crate_name.clone(), i))
            .collect();
        let aliases = docs.iter().map(Doc::local_aliases).collect();
        Universe {
            docs,
            by_crate,
            aliases,
        }
    }

    /// The document of a package.
    #[must_use]
    pub fn doc_of(&self, package: &str) -> Option<usize> {
        self.docs.iter().position(|d| d.package == package)
    }

    /// Walk a type, calling `f` on every named type reached (aliases are reported, then resolved).
    ///
    /// # Errors
    /// A type form the reader does not know, or an alias that must resolve but cannot.
    pub fn visit_type(
        &self,
        doc: usize,
        ty: &JsonValue,
        f: &mut dyn FnMut(&TypeRef),
    ) -> Result<(), String> {
        self.visit(doc, ty, f, 0)
    }

    fn visit(
        &self,
        doc: usize,
        ty: &JsonValue,
        f: &mut dyn FnMut(&TypeRef),
        depth: usize,
    ) -> Result<(), String> {
        if depth > 64 {
            return Err("rustdoc type nesting deeper than 64 (alias cycle?)".to_owned());
        }
        if matches!(ty, JsonValue::String(s) if s == "infer") || matches!(ty, JsonValue::Null) {
            return Ok(());
        }
        let Some((kind, v)) = tagged(ty) else {
            return Err(format!("unsupported rustdoc type value {ty:?}"));
        };
        let d = depth + 1;
        match kind {
            "resolved_path" => self.path(doc, v, f, d),
            "dyn_trait" => {
                for t in v
                    .as_object()
                    .and_then(|o| o.get("traits"))
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[])
                {
                    if let Some(tr) = t.as_object().and_then(|o| o.get("trait")) {
                        self.path(doc, tr, f, d)?;
                    }
                }
                Ok(())
            }
            "impl_trait" => self.bounds(doc, v, f, d),
            "generic" | "primitive" => Ok(()),
            "function_pointer" => {
                let sig = v
                    .as_object()
                    .and_then(|o| o.get("sig"))
                    .ok_or("function_pointer without sig")?;
                self.sig(doc, sig, f, d)
            }
            "tuple" => {
                for t in v.as_array().unwrap_or(&[]) {
                    self.visit(doc, t, f, d)?;
                }
                Ok(())
            }
            "slice" => self.visit(doc, v, f, d),
            "array" | "pat" | "raw_pointer" | "borrowed_ref" => {
                let t = v
                    .as_object()
                    .and_then(|o| o.get("type"))
                    .ok_or_else(|| format!("{kind} without type"))?;
                self.visit(doc, t, f, d)
            }
            "qualified_path" => {
                let o = v.as_object().ok_or("qualified_path payload")?;
                if let Some(t) = o.get("self_type") {
                    self.visit(doc, t, f, d)?;
                }
                if let Some(tr) = o.get("trait").filter(|t| !matches!(t, JsonValue::Null)) {
                    self.path(doc, tr, f, d)?;
                }
                if let Some(a) = o.get("args").filter(|t| !matches!(t, JsonValue::Null)) {
                    self.args(doc, a, f, d)?;
                }
                Ok(())
            }
            other => Err(format!("unsupported rustdoc type form `{other}`")),
        }
    }

    fn sig(
        &self,
        doc: usize,
        sig: &JsonValue,
        f: &mut dyn FnMut(&TypeRef),
        d: usize,
    ) -> Result<(), String> {
        let o = sig.as_object().ok_or("sig payload")?;
        for inp in o.get("inputs").and_then(JsonValue::as_array).unwrap_or(&[]) {
            if let Some(t) = inp.as_array().and_then(|p| p.get(1)) {
                self.visit(doc, t, f, d)?;
            }
        }
        if let Some(out) = o.get("output") {
            self.visit(doc, out, f, d)?;
        }
        Ok(())
    }

    fn bounds(
        &self,
        doc: usize,
        v: &JsonValue,
        f: &mut dyn FnMut(&TypeRef),
        d: usize,
    ) -> Result<(), String> {
        for b in v.as_array().unwrap_or(&[]) {
            if let Some(("trait_bound", tb)) = tagged(b)
                && let Some(tr) = tb.as_object().and_then(|o| o.get("trait"))
            {
                self.path(doc, tr, f, d)?;
            }
        }
        Ok(())
    }

    fn args(
        &self,
        doc: usize,
        a: &JsonValue,
        f: &mut dyn FnMut(&TypeRef),
        d: usize,
    ) -> Result<(), String> {
        let Some((kind, v)) = tagged(a) else {
            return Err(format!("unsupported generic args {a:?}"));
        };
        let o = v.as_object();
        match kind {
            "angle_bracketed" => {
                for arg in o
                    .and_then(|o| o.get("args"))
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[])
                {
                    if let Some(("type", t)) = tagged(arg) {
                        self.visit(doc, t, f, d)?;
                    }
                }
                for c in o
                    .and_then(|o| o.get("constraints"))
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[])
                {
                    let Some(c) = c.as_object() else { continue };
                    if let Some(a) = c.get("args").filter(|t| !matches!(t, JsonValue::Null)) {
                        self.args(doc, a, f, d)?;
                    }
                    match c.get("binding").and_then(tagged) {
                        Some(("equality", eq)) => {
                            if let Some(("type", t)) = tagged(eq) {
                                self.visit(doc, t, f, d)?;
                            }
                        }
                        Some(("constraint", bs)) => self.bounds(doc, bs, f, d)?,
                        _ => {}
                    }
                }
                Ok(())
            }
            "parenthesized" => {
                for t in o
                    .and_then(|o| o.get("inputs"))
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[])
                {
                    self.visit(doc, t, f, d)?;
                }
                if let Some(out) = o.and_then(|o| o.get("output")) {
                    self.visit(doc, out, f, d)?;
                }
                Ok(())
            }
            "return_type_notation" => Ok(()),
            other => Err(format!("unsupported generic args form `{other}`")),
        }
    }

    fn path(
        &self,
        doc: usize,
        p: &JsonValue,
        f: &mut dyn FnMut(&TypeRef),
        d: usize,
    ) -> Result<(), String> {
        let o = p.as_object().ok_or("path payload")?;
        let text = o.get("path").and_then(JsonValue::as_str).unwrap_or("");
        let id = o.get("id").and_then(id_key);
        let r = id
            .as_deref()
            .and_then(|id| self.docs[doc].type_ref(id))
            .unwrap_or_else(|| TypeRef {
                krate: String::new(),
                path: text.split("::").map(str::to_owned).collect(),
                kind: "unknown".to_owned(),
            });
        f(&r);
        if r.kind == "type_alias" {
            self.alias(doc, id.as_deref(), &r, f, d)?;
        }
        if let Some(a) = o.get("args").filter(|t| !matches!(t, JsonValue::Null)) {
            self.args(doc, a, f, d)?;
        }
        Ok(())
    }

    fn alias(
        &self,
        doc: usize,
        id: Option<&str>,
        r: &TypeRef,
        f: &mut dyn FnMut(&TypeRef),
        d: usize,
    ) -> Result<(), String> {
        let target = |di: usize, aid: &str| -> Option<JsonValue> {
            let it = self.docs[di].item(aid)?;
            let (k, v) = inner(it)?;
            (k == "type_alias").then(|| v.as_object()?.get("type").cloned())?
        };
        if r.krate == self.docs[doc].crate_name
            && let Some(t) = id.and_then(|id| target(doc, id))
        {
            return self.visit(doc, &t, f, d);
        }
        if let Some(&di) = self.by_crate.get(&r.krate)
            && let Some(aid) = self.aliases[di].get(&r.display())
            && let Some(t) = target(di, aid)
        {
            return self.visit(di, &t, f, d);
        }
        if MUST_RESOLVE_ALIASES.contains(&r.krate.as_str()) {
            return Err(format!(
                "type alias `{}` cannot be resolved (no rustdoc document for `{}`); it could name an authority type",
                r.display(),
                r.krate
            ));
        }
        Ok(())
    }

    /// Render a type for messages (best effort, canonical paths; never fails).
    #[must_use]
    pub fn render(&self, doc: usize, ty: &JsonValue) -> String {
        let d = &self.docs[doc];
        let path = |p: &JsonValue| -> String {
            let o = p.as_object();
            let id = o.and_then(|o| o.get("id")).and_then(id_key);
            let name = id
                .as_deref()
                .and_then(|id| d.type_ref(id))
                .map(|r| r.display())
                .or_else(|| {
                    o.and_then(|o| o.get("path"))
                        .and_then(JsonValue::as_str)
                        .map(str::to_owned)
                })
                .unwrap_or_default();
            let args = o.and_then(|o| o.get("args")).and_then(tagged);
            match args {
                Some(("angle_bracketed", a)) => {
                    let parts: Vec<String> = a
                        .as_object()
                        .and_then(|a| a.get("args"))
                        .and_then(JsonValue::as_array)
                        .unwrap_or(&[])
                        .iter()
                        .filter_map(|x| match tagged(x) {
                            Some(("type", t)) => Some(self.render(doc, t)),
                            _ => None,
                        })
                        .collect();
                    if parts.is_empty() {
                        name
                    } else {
                        format!("{name}<{}>", parts.join(", "))
                    }
                }
                Some(("parenthesized", a)) => {
                    let a = a.as_object();
                    let ins: Vec<String> = a
                        .and_then(|a| a.get("inputs"))
                        .and_then(JsonValue::as_array)
                        .unwrap_or(&[])
                        .iter()
                        .map(|t| self.render(doc, t))
                        .collect();
                    let out = a
                        .and_then(|a| a.get("output"))
                        .filter(|t| !matches!(t, JsonValue::Null))
                        .map(|t| format!(" -> {}", self.render(doc, t)))
                        .unwrap_or_default();
                    format!("{name}({}){out}", ins.join(", "))
                }
                _ => name,
            }
        };
        let Some((kind, v)) = tagged(ty) else {
            return "_".to_owned();
        };
        let inner_ty = |v: &JsonValue| {
            v.as_object()
                .and_then(|o| o.get("type"))
                .map(|t| self.render(doc, t))
                .unwrap_or_default()
        };
        match kind {
            "resolved_path" => path(v),
            "generic" | "primitive" => v.as_str().unwrap_or("_").to_owned(),
            "tuple" => format!(
                "({})",
                v.as_array()
                    .unwrap_or(&[])
                    .iter()
                    .map(|t| self.render(doc, t))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            "slice" => format!("[{}]", self.render(doc, v)),
            "array" => format!("[{}; _]", inner_ty(v)),
            "borrowed_ref" => format!("&{}", inner_ty(v)),
            "raw_pointer" => format!("*{}", inner_ty(v)),
            "dyn_trait" | "impl_trait" => {
                let list = if kind == "dyn_trait" {
                    v.as_object()
                        .and_then(|o| o.get("traits"))
                        .and_then(JsonValue::as_array)
                } else {
                    v.as_array()
                };
                let parts: Vec<String> = list
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(|b| {
                        let b = if kind == "impl_trait" {
                            tagged(b)?.1
                        } else {
                            b
                        };
                        b.as_object()?.get("trait").map(&path)
                    })
                    .collect();
                format!(
                    "{} {}",
                    if kind == "dyn_trait" { "dyn" } else { "impl" },
                    parts.join(" + ")
                )
            }
            "function_pointer" => "fn(…)".to_owned(),
            other => other.to_owned(),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Generation.
// ---------------------------------------------------------------------------------------------------------------

/// The lib crate name and the dependency-free features of a package manifest.
///
/// # Errors
/// An unreadable or unparsable manifest.
pub fn manifest_info(manifest: &Path, package: &str) -> Result<(String, Vec<String>), String> {
    let text = std::fs::read_to_string(manifest)
        .map_err(|e| format!("read `{}`: {e}", manifest.display()))?;
    manifest_info_text(&text, package).map_err(|e| format!("{}: {e}", manifest.display()))
}

/// [`manifest_info`] over the manifest's text.
///
/// # Errors
/// An unparsable manifest.
pub fn manifest_info_text(text: &str, package: &str) -> Result<(String, Vec<String>), String> {
    let t = parse_toml(text).map_err(|e| e.to_string())?;
    let lib = t
        .get("lib")
        .and_then(TomlValue::as_table)
        .and_then(|l| l.get("name"))
        .and_then(TomlValue::as_str)
        .map_or_else(|| package.replace('-', "_"), str::to_owned);
    let mut optional: BTreeSet<String> = BTreeSet::new();
    for table in ["dependencies", "build-dependencies"] {
        for (name, v) in t
            .get(table)
            .and_then(TomlValue::as_table)
            .into_iter()
            .flatten()
        {
            if v.as_table()
                .and_then(|d| d.get("optional"))
                .and_then(TomlValue::as_bool)
                == Some(true)
            {
                optional.insert(name.clone());
            }
        }
    }
    let features: BTreeMap<String, Vec<String>> = t
        .get("features")
        .and_then(TomlValue::as_table)
        .map(|f| {
            f.iter()
                .map(|(k, v)| {
                    let vals = v
                        .as_array()
                        .unwrap_or(&[])
                        .iter()
                        .filter_map(|x| x.as_str().map(str::to_owned))
                        .collect();
                    (k.clone(), vals)
                })
                .collect()
        })
        .unwrap_or_default();
    fn pulls_dep(
        f: &str,
        features: &BTreeMap<String, Vec<String>>,
        optional: &BTreeSet<String>,
        seen: &mut BTreeSet<String>,
    ) -> bool {
        if !seen.insert(f.to_owned()) {
            return false;
        }
        features.get(f).is_some_and(|vals| {
            vals.iter().any(|v| {
                let head = v.split('/').next().unwrap_or("").trim_end_matches('?');
                v.starts_with("dep:")
                    || optional.contains(head)
                    || (features.contains_key(head) && pulls_dep(head, features, optional, seen))
            })
        })
    }
    let enabled = features
        .keys()
        .filter(|k| *k != "default" && !pulls_dep(k, &features, &optional, &mut BTreeSet::new()))
        .cloned()
        .collect();
    Ok((lib, enabled))
}

/// Run `cargo rustdoc` for one package of the workspace at `root` and return the document's text.
///
/// # Errors
/// The command could not run or failed (its stderr tail is included), or the output is missing.
pub fn generate(
    root: &Path,
    package: &str,
    manifest: &Path,
    target_dir: &Path,
) -> Result<String, String> {
    let (lib, features) = manifest_info(manifest, package)?;
    // The cargo that launched this process when there is one (same toolchain), else `cargo` on PATH.
    let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cmd.current_dir(root).args([
        "rustdoc",
        "-p",
        package,
        "--lib",
        "--locked",
        "--target-dir",
    ]);
    cmd.arg(target_dir);
    if !features.is_empty() {
        cmd.args(["--features", &features.join(",")]);
    }
    cmd.args([
        "--",
        "-Z",
        "unstable-options",
        "--output-format",
        "json",
        "--document-private-items",
        "--document-hidden-items",
    ]);
    let out = cmd
        .output()
        .map_err(|e| format!("spawn `cargo rustdoc -p {package}`: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = err.lines().rev().take(12).collect();
        return Err(format!(
            "`cargo rustdoc -p {package}` exited {}: {}",
            out.status,
            tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
        ));
    }
    let path = target_dir.join("doc").join(format!("{lib}.json"));
    std::fs::read_to_string(&path).map_err(|e| format!("read `{}`: {e}", path.display()))
}

/// Read a pre-generated document `<dir>/<lib>.json`.
///
/// # Errors
/// The manifest or the file cannot be read.
pub fn read_pregenerated(
    dir: &Path,
    package: &str,
    manifest: &Path,
) -> Result<(String, PathBuf), String> {
    let (lib, _) = manifest_info(manifest, package)?;
    let path = dir.join(format!("{lib}.json"));
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("read `{}`: {e}", path.display()))?;
    Ok((text, path))
}

#[cfg(test)]
mod tests {
    use super::manifest_info_text;

    #[test]
    fn only_features_that_pull_no_optional_dependency_are_enabled() {
        let m = "[package]\nname = \"fchem-vv\"\n\n[dependencies]\nfs-eproc = { path = \"x\", optional = true }\n\
                 serde = { version = \"1\", optional = true }\n\n[features]\ndefault = []\ngauntlet = []\n\
                 fd-a-star = [\"dep:fs-eproc\"]\nimplicit = [\"serde/derive\"]\nchained = [\"fd-a-star\"]\n\
                 plain = [\"gauntlet\"]\n";
        let (lib, features) = manifest_info_text(m, "fchem-vv").expect("manifest");
        assert_eq!(lib, "fchem_vv");
        assert_eq!(features, vec!["gauntlet".to_owned(), "plain".to_owned()]);
        let (lib, features) =
            manifest_info_text("[package]\nname = \"a\"\n\n[lib]\nname = \"b\"\n", "a")
                .expect("manifest");
        assert_eq!((lib.as_str(), features.len()), ("b", 0));
    }
}
