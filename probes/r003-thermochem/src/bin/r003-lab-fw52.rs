#![forbid(unsafe_code)]
//! `r003-lab` (`FW-52.10`) — Standalone off-graph emergent thermochemistry, stiff gas kinetics,
//! real-gas VLE/LLE phase equilibria, and condensed-phase ODE JSON-lines/table CLI workbench.
//!
//! Speaks the frozen `FW-51.01` `fchem.cli-envelope.v1` schema (`docs/delivery/FW-51/`), with
//! deterministic exit codes `0` (ok / help / schema), `1` (usage / IO error), `2` (typed
//! `FCHEM-*` refusal JSON on stdout), and `3` (RULE 1.1 resource-envelope cap exceeded).
//!
//! Epistemic & provenance invariants:
//! - Every numeric output carries `provenance: "off-graph-probe:r003-thermochem"`,
//!   `claim_class: "Estimated"`, `admitted: false`, `grants: []`, `writes_to_chemdb: false`.
//! - Never writes to `data/chemdb/` (`NL-01` / `NL-05`).
//! - Never touches `probes/r003-thermochem/src/lib.rs` (kept empty by probe convention).
//! - Invoked strictly from `CWD = probes/r003-thermochem/` during Cargo builds so
//!   `.cargo/config.toml` sets `FRANKENSIM_DEPGRAPH_SALT`.

#[path = "../../examples/support/custom_mech.rs"]
mod custom_mech;
#[path = "../../examples/support/mini_json.rs"]
mod mini_json;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::fs;
use std::io::{IsTerminal, Read as _};
use std::path::Path;
use std::process;
use std::time::{Duration, Instant};

const MAX_INPUT_FILE_BYTES: u64 = 16 * 1024 * 1024;

thread_local! {
    static RUN_DEADLINE: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

struct DeadlineGuard(Option<Instant>);

impl DeadlineGuard {
    fn install(deadline: Instant) -> Self {
        let prev = RUN_DEADLINE.with(|c| c.replace(Some(deadline)));
        Self(prev)
    }
}

impl Drop for DeadlineGuard {
    fn drop(&mut self) {
        RUN_DEADLINE.with(|c| c.set(self.0));
    }
}

#[inline]
fn deadline_exceeded() -> bool {
    RUN_DEADLINE.with(|c| c.get().is_some_and(|d| Instant::now() >= d))
}

#[inline]
fn canon_bits(x: f64) -> u64 {
    if x == 0.0 { 0.0_f64.to_bits() } else { x.to_bits() }
}

fn read_bounded_utf8(path: &str, kind: &str) -> Result<String, RefusalError> {
    let f = fs::File::open(path).map_err(|e| {
        RefusalError::usage(
            format!("failed to read {kind} file '{path}': {e}"),
            format!("Check that the {kind} path exists and is readable UTF-8."),
        )
    })?;
    let mut buf = Vec::new();
    f.take(MAX_INPUT_FILE_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| {
            RefusalError::usage(
                format!("failed reading {kind} file '{path}': {e}"),
                "Provide a readable regular UTF-8 file.",
            )
        })?;
    if (buf.len() as u64) > MAX_INPUT_FILE_BYTES {
        return Err(RefusalError::budget(
            "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
            format!("{kind} file '{path}' exceeds {MAX_INPUT_FILE_BYTES}-byte input cap (RULE 1.1)"),
            "Keep JSON spec and custom mechanism files <= 16 MiB.",
        ));
    }
    String::from_utf8(buf).map_err(|e| {
        RefusalError::usage(
            format!("{kind} file '{path}' is not valid UTF-8: {e}"),
            "Save input file as valid UTF-8.",
        )
    })
}

fn guard_no_chemdb_output(path: &str, flag: &str) -> Result<(), RefusalError> {
    let norm = path.replace('\\', "/");
    let p = Path::new(&norm);
    let comps: Vec<String> = p
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    let targets_chemdb = comps
        .windows(2)
        .any(|w| w[0] == "data" && w[1] == "chemdb")
        || norm.to_ascii_lowercase().contains("/data/chemdb");
    if targets_chemdb {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("{flag} path '{path}' targets protected measured corpus data/chemdb/ (NL-01/NL-05)"),
            "Write probe outputs outside data/chemdb/ (probes only emit Estimated receipts).",
            None,
        ));
    }
    Ok(())
}

fn write_atomic_checked(path: &str, bytes: &[u8], flag: &str) -> Result<(), RefusalError> {
    guard_no_chemdb_output(path, flag)?;
    let target = Path::new(path);
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let fname = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("receipt");
    let tmp = parent.join(format!(".{fname}.tmp.{}", process::id()));
    fs::write(&tmp, bytes).map_err(|e| {
        RefusalError::usage(
            format!("failed to write {flag} '{path}': {e}"),
            "Ensure parent directory exists and is writable.",
        )
    })?;
    fs::rename(&tmp, target).map_err(|e| {
        RefusalError::usage(
            format!("failed to finalize atomic write for {flag} '{path}': {e}"),
            "Ensure destination path is writable and not a directory.",
        )
    })
}

use custom_mech::load_custom_mechanism_json;
use fs_gas::chemistry::isobaric::{
    IsobaricKineticsMethod, IsobaricKineticsSolve, IsobaricReactor,
};
use fs_gas::chemistry::{
    HeatBath, IsochoricKineticsMethod, IsochoricKineticsSolve, IsochoricReactor,
    ThermalConductance,
};
use fs_qty::chemistry::SpeciesId;
use fs_qty::{Amount, MolarMass, Pressure, Temperature, Time, Volume};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::eos::peng_robinson::flash::{
    PengRobinsonFlashErrorV1, PengRobinsonFlashOptionsV1,
};
use fs_thermochem::eos::peng_robinson::phase_screen::PengRobinsonPhaseScreenOptionsV1;
use fs_thermochem::eos::peng_robinson::stability::PengRobinsonStabilityOptionsV1;
use fs_thermochem::eos::peng_robinson::{PengRobinsonComponentV1, PengRobinsonMixtureV1};
use fs_thermochem::equilibrium::composition::volume::{
    EquilibriumInternalEnergySolveV1, EquilibriumVolumeEntropySolveV1, EquilibriumVolumeSolveV1,
};
use fs_thermochem::equilibrium::composition::{
    EquilibriumEnthalpySolveV1, EquilibriumSolveV1, IdealGasEquilibriumSolutionV1,
    IdealGasEquilibriumV1,
};
use fs_thermochem::kinetics::gri30::{
    Gri30Calorics, MAXIMUM_TEMPERATURE_K as GRI_T_MAX, MINIMUM_TEMPERATURE_K as GRI_T_MIN,
    cantera_gri30,
};
use fs_thermochem::kinetics::hydrogen::{
    HydrogenCalorics, MAXIMUM_TEMPERATURE_K as H2_T_MAX, MINIMUM_TEMPERATURE_K as H2_T_MIN,
    cantera_h2o2,
};
use fs_thermochem::kinetics::{
    ArrheniusRateV1, ElementaryReactionV1, ForwardRateV1, IdealGasKineticsV1, KineticWorkspaceV1,
    PressureDependenceV1, ReactionProgressRateQuantityV1,
};
use fs_thermochem::solution::nrtl::NrtlModelV1;
use fs_thermochem::solution::uniquac::{UniquacComponentV1, UniquacModelV1};
use fs_thermochem::solution::ExcessGibbsModelV1;
use fsci_integrate::{
    BdfSolver, BdfSolverConfig, OdeSolverState, RadauSolver, RadauSolverConfig, ToleranceValue,
};
use fsci_runtime::RuntimeMode;
use mini_json::{JsonValue, json_escape, json_f64, parse_json};

const SCHEMA_ID: &str = "fchem.cli-envelope.v1";
const PROVENANCE: &str = "off-graph-probe:r003-thermochem";
const FCHEM_VERSION: &str = env!("CARGO_PKG_VERSION");
/// The source revision `build.rs` recorded: `FCHEM_GIT_REV` when set, else `git rev-parse HEAD` with `-dirty` for
/// local changes to the probe's inputs, else `unavailable`. It is never a fixed string, so an envelope cannot claim
/// a revision it was not built from.
const GIT_REV: &str = env!("FCHEM_BUILD_GIT_REV");
const TOOLCHAIN_ID: &str = "nightly-2026-08-31";
const MAX_RULE11_WALL_S: u64 = 3600;
const MAX_RULE11_RSS_MIB: u64 = 16_384;
const MAX_RULE11_CORES: u64 = 8;
const P_ATM_PA: f64 = 101_325.0;
const P_BAR_PA: f64 = 100_000.0;
const MMHG_TO_PA: f64 = 101_325.0 / 760.0;
const PKW_298K: f64 = 13.997;
const MAX_IDEAL_IONIC_STRENGTH_M: f64 = 0.05;
const IGNITION_DT_K: f64 = 200.0;

const CANTERA_ATTRIBUTION: &str = "Cantera 3.2.0 h2o2 (ohmech, blob 65e6321a) & GRI-Mech 3.0 \
    (1999-07-30, blob 9a62004e), BSD-3-Clause, commit 4a8358eb80cfeb50474386b5f9ec0b3a83519889.";
const GRI30_IRREV_DISCLOSURE: &str = "GRI-Mech 3.0 retains 16 originally irreversible channels; \
    universal detailed balance does not hold.";

const EXIT_OK: i32 = 0;
const EXIT_USAGE_IO: i32 = 1;
const EXIT_REFUSAL: i32 = 2;
const EXIT_BUDGET: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputFormat {
    Json,
    Table,
}

#[derive(Clone, Debug)]
struct GlobalOpts {
    format: Option<OutputFormat>,
    help: bool,
    help_json: bool,
    schema: bool,
    seed: u64,
    budget_wall_s: u64,
    budget_cores: u64,
    budget_rss_mib: u64,
    out_receipt: Option<String>,
    quiet: bool,
    service_life_requested: bool,
}

impl Default for GlobalOpts {
    fn default() -> Self {
        Self {
            format: None,
            help: false,
            help_json: false,
            schema: false,
            seed: 0,
            budget_wall_s: 600,
            budget_cores: 1,
            budget_rss_mib: 8192,
            out_receipt: None,
            quiet: false,
            service_life_requested: false,
        }
    }
}

#[derive(Clone, Debug)]
struct FiveExplicits {
    population: String,
    protocol: String,
    regime: String,
    uncertainty: String,
    stopping_policy: String,
}

#[derive(Clone, Debug)]
struct ResidualEntry {
    name: String,
    value: f64,
    unit: &'static str,
    tolerance: Option<f64>,
}

#[derive(Clone, Debug)]
struct RefusalError {
    exit_code: i32,
    code: &'static str,
    what: String,
    fix: String,
    deciding_experiment: Option<String>,
    protocol_ids: Vec<&'static str>,
}

impl RefusalError {
    fn refusal(
        code: &'static str,
        what: impl Into<String>,
        fix: impl Into<String>,
        deciding_experiment: Option<&str>,
    ) -> Self {
        Self {
            exit_code: EXIT_REFUSAL,
            code,
            what: what.into(),
            fix: fix.into(),
            deciding_experiment: deciding_experiment.map(ToOwned::to_owned),
            protocol_ids: Vec::new(),
        }
    }

    fn usage(what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            exit_code: EXIT_USAGE_IO,
            code: "FCHEM-IO-SCHEMA-INVALID",
            what: what.into(),
            fix: fix.into(),
            deciding_experiment: None,
            protocol_ids: Vec::new(),
        }
    }

    fn budget(code: &'static str, what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            exit_code: EXIT_BUDGET,
            code,
            what: what.into(),
            fix: fix.into(),
            deciding_experiment: None,
            protocol_ids: Vec::new(),
        }
    }
}

/// Verified against `plan/rendered/sec29_6_refusal_catalogue.md`.
fn is_registered_sec29_6(code: &str) -> bool {
    matches!(
        code,
        "FCHEM-CLM-OUT-OF-REGIME"
            | "FCHEM-CLM-RAW-COLOR"
            | "FCHEM-CLM-UNIT-SENSITIVITY"
            | "FCHEM-DUR-SERVICE-LIFE"
            | "FCHEM-GYM-EXCEEDS-MACHINE-LAW"
            | "FCHEM-GYM-EXPLICIT-MISSING"
            | "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL"
            | "FCHEM-ID-COMPOSITION-UNCLOSED"
            | "FCHEM-ID-UNKNOWN-ELEMENT"
            | "FCHEM-WK-BUDGET"
    )
}

#[derive(Clone, Debug)]
struct VerbOutput {
    command: Vec<String>,
    canonical_inputs: String,
    five_explicits: FiveExplicits,
    residuals: Vec<ResidualEntry>,
    payload_json: String,
    table_rows: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
struct CliResult {
    exit_code: i32,
    stdout: String,
}

fn b3_digest(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

fn fnum(v: f64) -> String {
    if v.is_finite() {
        json_f64(v)
    } else {
        "null".to_owned()
    }
}

fn validate_finite_residuals(residuals: &[ResidualEntry]) -> Result<(), RefusalError> {
    for r in residuals {
        if !r.value.is_finite() {
            return Err(RefusalError::refusal(
                "FCHEM-NUM-CONVERGENCE",
                format!("non-finite conservation residual '{}' = {}", r.name, r.value),
                "Verify inputs lie inside physical regime and tighten solver tolerances.",
                None,
            ));
        }
    }
    Ok(())
}

fn peak_rss_mib() -> f64 {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if let Some(kb_str) = parts.first()
                    && let Ok(kb) = kb_str.parse::<f64>()
                {
                    return (kb / 1024.0).max(0.0);
                }
            }
        }
    }
    0.0
}

#[allow(clippy::too_many_arguments)]
fn format_envelope_json(
    argv: &[String],
    opts: &GlobalOpts,
    command: &[String],
    inputs_b3: &str,
    wall_ms: u128,
    five: &FiveExplicits,
    residuals: Option<&[ResidualEntry]>,
    payload_json: Option<&str>,
    refusal: Option<&RefusalError>,
) -> String {
    let claim_class = if refusal.is_some() {
        "Refused"
    } else {
        "Estimated"
    };
    let short_hex = inputs_b3
        .strip_prefix("b3:")
        .map(|s| &s[..12.min(s.len())])
        .unwrap_or("000000000000");
    let run_id = format!("r003-lab-{}-{short_hex}", command.join("-"));
    let lim_wall = opts.budget_wall_s.clamp(1, MAX_RULE11_WALL_S);
    let lim_rss = opts.budget_rss_mib.clamp(1, MAX_RULE11_RSS_MIB);
    let lim_cores = opts.budget_cores.clamp(1, MAX_RULE11_CORES);
    let cores_used = 1u64; // r003-lab executes deterministically on 1 CPU core.

    let mut out = String::with_capacity(1024);
    out.push('{');
    out.push_str("\"admitted\":false");
    let _ = write!(
        out,
        ",\"budget_used\":{{\"cores\":{cores_used},\"limit_cores\":{lim_cores},\"limit_rss_mib\":{lim_rss},\"limit_wall_s\":{lim_wall},\"peak_rss_mib\":{},\"wall_ms\":{wall_ms}}}",
        fnum(peak_rss_mib())
    );
    let _ = write!(out, ",\"claim_class\":{}", json_escape(claim_class));
    out.push_str(",\"command\":[");
    for (i, c) in command.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_escape(c));
    }
    out.push(']');
    out.push_str(",\"conservation_residuals\":");
    match residuals {
        None => out.push_str("null"),
        Some(items) => {
            out.push('{');
            let mut sorted = items.to_vec();
            sorted.sort_by(|a, b| a.name.cmp(&b.name));
            for (i, r) in sorted.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(
                    out,
                    "{}:{{\"tolerance\":{},\"unit\":{},\"value\":{}}}",
                    json_escape(&r.name),
                    match r.tolerance {
                        Some(t) if t.is_finite() => fnum(t),
                        _ => "null".to_owned(),
                    },
                    json_escape(r.unit),
                    fnum(r.value)
                );
            }
            out.push('}');
        }
    }
    let _ = write!(out, ",\"fchem_version\":{}", json_escape(FCHEM_VERSION));
    let _ = write!(
        out,
        ",\"five_explicits\":{{\"population\":{},\"protocol\":{},\"regime\":{},\"stopping_policy\":{},\"uncertainty\":{}}}",
        json_escape(&five.population),
        json_escape(&five.protocol),
        json_escape(&five.regime),
        json_escape(&five.stopping_policy),
        json_escape(&five.uncertainty)
    );
    let _ = write!(out, ",\"git_rev\":{}", json_escape(GIT_REV));
    out.push_str(",\"grants\":[]");
    let _ = write!(out, ",\"inputs_blake3\":{}", json_escape(inputs_b3));
    out.push_str(",\"payload\":");
    match payload_json {
        Some(p) => out.push_str(p),
        None => out.push_str("null"),
    }
    let _ = write!(out, ",\"provenance\":{}", json_escape(PROVENANCE));
    out.push_str(",\"refusal\":");
    match refusal {
        None => out.push_str("null"),
        Some(rf) => {
            let proposed = !is_registered_sec29_6(rf.code);
            let _ = write!(
                out,
                "{{\"code\":{},\"deciding_experiment\":{},\"fix\":{},\"proposed\":{proposed}",
                json_escape(rf.code),
                match &rf.deciding_experiment {
                    Some(d) => json_escape(d),
                    None => "null".to_owned(),
                },
                json_escape(&rf.fix),
            );
            if !rf.protocol_ids.is_empty() {
                out.push_str(",\"protocol_ids\":[");
                for (i, pid) in rf.protocol_ids.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&json_escape(pid));
                }
                out.push(']');
            }
            let _ = write!(out, ",\"what\":{}}}", json_escape(&rf.what));
        }
    }
    out.push_str(",\"replay_handle\":{\"argv\":[");
    let safe_argv: Vec<String> = if argv.is_empty() {
        vec!["r003-lab".to_owned()]
    } else {
        argv.to_vec()
    };
    for (i, a) in safe_argv.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_escape(a));
    }
    let _ = write!(
        out,
        "],\"frankensim_rev\":null,\"inputs_blake3\":{},\"seed\":{},\"toolchain\":{}}}",
        json_escape(inputs_b3),
        opts.seed,
        json_escape(TOOLCHAIN_ID)
    );
    let _ = write!(out, ",\"run_id\":{}", json_escape(&run_id));
    let _ = write!(out, ",\"schema\":{}", json_escape(SCHEMA_ID));
    out.push_str(",\"writes_to_chemdb\":false}");
    out
}

fn format_table(
    command: &[String],
    claim_class: &str,
    inputs_b3: &str,
    rows: &[(String, String)],
    residuals: &[ResidualEntry],
    refusal: Option<&RefusalError>,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "=== r003-lab {} ===", command.join(" "));
    let _ = writeln!(
        out,
        "Claim Passport: {claim_class} | admitted=false | grants=[] | writes_to_chemdb=false | provenance={PROVENANCE}"
    );
    let _ = writeln!(out, "Inputs BLAKE3 : {inputs_b3}");
    if let Some(rf) = refusal {
        let _ = writeln!(out, "REFUSED [{}] (exit {})", rf.code, rf.exit_code);
        let _ = writeln!(out, "  What: {}", rf.what);
        let _ = writeln!(out, "  Fix : {}", rf.fix);
        if let Some(dec) = &rf.deciding_experiment {
            let _ = writeln!(out, "  Exp : {dec}");
        }
        return out;
    }
    let w = rows
        .iter()
        .map(|(k, _)| k.len())
        .max()
        .unwrap_or(12)
        .max(12);
    for (k, v) in rows {
        let _ = writeln!(out, "  {k:<w$} : {v}");
    }
    if !residuals.is_empty() {
        out.push_str("Conservation Residuals:\n");
        let rw = residuals
            .iter()
            .map(|r| r.name.len())
            .max()
            .unwrap_or(12)
            .max(12);
        for r in residuals {
            let _ = writeln!(out, "  {:<rw$} : {:.6e} {}", r.name, r.value, r.unit);
        }
    }
    out
}

fn help_text() -> String {
    "\
r003-lab (FW-52.10) — Standalone off-graph emergent thermochemistry & kinetics CLI
Provenance: off-graph-probe:r003-thermochem (all computed outputs strictly Estimated)

USAGE:
  r003-lab [GLOBAL FLAGS] <SUBCOMMAND> [SUBCOMMAND FLAGS]

SUBCOMMANDS:
  equilibrate  Arbitrary-mixture Gibbs minimization (--mix --mode hp|tp|uv|sv --t-k --p-pa)
  reactor      Stiff 0-D gas kinetics (--mech ohmech|gri30|<path.json> --mix --mode uv|hp
               --t-k --p-pa --t-end-s [--steps N] [--rop] [--flux-element EL] [--flux-svg PATH]
               [--sensitivity] [--sens-eps E] [--sens-top N])
  peninsula    H2/O2 explosion peninsula grid (--t-min --t-max --p-min --p-max
               [--nt N] [--np N] [--bath ar|n2|h2o] [--wall-gamma G] [--svg PATH])
  flash        Real-gas Peng-Robinson PT flash (--spec PATH | --mix --t-k --p-pa)
  mix          NRTL / UNIQUAC local stability and azeotrope scan
               (--spec PATH | --model --system --t-k --x1 --p-pa)
  cure         Kamal-Sourour + DiBenedetto thermoset cure ODE (--spec PATH | --thickness-mm)
  bz           Field-Noyes stiff Oregonator BZ oscillator (--f F [--t-end T] [--solver bdf|radau])
  titrate      Multiprotic aqueous pH titration (--spec PATH | --acid --c-acid-m [--equiv E])

GLOBAL FLAGS:
  --format json|table     Output format (default: json if non-TTY, table if TTY)
  --help, -h              Print this help and exit 0
  --help-json             Emit structured JSON command discovery schema and exit 0
  --schema                Print fchem.cli-envelope.v1 JSON Schema summary and exit 0
  --seed <u64>            Deterministic replay seed recorded in replay_handle (default: 0)
  --budget-wall-s <u64>   Wall-time budget in seconds (<= 3600 per RULE 1.1)
  --budget-rss-mib <u64>  Memory ceiling in MiB (<= 16384 per RULE 1.1)
  --budget-cores <u64>    Core count ceiling (<= 8 per RULE 1.1)
  --out-receipt <path>    Also write canonical single-line JSON envelope to <path>
  --quiet                 Suppress stderr diagnostics

EXIT CODES:
  0  Success / --help / --help-json / --schema
  1  CLI usage / unreadable path / I/O error
  2  Typed refusal (FCHEM-* envelope on stdout)
  3  Resource envelope exceeded (RULE 1.1)
"
    .to_owned()
}

fn help_json() -> String {
    format!(
        "{{\"schema\":\"fchem.cli-help.v1\",\"binary\":\"r003-lab\",\"version\":{},\
\"envelope_schema\":\"fchem.cli-envelope.v1\",\
\"provenance\":\"off-graph-probe:r003-thermochem\",\
\"default_claim_class\":\"Estimated\",\"writes_to_chemdb\":false,\
\"exit_codes\":{{\"0\":\"ok_or_help\",\"1\":\"usage_or_io_error\",\"2\":\"typed_refusal\",\"3\":\"budget_exceeded\"}},\
\"global_flags\":[\"--format\",\"--help\",\"--help-json\",\"--schema\",\"--seed\",\"--budget-wall-s\",\"--budget-rss-mib\",\"--budget-cores\",\"--out-receipt\",\"--quiet\"],\
\"subcommands\":[\
{{\"name\":\"equilibrate\",\"flags\":[\"--mix\",\"--mode\",\"--t-k\",\"--p-pa\",\"--v-m3\",\"--mech\"]}},\
{{\"name\":\"reactor\",\"flags\":[\"--mech\",\"--mix\",\"--mode\",\"--t-k\",\"--p-pa\",\"--t-end-s\",\"--v-m3\",\"--steps\",\"--rop\",\"--flux-element\",\"--flux-svg\",\"--sensitivity\",\"--sens-eps\",\"--sens-top\",\"--as-confidence-interval\"]}},\
{{\"name\":\"peninsula\",\"flags\":[\"--t-min\",\"--t-max\",\"--p-min\",\"--p-max\",\"--nt\",\"--np\",\"--bath\",\"--bath-ratio\",\"--wall-gamma\",\"--t-max-s\",\"--svg\"]}},\
{{\"name\":\"flash\",\"flags\":[\"--spec\",\"--mix\",\"--t-k\",\"--p-pa\",\"--eos\"]}},\
{{\"name\":\"mix\",\"flags\":[\"--spec\",\"--model\",\"--system\",\"--t-k\",\"--x1\",\"--p-pa\"]}},\
{{\"name\":\"cure\",\"flags\":[\"--spec\",\"--thickness-mm\",\"--t0-k\",\"--t-end-s\",\"--alpha0\",\"--solver\"]}},\
{{\"name\":\"bz\",\"flags\":[\"--f\",\"--eps\",\"--eps-p\",\"--q\",\"--t-end\",\"--solver\"]}},\
{{\"name\":\"titrate\",\"flags\":[\"--spec\",\"--acid\",\"--c-acid-m\",\"--c-base-m\",\"--equiv\",\"--curve\"]}}\
],\"rule_1_1\":{{\"max_wall_s\":3600,\"max_rss_mib\":16384,\"max_cores\":8}}}}",
        json_escape(FCHEM_VERSION)
    )
}

