//! Unit arms and metamorphic properties of `cargo xtask check-corpus-licenses`, one group per child of BD-054
//! (plan §33.6). Every corpus here is synthetic (see `corpus_support`). The staged SPDX case uses a real
//! scratch repository. The other cases inject the tracked listing.

mod corpus_support;
#[path = "ci_support/scratch_git.rs"]
mod scratch_git;

use corpus_support::{
    CASES, CC_BY, CC_BY_SA, FACTS, NC_ND, ONE_KEY, POLYMETRIX_CITATION, PackSpec, Rng, US_GOV,
    World, corpus_of, honest_corpus, honest_variant, honest_world, map_rows, map_toml,
    quarantined_bytes, random_id, random_terms, register_toml, sources,
};
use xtask::check_corpus_licenses::check04_facts_cap::{FACTS_CAP, citation_key};
use xtask::check_corpus_licenses::check05_ids_paths::nl02_violation;
use xtask::check_corpus_licenses::check09_10_hooks::{
    HookItem, HookOutcome, NotLiveHook, RightsHook, run_hook,
};
use xtask::check_corpus_licenses::corpus::{
    Partition, TrackedFile, TrackedSource, load, spdx_marker,
};
use xtask::check_corpus_licenses::kill_data_05::{DenyList, names_listed};
use xtask::check_corpus_licenses::licence::{LicenceMap, Resolution, Tier};
use xtask::check_corpus_licenses::{
    CheckId, Config, Corpus, Finding, Kill, Report, SlotStatus, ci, evaluate, evaluate_m0,
    evaluate_with,
};
use xtask::journey::b3;

fn run(w: &World) -> Report {
    evaluate_m0(&corpus_of(w))
}

fn has(r: &Report, check: CheckId, rule: &str) -> bool {
    r.of(check).any(|f| f.rule == rule)
}

#[track_caller]
fn expect(r: &Report, check: CheckId, rule: &str) {
    assert!(
        !r.is_ok() && r.exit_code() == 1,
        "expected a failing run\n{}",
        r.render_text()
    );
    assert!(
        has(r, check, rule),
        "expected {} {rule}\n{}",
        check.stage(),
        r.render_text()
    );
}

fn spec(id: &str, tier: &str, licence: &str, citation: &str) -> PackSpec {
    PackSpec::new(id, Partition::Root, tier, licence, citation)
}

// ---- BD-054.01: harness, report, logs, ordering ----

#[test]
fn honest_baseline_passes_every_live_check_and_never_passes_9_and_10() {
    let r = run(&honest_world());
    assert!(r.is_ok(), "{}", r.render_text());
    assert_eq!(r.slots.len(), CheckId::ALL.len());
    for c in CheckId::ALL {
        match c {
            CheckId::Rights | CheckId::Evidence => {
                assert!(!r.passed(c));
                assert_eq!(
                    r.slot(c).map(|s| s.status),
                    Some(SlotStatus::NotLive { owner: "BD-550" })
                );
            }
            CheckId::CiRecord => assert_eq!(
                r.slot(c).map(|s| s.status),
                Some(SlotStatus::NotLive { owner: "BD-003" })
            ),
            _ => assert!(r.passed(c), "{c:?}\n{}", r.render_text()),
        }
    }
    assert!(r.slot(CheckId::Tier).is_some_and(|s| s.cases >= 3));
    let text = r.render_text();
    assert!(text.starts_with("PASS check-corpus-licenses"), "{text}");
    assert!(
        text.contains("NOT LIVE (BD-550)") && text.contains("ci-wiring: not wired"),
        "{text}"
    );
}

#[test]
fn missing_or_invalid_inputs_fail_the_harness() {
    let mut w = honest_world();
    w.remove("data/chemreg/licence-map.toml");
    let r = run(&w);
    expect(&r, CheckId::Harness, "licence-map-missing");
    // With no readable map every tier resolves to T-QUARANTINE (INV-DATA-09): the T-OPEN pack fails check (1).
    expect(&r, CheckId::Tier, "tier-disagrees-with-map");

    let mut w = honest_world();
    w.add(
        "data/chemreg/licence-map.toml",
        map_toml(&map_rows()).replace(
            "default_tier = \"T-QUARANTINE\"",
            "default_tier = \"T-OPEN\"",
        ),
    );
    expect(&run(&w), CheckId::Harness, "licence-map-invalid");

    let mut w = honest_world();
    w.remove("data/chemreg/source-register.toml");
    expect(&run(&w), CheckId::Harness, "source-register-missing");

    let mut both = sources();
    both.push(both[0].clone());
    let mut w = honest_world();
    w.add(
        "data/chemreg/source-register.toml",
        register_toml(&both, ""),
    );
    expect(&run(&w), CheckId::Harness, "source-register-invalid");
}

#[test]
fn a_registered_hard_reject_and_an_unreadable_pack_fail_the_harness() {
    let mut w = honest_world();
    let extra = "\n[[source]]\nid = \"pi\"\nname = \"PoLyInfo\"\nlocator = \"x\"\nproposed_tier = \"T-QUARANTINE\"\nlicence = \"x\"\n";
    w.add(
        "data/chemreg/source-register.toml",
        register_toml(&sources(), extra),
    );
    expect(&run(&w), CheckId::Harness, "register-hard-reject");

    let mut w = honest_world();
    w.add(
        "data/chemdb/fchem-tg-polymetrix/properties.tsv",
        "frankensim.matdb-source.v1\ntampered\n",
    );
    expect(&run(&w), CheckId::Harness, "pack-unreadable");
}

#[test]
fn repeated_composite_fields_never_select_a_tier_by_order() {
    let original = honest_world();
    assert!(run(&original).is_ok());
    let dir = "data/chemdb/fchem-tg-polymetrix";
    let path = format!("{dir}/COMPOSITE");
    let body = std::str::from_utf8(&original.files[&path]).unwrap();
    for prefix in ["pack_id\t", "role\t", "part\trights_ext\t"] {
        let field = body.lines().find(|line| line.starts_with(prefix)).unwrap();
        let mut w = original.clone();
        w.add(&path, format!("{body}{field}\n"));
        expect(&run(&w), CheckId::Harness, "pack-unreadable");
    }

    // Every listed file and digest is genuine. The two competing declarations
    // of the same part are the error, whichever one the reader would see first.
    let rights = "fchem.rights-ext.v1\ntier\tT-QUARANTINE\nlicence\tunknown\nlicence_map\t-\nresolution\tunmapped\n";
    let other = format!(
        "part\trights_ext\tother.tsv\tfchem.rights-ext.v1\tmandatory\t{}\n",
        b3::digest(rights.as_bytes())
    );
    let at = body.find("part\trights_ext\t").unwrap();
    for pos in [at, body.len()] {
        let mut w = original.clone();
        let mut changed = body.to_owned();
        changed.insert_str(pos, &other);
        w.add(&path, changed);
        w.add(&format!("{dir}/other.tsv"), rights);
        let c = corpus_of(&w);
        let pack = c.packs.iter().find(|p| p.dir == dir).unwrap();
        assert!(pack.tier.is_none());
        assert!(pack.errors.iter().any(|e| e.contains("duplicate part")));
        expect(&evaluate_m0(&c), CheckId::Harness, "pack-unreadable");
    }
}

#[test]
fn log_lines_validate_and_carry_rule_kill_and_null_refusal() {
    let mut w = honest_world();
    w.add_pack(&spec("fchem-tg-blank", "T-OPEN", CC_BY, ""));
    let r = run(&w);
    let lines = r.log_lines(std::time::Instant::now()).expect("render");
    assert_eq!(lines.len(), r.findings.len() + r.slots.len() + 1);
    let raw = lines.join("\n") + "\n";
    let bad = corpus_support::log_findings(&raw);
    assert!(bad.is_empty(), "{bad:?}");
    let blank = lines
        .iter()
        .find(|l| l.contains("blank-citation"))
        .expect("finding line");
    assert!(
        blank.contains("\"refusal\":null") && blank.contains("KILL-WEDGE-04"),
        "{blank}"
    );
    assert!(
        lines
            .iter()
            .filter(|l| l.contains("\"status\":\"not-live\""))
            .count()
            >= 2
    );
    assert!(
        lines
            .iter()
            .all(|l| !l.contains("check-corpus-licenses/9\"") || l.contains("PENDING"))
    );
    let json = xtask::json::parse_json(&r.render_json()).expect("json");
    assert_eq!(
        json.as_object()
            .and_then(|o| o.get("gate"))
            .and_then(|g| g.as_str()),
        Some("G-DATA-06")
    );
}

