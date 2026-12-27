//! INV-CLM-02, `check-color`'s one-verifier rule (BD-050.04; plan §7.7 INV-CLM-02, §7.3; ADR-004): exactly one
//! FrankenChemistry `impl AdmissionVerifier` in the main workspace, in `fchem-admit`, and only `fchem-admit` constructs
//! upstream `AdmittedColor` or issues a `ClaimAdmissionHandle`. Every verdict keys on the package name.
//!
//! - `inv-clm-02/impl` (rustdoc JSON with private items, non-test builds): every `impl` item whose trait resolves,
//!   through rustdoc's own path resolution (a `use … as …` alias, a `pub use` re-export through any crate, a
//!   macro-generated impl), to `fs_evidence`'s `AdmissionVerifier`. Exactly one may exist, in `fchem-admit`, on a type
//!   that is not `pub` (`AdmittedColor::from_receipt` takes `&dyn AdmissionVerifier`, so a public verifier type would
//!   let another crate admit through it). The copies rustdoc lists for blanket impls are not separate impls; the
//!   declaring impl is counted. None at all fails.
//! - `inv-clm-02/from-receipt` (token scan of every other package's production `src/`, test code dropped as the
//!   literal rule drops it): an identifier `from_receipt`. `AdmittedColor`'s only constructor is `from_receipt` and an
//!   associated function cannot be imported, so every call outside a macro names it; an unrelated function of that
//!   name also fails (rename it). A file the tokeniser refuses fails (never passes by default).
//! - `inv-clm-02/handle` (rustdoc): a `ClaimAdmissionHandle` struct, enum or union defined outside `fchem-admit`; in
//!   `fchem-admit`, no handle struct, a handle that is not a struct, a public or stripped field, a public function
//!   returning one by value (not behind a reference), or a trait impl on it other than the non-constructing derives
//!   ([`NON_CONSTRUCTING`]). Cloning an issued handle is not issuing one.
//!
//! What it does NOT see: impls on types local to a function body (rustdoc does not document them; a `from_receipt`
//! call beside them is still found by the token scan), items behind a disabled `cfg`, `include!`, build scripts, an
//! identifier assembled by a macro (`paste!`), and a trait path rustdoc could not resolve that is spelled under an alias.

use std::collections::BTreeSet;

use super::handle::ADMIT_PACKAGE;
use super::lex::Tree;
use super::rustdoc::{Doc, TypeRef, Universe, inner, tagged, visibility};
use super::source::{PackageSource, parse_package, test_only_files, test_ranges};
use crate::json::JsonValue;

/// The rule's bead.
pub const BEAD: &str = "BD-050.04";
/// The upstream trait's crate.
pub const UPSTREAM: &str = "fs_evidence";
/// The upstream trait.
pub const TRAIT: &str = "AdmissionVerifier";
/// The constructor the token scan looks for.
pub const FROM_RECEIPT: &str = "from_receipt";
/// The claim-bound handle.
pub const HANDLE: &str = "ClaimAdmissionHandle";
/// Traits whose impls on the handle construct nothing from outside input (derives; `Clone` copies an issued handle).
pub const NON_CONSTRUCTING: &[&str] = &[
    "Clone",
    "Debug",
    "Display",
    "Eq",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
    "StructuralPartialEq",
];

/// Which arm a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VerifierRule {
    /// An `impl AdmissionVerifier` outside `fchem-admit`, a second or a public one there, or none.
    Impl,
    /// A `from_receipt` call (or an unreadable file) outside `fchem-admit`.
    FromReceipt,
    /// A handle issued, or issuable, outside `fchem-admit`.
    Handle,
}

impl VerifierRule {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            VerifierRule::Impl => "inv-clm-02/impl",
            VerifierRule::FromReceipt => "inv-clm-02/from-receipt",
            VerifierRule::Handle => "inv-clm-02/handle",
        }
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VerifierFinding {
    /// The arm.
    pub rule: VerifierRule,
    /// The package.
    pub package: String,
    /// What was found, location first where there is one.
    pub detail: String,
}

