//! The harness's input refusals and check (1): every chemdb pack's tier matches `licence-map.toml` on the verbatim
//! upstream string, never on an upstream `permitted` record (BD-054.01, BD-054.02; plan §33.1–§33.3, §33.6).
//!
//! **Why `permitted` grants nothing (§33.1, FACT).** All 873 `seed-v1` manifests say `redistribution permitted`,
//! including 461 facts-only and 2 CC BY-NC-ND 4.0 packs, so no upstream `permitted` string maps to T-OPEN: the tier
//! comes only from the map (INV-DATA-08), and an unmapped or unsigned string is T-QUARANTINE (INV-DATA-09). This
//! module never reads `PackManifest::terms`.
//!
//! Beyond the map comparison, check (1) applies the §33.2 guards that hold whatever a map row says: NC or ND terms
//! only under T-QUARANTINE; NIST SRD (licence) or SRD/SRM terms (citation, §33.3 row 3) never T-OPEN or
//! T-SHAREALIKE (DR-X2-12); a ThermoML-derived pack fails (OPEN-DATA-01 default: no `RightsRecord` grants `Obtain`,
//! `Retain` and `Compute` at M0, BD-550); NeurIPS OPC 2025 or QM9 material is T-QUARANTINE (OPEN-DATA-02 default); a
//! PolyMetriX pack must carry the pinned record's md5 (OPEN-DATA-05 default); a hard-reject source is never tiered; a
//! T-OPEN pack under a map row that requires US jurisdiction recorded per pack fails, because `rights_ext` (BD-052)
//! records no jurisdiction (fail-closed until it does). The expected tier is the map's, except §33.3's per-pack
//! downgrades of an applied T-OPEN or share-alike row to T-FACTS (a jurisdiction row; an SRD/SRM citation under any
//! licence string, lead ruling R1), the same rule as `fchem-packs` NL-04. An applied map row proposing T-OPEN for a
//! string with NC, ND, SRD or share-alike terms, or naming a hard reject, is itself a finding.

use super::corpus::{Corpus, Input};
use super::licence::{
    POLYMETRIX_MD5, Resolution, Tier, hard_reject, names_open_data_02, names_srd_or_srm,
    names_thermoml, restricted, share_alike, words,
};
use super::{CheckId, CheckRun, Finding};

/// The verbatim licence string of §33.3 row 3, one instance of the SRD/SRM rule (which binds every licence string,
/// lead ruling R1); kept for callers that name the row.
pub const NIST_PUBLIC_INFORMATION: &str = "NIST-Public-Information-Attribution-Requested";

/// The harness's own refusals: the map, the register and every pack must be readable, and no `[[source]]` row may
/// name a hard-reject source (§33.2: never registered for use).
#[must_use]
pub fn harness(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    let h = CheckId::Harness;
    match &corpus.licence_map {
        Input::Missing => run.findings.push(Finding::new(
            h,
            "licence-map-missing",
            super::corpus::LICENCE_MAP,
            "the committed licence map",
            "absent",
        )),
        Input::Invalid(e) => {
            run.findings.push(Finding::new(
                h,
                "licence-map-invalid",
                super::corpus::LICENCE_MAP,
                "fchem.licence-map.v1",
                e.clone(),
            ));
        }
        Input::Ok { .. } => {}
    }
    match &corpus.register {
        Input::Missing => run.findings.push(Finding::new(
            h,
            "source-register-missing",
            super::corpus::SOURCE_REGISTER,
            "the committed source register",
            "absent",
        )),
        Input::Invalid(e) => run.findings.push(Finding::new(
            h,
            "source-register-invalid",
            super::corpus::SOURCE_REGISTER,
            "fchem.source-register.v1",
            e.clone(),
        )),
        Input::Ok { value, digest } => {
            for s in &value.sources {
                run.cases += 1;
                if let Some(reject) = s.text.iter().find_map(|t| hard_reject(t)) {
                    run.findings.push(
                        Finding::new(
                            h,
                            "register-hard-reject",
                            format!("[[source]] {}", s.id),
                            "no hard-reject source registered for use (§33.2; PoLyInfo, MatWeb, CAMPUS, UL Prospector)",
                            format!("names {reject}"),
                        )
                        .with_input(*digest),
                    );
                }
            }
        }
    }
    for p in &corpus.packs {
        run.cases += 1;
        for e in &p.errors {
            run.findings.push(
                Finding::new(
                    h,
                    "pack-unreadable",
                    p.dir.clone(),
                    "a pack in fchem-packs' on-disk form",
                    e.clone(),
                )
                .with_input(p.composite_digest),
            );
        }
    }
    for (path, problem) in &corpus.layout {
        run.findings.push(Finding::new(
            h,
            "layout",
            path.clone(),
            "only fchem pack directories and SEAL",
            problem.clone(),
        ));
    }
    for (path, problem) in &corpus.quarantine.errors {
        run.findings.push(Finding::new(
            h,
            "quarantine-receipt-invalid",
            path.clone(),
            "fchem.quarantine-receipt.v1",
            problem.clone(),
        ));
    }
    for m in &corpus.data_manifests {
        if let Err(e) = &m.table {
            run.findings.push(
                Finding::new(
                    h,
                    "data-manifest-invalid",
                    m.path.clone(),
                    "TOML inside the reader's subset",
                    e.clone(),
                )
                .with_input(m.digest),
            );
        }
    }
    run
}

