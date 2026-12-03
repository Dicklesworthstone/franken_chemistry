//! Permission policy v1 (§6.0 rule 4; INV-CLM-71; ADR-071; BD-450.02): the reader of `registries/permission_policy.toml`
//! and its BLAKE3 fingerprint.
//!
//! **Schema** ([`POLICY_SCHEMA`], a strict TOML subset: `#` comments, top-level `key = "…"` lines, `[[ceiling]]` and
//! `[[output_policy]]` array-of-tables headers, basic strings and one-line arrays of basic strings). Top level:
//! `schema`, `version`, `status` (`v1`, or `test-only` for the crate's test fixture policy) and `amendment_route`. One
//! `[[ceiling]]` row per plan ceiling: `id`, `scope` (the provider scope the row binds), `uses` (the unordered set of
//! operation kinds the row allows; `SeedPrior` is also allowed by any non-empty row, IR-1), `quote` (the plan's ceiling
//! text), `citation` (its section and table cell), optional `reading` (how the quote reads into `uses`), `basis`
//! (required when `uses` is empty: the evidential reason), and optional `via = "composition-from-source"` (the scope
//! holds only what its source supports, NL-07). One `[[output_policy]]` row per output-kind ceiling (§39.8): `id`,
//! `kinds`, `quote`, `citation`.
//!
//! **Refused at load** (each as `FCHEM-CLM-PERMISSION-EXCEEDED` with the load error as detail, so every grant under the
//! policy refuses): a missing or unreadable file, any syntax outside the subset, an unknown key, a duplicate id or
//! scope, an unknown or repeated use label, a citation that is not a plan section, and a row that excludes a method
//! family by name alone (an `exclude*` key, or an empty `uses` whose `basis` is blank or only the family name;
//! INV-CLM-71).
//!
//! **Fingerprint.** `b3:` + BLAKE3 over the file's raw bytes, so any one-byte edit changes it. [`GrantContext::v1`]
//! loads the compiled-in file and [`GrantContext::from_path`] a file on disk; both accept only the pinned
//! [`V1_FINGERPRINT`] with status `v1`. Any other text is an amendment, which needs a new fingerprint registered with an
//! owner-approved ADR (§7.2) plus an independent admission route; until then it refuses.

use super::UsePermission;
use crate::refusal::{Refusal, RefusalCode, Result};
use std::path::Path;

/// The policy file's schema line.
pub const POLICY_SCHEMA: &str = "fchem.permission-policy.v1";
/// The checked-in policy, relative to the workspace root.
pub const POLICY_PATH: &str = "registries/permission_policy.toml";
/// The checked-in policy's bytes.
const POLICY_TEXT: &str = include_str!("../../../../registries/permission_policy.toml");
/// The fingerprint of permission policy v1: BLAKE3 of `registries/permission_policy.toml`'s bytes. Changing the file
/// without an amendment (a new fingerprint here, with its owner-approved ADR) makes every grant refuse.
pub const V1_FINGERPRINT: &str =
    "b3:0e5c08ca1eeb9a0fcae1202cc199e189a3c1b680db338d652507a4debd42616c";
/// Policy files above this size refuse before parsing.
const MAX_BYTES: usize = 1 << 20;
const VIA_COMPOSITION: &str = "composition-from-source";

/// Whether a policy is the pinned production v1 or the crate's test fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PolicyStatus {
    V1,
    /// The test-only fixture policy (BD-450.10): constructible only under `cfg(test)`.
    TestOnly,
}

/// One ceiling row.
#[derive(Clone, Debug, PartialEq)]
pub struct CeilingRow {
    id: String,
    scope: String,
    uses: Vec<UsePermission>,
    quote: String,
    citation: String,
    reading: Option<String>,
    basis: Option<String>,
    via_composition: bool,
}