impl std::fmt::Display for VerifierFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.rule.code(), self.detail)
    }
}

/// One `impl AdmissionVerifier` rustdoc documents.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VerifierImpl {
    /// The package.
    pub package: String,
    /// The implementing type, rendered.
    pub for_type: String,
    /// The trait's canonical path as rustdoc resolved it (`fs_evidence::admitted::AdmissionVerifier`, whatever alias
    /// or re-export the source named), else the path rustdoc recorded (an unresolved trait spelled with the name).
    pub trait_path: String,
    /// Whether the implementing type is `pub` (or cannot be shown private: a foreign, generic or reference type).
    pub public: bool,
    /// `file:line`.
    pub span: String,
}

impl std::fmt::Display for VerifierImpl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "impl {} for {} ({}) at {}",
            self.trait_path,
            self.for_type,
            if self.public { "public" } else { "private" },
            self.span
        )
    }
}

fn id_of(v: Option<&JsonValue>) -> Option<String> {
    match v? {
        JsonValue::Number(n) => Some(n.clone()),
        JsonValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn is_upstream_trait(r: &TypeRef) -> bool {
    r.krate == UPSTREAM && r.name() == TRAIT
}

/// Every `impl AdmissionVerifier` one document holds (declaring impls only; synthetic and blanket copies skipped).
#[must_use]
pub fn verifier_impls(u: &Universe, doc: usize) -> Vec<VerifierImpl> {
    let d = &u.docs[doc];
    let mut out = Vec::new();
    for (_, item) in d.local_items() {
        let Some(("impl", payload)) = inner(item) else {
            continue;
        };
        let Some(o) = payload.as_object() else {
            continue;
        };
        if matches!(o.get("is_synthetic"), Some(JsonValue::Bool(true)))
            || o.get("blanket_impl")
                .is_some_and(|b| !matches!(b, JsonValue::Null))
        {
            continue;
        }
        let Some(tr) = o.get("trait").and_then(JsonValue::as_object) else {
            continue;
        };
        let written = tr
            .get("path")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .to_owned();
        let resolved = id_of(tr.get("id")).and_then(|id| d.type_ref(&id));
        // Fail closed: a trait rustdoc could not resolve counts when it is spelled with the upstream name.
        let counts = match &resolved {
            Some(r) if !r.krate.is_empty() => is_upstream_trait(r),
            _ => written.rsplit("::").next() == Some(TRAIT),
        };
        if !counts {
            continue;
        }
        let for_ty = o.get("for").unwrap_or(&JsonValue::Null);
        let public = match tagged(for_ty) {
            Some(("resolved_path", p)) => {
                let local = id_of(p.as_object().and_then(|p| p.get("id")))
                    .and_then(|id| d.item(&id))
                    .filter(|it| it.get("crate_id").and_then(JsonValue::as_u64) == Some(0));
                local.is_none_or(|it| visibility(it) == "public")
            }
            _ => true,
        };
        let trait_path = match resolved {
            Some(r) if !r.krate.is_empty() => r.display(),
            _ => written,
        };
        out.push(VerifierImpl {
            package: d.package.clone(),
            for_type: u.render(doc, for_ty),
            trait_path,
            public,
            span: Doc::span(item),
        });
    }
    out.sort();
    out
}

/// The impl arm over every document: exactly one impl, in `fchem-admit`, on a non-public type. `admit_present` says
/// whether the workspace has an `fchem-admit` package at all (its rustdoc may still be missing: that is already a
/// refusal, so no second finding is raised for it).
#[must_use]
pub fn check_impls(u: &Universe, admit_present: bool) -> (Vec<VerifierImpl>, Vec<VerifierFinding>) {
    let mut impls = Vec::new();
    for doc in 0..u.docs.len() {
        impls.extend(verifier_impls(u, doc));
    }
    impls.sort();
    let mut found = Vec::new();
    let mk = |package: &str, detail: String| VerifierFinding {
        rule: VerifierRule::Impl,
        package: package.to_owned(),
        detail,
    };
    let admit: Vec<&VerifierImpl> = impls
        .iter()
        .filter(|i| i.package == ADMIT_PACKAGE)
        .collect();
    for i in impls.iter().filter(|i| i.package != ADMIT_PACKAGE) {
        found.push(mk(
            &i.package,
            format!(
                "{}: {i}: a second AdmissionVerifier outside fchem-admit (INV-CLM-02; ADR-004): admit through \
                 fchem-admit's one verifier",
                i.package
            ),
        ));
    }
    if admit.len() > 1 {
        let all: Vec<String> = admit.iter().map(ToString::to_string).collect();
        found.push(mk(
            ADMIT_PACKAGE,
            format!(
                "{ADMIT_PACKAGE}: {} impls of AdmissionVerifier ({}); INV-CLM-02 allows exactly one",
                admit.len(),
                all.join("; ")
            ),
        ));
    }
    for i in admit.iter().filter(|i| i.public) {
        found.push(mk(
            ADMIT_PACKAGE,
            format!(
                "{ADMIT_PACKAGE}: {i}: the verifier's type is public (or not shown private), so another crate could \
                 hand it to AdmittedColor::from_receipt; keep it private"
            ),
        ));
    }
    let admit_doc = u.doc_of(ADMIT_PACKAGE).is_some();
    if admit.is_empty() && (admit_doc || !admit_present) {
        found.push(mk(
            ADMIT_PACKAGE,
            if admit_present {
                format!(
                    "{ADMIT_PACKAGE}: no impl of {UPSTREAM}::{TRAIT}: INV-CLM-02 requires exactly one, in fchem-admit"
                )
            } else {
                format!(
                    "the workspace has no {ADMIT_PACKAGE} package: INV-CLM-02 requires exactly one {TRAIT}, in it"
                )
            },
        ));
    }
    found.sort();
    (impls, found)
}

/// `(file, line)` of each `from_receipt` identifier in production code.
pub type ReceiptHits = Vec<(String, usize)>;
/// `(file, line, detail)` of each file the tokeniser refused.
pub type LexRefusals = Vec<(String, usize, String)>;

/// The production lines of one package where `from_receipt` appears, and its files the tokeniser refused.
#[must_use]
pub fn from_receipt_calls(pkg: &PackageSource) -> (ReceiptHits, LexRefusals) {
    fn scan(seq: &[Tree], out: &mut Vec<usize>) {
        let skip = test_ranges(seq);
        for (i, t) in seq.iter().enumerate() {
            if skip.iter().any(|&(s, e)| s <= i && i < e) {
                continue;
            }
            match t {
                Tree::Leaf(_) => {
                    if t.is_ident(FROM_RECEIPT) {
                        out.push(t.line());
                    }
                }
                Tree::Group(g) => scan(&g.trees, out),
            }
        }
    }
    let (texts, trees, refusals) = parse_package(pkg);
    let test_files = test_only_files(&texts, &trees);
    let mut hits = Vec::new();
    for (rel, t) in &trees {
        if test_files.contains(rel) {
            continue;
        }
        let mut lines = Vec::new();
        scan(t, &mut lines);
        hits.extend(lines.into_iter().map(|l| (rel.clone(), l)));
    }
    hits.sort();
    (hits, refusals)
}

/// The from-receipt arm over one package (`fchem-admit` is exempt).
#[must_use]
pub fn check_from_receipt(pkg: &PackageSource) -> Vec<VerifierFinding> {
    if pkg.package == ADMIT_PACKAGE {
        return Vec::new();
    }
    let (hits, refusals) = from_receipt_calls(pkg);
    let mk = |detail: String| VerifierFinding {
        rule: VerifierRule::FromReceipt,
        package: pkg.package.clone(),
        detail,
    };
    let mut out: Vec<VerifierFinding> = hits
        .iter()
        .map(|(file, line)| {
            mk(format!(
                "{}/{file}:{line}: `{FROM_RECEIPT}` outside fchem-admit: only fchem-admit constructs an upstream \
                 AdmittedColor (INV-CLM-02); admit through fchem-admit, or rename an unrelated function",
                pkg.package
            ))
        })
        .collect();
    out.extend(refusals.iter().map(|(file, line, detail)| {
        mk(format!(
            "{}/{file}:{line}: the scanner cannot tokenise this file ({detail}); the one-verifier rule refuses \
             rather than pass it",
            pkg.package
        ))
    }));
    out
}

/// Whether `ty` holds a value of a type `hit` accepts, not behind a reference or pointer. A type alias that reaches the
/// handle at all counts (fail closed: the walk does not look inside aliases for references).
fn by_value(u: &Universe, doc: usize, ty: &JsonValue, hit: &dyn Fn(&TypeRef) -> bool) -> bool {
    fn walk_args(
        u: &Universe,
        doc: usize,
        args: &JsonValue,
        hit: &dyn Fn(&TypeRef) -> bool,
        depth: usize,
    ) -> bool {
        if depth > 64 {
            return true;
        }
        match tagged(args) {
            Some(("angle_bracketed", a)) => {
                let Some(o) = a.as_object() else { return false };
                let in_args = o
                    .get("args")
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[])
                    .iter()
                    .any(|a| {
                        matches!(tagged(a), Some(("type", t)) if walk(u, doc, t, hit, depth + 1))
                    });
                if in_args {
                    return true;
                }
                o.get("constraints")
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[])
                    .iter()
                    .any(|c| {
                        let Some(c) = c.as_object() else { return false };
                        if c.get("args")
                            .filter(|t| !matches!(t, JsonValue::Null))
                            .is_some_and(|a| walk_args(u, doc, a, hit, depth + 1))
                        {
                            return true;
                        }
                        match c.get("binding").and_then(tagged) {
                            Some(("equality", eq)) => {
                                matches!(tagged(eq), Some(("type", t)) if walk(u, doc, t, hit, depth + 1))
                            }
                            Some(("constraint", bs)) => walk_bounds(u, doc, bs, hit, depth + 1),
                            _ => false,
                        }
                    })
            }
            Some(("parenthesized", a)) => a
                .as_object()
                .and_then(|o| o.get("output"))
                .filter(|t| !matches!(t, JsonValue::Null))
                .is_some_and(|out| walk(u, doc, out, hit, depth + 1)),
            _ => false,
        }
    }

    fn walk_path(
        u: &Universe,
        doc: usize,
        p: &JsonValue,
        hit: &dyn Fn(&TypeRef) -> bool,
        depth: usize,
    ) -> bool {
        if depth > 64 {
            return true;
        }
        let Some(o) = p.as_object() else { return false };
        if let Some(r) = id_of(o.get("id")).and_then(|id| u.docs[doc].type_ref(&id)) {
            if hit(&r) {
                return true;
            }
            if r.kind == "type_alias" {
                let wrapped = JsonValue::Object(std::collections::BTreeMap::from([(
                    "resolved_path".to_owned(),
                    p.clone(),
                )]));
                let mut reached = false;
                let _ = u.visit_type(doc, &wrapped, &mut |t: &TypeRef| reached |= hit(t));
                if reached {
                    return true;
                }
            }
        }
        o.get("args")
            .filter(|t| !matches!(t, JsonValue::Null))
            .is_some_and(|a| walk_args(u, doc, a, hit, depth + 1))
    }

    fn walk_bounds(
        u: &Universe,
        doc: usize,
        v: &JsonValue,
        hit: &dyn Fn(&TypeRef) -> bool,
        depth: usize,
    ) -> bool {
        if depth > 64 {
            return true;
        }
        v.as_array().unwrap_or(&[]).iter().any(|b| {
            matches!(tagged(b), Some(("trait_bound", tb)) if tb
                .as_object()
                .and_then(|o| o.get("trait"))
                .is_some_and(|tr| walk_path(u, doc, tr, hit, depth + 1)))
        })
    }

    fn walk(
        u: &Universe,
        doc: usize,
        ty: &JsonValue,
        hit: &dyn Fn(&TypeRef) -> bool,
        depth: usize,
    ) -> bool {
        if depth > 64 {
            return true;
        }
        let Some((kind, v)) = tagged(ty) else {
            return false;
        };
        match kind {
            "resolved_path" => walk_path(u, doc, v, hit, depth + 1),
            "tuple" => v
                .as_array()
                .unwrap_or(&[])
                .iter()
                .any(|t| walk(u, doc, t, hit, depth + 1)),
            "slice" => walk(u, doc, v, hit, depth + 1),
            "array" | "pat" => v
                .as_object()
                .and_then(|o| o.get("type"))
                .is_some_and(|t| walk(u, doc, t, hit, depth + 1)),
            "function_pointer" => v
                .as_object()
                .and_then(|o| o.get("sig"))
                .and_then(JsonValue::as_object)
                .and_then(|s| s.get("output"))
                .filter(|t| !matches!(t, JsonValue::Null))
                .is_some_and(|out| walk(u, doc, out, hit, depth + 1)),
            "impl_trait" => walk_bounds(u, doc, v, hit, depth + 1),
            "dyn_trait" => v
                .as_object()
                .and_then(|o| o.get("traits"))
                .and_then(JsonValue::as_array)
                .unwrap_or(&[])
                .iter()
                .any(|t| {
                    t.as_object()
                        .and_then(|o| o.get("trait"))
                        .is_some_and(|tr| walk_path(u, doc, tr, hit, depth + 1))
                }),
            "qualified_path" => {
                let Some(o) = v.as_object() else { return false };
                o.get("self_type")
                    .is_some_and(|t| walk(u, doc, t, hit, depth + 1))
                    || o.get("trait")
                        .filter(|t| !matches!(t, JsonValue::Null))
                        .is_some_and(|tr| walk_path(u, doc, tr, hit, depth + 1))
                    || o.get("args")
                        .filter(|t| !matches!(t, JsonValue::Null))
                        .is_some_and(|a| walk_args(u, doc, a, hit, depth + 1))
            }
            "borrowed_ref" | "raw_pointer" => false,
            _ => false,
        }
    }
    walk(u, doc, ty, hit, 0)
}

