//! Typed `plan/spec/` parser, §54.0 rule 7 status vocabulary, G-VV-102 plan compiler, G-VV-100
//! ADR-113 phase evaluator, G-VV-101 scoped consequence query (`--consequences`), deterministic
//! register renderer, `--rendered` drift checker, and G-PORT-102 resource-constrained capacity
//! scheduler (BD-600, BD-601, BD-610; ADR-113, ADR-114, ADR-116, ADR-117; §54.0 rule 7; §54.16;
//! §56.7 item 6).

pub mod capacity;
pub mod check;
pub mod consequences;
pub mod evaluate;
pub mod grants;
pub mod parse;
pub mod render;
pub mod scheduler;
pub mod spec;
pub mod status;

use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::journey::b3;
use crate::journey::run_log::{RunLine, git_rev};
use crate::json::format_json_string as jstr;
use crate::plan::capacity::{CapacityRegistry, classify_spec_edges};
use crate::plan::check::compile_plan;
use crate::plan::consequences::{
    StatusMapPolicy, check_record_scopes, check_record_statuses, query_consequences,
    validate_status_map_policy,
};
use crate::plan::evaluate::{HostCoverageManifest, evaluate_phases};
use crate::plan::grants::{GrantLedger, reconcile_grants};
use crate::plan::parse::{load_spec_dir, load_spec_dir_with_mode};
use crate::plan::render::{
    render_canonical_spec, render_m0_exit_record_form, render_registers, verify_rendered_dir,
    write_rendered_bundle,
};
use crate::plan::scheduler::{SchedulePolicy, generate_schedule_report};
use crate::{emit, next_arg, next_path};

const PLAN_USE: &str = "\
Usage: cargo xtask plan <check|render|schedule> [OPTIONS]

Subcommands:
  check     Run G-VV-102 plan compiler, optional G-VV-100 phase evaluator (--manifest),
            and optional --rendered byte-for-byte drift check
  render    Deterministically regenerate all 14 §56.7 item 6 registers from plan/spec/
  schedule  Compute resource-constrained optimistic/base/stress schedules (G-PORT-102; BD-601)

Options (check):
  --spec DIR             Typed spec directory (default: `plan/spec`)
  --manifest PATH        Host-coverage TOML manifest for G-VV-100 phase evaluation
  --consequences EVENT   Propagate EVENT only along evidence dependencies (G-VV-101; BD-610)
  --require-scope        Require six-field scope and three-field rule-7 status on gates/kills/branches
  --status-map PATH      Validate a §54.0 rule-7 status-map policy TOML against PD-458 (G-VV-101)
  --rendered             Verify rendered registers in `--rendered-dir` match fresh render
  --rendered-dir DIR     Directory holding committed rendered tables (default: `plan/rendered`)
  --json                 Emit JSON report
  -h, --help             Show this help and exit 0

Options (render):
  --spec DIR               Typed spec directory (default: `plan/spec`)
  --out-dir DIR            Output directory for generated registers (default: `plan/rendered`)
  --canonical-spec         Also emit canonicalized TOML spec files under `<out-dir>/spec/`
  --m0-exit-form PATH      Render the M0 exit record form (§37.5, §54.2, §48.14; BD-600.12) to PATH
  --branch-manifest PATH   BD-016 branch manifest TOML (default: `docs/delivery/branch_manifest.toml` if present)
  --claims PATH            Claims registry JSON for recorded gate_evidence (default: `fchem-claims.json` if present)
  --log PATH               Write §56.0 non-journey JSON-lines log (`bead = BD-600.12`)
  --include-content        Include rendered `markdown` and `log_line` strings in `--json` output
  --json                   Emit JSON summary (spec_blake3, bundle_blake3, file count)
  -h, --help               Show this help and exit 0

Options (schedule):
  --spec DIR               Typed spec directory (default: `plan/spec`)
  --capacity PATH          Capacity registry TOML (default: `registries/capacity.toml`)
  --lab-delay-hours N      Delay lab-bound operations by N hours (default: 0)
  --no-linux-runner        Force qualified Linux runner unavailable (0 slots)
  --exact                  Require exact enumerator (refuses > 10 ops)
  --stable                 Enforce per-operation start-time monotonicity on +1 bottleneck re-solves
  --grants PATH            Check the live operations in PATH against its captured allocator grants
  --json                   Emit JSON schedule report
  -h, --help               Show this help and exit 0
