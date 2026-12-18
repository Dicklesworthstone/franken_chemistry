#![forbid(unsafe_code)]
//! `r004-abinitio` (`FW-54.12`, `ADR-125`) — Standalone off-graph pure-Rust *ab initio*
//! quantum chemistry, transition-state search, RRHO/quasi-RRHO -> `NASA-9` + Eyring TST
//! compiler, and live `fs-gas` reactor CLI binary.
//!
//! Emits schema-valid single-line `fchem.cli-envelope.v1` JSON (`FW-51.01`,
//! `docs/delivery/FW-51/fchem_envelope_v1.schema.json`) or `--format table` summaries.
//!
//! Exit codes:
//! - `0`: ok (`Estimated` or `NoClaim` for `--help-json` / `--help` / `--version`)
//! - `1`: usage / IO error
//! - `2`: typed domain / epistemic / convergence refusal (`FCHEM-*` envelope on stdout)
//! - `3`: `RULE 1.1` / preflight resource-envelope refusal (`FCHEM-RUNG-BUDGET` or
//!   `FCHEM-GYM-EXCEEDS-MACHINE-LAW`) in `< 1 s` before launching SCF/NEB.
//!
//! Epistemic & safety invariants:
//! - Strictly `provenance: "off-graph-probe:r004-abinitio"`, `claim_class: "Estimated"`
//!   (or `"NoClaim"` / `"Refused"`), `admitted: false`, `grants: []`, `writes_to_chemdb: false`.
//! - Never writes into `data/chemdb/` (`NL-01` / `NL-05`); `--out-nasa9` stamps `origin: "Computed"`.
//! - `#![forbid(unsafe_code)]`, zero C/C++/Fortran/Python FFI (`NONGOAL-04`).

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};
use std::process;
use std::time::Instant;

use fchem_molgraph::smiles::read_smiles;
use fs_gas::chemistry::{IsochoricKineticsMethod, IsochoricKineticsSolve, IsochoricReactor};
use fs_qty::{Amount, Temperature, Time, Volume};
use fs_thermochem::equilibrium::composition::IdealGasEquilibriumV1;
use fs_thermochem::kinetics::{ElementaryReactionV1, IdealGasKineticsV1};
use fs_thermochem::{
    ChargeVector, ElementId, ElementalMatrix, ReactionId, SpeciesId,
    UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K,
};
use r004_abinitio::basis::{BasisName, build_molecular_basis, load_basis};
use r004_abinitio::dft::{
    DftConfig, DftResult, GridPreset, XcFunctional, build_molecular_grid, run_dft,
    run_dft_with_uks_guess,
};
use r004_abinitio::geom3d::{
    EmbedConfig, Geometry3d, LengthUnit, embed_smiles, expand_molecule, read_xyz, write_xyz,
};
use r004_abinitio::grad::{
    AimdConfig, AtomIsotope, OptConfig, QmEngineSpec, QuantumMethodSpec, StationaryKind,
    analyze_harmonic_hessian, classify_stationary_point, compute_cartesian_hessian_fd,
    compute_dft_gradient_with_d3, compute_energy_and_gradient, optimize_geometry_qm,
    resolve_isotope_masses_da, run_nve_aimd_qm,
};
use r004_abinitio::integrals::{EriEngine, compute_1e_integrals};
use r004_abinitio::neb::{
    CiNebConfig, IdppConfig, IrcConfig, PrfoConfig, ReferenceBasin, TsConfirmConfig,
    confirm_from_harmonic, confirm_transition_state_with_eval, format_xyz_trajectory,
    generate_idpp_band, perceive_basin_identity, qm_eval_fn, refine_ts_prfo_nd, run_ci_neb_nd,
};
use r004_abinitio::scf::{ScfConfig, ScfError, ScfResult, run_scf};
use r004_abinitio::thermo_compile::{
    CompileSpeciesOpts, CompiledNasa9Species, NASA9_T_MAX_K, NASA9_T_MIN_K, NASA9_T_SEAM_K,
    QuasiRrhoMode, RrhoSpeciesInput, STANDARD_PRESSURE_1BAR_PA, TstFitOpts, codata_atomic_ref,
    compile_eyring_tst_rate, compile_species_nasa9, detect_rotational_symmetry_number,
    elemental_counts,
};
use r004_abinitio::{AngularConvention, PROVENANCE_TAG};

const FCHEM_VERSION: &str = env!("CARGO_PKG_VERSION");
/// The source revision `build.rs` recorded: `FCHEM_GIT_REV` when set, else `git rev-parse HEAD` with `-dirty` for
/// local changes to the probe's inputs, else `unavailable`. Never a fixed string.
const GIT_REV: &str = env!("FCHEM_BUILD_GIT_REV");
const FRANKENSIM_REV: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";
const TOOLCHAIN_ID: &str = "nightly-2026-08-31";
const MAX_INPUT_FILE_BYTES: u64 = 16 * 1024 * 1024;
const RULE11_MAX_CORES: usize = 8;
const RULE11_MAX_RSS_MIB: u64 = 16_384;
const RULE11_MAX_WALL_S: u64 = 3_600;
const DEFAULT_MAX_AO: usize = 250;

const REGISTERED_CODES: &[&str] = &[
    "FCHEM-CLM-OUT-OF-REGIME",
    "FCHEM-CLM-RUN-DERIVED-ANCHOR",
    "FCHEM-DATA-ROLE-DESTINATION",
    "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
    "FCHEM-ID-UNKNOWN-ELEMENT",
    "FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED",
    "FCHEM-IO-GRAPH-SIZE-CAP",
    "FCHEM-IO-SMILES-STEREO-AMBIG",
    "FCHEM-IO-SMILES-SYNTAX",
    "FCHEM-IO-SMILES-VALENCE",
    "FCHEM-IO-XYZ-COLUMN-MISMATCH",
    "FCHEM-IO-XYZ-PBC-MISMATCH",
    "FCHEM-IO-XYZ-UNIT-AMBIG",
    "FCHEM-NUM-NONFINITE",
    "FCHEM-NUM-OVERFLOW",
    "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
    "FCHEM-RUNG-BUDGET",
    "FCHEM-RUNG-LICENCE",
    "FCHEM-RUNG-MLIP-OOD",
    "FCHEM-RUNG-OUT-OF-DOMAIN",
    "FCHEM-RUNG-SOURCE-UNRESOLVED",
];

fn is_registered_code(code: &str) -> bool {
    REGISTERED_CODES.contains(&code)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputFormat {
    Jsonl,
    Table,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MethodChoice {
    Rhf,
    Uhf,
    Svwn5,
    Pbe,
    Pbe0,
}

impl MethodChoice {
    fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "rhf" => Some(Self::Rhf),
            "uhf" => Some(Self::Uhf),
            "svwn5" | "lda" => Some(Self::Svwn5),
            "pbe" => Some(Self::Pbe),
            "pbe0" => Some(Self::Pbe0),
            _ => None,
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Rhf => "rhf",
            Self::Uhf => "uhf",
            Self::Svwn5 => "svwn5",
            Self::Pbe => "pbe",
            Self::Pbe0 => "pbe0",
        }
    }

    const fn is_dft(self) -> bool {
        matches!(self, Self::Svwn5 | Self::Pbe | Self::Pbe0)
    }

    const fn is_hybrid(self) -> bool {
        matches!(self, Self::Pbe0)
    }

    const fn xc(self) -> Option<XcFunctional> {
        match self {
            Self::Svwn5 => Some(XcFunctional::Svwn5),
            Self::Pbe => Some(XcFunctional::Pbe),
            Self::Pbe0 => Some(XcFunctional::Pbe0),
            Self::Rhf | Self::Uhf => None,
        }
    }
}

fn parse_basis(s: &str) -> Option<BasisName> {
    match s.to_ascii_lowercase().as_str() {
        "sto-3g" | "sto3g" => Some(BasisName::Sto3g),
        "3-21g" | "321g" => Some(BasisName::Pople321g),
        "6-31g*" | "6-31gs" | "6-31g(d)" => Some(BasisName::Pople631gStar),
        "6-31+g*" | "6-31pgs" | "6-31+g(d)" => Some(BasisName::Pople631PlusGStar),
        "def2-svp" | "def2svp" => Some(BasisName::Def2Svp),
        _ => None,
    }
}

fn parse_grid(s: &str) -> Option<GridPreset> {
    match s.to_ascii_lowercase().as_str() {
        "coarse" => Some(GridPreset::Coarse),
        "medium" => Some(GridPreset::Medium),
        "fine" => Some(GridPreset::Fine),
        _ => None,
    }
}

const fn grid_name(g: GridPreset) -> &'static str {
    match g {
        GridPreset::TinyControl => "TinyControl",
        GridPreset::Coarse => "Coarse",
        GridPreset::Medium => "Medium",
        GridPreset::Fine => "Fine",
        GridPreset::Custom { .. } => "Custom",
    }
}

fn default_angular(basis: BasisName) -> AngularConvention {
    match basis {
        BasisName::Def2Svp => AngularConvention::Sph,
        BasisName::Sto3g
        | BasisName::Pople321g
        | BasisName::Pople631gStar
        | BasisName::Pople631PlusGStar => AngularConvention::Cart,
    }
}

fn parse_unit(s: &str) -> Option<LengthUnit> {
    match s.to_ascii_lowercase().as_str() {
        "ang" | "angstrom" | "angstroms" | "a" => Some(LengthUnit::Angstrom),
        "bohr" | "au" | "a0" => Some(LengthUnit::Bohr),
        _ => None,
    }
}

#[derive(Clone, Debug)]
struct CliError {
    exit_code: i32,
    code: &'static str,
    what: String,
    fix: String,
    deciding_experiment: Option<String>,
}

impl CliError {
    fn usage(what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            exit_code: 1,
            code: "FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED",
            what: what.into(),
            fix: fix.into(),
            deciding_experiment: None,
        }
    }

    fn refusal(
        code: &'static str,
        what: impl Into<String>,
        fix: impl Into<String>,
        deciding: Option<String>,
    ) -> Self {
        let exit_code = if code == "FCHEM-RUNG-BUDGET" || code == "FCHEM-GYM-EXCEEDS-MACHINE-LAW" {
            3
        } else {
            2
        };
        Self {
            exit_code,
            code,
            what: what.into(),
            fix: fix.into(),
            deciding_experiment: deciding,
        }
    }

    fn budget(code: &'static str, what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            exit_code: 3,
            code,
            what: what.into(),
            fix: fix.into(),
            deciding_experiment: Some(
                "Reduce system size/basis (e.g. sto-3g or smaller fragment) or seek written OPEN-OWN-02 campaign approval."
                    .to_owned(),
            ),
        }
    }

    fn from_scf(e: ScfError) -> Self {
        // Runtime SCF/BFGS convergence refusals exit 2 (preflight/RULE 1.1 caps use `Self::budget` -> exit 3).
        Self {
            exit_code: 2,
            code: e.code,
            what: e.message,
            fix: e.remediation.to_owned(),
            deciding_experiment: None,
        }
    }
}

#[derive(Clone, Debug)]
struct Residual {
    name: &'static str,
    value: f64,
    unit: &'static str,
    tolerance: Option<f64>,
}

#[derive(Clone, Debug)]
struct CommonOpts {
    smiles: Option<String>,
    xyz: Option<String>,
    unit: Option<LengthUnit>,
    method: MethodChoice,
    basis: BasisName,
    angular: Option<AngularConvention>,
    grid: GridPreset,
    charge: Option<i32>,
    mult: Option<u32>,
    d3bj: bool,
    level_shift: f64,
    max_iter: usize,
    seed: u64,
    strict_stereo: bool,
    threads: usize,
    limit_wall_s: u64,
    limit_rss_mib: u64,
    max_ao: usize,
    format: OutputFormat,
    canonical_timing: bool,
    isotopes: Option<String>,
}

impl Default for CommonOpts {
    fn default() -> Self {
        let default_threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get().clamp(1, RULE11_MAX_CORES));
        Self {
            smiles: None,
            xyz: None,
            unit: None,
            method: MethodChoice::Pbe,
            basis: BasisName::Def2Svp,
            angular: None,
            grid: GridPreset::Medium,
            charge: None,
            mult: None,
            d3bj: false,
            level_shift: 0.0,
            max_iter: 180,
            seed: 42,
            strict_stereo: false,
            threads: default_threads,
            limit_wall_s: RULE11_MAX_WALL_S,
            limit_rss_mib: RULE11_MAX_RSS_MIB,
            max_ao: DEFAULT_MAX_AO,
            format: OutputFormat::Jsonl,
            canonical_timing: false,
            isotopes: None,
        }
    }
}

impl CommonOpts {
    fn resolved_angular(&self) -> AngularConvention {
        self.angular.unwrap_or_else(|| default_angular(self.basis))
    }

    fn validate_rule11(&self) -> Result<(), CliError> {
        if self.threads == 0 || self.threads > RULE11_MAX_CORES {
            return Err(CliError::budget(
                "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                format!(
                    "--threads {} violates RULE 1.1 envelope (1..={RULE11_MAX_CORES})",
                    self.threads
                ),
                format!("Pass --threads within 1..={RULE11_MAX_CORES}."),
            ));
        }
        if self.limit_wall_s == 0 || self.limit_wall_s > RULE11_MAX_WALL_S {
            return Err(CliError::budget(
                "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                format!(
                    "--max-wall-s {} violates RULE 1.1 envelope (1..={RULE11_MAX_WALL_S} s)",
                    self.limit_wall_s
                ),
                format!("Pass --max-wall-s within 1..={RULE11_MAX_WALL_S}."),
            ));
        }
        if self.limit_rss_mib == 0 || self.limit_rss_mib > RULE11_MAX_RSS_MIB {
            return Err(CliError::budget(
                "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                format!(
                    "--max-rss-mib {} violates RULE 1.1 envelope (1..={RULE11_MAX_RSS_MIB} MiB)",
                    self.limit_rss_mib
                ),
                format!("Pass --max-rss-mib within 1..={RULE11_MAX_RSS_MIB}."),
            ));
        }
        if self.mult == Some(0) {
            return Err(CliError::refusal(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                "--mult must be >= 1 (2S + 1)",
                "Pass --mult 1 for singlet, 2 for doublet, 3 for triplet, etc.",
                None,
            ));
        }
        if self.d3bj && !self.method.is_dft() {
            return Err(CliError::refusal(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!(
                    "--d3bj dispersion requires a DFT method (svwn5/pbe/pbe0), got {}",
                    self.method.as_str()
                ),
                "Switch --method to pbe or pbe0, or omit --d3bj.",
                None,
            ));
        }
        if !self.level_shift.is_finite() || self.level_shift < 0.0 {
            return Err(CliError::usage(
                format!("--level-shift must be finite and >= 0.0, got {}", self.level_shift),
                "Pass e.g. --level-shift 0.25.",
            ));
        }
        Ok(())
    }

    fn build_qm_spec(&self, charge: i32, spin_2s: u32, grid_override: Option<GridPreset>) -> Result<QmEngineSpec, CliError> {
        let ang = self.resolved_angular();
        let method = match self.method {
            MethodChoice::Rhf => {
                if spin_2s != 0 {
                    return Err(CliError::refusal(
                        "FCHEM-RUNG-OUT-OF-DOMAIN",
                        format!("RHF requires singlet multiplicity (mult=1), got mult={}", spin_2s + 1),
                        "Use --method uhf for open-shell systems.",
                        None,
                    ));
                }
                let mut c = ScfConfig::rhf(charge);
                c.max_iter = self.max_iter;
                c.level_shift_eh = self.level_shift;
                c.n_threads = self.threads;
                QuantumMethodSpec::Hf(c)
            }
            MethodChoice::Uhf => {
                let mut c = ScfConfig::uhf(charge, spin_2s);
                c.max_iter = self.max_iter;
                c.level_shift_eh = self.level_shift;
                c.n_threads = self.threads;
                QuantumMethodSpec::Hf(c)
            }
            MethodChoice::Svwn5 | MethodChoice::Pbe | MethodChoice::Pbe0 => {
                let xc = self.method.xc().expect("dft xc");
                let mut c = if spin_2s > 0 {
                    DftConfig::uks(xc, charge, spin_2s)
                } else {
                    DftConfig::rks(xc, charge)
                }
                .with_grid_preset(grid_override.unwrap_or(self.grid));
                c.d3bj = self.d3bj;
                c.max_iter = self.max_iter;
                c.level_shift_eh = self.level_shift;
                c.n_threads = self.threads;
                QuantumMethodSpec::Dft(c)
            }
        };
        let mut spec = QmEngineSpec::new(self.basis, method);
        spec.angular_override = Some(ang);
        Ok(spec)
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn fnum(x: f64) -> String {
    if !x.is_finite() {
        return "null".to_owned();
    }
    let v = if x == 0.0 { 0.0 } else { x };
    if v == 0.0 {
        "0.0".to_owned()
    } else if v.abs() >= 1.0e-4 && v.abs() < 1.0e8 {
        let s = format!("{v:.10}");
        let trimmed = s.trim_end_matches('0');
        if trimmed.ends_with('.') {
            format!("{trimmed}0")
        } else {
            trimmed.to_owned()
        }
    } else {
        format!("{v:.10e}")
    }
}

fn fnum_exact(x: f64) -> String {
    if !x.is_finite() {
        return "null".to_owned();
    }
    let v = if x == 0.0 { 0.0 } else { x };
    format!("{v:.17e}")
}

fn json_f64_vec(xs: &[f64]) -> String {
    let mut s = String::from("[");
    for (i, &x) in xs.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&fnum(x));
    }
    s.push(']');
    s
}

