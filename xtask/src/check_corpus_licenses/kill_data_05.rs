//! The KILL-DATA-05 detector: listed GPL, ASL and proprietary code, weights and packs fail (BD-054.08; plan §33.4,
//! §50.1 G-DATA-06, §51.1 KILL-DATA-05).
//!
//! KILL-DATA-05 lists any GPL translation, `gaff2.dat`, SGTE, PoLyInfo, COMPASS, ORCA or MACE-OFF23 (ASL) weight in
//! the repo or CI; response: stop-ship, purge and regenerate cleanly. How such artefacts are detected is not specified
//! [U]; the fail-closed default implemented here fails:
//! - **name**: a tracked path (or a pack file) whose lower-cased alphanumeric words contain a listed artefact's word
//!   sequence (`gaff2`, `sgte`, `polyinfo`, `compass`, `orca`, `mace off23`/`maceoff23`);
//! - **hash**: a tracked or pack file whose BLAKE3 is on the deny list ([`DenyList::digests`]: names and digests only,
//!   never artefact bytes). No digest of a listed artefact is recorded at M0 (obtaining one means handling the
//!   artefact; an OPEN item), so this arm is live but empty on the real tree; tests inject synthetic digests;
//! - **pack provenance**: a pack whose citation, licence or provenance names a listed source (a PoLyInfo pack);
//! - **SPDX header**: a tracked file declaring a GPL, LGPL, AGPL or GFDL SPDX licence identifier (§33.4: GPL code
//!   behind a strict wall, GFDL OpenSMILES spec text never copied; G-DATA-06: zero GPL/LGPL code). A GPL
//!   translation without such a header is not detectable by name or hash: the vendored-licence arm and review carry
//!   it;
//! - **vendored source**: every directory under a `vendor/` or `third_party/` component, and the marker directory
//!   itself when a file sits directly inside it, needs a tracked `LICENCE-RECORD.toml` whose `spdx` is on the §33.2
//!   allow-list (`CC-BY-4.0`, `CC0-1.0`, `MIT`, `BSD-3-Clause`;
//!   [U] default until BD-026's `registries/licences.toml` exists);
//! - **CI**: a line of `docs/delivery/CI.md` that fetches (names a URL) a listed artefact. CI.md is absent at M0
//!   (BD-003), stated as a note, never as a pass.
//!
//! Every finding fires KILL-DATA-05.

use std::collections::BTreeMap;

use super::corpus::{Corpus, VENDOR_RECORD};
use super::licence::{has_seq, words};
use super::{CheckId, CheckRun, Finding};
use crate::journey::b3;
use crate::registry_toml::{TomlValue, parse_toml};

/// A listed artefact and the word sequences that name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub artefact: &'static str,
    pub names: &'static [&'static [&'static str]],
}

/// The KILL-DATA-05 list (§51.1), by name.
pub const LISTED: [Listed; 6] = [
    Listed {
        artefact: "gaff2.dat (GAFF2 parameters, GPL-2.0+)",
        names: &[&["gaff2"]],
    },
    Listed {
        artefact: "SGTE unary database (proprietary)",
        names: &[&["sgte"]],
    },
    Listed {
        artefact: "PoLyInfo (terms forbid redistribution)",
        names: &[&["polyinfo"]],
    },
    Listed {
        artefact: "COMPASS force field (proprietary)",
        names: &[&["compass"]],
    },
    Listed {
        artefact: "ORCA (proprietary, academic licence)",
        names: &[&["orca"]],
    },
    Listed {
        artefact: "MACE-OFF23 weights (ASL)",
        names: &[&["mace", "off23"], &["maceoff23"], &["mace", "off", "23"]],
    },
];

/// The §33.2 T-OPEN SPDX allow-list, used for vendored-source licence records.
pub const VENDOR_ALLOW: [&str; 4] = ["CC-BY-4.0", "CC0-1.0", "MIT", "BSD-3-Clause"];

/// Names and content digests of listed artefacts. Holds no artefact bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DenyList {
    /// BLAKE3 → the listed artefact it identifies.
    pub digests: BTreeMap<[u8; 32], String>,
}

impl DenyList {
    /// The committed list: no content digest is recorded at M0 (OPEN; see the module docs).
    #[must_use]
    pub fn standard() -> Self {
        Self::default()
    }

    /// Add a digest (tests; a later bead's recorded digests).
    #[must_use]
    pub fn with_digest(mut self, digest: [u8; 32], artefact: &str) -> Self {
        self.digests.insert(digest, artefact.to_owned());
        self
    }
}