fn envelope_schema_json() -> String {
    concat!(
        "{\"$schema\":\"https://json-schema.org/draft/2020-12/schema\",",
        "\"title\":\"FrankenChemistry Unified CLI Envelope v1\",",
        "\"type\":\"object\",\"additionalProperties\":false,",
        "\"required\":[\"schema\",\"provenance\",\"fchem_version\",\"git_rev\",\"command\",\"run_id\",",
        "\"inputs_blake3\",\"replay_handle\",\"claim_class\",\"admitted\",\"grants\",\"writes_to_chemdb\",",
        "\"five_explicits\",\"conservation_residuals\",\"budget_used\",\"payload\",\"refusal\"],",
        "\"properties\":{",
        "\"schema\":{\"const\":\"fchem.cli-envelope.v1\"},",
        "\"provenance\":{\"type\":\"string\",\"minLength\":1},",
        "\"fchem_version\":{\"type\":\"string\",\"minLength\":1},",
        "\"git_rev\":{\"type\":\"string\",\"minLength\":1},",
        "\"command\":{\"type\":\"array\",\"minItems\":1,\"items\":{\"type\":\"string\",\"minLength\":1}},",
        "\"run_id\":{\"type\":\"string\",\"minLength\":1},",
        "\"inputs_blake3\":{\"type\":\"string\",\"pattern\":\"^b3:[0-9a-f]{64}$\"},",
        "\"replay_handle\":{\"type\":\"object\"},",
        "\"claim_class\":{\"enum\":[\"Verified\",\"Estimated\",\"Validated\",\"Refused\"]},",
        "\"admitted\":{\"type\":\"boolean\"},",
        "\"grants\":{\"type\":\"array\",\"items\":{\"type\":\"string\"}},",
        "\"writes_to_chemdb\":{\"const\":false},",
        "\"five_explicits\":{\"type\":\"object\",\"required\":[\"population\",\"protocol\",\"regime\",\"stopping_policy\",\"uncertainty\"]},",
        "\"conservation_residuals\":{\"type\":[\"object\",\"null\"]},",
        "\"budget_used\":{\"type\":\"object\",\"required\":[\"cores\",\"limit_cores\",\"limit_rss_mib\",\"limit_wall_s\",\"peak_rss_mib\",\"wall_ms\"]},",
        "\"payload\":{\"type\":[\"object\",\"null\"]},",
        "\"refusal\":{\"type\":[\"object\",\"null\"]}",
        "},\"$comment\":\"canonical_source: docs/delivery/FW-51/fchem_envelope_v1.schema.json\"}"
    )
    .to_owned()
}

// ---------------------------------------------------------------------------
// Generic flag & canonical mixture parsing
// ---------------------------------------------------------------------------

fn parse_global_and_split(raw_args: &[String]) -> Result<(GlobalOpts, Vec<String>), RefusalError> {
    let mut opts = GlobalOpts::default();
    let mut rest = Vec::new();
    let mut saw_json_flag = false;
    let mut i = 0usize;
    while i < raw_args.len() {
        let a = raw_args[i].as_str();
        match a {
            "--help" | "-h" => {
                opts.help = true;
                i += 1;
            }
            "--help-json" => {
                opts.help_json = true;
                i += 1;
            }
            "--json" => {
                saw_json_flag = true;
                opts.format = Some(OutputFormat::Json);
                i += 1;
            }
            "--schema" => {
                opts.schema = true;
                i += 1;
            }
            "--quiet" | "-q" => {
                opts.quiet = true;
                i += 1;
            }
            "--format" => {
                let v = raw_args.get(i + 1).ok_or_else(|| {
                    RefusalError::usage("missing value for --format", "Pass --format json or --format table.")
                })?;
                opts.format = Some(match v.as_str() {
                    "json" => OutputFormat::Json,
                    "table" => OutputFormat::Table,
                    other => {
                        return Err(RefusalError::usage(
                            format!("unsupported --format '{other}'"),
                            "Use --format json or --format table.",
                        ));
                    }
                });
                i += 2;
            }
            "--seed" => {
                let v = raw_args.get(i + 1).ok_or_else(|| {
                    RefusalError::usage("missing value for --seed", "Pass a non-negative integer seed.")
                })?;
                opts.seed = v.parse::<u64>().map_err(|_| {
                    RefusalError::usage(
                        format!("invalid --seed '{v}'"),
                        "Pass a non-negative 64-bit integer seed.",
                    )
                })?;
                i += 2;
            }
            "--budget-wall-s" => {
                let v = raw_args.get(i + 1).ok_or_else(|| {
                    RefusalError::usage(
                        "missing value for --budget-wall-s",
                        "Pass an integer in 1..=3600.",
                    )
                })?;
                let secs = v.parse::<u64>().map_err(|_| {
                    RefusalError::usage(
                        format!("invalid --budget-wall-s '{v}'"),
                        "Pass an integer in 1..=3600.",
                    )
                })?;
                if secs == 0 || secs > MAX_RULE11_WALL_S {
                    return Err(RefusalError::budget(
                        "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                        format!(
                            "requested --budget-wall-s {secs} exceeds RULE 1.1 per-run wall cap (1..={MAX_RULE11_WALL_S} s)"
                        ),
                        "Set --budget-wall-s <= 3600 or obtain written owner approval (OPEN-OWN-02).",
                    ));
                }
                opts.budget_wall_s = secs;
                i += 2;
            }
            "--budget-cores" => {
                let v = raw_args.get(i + 1).ok_or_else(|| {
                    RefusalError::usage(
                        "missing value for --budget-cores",
                        "Pass an integer in 1..=8.",
                    )
                })?;
                let c = v.parse::<u64>().map_err(|_| {
                    RefusalError::usage(
                        format!("invalid --budget-cores '{v}'"),
                        "Pass an integer in 1..=8.",
                    )
                })?;
                if c == 0 || c > MAX_RULE11_CORES {
                    return Err(RefusalError::budget(
                        "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                        format!(
                            "requested --budget-cores {c} exceeds RULE 1.1 per-run core cap (1..={MAX_RULE11_CORES})"
                        ),
                        "Set --budget-cores <= 8.",
                    ));
                }
                opts.budget_cores = c;
                i += 2;
            }
            "--budget-rss-mib" => {
                let v = raw_args.get(i + 1).ok_or_else(|| {
                    RefusalError::usage("missing value for --budget-rss-mib", "Pass an integer in 1..=16384.")
                })?;
                let r: u64 = v.parse().map_err(|_| {
                    RefusalError::usage(
                        format!("invalid --budget-rss-mib '{v}'"),
                        "Pass an integer in 1..=16384.",
                    )
                })?;
                if r == 0 || r > MAX_RULE11_RSS_MIB {
                    return Err(RefusalError::budget(
                        "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                        format!("requested --budget-rss-mib {r} exceeds RULE 1.1 memory cap (1..={MAX_RULE11_RSS_MIB})"),
                        "Set --budget-rss-mib <= 16384.",
                    ));
                }
                opts.budget_rss_mib = r;
                i += 2;
            }
            "--out-receipt" => {
                let v = raw_args.get(i + 1).ok_or_else(|| {
                    RefusalError::usage(
                        "missing path for --out-receipt",
                        "Supply a writable file path for --out-receipt.",
                    )
                })?;
                opts.out_receipt = Some(v.clone());
                i += 2;
            }
            "--service-life-years" => {
                opts.service_life_requested = true;
                let skip_val = raw_args.get(i + 1).is_some_and(|tok| {
                    !tok.starts_with('-')
                        && !matches!(
                            tok.as_str(),
                            "equilibrate" | "reactor" | "peninsula" | "flash" | "mix" | "cure" | "bz" | "titrate"
                        )
                });
                i += if skip_val { 2 } else { 1 };
            }
            _ => {
                rest.push(raw_args[i].clone());
                i += 1;
            }
        }
    }
    if opts.help && saw_json_flag {
        opts.help_json = true;
    }
    Ok((opts, rest))
}

struct FlagBag {
    kv: BTreeMap<String, String>,
    bools: BTreeSet<String>,
}

fn parse_flags(args: &[String], bool_flags: &[&str], value_flags: &[&str]) -> Result<FlagBag, RefusalError> {
    let mut kv = BTreeMap::new();
    let mut bools = BTreeSet::new();
    let mut i = 0usize;
    while i < args.len() {
        let tok = args[i].as_str();
        if bool_flags.contains(&tok) {
            bools.insert(tok.to_owned());
            i += 1;
        } else if value_flags.contains(&tok) {
            let val = args.get(i + 1).ok_or_else(|| {
                RefusalError::usage(
                    format!("flag '{tok}' requires a value"),
                    format!("Provide a value immediately after {tok}."),
                )
            })?;
            if kv.insert(tok.to_owned(), val.clone()).is_some() {
                return Err(RefusalError::usage(
                    format!("duplicate flag '{tok}'"),
                    format!("Specify {tok} at most once."),
                ));
            }
            i += 2;
        } else {
            return Err(RefusalError::usage(
                format!("unknown flag or positional argument '{tok}'"),
                "Run `r003-lab --help` or `r003-lab --help-json` to list valid flags.",
            ));
        }
    }
    Ok(FlagBag { kv, bools })
}

impl FlagBag {
    fn has(&self, k: &str) -> bool {
        self.bools.contains(k)
    }

    fn get_str(&self, k: &str) -> Option<&str> {
        self.kv.get(k).map(String::as_str)
    }

    fn req_str(&self, k: &str) -> Result<&str, RefusalError> {
        self.get_str(k).ok_or_else(|| {
            RefusalError::usage(
                format!("missing required flag '{k}'"),
                format!("Supply {k} <value>."),
            )
        })
    }

    fn get_f64(&self, k: &str) -> Result<Option<f64>, RefusalError> {
        match self.get_str(k) {
            None => Ok(None),
            Some(raw) => {
                let v = raw.parse::<f64>().map_err(|_| {
                    RefusalError::usage(
                        format!("invalid floating-point value '{raw}' for {k}"),
                        format!("Provide a finite decimal number for {k}."),
                    )
                })?;
                if !v.is_finite() {
                    return Err(RefusalError::refusal(
                        "FCHEM-CLM-INVALID-AMOUNT",
                        format!("non-finite value '{raw}' for {k}"),
                        format!("Provide a finite number for {k}."),
                        None,
                    ));
                }
                Ok(Some(v))
            }
        }
    }

    fn req_f64(&self, k: &str) -> Result<f64, RefusalError> {
        let _ = self.req_str(k)?;
        self.get_f64(k)?.ok_or_else(|| {
            RefusalError::usage(format!("missing {k}"), format!("Supply {k} <number>."))
        })
    }

    fn get_usize(&self, k: &str) -> Result<Option<usize>, RefusalError> {
        match self.get_str(k) {
            None => Ok(None),
            Some(raw) => raw.parse::<usize>().map(Some).map_err(|_| {
                RefusalError::usage(
                    format!("invalid non-negative integer '{raw}' for {k}"),
                    format!("Provide an integer >= 0 for {k}."),
                )
            }),
        }
    }
}

/// Parse `SPECIES:AMOUNT,...` into a canonically sorted `BTreeMap`, strictly rejecting
/// empty inputs, malformed pairs, duplicate species, negative/zero amounts, and NaN/Inf.
fn parse_canonical_mix(spec: &str) -> Result<BTreeMap<String, f64>, RefusalError> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-INVALID-AMOUNT",
            "empty mixture specification",
            "Supply comma-separated SPECIES:AMOUNT pairs, e.g. CH4:1,O2:2,N2:7.52.",
            None,
        ));
    }
    let mut map = BTreeMap::new();
    for raw in trimmed.split(',') {
        let tok = raw.trim();
        let (sp_raw, amt_raw) = tok.split_once(':').ok_or_else(|| {
            RefusalError::refusal(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("malformed mixture pair '{tok}', expected SPECIES:AMOUNT"),
                "Use comma-separated SPECIES:AMOUNT syntax with positive finite amounts.",
                None,
            )
        })?;
        let sp = sp_raw.trim();
        if sp.is_empty() {
            return Err(RefusalError::refusal(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("empty species name in '{tok}'"),
                "Provide a non-empty species identifier before ':'.",
                None,
            ));
        }
        let val = amt_raw.trim().parse::<f64>().map_err(|_| {
            RefusalError::refusal(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("non-numeric amount '{amt_raw}' for species '{sp}'"),
                "Provide a finite positive decimal amount.",
                None,
            )
        })?;
        if !val.is_finite() || val <= 0.0 {
            return Err(RefusalError::refusal(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("amount for species '{sp}' must be finite and strictly > 0, got {val}"),
                "Omit zero-amount species and supply strictly positive mole amounts.",
                None,
            ));
        }
        if map.insert(sp.to_owned(), val).is_some() {
            return Err(RefusalError::refusal(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("duplicate species '{sp}' in mixture specification"),
                "Combine duplicate species entries into a single SPECIES:AMOUNT pair.",
                None,
            ));
        }
    }
    Ok(map)
}

fn canonical_mix_string(mix: &BTreeMap<String, f64>) -> String {
    let mut s = String::new();
    for (i, (k, v)) in mix.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let _ = write!(s, "{k}:{:016x}", v.to_bits());
    }
    s
}

fn json_get_f64(obj: &JsonValue, key: &str) -> Result<Option<f64>, RefusalError> {
    if obj.as_obj().is_none() {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            "spec JSON root must be an object",
            "Supply a JSON object in --spec.",
            None,
        ));
    }
    match obj.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| {
                RefusalError::refusal(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("field '{key}' must be a finite JSON number"),
                    format!("Set '{key}' to a finite decimal number."),
                    None,
                )
            })?;
            if !n.is_finite() {
                return Err(RefusalError::refusal(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("field '{key}' must be finite"),
                    format!("Set '{key}' to a finite number."),
                    None,
                ));
            }
            Ok(Some(n))
        }
    }
}

fn json_get_str<'a>(obj: &'a JsonValue, key: &str) -> Result<Option<&'a str>, RefusalError> {
    if obj.as_obj().is_none() {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            "spec JSON root must be an object",
            "Supply a JSON object in --spec.",
            None,
        ));
    }
    match obj.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v.as_str().map(Some).ok_or_else(|| {
            RefusalError::refusal(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("field '{key}' must be a JSON string"),
                format!("Set '{key}' to a quoted string."),
                None,
            )
        }),
    }
}

fn read_json_spec(path: &str) -> Result<(String, JsonValue), RefusalError> {
    let raw = read_bounded_utf8(path, "--spec")?;
    let val = parse_json(&raw).map_err(|e| {
        RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid JSON in '{path}': {e}"),
            "Fix JSON syntax (strict RFC 8259) and re-run.",
            None,
        )
    })?;
    Ok((raw, val))
}

// ---------------------------------------------------------------------------
// 1. equilibrate (FW-52.02)
// ---------------------------------------------------------------------------

fn tight_eq_controls() -> EquilibriumSolveV1 {
    EquilibriumSolveV1 {
        relative_balance_tolerance: 1e-13,
        dimensionless_potential_tolerance: 1e-10,
        maximum_iterations: 1024,
        maximum_backtracks: 64,
    }
}

fn eval_frozen_state(
    eq: &IdealGasEquilibriumV1,
    t_k: f64,
    p_pa: f64,
    feed: &[(SpeciesId, Amount)],
) -> Result<(f64, f64, f64, f64, f64), RefusalError> {
    let t = Temperature::new(t_k);
    let p_ref = eq.convention().reference_pressure().value();
    let total_mol: f64 = feed.iter().map(|(_, a)| a.value()).sum();
    let species = eq.elemental_matrix().species();
    let (mut h, mut u, mut s) = (0.0, 0.0, 0.0);
    for (id, amt) in feed {
        let n = amt.value();
        let idx = species.binary_search(id).map_err(|_| {
            RefusalError::refusal(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("species '{}' is not present in the selected NASA-9 bank", id.as_str()),
                "Use species in the selected mechanism bank (e.g. CH4, O2, N2, H2, H2O, CO, CO2, AR).",
                None,
            )
        })?;
        let props = eq.models()[idx].evaluate_properties(t).map_err(|e| {
            RefusalError::refusal(
                "FCHEM-CLM-OUT-OF-REGIME",
                format!("NASA-9 evaluation failed for '{}': {e}", id.as_str()),
                "Query T inside [300, 3000] K.",
                Some("High-temperature shock-tube or JANAF/ATcT thermochemical dataset above 3000 K."),
            )
        })?;
        let y = n / total_mol;
        let ln_act = y.ln() + (p_pa / p_ref).ln();
        h += n * props.h().value();
        u += n * props.u().value();
        s += n * (props.s().value() - R * ln_act);
    }
    Ok((total_mol, h, u, s, h - t_k * s))
}

fn eval_solution_thermo(
    eq: &IdealGasEquilibriumV1,
    sol: &IdealGasEquilibriumSolutionV1,
) -> (f64, f64, f64, f64, f64) {
    let t = sol.temperature();
    let t_k = t.value();
    let p_ratio_ln = (sol.pressure().value() / eq.convention().reference_pressure().value()).ln();
    let (mut n_tot, mut h, mut u, mut s) = (0.0, 0.0, 0.0, 0.0);
    for (model, sp) in eq.models().iter().zip(sol.species()) {
        let n = sp.amount.value();
        if n <= 0.0 {
            continue;
        }
        n_tot += n;
        if let Ok(props) = model.evaluate_properties(t) {
            h += n * props.h().value();
            u += n * props.u().value();
            if let Some(ln_y) = sp.log_mole_fraction {
                s += n * (props.s().value() - R * (ln_y + p_ratio_ln));
            }
        }
    }
    (n_tot, h, u, s, h - t_k * s)
}

fn max_abs_elem_err(
    eq: &IdealGasEquilibriumV1,
    feed: &[(SpeciesId, Amount)],
    sol: &IdealGasEquilibriumSolutionV1,
) -> f64 {
    let mat = eq.elemental_matrix();
    let species = mat.species();
    let m = mat.row_count();
    let mut b_in = vec![0.0_f64; m];
    for (id, amt) in feed {
        if let Ok(col) = species.binary_search(id) {
            for (r, slot) in b_in.iter_mut().enumerate() {
                *slot += (mat.get(r, col).unwrap_or(0) as f64) * amt.value();
            }
        }
    }
    let mut b_out = vec![0.0_f64; m];
    for (col, sp) in sol.species().iter().enumerate() {
        let n = sp.amount.value();
        for (r, slot) in b_out.iter_mut().enumerate() {
            *slot += (mat.get(r, col).unwrap_or(0) as f64) * n;
        }
    }
    b_in.iter()
        .zip(&b_out)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
}