/// Map-row guards: an applied T-OPEN row must not carry NC, ND, SRD or share-alike terms or name a hard reject.
fn map_rows(corpus: &Corpus, run: &mut CheckRun) {
    let Input::Ok { value: map, digest } = &corpus.licence_map else {
        return;
    };
    for row in map.rows() {
        run.cases += 1;
        let (tier, resolution, _) = map.resolve(&row.licence);
        if resolution != Resolution::Applied || tier != Tier::Open {
            continue;
        }
        let mut why = restricted(&row.licence)
            .iter()
            .map(|r| r.name().to_owned())
            .collect::<Vec<_>>();
        if share_alike(&row.licence) {
            why.push("share-alike".to_owned());
        }
        if let Some(r) = hard_reject(&row.licence) {
            why.push(format!("hard reject {r}"));
        }
        if !why.is_empty() {
            run.findings.push(
                Finding::new(
                    CheckId::Tier,
                    "map-row-not-allow-listed",
                    format!("licence-map row {:?}", row.licence),
                    "T-OPEN only for CC-BY-4.0, CC0-1.0, MIT, BSD-3-Clause or NIST §105 works (§33.2)",
                    format!("T-OPEN applied to a string with {}", why.join(", ")),
                )
                .with_input(*digest),
            );
        }
    }
}