/// The listed artefact a path or text names.
#[must_use]
pub fn names_listed(text: &str) -> Option<&'static str> {
    let ws = words(text);
    LISTED
        .iter()
        .find(|l| l.names.iter().any(|seq| has_seq(&ws, seq)))
        .map(|l| l.artefact)
}

fn vendored_record_ok(text: Option<&str>) -> Result<String, String> {
    let text = text.ok_or_else(|| format!("no tracked {VENDOR_RECORD}"))?;
    let doc = parse_toml(text).map_err(|e| format!("{VENDOR_RECORD}: {e}"))?;
    let spdx = doc
        .get("spdx")
        .and_then(TomlValue::as_str)
        .ok_or_else(|| format!("{VENDOR_RECORD} has no `spdx`"))?;
    if VENDOR_ALLOW.contains(&spdx) {
        Ok(spdx.to_owned())
    } else {
        Err(format!(
            "`{spdx}` is not on the allow-list {VENDOR_ALLOW:?}"
        ))
    }
}

#[must_use]
pub fn check(corpus: &Corpus, deny: &DenyList) -> CheckRun {
    let mut run = CheckRun::default();
    let k = CheckId::KillData05;
    let finding = |rule: &str, subject: String, observed: String| {
        Finding::new(
            k,
            rule,
            subject,
            "no KILL-DATA-05 artefact in the repo or CI (§51.1)",
            observed,
        )
    };
    match &corpus.tracked {
        None => run.findings.push(finding(
            "git-unavailable",
            "<tracked files>".to_owned(),
            "no tracked-file listing: the name, hash, SPDX and vendored arms cannot run (fail closed)".to_owned(),
        )),
        Some(tracked) => {
            for t in tracked {
                run.cases += 1;
                if let Some(a) = names_listed(&t.path) {
                    run.findings.push(
                        finding("listed-name", t.path.clone(), format!("path names {a}"))
                            .with_input(b3::hash(t.path.as_bytes())),
                    );
                }
                for d in &t.digests {
                    if let Some(a) = deny.digests.get(d) {
                        run.findings.push(
                            finding("listed-hash", t.path.clone(), format!("b3:{} is {a}", b3::hex(d))).with_input(*d),
                        );
                    }
                }
                for id in &t.spdx {
                    run.findings.push(finding(
                        "restricted-spdx",
                        t.path.clone(),
                        format!("declares SPDX `{id}` (GPL/LGPL/AGPL code or GFDL text; §33.4)"),
                    ));
                }
            }
            if !deny.digests.is_empty() && !corpus.hashed {
                run.findings.push(finding(
                    "tracked-not-hashed",
                    "<tracked files>".to_owned(),
                    "deny digests exist but tracked contents were not hashed".to_owned(),
                ));
            }
        }
    }
    for p in &corpus.packs {
        for f in &p.files {
            if let Some(a) = deny.digests.get(&f.digest) {
                run.findings.push(
                    finding(
                        "listed-hash",
                        format!("{}/{}", p.dir, f.name),
                        format!("b3:{} is {a}", b3::hex(&f.digest)),
                    )
                    .with_input(f.digest),
                );
            }
        }
        let text = format!(
            "{}\n{}\n{}\n{}",
            p.dir,
            p.citation(),
            p.licence().unwrap_or(""),
            p.provenance_text
        );
        if let Some(a) = names_listed(&text) {
            run.findings.push(
                finding(
                    "listed-source-pack",
                    p.id().to_owned(),
                    format!("pack sourced from {a}"),
                )
                .with_input(p.composite_digest),
            );
        }
    }
    for (dir, record) in &corpus.vendored {
        run.cases += 1;
        if let Err(why) = vendored_record_ok(record.as_deref()) {
            run.findings.push(finding(
                "vendored-unlicensed",
                dir.clone(),
                format!("vendored source without a recorded allow-listed licence: {why}"),
            ));
        }
    }
    match &corpus.ci_record {
        None => run.notes.push(
            "KILL-DATA-05 CI arm: docs/delivery/CI.md is absent (BD-003), so no CI-fetched artefact is named; not a pass"
                .to_owned(),
        ),
        Some(text) => {
            for (n, line) in text.lines().enumerate() {
                if (line.contains("http://") || line.contains("https://"))
                    && let Some(a) = names_listed(line)
                {
                    run.findings.push(finding(
                        "ci-fetches-listed",
                        format!("docs/delivery/CI.md:{}", n + 1),
                        format!("CI fetches {a}"),
                    ));
                }
            }
        }
    }
    run.findings.sort();
    run.findings.dedup();
    run
}