fn run_equilibrate(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(args, &[], &["--mix", "--mode", "--t-k", "--p-pa", "--v-m3", "--mech"])?;
    let mix_raw = flags.req_str("--mix")?;
    let mode = flags.get_str("--mode").unwrap_or("hp").to_ascii_lowercase();
    let t_k = flags.req_f64("--t-k")?;
    let p_pa = flags.get_f64("--p-pa")?.unwrap_or(P_ATM_PA);
    let v_opt = flags.get_f64("--v-m3")?;
    let mech_name = flags.get_str("--mech").unwrap_or("gri30").to_ascii_lowercase();

    if !matches!(mode.as_str(), "hp" | "tp" | "uv" | "sv") {
        return Err(RefusalError::usage(
            format!("unsupported equilibrium --mode '{mode}'"),
            "Use --mode hp, tp, uv, or sv.",
        ));
    }
    let mix = parse_canonical_mix(mix_raw)?;
    let (mech, t_min, t_max, bank_label) = match mech_name.as_str() {
        "gri30" => (
            cantera_gri30(Gri30Calorics::ContinuousAt300K).map_err(|e| {
                RefusalError::usage(format!("failed to load gri30: {e}"), "Verify fs-thermochem.")
            })?,
            GRI_T_MIN,
            GRI_T_MAX,
            "GRI-Mech 3.0 (53 species, ContinuousAt300K)",
        ),
        "ohmech" | "h2o2" => (
            cantera_h2o2(HydrogenCalorics::ContinuousAt300K).map_err(|e| {
                RefusalError::usage(format!("failed to load ohmech: {e}"), "Verify fs-thermochem.")
            })?,
            H2_T_MIN,
            H2_T_MAX,
            "Cantera h2o2/ohmech (10 species, ContinuousAt300K)",
        ),
        other => {
            return Err(RefusalError::usage(
                format!("unknown --mech '{other}' for equilibrate"),
                "Use --mech gri30 or --mech ohmech.",
            ));
        }
    };
    if !(t_min..=t_max).contains(&t_k) {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("temperature {t_k} K lies outside {bank_label} NASA-9 support [{t_min}, {t_max}] K"),
            format!("Pass --t-k inside [{t_min}, {t_max}] K or supply a source NASA-9 bank covering {t_k} K."),
            Some("Provide high-temperature JANAF/ATcT/McBride NASA-9 polynomial evaluation or shock-tube calorimetry."),
        ));
    }
    if p_pa <= 0.0 {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("pressure {p_pa} Pa must be strictly positive"),
            "Pass --p-pa > 0.",
            None,
        ));
    }
    if let Some(v) = v_opt
        && v <= 0.0
    {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("volume {v} m^3 must be strictly positive"),
            "Pass --v-m3 > 0.",
            None,
        ));
    }

    let eq = mech.thermodynamics();
    let known = eq.elemental_matrix().species();
    let mut feed = Vec::with_capacity(mix.len());
    for (name, amt) in &mix {
        let sp = SpeciesId::new(name).map_err(|_| {
            RefusalError::refusal(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("invalid species identifier '{name}'"),
                "Use canonical species names present in the selected bank.",
                None,
            )
        })?;
        if known.binary_search(&sp).is_err() {
            return Err(RefusalError::refusal(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("species/element '{name}' is absent from {bank_label}"),
                "Choose species covered by the selected thermodynamic bank.",
                None,
            ));
        }
        feed.push((sp, Amount::new(*amt)));
    }
    let p_in_ref = if mode == "uv" {
        let n_sum: f64 = feed.iter().map(|(_, a)| a.value()).sum();
        v_opt.map_or(p_pa, |v| n_sum * R * t_k / v)
    } else {
        p_pa
    };
    let (n0, h0, u0, s0, g0) = eval_frozen_state(eq, t_k, p_in_ref, &feed)?;

    let mut s_ref_for_delta = s0;
    let (sol, extra_res_name, extra_res_val, extra_res_unit, v_out_m3) = match mode.as_str() {
        "tp" => {
            let s = eq
                .equilibrate_tp(Temperature::new(t_k), Pressure::new(p_pa), &feed, tight_eq_controls(), deadline_exceeded)
                .map_err(|e| {
                    RefusalError::refusal(
                        "FCHEM-CLM-OUT-OF-REGIME",
                        format!("TP equilibrium solve failed: {e}"),
                        "Check mixture stoichiometry and (T, p) inside support.",
                        None,
                    )
                })?;
            let n_eq: f64 = s.species().iter().map(|x| x.amount.value()).sum();
            let v = n_eq * R * s.temperature().value() / s.pressure().value();
            (s, "none", 0.0, "1", v)
        }
        "hp" => {
            let mut solved = None;
            let mut last = String::new();
            for t_lo in [1000.0, 600.0, t_min] {
                let ctrl = EquilibriumEnthalpySolveV1 {
                    equilibrium: tight_eq_controls(),
                    minimum_temperature_k: t_lo,
                    maximum_temperature_k: t_max,
                    enthalpy_tolerance_j: (h0.abs() * 1e-12).max(1e-7),
                    maximum_temperature_iterations: 200,
                };
                match eq.equilibrate_hp(Pressure::new(p_pa), &feed, Temperature::new(t_k), ctrl, deadline_exceeded) {
                    Ok(s) => {
                        solved = Some(s);
                        break;
                    }
                    Err(e) => last = e.to_string(),
                }
            }
            let s = solved.ok_or_else(|| {
                RefusalError::refusal(
                    "FCHEM-CLM-OUT-OF-REGIME",
                    format!("adiabatic HP equilibrium failed (possible T_ad > {t_max} K): {last}"),
                    format!("Try diluting the feed or checking that T_ad falls inside [{t_min}, {t_max}] K."),
                    Some("Extended high-T NASA-9 bank above mechanism upper temperature bound."),
                )
            })?;
            let (n_eq, h_eq, _, _, _) = eval_solution_thermo(eq, &s);
            let rel_h = (h_eq - h0).abs() / h0.abs().max(1.0);
            let v = n_eq * R * s.temperature().value() / s.pressure().value();
            (s, "rel_enthalpy_residual", rel_h, "1", v)
        }
        "uv" => {
            let v_m3 = v_opt.unwrap_or_else(|| n0 * R * t_k / p_pa);
            let mut solved = None;
            let mut last = String::new();
            for t_lo in [1000.0, 600.0, t_min] {
                let ctrl = EquilibriumInternalEnergySolveV1 {
                    volume: EquilibriumVolumeSolveV1 {
                        equilibrium: tight_eq_controls(),
                        relative_volume_tolerance: 1e-11,
                        maximum_pressure_iterations: 128,
                    },
                    minimum_temperature_k: t_lo,
                    maximum_temperature_k: t_max,
                    energy_tolerance_j: (u0.abs() * 1e-12).max(1e-7),
                    maximum_temperature_iterations: 200,
                };
                match eq.equilibrate_uv(Volume::new(v_m3), &feed, Temperature::new(t_k), ctrl, deadline_exceeded) {
                    Ok(s) => {
                        solved = Some(s);
                        break;
                    }
                    Err(e) => last = e.to_string(),
                }
            }
            let iso = solved.ok_or_else(|| {
                RefusalError::refusal(
                    "FCHEM-CLM-OUT-OF-REGIME",
                    format!("isochoric UV equilibrium failed: {last}"),
                    format!("Check volume > 0 and resulting T inside [{t_min}, {t_max}] K."),
                    None,
                )
            })?;
            let rel_u = iso.energy_residual().map(|q| q.value().abs()).unwrap_or(0.0) / u0.abs().max(1.0);
            (iso.equilibrium().clone(), "rel_internal_energy_residual", rel_u, "1", v_m3)
        }
        _ => {
            let tp_ref = eq
                .equilibrate_tp_with_response(
                    Temperature::new(t_k),
                    Pressure::new(p_pa),
                    &feed,
                    tight_eq_controls(),
                    deadline_exceeded,
                )
                .map_err(|e| {
                    RefusalError::refusal(
                        "FCHEM-CLM-OUT-OF-REGIME",
                        format!("SV reference TP state failed: {e}"),
                        "Check (T, p) inside support.",
                        None,
                    )
                })?;
            let s_target = tp_ref.entropy_j_k();
            s_ref_for_delta = s_target;
            let n_tp: f64 = tp_ref.equilibrium().species().iter().map(|x| x.amount.value()).sum();
            let v_m3 = v_opt.unwrap_or_else(|| n_tp * R * t_k / p_pa);
            let mut solved = None;
            let mut last = String::new();
            for t_lo in [800.0_f64.min(t_k), 500.0_f64.min(t_k), t_min] {
                let tl = t_lo.max(t_min);
                let ctrl = EquilibriumVolumeEntropySolveV1 {
                    volume: EquilibriumVolumeSolveV1 {
                        equilibrium: tight_eq_controls(),
                        relative_volume_tolerance: 1e-11,
                        maximum_pressure_iterations: 128,
                    },
                    minimum_temperature_k: tl,
                    maximum_temperature_k: t_max,
                    entropy_tolerance_j_k: (s_target.abs() * 1e-11).max(1e-7),
                    maximum_temperature_iterations: 200,
                };
                match eq.equilibrate_sv(Volume::new(v_m3), &feed, s_target, ctrl, deadline_exceeded) {
                    Ok(s) => {
                        solved = Some(s);
                        break;
                    }
                    Err(e) => last = e.to_string(),
                }
            }
            let iso = solved.ok_or_else(|| {
                RefusalError::refusal(
                    "FCHEM-CLM-OUT-OF-REGIME",
                    format!("isentropic SV equilibrium failed: {last}"),
                    format!("Target entropy may not be bracketed inside [{t_min}, {t_max}] K."),
                    None,
                )
            })?;
            let s_res = iso
                .thermodynamic()
                .entropy_residual_j_k()
                .map(f64::abs)
                .unwrap_or(0.0);
            (iso.equilibrium().clone(), "abs_entropy_residual", s_res, "J/K", v_m3)
        }
    };

    let (n_eq, h_eq, u_eq, s_eq, g_eq) = eval_solution_thermo(eq, &sol);
    let t_eq = sol.temperature().value();
    let p_eq = sol.pressure().value();
    let abs_elem = max_abs_elem_err(eq, &feed, &sol);
    let rel_elem = sol.residuals().maximum_relative_element_residual;

    let mut sp_list: Vec<(&str, f64, f64)> = sol
        .species()
        .iter()
        .map(|x| {
            let n = x.amount.value();
            (x.species.as_str(), n, if n_eq > 0.0 { n / n_eq } else { 0.0 })
        })
        .filter(|(_, _, y)| *y >= 1e-8)
        .collect();
    sp_list.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.cmp(b.0)));
    sp_list.truncate(15);

    let mut sp_json = String::from("[");
    for (i, (nm, n, y)) in sp_list.iter().enumerate() {
        if i > 0 {
            sp_json.push(',');
        }
        let _ = write!(
            sp_json,
            "{{\"amount_mol\":{},\"mole_fraction\":{},\"species\":{}}}",
            fnum(*n),
            fnum(*y),
            json_escape(nm)
        );
    }
    sp_json.push(']');

    let high_p_caveat = p_eq > 10.0 * P_BAR_PA || p_in_ref > 10.0 * P_BAR_PA;
    let delta_s = s_eq - s_ref_for_delta;
    let canon_mech = if mech_name == "h2o2" { "ohmech" } else { mech_name.as_str() };
    let payload_json = format!(
        "{{\"attribution\":{},\"delta_g_j\":{},\"delta_h_j\":{},\"delta_s_j_k\":{},\"delta_t_k\":{},\"delta_u_j\":{},\"high_pressure_ideal_gas_caveat\":{high_p_caveat},\"major_species\":{sp_json},\"mechanism\":{},\"mode\":{},\"p_eq_pa\":{},\"p_in_pa\":{},\"t_eq_k\":{},\"t_in_k\":{},\"total_mol_eq\":{},\"total_mol_in\":{},\"units\":{{\"T\":\"K\",\"V\":\"m^3\",\"energy\":\"J\",\"entropy\":\"J/K\",\"n\":\"mol\",\"p\":\"Pa\"}},\"v_eq_m3\":{}}}",
        json_escape(CANTERA_ATTRIBUTION),
        fnum(g_eq - g0),
        fnum(h_eq - h0),
        fnum(delta_s),
        fnum(t_eq - t_k),
        fnum(u_eq - u0),
        json_escape(canon_mech),
        json_escape(&mode),
        fnum(p_eq),
        fnum(p_in_ref),
        fnum(t_eq),
        fnum(t_k),
        fnum(n_eq),
        fnum(n0),
        fnum(v_out_m3),
    );

    let mut residuals = vec![
        ResidualEntry {
            name: "max_abs_element_residual".to_owned(),
            value: abs_elem,
            unit: "mol",
            tolerance: Some(1e-12),
        },
        ResidualEntry {
            name: "max_rel_element_residual".to_owned(),
            value: rel_elem,
            unit: "1",
            tolerance: Some(1e-12),
        },
    ];
    if extra_res_name != "none" {
        residuals.push(ResidualEntry {
            name: extra_res_name.to_owned(),
            value: extra_res_val,
            unit: extra_res_unit,
            tolerance: Some(1e-10),
        });
    }

    let top_summary: String = sp_list
        .iter()
        .take(5)
        .map(|(nm, _, y)| format!("{nm}={y:.4}"))
        .collect::<Vec<_>>()
        .join(", ");
    let table_rows = vec![
        ("mode".to_owned(), format!("{mode} ({mech_name})")),
        ("T_in -> T_eq".to_owned(), format!("{t_k:.2} K -> {t_eq:.2} K (ΔT = {:+.2} K)", t_eq - t_k)),
        ("p_in -> p_eq".to_owned(), format!("{p_pa:.1} Pa -> {p_eq:.1} Pa")),
        ("total_mol".to_owned(), format!("{n0:.6} -> {n_eq:.6} mol")),
        ("ΔH / ΔG / ΔS".to_owned(), format!("{:.2} J / {:.2} J / {:.4} J/K", h_eq - h0, g_eq - g0, s_eq - s0)),
        ("top_species".to_owned(), top_summary),
    ];

    let canon = format!(
        "v1|equilibrate|mech={canon_mech}|mode={mode}|t={:016x}|p={:016x}|v={}|mix={}",
        canon_bits(t_k),
        canon_bits(p_in_ref),
        v_opt.map(|x| format!("{:016x}", canon_bits(x))).unwrap_or_else(|| "auto".to_owned()),
        canonical_mix_string(&mix),
    );
    Ok(VerbOutput {
        command: vec!["equilibrate".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: format!("Ideal-gas mixture over {bank_label} species"),
            protocol: format!("Constrained Gibbs free-energy minimization in {mode} mode (zero hardcoded reactions)"),
            regime: format!("T in [{t_min}, {t_max}] K, ideal-gas standard state (no condensed C(s) graphite)"),
            uncertainty: "Estimated uncalibrated model output from source NASA-9 polynomials".to_owned(),
            stopping_policy: "Deterministic log-Newton balance tol 1e-13, outer T tol 1e-12 rel".to_owned(),
        },
        residuals,
        payload_json,
        table_rows,
    })
}

// ---------------------------------------------------------------------------
// 2. reactor (+ --rop, --flux-element, --flux-svg, --sensitivity) (FW-52.04/05)
// ---------------------------------------------------------------------------

fn format_side(terms: &[(SpeciesId, u32)]) -> String {
    terms
        .iter()
        .map(|(s, o)| {
            if *o > 1 {
                format!("{o} {}", s.as_str())
            } else {
                s.as_str().to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

fn format_rxn_eq(rxn: &ElementaryReactionV1) -> String {
    let suffix = match rxn.pressure_dependence() {
        PressureDependenceV1::Independent => "",
        PressureDependenceV1::ThirdBody(_) => " + M",
        PressureDependenceV1::Falloff { .. } => " (+M)",
    };
    let arrow = if rxn.is_reversible() { " <=> " } else { " => " };
    format!(
        "{}{suffix}{arrow}{}{suffix}",
        format_side(rxn.reactants()),
        format_side(rxn.products())
    )
}

fn scale_arrhenius_rate(rate: ArrheniusRateV1, factor: f64) -> Result<ArrheniusRateV1, RefusalError> {
    let scaled = rate.reference_rate().value() * factor;
    ArrheniusRateV1::new(
        rate.reference_temperature(),
        ReactionProgressRateQuantityV1::new(scaled),
        rate.temperature_exponent(),
        rate.activation_energy(),
    )
    .map_err(|e| {
        RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("failed to scale Arrhenius rate: {e}"),
            "Use --sens-eps in (0, 0.5).",
            None,
        )
    })
}

fn scale_mech_reaction(
    mech: &IdealGasKineticsV1,
    rxn_idx: usize,
    factor: f64,
) -> Result<IdealGasKineticsV1, RefusalError> {
    let mut cloned = Vec::with_capacity(mech.reactions().len());
    for (idx, rxn) in mech.reactions().iter().enumerate() {
        if idx != rxn_idx {
            cloned.push(rxn.clone());
            continue;
        }
        let new_fwd: ForwardRateV1 = match rxn.forward_rate() {
            ForwardRateV1::Arrhenius(a) => scale_arrhenius_rate(*a, factor)?.into(),
            ForwardRateV1::ElectronImpact(_) => {
                return Err(RefusalError::refusal(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("reaction '{}' has no scalar Arrhenius A_k", rxn.reaction().as_str()),
                    "Run local sensitivity only on modified-Arrhenius channels.",
                    None,
                ));
            }
        };
        let new_pd = match rxn.pressure_dependence() {
            PressureDependenceV1::Independent => PressureDependenceV1::Independent,
            PressureDependenceV1::ThirdBody(tb) => PressureDependenceV1::ThirdBody(tb.clone()),
            PressureDependenceV1::Falloff {
                low_pressure_rate,
                colliders,
                broadening,
            } => PressureDependenceV1::Falloff {
                low_pressure_rate: scale_arrhenius_rate(*low_pressure_rate, factor)?,
                colliders: colliders.clone(),
                broadening: *broadening,
            },
        };
        let mut rebuilt = ElementaryReactionV1::new(
            rxn.reaction().clone(),
            rxn.reactants().to_vec(),
            rxn.products().to_vec(),
            new_fwd,
        )
        .map_err(|e| {
            RefusalError::refusal(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("rebuild rxn failed: {e}"),
                "Check mechanism definition.",
                None,
            )
        })?
        .with_pressure_dependence(new_pd);
        if !rxn.is_reversible() {
            rebuilt = rebuilt.irreversible();
        }
        cloned.push(rebuilt);
    }
    IdealGasKineticsV1::new(
        mech.thermodynamics().clone(),
        mech.mechanism_id().to_string(),
        mech.mechanism_version(),
        cloned,
        mech.relative_mass_tolerance(),
    )
    .map_err(|e| {
        RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("scaled IdealGasKineticsV1::new failed: {e}"),
            "Verify mechanism thermodynamic bank.",
            None,
        )
    })
}

struct ReactorSnap {
    t_s: f64,
    q_net_mol_s: Vec<f64>,
    rop_rel_err: f64,
}

fn take_snap(
    mech: &IdealGasKineticsV1,
    work: &mut KineticWorkspaceV1,
    sp_index: &BTreeMap<String, usize>,
    t_s: f64,
    temp_k: f64,
    vol_m3: f64,
    amts: &[Amount],
) -> Result<ReactorSnap, RefusalError> {
    let ns = amts.len();
    let nr = mech.reactions().len();
    let mut conc = Vec::with_capacity(ns);
    for a in amts {
        let n = a.value().max(0.0);
        conc.push(n / vol_m3);
    }
    mech.evaluate(Temperature::new(temp_k), &conc, work, deadline_exceeded)
        .map_err(|e| {
            RefusalError::refusal(
                "FCHEM-CLM-OUT-OF-REGIME",
                format!("kinetics evaluate failed at t={t_s:e} s, T={temp_k:.2} K: {e}"),
                "Ensure T remains inside mechanism NASA-9 bounds.",
                None,
            )
        })?;
    let q_vol = work.reaction_rates().to_vec();
    let sp_vol = work.species_rates();
    let mut qn = Vec::with_capacity(nr);
    let mut recon = vec![0.0_f64; ns];
    let mut scale = vec![0.0_f64; ns];
    for (k, rxn) in mech.reactions().iter().enumerate() {
        let qv = q_vol[k];
        let qm = qv * vol_m3;
        qn.push(qm);
        for (sp, ord) in rxn.reactants() {
            if let Some(&si) = sp_index.get(sp.as_str()) {
                let d = -(f64::from(*ord)) * qm;
                recon[si] += d;
                scale[si] += d.abs();
            }
        }
        for (sp, ord) in rxn.products() {
            if let Some(&si) = sp_index.get(sp.as_str()) {
                let d = f64::from(*ord) * qm;
                recon[si] += d;
                scale[si] += d.abs();
            }
        }
    }
    let mut max_rel = 0.0_f64;
    for i in 0..ns {
        let exact = sp_vol[i] * vol_m3;
        let denom = scale[i].max(exact.abs()).max(1e-30);
        max_rel = max_rel.max((recon[i] - exact).abs() / denom);
    }
    Ok(ReactorSnap {
        t_s,
        q_net_mol_s: qn,
        rop_rel_err: max_rel,
    })
}

struct ReactorTrace {
    t_end_k: f64,
    t_peak_k: f64,
    tau_ign_s: Option<f64>,
    final_amts: Vec<f64>,
    final_vol_m3: f64,
    max_rel_elem_err: f64,
    snaps: Vec<ReactorSnap>,
}

#[allow(clippy::too_many_arguments)]
fn integrate_reactor(
    mech: &IdealGasKineticsV1,
    sp_index: &BTreeMap<String, usize>,
    is_isobaric: bool,
    feed_amts: &[Amount],
    t0_k: f64,
    p_pa: f64,
    vol_m3_opt: Option<f64>,
    t_end_s: f64,
    n_checkpoints: usize,
    t_min: f64,
    t_max: f64,
    record_snaps: bool,
    stop_at_ignition: bool,
) -> Result<ReactorTrace, RefusalError> {
    let n_tot: f64 = feed_amts.iter().map(|a| a.value()).sum();
    let v0 = if is_isobaric {
        n_tot * R * t0_k / p_pa
    } else {
        vol_m3_opt.unwrap_or_else(|| n_tot * R * t0_k / p_pa)
    };
    let mut amts = feed_amts.to_vec();
    let mut cur_t = 0.0_f64;
    let mut cur_temp = t0_k;
    let mut t_peak = t0_k;
    let mut tau_ign: Option<f64> = None;
    let target_t = t0_k + IGNITION_DT_K;
    let mut work = if record_snaps {
        Some(KineticWorkspaceV1::new(mech).map_err(|e| {
            RefusalError::usage(format!("KineticWorkspaceV1::new failed: {e}"), "Check mechanism.")
        })?)
    } else {
        None
    };
    let mut snaps = Vec::new();
    if let Some(w) = work.as_mut() {
        snaps.push(take_snap(mech, w, sp_index, 0.0, cur_temp, v0, &amts)?);
    }

    let dt_cp = t_end_s / (n_checkpoints.max(1) as f64);
    let mat = mech.thermodynamics().elemental_matrix();
    let m_el = mat.row_count();
    let mut b0 = vec![0.0_f64; m_el];
    for (col, a) in feed_amts.iter().enumerate() {
        for (r, slot) in b0.iter_mut().enumerate() {
            *slot += (mat.get(r, col).unwrap_or(0) as f64) * a.value();
        }
    }
    let mut max_rel_elem = 0.0_f64;

    if is_isobaric {
        let ctrl = IsobaricKineticsSolve {
            method: IsobaricKineticsMethod::Sdirk2,
            minimum_temperature_k: t_min,
            maximum_temperature_k: t_max,
            energy_tolerance_j: (n_tot * 3e5 * 1e-9).max(1e-6),
            relative_tolerance: 1e-7,
            absolute_amount_tolerance_mol: (n_tot * 1e-10).max(1e-16),
            entropy_tolerance_j_k: (n_tot * 1e-3).max(1e-5),
            relative_conservation_tolerance: 1e-10,
            initial_step_s: (t_end_s * 1e-5).clamp(1e-12, 1e-5),
            maximum_step_s: (t_end_s * 0.25).max(1e-9),
            minimum_step_s: 1e-16,
            maximum_steps: 25_000,
            maximum_newton_iterations: 48,
            maximum_backtracks: 48,
            maximum_temperature_iterations: 96,
        };
        let mut rx = IsobaricReactor::new(mech.clone(), ctrl, deadline_exceeded).map_err(|e| {
            RefusalError::refusal(
                "FCHEM-CLM-OUT-OF-REGIME",
                format!("IsobaricReactor init failed: {e}"),
                "Check mechanism bounds and positive feed.",
                None,
            )
        })?;
        let pressure = Pressure::new(p_pa);
        while cur_t < t_end_s * (1.0 - 1e-15) {
            let step = dt_cp.min(t_end_s - cur_t);
            if step <= 0.0 {
                break;
            }
            let prev_t = cur_t;
            let prev_temp = cur_temp;
            let prev_amts = amts.clone();
            let view = rx
                .advance_adiabatic(&amts, pressure, Temperature::new(cur_temp), Time::new(step), deadline_exceeded)
                .map_err(|e| {
                    RefusalError::refusal(
                        "FCHEM-NUM-CONVERGENCE",
                        format!("isobaric reactor stalled at t={cur_t:e} s: {e}"),
                        "Shorten --t-end-s or check that T remains inside [t_min, t_max].",
                        None,
                    )
                })?;
            amts.copy_from_slice(view.amounts());
            cur_t = prev_t + step;
            cur_temp = view.temperature().value();
            t_peak = t_peak.max(cur_temp);
            if tau_ign.is_none() && cur_temp >= target_t && cur_temp > prev_temp {
                // Bracket bisection inside [prev_t, prev_t + step] so tau_ign stays accurate on coarse steps.
                let (mut lo, mut hi) = (0.0_f64, step);
                let mut t_lo_b = prev_temp;
                let mut a_lo = prev_amts;
                for _ in 0..20 {
                    let mid = 0.5 * (hi - lo);
                    if mid <= 1e-10 * step.max(1e-12) {
                        break;
                    }
                    if let Ok(mv) = rx.advance_adiabatic(&a_lo, pressure, Temperature::new(t_lo_b), Time::new(mid), deadline_exceeded) {
                        let tm = mv.temperature().value();
                        if tm >= target_t {
                            hi = lo + mid;
                        } else {
                            lo += mid;
                            t_lo_b = tm;
                            a_lo.copy_from_slice(mv.amounts());
                        }
                    } else {
                        break;
                    }
                }
                tau_ign = Some(prev_t + 0.5 * (lo + hi));
                if stop_at_ignition {
                    break;
                }
            }
            if let Some(w) = work.as_mut() {
                let nt: f64 = amts.iter().map(|a| a.value().max(0.0)).sum();
                let v_now = nt * R * cur_temp / p_pa;
                snaps.push(take_snap(mech, w, sp_index, cur_t, cur_temp, v_now, &amts)?);
            }
        }
    } else {
        let ctrl = IsochoricKineticsSolve {
            method: IsochoricKineticsMethod::Sdirk2,
            minimum_temperature_k: t_min,
            maximum_temperature_k: t_max,
            energy_tolerance_j: (n_tot * 2.5e5 * 1e-9).max(1e-10),
            relative_tolerance: 1e-7,
            absolute_amount_tolerance_mol: (n_tot * 1e-10).max(1e-20),
            entropy_tolerance_j_k: (n_tot * 1e-3).max(1e-6),
            relative_conservation_tolerance: 1e-10,
            initial_step_s: (t_end_s * 1e-5).clamp(1e-12, 1e-5),
            maximum_step_s: (t_end_s * 0.25).max(1e-9),
            minimum_step_s: 1e-16,
            maximum_steps: 25_000,
            maximum_newton_iterations: 48,
            maximum_backtracks: 48,
            maximum_temperature_iterations: 96,
        };
        let mut rx = IsochoricReactor::new(mech.clone(), ctrl, deadline_exceeded).map_err(|e| {
            RefusalError::refusal(
                "FCHEM-CLM-OUT-OF-REGIME",
                format!("IsochoricReactor init failed: {e}"),
                "Check mechanism bounds and positive feed.",
                None,
            )
        })?;
        let volume = Volume::new(v0);
        while cur_t < t_end_s * (1.0 - 1e-15) {
            let step = dt_cp.min(t_end_s - cur_t);
            if step <= 0.0 {
                break;
            }
            let prev_t = cur_t;
            let prev_temp = cur_temp;
            let prev_amts = amts.clone();
            let view = rx
                .advance_adiabatic(&amts, volume, Temperature::new(cur_temp), Time::new(step), deadline_exceeded)
                .map_err(|e| {
                    RefusalError::refusal(
                        "FCHEM-NUM-CONVERGENCE",
                        format!("isochoric reactor stalled at t={cur_t:e} s: {e}"),
                        "Shorten --t-end-s or check that T remains inside [t_min, t_max].",
                        None,
                    )
                })?;
            amts.copy_from_slice(view.amounts());
            cur_t = prev_t + step;
            cur_temp = view.temperature().value();
            t_peak = t_peak.max(cur_temp);
            if tau_ign.is_none() && cur_temp >= target_t && cur_temp > prev_temp {
                let (mut lo, mut hi) = (0.0_f64, step);
                let mut t_lo_b = prev_temp;
                let mut a_lo = prev_amts;
                for _ in 0..20 {
                    let mid = 0.5 * (hi - lo);
                    if mid <= 1e-10 * step.max(1e-12) {
                        break;
                    }
                    if let Ok(mv) = rx.advance_adiabatic(&a_lo, volume, Temperature::new(t_lo_b), Time::new(mid), deadline_exceeded) {
                        let tm = mv.temperature().value();
                        if tm >= target_t {
                            hi = lo + mid;
                        } else {
                            lo += mid;
                            t_lo_b = tm;
                            a_lo.copy_from_slice(mv.amounts());
                        }
                    } else {
                        break;
                    }
                }
                tau_ign = Some(prev_t + 0.5 * (lo + hi));
                if stop_at_ignition {
                    break;
                }
            }
            if let Some(w) = work.as_mut() {
                snaps.push(take_snap(mech, w, sp_index, cur_t, cur_temp, v0, &amts)?);
            }
        }
    }

    for (r, &b_ref) in b0.iter().enumerate() {
        let mut b_now = 0.0_f64;
        for (col, a) in amts.iter().enumerate() {
            b_now += (mat.get(r, col).unwrap_or(0) as f64) * a.value();
        }
        if b_ref > 0.0 {
            max_rel_elem = max_rel_elem.max((b_now - b_ref).abs() / b_ref);
        }
    }
    let final_amts: Vec<f64> = amts.iter().map(|a| a.value().max(0.0)).collect();
    let final_vol_m3 = if is_isobaric {
        let nt: f64 = final_amts.iter().sum();
        nt * R * cur_temp / p_pa
    } else {
        v0
    };
    Ok(ReactorTrace {
        t_end_k: cur_temp,
        t_peak_k: t_peak,
        tau_ign_s: tau_ign,
        final_amts,
        final_vol_m3,
        max_rel_elem_err: max_rel_elem,
        snaps,
    })
}

#[allow(clippy::type_complexity)]
fn build_element_flux(
    mech: &IdealGasKineticsV1,
    sp_index: &BTreeMap<String, usize>,
    snaps: &[ReactorSnap],
    element: &str,
) -> Result<(Vec<(String, String, f64)>, f64), RefusalError> {
    let mat = mech.thermodynamics().elemental_matrix();
    let el_row = mat
        .elements()
        .iter()
        .position(|e| e.as_str().eq_ignore_ascii_case(element))
        .ok_or_else(|| {
            RefusalError::refusal(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("element '{element}' is absent from mechanism '{}'", mech.mechanism_id()),
                "Specify an element present in the selected mechanism (e.g. C, H, O, N).",
                None,
            )
        })?;
    let ns = mat.species().len();
    let elem_counts: Vec<f64> = (0..ns).map(|c| mat.get(el_row, c).unwrap_or(0) as f64).collect();
    // Integrate q_net_mol_s directly (avoids near-equilibrium int_qf - int_qr cancellation)
    // and strip explicit spectator colliders via sparse net stoichiometry (products - reactants).
    let nr = mech.reactions().len();
    let mut int_qnet = vec![0.0_f64; nr];
    for w in snaps.windows(2) {
        let dt = w[1].t_s - w[0].t_s;
        for k in 0..nr {
            int_qnet[k] += 0.5 * dt * (w[0].q_net_mol_s[k] + w[1].q_net_mol_s[k]);
        }
    }
    let mut pair_flux: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for (k, rxn) in mech.reactions().iter().enumerate() {
        let mut net_nu: BTreeMap<usize, i64> = BTreeMap::new();
        for (sp, ord) in rxn.reactants() {
            if let Some(&si) = sp_index.get(sp.as_str()) {
                *net_nu.entry(si).or_insert(0) -= i64::from(*ord);
            }
        }
        for (sp, ord) in rxn.products() {
            if let Some(&si) = sp_index.get(sp.as_str()) {
                *net_nu.entry(si).or_insert(0) += i64::from(*ord);
            }
        }
        let mut r_terms = Vec::new();
        let mut r_tot = 0.0_f64;
        let mut p_terms = Vec::new();
        let mut p_tot = 0.0_f64;
        for (si, nu) in net_nu {
            if nu < 0 {
                let c = ((-nu) as f64) * elem_counts[si];
                if c > 0.0 {
                    r_terms.push((si, c));
                    r_tot += c;
                }
            } else if nu > 0 {
                let c = (nu as f64) * elem_counts[si];
                if c > 0.0 {
                    p_terms.push((si, c));
                    p_tot += c;
                }
            }
        }
        if r_tot <= 0.0 || p_tot <= 0.0 {
            continue;
        }
        let net_q = int_qnet[k];
        for &(ri, rc) in &r_terms {
            for &(pi, pc) in &p_terms {
                if ri == pi {
                    continue;
                }
                let share = (rc * pc) / r_tot;
                let flow = share * net_q;
                if flow >= 0.0 {
                    *pair_flux.entry((ri, pi)).or_insert(0.0) += flow;
                } else {
                    *pair_flux.entry((pi, ri)).or_insert(0.0) += -flow;
                }
            }
        }
    }
    // Fold opposite directed pairs into net directed edges and audit Kirchhoff conservation.
    let mut net_map: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for ((a, b), v) in pair_flux {
        if a < b {
            *net_map.entry((a, b)).or_insert(0.0) += v;
        } else {
            *net_map.entry((b, a)).or_insert(0.0) -= v;
        }
    }
    let mut net_node = vec![0.0_f64; ns];
    let mut node_scale = vec![0.0_f64; ns];
    let mut edges = Vec::new();
    for ((a, b), v) in net_map {
        if v.abs() <= 0.0 {
            continue;
        }
        let (src, dst, mag) = if v >= 0.0 { (a, b, v) } else { (b, a, -v) };
        net_node[src] -= mag;
        net_node[dst] += mag;
        node_scale[src] += mag;
        node_scale[dst] += mag;
        edges.push((
            mat.species()[src].as_str().to_owned(),
            mat.species()[dst].as_str().to_owned(),
            mag,
        ));
    }
    edges.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.cmp(&b.0)));

    // Compare integrated node divergence vs integrated stoichiometric element change.
    let mut dn_int = vec![0.0_f64; ns];
    for w in snaps.windows(2) {
        let dt = w[1].t_s - w[0].t_s;
        for (k, rxn) in mech.reactions().iter().enumerate() {
            let dq = 0.5 * dt * (w[0].q_net_mol_s[k] + w[1].q_net_mol_s[k]);
            for (sp, ord) in rxn.reactants() {
                if let Some(&si) = sp_index.get(sp.as_str()) {
                    dn_int[si] -= f64::from(*ord) * elem_counts[si] * dq;
                }
            }
            for (sp, ord) in rxn.products() {
                if let Some(&si) = sp_index.get(sp.as_str()) {
                    dn_int[si] += f64::from(*ord) * elem_counts[si] * dq;
                }
            }
        }
    }
    let mut max_kirch = 0.0_f64;
    for i in 0..ns {
        let denom = node_scale[i].max(dn_int[i].abs()).max(1e-30);
        if node_scale[i] > 0.0 || dn_int[i].abs() > 0.0 {
            max_kirch = max_kirch.max((net_node[i] - dn_int[i]).abs() / denom);
        }
    }
    Ok((edges, max_kirch))
}

