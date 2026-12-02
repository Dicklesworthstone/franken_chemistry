//! `fchem-liveness`: run the liveness harness (G-VV-CGR-06) over the registered pairs and one or more captured
//! `cargo test` runs.
//!
//! ```text
//! fchem-liveness [--source-root <crates-dir>] [--log <file.jsonl>] [--lint] <capture>...
//! ```
//!
//! Each capture is the combined stdout and stderr of a `cargo test` run (libtest's default output). The source root
//! (default: this workspace's `crates/`) is scanned for every registered test function, so a deleted, renamed or
//! `#[ignore]`d arm is red even before a run. Prints one §56.0 JSON line per registered pair (BD-058.02 listing), per
//! arm (BD-058.04), per gate and per crate row, then a summary. Rows are the registering crates' batteries until
//! `fchem-claims.json` exists (BD-059).
//!
//! Exit: 0 every arm that can be live is live; 1 a gate is red; 3 nothing red but something did not run (PENDING);
//! 2 usage, input or configuration error.
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use fchem_vv::gauntlet::GateId;
use fchem_vv::gauntlet::lint::literal_bounds;
use fchem_vv::gauntlet::tolerances::{Semantics, ToleranceFile};
use fchem_vv::harness::libtest::Capture;
use fchem_vv::harness::log::{LogLine, b3, emit, json_str};
use fchem_vv::harness::{Evaluation, Observer, PairState, Row, RowState, evidence_label};
use fchem_vv::planted::{Registry, entries};

struct Args {
    source_root: PathBuf,
    log: Option<PathBuf>,
    lint: bool,
    captures: Vec<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        source_root: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/..")),
        log: None,
        lint: false,
        captures: Vec::new(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--source-root" => {
                args.source_root = it.next().ok_or("--source-root needs a path")?.into()
            }
            "--log" => args.log = Some(it.next().ok_or("--log needs a path")?.into()),
            "--lint" => args.lint = true,
            "-h" | "--help" => return Err(String::new()),
            s if s.starts_with('-') => return Err(format!("unknown flag {s}")),
            s => args.captures.push(s.into()),
        }
    }
    Ok(args)
}

fn state_label(s: &PairState) -> String {
    match s {
        PairState::Live => "live".into(),
        PairState::Red(r) => format!(
            "red({})",
            r.iter().map(|x| x.slug()).collect::<Vec<_>>().join(",")
        ),
        PairState::Pending => "pending".into(),
        PairState::NotLive => "not-live".into(),
    }
}

