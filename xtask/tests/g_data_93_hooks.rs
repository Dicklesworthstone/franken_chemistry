#![forbid(unsafe_code)]
//! BD-550.08 & BD-550.09 (`xtask` arms): Live `check-corpus-licenses` checks (9) and (10),
//! KILL-DATA-90 mapping, G-DATA-93 arms (a), (b), (e)/PD-446, and (h) in `xtask`, plus the
//! 256-case std-only seeded payload-rename property test proving renaming never hides a payload.

use std::collections::BTreeMap;
use std::time::Instant;

use xtask::check_corpus_licenses::check09_10_hooks::{
    DeclaredUse, EvidenceSample, LiveRightsContext, ParsedProvisional, ParsedRightsRecord,
    PublishedArtefact,
};
use xtask::check_corpus_licenses::corpus::{Corpus, TrackedSource, load};
use xtask::check_corpus_licenses::{CheckId, Config, Kill, SlotStatus, evaluate_live};
use xtask::journey::b3;
use xtask::journey::run_log::RunLine;

fn root() -> std::path::PathBuf {
    xtask::check_corpus_licenses::cli::default_root()
}

fn minimal_record_toml(subject_id: &str, basis_kind: &str, grant_block: &str) -> String {
    format!(
        "id = \"b3:{}\"\n\
         schema = \"fchem.rights-record.v1\"\n\
         subject_kind = \"source\"\n\
         subject_id = \"{subject_id}\"\n\
         basis_kind = \"{basis_kind}\"\n\
         basis_primary = \"CC-BY-4.0\"\n\
         basis_secondary = \"b3:{}\"\n\
         jurisdiction = [\"GLOBAL\"]\n\
         expiry = \"\"\n\
         attribution_notice = \"\"\n\
         attribution_url = \"\"\n\
         inherits_from = []\n\
         evidence = [\"b3:{}\"]\n\
         rationale = \"synthetic hook test\"\n\
         signed_by = [\"curator-a\", \"curator-b\"]\n\
         {grant_block}",
        "1".repeat(64),
        "2".repeat(64),
        "3".repeat(64)
    )
}

#[test]
fn real_workspace_runs_checks_9_and_10_live_and_passes() {
    let ws = root();
    // Use an explicit empty tracked listing so this test runs cleanly even on git-less rch workers!
    let corpus = load(&ws, &TrackedSource::Listing(String::new()), false).expect("load workspace");
    let rights = LiveRightsContext::from_workspace(&ws).expect("load data/chemreg/rights/");
    assert!(
        rights.records.len() >= 30,
        "expected >= 30 loaded BD-013 RightsRecords, found {}",
        rights.records.len()
    );
    let report = evaluate_live(&corpus, &Config::standard(), &rights);
    assert_eq!(report.slot(CheckId::Rights).map(|s| s.status), Some(SlotStatus::Live));
    assert_eq!(report.slot(CheckId::Evidence).map(|s| s.status), Some(SlotStatus::Live));
    assert!(report.passed(CheckId::Rights), "{}", report.render_text());
    assert!(report.passed(CheckId::Evidence), "{}", report.render_text());
}