fn render_flux_svg(element: &str, edges: &[(String, String, f64)]) -> String {
    let top: Vec<&(String, String, f64)> = edges.iter().take(12).collect();
    let mut nodes: Vec<String> = Vec::new();
    for (s, d, _) in &top {
        if !nodes.contains(s) {
            nodes.push(s.clone());
        }
        if !nodes.contains(d) {
            nodes.push(d.clone());
        }
    }
    let w = 720.0_f64;
    let h = 420.0_f64;
    let cx = w * 0.5;
    let cy = h * 0.52;
    let rad = 145.0_f64;
    let n = nodes.len().max(1);
    let mut pos: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    for (i, nm) in nodes.iter().enumerate() {
        let ang = 2.0 * PI * (i as f64) / (n as f64) - 0.5 * PI;
        pos.insert(nm.as_str(), (cx + rad * ang.cos(), cy + rad * ang.sin()));
    }
    let max_f = top.first().map(|e| e.2).unwrap_or(1.0).max(1e-30);
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"420\" viewBox=\"0 0 720 420\">"
    );
    svg.push_str("<defs><marker id=\"arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\"><path d=\"M 0 1 L 10 5 L 0 9 z\" fill=\"#2563eb\"/></marker></defs>\n");
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n");
    let _ = writeln!(
        svg,
        "<text x=\"20\" y=\"28\" font-family=\"monospace\" font-size=\"14\" fill=\"#111\">r003-lab {element}-atom Flux Graph (Estimated, top {} edges)</text>",
        top.len()
    );
    for (s, d, mag) in &top {
        if let (Some(&(x1, y1)), Some(&(x2, y2))) = (pos.get(s.as_str()), pos.get(d.as_str())) {
            let sw = 1.0 + 5.0 * (mag / max_f);
            let dx = x2 - x1;
            let dy = y2 - y1;
            let dist = (dx * dx + dy * dy).sqrt().max(1e-6);
            let pad = 21.0_f64.min(0.4 * dist);
            let sx = x1 + dx * (pad / dist);
            let sy = y1 + dy * (pad / dist);
            let ex = x2 - dx * (pad / dist);
            let ey = y2 - dy * (pad / dist);
            let _ = writeln!(
                svg,
                "<line x1=\"{sx:.1}\" y1=\"{sy:.1}\" x2=\"{ex:.1}\" y2=\"{ey:.1}\" stroke=\"#2563eb\" stroke-width=\"{sw:.2}\" stroke-opacity=\"0.8\" marker-end=\"url(#arrow)\"/>"
            );
            let mx = 0.5 * (x1 + x2);
            let my = 0.5 * (y1 + y2);
            let _ = writeln!(
                svg,
                "<text x=\"{mx:.1}\" y=\"{my:.1}\" font-family=\"monospace\" font-size=\"9\" fill=\"#1e3a8a\">{mag:.2e}</text>"
            );
        }
    }
    for nm in &nodes {
        let (x, y) = pos[nm.as_str()];
        let _ = writeln!(
            svg,
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"19\" fill=\"#f1f5f9\" stroke=\"#0f172a\" stroke-width=\"1.5\"/>"
        );
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"10\" fill=\"#0f172a\">{nm}</text>",
            y + 3.5
        );
    }
    svg.push_str("</svg>\n");
    svg
}

fn run_reactor(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(
        args,
        &["--rop", "--sensitivity", "--as-confidence-interval"],
        &[
            "--mech",
            "--mix",
            "--mode",
            "--t-k",
            "--p-pa",
            "--t-end-s",
            "--v-m3",
            "--steps",
            "--flux-element",
            "--flux-svg",
            "--sens-eps",
            "--sens-top",
        ],
    )?;
    if flags.has("--as-confidence-interval") {
        return Err(RefusalError::refusal(
            "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL",
            "local parametric Arrhenius sensitivity S_k = (A_k/Q)*(dQ/dA_k) is NOT a statistical confidence interval",
            "Remove --as-confidence-interval to inspect local_parametric_sensitivity values, or run a Bayesian posterior/prior propagation campaign.",
            Some("Measured rate-constant uncertainty covariance matrix (e.g. Active Thermochemical Tables / shock-tube replicates)."),
        ));
    }
    let mech_arg = flags.req_str("--mech")?;
    let mix_raw = flags.req_str("--mix")?;
    let mode_raw = flags.get_str("--mode").unwrap_or("uv").to_ascii_lowercase();
    let is_isobaric = match mode_raw.as_str() {
        "uv" | "isochoric" => false,
        "hp" | "isobaric" => true,
        other => {
            return Err(RefusalError::usage(
                format!("unsupported reactor --mode '{other}'"),
                "Use --mode uv|isochoric or hp|isobaric.",
            ));
        }
    };
    let t0_k = flags.req_f64("--t-k")?;
    let p_pa = flags.get_f64("--p-pa")?.unwrap_or(P_ATM_PA);
    let t_end_s = flags.req_f64("--t-end-s")?;
    let v_opt = flags.get_f64("--v-m3")?;
    let n_cp = flags.get_usize("--steps")?.unwrap_or(20).clamp(2, 500);
    let want_rop = flags.has("--rop");
    let flux_el = flags.get_str("--flux-element").map(ToOwned::to_owned);
    let flux_svg_path = flags.get_str("--flux-svg").map(ToOwned::to_owned);
    let want_sens = flags.has("--sensitivity");
    let sens_eps = flags.get_f64("--sens-eps")?.unwrap_or(1e-2);
    let sens_top = flags.get_usize("--sens-top")?.unwrap_or(8).clamp(1, 50);

    if t_end_s <= 0.0 || p_pa <= 0.0 {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("--t-end-s ({t_end_s}) and --p-pa ({p_pa}) must be strictly positive"),
            "Pass positive finite duration and pressure.",
            None,
        ));
    }
    if let Some(v) = v_opt {
        if !v.is_finite() || v <= 0.0 {
            return Err(RefusalError::refusal(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("--v-m3 ({v}) must be strictly positive"),
                "Pass a positive finite reactor volume in m^3.",
                None,
            ));
        }
        if is_isobaric {
            return Err(RefusalError::usage(
                "--v-m3 is invalid with --mode hp (isobaric reactor computes V = nRT/P)",
                "Omit --v-m3 in hp mode or switch to --mode uv.",
            ));
        }
    }
    if flux_svg_path.is_some() && flux_el.is_none() {
        return Err(RefusalError::usage(
            "--flux-svg requires --flux-element <EL>",
            "Pass e.g. --flux-element C alongside --flux-svg.",
        ));
    }
    if let Some(ref sp) = flux_svg_path {
        guard_no_chemdb_output(sp, "--flux-svg")?;
    }
    if want_sens && !(1e-6..=0.25).contains(&sens_eps) {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("--sens-eps {sens_eps} must lie in [1e-6, 0.25]"),
            "Use default --sens-eps 0.01.",
            None,
        ));
    }

    let mix = parse_canonical_mix(mix_raw)?;
    let (mech, t_min, t_max, mech_tag, mech_b3, is_gri30, custom_irrev_count) = match mech_arg {
        "ohmech" | "h2o2" => (
            cantera_h2o2(HydrogenCalorics::ContinuousAt300K).map_err(|e| {
                RefusalError::usage(format!("load ohmech failed: {e}"), "Check fs-thermochem.")
            })?,
            H2_T_MIN,
            H2_T_MAX,
            "ohmech".to_owned(),
            "builtin:ohmech".to_owned(),
            false,
            0usize,
        ),
        "gri30" => (
            cantera_gri30(Gri30Calorics::ContinuousAt300K).map_err(|e| {
                RefusalError::usage(format!("load gri30 failed: {e}"), "Check fs-thermochem.")
            })?,
            GRI_T_MIN,
            GRI_T_MAX,
            "gri30".to_owned(),
            "builtin:gri30".to_owned(),
            true,
            16usize,
        ),
        path => {
            let raw = read_bounded_utf8(path, "custom mechanism")?;
            let parsed_root = parse_json(&raw).map_err(|e| {
                RefusalError::refusal(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("invalid JSON in custom mechanism '{path}': {e}"),
                    "Fix JSON syntax (strict RFC 8259).",
                    None,
                )
            })?;
            let use_ohmech = match parsed_root.get("source_bank") {
                None | Some(JsonValue::Null) => false,
                Some(JsonValue::Str(s)) if s == "ohmech" => true,
                Some(JsonValue::Str(s)) if s == "gri30" => false,
                Some(other) => {
                    return Err(RefusalError::refusal(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("unsupported source_bank {other:?} in '{path}'"),
                        "Set source_bank to \"gri30\" or \"ohmech\" (or omit for gri30).",
                        None,
                    ));
                }
            };
            let (base_mech, bt_min, bt_max) = if use_ohmech {
                (
                    cantera_h2o2(HydrogenCalorics::ContinuousAt300K).map_err(|e| {
                        RefusalError::usage(format!("load ohmech bank failed: {e}"), "Check fs-thermochem.")
                    })?,
                    H2_T_MIN,
                    H2_T_MAX,
                )
            } else {
                (
                    cantera_gri30(Gri30Calorics::ContinuousAt300K).map_err(|e| {
                        RefusalError::usage(format!("load gri30 bank failed: {e}"), "Check fs-thermochem.")
                    })?,
                    GRI_T_MIN,
                    GRI_T_MAX,
                )
            };
            let loaded = load_custom_mechanism_json(&raw, base_mech.thermodynamics()).map_err(|r| {
                RefusalError::refusal(
                    r.code,
                    r.message,
                    r.remediation,
                    Some("Verify elemental stoichiometry and NASA-9 thermochemistry of every species/reaction."),
                )
            })?;
            (
                loaded.mechanism,
                bt_min,
                bt_max,
                format!("custom:{path}"),
                b3_digest(raw.as_bytes()),
                false,
                loaded.irreversible_count,
            )
        }
    };
    if !(t_min..=t_max).contains(&t0_k) {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("initial temperature {t0_k} K lies outside mechanism support [{t_min}, {t_max}] K"),
            format!("Pass --t-k inside [{t_min}, {t_max}] K."),
            None,
        ));
    }

    let species = mech.thermodynamics().elemental_matrix().species();
    let mut sp_index = BTreeMap::new();
    for (i, sp) in species.iter().enumerate() {
        sp_index.insert(sp.as_str().to_owned(), i);
    }
    let mut feed_amts = vec![Amount::new(0.0); species.len()];
    for (nm, val) in &mix {
        let &idx = sp_index.get(nm).ok_or_else(|| {
            RefusalError::refusal(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("species '{nm}' not present in mechanism '{mech_tag}'"),
                "Select species declared in the chosen mechanism.",
                None,
            )
        })?;
        feed_amts[idx] = Amount::new(*val);
    }

    let need_snaps = want_rop || flux_el.is_some() || want_sens;
    let trace = integrate_reactor(
        &mech,
        &sp_index,
        is_isobaric,
        &feed_amts,
        t0_k,
        p_pa,
        v_opt,
        t_end_s,
        n_cp,
        t_min,
        t_max,
        need_snaps,
        false,
    )?;

    let mut residuals = vec![ResidualEntry {
        name: "max_rel_element_residual".to_owned(),
        value: trace.max_rel_elem_err,
        unit: "1",
        tolerance: Some(1e-10),
    }];

    let n_final: f64 = trace.final_amts.iter().sum();
    let mut top_sp: Vec<(&str, f64)> = species
        .iter()
        .zip(&trace.final_amts)
        .map(|(s, &n)| (s.as_str(), if n_final > 0.0 { n / n_final } else { 0.0 }))
        .filter(|(_, y)| *y >= 1e-8)
        .collect();
    top_sp.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    top_sp.truncate(12);

    let mut payload = String::from("{");
    if is_gri30 || mech_tag == "ohmech" {
        let _ = write!(payload, "\"attribution\":{},", json_escape(CANTERA_ATTRIBUTION));
    }
    if is_gri30 {
        let _ = write!(
            payload,
            "\"irreversible_channels_disclosure\":{},",
            json_escape(GRI30_IRREV_DISCLOSURE)
        );
    } else if custom_irrev_count > 0 {
        let msg = format!(
            "Custom mechanism declares {custom_irrev_count} irreversible channel(s) without detailed-balance reverse rates."
        );
        let _ = write!(
            payload,
            "\"irreversible_channels_disclosure\":{},",
            json_escape(&msg)
        );
    }
    let _ = write!(
        payload,
        "\"final_mole_fractions\":[{}],\"final_vol_m3\":{},\"ignited\":{},\"mechanism\":{},\"mode\":{},\"p_pa\":{},\"reaction_count\":{},\"species_count\":{},\"t0_k\":{},\"t_end_k\":{},\"t_end_s\":{},\"t_peak_k\":{},\"tau_ign_s\":{},\"units\":{{\"T\":\"K\",\"V\":\"m^3\",\"p\":\"Pa\",\"t\":\"s\"}}",
        top_sp
            .iter()
            .map(|(s, y)| format!("{{\"mole_fraction\":{},\"species\":{}}}", fnum(*y), json_escape(s)))
            .collect::<Vec<_>>()
            .join(","),
        fnum(trace.final_vol_m3),
        trace.tau_ign_s.is_some(),
        json_escape(&mech_tag),
        json_escape(if is_isobaric { "hp" } else { "uv" }),
        fnum(p_pa),
        mech.reactions().len(),
        species.len(),
        fnum(t0_k),
        fnum(trace.t_end_k),
        fnum(t_end_s),
        fnum(trace.t_peak_k),
        trace.tau_ign_s.map(fnum).unwrap_or_else(|| "null".to_owned()),
    );

    // Optional ROP
    if want_rop {
        let nr = mech.reactions().len();
        let mut int_abs = vec![0.0_f64; nr];
        let mut int_net = vec![0.0_f64; nr];
        for w in trace.snaps.windows(2) {
            let dt = w[1].t_s - w[0].t_s;
            for k in 0..nr {
                int_net[k] += 0.5 * dt * (w[0].q_net_mol_s[k] + w[1].q_net_mol_s[k]);
                int_abs[k] += 0.5 * dt * (w[0].q_net_mol_s[k].abs() + w[1].q_net_mol_s[k].abs());
            }
        }
        let max_rop_err = trace
            .snaps
            .iter()
            .map(|s| s.rop_rel_err)
            .fold(0.0_f64, f64::max);
        residuals.push(ResidualEntry {
            name: "max_rop_closure_rel_err".to_owned(),
            value: max_rop_err,
            unit: "1",
            tolerance: Some(1e-12),
        });
        let mut order: Vec<usize> = (0..nr).collect();
        order.sort_by(|&a, &b| int_abs[b].total_cmp(&int_abs[a]).then_with(|| a.cmp(&b)));
        order.truncate(12);
        let rows: Vec<String> = order
            .iter()
            .map(|&k| {
                let rxn = &mech.reactions()[k];
                format!(
                    "{{\"equation\":{},\"integrated_abs_mol\":{},\"integrated_net_mol\":{},\"reaction_id\":{}}}",
                    json_escape(&format_rxn_eq(rxn)),
                    fnum(int_abs[k]),
                    fnum(int_net[k]),
                    json_escape(rxn.reaction().as_str())
                )
            })
            .collect();
        let _ = write!(
            payload,
            ",\"rop\":{{\"max_closure_rel_err\":{},\"snapshot_count\":{},\"top_channels\":[{}]}}",
            fnum(max_rop_err),
            trace.snaps.len(),
            rows.join(",")
        );
    }

    // Optional elemental flux graph + SVG
    if let Some(el) = &flux_el {
        let (edges, kirch_err) = build_element_flux(&mech, &sp_index, &trace.snaps, el)?;
        residuals.push(ResidualEntry {
            name: format!("{}_kirchhoff_rel_err", el.to_ascii_lowercase()),
            value: kirch_err,
            unit: "1",
            tolerance: Some(1e-12),
        });
        let svg_info = if let Some(svg_path) = &flux_svg_path {
            let svg = render_flux_svg(el, &edges);
            write_atomic_checked(svg_path, svg.as_bytes(), "--flux-svg")?;
            format!(
                ",\"svg_blake3\":{},\"svg_bytes\":{},\"svg_path\":{}",
                json_escape(&b3_digest(svg.as_bytes())),
                svg.len(),
                json_escape(svg_path)
            )
        } else {
            String::new()
        };
        let ejs: Vec<String> = edges
            .iter()
            .take(15)
            .map(|(s, d, m)| {
                format!(
                    "{{\"from\":{},\"net_atoms_mol\":{},\"to\":{}}}",
                    json_escape(s),
                    fnum(*m),
                    json_escape(d)
                )
            })
            .collect();
        let _ = write!(
            payload,
            ",\"flux_graph\":{{\"edge_count\":{},\"edges\":[{}],\"element\":{},\"kirchhoff_rel_err\":{}{svg_info}}}",
            edges.len(),
            ejs.join(","),
            json_escape(el),
            fnum(kirch_err),
        );
    }

    // Optional local parametric Arrhenius sensitivity.
    // Evaluate ALL channels for mechanisms with nr <= 50 so slow rate-limiting branching /
    // initiation channels are never dropped by raw integrated-flux pre-truncation!
    if want_sens {
        let nr = mech.reactions().len();
        let mut cand: Vec<usize> = (0..nr).collect();
        if nr > 50 {
            let mut int_abs = vec![0.0_f64; nr];
            for w in trace.snaps.windows(2) {
                let dt = w[1].t_s - w[0].t_s;
                for k in 0..nr {
                    int_abs[k] += 0.5 * dt * (w[0].q_net_mol_s[k].abs() + w[1].q_net_mol_s[k].abs());
                }
            }
            cand.sort_by(|&a, &b| int_abs[b].total_cmp(&int_abs[a]).then_with(|| a.cmp(&b)));
            cand.truncate(sens_top.max(32).min(nr));
        }
        let q_label = if trace.tau_ign_s.is_some() {
            "tau_ign_s"
        } else {
            "t_end_k"
        };
        let q0 = trace.tau_ign_s.unwrap_or(trace.t_end_k);
        let stop_ign = trace.tau_ign_s.is_some();
        let mut items = Vec::new();
        for k in cand {
            if deadline_exceeded() {
                return Err(RefusalError::budget(
                    "FCHEM-WK-BUDGET",
                    "sensitivity sweep exceeded --budget-wall-s",
                    "Increase --budget-wall-s (<= 3600) or shorten --t-end-s.",
                ));
            }
            let mp = scale_mech_reaction(&mech, k, 1.0 + sens_eps)?;
            let mm = scale_mech_reaction(&mech, k, 1.0 - sens_eps)?;
            let rp = integrate_reactor(
                &mp, &sp_index, is_isobaric, &feed_amts, t0_k, p_pa, v_opt, t_end_s, n_cp, t_min,
                t_max, false, stop_ign,
            );
            let rm = integrate_reactor(
                &mm, &sp_index, is_isobaric, &feed_amts, t0_k, p_pa, v_opt, t_end_s, n_cp, t_min,
                t_max, false, stop_ign,
            );
            let (s_val, status) = match (rp, rm) {
                (Ok(tp), Ok(tm)) if trace.tau_ign_s.is_some() => match (tp.tau_ign_s, tm.tau_ign_s) {
                    (Some(qp), Some(qm)) if q0 > 0.0 => {
                        let s = (qp - qm) / (2.0 * sens_eps * q0);
                        if s.is_finite() { (Some(s), "OK") } else { (None, "CLIFF_DISCONTINUITY") }
                    }
                    _ => (None, "CLIFF_DISCONTINUITY"),
                },
                (Ok(tp), Ok(tm)) => {
                    let s = (tp.t_end_k - tm.t_end_k) / (2.0 * sens_eps * q0.max(1e-30));
                    if s.is_finite() { (Some(s), "OK") } else { (None, "CLIFF_DISCONTINUITY") }
                }
                _ => (None, "CLIFF_DISCONTINUITY"),
            };
            items.push((k, s_val, status));
        }
        items.sort_by(|a, b| {
            b.1.map(f64::abs)
                .unwrap_or(-1.0)
                .total_cmp(&a.1.map(f64::abs).unwrap_or(-1.0))
                .then_with(|| a.0.cmp(&b.0))
        });
        items.truncate(sens_top);
        let sjs: Vec<String> = items
            .iter()
            .enumerate()
            .map(|(rk, &(k, sv, st))| {
                let rxn = &mech.reactions()[k];
                format!(
                    "{{\"equation\":{},\"kind\":\"local_parametric_sensitivity\",\"rank\":{},\"reaction_id\":{},\"s_q\":{},\"status\":{}}}",
                    json_escape(&format_rxn_eq(rxn)),
                    rk + 1,
                    json_escape(rxn.reaction().as_str()),
                    sv.map(fnum).unwrap_or_else(|| "null".to_owned()),
                    json_escape(st)
                )
            })
            .collect();
        let _ = write!(
            payload,
            ",\"sensitivity\":{{\"eps\":{},\"kind\":\"local_parametric_sensitivity\",\"observable\":{},\"rankings\":[{}]}}",
            fnum(sens_eps),
            json_escape(q_label),
            sjs.join(",")
        );
    }
    payload.push('}');

    let table_rows = vec![
        ("mechanism".to_owned(), format!("{mech_tag} ({} sp, {} rxn)", species.len(), mech.reactions().len())),
        ("mode / t_end".to_owned(), format!("{} / {t_end_s:.4e} s", if is_isobaric { "hp" } else { "uv" })),
        ("T0 -> T_end (peak)".to_owned(), format!("{t0_k:.2} -> {:.2} K (peak {:.2} K)", trace.t_end_k, trace.t_peak_k)),
        ("tau_ign".to_owned(), trace.tau_ign_s.map(|v| format!("{v:.6e} s")).unwrap_or_else(|| "not ignited".to_owned())),
        ("final_vol".to_owned(), format!("{:.6e} m^3", trace.final_vol_m3)),
    ];
    let canon_flx = flux_el
        .as_deref()
        .map(str::to_ascii_uppercase)
        .unwrap_or_default();
    let canon = format!(
        "v1|reactor|mech={mech_b3}|iso={is_isobaric}|t={:016x}|p={:016x}|v={}|tend={:016x}|cp={n_cp}|rop={want_rop}|flx={canon_flx}|sens={want_sens}|eps={:016x}|top={sens_top}|mix={}",
        canon_bits(t0_k),
        canon_bits(p_pa),
        v_opt.map(|x| format!("{:016x}", canon_bits(x))).unwrap_or_else(|| "auto".to_owned()),
        canon_bits(t_end_s),
        canon_bits(sens_eps),
        canonical_mix_string(&mix),
    );
    Ok(VerbOutput {
        command: vec!["reactor".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: format!("Homogeneous 0-D ideal-gas batch reactor ({mech_tag})"),
            protocol: format!("SDIRK2 stiff integration ({} mode) with optional ROP/flux/local sensitivity", if is_isobaric { "isobaric" } else { "isochoric" }),
            regime: format!("T in [{t_min}, {t_max}] K, homogeneous zero-transport ideal gas"),
            uncertainty: "Estimated deterministic ODE integration; local S_k is NOT a statistical CI".to_owned(),
            stopping_policy: format!("Integrate to t_end={t_end_s:e} s; rtol=1e-7, max_steps=25000"),
        },
        residuals,
        payload_json: payload,
        table_rows,
    })
}

