//! BD-053.03: the NL-02 (pack-id grammar), NL-03 (no FrankenSim-tree target) and NL-04 (licence allow-list, a tier on
//! every pack) checks, pack side.
//!
//! Green does NOT prove: `xtask check-corpus-licenses` or G-DATA-06 (BD-054); `xtask check-substrate`'s shared-tree
//! path guard (NL-03's CI arm, BD-019); that a licence string is what its source actually grants (the map's two
//! curators decide that); or that no other writer bypasses `place`.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::{check_place, emit};
use fchem_packs::licence::LicenseTier;
use fchem_packs::licence::map::LicenceMap;
use fchem_packs::lint::nl04::{Restricted, restricted};
use fchem_packs::lint::{Defect, Registry, RuleId, Subject};
use fchem_packs::pack::{COMPOSITE_FILE, PackId};
use std::time::Instant;
use support::{
    CASES, Line, Rng, arm_line, b3, case_seed, defects, emit as emit_log, json_str, lint_all,
    master_seed, material, measured, request, simple_pack, workspace,
};

/// The id grammar written out independently of `PackId::parse`: `fchem-<family>-<slug>[-r<n>]`, ASCII
/// `[A-Za-z0-9._-]`, at most 128 bytes, the family lower-case alphanumeric, the slug non-empty once a trailing
/// `-r<n>` revision (n ≥ 1, no leading zero) is taken off.
fn in_grammar(id: &str) -> bool {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-');
    if id.len() > 128 || !id.bytes().all(allowed) {
        return false;
    }
    let Some(rest) = id.strip_prefix("fchem-") else {
        return false;
    };
    let Some(dash) = rest.find('-') else {
        return false;
    };
    let family = &rest[..dash];
    if family.is_empty()
        || !family
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return false;
    }
    let mut base = id;
    if let Some(at) = id.rfind("-r") {
        let n = &id[at + 2..];
        if !n.is_empty()
            && !n.starts_with('0')
            && n.bytes().all(|b| b.is_ascii_digit())
            && n.parse::<u32>().is_ok_and(|v| v >= 1)
        {
            base = &id[..at];
        }
    }
    let base_rest = &base["fchem-".len().min(base.len())..];
    match base_rest.split_once('-') {
        Some((_, slug)) => !slug.is_empty(),
        None => false,
    }
}

fn nl02(id: &str) -> Vec<Defect> {
    let mut s = Subject::from_files(
        &simple_pack("fchem-material-base", "1", LicenseTier::OpenRedistributable).files,
        None,
    );
    s.pack_id = id.to_owned();
    Registry::standard()
        .select(&["NL-02"])
        .expect("NL-02")
        .run(&s)
        .findings
        .iter()
        .map(|f| f.defect)
        .collect()
}

#[test]
fn nl02_unit_pack_id_cases() {
    let started = Instant::now();
    let base = "fchem-material-";
    let at_128 = format!("{base}{}", "a".repeat(128 - base.len()));
    let at_129 = format!("{base}{}", "a".repeat(129 - base.len()));
    assert_eq!(at_128.len(), 128);
    let cases: [(&str, &str, bool); 9] = [
        ("128-byte", &at_128, true),
        ("129-byte", &at_129, false),
        ("non-ascii", "fchem-material-quartz\u{e9}", false),
        ("seed", "seed-v1-quartz", false),
        ("no-fchem-prefix", "chem-material-quartz", false),
        ("revision", "fchem-material-quartz-r2", true),
        ("empty-slug", "fchem-material-r2", false),
        ("upper-family", "fchem-Material-quartz", false),
        ("honest", "fchem-material-quartz", true),
    ];
    let mut lines = Vec::new();
    for (name, id, ok) in cases {
        let found = nl02(id);
        assert_eq!(found.is_empty(), ok, "{name} {id:?}: {found:?}");
        assert_eq!(in_grammar(id), ok, "oracle disagrees on {name}");
        let mut line = Line::check("BD-053.03", "lint/nl-02", started)
            .input("pack_id", b3(id.as_bytes()))
            .extra("case", json_str(name));
        if !ok {
            line = line.refused(&PackId::parse(id).expect_err(name));
        }
        lines.push(line.render());
    }
    // The emitter cannot be handed a seed-… id at all: the newtype refuses it first.
    assert_eq!(
        PackId::parse("seed-v1-quartz").expect_err("seed").rule,
        Rule::PackId
    );
    emit_log("bd053_03_nl02.jsonl", &lines);
}

