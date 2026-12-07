//! `xtask check-corpus-licenses`: the Stockroom licence firewall (BD-054; plan §33.6, §50.1 G-DATA-06, §51.1).
//!
//! The command reads the licence map, the source register, every pack under `data/chemdb` (and any fchem pack tracked
//! elsewhere), the quarantine store and the tracked-file listing, and runs ten registered check slots (§33.6):
//!
//! | Slot | Rule | Module | Status at M0 |
//! |---|---|---|---|
//! | (1) | every chemdb pack's tier matches `licence-map.toml` (INV-DATA-08, INV-DATA-09) | [`check01_tier`] | live |
//! | (2) | no T-QUARANTINE bytes in git, by path and content hash; NL-11 | [`check02_quarantine`] | live |
//! | (3) | no T-SHAREALIKE claim co-packed with T-OPEN | [`check03_sharealike`] | live |
//! | (4) | T-FACTS ≤ 32 claims per source document | [`check04_facts_cap`] | live |
//! | (5) | NL-02 and NL-03 | [`check05_ids_paths`] | live |
//! | (6) | citations non-blank; CC-BY attribution reaches derived artefacts | [`check06_attribution`] | live |
//! | (7) | oracle fixtures carry tool, version, input hash, convention vector | [`check07_oracle`] | live |
//! | (8) | every corpus marked `evidence` passed its lineage audit (INV-DATA-10) | [`check08_lineage`] | live |
//! | (9) | `RightsRecord` on every record and artefact, uses within grants | [`check09_10_hooks`] | hook (BD-550) |
//! | (10) | no restricted `evidence/` payload reachable from a published artefact | [`check09_10_hooks`] | hook (BD-550) |
//!
//! plus the KILL-DATA-05 detector ([`kill_data_05`]), the harness's own input refusals (unreadable map, register or
//! pack; a hard-reject source in the register) and the CI record arm ([`ci`]). Every failure is one typed
//! [`Finding`]; the command exits `1` on any finding of a live slot, `0` when none, `2` on a usage or I/O error. The
//! hooks (9) and (10) run, report `not live (BD-550)` and are never counted as passed.
//!
//! Kills (§51.1, BD-054.09): findings of checks (2)–(4) and check (6)'s unattributed-data findings are KILL-WEDGE-04;
//! the detector's are KILL-DATA-05. The log records the kill id and its §51.1 response in the line's payload; the
//! `refusal` field stays null because §29.6 names no refusal code for these checks.
//!
//! What green does NOT prove: that a licence string means what its map row says (curation, two-key attribution under
//! §47.3); that a `RightsRecord` grants any purpose (checks 9-10 are BD-550's); anything about packs `fchem-packs`
//! would write differently from the on-disk form read here (the reader mirrors BD-052's encoders, it does not link
//! them); KILL-DATA-05 content hashes of the listed artefacts (none is recorded at M0, so only names, SPDX headers and
//! vendored-licence records are live on the real tree); anything git cannot see (untracked files outside
//! `data/chemdb` and `quarantine/`).

pub mod check01_tier;
pub mod check02_quarantine;
pub mod check03_sharealike;
pub mod check04_facts_cap;
pub mod check05_ids_paths;
pub mod check06_attribution;
pub mod check07_oracle;
pub mod check08_lineage;
pub mod check09_10_hooks;
pub mod ci;
pub mod cli;
pub mod corpus;
pub mod kill_data_05;
pub mod licence;
pub mod report;

pub use cli::run_cli;
pub use corpus::Corpus;
pub use report::{Report, SlotResult, SlotStatus};

use check09_10_hooks::{LiveEvidenceHook, LiveRightsContext, LiveRightsHook, NotLiveHook, RightsHook};

/// `b3:<hex>` of a digest.
#[must_use]
pub fn b3s(digest: &[u8; 32]) -> String {
    format!("b3:{}", crate::journey::b3::hex(digest))
}

/// What a finding is about: a §33.6 slot, the harness, the KILL-DATA-05 detector or the CI record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CheckId {
    Harness,
    Tier,
    Quarantine,
    ShareAlike,
    FactsCap,
    IdsPaths,
    Attribution,
    Oracle,
    Lineage,
    Rights,
    Evidence,
    KillData05,
    CiRecord,
}

impl CheckId {
    /// The ten §33.6 slots, in order.
    pub const SLOTS: [Self; 10] = [
        Self::Tier,
        Self::Quarantine,
        Self::ShareAlike,
        Self::FactsCap,
        Self::IdsPaths,
        Self::Attribution,
        Self::Oracle,
        Self::Lineage,
        Self::Rights,
        Self::Evidence,
    ];

    /// Every check the harness reports, in report order.
    pub const ALL: [Self; 13] = [
        Self::Harness,
        Self::Tier,
        Self::Quarantine,
        Self::ShareAlike,
        Self::FactsCap,
        Self::IdsPaths,
        Self::Attribution,
        Self::Oracle,
        Self::Lineage,
        Self::Rights,
        Self::Evidence,
        Self::KillData05,
        Self::CiRecord,
    ];