fn json_f64_vec_exact(xs: &[f64]) -> String {
    let mut s = String::from("[");
    for (i, &x) in xs.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&fnum_exact(x));
    }
    s.push(']');
    s
}

fn peak_rss_mib() -> f64 {
    if let Ok(txt) = fs::read_to_string("/proc/self/status") {
        for line in txt.lines() {
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                let kib: f64 = rest
                    .split_whitespace()
                    .next()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(0.0);
                return (kib / 1024.0).max(0.0);
            }
        }
    }
    0.0
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push(comp.as_os_str());
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn has_chemdb_segment_pair(path: &Path) -> bool {
    let comps: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    comps.windows(2).any(|w| w[0] == "data" && w[1] == "chemdb")
}

fn guard_no_chemdb_output(path: &str, flag: &str) -> Result<(), CliError> {
    let norm = path.replace('\\', "/");
    let raw = Path::new(&norm);
    let abs = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(raw)
    };
    let lex = normalize_lexical(&abs);
    let raw_lex = normalize_lexical(raw);

    // Resolve symlinks on the deepest existing ancestor so symlink escapes into data/chemdb fail closed.
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut probe = lex.as_path();
    let canonical_resolved = loop {
        if probe.exists() {
            let mut base = fs::canonicalize(probe).unwrap_or_else(|_| probe.to_path_buf());
            for seg in tail.iter().rev() {
                base.push(seg);
            }
            break base;
        }
        match (probe.file_name(), probe.parent()) {
            (Some(name), Some(parent)) => {
                tail.push(name.to_os_string());
                probe = parent;
            }
            _ => break lex.clone(),
        }
    };

    if has_chemdb_segment_pair(&raw_lex)
        || has_chemdb_segment_pair(&lex)
        || has_chemdb_segment_pair(&canonical_resolved)
    {
        return Err(CliError::refusal(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("{flag} path '{path}' targets protected measured corpus data/chemdb/ (NL-01/NL-05)"),
            "Write computed Estimated probe outputs outside data/chemdb/.",
            None,
        ));
    }
    Ok(())
}

fn write_atomic_checked(path: &str, bytes: &[u8], flag: &str) -> Result<(), CliError> {
    guard_no_chemdb_output(path, flag)?;
    let target = Path::new(path);
    if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| {
            CliError::usage(
                format!("failed to create directory for {flag} '{path}': {e}"),
                "Provide a writable destination path.",
            )
        })?;
    }
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let fname = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let tmp = parent.join(format!(".{fname}.tmp.{}", process::id()));
    fs::write(&tmp, bytes).map_err(|e| {
        CliError::usage(
            format!("failed to write {flag} '{path}': {e}"),
            "Check disk space and directory permissions.",
        )
    })?;
    fs::rename(&tmp, target).map_err(|e| {
        CliError::usage(
            format!("failed to finalize {flag} '{path}': {e}"),
            "Check destination directory permissions.",
        )
    })
}

fn read_bounded_utf8(path: &str, kind: &str) -> Result<String, CliError> {
    let f = fs::File::open(path).map_err(|e| {
        CliError::usage(
            format!("failed to open {kind} file '{path}': {e}"),
            format!("Verify that {kind} path exists and is readable UTF-8."),
        )
    })?;
    let mut buf = Vec::new();
    f.take(MAX_INPUT_FILE_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| {
            CliError::usage(
                format!("failed to read {kind} file '{path}': {e}"),
                "Provide a readable regular UTF-8 file.",
            )
        })?;
    if (buf.len() as u64) > MAX_INPUT_FILE_BYTES {
        return Err(CliError::budget(
            "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
            format!("{kind} file '{path}' exceeds {MAX_INPUT_FILE_BYTES}-byte input cap (RULE 1.1)"),
            "Provide an input file <= 16 MiB.",
        ));
    }
    String::from_utf8(buf).map_err(|e| {
        CliError::usage(
            format!("{kind} file '{path}' is not valid UTF-8: {e}"),
            "Save the file as valid UTF-8.",
        )
    })
}

fn count_aos_for_atomic_numbers(
    zs: &[u8],
    basis: BasisName,
    ang: AngularConvention,
) -> Result<usize, CliError> {
    let bs = load_basis(basis).map_err(|e| {
        CliError::refusal(e.code, e.message, e.remediation, None)
    })?;
    let mut total = 0usize;
    for &z in zs {
        let Some(elem) = bs.elements.get(&z) else {
            return Err(CliError::refusal(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("element Z={z} is outside embedded basis '{}'", basis.id()),
                "Embedded pure-Rust basis sets cover H..Ar (Z = 1..=18).",
                None,
            ));
        };
        for sh in &elem.shells {
            let l = sh.angular_momentum;
            let n_comp = match ang {
                AngularConvention::Cart => (l + 1) * (l + 2) / 2,
                AngularConvention::Sph => 2 * l + 1,
            };
            total = total.saturating_add(n_comp);
        }
    }
    Ok(total)
}

#[derive(Clone, Copy, Debug)]
struct PreflightEstimate {
    n_atoms: usize,
    n_ao: usize,
    est_rss_mib: f64,
    est_wall_s: f64,
}

fn preflight_check_zs(
    zs: &[u8],
    opts: &CommonOpts,
    eval_multiplier: f64,
) -> Result<PreflightEstimate, CliError> {
    if zs.is_empty() {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "molecule contains 0 atoms",
            "Provide a non-empty SMILES string or XYZ file.",
            None,
        ));
    }
    let ang = opts.resolved_angular();
    let n_ao = count_aos_for_atomic_numbers(zs, opts.basis, ang)?;
    // In-core 4-index ERI tensor (~n_ao^4 * 8 B) for n_ao <= 120; direct JK (~O(n_ao^2)) above.
    let n_f = n_ao as f64;
    let eri_bytes = if n_ao <= 120 {
        let pairs = n_f * (n_f + 1.0) * 0.5;
        pairs * (pairs + 1.0) * 0.5 * 8.0
    } else {
        n_f * n_f * 128.0
    };
    let grid_pts_per_atom = match opts.grid {
        GridPreset::TinyControl => 140.0,
        GridPreset::Coarse => 5_500.0,
        GridPreset::Medium => 44_250.0,
        GridPreset::Fine => 76_230.0,
        GridPreset::Custom { n_radial, .. } => (n_radial as f64) * 590.0,
    };
    let grid_bytes = if opts.method.is_dft() {
        (zs.len() as f64) * grid_pts_per_atom * 64.0
    } else {
        0.0
    };
    let est_rss_mib = 64.0 + (eri_bytes + grid_bytes) / (1024.0 * 1024.0);
    // Conservative calibrated O(n_ao^4) + O(N_grid * n_ao^2) single-point estimate [s].
    let method_scale = if opts.method.is_hybrid() {
        2.5
    } else if opts.method.is_dft() {
        1.2
    } else {
        0.6
    };
    let t_sp_s = method_scale * (1.2e-8 * n_f.powi(4) + 3.0e-5 * (zs.len() as f64) * n_f * n_f)
        / (opts.threads as f64).powf(0.65);
    let est_wall_s = t_sp_s * eval_multiplier.max(1.0);
    if n_ao > opts.max_ao {
        return Err(CliError::budget(
            "FCHEM-RUNG-BUDGET",
            format!(
                "preflight budget refusal: N_ao={n_ao} ({} atoms, {}) exceeds cap max_ao={} (est_wall={est_wall_s:.1}s, est_rss={est_rss_mib:.1} MiB)",
                zs.len(),
                opts.basis.id(),
                opts.max_ao
            ),
            "Use a smaller basis (e.g. sto-3g), reduce fragment size, or obtain OPEN-OWN-02 approval.",
        ));
    }
    if est_rss_mib > (opts.limit_rss_mib as f64) {
        return Err(CliError::budget(
            "FCHEM-RUNG-BUDGET",
            format!(
                "preflight budget refusal: estimated RSS {est_rss_mib:.1} MiB exceeds --max-rss-mib {}",
                opts.limit_rss_mib
            ),
            "Reduce basis set or system size to stay within RULE 1.1 <= 16384 MiB.",
        ));
    }
    if est_wall_s > (opts.limit_wall_s as f64) {
        return Err(CliError::budget(
            "FCHEM-RUNG-BUDGET",
            format!(
                "preflight budget refusal: projected wall time {est_wall_s:.1}s exceeds --max-wall-s {}s (N_ao={n_ao}, eval_mult={eval_multiplier:.1})",
                opts.limit_wall_s
            ),
            "Use --grid coarse, smaller --basis, fewer steps/images, or raise --max-wall-s <= 3600.",
        ));
    }
    Ok(PreflightEstimate {
        n_atoms: zs.len(),
        n_ao,
        est_rss_mib,
        est_wall_s,
    })
}

fn validate_spin_parity(zs: &[u8], charge: i32, mult: u32) -> Result<(usize, u32), CliError> {
    let z_sum: i64 = zs.iter().map(|&z| i64::from(z)).sum();
    let n_e_i = z_sum - i64::from(charge);
    if n_e_i < 0 {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("negative electron count (sum Z={z_sum}, charge={charge} -> N_e={n_e_i})"),
            "Provide a physically valid net molecular --charge.",
            None,
        ));
    }
    let n_e = usize::try_from(n_e_i).map_err(|_| {
        CliError::refusal(
            "FCHEM-NUM-OVERFLOW",
            "electron count overflow",
            "Provide a smaller molecule.",
            None,
        )
    })?;
    let spin_2s = mult.saturating_sub(1);
    let s_usize = spin_2s as usize;
    if s_usize > n_e || !(n_e - s_usize).is_multiple_of(2) {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!(
                "impossible spin parity: N_e={n_e} (sum Z={z_sum}, charge={charge}) is incompatible with multiplicity {mult} (2S={spin_2s})"
            ),
            if n_e.is_multiple_of(2) {
                "Even electron count requires odd multiplicity (--mult 1, 3, 5, ...)."
            } else {
                "Odd electron count requires even multiplicity (--mult 2, 4, 6, ...)."
            },
            None,
        ));
    }
    Ok((n_e, spin_2s))
}

fn preflight_smiles_before_embed(
    smiles: &str,
    opts: &CommonOpts,
    eval_multiplier: f64,
) -> Result<(PreflightEstimate, i32), CliError> {
    let mol = read_smiles(smiles).map_err(|e| {
        let code = match e.code.as_str() {
            "FCHEM-IO-SMILES-STEREO-AMBIG" => "FCHEM-IO-SMILES-STEREO-AMBIG",
            "FCHEM-IO-SMILES-VALENCE" => "FCHEM-IO-SMILES-VALENCE",
            "FCHEM-IO-GRAPH-SIZE-CAP" => "FCHEM-IO-GRAPH-SIZE-CAP",
            _ => "FCHEM-IO-SMILES-SYNTAX",
        };
        CliError::refusal(
            code,
            format!("failed to parse SMILES '{smiles}': {e}"),
            "Check SMILES syntax/valence, or pass --xyz <path> --unit angstrom|bohr --charge Q --mult M for open-shell radicals.",
            None,
        )
    })?;
    let exp = expand_molecule(&mol, opts.strict_stereo).map_err(|e| {
        CliError::refusal(e.code, e.message, e.remediation, None)
    })?;
    let zs: Vec<u8> = exp.atomic_numbers.clone();
    let charge = opts.charge.unwrap_or(exp.total_charge);
    let mult = opts.mult.unwrap_or(1);
    let _ = validate_spin_parity(&zs, charge, mult)?;
    let pf = preflight_check_zs(&zs, opts, eval_multiplier)?;
    Ok((pf, charge))
}

fn load_geometry(
    smiles: Option<&str>,
    xyz: Option<&str>,
    opts: &CommonOpts,
    eval_multiplier: f64,
) -> Result<(Geometry3d, PreflightEstimate, Vec<u8>), CliError> {
    match (smiles, xyz) {
        (Some(_), Some(_)) => Err(CliError::usage(
            "pass either --smiles or --xyz, not both",
            "Specify a single geometry source.",
        )),
        (None, None) => Err(CliError::usage(
            "missing required geometry input (--smiles <str> or --xyz <path>)",
            "Pass e.g. --smiles 'O' or --xyz water.xyz --unit angstrom.",
        )),
        (Some(smi), None) => {
            let (pf, charge) = preflight_smiles_before_embed(smi, opts, eval_multiplier)?;
            let mut g = embed_smiles(
                smi,
                EmbedConfig {
                    seed: opts.seed,
                    strict_stereo: opts.strict_stereo,
                    max_conformers: 1,
                    num_trials: 4,
                    rmsd_threshold_ang: 0.25,
                    ..EmbedConfig::default()
                },
            )
            .map_err(|e| CliError::refusal(e.code, e.message, e.remediation, None))?;
            g.charge = charge;
            g.spin_2s = opts.mult.unwrap_or(1) - 1;
            Ok((g, pf, format!("smiles:{smi}").into_bytes()))
        }
        (None, Some(path)) => {
            let txt = read_bounded_utf8(path, "XYZ")?;
            let mut g = read_xyz(&txt, opts.unit)
                .map_err(|e| CliError::refusal(e.code, e.message, e.remediation, None))?;
            let charge = opts.charge.unwrap_or(g.charge);
            let mult = opts.mult.unwrap_or_else(|| g.spin_2s.saturating_add(1));
            let _ = validate_spin_parity(&g.atomic_numbers, charge, mult)?;
            let pf = preflight_check_zs(&g.atomic_numbers, opts, eval_multiplier)?;
            g.charge = charge;
            g.spin_2s = mult - 1;
            Ok((g, pf, txt.into_bytes()))
        }
    }
}

fn load_endpoint_arg(
    spec_str: &str,
    opts: &CommonOpts,
    eval_multiplier: f64,
) -> Result<(Geometry3d, PreflightEstimate, Vec<u8>), CliError> {
    let is_file = spec_str.ends_with(".xyz")
        || spec_str.ends_with(".extxyz")
        || spec_str.contains('/')
        || spec_str.contains('\\');
    if is_file {
        load_geometry(None, Some(spec_str), opts, eval_multiplier)
    } else {
        load_geometry(Some(spec_str), None, opts, eval_multiplier)
    }
}

fn parse_isotopes(zs: &[u8], raw: Option<&str>) -> Result<Vec<AtomIsotope>, CliError> {
    let mut out: Vec<AtomIsotope> = zs.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let Some(spec) = raw else {
        return Ok(out);
    };
    for tok in spec.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let Some((idx_s, iso_s)) = tok.split_once(':') else {
            return Err(CliError::usage(
                format!("invalid --isotopes token '{tok}' (expected '<index>:<A><Sym>', e.g. '0:2H')"),
                "Pass comma-separated pairs like --isotopes '1:2H,2:2H'.",
            ));
        };
        let idx: usize = idx_s.parse().map_err(|_| {
            CliError::usage(
                format!("invalid atom index '{idx_s}' in --isotopes"),
                "Use 0-based atom indices.",
            )
        })?;
        if idx >= zs.len() {
            return Err(CliError::refusal(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("--isotopes atom index {idx} out of range (n_atoms={})", zs.len()),
                format!("Use indices in 0..{}.", zs.len()),
                None,
            ));
        }
        let (mass_num, sym_opt): (u16, &str) = if iso_s.eq_ignore_ascii_case("D") {
            (2, "H")
        } else if iso_s.eq_ignore_ascii_case("T") {
            (3, "H")
        } else {
            let split_pos = iso_s
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(iso_s.len());
            if split_pos == 0 {
                return Err(CliError::usage(
                    format!("missing mass number in --isotopes token '{tok}'"),
                    "Use e.g. '1:2H' or '0:13C' or '1:D'.",
                ));
            }
            let a: u16 = iso_s[..split_pos].parse().map_err(|_| {
                CliError::usage(
                    format!("invalid mass number in '{tok}'"),
                    "Provide a positive integer mass number.",
                )
            })?;
            (a, &iso_s[split_pos..])
        };
        if !sym_opt.is_empty() {
            let expected = elem_symbol(zs[idx]);
            if !sym_opt.eq_ignore_ascii_case(expected) {
                return Err(CliError::refusal(
                    "FCHEM-RUNG-OUT-OF-DOMAIN",
                    format!(
                        "--isotopes token '{tok}' element '{sym_opt}' disagrees with atom {idx} ({expected}, Z={})",
                        zs[idx]
                    ),
                    "Match isotope element symbol to the atom at that index.",
                    None,
                ));
            }
        }
        out[idx] = AtomIsotope::with_mass_number(zs[idx], mass_num);
    }
    // Validate isotope table lookup immediately.
    let _ = resolve_isotope_masses_da(&out).map_err(CliError::from_scf)?;
    Ok(out)
}