fn random_id(rng: &mut Rng) -> String {
    if rng.chance(50) {
        const SLUG: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789._-";
        const FAMILY: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
        let family: String = (0..1 + rng.index(10))
            .map(|_| FAMILY[rng.index(FAMILY.len())] as char)
            .collect();
        let total = 1 + rng.index(140);
        let slug: String = (0..total)
            .map(|_| SLUG[rng.index(SLUG.len())] as char)
            .collect();
        let mut id = format!("fchem-{family}-{slug}");
        if rng.chance(30) {
            id.push_str(&format!("-r{}", rng.below(12)));
        }
        if rng.chance(10) {
            id = id.replacen("fchem-", ["seed-", "Fchem-", "fchem", ""][rng.index(4)], 1);
        }
        id
    } else if rng.chance(50) {
        let bytes: Vec<u8> = (0..rng.index(150)).map(|_| rng.below(256) as u8).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    } else {
        let pieces = [
            "fchem-",
            "material-",
            "\u{e9}",
            "\u{3b1}",
            "-r1",
            "quartz",
            "\u{1f9ea}",
            "x",
        ];
        (0..rng.index(12))
            .map(|_| pieces[rng.index(pieces.len())])
            .collect()
    }
}

/// Property: over seeded ids, half drawn from the grammar (lengths up to and past 128 bytes) and half arbitrary bytes
/// and non-ASCII text, NL-02 accepts exactly the grammar's language.
#[test]
fn nl02_property_accepts_exactly_the_grammar() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0003);
    let (mut accepted, mut refused) = (0u64, 0u64);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        for _ in 0..8 {
            let id = random_id(&mut rng);
            let lint_ok = nl02(&id).is_empty();
            assert_eq!(lint_ok, in_grammar(&id), "seed {seed}: id {id:?}");
            assert_eq!(
                lint_ok,
                PackId::parse(&id).is_ok(),
                "seed {seed}: id {id:?}"
            );
            if lint_ok {
                accepted += 1;
            } else {
                refused += 1;
            }
        }
    }
    assert!(
        accepted > 100 && refused > 100,
        "{accepted} accepted, {refused} refused"
    );
    let line = Line::check("BD-053.03", "lint/nl-02", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .extra("ids", (accepted + refused).to_string())
        .extra("accepted", accepted.to_string())
        .render();
    emit_log("bd053_03_property.jsonl", &[line]);
}

#[test]
fn nl03_unit_frankensim_tree_target_is_refused() {
    let started = Instant::now();
    let pack = simple_pack(
        "fchem-material-target",
        "1",
        LicenseTier::OpenRedistributable,
    );
    let mut lines = Vec::new();
    for target in [
        "frankensim/data/matdb",
        "ws/frankensim/data/matdb/fchem",
        "frankensim/data/matdb/",
    ] {
        let report = lint_all(&Subject::from_files(&pack.files, None).with_target(target.into()));
        assert_eq!(defects(&report), vec![Defect::FrankensimTarget], "{target}");
        assert_eq!(report.findings[0].refusal.rule, Rule::FrankensimTree);
        let refusal = check_place(&pack, std::path::Path::new(target)).expect_err(target);
        assert_eq!(refusal.rule, Rule::FrankensimTree, "{target}");
        lines.push(arm_line(
            "BD-053.03",
            "lint/nl-03",
            &report,
            true,
            target.as_bytes(),
            started,
        ));
    }
    let honest =
        lint_all(&Subject::from_files(&pack.files, None).with_target("ws/data/chemdb".into()));
    lines.push(arm_line(
        "BD-053.03",
        "lint/nl-03",
        &honest,
        false,
        b"ws/data/chemdb",
        started,
    ));
    emit_log("bd053_03_nl03.jsonl", &lines);
}

