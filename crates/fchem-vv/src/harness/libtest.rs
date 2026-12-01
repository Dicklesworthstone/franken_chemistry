//! Reads a captured `cargo test` run (libtest's default "pretty" output, stdout and stderr together) into per-test
//! outcomes, so the harness can match registered arms to what actually ran (BD-058.04 step 2).
//!
//! Cargo prints each binary's header (`Running unittests src/lib.rs (…/<lib>-<hash>)`, `Running tests/<name>.rs (…)`,
//! `Doc-tests <lib>`) on stderr and libtest prints the binary's `running N tests` line and results on stdout. A capture
//! relayed by a remote runner can interleave the two streams out of order, but each stream keeps its own order. One
//! capture is one `cargo test` invocation, and cargo runs every `Running` binary before any doctest, each printing
//! exactly one `running N tests` line. So the k-th `Running` header is paired with the k-th `running` section, and the
//! sections after those belong to the `Doc-tests` headers. Under edition 2024 rustdoc prints one or two sections per
//! crate (merged doctests, then standalone ones such as `compile_fail`), so doctest sections are attributed by the
//! `<crate dir>/src/…` path that starts each doctest name, never by position.
//!
//! The capture is unpaired, and covers nothing, when there are fewer sections than `Running` headers, when the
//! leftover sections number fewer than one or more than two per `Doc-tests` header, or when the shapes disagree: a
//! section paired with a `Running` header holds a doctest-shaped name (`<dir>/src/<file>.rs - <item> (line N)`) or a
//! leftover section holds a name that is not one (a lost or extra header shifted the pairing). Then every arm reads as
//! not run (PENDING), never as passed or missing (fail-closed). Green does NOT prove attribution when a `Running`
//! binary died before printing its `running` line and the shift lands only on empty sections; libtest prints that
//! line first, so this needs a crash in a static initialiser, and cargo then fails the run.
//!
//! Cargo runs a package's lib unit-test binary before its integration-test binaries, and stderr keeps that order, so an
//! integration header belongs to the most recent lib header's crate; one seen before any lib header has no crate and
//! matches nothing. A section whose result lines fall short of its `running N tests` count is marked incomplete. When
//! one test is seen more than once (merged captures), `Failed` beats `Ignored` beats `Passed`.

use std::collections::BTreeMap;

use crate::gauntlet::{FixtureRef, TestTarget};

/// What libtest reported for one test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TestOutcome {
    /// `ok`.
    Passed,
    /// `ignored` (with or without a reason).
    Ignored,
    /// `FAILED`.
    Failed,
    /// The crate ran but the test was not among its results.
    Missing,
}

impl TestOutcome {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            TestOutcome::Passed => "ok",
            TestOutcome::Ignored => "ignored",
            TestOutcome::Failed => "FAILED",
            TestOutcome::Missing => "missing",
        }
    }
}

/// A test binary within a capture.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Binary {
    /// `unittests src/lib.rs` of a lib (`fchem_claim`).
    Lib(String),
    /// `tests/<name>.rs` of a lib.
    Integration {
        /// The owning lib, inferred from the preceding lib section.
        lib: String,
        /// The test file stem.
        name: String,
    },
    /// `Doc-tests <lib>`.
    Doc(String),
}

/// One section's bookkeeping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The binary.
    pub binary: Binary,
    /// `running N tests`, if seen.
    pub declared: Option<usize>,
    /// Result lines seen.
    pub results: usize,
}

impl Section {
    /// True when every declared test produced a result line.
    #[must_use]
    pub fn complete(&self) -> bool {
        self.declared == Some(self.results)
    }
}

/// A parsed capture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Capture {
    outcomes: BTreeMap<(Binary, String), TestOutcome>,
    sections: Vec<Section>,
    orphans: usize,
    unpaired: bool,
}

fn deps_lib(header_rest: &str) -> Option<String> {
    // `src/lib.rs (target/debug/deps/fchem_claim-0123abcd)` → `fchem_claim`
    let inside = header_rest.rsplit_once('(')?.1.strip_suffix(')')?;
    let file = inside.rsplit('/').next()?;
    let (lib, hash) = file.rsplit_once('-')?;
    (!lib.is_empty() && hash.bytes().all(|b| b.is_ascii_hexdigit())).then(|| lib.to_owned())
}

/// The lib name a doctest belongs to, from the `<crate dir>/src/<file>.rs - <item> (line N)` shape of its name
/// (`crates/fchem-claim/src/origin.rs - origin (line 10)` → `fchem_claim`); `None` when the name is not that shape.
fn doc_lib(name: &str) -> Option<String> {
    let (path, item) = name.split_once(".rs - ")?;
    // A crate-level doctest has an empty item: `crates/fchem-vv/src/lib.rs - (line 12)`.
    let line = item.rsplit_once("(line ")?.1;
    let number = line.split_once(')')?.0;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (dir, _) = path.split_once("/src/")?;
    let krate = dir.rsplit('/').next()?;
    (!krate.is_empty()).then(|| krate.replace('-', "_"))
}

fn result_line(line: &str) -> Option<(String, TestOutcome)> {
    let rest = line.strip_prefix("test ")?;
    let (name, result) = rest.rsplit_once(" ... ")?;
    let outcome = match result.trim_end() {
        "ok" => TestOutcome::Passed,
        "FAILED" => TestOutcome::Failed,
        r if r == "ignored" || r.starts_with("ignored, ") => TestOutcome::Ignored,
        _ => return None,
    };
    let name = name.strip_suffix(" - should panic").unwrap_or(name);
    Some((name.to_owned(), outcome))
}