/// The field item ids of a plain or tuple struct (none for a unit struct); `Err` when rustdoc stripped any.
fn struct_fields(payload: &JsonValue) -> Result<Vec<String>, String> {
    let kind = payload
        .as_object()
        .and_then(|o| o.get("kind"))
        .and_then(tagged);
    let ids = |v: Option<&JsonValue>| -> Result<Vec<String>, String> {
        v.and_then(JsonValue::as_array)
            .unwrap_or(&[])
            .iter()
            .map(|x| id_of(Some(x)).ok_or_else(|| "a field rustdoc stripped".to_owned()))
            .collect()
    };
    match kind {
        Some(("plain", p)) => {
            let o = p.as_object();
            if o.and_then(|o| o.get("has_stripped_fields"))
                .is_some_and(|b| matches!(b, JsonValue::Bool(true)))
            {
                return Err("fields were stripped".to_owned());
            }
            ids(o.and_then(|o| o.get("fields")))
        }
        Some(("tuple", t)) => ids(Some(t)),
        _ => Ok(Vec::new()),
    }
}

/// The handle arm: no handle type outside `fchem-admit`; in it, a private-field struct with no public by-value
/// constructor and no constructing trait impl. Returns the findings and a one-line description of the handle seen.
#[must_use]
pub fn check_handle(u: &Universe) -> (Vec<VerifierFinding>, Vec<String>) {
    let mut found = Vec::new();
    let mut seen = Vec::new();
    let mk = |package: &str, detail: String| VerifierFinding {
        rule: VerifierRule::Handle,
        package: package.to_owned(),
        detail,
    };
    for d in &u.docs {
        if d.package == ADMIT_PACKAGE {
            continue;
        }
        for (_, item) in d.local_items() {
            let named = item.get("name").and_then(JsonValue::as_str) == Some(HANDLE);
            if named && matches!(inner(item), Some(("struct" | "enum" | "union", _))) {
                found.push(mk(
                    &d.package,
                    format!(
                        "{}: a `{HANDLE}` type defined at {} outside fchem-admit: only fchem-admit issues the \
                         claim-bound handle (INV-CLM-02, §7.3)",
                        d.package,
                        Doc::span(item)
                    ),
                ));
            }
        }
    }
    let Some(ai) = u.doc_of(ADMIT_PACKAGE) else {
        found.sort();
        return (found, seen);
    };
    let d = &u.docs[ai];
    let crate_name = d.crate_name.clone();
    let is_handle = |r: &TypeRef| r.krate == crate_name && r.name() == HANDLE;
    let mut handles = 0usize;
    let mut covered_trait_methods: BTreeSet<String> = BTreeSet::new();
    let mut private_local_traits: BTreeSet<String> = BTreeSet::new();
    for (id, item) in d.local_items() {
        if let Some(("trait", tr)) = inner(item)
            && visibility(item) != "public"
        {
            private_local_traits.insert(id.clone());
            for mid in tr
                .as_object()
                .and_then(|o| o.get("items"))
                .and_then(JsonValue::as_array)
                .unwrap_or(&[])
                .iter()
                .filter_map(|x| id_of(Some(x)))
            {
                covered_trait_methods.insert(mid);
            }
        }
        if let Some(("impl", ip)) = inner(item)
            && let Some(o) = ip.as_object()
            && (matches!(o.get("is_synthetic"), Some(JsonValue::Bool(true)))
                || o.get("blanket_impl")
                    .is_some_and(|b| !matches!(b, JsonValue::Null)))
        {
            for mid in o
                .get("items")
                .and_then(JsonValue::as_array)
                .unwrap_or(&[])
                .iter()
                .filter_map(|x| id_of(Some(x)))
            {
                covered_trait_methods.insert(mid);
            }
        }
    }
    for (_, item) in d.local_items() {
        if let Some(("impl", ip)) = inner(item)
            && let Some(o) = ip.as_object()
            && let Some(tid) = o
                .get("trait")
                .and_then(JsonValue::as_object)
                .and_then(|tr| id_of(tr.get("id")))
            && private_local_traits.contains(&tid)
        {
            for mid in o
                .get("items")
                .and_then(JsonValue::as_array)
                .unwrap_or(&[])
                .iter()
                .filter_map(|x| id_of(Some(x)))
            {
                covered_trait_methods.insert(mid);
            }
        }
    }
    for (_, item) in d.local_items() {
        if item.get("name").and_then(JsonValue::as_str) != Some(HANDLE) {
            continue;
        }
        let span = Doc::span(item);
        match inner(item) {
            Some(("struct", payload)) => {
                handles += 1;
                match struct_fields(payload) {
                    Err(e) => found.push(mk(
                        ADMIT_PACKAGE,
                        format!("{ADMIT_PACKAGE}: `{HANDLE}` at {span}: {e}; the rule refuses a partial surface"),
                    )),
                    Ok(fields) => {
                        let public: Vec<String> = fields
                            .iter()
                            .filter_map(|f| d.item(f))
                            .filter(|f| visibility(f) == "public")
                            .map(|f| {
                                f.get("name")
                                    .and_then(JsonValue::as_str)
                                    .unwrap_or("?")
                                    .to_owned()
                            })
                            .collect();
                        if !public.is_empty() {
                            found.push(mk(
                                ADMIT_PACKAGE,
                                format!(
                                    "{ADMIT_PACKAGE}: `{HANDLE}` at {span} has public field(s) {public:?}: any crate \
                                     could build one; keep every field private"
                                ),
                            ));
                        }
                        seen.push(format!(
                            "{HANDLE} at {span}: {} field(s), {} public",
                            fields.len(),
                            public.len()
                        ));
                    }
                }
                let impls = payload
                    .as_object()
                    .and_then(|o| o.get("impls"))
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[]);
                for imp in impls {
                    let Some(it) = id_of(Some(imp)).and_then(|id| d.item(&id)) else {
                        continue;
                    };
                    let Some(("impl", ip)) = inner(it) else {
                        continue;
                    };
                    let Some(o) = ip.as_object() else { continue };
                    if matches!(o.get("is_synthetic"), Some(JsonValue::Bool(true)))
                        || o.get("blanket_impl")
                            .is_some_and(|b| !matches!(b, JsonValue::Null))
                    {
                        continue;
                    }
                    let Some(tr) = o.get("trait").and_then(JsonValue::as_object) else {
                        continue;
                    };
                    // Trait impls directly on ClaimAdmissionHandle are judged here (allowed if
                    // NON_CONSTRUCTING, otherwise reported once above); record their method IDs so
                    // the default-visibility method scan below does not double-report or flag Clone.
                    for mid in o
                        .get("items")
                        .and_then(JsonValue::as_array)
                        .unwrap_or(&[])
                        .iter()
                        .filter_map(|x| id_of(Some(x)))
                    {
                        covered_trait_methods.insert(mid);
                    }
                    let name = id_of(tr.get("id"))
                        .and_then(|id| d.type_ref(&id))
                        .map(|r| r.name().to_owned())
                        .or_else(|| {
                            tr.get("path")
                                .and_then(JsonValue::as_str)
                                .and_then(|p| p.rsplit("::").next())
                                .map(str::to_owned)
                        })
                        .unwrap_or_default();
                    if !NON_CONSTRUCTING.contains(&name.as_str()) {
                        found.push(mk(
                            ADMIT_PACKAGE,
                            format!(
                                "{ADMIT_PACKAGE}: `impl {name} for {HANDLE}` at {}: a trait impl that can build a \
                                 handle from outside input; only fchem-admit's admission issues one",
                                Doc::span(it)
                            ),
                        ));
                    }
                }
            }
            Some((kind @ ("enum" | "union"), _)) => {
                handles += 1;
                found.push(mk(
                    ADMIT_PACKAGE,
                    format!(
                        "{ADMIT_PACKAGE}: `{HANDLE}` at {span} is a {kind}; the handle is a struct with private fields"
                    ),
                ));
            }
            _ => {}
        }
    }
    if handles == 0 {
        found.push(mk(
            ADMIT_PACKAGE,
            format!("{ADMIT_PACKAGE}: no `{HANDLE}` struct: INV-CLM-02 names the handle only fchem-admit issues"),
        ));
    }
    let mut ctors = BTreeSet::new();
    for (id, item) in d.local_items() {
        let vis = visibility(item);
        match inner(item) {
            Some(("function", f))
                if vis == "public"
                    || (vis == "default" && !covered_trait_methods.contains(&id)) =>
            {
                let Some(out) = f
                    .as_object()
                    .and_then(|o| o.get("sig"))
                    .and_then(JsonValue::as_object)
                    .and_then(|s| s.get("output"))
                    .filter(|t| !matches!(t, JsonValue::Null))
                else {
                    continue;
                };
                if by_value(u, ai, out, &is_handle) {
                    ctors.insert(format!(
                        "`{}` at {}",
                        item.get("name")
                            .and_then(JsonValue::as_str)
                            .map_or_else(|| d.display_path(&id), str::to_owned),
                        Doc::span(item)
                    ));
                }
            }
            Some(("constant" | "static", c)) if vis == "public" => {
                let Some(ty) = c
                    .as_object()
                    .and_then(|o| o.get("type"))
                    .filter(|t| !matches!(t, JsonValue::Null))
                else {
                    continue;
                };
                if by_value(u, ai, ty, &is_handle) {
                    ctors.insert(format!(
                        "`{}` at {}",
                        item.get("name")
                            .and_then(JsonValue::as_str)
                            .map_or_else(|| d.display_path(&id), str::to_owned),
                        Doc::span(item)
                    ));
                }
            }
            _ => {}
        }
    }
    for c in ctors {
        found.push(mk(
            ADMIT_PACKAGE,
            format!(
                "{ADMIT_PACKAGE}: public {c} returns a `{HANDLE}` by value: any crate could issue one through it; keep \
                 handle construction crate-private (admission issues it)"
            ),
        ));
    }
    found.sort();
    (found, seen)
}