const fn elem_symbol(z: u8) -> &'static str {
    match z {
        1 => "H",
        2 => "He",
        3 => "Li",
        4 => "Be",
        5 => "B",
        6 => "C",
        7 => "N",
        8 => "O",
        9 => "F",
        10 => "Ne",
        11 => "Na",
        12 => "Mg",
        13 => "Al",
        14 => "Si",
        15 => "P",
        16 => "S",
        17 => "Cl",
        18 => "Ar",
        _ => "X",
    }
}

fn run_single_point(
    atoms: &[(u8, [f64; 3])],
    spec: &QmEngineSpec,
) -> Result<SinglePointOut, CliError> {
    let basis = build_molecular_basis(spec.basis, spec.angular_override, atoms)
        .map_err(|e| CliError::refusal(e.code, e.message, e.remediation, None))?;
    match spec.method {
        QuantumMethodSpec::Hf(cfg) => {
            let r: ScfResult = run_scf(&basis, atoms, &cfg).map_err(CliError::from_scf)?;
            Ok(SinglePointOut {
                method_label: cfg.method.as_str().to_owned(),
                total_energy_eh: r.total_energy_eh,
                electronic_energy_eh: r.electronic_energy_eh,
                nuclear_repulsion_eh: r.nuclear_repulsion_eh,
                e_disp_eh: 0.0,
                n_ao: r.n_ao,
                n_mo: r.n_mo,
                n_electrons: r.n_electrons,
                charge: r.charge,
                spin_2s: r.spin_2s,
                iterations: r.iterations,
                converged: r.converged,
                final_delta_e_eh: r.final_delta_e_eh,
                final_diis_rms: r.final_diis_rms,
                s_squared: r.s_squared,
                s_squared_exact: r.s_squared_exact,
                spin_contaminated: r.spin_contaminated,
                delta_n_e: 0.0,
                dipole_debye: r.dipole_debye,
                dipole_norm_debye: r.dipole_norm_debye,
                mulliken_charges: r.mulliken_charges,
                d3bj_applied: false,
            })
        }
        QuantumMethodSpec::Dft(cfg) => {
            let r: DftResult = run_dft(&basis, atoms, &cfg).map_err(CliError::from_scf)?;
            Ok(SinglePointOut {
                method_label: QuantumMethodSpec::Dft(cfg).label(),
                total_energy_eh: r.total_energy_eh,
                electronic_energy_eh: r.electronic_energy_eh,
                nuclear_repulsion_eh: r.nuclear_repulsion_eh,
                e_disp_eh: r.e_disp_eh,
                n_ao: r.n_ao,
                n_mo: r.n_mo,
                n_electrons: r.n_electrons,
                charge: r.charge,
                spin_2s: r.spin_2s,
                iterations: r.iterations,
                converged: r.converged,
                final_delta_e_eh: r.final_delta_e_eh,
                final_diis_rms: r.final_diis_rms,
                s_squared: r.s_squared,
                s_squared_exact: r.s_squared_exact,
                spin_contaminated: r.spin_contaminated,
                delta_n_e: r.electron_count_err,
                dipole_debye: r.dipole_debye,
                dipole_norm_debye: r.dipole_norm_debye,
                mulliken_charges: r.mulliken_charges,
                d3bj_applied: r.convention.d3bj_applied,
            })
        }
    }
}

struct SinglePointOut {
    method_label: String,
    total_energy_eh: f64,
    electronic_energy_eh: f64,
    nuclear_repulsion_eh: f64,
    e_disp_eh: f64,
    n_ao: usize,
    n_mo: usize,
    n_electrons: usize,
    charge: i32,
    spin_2s: u32,
    iterations: usize,
    converged: bool,
    final_delta_e_eh: f64,
    final_diis_rms: f64,
    s_squared: f64,
    s_squared_exact: f64,
    spin_contaminated: bool,
    delta_n_e: f64,
    dipole_debye: [f64; 3],
    dipole_norm_debye: f64,
    mulliken_charges: Vec<f64>,
    d3bj_applied: bool,
}

fn compute_hessian_adiabatic(
    isotopes: &[AtomIsotope],
    coords_bohr: &[[f64; 3]],
    spec: &QmEngineSpec,
    step_bohr: f64,
) -> Result<r004_abinitio::grad::HarmonicAnalysis, CliError> {
    let masses = resolve_isotope_masses_da(isotopes).map_err(CliError::from_scf)?;
    let zs: Vec<u8> = isotopes.iter().map(|a| a.atomic_number).collect();
    let hess = if let QuantumMethodSpec::Dft(cfg) = spec.method
        && cfg.spin_2s > 0
    {
        struct WarmOut {
            g: Vec<[f64; 3]>,
            pa: Vec<f64>,
            pb: Vec<f64>,
        }
        let eval_w = |c: &[[f64; 3]], guess: Option<(&[f64], &[f64])>| -> Result<WarmOut, ScfError> {
            let atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(c.iter().copied()).collect();
            let basis = build_molecular_basis(spec.basis, spec.angular_override, &atoms).map_err(|e| {
                ScfError {
                    code: e.code,
                    message: e.message,
                    remediation: e.remediation,
                }
            })?;
            let one_e = compute_1e_integrals(&basis, &atoms, cfg.dipole_origin_bohr)?;
            let eri = EriEngine::build(&basis, cfg.eri_config)?;
            let grid = build_molecular_grid(
                &atoms,
                cfg.grid_preset,
                cfg.radial_scheme,
                cfg.grid_prune_tol,
            )?;
            let dft = match guess {
                Some(g) => run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, &cfg, Some(g))
                    .or_else(|_| run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, &cfg, None))?,
                None => run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, &cfg, None)?,
            };
            let gr = compute_dft_gradient_with_d3(
                &basis,
                &atoms,
                &one_e,
                &grid,
                &dft,
                &cfg,
                spec.custom_d3bj_table.as_ref(),
                &spec.grad_options,
            )?;
            Ok(WarmOut {
                g: gr.total,
                pa: dft.p_alpha,
                pb: dft.p_beta,
            })
        };
        let base = eval_w(coords_bohr, None).map_err(CliError::from_scf)?;
        compute_cartesian_hessian_fd(coords_bohr, step_bohr, |c| {
            Ok(eval_w(c, Some((&base.pa, &base.pb)))?.g)
        })
        .map_err(CliError::from_scf)?
    } else {
        compute_cartesian_hessian_fd(coords_bohr, step_bohr, |c| {
            let atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(c.iter().copied()).collect();
            Ok(compute_energy_and_gradient(&atoms, spec)?.total)
        })
        .map_err(CliError::from_scf)?
    };
    analyze_harmonic_hessian(coords_bohr, &masses, &hess, -50.0).map_err(CliError::from_scf)
}

fn reorder_to_match_inventory(
    target_z: &[u8],
    src_z: &[u8],
    src_coords: &[[f64; 3]],
) -> Result<Vec<[f64; 3]>, CliError> {
    if target_z.len() != src_z.len() {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!(
                "endpoint atom count mismatch: reactant has {} atoms, product has {}",
                target_z.len(),
                src_z.len()
            ),
            "Reactant and product must contain identical elemental stoichiometry.",
            None,
        ));
    }
    let mut used = vec![false; src_z.len()];
    let mut mapped = Vec::with_capacity(target_z.len());
    for &z in target_z {
        let Some(pos) = src_z
            .iter()
            .enumerate()
            .position(|(i, &sz)| !used[i] && sz == z)
        else {
            return Err(CliError::refusal(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("endpoint stoichiometry mismatch for element Z={z}"),
                "Ensure reactant and product have exact matching atom inventories.",
                None,
            ));
        };
        used[pos] = true;
        mapped.push(src_coords[pos]);
    }
    Ok(mapped)
}

fn align_heavy_backbone_if_triatomic_isom(
    zs: &[u8],
    r: &[[f64; 3]],
    p: &[[f64; 3]],
) -> (Vec<[f64; 3]>, Vec<[f64; 3]>, bool) {
    // Rigidly align near-linear triatomic A-B-C isomerization (e.g. HCN <-> HNC) along the two
    // heaviest atoms on +z (preserving exact bond lengths via `[perp, 0, z_l]`) so collinear IDPP
    // transverse kick swings the migrating light atom cleanly without distorting endpoint energies.
    if zs.len() != 3 {
        return (r.to_vec(), p.to_vec(), false);
    }
    let mut order = [0usize, 1, 2];
    order.sort_by_key(|&i| zs[i]);
    let (light, h1, h2) = (order[0], order[1], order[2]);
    let project = |cs: &[[f64; 3]]| -> Option<Vec<[f64; 3]>> {
        let v = [
            cs[h2][0] - cs[h1][0],
            cs[h2][1] - cs[h1][1],
            cs[h2][2] - cs[h1][2],
        ];
        let d = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if d < 1.0e-6 {
            return None;
        }
        let u = [
            cs[light][0] - cs[h1][0],
            cs[light][1] - cs[h1][1],
            cs[light][2] - cs[h1][2],
        ];
        let z_l = (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]) / d;
        let perp = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2] - z_l * z_l)
            .max(0.0)
            .sqrt();
        if perp > 0.15 {
            return None;
        }
        let x_l = if perp <= 1.0e-4 { 0.0 } else { perp };
        let mut out = vec![[0.0; 3]; 3];
        out[h1] = [0.0, 0.0, 0.0];
        out[h2] = [0.0, 0.0, d];
        out[light] = [x_l, 0.0, z_l];
        Some(out)
    };
    if let (Some(ra), Some(pa)) = (project(r), project(p)) {
        (ra, pa, true)
    } else {
        (r.to_vec(), p.to_vec(), false)
    }
}

fn atomic_energies_for(zs: &[u8], opts: &CommonOpts) -> Result<BTreeMap<u8, f64>, CliError> {
    let mut unique = BTreeSet::new();
    for &z in zs {
        unique.insert(z);
    }
    let mut map = BTreeMap::new();
    for z in unique {
        let _ = codata_atomic_ref(z).map_err(CliError::from_scf)?;
        let spin_2s: u32 = match z {
            1 | 3 | 5 | 9 | 11 | 13 | 17 => 1,
            6 | 8 | 14 | 16 => 2,
            7 | 15 => 3,
            2 | 4 | 10 | 12 | 18 => 0,
            _ => {
                return Err(CliError::refusal(
                    "FCHEM-RUNG-OUT-OF-DOMAIN",
                    format!("unsupported isolated atom Z={z} for atomization enthalpy"),
                    "Supported elements cover H..Ar (Z = 1..=18).",
                    None,
                ));
            }
        };
        let mut atom_opts = opts.clone();
        if atom_opts.method == MethodChoice::Rhf && spin_2s > 0 {
            atom_opts.method = MethodChoice::Uhf;
        }
        let spec = atom_opts.build_qm_spec(0, spin_2s, None)?;
        let sp = run_single_point(&[(z, [0.0, 0.0, 0.0])], &spec)?;
        map.insert(z, sp.total_energy_eh);
    }
    Ok(map)
}

fn nasa9_card_json(c: &CompiledNasa9Species) -> String {
    format!(
        "{{\"schema\":\"fchem.r004.nasa9_card.v1\",\"origin\":\"Computed\",\"claim_class\":\"Estimated\",\"provenance\":{},\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false,\"species_id\":{},\"method\":{},\"basis\":{},\"grid\":{},\"charge\":{},\"spin_2s\":{},\"sigma_rot\":{},\"molar_mass_kg_per_mol\":{},\"t_min_k\":{},\"t_seam_k\":{},\"t_max_k\":{},\"dhf_0k_kj_mol\":{},\"dhf_298k_kj_mol\":{},\"s_298k_j_mol_k\":{},\"cp_298k_j_mol_k\":{},\"zpe_kj_mol\":{},\"seam_err_cp_over_r\":{},\"seam_err_h_over_rt\":{},\"seam_err_s_over_r\":{},\"min_cv_j_mol_k\":{},\"coeffs_low\":{},\"coeffs_high\":{},\"card_blake3\":{}}}",
        json_escape(PROVENANCE_TAG),
        json_escape(&c.species_id),
        json_escape(&c.method_label),
        json_escape(&c.basis_label),
        json_escape(&c.grid_label),
        c.charge,
        c.spin_2s,
        c.sigma_rot,
        fnum(c.molar_mass_kg_per_mol),
        fnum(c.t_min_k),
        fnum(c.t_seam_k),
        fnum(c.t_max_k),
        fnum(c.datum.dhf_0k_kj_mol),
        fnum(c.datum.dhf_298k_kj_mol),
        fnum(c.rrho_298.s_total_j_mol_k),
        fnum(c.rrho_298.cp_j_mol_k),
        fnum(c.rrho_298.zpe_kj_mol),
        fnum(c.seam_err_cp_over_r),
        fnum(c.seam_err_h_over_rt),
        fnum(c.seam_err_s_over_r),
        fnum(c.min_cv_j_mol_k),
        json_f64_vec_exact(&c.coeffs_low),
        json_f64_vec_exact(&c.coeffs_high),
        json_escape(&c.card_blake3),
    )
}

fn build_eq_bank(entries: &[(&CompiledNasa9Species, &[u8])]) -> Result<IdealGasEquilibriumV1, CliError> {
    let mut elem_set = BTreeSet::new();
    for &(_, zs) in entries {
        for sym in elemental_counts(zs).into_keys() {
            elem_set.insert(sym);
        }
    }
    let elems: Vec<&'static str> = elem_set.into_iter().collect();
    let elem_ids: Vec<ElementId> = elems
        .iter()
        .map(|s| ElementId::new(*s).expect("element id"))
        .collect();
    let sp_ids: Vec<SpeciesId> = entries
        .iter()
        .map(|(c, _)| c.model.species().clone())
        .collect();
    let mut rows = vec![vec![0i128; entries.len()]; elems.len()];
    for (col, &(_, zs)) in entries.iter().enumerate() {
        let cnts = elemental_counts(zs);
        for (row, &sym) in elems.iter().enumerate() {
            rows[row][col] = i128::from(*cnts.get(sym).unwrap_or(&0));
        }
    }
    let charges: Vec<i128> = entries.iter().map(|(c, _)| i128::from(c.charge)).collect();
    let models: Vec<_> = entries.iter().map(|(c, _)| c.model.clone()).collect();
    let em = ElementalMatrix::new(elem_ids, sp_ids.clone(), rows).map_err(|e| {
        CliError::refusal("FCHEM-RUNG-OUT-OF-DOMAIN", format!("ElementalMatrix: {e}"), "Check stoichiometry.", None)
    })?;
    let cv = ChargeVector::new(sp_ids, charges).map_err(|e| {
        CliError::refusal("FCHEM-RUNG-OUT-OF-DOMAIN", format!("ChargeVector: {e}"), "Check charges.", None)
    })?;
    IdealGasEquilibriumV1::new(em, cv, models).map_err(|e| {
        CliError::refusal("FCHEM-RUNG-OUT-OF-DOMAIN", format!("IdealGasEquilibriumV1: {e}"), "Check NASA-9 models.", None)
    })
}

fn hash_inputs(argv: &[String], extra: &[u8]) -> String {
    let mut buf = Vec::new();
    for a in argv {
        buf.extend_from_slice(a.as_bytes());
        buf.push(0);
    }
    buf.push(0xff);
    buf.extend_from_slice(extra);
    format!("b3:{}", fs_blake3::hash_bytes(&buf).to_hex())
}

struct EnvelopeMeta<'a> {
    argv: &'a [String],
    command: &'a [String],
    seed: Option<u64>,
    inputs_b3: &'a str,
    claim_class: &'static str,
    protocol: &'a str,
    regime: &'a str,
    stopping: &'a str,
    opts: &'a CommonOpts,
    wall_ms: u128,
}

