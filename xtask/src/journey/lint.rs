//! Std-only INV-WEDGE-01 identifier lint and constant-and-branch lint
//! (BD-018.03, BD-018.04, BD-018.05; plan §37.2, §47.5; PD-455).

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};
use std::path::Path;

use crate::check_layers::is_core_crate;
use crate::check_schedule::WorkspaceMetadata;
use crate::journey::schema::parse_and_validate_index;
use crate::json::format_json_string as jstr;
use crate::loc::count::{collect_rs_files, is_cfg_test_attr};
use crate::read_text;
use crate::registry_toml::{TomlValue, parse_toml};

/// Built-in flagship/journey identifiers banned by INV-WEDGE-01 (§37.2).
pub const BUILTIN_FORBIDDEN_IDENTIFIERS: &[&str] = &["J-A", "J-B", "softtouch", "coating-flagship"];

/// Scientific material/phenomenon names explicitly permitted by INV-WEDGE-01 (§37.2).
pub const PERMITTED_SCIENTIFIC_NAMES: &[&str] = &[
    "foam",
    "cellular solid",
    "coating",
    "polymer network",
    "capsule population",
    "contact mechanics",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WedgeRuleKind {
    CratePath,
    ModulePath,
    PublicType,
    CfgFeature,
    ConstantOrBranch,
}

impl WedgeRuleKind {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::CratePath => "INV-WEDGE-01/crate-path",
            Self::ModulePath => "INV-WEDGE-01/module-path",
            Self::PublicType => "INV-WEDGE-01/public-type",
            Self::CfgFeature => "INV-WEDGE-01/cfg-feature",
            Self::ConstantOrBranch => "INV-WEDGE-01/constant-or-branch",
        }
    }
}

impl fmt::Display for WedgeRuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WedgeFinding {
    pub rule: WedgeRuleKind,
    pub crate_name: String,
    pub file: String,
    pub line: Option<usize>,
    pub identifier: String,
    pub detail: String,
}

impl WedgeFinding {
    #[must_use]
    pub fn to_json_object(&self) -> String {
        let ln = self
            .line
            .map_or_else(|| "null".to_string(), |n| n.to_string());
        format!(
            "{{\"rule\":{},\"crate\":{},\"file\":{},\"line\":{ln},\"identifier\":{},\"detail\":{}}}",
            jstr(self.rule.code()),
            jstr(&self.crate_name),
            jstr(&self.file),
            jstr(&self.identifier),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for WedgeFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] crate `{}` at {}",
            self.rule, self.crate_name, self.file
        )?;
        if let Some(ln) = self.line {
            write!(f, ":{ln}")?;
        }
        write!(f, " (id `{}`): {}", self.identifier, self.detail)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WedgeLintVerdict {
    pub checked_crates: usize,
    pub findings: Vec<WedgeFinding>,
}

impl WedgeLintVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_rule(&self, rule: WedgeRuleKind) -> bool {
        self.findings.iter().any(|f| f.rule == rule)
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mut out = format!(
            "{{\"ok\":{},\"checked_crates\":{},\"findings\":[",
            self.is_ok(),
            self.checked_crates
        );
        for (i, f) in self.findings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}", f.to_json_object());
        }
        out.push_str("]}");
        out
    }
}

impl fmt::Display for WedgeLintVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{tag} INV-WEDGE-01 lint: checked_crates={}, findings={}",
            self.checked_crates,
            self.findings.len()
        )?;
        for fnd in &self.findings {
            writeln!(f, "  - {fnd}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CompiledIdentifier {
    raw: String,
    segments: Vec<String>,
    concat: String,
}

/// Dynamic INV-WEDGE-01 identifier list: built-ins + `INDEX.toml` + `tasks/*.req` + confidential labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentifierList {
    entries: Vec<CompiledIdentifier>,
}

impl IdentifierList {
    #[must_use]
    pub fn builtin() -> Self {
        Self::from_raw(BUILTIN_FORBIDDEN_IDENTIFIERS.iter().copied())
    }

    #[must_use]
    pub fn from_raw<'a, I>(raw_ids: I) -> Self
    where
        I: IntoIterator<Item = &'a str>,
    {
        let mut set = BTreeSet::new();
        for s in BUILTIN_FORBIDDEN_IDENTIFIERS {
            set.insert((*s).to_string());
        }
        for s in raw_ids {
            let t = s.trim();
            if !t.is_empty() {
                set.insert(t.to_string());
            }
        }
        let entries = set
            .into_iter()
            .filter_map(|raw| {
                let segments: Vec<String> =
                    split_segments(&raw).into_iter().map(|(s, _)| s).collect();
                let concat: String = segments.concat();
                (!segments.is_empty()).then_some(CompiledIdentifier {
                    raw,
                    segments,
                    concat,
                })
            })
            .collect();
        Self { entries }
    }

