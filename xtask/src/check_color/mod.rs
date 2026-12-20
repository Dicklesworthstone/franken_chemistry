//! `cargo xtask check-color`: G-VV-CGR-03 (the literal rule and the handle rule) and G-VV-CGR-04 (no promotion)
//! (BD-023.01–.03; plan §47.5 `check-color`, §48.10 CGR-03 and CGR-04, §7.3; ADR-004; DR-X1-3; INV-CLM-01).
//!
//! - **Literal** ([`literal`], BD-023.01): a fail-closed token scan of every `fchem-*` package's `src/`; a positive
//!   `Color::Verified` / `Color::Validated` construction outside `fchem-admit` and test code fails, a pattern that
//!   reads a colour passes, and a file the tokeniser cannot read refuses (never passes by default).
//! - **Handle** ([`handle`], BD-023.02): over rustdoc JSON with private items, a bare `AdmittedColor` field of either
//!   visibility in a public type outside `fchem-admit` fails, and so does a public raw `fs_evidence::Color` field in
//!   a public type of any `fchem-*` package (INV-CLM-01).
//! - **No promotion** ([`no_promotion`], BD-023.03): over rustdoc JSON, a public function of a numerical-only package
//!   returning an authority-bearing type anywhere in its return type fails; the empty set at M0 passes.
//! - **One verifier** ([`verifier`], BD-050.04; INV-CLM-02): over rustdoc JSON, exactly one `impl AdmissionVerifier`
//!   (rustdoc-resolved, so aliases and re-exports count), in `fchem-admit`, on a non-public type, and the
//!   `ClaimAdmissionHandle` issuable only there; by token scan, no `from_receipt` call outside `fchem-admit`.
//!
//! Every verdict keys on the package name from `cargo metadata --no-deps --locked`, never the directory. Exit 0 when
//! nothing is found, 1 on any finding or refusal (an unreadable file or a missing rustdoc document is a refusal, so
//! an arm that cannot run is never green), 2 on a usage error. One §56.0 line per package and rule goes to `--log`.

pub mod cache;
pub mod handle;
pub mod lex;
pub mod literal;
pub mod no_promotion;
pub mod rustdoc;
pub mod source;
pub mod verifier;

use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::check_schedule::WorkspaceMetadata;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use crate::schedule::Schedule;

/// The literal rule's bead.
pub const BEAD_LITERAL: &str = "BD-023.01";
/// The handle rule's bead.
pub const BEAD_HANDLE: &str = "BD-023.02";
/// The no-promotion lint's bead.
pub const BEAD_PROMOTION: &str = "BD-023.03";

const CLI_USE: &str = "Usage: cargo xtask check-color [--workspace-root PATH] [--metadata PATH] [--schedule PATH] \
[--authority PATH] [--rustdoc-dir DIR] [--target-dir DIR] [--cache-dir DIR] [--cache-max-mib N] [--no-cache] \
[--rules literal,handle,no-promotion,one-verifier] [--log PATH] [--json] [-h|--help]\n";

/// What green does not prove, printed with every run.
pub const NOT_CHECKED: &str = "NOT checked: colour minted by macro expansion, include!, build scripts or generated \
code; deserialised authority; fields and signatures behind a disabled cfg (another OS, test, an optional-dependency \
feature); authority held inside a returned struct (CGR-04 reads return types); protocol-kernel modules (no \
fchem-protocol yet); one-verifier: impls on types local to a function body, and an identifier assembled by a macro.";

/// A finding's rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    /// A positive colour construction outside `fchem-admit` and tests.
    Literal,
    /// A source file the tokeniser refused.
    Untokenisable,
    /// A bare `AdmittedColor` field.
    Handle,
    /// A public raw `Color` field.
    RawColour,
    /// A numerical-only API returning authority.
    NoPromotion,
    /// A rustdoc document that could not be produced or read in full.
    Unavailable,
    /// INV-CLM-02: an `impl AdmissionVerifier` outside `fchem-admit`, a second or public one there, or none.
    VerifierImpl,
    /// INV-CLM-02: a `from_receipt` call outside `fchem-admit`.
    FromReceipt,
    /// INV-CLM-02: a `ClaimAdmissionHandle` issued or issuable outside `fchem-admit`.
    VerifierHandle,
}