impl CeilingRow {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }

    /// The kinds the row allows (an unordered set; listed in file order).
    pub fn uses(&self) -> &[UsePermission] {
        &self.uses
    }

    pub fn quote(&self) -> &str {
        &self.quote
    }

    pub fn citation(&self) -> &str {
        &self.citation
    }

    pub fn reading(&self) -> Option<&str> {
        self.reading.as_deref()
    }

    pub fn basis(&self) -> Option<&str> {
        self.basis.as_deref()
    }

    /// The scope holds only the grants its source supports, through composition (NL-07; §18.3).
    pub fn via_composition(&self) -> bool {
        self.via_composition
    }

    /// Whether the row allows `kind`: listed, or `SeedPrior` under any non-empty row (IR-1: any grant implies
    /// `PriorUse`).
    pub fn allows(&self, kind: UsePermission) -> bool {
        !self.via_composition
            && (self.uses.contains(&kind)
                || (kind == UsePermission::SeedPrior && !self.uses.is_empty()))
    }
}

/// One output-kind ceiling (§39.8). `grant()` does not read it; the passport and output beads do.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputPolicyRow {
    id: String,
    kinds: Vec<String>,
    quote: String,
    citation: String,
}

impl OutputPolicyRow {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn kinds(&self) -> &[String] {
        &self.kinds
    }

    pub fn quote(&self) -> &str {
        &self.quote
    }

    pub fn citation(&self) -> &str {
        &self.citation
    }
}

/// A loaded permission policy.
#[derive(Clone, Debug, PartialEq)]
pub struct PermissionPolicy {
    fingerprint: String,
    status: PolicyStatus,
    amendment_route: String,
    ceilings: Vec<CeilingRow>,
    outputs: Vec<OutputPolicyRow>,
}

impl PermissionPolicy {
    /// `b3:<hex64>` over the file's raw bytes.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    pub fn status(&self) -> PolicyStatus {
        self.status
    }

    pub fn amendment_route(&self) -> &str {
        &self.amendment_route
    }

    pub fn ceilings(&self) -> &[CeilingRow] {
        &self.ceilings
    }

    pub fn outputs(&self) -> &[OutputPolicyRow] {
        &self.outputs
    }

    /// The row binding `scope`, if any (scopes are unique, so file order never matters).
    pub fn row(&self, scope: &str) -> Option<&CeilingRow> {
        self.ceilings.iter().find(|row| row.scope == scope)
    }

    /// Test door: parse `text` without the v1 pin.
    #[cfg(test)]
    pub(crate) fn parse(text: &str) -> Result<Self> {
        parse(text)
    }
}

/// The policy one `grant()` context reads: loaded once (BD-450.02 step 2). A context whose policy did not load
/// refuses every grant with `FCHEM-CLM-PERMISSION-EXCEEDED`, carrying the load error.
#[derive(Clone, Debug, PartialEq)]
pub struct GrantContext {
    policy: std::result::Result<PermissionPolicy, Refusal>,
}

impl GrantContext {
    /// Policy v1: the compiled-in `registries/permission_policy.toml`, accepted only at [`V1_FINGERPRINT`].
    pub fn v1() -> Self {
        Self {
            policy: pinned(POLICY_TEXT.as_bytes()),
        }
    }

    /// A policy file on disk, accepted only at [`V1_FINGERPRINT`] (a missing, unreadable, malformed or amended file
    /// yields a context that refuses every grant).
    pub fn from_path(path: &Path) -> Self {
        let policy = match std::fs::read(path) {
            Ok(bytes) => pinned(&bytes),
            Err(e) => Err(load_error(&format!("{}: {e}", path.display()))),
        };
        Self { policy }
    }

    /// The loaded policy, or the load refusal.
    pub fn policy(&self) -> Result<&PermissionPolicy> {
        self.policy.as_ref().map_err(Clone::clone)
    }

    /// The fingerprint in force, when the policy loaded.
    pub fn fingerprint(&self) -> Option<&str> {
        self.policy.as_ref().ok().map(PermissionPolicy::fingerprint)
    }

    /// The test-only fixture policy (BD-450.10): its own fingerprint and status, never accepted outside tests.
    #[cfg(test)]
    pub(crate) fn test_only() -> Self {
        Self::unpinned(super::fixture::TEST_POLICY)
    }