";

/// CLI entrypoint for `cargo xtask plan <check|render|schedule>`.
///
/// # Errors
/// Returns usage, parse, or I/O errors (mapped to exit code 2 by `run_cli`).
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        let _ = write!(out, "{PLAN_USE}");
        return Ok(0);
    };
    match sub {
        "-h" | "--help" | "help" => {
            let _ = write!(out, "{PLAN_USE}");
            Ok(0)
        }
        "check" => run_check(&args[1..], out, err),
        "render" => run_render(&args[1..], out, err),
        "schedule" => run_schedule(&args[1..], out, err),
        other => Err(format!("unknown `plan` subcommand `{other}`\n\n{PLAN_USE}")),
    }
}

fn run_check(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut spec_dir = PathBuf::from("plan/spec");
    let mut manifest_path: Option<PathBuf> = None;
    let mut consequences_event: Option<String> = None;
    let mut require_scope = false;
    let mut status_map_path: Option<PathBuf> = None;
    let mut check_rendered = false;
    let mut rendered_dir = PathBuf::from("plan/rendered");
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{PLAN_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--require-scope" => {
                require_scope = true;
                i += 1;
            }
            "--status-map" => status_map_path = next_path(args, &mut i, "--status-map")?,
            "--rendered" => {
                check_rendered = true;
                i += 1;
            }
            "--spec" => {
                if let Some(p) = next_path(args, &mut i, "--spec")? {
                    spec_dir = p;
                }
            }
            "--manifest" => manifest_path = next_path(args, &mut i, "--manifest")?,
            "--consequences" => {
                let ev = next_arg(args, &mut i, "--consequences")?;
                if ev.trim().is_empty() {
                    return Err("`--consequences` event must be non-empty".to_owned());
                }
                consequences_event = Some(ev.to_owned());
            }
            "--rendered-dir" => {
                if let Some(p) = next_path(args, &mut i, "--rendered-dir")? {
                    rendered_dir = p;
                }
            }
            other => {
                return Err(format!(
                    "unknown option `{other}` for `plan check`\n\n{PLAN_USE}"
                ));
            }
        }
    }

    // Load with `allow_duplicate_gates = true` so duplicate gate definitions surface as structured
    // G-VV-102 `DuplicateGateDefinition` findings instead of an untyped parse abort.
    let spec = load_spec_dir_with_mode(&spec_dir, true).map_err(|e| e.to_string())?;
    let compile = compile_plan(&spec);
    let scope_violations = if require_scope {
        let mut all = check_record_scopes(&spec);
        all.extend(check_record_statuses(&spec));
        all.sort();
        Some(all)
    } else {
        None
    };
    let status_map_violations = match status_map_path {
        Some(ref smp) => {
            let policy = StatusMapPolicy::load_toml(smp)?;
            match validate_status_map_policy(&policy) {
                Ok(()) => Some(Vec::new()),
                Err(errs) => Some(errs),
            }
        }
        None => None,
    };
    let eval = match manifest_path {
        Some(ref mp) => {
            let m = HostCoverageManifest::load(mp)?;
            Some(evaluate_phases(&spec, &m))
        }
        None => None,
    };
    let consequences = consequences_event
        .as_deref()
        .map(|ev| query_consequences(&spec, ev));
    let rendered_diffs = if check_rendered {
        Some(verify_rendered_dir(&spec, &rendered_dir))
    } else {
        None
    };

    let ok = compile.is_ok()
        && scope_violations.as_ref().is_none_or(Vec::is_empty)
        && status_map_violations.as_ref().is_none_or(Vec::is_empty)
        && eval.as_ref().is_none_or(|e| !e.has_blocking_violations())
        && rendered_diffs.as_ref().is_none_or(Vec::is_empty);

    let mut text = compile.to_string();
    if let Some(ref sv) = scope_violations {
        if sv.is_empty() {
            let _ = writeln!(
                text,
                "PASS G-VV-101/scope: all gate/kill/branch records scoped"
            );
        } else {
            let _ = writeln!(text, "FAIL G-VV-101/scope: {} scope finding(s)", sv.len());
            for v in sv {
                let _ = writeln!(text, "  {v}");
            }
        }
    }
    if let Some(ref smv) = status_map_violations {
        if smv.is_empty() {
            let _ = writeln!(
                text,
                "PASS G-VV-101/status-map: status map conforms to §54.0 rule 7 (PD-458 clear)"
            );
        } else {
            let _ = writeln!(
                text,
                "FAIL G-VV-101/status-map: {} PD-458 finding(s)",
                smv.len()
            );
            for v in smv {
                let _ = writeln!(text, "  FAIL [G-VV-101/PD-458] {v}");
            }
        }
    }
    if let Some(ref ev) = eval {
        let _ = write!(text, "{ev}");
    }
    if let Some(ref csq) = consequences {
        let _ = write!(text, "{csq}");
    }
    if let Some(ref diffs) = rendered_diffs {
        if diffs.is_empty() {
            let _ = writeln!(
                text,
                "PASS plan/rendered: all generated registers match `{}` byte-for-byte",
                rendered_dir.display()
            );
        } else {
            let _ = writeln!(
                text,
                "FAIL plan/rendered: {} register drift finding(s)",
                diffs.len()
            );
            for d in diffs {
                let _ = writeln!(text, "  {d}");
            }
        }
    }

    let scope_json = match scope_violations {
        None => "null".to_owned(),
        Some(ref sv) => {
            let items: Vec<String> = sv
                .iter()
                .map(consequences::ScopeViolation::to_json)
                .collect();
            format!("[{}]", items.join(","))
        }
    };
    let eval_json = eval
        .as_ref()
        .map_or_else(|| "null".to_owned(), |e| e.to_json());
    let csq_json = consequences
        .as_ref()
        .map_or_else(|| "null".to_owned(), |c| c.to_json());
    let diffs_json = match rendered_diffs {
        None => "null".to_owned(),
        Some(ref ds) => {
            let items: Vec<String> = ds.iter().map(render::RenderedDiff::to_json).collect();
            format!("[{}]", items.join(","))
        }
    };
    let status_map_json = match status_map_violations {
        None => "null".to_owned(),
        Some(ref smv) => {
            let items: Vec<String> = smv.iter().map(|s| jstr(s)).collect();
            format!("[{}]", items.join(","))
        }
    };
    let json = format!(
        "{{\"ok\":{},\"compile\":{},\"scope_violations\":{},\"status_map_violations\":{},\"evaluation\":{},\"consequences\":{},\"rendered_diffs\":{}}}",
        ok,
        compile.to_json(),
        scope_json,
        status_map_json,
        eval_json,
        csq_json,
        diffs_json
    );
    Ok(emit(ok, &text, &json, json_mode, out, err))
}