fn render_envelope(
    meta: &EnvelopeMeta<'_>,
    residuals: Option<&[Residual]>,
    payload_json: Option<&str>,
    refusal: Option<&CliError>,
) -> String {
    let run_id = format!("r004-{}", &meta.inputs_b3[3..19]);
    let (wall_ms, rss_mib) = if meta.opts.canonical_timing {
        (0u128, 0.0_f64)
    } else {
        (meta.wall_ms, peak_rss_mib())
    };
    let cores = meta.opts.threads.clamp(1, RULE11_MAX_CORES);
    let lim_wall = meta.opts.limit_wall_s.clamp(1, RULE11_MAX_WALL_S);
    let lim_rss = meta.opts.limit_rss_mib.clamp(1, RULE11_MAX_RSS_MIB);

    let mut out = String::with_capacity(512);
    out.push_str("{\"admitted\":false");
    let _ = write!(
        out,
        ",\"budget_used\":{{\"cores\":{cores},\"limit_cores\":{RULE11_MAX_CORES},\"limit_rss_mib\":{lim_rss},\"limit_wall_s\":{lim_wall},\"peak_rss_mib\":{},\"wall_ms\":{wall_ms}}}",
        fnum(rss_mib)
    );
    let _ = write!(out, ",\"claim_class\":{}", json_escape(meta.claim_class));
    out.push_str(",\"command\":[");
    for (i, c) in meta.command.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_escape(c));
    }
    out.push_str("],\"conservation_residuals\":");
    match residuals {
        None => out.push_str("null"),
        Some(items) => {
            let mut sorted: Vec<&Residual> = items.iter().collect();
            sorted.sort_by_key(|r| r.name);
            out.push('{');
            for (i, r) in sorted.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let tol = r
                    .tolerance
                    .filter(|t| t.is_finite())
                    .map_or_else(|| "null".to_owned(), fnum);
                let _ = write!(
                    out,
                    "{}:{{\"tolerance\":{tol},\"unit\":{},\"value\":{}}}",
                    json_escape(r.name),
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
        ",\"five_explicits\":{{\"population\":\"gas-phase isolated molecule/complex (H..Ar, Z<=18)\",\"protocol\":{},\"regime\":{},\"stopping_policy\":{},\"uncertainty\":\"uncalibrated pure-Rust ab initio Estimated output (no experimental anchor)\"}}",
        json_escape(meta.protocol),
        json_escape(meta.regime),
        json_escape(meta.stopping),
    );
    let _ = write!(out, ",\"git_rev\":{}", json_escape(GIT_REV));
    out.push_str(",\"grants\":[]");
    let _ = write!(out, ",\"inputs_blake3\":{}", json_escape(meta.inputs_b3));
    out.push_str(",\"payload\":");
    out.push_str(payload_json.unwrap_or("null"));
    let _ = write!(out, ",\"provenance\":{}", json_escape(PROVENANCE_TAG));
    out.push_str(",\"refusal\":");
    match refusal {
        None => out.push_str("null"),
        Some(rf) => {
            let proposed = !is_registered_code(rf.code);
            let dec = rf
                .deciding_experiment
                .as_deref()
                .map_or_else(|| "null".to_owned(), json_escape);
            let _ = write!(
                out,
                "{{\"code\":{},\"deciding_experiment\":{dec},\"fix\":{},\"proposed\":{proposed},\"what\":{}}}",
                json_escape(rf.code),
                json_escape(&rf.fix),
                json_escape(&rf.what),
            );
        }
    }
    out.push_str(",\"replay_handle\":{\"argv\":[");
    let safe_argv: Vec<String> = if meta.argv.is_empty() {
        vec!["r004-abinitio".to_owned()]
    } else {
        meta.argv.to_vec()
    };
    for (i, a) in safe_argv.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_escape(a));
    }
    let seed_s = meta
        .seed
        .map_or_else(|| "null".to_owned(), |s| s.to_string());
    let _ = write!(
        out,
        "],\"frankensim_rev\":{},\"inputs_blake3\":{},\"seed\":{seed_s},\"toolchain\":{}}}",
        json_escape(FRANKENSIM_REV),
        json_escape(meta.inputs_b3),
        json_escape(TOOLCHAIN_ID),
    );
    let _ = write!(out, ",\"run_id\":{}", json_escape(&run_id));
    out.push_str(",\"schema\":\"fchem.cli-envelope.v1\",\"writes_to_chemdb\":false}");
    out
}

fn consume_common_flag(
    flag: &str,
    args: &[String],
    i: &mut usize,
    opts: &mut CommonOpts,
) -> Result<bool, CliError> {
    let next_val = |idx: &mut usize, name: &str| -> Result<String, CliError> {
        *idx += 1;
        args.get(*idx).cloned().ok_or_else(|| {
            CliError::usage(
                format!("missing value for {name}"),
                format!("Provide an argument after {name}."),
            )
        })
    };
    match flag {
        "--smiles" => opts.smiles = Some(next_val(i, flag)?),
        "--xyz" => opts.xyz = Some(next_val(i, flag)?),
        "--unit" => {
            let v = next_val(i, flag)?;
            opts.unit = Some(parse_unit(&v).ok_or_else(|| {
                CliError::usage(
                    format!("invalid --unit '{v}'"),
                    "Use --unit angstrom or --unit bohr.",
                )
            })?);
        }
        "--method" => {
            let v = next_val(i, flag)?;
            opts.method = MethodChoice::parse(&v).ok_or_else(|| {
                CliError::usage(
                    format!("invalid --method '{v}'"),
                    "Use rhf, uhf, svwn5, pbe, or pbe0.",
                )
            })?;
        }
        "--basis" => {
            let v = next_val(i, flag)?;
            opts.basis = parse_basis(&v).ok_or_else(|| {
                CliError::usage(
                    format!("invalid --basis '{v}'"),
                    "Use sto-3g, 3-21g, 6-31g*, 6-31+g*, or def2-svp.",
                )
            })?;
        }
        "--angular" => {
            let v = next_val(i, flag)?;
            opts.angular = Some(match v.to_ascii_lowercase().as_str() {
                "cart" => AngularConvention::Cart,
                "sph" => AngularConvention::Sph,
                _ => {
                    return Err(CliError::usage(
                        format!("invalid --angular '{v}'"),
                        "Use cart or sph.",
                    ));
                }
            });
        }
        "--grid" => {
            let v = next_val(i, flag)?;
            opts.grid = parse_grid(&v).ok_or_else(|| {
                CliError::usage(
                    format!("invalid --grid '{v}'"),
                    "Use coarse, medium, or fine.",
                )
            })?;
        }
        "--charge" => {
            let v = next_val(i, flag)?;
            opts.charge = Some(v.parse().map_err(|_| {
                CliError::usage(format!("invalid --charge '{v}'"), "Provide an integer charge.")
            })?);
        }
        "--mult" => {
            let v = next_val(i, flag)?;
            opts.mult = Some(v.parse().map_err(|_| {
                CliError::usage(
                    format!("invalid --mult '{v}'"),
                    "Provide a positive integer multiplicity (2S+1).",
                )
            })?);
        }
        "--d3bj" => opts.d3bj = true,
        "--level-shift" => {
            let v = next_val(i, flag)?;
            opts.level_shift = v.parse().map_err(|_| {
                CliError::usage(format!("invalid --level-shift '{v}'"), "Provide a number in Ha.")
            })?;
        }
        "--max-iter" => {
            let v = next_val(i, flag)?;
            opts.max_iter = v.parse().map_err(|_| {
                CliError::usage(format!("invalid --max-iter '{v}'"), "Provide a positive integer.")
            })?;
        }
        "--seed" => {
            let v = next_val(i, flag)?;
            opts.seed = v.parse().map_err(|_| {
                CliError::usage(format!("invalid --seed '{v}'"), "Provide an unsigned u64 seed.")
            })?;
        }
        "--strict-stereo" => opts.strict_stereo = true,
        "--threads" => {
            let v = next_val(i, flag)?;
            opts.threads = v.parse().map_err(|_| {
                CliError::usage(format!("invalid --threads '{v}'"), "Provide 1..=8.")
            })?;
        }
        "--max-wall-s" => {
            let v = next_val(i, flag)?;
            opts.limit_wall_s = v.parse().map_err(|_| {
                CliError::usage(format!("invalid --max-wall-s '{v}'"), "Provide 1..=3600.")
            })?;
        }
        "--max-rss-mib" => {
            let v = next_val(i, flag)?;
            opts.limit_rss_mib = v.parse().map_err(|_| {
                CliError::usage(format!("invalid --max-rss-mib '{v}'"), "Provide 1..=16384.")
            })?;
        }
        "--max-ao" => {
            let v = next_val(i, flag)?;
            opts.max_ao = v.parse().map_err(|_| {
                CliError::usage(format!("invalid --max-ao '{v}'"), "Provide a positive integer.")
            })?;
        }
        "--isotopes" => opts.isotopes = Some(next_val(i, flag)?),
        "--canonical-timing" => opts.canonical_timing = true,
        "--format" => {
            let v = next_val(i, flag)?;
            opts.format = match v.to_ascii_lowercase().as_str() {
                "jsonl" | "json" => OutputFormat::Jsonl,
                "table" => OutputFormat::Table,
                _ => {
                    return Err(CliError::usage(
                        format!("invalid --format '{v}'"),
                        "Use jsonl or table.",
                    ));
                }
            };
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn help_json_payload() -> String {
    concat!(
        "{\"binary\":\"r004-abinitio\",\"envelope_schema\":\"fchem.cli-envelope.v1\",",
        "\"provenance\":\"off-graph-probe:r004-abinitio\",\"claim_class_default\":\"Estimated\",",
        "\"unsafe_code\":\"forbid\",\"ffi\":false,\"writes_to_chemdb\":false,",
        "\"rule_1_1\":{\"max_cores\":8,\"max_rss_mib\":16384,\"max_wall_s\":3600,\"default_max_ao\":250},",
        "\"exit_codes\":{\"0\":\"ok_or_help\",\"1\":\"usage_or_io\",\"2\":\"typed_refusal\",\"3\":\"budget_exceeded\"},",
        "\"methods\":[\"rhf\",\"uhf\",\"svwn5\",\"pbe\",\"pbe0\"],",
        "\"basis_sets\":[\"sto-3g\",\"3-21g\",\"6-31g*\",\"6-31+g*\",\"def2-svp\"],",
        "\"grids\":[\"coarse\",\"medium\",\"fine\"],",
        "\"subcommands\":[",
        "{\"name\":\"energy\",\"description\":\"Single-point pure-Rust HF/KS-DFT energy, dipole, Mulliken charges, <S^2>, and dN_e\",\"flags\":[\"--smiles\",\"--xyz\",\"--unit\",\"--method\",\"--basis\",\"--angular\",\"--grid\",\"--charge\",\"--mult\",\"--d3bj\",\"--level-shift\",\"--max-iter\",\"--seed\",\"--strict-stereo\",\"--threads\",\"--max-wall-s\",\"--max-rss-mib\",\"--max-ao\",\"--canonical-timing\",\"--format\"]},",
        "{\"name\":\"opt\",\"description\":\"Analytic-gradient BFGS geometry optimization\",\"flags\":[\"--max-steps\",\"--grad-tol\",\"--out-xyz\"]},",
        "{\"name\":\"freq\",\"description\":\"Eckart-projected harmonic frequencies with optional isotope overrides and stationary-point classification\",\"flags\":[\"--isotopes\",\"--opt\",\"--step-bohr\",\"--grad-tol\"]},",
        "{\"name\":\"aimd\",\"description\":\"Deterministic NVE velocity-Verlet Born-Oppenheimer AIMD\",\"flags\":[\"--steps\",\"--dt-fs\",\"--temp-k\",\"--isotopes\"]},",
        "{\"name\":\"neb\",\"description\":\"IDPP + Climbing-Image NEB with optional P-RFO saddle refinement and +/-IRC basin confirmation\",\"flags\":[\"--reactant\",\"--product\",\"--unit\",\"--images\",\"--neb-max-iter\",\"--neb-grid\",\"--kick-bohr\",\"--polish\",\"--prfo-max-steps\",\"--irc\",\"--opt-endpoints\",\"--no-opt-endpoints\",\"--isotopes\",\"--out-xyz\"]},",
        "{\"name\":\"thermo\",\"description\":\"RRHO / Grimme-2012 quasi-RRHO stat-mech and 2-region C1 NASA-9 card compiler (origin=Computed)\",\"flags\":[\"--t-min\",\"--t-seam\",\"--t-max\",\"--pressure-pa\",\"--omega0\",\"--pure-rrho\",\"--isotopes\",\"--no-opt\",\"--spin-orbit\",\"--species-id\",\"--out-nasa9\"]},",
        "{\"name\":\"reactor\",\"description\":\"End-to-end SMILES -> DFT -> CI-NEB/P-RFO + +/-IRC -> NASA-9 + Eyring TST -> live fs-gas IsochoricReactor\",\"flags\":[\"--reactants\",\"--products\",\"--t-k\",\"--p-pa\",\"--t-end-s\",\"--images\",\"--neb-max-iter\",\"--prfo-max-steps\",\"--neb-grid\",\"--isotopes\"]}",
        "]}"
    )
    .to_owned()
}

struct SubcmdResult {
    payload_json: String,
    table_text: String,
    residuals: Vec<Residual>,
    inputs_extra: Vec<u8>,
    protocol: String,
    regime: String,
    stopping: String,
}

fn cmd_energy(args: &[String], opts: &mut CommonOpts) -> Result<SubcmdResult, CliError> {
    let mut i = 0;
    while i < args.len() {
        let f = &args[i];
        if !consume_common_flag(f, args, &mut i, opts)? {
            return Err(CliError::usage(
                format!("unknown flag '{f}' for energy"),
                "Run `r004-abinitio --help-json` for supported flags.",
            ));
        }
        i += 1;
    }
    opts.validate_rule11()?;
    let (geom, pf, raw_in) = load_geometry(opts.smiles.as_deref(), opts.xyz.as_deref(), opts, 1.0)?;
    let spec = opts.build_qm_spec(geom.charge, geom.spin_2s, None)?;
    let atoms: Vec<(u8, [f64; 3])> = geom
        .atomic_numbers
        .iter()
        .copied()
        .zip(geom.coords_bohr.iter().copied())
        .collect();
    let sp = run_single_point(&atoms, &spec)?;
    let payload = format!(
        "{{\"subcommand\":\"energy\",\"method\":{},\"basis\":{},\"angular\":{},\"grid\":{},\"d3bj\":{},\"n_atoms\":{},\"n_ao\":{},\"n_mo\":{},\"n_electrons\":{},\"charge\":{},\"spin_2s\":{},\"multiplicity\":{},\"converged\":{},\"iterations\":{},\"total_energy_eh\":{},\"electronic_energy_eh\":{},\"nuclear_repulsion_eh\":{},\"e_disp_eh\":{},\"final_delta_e_eh\":{},\"final_diis_rms\":{},\"s_squared\":{},\"s_squared_exact\":{},\"spin_contaminated\":{},\"delta_n_e\":{},\"dipole_debye\":{},\"dipole_norm_debye\":{},\"mulliken_charges\":{},\"preflight\":{{\"n_ao\":{},\"est_rss_mib\":{},\"est_wall_s\":{}}}}}",
        json_escape(&sp.method_label),
        json_escape(opts.basis.id()),
        json_escape(opts.resolved_angular().as_str()),
        json_escape(grid_name(opts.grid)),
        sp.d3bj_applied,
        pf.n_atoms,
        sp.n_ao,
        sp.n_mo,
        sp.n_electrons,
        sp.charge,
        sp.spin_2s,
        sp.spin_2s + 1,
        sp.converged,
        sp.iterations,
        fnum(sp.total_energy_eh),
        fnum(sp.electronic_energy_eh),
        fnum(sp.nuclear_repulsion_eh),
        fnum(sp.e_disp_eh),
        fnum(sp.final_delta_e_eh),
        fnum(sp.final_diis_rms),
        fnum(sp.s_squared),
        fnum(sp.s_squared_exact),
        sp.spin_contaminated,
        fnum(sp.delta_n_e),
        json_f64_vec(&sp.dipole_debye),
        fnum(sp.dipole_norm_debye),
        json_f64_vec(&sp.mulliken_charges),
        pf.n_ao,
        fnum(pf.est_rss_mib),
        fnum(pf.est_wall_s),
    );
    let table = format!(
        "r004-abinitio energy [Estimated]\n  method : {} / {} ({}, grid={})\n  atoms  : {} (N_ao={}, N_e={}, Q={}, 2S+1={})\n  E_tot  : {:.10} Ha ({} iters)\n  <S^2>  : {:.6} (exact {:.6})  dN_e={:.3e}\n  dipole : {:.6} D",
        sp.method_label,
        opts.basis.id(),
        opts.resolved_angular().as_str(),
        grid_name(opts.grid),
        pf.n_atoms,
        sp.n_ao,
        sp.n_electrons,
        sp.charge,
        sp.spin_2s + 1,
        sp.total_energy_eh,
        sp.iterations,
        sp.s_squared,
        sp.s_squared_exact,
        sp.delta_n_e,
        sp.dipole_norm_debye,
    );
    Ok(SubcmdResult {
        payload_json: payload,
        table_text: table,
        residuals: vec![
            Residual {
                name: "electron_count_err",
                value: sp.delta_n_e,
                unit: "e",
                tolerance: Some(1.0e-5),
            },
            Residual {
                name: "diis_rms",
                value: sp.final_diis_rms,
                unit: "E_h",
                tolerance: Some(1.0e-8),
            },
        ],
        inputs_extra: raw_in,
        protocol: format!("pure-rust single-point {} / {}", sp.method_label, opts.basis.id()),
        regime: format!(
            "0 K Born-Oppenheimer electronic energy (grid={}, d3bj={})",
            grid_name(opts.grid),
            sp.d3bj_applied
        ),
        stopping: format!("SCF max_iter={}", opts.max_iter),
    })
}

fn cmd_opt(args: &[String], opts: &mut CommonOpts) -> Result<SubcmdResult, CliError> {
    let mut max_steps = 80usize;
    let mut grad_tol = 5.0e-5_f64;
    let mut out_xyz: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let f = &args[i];
        match f.as_str() {
            "--max-steps" => {
                i += 1;
                max_steps = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --max-steps value", "Pass integer."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --max-steps", "Pass positive integer."))?;
            }
            "--grad-tol" => {
                i += 1;
                grad_tol = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --grad-tol value", "Pass float."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --grad-tol", "Pass Ha/Bohr float."))?;
            }
            "--out-xyz" => {
                i += 1;
                out_xyz = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --out-xyz path", "Pass path."))?,
                );
            }
            _ => {
                if !consume_common_flag(f, args, &mut i, opts)? {
                    return Err(CliError::usage(
                        format!("unknown flag '{f}' for opt"),
                        "Run `r004-abinitio --help-json`.",
                    ));
                }
            }
        }
        i += 1;
    }
    opts.validate_rule11()?;
    if let Some(p) = out_xyz.as_deref() {
        guard_no_chemdb_output(p, "--out-xyz")?;
    }
    let (mut geom, pf, raw_in) =
        load_geometry(opts.smiles.as_deref(), opts.xyz.as_deref(), opts, 8.0)?;
    let spec = opts.build_qm_spec(geom.charge, geom.spin_2s, None)?;
    let atoms: Vec<(u8, [f64; 3])> = geom
        .atomic_numbers
        .iter()
        .copied()
        .zip(geom.coords_bohr.iter().copied())
        .collect();
    let opt_res = optimize_geometry_qm(
        &atoms,
        &spec,
        &OptConfig {
            max_steps,
            max_grad_tol: grad_tol,
            rms_grad_tol: grad_tol * 0.5,
            delta_e_tol: 1.0e-8,
            fail_on_unconverged: true,
            ..OptConfig::default()
        },
    )
    .map_err(CliError::from_scf)?;
    geom.coords_bohr = opt_res.final_coords_bohr.clone();
    geom.is_qm_minimum = opt_res.converged;
    let final_atoms: Vec<(u8, [f64; 3])> = geom
        .atomic_numbers
        .iter()
        .copied()
        .zip(geom.coords_bohr.iter().copied())
        .collect();
    let sp = run_single_point(&final_atoms, &spec)?;
    let out_unit = opts.unit.unwrap_or(LengthUnit::Angstrom);
    let xyz_txt = write_xyz(&geom, out_unit);
    let mut xyz_b3 = String::new();
    if let Some(p) = out_xyz.as_deref() {
        write_atomic_checked(p, xyz_txt.as_bytes(), "--out-xyz")?;
        xyz_b3 = format!("b3:{}", fs_blake3::hash_bytes(xyz_txt.as_bytes()).to_hex());
    }
    let out_xyz_json = out_xyz.as_deref().map_or_else(
        || "null".to_owned(),
        |p| format!("{{\"path\":{},\"blake3\":{}}}", json_escape(p), json_escape(&xyz_b3)),
    );
    let payload = format!(
        "{{\"subcommand\":\"opt\",\"method\":{},\"basis\":{},\"angular\":{},\"grid\":{},\"d3bj\":{},\"n_atoms\":{},\"n_ao\":{},\"charge\":{},\"spin_2s\":{},\"converged\":{},\"iterations\":{},\"n_evals\":{},\"initial_energy_eh\":{},\"final_energy_eh\":{},\"max_abs_grad_eh_bohr\":{},\"rms_grad_eh_bohr\":{},\"s_squared\":{},\"delta_n_e\":{},\"out_xyz\":{out_xyz_json}}}",
        json_escape(&sp.method_label),
        json_escape(opts.basis.id()),
        json_escape(opts.resolved_angular().as_str()),
        json_escape(grid_name(opts.grid)),
        sp.d3bj_applied,
        pf.n_atoms,
        sp.n_ao,
        sp.charge,
        sp.spin_2s,
        opt_res.converged,
        opt_res.iterations,
        opt_res.n_evals,
        fnum(opt_res.initial_energy_eh),
        fnum(opt_res.final_energy_eh),
        fnum(opt_res.max_abs_grad),
        fnum(opt_res.rms_grad),
        fnum(sp.s_squared),
        fnum(sp.delta_n_e),
    );
    let table = format!(
        "r004-abinitio opt [Estimated]\n  method : {} / {}\n  iters  : {} ({} evals, converged={})\n  E_init : {:.10} Ha -> E_final: {:.10} Ha\n  max|g| : {:.3e} Ha/Bohr  rms|g|: {:.3e}  <S^2>={:.6}  dN_e={:.3e}",
        sp.method_label,
        opts.basis.id(),
        opt_res.iterations,
        opt_res.n_evals,
        opt_res.converged,
        opt_res.initial_energy_eh,
        opt_res.final_energy_eh,
        opt_res.max_abs_grad,
        opt_res.rms_grad,
        sp.s_squared,
        sp.delta_n_e,
    );
    Ok(SubcmdResult {
        payload_json: payload,
        table_text: table,
        residuals: vec![
            Residual {
                name: "max_abs_grad",
                value: opt_res.max_abs_grad,
                unit: "E_h/a_0",
                tolerance: Some(grad_tol),
            },
            Residual {
                name: "electron_count_err",
                value: sp.delta_n_e,
                unit: "e",
                tolerance: Some(1.0e-5),
            },
        ],
        inputs_extra: raw_in,
        protocol: format!("BFGS analytic-gradient optimization ({} / {})", sp.method_label, opts.basis.id()),
        regime: format!("0 K Born-Oppenheimer PES (grid={}, d3bj={})", grid_name(opts.grid), sp.d3bj_applied),
        stopping: format!("max_steps={max_steps}, max|g|<={grad_tol:.2e} Ha/Bohr"),
    })
}

