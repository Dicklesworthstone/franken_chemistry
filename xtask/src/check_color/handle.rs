//! The CGR-03 handle rule and INV-CLM-01's raw-colour check (BD-023.02; plan §48.10 CGR-03, §7.3, §6.9 INV-CLM-01;
//! DR-X1-3; IW-02), over rustdoc JSON.
//!
//! - `cgr-03/handle`: a public type (struct, enum or union; the bead's fail-closed reading of "cross-pass": every
//!   public type of a first-party crate, enums and unions included so a variant cannot smuggle the field) of an
//!   `fchem-*` package other than `fchem-admit` with a field of either visibility whose type reaches
//!   `fs_evidence::AdmittedColor`, directly or inside any container or alias. Positive authority travels as a
//!   private claim-bound `ClaimAdmissionHandle`, which passes; `fchem-admit` (the one verifier, INV-CLM-02) is exempt.
//! - `cgr-03/raw-colour`: a public field (an enum's fields are as visible as the enum) of a public type of any
//!   `fchem-*` package whose type reaches `fs_evidence::Color`; declared status travels as `EstimatedDeclaration`
//!   (whose `Color` field is private), which passes.
//!
//! What green does NOT prove: that a private type never crosses a pass at run time (only public types are read),
//! that a type generic over `T` is never instantiated with `AdmittedColor` by a consumer outside the workspace, or
//! anything about fields behind a disabled `cfg`.

use super::rustdoc::{Doc, TypeRef, Universe, inner, visibility};
use crate::json::JsonValue;

/// The one package exempt from the `AdmittedColor` field rule (INV-CLM-02).
pub const ADMIT_PACKAGE: &str = "fchem-admit";

/// Which handle-rule half a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HandleRule {
    /// A bare `AdmittedColor` field outside `fchem-admit`.
    BareAdmittedColor,
    /// A public raw `fs_evidence::Color` field in a public type.
    RawColour,
}

impl HandleRule {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            HandleRule::BareAdmittedColor => "cgr-03/handle",
            HandleRule::RawColour => "cgr-03/raw-colour",
        }
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HandleFinding {
    /// The rule.
    pub rule: HandleRule,
    /// The package.
    pub package: String,
    /// The type's path (`fchem_vv::journey::Stage`).
    pub owner: String,
    /// The field (`colour`, `0`, or `Variant.0`).
    pub field: String,
    /// `public` or `private`.
    pub visibility: String,
    /// The field's type, rendered.
    pub ty: String,
    /// `file:line`.
    pub span: String,
}

impl std::fmt::Display for HandleFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let why = match self.rule {
            HandleRule::BareAdmittedColor => {
                "a bare AdmittedColor outside fchem-admit (DR-X1-3): carry a private claim-bound ClaimAdmissionHandle"
            }
            HandleRule::RawColour => {
                "a public raw fs_evidence::Color field (INV-CLM-01): declared status travels as EstimatedDeclaration"
            }
        };
        write!(
            f,
            "[{}] {}: `{}` field `{}` ({}) has type `{}` at {}: {why}",
            self.rule.code(),
            self.package,
            self.owner,
            self.field,
            self.visibility,
            self.ty,
            self.span
        )
    }
}

fn is_admitted_colour(r: &TypeRef) -> bool {
    (r.krate == "fs_evidence" || r.krate.is_empty()) && r.name() == "AdmittedColor"
}

fn is_raw_colour(r: &TypeRef) -> bool {
    (r.krate == "fs_evidence" || r.krate.is_empty()) && r.name() == "Color"
}