    /// Load identifier list from `data/journeys/` (`INDEX.toml` + `*/tasks/*.req`) and optional
    /// operator-maintained `registries/confidential_labels.toml`.
    pub fn load(
        journeys_dir: Option<&Path>,
        confidential_labels_path: Option<&Path>,
    ) -> Result<Self, String> {
        let mut collected = BTreeSet::new();
        for s in BUILTIN_FORBIDDEN_IDENTIFIERS {
            collected.insert((*s).to_string());
        }
        if let Some(jdir) = journeys_dir {
            let idx_p = jdir.join("INDEX.toml");
            if idx_p.is_file() {
                let raw = read_text(&idx_p)?;
                if let Ok(index) = parse_and_validate_index("INDEX.toml", &raw) {
                    for j in index.journeys {
                        collected.insert(j.id);
                        collected.insert(j.flagship);
                        for a in j.aliases {
                            collected.insert(a);
                        }
                    }
                }
            }
            if jdir.is_dir() {
                for ent in std::fs::read_dir(jdir)
                    .map_err(|e| format!("read `{}`: {e}", jdir.display()))?
                {
                    let p = ent
                        .map_err(|e| format!("iter `{}`: {e}", jdir.display()))?
                        .path();
                    let tdir = p.join("tasks");
                    if tdir.is_dir() {
                        for tent in std::fs::read_dir(&tdir)
                            .map_err(|e| format!("read `{}`: {e}", tdir.display()))?
                        {
                            let tp = tent
                                .map_err(|e| format!("iter `{}`: {e}", tdir.display()))?
                                .path();
                            if tp.extension().and_then(|s| s.to_str()) == Some("req")
                                && let Some(stem) = tp.file_stem().and_then(|s| s.to_str())
                                && !stem.is_empty()
                            {
                                collected.insert(stem.to_string());
                            }
                        }
                    }
                }
            }
        }
        if let Some(cp) = confidential_labels_path {
            let raw = read_text(cp)?;
            let parsed =
                parse_toml(&raw).map_err(|e| format!("malformed `{}` ({e})", cp.display()))?;
            if let Some(arr) = parsed.get("labels").and_then(TomlValue::as_array) {
                for item in arr {
                    let s = item.as_str().ok_or_else(|| {
                        format!("`{}`: `labels` entries must be strings", cp.display())
                    })?;
                    if !s.trim().is_empty() {
                        collected.insert(s.trim().to_string());
                    }
                }
            }
        }
        Ok(Self::from_raw(collected.iter().map(String::as_str)))
    }

    #[must_use]
    pub fn raw_identifiers(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.raw.as_str()).collect()
    }

    /// Return the first matching forbidden identifier if `candidate` carries one.
    #[must_use]
    pub fn match_identifier(&self, candidate: &str) -> Option<String> {
        let trimmed = candidate.trim();
        if trimmed.is_empty() {
            return None;
        }
        let segs_meta = split_segments(trimmed);
        if segs_meta.is_empty() {
            return None;
        }
        let segs: Vec<&str> = segs_meta.iter().map(|(s, _)| s.as_str()).collect();
        if let Some(pat) = match_task_or_journey_pattern(&segs) {
            return Some(pat);
        }
        let lower_whole = trimmed.to_ascii_lowercase();
        for entry in &self.entries {
            if lower_whole == entry.raw.to_ascii_lowercase() {
                return Some(entry.raw.clone());
            }
            if segs.len() >= entry.segments.len()
                && segs
                    .windows(entry.segments.len())
                    .any(|w| w.iter().zip(&entry.segments).all(|(a, b)| *a == b.as_str()))
            {
                return Some(entry.raw.clone());
            }
            let max_win = entry.segments.len().max(2).min(segs.len());
            for (start, (_, start_all_upper)) in segs_meta.iter().enumerate() {
                let mut cat = String::new();
                for (offset, seg) in segs[start..(start + max_win).min(segs.len())]
                    .iter()
                    .enumerate()
                {
                    cat.push_str(seg);
                    if cat == entry.concat {
                        let single = offset == 0;
                        if entry.concat.len() >= 3 || !single || *start_all_upper || segs.len() == 1
                        {
                            return Some(entry.raw.clone());
                        }
                    }
                }
            }
            if entry.concat.len() >= 6 && segs.iter().any(|s| s.contains(&entry.concat)) {
                return Some(entry.raw.clone());
            }
        }
        None
    }

    /// Return a matching forbidden identifier if string literal `lit` embeds or equals one.
    #[must_use]
    pub fn match_literal(&self, lit: &str) -> Option<String> {
        let trimmed = lit.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some(m) = self.match_identifier(trimmed) {
            return Some(m);
        }
        for tok in trimmed
            .split(|c: char| c.is_ascii_whitespace() || matches!(c, '/' | '\\' | ':' | ',' | ';'))
        {
            if let Some(m) = self.match_identifier(tok) {
                return Some(m);
            }
        }
        None
    }
}

fn match_task_or_journey_pattern(segs: &[&str]) -> Option<String> {
    // Pattern: TASK-J-<letter>-<digits>-<digits>
    for w in segs.windows(5) {
        if w[0] == "task"
            && w[1] == "j"
            && w[2].len() == 1
            && w[2].bytes().all(|b| b.is_ascii_alphabetic())
            && w[3].bytes().all(|b| b.is_ascii_digit())
            && w[4].bytes().all(|b| b.is_ascii_digit())
        {
            return Some(format!(
                "TASK-J-{}-{}-{}",
                w[2].to_ascii_uppercase(),
                w[3],
                w[4]
            ));
        }
    }
    // Pattern: J-<letter>-<2 digits> (e.g. J-A-01, J-B-02, J-C-01)
    for w in segs.windows(3) {
        if w[0] == "j"
            && w[1].len() == 1
            && w[1].bytes().all(|b| b.is_ascii_alphabetic())
            && w[2].len() == 2
            && w[2].bytes().all(|b| b.is_ascii_digit())
        {
            return Some(format!("J-{}-{}", w[1].to_ascii_uppercase(), w[2]));
        }
    }
    None
}