fn cmd_freq(args: &[String], opts: &mut CommonOpts) -> Result<SubcmdResult, CliError> {
    let mut pre_opt = false;
    let mut step_bohr = 5.0e-3_f64;
    let mut grad_tol = 5.0e-4_f64;
    let mut i = 0;
    while i < args.len() {
        let f = &args[i];
        match f.as_str() {
            "--opt" => pre_opt = true,
            "--step-bohr" => {
                i += 1;
                step_bohr = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --step-bohr", "Pass float."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --step-bohr", "Pass positive float."))?;
            }
            "--grad-tol" => {
                i += 1;
                grad_tol = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --grad-tol", "Pass float."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --grad-tol", "Pass positive float."))?;
            }
            _ => {
                if !consume_common_flag(f, args, &mut i, opts)? {
                    return Err(CliError::usage(
                        format!("unknown flag '{f}' for freq"),
                        "Run `r004-abinitio --help-json`.",
                    ));
                }
            }
        }
        i += 1;
    }
    opts.validate_rule11()?;
    if !step_bohr.is_finite() || step_bohr <= 0.0 {
        return Err(CliError::usage(
            format!("--step-bohr must be finite and > 0, got {step_bohr}"),
            "Pass e.g. --step-bohr 0.005.",
        ));
    }
    if !grad_tol.is_finite() || grad_tol <= 0.0 {
        return Err(CliError::usage(
            format!("--grad-tol must be finite and > 0, got {grad_tol}"),
            "Pass e.g. --grad-tol 5e-4.",
        ));
    }
    let (mut geom, pf, raw_in) =
        load_geometry(opts.smiles.as_deref(), opts.xyz.as_deref(), opts, 12.0)?;
    let _ = preflight_check_zs(
        &geom.atomic_numbers,
        opts,
        geom.atomic_numbers.len().saturating_mul(6).max(1) as f64,
    )?;
    let isotopes = parse_isotopes(&geom.atomic_numbers, opts.isotopes.as_deref())?;
    let spec = opts.build_qm_spec(geom.charge, geom.spin_2s, None)?;
    if pre_opt && geom.atomic_numbers.len() > 1 {
        let atoms: Vec<(u8, [f64; 3])> = geom
            .atomic_numbers
            .iter()
            .copied()
            .zip(geom.coords_bohr.iter().copied())
            .collect();
        let opt_res = optimize_geometry_qm(
            &atoms,
            &spec,
            &OptConfig {
                max_steps: 60,
                max_grad_tol: 5.0e-5,
                rms_grad_tol: 2.5e-5,
                delta_e_tol: 1.0e-8,
                fail_on_unconverged: true,
                ..OptConfig::default()
            },
        )
        .map_err(CliError::from_scf)?;
        geom.coords_bohr = opt_res.final_coords_bohr;
    }
    let atoms: Vec<(u8, [f64; 3])> = geom
        .atomic_numbers
        .iter()
        .copied()
        .zip(geom.coords_bohr.iter().copied())
        .collect();
    let sp = run_single_point(&atoms, &spec)?;
    let gr = compute_energy_and_gradient(&atoms, &spec).map_err(CliError::from_scf)?;
    let max_g = gr
        .total
        .iter()
        .flat_map(|v| v.iter())
        .fold(0.0_f64, |acc, &x| acc.max(x.abs()));
    let harm = compute_hessian_adiabatic(&isotopes, &geom.coords_bohr, &spec, step_bohr)?;
    let kind_str = match classify_stationary_point(&harm.frequencies_cm_inv, &gr.total, grad_tol, -50.0) {
        Ok(StationaryKind::Minimum) => "Minimum",
        Ok(StationaryKind::FirstOrderSaddle) => "FirstOrderSaddle",
        Ok(StationaryKind::HigherOrderSaddle(_)) => "HigherOrderSaddle",
        Err(e) if e.code == "FCHEM-RUNG-BARRIER-STATE-MISMATCH" => "NonStationary",
        Err(e) => return Err(CliError::from_scf(e)),
    };
    let masses_da: Vec<f64> = harm.masses.iter().map(|m| m.mass_da).collect();
    let payload = format!(
        "{{\"subcommand\":\"freq\",\"method\":{},\"basis\":{},\"angular\":{},\"grid\":{},\"d3bj\":{},\"n_atoms\":{},\"n_ao\":{},\"charge\":{},\"spin_2s\":{},\"total_energy_eh\":{},\"max_abs_grad_eh_bohr\":{},\"stationary_kind\":{},\"is_linear\":{},\"n_imaginary\":{},\"frequencies_cm_inv\":{},\"masses_da\":{},\"zpe_eh\":{},\"zpe_kj_mol\":{},\"max_rigid_residual_cm_inv\":{},\"s_squared\":{},\"delta_n_e\":{}}}",
        json_escape(&sp.method_label),
        json_escape(opts.basis.id()),
        json_escape(opts.resolved_angular().as_str()),
        json_escape(grid_name(opts.grid)),
        sp.d3bj_applied,
        pf.n_atoms,
        sp.n_ao,
        sp.charge,
        sp.spin_2s,
        fnum(sp.total_energy_eh),
        fnum(max_g),
        json_escape(kind_str),
        harm.is_linear,
        harm.n_imaginary,
        json_f64_vec(&harm.frequencies_cm_inv),
        json_f64_vec(&masses_da),
        fnum(harm.zpe_eh),
        fnum(harm.zpe_kj_mol),
        fnum(harm.max_rigid_residual_cm_inv),
        fnum(sp.s_squared),
        fnum(sp.delta_n_e),
    );
    let table = format!(
        "r004-abinitio freq [Estimated]\n  method : {} / {}  kind={} (n_imag={}, linear={})\n  ZPE    : {:.6} Ha ({:.3} kJ/mol)\n  freqs  : {:?} cm^-1",
        sp.method_label,
        opts.basis.id(),
        kind_str,
        harm.n_imaginary,
        harm.is_linear,
        harm.zpe_eh,
        harm.zpe_kj_mol,
        harm.frequencies_cm_inv
            .iter()
            .map(|x| (x * 100.0).round() / 100.0)
            .collect::<Vec<_>>(),
    );
    Ok(SubcmdResult {
        payload_json: payload,
        table_text: table,
        residuals: vec![
            Residual {
                name: "max_rigid_residual",
                value: harm.max_rigid_residual_cm_inv,
                unit: "cm^-1",
                tolerance: Some(25.0),
            },
            Residual {
                name: "electron_count_err",
                value: sp.delta_n_e,
                unit: "e",
                tolerance: Some(1.0e-5),
            },
        ],
        inputs_extra: raw_in,
        protocol: format!("Eckart-projected central-FD Hessian ({} / {})", sp.method_label, opts.basis.id()),
        regime: format!("harmonic approximation, step={step_bohr} Bohr, grid={}", grid_name(opts.grid)),
        stopping: format!("6N={} analytic gradient evaluations", 6 * pf.n_atoms),
    })
}

fn cmd_aimd(args: &[String], opts: &mut CommonOpts) -> Result<SubcmdResult, CliError> {
    let mut steps = 20usize;
    let mut dt_fs = 0.25_f64;
    let mut temp_k = 300.0_f64;
    let mut i = 0;
    while i < args.len() {
        let f = &args[i];
        match f.as_str() {
            "--steps" => {
                i += 1;
                steps = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --steps", "Pass integer."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --steps", "Pass positive integer."))?;
            }
            "--dt-fs" => {
                i += 1;
                dt_fs = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --dt-fs", "Pass float fs."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --dt-fs", "Pass positive float."))?;
            }
            "--temp-k" => {
                i += 1;
                temp_k = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --temp-k", "Pass float K."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --temp-k", "Pass non-negative float."))?;
            }
            _ => {
                if !consume_common_flag(f, args, &mut i, opts)? {
                    return Err(CliError::usage(
                        format!("unknown flag '{f}' for aimd"),
                        "Run `r004-abinitio --help-json`.",
                    ));
                }
            }
        }
        i += 1;
    }
    opts.validate_rule11()?;
    let (geom, pf, raw_in) = load_geometry(
        opts.smiles.as_deref(),
        opts.xyz.as_deref(),
        opts,
        steps.saturating_add(1) as f64,
    )?;
    let isotopes = parse_isotopes(&geom.atomic_numbers, opts.isotopes.as_deref())?;
    let spec = opts.build_qm_spec(geom.charge, geom.spin_2s, None)?;
    let init_atoms: Vec<(u8, [f64; 3])> = geom
        .atomic_numbers
        .iter()
        .copied()
        .zip(geom.coords_bohr.iter().copied())
        .collect();
    let sp0 = run_single_point(&init_atoms, &spec)?;
    let res = run_nve_aimd_qm(
        &isotopes,
        &geom.coords_bohr,
        &spec,
        &AimdConfig {
            dt_fs,
            n_steps: steps,
            initial_temp_k: temp_k,
            seed: opts.seed,
            rescale_initial_ke: true,
        },
    )
    .map_err(CliError::from_scf)?;
    let payload = format!(
        "{{\"subcommand\":\"aimd\",\"method\":{},\"basis\":{},\"angular\":{},\"grid\":{},\"d3bj\":{},\"n_atoms\":{},\"n_ao\":{},\"charge\":{},\"spin_2s\":{},\"steps\":{},\"dt_fs\":{},\"total_fs\":{},\"target_temp_k\":{},\"mean_temp_k\":{},\"n_internal_dof\":{},\"seed\":{},\"e_tot_initial_eh\":{},\"e_tot_final_eh\":{},\"max_abs_delta_e_eh\":{},\"rms_delta_e_eh\":{},\"drift_slope_eh_per_fs\":{},\"max_com_drift_bohr\":{},\"max_ang_mom_norm_au\":{},\"s_squared\":{},\"delta_n_e\":{}}}",
        json_escape(&sp0.method_label),
        json_escape(opts.basis.id()),
        json_escape(opts.resolved_angular().as_str()),
        json_escape(grid_name(opts.grid)),
        sp0.d3bj_applied,
        pf.n_atoms,
        sp0.n_ao,
        sp0.charge,
        sp0.spin_2s,
        res.n_steps,
        fnum(res.dt_fs),
        fnum((res.n_steps as f64) * res.dt_fs),
        fnum(temp_k),
        fnum(res.mean_temp_k),
        res.n_internal_dof,
        res.seed,
        fnum(res.e_tot_initial_eh),
        fnum(res.e_tot_final_eh),
        fnum(res.max_abs_delta_e_eh),
        fnum(res.rms_delta_e_eh),
        fnum(res.drift_slope_eh_per_fs),
        fnum(res.max_com_drift_bohr),
        fnum(res.max_ang_mom_norm_au),
        fnum(sp0.s_squared),
        fnum(sp0.delta_n_e),
    );
    let table = format!(
        "r004-abinitio aimd [Estimated]\n  method : {} / {}  {} steps x {:.3} fs\n  <T>    : {:.2} K (init {:.1} K)\n  max|dE|: {:.3e} Ha  drift={:.3e} Ha/fs  COM={:.3e} Bohr",
        sp0.method_label,
        opts.basis.id(),
        res.n_steps,
        res.dt_fs,
        res.mean_temp_k,
        temp_k,
        res.max_abs_delta_e_eh,
        res.drift_slope_eh_per_fs,
        res.max_com_drift_bohr,
    );
    Ok(SubcmdResult {
        payload_json: payload,
        table_text: table,
        residuals: vec![
            Residual {
                name: "max_abs_delta_e",
                value: res.max_abs_delta_e_eh,
                unit: "E_h",
                tolerance: Some(1.0e-3),
            },
            Residual {
                name: "max_com_drift",
                value: res.max_com_drift_bohr,
                unit: "a_0",
                tolerance: Some(1.0e-10),
            },
            Residual {
                name: "electron_count_err",
                value: sp0.delta_n_e,
                unit: "e",
                tolerance: Some(1.0e-5),
            },
        ],
        inputs_extra: raw_in,
        protocol: format!("NVE velocity-Verlet Born-Oppenheimer AIMD ({} / {})", sp0.method_label, opts.basis.id()),
        regime: format!("microcanonical dt={dt_fs} fs, T0={temp_k} K, seed={}", opts.seed),
        stopping: format!("fixed {steps} integration steps"),
    })
}

