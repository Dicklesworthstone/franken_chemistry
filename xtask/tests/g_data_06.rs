//! G-DATA-06 (plan §50.1, §33.6; BD-054.10): the four planted packs (NC-ND, PoLyInfo, quarantine-tier, unlicensed)
//! are rejected 100 %, the KILL-WEDGE-04 and KILL-DATA-05 arms fail for the right reason, and honest corpora pass.
//! The CLI half writes synthetic corpora to `CARGO_TARGET_TMPDIR` and runs `cargo xtask check-corpus-licenses` with an
//! injected `--tracked-list` (no git: the git listing arm is local-only), validating its §56.0 JSON lines.

mod corpus_support;

use corpus_support::{
    CASES, CC_BY, POLYMETRIX_CITATION, PackSpec, Rng, World, cli, corpus_of, honest_variant,
    honest_world, plant_nc_nd, plant_polyinfo, plant_quarantine_tier, plant_unlicensed,
    quarantined_bytes,
};
use xtask::check_corpus_licenses::corpus::{Partition, spdx_marker};
use xtask::check_corpus_licenses::{CheckId, Kill, Report, evaluate_m0};

type Plant = fn(&mut World, &mut Rng) -> String;
/// A planted arm: name, planter, and the (check, rule) pairs that count as the right reason.
type Arm = (&'static str, Plant, &'static [(CheckId, &'static str)]);

/// Where each planted arm must be caught, and the rules that count as the right reason.
const ARMS: [Arm; 4] = [
    (
        "nc-nd",
        plant_nc_nd,
        &[
            (CheckId::Tier, "tier-disagrees-with-map"),
            (CheckId::Tier, "restricted-terms"),
            (CheckId::Quarantine, "quarantine-tier-in-pack"),
        ],
    ),
    (
        "polyinfo",
        plant_polyinfo,
        &[
            (CheckId::Tier, "hard-reject"),
            (CheckId::KillData05, "listed-source-pack"),
        ],
    ),
    (
        "quarantine-tier",
        plant_quarantine_tier,
        &[(CheckId::Quarantine, "quarantine-tier-in-pack")],
    ),
    (
        "unlicensed",
        plant_unlicensed,
        &[(CheckId::Tier, "unlicensed")],
    ),
];

fn caught(r: &Report, id: &str, reasons: &[(CheckId, &str)]) -> bool {
    r.findings.iter().any(|f| {
        f.subject == id
            && reasons
                .iter()
                .any(|(c, rule)| f.check == *c && f.rule == *rule)
    })
}

/// Each planted arm, on a random honest corpus, with random tier label, partition, licence variant and terms:
/// rejected in every case, for a stated reason, and the same corpus without the plant passes.
#[test]
fn planted_arms_are_rejected_100_percent() {
    for (name, plant, reasons) in ARMS {
        let mut rejected = 0;
        for seed in 0..CASES {
            let mut rng = Rng(0x6DA7_A060_0000 + seed);
            let mut w = honest_variant(&mut rng);
            let control = evaluate_m0(&corpus_of(&w));
            assert!(
                control.is_ok(),
                "{name} seed {seed}: control failed\n{}",
                control.render_text()
            );
            let id = plant(&mut w, &mut rng);
            let r = evaluate_m0(&corpus_of(&w));
            assert!(
                caught(&r, &id, reasons),
                "{name} seed {seed}: {id} not rejected for {reasons:?}\n{}",
                r.render_text()
            );
            assert_eq!(r.exit_code(), 1);
            rejected += 1;
        }
        assert_eq!(rejected, CASES, "{name}");
        println!("G-DATA-06 planted arm {name}: {rejected}/{CASES} rejected");
    }
}

/// KILL-WEDGE-04 fires on breaches of checks (2)-(4) and check (6)'s unattributed data, and only there.
#[test]
fn kill_wedge_04_arms_fail_for_the_right_reason() {
    let mut plants: Vec<(&str, World, CheckId, &str)> = Vec::new();
    let mut w = honest_world();
    w.add("docs/copied.bin", quarantined_bytes("fchem-ndpack-a"));
    plants.push((
        "(2) quarantined bytes tracked",
        w,
        CheckId::Quarantine,
        "quarantine-bytes-by-hash",
    ));
    let mut w = honest_world();
    w.add_pack(&PackSpec::new(
        "fchem-tg-mixed",
        Partition::Root,
        "T-OPEN",
        "CC-BY-SA-4.0",
        "Synthetic",
    ));
    plants.push((
        "(3) share-alike claim in a T-OPEN pack",
        w,
        CheckId::ShareAlike,
        "sharealike-claim-in-open-pack",
    ));
    let mut w = honest_world();
    w.add_pack(
        &PackSpec::new(
            "fchem-facts-split",
            Partition::Root,
            "T-FACTS",
            corpus_support::FACTS,
            "Handbook of polymer data, table 4",
        )
        .claims(1),
    );
    plants.push((
        "(4) a 33rd claim split into a second pack",
        w,
        CheckId::FactsCap,
        "facts-cap-exceeded",
    ));
    let mut w = honest_world();
    w.add_pack(&PackSpec::new(
        "fchem-tg-anon",
        Partition::Root,
        "T-OPEN",
        CC_BY,
        "",
    ));
    plants.push((
        "(6) unattributed data",
        w,
        CheckId::Attribution,
        "blank-citation",
    ));
    for (what, w, check, rule) in plants {
        let r = evaluate_m0(&corpus_of(&w));
        let f = r
            .of(check)
            .find(|f| f.rule == rule)
            .unwrap_or_else(|| panic!("{what}\n{}", r.render_text()));
        assert_eq!(f.kill(), Some(Kill::Wedge04), "{what}");
        assert!(
            r.render_text().contains("KILL-WEDGE-04: Hard CI failure"),
            "{what}"
        );
    }
    // "Only there": a check (1) breach (a T-OPEN pack under an unmapped licence) fails the run but fires no kill.
    let mut w = honest_world();
    w.add_pack(
        &PackSpec::new(
            "fchem-tg-unmapped",
            Partition::Root,
            "T-OPEN",
            "Some-Unmapped-Licence-1.0",
            POLYMETRIX_CITATION,
        )
        .provenance("source\tpolymetrix-cgtd\n"),
    );
    let r = evaluate_m0(&corpus_of(&w));
    assert!(
        !r.is_ok() && r.findings.iter().all(|f| f.check == CheckId::Tier),
        "{}",
        r.render_text()
    );
    assert!(r.findings.iter().all(|f| f.kill().is_none()));
    assert!(!r.render_text().contains("[KILL-"), "{}", r.render_text());
    assert!(evaluate_m0(&corpus_of(&honest_world())).is_ok());
}

/// KILL-DATA-05 fires on a listed name, a listed source pack and a restricted SPDX header.
#[test]
fn kill_data_05_arms_fail_for_the_right_reason() {
    let gaff = ["ga", "ff2"].concat();
    let mut plants: Vec<(World, &str)> = Vec::new();
    let mut w = honest_world();
    w.add(
        &format!("params/{gaff}.dat"),
        "synthetic stand-in, not the real file\n",
    );
    plants.push((w, "listed-name"));
    let mut w = honest_world();
    plant_polyinfo(&mut w, &mut Rng(1));
    plants.push((w, "listed-source-pack"));
    let mut w = honest_world();
    w.add(
        "crates/demo/src/port.rs",
        format!("// {} AGPL-3.0-only\n", spdx_marker()),
    );
    plants.push((w, "restricted-spdx"));
    for (w, rule) in plants {
        let r = evaluate_m0(&corpus_of(&w));
        let f = r
            .of(CheckId::KillData05)
            .find(|f| f.rule == rule)
            .unwrap_or_else(|| panic!("{rule}\n{}", r.render_text()));
        assert_eq!(f.kill(), Some(Kill::Data05));
        assert!(
            r.render_text()
                .contains("KILL-DATA-05: Stop-ship; purge and regenerate cleanly")
        );
    }
}

/// The CLI on disk: honest passes (exit 0) with (9)/(10) not live; each planted arm exits 1; the JSON lines validate;
/// a receipt from a green run is accepted until the corpus changes.
#[test]
fn cli_runs_on_disk_with_an_injected_listing() {
    let w = honest_world();
    let (root, listing) = w.write("honest");
    let log = root.with_extension("jsonl");
    let receipt = root.with_extension("receipt");
    let (r, l, g) = (
        root.to_str().unwrap(),
        listing.to_str().unwrap(),
        log.to_str().unwrap(),
    );
    let rc = receipt.to_str().unwrap();
    let (code, out, err) = cli(&[
        "check-corpus-licenses",
        "--workspace-root",
        r,
        "--tracked-list",
        l,
        "--log",
        g,
        "--receipt",
        rc,
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.starts_with("PASS check-corpus-licenses") && out.contains("NOT LIVE (BD-550)"),
        "{out}"
    );
    let raw = std::fs::read_to_string(&log).expect("log");
    let bad = corpus_support::log_findings(&raw);
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(raw.lines().count(), CheckId::ALL.len() + 1);
    assert_eq!(
        raw.lines()
            .filter(|l| l.contains("\"outcome\":\"PENDING\""))
            .count(),
        3
    );
    let (code, out, _) = cli(&[
        "check-corpus-licenses",
        "--workspace-root",
        r,
        "--tracked-list",
        l,
        "--json",
    ]);
    assert_eq!(code, 0);
    assert!(
        xtask::json::parse_json(out.trim()).is_ok() && out.contains("\"ok\":true"),
        "{out}"
    );
    let (code, _, err) = cli(&[
        "check-corpus-licenses",
        "--workspace-root",
        r,
        "--tracked-list",
        l,
        "--verify-receipt",
        rc,
    ]);
    assert_eq!(code, 0, "{err}");
    std::fs::write(
        root.join("data/chemdb/fchem-tg-polymetrix/manifest.tsv"),
        "changed\n",
    )
    .expect("edit");
    let (code, _, err) = cli(&[
        "check-corpus-licenses",
        "--workspace-root",
        r,
        "--tracked-list",
        l,
        "--verify-receipt",
        rc,
    ]);
    assert_eq!(code, 1, "a stale receipt must be refused");
    assert!(err.contains("re-run the check"), "{err}");

    for (i, (name, plant, _)) in ARMS.iter().enumerate() {
        let mut w = honest_world();
        let id = plant(&mut w, &mut Rng(0xA11 + i as u64));
        let (root, listing) = w.write(name);
        let log = root.with_extension("jsonl");
        let (code, out, err) = cli(&[
            "check-corpus-licenses",
            "--workspace-root",
            root.to_str().unwrap(),
            "--tracked-list",
            listing.to_str().unwrap(),
            "--log",
            log.to_str().unwrap(),
        ]);
        assert_eq!(code, 1, "{name}: {out}{err}");
        assert!(
            err.starts_with("FAIL check-corpus-licenses") && err.contains(&id),
            "{name}: {err}"
        );
        let raw = std::fs::read_to_string(&log).expect("log");
        let bad = corpus_support::log_findings(&raw);
        assert!(bad.is_empty(), "{name}: {bad:?}");
        assert!(
            raw.lines()
                .any(|l| l.contains("\"outcome\":\"FAIL\"") && l.contains(&id)),
            "{name}"
        );
    }

    let (code, _, err) = cli(&["check-corpus-licenses", "--bogus"]);
    assert_eq!(code, 2, "{err}");
    let (code, _, err) = cli(&["check-corpus-licenses", "--seal"]);
    assert_eq!(code, 2, "{err}");
}

/// A moved T-OPEN pack under `models/` stays honest; an honest corpus written to disk loads to the same verdicts as
/// the in-memory reader the unit arms use.
#[test]
fn disk_loader_agrees_with_the_in_memory_reader() {
    for seed in 0..16 {
        let mut rng = Rng(0xD15C + seed);
        let mut w = honest_variant(&mut rng);
        if seed % 2 == 1 {
            plant_unlicensed(&mut w, &mut rng);
        }
        w.add_pack(&PackSpec::new(
            "fchem-tg-model",
            Partition::Models,
            "T-OPEN",
            CC_BY,
            POLYMETRIX_CITATION,
        ));
        let disk = evaluate_m0(&w.load(&format!("agree-{seed}"), false));
        let mem = evaluate_m0(&corpus_of(&w));
        assert_eq!(
            disk.verdicts(),
            mem.verdicts(),
            "seed {seed}\n{}\n{}",
            disk.render_text(),
            mem.render_text()
        );
        assert_eq!(disk.corpus_digest, mem.corpus_digest, "seed {seed}");
    }
}