/// Split an identifier into lowercase segments and whether the original segment was all-uppercase.
fn split_segments(raw: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for chunk in raw.split(|c: char| !c.is_ascii_alphanumeric()) {
        if chunk.is_empty() {
            continue;
        }
        let b = chunk.as_bytes();
        let mut start = 0usize;
        for i in 1..b.len() {
            let prev = b[i - 1];
            let cur = b[i];
            let next = b.get(i + 1).copied();
            let boundary = (prev.is_ascii_lowercase() && cur.is_ascii_uppercase())
                || (prev.is_ascii_alphabetic() && cur.is_ascii_digit())
                || (prev.is_ascii_digit() && cur.is_ascii_alphabetic())
                || (prev.is_ascii_uppercase()
                    && cur.is_ascii_uppercase()
                    && next.is_some_and(|n| n.is_ascii_lowercase()));
            if boundary {
                push_seg(&chunk[start..i], &mut out);
                start = i;
            }
        }
        push_seg(&chunk[start..], &mut out);
    }
    out
}

fn push_seg(slice: &str, out: &mut Vec<(String, bool)>) {
    if slice.is_empty() {
        return;
    }
    let all_upper = slice.len() >= 2 && slice.bytes().all(|b| b.is_ascii_uppercase());
    out.push((slice.to_ascii_lowercase(), all_upper));
}

/// Check workspace member crate names and manifest paths for INV-WEDGE-01 identifiers.
#[must_use]
pub fn lint_crate_paths(metadata: &WorkspaceMetadata, ids: &IdentifierList) -> Vec<WedgeFinding> {
    let mids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let ws_root = metadata.workspace_root.replace('\\', "/");
    let mut pkgs: Vec<&_> = metadata
        .packages
        .iter()
        .filter(|p| mids.contains(p.id.as_str()))
        .collect();
    pkgs.sort_by(|a, b| a.name.cmp(&b.name));
    let mut findings = Vec::new();
    for pkg in pkgs {
        let rel_manifest = strip_root(&pkg.manifest_path, &ws_root);
        let crate_dir_rel = Path::new(&rel_manifest)
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        if let Some(hit) = ids.match_identifier(&pkg.name) {
            findings.push(WedgeFinding {
                rule: WedgeRuleKind::CratePath,
                crate_name: pkg.name.clone(),
                file: rel_manifest.clone(),
                line: None,
                identifier: hit.clone(),
                detail: format!(
                    "crate name `{}` carries flagship/journey identifier `{hit}`",
                    pkg.name
                ),
            });
        } else if !crate_dir_rel.is_empty()
            && let Some(hit) = ids.match_identifier(&crate_dir_rel)
        {
            findings.push(WedgeFinding {
                rule: WedgeRuleKind::CratePath,
                crate_name: pkg.name.clone(),
                file: rel_manifest.clone(),
                line: None,
                identifier: hit.clone(),
                detail: format!(
                    "crate path `{crate_dir_rel}` carries flagship/journey identifier `{hit}`"
                ),
            });
        }
    }
    findings
}