fn cmd_neb(args: &[String], opts: &mut CommonOpts) -> Result<SubcmdResult, CliError> {
    let mut reactant_arg: Option<String> = None;
    let mut product_arg: Option<String> = None;
    let mut images = 7usize;
    let mut neb_max_iter = 45usize;
    let mut neb_grid = GridPreset::Coarse;
    let mut kick_bohr = 0.9_f64;
    let mut polish = false;
    let mut prfo_max_steps = 25usize;
    let mut run_irc = false;
    let mut opt_endpoints = true;
    let mut out_xyz: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let f = &args[i];
        match f.as_str() {
            "--reactant" => {
                i += 1;
                reactant_arg = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --reactant", "Pass SMILES or XYZ."))?,
                );
            }
            "--product" => {
                i += 1;
                product_arg = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --product", "Pass SMILES or XYZ."))?,
                );
            }
            "--images" => {
                i += 1;
                images = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --images", "Pass integer >= 3."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --images", "Pass integer >= 3."))?;
            }
            "--neb-max-iter" => {
                i += 1;
                neb_max_iter = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --neb-max-iter", "Pass integer."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --neb-max-iter", "Pass integer."))?;
            }
            "--neb-grid" => {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --neb-grid", "Pass coarse|medium|fine."))?;
                neb_grid = parse_grid(v).ok_or_else(|| {
                    CliError::usage(format!("invalid --neb-grid '{v}'"), "Use coarse, medium, or fine.")
                })?;
            }
            "--kick-bohr" => {
                i += 1;
                kick_bohr = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --kick-bohr", "Pass float."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --kick-bohr", "Pass non-negative float."))?;
            }
            "--polish" => polish = true,
            "--prfo-max-steps" => {
                i += 1;
                prfo_max_steps = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --prfo-max-steps", "Pass integer."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --prfo-max-steps", "Pass integer."))?;
            }
            "--irc" => {
                run_irc = true;
                polish = true;
            }
            "--no-opt-endpoints" => opt_endpoints = false,
            "--opt-endpoints" => opt_endpoints = true,
            "--out-xyz" => {
                i += 1;
                out_xyz = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --out-xyz", "Pass path."))?,
                );
            }
            _ => {
                if !consume_common_flag(f, args, &mut i, opts)? {
                    return Err(CliError::usage(
                        format!("unknown flag '{f}' for neb"),
                        "Run `r004-abinitio --help-json`.",
                    ));
                }
            }
        }
        i += 1;
    }
    opts.validate_rule11()?;
    if let Some(p) = out_xyz.as_deref() {
        guard_no_chemdb_output(p, "--out-xyz")?;
    }
    let r_str = reactant_arg.ok_or_else(|| {
        CliError::usage("missing --reactant <smiles|xyz>", "Pass e.g. --reactant 'C#N'.")
    })?;
    let p_str = product_arg.ok_or_else(|| {
        CliError::usage("missing --product <smiles|xyz>", "Pass e.g. --product '[C-]#[NH+]'.")
    })?;
    let (mut g_r, pf, mut raw_in) =
        load_endpoint_arg(&r_str, opts, images.saturating_mul(6) as f64)?;
    let (g_p, _, raw_p) = load_endpoint_arg(&p_str, opts, 1.0)?;
    if g_r.charge != g_p.charge {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!(
                "charge mismatch between reactant ({}) and product ({})",
                g_r.charge, g_p.charge
            ),
            "Provide charge-balanced endpoints or pass an explicit common --charge.",
            None,
        ));
    }
    if g_r.spin_2s != g_p.spin_2s {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!(
                "spin multiplicity mismatch between reactant (2S={}) and product (2S={})",
                g_r.spin_2s, g_p.spin_2s
            ),
            "Pass matching endpoint spin headers or an explicit common --mult.",
            None,
        ));
    }
    raw_in.push(0xfe);
    raw_in.extend_from_slice(&raw_p);
    let mut p_coords = reorder_to_match_inventory(&g_r.atomic_numbers, &g_p.atomic_numbers, &g_p.coords_bohr)?;
    let zs = g_r.atomic_numbers.clone();
    let spec_full = opts.build_qm_spec(g_r.charge, g_r.spin_2s, None)?;
    let spec_neb = opts.build_qm_spec(g_r.charge, g_r.spin_2s, Some(neb_grid))?;
    let opt_cfg = OptConfig {
        max_steps: 45,
        max_grad_tol: 5.0e-5,
        rms_grad_tol: 2.5e-5,
        delta_e_tol: 1.0e-8,
        fail_on_unconverged: true,
        ..OptConfig::default()
    };
    let (e_r, e_p) = if opt_endpoints && zs.len() > 1 {
        let ra: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(g_r.coords_bohr.iter().copied()).collect();
        let pa: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(p_coords.iter().copied()).collect();
        let or = optimize_geometry_qm(&ra, &spec_full, &opt_cfg).map_err(CliError::from_scf)?;
        let op = optimize_geometry_qm(&pa, &spec_full, &opt_cfg).map_err(CliError::from_scf)?;
        g_r.coords_bohr = or.final_coords_bohr;
        p_coords = op.final_coords_bohr;
        (or.final_energy_eh, op.final_energy_eh)
    } else {
        let (er, _) = qm_eval_fn(&zs, &g_r.coords_bohr, &spec_full).map_err(CliError::from_scf)?;
        let (ep, _) = qm_eval_fn(&zs, &p_coords, &spec_full).map_err(CliError::from_scf)?;
        (er, ep)
    };
    let (r_aligned, p_aligned, aligned_tri) =
        align_heavy_backbone_if_triatomic_isom(&zs, &g_r.coords_bohr, &p_coords);
    let idpp = generate_idpp_band(
        &r_aligned,
        &p_aligned,
        &IdppConfig {
            n_images: images,
            kabsch_align: !aligned_tri,
            transverse_kick_bohr: kick_bohr,
            ..IdppConfig::default()
        },
    )
    .map_err(CliError::from_scf)?;
    let init_band: Vec<Vec<f64>> = idpp
        .images_bohr
        .iter()
        .map(|im| im.iter().flat_map(|c| *c).collect())
        .collect();
    let neb = run_ci_neb_nd(
        &init_band,
        &CiNebConfig {
            spring_k: 0.08,
            climb_trigger: 0.02,
            climb_force_after_iter: Some(8),
            enable_climbing: true,
            force_tol: 4.0e-3,
            max_iter: neb_max_iter,
            max_step: 0.16,
            fire_dt: 0.6,
            fire_dt_max: 2.0,
            remove_3d_translation: true,
        },
        |x| {
            let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
            let (e, g) = qm_eval_fn(&zs, &cs, &spec_neb)?;
            Ok((e, g.iter().flat_map(|v| *v).collect()))
        },
    )
    .map_err(CliError::from_scf)?;
    if let Some(path) = out_xyz.as_deref() {
        let frames: Vec<Vec<[f64; 3]>> = neb
            .images
            .iter()
            .map(|im| im.as_chunks::<3>().0.to_vec())
            .collect();
        let xyz = format_xyz_trajectory(&zs, &frames, &neb.energies, "r004_abinitio_neb_mep");
        write_atomic_checked(path, xyz.as_bytes(), "--out-xyz")?;
    }
    let mut ts_coords: Vec<[f64; 3]> = neb.images[neb.climbing_index].as_chunks::<3>().0.to_vec();
    let mut ts_energy = neb.energies[neb.climbing_index];
    let mut prfo_conv: Option<bool> = None;
    let mut prfo_max_g: Option<f64> = None;
    if polish {
        let prfo = refine_ts_prfo_nd(
            &neb.images[neb.climbing_index],
            Some(&neb.climbing_tangent),
            &PrfoConfig {
                grad_tol: 8.0e-5,
                rms_tol: 4.0e-5,
                max_steps: prfo_max_steps,
                trust_radius: 0.14,
                hess_refresh_every: 6,
                ..PrfoConfig::default()
            },
            |x| {
                let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
                let (e, g) = qm_eval_fn(&zs, &cs, &spec_full)?;
                Ok((e, g.iter().flat_map(|v| *v).collect()))
            },
        )
        .map_err(CliError::from_scf)?;
        if !prfo.converged {
            return Err(CliError::refusal(
                "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
                format!(
                    "P-RFO TS polish did not converge within {prfo_max_steps} steps (max|g|={:.3e} Ha/Bohr)",
                    prfo.max_abs_grad
                ),
                "Increase --prfo-max-steps or --neb-max-iter, or refine initial endpoint alignment.",
                None,
            ));
        }
        ts_coords = prfo.coords.as_chunks::<3>().0.to_vec();
        ts_energy = prfo.energy;
        prfo_conv = Some(prfo.converged);
        prfo_max_g = Some(prfo.max_abs_grad);
    }
    let mut irc_json = "null".to_owned();
    let mut imag_json = "null".to_owned();
    let mut thermo_res_eh = 0.0_f64;
    if run_irc {
        let isos = parse_isotopes(&zs, opts.isotopes.as_deref())?;
        let ref_r = ReferenceBasin {
            label: "reactant".to_owned(),
            coords_bohr: r_aligned.clone(),
            energy_eh: e_r,
            identity: perceive_basin_identity(&zs, &r_aligned, g_r.charge, g_r.spin_2s)
                .map_err(CliError::from_scf)?,
        };
        let ref_p = ReferenceBasin {
            label: "product".to_owned(),
            coords_bohr: p_aligned.clone(),
            energy_eh: e_p,
            identity: perceive_basin_identity(&zs, &p_aligned, g_r.charge, g_r.spin_2s)
                .map_err(CliError::from_scf)?,
        };
        let conf = confirm_transition_state_with_eval(
            &isos,
            &ts_coords,
            &ref_r,
            &ref_p,
            (g_r.charge, g_r.spin_2s),
            &TsConfirmConfig {
                endpoint_energy_tol_eh: 1.0e-5,
                irc: IrcConfig {
                    step_size_mw: 0.25,
                    max_steps_per_side: 30,
                    ..IrcConfig::default()
                },
                ..TsConfirmConfig::default()
            },
            |c| qm_eval_fn(&zs, c, &spec_full),
        )
        .map_err(CliError::from_scf)?;
        ts_energy = conf.ts_energy_eh;
        imag_json = fnum(conf.imag_freq_cm_inv);
        thermo_res_eh = conf.thermocycle_residual_eh;
        irc_json = format!(
            "{{\"confirmed\":true,\"imag_freq_cm_inv\":{},\"forward_barrier_kj_mol\":{},\"reverse_barrier_kj_mol\":{},\"delta_e_rxn_kj_mol\":{},\"thermocycle_residual_eh\":{},\"irc_reverse_id\":{},\"irc_forward_id\":{},\"irc_r_de_eh\":{},\"irc_p_de_eh\":{}}}",
            fnum(conf.imag_freq_cm_inv),
            fnum(conf.forward_barrier_kj_mol),
            fnum(conf.reverse_barrier_kj_mol),
            fnum(conf.delta_e_rxn_kj_mol),
            fnum(conf.thermocycle_residual_eh),
            json_escape(&conf.irc_reverse_mol_id),
            json_escape(&conf.irc_forward_mol_id),
            fnum(conf.reactant_energy_diff_eh),
            fnum(conf.product_energy_diff_eh),
        );
    }
    let ts_atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(ts_coords.iter().copied()).collect();
    let sp_ts = run_single_point(&ts_atoms, &spec_full)?;
    if !polish && !run_irc {
        // Keep TS energy on the same `spec_full` grid as `e_r` and `e_p` (never subtract mixed grids).
        ts_energy = sp_ts.total_energy_eh;
    }
    let fwd_kj = (ts_energy - e_r) * r004_abinitio::units::HARTREE_TO_KJ_MOL;
    let rev_kj = (ts_energy - e_p) * r004_abinitio::units::HARTREE_TO_KJ_MOL;
    let payload = format!(
        "{{\"subcommand\":\"neb\",\"method\":{},\"basis\":{},\"angular\":{},\"grid\":{},\"neb_grid\":{},\"d3bj\":{},\"n_atoms\":{},\"n_ao\":{},\"images\":{},\"idpp_kick_applied\":{},\"neb_iterations\":{},\"neb_converged\":{},\"climbing_index\":{},\"e_reactant_eh\":{},\"e_product_eh\":{},\"e_ts_eh\":{},\"forward_barrier_kj_mol\":{},\"reverse_barrier_kj_mol\":{},\"prfo_converged\":{},\"prfo_max_abs_grad\":{},\"imag_freq_cm_inv\":{imag_json},\"irc\":{irc_json},\"s_squared\":{},\"delta_n_e\":{}}}",
        json_escape(&sp_ts.method_label),
        json_escape(opts.basis.id()),
        json_escape(opts.resolved_angular().as_str()),
        json_escape(grid_name(opts.grid)),
        json_escape(grid_name(neb_grid)),
        sp_ts.d3bj_applied,
        pf.n_atoms,
        sp_ts.n_ao,
        images,
        idpp.transverse_kick_applied,
        neb.iterations,
        neb.converged,
        neb.climbing_index,
        fnum(e_r),
        fnum(e_p),
        fnum(ts_energy),
        fnum(fwd_kj),
        fnum(rev_kj),
        prfo_conv.map_or_else(|| "null".to_owned(), |b| b.to_string()),
        prfo_max_g.map_or_else(|| "null".to_owned(), fnum),
        fnum(sp_ts.s_squared),
        fnum(sp_ts.delta_n_e),
    );
    let table = format!(
        "r004-abinitio neb [Estimated]\n  method : {} / {} ({images} images, polish={polish}, irc={run_irc})\n  E_ts   : {:.10} Ha  dE_fwd={fwd_kj:+.2}  dE_rev={rev_kj:+.2} kJ/mol  imag={imag_json}",
        sp_ts.method_label,
        opts.basis.id(),
        ts_energy,
    );
    let mut residuals = Vec::new();
    if run_irc {
        residuals.push(Residual {
            name: "thermocycle_residual",
            value: thermo_res_eh,
            unit: "E_h",
            tolerance: Some(1.0e-12),
        });
    }
    residuals.push(Residual {
        name: "electron_count_err",
        value: sp_ts.delta_n_e,
        unit: "e",
        tolerance: Some(1.0e-5),
    });
    Ok(SubcmdResult {
        payload_json: payload,
        table_text: table,
        residuals,
        inputs_extra: raw_in,
        protocol: format!("IDPP + CI-NEB (polish={polish}, irc={run_irc})"),
        regime: format!("0 K gas-phase MEP ({} / {})", sp_ts.method_label, opts.basis.id()),
        stopping: format!("neb_max_iter={neb_max_iter}, prfo_max_steps={prfo_max_steps}"),
    })
}