/// `(field label, field item id)` of a struct, enum or union, and whether its fields are public by position.
fn fields(
    doc: &Doc,
    kind: &str,
    payload: &JsonValue,
) -> Result<Vec<(String, String, bool)>, String> {
    let o = payload.as_object().ok_or("type payload")?;
    let ids = |v: Option<&JsonValue>| -> Result<Vec<String>, String> {
        v.and_then(JsonValue::as_array)
            .unwrap_or(&[])
            .iter()
            .map(|x| match x {
                JsonValue::Number(n) => Ok(n.clone()),
                _ => Err("a field rustdoc stripped (null id): the surface is partial".to_owned()),
            })
            .collect()
    };
    let stripped = |o: &crate::json::JsonValue| {
        o.as_object()
            .and_then(|m| m.get("has_stripped_fields"))
            .is_some_and(|b| matches!(b, JsonValue::Bool(true)))
    };
    let label = |id: &str| {
        doc.item(id)
            .and_then(|i| i.get("name"))
            .and_then(JsonValue::as_str)
            .unwrap_or("?")
            .to_owned()
    };
    let mut out = Vec::new();
    match kind {
        "struct" => match o.get("kind").and_then(super::rustdoc::tagged) {
            Some(("plain", p)) => {
                if stripped(p) {
                    return Err("struct fields were stripped".to_owned());
                }
                for id in ids(p.as_object().and_then(|m| m.get("fields")))? {
                    out.push((label(&id), id, false));
                }
            }
            Some(("tuple", t)) => {
                for id in ids(Some(t))? {
                    out.push((label(&id), id, false));
                }
            }
            _ => {}
        },
        "union" => {
            if matches!(o.get("has_stripped_fields"), Some(JsonValue::Bool(true))) {
                return Err("union fields were stripped".to_owned());
            }
            for id in ids(o.get("fields"))? {
                out.push((label(&id), id, false));
            }
        }
        "enum" => {
            if matches!(o.get("has_stripped_variants"), Some(JsonValue::Bool(true))) {
                return Err("enum variants were stripped".to_owned());
            }
            for vid in ids(o.get("variants"))? {
                let Some(v) = doc.item(&vid) else { continue };
                let vname = v.get("name").and_then(JsonValue::as_str).unwrap_or("?");
                let Some(("variant", vp)) = inner(v) else {
                    continue;
                };
                match vp
                    .as_object()
                    .and_then(|m| m.get("kind"))
                    .and_then(super::rustdoc::tagged)
                {
                    Some(("tuple", t)) => {
                        for id in ids(Some(t))? {
                            out.push((format!("{vname}.{}", label(&id)), id, true));
                        }
                    }
                    Some(("struct", s)) => {
                        if stripped(s) {
                            return Err(format!("variant `{vname}` fields were stripped"));
                        }
                        for id in ids(s.as_object().and_then(|m| m.get("fields")))? {
                            out.push((format!("{vname}.{}", label(&id)), id, true));
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    Ok(out)
}

/// Run both halves over one package's document. Errors are refusals (the surface could not be read in full).
///
/// # Errors
/// Stripped fields, or a field type the walker refuses.
pub fn check_package(u: &Universe, doc: usize) -> Result<Vec<HandleFinding>, Vec<String>> {
    let d = &u.docs[doc];
    let exempt = d.package == ADMIT_PACKAGE;
    let mut found = Vec::new();
    let mut refusals = Vec::new();
    for (id, item) in d.local_items() {
        let Some((kind, payload)) = inner(item) else {
            continue;
        };
        if !matches!(kind, "struct" | "enum" | "union") || visibility(item) != "public" {
            continue;
        }
        let owner = d.display_path(&id);
        let flds = match fields(d, kind, payload) {
            Ok(f) => f,
            Err(e) => {
                refusals.push(format!("{}: `{owner}`: {e}", d.package));
                continue;
            }
        };
        for (label, fid, enum_field) in flds {
            let Some(fi) = d.item(&fid) else {
                refusals.push(format!(
                    "{}: `{owner}` field `{label}` missing from the index",
                    d.package
                ));
                continue;
            };
            let Some(("struct_field", ty)) = inner(fi) else {
                continue;
            };
            let public = enum_field || matches!(visibility(fi), "public" | "default");
            let (mut admitted, mut raw) = (false, false);
            if let Err(e) = u.visit_type(doc, ty, &mut |r: &TypeRef| {
                admitted |= is_admitted_colour(r);
                raw |= is_raw_colour(r);
            }) {
                refusals.push(format!("{}: `{owner}` field `{label}`: {e}", d.package));
                continue;
            }
            let mk = |rule| HandleFinding {
                rule,
                package: d.package.clone(),
                owner: owner.clone(),
                field: label.clone(),
                visibility: if public { "public" } else { "private" }.to_owned(),
                ty: u.render(doc, ty),
                span: Doc::span(fi),
            };
            if admitted && !exempt {
                found.push(mk(HandleRule::BareAdmittedColor));
            }
            if raw && public {
                found.push(mk(HandleRule::RawColour));
            }
        }
    }
    if refusals.is_empty() {
        found.sort();
        Ok(found)
    } else {
        Err(refusals)
    }
}