impl Capture {
    /// Parse a capture. Lines that are not headers, `running N tests` or result lines are ignored.
    #[must_use]
    pub fn parse(text: &str) -> Capture {
        let mut headers: Vec<Option<Binary>> = Vec::new();
        let mut doc_libs: Vec<String> = Vec::new();
        let mut bodies: Vec<(usize, Vec<(String, TestOutcome)>)> = Vec::new();
        let mut current_lib: Option<String> = None;
        for raw in text.lines() {
            let line = raw.trim_end_matches('\r');
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("Running ") {
                let binary = if let Some(r) = rest.strip_prefix("unittests src/lib.rs") {
                    let lib = deps_lib(r);
                    current_lib.clone_from(&lib);
                    lib.map(Binary::Lib)
                } else if let Some(r) = rest.strip_prefix("tests/") {
                    r.split_once(".rs").and_then(|(stem, _)| {
                        current_lib.clone().map(|lib| Binary::Integration {
                            lib,
                            name: stem.to_owned(),
                        })
                    })
                } else {
                    None
                };
                headers.push(binary);
            } else if let Some(lib) = trimmed.strip_prefix("Doc-tests ") {
                doc_libs.push(lib.trim().to_owned());
            } else if let Some(n) = trimmed
                .strip_prefix("running ")
                .and_then(|r| r.strip_suffix(" tests").or_else(|| r.strip_suffix(" test")))
                .and_then(|n| n.parse().ok())
            {
                bodies.push((n, Vec::new()));
            } else if let Some(result) = result_line(trimmed)
                && let Some(body) = bodies.last_mut()
            {
                body.1.push(result);
            }
        }
        let doc_sections = bodies.len().saturating_sub(headers.len());
        let shapes_agree = bodies.iter().enumerate().all(|(k, (_, results))| {
            let want_doc = k >= headers.len();
            results
                .iter()
                .all(|(name, _)| doc_lib(name).is_some() == want_doc)
        });
        let mut cap = Capture {
            orphans: headers.iter().filter(|h| h.is_none()).count(),
            unpaired: bodies.len() < headers.len()
                || doc_sections < doc_libs.len()
                || doc_sections > 2 * doc_libs.len()
                || !shapes_agree,
            ..Capture::default()
        };
        if cap.unpaired {
            return cap;
        }
        let mut bodies = bodies;
        let doc_bodies = bodies.split_off(headers.len());
        for (header, body) in headers.into_iter().zip(bodies) {
            if let Some(binary) = header {
                cap.record(binary, body);
            }
        }
        for body in doc_bodies {
            match body.1.first().and_then(|(name, _)| doc_lib(name)) {
                Some(lib) if doc_libs.contains(&lib) => cap.record(Binary::Doc(lib), body),
                // An empty doctest section names no crate and carries no outcome.
                None if body.1.is_empty() => {}
                _ => cap.orphans += 1,
            }
        }
        cap
    }

    fn record(&mut self, binary: Binary, (declared, results): (usize, Vec<(String, TestOutcome)>)) {
        self.sections.push(Section {
            binary: binary.clone(),
            declared: Some(declared),
            results: results.len(),
        });
        for (name, outcome) in results {
            let key = (binary.clone(), name);
            let merged = self.outcomes.get(&key).map_or(outcome, |&o| o.max(outcome));
            self.outcomes.insert(key, merged);
        }
    }

    /// Merge another capture (a later run, or another crate's run) into this one. An unpaired part makes the whole
    /// capture unpaired.
    pub fn merge(&mut self, other: Capture) {
        self.unpaired |= other.unpaired;
        self.orphans += other.orphans;
        self.sections.extend(other.sections);
        for (key, outcome) in other.outcomes {
            let merged = self.outcomes.get(&key).map_or(outcome, |&o| o.max(outcome));
            self.outcomes.insert(key, merged);
        }
    }

    /// True when headers and `running` sections could not be paired one to one: the capture covers nothing.
    #[must_use]
    pub const fn is_unpaired(&self) -> bool {
        self.unpaired
    }

    /// The sections, in capture order.
    #[must_use]
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// `Running` headers that could not be attributed to a crate.
    #[must_use]
    pub const fn orphan_sections(&self) -> usize {
        self.orphans
    }

    /// True when the capture holds a lib unit-test section for `fixture`'s crate.
    #[must_use]
    pub fn covers_crate(&self, fixture: &FixtureRef) -> bool {
        if self.unpaired {
            return false;
        }
        let lib = fixture.lib_name();
        self.sections
            .iter()
            .any(|s| s.binary == Binary::Lib(lib.clone()))
    }

    /// The outcome of `fixture`: `None` when its crate is not in the capture (not run), `Missing` when the crate ran
    /// but the test is absent from its binary's results.
    #[must_use]
    pub fn outcome(&self, fixture: &FixtureRef) -> Option<TestOutcome> {
        if !self.covers_crate(fixture) {
            return None;
        }
        let lib = fixture.lib_name();
        let binary = match fixture.target()? {
            TestTarget::Lib => Binary::Lib(lib),
            TestTarget::Integration(name) => Binary::Integration {
                lib,
                name: name.to_owned(),
            },
        };
        Some(
            self.outcomes
                .get(&(binary, fixture.test.to_owned()))
                .copied()
                .unwrap_or(TestOutcome::Missing),
        )
    }

    /// Every recorded `(binary, test, outcome)`.
    pub fn outcomes(&self) -> impl Iterator<Item = (&Binary, &str, TestOutcome)> {
        self.outcomes.iter().map(|((b, n), o)| (b, n.as_str(), *o))
    }
}
