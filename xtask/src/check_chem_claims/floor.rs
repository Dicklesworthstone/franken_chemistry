//! Rule 6 (§49.3) over the §48.12 obligation map, and the INV-CLM-08 grep arm (BD-059.05).
//!
//! The map is committed data ([`MAP_PATH`]), transcribed by hand from §48.12 and never generated from an upstream enum.
//! [`FloorMap::check_row`] refuses a kind or class the map marks unsupported or has no row for, an upstream class on a
//! kind no branch matches it to (a mismatched certificate or evidence regime), a `keyed` kind or class with no row for
//! the row's key or rung, a battery missing any gate of the floor the row's own kind, class, exactness, rung and key
//! fix, a `green` row whose `provider_scope` is still `null` (PD-52), and a `claim_class: none` row whose permitted uses
//! exceed OPEN-VV-10's `{SeedPrior, Rank}` ceiling. Once `provider_scope` is non-null every provider-conditioned gate
//! joins the floor: the checker cannot resolve provider refs against a method card yet, so none is ever dropped on the
//! row's own declaration (fail-closed). A provider change that makes a recorded gate inapplicable supersedes the row;
//! the gate id is never deleted (rule 1, in `check`).
//!
//! [`grep_claim_class`] is INV-CLM-08's grep arm: a first-party `enum`, `trait` or `impl` that declares or extends a
//! `ClaimClass` fails, and the registry's own `ClaimClass` mirror must hold exactly fs-evidence's eight classes and
//! `none`.
//!
//! What green does NOT prove: that the map is right (KILL-VV-06 and review own that), that a provider actually used
//! what its scope says, or that any battery gate is live (rules 2 and 7).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::model::{ClaimClass, ClaimForm, Exactness, GateState, PropositionKind, Row, UseKind};
use crate::registry_toml::{TomlValue, parse_toml};

/// The committed map, relative to the workspace root.
pub const MAP_PATH: &str = "registries/obligation_floor.toml";
/// The map's schema.
pub const MAP_SCHEMA: &str = "fchem-obligation-floor-v1";
/// fs-evidence's eight `ClaimClass` variants (kebab), the only upstream classes a row may name (INV-CLM-08).
pub const UPSTREAM_CLASSES: [&str; 8] = [
    "root-or-event-time",
    "short-horizon-reachability",
    "conserved-quantity",
    "local-stability",
    "long-horizon-mean-load",
    "broadband-spectrum",
    "duty-cycle-reliability",
    "exact-long-chaotic-trajectory",
];

/// Gates plus provider-conditioned gates of one map entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gates {
    pub floor: BTreeSet<String>,
    pub provider: BTreeSet<String>,
}

/// A kind's branch for one class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch {
    pub certificate: String,
    pub gates: Gates,
    pub keyed: bool,
}

/// An upstream class row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassRow {
    pub regime: String,
    pub supported: bool,
    pub gates: Gates,
    pub keyed: bool,
    /// Refusal codes the class is restricted to (empty: unrestricted).
    pub codes: BTreeSet<String>,
}

/// An exactness row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactRow {
    pub supported: bool,
    pub gates: Gates,
    pub one_of_prefix: Option<String>,
}

/// Gates fixed by a row's own key or rung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyedRow {
    pub kind: Option<PropositionKind>,
    pub class: Option<ClaimClass>,
    pub image: Option<String>,
    pub qoi: Option<String>,
    pub rung: Option<String>,
    pub gates: Gates,
}

impl KeyedRow {
    fn matches(&self, r: &Row) -> bool {
        self.kind.is_none_or(|k| k == r.proposition_kind)
            && self.class.is_none_or(|c| c == r.claim_class)
            && self
                .image
                .as_deref()
                .is_none_or(|i| i == r.key.numerical_image)
            && self.qoi.as_deref().is_none_or(|q| q == r.key.qoi)
            && self.rung.as_deref().is_none_or(|g| g == r.rung.to_string())
    }
}