    /// Test door: any text, parsed without the pin (row-order and one-byte-edit properties).
    #[cfg(test)]
    pub(crate) fn unpinned(text: &str) -> Self {
        Self {
            policy: parse(text),
        }
    }

    /// The compiled-in v1 text (tests permute and edit it).
    #[cfg(test)]
    pub(crate) fn v1_text() -> &'static str {
        POLICY_TEXT
    }
}

fn load_error(detail: &str) -> Refusal {
    Refusal::new(
        RefusalCode::PermissionExceeded,
        format!(
            "permission policy did not load ({detail}); every grant under it is refused (INV-CLM-71)"
        ),
        "Restore registries/permission_policy.toml (policy v1); an amended policy needs a new fingerprint registered \
         with an owner-approved ADR (§7.2) and an independent admission route.",
    )
}

fn fingerprint_of(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

fn pinned(bytes: &[u8]) -> std::result::Result<PermissionPolicy, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| load_error("not UTF-8"))?;
    let policy = parse(text)?;
    if policy.status != PolicyStatus::V1 {
        return Err(load_error(
            "status is not `v1`: a test-only policy is never accepted outside tests",
        ));
    }
    if policy.fingerprint != V1_FINGERPRINT {
        return Err(load_error(&format!(
            "fingerprint {} is not policy v1's {V1_FINGERPRINT}: an amendment needs a new fingerprint and an \
             owner-approved ADR",
            policy.fingerprint
        )));
    }
    Ok(policy)
}

// ---------------------------------------------------------------------------------------------------------------
// The TOML subset.

#[derive(Debug)]
enum Value {
    Str(String),
    List(Vec<String>),
}

struct Table {
    line: usize,
    entries: Vec<(String, Value)>,
}

fn syntax(line: usize, reason: &str) -> Refusal {
    load_error(&format!("line {line}: {reason}"))
}

fn basic_string(text: &str, line: usize) -> Result<(String, &str)> {
    let mut out = String::new();
    let mut chars = text.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((out, &text[i + 1..])),
            '\\' => match chars.next() {
                Some((_, '"')) => out.push('"'),
                Some((_, '\\')) => out.push('\\'),
                Some((_, 'n')) => out.push('\n'),
                _ => return Err(syntax(line, "unsupported escape")),
            },
            c if (c as u32) < 0x20 => return Err(syntax(line, "control character in a string")),
            c => out.push(c),
        }
    }
    Err(syntax(line, "unterminated string"))
}

fn after_value(rest: &str, line: usize) -> Result<()> {
    let rest = rest.trim_start();
    if rest.is_empty() || rest.starts_with('#') {
        Ok(())
    } else {
        Err(syntax(line, "trailing text after a value"))
    }
}

fn value(text: &str, line: usize) -> Result<Value> {
    let text = text.trim_start();
    if text.starts_with('"') {
        let (s, rest) = basic_string(text, line)?;
        after_value(rest, line)?;
        return Ok(Value::Str(s));
    }
    if let Some(mut rest) = text.strip_prefix('[') {
        let mut items = Vec::new();
        loop {
            rest = rest.trim_start();
            if let Some(after) = rest.strip_prefix(']') {
                after_value(after, line)?;
                return Ok(Value::List(items));
            }
            if !rest.starts_with('"') {
                return Err(syntax(
                    line,
                    "an array holds only basic strings, on one line",
                ));
            }
            let (s, after) = basic_string(rest, line)?;
            items.push(s);
            rest = after.trim_start();
            if let Some(after) = rest.strip_prefix(',') {
                rest = after;
            } else if !rest.starts_with(']') {
                return Err(syntax(line, "expected `,` or `]` in an array"));
            }
        }
    }
    Err(syntax(
        line,
        "a value is a basic string or a one-line array of basic strings",
    ))
}