    /// `1`–`10`, `kill-data-05`, `harness` or `ci-record`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Harness => "harness",
            Self::Tier => "1",
            Self::Quarantine => "2",
            Self::ShareAlike => "3",
            Self::FactsCap => "4",
            Self::IdsPaths => "5",
            Self::Attribution => "6",
            Self::Oracle => "7",
            Self::Lineage => "8",
            Self::Rights => "9",
            Self::Evidence => "10",
            Self::KillData05 => "kill-data-05",
            Self::CiRecord => "ci-record",
        }
    }

    /// The §56.0 `stage` of this check's log lines.
    #[must_use]
    pub fn stage(self) -> String {
        format!("check-corpus-licenses/{}", self.label())
    }

    /// The bead whose lines these are.
    #[must_use]
    pub const fn bead(self) -> &'static str {
        match self {
            Self::Harness => "BD-054.01",
            Self::Tier => "BD-054.02",
            Self::Quarantine => "BD-054.03",
            Self::ShareAlike | Self::FactsCap => "BD-054.04",
            Self::IdsPaths | Self::Attribution => "BD-054.05",
            Self::Oracle | Self::Lineage => "BD-054.06",
            Self::Rights | Self::Evidence => "BD-550.08",
            Self::KillData05 => "BD-054.08",
            Self::CiRecord => "BD-054.09",
        }
    }

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Harness => "inputs readable; no hard-reject source registered (§33.2)",
            Self::Tier => "tier matches licence-map.toml on the verbatim string (INV-DATA-08/-09)",
            Self::Quarantine => "no T-QUARANTINE bytes in git or packs, by path and hash; NL-11",
            Self::ShareAlike => "no T-SHAREALIKE co-packed with T-OPEN; own partition and seal",
            Self::FactsCap => "T-FACTS <= 32 claims per source document (per corpus)",
            Self::IdsPaths => "NL-02 fchem- pack ids; NL-03 nothing under frankensim/data/matdb/",
            Self::Attribution => "citations non-blank; CC-BY attribution reaches derived packs",
            Self::Oracle => "oracle fixtures carry tool, version, input hash, convention vector",
            Self::Lineage => "no corpus marked evidence without its lineage audit (INV-DATA-10)",
            Self::Rights => "RightsRecord on every record and artefact; uses within grants (§33.7)",
            Self::Evidence => "no restricted evidence/ payload reachable from a published artefact",
            Self::KillData05 => {
                "KILL-DATA-05: no listed GPL/ASL/proprietary artefact in the repo or CI"
            }
            Self::CiRecord => {
                "CI record: no GitHub Actions workflow; CI.md triggers (§47.6 rule 1)"
            }
        }
    }
}

/// A §51.1 kill a finding fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kill {
    Wedge04,
    Data05,
    Data90,
}

impl Kill {
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Wedge04 => "KILL-WEDGE-04",
            Self::Data05 => "KILL-DATA-05",
            Self::Data90 => "KILL-DATA-90",
        }
    }

    /// The §51.1 response text.
    #[must_use]
    pub const fn response(self) -> &'static str {
        match self {
            Self::Wedge04 => {
                "Hard CI failure; quarantine or revert the pack; audit downstream closures"
            }
            Self::Data05 => "Stop-ship; purge and regenerate cleanly",
            Self::Data90 => {
                "Sev-0: stop, revoke and purge the artefact, rotate the seal, notify the owner; the affected source's grants freeze to deny-all until counsel re-signs"
            }
        }
    }
}

/// One typed failure: the check, a rule id within it, the pack or path, and the expected and observed values.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub check: CheckId,
    pub rule: String,
    pub subject: String,
    pub expected: String,
    pub observed: String,
    /// BLAKE3 of what the case read (a pack's `COMPOSITE`, a file, a licence string), for the log's `inputs`.
    pub input: Option<[u8; 32]>,
}

impl Finding {
    #[must_use]
    pub fn new(
        check: CheckId,
        rule: &str,
        subject: impl Into<String>,
        expected: impl Into<String>,
        observed: impl Into<String>,
    ) -> Self {
        Self {
            check,
            rule: rule.to_owned(),
            subject: subject.into(),
            expected: expected.into(),
            observed: observed.into(),
            input: None,
        }
    }

    #[must_use]
    pub fn with_input(mut self, digest: [u8; 32]) -> Self {
        self.input = Some(digest);
        self
    }

    /// `check-corpus-licenses/<check>/<rule>`.
    #[must_use]
    pub fn code(&self) -> String {
        format!("{}/{}", self.check.stage(), self.rule)
    }