/// The parsed §48.12 map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloorMap {
    pub branches: BTreeMap<(PropositionKind, ClaimClass), Branch>,
    pub classes: BTreeMap<ClaimClass, ClassRow>,
    pub exactness: BTreeMap<Exactness, ExactRow>,
    pub keyed: Vec<KeyedRow>,
    pub refusal_gates: BTreeMap<String, String>,
    pub default_refusal_gate: String,
    pub none_uses_ceiling: BTreeSet<UseKind>,
    pub definitional_kinds: BTreeSet<PropositionKind>,
    /// Rule 12's model-free allow-list.
    pub model_free_images: BTreeSet<String>,
}

/// One rule-6 refusal of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloorFinding {
    /// `unsupported`, `no-map-row`, `class-mismatch`, `missing-floor-gate`, `null-provider-green`, `uses-ceiling`.
    pub class: &'static str,
    pub detail: String,
}

/// The required floor of a row, as computed (for logs and properties).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Floor {
    pub required: BTreeSet<String>,
    pub one_of_prefix: Vec<String>,
}

fn strs(t: &BTreeMap<String, TomlValue>, k: &str, at: &str) -> Result<Vec<String>, String> {
    match t.get(k) {
        None => Ok(Vec::new()),
        Some(v) => v
            .as_array()
            .ok_or_else(|| format!("{at}: `{k}` must be an array"))?
            .iter()
            .map(|x| {
                x.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("{at}: `{k}` must hold strings"))
            })
            .collect(),
    }
}

fn s<'a>(t: &'a BTreeMap<String, TomlValue>, k: &str, at: &str) -> Result<&'a str, String> {
    t.get(k)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| format!("{at}: `{k}` must be a string"))
}

fn opt_s(t: &BTreeMap<String, TomlValue>, k: &str) -> Option<String> {
    t.get(k).and_then(TomlValue::as_str).map(str::to_owned)
}

fn flag(t: &BTreeMap<String, TomlValue>, k: &str, default: bool) -> bool {
    t.get(k).and_then(TomlValue::as_bool).unwrap_or(default)
}

fn gate_list(
    t: &BTreeMap<String, TomlValue>,
    k: &str,
    at: &str,
) -> Result<BTreeSet<String>, String> {
    let v = strs(t, k, at)?;
    if let Some(g) = v.iter().find(|g| !g.starts_with("G-")) {
        return Err(format!("{at}: `{k}` holds {g:?}, not a gate id"));
    }
    Ok(v.into_iter().collect())
}

fn gates(t: &BTreeMap<String, TomlValue>, at: &str) -> Result<Gates, String> {
    Ok(Gates {
        floor: gate_list(t, "floor", at)?,
        provider: gate_list(t, "provider", at)?,
    })
}

fn tables<'a>(
    root: &'a BTreeMap<String, TomlValue>,
    k: &str,
) -> Result<Vec<&'a BTreeMap<String, TomlValue>>, String> {
    match root.get(k) {
        None => Ok(Vec::new()),
        Some(v) => v
            .as_array()
            .ok_or_else(|| format!("`[[{k}]]` must be an array of tables"))?
            .iter()
            .map(|x| {
                x.as_table()
                    .ok_or_else(|| format!("`[[{k}]]` entries must be tables"))
            })
            .collect(),
    }
}