fn cmd_thermo(args: &[String], opts: &mut CommonOpts) -> Result<SubcmdResult, CliError> {
    let mut t_min = NASA9_T_MIN_K;
    let mut t_seam = NASA9_T_SEAM_K;
    let mut t_max = NASA9_T_MAX_K;
    let mut pressure_pa = STANDARD_PRESSURE_1BAR_PA;
    let mut omega0 = 100.0_f64;
    let mut pure_rrho = false;
    let mut do_opt = true;
    let mut apply_so = false;
    let mut species_id: Option<String> = None;
    let mut out_nasa9: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let f = &args[i];
        match f.as_str() {
            "--t-min" => {
                i += 1;
                t_min = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --t-min", "Pass float K."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --t-min", "Pass float K."))?;
            }
            "--t-seam" => {
                i += 1;
                t_seam = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --t-seam", "Pass float K."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --t-seam", "Pass float K."))?;
            }
            "--t-max" => {
                i += 1;
                t_max = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --t-max", "Pass float K."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --t-max", "Pass float K."))?;
            }
            "--pressure-pa" => {
                i += 1;
                pressure_pa = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --pressure-pa", "Pass float Pa."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --pressure-pa", "Pass positive float."))?;
            }
            "--omega0" => {
                i += 1;
                omega0 = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --omega0", "Pass float cm^-1."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --omega0", "Pass positive float."))?;
            }
            "--pure-rrho" => pure_rrho = true,
            "--no-opt" => do_opt = false,
            "--spin-orbit" => apply_so = true,
            "--species-id" => {
                i += 1;
                species_id = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --species-id", "Pass identifier."))?,
                );
            }
            "--out-nasa9" => {
                i += 1;
                out_nasa9 = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --out-nasa9", "Pass path."))?,
                );
            }
            _ => {
                if !consume_common_flag(f, args, &mut i, opts)? {
                    return Err(CliError::usage(
                        format!("unknown flag '{f}' for thermo"),
                        "Run `r004-abinitio --help-json`.",
                    ));
                }
            }
        }
        i += 1;
    }
    opts.validate_rule11()?;
    if let Some(p) = out_nasa9.as_deref() {
        guard_no_chemdb_output(p, "--out-nasa9")?;
    }
    let (mut geom, pf, raw_in) =
        load_geometry(opts.smiles.as_deref(), opts.xyz.as_deref(), opts, 20.0)?;
    let isotopes = parse_isotopes(&geom.atomic_numbers, opts.isotopes.as_deref())?;
    let spec = opts.build_qm_spec(geom.charge, geom.spin_2s, None)?;
    if do_opt && geom.atomic_numbers.len() > 1 {
        let atoms: Vec<(u8, [f64; 3])> = geom
            .atomic_numbers
            .iter()
            .copied()
            .zip(geom.coords_bohr.iter().copied())
            .collect();
        let opt_res = optimize_geometry_qm(
            &atoms,
            &spec,
            &OptConfig {
                max_steps: 60,
                max_grad_tol: 5.0e-5,
                rms_grad_tol: 2.5e-5,
                delta_e_tol: 1.0e-8,
                fail_on_unconverged: true,
                ..OptConfig::default()
            },
        )
        .map_err(CliError::from_scf)?;
        geom.coords_bohr = opt_res.final_coords_bohr;
    }
    let atoms: Vec<(u8, [f64; 3])> = geom
        .atomic_numbers
        .iter()
        .copied()
        .zip(geom.coords_bohr.iter().copied())
        .collect();
    let sp = run_single_point(&atoms, &spec)?;
    let (freqs, masses_da, sigma) = if geom.atomic_numbers.len() == 1 {
        let ms = resolve_isotope_masses_da(&isotopes).map_err(CliError::from_scf)?;
        (Vec::new(), vec![ms[0].mass_da], 1u32)
    } else {
        let harm = compute_hessian_adiabatic(&isotopes, &geom.coords_bohr, &spec, 5.0e-3)?;
        if harm.n_imaginary != 0 {
            return Err(CliError::refusal(
                "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
                format!(
                    "thermo requires a local minimum (n_imag=0), got n_imag={} ({:?})",
                    harm.n_imaginary, harm.frequencies_cm_inv
                ),
                "Re-optimize the geometry before running thermo (omit --no-opt).",
                None,
            ));
        }
        let ms: Vec<f64> = harm.masses.iter().map(|m| m.mass_da).collect();
        let sig = detect_rotational_symmetry_number(&geom.atomic_numbers, &ms, &geom.coords_bohr, 0.02)
            .map_err(CliError::from_scf)?;
        (harm.frequencies_cm_inv, ms, sig)
    };
    let electronic_levels = if apply_so && geom.atomic_numbers.len() == 1 && geom.charge == 0 {
        codata_atomic_ref(geom.atomic_numbers[0])
            .ok()
            .filter(|r| !r.fine_structure_levels.is_empty())
            .map(|r| r.fine_structure_levels.to_vec())
    } else {
        None
    };
    let sp_name = species_id.unwrap_or_else(|| hill_label(&geom.atomic_numbers, geom.charge));
    let ea = atomic_energies_for(&geom.atomic_numbers, opts)?;
    let mode = if pure_rrho {
        QuasiRrhoMode::PureRrho
    } else {
        QuasiRrhoMode::Grimme2012 {
            omega_0_cm_inv: omega0,
            b_av_kg_m2: 1.0e-44,
        }
    };
    let rrho_in = RrhoSpeciesInput {
        label: sp_name.clone(),
        atomic_numbers: geom.atomic_numbers.clone(),
        masses_da,
        coords_bohr: geom.coords_bohr.clone(),
        charge: geom.charge,
        spin_2s: geom.spin_2s,
        e_elec_eh: sp.total_energy_eh,
        frequencies_cm_inv: freqs,
        sigma_rot: sigma,
        electronic_levels,
    };
    let copts = CompileSpeciesOpts {
        mode,
        apply_spin_orbit: apply_so,
        method_label: &sp.method_label,
        basis_label: opts.basis.id(),
        grid_label: grid_name(opts.grid),
        pressure_pa,
        t_bounds: [t_min, t_seam, t_max],
    };
    let compiled = compile_species_nasa9(&sp_name, &rrho_in, &ea, copts).map_err(CliError::from_scf)?;
    let card_json = nasa9_card_json(&compiled);
    let mut out_path_json = "null".to_owned();
    if let Some(p) = out_nasa9.as_deref() {
        let mut bytes = card_json.clone();
        bytes.push('\n');
        write_atomic_checked(p, bytes.as_bytes(), "--out-nasa9")?;
        let fb3 = format!("b3:{}", fs_blake3::hash_bytes(bytes.as_bytes()).to_hex());
        out_path_json = format!("{{\"path\":{},\"blake3\":{}}}", json_escape(p), json_escape(&fb3));
    }
    let max_seam = compiled
        .seam_err_cp_over_r
        .max(compiled.seam_err_h_over_rt)
        .max(compiled.seam_err_s_over_r);
    let payload = format!(
        "{{\"subcommand\":\"thermo\",\"method\":{},\"basis\":{},\"angular\":{},\"grid\":{},\"d3bj\":{},\"n_atoms\":{},\"n_ao\":{},\"s_squared\":{},\"delta_n_e\":{},\"out_nasa9\":{out_path_json},\"nasa9_card\":{card_json}}}",
        json_escape(&sp.method_label),
        json_escape(opts.basis.id()),
        json_escape(opts.resolved_angular().as_str()),
        json_escape(grid_name(opts.grid)),
        sp.d3bj_applied,
        pf.n_atoms,
        sp.n_ao,
        fnum(sp.s_squared),
        fnum(sp.delta_n_e),
    );
    let table = format!(
        "r004-abinitio thermo [Estimated, origin=Computed]\n  species: {} ({} / {}, sigma={})\n  dHf298 : {:.3} kJ/mol  S298={:.3} J/(mol K)  Cp298={:.3} J/(mol K)\n  NASA-9 : [{t_min:.0}, {t_seam:.0}, {t_max:.0}] K  seam_max={max_seam:.3e}  min_cv={:.3}  card={}",
        compiled.species_id,
        sp.method_label,
        opts.basis.id(),
        compiled.sigma_rot,
        compiled.datum.dhf_298k_kj_mol,
        compiled.rrho_298.s_total_j_mol_k,
        compiled.rrho_298.cp_j_mol_k,
        compiled.min_cv_j_mol_k,
        compiled.card_blake3,
    );
    Ok(SubcmdResult {
        payload_json: payload,
        table_text: table,
        residuals: vec![
            Residual {
                name: "nasa9_seam_max",
                value: max_seam,
                unit: "dimensionless",
                tolerance: Some(1.0e-10),
            },
            Residual {
                name: "electron_count_err",
                value: sp.delta_n_e,
                unit: "e",
                tolerance: Some(1.0e-5),
            },
        ],
        inputs_extra: raw_in,
        protocol: format!("RRHO/Grimme-2012 -> 2-region C1 NASA-9 ({} / {})", sp.method_label, opts.basis.id()),
        regime: format!("ideal gas, p°={pressure_pa:.0} Pa, T=[{t_min:.1},{t_max:.1}] K, pure_rrho={pure_rrho}"),
        stopping: "exact KKT C1 seam at t_seam + c_v > 0 check".to_owned(),
    })
}

fn hill_label(zs: &[u8], charge: i32) -> String {
    let counts = elemental_counts(zs);
    let mut s = String::new();
    let mut push_el = |sym: &str| {
        if let Some(&n) = counts.get(sym) {
            s.push_str(sym);
            if n > 1 {
                let _ = write!(s, "{n}");
            }
        }
    };
    if counts.contains_key("C") {
        push_el("C");
        push_el("H");
        for (&sym, &n) in &counts {
            if sym != "C" && sym != "H" {
                s.push_str(sym);
                if n > 1 {
                    let _ = write!(s, "{n}");
                }
            }
        }
    } else {
        for (&sym, &n) in &counts {
            s.push_str(sym);
            if n > 1 {
                let _ = write!(s, "{n}");
            }
        }
    }
    if charge > 0 {
        let _ = write!(s, "_p{charge}");
    } else if charge < 0 {
        let _ = write!(s, "_m{}", charge.unsigned_abs());
    }
    if s.is_empty() {
        "SP".to_owned()
    } else {
        s
    }
}