#[test]
fn checks_9_and_10_planted_breaches_fire_kill_data_90_with_verbatim_51_1_response() {
    let started = Instant::now();
    let expected_response = "Sev-0: stop, revoke and purge the artefact, rotate the seal, notify the owner; the affected source's grants freeze to deny-all until counsel re-signs";
    assert_eq!(Kill::Data90.id(), "KILL-DATA-90");
    assert_eq!(Kill::Data90.response(), expected_response);

    let mut c = Corpus::empty();
    c.set_map_text(
        &std::fs::read_to_string(root().join("data/chemreg/licence-map.toml")).expect("map"),
    );
    c.set_register_text(
        &std::fs::read_to_string(root().join("data/chemreg/source-register.toml")).expect("reg"),
    );

    // 1. Check (9): missing record on source & ungranted CI use & frozen source & arm (h) Obtain on Unknown!
    let mut ctx = LiveRightsContext::from_workspace(&root()).expect("load rights");
    // Drop one source's record to simulate missing RightsRecord breach.
    ctx.records.remove("polymetrix-cgtd");
    // Planted arm (b): NC-ND record served to commercial CI Compute request (L20).
    ctx.declared_uses.push(DeclaredUse {
        artefact_id: "seed-v1-cc-by-nc-nd-4.0".to_owned(),
        purpose: "Compute".to_owned(),
        commercial: true,
        internal: true,
        named_scope: None,
        as_of: "2026-12-05".to_owned(),
    });
    // Planted arm (h): Fetch-at-test of Unknown-basis NIST SRD / ThermoML refusing on Obtain!
    ctx.declared_uses.push(DeclaredUse {
        artefact_id: "nist-srd".to_owned(),
        purpose: "Obtain".to_owned(),
        commercial: false,
        internal: true,
        named_scope: None,
        as_of: "2026-12-05".to_owned(),
    });
    // Planted freeze-latch breach: frozen CC-BY source must fail check (9) even though it has grants!
    ctx.frozen_sources.insert("freesolv".to_owned());
    ctx.declared_uses.push(DeclaredUse {
        artefact_id: "freesolv".to_owned(),
        purpose: "Compute".to_owned(),
        commercial: false,
        internal: true,
        named_scope: None,
        as_of: "2026-12-05".to_owned(),
    });

    // 2. Check (10): Planted arm (a) — payload byte copied into a CI log!
    let secret = b"PRIVATE-LAB-SECRET-ROW-XYZ-2026-001\n".to_vec();
    ctx.evidence_samples.push(EvidenceSample {
        payload_id: "jb_tack_01".to_owned(),
        digest: b3::hash(&secret),
        bytes: secret,
    });
    ctx.published_artefacts.push(PublishedArtefact {
        path: "ci-logs/validate-run.jsonl".to_owned(),
        bytes: b"{\"stage\":\"validate\",\"leak\":\"SECRET-ROW-XYZ-2026\"}\n".to_vec(),
    });

    let report = evaluate_live(&c, &Config::standard(), &ctx);
    assert!(!report.passed(CheckId::Rights));
    assert!(!report.passed(CheckId::Evidence));

    let f9: Vec<_> = report.of(CheckId::Rights).collect();
    assert!(f9.iter().any(|f| f.rule == "no-rights-record" && f.subject == "polymetrix-cgtd"));
    assert!(f9.iter().any(|f| f.rule == "ungranted-purpose" && f.subject == "seed-v1-cc-by-nc-nd-4.0"));
    assert!(
        f9.iter().any(|f| f.rule == "ungranted-purpose"
            && f.subject == "nist-srd"
            && f.observed.contains("Obtain")),
        "arm (h) must name Obtain"
    );
    assert!(f9.iter().any(|f| f.rule == "frozen-source" && f.subject == "freesolv"));
    assert!(f9.iter().all(|f| f.kill() == Some(Kill::Data90)));

    let f10: Vec<_> = report.of(CheckId::Evidence).collect();
    assert!(f10.iter().any(|f| f.rule == "evidence-payload-bytes-leak" && f.subject == "ci-logs/validate-run.jsonl"));
    // Never print leaked payload bytes in the finding!
    assert!(f10.iter().all(|f| !f.observed.contains("SECRET-ROW")));
    assert!(f10.iter().all(|f| f.kill() == Some(Kill::Data90)));

    let log_line = RunLine::check("BD-550.08", "check-corpus-licenses/9-10/kill-data-90", started)
        .input("corpus", b3::digest(&c.digest))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log");
    assert!(log_line.contains("\"bead\":\"BD-550.08\""));
}