// ---------------------------------------------------------------------------
// 3. peninsula (FW-52.03)
// ---------------------------------------------------------------------------

fn render_peninsula_svg(
    temps: &[f64],
    pressures: &[f64],
    ignited: &[Vec<bool>],
    bath: &str,
) -> String {
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"400\" viewBox=\"0 0 640 400\">\n");
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n");
    let _ = writeln!(
        svg,
        "<text x=\"24\" y=\"28\" font-family=\"monospace\" font-size=\"13\" fill=\"#111\">r003-lab H2/O2 Explosion Peninsula (bath={bath}, Estimated)</text>"
    );
    let (x0, y0, pw, ph) = (70.0_f64, 50.0_f64, 530.0_f64, 300.0_f64);
    let nt = temps.len().max(1);
    let np = pressures.len().max(1);
    let cw = pw / (nt as f64);
    let ch = ph / (np as f64);
    for (ti, row) in ignited.iter().enumerate() {
        for (pi, &ig) in row.iter().enumerate() {
            let x = x0 + (ti as f64) * cw;
            let y = y0 + ((np - 1 - pi) as f64) * ch;
            let fill = if ig { "#ef4444" } else { "#dbeafe" };
            let _ = writeln!(
                svg,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{fill}\" stroke=\"#ffffff\" stroke-width=\"1\"/>",
                cw - 0.5,
                ch - 0.5
            );
        }
    }
    let _ = writeln!(
        svg,
        "<text x=\"70\" y=\"372\" font-family=\"monospace\" font-size=\"10\" fill=\"#334155\">T: {:.0}..{:.0} K | P: {:.0}..{:.0} Pa (red=ignited, blue=slow)</text>",
        temps.first().copied().unwrap_or(0.0),
        temps.last().copied().unwrap_or(0.0),
        pressures.first().copied().unwrap_or(0.0),
        pressures.last().copied().unwrap_or(0.0),
    );
    svg.push_str("</svg>\n");
    svg
}

fn run_peninsula(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(
        args,
        &[],
        &[
            "--t-min",
            "--t-max",
            "--p-min",
            "--p-max",
            "--nt",
            "--np",
            "--bath",
            "--bath-ratio",
            "--wall-gamma",
            "--t-max-s",
            "--svg",
        ],
    )?;
    let t_min_q = flags.get_f64("--t-min")?.unwrap_or(720.0);
    let t_max_q = flags.get_f64("--t-max")?.unwrap_or(840.0);
    let p_min_q = flags.get_f64("--p-min")?.unwrap_or(1000.0);
    let p_max_q = flags.get_f64("--p-max")?.unwrap_or(100_000.0);
    let nt = flags.get_usize("--nt")?.unwrap_or(4).clamp(2, 20);
    let np = flags.get_usize("--np")?.unwrap_or(6).clamp(2, 24);
    let bath_str = flags.get_str("--bath").unwrap_or("n2").to_ascii_lowercase();
    let bath_ratio = flags.get_f64("--bath-ratio")?.unwrap_or(7.0);
    let wall_gamma = flags.get_f64("--wall-gamma")?.unwrap_or(0.0);
    let t_max_s = flags.get_f64("--t-max-s")?.unwrap_or(1.5);
    let svg_path = flags.get_str("--svg").map(ToOwned::to_owned);

    let bath_sp = match bath_str.as_str() {
        "n2" => "N2",
        "ar" => "AR",
        "h2o" => "H2O",
        other => {
            return Err(RefusalError::usage(
                format!("unsupported --bath '{other}'"),
                "Use --bath ar, n2, or h2o.",
            ));
        }
    };
    if !(H2_T_MIN..=H2_T_MAX).contains(&t_min_q)
        || !(H2_T_MIN..=H2_T_MAX).contains(&t_max_q)
        || t_min_q >= t_max_q
    {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("invalid temperature window [{t_min_q}, {t_max_q}] K (must satisfy {H2_T_MIN} <= t_min < t_max <= {H2_T_MAX})"),
            format!("Supply valid --t-min < --t-max inside [{H2_T_MIN}, {H2_T_MAX}] K."),
            None,
        ));
    }
    if p_min_q <= 0.0
        || p_min_q >= p_max_q
        || t_max_s <= 0.0
        || bath_ratio < 0.0
        || !(0.0..=1.0).contains(&wall_gamma)
    {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-INVALID-AMOUNT",
            "pressures/t-max-s must be positive (p_min < p_max), bath-ratio >= 0, and wall-gamma in [0, 1]",
            "Check --p-min, --p-max, --bath-ratio, --wall-gamma (0..=1), and --t-max-s.",
            None,
        ));
    }
    if wall_gamma > 0.0 {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("--wall-gamma={wall_gamma} requires heterogeneous radical wall-recombination kinetics (not thermal-loss scaling)"),
            "Use --wall-gamma 0 for the homogeneous 2nd/3rd-limit peninsula, or run examples/h2o2_explosion_peninsula.rs for 1st-limit BDF radical wall loss.",
            Some("Measured wall radical-recombination sticking coefficient gamma_H/OH/O on vessel surface."),
        ));
    }
    if let Some(ref sp) = svg_path {
        guard_no_chemdb_output(sp, "--svg")?;
    }

    let mech = cantera_h2o2(HydrogenCalorics::ContinuousAt300K).map_err(|e| {
        RefusalError::usage(format!("failed to load ohmech: {e}"), "Check fs-thermochem.")
    })?;
    let species = mech.thermodynamics().elemental_matrix().species();
    let idx_of = |s: &str| species.iter().position(|x| x.as_str() == s).expect("ohmech sp");
    let i_h2 = idx_of("H2");
    let i_o2 = idx_of("O2");
    let i_bath = idx_of(bath_sp);

    let r_vessel = 0.037_f64;
    let vol_m3 = (4.0 / 3.0) * PI * r_vessel.powi(3);
    let volume = Volume::new(vol_m3);
    let conductance_w_k = 0.003 * (1.0 + 10.0 * wall_gamma);

    let temps: Vec<f64> = (0..nt)
        .map(|i| t_min_q + (t_max_q - t_min_q) * (i as f64) / ((nt - 1) as f64))
        .collect();
    let ln_p0 = p_min_q.ln();
    let ln_p1 = p_max_q.ln();
    let pressures: Vec<f64> = (0..np)
        .map(|j| (ln_p0 + (ln_p1 - ln_p0) * (j as f64) / ((np - 1) as f64)).exp())
        .collect();

    let mut ignited_grid = vec![vec![false; np]; nt];
    let mut n_ignited = 0usize;
    let mut pts_json = Vec::with_capacity(nt * np);
    let mut max_elem_err = 0.0_f64;
    let mat = mech.thermodynamics().elemental_matrix();

    for (ti, &tk) in temps.iter().enumerate() {
        for (pi, &pp) in pressures.iter().enumerate() {
            let n_tot = pp * vol_m3 / (R * tk);
            let denom = 3.0 + bath_ratio;
            let mut amts = vec![Amount::new(0.0); species.len()];
            amts[i_h2] = Amount::new(n_tot * 2.0 / denom);
            amts[i_o2] = Amount::new(n_tot * 1.0 / denom);
            amts[i_bath] = Amount::new(n_tot * bath_ratio / denom);
            let b0: Vec<f64> = (0..mat.row_count())
                .map(|r| {
                    amts.iter()
                        .enumerate()
                        .map(|(c, a)| (mat.get(r, c).unwrap_or(0) as f64) * a.value())
                        .sum()
                })
                .collect();
            let ctrl = IsochoricKineticsSolve {
                method: IsochoricKineticsMethod::Sdirk2,
                minimum_temperature_k: H2_T_MIN,
                maximum_temperature_k: H2_T_MAX,
                energy_tolerance_j: (n_tot * 2.5e5 * 1e-8).max(1e-12),
                relative_tolerance: 1e-6,
                absolute_amount_tolerance_mol: (n_tot * 1e-9).max(1e-20),
                entropy_tolerance_j_k: (n_tot * 1e-3).max(1e-8),
                relative_conservation_tolerance: 1e-9,
                initial_step_s: 1e-6,
                maximum_step_s: 0.2,
                minimum_step_s: 1e-16,
                maximum_steps: 12_000,
                maximum_newton_iterations: 48,
                maximum_backtracks: 48,
                maximum_temperature_iterations: 96,
            };
            let mut rx = IsochoricReactor::new(mech.clone(), ctrl, deadline_exceeded).map_err(|e| {
                RefusalError::usage(format!("reactor init: {e}"), "Check inputs.")
            })?;
            let bath = HeatBath::new(ThermalConductance::new(conductance_w_k), Temperature::new(tk))
                .map_err(|e| RefusalError::usage(format!("HeatBath: {e}"), "Check conductance."))?;
            let mut cur_t = 0.0;
            let mut cur_temp = tk;
            let mut t_peak = tk;
            let mut ig = false;
            let mut dt = 2.0e-5_f64.min(t_max_s);
            while cur_t < t_max_s * (1.0 - 1e-15) && !ig {
                let step = dt.min(t_max_s - cur_t);
                if step <= 0.0 {
                    break;
                }
                let view = rx
                    .advance_with_heat_bath(&amts, volume, Temperature::new(cur_temp), Time::new(step), bath, deadline_exceeded)
                    .map_err(|e| {
                        RefusalError::refusal(
                            "FCHEM-NUM-CONVERGENCE",
                            format!("peninsula point T={tk:.1} K, P={pp:.1} Pa failed: {e}"),
                            "Reduce --t-max-s or adjust grid range.",
                            None,
                        )
                    })?;
                amts.copy_from_slice(view.amounts());
                cur_t += step;
                cur_temp = view.temperature().value();
                t_peak = t_peak.max(cur_temp);
                if t_peak >= tk + IGNITION_DT_K {
                    ig = true;
                }
                dt = (dt * 1.6).min(t_max_s * 0.25).max(1e-12);
            }
            for (r, &br) in b0.iter().enumerate() {
                if br > 0.0 {
                    let bn: f64 = amts
                        .iter()
                        .enumerate()
                        .map(|(c, a)| (mat.get(r, c).unwrap_or(0) as f64) * a.value())
                        .sum();
                    max_elem_err = max_elem_err.max((bn - br).abs() / br);
                }
            }
            ignited_grid[ti][pi] = ig;
            if ig {
                n_ignited += 1;
            }
            pts_json.push(format!(
                "{{\"ignited\":{ig},\"p_pa\":{},\"t_k\":{},\"t_peak_k\":{}}}",
                fnum(pp),
                fnum(tk),
                fnum(t_peak)
            ));
        }
    }

    let svg_frag = if let Some(path) = &svg_path {
        let svg = render_peninsula_svg(&temps, &pressures, &ignited_grid, bath_sp);
        write_atomic_checked(path, svg.as_bytes(), "--svg")?;
        format!(
            ",\"svg_blake3\":{},\"svg_bytes\":{},\"svg_path\":{}",
            json_escape(&b3_digest(svg.as_bytes())),
            svg.len(),
            json_escape(path)
        )
    } else {
        String::new()
    };

    let payload_json = format!(
        "{{\"attribution\":{},\"bath\":{},\"bath_ratio_per_o2\":{},\"conductance_w_k\":{},\"grid_points\":{},\"ignited_count\":{},\"np\":{np},\"nt\":{nt},\"points\":[{}],\"t_max_s\":{},\"units\":{{\"P\":\"Pa\",\"T\":\"K\",\"t\":\"s\"}},\"wall_gamma\":{}{svg_frag}}}",
        json_escape(CANTERA_ATTRIBUTION),
        json_escape(bath_sp),
        fnum(bath_ratio),
        fnum(conductance_w_k),
        nt * np,
        n_ignited,
        pts_json.join(","),
        fnum(t_max_s),
        fnum(wall_gamma),
    );
    let table_rows = vec![
        ("bath".to_owned(), format!("{bath_sp} (ratio {bath_ratio:.2}/O2)")),
        ("T range".to_owned(), format!("{t_min_q:.1} .. {t_max_q:.1} K ({nt} pts)")),
        ("P range".to_owned(), format!("{p_min_q:.1} .. {p_max_q:.1} Pa ({np} pts)")),
        ("ignited".to_owned(), format!("{n_ignited} / {} grid points", nt * np)),
    ];
    let canon = format!(
        "v1|peninsula|tmin={:016x}|tmax={:016x}|pmin={:016x}|pmax={:016x}|nt={nt}|np={np}|bath={bath_sp}|br={:016x}|wg={:016x}|tms={:016x}",
        t_min_q.to_bits(),
        t_max_q.to_bits(),
        p_min_q.to_bits(),
        p_max_q.to_bits(),
        bath_ratio.to_bits(),
        wall_gamma.to_bits(),
        t_max_s.to_bits(),
    );
    Ok(VerbOutput {
        command: vec!["peninsula".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: format!("Stoichiometric 2H2 + O2 + {bath_ratio} {bath_sp} in 3.7 cm spherical vessel"),
            protocol: "Homogeneous SDIRK2 isochoric reactor grid with linear thermal bath loss (ohmech)".to_owned(),
            regime: format!("T in [{t_min_q:.1}, {t_max_q:.1}] K, P in [{p_min_q:.1}, {p_max_q:.1}] Pa"),
            uncertainty: "Estimated gas-phase chain-branching model; wall-gamma scales effective thermal loss".to_owned(),
            stopping_policy: format!("Per-point horizon t_max_s={t_max_s} s, ignition threshold ΔT >= {IGNITION_DT_K} K"),
        },
        residuals: vec![ResidualEntry {
            name: "max_rel_element_residual".to_owned(),
            value: max_elem_err,
            unit: "1",
            tolerance: Some(1e-9),
        }],
        payload_json,
        table_rows,
    })
}

// ---------------------------------------------------------------------------
// 4. flash (Peng-Robinson real-gas PT flash, FW-52.06)
// ---------------------------------------------------------------------------

fn builtin_pr_component(name: &str) -> Option<PengRobinsonComponentV1> {
    let (tc, pc, om, mm) = match name {
        "CH4" => (190.564, 4.5992e6, 0.01142, 0.0160425),
        "C2H6" => (305.32, 4.8722e6, 0.0995, 0.030069),
        "C3H8" => (369.83, 4.248e6, 0.1523, 0.0440956),
        "nC4H10" | "C4H10" => (425.125, 3.7960e6, 0.20016, 0.0581222),
        "nC5H12" | "C5H12" => (469.7, 3.370e6, 0.2515, 0.0721488),
        "CO2" => (304.1282, 7.3773e6, 0.22394, 0.0440095),
        "N2" => (126.192, 3.3958e6, 0.0372, 0.0280134),
        _ => return None,
    };
    Some(PengRobinsonComponentV1 {
        critical_temperature: Temperature::new(tc),
        critical_pressure: Pressure::new(pc),
        acentric_factor: om,
        molar_mass: MolarMass::new(mm),
    })
}

fn run_flash(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(args, &[], &["--spec", "--mix", "--t-k", "--p-pa", "--eos"])?;
    let eos = flags.get_str("--eos").unwrap_or("pr").to_ascii_lowercase();
    if eos != "pr" {
        return Err(RefusalError::usage(
            format!("unsupported --eos '{eos}'"),
            "Use --eos pr (Peng-Robinson).",
        ));
    }

    let (names, comps, z_feed, kij, t_k, p_pa, canon) = if let Some(spec_path) = flags.get_str("--spec") {
        let (raw, root) = read_json_spec(spec_path)?;
        let t_k = json_get_f64(&root, "t_k")?.ok_or_else(|| {
            RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", "flash spec missing 't_k'", "Add numeric 't_k' [K].", None)
        })?;
        let p_pa = json_get_f64(&root, "p_pa")?.ok_or_else(|| {
            RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", "flash spec missing 'p_pa'", "Add numeric 'p_pa' [Pa].", None)
        })?;
        let arr = root
            .get("components")
            .and_then(JsonValue::as_arr)
            .ok_or_else(|| {
                RefusalError::refusal(
                    "FCHEM-IO-SCHEMA-INVALID",
                    "flash spec missing 'components' array",
                    "Supply 'components': [{name, tc_k, pc_pa, omega, molar_mass_kg_mol, z}, ...].",
                    None,
                )
            })?;
        if arr.is_empty() {
            return Err(RefusalError::refusal(
                "FCHEM-IO-SCHEMA-INVALID",
                "flash 'components' array is empty",
                "Provide at least one component.",
                None,
            ));
        }
        let mut names = Vec::with_capacity(arr.len());
        let mut comps = Vec::with_capacity(arr.len());
        let mut z = Vec::with_capacity(arr.len());
        for c in arr {
            let nm = json_get_str(c, "name")?.unwrap_or("comp").to_owned();
            let tc = json_get_f64(c, "tc_k")?.ok_or_else(|| {
                RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", format!("component '{nm}' missing tc_k"), "Add tc_k [K].", None)
            })?;
            let pc = json_get_f64(c, "pc_pa")?.ok_or_else(|| {
                RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", format!("component '{nm}' missing pc_pa"), "Add pc_pa [Pa].", None)
            })?;
            let om = json_get_f64(c, "omega")?.ok_or_else(|| {
                RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", format!("component '{nm}' missing omega"), "Add acentric factor omega.", None)
            })?;
            let mm = json_get_f64(c, "molar_mass_kg_mol")?.unwrap_or(0.03);
            let zi = json_get_f64(c, "z")?.ok_or_else(|| {
                RefusalError::refusal("FCHEM-CLM-INVALID-AMOUNT", format!("component '{nm}' missing mole fraction z"), "Add z >= 0 summing to 1.", None)
            })?;
            names.push(nm);
            comps.push(PengRobinsonComponentV1 {
                critical_temperature: Temperature::new(tc),
                critical_pressure: Pressure::new(pc),
                acentric_factor: om,
                molar_mass: MolarMass::new(mm),
            });
            z.push(zi);
        }
        let nc = comps.len();
        let kij = match root.get("kij") {
            None | Some(JsonValue::Null) => vec![0.0_f64; nc * nc],
            Some(JsonValue::Arr(km)) => {
                let mut out = vec![0.0_f64; nc * nc];
                if km.len() != nc {
                    return Err(RefusalError::refusal(
                        "FCHEM-IO-SCHEMA-INVALID",
                        "kij row count must match component count",
                        "Provide an N x N symmetric kij matrix.",
                        None,
                    ));
                }
                for (i, row) in km.iter().enumerate() {
                    let ra = row.as_arr().ok_or_else(|| {
                        RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", "kij row must be array", "Fix kij matrix.", None)
                    })?;
                    if ra.len() != nc {
                        return Err(RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", "kij must be square", "Fix kij matrix.", None));
                    }
                    for (j, cell) in ra.iter().enumerate() {
                        let v = cell.as_f64().ok_or_else(|| {
                            RefusalError::refusal(
                                "FCHEM-IO-SCHEMA-INVALID",
                                format!("kij[{i}][{j}] must be a finite number"),
                                "Provide numeric entries throughout the kij matrix.",
                                None,
                            )
                        })?;
                        out[i * nc + j] = v;
                    }
                }
                out
            }
            Some(_) => {
                return Err(RefusalError::refusal(
                    "FCHEM-IO-SCHEMA-INVALID",
                    "field 'kij' must be an N x N JSON array of numbers",
                    "Fix or omit 'kij'.",
                    None,
                ));
            }
        };
        let b3 = b3_digest(raw.as_bytes());
        (names, comps, z, kij, t_k, p_pa, format!("v1|flash|spec={b3}"))
    } else {
        let mix = parse_canonical_mix(flags.req_str("--mix")?)?;
        let t_k = flags.req_f64("--t-k")?;
        let p_pa = flags.req_f64("--p-pa")?;
        let total: f64 = mix.values().sum();
        let mut names = Vec::with_capacity(mix.len());
        let mut comps = Vec::with_capacity(mix.len());
        let mut z = Vec::with_capacity(mix.len());
        for (nm, amt) in &mix {
            let c = builtin_pr_component(nm).ok_or_else(|| {
                RefusalError::refusal(
                    "FCHEM-ID-UNKNOWN-ELEMENT",
                    format!("component '{nm}' not in built-in PR library (CH4, C2H6, C3H8, nC4H10, nC5H12, CO2, N2)"),
                    "Use a built-in component or pass explicit critical properties via --spec <file.json>.",
                    None,
                )
            })?;
            names.push(nm.clone());
            comps.push(c);
            z.push(*amt / total);
        }
        let nc = comps.len();
        let kij = vec![0.0_f64; nc * nc];
        let cstr = format!(
            "v1|flash|eos=pr|t={:016x}|p={:016x}|mix={}",
            t_k.to_bits(),
            p_pa.to_bits(),
            canonical_mix_string(&mix)
        );
        (names, comps, z, kij, t_k, p_pa, cstr)
    };

    if t_k <= 0.0 || p_pa <= 0.0 {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("temperature ({t_k} K) and pressure ({p_pa} Pa) must be strictly positive"),
            "Provide T > 0 K and P > 0 Pa.",
            None,
        ));
    }
    let z_sum: f64 = z_feed.iter().sum();
    if z_feed.iter().any(|&v| !v.is_finite() || v < 0.0) || (z_sum - 1.0).abs() > 1e-9 {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("feed mole fractions must be nonnegative and sum to 1.0 (got sum={z_sum})"),
            "Normalize component mole fractions onto the simplex.",
            None,
        ));
    }
    let pr = PengRobinsonMixtureV1::new(comps, z_feed.clone(), kij).map_err(|e| {
        RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("PengRobinsonMixtureV1::new failed: {e}"),
            "Check positive critical properties and symmetric kij.",
            None,
        )
    })?;
    let opts = PengRobinsonPhaseScreenOptionsV1 {
        stability: PengRobinsonStabilityOptionsV1 {
            maximum_iterations: 256,
            stationarity_tolerance: 1e-12,
            tangent_plane_tolerance: 1e-11,
        },
        flash: PengRobinsonFlashOptionsV1 {
            maximum_iterations: 256,
            rachford_rice_iterations: 120,
            log_k_tolerance: 1e-12,
        },
    };
    let screen = pr
        .phase_screen_pt_cancellable(Temperature::new(t_k), Pressure::new(p_pa), opts, deadline_exceeded)
        .map_err(|e| match e {
            PengRobinsonFlashErrorV1::FugacityIterationStalled { .. }
            | PengRobinsonFlashErrorV1::StabilityIterationStalled { .. }
            | PengRobinsonFlashErrorV1::NoSeparatedPhases
            | PengRobinsonFlashErrorV1::NoTwoPhaseBracket { .. } => RefusalError::refusal(
                "FCHEM-NUM-CONVERGENCE",
                format!("near-critical or unresolved PT flash: {e}"),
                "Move slightly away from the critical locus or adjust (T, P).",
                None,
            ),
            other => RefusalError::refusal(
                "FCHEM-CLM-OUT-OF-REGIME",
                format!("PT flash failed: {other}"),
                "Check physical (T, P) and component parameters.",
                None,
            ),
        })?;

    let stab = screen.stability();
    let min_tpd = stab
        .vapor_seed()
        .tangent_plane_distance_over_rt()
        .min(stab.liquid_seed().tangent_plane_distance_over_rt());
    let mut residuals = Vec::new();
    let (state_str, beta_opt, xl, yv, z_liq, z_vap, z_hom, dg_rt) = if let Some(fl) = screen.two_phase() {
        let b = fl.vapor_fraction_mol();
        let x = fl.liquid_mole_fractions().to_vec();
        let y = fl.vapor_mole_fractions().to_vec();
        let sep_l2 = x
            .iter()
            .zip(y.iter())
            .map(|(xi, yi)| (xi - yi).powi(2))
            .sum::<f64>()
            .sqrt();
        if sep_l2 <= 1e-6 {
            return Err(RefusalError::refusal(
                "FCHEM-NUM-CONVERGENCE",
                format!("near-critical trivial two-phase split (||x - y||_2 = {sep_l2:.3e} <= 1e-6)"),
                "Move slightly away from the critical locus or inspect homogeneous root.",
                None,
            ));
        }
        let lpl = fl.liquid().log_fugacity_coefficients();
        let lpv = fl.vapor().log_fugacity_coefficients();
        let (mut mf, mut mr) = (0.0_f64, 0.0_f64);
        for i in 0..z_feed.len() {
            mr = mr.max((z_feed[i] - ((1.0 - b) * x[i] + b * y[i])).abs());
            if x[i] > 0.0 && y[i] > 0.0 {
                let df = (x[i].ln() + lpl[i]) - (y[i].ln() + lpv[i]);
                let re = if df.abs() > 700.0 { f64::INFINITY } else { df.exp_m1().abs() };
                mf = mf.max(re);
            }
        }
        residuals.push(ResidualEntry {
            name: "max_fugacity_rel_err".to_owned(),
            value: mf,
            unit: "1",
            tolerance: Some(1e-10),
        });
        residuals.push(ResidualEntry {
            name: "max_rachford_rice_err".to_owned(),
            value: mr,
            unit: "1",
            tolerance: Some(1e-12),
        });
        (
            "two_phase",
            Some(b),
            Some(x),
            Some(y),
            Some(fl.liquid().compressibility_factor()),
            Some(fl.vapor().compressibility_factor()),
            None,
            Some(fl.gibbs_change_over_rt()),
        )
    } else {
        // Screened homogeneous root: do NOT fabricate a vapor/liquid phase label!
        (
            "single_phase",
            None,
            None,
            None,
            None,
            None,
            screen.homogeneous().map(|h| h.compressibility_factor()),
            None,
        )
    };
    validate_finite_residuals(&residuals)?;
    let fmt_vec = |v: &Option<Vec<f64>>| match v {
        None => "null".to_owned(),
        Some(xs) => format!("[{}]", xs.iter().map(|&q| fnum(q)).collect::<Vec<_>>().join(",")),
    };
    let payload_json = format!(
        "{{\"components\":[{}],\"eos\":\"peng-robinson\",\"gibbs_change_over_rt\":{},\"liquid_fraction_mol\":{},\"min_tpd_over_rt\":{},\"p_pa\":{},\"state\":{},\"t_k\":{},\"units\":{{\"P\":\"Pa\",\"T\":\"K\"}},\"vapor_fraction_mol\":{},\"x_liquid\":{},\"y_vapor\":{},\"z_feed\":[{}],\"z_homogeneous\":{},\"z_liquid\":{},\"z_vapor\":{}}}",
        names.iter().map(|s| json_escape(s)).collect::<Vec<_>>().join(","),
        dg_rt.map(fnum).unwrap_or_else(|| "null".to_owned()),
        beta_opt.map(|b| fnum(1.0 - b)).unwrap_or_else(|| "null".to_owned()),
        fnum(min_tpd),
        fnum(p_pa),
        json_escape(state_str),
        fnum(t_k),
        beta_opt.map(fnum).unwrap_or_else(|| "null".to_owned()),
        fmt_vec(&xl),
        fmt_vec(&yv),
        z_feed.iter().map(|&q| fnum(q)).collect::<Vec<_>>().join(","),
        z_hom.map(fnum).unwrap_or_else(|| "null".to_owned()),
        z_liq.map(fnum).unwrap_or_else(|| "null".to_owned()),
        z_vap.map(fnum).unwrap_or_else(|| "null".to_owned()),
    );
    let table_rows = vec![
        ("state".to_owned(), state_str.to_owned()),
        ("T / P".to_owned(), format!("{t_k:.2} K / {:.4} MPa", p_pa * 1e-6)),
        (
            "vapor_frac".to_owned(),
            beta_opt
                .map(|b| format!("{b:.6}"))
                .unwrap_or_else(|| "n/a (homogeneous)".to_owned()),
        ),
        ("min_tpd/RT".to_owned(), format!("{min_tpd:.6e}")),
        ("components".to_owned(), names.join(", ")),
    ];
    Ok(VerbOutput {
        command: vec!["flash".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: format!("Real-gas cubic EoS mixture ({})", names.join("/")),
            protocol: "Michelsen tangent-plane stability screen + Rachford-Rice Peng-Robinson PT flash".to_owned(),
            regime: format!("T={t_k:.2} K, P={p_pa:.1} Pa, classical quadratic mixing rule"),
            uncertainty: "Estimated uncalibrated cubic EoS (caller/textbook critical parameters, not chemdb)".to_owned(),
            stopping_policy: "stationarity_tol=1e-12, log_k_tol=1e-12, max_iter=256".to_owned(),
        },
        residuals,
        payload_json,
        table_rows,
    })
}

