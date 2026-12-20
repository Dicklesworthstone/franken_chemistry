//! Formal-to-Rust source-hash lock (`cargo xtask check-formal-pins`; FW-71.05, FW-71.06).
//!
//! Verifies `formal/rust_source_pins.toml` so editing any transcribed Rust source file fails CI
//! naming the stale `formal/FChem/*.lean` module until the Lean proof and comparison check are re-pinned.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use crate::next_path;
use crate::registry_toml::{TomlValue, parse_toml};

pub const SCHEMA: &str = "fchem.formal-pins.v1";
pub const PINS_PATH: &str = "formal/rust_source_pins.toml";
pub const BEAD: &str = "BD-001";
pub const FW_BEAD: &str = "FW-71.05";

const CLI_USE: &str = "\
Usage: cargo xtask check-formal-pins [OPTIONS]

Verifies every `[[pin]]` in `formal/rust_source_pins.toml` against live Rust source BLAKE3 digests
and checks that the paired Lean module and review doc exist.

Options:
  --workspace-root PATH  candidate workspace root (default: current directory)
  --pins PATH            pin registry path (default: <root>/formal/rust_source_pins.toml)
  --log PATH             append one §56.0 JSON-lines record to PATH
  --json                 emit canonical JSON (`fchem.formal-pins.v1`)
  -h, --help             show this message
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePin {
    rust_path: String,
    blake3: String,
    lean_module: String,
    review_doc: String,
    comparison_command: String,
}

impl SourcePin {
    #[must_use] pub fn rust_path(&self) -> &str { &self.rust_path }
    #[must_use] pub fn blake3(&self) -> &str { &self.blake3 }
    #[must_use] pub fn lean_module(&self) -> &str { &self.lean_module }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormalPinFinding {
    rule: String,
    rust_path: String,
    lean_module: String,
    detail: String,
}

impl FormalPinFinding {
    fn new(rule: &str, rust_path: impl Into<String>, lean_module: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { rule: rule.to_owned(), rust_path: rust_path.into(), lean_module: lean_module.into(), detail: detail.into() }
    }
    #[must_use] pub fn rule(&self) -> &str { &self.rule }
    #[must_use] pub fn rust_path(&self) -> &str { &self.rust_path }
    #[must_use] pub fn lean_module(&self) -> &str { &self.lean_module }
    #[must_use] pub fn detail(&self) -> &str { &self.detail }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormalPinsReport {
    pins_checked: usize,
    findings: Vec<FormalPinFinding>,
}

impl FormalPinsReport {
    #[must_use] pub fn is_ok(&self) -> bool { self.findings.is_empty() }
    #[must_use] pub const fn pins_checked(&self) -> usize { self.pins_checked }
    #[must_use] pub fn findings(&self) -> &[FormalPinFinding] { &self.findings }

    #[must_use]
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.findings.iter().map(|f| format!(
            "{{\"rule\":{},\"rust_path\":{},\"lean_module\":{},\"detail\":{}}}",
            jstr(&f.rule), jstr(&f.rust_path), jstr(&f.lean_module), jstr(&f.detail),
        )).collect();
        format!(
            "{{\"schema\":{},\"ok\":{},\"pins_checked\":{},\"findings\":[{}]}}",
            jstr(SCHEMA), self.is_ok(), self.pins_checked, items.join(",")
        )
    }

    #[must_use]
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        let _ = writeln!(s, "{tag} check-formal-pins: pins_checked={}, findings={}", self.pins_checked, self.findings.len());
        for f in &self.findings {
            let _ = writeln!(s, "  - [{}] {} -> {}: {}", f.rule, f.rust_path, f.lean_module, f.detail);
        }
        s
    }
}

fn is_safe_rel(p: &str) -> bool {
    !p.is_empty() && !p.starts_with('/') && !p.contains('\\')
        && Path::new(p).components().all(|c| matches!(c, Component::Normal(_)))
}