impl FloorMap {
    /// Parse the map text. Unknown kinds, classes, exactness values or uses are refused, as is a kind with no branch.
    pub fn parse(text: &str) -> Result<FloorMap, String> {
        let root = parse_toml(text).map_err(|e| format!("{MAP_PATH}: {e}"))?;
        if root.get("schema").and_then(TomlValue::as_str) != Some(MAP_SCHEMA) {
            return Err(format!("{MAP_PATH}: schema must be {MAP_SCHEMA:?}"));
        }
        let kind = |s: &str, at: &str| {
            PropositionKind::parse(s).ok_or_else(|| format!("{at}: unknown proposition kind {s:?}"))
        };
        let class = |s: &str, at: &str| {
            ClaimClass::parse(s).ok_or_else(|| format!("{at}: unknown claim class {s:?}"))
        };
        let mut branches = BTreeMap::new();
        for (i, t) in tables(&root, "branch")?.into_iter().enumerate() {
            let at = format!("branch[{i}]");
            let k = kind(s(t, "kind", &at)?, &at)?;
            let c = class(s(t, "class", &at)?, &at)?;
            if s(t, "id", &at)? != format!("{k}/{c}") {
                return Err(format!(
                    "{at}: `id` must be \"{k}/{c}\" (the CGR-07 row identity)"
                ));
            }
            let b = Branch {
                certificate: s(t, "certificate", &at)?.to_owned(),
                gates: gates(t, &at)?,
                keyed: flag(t, "keyed", false),
            };
            if branches.insert((k, c), b).is_some() {
                return Err(format!("{at}: branch {k}/{c} repeated"));
            }
        }
        for k in PropositionKind::ALL {
            if !branches.keys().any(|(bk, _)| bk == k) {
                return Err(format!(
                    "{MAP_PATH}: proposition kind {k} has no branch (the map is total)"
                ));
            }
        }
        let mut classes = BTreeMap::new();
        for (i, t) in tables(&root, "class")?.into_iter().enumerate() {
            let at = format!("class[{i}]");
            let c = class(s(t, "id", &at)?, &at)?;
            let row = ClassRow {
                regime: s(t, "regime", &at)?.to_owned(),
                supported: flag(t, "supported", false),
                gates: gates(t, &at)?,
                keyed: flag(t, "keyed", false),
                codes: strs(t, "codes", &at)?.into_iter().collect(),
            };
            if classes.insert(c, row).is_some() {
                return Err(format!("{at}: class {c} repeated"));
            }
        }
        for c in ClaimClass::ALL {
            if !classes.contains_key(c) {
                return Err(format!("{MAP_PATH}: claim class {c} has no row"));
            }
        }
        let mut exactness = BTreeMap::new();
        for (i, t) in tables(&root, "exactness")?.into_iter().enumerate() {
            let at = format!("exactness[{i}]");
            let id = s(t, "id", &at)?;
            let e =
                Exactness::parse(id).ok_or_else(|| format!("{at}: unknown exactness {id:?}"))?;
            let row = ExactRow {
                supported: flag(t, "supported", false),
                gates: gates(t, &at)?,
                one_of_prefix: opt_s(t, "one_of_prefix"),
            };
            if exactness.insert(e, row).is_some() {
                return Err(format!("{at}: exactness {e} repeated"));
            }
        }
        for e in Exactness::ALL {
            if !exactness.contains_key(e) {
                return Err(format!("{MAP_PATH}: exactness {e} has no row"));
            }
        }
        let mut keyed = Vec::new();
        let mut keyed_ids = BTreeSet::new();
        for (i, t) in tables(&root, "keyed")?.into_iter().enumerate() {
            let at = format!("keyed[{i}]");
            let row = KeyedRow {
                kind: opt_s(t, "kind").map(|k| kind(&k, &at)).transpose()?,
                class: opt_s(t, "class").map(|c| class(&c, &at)).transpose()?,
                image: opt_s(t, "image"),
                qoi: opt_s(t, "qoi"),
                rung: opt_s(t, "rung"),
                gates: gates(t, &at)?,
            };
            let id = s(t, "id", &at)?.to_owned();
            if !keyed_ids.insert(id.clone()) {
                return Err(format!("{at}: keyed id {id} repeated"));
            }
            if row.kind.is_none() && row.class.is_none() {
                return Err(format!("{at}: names neither a kind nor a class"));
            }
            if row.image.is_none() && row.qoi.is_none() && row.rung.is_none() {
                return Err(format!("{at}: names no image, qoi or rung"));
            }
            keyed.push(row);
        }
        let mut refusal_gates = BTreeMap::new();
        for (i, t) in tables(&root, "refusal")?.into_iter().enumerate() {
            let at = format!("refusal[{i}]");
            let code = s(t, "code", &at)?.to_owned();
            if refusal_gates
                .insert(code.clone(), s(t, "gate", &at)?.to_owned())
                .is_some()
            {
                return Err(format!("{at}: refusal code {code} repeated"));
            }
        }
        let uses = |k: &str| -> Result<BTreeSet<UseKind>, String> {
            strs(&root, k, "map")?
                .iter()
                .map(|u| UseKind::parse(u).ok_or_else(|| format!("`{k}`: unknown use {u:?}")))
                .collect()
        };
        let none_uses_ceiling = uses("none_uses_ceiling")?;
        let definitional_kinds = strs(&root, "definitional_kinds", "map")?
            .iter()
            .map(|k| kind(k, "definitional_kinds"))
            .collect::<Result<_, _>>()?;
        Ok(FloorMap {
            branches,
            classes,
            exactness,
            keyed,
            refusal_gates,
            default_refusal_gate: s(&root, "default_refusal_gate", "map")?.to_owned(),
            none_uses_ceiling,
            definitional_kinds,
            model_free_images: strs(&root, "model_free_images", "map")?
                .into_iter()
                .collect(),
        })
    }