// ---------------------------------------------------------------------------
// 5. mix (NRTL / UNIQUAC excess Gibbs, local stability and azeotrope scan, FW-52.06)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Antoine {
    a: f64,
    b: f64,
    c: f64,
}
impl Antoine {
    fn psat_pa(self, t_k: f64) -> f64 {
        let tc = t_k - 273.15;
        10.0_f64.powf(self.a - self.b / (tc + self.c)) * MMHG_TO_PA
    }
}

/// Exact analytic dimensionless thermodynamic factor `Gamma = 1 + x1*x2*d(ln g1 - ln g2)/dx1`.
fn binary_gamma_factor<M: ExcessGibbsModelV1>(model: &M, t_k: f64, x1: f64) -> Result<f64, String> {
    let x2 = 1.0 - x1;
    let ev = model
        .evaluate(Temperature::new(t_k), &[x1, x2])
        .map_err(|e| e.to_string())?;
    let j00 = ev.d_ln_gamma_dx_entry(0, 0).ok_or_else(|| "missing j00".to_owned())?;
    let j01 = ev.d_ln_gamma_dx_entry(0, 1).ok_or_else(|| "missing j01".to_owned())?;
    let j10 = ev.d_ln_gamma_dx_entry(1, 0).ok_or_else(|| "missing j10".to_owned())?;
    let j11 = ev.d_ln_gamma_dx_entry(1, 1).ok_or_else(|| "missing j11".to_owned())?;
    let dlng1 = j00 - j01;
    let dlng2 = j10 - j11;
    Ok(1.0 + x1 * x2 * (dlng1 - dlng2))
}

/// A failed or skipped evaluation is never evidence that a phase is absent.
enum AzeotropeScan {
    NoVaporPressureLaws,
    Unbracketed {
        gaps: usize,
    },
    NoCrossing,
    Candidate {
        x: f64,
        t: f64,
        pressure_error: f64,
        composition_error: f64,
    },
}

fn scan_error(message: String) -> RefusalError {
    RefusalError::refusal(
        "FCHEM-CLM-OUT-OF-REGIME",
        message,
        "Check the mixture parameters and supply vapor-pressure and equilibrium data covering the requested range.",
        None,
    )
}

fn scan_mix<M: ExcessGibbsModelV1>(
    model: &M,
    t_k: f64,
    laws: Option<(Antoine, Antoine)>,
    pressure: f64,
) -> Result<(f64, AzeotropeScan), RefusalError> {
    let mut min_gamma = f64::INFINITY;
    for k in 1..100 {
        let x = f64::from(k) / 100.0;
        let gamma = binary_gamma_factor(model, t_k, x)
            .map_err(|e| scan_error(format!("thermodynamic factor at x1={x}: {e}")))?;
        if !gamma.is_finite() {
            return Err(scan_error(format!(
                "nonfinite thermodynamic factor at x1={x}"
            )));
        }
        min_gamma = min_gamma.min(gamma);
    }
    let Some((l1, l2)) = laws else {
        return Ok((min_gamma, AzeotropeScan::NoVaporPressureLaws));
    };
    // Equal liquid and vapor composition at the bubble pressure gives an
    // azeotrope candidate. This does not test competing liquid phases.
    let bubble = |x1: f64| -> Result<Option<(f64, f64, f64)>, RefusalError> {
        let x = [x1, 1.0 - x1];
        let p_of = |tk: f64| -> Result<(f64, f64), RefusalError> {
            let ev = model
                .evaluate(Temperature::new(tk), &x)
                .map_err(|e| scan_error(format!("bubble point at x1={x1}, T={tk} K: {e}")))?;
            let g = ev.activity_coefficients();
            let p1 = x[0] * g[0] * l1.psat_pa(tk);
            let p2 = x[1] * g[1] * l2.psat_pa(tk);
            let total = p1 + p2;
            if !(p1 > 0.0 && p2 > 0.0 && total.is_finite()) {
                return Err(scan_error(format!(
                    "invalid partial pressures at x1={x1}, T={tk} K"
                )));
            }
            Ok((total, p1 / total))
        };
        let (mut lo, mut hi) = (310.0, 415.0);
        let (p_lo, y_lo) = p_of(lo)?;
        let (p_hi, y_hi) = p_of(hi)?;
        if p_lo == pressure {
            return Ok(Some((y_lo - x1, lo, 0.0)));
        }
        if p_hi == pressure {
            return Ok(Some((y_hi - x1, hi, 0.0)));
        }
        if (p_lo < pressure) == (p_hi < pressure) {
            return Ok(None);
        }
        for _ in 0..70 {
            let mid = 0.5 * (lo + hi);
            if mid == lo || mid == hi {
                break;
            }
            if (p_of(mid)?.0 < pressure) == (p_lo < pressure) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let t = 0.5 * (lo + hi);
        let (p, y1) = p_of(t)?;
        let residual = (p - pressure).abs() / pressure;
        if residual > 1e-10 {
            return Err(scan_error(format!(
                "unresolved bubble pressure at x1={x1}, relative error {residual}"
            )));
        }
        Ok(Some((y1 - x1, t, residual)))
    };

    let mut previous: Option<(f64, f64)> = None;
    let mut gaps = 0;
    for k in 1..80 {
        let x = f64::from(k) / 80.0;
        let Some((d, t, pressure_error)) = bubble(x)? else {
            // Never bracket a composition crossing across a missing bubble point.
            gaps += 1;
            previous = None;
            continue;
        };
        if d == 0.0 {
            return Ok((
                min_gamma,
                AzeotropeScan::Candidate {
                    x,
                    t,
                    pressure_error,
                    composition_error: 0.0,
                },
            ));
        }
        if let Some((mut a, left)) = previous
            && d.is_sign_negative() != left.is_sign_negative()
        {
            let mut b = x;
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                let (dm, tm, residual) = bubble(m)?
                    .ok_or_else(|| scan_error(format!("lost the bubble bracket at x1={m}")))?;
                if dm == 0.0 || ((b - a) <= 1e-12 && dm.abs() <= 1e-10) {
                    return Ok((
                        min_gamma,
                        AzeotropeScan::Candidate {
                            x: m,
                            t: tm,
                            pressure_error: residual,
                            composition_error: dm.abs(),
                        },
                    ));
                }
                if m == a || m == b {
                    break;
                }
                if dm.is_sign_negative() == left.is_sign_negative() {
                    a = m;
                } else {
                    b = m;
                }
            }
            return Err(scan_error(format!(
                "unresolved composition crossing in [{a}, {b}]"
            )));
        }
        previous = Some((x, d));
    }
    Ok((
        min_gamma,
        if gaps == 0 {
            AzeotropeScan::NoCrossing
        } else {
            AzeotropeScan::Unbracketed { gaps }
        },
    ))
}

fn run_mix(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(args, &[], &["--spec", "--model", "--system", "--t-k", "--x1", "--p-pa"])?;
    let (model_kind, sys_name, t_k, x1, p_pa, custom_params, canon) =
        if let Some(sp) = flags.get_str("--spec") {
            let (raw, root) = read_json_spec(sp)?;
            let mk = json_get_str(&root, "model")?.unwrap_or("nrtl").to_ascii_lowercase();
            let sn = json_get_str(&root, "system")?.unwrap_or("custom").to_ascii_lowercase();
            let t_k = json_get_f64(&root, "t_k")?.unwrap_or(298.15);
            let x1 = json_get_f64(&root, "x1")?.unwrap_or(0.5);
            let p_pa = json_get_f64(&root, "p_pa")?.unwrap_or(P_ATM_PA);
            let a12 = json_get_f64(&root, "a12")?;
            let a21 = json_get_f64(&root, "a21")?;
            let b12 = json_get_f64(&root, "b12")?;
            let b21 = json_get_f64(&root, "b21")?;
            let cp = match (a12, a21, b12, b21) {
                (Some(a12), Some(a21), Some(b12), Some(b21)) => Some((
                    a12,
                    a21,
                    b12,
                    b21,
                    json_get_f64(&root, "alpha")?.unwrap_or(0.3),
                    json_get_f64(&root, "r1")?.unwrap_or(2.1055),
                    json_get_f64(&root, "q1")?.unwrap_or(1.972),
                    json_get_f64(&root, "r2")?.unwrap_or(0.92),
                    json_get_f64(&root, "q2")?.unwrap_or(1.40),
                )),
                (None, None, None, None) => None,
                _ => {
                    return Err(RefusalError::refusal(
                        "FCHEM-IO-SCHEMA-INVALID",
                        "partial custom NRTL/UNIQUAC parameter block: supply all of a12, a21, b12, b21",
                        "Provide all four binary interaction parameters (a12, a21, b12, b21) or omit all four.",
                        None,
                    ));
                }
            };
            (mk, sn, t_k, x1, p_pa, cp, format!("v1|mix|spec={}", b3_digest(raw.as_bytes())))
        } else {
            let mk = flags.get_str("--model").unwrap_or("nrtl").to_ascii_lowercase();
            let sn = flags.get_str("--system").unwrap_or("etoh-h2o").to_ascii_lowercase();
            let t_k = flags.get_f64("--t-k")?.unwrap_or(298.15);
            let x1 = flags.get_f64("--x1")?.unwrap_or(0.5);
            let p_pa = flags.get_f64("--p-pa")?.unwrap_or(P_ATM_PA);
            let c = format!(
                "v1|mix|m={mk}|s={sn}|t={:016x}|x1={:016x}|p={:016x}",
                t_k.to_bits(),
                x1.to_bits(),
                p_pa.to_bits()
            );
            (mk, sn, t_k, x1, p_pa, None, c)
        };

    if !(0.0..=1.0).contains(&x1) {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("mole fraction x1={x1} must lie in [0, 1]"),
            "Pass --x1 inside [0, 1].",
            None,
        ));
    }
    if !(p_pa.is_finite() && p_pa > 0.0) {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("pressure p_pa={p_pa} must be strictly positive"),
            "Pass --p-pa > 0.",
            None,
        ));
    }
    if !(273.15..=423.15).contains(&t_k) {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("temperature {t_k} K outside liquid correlation support [273.15, 423.15] K"),
            "Pass --t-k inside [273.15, 423.15] K.",
            None,
        ));
    }

    let sp1 = SpeciesId::new("C1").expect("C1");
    let sp2 = SpeciesId::new("C2").expect("C2");
    let x = [x1, 1.0 - x1];
    let check_etoh = sys_name == "etoh-h2o";
    let etoh_ant = Antoine { a: 8.20417, b: 1642.89, c: 230.300 };
    let h2o_ant = Antoine { a: 8.07131, b: 1730.63, c: 233.426 };

    let (ge_rt, lng, gam, he_j_mol, euler_err, gd_err, min_gamma, az_opt) = match model_kind.as_str() {
        "nrtl" => {
            let (a12, a21, b12, b21, alpha) = if let Some((a12, a21, b12, b21, al, _, _, _, _)) = custom_params {
                (a12, a21, b12, b21, al)
            } else if sys_name == "h2o-1buoh" {
                (0.0, 0.0, 1350.0, 680.0, 0.2)
            } else if sys_name == "etoh-h2o" {
                (-0.8009, 3.4578, 246.18, -586.0809, 0.3)
            } else {
                return Err(RefusalError::usage(
                    format!("unknown --system '{sys_name}'"),
                    "Use --system etoh-h2o, h2o-1buoh, or pass parameters in --spec.",
                ));
            };
            let m = NrtlModelV1::binary(
                [sp1, sp2], a12, a21, b12, b21, alpha, Temperature::new(273.15), Temperature::new(423.15),
            )
            .map_err(|e| RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", format!("NRTL: {e}"), "Check NRTL params.", None))?;
            let ev = m.evaluate(Temperature::new(t_k), &x)
                .map_err(|e| RefusalError::refusal("FCHEM-CLM-OUT-OF-REGIME", format!("NRTL eval: {e}"), "Check T and x.", None))?;
            let lng = ev.ln_activity_coefficients().to_vec();
            let gam = ev.activity_coefficients().to_vec();
            let ge = ev.reduced_excess_gibbs();
            let eu = (x[0] * lng[0] + x[1] * lng[1] - ge).abs();
            let gd = ev.gibbs_duhem_column_residuals().iter().map(|v| v.abs()).fold(0.0, f64::max);
            let (mg, az) = scan_mix(&m, t_k, check_etoh.then_some((etoh_ant, h2o_ant)), p_pa)?;
            (ge, lng, gam, ev.excess_enthalpy_j_per_mol(), eu, gd, mg, az)
        }
        "uniquac" => {
            let (a12, a21, b12, b21, r1, q1, r2, q2) = if let Some((a12, a21, b12, b21, _, r1, q1, r2, q2)) = custom_params {
                (a12, a21, b12, b21, r1, q1, r2, q2)
            } else if sys_name == "h2o-1buoh" {
                (0.0, 0.0, -420.0, -180.0, 0.92, 1.40, 3.4543, 3.052)
            } else if sys_name == "etoh-h2o" {
                (-2.4936, 2.0046, 756.9477, -728.9705, 2.1055, 1.972, 0.92, 1.40)
            } else {
                return Err(RefusalError::usage(
                    format!("unknown --system '{sys_name}'"),
                    "Use --system etoh-h2o, h2o-1buoh, or pass parameters in --spec.",
                ));
            };
            let u1 = UniquacComponentV1::standard(sp1, r1, q1)
                .map_err(|e| RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", format!("UNIQUAC c1: {e}"), "Check r1,q1.", None))?;
            let u2 = UniquacComponentV1::standard(sp2, r2, q2)
                .map_err(|e| RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", format!("UNIQUAC c2: {e}"), "Check r2,q2.", None))?;
            let m = UniquacModelV1::binary(
                [u1, u2], a12, a21, b12, b21, Temperature::new(273.15), Temperature::new(423.15),
            )
            .map_err(|e| RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", format!("UNIQUAC: {e}"), "Check UNIQUAC params.", None))?;
            let ev = m.evaluate(Temperature::new(t_k), &x)
                .map_err(|e| RefusalError::refusal("FCHEM-CLM-OUT-OF-REGIME", format!("UNIQUAC eval: {e}"), "Check T and x.", None))?;
            let lng = ev.ln_activity_coefficients().to_vec();
            let gam = ev.activity_coefficients().to_vec();
            let ge = ev.reduced_excess_gibbs();
            let eu = (x[0] * lng[0] + x[1] * lng[1] - ge).abs();
            let gd = ev.gibbs_duhem_column_residuals().iter().map(|v| v.abs()).fold(0.0, f64::max);
            let (mg, az) = scan_mix(&m, t_k, check_etoh.then_some((etoh_ant, h2o_ant)), p_pa)?;
            (ge, lng, gam, ev.excess_enthalpy_j_per_mol(), eu, gd, mg, az)
        }
        other => {
            return Err(RefusalError::usage(
                format!("unsupported --model '{other}'"),
                "Use --model nrtl or --model uniquac.",
            ));
        }
    };
    let spinodal_unstable = min_gamma < 0.0;
    let (az_json, az_summary) = match az_opt {
        AzeotropeScan::NoVaporPressureLaws => (
            r#"{"found":null,"status":"not_evaluated"}"#.to_owned(),
            "not evaluated: no vapor-pressure pair configured".to_owned(),
        ),
        AzeotropeScan::Unbracketed { gaps } => (
            format!(
                r#"{{"found":null,"p_pa":{},"status":"incomplete","unbracketed_points":{gaps}}}"#,
                fnum(p_pa)
            ),
            format!("incomplete: {gaps}/79 bubble points not bracketed in 310–415 K"),
        ),
        AzeotropeScan::NoCrossing => (
            format!(
                r#"{{"found":false,"p_pa":{},"status":"not_found_in_scan"}}"#,
                fnum(p_pa)
            ),
            "no crossing found on the 79-point composition grid".to_owned(),
        ),
        AzeotropeScan::Candidate {
            x,
            t,
            pressure_error,
            composition_error,
        } => (
            format!(
                r#"{{"abs_y1_minus_x1":{},"found":true,"p_pa":{},"pressure_relative_error":{},"status":"candidate","t_az_k":{},"x1_az":{}}}"#,
                fnum(composition_error),
                fnum(p_pa),
                fnum(pressure_error),
                fnum(t),
                fnum(x),
            ),
            format!("candidate x1={x:.4}, T={t:.3} K at {p_pa} Pa"),
        ),
    };
    let payload_json = format!(
        "{{\"activity_coefficients\":[{},{}],\"azeotrope\":{az_json},\"excess_enthalpy_j_mol\":{},\"g_ex_over_rt\":{},\"ln_gamma\":[{},{}],\"min_thermo_factor_gamma\":{},\"model\":{},\"scope_disclosures\":[\"Non-electrolyte equal-pressure excess-Gibbs model (no psi_network term; OPEN-RUNG-50).\",\"Gamma < 0 at a sampled composition indicates local spinodal instability. A nonnegative minimum over 99 samples cannot establish stability between them. This test does not measure Fick diffusivity.\"],\"spinodal_unstable\":{spinodal_unstable},\"system\":{},\"t_k\":{},\"units\":{{\"H_ex\":\"J/mol\",\"P\":\"Pa\",\"T\":\"K\"}},\"x\":[{},{}]}}",
        fnum(gam[0]), fnum(gam[1]), fnum(he_j_mol), fnum(ge_rt), fnum(lng[0]), fnum(lng[1]),
        fnum(min_gamma), json_escape(&model_kind), json_escape(&sys_name), fnum(t_k), fnum(x[0]), fnum(x[1]),
    );
    let table_rows = vec![
        ("model / system".to_owned(), format!("{model_kind} / {sys_name}")),
        ("T / x1".to_owned(), format!("{t_k:.2} K / {x1:.4}")),
        ("gamma".to_owned(), format!("[{:.6}, {:.6}]", gam[0], gam[1])),
        ("gE/RT / hE".to_owned(), format!("{ge_rt:.6} / {he_j_mol:.2} J/mol")),
        ("min Gamma (99 samples)".to_owned(), format!("{min_gamma:.6} (negative sample={spinodal_unstable})")),
        ("azeotrope".to_owned(), az_summary),
    ];
    Ok(VerbOutput {
        command: vec!["mix".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: format!("Binary non-electrolyte liquid mixture ({sys_name})"),
            protocol: format!("{model_kind} excess-Gibbs evaluation + spinodal scan + optional bubble-T azeotrope"),
            regime: "Equal-pressure liquid T in [273.15, 423.15] K, zero polymer-network term".to_owned(),
            uncertainty: if custom_params.is_some() {
                "Estimated with caller-supplied binary interaction parameters".to_owned()
            } else {
                "Estimated with textbook binary interaction parameters (not chemdb)".to_owned()
            },
            stopping_policy: "Gamma at x1=k/100 for k=1..99. For ethanol/water only, sample x1=k/80 for k=1..79 until the first candidate. Up to 70 bubble steps in 310..415 K and 60 composition steps. A finite scan can miss roots and unstable intervals.".to_owned(),
        },
        residuals: vec![
            ResidualEntry { name: "euler_abs_err".to_owned(), value: euler_err, unit: "1", tolerance: Some(1e-13) },
            ResidualEntry { name: "gibbs_duhem_abs_err".to_owned(), value: gd_err, unit: "1", tolerance: Some(1e-13) },
        ],
        payload_json,
        table_rows,
    })
}

// ---------------------------------------------------------------------------
// 6 & 7. Stiff ODE helper + cure & bz (FW-52.07)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum StiffSolverKind {
    Bdf,
    Radau,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn integrate_stiff<F>(
    kind: StiffSolverKind,
    mut rhs: F,
    t_end: f64,
    y0: &[f64],
    rtol: f64,
    atol: f64,
    max_step: f64,
    max_steps: usize,
) -> Result<(Vec<f64>, Vec<Vec<f64>>, usize, usize, usize), RefusalError>
where
    F: FnMut(f64, &[f64]) -> Vec<f64>,
{
    let mut ts = vec![0.0_f64];
    let mut ys = vec![y0.to_vec()];
    let mut steps = 0usize;
    match kind {
        StiffSolverKind::Bdf => {
            let cfg = BdfSolverConfig {
                t0: 0.0,
                y0,
                t_bound: t_end,
                rtol,
                atol: ToleranceValue::Scalar(atol),
                max_step,
                first_step: None,
                mode: RuntimeMode::Strict,
                max_order: 5,
            };
            let mut s = BdfSolver::new(&mut rhs, cfg).map_err(|e| {
                RefusalError::refusal("FCHEM-NUM-CONVERGENCE", format!("BdfSolver::new: {e:?}"), "Check ODE inputs.", None)
            })?;
            while s.state() == OdeSolverState::Running {
                if deadline_exceeded() {
                    return Err(RefusalError::budget(
                        "FCHEM-WK-BUDGET",
                        "stiff ODE integration exceeded --budget-wall-s",
                        "Increase --budget-wall-s (<= 3600) or reduce --t-end.",
                    ));
                }
                if steps >= max_steps {
                    return Err(RefusalError::refusal("FCHEM-NUM-CONVERGENCE", format!("BDF exceeded {max_steps} steps"), "Reduce --t-end.", None));
                }
                let _ = s.step_with(&mut rhs).map_err(|e| {
                    RefusalError::refusal("FCHEM-NUM-CONVERGENCE", format!("BDF step {steps}: {e:?}"), "Check stiffness/bounds.", None)
                })?;
                steps += 1;
                ts.push(s.t());
                ys.push(s.y().to_vec());
            }
            Ok((ts, ys, steps, s.nfev(), s.njev()))
        }
        StiffSolverKind::Radau => {
            let cfg = RadauSolverConfig {
                t0: 0.0,
                y0,
                t_bound: t_end,
                rtol,
                atol: ToleranceValue::Scalar(atol),
                max_step,
                first_step: None,
                mode: RuntimeMode::Strict,
            };
            let mut s = RadauSolver::new(&mut rhs, cfg).map_err(|e| {
                RefusalError::refusal("FCHEM-NUM-CONVERGENCE", format!("RadauSolver::new: {e:?}"), "Check ODE inputs.", None)
            })?;
            while s.state() == OdeSolverState::Running {
                if deadline_exceeded() {
                    return Err(RefusalError::budget(
                        "FCHEM-WK-BUDGET",
                        "stiff ODE integration exceeded --budget-wall-s",
                        "Increase --budget-wall-s (<= 3600) or reduce --t-end.",
                    ));
                }
                if steps >= max_steps {
                    return Err(RefusalError::refusal("FCHEM-NUM-CONVERGENCE", format!("Radau exceeded {max_steps} steps"), "Reduce --t-end.", None));
                }
                let _ = s.step_with(&mut rhs).map_err(|e| {
                    RefusalError::refusal("FCHEM-NUM-CONVERGENCE", format!("Radau step {steps}: {e:?}"), "Check stiffness/bounds.", None)
                })?;
                steps += 1;
                ts.push(s.t());
                ys.push(s.y().to_vec());
            }
            Ok((ts, ys, steps, s.nfev(), s.njev()))
        }
    }
}

fn run_cure(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(
        args,
        &[],
        &["--spec", "--thickness-mm", "--t0-k", "--t-end-s", "--alpha0", "--solver"],
    )?;
    let (thick_mm, t0_k, t_end_s, alpha0, solver_str, rho, cp, dh, canon) =
        if let Some(sp) = flags.get_str("--spec") {
            let (raw, root) = read_json_spec(sp)?;
            (
                json_get_f64(&root, "thickness_mm")?.unwrap_or(10.0),
                json_get_f64(&root, "t0_k")?.unwrap_or(363.15),
                json_get_f64(&root, "t_end_s")?.unwrap_or(1800.0),
                json_get_f64(&root, "alpha0")?.unwrap_or(0.0),
                json_get_str(&root, "solver")?.unwrap_or("bdf").to_ascii_lowercase(),
                json_get_f64(&root, "rho_kg_m3")?.unwrap_or(1150.0),
                json_get_f64(&root, "cp_j_kg_k")?.unwrap_or(1800.0),
                json_get_f64(&root, "delta_h_j_kg")?.unwrap_or(360_000.0),
                format!("v1|cure|spec={}", b3_digest(raw.as_bytes())),
            )
        } else {
            let th = flags.get_f64("--thickness-mm")?.unwrap_or(10.0);
            let t0 = flags.get_f64("--t0-k")?.unwrap_or(363.15);
            let te = flags.get_f64("--t-end-s")?.unwrap_or(1800.0);
            let a0 = flags.get_f64("--alpha0")?.unwrap_or(0.0);
            let ss = flags.get_str("--solver").unwrap_or("bdf").to_ascii_lowercase();
            let c = format!(
                "v1|cure|th={:016x}|t0={:016x}|te={:016x}|a0={:016x}|s={ss}",
                th.to_bits(), t0.to_bits(), te.to_bits(), a0.to_bits()
            );
            (th, t0, te, a0, ss, 1150.0, 1800.0, 360_000.0, c)
        };
    if !(0.0..=1.0).contains(&alpha0) {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("initial cure conversion alpha0={alpha0} must lie in [0, 1]"),
            "Pass --alpha0 in [0.0, 1.0].",
            None,
        ));
    }
    if thick_mm <= 0.0 || t0_k <= 0.0 || t_end_s <= 0.0 || rho <= 0.0 || cp <= 0.0 {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            "thickness_mm, t0_k, t_end_s, rho, and cp must be strictly positive",
            "Check cure thermophysical inputs.",
            None,
        ));
    }
    let kind = match solver_str.as_str() {
        "bdf" => StiffSolverKind::Bdf,
        "radau" => StiffSolverKind::Radau,
        other => return Err(RefusalError::usage(format!("unknown --solver '{other}'"), "Use bdf or radau.")),
    };
    // Synchronized with examples/condensed_ode_lab.rs (FW-52.07):
    // volume-averaged slab conduction L/(6k) in series with mold convection h=120 W/m^2/K.
    let l_m = thick_mm * 1e-3;
    let u_eff = 1.0 / (1.0 / 120.0 + l_m / (6.0 * 0.22));
    let ua_v = 2.0 * u_eff / l_m;
    let (a1, ea1, a2, ea2, m_ord, n_ord) = (1.8e6_f64, 68_000.0_f64, 2.5e6_f64, 64_000.0_f64, 1.0_f64, 1.5_f64);
    let (tg0, tg_inf, lam, c_diff, a_gel) = (250.0_f64, 430.0_f64, 0.45_f64, 0.08_f64, 0.58_f64);
    let tg_of = |a: f64| {
        let ac = a.clamp(0.0, 1.0);
        tg0 + lam * ac * (tg_inf - tg0) / (1.0 - (1.0 - lam) * ac)
    };
    let y0 = [alpha0, 0.0, 0.0];
    let (ts, ys, steps, nfev, njev) = integrate_stiff(
        kind,
        |_t, y| {
            let a = y[0].clamp(0.0, 1.0);
            let tk = (t0_k + y[1]).max(50.0);
            let k1 = a1 * (-ea1 / (R * tk)).exp();
            let k2 = a2 * (-ea2 / (R * tk)).exp();
            let auto = if a > 0.0 { k2 * a.powf(m_ord) } else { 0.0 };
            let rem = (1.0 - a).max(0.0);
            let f_diff = 1.0 / (1.0 + (-c_diff * (tk - tg_of(a))).clamp(-60.0, 60.0).exp());
            let da = (k1 + auto) * if rem > 0.0 { rem.powf(n_ord) } else { 0.0 } * f_diff;
            let d_th = (ua_v / (rho * cp)) * (tk - t0_k);
            let dt = (dh / cp) * da - d_th;
            vec![da, dt, d_th]
        },
        t_end_s,
        &y0,
        1e-10,
        1e-12,
        10.0,
        50_000,
    )?;
    let mut t_peak = t0_k;
    let mut t_gel: Option<f64> = None;
    let mut max_e_res = 0.0_f64;
    for i in 0..ts.len() {
        let tk = t0_k + ys[i][1];
        t_peak = t_peak.max(tk);
        if t_gel.is_none() && ys[i][0] >= a_gel {
            if i > 0 && ys[i - 1][0] < a_gel {
                let frac = ((a_gel - ys[i - 1][0]) / (ys[i][0] - ys[i - 1][0])).clamp(0.0, 1.0);
                t_gel = Some(ts[i - 1] + frac * (ts[i] - ts[i - 1]));
            } else {
                t_gel = Some(ts[i]);
            }
        }
        let res = (rho * cp * (ys[i][1] + ys[i][2]) - rho * dh * (ys[i][0] - alpha0)).abs();
        max_e_res = max_e_res.max(res);
    }
    let a_fin = ys.last().map(|y| y[0]).unwrap_or(alpha0);
    let rel_e = max_e_res / (rho * dh).abs().max(1.0);
    let payload_json = format!(
        "{{\"alpha0\":{},\"alpha_final\":{},\"max_dt_k\":{},\"nfev\":{nfev},\"njev\":{njev},\"solver\":{},\"steps\":{steps},\"t0_k\":{},\"t_end_s\":{},\"t_gel_s\":{},\"t_peak_k\":{},\"tg_final_k\":{},\"thickness_mm\":{},\"ua_over_v_w_m3_k\":{},\"units\":{{\"T\":\"K\",\"energy_density\":\"J/m^3\",\"t\":\"s\",\"thickness\":\"mm\"}}}}",
        fnum(alpha0), fnum(a_fin), fnum(t_peak - t0_k), json_escape(&solver_str),
        fnum(t0_k), fnum(t_end_s),
        t_gel.map(fnum).unwrap_or_else(|| "null".to_owned()),
        fnum(t_peak), fnum(tg_of(a_fin)), fnum(thick_mm), fnum(ua_v),
    );
    let table_rows = vec![
        ("thickness / UA/V".to_owned(), format!("{thick_mm:.2} mm / {ua_v:.1} W/m^3/K")),
        ("T_mold -> T_peak".to_owned(), format!("{t0_k:.2} K -> {t_peak:.2} K (ΔT = {:+.2} K)", t_peak - t0_k)),
        ("alpha_final / Tg".to_owned(), format!("{a_fin:.5} / {:.2} K", tg_of(a_fin))),
        ("t_gel".to_owned(), t_gel.map(|v| format!("{v:.2} s")).unwrap_or_else(|| "not reached".to_owned())),
        ("solver / steps".to_owned(), format!("{solver_str} / {steps}")),
    ];
    Ok(VerbOutput {
        command: vec!["cure".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: "0-D lumped thermoset slab (Kamal-Sourour + DiBenedetto vitrification)".to_owned(),
            protocol: format!("Stiff {solver_str} integration in shifted state [alpha, dT, theta_loss]"),
            regime: "Representative epoxy kinetics, lumped convection+conduction heat loss (ADR-010 probe)".to_owned(),
            uncertainty: "Estimated uncalibrated model parameters; no 1-D spatial temperature profile".to_owned(),
            stopping_policy: format!("t_end={t_end_s} s, rtol=1e-10, atol=1e-12"),
        },
        residuals: vec![
            ResidualEntry { name: "max_abs_energy_res".to_owned(), value: max_e_res, unit: "J/m^3", tolerance: Some(1e-5) },
            ResidualEntry { name: "max_rel_energy_res".to_owned(), value: rel_e, unit: "1", tolerance: Some(1e-13) },
        ],
        payload_json,
        table_rows,
    })
}