fn collect_spec_file_digests(spec_dir: &Path) -> Result<Vec<(String, String)>, String> {
    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(spec_dir)
        .map_err(|e| format!("read_dir `{}` failed: {e}", spec_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("dir entry `{}` failed: {e}", spec_dir.display()))?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("toml")
            && let Some(name) = path.file_name().and_then(|s| s.to_str())
        {
            entries.push((format!("spec/{name}"), path));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = Vec::with_capacity(entries.len());
    for (label, path) in entries {
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("read `{}` failed: {e}", path.display()))?;
        out.push((label, b3::digest(&bytes)));
    }
    Ok(out)
}

fn run_render(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let started = Instant::now();
    let mut spec_dir = PathBuf::from("plan/spec");
    let mut out_dir = PathBuf::from("plan/rendered");
    let mut canonical_spec = false;
    let mut m0_exit_form: Option<PathBuf> = None;
    let mut branch_manifest: Option<PathBuf> = None;
    let mut claims_path: Option<PathBuf> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut include_content = false;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{PLAN_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--canonical-spec" => {
                canonical_spec = true;
                i += 1;
            }
            "--spec" => {
                if let Some(p) = next_path(args, &mut i, "--spec")? {
                    spec_dir = p;
                }
            }
            "--out-dir" => {
                if let Some(p) = next_path(args, &mut i, "--out-dir")? {
                    out_dir = p;
                }
            }
            "--m0-exit-form" => m0_exit_form = next_path(args, &mut i, "--m0-exit-form")?,
            "--branch-manifest" => branch_manifest = next_path(args, &mut i, "--branch-manifest")?,
            "--claims" => claims_path = next_path(args, &mut i, "--claims")?,
            "--log" => log_path = next_path(args, &mut i, "--log")?,
            "--include-content" => {
                include_content = true;
                i += 1;
            }
            other => {
                return Err(format!(
                    "unknown option `{other}` for `plan render`\n\n{PLAN_USE}"
                ));
            }
        }
    }

    let spec = load_spec_dir(&spec_dir).map_err(|e| e.to_string())?;
    let compile = compile_plan(&spec);
    if !compile.is_ok() {
        return Ok(emit(
            false,
            &compile.to_string(),
            &compile.to_json(),
            json_mode,
            out,
            err,
        ));
    }

    if let Some(form_out) = m0_exit_form {
        let default_bm = PathBuf::from("docs/delivery/branch_manifest.toml");
        let bm_opt = branch_manifest.or_else(|| default_bm.exists().then_some(default_bm));
        let default_cl = PathBuf::from("fchem-claims.json");
        let cl_opt = claims_path.or_else(|| default_cl.exists().then_some(default_cl));
        let rev = git_rev();
        let form =
            render_m0_exit_record_form(&spec, bm_opt.as_deref(), cl_opt.as_deref(), &rev)?;
        if let Some(parent) = form_out.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("mkdir `{}` failed: {e}", parent.display()))?;
        }
        std::fs::write(&form_out, form.markdown.as_bytes())
            .map_err(|e| format!("write `{}` failed: {e}", form_out.display()))?;
        let mut emitted_log_line: Option<String> = None;
        if let Some(lp) = log_path {
            if let Some(parent) = lp.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("mkdir `{}` failed: {e}", parent.display()))?;
            }
            let mut rl = RunLine::check("BD-600.12", "m0-exit-record-form", started)
                .outcome("PASS")
                .extra("selected_branch", jstr(&form.selected_branch))
                .extra("m0_exit_form_blake3", jstr(&form.blake3))
                .extra("pending_count", form.pending_count.to_string())
                .extra("met_count", form.met_count.to_string());
            for (k, v) in collect_spec_file_digests(&spec_dir)? {
                rl = rl.input(&k, v);
            }
            if let Some(ref bmd) = form.branch_manifest_blake3 {
                rl = rl.input("branch_manifest", bmd.clone());
            }
            if let Some(ref cld) = form.claims_blake3 {
                rl = rl.input("fchem_claims", cld.clone());
            }
            let line = rl.render()?;
            std::fs::write(&lp, format!("{line}\n"))
                .map_err(|e| format!("write `{}` failed: {e}", lp.display()))?;
            emitted_log_line = Some(line);
        }
        let text = format!(
            "PASS plan render --m0-exit-form: wrote `{}` (branch={}, rows37_5={}, acc54_2={}, cg48_14={}, met={}, pending={}, blake3={})\n",
            form_out.display(),
            form.selected_branch,
            form.section_37_5_rows,
            form.section_54_2_gates,
            form.section_48_14_m0_gates,
            form.met_count,
            form.pending_count,
            form.blake3
        );
        let content_fields = if include_content {
            format!(
                ",\"markdown\":{},\"log_line\":{}",
                jstr(&form.markdown),
                emitted_log_line
                    .as_deref()
                    .map_or_else(|| "null".to_owned(), jstr)
            )
        } else {
            String::new()
        };
        let json = format!(
            "{{\"ok\":true,\"path\":{},\"blake3\":{},\"spec_blake3\":{},\"selected_branch\":{},\"section_37_5_rows\":{},\"section_54_2_gates\":{},\"section_48_14_m0_gates\":{},\"met_count\":{},\"pending_count\":{},\"not_applicable_count\":{},\"not_met_count\":{}{}}}",
            jstr(&form_out.display().to_string()),
            jstr(&form.blake3),
            jstr(&form.spec_blake3),
            jstr(&form.selected_branch),
            form.section_37_5_rows,
            form.section_54_2_gates,
            form.section_48_14_m0_gates,
            form.met_count,
            form.pending_count,
            form.not_applicable_count,
            form.not_met_count,
            content_fields
        );
        return Ok(emit(true, &text, &json, json_mode, out, err));
    }

    let bundle = render_registers(&spec);
    write_rendered_bundle(&bundle, &out_dir)?;
    if canonical_spec {
        let canon_dir = out_dir.join("spec");
        std::fs::create_dir_all(&canon_dir)
            .map_err(|e| format!("mkdir `{}` failed: {e}", canon_dir.display()))?;
        for (name, content) in render_canonical_spec(&spec) {
            let p = canon_dir.join(name);
            std::fs::write(&p, content.as_bytes())
                .map_err(|e| format!("write `{}` failed: {e}", p.display()))?;
        }
    }

    let text = format!(
        "PASS plan render: wrote {} register(s) to `{}` (spec_blake3={}, bundle_blake3={})\n",
        bundle.files.len(),
        out_dir.display(),
        bundle.spec_blake3,
        bundle.bundle_blake3
    );
    let json = format!(
        "{{\"ok\":true,\"out_dir\":{},\"file_count\":{},\"spec_blake3\":{},\"bundle_blake3\":{}}}",
        jstr(&out_dir.display().to_string()),
        bundle.files.len(),
        jstr(&bundle.spec_blake3),
        jstr(&bundle.bundle_blake3)
    );
    Ok(emit(true, &text, &json, json_mode, out, err))
}