/// BD-550.08 property (std-only 256-case seeded PRNG loop): renaming a published artefact, log,
/// or bundle NEVER hides a restricted `evidence/` payload from check (10).
#[test]
fn property_check_10_renaming_never_hides_evidence_payload_256_seeded_cases() {
    let master_seed: u64 = 0x0550_0008_0010;
    let mut state = master_seed;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };

    let mut base_corpus = Corpus::empty();
    base_corpus.set_map_text(
        &std::fs::read_to_string(root().join("data/chemreg/licence-map.toml")).expect("map"),
    );
    base_corpus.set_register_text("schema = \"fchem.source-register.v1\"\n");

    let mut records = BTreeMap::new();
    let rec = ParsedRightsRecord::parse_toml(&minimal_record_toml("ok-src", "licence", "")).unwrap();
    records.insert("ok-src".to_owned(), rec);

    for case in 0..256u64 {
        let r = next_u64();
        let mut payload = vec![0u8; 32];
        for (i, b) in payload.iter_mut().enumerate() {
            *b = ((r.rotate_left((i as u32) * 5) ^ (case.wrapping_mul(31))) & 0xFF) as u8;
        }
        let renamed_path = format!(
            "published/dir_{:04x}/benign_file_{:08x}.{}",
            r & 0xFFFF,
            (r >> 16) & 0xFFFF_FFFF,
            ["log", "json", "bin", "tar"][(r as usize) % 4]
        );
        let mut published = b"header: clean summary\n".to_vec();
        // Embed an 8-byte (or full) slice into the renamed artefact.
        if case.is_multiple_of(2) {
            published = payload.clone();
        } else {
            let off = ((r >> 48) as usize) % 24;
            published.extend_from_slice(&payload[off..off + 8]);
            published.extend_from_slice(b"\nfooter\n");
        }
        let ctx = LiveRightsContext {
            records: records.clone(),
            record_errors: Vec::new(),
            frozen_sources: Default::default(),
            declared_uses: Vec::new(),
            evidence_samples: vec![EvidenceSample {
                payload_id: format!("ev_{case}"),
                digest: b3::hash(&payload),
                bytes: payload,
            }],
            published_artefacts: vec![PublishedArtefact {
                path: renamed_path.clone(),
                bytes: published,
            }],
        };
        let rep = evaluate_live(&base_corpus, &Config::standard(), &ctx);
        assert!(
            !rep.passed(CheckId::Evidence)
                && rep
                    .of(CheckId::Evidence)
                    .any(|f| f.subject == renamed_path && f.kill() == Some(Kill::Data90)),
            "seed={master_seed:#x} case={case} path={renamed_path}: renamed payload escaped check (10)!"
        );
    }
}

#[test]
fn pass1_hardening_duplicate_subject_transitive_freeze_and_lineage() {
    // 1. Parser rejects invalid id, basis_kind, bad date, duplicate [[grant]].
    let bad_id = minimal_record_toml("s", "licence", "").replace(&"1".repeat(64), "not-hex");
    assert!(ParsedRightsRecord::parse_toml(&bad_id).is_err());
    assert!(ParsedRightsRecord::parse_toml(&minimal_record_toml("s", "invented", "")).is_err());
    let bad_exp = minimal_record_toml("s", "licence", "").replace("expiry = \"\"", "expiry = \"2026-9-1\"");
    assert!(ParsedRightsRecord::parse_toml(&bad_exp).is_err());
    let dup_grant = minimal_record_toml(
        "s",
        "licence",
        "[[grant]]\npurpose = \"Compute\"\nallowed = true\nscope = \"AnyUse\"\nconjoined_scopes = []\nconditions = []\n\
         [[grant]]\npurpose = \"Compute\"\nallowed = false\nscope = \"AnyUse\"\nconjoined_scopes = []\nconditions = []\n",
    );
    assert!(ParsedRightsRecord::parse_toml(&dup_grant).is_err());

    // 2. Three duplicate subject_id files poison the subject completely.
    let tmp = std::env::temp_dir().join(format!("fchem_p1_dup_{}", std::process::id()));
    let rdir = tmp.join("data/chemreg/rights");
    let _ = std::fs::create_dir_all(&rdir);
    let rec_toml = minimal_record_toml("dup-src", "licence", "");
    for f in ["a.toml", "b.toml", "c.toml"] {
        std::fs::write(rdir.join(f), &rec_toml).unwrap();
    }
    let loaded = LiveRightsContext::from_workspace(&tmp).unwrap();
    assert!(!loaded.records.contains_key("dup-src"), "3rd duplicate must not survive");
    assert_eq!(loaded.record_errors.len(), 2);

    // 3. Transitive 2-hop freeze & tampered derived child granting ungranted parent purpose.
    let mut base_corpus = Corpus::empty();
    base_corpus.set_map_text(
        &std::fs::read_to_string(root().join("data/chemreg/licence-map.toml")).expect("map"),
    );
    base_corpus.set_register_text("schema = \"fchem.source-register.v1\"\n");

    let gp_id = format!("b3:{}", "a".repeat(64));
    let p_id = format!("b3:{}", "b".repeat(64));
    let gc_id = format!("b3:{}", "c".repeat(64));
    let gp = ParsedRightsRecord::parse_toml(
        &minimal_record_toml(
            "gp",
            "licence",
            "[[grant]]\npurpose = \"Compute\"\nallowed = true\nscope = \"AnyUse\"\nconjoined_scopes = []\nconditions = []\n",
        )
        .replace(&format!("b3:{}", "1".repeat(64)), &gp_id),
    )
    .unwrap();
    let parent = ParsedRightsRecord::parse_toml(
        &minimal_record_toml(
            "parent",
            "contract",
            "[[grant]]\npurpose = \"Compute\"\nallowed = true\nscope = \"AnyUse\"\nconjoined_scopes = []\nconditions = []\n\
             [[grant]]\npurpose = \"Publish\"\nallowed = true\nscope = \"AnyUse\"\nconjoined_scopes = []\nconditions = []\n",
        )
        .replace(&format!("b3:{}", "1".repeat(64)), &p_id)
        .replace("inherits_from = []", &format!("inherits_from = [\"{gp_id}\"]")),
    )
    .unwrap();
    let gc = ParsedRightsRecord::parse_toml(
        &minimal_record_toml(
            "gc",
            "contract",
            "[[grant]]\npurpose = \"Compute\"\nallowed = true\nscope = \"AnyUse\"\nconjoined_scopes = []\nconditions = []\n",
        )
        .replace(&format!("b3:{}", "1".repeat(64)), &gc_id)
        .replace("inherits_from = []", &format!("inherits_from = [\"{p_id}\"]")),
    )
    .unwrap();

    // Tampered child widens to Publish (gp lacks Publish) -> denied by allows_lineage!
    let mut ctx = LiveRightsContext::default();
    ctx.records.insert("gp".to_owned(), gp);
    ctx.records.insert("parent".to_owned(), parent);
    ctx.records.insert("gc".to_owned(), gc);
    ctx.declared_uses.push(DeclaredUse {
        artefact_id: "parent".to_owned(),
        purpose: "Publish".to_owned(),
        commercial: false,
        internal: true,
        named_scope: None,
        as_of: "2026-12-05".to_owned(),
    });
    let rep1 = evaluate_live(&base_corpus, &Config::standard(), &ctx);
    assert!(!rep1.passed(CheckId::Rights));
    assert!(rep1.of(CheckId::Rights).any(|f| f.rule == "ungranted-purpose" && f.kill() == Some(Kill::Data90)));

    // 2-hop frozen grandparent blocks grandchild Compute!
    ctx.declared_uses.clear();
    ctx.frozen_sources.insert("gp".to_owned());
    ctx.declared_uses.push(DeclaredUse {
        artefact_id: "gc".to_owned(),
        purpose: "Compute".to_owned(),
        commercial: false,
        internal: true,
        named_scope: None,
        as_of: "2026-12-05".to_owned(),
    });
    let rep2 = evaluate_live(&base_corpus, &Config::standard(), &ctx);
    assert!(!rep2.passed(CheckId::Rights));
    assert!(rep2.of(CheckId::Rights).any(|f| f.rule == "frozen-source" && f.subject == "gc" && f.kill() == Some(Kill::Data90)));
}