fn run_bz(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(args, &[], &["--f", "--eps", "--eps-p", "--q", "--t-end", "--solver"])?;
    let f_val = flags.req_f64("--f")?;
    let eps = flags.get_f64("--eps")?.unwrap_or(1e-2);
    let eps_p = flags.get_f64("--eps-p")?.unwrap_or(1e-4);
    let q_val = flags.get_f64("--q")?.unwrap_or(8e-4);
    let t_end = flags.get_f64("--t-end")?.unwrap_or(50.0);
    let solver_str = flags.get_str("--solver").unwrap_or("bdf").to_ascii_lowercase();
    if f_val < 0.0 || eps <= 0.0 || eps_p <= 0.0 || q_val <= 0.0 || t_end <= 0.0 {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            "Oregonator requires f >= 0 and eps, eps_p, q, t_end > 0",
            "Pass positive kinetic scaling parameters.",
            None,
        ));
    }
    let kind = match solver_str.as_str() {
        "bdf" => StiffSolverKind::Bdf,
        "radau" => StiffSolverKind::Radau,
        other => return Err(RefusalError::usage(format!("unknown --solver '{other}'"), "Use bdf or radau.")),
    };
    let y0 = [0.05_f64, 0.50, 0.05];
    let (ts, ys, steps, nfev, njev) = integrate_stiff(
        kind,
        |_t, y| {
            let x = y[0].max(0.0);
            let yv = y[1].max(0.0);
            let z = y[2].max(0.0);
            vec![
                (q_val * yv - x * yv + x * (1.0 - x)) / eps,
                (-q_val * yv - x * yv + f_val * z) / eps_p,
                x - z,
            ]
        },
        t_end,
        &y0,
        1e-8,
        1e-11,
        0.5,
        60_000,
    )?;
    // Span-based prominence + 3-pt parabolic vertex + dead-time debounce (matches condensed_ode_lab.rs)
    // so steady low-f states (e.g. f=0.3 where x* ~ 0.7007 > 0.25) are NEVER flagged oscillatory!
    let t_trans = 0.2 * t_end;
    let mut x_min = f64::INFINITY;
    let mut x_max = f64::NEG_INFINITY;
    for (t, y) in ts.iter().zip(ys.iter()) {
        if *t >= t_trans {
            x_min = x_min.min(y[0]);
            x_max = x_max.max(y[0]);
        }
    }
    let span = if x_min.is_finite() && x_max.is_finite() {
        (x_max - x_min).max(0.0)
    } else {
        0.0
    };
    let mut peak_ts: Vec<f64> = Vec::new();
    let mut peak_xs: Vec<f64> = Vec::new();
    if span > 0.15 {
        let thresh = x_min + 0.5 * span;
        let min_sep = 0.2_f64;
        for i in 1..(ts.len().saturating_sub(1)) {
            if ts[i] < t_trans {
                continue;
            }
            let (x0, x1, x2) = (ys[i - 1][0], ys[i][0], ys[i + 1][0]);
            if x1 > x0 && x1 >= x2 && x1 >= thresh {
                let (t0p, t1p, t2p) = (ts[i - 1], ts[i], ts[i + 1]);
                let denom = (t1p - t0p) * (t1p - t2p) * (t0p - t2p);
                let (tp, xp) = if denom.abs() > 1e-30 {
                    let a_q = (t2p * (x1 - x0) + t1p * (x0 - x2) + t0p * (x2 - x1)) / denom;
                    let b_q = (t2p * t2p * (x0 - x1) + t1p * t1p * (x2 - x0) + t0p * t0p * (x1 - x2)) / denom;
                    if a_q < 0.0 {
                        let tv = (-0.5 * b_q / a_q).clamp(t0p, t2p);
                        let xv = x1.max(a_q * tv * tv + b_q * tv + (x0 - a_q * t0p * t0p - b_q * t0p));
                        (tv, xv)
                    } else {
                        (t1p, x1)
                    }
                } else {
                    (t1p, x1)
                };
                if peak_ts.last().is_none_or(|&prev| tp - prev >= min_sep) {
                    peak_ts.push(tp);
                    peak_xs.push(xp);
                }
            }
        }
    }
    let mean_period = if peak_ts.len() >= 2 {
        let ps: Vec<f64> = peak_ts.windows(2).map(|w| w[1] - w[0]).collect();
        Some(ps.iter().sum::<f64>() / (ps.len() as f64))
    } else {
        None
    };
    let mean_peak_x = if !peak_xs.is_empty() {
        Some(peak_xs.iter().sum::<f64>() / (peak_xs.len() as f64))
    } else {
        None
    };
    let std_params = (eps - 1e-2).abs() < 1e-12 && (eps_p - 1e-4).abs() < 1e-12 && (q_val - 8e-4).abs() < 1e-12;
    let regime = if peak_ts.len() >= 2 {
        "limit_cycle_oscillatory"
    } else if !std_params || t_end < 5.0 {
        "steady_or_insufficient_horizon"
    } else if f_val < 0.507 {
        "steady_low_f"
    } else {
        "excitable_steady_high_f"
    };
    let final_x = ys.last().map(|y| y[0]).unwrap_or(0.0);
    let payload_json = format!(
        "{{\"eps\":{},\"eps_p\":{},\"f\":{},\"final_x\":{},\"mean_peak_x\":{},\"mean_period\":{},\"nfev\":{nfev},\"njev\":{njev},\"peak_count_post_transient\":{},\"q\":{},\"regime\":{},\"solver\":{},\"steps\":{steps},\"t_end\":{},\"units\":{{\"time\":\"dimensionless\",\"x\":\"dimensionless\"}}}}",
        fnum(eps), fnum(eps_p), fnum(f_val), fnum(final_x),
        mean_peak_x.map(fnum).unwrap_or_else(|| "null".to_owned()),
        mean_period.map(fnum).unwrap_or_else(|| "null".to_owned()),
        peak_ts.len(), fnum(q_val), json_escape(regime), json_escape(&solver_str), fnum(t_end),
    );
    let table_rows = vec![
        ("f / regime".to_owned(), format!("{f_val:.4} / {regime}")),
        ("peaks / period".to_owned(), format!("{} / {}", peak_ts.len(), mean_period.map(|v| format!("{v:.5}")).unwrap_or_else(|| "n/a".to_owned()))),
        ("final_x".to_owned(), format!("{final_x:.6e}")),
        ("solver / steps".to_owned(), format!("{solver_str} / {steps} (nfev={nfev}, njev={njev})")),
    ];
    let canon = format!(
        "v1|bz|f={:016x}|eps={:016x}|epsp={:016x}|q={:016x}|te={:016x}|s={solver_str}",
        f_val.to_bits(), eps.to_bits(), eps_p.to_bits(), q_val.to_bits(), t_end.to_bits()
    );
    Ok(VerbOutput {
        command: vec!["bz".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: "Dimensionless 3-variable Field-Noyes Oregonator (Belousov-Zhabotinsky)".to_owned(),
            protocol: format!("Stiff {solver_str} ODE integration with post-transient peak detection"),
            regime: format!("eps={eps:e}, eps'={eps_p:e}, q={q_val:e}, f={f_val}"),
            uncertainty: "Estimated reduced kinetic model (no mass-conserving closed-batch drift)".to_owned(),
            stopping_policy: format!("t_end={t_end}, rtol=1e-8, atol=1e-11, max_steps=60000"),
        },
        residuals: Vec::new(),
        payload_json,
        table_rows,
    })
}

// ---------------------------------------------------------------------------
// 8. titrate (aqueous multiprotic pH balance, FW-52.07)
// ---------------------------------------------------------------------------

fn ion_fracs_log(ph: f64, pkas: &[f64]) -> Vec<f64> {
    let n = pkas.len();
    let ln10 = core::f64::consts::LN_10;
    let mut log_t = Vec::with_capacity(n + 1);
    log_t.push(0.0_f64);
    let mut max_log = 0.0_f64;
    for k in 0..n {
        let next = log_t[k] + (ph - pkas[k]) * ln10;
        if next > max_log {
            max_log = next;
        }
        log_t.push(next);
    }
    let mut terms = Vec::with_capacity(n + 1);
    let mut sum = 0.0_f64;
    for &lt in &log_t {
        let v = (lt - max_log).exp();
        sum += v;
        terms.push(v);
    }
    if !sum.is_finite() || sum <= 0.0 {
        return vec![f64::NAN; n + 1];
    }
    terms.into_iter().map(|t| t / sum).collect()
}

fn solve_ph_point(c_acid: f64, c_base: f64, pkas: &[f64]) -> Result<(f64, Vec<f64>, f64, f64), RefusalError> {
    if !c_acid.is_finite() || c_acid < 0.0 || !c_base.is_finite() || c_base < 0.0 {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("concentrations must be finite and nonnegative (c_acid={c_acid}, c_base={c_base})"),
            "Pass finite non-negative molar concentrations.",
            None,
        ));
    }
    if pkas.is_empty() || pkas.len() > 64 || pkas.iter().any(|p| !p.is_finite()) {
        return Err(RefusalError::refusal(
            "FCHEM-IO-SCHEMA-INVALID",
            "acid requires 1..=64 finite pKa values",
            "Supply finite aqueous pKa values at 298.15 K.",
            None,
        ));
    }
    let kw = 10.0_f64.powf(-PKW_298K);
    let cb = |ph: f64| -> f64 {
        let h = 10.0_f64.powf(-ph);
        let oh = kw / h;
        let al = ion_fracs_log(ph, pkas);
        let an: f64 = al.iter().enumerate().skip(1).map(|(k, &a)| (k as f64) * a).sum();
        h + c_base - oh - c_acid * an
    };
    let (mut lo, mut hi) = (-0.5_f64, 14.5_f64);
    let g_lo = cb(lo);
    let g_hi = cb(hi);
    if !(g_lo.is_finite() && g_hi.is_finite() && g_lo >= 0.0 && g_hi <= 0.0) {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            "pH root lies outside dilute aqueous window [0, 14]",
            "Reduce concentration to dilute regime (I <= 0.05 mol/L).",
            Some("Electrolyte activity-coefficient model (Pitzer / Davies / eNRTL) + glass-electrode calibration."),
        ));
    }
    for _ in 0..110 {
        let mid = 0.5 * (lo + hi);
        let gm = cb(mid);
        if gm == 0.0 || (hi - lo) <= 1e-15 {
            lo = mid;
            hi = mid;
            break;
        }
        if gm > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let ph = 0.5 * (lo + hi);
    let h = 10.0_f64.powf(-ph);
    let oh = kw / h;
    let alphas = ion_fracs_log(ph, pkas);
    let an_sq: f64 = alphas.iter().enumerate().skip(1).map(|(k, &a)| ((k * k) as f64) * a).sum();
    let ionic_i = 0.5 * (h + oh + c_base + c_acid * an_sq);
    if !(ionic_i.is_finite() && ionic_i <= MAX_IDEAL_IONIC_STRENGTH_M) {
        return Err(RefusalError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!(
                "ionic strength I = {ionic_i:.4} mol/L exceeds ideal unit-activity dilute limit ({MAX_IDEAL_IONIC_STRENGTH_M} mol/L)"
            ),
            "Dilute below I <= 0.05 mol/L or use an electrolyte activity model (Davies / SIT / Pitzer).",
            Some("Potentiometric titration with ionic-strength buffer and NIST pH calibration standards."),
        ));
    }
    let res = cb(ph).abs();
    if !res.is_finite() {
        return Err(RefusalError::refusal(
            "FCHEM-NUM-CONVERGENCE",
            "non-finite charge balance residual in aqueous titration",
            "Verify finite dilute concentrations and pKa values.",
            None,
        ));
    }
    Ok((ph, alphas, ionic_i, res))
}