/// Run both INV-WEDGE-01 lints (identifier + constant-and-branch) over one crate directory.
pub fn lint_crate_dir(
    crate_name: &str,
    crate_dir: &Path,
    crate_rel_path: Option<&str>,
    is_core: bool,
    ids: &IdentifierList,
) -> Result<Vec<WedgeFinding>, String> {
    let mut findings = Vec::new();
    if let Some(hit) = ids.match_identifier(crate_name) {
        findings.push(WedgeFinding {
            rule: WedgeRuleKind::CratePath,
            crate_name: crate_name.into(),
            file: "Cargo.toml".into(),
            line: None,
            identifier: hit.clone(),
            detail: format!(
                "crate name `{crate_name}` carries flagship/journey identifier `{hit}`"
            ),
        });
    } else if let Some(rel) = crate_rel_path
        && let Some(hit) = ids.match_identifier(rel)
    {
        findings.push(WedgeFinding {
            rule: WedgeRuleKind::CratePath,
            crate_name: crate_name.into(),
            file: format!("{rel}/Cargo.toml"),
            line: None,
            identifier: hit.clone(),
            detail: format!("crate path `{rel}` carries flagship/journey identifier `{hit}`"),
        });
    }

    let manifest_p = crate_dir.join("Cargo.toml");
    if manifest_p.is_file() {
        let raw = read_text(&manifest_p)?;
        if let Ok(parsed) = parse_toml(&raw)
            && let Some(feats) = parsed.get("features").and_then(TomlValue::as_table)
        {
            for feat in feats.keys() {
                if let Some(hit) = ids.match_identifier(feat) {
                    findings.push(WedgeFinding {
                        rule: WedgeRuleKind::CfgFeature,
                        crate_name: crate_name.into(),
                        file: "Cargo.toml".into(),
                        line: find_line_containing(&raw, feat),
                        identifier: hit.clone(),
                        detail: format!(
                            "Cargo feature `{feat}` carries flagship/journey identifier `{hit}`"
                        ),
                    });
                }
            }
        }
    }

    let mut rs_files = Vec::new();
    let build_rs = crate_dir.join("build.rs");
    if build_rs.is_file() {
        rs_files.push(build_rs);
    }
    let src_dir = crate_dir.join("src");
    if src_dir.is_dir() {
        collect_rs_files(&src_dir, &mut rs_files)?;
    }

    for path in rs_files {
        let rel = path
            .strip_prefix(crate_dir)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if let Some(under_src) = rel.strip_prefix("src/") {
            let mod_path = under_src
                .strip_suffix("/mod.rs")
                .or_else(|| under_src.strip_suffix(".rs"))
                .unwrap_or(under_src);
            if !matches!(mod_path, "lib" | "main")
                && let Some(hit) = ids.match_identifier(mod_path)
            {
                findings.push(WedgeFinding {
                    rule: WedgeRuleKind::ModulePath,
                    crate_name: crate_name.into(),
                    file: rel.clone(),
                    line: None,
                    identifier: hit.clone(),
                    detail: format!(
                        "module file path `{mod_path}` carries flagship/journey identifier `{hit}`"
                    ),
                });
            }
        }
        let src = read_text(&path)?;
        scan_rust_source(crate_name, &rel, &src, is_core, ids, &mut findings);
    }
    Ok(findings)
}