fn run_schedule(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut spec_dir = PathBuf::from("plan/spec");
    let mut capacity_path = PathBuf::from("registries/capacity.toml");
    let mut lab_delay_hours = 0u32;
    let mut force_no_linux_runner = false;
    let mut require_exact = false;
    let mut policy = SchedulePolicy::Default;
    let mut grants_path: Option<PathBuf> = None;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{PLAN_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--no-linux-runner" => {
                force_no_linux_runner = true;
                i += 1;
            }
            "--exact" => {
                require_exact = true;
                i += 1;
            }
            "--stable" => {
                policy = SchedulePolicy::StableStartTimes;
                i += 1;
            }
            "--spec" => {
                if let Some(p) = next_path(args, &mut i, "--spec")? {
                    spec_dir = p;
                }
            }
            "--capacity" => {
                if let Some(p) = next_path(args, &mut i, "--capacity")? {
                    capacity_path = p;
                }
            }
            "--grants" => {
                if let Some(p) = next_path(args, &mut i, "--grants")? {
                    grants_path = Some(p);
                }
            }
            "--lab-delay-hours" => {
                let raw = next_arg(args, &mut i, "--lab-delay-hours")?;
                lab_delay_hours = raw
                    .parse::<u32>()
                    .map_err(|_| format!("invalid `--lab-delay-hours` `{raw}`"))?;
            }
            other => {
                return Err(format!(
                    "unknown option `{other}` for `plan schedule`\n\n{PLAN_USE}"
                ));
            }
        }
    }

    let spec = load_spec_dir(&spec_dir).map_err(|e| e.to_string())?;
    let compile = compile_plan(&spec);
    if !compile.is_ok() {
        return Ok(emit(
            false,
            &compile.to_string(),
            &compile.to_json(),
            json_mode,
            out,
            err,
        ));
    }
    if let Err(edge_errs) = classify_spec_edges(&spec) {
        return Err(format!(
            "edge classification failed: {}",
            edge_errs.join("; ")
        ));
    }
    let reg = CapacityRegistry::load(&capacity_path)?;
    if let Err(missing) = reg.check_bead_coverage(&spec) {
        return Err(format!(
            "capacity registry `{}` missing bead coverage for: {}",
            capacity_path.display(),
            missing.join(", ")
        ));
    }
    let mut report = generate_schedule_report(
        &spec,
        &reg,
        lab_delay_hours,
        force_no_linux_runner,
        require_exact,
        policy,
    )?;
    if let Some(path) = grants_path {
        // The base scenario's slots: a class with none qualified grants nothing.
        let ledger = GrantLedger::load(&path)?;
        report.operation_grants = Some(reconcile_grants(&reg, &report.base.inputs.slots, &ledger));
    }
    Ok(emit(
        report.ok(),
        &report.to_string(),
        &report.to_json(),
        json_mode,
        out,
        err,
    ))
}
