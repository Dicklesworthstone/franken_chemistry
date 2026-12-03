//! Evaluator and SPDX/clean-room scanner for `xtask check-licenses` (BD-026).

use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::path::Path;

use super::{
    LicenceRegistry, LicensesInput, PkgLicenseMeta, TrustedBoundary, normalize_slash_path,
    parse_licence_registry, parse_trusted_boundary, resolve_manifest_rel,
};

/// Canonical finding rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    RegistryFormat,
    DisallowedSpdx,
    UnmappedLicenseRef,
    MissingLicenseFile,
    EditedLicenseFile,
    OverrideMismatch,
    FfiOutsideOracle,
    UndeclaredExternalTool,
    ForbiddenOracleTool,
}

impl Rule {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Rule::RegistryFormat => "licenses/registry-format",
            Rule::DisallowedSpdx => "licenses/disallowed-spdx",
            Rule::UnmappedLicenseRef => "licenses/unmapped-ref",
            Rule::MissingLicenseFile => "licenses/missing-license-file",
            Rule::EditedLicenseFile => "licenses/edited-license-file",
            Rule::OverrideMismatch => "licenses/override-mismatch",
            Rule::FfiOutsideOracle => "licenses/ffi-outside-oracle",
            Rule::UndeclaredExternalTool => "licenses/undeclared-external-tool",
            Rule::ForbiddenOracleTool => "licenses/forbidden-oracle-tool",
        }
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub subject: String,
    pub detail: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: `{}`: {}",
            self.rule.as_str(),
            self.subject,
            self.detail
        )
    }
}

/// Complete check verdict.
#[derive(Debug, Clone, Default)]
pub struct Verdict {
    pub packages_checked: usize,
    pub sources_checked: usize,
    pub findings: Vec<Finding>,
}

impl Verdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

fn push(out: &mut Vec<Finding>, rule: Rule, subject: impl Into<String>, detail: impl Into<String>) {
    out.push(Finding {
        rule,
        subject: subject.into(),
        detail: detail.into(),
    });
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    LParen,
    RParen,
    And,
    Or,
    Atom(String),
}