    /// The committed map under `root`.
    pub fn load(root: &Path) -> Result<FloorMap, String> {
        FloorMap::parse(&crate::read_text(&root.join(MAP_PATH))?)
    }

    /// The classes a row of `kind` with `form` may carry: the kind's branches, plus `none` for an ordinal or contrast
    /// form (§49.1 `claim_class`; OPEN-VV-10).
    #[must_use]
    pub fn allowed_classes(&self, kind: PropositionKind, form: ClaimForm) -> BTreeSet<ClaimClass> {
        let mut out: BTreeSet<ClaimClass> = self
            .branches
            .keys()
            .filter(|(k, _)| *k == kind)
            .map(|(_, c)| *c)
            .collect();
        if matches!(form, ClaimForm::Ordinal | ClaimForm::AnchoredContrast) {
            out.insert(ClaimClass::None);
        }
        out
    }

    fn branch_for(&self, r: &Row) -> Option<&Branch> {
        self.branches
            .get(&(r.proposition_kind, r.claim_class))
            .or_else(|| {
                (r.claim_class == ClaimClass::None)
                    .then(|| {
                        self.branches
                            .iter()
                            .find(|((k, _), _)| *k == r.proposition_kind)
                            .map(|(_, b)| b)
                    })
                    .flatten()
            })
    }