#[test]
fn malformed_limits_cannot_become_a_continuing_grant() {
    let valid = minimal_record_toml(
        "pack",
        "licence",
        "[[grant]]\npurpose = \"Retain\"\nallowed = true\nscope = \"AnyUse\"\n\
         conjoined_scopes = []\nconditions = [\"attribution\"]\n",
    );
    assert!(ParsedRightsRecord::parse_toml(&valid).is_ok());
    for (key, wrong) in [
        ("expiry = \"\"", "expiry = 20260501"),
        ("inherits_from = []", "inherits_from = \"parent\""),
        ("inherits_from = []", "inherits_from = [\"invalid\"]"),
        (
            "conjoined_scopes = []",
            "conjoined_scopes = \"InternalOnly\"",
        ),
        ("conditions = [\"attribution\"]", "conditions = [false]"),
        (
            "conditions = [\"attribution\"]",
            "conditions = [\"expires:2025-04-01\"]",
        ),
    ] {
        let changed = valid.replace(key, wrong);
        assert!(ParsedRightsRecord::parse_toml(&changed).is_err(), "{wrong}");
    }
}

#[test]
fn frozen_populated_pack_blocks_without_declared_use_while_locator_only_source_passes() {
    let ws = root();
    let corpus = load(&ws, &TrackedSource::Listing(String::new()), false).unwrap();
    let mut rights = LiveRightsContext::from_workspace(&ws).unwrap();
    let pack = "fchem-pcm-ma11101896";
    assert!(rights.declared_uses.is_empty());
    assert!(corpus.packs.iter().any(|p| p.dir_name() == pack));
    assert!(corpus.packs.iter().all(|p| p.dir_name() != "freesolv"));
    assert!(
        corpus
            .register
            .value()
            .unwrap()
            .sources
            .iter()
            .any(|s| s.id == "freesolv")
    );
    let check = |ctx: &LiveRightsContext| evaluate_live(&corpus, &Config::standard(), ctx);
    assert!(check(&rights).passed(CheckId::Rights));

    // A locator alone is not a retained pack. Joining its frozen record is different.
    rights.frozen_sources.insert("freesolv".to_owned());
    assert!(check(&rights).passed(CheckId::Rights));
    let source = rights.records["freesolv"].id.clone();
    let blocked = |ctx: &LiveRightsContext| {
        check(ctx).of(CheckId::Rights).any(|f| {
            f.rule == "frozen-source" && f.subject == pack && f.kill() == Some(Kill::Data90)
        })
    };
    rights
        .records
        .get_mut(pack)
        .unwrap()
        .inherits_from
        .push(source);
    assert!(blocked(&rights));
    rights.records.get_mut(pack).unwrap().inherits_from.clear();
    rights.frozen_sources.insert(pack.to_owned());
    assert!(blocked(&rights));
}

