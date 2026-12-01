//! BD-052.01: the four tiers and their §33.2 placement, co-pack refusal, hard rejects, and the T-FACTS cap.
//!
//! Green does NOT prove: that the 32-claim cap is legally sufficient (OPEN-DATA-07), that a tier authorises any
//! purpose (none does; BD-550 re-bases tiers on RightsRecords), or that the hard-reject matcher catches a source
//! disguised under another name.

mod support;

use fchem_packs::Rule;
use fchem_packs::licence::{
    FACTS_CAP, FactsCap, HardReject, LicenseTier, Placement, check_co_pack, check_source,
    parse_tier, placement,
};
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit, master_seed};

#[test]
fn each_tier_places_per_33_2() {
    let started = Instant::now();
    let expected = [
        (
            LicenseTier::OpenRedistributable,
            "T-OPEN",
            Placement::Chemdb,
            "data/chemdb",
        ),
        (
            LicenseTier::ShareAlikeIsolated,
            "T-SHAREALIKE",
            Placement::ChemdbShareAlike,
            "data/chemdb/sharealike",
        ),
        (
            LicenseTier::AttributedFactsBounded,
            "T-FACTS",
            Placement::Chemdb,
            "data/chemdb",
        ),
        (
            LicenseTier::QuarantinedNoRedistribute,
            "T-QUARANTINE",
            Placement::Quarantine,
            "quarantine",
        ),
    ];
    let mut lines = Vec::new();
    for (tier, code, place, dir) in expected {
        assert_eq!(tier.to_string(), code);
        assert_eq!(parse_tier(code), Some(tier));
        assert_eq!(placement(tier), place, "{code}");
        assert_eq!(place.relative_dir(), dir, "{code}");
        lines.push(
            Line::check("BD-052.01", format!("tier/placement/{code}"), started)
                .input("tier", b3(code.as_bytes()))
                .extra("destination", support::json_str(dir))
                .render(),
        );
    }
    // Display codes parse exactly: no case or whitespace folding.
    for near in ["t-open", "T-OPEN ", " T-FACTS", "T_QUARANTINE", "T-Open"] {
        assert_eq!(parse_tier(near), None, "{near:?}");
    }
    emit("bd052_01_placement.jsonl", &lines);
}

#[test]
fn sharealike_co_packed_with_open_is_refused() {
    let started = Instant::now();
    let refusal = check_co_pack([
        LicenseTier::OpenRedistributable,
        LicenseTier::ShareAlikeIsolated,
    ])
    .expect_err("T-SHAREALIKE beside T-OPEN must refuse");
    assert_eq!(refusal.rule, Rule::CoPack);
    assert_eq!(
        refusal.code(),
        None,
        "the §29.6 catalogue has no co-pack code"
    );
    // Honest controls: share-alike alone, open with facts.
    check_co_pack([
        LicenseTier::ShareAlikeIsolated,
        LicenseTier::ShareAlikeIsolated,
    ])
    .expect("share-alike alone");
    check_co_pack([
        LicenseTier::OpenRedistributable,
        LicenseTier::AttributedFactsBounded,
    ])
    .expect("open with facts");
    let line = Line::check("BD-052.01", "tier/co-pack", started)
        .input("tiers", b3(b"T-OPEN,T-SHAREALIKE"))
        .refused(&refusal)
        .render();
    emit("bd052_01_co_pack.jsonl", &[line]);
}

#[test]
fn thirty_third_claim_from_one_source_is_refused() {
    let started = Instant::now();
    let mut cap = FactsCap::new();
    assert_eq!(cap.admit("doc-A", 31).expect("31"), 31);
    assert_eq!(cap.admit("doc-A", 1).expect("32 is the cap"), 32);
    let refusal = cap
        .admit("doc-A", 1)
        .expect_err("the 33rd claim must refuse");
    assert_eq!(refusal.rule, Rule::FactsCap);
    assert_eq!(
        cap.total("doc-A"),
        32,
        "a refused admission leaves the ledger unchanged"
    );
    // A second document has its own budget.
    assert_eq!(cap.admit("doc-B", FACTS_CAP).expect("doc-B at the cap"), 32);
    // A blank source document is refused, not pooled.
    assert_eq!(cap.admit("  ", 1).expect_err("blank").rule, Rule::FactsCap);
    let line = Line::check("BD-052.01", "tier/facts-cap/33rd", started)
        .input("source", b3(b"doc-A"))
        .refused(&refusal)
        .render();
    emit("bd052_01_facts_cap.jsonl", &[line]);
}

#[test]
fn each_hard_reject_source_is_refused() {
    let started = Instant::now();
    let planted = [
        (
            "PoLyInfo (NIMS polymer database), entry P010001",
            HardReject::PoLyInfo,
        ),
        (
            "data from matweb.com, Material Property Data",
            HardReject::MatWeb,
        ),
        ("CAMPUS plastics datasheet, grade X", HardReject::Campus),
        ("UL-Prospector grade page", HardReject::UlProspector),
        ("ulprospector listing", HardReject::UlProspector),
    ];
    let mut lines = Vec::new();
    for (text, which) in planted {
        assert_eq!(HardReject::detect(text), Some(which), "{text}");
        let refusal = check_source(text).expect_err(text);
        assert_eq!(refusal.rule, Rule::HardReject);
        lines.push(
            Line::check(
                "BD-052.01",
                format!("tier/hard-reject/{}", which.name()),
                started,
            )
            .input("source", b3(text.as_bytes()))
            .refused(&refusal)
            .render(),
        );
    }
    for honest in [
        "Woodhouse J., Galluzzo P.M. (2025), Tribology Letters",
        "NIST Chemistry WebBook (non-SRD page)",
        "Prospect Park polymer lab notebook 7",
    ] {
        check_source(honest).expect(honest);
    }
    emit("bd052_01_hard_reject.jsonl", &lines);
}

/// Property: for seeded claim counts per source, T-FACTS accepts exactly the cumulative counts ≤ 32 (31, 32 and 33
/// always included).
#[test]
fn facts_cap_accepts_exactly_counts_at_or_under_32() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0001);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let docs = 1 + rng.index(5);
        let mut counts: Vec<(usize, usize)> = (0..docs).map(|d| (d, 20 + rng.index(20))).collect();
        counts.extend([(docs, 31), (docs + 1, 32), (docs + 2, 33)]);
        let mut cap = FactsCap::new();
        for (doc, total) in &counts {
            let name = format!("source-document-{doc}");
            // Admit the total in random chunks; each admission succeeds exactly while the running total ≤ 32.
            let mut running = 0usize;
            let mut remaining = *total;
            while remaining > 0 {
                let chunk = 1 + rng.index(remaining.min(8));
                let got = cap.admit(&name, chunk);
                if running + chunk <= FACTS_CAP {
                    assert_eq!(
                        got.ok(),
                        Some(running + chunk),
                        "seed {seed} doc {doc} counts {counts:?}"
                    );
                    running += chunk;
                } else {
                    assert!(
                        got.is_err(),
                        "seed {seed} doc {doc} admitted past the cap; counts {counts:?}"
                    );
                }
                remaining -= chunk;
            }
            assert_eq!(cap.total(&name), running.min(FACTS_CAP), "seed {seed}");
        }
    }
    let line = Line::check("BD-052.01", "tier/facts-cap/property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .render();
    emit("bd052_01_property.jsonl", &[line]);
}