/// Run both INV-WEDGE-01 lints across every workspace member in `metadata`.
pub fn lint_workspace(
    metadata: &WorkspaceMetadata,
    ids: &IdentifierList,
) -> Result<WedgeLintVerdict, String> {
    let mids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let ws_root = metadata.workspace_root.replace('\\', "/");
    let mut pkgs: Vec<&_> = metadata
        .packages
        .iter()
        .filter(|p| mids.contains(p.id.as_str()))
        .collect();
    pkgs.sort_by(|a, b| a.name.cmp(&b.name));

    let mut findings = Vec::new();
    for pkg in &pkgs {
        let manifest = Path::new(&pkg.manifest_path);
        let rel_manifest = strip_root(&pkg.manifest_path, &ws_root);
        let rel_dir = Path::new(&rel_manifest)
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"));
        if let Some(dir) = manifest.parent()
            && dir.is_dir()
        {
            findings.extend(lint_crate_dir(
                &pkg.name,
                dir,
                rel_dir.as_deref(),
                is_core_crate(&pkg.name),
                ids,
            )?);
        } else {
            // Metadata-only fixture without source files on disk: still check crate path.
            let single = WorkspaceMetadata {
                workspace_root: metadata.workspace_root.clone(),
                workspace_members: vec![pkg.id.clone()],
                packages: vec![(*pkg).clone()],
                resolve_nodes: Vec::new(),
            };
            findings.extend(lint_crate_paths(&single, ids));
        }
    }
    Ok(WedgeLintVerdict {
        checked_crates: pkgs.len(),
        findings,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokKind {
    Ident(String),
    StrLit(String),
    Punct(String),
    Attr(String),
}

#[derive(Debug, Clone)]
struct Tok {
    kind: TokKind,
    line: usize,
}

fn scan_rust_source(
    crate_name: &str,
    file: &str,
    src: &str,
    is_core: bool,
    ids: &IdentifierList,
    findings: &mut Vec<WedgeFinding>,
) {
    let tokens = lex_non_test_rust(src);
    let mut flagged_const_lines = BTreeSet::new();
    let mut i = 0usize;
    while i < tokens.len() {
        match &tokens[i].kind {
            TokKind::Attr(body) => {
                for feat in extract_cfg_features(body) {
                    if let Some(hit) = ids.match_identifier(&feat) {
                        findings.push(WedgeFinding {
                            rule: WedgeRuleKind::CfgFeature,
                            crate_name: crate_name.into(),
                            file: file.into(),
                            line: Some(tokens[i].line),
                            identifier: hit.clone(),
                            detail: format!(
                                "cfg feature `{feat}` carries flagship/journey identifier `{hit}`"
                            ),
                        });
                    }
                }
            }
            TokKind::Ident(id) if id == "cfg" => {
                if let Some(Tok {
                    kind: TokKind::Punct(p),
                    ..
                }) = tokens.get(i + 1)
                    && p == "!"
                {
                    // Scan `cfg!(feature = "...")` until matching `)`
                    let mut j = i + 2;
                    let mut depth = 0usize;
                    while j < tokens.len() {
                        match &tokens[j].kind {
                            TokKind::Punct(q) if q == "(" => depth += 1,
                            TokKind::Punct(q) if q == ")" => {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            }
                            TokKind::Ident(k) if k == "feature" => {
                                if let (
                                    Some(Tok {
                                        kind: TokKind::Punct(eq),
                                        ..
                                    }),
                                    Some(Tok {
                                        kind: TokKind::StrLit(feat),
                                        line,
                                    }),
                                ) = (tokens.get(j + 1), tokens.get(j + 2))
                                    && eq == "="
                                    && let Some(hit) = ids.match_identifier(feat)
                                {
                                    findings.push(WedgeFinding {
                                        rule: WedgeRuleKind::CfgFeature,
                                        crate_name: crate_name.into(),
                                        file: file.into(),
                                        line: Some(*line),
                                        identifier: hit.clone(),
                                        detail: format!(
                                            "cfg!(feature = \"{feat}\") carries flagship/journey identifier `{hit}`"
                                        ),
                                    });
                                }
                            }
                            _ => {}
                        }
                        j += 1;
                    }
                }
            }
            TokKind::Ident(id) if id == "mod" => {
                if let Some(Tok {
                    kind: TokKind::Ident(mname),
                    line,
                }) = tokens.get(i + 1)
                    && let Some(hit) = ids.match_identifier(mname)
                {
                    findings.push(WedgeFinding {
                        rule: WedgeRuleKind::ModulePath,
                        crate_name: crate_name.into(),
                        file: file.into(),
                        line: Some(*line),
                        identifier: hit.clone(),
                        detail: format!(
                            "module `mod {mname}` carries flagship/journey identifier `{hit}`"
                        ),
                    });
                }
            }
            TokKind::Ident(id) if id == "pub" => {
                let mut j = i + 1;
                if matches!(tokens.get(j), Some(Tok { kind: TokKind::Punct(p), .. }) if p == "(") {
                    let mut d = 0usize;
                    while j < tokens.len() {
                        match &tokens[j].kind {
                            TokKind::Punct(p) if p == "(" => d += 1,
                            TokKind::Punct(p) if p == ")" => {
                                d = d.saturating_sub(1);
                                j += 1;
                                if d == 0 {
                                    break;
                                }
                                continue;
                            }
                            _ => {}
                        }
                        j += 1;
                    }
                }
                if let Some(Tok {
                    kind: TokKind::Ident(kw),
                    ..
                }) = tokens.get(j)
                    && matches!(kw.as_str(), "struct" | "enum" | "trait" | "type" | "union")
                    && let Some(Tok {
                        kind: TokKind::Ident(tname),
                        line,
                    }) = tokens.get(j + 1)
                    && let Some(hit) = ids.match_identifier(tname)
                {
                    findings.push(WedgeFinding {
                        rule: WedgeRuleKind::PublicType,
                        crate_name: crate_name.into(),
                        file: file.into(),
                        line: Some(*line),
                        identifier: hit.clone(),
                        detail: format!(
                            "public {kw} `{tname}` carries flagship/journey identifier `{hit}`"
                        ),
                    });
                }
            }
            TokKind::StrLit(s) if is_core => {
                let is_cfg_feature_val = i >= 2
                    && matches!(&tokens[i - 1].kind, TokKind::Punct(p) if p == "=")
                    && matches!(&tokens[i - 2].kind, TokKind::Ident(k) if k == "feature");
                if !is_cfg_feature_val
                    && let Some(hit) = ids.match_literal(s)
                    && flagged_const_lines.insert((tokens[i].line, hit.clone()))
                {
                    findings.push(WedgeFinding {
                        rule: WedgeRuleKind::ConstantOrBranch,
                        crate_name: crate_name.into(),
                        file: file.into(),
                        line: Some(tokens[i].line),
                        identifier: hit.clone(),
                        detail: format!(
                            "core crate embeds journey/flagship literal `{s}` (matches `{hit}`)"
                        ),
                    });
                }
            }
            TokKind::Ident(id) if is_core && is_task_or_journey_ident(id) => {
                // Flag `TaskId == ...` / `task_id != ...` or `match task_id ...`
                let is_cmp = matches!(
                    tokens.get(i + 1),
                    Some(Tok { kind: TokKind::Punct(p), .. }) if p == "==" || p == "!="
                );
                let is_match =
                    i > 0 && matches!(&tokens[i - 1].kind, TokKind::Ident(k) if k == "match");
                if (is_cmp || is_match) && flagged_const_lines.insert((tokens[i].line, id.clone()))
                {
                    findings.push(WedgeFinding {
                        rule: WedgeRuleKind::ConstantOrBranch,
                        crate_name: crate_name.into(),
                        file: file.into(),
                        line: Some(tokens[i].line),
                        identifier: id.clone(),
                        detail: format!(
                            "core crate branches or compares on journey/task identity `{id}`"
                        ),
                    });
                }
            }
            _ => {}
        }
        i += 1;
    }
}

fn is_task_or_journey_ident(id: &str) -> bool {
    matches!(
        id,
        "TaskId" | "task_id" | "JourneyId" | "journey_id" | "FlagshipTag" | "flagship_tag"
    )
}

fn extract_cfg_features(attr_body: &str) -> Vec<String> {
    let compact_start = attr_body.trim_start();
    if !(compact_start.starts_with("cfg") || compact_start.starts_with("cfg_attr")) {
        return Vec::new();
    }
    let mut feats = Vec::new();
    let b = attr_body.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'f'
            && attr_body[i..].starts_with("feature")
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let mut j = i + 7;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if b.get(j) == Some(&b'=') {
                j += 1;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if b.get(j) == Some(&b'"') {
                    j += 1;
                    let start = j;
                    while j < b.len() && b[j] != b'"' {
                        j += 1;
                    }
                    if j < b.len() {
                        feats.push(attr_body[start..j].to_string());
                        i = j + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    feats
}

/// Lex non-test Rust tokens, skipping comments and `#[cfg(test)]` items/modules.
fn lex_non_test_rust(src: &str) -> Vec<Tok> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum CfgSkip {
        None,
        Pending,
        Block(usize),
    }
    let b = src.as_bytes();
    let len = b.len();
    let (mut pos, mut line, mut depth, mut cfg) = (0usize, 1usize, 0usize, CfgSkip::None);
    let mut tokens = Vec::new();
    while pos < len {
        let c = b[pos];
        if c == b'\n' {
            line += 1;
            pos += 1;
            continue;
        }
        if matches!(c, b' ' | b'\t' | b'\r') {
            pos += 1;
            continue;
        }
        if c == b'/' && b.get(pos + 1) == Some(&b'/') {
            while pos < len && b[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        if c == b'/' && b.get(pos + 1) == Some(&b'*') {
            let mut bc = 1usize;
            pos += 2;
            while pos < len && bc > 0 {
                if b[pos] == b'\n' {
                    line += 1;
                    pos += 1;
                } else if b[pos] == b'/' && b.get(pos + 1) == Some(&b'*') {
                    bc += 1;
                    pos += 2;
                } else if b[pos] == b'*' && b.get(pos + 1) == Some(&b'/') {
                    bc -= 1;
                    pos += 2;
                } else {
                    pos += 1;
                }
            }
            continue;
        }
        if c == b'#'
            && let Some((inner, end, body, nl)) = parse_attr_body(src, pos)
        {
            let attr_line = line;
            line += nl;
            pos = end;
            if is_cfg_test_attr(&body) {
                if inner && depth == 0 {
                    return Vec::new();
                }
                if cfg == CfgSkip::None {
                    cfg = CfgSkip::Pending;
                }
            } else if cfg == CfgSkip::None {
                tokens.push(Tok {
                    kind: TokKind::Attr(body),
                    line: attr_line,
                });
            }
            continue;
        }
        if let Some((after, val, nl)) = parse_raw_str(src, pos) {
            if cfg == CfgSkip::None {
                tokens.push(Tok {
                    kind: TokKind::StrLit(val),
                    line,
                });
            }
            line += nl;
            pos = after;
            continue;
        }
        if (c == b'"') || (matches!(c, b'b' | b'c') && b.get(pos + 1) == Some(&b'"')) {
            let qpos = if c == b'"' { pos } else { pos + 1 };
            let (after, val, nl) = parse_normal_str(src, qpos);
            if cfg == CfgSkip::None {
                tokens.push(Tok {
                    kind: TokKind::StrLit(val),
                    line,
                });
            }
            line += nl;
            pos = after;
            continue;
        }
        if (c == b'\'' || (c == b'b' && b.get(pos + 1) == Some(&b'\'')))
            && let Some(after) = skip_char_lit(b, if c == b'\'' { pos } else { pos + 1 })
        {
            pos = after;
            continue;
        }
        match c {
            b'{' => {
                match cfg {
                    CfgSkip::None => tokens.push(Tok {
                        kind: TokKind::Punct("{".into()),
                        line,
                    }),
                    CfgSkip::Pending => cfg = CfgSkip::Block(depth),
                    CfgSkip::Block(_) => {}
                }
                depth += 1;
                pos += 1;
                continue;
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                match cfg {
                    CfgSkip::None => tokens.push(Tok {
                        kind: TokKind::Punct("}".into()),
                        line,
                    }),
                    CfgSkip::Pending => cfg = CfgSkip::None,
                    CfgSkip::Block(d) if depth <= d => cfg = CfgSkip::None,
                    CfgSkip::Block(_) => {}
                }
                pos += 1;
                continue;
            }
            b';' => {
                if cfg == CfgSkip::Pending {
                    cfg = CfgSkip::None;
                } else if cfg == CfgSkip::None {
                    tokens.push(Tok {
                        kind: TokKind::Punct(";".into()),
                        line,
                    });
                }
                pos += 1;
                continue;
            }
            _ => {}
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = pos;
            pos += 1;
            while pos < len && (b[pos].is_ascii_alphanumeric() || b[pos] == b'_') {
                pos += 1;
            }
            if cfg == CfgSkip::None {
                tokens.push(Tok {
                    kind: TokKind::Ident(src[start..pos].to_string()),
                    line,
                });
            }
            continue;
        }
        if matches!(c, b'=' | b'!') && b.get(pos + 1) == Some(&b'=') {
            if cfg == CfgSkip::None {
                tokens.push(Tok {
                    kind: TokKind::Punct(src[pos..pos + 2].to_string()),
                    line,
                });
            }
            pos += 2;
            continue;
        }
        if cfg == CfgSkip::None && matches!(c, b'(' | b')' | b'=' | b'!' | b',' | b':') {
            tokens.push(Tok {
                kind: TokKind::Punct((c as char).to_string()),
                line,
            });
        }
        pos += 1;
    }
    tokens
}

fn parse_attr_body(src: &str, pos: usize) -> Option<(bool, usize, String, usize)> {
    let b = src.as_bytes();
    let (inner, bstart) = match (b.get(pos), b.get(pos + 1), b.get(pos + 2)) {
        (Some(b'#'), Some(b'!'), Some(b'[')) => (true, pos + 2),
        (Some(b'#'), Some(b'['), _) => (false, pos + 1),
        _ => return None,
    };
    let (mut depth, mut i, mut in_str, mut nl) = (0usize, bstart, false, 0usize);
    while i < b.len() {
        let c = b[i];
        if c == b'\n' {
            nl += 1;
        }
        if in_str {
            if c == b'\\' && i + 1 < b.len() {
                if b[i + 1] == b'\n' {
                    nl += 1;
                }
                i += 2;
                continue;
            }
            if c == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some((inner, i + 1, src[bstart + 1..i].to_string(), nl));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn parse_raw_str(src: &str, pos: usize) -> Option<(usize, String, usize)> {
    let b = src.as_bytes();
    let rp = match b[pos] {
        b'r' => pos,
        b'b' | b'c' if b.get(pos + 1) == Some(&b'r') => pos + 1,
        _ => return None,
    };
    let mut i = rp + 1;
    while i < b.len() && b[i] == b'#' {
        i += 1;
    }
    if b.get(i) != Some(&b'"') {
        return None;
    }
    let hashes = i - (rp + 1);
    let start = i + 1;
    let mut cur = start;
    let mut nl = 0usize;
    while cur < b.len() {
        if b[cur] == b'\n' {
            nl += 1;
        }
        if b[cur] == b'"'
            && cur + 1 + hashes <= b.len()
            && b[cur + 1..cur + 1 + hashes].iter().all(|&x| x == b'#')
        {
            return Some((cur + 1 + hashes, src[start..cur].to_string(), nl));
        }
        cur += 1;
    }
    Some((b.len(), src[start..].to_string(), nl))
}

fn parse_normal_str(src: &str, qpos: usize) -> (usize, String, usize) {
    let b = src.as_bytes();
    let (mut i, mut nl, mut out) = (qpos + 1, 0usize, String::new());
    while i < b.len() {
        let c = b[i];
        if c == b'\\' && i + 1 < b.len() {
            if b[i + 1] == b'\n' {
                nl += 1;
            }
            match b[i + 1] {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'n' => out.push('\n'),
                b't' => out.push('\t'),
                other => out.push(other as char),
            }
            i += 2;
            continue;
        }
        if c == b'"' {
            return (i + 1, out, nl);
        }
        if c == b'\n' {
            nl += 1;
        }
        let ch = src[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    (b.len(), out, nl)
}

fn skip_char_lit(b: &[u8], q: usize) -> Option<usize> {
    if q + 2 >= b.len() || b[q] != b'\'' {
        return None;
    }
    if b[q + 1] == b'\\' {
        let mut i = q + 3;
        while i < b.len() && b[i] != b'\'' && b[i] != b'\n' {
            i += 1;
        }
        (b.get(i) == Some(&b'\'')).then_some(i + 1)
    } else if !matches!(b[q + 1], b'\'' | b'\n' | b'\r') {
        let ch = std::str::from_utf8(&b[q + 1..]).ok()?.chars().next()?;
        let close = q + 1 + ch.len_utf8();
        (b.get(close) == Some(&b'\'')).then_some(close + 1)
    } else {
        None
    }
}

fn strip_root(path: &str, ws_root: &str) -> String {
    let norm = path.replace('\\', "/");
    if ws_root.is_empty() {
        return norm;
    }
    let prefix = if ws_root.ends_with('/') {
        ws_root.to_string()
    } else {
        format!("{ws_root}/")
    };
    norm.strip_prefix(&prefix).unwrap_or(&norm).to_string()
}

fn find_line_containing(raw: &str, needle: &str) -> Option<usize> {
    raw.lines()
        .enumerate()
        .find_map(|(i, l)| l.contains(needle).then_some(i + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_names_pass_and_flagship_identifiers_fail() {
        let ids = IdentifierList::from_raw([
            "J-A-01",
            "J-B-01",
            "J-B-02",
            "J0-touch",
            "J0-network",
            "TASK-J-A-01-01",
            "TASK-J-A-01-02",
            "acme-secret-pad",
        ]);
        // Permitted scientific names (INV-WEDGE-01) pass in all four positions.
        for sci in [
            "foam",
            "FoamMorphology",
            "cellular_solid",
            "CellularSolid",
            "coating",
            "CoatingFilm",
            "polymer_network",
            "PolymerNetwork",
            "capsule_population",
            "CapsulePopulation",
            "contact_mechanics",
            "ContactMechanics",
            "fchem-elements",
            "Jacobian",
        ] {
            assert_eq!(
                ids.match_identifier(sci),
                None,
                "scientific name `{sci}` was falsely flagged"
            );
        }

        // Flagship / journey / TaskId / confidential identifiers fail.
        for bad in [
            "fchem-j-a",
            "fchem-j-b-coating",
            "fchem-softtouch",
            "soft_touch",
            "SoftTouchModel",
            "coating-flagship",
            "CoatingFlagship",
            "J0TouchRunner",
            "j0_network",
            "TASK-J-A-01-02",
            "JA",
            "JBModel",
            "acme_secret_pad",
        ] {
            assert!(
                ids.match_identifier(bad).is_some(),
                "flagship identifier `{bad}` was missed"
            );
        }
    }

    #[test]
    fn exhaustive_identifier_property_over_four_positions() {
        let ids = IdentifierList::from_raw([
            "J-A",
            "J-B",
            "softtouch",
            "coating-flagship",
            "J-A-01",
            "J-B-01",
            "J-B-02",
            "J0-touch",
            "J0-network",
            "TASK-J-A-01-02",
            "confidential-halo",
        ]);
        for raw in ids.raw_identifiers() {
            let snake = raw.to_ascii_lowercase().replace('-', "_");
            let pascal: String = raw
                .split('-')
                .map(|part| {
                    let mut chs = part.chars();
                    match chs.next() {
                        Some(first) if part.len() == 1 => first.to_ascii_uppercase().to_string(),
                        Some(first) => {
                            let mut s = first.to_ascii_uppercase().to_string();
                            s.push_str(&chs.as_str().to_ascii_lowercase());
                            s
                        }
                        None => String::new(),
                    }
                })
                .collect();

            // 1. Crate name
            assert!(
                ids.match_identifier(&format!("fchem-{raw}")).is_some(),
                "crate position missed `{raw}`"
            );
            assert!(ids.match_identifier("fchem-cellular-solid").is_none());

            // 2. Module path
            let mut m_hit = Vec::new();
            scan_rust_source(
                "fchem-test",
                "src/lib.rs",
                &format!("pub mod {snake};\n"),
                true,
                &ids,
                &mut m_hit,
            );
            assert!(
                m_hit.iter().any(|f| f.rule == WedgeRuleKind::ModulePath),
                "module position missed `{raw}` (snake=`{snake}`)"
            );
            let mut m_clean = Vec::new();
            scan_rust_source(
                "fchem-test",
                "src/lib.rs",
                "pub mod cellular_solid;\n",
                true,
                &ids,
                &mut m_clean,
            );
            assert!(m_clean.is_empty());

            // 3. Public type
            let mut t_hit = Vec::new();
            scan_rust_source(
                "fchem-test",
                "src/lib.rs",
                &format!("pub struct {pascal}Model;\n"),
                true,
                &ids,
                &mut t_hit,
            );
            assert!(
                t_hit.iter().any(|f| f.rule == WedgeRuleKind::PublicType),
                "public-type position missed `{raw}` (pascal=`{pascal}Model`)"
            );
            let mut t_clean = Vec::new();
            scan_rust_source(
                "fchem-test",
                "src/lib.rs",
                "pub struct FoamMorphology;\n",
                true,
                &ids,
                &mut t_clean,
            );
            assert!(t_clean.is_empty());

            // 4. cfg feature
            let mut c_hit = Vec::new();
            scan_rust_source(
                "fchem-test",
                "src/lib.rs",
                &format!("#[cfg(feature = \"{raw}\")]\npub fn f() {{}}\n"),
                true,
                &ids,
                &mut c_hit,
            );
            assert!(
                c_hit.iter().any(|f| f.rule == WedgeRuleKind::CfgFeature),
                "cfg-feature position missed `{raw}`"
            );
            let mut c_clean = Vec::new();
            scan_rust_source(
                "fchem-test",
                "src/lib.rs",
                "#[cfg(feature = \"contact-mechanics\")]\npub fn f() {}\n",
                true,
                &ids,
                &mut c_clean,
            );
            assert!(c_clean.is_empty());
        }
    }

    #[test]
    fn constant_and_branch_lint_catches_task_id_and_passes_foam_morphology() {
        let ids = IdentifierList::from_raw(["TASK-J-A-01-02", "J-A-01"]);
        let planted = r#"
pub fn effective_k(task_id: &str, base_k: f64) -> f64 {
    if task_id == "TASK-J-A-01-02" {
        return base_k * 1.15;
    }
    base_k
}
"#;
        let mut hits = Vec::new();
        scan_rust_source(
            "fchem-rung-meso",
            "src/lib.rs",
            planted,
            true,
            &ids,
            &mut hits,
        );
        assert!(
            hits.iter()
                .any(|f| f.rule == WedgeRuleKind::ConstantOrBranch)
        );

        let honest = r#"
pub struct FoamMorphology {
    pub porosity: f64,
    pub cell_diameter_um: f64,
}
pub fn effective_k(m: &FoamMorphology, solid_k: f64, gas_k: f64) -> f64 {
    (1.0 - m.porosity) * solid_k + m.porosity * gas_k
}
"#;
        let mut ok_hits = Vec::new();
        scan_rust_source(
            "fchem-rung-meso",
            "src/lib.rs",
            honest,
            true,
            &ids,
            &mut ok_hits,
        );
        assert!(
            ok_hits.is_empty(),
            "honest FoamMorphology flagged: {ok_hits:?}"
        );
    }
}