#[test]
fn nl04_unit_restricted_licences_tagged_t_open_are_refused() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let cases: [(&str, LicenseTier, bool); 9] = [
        ("CC-BY-NC-ND-4.0", LicenseTier::OpenRedistributable, false),
        // The name NIST gives each SRD product ("NIST Standard Reference Database 69": the Chemistry WebBook).
        (
            "NIST Standard Reference Database 69",
            LicenseTier::OpenRedistributable,
            false,
        ),
        ("CC BY-NC 4.0", LicenseTier::AttributedFactsBounded, false),
        (
            "Creative Commons Attribution-NoDerivatives 4.0",
            LicenseTier::OpenRedistributable,
            false,
        ),
        (
            "NIST SRD 69 terms of use",
            LicenseTier::OpenRedistributable,
            false,
        ),
        (
            "NIST Standard Reference Data terms",
            LicenseTier::OpenRedistributable,
            false,
        ),
        (
            "NIST SRD 69 terms of use",
            LicenseTier::AttributedFactsBounded,
            true,
        ),
        ("CC-BY-4.0", LicenseTier::OpenRedistributable, true),
        (
            "Creative Commons Attribution 4.0 International (CC BY 4.0)",
            LicenseTier::OpenRedistributable,
            true,
        ),
    ];
    for (i, (licence, tier, ok)) in cases.into_iter().enumerate() {
        let id = format!("fchem-material-lic{i}");
        let req = request(
            &id,
            material(
                &id,
                "licence fixture",
                licence,
                &[support::Scalar::new("density", "1", "kg/m3")],
            ),
            measured(2),
            tier,
        );
        let built = emit(&req);
        assert_eq!(built.is_ok(), ok, "{licence} as {tier}: {built:?}");
        let line = Line::check("BD-053.03", "lint/nl-04", started)
            .input("licence", b3(licence.as_bytes()))
            .extra("tier", json_str(&tier.to_string()));
        lines.push(match built {
            Ok(pack) => {
                assert!(!lint_all(&Subject::from_files(&pack.files, None)).blocked());
                line.render()
            }
            Err(refusal) => {
                assert_eq!(refusal.rule, Rule::LicenceAllowList, "{licence}: {refusal}");
                line.refused(&refusal).render()
            }
        });
    }
    // The classifier: NC/ND only in T-QUARANTINE, NIST SRD never T-OPEN.
    assert_eq!(
        restricted("CC-BY-NC-ND-4.0"),
        vec![Restricted::NonCommercial, Restricted::NoDerivatives]
    );
    assert!(
        restricted("CC-BY-NC-ND-4.0")
            .iter()
            .all(|r| r.admits(LicenseTier::QuarantinedNoRedistribute))
    );
    assert!(!Restricted::NistSrd.admits(LicenseTier::OpenRedistributable));
    assert!(restricted("CC-BY-4.0").is_empty());
    assert_eq!(
        restricted("NIST Standard Reference Database Number 69"),
        vec![Restricted::NistSrd]
    );
    assert!(restricted("Attributed-Numerical-Facts-Only-No-Source-Document-License").is_empty());
    emit_log("bd053_03_nl04.jsonl", &lines);
}

/// §33.3's per-pack downgrades against the committed licence map, both ways: a pack under a row that proposes T-OPEN
/// only "with jurisdiction recorded; else T-FACTS" (US Government, NASA NTRS), and a pack whose citation names SRD or
/// SRM terms (lead ruling R1: under any licence string, the `NIST-Public-Information-Attribution-Requested` row being
/// one instance), are T-FACTS, so a declared T-FACTS passes and a declared T-OPEN is refused (with an SRD/SRM
/// citation also by the declared-tier arm); outside those cases the map's tier stands (a T-FACTS NIST pack with no
/// SRD/SRM citation is refused). Each pack is emitted as T-FACTS and the declared tier set on the read subject, so the
/// map comparison runs even where `emit`'s own lint refuses the declared tier first.
#[test]
fn nl04_unit_section_33_3_downgrades_accept_t_facts_and_refuse_t_open() {
    let started = Instant::now();
    let map =
        LicenceMap::load(&workspace().join("data/chemreg/licence-map.toml")).expect("licence map");
    let mapped = Registry::with_licence_map(map);
    let us = "Work-of-the-US-Government-Public-Use-Permitted";
    let ntrs = "NASA-NTRS-GOV_PUBLIC_USE_PERMITTED";
    let nist = "NIST-Public-Information-Attribution-Requested";
    let plain = "Smith et al., J. Chem. Eng. Data 12 (1967) 34";
    let srd = "NIST SRD 69, NIST Chemistry WebBook";
    let srm = "Certificate of Analysis, Standard Reference Material 710a";
    let facts = LicenseTier::AttributedFactsBounded;
    let open = LicenseTier::OpenRedistributable;
    let disagrees: &[Defect] = &[Defect::TierDisagreesWithMap];
    let srd_open: &[Defect] = &[Defect::RestrictedLicence, Defect::TierDisagreesWithMap];
    let cases: [(&str, &str, LicenseTier, &[Defect]); 11] = [
        (us, plain, facts, &[]),
        (us, plain, open, disagrees),
        (ntrs, plain, facts, &[]),
        (ntrs, plain, open, disagrees),
        (nist, srd, facts, &[]),
        (nist, srd, open, srd_open),
        (nist, srm, facts, &[]),
        (nist, srm, open, srd_open),
        // Not a downgrade case: the map's T-OPEN stands.
        (nist, plain, open, &[]),
        (nist, plain, facts, disagrees),
        // Lead ruling R1: an SRD citation is T-FACTS under any licence string. Before R1 this pack was refused (only
        // the NIST-Public row downgraded, and CC-BY-4.0's T-OPEN was refused by xtask's SRD arm: no admissible tier).
        ("CC-BY-4.0", srd, facts, &[]),
    ];
    let mut lines = Vec::new();
    for (i, (licence, citation, tier, expected)) in cases.into_iter().enumerate() {
        let id = format!("fchem-material-dg{i}");
        let pack = emit(&request(
            &id,
            material(
                &id,
                citation,
                licence,
                &[support::Scalar::new("density", "1", "kg/m3")],
            ),
            measured(3),
            facts,
        ))
        .unwrap_or_else(|r| panic!("{licence} / {citation} as T-FACTS emits: {r}"));
        let mut subject = Subject::from_files(&pack.files, None);
        subject.rights.as_mut().expect("rights_ext").tier = tier;
        let report = mapped.run(&subject);
        assert_eq!(
            report
                .for_rule(RuleId::Nl04)
                .map(|f| f.defect)
                .collect::<Vec<_>>(),
            expected,
            "{licence} / {citation} as {tier}: {report:#?}"
        );
        assert_eq!(
            report.blocked(),
            !expected.is_empty(),
            "{licence} / {citation} as {tier}"
        );
        lines.push(arm_line(
            "BD-053.03",
            "lint/nl-04",
            &report,
            !expected.is_empty(),
            &pack.files[COMPOSITE_FILE],
            started,
        ));
    }
    emit_log("bd053_03_nl04_downgrade.jsonl", &lines);
}

