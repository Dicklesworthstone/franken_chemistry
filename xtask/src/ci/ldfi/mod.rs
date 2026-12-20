//! `cargo xtask ldfi-audit`: Lineage-Driven Fault Injection (LDFI §13.13), Provenance-Semiring
//! minimal cut-set synthesizer (§8.9), and Hierarchical Delta Debugging (`HddShrinker`, §6.15)
//! (FW-72.01).

pub mod hdd;
pub mod inject;
pub mod provenance;
pub mod targets;

use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

use inject::{LdfiAuditReport, LdfiBudget};

pub const BEAD: &str = "BD-001";
pub const FW_BEAD: &str = "FW-72.01";
pub const SCHEMA: &str = "fchem.ldfi-audit.v1";

const CLI_USE: &str = "Usage: cargo xtask ldfi-audit [--max-k 3] [--max-cuts 128] [--max-wall-ms 120000] \
[--json] [--log PATH] [-h|--help]\n";

/// Render an [`LdfiAuditReport`] as compact `fchem.ldfi-audit.v1` JSON.
#[must_use]
pub fn report_to_json(rep: &LdfiAuditReport) -> String {
    let holes: Vec<String> = rep
        .loopholes()
        .iter()
        .map(|h| {
            format!(
                "{{\"rule\":{},\"checker\":{},\"detail\":{}}}",
                jstr(h.rule()),
                jstr(h.checker_name()),
                jstr(h.detail())
            )
        })
        .collect();
    format!(
        "{{\"schema\":{},\"checker\":{},\"clean\":{},\"checked_cuts\":{},\"total_enumerated_cuts\":{},\"truncated\":{},\"fallback_static_pd_required\":{},\"elapsed_ms\":{},\"loopholes\":[{}]}}",
        jstr(SCHEMA),
        jstr(rep.checker_name()),
        rep.is_clean(),
        rep.checked_cuts(),
        rep.total_enumerated_cuts(),
        rep.truncated(),
        rep.fallback_static_pd_required(),
        rep.elapsed_ms(),
        holes.join(",")
    )
}

/// CLI entrypoint for `cargo xtask ldfi-audit`.
///
/// # Errors
/// Invalid CLI options or log write error.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut max_k = 3usize;
    let mut max_cuts = 128usize;
    let mut max_wall_ms = 120_000u64;
    let mut json = false;
    let mut log_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--max-k" => {
                let raw = crate::next_arg(args, &mut i, "--max-k")?;
                max_k = raw.parse().map_err(|_| format!("invalid --max-k `{raw}`"))?;
            }
            "--max-cuts" => {
                let raw = crate::next_arg(args, &mut i, "--max-cuts")?;
                max_cuts = raw.parse().map_err(|_| format!("invalid --max-cuts `{raw}`"))?;
            }
            "--max-wall-ms" => {
                let raw = crate::next_arg(args, &mut i, "--max-wall-ms")?;
                max_wall_ms = raw.parse().map_err(|_| format!("invalid --max-wall-ms `{raw}`"))?;
            }
            "--log" => log_path = crate::next_path(args, &mut i, "--log")?,
            f => return Err(format!("unknown option `{f}` for `ldfi-audit`\n\n{CLI_USE}")),
        }
    }

    let started = Instant::now();
    let rep = targets::audit_installed_receipt_verifier(LdfiBudget::new(max_k, max_cuts, max_wall_ms));
    let body = report_to_json(&rep);
    if let Some(lp) = log_path {
        let line = RunLine::check(BEAD, "FW-72.01/ldfi-audit", started)
            .input("ldfi_report", digest(body.as_bytes()))
            .outcome(if rep.is_clean() { "PASS" } else { "FAIL" })
            .extra("fw_bead", jstr(FW_BEAD))
            .extra("checked_cuts", rep.checked_cuts().to_string())
            .extra("truncated", rep.truncated().to_string())
            .render()?;
        if let Some(par) = lp.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par)
                .map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
        }
        std::fs::write(&lp, format!("{line}\n"))
            .map_err(|e| format!("write `{}`: {e}", lp.display()))?;
    }
    if json {
        let _ = writeln!(out, "{body}");
    } else if rep.is_clean() {
        let _ = writeln!(
            out,
            "PASS ldfi-audit: {} refused all {} corrupted receipts",
            rep.checker_name(),
            rep.checked_cuts()
        );
    } else {
        let _ = writeln!(
            err,
            "FAIL ldfi-audit: {} loophole(s), truncated={}",
            rep.loopholes().len(),
            rep.truncated()
        );
        for hole in rep.loopholes() {
            let _ = writeln!(err, "  {}: {}", hole.rule(), hole.detail());
        }
    }
    Ok(if rep.is_clean() { 0 } else { 1 })
}
