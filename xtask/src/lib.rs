#![forbid(unsafe_code)]
//! Std-only workspace CI checks invoked via `cargo xtask` (BD-017, BD-021, BD-022; plan §44.1, §47.5).

pub mod bundle;
pub mod check_chem_claims;
pub mod check_color;
pub mod check_contracts;
pub mod check_corpus_licenses;
pub mod check_durability_horizon;
pub mod check_gates;
pub mod check_journey_coverage;
pub mod check_layers;
pub mod check_leads;
pub mod check_licenses;
pub mod check_maturity;
pub mod check_oracles;
pub mod check_runtime_identity;
pub mod check_schedule;
pub mod check_scope;
pub mod check_slots;
pub mod check_stack_lock;
pub mod check_status_fields;
pub mod check_test_liveness;
pub mod check_substrate;
pub mod ci;
pub mod det_lints;
pub mod dsr;
pub mod journey;
pub mod json;
pub mod loc;
pub mod plan;
pub mod ratchet;
pub mod registry_toml;
pub mod schedule;
pub mod upstream_audit;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::check_contracts::{evaluate_contracts, load_workspace_contracts};
use crate::check_layers::{evaluate_layers, scan_workspace_journey_refs};
use crate::check_schedule::{WorkspaceMetadata, discover_probes_on_disk, evaluate_schedule};
use crate::check_scope::{evaluate_scope, load_workspace_scope_inputs};
use crate::json::{JsonValue, parse_json};
use crate::loc::records::UtcDate;
use crate::loc::{
    CrateObservedMetrics, DEFAULT_CHURN_WINDOW_DAYS, LocBudget, current_git_rev,
    evaluate_loc_budget, measure_fixture_bytes, measure_workspace_crates, opt_json_u64,
    parse_merge_deltas_json, parse_timings_json,
};
use crate::schedule::Schedule;

const USAGE: &str = "\
Usage: cargo xtask <SUBCOMMAND> [OPTIONS]