/// Lead ruling R1, §33.3 "NIST SRD, incl. TRC ThermoML | Never T-OPEN (DR-X2-12). T-FACTS or T-QUARANTINE until
/// OPEN-DATA-01 resolves", whatever the licence string: a pack citing SRD or SRM terms under an applied T-OPEN or
/// share-alike row is T-FACTS. Declared T-FACTS passes; declared T-OPEN or T-SHAREALIKE is refused by the map
/// comparison and by the declared-tier arm, and with no map by the declared-tier arm alone (so `emit`, which lints
/// without a map, refuses it too). Controls: the same rows with a plain citation keep the map's tier. The committed
/// map has no share-alike row, so one is added with two curators.
#[test]
fn nl04_unit_srd_srm_citations_are_t_facts_under_any_open_or_share_alike_row() {
    let started = Instant::now();
    let committed = std::fs::read_to_string(workspace().join("data/chemreg/licence-map.toml"))
        .expect("licence map");
    let sa = "CC-BY-SA-4.0";
    let text = format!(
        "{committed}\n[[row]]\nlicence = \"{sa}\"\npacks = 0\nproposed_tier = \"T-SHAREALIKE\"\n\
         conditions = \"share-alike: its own partition and seal\"\nattributions = [\n  \
         {{ curator = \"curator-a\", date = \"2026-12-01\", rationale = \"fixture\" }},\n  \
         {{ curator = \"curator-b\", date = \"2026-12-01\", rationale = \"fixture\" }},\n]\n"
    );
    let map = LicenceMap::parse(&text).expect("the committed map with a share-alike row");
    assert_eq!(map.resolve(sa).tier, LicenseTier::ShareAlikeIsolated);
    let mapped = Registry::with_licence_map(map);
    let unmapped = Registry::standard();
    let unmarked = "NIST-Unmarked-Public-Information-With-Attribution";
    let srm = "NIST SRM 1475";
    let plain = "Smith et al., J. Chem. Eng. Data 12 (1967) 34";
    let facts = LicenseTier::AttributedFactsBounded;
    let open = LicenseTier::OpenRedistributable;
    let share = LicenseTier::ShareAlikeIsolated;
    let both: &[Defect] = &[Defect::RestrictedLicence, Defect::TierDisagreesWithMap];
    let srd_arm: &[Defect] = &[Defect::RestrictedLicence];
    let disagrees: &[Defect] = &[Defect::TierDisagreesWithMap];
    // (licence, citation, declared tier, NL-04 with the map, NL-04 without a map)
    type Case<'a> = (&'a str, &'a str, LicenseTier, &'a [Defect], &'a [Defect]);
    let cases: [Case<'_>; 11] = [
        ("CC-BY-4.0", srm, facts, &[], &[]),
        ("CC-BY-4.0", srm, open, both, srd_arm),
        (unmarked, srm, facts, &[], &[]),
        (unmarked, srm, open, both, srd_arm),
        (sa, srm, facts, &[], &[]),
        (sa, srm, share, both, srd_arm),
        // Controls: no SRD/SRM term, the map's tier stands.
        ("CC-BY-4.0", plain, open, &[], &[]),
        ("CC-BY-4.0", plain, facts, disagrees, &[]),
        (unmarked, plain, open, &[], &[]),
        (sa, plain, share, &[], &[]),
        (sa, plain, facts, disagrees, &[]),
    ];
    let mut lines = Vec::new();
    for (i, (licence, citation, tier, with_map, without_map)) in cases.into_iter().enumerate() {
        let id = format!("fchem-material-srd{i}");
        let req = |t| {
            request(
                &id,
                material(
                    &id,
                    citation,
                    licence,
                    &[support::Scalar::new("density", "1", "kg/m3")],
                ),
                measured(3),
                t,
            )
        };
        let pack = emit(&req(facts))
            .unwrap_or_else(|r| panic!("{licence} / {citation} as T-FACTS emits: {r}"));
        let mut subject = Subject::from_files(&pack.files, None);
        subject.rights.as_mut().expect("rights_ext").tier = tier;
        let ctx = format!("{licence} / {citation} as {tier}");
        for (registry, expected, which) in [
            (&mapped, with_map, "with the map"),
            (&unmapped, without_map, "without a map"),
        ] {
            let report = registry.run(&subject);
            let nl04: Vec<_> = report.for_rule(RuleId::Nl04).collect();
            assert_eq!(
                nl04.iter().map(|f| f.defect).collect::<Vec<_>>(),
                expected,
                "{ctx} {which}: {report:#?}"
            );
            for f in nl04
                .iter()
                .filter(|f| f.defect == Defect::RestrictedLicence)
            {
                let text = f.refusal.to_string();
                assert!(
                    text.contains("DR-X2-12") && text.contains(citation),
                    "{ctx}: {text}"
                );
            }
            assert_eq!(report.blocked(), !expected.is_empty(), "{ctx} {which}");
            lines.push(arm_line(
                "BD-053.03",
                "lint/nl-04/srd-citation",
                &report,
                !expected.is_empty(),
                ctx.as_bytes(),
                started,
            ));
        }
        // `emit` lints without a map: it refuses exactly the declared-tier arm's cases.
        match emit(&req(tier)) {
            Ok(_) => assert!(without_map.is_empty(), "{ctx}: emit accepted"),
            Err(r) => {
                assert!(!without_map.is_empty(), "{ctx}: emit refused: {r}");
                assert_eq!(r.rule, Rule::LicenceAllowList, "{ctx}: {r}");
            }
        }
    }
    emit_log("bd053_03_nl04_srd_citation.jsonl", &lines);
}