impl Rule {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Rule::Literal => "cgr-03/literal",
            Rule::Untokenisable => "cgr-03/untokenisable",
            Rule::Handle => "cgr-03/handle",
            Rule::RawColour => "cgr-03/raw-colour",
            Rule::NoPromotion => "cgr-04/no-promotion",
            Rule::Unavailable => "check-color/rustdoc-unavailable",
            Rule::VerifierImpl => verifier::VerifierRule::Impl.code(),
            Rule::FromReceipt => verifier::VerifierRule::FromReceipt.code(),
            Rule::VerifierHandle => verifier::VerifierRule::Handle.code(),
        }
    }
}

/// One finding or refusal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The rule.
    pub rule: Rule,
    /// The package.
    pub package: String,
    /// The message (location first).
    pub detail: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.rule.code(), self.detail)
    }
}

/// A workspace package in scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The package name.
    pub name: String,
    /// Its directory.
    pub dir: PathBuf,
    /// Its manifest.
    pub manifest: PathBuf,
}

/// Which rules run, and where their inputs come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The literal rule.
    pub literal: bool,
    /// The handle rule.
    pub handle: bool,
    /// The no-promotion lint.
    pub promotion: bool,
    /// The INV-CLM-02 one-verifier rule.
    pub verifier: bool,
    /// Read `<dir>/<lib>.json` instead of running `cargo rustdoc`.
    pub rustdoc_dir: Option<PathBuf>,
    /// The target directory `cargo rustdoc` writes to.
    pub target_dir: PathBuf,
    /// `registries/schedule.toml`.
    pub schedule: PathBuf,
    /// `registries/authority_types.toml`.
    pub authority: PathBuf,
    /// Optional rustdoc closure cache directory (defaults to `${RCH_TARGET_BASE:-<target_dir>}/rustdoc-cache`).
    pub cache_dir: Option<PathBuf>,
    /// Maximum S3-FIFO rustdoc cache size in MiB (BD-027.28; default 2048 MiB).
    pub cache_max_mib: u64,
    /// Bypass the rustdoc closure cache for cold-cache qualification runs.
    pub no_cache: bool,
}

impl Options {
    /// All rules, the workspace's registries, rustdoc into `<target>/check-color`.
    #[must_use]
    pub fn all(root: &Path) -> Options {
        let target =
            std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
        Options {
            literal: true,
            handle: true,
            promotion: true,
            verifier: true,
            rustdoc_dir: None,
            target_dir: target.join("check-color"),
            schedule: root.join("registries/schedule.toml"),
            authority: root.join(no_promotion::CONFIG_PATH),
            cache_dir: None,
            cache_max_mib: cache::DEFAULT_CACHE_MAX_MIB,
            no_cache: false,
        }
    }
}

/// A run's result.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Every finding and refusal, sorted.
    pub findings: Vec<Finding>,
    /// §56.0 lines, one per package and rule.
    pub lines: Vec<String>,
    /// The human summary.
    pub text: String,
    /// The numerical-only packages present (CGR-04's scope).
    pub numerical: Vec<String>,
    /// Every literal verdict (for tests).
    pub literal: Vec<literal::LiteralVerdict>,
    /// Optional closure-cache resolution stats when closure caching ran.
    pub cache_stats: Option<cache::CacheStats>,
}

impl Report {
    /// True when nothing was found or refused.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    /// The findings of one rule.
    #[must_use]
    pub fn of(&self, rule: Rule) -> Vec<&Finding> {
        self.findings.iter().filter(|f| f.rule == rule).collect()
    }
}