/// Check (1) over every chemdb pack.
#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    map_rows(corpus, &mut run);
    let map = corpus.licence_map.value();
    for p in corpus.packs.iter().filter(|p| p.partition.is_some()) {
        run.cases += 1;
        let subject = p.id().to_owned();
        let mut push = |rule: &str, expected: String, observed: String| {
            run.findings.push(
                Finding::new(CheckId::Tier, rule, subject.clone(), expected, observed)
                    .with_input(p.composite_digest),
            );
        };
        let Some(declared) = p.tier else {
            push(
                "no-tier",
                "a rights_ext tier (§33.2 LicenseTier on every pack)".into(),
                "none".into(),
            );
            continue;
        };
        let licence = p.licence().unwrap_or("");
        if licence.trim().is_empty() {
            push(
                "unlicensed",
                "a non-blank verbatim upstream licence".into(),
                "empty or missing licence".into(),
            );
        }
        if let Some(r) = p.rights_licence.as_deref()
            && p.manifest.is_some()
            && r != licence
        {
            push(
                "rights-licence-differs",
                format!("rights_ext licence equal to the manifest's {licence:?}"),
                format!("{r:?}"),
            );
        }
        let citation = p.citation();
        let (mapped, resolution, row) = match map {
            Some(m) => {
                let (t, r, row) = m.resolve(licence);
                (t, r.as_str(), row.filter(|_| r == Resolution::Applied))
            }
            None => (Tier::Quarantine, "no readable licence map", None),
        };
        let row_needs_jurisdiction =
            row.is_some_and(|r| words(&r.conditions).iter().any(|w| w == "jurisdiction"));
        // §33.3 downgrades (lead rulings J2 and R1; the same rule as `fchem-packs` NL-04 `downgrade`), plan text
        // verbatim:
        //   "`Work-of-the-US-Government-Public-Use-Permitted` (110); `NASA-NTRS-GOV_PUBLIC_USE_PERMITTED` (27) |
        //    T-OPEN with jurisdiction recorded; else T-FACTS"
        //   "NIST SRD, incl. TRC ThermoML | Never T-OPEN (DR-X2-12). T-FACTS or T-QUARANTINE until OPEN-DATA-01
        //    resolves", which binds whatever the licence string; the row
        //   "`NIST-Public-Information-Attribution-Requested` (55) | T-OPEN, except SRD/SRM-term packs → T-FACTS"
        //   is one instance of it, not its scope.
        // The expected tier is T-FACTS iff the map resolves an applied T-OPEN or share-alike row and either the row's
        // conditions name jurisdiction (rights_ext records none, so T-OPEN is unreachable there) or the citation names
        // SRD/SRM terms, under any licence string (when both hold, the jurisdiction reason is reported); otherwise it
        // is the map's tier. A declared T-OPEN in the downgrade cases therefore disagrees with the map, besides
        // `jurisdiction-unrecorded` or `nist-srd-never-open`.
        let downgrade = if !matches!(mapped, Tier::Open | Tier::ShareAlike) || row.is_none() {
            None
        } else if row_needs_jurisdiction {
            Some(
                "§33.3: T-OPEN with jurisdiction recorded, else T-FACTS; rights_ext records no jurisdiction",
            )
        } else if names_srd_or_srm(citation) {
            Some("§33.3: NIST SRD/SRM terms are never T-OPEN (DR-X2-12) → T-FACTS")
        } else {
            None
        };
        let expected = if downgrade.is_some() {
            Tier::Facts
        } else {
            mapped
        };
        if expected != declared {
            push(
                "tier-disagrees-with-map",
                format!(
                    "{} (licence map, {resolution}, keyed on {licence:?}{})",
                    expected.code(),
                    downgrade.map_or(String::new(), |why| format!(
                        ", downgraded from {}: {why}",
                        mapped.code()
                    ))
                ),
                format!("{} (declared in rights_ext)", declared.code()),
            );
        }
        for term in restricted(licence) {
            if !term.admits(declared) {
                push(
                    "restricted-terms",
                    format!(
                        "{} terms admitted only by T-QUARANTINE (NIST SRD also T-FACTS; §33.2)",
                        term.name()
                    ),
                    format!("{} with licence {licence:?}", declared.code()),
                );
            }
        }
        if matches!(declared, Tier::Open | Tier::ShareAlike) && names_srd_or_srm(citation) {
            push(
                "nist-srd-never-open",
                "NIST SRD or SRM-term packs resolve to T-FACTS or T-QUARANTINE (§33.3 row 3; DR-X2-12)".into(),
                format!("{} for a citation naming SRD/SRM terms", declared.code()),
            );
        }
        let provenance = format!("{citation}\n{licence}\n{}", p.provenance_text);
        if names_thermoml(&provenance) {
            push(
                "open-data-01",
                "no ThermoML-derived pack until a RightsRecord grants Obtain, Retain and Compute (OPEN-DATA-01; BD-550)".into(),
                format!("{} pack derived from TRC ThermoML", declared.code()),
            );
        }
        if names_open_data_02(&provenance) && declared != Tier::Quarantine {
            push(
                "open-data-02",
                "NeurIPS OPC 2025 and QM9 mirrors are T-QUARANTINE (OPEN-DATA-02 default)".into(),
                declared.code().into(),
            );
        }
        if let Some(reject) = hard_reject(&provenance) {
            push(
                "hard-reject",
                "no tier admits a hard-reject source (§33.2)".into(),
                format!("names {reject}"),
            );
        }
        if words(&provenance).iter().any(|w| w == "polymetrix")
            && !provenance.contains(POLYMETRIX_MD5)
        {
            push(
                "open-data-05-pin",
                format!(
                    "PolyMetriX record 15210035 pinned by md5 {POLYMETRIX_MD5} (OPEN-DATA-05 default)"
                ),
                "a PolyMetriX pack without the pinned md5".into(),
            );
        }
        if declared == Tier::Open && row_needs_jurisdiction {
            push(
                "jurisdiction-unrecorded",
                "T-OPEN under this row needs US jurisdiction recorded per pack (17 U.S.C. §105), else T-FACTS".into(),
                "rights_ext records no jurisdiction (BD-052 has no field for it)".into(),
            );
        }
    }
    run.findings.sort();
    run.findings.dedup();
    run
}