    /// The kill this finding fires (BD-054.09's four-row table).
    #[must_use]
    pub fn kill(&self) -> Option<Kill> {
        ci::kill_for(self.check, &self.rule)
    }
}

/// One live check's result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckRun {
    /// Cases examined (packs, rows, paths).
    pub cases: usize,
    pub findings: Vec<Finding>,
    /// Arms that could not run, stated (never a pass).
    pub notes: Vec<String>,
}

/// Detector configuration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub deny: kill_data_05::DenyList,
}

impl Config {
    /// The committed deny list.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            deny: kill_data_05::DenyList::standard(),
        }
    }
}

/// Run every slot over `corpus`. `hooks` fill slots (9) and (10), one hook each; a slot without a hook is not live,
/// and a hook for any other slot or a second hook for one slot is a harness `hook-slot` finding.
pub fn evaluate(corpus: &Corpus, config: &Config, hooks: &mut [&mut dyn RightsHook]) -> Report {
    let mut runs: Vec<(CheckId, SlotStatus, CheckRun)> = Vec::new();
    let live = |check, run| (check, SlotStatus::Live, run);
    let mut harness = check01_tier::harness(corpus);
    // A hook for a slot other than (9)/(10), or a second hook for one slot, is never run: a harness finding (lead
    // ruling J7), not a silent skip. The first hook per slot still fills it.
    let mut filled = Vec::new();
    for h in hooks.iter() {
        let slot = h.slot();
        let observed = if !matches!(slot, CheckId::Rights | CheckId::Evidence) {
            "a hook registered for another slot"
        } else if filled.contains(&slot) {
            "a second hook registered for this slot"
        } else {
            filled.push(slot);
            continue;
        };
        harness.findings.push(Finding::new(
            CheckId::Harness,
            "hook-slot",
            slot.label(),
            "hooks fill slots (9) and (10) only, one hook each",
            observed,
        ));
    }
    runs.push(live(CheckId::Harness, harness));
    runs.push(live(CheckId::Tier, check01_tier::check(corpus)));
    runs.push(live(CheckId::Quarantine, check02_quarantine::check(corpus)));
    runs.push(live(CheckId::ShareAlike, check03_sharealike::check(corpus)));
    runs.push(live(CheckId::FactsCap, check04_facts_cap::check(corpus)));
    runs.push(live(CheckId::IdsPaths, check05_ids_paths::check(corpus)));
    runs.push(live(
        CheckId::Attribution,
        check06_attribution::check(corpus),
    ));
    runs.push(live(CheckId::Oracle, check07_oracle::check(corpus)));
    runs.push(live(CheckId::Lineage, check08_lineage::check(corpus)));
    for slot in [CheckId::Rights, CheckId::Evidence] {
        let hook = hooks.iter_mut().find(|h| h.slot() == slot);
        let (status, run) = match hook {
            Some(h) => check09_10_hooks::run_hook(&mut **h, corpus),
            None => (
                SlotStatus::NotLive { owner: "BD-550" },
                CheckRun {
                    notes: vec![format!("slot ({}) has no hook registered", slot.label())],
                    ..CheckRun::default()
                },
            ),
        };
        runs.push((slot, status, run));
    }
    runs.push(live(
        CheckId::KillData05,
        kill_data_05::check(corpus, &config.deny),
    ));
    // With no CI record (BD-003) and no workflow file, CI wiring is not wired: stated, never passed.
    let ci_run = ci::record_check(corpus);
    let ci_status = if corpus.ci_record.is_none() && ci_run.findings.is_empty() {
        SlotStatus::NotLive { owner: "BD-003" }
    } else {
        SlotStatus::Live
    };
    runs.push((CheckId::CiRecord, ci_status, ci_run));
    Report::assemble(corpus, runs)
}

/// A run with `config` and the M0 not-live hooks for (9) and (10).
#[must_use]
pub fn evaluate_with(corpus: &Corpus, config: &Config) -> Report {
    let (mut h9, mut h10) = (
        NotLiveHook::new(CheckId::Rights),
        NotLiveHook::new(CheckId::Evidence),
    );
    evaluate(corpus, config, &mut [&mut h9, &mut h10])
}

/// The M0 run: the committed deny list and the not-live hooks for (9) and (10).
#[must_use]
pub fn evaluate_m0(corpus: &Corpus) -> Report {
    evaluate_with(corpus, &Config::standard())
}

/// Live BD-550 run: checks (1)–(8) plus live hooks (9) (`RightsRecord` coverage & purpose grants)
/// and (10) (`evidence/` payload non-reachability), mapping breaches of (9)–(10) to `KILL-DATA-90`.
#[must_use]
pub fn evaluate_live(corpus: &Corpus, config: &Config, rights: &LiveRightsContext) -> Report {
    let mut h9 = LiveRightsHook::new(rights);
    let mut h10 = LiveEvidenceHook::new(rights);
    evaluate(corpus, config, &mut [&mut h9, &mut h10])
}