/// Property (BD-054.01): verdicts do not depend on the order of map rows, register rows, packs or tracked paths.
#[test]
fn property_verdicts_are_order_free() {
    for seed in 0..CASES {
        let mut rng = Rng(0xC05E_ED00 + seed);
        let mut w = honest_variant(&mut rng);
        for _ in 0..rng.below(3) {
            match rng.below(4) {
                0 => drop(corpus_support::plant_nc_nd(&mut w, &mut rng)),
                1 => drop(corpus_support::plant_polyinfo(&mut w, &mut rng)),
                2 => drop(corpus_support::plant_quarantine_tier(&mut w, &mut rng)),
                _ => drop(corpus_support::plant_unlicensed(&mut w, &mut rng)),
            }
        }
        let before = run(&w).verdicts();
        let mut rows = map_rows();
        rng.shuffle(&mut rows);
        let mut srcs = sources();
        rng.shuffle(&mut srcs);
        w.add("data/chemreg/licence-map.toml", map_toml(&rows));
        w.add(
            "data/chemreg/source-register.toml",
            register_toml(&srcs, ""),
        );
        let mut c = corpus_of(&w);
        rng.shuffle(&mut c.packs);
        if let Some(t) = c.tracked.as_mut() {
            rng.shuffle(t);
        }
        assert_eq!(evaluate_m0(&c).verdicts(), before, "seed {seed}");
    }
}

// ---- BD-054.02: check (1) ----

#[test]
fn a_tier_disagreeing_with_the_map_fails_and_unmapped_or_unsigned_is_quarantine() {
    let mut w = honest_world();
    w.add_pack(&spec(
        "fchem-tg-ndopen",
        "T-OPEN",
        NC_ND,
        "Synthetic NC-ND upstream",
    ));
    let r = run(&w);
    expect(&r, CheckId::Tier, "tier-disagrees-with-map");
    expect(&r, CheckId::Tier, "restricted-terms");

    for licence in ["Some-Unmapped-Licence-1.0", ONE_KEY] {
        let mut w = honest_world();
        w.add_pack(&spec("fchem-tg-unmapped", "T-OPEN", licence, "Synthetic"));
        let r = run(&w);
        let f = r
            .of(CheckId::Tier)
            .find(|f| f.rule == "tier-disagrees-with-map")
            .expect("finding");
        assert!(
            f.expected.starts_with("T-QUARANTINE"),
            "{licence}: {}",
            f.expected
        );
    }
    let mut w = honest_world();
    w.add_pack(&spec("fchem-tg-quar", "T-QUARANTINE", ONE_KEY, "Synthetic"));
    assert!(!has(&run(&w), CheckId::Tier, "tier-disagrees-with-map"));
}

#[test]
fn nist_thermoml_neurips_polymetrix_and_jurisdiction_arms() {
    let cases: [(&str, &str, &str, &str); 5] = [
        (
            "T-OPEN",
            CC_BY,
            "NIST SRD 69 (synthetic)",
            "nist-srd-never-open",
        ),
        (
            "T-OPEN",
            CC_BY,
            "TRC ThermoML archive (synthetic)",
            "open-data-01",
        ),
        (
            "T-OPEN",
            CC_BY,
            "NeurIPS Open Polymer Prediction 2025 (synthetic)",
            "open-data-02",
        ),
        (
            "T-OPEN",
            CC_BY,
            "PolyMetriX CuratedGlassTempDataset, unpinned",
            "open-data-05-pin",
        ),
        (
            "T-OPEN",
            US_GOV,
            "A US Government work (synthetic)",
            "jurisdiction-unrecorded",
        ),
    ];
    for (tier, licence, citation, rule) in cases {
        let mut w = honest_world();
        w.add_pack(&spec("fchem-tg-arm", tier, licence, citation));
        expect(&run(&w), CheckId::Tier, rule);
    }
    let mut w = honest_world();
    w.add_pack(&spec(
        "fchem-tg-pi",
        "T-FACTS",
        FACTS,
        "PoLyInfo (synthetic)",
    ));
    expect(&run(&w), CheckId::Tier, "hard-reject");
}

/// §33.3 downgrades (lead rulings J2 and R1, the same rule as `fchem-packs` NL-04): the expected tier is T-FACTS iff
/// the map resolves an applied T-OPEN or share-alike row and either its conditions name jurisdiction ("T-OPEN with
/// jurisdiction recorded; else T-FACTS") or the citation names SRD/SRM terms under any licence string ("NIST SRD ... |
/// Never T-OPEN (DR-X2-12)"; the `NIST-Public-Information-Attribution-Requested` row is one instance); otherwise the
/// map's tier. So a declared T-FACTS passes there, a declared T-OPEN disagrees with the map (and fails its own guard),
/// and T-FACTS under a T-OPEN row with neither condition disagrees. Updated for ruling R1: an SRD/SRM citation under
/// CC-BY declared T-FACTS used to disagree with the map, so that pack had no passing tier.
#[test]
fn section_33_3_t_facts_downgrades_are_accepted_and_t_open_still_fails() {
    let srm = "NIST SRM 1475 certificate values (synthetic)";
    let srdb = "NIST Standard Reference Database 69 (synthetic)";
    for (licence, citation) in [
        (US_GOV, "A US Government work (synthetic)"),
        (corpus_support::NIST_PUBLIC, srm),
        (corpus_support::NIST_PUBLIC, srdb),
        (CC_BY, srm),
        (CC_BY, srdb),
    ] {
        let mut w = honest_world();
        w.add_pack(&spec("fchem-facts-down", "T-FACTS", licence, citation));
        let r = run(&w);
        assert!(r.is_ok(), "{licence}: {}", r.render_text());
    }
    for (licence, citation, rule) in [
        (
            US_GOV,
            "A US Government work (synthetic)",
            "jurisdiction-unrecorded",
        ),
        (corpus_support::NIST_PUBLIC, srm, "nist-srd-never-open"),
        (CC_BY, srm, "nist-srd-never-open"),
    ] {
        let mut w = honest_world();
        w.add_pack(&spec("fchem-tg-open", "T-OPEN", licence, citation));
        let r = run(&w);
        expect(&r, CheckId::Tier, rule);
        // The expected tier is T-FACTS, as `fchem-packs` NL-04 computes it.
        assert!(
            r.of(CheckId::Tier)
                .any(|f| f.rule == "tier-disagrees-with-map"
                    && f.expected.starts_with("T-FACTS")
                    && f.observed.starts_with("T-OPEN")),
            "{licence}: {}",
            r.render_text()
        );
    }
    for (licence, citation) in [
        (CC_BY, "Synthetic CC-BY paper"),
        (
            corpus_support::NIST_PUBLIC,
            "NIST public data page (synthetic)",
        ),
    ] {
        let mut w = honest_world();
        w.add_pack(&spec("fchem-facts-wrong", "T-FACTS", licence, citation));
        expect(&run(&w), CheckId::Tier, "tier-disagrees-with-map");
    }
}