fn is_key(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn tables(text: &str) -> Result<(Table, Vec<(String, Table)>)> {
    if text.len() > MAX_BYTES {
        return Err(load_error("file above 1 MiB"));
    }
    let mut top = Table {
        line: 0,
        entries: Vec::new(),
    };
    let mut arrays: Vec<(String, Table)> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(name) = trimmed
            .strip_prefix("[[")
            .and_then(|t| t.strip_suffix("]]"))
        {
            if !is_key(name) {
                return Err(syntax(line, "bad array-of-tables header"));
            }
            arrays.push((
                name.to_owned(),
                Table {
                    line,
                    entries: Vec::new(),
                },
            ));
            continue;
        }
        if trimmed.starts_with('[') {
            return Err(syntax(line, "only `[[name]]` headers are allowed"));
        }
        let (key, rest) = trimmed
            .split_once('=')
            .ok_or_else(|| syntax(line, "expected `key = value`"))?;
        let key = key.trim();
        if !is_key(key) {
            return Err(syntax(line, &format!("bad key {key:?}")));
        }
        let value = value(rest, line)?;
        let table = match arrays.last_mut() {
            Some((_, table)) => table,
            None => &mut top,
        };
        if table.entries.iter().any(|(k, _)| k == key) {
            return Err(syntax(line, &format!("duplicate key `{key}`")));
        }
        table.entries.push((key.to_owned(), value));
    }
    Ok((top, arrays))
}

struct Fields<'a> {
    table: &'a Table,
    what: String,
    taken: Vec<&'static str>,
}

impl<'a> Fields<'a> {
    fn new(table: &'a Table, what: &str) -> Self {
        Self {
            table,
            what: format!("{what} at line {}", table.line),
            taken: Vec::new(),
        }
    }