#[test]
fn provisional_retain_is_limited_to_the_named_record() {
    let ws = root();
    let corpus = load(&ws, &TrackedSource::Listing(String::new()), false).unwrap();
    let mut ctx = LiveRightsContext::from_workspace(&ws).unwrap();
    let check = |ctx: &LiveRightsContext| evaluate_live(&corpus, &Config::standard(), ctx);
    let pack = "fchem-pcm-ma11101896";
    let parent = ctx.records.get_mut("freesolv").unwrap();
    let source = parent.id.clone();
    parent.grants.retain(|g| g.purpose != "Retain");
    parent.provisional.push(ParsedProvisional {
        purpose: "Retain".into(),
        scope: "InternalOnly".into(),
        expiry: "2026-12-06".into(),
        reviewers: vec!["a".into(), "b".into()],
        superseded_by: String::new(),
    });
    ctx.declared_uses.push(DeclaredUse {
        artefact_id: source.clone(),
        purpose: "Retain".into(),
        commercial: false,
        internal: true,
        named_scope: None,
        as_of: "2026-12-05".into(),
    });
    assert!(check(&ctx).passed(CheckId::Rights));

    // The same consumer on the same day cannot transfer this grant to a pack.
    ctx.records
        .get_mut(pack)
        .unwrap()
        .inherits_from
        .push(source);
    ctx.declared_uses[0].artefact_id = pack.into();
    assert!(check(&ctx).of(CheckId::Rights).any(|f| {
        f.subject == pack && f.rule == "ungranted-purpose" && f.kill() == Some(Kill::Data90)
    }));

    // An independent basis can support the pack, but cannot clear a freeze.
    ctx.records.get_mut(pack).unwrap().basis_kind = "facts_only".into();
    assert!(check(&ctx).passed(CheckId::Rights));
    ctx.frozen_sources.insert("freesolv".into());
    assert!(check(&ctx).of(CheckId::Rights).any(|f| {
        f.subject == pack && f.rule == "frozen-source" && f.kill() == Some(Kill::Data90)
    }));
}

#[test]
fn held_pack_retention_requires_continuing_or_dated_retain_grant() {
    let ws = root();
    let corpus = load(&ws, &TrackedSource::Listing(String::new()), false).unwrap();
    let mut rights = LiveRightsContext::from_workspace(&ws).unwrap();
    let pack = "fchem-pcm-ma11101896";
    let denied = |ctx: &LiveRightsContext| {
        evaluate_live(&corpus, &Config::standard(), ctx)
            .of(CheckId::Rights)
            .any(|f| {
                f.rule == "ungranted-purpose" && f.subject == pack && f.kill() == Some(Kill::Data90)
            })
    };
    let mut missing = rights.clone();
    missing
        .records
        .get_mut(pack)
        .unwrap()
        .grants
        .retain(|g| g.purpose != "Retain");
    assert!(denied(&missing));

    let record = rights.records.get_mut(pack).unwrap();
    record.expiry = "2026-12-06".to_owned();
    let artefact_id = record.id.clone();
    assert!(denied(&rights));
    rights.declared_uses.push(DeclaredUse {
        artefact_id,
        purpose: "Retain".to_owned(),
        commercial: false,
        internal: true,
        named_scope: None,
        as_of: "2026-12-05".to_owned(),
    });
    assert!(evaluate_live(&corpus, &Config::standard(), &rights).passed(CheckId::Rights));
    rights.declared_uses[0].as_of = "2026-12-06".to_owned();
    assert!(denied(&rights));
}