#[test]
fn nl04_unit_missing_tier_and_tier_against_the_licence_map_are_refused() {
    let started = Instant::now();
    let pack = simple_pack(
        "fchem-material-tiered",
        "1",
        LicenseTier::OpenRedistributable,
    );
    // No rights_ext: no tier on the pack.
    let mut files = pack.files.clone();
    files.remove("rights_ext.tsv");
    let report = Registry::standard()
        .select(&["NL-04"])
        .expect("NL-04")
        .run(&Subject::from_files(&files, None));
    assert_eq!(defects(&report), vec![Defect::NoTier]);
    let mut lines = vec![arm_line(
        "BD-053.03",
        "lint/nl-04",
        &report,
        true,
        &files[COMPOSITE_FILE],
        started,
    )];
    // Against the committed licence map: CC-BY-4.0 resolves to T-OPEN.
    let map =
        LicenceMap::load(&workspace().join("data/chemreg/licence-map.toml")).expect("licence map");
    let mapped = Registry::with_licence_map(map.clone());
    let honest = mapped.run(&Subject::from_files(&pack.files, None));
    lines.push(arm_line(
        "BD-053.03",
        "lint/nl-04",
        &honest,
        false,
        &pack.files[COMPOSITE_FILE],
        started,
    ));
    let facts = simple_pack(
        "fchem-material-facts",
        "1",
        LicenseTier::AttributedFactsBounded,
    );
    let wrong = mapped.run(&Subject::from_files(&facts.files, None));
    assert_eq!(
        wrong
            .for_rule(RuleId::Nl04)
            .map(|f| f.defect)
            .collect::<Vec<_>>(),
        vec![Defect::TierDisagreesWithMap]
    );
    lines.push(arm_line(
        "BD-053.03",
        "lint/nl-04",
        &wrong,
        true,
        &facts.files[COMPOSITE_FILE],
        started,
    ));
    emit_log("bd053_03_nl04_map.jsonl", &lines);
}