fn cmd_reactor(args: &[String], opts: &mut CommonOpts) -> Result<SubcmdResult, CliError> {
    let mut reactants_arg: Option<String> = None;
    let mut products_arg: Option<String> = None;
    let mut t_k = 1600.0_f64;
    let mut p_pa = STANDARD_PRESSURE_1BAR_PA;
    let mut t_end_s = 1.0_f64;
    let mut images = 7usize;
    let mut neb_max_iter = 45usize;
    let mut prfo_max_steps = 25usize;
    let mut neb_grid = GridPreset::Coarse;
    let mut i = 0;
    while i < args.len() {
        let f = &args[i];
        match f.as_str() {
            "--reactants" => {
                i += 1;
                reactants_arg = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --reactants", "Pass SMILES."))?,
                );
            }
            "--products" => {
                i += 1;
                products_arg = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| CliError::usage("missing --products", "Pass SMILES."))?,
                );
            }
            "--t-k" => {
                i += 1;
                t_k = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --t-k", "Pass float K."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --t-k", "Pass float K in [250, 2900]."))?;
            }
            "--p-pa" => {
                i += 1;
                p_pa = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --p-pa", "Pass float Pa."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --p-pa", "Pass positive float."))?;
            }
            "--t-end-s" => {
                i += 1;
                t_end_s = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --t-end-s", "Pass float s."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --t-end-s", "Pass positive float."))?;
            }
            "--images" => {
                i += 1;
                images = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --images", "Pass integer."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --images", "Pass integer >= 3."))?;
            }
            "--neb-max-iter" => {
                i += 1;
                neb_max_iter = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --neb-max-iter", "Pass integer."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --neb-max-iter", "Pass integer."))?;
            }
            "--prfo-max-steps" => {
                i += 1;
                prfo_max_steps = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --prfo-max-steps", "Pass integer."))?
                    .parse()
                    .map_err(|_| CliError::usage("invalid --prfo-max-steps", "Pass integer."))?;
            }
            "--neb-grid" => {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or_else(|| CliError::usage("missing --neb-grid", "Pass coarse|medium|fine."))?;
                neb_grid = parse_grid(v).ok_or_else(|| {
                    CliError::usage(format!("invalid --neb-grid '{v}'"), "Use coarse, medium, or fine.")
                })?;
            }
            _ => {
                if !consume_common_flag(f, args, &mut i, opts)? {
                    return Err(CliError::usage(
                        format!("unknown flag '{f}' for reactor"),
                        "Run `r004-abinitio --help-json`.",
                    ));
                }
            }
        }
        i += 1;
    }
    opts.validate_rule11()?;
    if !(220.0..=2900.0).contains(&t_k) || !p_pa.is_finite() || p_pa <= 0.0 || !t_end_s.is_finite() || t_end_s <= 0.0 {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("invalid reactor conditions: T={t_k} K, P={p_pa} Pa, t_end={t_end_s} s"),
            "Require T in [220, 2900] K, P > 0 Pa, t_end > 0 s.",
            None,
        ));
    }
    let r_list: Vec<&str> = reactants_arg
        .as_deref()
        .ok_or_else(|| CliError::usage("missing --reactants", "Pass e.g. --reactants 'C#N'."))?
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let p_list: Vec<&str> = products_arg
        .as_deref()
        .ok_or_else(|| CliError::usage("missing --products", "Pass e.g. --products '[C-]#[NH+]'."))?
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if r_list.len() != 1 || p_list.len() != 1 {
        return Err(CliError::refusal(
            "FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED",
            format!(
                "reactor CLI currently supports single-channel unimolecular A <=> B ({} reactant(s), {} product(s) given)",
                r_list.len(),
                p_list.len()
            ),
            "Pass one reactant and one product (e.g. --reactants 'C#N' --products '[C-]#[NH+]'); multi-species mechanisms use the library API (r004_abinitio::thermo_compile).",
            None,
        ));
    }
    let (mut g_r, pf, mut raw_in) =
        load_endpoint_arg(r_list[0], opts, images.saturating_mul(8) as f64)?;
    let (g_p, _, raw_p) = load_endpoint_arg(p_list[0], opts, 1.0)?;
    if g_r.charge != g_p.charge {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!(
                "charge mismatch between reactant ({}) and product ({})",
                g_r.charge, g_p.charge
            ),
            "Provide charge-balanced endpoints or pass an explicit common --charge.",
            None,
        ));
    }
    if g_r.spin_2s != g_p.spin_2s {
        return Err(CliError::refusal(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!(
                "spin multiplicity mismatch between reactant (2S={}) and product (2S={})",
                g_r.spin_2s, g_p.spin_2s
            ),
            "Pass matching endpoint spin headers or an explicit common --mult.",
            None,
        ));
    }
    raw_in.push(0xfe);
    raw_in.extend_from_slice(&raw_p);
    let mut p_coords = reorder_to_match_inventory(&g_r.atomic_numbers, &g_p.atomic_numbers, &g_p.coords_bohr)?;
    let zs = g_r.atomic_numbers.clone();
    let isos = parse_isotopes(&zs, opts.isotopes.as_deref())?;
    let spec_full = opts.build_qm_spec(g_r.charge, g_r.spin_2s, None)?;
    let spec_neb = opts.build_qm_spec(g_r.charge, g_r.spin_2s, Some(neb_grid))?;
    let opt_cfg = OptConfig {
        max_steps: 50,
        max_grad_tol: 5.0e-5,
        rms_grad_tol: 2.5e-5,
        delta_e_tol: 1.0e-8,
        fail_on_unconverged: true,
        ..OptConfig::default()
    };
    let ra: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(g_r.coords_bohr.iter().copied()).collect();
    let pa: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(p_coords.iter().copied()).collect();
    let or = optimize_geometry_qm(&ra, &spec_full, &opt_cfg).map_err(CliError::from_scf)?;
    let op = optimize_geometry_qm(&pa, &spec_full, &opt_cfg).map_err(CliError::from_scf)?;
    g_r.coords_bohr = or.final_coords_bohr;
    p_coords = op.final_coords_bohr;
    let harm_r = compute_hessian_adiabatic(&isos, &g_r.coords_bohr, &spec_full, 5.0e-3)?;
    let harm_p = compute_hessian_adiabatic(&isos, &p_coords, &spec_full, 5.0e-3)?;
    if harm_r.n_imaginary != 0 || harm_p.n_imaginary != 0 {
        return Err(CliError::refusal(
            "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
            format!(
                "endpoint is not a true minimum (reactant n_imag={}, product n_imag={})",
                harm_r.n_imaginary, harm_p.n_imaginary
            ),
            "Provide geometries relaxing to n_imag=0 minima.",
            None,
        ));
    }
    let masses_da: Vec<f64> = harm_r.masses.iter().map(|m| m.mass_da).collect();
    let sig_r = detect_rotational_symmetry_number(&zs, &masses_da, &g_r.coords_bohr, 0.02)
        .map_err(CliError::from_scf)?;
    let sig_p = detect_rotational_symmetry_number(&zs, &masses_da, &p_coords, 0.02)
        .map_err(CliError::from_scf)?;
    let ea = atomic_energies_for(&zs, opts)?;
    let method_lbl = spec_full.method.label();
    let copts = CompileSpeciesOpts::standard_1bar(&method_lbl, opts.basis.id(), grid_name(opts.grid));
    let rr_r = RrhoSpeciesInput {
        label: "REACTANT".to_owned(),
        atomic_numbers: zs.clone(),
        masses_da: masses_da.clone(),
        coords_bohr: g_r.coords_bohr.clone(),
        charge: g_r.charge,
        spin_2s: g_r.spin_2s,
        e_elec_eh: or.final_energy_eh,
        frequencies_cm_inv: harm_r.frequencies_cm_inv,
        sigma_rot: sig_r,
        electronic_levels: None,
    };
    let rr_p = RrhoSpeciesInput {
        label: "PRODUCT".to_owned(),
        atomic_numbers: zs.clone(),
        masses_da: masses_da.clone(),
        coords_bohr: p_coords.clone(),
        charge: g_r.charge,
        spin_2s: g_r.spin_2s,
        e_elec_eh: op.final_energy_eh,
        frequencies_cm_inv: harm_p.frequencies_cm_inv,
        sigma_rot: sig_p,
        electronic_levels: None,
    };
    let c_r = compile_species_nasa9("R0", &rr_r, &ea, copts).map_err(CliError::from_scf)?;
    let c_p = compile_species_nasa9("P0", &rr_p, &ea, copts).map_err(CliError::from_scf)?;

    let (r_al, p_al, aligned_tri) =
        align_heavy_backbone_if_triatomic_isom(&zs, &g_r.coords_bohr, &p_coords);
    let idpp = generate_idpp_band(
        &r_al,
        &p_al,
        &IdppConfig {
            n_images: images,
            kabsch_align: !aligned_tri,
            transverse_kick_bohr: 0.9,
            ..IdppConfig::default()
        },
    )
    .map_err(CliError::from_scf)?;
    let band: Vec<Vec<f64>> = idpp
        .images_bohr
        .iter()
        .map(|im| im.iter().flat_map(|c| *c).collect())
        .collect();
    let neb = run_ci_neb_nd(
        &band,
        &CiNebConfig {
            spring_k: 0.08,
            climb_trigger: 0.02,
            climb_force_after_iter: Some(8),
            enable_climbing: true,
            force_tol: 4.0e-3,
            max_iter: neb_max_iter,
            max_step: 0.16,
            fire_dt: 0.6,
            fire_dt_max: 2.0,
            remove_3d_translation: true,
        },
        |x| {
            let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
            let (e, g) = qm_eval_fn(&zs, &cs, &spec_neb)?;
            Ok((e, g.iter().flat_map(|v| *v).collect()))
        },
    )
    .map_err(CliError::from_scf)?;
    let prfo = refine_ts_prfo_nd(
        &neb.images[neb.climbing_index],
        Some(&neb.climbing_tangent),
        &PrfoConfig {
            grad_tol: 8.0e-5,
            rms_tol: 4.0e-5,
            max_steps: prfo_max_steps,
            trust_radius: 0.14,
            hess_refresh_every: 6,
            ..PrfoConfig::default()
        },
        |x| {
            let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
            let (e, g) = qm_eval_fn(&zs, &cs, &spec_full)?;
            Ok((e, g.iter().flat_map(|v| *v).collect()))
        },
    )
    .map_err(CliError::from_scf)?;
    if !prfo.converged {
        return Err(CliError::refusal(
            "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
            format!("TS P-RFO failed to converge (max|g|={:.3e})", prfo.max_abs_grad),
            "Increase --prfo-max-steps or --neb-max-iter.",
            None,
        ));
    }
    let ts_coords: Vec<[f64; 3]> = prfo.coords.as_chunks::<3>().0.to_vec();
    let harm_ts = compute_hessian_adiabatic(&isos, &ts_coords, &spec_full, 5.0e-3)?;
    if harm_ts.n_imaginary != 1 {
        return Err(CliError::refusal(
            "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
            format!("expected exact 1 imaginary TS mode, got {}", harm_ts.n_imaginary),
            "Refine NEB band with more --images or --neb-max-iter.",
            None,
        ));
    }
    let ts_freqs = harm_ts.frequencies_cm_inv.clone();
    let ts_masses = harm_ts.masses.clone();
    let imag_cm = ts_freqs[0];
    let ref_r = ReferenceBasin {
        label: "reactant".to_owned(),
        coords_bohr: r_al.clone(),
        energy_eh: or.final_energy_eh,
        identity: perceive_basin_identity(&zs, &r_al, g_r.charge, g_r.spin_2s)
            .map_err(CliError::from_scf)?,
    };
    let ref_p = ReferenceBasin {
        label: "product".to_owned(),
        coords_bohr: p_al.clone(),
        energy_eh: op.final_energy_eh,
        identity: perceive_basin_identity(&zs, &p_al, g_r.charge, g_r.spin_2s)
            .map_err(CliError::from_scf)?,
    };
    let mut irc_eval = |c: &[[f64; 3]]| qm_eval_fn(&zs, c, &spec_full);
    let irc_conf = confirm_from_harmonic(
        &zs,
        &ts_masses,
        &ts_coords,
        prfo.energy,
        prfo.max_abs_grad,
        harm_ts,
        &ref_r,
        &ref_p,
        g_r.charge,
        g_r.spin_2s,
        &TsConfirmConfig {
            endpoint_energy_tol_eh: 1.0e-5,
            irc: IrcConfig {
                step_size_mw: 0.25,
                max_steps_per_side: 30,
                ..IrcConfig::default()
            },
            ..TsConfirmConfig::default()
        },
        &mut irc_eval,
    )
    .map_err(CliError::from_scf)?;
    let sig_ts = detect_rotational_symmetry_number(&zs, &masses_da, &ts_coords, 0.02)
        .map_err(CliError::from_scf)?;
    let rr_ts = RrhoSpeciesInput {
        label: "TS".to_owned(),
        atomic_numbers: zs.clone(),
        masses_da,
        coords_bohr: ts_coords.clone(),
        charge: g_r.charge,
        spin_2s: g_r.spin_2s,
        e_elec_eh: prfo.energy,
        frequencies_cm_inv: ts_freqs,
        sigma_rot: sig_ts,
        electronic_levels: None,
    };
    let tst = compile_eyring_tst_rate(
        "R0_TO_P0",
        &[&rr_r],
        &rr_ts,
        imag_cm,
        TstFitOpts {
            t_fit_min_k: 400.0,
            t_fit_max_k: 2500.0,
            ..TstFitOpts::default()
        },
    )
    .map_err(CliError::from_scf)?;
    let eq_bank = build_eq_bank(&[(&c_r, &zs), (&c_p, &zs)])?;
    let rxn = ElementaryReactionV1::new(
        ReactionId::new("R0_TO_P0").expect("rxn id"),
        vec![(SpeciesId::new("R0").expect("sp"), 1)],
        vec![(SpeciesId::new("P0").expect("sp"), 1)],
        tst.rate,
    )
    .map_err(|e| CliError::refusal("FCHEM-RUNG-OUT-OF-DOMAIN", format!("reaction: {e}"), "Check TST rate.", None))?;
    let mech = IdealGasKineticsV1::new(eq_bank, "r004-cli-reactor", 1, vec![rxn], 1.0e-11)
        .map_err(|e| CliError::refusal("FCHEM-RUNG-OUT-OF-DOMAIN", format!("kinetics: {e}"), "Check models.", None))?;
    let vol = Volume::new(1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t_k / p_pa);
    let mut amts = vec![Amount::new(0.0); 2];
    for (idx, m) in mech.thermodynamics().models().iter().enumerate() {
        if m.species().as_str() == "R0" {
            amts[idx] = Amount::new(1.0);
        }
    }
    let ctrl = IsochoricKineticsSolve {
        method: IsochoricKineticsMethod::Sdirk2,
        minimum_temperature_k: 200.0,
        maximum_temperature_k: 3000.0,
        energy_tolerance_j: 2.5e-5,
        relative_tolerance: 1.0e-9,
        absolute_amount_tolerance_mol: 1.0e-13,
        entropy_tolerance_j_k: 1.0e-6,
        relative_conservation_tolerance: 1.0e-11,
        initial_step_s: (t_end_s * 1.0e-12).clamp(1.0e-18, 1.0e-5),
        maximum_step_s: (t_end_s * 0.25).max(1.0e-9),
        minimum_step_s: 1.0e-24,
        maximum_steps: 80_000,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    };
    let mut rx = IsochoricReactor::new(mech.clone(), ctrl, || false)
        .map_err(|e| CliError::refusal("FCHEM-RUNG-OUT-OF-DOMAIN", format!("reactor init: {e}"), "Check T/P.", None))?;
    let view = rx
        .advance_adiabatic(&amts, vol, Temperature::new(t_k), Time::new(t_end_s), || false)
        .map_err(|e| CliError::refusal("FCHEM-RUNG-OUT-OF-DOMAIN", format!("reactor solve: {e}"), "Check t_end/T.", None))?;
    let t_fin = view.temperature().value();
    let mut n_r = 0.0_f64;
    let mut n_p = 0.0_f64;
    for (m, a) in mech.thermodynamics().models().iter().zip(view.amounts().iter()) {
        if m.species().as_str() == "R0" {
            n_r = a.value();
        } else {
            n_p = a.value();
        }
    }
    let gr_fin = c_r.model.evaluate_properties(Temperature::new(t_fin)).map_err(|e| {
        CliError::refusal("FCHEM-NUM-NONFINITE", format!("eval R0: {e}"), "Check T_fin.", None)
    })?.g().value();
    let gp_fin = c_p.model.evaluate_properties(Temperature::new(t_fin)).map_err(|e| {
        CliError::refusal("FCHEM-NUM-NONFINITE", format!("eval P0: {e}"), "Check T_fin.", None)
    })?.g().value();
    let k_eq = (-(gp_fin - gr_fin) / (UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t_fin)).exp();
    let q_fin = if n_r > 0.0 { n_p / n_r } else { f64::INFINITY };
    let dh_298 = c_p.datum.dhf_298k_kj_mol - c_r.datum.dhf_298k_kj_mol;
    let bal = view.balance();
    let ts_atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(ts_coords.iter().copied()).collect();
    let sp_ts = run_single_point(&ts_atoms, &spec_full)?;
    let payload = format!(
        "{{\"subcommand\":\"reactor\",\"method\":{},\"basis\":{},\"angular\":{},\"grid\":{},\"d3bj\":{},\"n_atoms\":{},\"n_ao\":{},\"reactant_input\":{},\"product_input\":{},\"t0_k\":{},\"p0_pa\":{},\"t_end_s\":{},\"t_final_k\":{},\"delta_h_298k_kj_mol\":{},\"exothermic\":{},\"ts_imag_freq_cm_inv\":{},\"ts_barrier_kj_mol\":{},\"n_reactant_final_mol\":{},\"n_product_final_mol\":{},\"q_final\":{},\"k_eq_at_t_final\":{},\"entropy_change_j_k\":{},\"element_residual\":{},\"s_squared\":{},\"delta_n_e\":{},\"r0_card_blake3\":{},\"p0_card_blake3\":{}}}",
        json_escape(&method_lbl),
        json_escape(opts.basis.id()),
        json_escape(opts.resolved_angular().as_str()),
        json_escape(grid_name(opts.grid)),
        sp_ts.d3bj_applied,
        pf.n_atoms,
        sp_ts.n_ao,
        json_escape(r_list[0]),
        json_escape(p_list[0]),
        fnum(t_k),
        fnum(p_pa),
        fnum(t_end_s),
        fnum(t_fin),
        fnum(dh_298),
        dh_298 < 0.0,
        fnum(imag_cm),
        fnum(tst.delta_e_barrier_kj_mol),
        fnum(n_r),
        fnum(n_p),
        fnum(q_fin),
        fnum(k_eq),
        fnum(bal.entropy_change_j_k),
        fnum(bal.maximum_relative_element_residual),
        fnum(sp_ts.s_squared),
        fnum(sp_ts.delta_n_e),
        json_escape(&c_r.card_blake3),
        json_escape(&c_p.card_blake3),
    );
    let table = format!(
        "r004-abinitio reactor [Estimated]\n  rxn    : {} <=> {} ({} / {})\n  dH298  : {dh_298:+.2} kJ/mol  Ea_0={:.2} kJ/mol  imag={imag_cm:.2} cm^-1\n  state  : T {t_k:.1} -> {t_fin:.2} K  n_R={n_r:.6}  n_P={n_p:.6} mol\n  eq     : Q={q_fin:.6e}  K_eq(T_fin)={k_eq:.6e}  dS={:+.4} J/K",
        r_list[0],
        p_list[0],
        method_lbl,
        opts.basis.id(),
        tst.delta_e_barrier_kj_mol,
        bal.entropy_change_j_k,
    );
    Ok(SubcmdResult {
        payload_json: payload,
        table_text: table,
        residuals: vec![
            Residual {
                name: "thermocycle_residual",
                value: irc_conf.thermocycle_residual_eh,
                unit: "E_h",
                tolerance: Some(1.0e-12),
            },
            Residual {
                name: "element_balance_rel",
                value: bal.maximum_relative_element_residual,
                unit: "dimensionless",
                tolerance: Some(1.0e-11),
            },
            Residual {
                name: "electron_count_err",
                value: sp_ts.delta_n_e,
                unit: "e",
                tolerance: Some(1.0e-5),
            },
        ],
        inputs_extra: raw_in,
        protocol: format!("SMILES -> DFT -> CI-NEB/P-RFO -> NASA-9 + Eyring TST -> fs-gas IsochoricReactor ({method_lbl}/{})", opts.basis.id()),
        regime: format!("adiabatic isochoric ideal gas, T0={t_k:.1} K, P0={p_pa:.0} Pa, t_end={t_end_s:.3e} s"),
        stopping: format!("Sdirk2 rtol=1e-9, max_steps=80000, t_end={t_end_s:.3e} s"),
    })
}

fn main() {
    let t0 = Instant::now();
    let argv: Vec<String> = env::args().collect();
    let rest: Vec<String> = argv.iter().skip(1).cloned().collect();
    let mut opts = CommonOpts::default();

    if rest.is_empty() || rest[0] == "--help" || rest[0] == "-h" || rest[0] == "help" {
        println!(
            "r004-abinitio {FCHEM_VERSION} (off-graph pure-Rust ab initio QM/DFT + NEB + NASA-9 + fs-gas CLI, Estimated only)\n\n\
             USAGE:\n  r004-abinitio <subcommand> [flags]\n  r004-abinitio --help-json\n\n\
             SUBCOMMANDS:\n  energy    Single-point RHF/UHF/SVWN5/PBE/PBE0 (+D3BJ) energy\n  opt       Analytic-gradient BFGS geometry optimization\n  freq      Eckart-projected harmonic frequencies (--isotopes '1:2H,2:2H')\n  aimd      Deterministic NVE velocity-Verlet AIMD\n  neb       IDPP + CI-NEB (--polish --irc)\n  thermo    RRHO / Grimme-2012 quasi-RRHO -> NASA-9 card (--out-nasa9)\n  reactor   End-to-end SMILES -> DFT -> TS -> NASA-9/TST -> fs-gas reactor\n\n\
             EXIT CODES: 0=ok/help, 1=usage/io, 2=typed FCHEM refusal, 3=RULE 1.1 / preflight budget refusal"
        );
        return;
    }

    if rest[0] == "--version" || rest[0] == "-V" {
        let inputs_b3 = hash_inputs(&argv, b"version");
        let cmd = vec!["r004-abinitio".to_owned(), "--version".to_owned()];
        let meta = EnvelopeMeta {
            argv: &argv,
            command: &cmd,
            seed: None,
            inputs_b3: &inputs_b3,
            claim_class: "NoClaim",
            protocol: "version introspection",
            regime: "metadata",
            stopping: "immediate",
            opts: &opts,
            wall_ms: t0.elapsed().as_millis(),
        };
        let payload = format!("{{\"binary\":\"r004-abinitio\",\"version\":{}}}", json_escape(FCHEM_VERSION));
        println!("{}", render_envelope(&meta, None, Some(&payload), None));
        return;
    }

    if rest[0] == "--help-json" {
        opts.canonical_timing = rest.iter().any(|a| a == "--canonical-timing");
        let inputs_b3 = hash_inputs(&argv, b"help-json");
        let cmd = vec!["r004-abinitio".to_owned(), "--help-json".to_owned()];
        let meta = EnvelopeMeta {
            argv: &argv,
            command: &cmd,
            seed: None,
            inputs_b3: &inputs_b3,
            claim_class: "NoClaim",
            protocol: "agent CLI schema discovery",
            regime: "metadata",
            stopping: "immediate",
            opts: &opts,
            wall_ms: t0.elapsed().as_millis(),
        };
        let payload = help_json_payload();
        println!("{}", render_envelope(&meta, None, Some(&payload), None));
        return;
    }

    let sub = rest[0].as_str();
    let sub_args = &rest[1..];
    let cmd_vec = if sub.is_empty() {
        vec!["r004-abinitio".to_owned()]
    } else {
        vec!["r004-abinitio".to_owned(), sub.to_owned()]
    };
    let res = match sub {
        "energy" => cmd_energy(sub_args, &mut opts),
        "opt" => cmd_opt(sub_args, &mut opts),
        "freq" => cmd_freq(sub_args, &mut opts),
        "aimd" => cmd_aimd(sub_args, &mut opts),
        "neb" => cmd_neb(sub_args, &mut opts),
        "thermo" => cmd_thermo(sub_args, &mut opts),
        "reactor" => cmd_reactor(sub_args, &mut opts),
        other => Err(CliError::usage(
            format!("unknown subcommand '{other}'"),
            "Use one of: energy, opt, freq, aimd, neb, thermo, reactor, or --help-json.",
        )),
    };

    let wall_ms = t0.elapsed().as_millis();
    let res = res.and_then(|ok| {
        if let Some(bad) = ok.residuals.iter().find(|r| !r.value.is_finite()) {
            return Err(CliError::refusal(
                "FCHEM-NUM-NONFINITE",
                format!("non-finite conservation residual '{}' ({})", bad.name, bad.value),
                "Inspect geometry/SCF stability and retry with a tighter grid or smaller step.",
                None,
            ));
        }
        Ok(ok)
    });
    match res {
        Ok(ok) => {
            if opts.format == OutputFormat::Table {
                println!("{}", ok.table_text);
            } else {
                let inputs_b3 = hash_inputs(&argv, &ok.inputs_extra);
                let meta = EnvelopeMeta {
                    argv: &argv,
                    command: &cmd_vec,
                    seed: Some(opts.seed),
                    inputs_b3: &inputs_b3,
                    claim_class: "Estimated",
                    protocol: &ok.protocol,
                    regime: &ok.regime,
                    stopping: &ok.stopping,
                    opts: &opts,
                    wall_ms,
                };
                println!(
                    "{}",
                    render_envelope(&meta, Some(&ok.residuals), Some(&ok.payload_json), None)
                );
            }
        }
        Err(err) => {
            let inputs_b3 = hash_inputs(&argv, err.code.as_bytes());
            let meta = EnvelopeMeta {
                argv: &argv,
                command: &cmd_vec,
                seed: Some(opts.seed),
                inputs_b3: &inputs_b3,
                claim_class: "Refused",
                protocol: "fail-closed CLI gate",
                regime: "preflight or execution refusal",
                stopping: "refused",
                opts: &opts,
                wall_ms,
            };
            println!("{}", render_envelope(&meta, None, None, Some(&err)));
            process::exit(err.exit_code);
        }
    }
}