fn run() -> Result<ExitCode, String> {
    let args = parse_args().map_err(|e| {
        if e.is_empty() {
            "usage: fchem-liveness [--source-root <crates-dir>] [--log <file.jsonl>] [--lint] <capture>...".to_owned()
        } else {
            e
        }
    })?;
    let started = Instant::now();
    let tol = ToleranceFile::committed().map_err(|e| format!("fchem-gate-tolerances.toml: {e}"))?;
    let registry =
        Registry::new(entries::registered_pairs(), &tol).map_err(|e| format!("registry: {e}"))?;
    let mut capture_text = String::new();
    let mut capture: Option<Capture> = None;
    for c in &args.captures {
        let text = std::fs::read_to_string(c).map_err(|e| format!("read {}: {e}", c.display()))?;
        let part = Capture::parse(&text);
        if part.is_unpaired() {
            eprintln!(
                "fchem-liveness: {}: headers and `running` sections do not pair; it covers nothing",
                c.display()
            );
        }
        match capture.as_mut() {
            Some(all) => all.merge(part),
            None => capture = Some(part),
        }
        capture_text.push_str(&text);
        capture_text.push('\n');
    }
    let capture_digest = b3(capture_text.as_bytes());
    let observer = Observer {
        source_root: Some(args.source_root.clone()),
        capture,
        ..Observer::default()
    };
    let eval = Evaluation::run(&registry, &observer);
    let mut lines = Vec::new();
    let digest = registry.content_digest();
    let render = |l: LogLine| l.render().map_err(|e| format!("log line: {e}"));

    for row in registry.listing() {
        let p = row.pair;
        lines.push(render(
            LogLine::check("BD-058.02", "registry/list", started)
                .outcome(if row.live_candidate {
                    "PASS"
                } else {
                    "PENDING"
                })
                .input("pair", b3(p.canonical().as_bytes()))
                .extra("gate", json_str(p.gate.as_str()))
                .extra("arm", json_str(p.arm))
                .extra("kind", json_str(row.kind.name()))
                .extra("planted", json_str(&p.planted.label()))
                .extra(
                    "planted_test",
                    p.planted
                        .test()
                        .map_or("null".into(), |t| json_str(&t.to_string())),
                )
                .extra("honest_test", json_str(&p.honest.to_string()))
                .extra("tol", json_str(&p.tol.to_string()))
                .extra("combined", row.combined.to_string()),
        )?);
    }
    lines.push(render(
        LogLine::check("BD-058.02", "registry/digest", started)
            .input("registry", format!("b3:{digest}"))
            .extra("pairs", registry.pairs().len().to_string()),
    )?);

    for a in &eval.arms {
        let stage = format!("liveness/{}/{}", a.pair.gate, a.pair.arm);
        let reasons = match &a.state {
            PairState::Red(r) => r
                .iter()
                .map(|x| json_str(x.slug()))
                .collect::<Vec<_>>()
                .join(","),
            _ => String::new(),
        };
        lines.push(render(
            LogLine::check("BD-058.04", stage, started)
                .outcome(a.state.outcome())
                .input("pair", b3(a.pair.canonical().as_bytes()))
                .input("capture", capture_digest.clone())
                .extra("planted_evidence", json_str(&evidence_label(&a.planted)))
                .extra("honest_evidence", json_str(&evidence_label(&a.honest)))
                .extra("state", json_str(&state_label(&a.state)))
                .extra("red_reasons", format!("[{reasons}]")),
        )?);
    }
    let gates = eval.gate_states();
    for (g, s) in &gates {
        lines.push(render(
            LogLine::check("BD-058.04", format!("liveness/gate/{g}"), started)
                .outcome(s.outcome())
                .input("registry", format!("b3:{digest}"))
                .input("capture", capture_digest.clone())
                .extra("state", json_str(&state_label(s))),
        )?);
    }
    let mut batteries: BTreeMap<&str, BTreeSet<GateId>> = BTreeMap::new();
    for p in registry.pairs() {
        batteries.entry(p.honest.krate).or_default().insert(p.gate);
    }
    for (krate, battery) in batteries {
        let row = Row {
            id: krate.to_owned(),
            battery,
        };
        let state = eval.row_state(&row);
        let (outcome, detail) = match &state {
            RowState::Gated => ("PASS", "gated".to_owned()),
            RowState::Ungated(v) => (
                "FAIL",
                format!(
                    "ungated: {}",
                    v.iter()
                        .map(|(g, s)| format!("{g} {}", state_label(s)))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            ),
        };
        lines.push(render(
            LogLine::check("BD-058.04", format!("liveness/row/{krate}"), started)
                .outcome(outcome)
                .input("registry", format!("b3:{digest}"))
                .input("capture", capture_digest.clone())
                .extra("row_state", json_str(&detail)),
        )?);
    }

    let mut lint_findings = 0usize;
    if args.lint {
        let mut files: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
        for p in registry.pairs() {
            let bound = match tol.get(&p.tol).map(|e| &e.semantics) {
                Some(Semantics::Numerical { bound, .. }) => *bound,
                _ => 0.0,
            };
            for t in p.planted.test().into_iter().chain([p.honest]) {
                files
                    .entry((t.krate.to_owned(), t.file.to_owned()))
                    .or_default()
                    .push(bound);
            }
        }
        for ((krate, file), bounds) in files {
            let path = fchem_vv::gauntlet::crate_dir(&krate, &args.source_root).join(&file);
            let Ok(src) = std::fs::read_to_string(&path) else {
                continue;
            };
            for f in literal_bounds(&src, &bounds) {
                lint_findings += 1;
                eprintln!(
                    "lint {}: {krate}/{file}:{}:{} `{}`",
                    f.rule.slug(),
                    f.line,
                    f.column,
                    f.literal
                );
            }
        }
    }

    let log_dir = args
        .log
        .as_ref()
        .and_then(|p| p.parent())
        .map(std::path::Path::to_path_buf);
    let log_file = args.log.as_ref().and_then(|p| p.file_name()).map_or_else(
        || "fchem-liveness.jsonl".to_owned(),
        |f| f.to_string_lossy().into_owned(),
    );
    emit(
        log_dir.as_deref().filter(|_| args.log.is_some()),
        &log_file,
        &lines,
    )
    .map_err(|e| format!("write log: {e}"))?;

    let red: Vec<_> = gates
        .iter()
        .filter(|(_, s)| matches!(s, PairState::Red(_)))
        .collect();
    let pending = gates.values().filter(|s| **s == PairState::Pending).count();
    let live = gates.values().filter(|s| s.is_live()).count();
    eprintln!(
        "fchem-liveness: {} pairs over {} gates; live {live}, red {}, pending {pending}; registry b3:{digest}; capture {}",
        registry.pairs().len(),
        gates.len(),
        red.len(),
        capture_digest
    );
    for (g, s) in &red {
        eprintln!("RED {g}: {}", state_label(s));
    }
    for a in eval
        .arms
        .iter()
        .filter(|a| matches!(a.state, PairState::Red(_)))
    {
        eprintln!(
            "  arm {}/{}: planted {} honest {} -> {}",
            a.pair.gate,
            a.pair.arm,
            evidence_label(&a.planted),
            evidence_label(&a.honest),
            state_label(&a.state)
        );
    }
    if args.lint {
        eprintln!("lint findings: {lint_findings}");
    }
    Ok(if !red.is_empty() {
        ExitCode::from(1)
    } else if pending > 0 {
        ExitCode::from(3)
    } else {
        ExitCode::SUCCESS
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("fchem-liveness: {e}");
            ExitCode::from(2)
        }
    }
}