    /// The floor of `r` (its required gates and one-of prefixes), plus the refusals met while computing it.
    #[must_use]
    pub fn floor(&self, r: &Row) -> (Floor, Vec<FloorFinding>) {
        let mut out = Vec::new();
        let mut f = Floor::default();
        let provider_known = r.provider_scope.is_some();
        let add = |g: &Gates, f: &mut Floor| {
            f.required.extend(g.floor.iter().cloned());
            if provider_known {
                f.required.extend(g.provider.iter().cloned());
            }
        };
        let allowed = self.allowed_classes(r.proposition_kind, r.claim_form);
        if !allowed.contains(&r.claim_class) {
            out.push(FloorFinding {
                class: "class-mismatch",
                detail: format!(
                    "claim_class {} on proposition_kind {}: the §48.12 map matches this kind only to {{{}}}, so its \
                     certificate or evidence regime does not match (INV-CLM-08)",
                    r.claim_class,
                    r.proposition_kind,
                    allowed
                        .iter()
                        .map(|c| c.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            });
        }
        let class_row = self.classes.get(&r.claim_class);
        match class_row {
            Some(c) if !c.supported => out.push(FloorFinding {
                class: "unsupported",
                detail: format!(
                    "claim_class {} ({}) is marked unsupported: no applicable battery or evidence regime is adopted",
                    r.claim_class, c.regime
                ),
            }),
            Some(c) => {
                add(&c.gates, &mut f);
                if !c.codes.is_empty() {
                    let code = refusal_code(r);
                    if !code.as_ref().is_some_and(|x| c.codes.contains(x)) {
                        out.push(FloorFinding {
                            class: "class-mismatch",
                            detail: format!(
                                "claim_class {} is only for rows refusing {{{}}}; this row refuses {}",
                                r.claim_class,
                                c.codes.iter().cloned().collect::<Vec<_>>().join(", "),
                                code.as_deref().unwrap_or("no stated code")
                            ),
                        });
                    }
                }
            }
            None => out.push(FloorFinding {
                class: "no-map-row",
                detail: format!("claim_class {} has no map row", r.claim_class),
            }),
        }
        let branch = self.branch_for(r);
        match branch {
            Some(b) => add(&b.gates, &mut f),
            None => out.push(FloorFinding {
                class: "no-map-row",
                detail: format!("proposition_kind {} has no map branch", r.proposition_kind),
            }),
        }
        for e in &r.exactness {
            match self.exactness.get(e) {
                Some(x) if x.supported => {
                    add(&x.gates, &mut f);
                    if let Some(p) = &x.one_of_prefix {
                        f.one_of_prefix.push(p.clone());
                    }
                }
                Some(_) => out.push(FloorFinding {
                    class: "unsupported",
                    detail: format!("exactness {e} is marked unsupported in the §48.12 map"),
                }),
                None => out.push(FloorFinding {
                    class: "no-map-row",
                    detail: format!("exactness {e} has no map row"),
                }),
            }
        }
        let matched: Vec<&KeyedRow> = self.keyed.iter().filter(|k| k.matches(r)).collect();
        for k in &matched {
            add(&k.gates, &mut f);
        }
        let need_kind_key = branch.is_some_and(|b| b.keyed);
        if need_kind_key && !matched.iter().any(|k| k.kind == Some(r.proposition_kind)) {
            out.push(FloorFinding {
                class: "no-map-row",
                detail: format!(
                    "proposition_kind {} needs a keyed map row (the identity, law or quantity its key names); none \
                     matches {}",
                    r.proposition_kind, r.key
                ),
            });
        }
        if class_row.is_some_and(|c| c.keyed)
            && !matched.iter().any(|k| k.class == Some(r.claim_class))
        {
            out.push(FloorFinding {
                class: "no-map-row",
                detail: format!(
                    "claim_class {} needs a keyed map row (the quantity balanced or the sampler); none matches {} at \
                     rung {}",
                    r.claim_class, r.key, r.rung
                ),
            });
        }
        if r.proposition_kind == PropositionKind::Refusal && r.claim_class == ClaimClass::None {
            let gate = refusal_code(r)
                .and_then(|c| self.refusal_gates.get(&c).cloned())
                .unwrap_or_else(|| self.default_refusal_gate.clone());
            f.required.insert(gate);
        }
        (f, out)
    }

    /// Rule 6 on one row.
    #[must_use]
    pub fn check_row(&self, r: &Row) -> Vec<FloorFinding> {
        let (f, mut out) = self.floor(r);
        let missing: Vec<&String> = f
            .required
            .iter()
            .filter(|g| !r.gate_battery.contains(*g))
            .collect();
        if !missing.is_empty() {
            out.push(FloorFinding {
                class: "missing-floor-gate",
                detail: format!(
                    "gate_battery lacks floor gate(s) {} fixed by its kind, class, exactness, rung and key{}",
                    missing
                        .iter()
                        .map(|g| g.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                    if r.provider_scope.is_some() {
                        " and its provider scope"
                    } else {
                        ""
                    }
                ),
            });
        }
        for p in &f.one_of_prefix {
            if !r.gate_battery.iter().any(|g| g.starts_with(p.as_str())) {
                out.push(FloorFinding {
                    class: "missing-floor-gate",
                    detail: format!(
                        "gate_battery holds no {p}* gate (an X-Est row carries CG3 relations)"
                    ),
                });
            }
        }
        if r.provider_scope.is_none() && r.gate == GateState::Green {
            out.push(FloorFinding {
                class: "null-provider-green",
                detail: "`provider_scope` is `null`: the row meets only its provider-independent floor and is never \
                         `green` (PD-52; §49.1)"
                    .into(),
            });
        }
        if r.claim_class == ClaimClass::None {
            let over: Vec<&str> = r
                .permitted_uses
                .iter()
                .filter(|u| !self.none_uses_ceiling.contains(&u.kind))
                .map(|u| u.kind.as_str())
                .collect();
            if !over.is_empty() {
                let definitional = self.definitional_kinds.contains(&r.proposition_kind);
                out.push(FloorFinding {
                    class: "uses-ceiling",
                    detail: format!(
                        "claim_class none caps permitted_uses at {{{}}} until G-CLM-01 passes (OPEN-VV-10); {} {}",
                        self.none_uses_ceiling
                            .iter()
                            .map(|u| u.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                        over.join(", "),
                        if definitional {
                            "needs a current K-VER ThresholdGrant admission (GR-7), and no admission reader exists \
                             yet (BD-450): refused"
                        } else {
                            "is refused: an exact evaluation certifies the evaluation, never the law's physical \
                             adequacy (§48.12)"
                        }
                    ),
                });
            }
        }
        out
    }
}

/// The §29.6 code a refusal row refuses, from the key convention (BD-059.03): a `refusal` row's `numerical_image` is
/// `refusal-<area>-<code>`, the lowercase of `FCHEM-<AREA>-<CODE>`. `None` when the row is not a refusal row or its
/// image does not follow the convention.
#[must_use]
pub fn refusal_code(r: &Row) -> Option<String> {
    if r.proposition_kind != PropositionKind::Refusal {
        return None;
    }
    let tail = r.key.numerical_image.strip_prefix("refusal-")?;
    let code = format!("FCHEM-{}", tail.to_ascii_uppercase());
    crate::journey::schema::is_canonical_refusal_code(&code).then_some(code)
}

/// True when `ident` names or extends `ClaimClass` (`ClaimClass`, `LocalClaimClass`, `ClaimClassExt`, …).
fn names_claim_class(ident: &str) -> bool {
    ident.contains("ClaimClass")
}

fn ident_after(s: &str, kw: &str) -> Option<String> {
    let rest = s.strip_prefix(kw)?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(
        rest.trim_start()
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect(),
    )
}

/// INV-CLM-08's grep arm over `(path, source)` pairs: a declared `enum` or `trait` whose name holds `ClaimClass`, and an
/// `impl` block for a `ClaimClass` type, each fail. Line comments are ignored. Returns `(path, line, text)`.
#[must_use]
pub fn grep_claim_class(files: &[(String, String)]) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    for (path, text) in files {
        for (n, raw) in text.lines().enumerate() {
            let code = raw.split("//").next().unwrap_or("").trim();
            let code = code
                .strip_prefix("pub(crate) ")
                .or_else(|| code.strip_prefix("pub "))
                .unwrap_or(code);
            let hit = ["enum", "trait", "struct", "type"]
                .iter()
                .filter_map(|kw| ident_after(code, kw))
                .any(|id| names_claim_class(&id))
                || (code.starts_with("impl")
                    && code
                        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
                        .any(|t| t.rsplit("::").next().is_some_and(names_claim_class)));
            if hit {
                out.push((path.clone(), n + 1, raw.trim().to_owned()));
            }
        }
    }
    out
}

/// The registry mirror's classes against fs-evidence's eight plus `none`; `Some(detail)` on a mismatch.
#[must_use]
pub fn mirror_mismatch() -> Option<String> {
    let mine: BTreeSet<&str> = ClaimClass::ALL.iter().map(|c| c.as_str()).collect();
    let mut want: BTreeSet<&str> = UPSTREAM_CLASSES.into_iter().collect();
    want.insert("none");
    (mine != want).then(|| {
        format!(
            "the registry's ClaimClass holds {{{}}}, not fs-evidence's eight classes and none",
            mine.into_iter().collect::<Vec<_>>().join(", ")
        )
    })
}

/// Every first-party `.rs` file under `root/crates` and `root/xtask` (skipping `target/`, dot-directories and the
/// out-of-git stores).
pub fn first_party_sources(root: &Path) -> Result<Vec<(String, String)>, String> {
    const SKIP: [&str; 6] = [
        "target",
        "evidence",
        "quarantine",
        "cache",
        "node_modules",
        "planning",
    ];
    let mut out = Vec::new();
    let mut stack: Vec<_> = ["crates", "xtask"]
        .iter()
        .map(|d| root.join(d))
        .filter(|p| p.is_dir())
        .collect();
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if p.is_dir() {
                if !name.starts_with('.') && !SKIP.contains(&name.as_str()) {
                    stack.push(p);
                }
            } else if name.ends_with(".rs") {
                let rel = p
                    .strip_prefix(root)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, crate::read_text(&p)?));
            }
        }
    }
    out.sort();
    Ok(out)
}