fn is_b3(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// Parse `formal/rust_source_pins.toml`.
pub fn parse_pins(text: &str) -> Result<Vec<SourcePin>, String> {
    let root = parse_toml(text).map_err(|e| format!("{PINS_PATH}: malformed TOML: {e}"))?;
    let req = |t: &std::collections::BTreeMap<String, TomlValue>, k: &str| {
        t.get(k).and_then(TomlValue::as_str).filter(|v| !v.trim().is_empty()).map(str::to_owned)
            .ok_or_else(|| format!("{PINS_PATH}: missing string `{k}`"))
    };
    let schema = req(&root, "schema")?;
    if schema != SCHEMA { return Err(format!("{PINS_PATH}: expected schema `{SCHEMA}`, got `{schema}`")); }
    let arr = root.get("pin").and_then(TomlValue::as_array)
        .ok_or_else(|| format!("{PINS_PATH}: missing `[[pin]]` array"))?;
    let mut pins = Vec::with_capacity(arr.len());
    let mut seen = BTreeSet::new();
    for (idx, v) in arr.iter().enumerate() {
        let t = v.as_table().ok_or_else(|| format!("{PINS_PATH}: pin[{idx}] must be a table"))?;
        let rust_path = req(t, "rust_path")?;
        let blake3 = req(t, "blake3")?;
        let lean_module = req(t, "lean_module")?;
        let review_doc = req(t, "review_doc")?;
        let comparison_command = req(t, "comparison_command")?;
        if !is_safe_rel(&rust_path) || !is_safe_rel(&lean_module) || !is_safe_rel(&review_doc) {
            return Err(format!("{PINS_PATH}: pin[{idx}] contains unsafe path"));
        }
        if !is_b3(&blake3) {
            return Err(format!("{PINS_PATH}: pin[{idx}] invalid blake3 `{blake3}`"));
        }
        if !seen.insert(rust_path.clone()) {
            return Err(format!("{PINS_PATH}: duplicate rust_path `{rust_path}`"));
        }
        pins.push(SourcePin { rust_path, blake3, lean_module, review_doc, comparison_command });
    }
    if pins.is_empty() { return Err(format!("{PINS_PATH}: at least one `[[pin]]` required")); }
    Ok(pins)
}

/// Verify all Rust-to-Lean source-hash pins under `root`.
pub fn check_workspace(root: &Path, pins_path: &Path) -> Result<FormalPinsReport, String> {
    let text = std::fs::read_to_string(pins_path)
        .map_err(|e| format!("read {}: {e}", pins_path.display()))?;
    let pins = parse_pins(&text)?;
    let mut findings = Vec::new();

    for pin in &pins {
        let rust_full = root.join(&pin.rust_path);
        match std::fs::read(&rust_full) {
            Ok(bytes) => {
                let actual = digest(&bytes);
                if actual != pin.blake3 {
                    findings.push(FormalPinFinding::new(
                        "formal-pins/rust-source-drift",
                        &pin.rust_path,
                        &pin.lean_module,
                        format!(
                            "Rust source changed (`{actual}` != pinned `{}`); re-verify `{}` with `{}` and update `{PINS_PATH}`",
                            pin.blake3, pin.lean_module, pin.comparison_command
                        ),
                    ));
                }
            }
            Err(e) => findings.push(FormalPinFinding::new(
                "formal-pins/missing-rust-source",
                &pin.rust_path,
                &pin.lean_module,
                format!("could not read Rust source: {e}"),
            )),
        }
        if !root.join(&pin.lean_module).is_file() {
            findings.push(FormalPinFinding::new(
                "formal-pins/missing-lean-module",
                &pin.rust_path,
                &pin.lean_module,
                format!("paired Lean module `{}` does not exist", pin.lean_module),
            ));
        }
        if !root.join(&pin.review_doc).is_file() {
            findings.push(FormalPinFinding::new(
                "formal-pins/missing-review-doc",
                &pin.rust_path,
                &pin.lean_module,
                format!("review doc `{}` does not exist", pin.review_doc),
            ));
        }
    }

    Ok(FormalPinsReport { pins_checked: pins.len(), findings })
}

/// CLI entrypoint for `cargo xtask check-formal-pins`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let started = Instant::now();
    let mut root: Option<PathBuf> = None;
    let mut pins: Option<PathBuf> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => { let _ = write!(out, "{CLI_USE}"); return Ok(0); }
            "--json" => { json_mode = true; i += 1; }
            "--workspace-root" => root = next_path(args, &mut i, "--workspace-root")?,
            "--pins" => pins = next_path(args, &mut i, "--pins")?,
            "--log" => log_path = next_path(args, &mut i, "--log")?,
            other => return Err(format!("unknown option `{other}` for `check-formal-pins`\n\n{CLI_USE}")),
        }
    }

    let root = match root {
        Some(r) => r,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let pins = pins.unwrap_or_else(|| root.join(PINS_PATH));
    let report = check_workspace(&root, &pins)?;
    if let Some(lp) = &log_path {
        let pin_bytes = std::fs::read(&pins).unwrap_or_default();
        let json = report.to_json();
        let line = RunLine::check(BEAD, "FW-71.05/check-formal-pins", started)
            .input(PINS_PATH, digest(&pin_bytes))
            .input("formal_pins_report", digest(json.as_bytes()))
            .outcome(if report.is_ok() { "PASS" } else { "FAIL" })
            .extra("fw_bead", jstr(FW_BEAD))
            .render()?;
        crate::check_substrate::write_lines(lp, &[line])?;
    }
    Ok(crate::emit(report.is_ok(), &report.to_text(), &report.to_json(), json_mode, out, err))
}