/// Lead ruling R1 (§33.3 "NIST SRD, incl. TRC ThermoML | Never T-OPEN (DR-X2-12). T-FACTS or T-QUARANTINE until
/// OPEN-DATA-01 resolves", which binds whatever the licence string): an SRD/SRM citation under any applied T-OPEN or
/// share-alike row expects T-FACTS. Before the ruling only the NIST-Public string was downgraded, so under CC-BY,
/// `NIST-Unmarked-Public-Information-With-Attribution` or CC-BY-SA such a pack had no passing tier (T-OPEN or
/// T-SHAREALIKE failed `nist-srd-never-open`, T-FACTS failed `tier-disagrees-with-map`), where `fchem-packs` NL-04
/// accepted T-OPEN. When a jurisdiction row also applies, its reason is the one reported.
#[test]
fn an_srd_or_srm_citation_is_t_facts_under_any_open_or_share_alike_row() {
    const UNMARKED: &str = "NIST-Unmarked-Public-Information-With-Attribution";
    const SRD_REASON: &str = "§33.3: NIST SRD/SRM terms are never T-OPEN (DR-X2-12) → T-FACTS";
    let srm = "NIST SRM 1475 certificate values (synthetic)";
    let mut rows = map_rows();
    rows.push(corpus_support::row(
        UNMARKED,
        "T-OPEN",
        &corpus_support::TWO,
    ));
    let map = map_toml(&rows);
    let world = |pack: PackSpec| {
        let mut w = honest_world();
        w.add("data/chemreg/licence-map.toml", map.clone());
        w.add_pack(&pack);
        w
    };
    for licence in [CC_BY, UNMARKED, CC_BY_SA] {
        let r = run(&world(spec("fchem-srm-facts", "T-FACTS", licence, srm)));
        assert!(r.is_ok(), "{licence}: {}", r.render_text());
    }
    for (licence, declared, partition, from) in [
        (CC_BY, "T-OPEN", Partition::Root, "T-OPEN"),
        (UNMARKED, "T-OPEN", Partition::Root, "T-OPEN"),
        (
            CC_BY_SA,
            "T-SHAREALIKE",
            Partition::ShareAlike,
            "T-SHAREALIKE",
        ),
    ] {
        let r = run(&world(PackSpec::new(
            "fchem-srm-open",
            partition,
            declared,
            licence,
            srm,
        )));
        expect(&r, CheckId::Tier, "nist-srd-never-open");
        assert!(
            r.of(CheckId::Tier)
                .any(|f| f.rule == "tier-disagrees-with-map"
                    && f.expected.starts_with("T-FACTS")
                    && f.expected
                        .contains(&format!("downgraded from {from}: {SRD_REASON}"))
                    && f.observed.starts_with(declared)),
            "{licence}: {}",
            r.render_text()
        );
    }
    // Both downgrades apply: the jurisdiction reason is reported.
    let r = run(&world(spec("fchem-srm-us", "T-OPEN", US_GOV, srm)));
    assert!(
        r.of(CheckId::Tier)
            .any(|f| f.rule == "tier-disagrees-with-map"
                && f.expected.contains("T-OPEN with jurisdiction recorded")
                && !f.expected.contains("DR-X2-12")),
        "{}",
        r.render_text()
    );
    // No SRD/SRM terms in the citation: the map's tier stands.
    let r = run(&world(spec(
        "fchem-tg-unmarked",
        "T-OPEN",
        UNMARKED,
        "NIST public web page (synthetic)",
    )));
    assert!(r.is_ok(), "{}", r.render_text());
}

/// "Standard Reference Database" names NIST SRD terms, like "Standard Reference Data" (round 3; `fchem-packs` NL-04
/// parity): in a citation, in a licence string's restricted terms, and so in the map-row guard.
#[test]
fn standard_reference_database_names_nist_srd_terms() {
    use xtask::check_corpus_licenses::licence::{Restricted, names_srd_or_srm, restricted};
    let db = "NIST Standard Reference Database 69 (synthetic)";
    assert!(names_srd_or_srm(db));
    assert_eq!(restricted(db), vec![Restricted::NistSrd]);
    let mut w = honest_world();
    w.add_pack(&spec("fchem-tg-srdb", "T-OPEN", CC_BY, db));
    expect(&run(&w), CheckId::Tier, "nist-srd-never-open");
    let mut rows = map_rows();
    rows.push(corpus_support::row(
        "NIST Standard Reference Database terms (synthetic)",
        "T-OPEN",
        &corpus_support::TWO,
    ));
    let mut w = honest_world();
    w.add("data/chemreg/licence-map.toml", map_toml(&rows));
    expect(&run(&w), CheckId::Tier, "map-row-not-allow-listed");
}

/// The two-key count (lead ruling J6): curator names are trimmed before dedup, so one curator with a stray space is
/// one signature (T-QUARANTINE); names differing in case stay two (§33.3 names no case rule).
#[test]
fn curator_names_are_trimmed_before_the_two_key_count() {
    use xtask::check_corpus_licenses::licence::{Attribution, MapRow};
    let row = |a: &str, b: &str| MapRow {
        licence: "Synthetic-Licence".to_owned(),
        proposed_tier: Tier::Open,
        conditions: String::new(),
        attributions: [a, b]
            .iter()
            .map(|c| Attribution {
                curator: (*c).to_owned(),
                rationale: "synthetic rationale".to_owned(),
            })
            .collect(),
    };
    let one = LicenceMap::from_rows([row("curator-a", " curator-a ")]);
    let (tier, res, _) = one.resolve("Synthetic-Licence");
    assert_eq!((tier, res), (Tier::Quarantine, Resolution::Unsigned));
    let two = LicenceMap::from_rows([row("Curator-A", "curator-a")]);
    let (tier, res, _) = two.resolve("Synthetic-Licence");
    assert_eq!((tier, res), (Tier::Open, Resolution::Applied));
}

#[test]
fn a_map_row_putting_restricted_terms_in_t_open_fails() {
    let mut rows = map_rows();
    rows.push(corpus_support::row(
        "CC-BY-NC-4.0",
        "T-OPEN",
        &corpus_support::TWO,
    ));
    let mut w = honest_world();
    w.add("data/chemreg/licence-map.toml", map_toml(&rows));
    expect(&run(&w), CheckId::Tier, "map-row-not-allow-listed");
}

/// A map row without a string `conditions` makes the map invalid, as `fchem-packs`' map reader refuses it. Read as
/// empty it dropped the jurisdiction condition of §33.3's US-Government row, so a T-OPEN pack under that row passed
/// check (1) with no `jurisdiction-unrecorded` and no T-FACTS downgrade (fail-open), where NL-04 refuses the map.
#[test]
fn a_map_row_without_conditions_is_an_invalid_map() {
    let text = map_toml(&map_rows());
    let us_conditions = "conditions = \"US Government work: T-OPEN with jurisdiction US recorded per pack; else \
                         T-FACTS\"\n";
    for cut in [
        text.replacen(us_conditions, "", 1),
        text.replacen(us_conditions, "conditions = 1\n", 1),
    ] {
        assert_ne!(
            cut, text,
            "the fixture premise: the US row carries its conditions"
        );
        assert!(LicenceMap::parse(&cut).is_err(), "{cut}");
        let mut w = honest_world();
        w.add("data/chemreg/licence-map.toml", cut);
        w.add_pack(&spec(
            "fchem-us-open",
            "T-OPEN",
            US_GOV,
            "A US Government work (synthetic)",
        ));
        expect(&run(&w), CheckId::Harness, "licence-map-invalid");
    }
}

/// The real map and register parse, and their rows pass the map guard and the hard-reject scan.
#[test]
fn the_committed_map_and_register_pass_the_guards() {
    let root = xtask::check_corpus_licenses::cli::default_root();
    let map =
        std::fs::read_to_string(root.join("data/chemreg/licence-map.toml")).expect("licence map");
    let reg =
        std::fs::read_to_string(root.join("data/chemreg/source-register.toml")).expect("register");
    assert_eq!(LicenceMap::parse(&map).expect("parse").rows().count(), 28);
    let mut c = Corpus::empty();
    c.set_map_text(&map);
    c.set_register_text(&reg);
    let r = evaluate_m0(&c);
    assert!(
        r.passed(CheckId::Harness) && r.passed(CheckId::Tier),
        "{}",
        r.render_text()
    );
}