fn tokenize_spdx(expr: &str) -> Vec<Tok> {
    let mut raw_tokens = Vec::new();
    let mut cur = String::new();
    for ch in expr.chars() {
        match ch {
            '(' | ')' => {
                if !cur.trim().is_empty() {
                    raw_tokens.push(cur.trim().to_owned());
                }
                cur.clear();
                raw_tokens.push(ch.to_string());
            }
            '/' => {
                if !cur.trim().is_empty() {
                    raw_tokens.push(cur.trim().to_owned());
                }
                cur.clear();
                raw_tokens.push("OR".to_owned());
            }
            c if c.is_whitespace() => {
                if !cur.trim().is_empty() {
                    raw_tokens.push(cur.trim().to_owned());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        raw_tokens.push(cur.trim().to_owned());
    }

    let mut toks = Vec::new();
    let mut i = 0;
    while i < raw_tokens.len() {
        let t = &raw_tokens[i];
        if t == "(" {
            toks.push(Tok::LParen);
            i += 1;
        } else if t == ")" {
            toks.push(Tok::RParen);
            i += 1;
        } else if t.eq_ignore_ascii_case("AND") {
            toks.push(Tok::And);
            i += 1;
        } else if t.eq_ignore_ascii_case("OR") {
            toks.push(Tok::Or);
            i += 1;
        } else if i + 2 < raw_tokens.len() && raw_tokens[i + 1].eq_ignore_ascii_case("WITH") {
            let combined = format!("{t} WITH {}", raw_tokens[i + 2]);
            toks.push(Tok::Atom(combined));
            i += 3;
        } else {
            toks.push(Tok::Atom(t.clone()));
            i += 1;
        }
    }
    toks
}

enum ExprErr {
    UnmappedRef(String),
    Disallowed(String),
    Syntax(String),
}

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
    reg: &'a LicenceRegistry,
}

impl<'a> Parser<'a> {
    fn parse_or(&mut self) -> Result<(), ExprErr> {
        let mut ok = self.parse_and();
        while matches!(self.toks.get(self.pos), Some(Tok::Or)) {
            self.pos += 1;
            let rhs = self.parse_and();
            if matches!(ok, Err(ExprErr::Syntax(_))) {
                return ok;
            }
            if matches!(rhs, Err(ExprErr::Syntax(_))) {
                return rhs;
            }
            if ok.is_ok() || rhs.is_ok() {
                ok = Ok(());
            } else {
                ok = rhs;
            }
        }
        ok
    }

    fn parse_and(&mut self) -> Result<(), ExprErr> {
        self.parse_atom()?;
        while matches!(self.toks.get(self.pos), Some(Tok::And)) {
            self.pos += 1;
            self.parse_atom()?;
        }
        Ok(())
    }

    fn parse_atom(&mut self) -> Result<(), ExprErr> {
        match self.toks.get(self.pos) {
            Some(Tok::LParen) => {
                self.pos += 1;
                let res = self.parse_or();
                if !matches!(self.toks.get(self.pos), Some(Tok::RParen)) {
                    return Err(ExprErr::Syntax(
                        "unclosed `(` in SPDX expression".to_owned(),
                    ));
                }
                self.pos += 1;
                res
            }
            Some(Tok::Atom(id)) => {
                self.pos += 1;
                if let Some(rest_id) = id.strip_prefix("LicenseRef-") {
                    let full = format!("LicenseRef-{rest_id}");
                    if let Some(text_id) = self.reg.license_refs.get(&full)
                        && self.reg.texts.contains_key(text_id)
                    {
                        return Ok(());
                    }
                    return Err(ExprErr::UnmappedRef(full));
                }
                if self.reg.allowed_spdx.iter().any(|a| a == id) {
                    Ok(())
                } else {
                    Err(ExprErr::Disallowed(id.clone()))
                }
            }
            _ => Err(ExprErr::Syntax(
                "unexpected token in SPDX expression".to_owned(),
            )),
        }
    }
}

/// Evaluate one SPDX expression against `reg`.
fn eval_spdx(expr: &str, reg: &LicenceRegistry) -> Result<(), ExprErr> {
    let toks = tokenize_spdx(expr);
    if toks.is_empty() {
        return Err(ExprErr::Syntax("empty SPDX license expression".to_owned()));
    }
    let mut p = Parser {
        toks: &toks,
        pos: 0,
        reg,
    };
    let res = p.parse_or();
    if p.pos != toks.len() && res.is_ok() {
        return Err(ExprErr::Syntax(format!(
            "trailing tokens in SPDX expression `{expr}`"
        )));
    }
    res
}

fn find_override_hash<'a>(
    pkg: &PkgLicenseMeta,
    license_file: &str,
    file_hashes: &'a std::collections::BTreeMap<String, String>,
) -> Option<(String, &'a str)> {
    let mut dir = Path::new(&pkg.manifest_path)
        .parent()
        .map(|p| normalize_slash_path(&p.to_string_lossy()))
        .unwrap_or_default();
    for _ in 0..4 {
        let cand = if dir.is_empty() {
            normalize_slash_path(license_file)
        } else {
            normalize_slash_path(&format!("{dir}/{license_file}"))
        };
        if let Some(h) = file_hashes.get(&cand) {
            return Some((cand, h.as_str()));
        }
        dir = match dir.rsplit_once('/') {
            Some((parent, _)) => parent.to_owned(),
            None => break,
        };
    }
    None
}

fn check_package(
    pkg: &PkgLicenseMeta,
    reg: &LicenceRegistry,
    file_hashes: &std::collections::BTreeMap<String, String>,
    out: &mut Vec<Finding>,
) {
    let label = format!("{}@{}", pkg.name, pkg.version);
    if let Some(src) = &pkg.source {
        for ov in &reg.source_overrides {
            if src.starts_with(&ov.source_prefix) {
                let expr = pkg.license.as_deref().unwrap_or("");
                if expr != ov.manifest_license {
                    push(
                        out,
                        Rule::OverrideMismatch,
                        &label,
                        format!(
                            "source `{src}` declared `{expr}`, expected overridden manifest `{}`",
                            ov.manifest_license
                        ),
                    );
                    return;
                }
                let Some(expected_text) = reg.texts.get(&ov.text_id) else {
                    push(
                        out,
                        Rule::OverrideMismatch,
                        &label,
                        format!("override text `{}` missing from licences.toml", ov.text_id),
                    );
                    return;
                };
                if expected_text.title.eq_ignore_ascii_case("MIT") {
                    push(
                        out,
                        Rule::OverrideMismatch,
                        &label,
                        format!(
                            "frankenscipy override `{}` must map to rider text, never plain MIT",
                            ov.text_id
                        ),
                    );
                    return;
                }
                match find_override_hash(pkg, &ov.license_file, file_hashes) {
                    Some((_, h)) if h == expected_text.blake3 => return,
                    Some((cand, h)) => {
                        push(
                            out,
                            Rule::EditedLicenseFile,
                            &label,
                            format!(
                                "override `{cand}` digest `{h}` != registered `{}` (`{}`)",
                                expected_text.blake3, ov.text_id
                            ),
                        );
                        return;
                    }
                    None => {
                        push(
                            out,
                            Rule::MissingLicenseFile,
                            &label,
                            format!(
                                "override source `{}` missing readable root `{}`",
                                src, ov.license_file
                            ),
                        );
                        return;
                    }
                }
            }
        }
    }

    match (&pkg.license, &pkg.license_file) {
        (Some(expr), _) => match eval_spdx(expr, reg) {
            Ok(()) => {}
            Err(ExprErr::UnmappedRef(r)) => push(
                out,
                Rule::UnmappedLicenseRef,
                &label,
                format!("unmapped license ref `{r}` in `{expr}`"),
            ),
            Err(ExprErr::Disallowed(id)) => push(
                out,
                Rule::DisallowedSpdx,
                &label,
                format!("disallowed SPDX identifier `{id}` in `{expr}`"),
            ),
            Err(ExprErr::Syntax(e)) => push(out, Rule::DisallowedSpdx, &label, e),
        },
        (None, Some(rel)) => {
            let resolved = resolve_manifest_rel(&pkg.manifest_path, rel);
            match file_hashes.get(&resolved) {
                Some(h) if reg.texts.values().any(|t| t.blake3 == *h) => {}
                Some(h) => push(
                    out,
                    Rule::EditedLicenseFile,
                    &label,
                    format!("`{resolved}` BLAKE3 `{h}` is not registered in licences.toml"),
                ),
                None => push(
                    out,
                    Rule::MissingLicenseFile,
                    &label,
                    format!("`license = null` references unreadable `license_file` `{resolved}`"),
                ),
            }
        }
        (None, None) => push(
            out,
            Rule::MissingLicenseFile,
            &label,
            "neither `license` nor `license_file` is declared",
        ),
    }
}

fn is_oracle_path(rel: &str) -> bool {
    rel.contains("/tests/oracles/") || rel.starts_with("tests/oracles/")
}

/// Strip single-line `//` and block `/* ... */` comments conservatively (respecting raw strings & escapes).
#[must_use]
pub fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let b = src.as_bytes();
    let mut i = 0;
    let mut depth = 0usize;
    let mut in_str = false;
    while i < b.len() {
        if depth > 0 {
            if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'*' {
                depth += 1;
                i += 2;
            } else if i + 1 < b.len() && b[i] == b'*' && b[i + 1] == b'/' {
                depth -= 1;
                i += 2;
            } else {
                if b[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }
        if in_str {
            if b[i] == b'\\' && i + 1 < b.len() {
                out.push(b[i] as char);
                out.push(b[i + 1] as char);
                i += 2;
                continue;
            }
            if b[i] == b'"' {
                in_str = false;
            }
            out.push(b[i] as char);
            i += 1;
            continue;
        }
        // Skip raw string literals (`r"..."`, `r#"..."#`, etc.) without misreading `//` inside them.
        if b[i] == b'r' {
            let mut j = i + 1;
            while j < b.len() && b[j] == b'#' {
                j += 1;
            }
            if j < b.len() && b[j] == b'"' {
                let hashes = j - (i + 1);
                for &ch in &b[i..=j] {
                    out.push(ch as char);
                }
                i = j + 1;
                while i < b.len() {
                    out.push(b[i] as char);
                    if b[i] == b'"'
                        && i + hashes < b.len()
                        && b[i + 1..=i + hashes].iter().all(|&c| c == b'#')
                    {
                        for _ in 0..hashes {
                            i += 1;
                            out.push('#');
                        }
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                continue;
            }
        }
        if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'/' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'*' {
            depth += 1;
            i += 2;
            continue;
        }
        if b[i] == b'"' {
            in_str = true;
        }
        out.push(b[i] as char);
        i += 1;
    }
    out
}

fn has_unquoted_ffi(line: &str) -> bool {
    let b = line.as_bytes();
    let mut i = 0;
    let mut in_str = false;
    while i < b.len() {
        if in_str {
            if b[i] == b'\\' && i + 1 < b.len() {
                i += 2;
                continue;
            }
            if b[i] == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if b[i..].starts_with(b"#[link(") || b[i..].starts_with(b"# [link(") {
            return true;
        }
        if b[i..].starts_with(b"extern") {
            let mut j = i + "extern".len();
            let mut ws = 0usize;
            while j < b.len() && b[j].is_ascii_whitespace() {
                ws += 1;
                j += 1;
            }
            if ws > 0
                && (b[j..].starts_with(b"\"C\"")
                    || b[j..].starts_with(b"\"C-unwind\"")
                    || b[j..].starts_with(b"\"system\""))
            {
                return true;
            }
        }
        if b[i] == b'"' {
            in_str = true;
        }
        i += 1;
    }
    false
}

fn find_command_new_tools(clean: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let bytes = clean.as_bytes();
    let mut i = 0;
    let mut lineno = 1usize;
    let mut in_str = false;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            lineno += 1;
        }
        if in_str {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                if bytes[i + 1] == b'\n' {
                    lineno += 1;
                }
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(b"Command::new") {
            let call_line = lineno;
            let mut j = i + "Command::new".len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'(' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'"' {
                    j += 1;
                    let start = j;
                    while j < bytes.len() && bytes[j] != b'"' {
                        j += 1;
                    }
                    if j < bytes.len() {
                        let raw_tool = &clean[start..j];
                        let tool = raw_tool.rsplit('/').next().unwrap_or(raw_tool);
                        found.push((call_line, tool.to_owned()));
                    }
                }
            }
        }
        if bytes[i] == b'"' {
            in_str = true;
        }
        i += 1;
    }
    found
}

fn scan_source(rel: &str, text: &str, tb: &TrustedBoundary, out: &mut Vec<Finding>) {
    if is_oracle_path(rel) {
        return;
    }
    let clean = strip_comments(text);
    for (idx, line) in clean.lines().enumerate() {
        let lineno = idx + 1;
        if !tb.allow_ffi && has_unquoted_ffi(line) {
            push(
                out,
                Rule::FfiOutsideOracle,
                format!("{rel}:{lineno}"),
                "FFI declaration outside `tests/oracles/`",
            );
        }
    }
    for (lineno, tool) in find_command_new_tools(&clean) {
        if tb.forbidden_outside_oracles.iter().any(|f| f == &tool) {
            push(
                out,
                Rule::ForbiddenOracleTool,
                format!("{rel}:{lineno}"),
                format!(
                    "process call to external chemistry/oracle tool `{tool}` outside `tests/oracles/`"
                ),
            );
        } else if !tb.allowed_tools.iter().any(|a| a == &tool) {
            push(
                out,
                Rule::UndeclaredExternalTool,
                format!("{rel}:{lineno}"),
                format!(
                    "process call to undeclared tool `{tool}` outside `registries/trusted-boundary.toml`"
                ),
            );
        }
    }
}

/// Evaluate all `BD-026` license + trusted-boundary rules.
#[must_use]
pub fn evaluate(input: &LicensesInput) -> Verdict {
    let mut v = Verdict::default();
    let reg = match &input.licences_toml {
        Ok(raw) => match parse_licence_registry(raw) {
            Ok(r) => r,
            Err(e) => {
                push(
                    &mut v.findings,
                    Rule::RegistryFormat,
                    "registries/licences.toml",
                    e,
                );
                return v;
            }
        },
        Err(e) => {
            push(
                &mut v.findings,
                Rule::RegistryFormat,
                "registries/licences.toml",
                e.clone(),
            );
            return v;
        }
    };
    let boundary = match &input.boundary_toml {
        Ok(raw) => match parse_trusted_boundary(raw) {
            Ok(b) => b,
            Err(e) => {
                push(
                    &mut v.findings,
                    Rule::RegistryFormat,
                    "registries/trusted-boundary.toml",
                    e,
                );
                return v;
            }
        },
        Err(e) => {
            push(
                &mut v.findings,
                Rule::RegistryFormat,
                "registries/trusted-boundary.toml",
                e.clone(),
            );
            return v;
        }
    };

    // Walk normal + build + workspace-member dev closure (R5 review).
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    for m in &input.workspace_members {
        if seen.insert(m.clone()) {
            queue.push_back(m.clone());
        }
    }
    while let Some(id) = queue.pop_front() {
        let Some(pkg) = input.packages.get(&id) else {
            continue;
        };
        v.packages_checked += 1;
        check_package(pkg, &reg, &input.file_hashes, &mut v.findings);
        if let Some(nexts) = input.edges.get(&id) {
            for dep in nexts {
                if seen.insert(dep.clone()) {
                    queue.push_back(dep.clone());
                }
            }
        }
    }

    for sf in &input.sources {
        v.sources_checked += 1;
        scan_source(&sf.rel_path, &sf.text, &boundary, &mut v.findings);
    }

    v
}