Subcommands:
  check-schedule   Verify workspace crates, edges, probes and harness against registries/schedule.toml (G-SUB-05)
  loc              Measure non-test Rust LOC, costs, thresholds, debts and amendments against registries/loc_budget.toml (G-SUB-07)
  check-scope      Verify each crate's top-level module families stay inside its declared charter (G-SUB-07, KILL-SUB-04)
  check-contracts  Verify CONTRACT.md verbatim headings, INV-SUB-13 dependency targets and CGR-07 non-shrink
  check-durability-horizon  Check DUR4 roster entries against month 36 - H (BD-139.03; no durability claim)
  check-layers     Verify §44.2 layer direction (L0-L6, UTIL, CI) and INV-WEDGE-01 core isolation
  journey          Validate data/journeys/ schema (--check-schema) and INV-WEDGE-01 lints (--lint); `journey run <ID>` runs one
  check-journey-coverage  Enforce 14-day crates_exercised freeze and KILL-WEDGE-10 public-API lock (G-SUB-06)
  check-chem-claims  Check fchem-claims.json against the §49.3 rules decidable at M0 (G-VV-CGR-01, partial)
  check-slots      Verify every rung output type maps to a SlotSpec and every consumer id resolves (G-RUNG-09)
  check-corpus-licenses  Licence firewall over data/chemdb, quarantine/ and the tracked tree: checks (1)-(10) live with data/chemreg/rights/ (G-DATA-06, G-DATA-93)
  check-leads      Verify sealed §34.8 Part VII acquisition-lead eligibility reports, census zero-count, dependence groups and OPEN-OWN-06 gaps (G-DATA-95, BD-561)
  check-gates      Verify the 74-row §48.14 G-VV CG staging register (29 M0 + 45 post-M0), gate_evidence integrity, and G-RUNG-01 bundle rules (D-013, BD-063)
  check-status-fields  Flag status fields, setters and input keys that are assigned instead of derived (FW-56.03)
  check-test-liveness  Flag tests that cannot fail, tautologies, unbeaded ignores and production placeholders (FW-60.04)
  check-log        Validate §56.0 JSON-lines e2e logs against docs/delivery/LOG_SCHEMA.md
  check-tolerances Tolerance ratchet over fchem-gate-tolerances.toml against a base revision (G-VV-CGR-05)
  check-non-deletion  Rows and gate ids never deleted; CONTRACT.md never cut below 80 % unless moved (G-VV-CGR-07)
  check-closures   Closure evidence for closed beads and defect dispositions; KILL-VV-05 counts (G-VV-CGR-08)
  check-oracles    Dev-only oracles: a note per external dev-dependency, no oracle on its runtime path (G-VV-CGO-01)
  check-det-lints  CG5-03 libm and `powi` doctrine over cross-ISA and would-be cross-ISA crates (G-VV-CG5-03)
  check-cargo-env  .cargo/config.toml sets [env] RAYON_NUM_THREADS within RULE 1.1's 8 cores (BD-030.05)
  check-substrate  Cx, package, source and one-asupersync rules over every present workspace (G-SUB-04, G-SUB-02)
  check-stack-lock Lock <-> Cargo.lock <-> upstream.lock <-> .deps/ heads and direct FD confinement (G-SUB-03, G-SUB-10)
  check-runtime-identity  One approved asupersync id per present workspace; no Cx across workspaces (G-SUB-02, G-SUB-106 static)
  check-color      No positive Color literal outside fchem-admit; handle-only authority; numerical APIs return none (G-VV-CGR-03, -04); one AdmissionVerifier (INV-CLM-02)
  check-ratchet    Enumeration ratchet: each closed enum's variant count equals `current` <= `ceiling`; ceiling changes cite an ADR (INV-SUB-06)
  check-licenses   Code-dependency licences across normal/build/dev closures and trusted-boundary/clean-room scan (G-SUB-10, G-SUB-11)
  upstream-audit   Read-only upstream candidate audit: scratch fetch, V0 rustdoc-JSON diff, classifier, and `br create` (G-SUB-105)
  check-maturity   capability-maturity.json levels L1-L5 verbatim (DR-X2-10) and the M-phase notation lint in time fields (ADR-014, ADR-017)
  build-time       Measure incremental test-build wall time and classify G-WEDGE-00 row 5 / KILL-WEDGE-01 (BD-069)
  bundle-check     Verify Portable Evidence Bundle v1 against recorded commit/tree/blob ids, never HEAD (G-DATA-94, BD-553)
  dsr-qualify      Clean-export hermetic candidate qualification and protected `qualification.json` writer (G-SUB-103, BD-603)
  integrate        Verify receipt + recomputed execution-input digest and atomically CAS-advance bare `main` (G-SUB-103, BD-603)
  plan             Typed `plan/spec/` compiler & scoped consequences (`plan check`), renderer (`plan render`), and capacity scheduler (`plan schedule`, BD-600/BD-601/BD-610)
  ci               The one CI command: every registered check of a lane (--lane merge|nightly|weekly), its arms and the journeys (BD-027, BD-068.01)
  check-infra-preflight  Read-only operational preflight: local disk vs 20 GiB sbh floor, $BUILD_SSD headroom, and rch fleet health (BD-027.33)
  doctor                 Unified read-only diagnostic cockpit (< 10 s) with Cech 1-cocycle obstructions and Galaxy-Brain output (FW-71.01)
  ldfi-audit             Lineage-Driven Fault Injection (LDFI) minimal cut-set dead-gate auditor and HDD shrinker (FW-72.01)
  check-probe-sync       Verify probes, annex, admission-smoke path deps, .rchignore, and pinned .deps/frankensim/ sync overlay (BD-027.30)
  check-formal-pins      Verify formal/rust_source_pins.toml BLAKE3 locks between transcribed Rust sources and formal/FChem/*.lean (FW-71.05)
  check-beads-hygiene    Read-only beads queue hygiene check over .beads/issues.jsonl: dangling deps, closed-with-open-blocker, stale WIP, ready external-lab (BD-074.07)
  help             Show this subcommand list and exit 0
";

const SCHED_USE: &str = "Usage: cargo xtask check-schedule [--schedule PATH] [--metadata PATH] [--probes-dir PATH] [--no-disk-probes] [--json] [-h|--help]\n";
const LOC_USE: &str = "Usage: cargo xtask loc [--budget PATH] [--schedule PATH] [--workspace-root PATH] [--metrics PATH] [--timings PATH] [--merge-base SHA40] [--merge-deltas PATH] [--eval-date YYYY-MM-DD] [--git-rev REV] [--churn-days N] [--no-git-churn] [--receipt PATH] [--json] [-h|--help]\n";
const SCOPE_USE: &str =
    "Usage: cargo xtask check-scope [--budget PATH] [--metadata PATH] [--json] [-h|--help]\n";
const CONTRACTS_USE: &str = "Usage: cargo xtask check-contracts [--metadata PATH] [--workspace-root PATH] [--contract-base REV] [--json] [-h|--help]\n";
const LAYERS_USE: &str = "Usage: cargo xtask check-layers [--schedule PATH] [--metadata PATH] [--no-source-scan] [--json] [-h|--help]\n";

/// Execute the `xtask` CLI dispatcher over `args` (excluding argv[0]).
/// Exit codes: `0` pass/help, `1` gate finding, `2` usage/parse/I/O error.
pub fn run_cli<I, S>(args: I, stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let items: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    let Some(subcmd) = items.first().map(String::as_str) else {
        let _ = write!(stdout, "{USAGE}");
        return 0;
    };
    let res = match subcmd {
        "help" | "-h" | "--help" => {
            let _ = write!(stdout, "{USAGE}");
            return 0;
        }
        "check-schedule" => run_check_schedule(&items[1..], stdout, stderr),
        "loc" => run_loc(&items[1..], stdout, stderr),
        "check-scope" => run_check_scope(&items[1..], stdout, stderr),
        "check-contracts" => run_check_contracts(&items[1..], stdout, stderr),
        "check-durability-horizon" => {
            check_durability_horizon::run_cli(&items[1..], stdout, stderr)
        }
        "check-layers" => run_check_layers(&items[1..], stdout, stderr),
        "journey" => journey::run_journey_cli(&items[1..], stdout, stderr),
        "check-journey-coverage" => check_journey_coverage::run_cli(&items[1..], stdout, stderr),
        "check-log" | "log" => journey::run_check_log_cli(&items[1..], stdout, stderr),
        "check-chem-claims" => check_chem_claims::check::run_cli(&items[1..], stdout, stderr),
        "check-slots" => check_slots::run_cli(&items[1..], stdout, stderr),
        "check-corpus-licenses" => check_corpus_licenses::run_cli(&items[1..], stdout, stderr),
        "check-tolerances" => ratchet::cli::run_check_tolerances(&items[1..], stdout, stderr),
        "check-non-deletion" => ratchet::cli::run_check_non_deletion(&items[1..], stdout, stderr),
        "check-closures" => ratchet::cli::run_check_closures(&items[1..], stdout, stderr),
        "check-oracles" => check_oracles::run_cli(&items[1..], stdout, stderr),
        "check-det-lints" => det_lints::run_cli(&items[1..], stdout, stderr),
        "check-cargo-env" => ci::cargo_env::run_cli(&items[1..], stdout, stderr),
        "check-substrate" => check_substrate::run_cli(&items[1..], stdout, stderr),
        "check-stack-lock" => check_stack_lock::run_cli(&items[1..], stdout, stderr),
        "check-runtime-identity" => check_runtime_identity::run_cli(&items[1..], stdout, stderr),
        "check-color" => check_color::run_cli(&items[1..], stdout, stderr),
        "check-ratchet" => ratchet::enumeration::run_cli(&items[1..], stdout, stderr),
        "check-licenses" => check_licenses::run_cli(&items[1..], stdout, stderr),
        "upstream-audit" => upstream_audit::run_cli(&items[1..], stdout, stderr),
        "check-maturity" => check_maturity::run_cli(&items[1..], stdout, stderr),
        "build-time" => ci::build_time::run_cli(&items[1..], stdout, stderr),
        "bundle-check" => bundle::check::run_cli(&items[1..], stdout, stderr),
        "check-leads" => Ok(check_leads::run_cli(&items[1..], stdout, stderr)),
        "check-gates" => Ok(check_gates::run_cli(&items[1..], stdout, stderr)),
        "check-status-fields" => Ok(check_status_fields::run_cli(&items[1..], stdout, stderr)),
        "check-test-liveness" => Ok(check_test_liveness::run_cli(&items[1..], stdout, stderr)),
        "dsr-qualify" => dsr::qualify::run_cli(&items[1..], stdout, stderr),
        "integrate" => dsr::integrate::run_cli(&items[1..], stdout, stderr),
        "plan" => plan::run_cli(&items[1..], stdout, stderr),
        "ci" => ci::cli::run_cli(&items[1..], stdout, stderr),
        "check-infra-preflight" => ci::infra_preflight::run_cli(&items[1..], stdout, stderr),
        "doctor" => ci::doctor::run_cli(&items[1..], stdout, stderr),
        "ldfi-audit" => ci::ldfi::run_cli(&items[1..], stdout, stderr),
        "check-probe-sync" => check_stack_lock::probe_sync::run_cli(&items[1..], stdout, stderr),
        "check-formal-pins" => check_contracts::formal_pins::run_cli(&items[1..], stdout, stderr),
        "check-beads-hygiene" => ratchet::beads_hygiene::run_cli(&items[1..], stdout, stderr),
        other => Err(format!("unknown xtask subcommand `{other}`\n\n{USAGE}")),
    };
    match res {
        Ok(code) => code,
        Err(msg) => {
            let _ = writeln!(stderr, "error: {msg}");
            2
        }
    }
}

pub(crate) fn next_arg<'a>(
    args: &'a [String],
    i: &mut usize,
    flag: &str,
) -> Result<&'a str, String> {
    let val = args
        .get(*i + 1)
        .ok_or_else(|| format!("`{flag}` requires an argument"))?;
    *i += 2;
    Ok(val.as_str())
}

pub(crate) fn next_path(
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<Option<PathBuf>, String> {
    Ok(Some(PathBuf::from(next_arg(args, i, flag)?)))
}

pub(crate) fn emit(
    ok: bool,
    text: &str,
    json: &str,
    jm: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if jm {
        let _ = writeln!(out, "{json}");
    } else if ok {
        let _ = write!(out, "{text}");
    } else {
        let _ = write!(err, "{text}");
    }
    i32::from(!ok)
}

fn load_with_meta<T>(
    reg_p: Option<&Path>,
    meta_p: Option<&Path>,
    rel: &str,
    loader: fn(&Path) -> Result<T, String>,
) -> Result<(WorkspaceMetadata, T), String> {
    let pre = reg_p.map(loader).transpose()?;
    let meta = load_metadata(meta_p)?;
    let reg = match pre {
        Some(r) => r,
        None => loader(&ws_file(&meta.workspace_root, rel))?,
    };
    Ok((meta, reg))
}

fn run_check_schedule(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut sp, mut mp, mut pp) = (None, None, None);
    let (mut no_probes, mut jm, mut i) = (false, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{SCHED_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--no-disk-probes" => {
                no_probes = true;
                i += 1;
            }
            "--schedule" => sp = next_path(args, &mut i, "--schedule")?,
            "--metadata" => mp = next_path(args, &mut i, "--metadata")?,
            "--probes-dir" => pp = next_path(args, &mut i, "--probes-dir")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-schedule`\n\n{SCHED_USE}"
                ));
            }
        }
    }
    let (meta, sched) = load_with_meta(
        sp.as_deref(),
        mp.as_deref(),
        "registries/schedule.toml",
        load_schedule,
    )?;
    let probes = if no_probes {
        BTreeSet::new()
    } else if let Some(ref pd) = pp {
        if !pd.exists() {
            return Err(format!("`--probes-dir` `{}` does not exist", pd.display()));
        }
        discover_probes_on_disk(pd, &sched.probes.probes_root)?
    } else if meta.workspace_root.is_empty() {
        BTreeSet::new()
    } else {
        let p = Path::new(&meta.workspace_root).join(&sched.probes.probes_root);
        discover_probes_on_disk(&p, &sched.probes.probes_root)?
    };
    let v = evaluate_schedule(&sched, &meta, &probes);
    Ok(emit(
        v.is_ok(),
        &v.to_string(),
        &v.to_json_line(),
        jm,
        out,
        err,
    ))
}

fn run_loc(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut base = None;
    let (mut bp, mut sp, mut ws, mut mp) = (None, None, None, None);
    let (mut tp, mut dp, mut rp) = (None, None, None);
    let (mut date_arg, mut rev_arg) = (None, None);
    let (mut churn_days, mut no_churn, mut jm, mut i) =
        (DEFAULT_CHURN_WINDOW_DAYS, false, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{LOC_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--no-git-churn" => {
                no_churn = true;
                i += 1;
            }
            "--budget" => bp = next_path(args, &mut i, "--budget")?,
            "--schedule" => sp = next_path(args, &mut i, "--schedule")?,
            "--workspace-root" => ws = next_path(args, &mut i, "--workspace-root")?,
            "--metrics" => mp = next_path(args, &mut i, "--metrics")?,
            "--timings" => tp = next_path(args, &mut i, "--timings")?,
            "--merge-deltas" => dp = next_path(args, &mut i, "--merge-deltas")?,
            "--merge-base" => base = Some(next_arg(args, &mut i, "--merge-base")?),
            "--receipt" => rp = next_path(args, &mut i, "--receipt")?,
            "--eval-date" => date_arg = Some(next_arg(args, &mut i, "--eval-date")?.to_string()),
            "--git-rev" => rev_arg = Some(next_arg(args, &mut i, "--git-rev")?.to_string()),
            "--churn-days" => {
                let raw = next_arg(args, &mut i, "--churn-days")?;
                churn_days = raw
                    .parse()
                    .map_err(|_| format!("invalid `--churn-days` `{raw}`"))?;
            }
            f => return Err(format!("unknown option `{f}` for `loc`\n\n{LOC_USE}")),
        }
    }
    let eval_date = match date_arg.or_else(|| std::env::var("FCHEM_EVAL_DATE").ok()) {
        Some(raw) => UtcDate::parse(&raw).map_err(|e| format!("invalid evaluation date: {e}"))?,
        None => UtcDate::today_utc(),
    };
    let root = ws.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    if base.is_some() && (bp.is_some() || sp.is_some() || mp.is_some()) {
        return Err("LOC merge verification requires the real budget, schedule and metrics".into());
    }
    let budget = load_budget(&bp.unwrap_or_else(|| root.join("registries/loc_budget.toml")))?;
    let spath = sp.or_else(|| {
        let p = root.join("registries/schedule.toml");
        p.is_file().then_some(p)
    });
    if let Some(ref p) = spath {
        let sched = load_schedule(p)?;
        budget
            .validate_against_schedule(&sched)
            .map_err(|es| es.join("\nerror: "))?;
    }
    let rev = rev_arg.unwrap_or_else(|| current_git_rev(&root));
    let declared = dp
        .as_deref()
        .map(|p| parse_merge_deltas_json(&read_text(p)?))
        .transpose()?;
    let deltas = match base {
        Some(id) => loc::merge::compare(&root, &budget, id, &rev, declared)?,
        None => declared.unwrap_or_default(),
    };
    let (metrics, fix_b) = match mp {
        Some(ref p) => load_metrics_override(p)?,
        None => {
            let timings = match tp {
                Some(ref p) => parse_timings_json(&read_text(p)?)?,
                None => BTreeMap::new(),
            };
            let m = measure_workspace_crates(
                &root, &budget, &timings, eval_date, churn_days, !no_churn,
            )?;
            (m, measure_fixture_bytes(&root, &budget.fixtures.paths)?)
        }
    };
    let r = evaluate_loc_budget(
        &budget, &metrics, &deltas, fix_b, eval_date, rev, churn_days,
    );
    let jl = r.to_json_line();
    if let Some(ref p) = rp {
        if let Some(par) = p.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par).map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
        }
        std::fs::write(p, format!("{jl}\n"))
            .map_err(|e| format!("write `{}`: {e}", p.display()))?;
    }
    Ok(emit(r.is_ok(), &r.to_string(), &jl, jm, out, err))
}

fn run_check_scope(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut bp, mut mp, mut jm, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{SCOPE_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--budget" => bp = next_path(args, &mut i, "--budget")?,
            "--metadata" => mp = next_path(args, &mut i, "--metadata")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-scope`\n\n{SCOPE_USE}"
                ));
            }
        }
    }
    let (meta, budget) = load_with_meta(
        bp.as_deref(),
        mp.as_deref(),
        "registries/loc_budget.toml",
        load_budget,
    )?;
    let v = evaluate_scope(&budget, &load_workspace_scope_inputs(&meta)?);
    Ok(emit(
        v.is_ok(),
        &v.to_string(),
        &v.to_json_line(),
        jm,
        out,
        err,
    ))
}

fn run_check_contracts(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut mp, mut ws, mut base, mut jm, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CONTRACTS_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--metadata" => mp = next_path(args, &mut i, "--metadata")?,
            "--workspace-root" => ws = next_path(args, &mut i, "--workspace-root")?,
            "--contract-base" => {
                base = Some(next_arg(args, &mut i, "--contract-base")?.to_string());
            }
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-contracts`\n\n{CONTRACTS_USE}"
                ));
            }
        }
    }
    let meta = load_metadata(mp.as_deref())?;
    let root = ws.unwrap_or_else(|| {
        if meta.workspace_root.is_empty() {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        } else {
            PathBuf::from(&meta.workspace_root)
        }
    });
    let ld = load_workspace_contracts(&root, &meta, base.as_deref().unwrap_or("HEAD"))?;
    if base.is_some() && ld.base_label.is_none() {
        return Err(format!("--contract-base: {}", ld.notes.join("; ")));
    }
    let v = evaluate_contracts(&ld.snapshots, ld.base_label.as_deref(), ld.notes);
    Ok(emit(
        v.is_ok(),
        &v.to_string(),
        &v.to_json_line(),
        jm,
        out,
        err,
    ))
}

fn run_check_layers(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut sp, mut mp, mut no_scan, mut jm, mut i) = (None, None, false, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{LAYERS_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--no-source-scan" => {
                no_scan = true;
                i += 1;
            }
            "--schedule" => sp = next_path(args, &mut i, "--schedule")?,
            "--metadata" => mp = next_path(args, &mut i, "--metadata")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-layers`\n\n{LAYERS_USE}"
                ));
            }
        }
    }
    let (meta, sched) = load_with_meta(
        sp.as_deref(),
        mp.as_deref(),
        "registries/schedule.toml",
        load_schedule,
    )?;
    let hits = if no_scan {
        Vec::new()
    } else {
        scan_workspace_journey_refs(&meta)?
    };
    let v = evaluate_layers(&sched, &meta, &hits);
    Ok(emit(
        v.is_ok(),
        &v.to_string(),
        &v.to_json_line(),
        jm,
        out,
        err,
    ))
}

pub(crate) fn read_text(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("failed to read `{}`: {e}", p.display()))
}

pub(crate) fn opt_jstr(v: Option<&str>) -> String {
    v.map_or_else(|| "null".to_string(), crate::json::format_json_string)
}

fn load_metadata(p: Option<&Path>) -> Result<WorkspaceMetadata, String> {
    match p {
        Some(mp) => WorkspaceMetadata::parse_json(&read_text(mp)?).map_err(|e| e.to_string()),
        None => WorkspaceMetadata::load_live(None).map_err(|e| e.to_string()),
    }
}

fn ws_file(root: &str, rel: &str) -> PathBuf {
    if root.is_empty() {
        PathBuf::from(rel)
    } else {
        Path::new(root).join(rel)
    }
}

fn load_schedule(p: &Path) -> Result<Schedule, String> {
    Schedule::parse(&read_text(p)?).map_err(|e| format!("{}: {e}", p.display()))
}

fn load_budget(p: &Path) -> Result<LocBudget, String> {
    LocBudget::parse(&read_text(p)?).map_err(|e| format!("{}: {e}", p.display()))
}

fn load_metrics_override(
    p: &Path,
) -> Result<(BTreeMap<String, CrateObservedMetrics>, u64), String> {
    let val = parse_json(&read_text(p)?).map_err(|e| format!("{}: {e}", p.display()))?;
    let root = val
        .as_object()
        .ok_or_else(|| format!("{}: root must be object", p.display()))?;
    let fix_b = root
        .get("fixture_bytes")
        .and_then(JsonValue::as_u64)
        .unwrap_or(0);
    let crates = root
        .get("crates")
        .and_then(JsonValue::as_object)
        .ok_or_else(|| format!("{}: missing `crates`", p.display()))?;
    let mut metrics = BTreeMap::new();
    for (name, cv) in crates {
        let o = cv
            .as_object()
            .ok_or_else(|| format!("{}: crates.{name} not object", p.display()))?;
        let loc = o
            .get("loc")
            .and_then(JsonValue::as_u64)
            .ok_or_else(|| format!("crates.{name} missing `loc`"))?;
        metrics.insert(
            name.clone(),
            CrateObservedMetrics {
                non_test_loc: loc,
                build_time_ms: opt_json_u64(o, "build_time_ms", name)?,
                test_time_ms: opt_json_u64(o, "test_time_ms", name)?,
                churn_lines: opt_json_u64(o, "churn_lines", name)?,
            },
        );
    }
    Ok((metrics, fix_b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatcher_no_subcommand_prints_usage_and_exits_zero() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_cli(std::iter::empty::<&str>(), &mut out, &mut err), 0);
        let stdout = String::from_utf8(out).unwrap();
        for s in [
            "Usage: cargo xtask",
            "check-schedule",
            "loc",
            "check-scope",
            "check-contracts",
            "check-layers",
        ] {
            assert!(stdout.contains(s));
        }
        assert!(err.is_empty());
    }

    #[test]
    fn dispatcher_unknown_subcommand_prints_usage_and_exits_nonzero() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_ne!(run_cli(["no-such-command"], &mut out, &mut err), 0);
        let stderr = String::from_utf8(err).unwrap();
        assert!(stderr.contains("unknown xtask subcommand `no-such-command`"));
        assert!(stderr.contains("Usage: cargo xtask"));
        assert!(out.is_empty());
    }

    #[test]
    fn static_manifest_forbid_unsafe_and_alias_checks() {
        let parsed_manifest =
            crate::registry_toml::parse_toml(include_str!("../Cargo.toml")).unwrap();
        let deps = parsed_manifest
            .get("dependencies")
            .and_then(crate::registry_toml::TomlValue::as_table)
            .unwrap();
        assert!(deps.is_empty());
        assert!(include_str!("lib.rs").starts_with("#![forbid(unsafe_code)]"));
        assert!(include_str!("main.rs").starts_with("#![forbid(unsafe_code)]"));
        let parsed_cfg =
            crate::registry_toml::parse_toml(include_str!("../../.cargo/config.toml")).unwrap();
        assert_eq!(
            parsed_cfg
                .get("alias")
                .and_then(crate::registry_toml::TomlValue::as_table)
                .unwrap()
                .get("xtask")
                .and_then(crate::registry_toml::TomlValue::as_str),
            Some("run --package xtask --locked --")
        );
        assert_eq!(
            parsed_cfg
                .get("build")
                .and_then(crate::registry_toml::TomlValue::as_table)
                .unwrap()
                .get("jobs")
                .and_then(crate::registry_toml::TomlValue::as_i64),
            Some(8)
        );
        assert_eq!(
            parsed_cfg
                .get("env")
                .and_then(crate::registry_toml::TomlValue::as_table)
                .unwrap()
                .get("RAYON_NUM_THREADS")
                .and_then(crate::registry_toml::TomlValue::as_str),
            Some("8")
        );
    }
}