/// Property (BD-054.02, INV-DATA-08): over the 28 committed licence strings and random strings, the tier is the
/// map's (or, under an applied T-OPEN or share-alike row whose conditions require jurisdiction, the §33.3 T-FACTS
/// downgrade, as `fchem-packs` NL-04 computes it; lead rulings J2 and R1), and the `permitted` terms never change a
/// verdict.
#[test]
fn property_permitted_terms_never_set_the_tier() {
    let root = xtask::check_corpus_licenses::cli::default_root();
    let map_text =
        std::fs::read_to_string(root.join("data/chemreg/licence-map.toml")).expect("licence map");
    let map = LicenceMap::parse(&map_text).expect("parse");
    let mut licences: Vec<String> = map.rows().map(|r| r.licence.clone()).collect();
    let mut rng = Rng(0x7_E4A5);
    for _ in 0..CASES {
        licences.push(format!("Licence-{}-{}", rng.word(6), rng.word(3)));
    }
    let mut cases = 0;
    for (i, licence) in licences.iter().enumerate() {
        let (mapped, resolution, row) = map.resolve(licence);
        // The fixture citation names no SRD/SRM terms, so only the jurisdiction downgrade applies (§33.3: "T-OPEN
        // with jurisdiction recorded; else T-FACTS").
        let downgrade = matches!(mapped, Tier::Open | Tier::ShareAlike)
            && resolution == Resolution::Applied
            && row.is_some_and(|r| r.conditions.to_lowercase().contains("jurisdiction"));
        for tier in corpus_support::TIERS {
            let seed = 0x5EED_0000 + i as u64;
            let mut rng = Rng(seed);
            let mut verdicts = None;
            for _ in 0..2 {
                let mut w = honest_world();
                w.add("data/chemreg/licence-map.toml", map_text.clone());
                let mut s = spec(
                    "fchem-tg-terms",
                    tier,
                    licence,
                    "Synthetic fixture citation",
                );
                s.terms = random_terms(&mut rng);
                w.add_pack(&s);
                let r = run(&w);
                let disagrees = r
                    .of(CheckId::Tier)
                    .any(|f| f.rule == "tier-disagrees-with-map" && f.subject == "fchem-tg-terms");
                let expected = if downgrade { Tier::Facts } else { mapped };
                assert_eq!(
                    disagrees,
                    tier != expected.code(),
                    "seed {seed} {licence:?} {tier}"
                );
                let v = r.verdicts();
                assert!(
                    verdicts.as_ref().is_none_or(|p| *p == v),
                    "seed {seed}: terms changed a verdict"
                );
                verdicts = Some(v);
                cases += 1;
            }
        }
    }
    assert!(cases >= 2 * 4 * (28 + CASES as usize));
}

// ---- BD-054.03: check (2) ----

#[test]
fn quarantined_bytes_fail_by_path_by_hash_in_packs_and_by_tier() {
    let payload = quarantined_bytes("fchem-ndpack-a");
    let mut w = honest_world();
    w.untracked
        .retain(|p| p != "quarantine/fchem-ndpack-a/pack.bin");
    expect(&run(&w), CheckId::Quarantine, "tracked-quarantine-path");

    let mut w = honest_world();
    w.add("docs/notes/table.bin", payload.clone());
    let r = run(&w);
    expect(&r, CheckId::Quarantine, "quarantine-bytes-by-hash");
    assert!(
        r.of(CheckId::Quarantine)
            .all(|f| f.kill() == Some(Kill::Wedge04))
    );

    let mut w = honest_world();
    let mut s = spec("fchem-tg-copied", "T-OPEN", CC_BY, POLYMETRIX_CITATION);
    s.compiled = payload;
    w.add_pack(&s);
    expect(&run(&w), CheckId::Quarantine, "quarantine-bytes-in-pack");

    let mut w = honest_world();
    w.add_pack(&spec("fchem-tg-qtier", "T-QUARANTINE", NC_ND, "Synthetic"));
    expect(&run(&w), CheckId::Quarantine, "quarantine-tier-in-pack");
}

#[test]
fn nl_11_a_pack_derived_from_a_quarantined_source_fails() {
    for provenance in [
        "source\tneurips-opp-2025\n",
        "derived from fchem-ndpack-a\n",
    ] {
        let mut w = honest_world();
        w.add_pack(
            &spec("fchem-tg-derived", "T-OPEN", CC_BY, POLYMETRIX_CITATION).provenance(provenance),
        );
        expect(
            &run(&w),
            CheckId::Quarantine,
            "nl-11-derived-from-quarantine",
        );
    }
}

/// NL-11 (BD-054.03): a provenance source absent from the register resolves to the register's default T-QUARANTINE
/// (INV-DATA-09; the register header says so), so a redistributable pack naming one fails.
#[test]
fn nl_11_a_provenance_source_absent_from_the_register_is_quarantine() {
    let mut w = honest_world();
    w.add_pack(
        &spec("fchem-tg-unreg", "T-OPEN", CC_BY, POLYMETRIX_CITATION)
            .provenance("source\tpolymetrix-cgtd\nsource\tunregistered-src\n"),
    );
    let r = run(&w);
    expect(&r, CheckId::Quarantine, "nl-11-derived-from-quarantine");
    assert!(
        r.of(CheckId::Quarantine)
            .any(|f| f.subject == "fchem-tg-unreg"
                && f.rule == "nl-11-derived-from-quarantine"
                && f.observed.contains("unregistered-src")),
        "{}",
        r.render_text()
    );
    // Control: the same pack naming only registered, cleared sources passes check (2).
    let mut w = honest_world();
    w.add_pack(
        &spec("fchem-tg-reg", "T-OPEN", CC_BY, POLYMETRIX_CITATION)
            .provenance("source\tpolymetrix-cgtd\n"),
    );
    assert!(run(&w).passed(CheckId::Quarantine));
}

/// Check (2) (BD-054.03, KILL-WEDGE-04): a pack whose own `rights_ext` says T-QUARANTINE is T-QUARANTINE bytes in git
/// wherever it is tracked, not only inside a `data/chemdb` partition.
#[test]
fn a_quarantine_tier_pack_tracked_outside_chemdb_fails() {
    let mut w = honest_world();
    let mut s = spec(
        "fchem-nd-fixture",
        "T-QUARANTINE",
        NC_ND,
        "Synthetic NC-ND fixture",
    );
    s.dir = "crates/demo/tests/fixtures/fchem-nd-fixture".to_owned();
    s.partition = None;
    w.add_pack(&s);
    let mem = run(&w);
    expect(&mem, CheckId::Quarantine, "quarantine-tier-in-pack");
    let disk = evaluate_m0(&w.load("quarantine-fixture", false));
    assert!(
        disk.of(CheckId::Quarantine)
            .any(|f| f.rule == "quarantine-tier-in-pack" && f.subject == "fchem-nd-fixture"),
        "{}",
        disk.render_text()
    );
}

/// The quarantined pack of the generated-metadata arms: an NC-ND observation pack whose `sidecar.tsv` is byte-identical
/// to the honest chemdb packs' (same origin, role, wire version and consumer; the sidecar names no pack).
fn quarantined_pack() -> std::collections::BTreeMap<String, Vec<u8>> {
    spec(
        "fchem-nd-quar",
        "T-QUARANTINE",
        NC_ND,
        "Synthetic NC-ND upstream (test fixture)",
    )
    .claims(7)
    .files()
}