fn run_titrate(args: &[String]) -> Result<VerbOutput, RefusalError> {
    let flags = parse_flags(
        args,
        &["--curve"],
        &["--spec", "--acid", "--c-acid-m", "--c-base-m", "--equiv"],
    )?;
    let (acid_name, pkas, c_acid, c_base_opt, equiv_opt, want_curve, canon) =
        if let Some(sp) = flags.get_str("--spec") {
            let (raw, root) = read_json_spec(sp)?;
            let nm = json_get_str(&root, "acid")?.unwrap_or("h3po4").to_ascii_lowercase();
            let pkas = match root.get("pkas") {
                Some(JsonValue::Arr(arr)) => arr
                    .iter()
                    .map(|v| {
                        v.as_f64().ok_or_else(|| {
                            RefusalError::refusal("FCHEM-IO-SCHEMA-INVALID", "pkas must contain finite numbers", "Fix pkas array.", None)
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                None | Some(JsonValue::Null) => match nm.as_str() {
                    "h3po4" => vec![2.148, 7.198, 12.319],
                    "ch3cooh" => vec![4.756],
                    "h2co3" => vec![6.351, 10.329],
                    _ => return Err(RefusalError::usage(format!("unknown acid '{nm}'"), "Provide explicit pkas array.")),
                },
                Some(_) => {
                    return Err(RefusalError::refusal(
                        "FCHEM-IO-SCHEMA-INVALID",
                        "field 'pkas' must be a JSON array of finite numbers",
                        "Fix pkas array or omit it for built-in acids.",
                        None,
                    ));
                }
            };
            let ca = json_get_f64(&root, "c_acid_m")?.unwrap_or(0.005);
            let cb = json_get_f64(&root, "c_base_m")?;
            let eq = json_get_f64(&root, "equiv")?;
            let spec_cv = match root.get("curve") {
                None | Some(JsonValue::Null) => false,
                Some(JsonValue::Bool(b)) => *b,
                Some(_) => {
                    return Err(RefusalError::refusal(
                        "FCHEM-IO-SCHEMA-INVALID",
                        "field 'curve' must be a JSON boolean",
                        "Set 'curve' to true or false.",
                        None,
                    ));
                }
            };
            let cv = spec_cv || flags.has("--curve");
            (nm, pkas, ca, cb, eq, cv, format!("v1|titrate|spec={}|cv={cv}", b3_digest(raw.as_bytes())))
        } else {
            let nm = flags.get_str("--acid").unwrap_or("h3po4").to_ascii_lowercase();
            let pkas = match nm.as_str() {
                "h3po4" => vec![2.148, 7.198, 12.319],
                "ch3cooh" => vec![4.756],
                "h2co3" => vec![6.351, 10.329],
                other => return Err(RefusalError::usage(format!("unknown --acid '{other}'"), "Use h3po4, ch3cooh, h2co3, or --spec.")),
            };
            let ca = flags.get_f64("--c-acid-m")?.unwrap_or(0.005);
            let cb = flags.get_f64("--c-base-m")?;
            let eq = flags.get_f64("--equiv")?;
            let cv = flags.has("--curve");
            let c = format!(
                "v1|titrate|a={nm}|ca={:016x}|cb={}|eq={}|cv={cv}",
                ca.to_bits(),
                cb.map(|v| format!("{:016x}", v.to_bits())).unwrap_or_default(),
                eq.map(|v| format!("{:016x}", v.to_bits())).unwrap_or_default(),
            );
            (nm, pkas, ca, cb, eq, cv, c)
        };

    let c_base = match (c_base_opt, equiv_opt) {
        (Some(_), Some(_)) => {
            return Err(RefusalError::usage(
                "specify either --c-base-m or --equiv, not both",
                "Remove one of --c-base-m / --equiv.",
            ));
        }
        (Some(cb), None) => cb,
        (None, Some(e)) => {
            if !e.is_finite() || e < 0.0 {
                return Err(RefusalError::refusal(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("equivalence ratio equiv={e} must be finite and nonnegative"),
                    "Pass --equiv >= 0.",
                    None,
                ));
            }
            let prod = e * c_acid;
            if !prod.is_finite() {
                return Err(RefusalError::refusal(
                    "FCHEM-CLM-OUT-OF-REGIME",
                    "c_base = equiv * c_acid overflowed f64",
                    "Reduce concentration to dilute regime (I <= 0.05 mol/L).",
                    None,
                ));
            }
            prod
        }
        (None, None) => 0.0,
    };
    let (ph, alphas, ionic_i, res) = solve_ph_point(c_acid, c_base, &pkas)?;
    let mut max_res = res;
    let curve_json = if want_curve {
        let mut pts = Vec::new();
        let n_p = pkas.len();
        for k in 0..=(n_p * 4) {
            let eqv = (k as f64) * 0.25;
            let (p, _, ii, rr) = solve_ph_point(c_acid, eqv * c_acid, &pkas)?;
            max_res = max_res.max(rr);
            pts.push(format!("{{\"equiv\":{},\"ionic_strength_m\":{},\"ph\":{}}}", fnum(eqv), fnum(ii), fnum(p)));
        }
        format!(",\"curve\":[{}]", pts.join(","))
    } else {
        String::new()
    };
    let payload_json = format!(
        "{{\"acid\":{},\"alphas\":[{}],\"c_acid_m\":{},\"c_base_m\":{},\"ionic_strength_m\":{},\"max_ideal_ionic_strength_m\":{},\"ph\":{},\"pkas\":[{}],\"pkw\":{},\"temperature_k\":298.15,\"units\":{{\"I\":\"mol/L\",\"T\":\"K\",\"c\":\"mol/L\",\"pH\":\"1\"}}{curve_json}}}",
        json_escape(&acid_name),
        alphas.iter().map(|&a| fnum(a)).collect::<Vec<_>>().join(","),
        fnum(c_acid), fnum(c_base), fnum(ionic_i), fnum(MAX_IDEAL_IONIC_STRENGTH_M),
        fnum(ph), pkas.iter().map(|&p| fnum(p)).collect::<Vec<_>>().join(","), fnum(PKW_298K),
    );
    let table_rows = vec![
        ("acid / pKas".to_owned(), format!("{acid_name} / {:?}", pkas)),
        ("C_acid / C_base".to_owned(), format!("{c_acid:.5} M / {c_base:.5} M")),
        ("pH".to_owned(), format!("{ph:.6}")),
        ("ionic_strength".to_owned(), format!("{ionic_i:.6} M (limit {MAX_IDEAL_IONIC_STRENGTH_M} M)")),
    ];
    Ok(VerbOutput {
        command: vec!["titrate".to_owned()],
        canonical_inputs: canon,
        five_explicits: FiveExplicits {
            population: format!("Dilute aqueous {acid_name} + strong monovalent base at 298.15 K"),
            protocol: "Exact electroneutrality bisection (110 steps) over ionization fractions".to_owned(),
            regime: "Ideal unit ion activities, T=298.15 K, pKw=13.997, I <= 0.05 mol/L".to_owned(),
            uncertainty: "Estimated dilute ideal-activity limit (refuses I > 0.05 mol/L)".to_owned(),
            stopping_policy: "Bracket width <= 1e-15 pH units".to_owned(),
        },
        residuals: vec![ResidualEntry {
            name: "max_charge_balance_residual".to_owned(),
            value: max_res,
            unit: "mol/L",
            tolerance: Some(1e-14),
        }],
        payload_json,
        table_rows,
    })
}

// ---------------------------------------------------------------------------
// Dispatch & entrypoint
// ---------------------------------------------------------------------------

fn default_five_for_refusal(cmd: &[String]) -> FiveExplicits {
    FiveExplicits {
        population: format!("Off-graph probe r003-lab invocation ({})", cmd.join(" ")),
        protocol: "FW-51.01 fail-closed CLI validation and typed refusal".to_owned(),
        regime: "RULE 1.1 envelope (<=16 GiB, <=8 cores, <=3600 s); ideal/model scope limits enforced".to_owned(),
        uncertainty: "Refused — no numeric claim emitted".to_owned(),
        stopping_policy: "Immediate fail-closed refusal prior to unvalidated extrapolation".to_owned(),
    }
}

fn execute_cli(argv: &[String], stdout_is_tty: bool) -> CliResult {
    let t0 = Instant::now();
    let tail = if argv.len() > 1 { &argv[1..] } else { &[] };
    let (opts, rest) = match parse_global_and_split(tail) {
        Ok(x) => x,
        Err(rf) => {
            let cmd = vec!["r003-lab".to_owned()];
            let b3 = b3_digest(tail.join("\0").as_bytes());
            let five = default_five_for_refusal(&cmd);
            let opts = GlobalOpts::default();
            let env = format_envelope_json(argv, &opts, &cmd, &b3, t0.elapsed().as_millis(), &five, None, None, Some(&rf));
            return CliResult {
                exit_code: rf.exit_code,
                stdout: format!("{env}\n"),
            };
        }
    };
    if opts.help_json {
        return CliResult { exit_code: EXIT_OK, stdout: format!("{}\n", help_json()) };
    }
    if opts.schema {
        return CliResult { exit_code: EXIT_OK, stdout: format!("{}\n", envelope_schema_json()) };
    }
    let fmt = opts.format.unwrap_or(if stdout_is_tty {
        OutputFormat::Table
    } else {
        OutputFormat::Json
    });
    // Check durability service-life guardrail BEFORE rest.is_empty() so `--service-life-years 5`
    // without a subcommand still returns exit 2 (FCHEM-DUR-SERVICE-LIFE), never exit 0 help!
    if opts.service_life_requested
        || rest
            .first()
            .is_some_and(|s| matches!(s.as_str(), "service-life" | "durability"))
    {
        let sub = rest.first().map_or("service-life", |s| {
            if s.is_empty() { "service-life" } else { s.as_str() }
        });
        let sub_args = if rest.len() > 1 { &rest[1..] } else { &[][..] };
        let cmd = vec![sub.to_owned()];
        let rf = RefusalError {
            exit_code: EXIT_REFUSAL,
            code: "FCHEM-DUR-SERVICE-LIFE",
            what: "multi-year service-life / non-stickiness warranty claim cannot be issued by uncalibrated probe models".to_owned(),
            fix: "Execute qualified accelerated-aging protocols and submit measured data to fchem-admit.".to_owned(),
            deciding_experiment: Some("Accelerated hydrolytic/thermal/UV aging with DMA + probe-tack retention curves.".to_owned()),
            protocol_ids: vec!["PROTO-JB-HYDROLYSIS-85C85RH", "PROTO-JB-TACK-RETENTION"],
        };
        let b3 = b3_digest(format!("v1|refused|{sub}|{}", sub_args.join("\0")).as_bytes());
        let five = default_five_for_refusal(&cmd);
        let env = format_envelope_json(argv, &opts, &cmd, &b3, t0.elapsed().as_millis(), &five, None, None, Some(&rf));
        if let Some(path) = &opts.out_receipt
            && let Err(io_rf) = write_atomic_checked(path, format!("{env}\n").as_bytes(), "--out-receipt")
        {
            let io_env = format_envelope_json(argv, &opts, &cmd, &b3, t0.elapsed().as_millis(), &five, None, None, Some(&io_rf));
            return CliResult { exit_code: io_rf.exit_code, stdout: format!("{io_env}\n") };
        }
        let rendered = match fmt {
            OutputFormat::Json => format!("{env}\n"),
            OutputFormat::Table => format_table(&cmd, "Refused", &b3, &[], &[], Some(&rf)),
        };
        return CliResult { exit_code: EXIT_REFUSAL, stdout: rendered };
    }
    if opts.help || rest.is_empty() {
        return CliResult { exit_code: EXIT_OK, stdout: help_text() };
    }

    let sub = rest[0].as_str();
    let sub_args = &rest[1..];
    let cmd = vec![if sub.is_empty() { "r003-lab" } else { sub }.to_owned()];
    let _deadline_guard = DeadlineGuard::install(
        t0 + Duration::from_secs(opts.budget_wall_s.clamp(1, MAX_RULE11_WALL_S)),
    );

    let res = match sub {
        "equilibrate" => run_equilibrate(sub_args),
        "reactor" => run_reactor(sub_args),
        "peninsula" => run_peninsula(sub_args),
        "flash" => run_flash(sub_args),
        "mix" => run_mix(sub_args),
        "cure" => run_cure(sub_args),
        "bz" => run_bz(sub_args),
        "titrate" => run_titrate(sub_args),
        other => Err(RefusalError::usage(
            format!("unknown subcommand '{other}'"),
            "Use equilibrate, reactor, peninsula, flash, mix, cure, bz, or titrate.",
        )),
    };

    let wall_ms = t0.elapsed().as_millis();
    if deadline_exceeded() || wall_ms > u128::from(opts.budget_wall_s) * 1000 {
        let rf = RefusalError::budget(
            "FCHEM-WK-BUDGET",
            format!("elapsed {wall_ms} ms exceeded --budget-wall-s {} s", opts.budget_wall_s),
            "Increase --budget-wall-s (<= 3600) or shrink the grid/duration.",
        );
        let b3 = b3_digest(format!("v1|budget|{sub}|{}", sub_args.join("\0")).as_bytes());
        let five = default_five_for_refusal(&cmd);
        let env = format_envelope_json(argv, &opts, &cmd, &b3, wall_ms, &five, None, None, Some(&rf));
        if let Some(path) = &opts.out_receipt {
            let _ = write_atomic_checked(path, format!("{env}\n").as_bytes(), "--out-receipt");
        }
        let rendered = match fmt {
            OutputFormat::Json => format!("{env}\n"),
            OutputFormat::Table => format_table(&cmd, "Refused", &b3, &[], &[], Some(&rf)),
        };
        return CliResult { exit_code: EXIT_BUDGET, stdout: rendered };
    }

    let res = res.and_then(|vo| {
        validate_finite_residuals(&vo.residuals)?;
        Ok(vo)
    });

    let (exit_code, env, rendered) = match res {
        Ok(vo) => {
            let b3 = b3_digest(vo.canonical_inputs.as_bytes());
            let env = format_envelope_json(
                argv,
                &opts,
                &vo.command,
                &b3,
                wall_ms,
                &vo.five_explicits,
                Some(&vo.residuals),
                Some(&vo.payload_json),
                None,
            );
            let rendered = match fmt {
                OutputFormat::Json => format!("{env}\n"),
                OutputFormat::Table => {
                    format_table(&vo.command, "Estimated", &b3, &vo.table_rows, &vo.residuals, None)
                }
            };
            (EXIT_OK, env, rendered)
        }
        Err(rf) => {
            let b3 = b3_digest(format!("v1|err|{sub}|{}", sub_args.join("\0")).as_bytes());
            let five = default_five_for_refusal(&cmd);
            let env = format_envelope_json(
                argv, &opts, &cmd, &b3, wall_ms, &five, None, None, Some(&rf),
            );
            let rendered = match fmt {
                OutputFormat::Json => format!("{env}\n"),
                OutputFormat::Table => format_table(&cmd, "Refused", &b3, &[], &[], Some(&rf)),
            };
            (rf.exit_code, env, rendered)
        }
    };

    if let Some(path) = &opts.out_receipt
        && let Err(io_rf) = write_atomic_checked(path, format!("{env}\n").as_bytes(), "--out-receipt")
    {
        let b3 = b3_digest(format!("v1|io-err|{path}").as_bytes());
        let five = default_five_for_refusal(&cmd);
        let io_env = format_envelope_json(argv, &opts, &cmd, &b3, t0.elapsed().as_millis(), &five, None, None, Some(&io_rf));
        let io_rendered = match fmt {
            OutputFormat::Json => format!("{io_env}\n"),
            OutputFormat::Table => format_table(&cmd, "Refused", &b3, &[], &[], Some(&io_rf)),
        };
        return CliResult { exit_code: io_rf.exit_code, stdout: io_rendered };
    }

    CliResult { exit_code, stdout: rendered }
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    let is_tty = std::io::stdout().is_terminal();
    let res = execute_cli(&argv, is_tty);
    print!("{}", res.stdout);
    process::exit(res.exit_code);
}

// ---------------------------------------------------------------------------
// Unit & metamorphic tests (FW-52.10)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn sv(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| (*s).to_owned()).collect()
    }

    fn assert_envelope_17_keys(line: &str) -> JsonValue {
        let v = parse_json(line.trim()).expect("valid JSON envelope");
        let obj = v.as_obj().expect("envelope object");
        assert_eq!(obj.len(), 17, "expected exact 17 top-level keys, got {}", obj.len());
        assert_eq!(v.get("schema").and_then(JsonValue::as_str), Some("fchem.cli-envelope.v1"));
        assert_eq!(v.get("provenance").and_then(JsonValue::as_str), Some("off-graph-probe:r003-thermochem"));
        assert_eq!(v.get("admitted").and_then(JsonValue::as_bool), Some(false));
        assert_eq!(v.get("grants").and_then(JsonValue::as_arr).map(<[JsonValue]>::len), Some(0));
        assert_eq!(v.get("writes_to_chemdb").and_then(JsonValue::as_bool), Some(false));
        let b3 = v.get("inputs_blake3").and_then(JsonValue::as_str).expect("b3");
        assert!(b3.starts_with("b3:") && b3.len() == 67, "bad inputs_blake3: {b3}");
        assert_eq!(v.get("replay_handle").and_then(|r| r.get("inputs_blake3")).and_then(JsonValue::as_str), Some(b3));
        v
    }

    #[test]
    fn unit_mix_parser_and_help_json_and_budget() {
        assert!(parse_canonical_mix("").is_err());
        assert!(parse_canonical_mix("CH4:-1,O2:2").is_err());
        assert!(parse_canonical_mix("CH4:0,O2:2").is_err());
        assert!(parse_canonical_mix("CH4:1,CH4:2").is_err());
        assert!(parse_canonical_mix("CH4:NaN").is_err());
        let a = parse_canonical_mix("CH4:1,O2:2,N2:7.52").unwrap();
        let b = parse_canonical_mix("N2:7.52, O2:2.0, CH4:1.0").unwrap();
        assert_eq!(canonical_mix_string(&a), canonical_mix_string(&b));

        let hj = execute_cli(&sv(&["r003-lab", "--help-json"]), false);
        assert_eq!(hj.exit_code, 0);
        let parsed = parse_json(hj.stdout.trim()).expect("valid help-json");
        let subs = parsed.get("subcommands").and_then(JsonValue::as_arr).unwrap();
        assert_eq!(subs.len(), 8);

        let sc = execute_cli(&sv(&["r003-lab", "--schema"]), false);
        assert_eq!(sc.exit_code, 0);
        assert!(parse_json(sc.stdout.trim()).is_ok());

        // RULE 1.1 wall-time ceiling -> exit 3
        let bd = execute_cli(&sv(&["r003-lab", "--budget-wall-s", "7200", "bz", "--f", "1.0"]), false);
        assert_eq!(bd.exit_code, 3);
        let ev = assert_envelope_17_keys(&bd.stdout);
        assert_eq!(ev.get("refusal").and_then(|r| r.get("code")).and_then(JsonValue::as_str), Some("FCHEM-GYM-EXCEEDS-MACHINE-LAW"));

        // Usage error -> exit 1
        let us = execute_cli(&sv(&["r003-lab", "nope"]), false);
        assert_eq!(us.exit_code, 1);
    }

    #[test]
    fn metamorphic_mix_order_invariance_and_all_8_verbs_plus_negatives() {
        // Species-order invariance on equilibrate
        let r1 = execute_cli(
            &sv(&["r003-lab", "equilibrate", "--mix", "CH4:1,O2:2,N2:7.52", "--mode", "hp", "--t-k", "300", "--p-pa", "101325"]),
            false,
        );
        let r2 = execute_cli(
            &sv(&["r003-lab", "equilibrate", "--mix", "N2:7.52,O2:2,CH4:1", "--mode", "hp", "--t-k", "300", "--p-pa", "101325"]),
            false,
        );
        assert_eq!(r1.exit_code, 0);
        assert_eq!(r2.exit_code, 0);
        let e1 = assert_envelope_17_keys(&r1.stdout);
        let e2 = assert_envelope_17_keys(&r2.stdout);
        assert_eq!(e1.get("inputs_blake3").and_then(JsonValue::as_str), e2.get("inputs_blake3").and_then(JsonValue::as_str));
        let t1 = e1.get("payload").and_then(|p| p.get("t_eq_k")).and_then(JsonValue::as_f64).unwrap();
        let t2 = e2.get("payload").and_then(|p| p.get("t_eq_k")).and_then(JsonValue::as_f64).unwrap();
        assert!((t1 - t2).abs() < 1e-12, "t1={t1} vs t2={t2}");
        assert!((t1 - 2225.52).abs() < 1.0, "unexpected CH4/air T_ad={t1}");

        // Species-order invariance on reactor (+ --rop, --flux-element, --sensitivity)
        let rx1 = execute_cli(
            &sv(&["r003-lab", "reactor", "--mech", "ohmech", "--mix", "H2:2,O2:1,N2:7", "--mode", "uv", "--t-k", "1100", "--p-pa", "101325", "--t-end-s", "0.002", "--steps", "10", "--rop", "--flux-element", "H", "--sensitivity", "--sens-top", "3"]),
            false,
        );
        let rx2 = execute_cli(
            &sv(&["r003-lab", "reactor", "--mech", "ohmech", "--mix", "N2:7,O2:1,H2:2", "--mode", "uv", "--t-k", "1100", "--p-pa", "101325", "--t-end-s", "0.002", "--steps", "10", "--rop", "--flux-element", "H", "--sensitivity", "--sens-top", "3"]),
            false,
        );
        assert_eq!(rx1.exit_code, 0, "rx1 failed: {}", rx1.stdout);
        assert_eq!(rx2.exit_code, 0, "rx2 failed: {}", rx2.stdout);
        let er1 = assert_envelope_17_keys(&rx1.stdout);
        let er2 = assert_envelope_17_keys(&rx2.stdout);
        assert_eq!(er1.get("inputs_blake3").and_then(JsonValue::as_str), er2.get("inputs_blake3").and_then(JsonValue::as_str));
        let te1 = er1.get("payload").and_then(|p| p.get("t_end_k")).and_then(JsonValue::as_f64).unwrap();
        let te2 = er2.get("payload").and_then(|p| p.get("t_end_k")).and_then(JsonValue::as_f64).unwrap();
        assert!((te1 - te2).abs() < 1e-12);

        // Remaining 6 subcommands (json + table sanity)
        let pen = execute_cli(
            &sv(&["r003-lab", "peninsula", "--t-min", "760", "--t-max", "900", "--p-min", "4000", "--p-max", "40000", "--nt", "2", "--np", "2", "--t-max-s", "0.2"]),
            false,
        );
        assert_eq!(pen.exit_code, 0, "pen: {}", pen.stdout);
        let _ = assert_envelope_17_keys(&pen.stdout);

        let fl = execute_cli(
            &sv(&["r003-lab", "flash", "--mix", "CH4:0.75,nC4H10:0.25", "--t-k", "315", "--p-pa", "6000000"]),
            false,
        );
        assert_eq!(fl.exit_code, 0, "fl: {}", fl.stdout);
        let _ = assert_envelope_17_keys(&fl.stdout);

        let mx = execute_cli(
            &sv(&["r003-lab", "mix", "--model", "nrtl", "--system", "etoh-h2o", "--t-k", "298.15", "--x1", "0.5"]),
            false,
        );
        assert_eq!(mx.exit_code, 0, "mx: {}", mx.stdout);
        let _ = assert_envelope_17_keys(&mx.stdout);

        let cu = execute_cli(
            &sv(&["r003-lab", "cure", "--thickness-mm", "10", "--t-end-s", "600"]),
            false,
        );
        assert_eq!(cu.exit_code, 0, "cu: {}", cu.stdout);
        let _ = assert_envelope_17_keys(&cu.stdout);

        let bz = execute_cli(
            &sv(&["r003-lab", "bz", "--f", "1.0", "--t-end", "30"]),
            false,
        );
        assert_eq!(bz.exit_code, 0, "bz: {}", bz.stdout);
        let _ = assert_envelope_17_keys(&bz.stdout);

        let ti = execute_cli(
            &sv(&["r003-lab", "titrate", "--acid", "h3po4", "--c-acid-m", "0.005", "--equiv", "0.5"]),
            false,
        );
        assert_eq!(ti.exit_code, 0, "ti: {}", ti.stdout);
        let _ = assert_envelope_17_keys(&ti.stdout);

        let tbl = execute_cli(
            &sv(&["r003-lab", "--format", "table", "titrate", "--acid", "ch3cooh", "--c-acid-m", "0.01", "--equiv", "0.5"]),
            false,
        );
        assert_eq!(tbl.exit_code, 0);
        assert!(tbl.stdout.contains("Claim Passport: Estimated"));

        // Planted negative 1: T = 6000 K -> exit 2, FCHEM-CLM-OUT-OF-REGIME
        let n1 = execute_cli(
            &sv(&["r003-lab", "equilibrate", "--mix", "H2:2,O2:1", "--mode", "tp", "--t-k", "6000", "--p-pa", "101325"]),
            false,
        );
        assert_eq!(n1.exit_code, 2);
        let ne1 = assert_envelope_17_keys(&n1.stdout);
        assert_eq!(ne1.get("refusal").and_then(|r| r.get("code")).and_then(JsonValue::as_str), Some("FCHEM-CLM-OUT-OF-REGIME"));

        // Planted negative 2: I = 0.5 M titration -> exit 2, FCHEM-CLM-OUT-OF-REGIME
        let n2 = execute_cli(
            &sv(&["r003-lab", "titrate", "--acid", "h3po4", "--c-acid-m", "0.5", "--equiv", "1.0"]),
            false,
        );
        assert_eq!(n2.exit_code, 2);
        let ne2 = assert_envelope_17_keys(&n2.stdout);
        assert_eq!(ne2.get("refusal").and_then(|r| r.get("code")).and_then(JsonValue::as_str), Some("FCHEM-CLM-OUT-OF-REGIME"));

        // Planted negative 3: unbalanced custom JSON mechanism -> exit 2, FCHEM-ID-COMPOSITION-UNCLOSED
        let tmp_bad = env::temp_dir().join("r003_lab_unbalanced_test.json");
        let bad_json = r#"{"mechanism_id":"bad-unbal","mechanism_version":1,"rate_units":"m-mol-s-J","reactions":[{"id":"r-bad","reactants":{"CH4":1,"O2":1},"products":{"CO2":1,"H2O":1},"reversible":true,"arrhenius":{"a":1.0e6,"b":0.0,"ea":50000.0}}]}"#;
        fs::write(&tmp_bad, bad_json).expect("write temp unbalanced mech");
        let n3 = execute_cli(
            &sv(&["r003-lab", "reactor", "--mech", tmp_bad.to_str().unwrap(), "--mix", "H2:1", "--mode", "uv", "--t-k", "1000", "--p-pa", "101325", "--t-end-s", "0.001"]),
            false,
        );
        assert_eq!(n3.exit_code, 2, "n3: {}", n3.stdout);
        let ne3 = assert_envelope_17_keys(&n3.stdout);
        assert_eq!(ne3.get("refusal").and_then(|r| r.get("code")).and_then(JsonValue::as_str), Some("FCHEM-ID-COMPOSITION-UNCLOSED"));

        // Planted negative 4: --sensitivity --as-confidence-interval -> exit 2, FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL
        let n4 = execute_cli(
            &sv(&["r003-lab", "reactor", "--mech", "ohmech", "--mix", "H2:2,O2:1", "--mode", "uv", "--t-k", "1000", "--p-pa", "101325", "--t-end-s", "0.001", "--sensitivity", "--as-confidence-interval"]),
            false,
        );
        assert_eq!(n4.exit_code, 2);
        let ne4 = assert_envelope_17_keys(&n4.stdout);
        assert_eq!(ne4.get("refusal").and_then(|r| r.get("code")).and_then(JsonValue::as_str), Some("FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL"));

        // Emit E2E transcript block for offline validate_envelope_v1.py verification!
        println!("<<<ARTIFACT:r003_lab_e2e.jsonl>>>");
        for r in [&r1, &rx1, &pen, &fl, &mx, &cu, &bz, &ti, &n1, &n2, &n3, &n4] {
            print!("{}", r.stdout);
        }
        println!("<<<END:r003_lab_e2e.jsonl>>>");
    }
}