    fn get(&mut self, key: &'static str) -> Option<&'a Value> {
        self.taken.push(key);
        self.table
            .entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    fn opt_str(&mut self, key: &'static str) -> Result<Option<&'a str>> {
        match self.get(key) {
            None => Ok(None),
            Some(Value::Str(s)) => Ok(Some(s)),
            Some(_) => Err(load_error(&format!(
                "{}: `{key}` must be a string",
                self.what
            ))),
        }
    }

    fn string(&mut self, key: &'static str) -> Result<&'a str> {
        let what = self.what.clone();
        let s = self
            .opt_str(key)?
            .ok_or_else(|| load_error(&format!("{what}: missing `{key}`")))?;
        if s.trim().is_empty() {
            return Err(load_error(&format!("{what}: `{key}` is blank")));
        }
        Ok(s)
    }

    fn list(&mut self, key: &'static str) -> Result<&'a [String]> {
        match self.get(key) {
            Some(Value::List(items)) => Ok(items),
            Some(_) => Err(load_error(&format!(
                "{}: `{key}` must be an array",
                self.what
            ))),
            None => Err(load_error(&format!("{}: missing `{key}`", self.what))),
        }
    }

    fn finish(self) -> Result<()> {
        for (key, _) in &self.table.entries {
            if key.starts_with("exclude") {
                return Err(load_error(&format!(
                    "{}: `{key}` excludes a method family by name; no row excludes a method family by name alone \
                     (INV-CLM-71)",
                    self.what
                )));
            }
            if !self.taken.contains(&key.as_str()) {
                return Err(load_error(&format!("{}: unknown key `{key}`", self.what)));
            }
        }
        Ok(())
    }
}

fn row_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.'))
}

fn ceiling(table: &Table) -> Result<CeilingRow> {
    let mut f = Fields::new(table, "[[ceiling]]");
    let id = f.string("id")?.to_owned();
    let scope = f.string("scope")?.to_owned();
    if !row_id(&id) || !row_id(&scope) {
        return Err(load_error(&format!(
            "ceiling {id:?}: id and scope are [a-z0-9.-]"
        )));
    }
    let mut uses = Vec::new();
    for label in f.list("uses")? {
        let kind = UsePermission::parse(label).ok_or_else(|| {
            load_error(&format!(
                "ceiling {id}: {label:?} is not an operation kind (SeedPrior, Rank, AnchoredDelta, AbsoluteThreshold); \
                 `uses` is an unordered set, never an ordering"
            ))
        })?;
        if uses.contains(&kind) {
            return Err(load_error(&format!("ceiling {id}: `uses` repeats {kind}")));
        }
        uses.push(kind);
    }
    let quote = f.string("quote")?.to_owned();
    let citation = f.string("citation")?.to_owned();
    if !citation.starts_with('§') {
        return Err(load_error(&format!(
            "ceiling {id}: citation {citation:?} does not name a plan section"
        )));
    }
    let reading = f.opt_str("reading")?.map(str::to_owned);
    let basis = f.opt_str("basis")?.map(str::to_owned);
    let via = f.opt_str("via")?;
    let via_composition = match via {
        None => false,
        Some(VIA_COMPOSITION) => true,
        Some(other) => {
            return Err(load_error(&format!(
                "ceiling {id}: unknown `via` {other:?}"
            )));
        }
    };
    f.finish()?;
    if uses.is_empty() {
        let basis_text = basis.as_deref().unwrap_or("").trim().to_lowercase();
        let family_only = basis_text.is_empty()
            || basis_text == scope.to_lowercase()
            || scope.split('.').any(|segment| basis_text == segment)
            || basis_text == id.to_lowercase();
        if family_only {
            return Err(load_error(&format!(
                "ceiling {id}: an empty `uses` needs an evidential `basis`, not the method family's name; no row \
                 excludes a method family by name alone (INV-CLM-71)"
            )));
        }
    }
    Ok(CeilingRow {
        id,
        scope,
        uses,
        quote,
        citation,
        reading,
        basis,
        via_composition,
    })
}

fn output_policy(table: &Table) -> Result<OutputPolicyRow> {
    let mut f = Fields::new(table, "[[output_policy]]");
    let id = f.string("id")?.to_owned();
    let kinds = f.list("kinds")?.to_vec();
    let quote = f.string("quote")?.to_owned();
    let citation = f.string("citation")?.to_owned();
    f.finish()?;
    if kinds.is_empty() || !citation.starts_with('§') || !row_id(&id) {
        return Err(load_error(&format!(
            "output policy {id:?}: needs an id, kinds and a plan citation"
        )));
    }
    Ok(OutputPolicyRow {
        id,
        kinds,
        quote,
        citation,
    })
}

fn parse(text: &str) -> Result<PermissionPolicy> {
    let (top, arrays) = tables(text)?;
    let mut f = Fields::new(&top, "top level");
    let schema = f.string("schema")?;
    if schema != POLICY_SCHEMA {
        return Err(load_error(&format!(
            "schema {schema:?} is not {POLICY_SCHEMA:?}"
        )));
    }
    let version = f.string("version")?;
    if version != "1" {
        return Err(load_error(&format!("version {version:?} is not \"1\"")));
    }
    let status = match f.string("status")? {
        "v1" => PolicyStatus::V1,
        "test-only" => PolicyStatus::TestOnly,
        other => {
            return Err(load_error(&format!(
                "status {other:?} is neither v1 nor test-only"
            )));
        }
    };
    let amendment_route = f.string("amendment_route")?.to_owned();
    f.finish()?;
    let mut ceilings: Vec<CeilingRow> = Vec::new();
    let mut outputs: Vec<OutputPolicyRow> = Vec::new();
    for (name, table) in &arrays {
        match name.as_str() {
            "ceiling" => {
                let row = ceiling(table)?;
                if ceilings
                    .iter()
                    .any(|r| r.id == row.id || r.scope == row.scope)
                {
                    return Err(load_error(&format!(
                        "ceiling {}: duplicate id or scope {}",
                        row.id, row.scope
                    )));
                }
                ceilings.push(row);
            }
            "output_policy" => {
                let row = output_policy(table)?;
                if outputs.iter().any(|r| r.id == row.id) || ceilings.iter().any(|r| r.id == row.id)
                {
                    return Err(load_error(&format!(
                        "output policy {}: duplicate id",
                        row.id
                    )));
                }
                outputs.push(row);
            }
            other => {
                return Err(syntax(table.line, &format!("unknown table `[[{other}]]`")));
            }
        }
    }
    if ceilings.is_empty() {
        return Err(load_error("no [[ceiling]] rows"));
    }
    Ok(PermissionPolicy {
        fingerprint: fingerprint_of(text.as_bytes()),
        status,
        amendment_route,
        ceilings,
        outputs,
    })
}

#[cfg(test)]
mod tests {
    use super::{GrantContext, PermissionPolicy, PolicyStatus, V1_FINGERPRINT, fingerprint_of};
    use crate::permission::UsePermission;
    use crate::refusal::RefusalCode;

    #[test]
    fn v1_loads_pinned_with_every_row_cited() {
        let ctx = GrantContext::v1();
        let policy = ctx
            .policy()
            .expect("policy v1 loads at its pinned fingerprint");
        assert_eq!(policy.fingerprint(), V1_FINGERPRINT);
        assert_eq!(policy.status(), PolicyStatus::V1);
        assert_eq!(
            fingerprint_of(GrantContext::v1_text().as_bytes()),
            V1_FINGERPRINT
        );
        assert!(
            policy.ceilings().len() >= 25,
            "{} rows",
            policy.ceilings().len()
        );
        for row in policy.ceilings() {
            assert!(
                row.citation().starts_with('§') && !row.quote().is_empty(),
                "{}",
                row.id()
            );
        }
        // The rows the plan's cited sections state (BD-450.03), spot-checked by scope.
        let network = policy.row("sr1b.network").expect("§15 row");
        assert_eq!(network.uses(), &[UsePermission::Rank]);
        assert!(
            network.allows(UsePermission::SeedPrior)
                && !network.allows(UsePermission::AbsoluteThreshold)
        );
        let gc = policy.row("sr1a.gc").expect("§14 row");
        assert!(gc.allows(UsePermission::Rank) && !gc.allows(UsePermission::AbsoluteThreshold));
        let w5 = policy.row("md.w5").expect("§12.2 W5 row");
        assert!(w5.uses().is_empty() && w5.basis().is_some());
        assert!(policy.row("srm.mlip").expect("§18.3 row").via_composition());
        assert_eq!(policy.outputs().len(), 1, "§39.8's output-kind row");
    }

    #[test]
    fn fingerprint_is_stable_and_a_one_byte_edit_changes_it_and_refuses() {
        let text = GrantContext::v1_text();
        let a = PermissionPolicy::parse(text).unwrap();
        let b = PermissionPolicy::parse(text).unwrap();
        assert_eq!(a.fingerprint(), b.fingerprint(), "stable across reads");
        // One byte inside a comment: same rows, different fingerprint, and the pinned loader refuses it.
        let edited = text.replacen("# ", "#!", 1);
        assert_eq!(edited.len(), text.len());
        let c = PermissionPolicy::parse(&edited).unwrap();
        assert_ne!(c.fingerprint(), a.fingerprint());
        assert_eq!(c.ceilings(), a.ceilings());
        let dir = std::env::temp_dir().join(format!("fchem-claim-policy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("permission_policy.toml");
        std::fs::write(&path, &edited).unwrap();
        let refused = GrantContext::from_path(&path).policy().unwrap_err();
        assert_eq!(refused.code, RefusalCode::PermissionExceeded);
        assert!(
            refused.reason.contains("not policy v1"),
            "{}",
            refused.reason
        );
        std::fs::write(&path, text).unwrap();
        assert!(
            GrantContext::from_path(&path).policy().is_ok(),
            "the unedited bytes load from disk"
        );
    }

    #[test]
    fn missing_and_malformed_files_refuse_with_the_load_error() {
        let path = std::env::temp_dir()
            .join("fchem-claim-no-such-directory")
            .join("permission_policy.toml");
        let refusal = GrantContext::from_path(&path).policy().unwrap_err();
        assert_eq!(refusal.code, RefusalCode::PermissionExceeded);
        assert!(
            refusal.reason.contains("fchem-claim-no-such-directory"),
            "{}",
            refusal.reason
        );
        let text = GrantContext::v1_text();
        for (name, bad) in [
            ("unterminated", text.replacen("quote = \"", "quote = '", 1)),
            ("table header", format!("{text}\n[ceiling]\n")),
            (
                "unknown key",
                text.replacen("[[ceiling]]\n", "[[ceiling]]\nlevel = \"3\"\n", 1),
            ),
            (
                "ordered uses",
                text.replacen("uses = [\"Rank\"]", "uses = [\"SeedPrior < Rank\"]", 1),
            ),
            (
                "repeated use",
                text.replacen("uses = [\"Rank\"]", "uses = [\"Rank\", \"Rank\"]", 1),
            ),
            (
                "schema",
                text.replacen(super::POLICY_SCHEMA, "fchem.permission-policy.v0", 1),
            ),
        ] {
            assert_ne!(bad, text, "{name}: the edit applied");
            let refusal = GrantContext::unpinned(&bad).policy().unwrap_err();
            assert_eq!(refusal.code, RefusalCode::PermissionExceeded, "{name}");
            assert!(
                refusal.reason.contains("did not load"),
                "{name}: {}",
                refusal.reason
            );
        }
    }

    #[test]
    fn a_row_excluding_a_method_family_by_name_alone_is_refused_at_load() {
        let head = "schema = \"fchem.permission-policy.v1\"\nversion = \"1\"\nstatus = \"test-only\"\n\
                    amendment_route = \"test\"\n";
        let ok_row = "[[ceiling]]\nid = \"a\"\nscope = \"sr1b.network\"\nuses = [\"Rank\"]\nquote = \"Rank\"\n\
                      citation = \"§15\"\n";
        assert!(PermissionPolicy::parse(&format!("{head}{ok_row}")).is_ok());
        for planted in [
            // An exclusion key naming a family.
            "[[ceiling]]\nid = \"md\"\nscope = \"sr3.md\"\nuses = [\"SeedPrior\"]\nquote = \"q\"\ncitation = \"§17\"\n\
             exclude_family = \"md\"\n",
            // An empty row whose only reason is the family's name.
            "[[ceiling]]\nid = \"md\"\nscope = \"sr3.md\"\nuses = []\nquote = \"q\"\ncitation = \"§17\"\nbasis = \"md\"\n",
            // An empty row with no reason at all.
            "[[ceiling]]\nid = \"md\"\nscope = \"sr3.md\"\nuses = []\nquote = \"q\"\ncitation = \"§17\"\n",
        ] {
            let refusal = PermissionPolicy::parse(&format!("{head}{ok_row}{planted}")).unwrap_err();
            assert_eq!(refusal.code, RefusalCode::PermissionExceeded);
            assert!(
                refusal.reason.contains("by name alone"),
                "{}",
                refusal.reason
            );
        }
        // An empty row with an evidential basis loads.
        let honest = "[[ceiling]]\nid = \"w5\"\nscope = \"md.w5\"\nuses = []\nquote = \"refused\"\ncitation = \"§12.2\"\n\
                      basis = \"physical timescale gap\"\n";
        assert!(PermissionPolicy::parse(&format!("{head}{ok_row}{honest}")).is_ok());
    }

    #[test]
    fn a_test_only_policy_is_never_accepted_by_the_pinned_loaders() {
        let test = GrantContext::test_only();
        let policy = test.policy().expect("the fixture policy parses");
        assert_eq!(policy.status(), PolicyStatus::TestOnly);
        assert_ne!(policy.fingerprint(), V1_FINGERPRINT);
        let dir =
            std::env::temp_dir().join(format!("fchem-claim-policy-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test_policy.toml");
        std::fs::write(&path, crate::permission::fixture::TEST_POLICY).unwrap();
        let refusal = GrantContext::from_path(&path).policy().unwrap_err();
        assert!(refusal.reason.contains("test-only"), "{}", refusal.reason);
    }
}