/// Check (2) (lead ruling J1): T-QUARANTINE bytes are a quarantined pack's source-derived content, not the
/// generated `sidecar` part its `COMPOSITE` names. Honest packs sharing that sidecar pass; a quarantined payload copied
/// into git or into a chemdb pack still fails; with no parseable `COMPOSITE`, or a `sidecar` part that is not a
/// canonical sidecar, every file stays a payload (fail-closed).
#[test]
fn a_quarantined_packs_generated_sidecar_is_not_a_payload() {
    let q = quarantined_pack();
    let mut w = honest_world();
    for pack in [
        "fchem-tg-polymetrix",
        "fchem-facts-handbook",
        "sharealike/fchem-sa-chembl",
    ] {
        assert_eq!(
            q["sidecar.tsv"],
            w.files[&format!("data/chemdb/{pack}/sidecar.tsv")],
            "fixture: {pack} shares the quarantined pack's sidecar"
        );
    }
    w.add_quarantined("fchem-nd-quar", &q);
    let mem = run(&w);
    assert!(mem.is_ok(), "{}", mem.render_text());
    let disk = evaluate_m0(&w.load("quarantine-sidecar", false));
    assert!(disk.is_ok(), "{}", disk.render_text());

    let mut copied = w.clone();
    copied.add("docs/notes/table.tsv", q["properties.tsv"].clone());
    let mut s = spec("fchem-tg-copy", "T-OPEN", CC_BY, POLYMETRIX_CITATION);
    s.compiled = q["pack.bin"].clone();
    copied.add_pack(&s);
    for r in [
        run(&copied),
        evaluate_m0(&copied.load("quarantine-sidecar-copied", false)),
    ] {
        assert!(
            r.of(CheckId::Quarantine).any(
                |f| f.rule == "quarantine-bytes-by-hash" && f.subject == "docs/notes/table.tsv"
            ),
            "{}",
            r.render_text()
        );
        assert!(
            r.of(CheckId::Quarantine)
                .any(|f| f.rule == "quarantine-bytes-in-pack"
                    && f.subject == "data/chemdb/fchem-tg-copy/pack.bin"),
            "{}",
            r.render_text()
        );
    }

    // Fail-closed: an unparseable COMPOSITE keeps the sidecar a payload, so the shared sidecar is flagged again.
    let mut broken = w.clone();
    broken.add_untracked("quarantine/fchem-nd-quar/COMPOSITE", "not a composite\n");
    let r = run(&broken);
    assert!(
        r.of(CheckId::Quarantine)
            .any(|f| f.rule == "quarantine-bytes-in-pack"
                && f.subject == "data/chemdb/fchem-tg-polymetrix/sidecar.tsv"),
        "{}",
        r.render_text()
    );

    // Fail-closed: a COMPOSITE naming the source TSV as its `sidecar` part does not launder that payload.
    let composite = String::from_utf8(q["COMPOSITE"].clone()).expect("utf8");
    let source_digest = b3::hex(&b3::hash(&q["properties.tsv"]));
    let relabelled: String = composite
        .lines()
        .map(|l| {
            if l.starts_with("part\tsidecar\t") {
                format!("part\tsidecar\tproperties.tsv\tfchem.sidecar.v1\tmandatory\tb3:{source_digest}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let mut relabel = w.clone();
    relabel.add_untracked("quarantine/fchem-nd-quar/COMPOSITE", relabelled);
    relabel.add("docs/notes/table.tsv", q["properties.tsv"].clone());
    let r = run(&relabel);
    assert!(
        r.of(CheckId::Quarantine)
            .any(|f| f.rule == "quarantine-bytes-by-hash" && f.subject == "docs/notes/table.tsv"),
        "{}",
        r.render_text()
    );
}

#[test]
fn no_tracked_listing_fails_closed_and_receipt_text_is_citeable() {
    let mut c = honest_corpus();
    c.tracked = None;
    let r = evaluate_m0(&c);
    expect(&r, CheckId::Quarantine, "git-unavailable");
    expect(&r, CheckId::KillData05, "git-unavailable");
    // A check that could not run fails the run (exit 1) but is not a breach: it fires no kill.
    assert!(
        r.findings.iter().all(|f| f.kill().is_none()),
        "{}",
        r.render_text()
    );
    assert!(!r.render_text().contains("[KILL-"), "{}", r.render_text());
    // The honest world tracks a receipt copy under docs/: receipts are derived records, never payloads.
    assert!(
        honest_world()
            .listing()
            .contains("docs/quarantine-receipts/")
    );
}

/// Property (BD-054.03): quarantined bytes are found under any name, path or extension; other bytes never are.
#[test]
fn property_quarantine_by_hash_survives_rename_and_move() {
    let payload = quarantined_bytes("fchem-ndpack-a");
    for seed in 0..CASES {
        let mut rng = Rng(0x9A7A_0000 + seed);
        let mut w = honest_variant(&mut rng);
        let depth = 1 + rng.below(4);
        let dirs: Vec<String> = (0..depth).map(|_| rng.word(5)).collect();
        let path = format!(
            "{}/{}.{}",
            dirs.join("/"),
            rng.word(7),
            ["bin", "tsv", "dat", "md"][rng.below(4)]
        );
        let control = format!("{}/{}.txt", dirs.join("/"), rng.word(8));
        w.add(&control, format!("benign {}\n", rng.word(10)));
        assert!(
            run(&w).passed(CheckId::Quarantine),
            "seed {seed}: control flagged"
        );
        w.add(&path, payload.clone());
        let r = run(&w);
        assert!(
            r.of(CheckId::Quarantine)
                .any(|f| f.rule == "quarantine-bytes-by-hash" && f.subject == path),
            "seed {seed}: {path} missed\n{}",
            r.render_text()
        );
        assert!(
            r.of(CheckId::Quarantine).all(|f| f.subject != control),
            "seed {seed}"
        );
    }
}

// ---- BD-054.04: checks (3) and (4) ----

#[test]
fn share_alike_arms() {
    let mut w = honest_world();
    w.add_pack(&spec(
        "fchem-sa-stray",
        "T-SHAREALIKE",
        CC_BY_SA,
        "Synthetic SA",
    ));
    expect(
        &run(&w),
        CheckId::ShareAlike,
        "sharealike-outside-partition",
    );

    let mut w = honest_world();
    w.add_pack(
        &spec("fchem-tg-mixed", "T-OPEN", CC_BY, POLYMETRIX_CITATION)
            .provenance("source\tchembl\n"),
    );
    let r = run(&w);
    expect(&r, CheckId::ShareAlike, "sharealike-claim-in-open-pack");
    assert!(
        r.of(CheckId::ShareAlike)
            .all(|f| f.kill() == Some(Kill::Wedge04))
    );

    let mut w = honest_world();
    w.add_pack(&PackSpec::new(
        "fchem-tg-open",
        Partition::ShareAlike,
        "T-OPEN",
        CC_BY,
        POLYMETRIX_CITATION,
    ));
    expect(
        &run(&w),
        CheckId::ShareAlike,
        "non-sharealike-in-sharealike-partition",
    );

    let mut w = honest_world();
    w.remove("data/chemdb/sharealike/SEAL");
    expect(&run(&w), CheckId::ShareAlike, "sharealike-seal-missing");

    let mut w = honest_world();
    w.add(
        "data/chemdb/SEAL",
        "fchem.corpus-seal.v1\npack\tfchem-sa-chembl\n",
    );
    expect(&run(&w), CheckId::ShareAlike, "sharealike-in-root-seal");
}

#[test]
fn facts_cap_is_32_per_source_document_across_the_corpus() {
    let mut w = honest_world();
    w.add_pack(
        &spec(
            "fchem-facts-handbook",
            "T-FACTS",
            FACTS,
            "Handbook of polymer data, table 4",
        )
        .claims(FACTS_CAP + 1),
    );
    let r = run(&w);
    expect(&r, CheckId::FactsCap, "facts-cap-exceeded");
    assert!(
        r.of(CheckId::FactsCap)
            .all(|f| f.kill() == Some(Kill::Wedge04))
    );

    let mut w = honest_world();
    w.add_pack(&spec("fchem-facts-blank", "T-FACTS", FACTS, " "));
    expect(&run(&w), CheckId::FactsCap, "facts-no-source-document");
    assert_eq!(
        citation_key("  Handbook   OF\tdata "),
        citation_key("handbook of data")
    );
}

/// Check (4) over packs tracked outside `data/chemdb` (lead ruling J4): a 33rd claim of one source document in a
/// T-FACTS pack tracked elsewhere breaks the cap.
#[test]
fn facts_cap_counts_t_facts_packs_tracked_elsewhere() {
    let mut w = honest_world();
    let mut s = spec(
        "fchem-facts-extra",
        "T-FACTS",
        FACTS,
        "Handbook of polymer data, table 4",
    )
    .claims(1);
    s.dir = "crates/demo/tests/fixtures/fchem-facts-extra".to_owned();
    s.partition = None;
    w.add_pack(&s);
    let r = run(&w);
    assert!(
        r.of(CheckId::FactsCap)
            .any(|f| f.rule == "facts-cap-exceeded" && f.observed.contains("fchem-facts-extra=1")),
        "{}",
        r.render_text()
    );
}

/// Check (3) over packs tracked outside `data/chemdb` (lead ruling J4): a T-SHAREALIKE pack tracked elsewhere is
/// outside its partition.
#[test]
fn a_sharealike_pack_tracked_outside_its_partition_fails() {
    let mut w = honest_world();
    let mut s = spec(
        "fchem-sa-extra",
        "T-SHAREALIKE",
        CC_BY_SA,
        "ChEMBL 33, https://www.ebi.ac.uk/chembl/",
    )
    .provenance("source\tchembl\n");
    s.dir = "crates/demo/tests/fixtures/fchem-sa-extra".to_owned();
    s.partition = None;
    w.add_pack(&s);
    let r = run(&w);
    assert!(
        r.of(CheckId::ShareAlike)
            .any(|f| f.rule == "sharealike-outside-partition" && f.subject == "fchem-sa-extra"),
        "{}",
        r.render_text()
    );
}

/// Property (BD-054.04): splitting one document's claims across packs (with spelling variants of its citation)
/// fails exactly when the total exceeds 32.
#[test]
fn property_splitting_never_escapes_the_cap() {
    for seed in 0..CASES {
        let mut rng = Rng(0x5_9117_0000 + seed);
        let base = honest_world();
        let mut w2 = World::default();
        for (p, b) in &base.files {
            if !p.starts_with("data/chemdb/fchem-facts-handbook/") {
                w2.add(p, b.clone());
            }
        }
        w2.untracked = base.untracked.clone();
        let total = 1 + rng.below(70);
        let packs = 1 + rng.below(5);
        let mut left = total;
        for k in 0..packs {
            let n = if k + 1 == packs {
                left
            } else {
                rng.below(left + 1)
            };
            left -= n;
            let citation = [
                "Synthetic Handbook, table 9",
                "synthetic handbook,  TABLE 9",
                "  Synthetic Handbook,   table 9 ",
            ][rng.below(3)];
            w2.add_pack(&spec(&random_id("facts", &mut rng), "T-FACTS", FACTS, citation).claims(n));
        }
        let r = run(&w2);
        assert_eq!(
            has(&r, CheckId::FactsCap, "facts-cap-exceeded"),
            total > FACTS_CAP,
            "seed {seed}: {total} over {packs}\n{}",
            r.render_text()
        );
    }
}

// ---- BD-054.05: checks (5) and (6) ----

#[test]
fn nl_02_and_nl_03_arms() {
    for bad in [
        "chem-tg-x",
        "fchem-TG-x",
        "fchem-tg-",
        "fchem-tg",
        "fchem-tg-x y",
        "fchem-tg-r2",
    ] {
        assert!(nl02_violation(bad).is_some(), "{bad}");
    }
    for good in [
        "fchem-tg-polymetrix",
        "fchem-tg-polymetrix-r2",
        "fchem-facts-a.b_c",
    ] {
        assert_eq!(nl02_violation(good), None, "{good}");
    }
    let mut w = honest_world();
    let mut s = spec("fchem-tg-mismatch", "T-OPEN", CC_BY, POLYMETRIX_CITATION);
    s.dir = "data/chemdb/fchem-tg-other".to_owned();
    w.add_pack(&s);
    expect(&run(&w), CheckId::IdsPaths, "pack-id-disagrees");

    let mut w = honest_world();
    w.add_pack(&spec(
        "chem-tg-unprefixed",
        "T-OPEN",
        CC_BY,
        POLYMETRIX_CITATION,
    ));
    expect(&run(&w), CheckId::IdsPaths, "nl-02-pack-id");

    let mut w = honest_world();
    w.add("vendor-tree/data/matdb/x.tsv", "synthetic\n");
    expect(&run(&w), CheckId::IdsPaths, "nl-03-tracked-under-matdb");

    let mut w = honest_world();
    let mut s = spec("fchem-tg-fs", "T-OPEN", CC_BY, POLYMETRIX_CITATION);
    s.dir = "frankensim/data/matdb/fchem-tg-fs".to_owned();
    s.partition = None;
    w.add_pack(&s);
    expect(&run(&w), CheckId::IdsPaths, "nl-03-frankensim-target");
}

#[test]
fn blank_citation_and_missing_cc_by_attribution_fire_kill_wedge_04() {
    let mut w = honest_world();
    w.add_pack(&spec("fchem-tg-blank", "T-OPEN", CC_BY, "  "));
    let r = run(&w);
    expect(&r, CheckId::Attribution, "blank-citation");
    assert!(
        r.of(CheckId::Attribution)
            .all(|f| f.kill() == Some(Kill::Wedge04))
    );

    let mut w = honest_world();
    w.add_pack(
        &spec(
            "fchem-tg-noattr",
            "T-OPEN",
            CC_BY,
            "PolyMetriX Tg, md5 833ca70192089b0613b3292394b91c57",
        )
        .provenance("source\tpolymetrix-cgtd\n"),
    );
    expect(&run(&w), CheckId::Attribution, "attribution-missing");
}

// ---- BD-054.06: checks (7) and (8) ----

#[test]
fn oracle_fixtures_need_tool_version_hash_and_convention_vector() {
    let full = format!(
        "role = \"oracle\"\ntool = \"synthetic-dft\"\nversion = \"1.0\"\ninput_hash = \"b3:{}\"\n\n[convention_vector]\nunits = \"SI\"\n",
        b3::hex(&b3::hash(b"input"))
    );
    let mut w = honest_world();
    w.add("data/oracles/a.toml", full.clone());
    assert!(run(&w).passed(CheckId::Oracle));
    assert!(run(&w).slot(CheckId::Oracle).is_some_and(|s| s.cases == 1));
    for (from, to) in [
        ("tool = \"synthetic-dft\"", "tool = \" \""),
        ("version = \"1.0\"\n", ""),
        ("input_hash = \"b3:", "input_hash = \"md5:"),
        ("units = \"SI\"\n", ""),
    ] {
        let mut w = honest_world();
        w.add("data/oracles/a.toml", full.replace(from, to));
        expect(&run(&w), CheckId::Oracle, "oracle-field-missing");
    }
}

#[test]
fn every_evidence_corpus_fails_at_m0() {
    let mut w = honest_world();
    w.add(
        "data/corpora/a.toml",
        "role = \"evidence\"\nname = \"synthetic\"\n",
    );
    expect(&run(&w), CheckId::Lineage, "evidence-without-lineage-audit");
    let mut w = honest_world();
    w.add(
        "data/corpora/a.toml",
        "role = \"evidence\"\nlineage_audit = \"synthetic\"\n",
    );
    expect(
        &run(&w),
        CheckId::Lineage,
        "lineage-audit-not-readable-at-m0",
    );
    let mut w = honest_world();
    w.add("data/corpora/a.toml", "name = \"unmarked\"\n");
    assert!(run(&w).passed(CheckId::Lineage));
}

/// Checks (7) and (8) read the role from the TOML root table: a nested array before `role`, or a quoted `role` key,
/// still marks the file (each is valid TOML setting the root `role`); a `role` inside a table does not.
#[test]
fn oracle_and_evidence_marks_are_read_from_the_parsed_root_table() {
    for text in [
        "matrix = [\n  [1, 2],\n  [3, 4],\n]\nrole = \"oracle\"\ntool = \"synthetic-dft\"\n",
        "\"role\" = \"oracle\"\ntool = \"synthetic-dft\"\n",
    ] {
        let mut w = honest_world();
        w.add("data/oracles/b.toml", text);
        let r = run(&w);
        assert_eq!(
            r.slot(CheckId::Oracle).map(|s| s.cases),
            Some(1),
            "{text:?}"
        );
        expect(&r, CheckId::Oracle, "oracle-field-missing");
    }
    let mut w = honest_world();
    w.add(
        "data/corpora/b.toml",
        "groups = [\n  [\"a\"],\n]\nrole = \"evidence\"\n",
    );
    expect(&run(&w), CheckId::Lineage, "evidence-without-lineage-audit");
    let mut w = honest_world();
    w.add("data/corpora/c.toml", "[meta]\nrole = \"evidence\"\n");
    assert!(run(&w).passed(CheckId::Lineage));
}

// ---- BD-054.07: hooks (9) and (10) ----

struct LiveHook {
    slot: CheckId,
    seen: usize,
    fail: bool,
}

impl RightsHook for LiveHook {
    fn slot(&self) -> CheckId {
        self.slot
    }

    fn visit(&mut self, _item: &HookItem) {
        self.seen += 1;
    }

    fn finish(&mut self) -> HookOutcome {
        HookOutcome::Live(if self.fail {
            vec![Finding::new(
                self.slot,
                "no-rights-record",
                "x",
                "a RightsRecord",
                "none",
            )]
        } else {
            Vec::new()
        })
    }
}

#[test]
fn hooks_are_never_passed_while_not_live_and_count_once_live() {
    let c = honest_corpus();
    let (status, run9) = run_hook(&mut NotLiveHook::new(CheckId::Rights), &c);
    assert_eq!(status, SlotStatus::NotLive { owner: "BD-550" });
    assert!(
        run9.findings.is_empty() && run9.cases > 0 && run9.notes[0].contains("not live (BD-550)")
    );

    let (mut h9, mut h10) = (
        LiveHook {
            slot: CheckId::Rights,
            seen: 0,
            fail: false,
        },
        LiveHook {
            slot: CheckId::Evidence,
            seen: 0,
            fail: true,
        },
    );
    let r = evaluate(&c, &Config::standard(), &mut [&mut h9, &mut h10]);
    assert!(r.passed(CheckId::Rights) && !r.passed(CheckId::Evidence));
    assert!(h9.seen >= c.packs.len() + c.tracked.as_ref().map_or(0, Vec::len));
    expect(&r, CheckId::Evidence, "no-rights-record");

    let (status, wrong) = run_hook(&mut NotLiveHook::new(CheckId::Tier), &c);
    assert_eq!(status, SlotStatus::Live);
    assert!(wrong.findings.iter().any(|f| f.rule == "hook-slot"));
}

/// `evaluate` reports a hook registered for a slot other than (9)/(10), and a second hook on one slot, as the
/// harness's `hook-slot` finding (lead ruling J7); the correctly registered pair still runs.
#[test]
fn evaluate_reports_misregistered_and_duplicate_hooks() {
    let c = honest_corpus();
    let (mut h9, mut h10, mut stray) = (
        NotLiveHook::new(CheckId::Rights),
        NotLiveHook::new(CheckId::Evidence),
        NotLiveHook::new(CheckId::Tier),
    );
    let r = evaluate(
        &c,
        &Config::standard(),
        &mut [&mut h9, &mut h10, &mut stray],
    );
    expect(&r, CheckId::Harness, "hook-slot");
    assert!(
        r.of(CheckId::Harness)
            .any(|f| f.rule == "hook-slot" && f.subject == "1"),
        "{}",
        r.render_text()
    );

    let (mut h9, mut h9b, mut h10) = (
        NotLiveHook::new(CheckId::Rights),
        NotLiveHook::new(CheckId::Rights),
        NotLiveHook::new(CheckId::Evidence),
    );
    let r = evaluate(&c, &Config::standard(), &mut [&mut h9, &mut h9b, &mut h10]);
    assert!(
        r.of(CheckId::Harness)
            .any(|f| f.rule == "hook-slot" && f.subject == "9"),
        "{}",
        r.render_text()
    );
    assert_eq!(
        r.slot(CheckId::Rights).map(|s| s.status),
        Some(SlotStatus::NotLive { owner: "BD-550" })
    );

    let (mut h9, mut h10) = (
        NotLiveHook::new(CheckId::Rights),
        NotLiveHook::new(CheckId::Evidence),
    );
    assert!(evaluate(&c, &Config::standard(), &mut [&mut h9, &mut h10]).is_ok());
}

// ---- BD-054.08: KILL-DATA-05 ----

/// Listed names, assembled at run time so no tracked path or source line spells one as a path.
fn listed_tokens() -> Vec<String> {
    [
        "ga|ff2",
        "sg|te",
        "Poly|Info",
        "COM|PASS",
        "or|ca",
        "MACE-|OFF23",
        "mace|off23",
        "MACE_|OFF_23",
    ]
    .iter()
    .map(|t| t.replace('|', ""))
    .collect()
}

#[test]
fn kill_data_05_arms() {
    for t in listed_tokens() {
        let mut w = honest_world();
        w.add(&format!("third/{t}.dat"), "synthetic\n");
        let r = run(&w);
        expect(&r, CheckId::KillData05, "listed-name");
        assert!(
            r.of(CheckId::KillData05)
                .all(|f| f.kill() == Some(Kill::Data05)),
            "{t}"
        );
    }
    let mut w = honest_world();
    w.add(
        "crates/demo/src/port.rs",
        format!("// {} GPL-2.0-or-later\n", spdx_marker()),
    );
    expect(&run(&w), CheckId::KillData05, "restricted-spdx");

    let mut w = honest_world();
    w.add("vendor/libx/src/a.c", "int x;\n");
    expect(&run(&w), CheckId::KillData05, "vendored-unlicensed");
    w.add("vendor/libx/LICENCE-RECORD.toml", "spdx = \"GPL-3.0\"\n");
    expect(&run(&w), CheckId::KillData05, "vendored-unlicensed");
    w.add("vendor/libx/LICENCE-RECORD.toml", "spdx = \"MIT\"\n");
    assert!(
        run(&w).passed(CheckId::KillData05),
        "{}",
        run(&w).render_text()
    );

    let mut w = honest_world();
    w.add(
        "docs/delivery/CI.md",
        format!(
            "fetch https://example.invalid/{}.tar.gz\n",
            listed_tokens()[0]
        ),
    );
    expect(&run(&w), CheckId::KillData05, "ci-fetches-listed");

    let bytes = b"synthetic stand-in for a listed artefact".to_vec();
    let mut w = honest_world();
    w.add("assets/params.bin", bytes.clone());
    let c = corpus_of(&w);
    assert!(evaluate_m0(&c).passed(CheckId::KillData05));
    let cfg = Config {
        deny: DenyList::standard().with_digest(b3::hash(&bytes), "synthetic listed artefact"),
    };
    let r = evaluate_with(&c, &cfg);
    expect(&r, CheckId::KillData05, "listed-hash");
}

/// A file directly inside `vendor/` or `third_party/` is vendored source too (lead ruling J3): it needs an
/// allow-listed licence record at the marker directory, fail-closed.
#[test]
fn a_file_directly_inside_a_vendor_marker_needs_a_licence_record() {
    for (file, record) in [
        ("third_party/port.c", "third_party/LICENCE-RECORD.toml"),
        (
            "crates/demo/vendor/shim.rs",
            "crates/demo/vendor/LICENCE-RECORD.toml",
        ),
    ] {
        let marker = record.trim_end_matches("/LICENCE-RECORD.toml");
        let mut w = honest_world();
        w.add(file, "int x;\n");
        let r = run(&w);
        assert!(
            r.of(CheckId::KillData05)
                .any(|f| f.rule == "vendored-unlicensed" && f.subject == marker),
            "{file}\n{}",
            r.render_text()
        );
        w.add(record, "spdx = \"GPL-2.0-only\"\n");
        expect(&run(&w), CheckId::KillData05, "vendored-unlicensed");
        w.add(record, "spdx = \"MIT\"\n");
        let r = run(&w);
        assert!(r.passed(CheckId::KillData05), "{file}\n{}", r.render_text());
    }
}

/// The SPDX specification matches licence identifiers case-insensitively, so a lower- or mixed-case GPL-family id in
/// a header is restricted (KILL-DATA-05); a permissive expression in any case is not.
#[test]
fn restricted_spdx_ids_match_case_insensitively() {
    for id in ["gpl-2.0-only", "Lgpl-2.1-or-later", "agpl-3.0", "gfdl-1.3"] {
        let header = format!("// {} {id}\n", spdx_marker());
        let t = TrackedFile::from_bytes("a/b.rs", header.as_bytes());
        assert_eq!(t.spdx, vec![id.to_owned()], "{id}");
        let mut w = honest_world();
        w.add("crates/demo/src/port.rs", header);
        expect(&run(&w), CheckId::KillData05, "restricted-spdx");
    }
    let t = TrackedFile::from_bytes(
        "a/b.rs",
        format!("// {} mit OR Apache-2.0\n", spdx_marker()).as_bytes(),
    );
    assert!(t.spdx.is_empty(), "{:?}", t.spdx);
}

fn git_in(dir: &std::path::Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The loader reads staged bytes whenever git gives the listing (not only when a digest set needs hashing), keyed by
/// paths relative to the workspace root even when the root is a subdirectory of the repository: a restricted SPDX
/// header that is staged but edited out of the working tree is still found (KILL-DATA-05).
#[test]
fn staged_bytes_reach_the_spdx_arm_from_a_subdirectory_root() {
    if scratch_git::ran_in_child() {
        return;
    }
    let repo = corpus_support::scratch("git-staged");
    git_in(&repo, &["init", "-q"]);
    let ws = repo.join("ws");
    let w = honest_world();
    for (p, b) in w.files.iter().filter(|(p, _)| !w.untracked.contains(p)) {
        let path = ws.join(p);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, b).expect("write");
    }
    let port = ws.join("crates/demo/src/port.rs");
    std::fs::write(
        &port,
        format!("// {} GPL-3.0-only\nfn f() {{}}\n", spdx_marker()),
    )
    .expect("write");
    git_in(&repo, &["add", "-A"]);
    std::fs::write(&port, "fn f() {}\n").expect("edit working tree");
    let c = load(&ws, &TrackedSource::Git, false).expect("load");
    assert!(
        !c.hashed,
        "no quarantine or deny digest: the loader does not hash"
    );
    assert!(
        c.tracked
            .as_ref()
            .is_some_and(|t| t.iter().any(|f| f.path == "crates/demo/src/port.rs")),
        "root-relative listing"
    );
    let r = evaluate_m0(&c);
    let codes: Vec<String> = r
        .findings
        .iter()
        .map(|f| format!("{}@{}", f.code(), f.subject))
        .collect();
    assert_eq!(
        codes,
        vec![
            "check-corpus-licenses/kill-data-05/restricted-spdx@crates/demo/src/port.rs".to_owned()
        ],
        "{}",
        r.render_text()
    );
}

/// Property (BD-054.08): a listed name is caught under any directory, case, separator or extension; random benign
/// names never are; and a listed artefact renamed to a benign name is still caught by its digest (the hash arm),
/// which the committed (digest-free) deny list cannot do.
#[test]
fn property_kill_data_05_names_survive_renames() {
    let tokens = listed_tokens();
    for seed in 0..CASES {
        let mut rng = Rng(0x0D_A7A0_5000 + seed);
        let t = &tokens[rng.below(tokens.len())];
        let t = if rng.below(2) == 0 {
            t.to_uppercase()
        } else {
            t.to_lowercase()
        };
        let sep = ["-", "_", ".", "/"][rng.below(4)];
        let path = format!(
            "{}/{}{sep}{t}{sep}{}.{}",
            rng.word(6),
            rng.word(6),
            rng.word(6),
            ["dat", "pt", "frcmod", "tsv"][rng.below(4)]
        );
        assert!(names_listed(&path).is_some(), "seed {seed}: {path}");
        let benign = format!("{}/{}-{}.dat", rng.word(6), rng.word(6), rng.word(7));
        assert!(names_listed(&benign).is_none(), "seed {seed}: {benign}");
        let mut w = honest_world();
        w.add(&path, "synthetic\n");
        assert!(
            has(&run(&w), CheckId::KillData05, "listed-name"),
            "seed {seed}"
        );
        let listed =
            format!("synthetic stand-in for a listed artefact, case {seed}\n").into_bytes();
        let cfg = Config {
            deny: DenyList::standard().with_digest(b3::hash(&listed), "synthetic listed artefact"),
        };
        let mut w = honest_world();
        w.add(&benign, listed);
        let c = corpus_of(&w);
        assert!(
            evaluate_m0(&c).passed(CheckId::KillData05),
            "seed {seed}: the name arm alone must miss {benign}"
        );
        let r = evaluate_with(&c, &cfg);
        assert!(
            r.of(CheckId::KillData05)
                .any(|f| f.rule == "listed-hash" && f.subject == benign),
            "seed {seed}: renamed artefact {benign} missed\n{}",
            r.render_text()
        );
    }
}

// ---- BD-054.09: CI pieces ----

#[test]
fn the_kill_table_has_exactly_four_rows() {
    for c in CheckId::ALL {
        let k = ci::kill_for(c, "any-rule");
        let want = match c {
            CheckId::Quarantine | CheckId::ShareAlike | CheckId::FactsCap => Some(Kill::Wedge04),
            CheckId::KillData05 => Some(Kill::Data05),
            CheckId::Rights | CheckId::Evidence => Some(Kill::Data90),
            _ => None,
        };
        assert_eq!(k, want, "{c:?}");
    }
    assert_eq!(
        ci::kill_for(CheckId::Attribution, "blank-citation"),
        Some(Kill::Wedge04)
    );
    assert_eq!(
        ci::kill_for(CheckId::Attribution, "attribution-missing"),
        Some(Kill::Wedge04)
    );
    // An arm that could not run is no breach (lead ruling J5): no kill, whichever check reports it.
    for c in CheckId::ALL {
        for rule in [
            "git-unavailable",
            "tracked-file-unreadable",
            "tracked-not-hashed",
        ] {
            assert_eq!(ci::kill_for(c, rule), None, "{c:?} {rule}");
        }
    }
}

#[test]
fn ci_record_rejects_workflows_and_checks_triggers() {
    let mut w = honest_world();
    w.add(".github/workflows/ci.yml", "on: push\n");
    expect(&run(&w), CheckId::CiRecord, "github-workflow");

    let full = "- `cargo xtask check-corpus-licenses` on every change under data/\n\
                - `cargo xtask check-corpus-licenses` on every merge\n\
                - `cargo xtask check-corpus-licenses` before every fchem-pack seal\n";
    let mut w = honest_world();
    w.add("docs/delivery/CI.md", full);
    assert!(run(&w).passed(CheckId::CiRecord));
    w.add(
        "docs/delivery/CI.md",
        full.lines().take(2).collect::<Vec<_>>().join("\n"),
    );
    expect(&run(&w), CheckId::CiRecord, "ci-trigger-missing");
}

#[test]
fn a_seal_receipt_is_accepted_only_green_and_bound_to_the_same_corpus() {
    let c = honest_corpus();
    let r = evaluate_m0(&c);
    let receipt = ci::receipt_text(&r);
    assert!(receipt.contains("not_live\t9,10,ci-record"), "{receipt}");
    for slots in [
        "-",
        "9",
        "10",
        "ci-record",
        "9,10",
        "9,ci-record",
        "10,ci-record",
    ] {
        let valid = receipt.replace("9,10,ci-record", slots);
        assert_eq!(ci::verify_receipt(&valid, &c.digest), Ok(()), "{slots}");
    }
    for slots in [
        "8",
        "unknown",
        "9,9",
        "10,9",
        "9,",
        "9,,10",
        " 9",
        "10 ",
        "-,ci-record",
    ] {
        let bad = receipt.replace("9,10,ci-record", slots);
        assert!(ci::verify_receipt(&bad, &c.digest).is_err(), "{slots:?}");
    }
    assert_eq!(ci::verify_receipt(&receipt, &c.digest), Ok(()));
    for bad in [
        receipt.replace("findings\t0", "findings\t9"),
        receipt.replace("findings\t0", "findings\tfalse"),
        receipt.replace("findings\t0\n", ""),
        receipt.replace("verdict\tPASS", "verdict\tFAIL\nverdict\tPASS"),
        receipt.replace("corpus\t", "corpus\tinvalid\ncorpus\t"),
        receipt.replace("not_live\t9,10,ci-record\n", ""),
        receipt.replace("not_live\t9,10,ci-record", "not_live\t"),
        format!("{receipt}unknown\tvalue\n"),
        format!("{receipt}garbage\n"),
    ] {
        assert!(ci::verify_receipt(&bad, &c.digest).is_err(), "{bad:?}");
    }
    let mut w = honest_world();
    w.add_pack(&spec("fchem-tg-new", "T-OPEN", CC_BY, POLYMETRIX_CITATION));
    let moved = corpus_of(&w);
    assert_ne!(moved.digest, c.digest);
    assert!(ci::verify_receipt(&receipt, &moved.digest).is_err());
    let mut bad = honest_world();
    bad.add_pack(&spec("fchem-tg-blank", "T-OPEN", CC_BY, ""));
    let bad_c = corpus_of(&bad);
    let red = ci::receipt_text(&evaluate_m0(&bad_c));
    assert!(
        ci::verify_receipt(&red, &bad_c.digest)
            .unwrap_err()
            .contains("FAIL")
    );
    assert!(ci::verify_receipt("garbage", &c.digest).is_err());
}

#[test]
fn tracked_file_helpers_keep_digests_and_spdx() {
    let t = TrackedFile::from_bytes("a/b.rs", format!("{} LGPL-2.1\n", spdx_marker()).as_bytes());
    assert_eq!(t.spdx, vec!["LGPL-2.1".to_owned()]);
    assert!(TrackedFile::path_only("x").digests.is_empty());
}