/// The `fchem-*` workspace members, sorted by package name.
#[must_use]
pub fn workspace_packages(meta: &WorkspaceMetadata) -> Vec<Package> {
    let mut out: Vec<Package> = meta
        .packages
        .iter()
        .filter(|p| meta.workspace_members.contains(&p.id) && p.name.starts_with("fchem-"))
        .map(|p| {
            let manifest = PathBuf::from(&p.manifest_path);
            Package {
                name: p.name.clone(),
                dir: manifest
                    .parent()
                    .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
                manifest,
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn outcome(ok: bool) -> &'static str {
    if ok { "PASS" } else { "FAIL" }
}

fn json_list(items: impl IntoIterator<Item = String>) -> String {
    format!(
        "[{}]",
        items
            .into_iter()
            .map(|s| jstr(&s))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn run_literal(packages: &[Package], r: &mut Report) -> Result<(), String> {
    let mut sources = Vec::new();
    for p in packages {
        sources.push(source::load_package(&p.name, &p.dir)?);
    }
    run_literal_sources(&sources, r)
}

/// The literal rule over in-memory or loaded sources, appending findings, lines and text to `r`.
///
/// # Errors
/// A log line the `check-log` reader refuses.
pub fn run_literal_sources(
    sources: &[source::PackageSource],
    r: &mut Report,
) -> Result<(), String> {
    let started = Instant::now();
    let verdicts = literal::check_literals(sources);
    for (src, v) in sources.iter().zip(&verdicts) {
        for h in &v.hits {
            r.findings.push(Finding {
                rule: Rule::Literal,
                package: v.package.clone(),
                detail: format!(
                    "{}/{}:{}: positive `{}` construction ({}) outside fchem-admit and test code: only the one \
                     AdmissionVerifier mints authority (ADR-004); declare Estimated or admit through fchem-admit",
                    v.package, h.file, h.line, h.variant, h.written
                ),
            });
        }
        for u in &v.refused {
            r.findings.push(Finding {
                rule: Rule::Untokenisable,
                package: v.package.clone(),
                detail: format!(
                    "{}/{}:{}: the scanner cannot tokenise this file ({}); check-color refuses rather than pass it",
                    v.package, u.file, u.line, u.detail
                ),
            });
        }
        let mut line = RunLine::check(
            BEAD_LITERAL,
            format!("check-color/literal/{}", v.package),
            started,
        );
        for f in &src.files {
            let bytes = f.text.as_ref().map_or(&b""[..], |t| t.as_bytes());
            line = line.input(&f.rel, digest(bytes));
        }
        if src.files.is_empty() {
            line = line.input("src/", digest(b""));
        }
        let colours: std::collections::BTreeSet<String> =
            v.hits.iter().map(|h| h.variant.clone()).collect();
        r.lines.push(
            line.outcome(outcome(v.is_ok()))
                .extra(
                    "disposition",
                    jstr(if v.exempt {
                        "exempt (ADR-004)"
                    } else {
                        "evaluated"
                    }),
                )
                .extra("colour_found", json_list(colours))
                .extra(
                    "findings",
                    json_list(
                        v.hits
                            .iter()
                            .map(|h| format!("{}:{} {}", h.file, h.line, h.written))
                            .chain(v.refused.iter().map(|u| {
                                format!("{}:{} untokenisable: {}", u.file, u.line, u.detail)
                            })),
                    ),
                )
                .extra("test_files", json_list(v.test_files.iter().cloned()))
                .render()?,
        );
        let _ = writeln!(
            r.text,
            "{} literal {}: {} production file(s), {} test-only file(s), {} construction(s), {} refused{}",
            outcome(v.is_ok()),
            v.package,
            v.production_files.len(),
            v.test_files.len(),
            v.hits.len(),
            v.refused.len(),
            if v.exempt {
                " (fchem-admit: exempt, ADR-004)"
            } else {
                ""
            }
        );
    }
    r.literal = verdicts;
    Ok(())
}

fn load_docs(
    root: &Path,
    meta: Option<&WorkspaceMetadata>,
    packages: &[Package],
    opts: &Options,
    r: &mut Report,
) -> Vec<(rustdoc::Doc, String)> {
    if opts.rustdoc_dir.is_none()
        && let Some(ws_meta) = meta
    {
        let cache_dir = opts
            .cache_dir
            .clone()
            .unwrap_or_else(|| cache::CacheConfig::default_dir(&opts.target_dir));
        let cfg = cache::CacheConfig::new(cache_dir, opts.cache_max_mib, opts.no_cache);
        if let Ok((docs, stats)) = cache::resolve_docs_with(root, ws_meta, packages, &cfg, |p| {
            rustdoc::generate(root, &p.name, &p.manifest, &opts.target_dir)
        }) {
            r.cache_stats = Some(stats);
            return docs;
        }
    }
    let mut docs = Vec::new();
    for p in packages {
        let got = match &opts.rustdoc_dir {
            Some(dir) => rustdoc::read_pregenerated(dir, &p.name, &p.manifest).map(|(t, _)| t),
            None => rustdoc::generate(root, &p.name, &p.manifest, &opts.target_dir),
        }
        .and_then(|text| rustdoc::Doc::parse(&p.name, &text).map(|d| (d, digest(text.as_bytes()))));
        match got {
            Ok(d) => docs.push(d),
            Err(e) => r.findings.push(Finding {
                rule: Rule::Unavailable,
                package: p.name.clone(),
                detail: format!(
                    "{}: no rustdoc JSON, so the handle, no-promotion and one-verifier rules cannot run: {e}",
                    p.name
                ),
            }),
        }
    }
    docs
}

fn run_handle(
    u: &rustdoc::Universe,
    digests: &[String],
    packages: &[Package],
    r: &mut Report,
) -> Result<(), String> {
    for p in packages {
        let started = Instant::now();
        let mut line = RunLine::check(
            BEAD_HANDLE,
            format!("check-color/handle/{}", p.name),
            started,
        );
        let Some(di) = u.doc_of(&p.name) else {
            r.lines.push(
                line.input("rustdoc_json", digest(b""))
                    .outcome("FAIL")
                    .extra("disposition", jstr("refused: no rustdoc JSON"))
                    .render()?,
            );
            let _ = writeln!(r.text, "FAIL handle {}: no rustdoc JSON (refused)", p.name);
            continue;
        };
        line = line.input("rustdoc_json", digests[di].clone());
        let (findings, refusals) = match handle::check_package(u, di) {
            Ok(f) => (f, Vec::new()),
            Err(e) => (Vec::new(), e),
        };
        for f in &findings {
            r.findings.push(Finding {
                rule: match f.rule {
                    handle::HandleRule::BareAdmittedColor => Rule::Handle,
                    handle::HandleRule::RawColour => Rule::RawColour,
                },
                package: p.name.clone(),
                detail: f
                    .to_string()
                    .split_once("] ")
                    .map_or_else(|| f.to_string(), |(_, d)| d.to_owned()),
            });
        }
        for e in &refusals {
            r.findings.push(Finding {
                rule: Rule::Unavailable,
                package: p.name.clone(),
                detail: format!("{e} (the handle rule refuses a partial surface)"),
            });
        }
        let ok = findings.is_empty() && refusals.is_empty();
        r.lines.push(
            line.outcome(outcome(ok))
                .extra(
                    "disposition",
                    jstr(if p.name == handle::ADMIT_PACKAGE {
                        "AdmittedColor exempt (INV-CLM-02); raw-colour evaluated"
                    } else {
                        "evaluated"
                    }),
                )
                .extra(
                    "findings",
                    json_list(
                        findings
                            .iter()
                            .map(ToString::to_string)
                            .chain(refusals.iter().cloned()),
                    ),
                )
                .render()?,
        );
        let _ = writeln!(
            r.text,
            "{} handle {}: {} finding(s), {} refusal(s)",
            outcome(ok),
            p.name,
            findings.len(),
            refusals.len()
        );
    }
    Ok(())
}

fn run_promotion(
    u: &rustdoc::Universe,
    digests: &[String],
    numerical: &[String],
    config: &no_promotion::AuthorityConfig,
    inputs: &[(String, String)],
    r: &mut Report,
) -> Result<(), String> {
    let auth = no_promotion::AuthoritySet::new(config, u);
    if numerical.is_empty() {
        let mut line = RunLine::check(BEAD_PROMOTION, "no-promotion/scope", Instant::now());
        for (n, d) in inputs {
            line = line.input(n, d.clone());
        }
        r.lines.push(
            line.outcome("PENDING")
                .extra(
                    "disposition",
                    jstr(
                        "NotApplicable: no numerical-only package in the workspace (empty set, M0)",
                    ),
                )
                .extra("numerical_only", "[]".to_owned())
                .render()?,
        );
        let _ = writeln!(
            r.text,
            "PASS no-promotion: empty set (no numerical-only package present; M0)"
        );
        return Ok(());
    }
    for p in numerical {
        let started = Instant::now();
        let mut line = RunLine::check(BEAD_PROMOTION, format!("no-promotion/{p}"), started);
        for (n, d) in inputs {
            line = line.input(n, d.clone());
        }
        let Some(di) = u.doc_of(p) else {
            r.lines.push(
                line.outcome("FAIL")
                    .extra("disposition", jstr("refused: no rustdoc JSON"))
                    .render()?,
            );
            let _ = writeln!(r.text, "FAIL no-promotion {p}: no rustdoc JSON (refused)");
            continue;
        };
        line = line.input("rustdoc_json", digests[di].clone());
        let (findings, refusals) = match no_promotion::check_package(u, di, &auth) {
            Ok(f) => (f, Vec::new()),
            Err(e) => (Vec::new(), e),
        };
        for f in &findings {
            r.findings.push(Finding {
                rule: Rule::NoPromotion,
                package: p.clone(),
                detail: f
                    .to_string()
                    .split_once("] ")
                    .map_or_else(|| f.to_string(), |(_, d)| d.to_owned()),
            });
        }
        for e in &refusals {
            r.findings.push(Finding {
                rule: Rule::Unavailable,
                package: p.clone(),
                detail: format!("{e} (the no-promotion lint refuses an unreadable signature)"),
            });
        }
        let ok = findings.is_empty() && refusals.is_empty();
        r.lines.push(
            line.outcome(outcome(ok))
                .extra("disposition", jstr("evaluated"))
                .extra(
                    "findings",
                    json_list(
                        findings
                            .iter()
                            .map(ToString::to_string)
                            .chain(refusals.iter().cloned()),
                    ),
                )
                .render()?,
        );
        let _ = writeln!(
            r.text,
            "{} no-promotion {p}: {} finding(s), {} refusal(s)",
            outcome(ok),
            findings.len(),
            refusals.len()
        );
    }
    Ok(())
}

fn run_verifier(
    u: &rustdoc::Universe,
    digests: &[String],
    packages: &[Package],
    r: &mut Report,
) -> Result<(), String> {
    let started = Instant::now();
    let admit_present = packages.iter().any(|p| p.name == handle::ADMIT_PACKAGE);
    let (impls, mut findings) = verifier::check_impls(u, admit_present);
    let (handle_findings, handle_seen) = verifier::check_handle(u);
    findings.extend(handle_findings);
    let mut sources = Vec::new();
    for p in packages {
        let src = source::load_package(&p.name, &p.dir)?;
        findings.extend(verifier::check_from_receipt(&src));
        sources.push(src);
    }
    findings.sort();
    let doc_digest = |name: &str| {
        u.doc_of(name)
            .map_or_else(|| digest(b""), |di| digests[di].clone())
    };
    for (p, src) in packages.iter().zip(&sources) {
        let mut line = RunLine::check(
            verifier::BEAD,
            format!("check-color/inv-clm-02/{}", p.name),
            started,
        )
        .input("rustdoc_json", doc_digest(&p.name));
        for f in &src.files {
            let bytes = f.text.as_ref().map_or(&b""[..], |t| t.as_bytes());
            line = line.input(&f.rel, digest(bytes));
        }
        let mine: Vec<&verifier::VerifierFinding> =
            findings.iter().filter(|f| f.package == p.name).collect();
        r.lines.push(
            line.outcome(outcome(mine.is_empty()))
                .extra(
                    "disposition",
                    jstr(if p.name == handle::ADMIT_PACKAGE {
                        "the one verifier: impl, handle and from_receipt allowed here (INV-CLM-02)"
                    } else {
                        "evaluated"
                    }),
                )
                .extra(
                    "impls",
                    json_list(
                        impls
                            .iter()
                            .filter(|i| i.package == p.name)
                            .map(ToString::to_string),
                    ),
                )
                .extra("findings", json_list(mine.iter().map(ToString::to_string)))
                .render()?,
        );
    }
    let mut summary = RunLine::check(verifier::BEAD, "check-color/inv-clm-02", started);
    for p in packages {
        summary = summary.input(&format!("rustdoc_json/{}", p.name), doc_digest(&p.name));
    }
    r.lines.push(
        summary
            .outcome(outcome(findings.is_empty()))
            .extra("impls", json_list(impls.iter().map(ToString::to_string)))
            .extra("handle", json_list(handle_seen.iter().cloned()))
            .extra(
                "findings",
                json_list(findings.iter().map(ToString::to_string)),
            )
            .render()?,
    );
    let _ = writeln!(
        r.text,
        "{} one-verifier (INV-CLM-02): {} impl(s) of fs_evidence::AdmissionVerifier [{}]; {}; {} finding(s)",
        outcome(findings.is_empty()),
        impls.len(),
        impls
            .iter()
            .map(|i| format!("{}: {i}", i.package))
            .collect::<Vec<_>>()
            .join("; "),
        if handle_seen.is_empty() {
            "no ClaimAdmissionHandle struct in fchem-admit".to_owned()
        } else {
            handle_seen.join("; ")
        },
        findings.len()
    );
    for f in findings {
        r.findings.push(Finding {
            rule: match f.rule {
                verifier::VerifierRule::Impl => Rule::VerifierImpl,
                verifier::VerifierRule::FromReceipt => Rule::FromReceipt,
                verifier::VerifierRule::Handle => Rule::VerifierHandle,
            },
            package: f.package,
            detail: f.detail,
        });
    }
    Ok(())
}

/// Run the selected rules over `packages` of the workspace at `root`.
///
/// # Errors
/// An unreadable source tree, registry or configuration, or a log line the `check-log` reader refuses.
pub fn run(root: &Path, packages: &[Package], opts: &Options) -> Result<Report, String> {
    run_with_meta(root, None, packages, opts)
}

/// Run the selected rules over `packages` using `meta` for closure-keyed rustdoc caching and
/// Salsa early cutoff (BD-027.28).
///
/// # Errors
/// An unreadable source tree, registry or configuration, or a log line the `check-log` reader refuses.
pub fn run_with_meta(
    root: &Path,
    meta: Option<&WorkspaceMetadata>,
    packages: &[Package],
    opts: &Options,
) -> Result<Report, String> {
    let mut r = Report::default();
    if opts.literal {
        run_literal(packages, &mut r)?;
    }
    let mut numerical = Vec::new();
    let mut config = no_promotion::AuthorityConfig::default();
    let mut inputs = Vec::new();
    if opts.promotion {
        let sched_text = crate::read_text(&opts.schedule)?;
        let schedule = Schedule::parse(&sched_text)
            .map_err(|e| format!("{}: {e}", opts.schedule.display()))?;
        let auth_text = crate::read_text(&opts.authority)?;
        config = no_promotion::AuthorityConfig::parse(&auth_text)?;
        let present: Vec<String> = packages.iter().map(|p| p.name.clone()).collect();
        numerical = no_promotion::numerical_packages(&schedule, &config, &present);
        inputs = vec![
            (
                "registries/schedule.toml".to_owned(),
                digest(sched_text.as_bytes()),
            ),
            (
                no_promotion::CONFIG_PATH.to_owned(),
                digest(auth_text.as_bytes()),
            ),
        ];
    }
    let need_docs = opts.handle || opts.verifier || (opts.promotion && !numerical.is_empty());
    let (u, digests) = if need_docs {
        let loaded = load_docs(root, meta, packages, opts, &mut r);
        let digests: Vec<String> = loaded.iter().map(|(_, d)| d.clone()).collect();
        (
            rustdoc::Universe::new(loaded.into_iter().map(|(d, _)| d).collect()),
            digests,
        )
    } else {
        (rustdoc::Universe::default(), Vec::new())
    };
    if opts.handle {
        run_handle(&u, &digests, packages, &mut r)?;
    }
    if opts.promotion {
        run_promotion(&u, &digests, &numerical, &config, &inputs, &mut r)?;
    }
    if opts.verifier {
        run_verifier(&u, &digests, packages, &mut r)?;
    }
    r.numerical = numerical;
    r.findings.sort();
    r.findings.dedup();
    for f in &r.findings {
        let _ = writeln!(r.text, "  {f}");
    }
    let _ = writeln!(r.text, "{NOT_CHECKED}");
    Ok(r)
}

/// `cargo xtask check-color`.
///
/// # Errors
/// A usage error, unreadable inputs, or `cargo metadata` failing.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut root, mut meta_p, mut sched_p, mut auth_p) = (None, None, None, None);
    let (mut rustdoc_dir, mut target_dir, mut rules, mut log) = (None, None, None, None);
    let (mut cache_dir, mut cache_max_mib, mut no_cache) =
        (None, cache::DEFAULT_CACHE_MAX_MIB, false);
    let (mut json, mut i) = (false, 0);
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
            "--no-cache" => {
                no_cache = true;
                i += 1;
            }
            "--workspace-root" => root = crate::next_path(args, &mut i, "--workspace-root")?,
            "--metadata" => meta_p = crate::next_path(args, &mut i, "--metadata")?,
            "--schedule" => sched_p = crate::next_path(args, &mut i, "--schedule")?,
            "--authority" => auth_p = crate::next_path(args, &mut i, "--authority")?,
            "--rustdoc-dir" => rustdoc_dir = crate::next_path(args, &mut i, "--rustdoc-dir")?,
            "--target-dir" => target_dir = crate::next_path(args, &mut i, "--target-dir")?,
            "--cache-dir" => cache_dir = crate::next_path(args, &mut i, "--cache-dir")?,
            "--cache-max-mib" => {
                let raw = crate::next_arg(args, &mut i, "--cache-max-mib")?;
                cache_max_mib = raw
                    .parse()
                    .map_err(|_| format!("invalid --cache-max-mib `{raw}`"))?;
            }
            "--log" => log = crate::next_path(args, &mut i, "--log")?,
            "--rules" => rules = Some(crate::next_arg(args, &mut i, "--rules")?.to_owned()),
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-color`\n\n{CLI_USE}"
                ));
            }
        }
    }
    let meta = match &meta_p {
        Some(p) => {
            WorkspaceMetadata::parse_json(&crate::read_text(p)?).map_err(|e| e.to_string())?
        }
        None => {
            let dir = root.clone().unwrap_or_else(|| {
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
            });
            crate::check_oracles::load_no_deps_metadata(Some(&dir))?
        }
    };
    let root = root.unwrap_or_else(|| PathBuf::from(&meta.workspace_root));
    let mut opts = Options::all(&root);
    if let Some(list) = rules {
        opts.literal = false;
        opts.handle = false;
        opts.promotion = false;
        opts.verifier = false;
        for r in list.split(',') {
            match r.trim() {
                "literal" => opts.literal = true,
                "handle" => opts.handle = true,
                "no-promotion" => opts.promotion = true,
                "one-verifier" => opts.verifier = true,
                other => {
                    return Err(format!(
                        "unknown rule `{other}` (literal, handle, no-promotion, one-verifier)\n\n{CLI_USE}"
                    ));
                }
            }
        }
    }
    opts.rustdoc_dir = rustdoc_dir;
    opts.cache_dir = cache_dir;
    opts.cache_max_mib = cache_max_mib;
    opts.no_cache = no_cache;
    if let Some(t) = target_dir {
        opts.target_dir = t;
    }
    if let Some(s) = sched_p {
        opts.schedule = s;
    }
    if let Some(a) = auth_p {
        opts.authority = a;
    }
    let packages = workspace_packages(&meta);
    if packages.is_empty() {
        return Err(format!(
            "no fchem-* package in the workspace at `{}`",
            root.display()
        ));
    }
    let report = run_with_meta(&root, Some(&meta), &packages, &opts)?;
    if let Some(p) = log {
        if let Some(par) = p.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par).map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
        }
        let body: String = report.lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(&p, body).map_err(|e| format!("write `{}`: {e}", p.display()))?;
    }
    let ok = report.is_ok();
    let json_line = format!(
        "{{\"ok\":{ok},\"packages\":{},\"numerical_only\":{},\"findings\":{},\"lines\":[{}]}}",
        packages.len(),
        json_list(report.numerical.iter().cloned()),
        json_list(report.findings.iter().map(ToString::to_string)),
        report.lines.join(",")
    );
    Ok(crate::emit(ok, &report.text, &json_line, json, out, err))
}
